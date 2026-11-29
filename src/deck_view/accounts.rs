//! The accounts sheet (DataDeck → Accounts…, or "Add Bluesky account" in the Post
//! panel): a Bluesky handle and app password, saved to the preferences and the macOS
//! Keychain. Nothing is checked over the network. The password field is masked and
//! its value is never drawn, logged or kept after saving.

use super::DeckView;
use super::post::link_action;
use super::style::*;
use crate::bluesky::account::{self, Source};
use crate::source::{UrlEvent, UrlInput};
use gpui::{prelude::*, *};

pub const HELP: &str =
    "Create an app password in Bluesky: Settings → Privacy and security → App passwords.";
const APP_PASSWORDS: &str = "https://bsky.app/settings/app-passwords";

pub struct AccountSheet {
    handle: Entity<UrlInput>,
    password: Entity<UrlInput>,
    /// The last result: (message, is an error).
    status: Option<(String, bool)>,
    busy: bool,
    /// "Remove" was pressed once; the second press removes.
    confirm_remove: bool,
}

impl DeckView {
    /// Opens the sheet in the right column, the handle filled in when one is saved.
    pub fn open_accounts(&mut self, cx: &mut Context<Self>) {
        if self.accounts.is_some() {
            return;
        }
        let saved = self
            .account
            .as_ref()
            .filter(|a| a.source == Source::Keychain)
            .map(|a| a.handle.clone())
            .unwrap_or_default();
        let handle = cx.new(|cx| {
            let mut field = UrlInput::field("name.bsky.social", cx);
            field.set_text(saved, cx);
            field
        });
        let password = cx.new(|cx| UrlInput::password("xxxx-xxxx-xxxx-xxxx", cx));
        for field in [&handle, &password] {
            cx.subscribe(field, |this, _, event, cx| match event {
                UrlEvent::Open(_) => this.save_account(cx),
                UrlEvent::Cancel => this.close_accounts(cx),
                UrlEvent::Changed(_) => {}
            })
            .detach();
        }
        self.focus_accounts = true;
        self.accounts = Some(AccountSheet {
            handle,
            password,
            status: None,
            busy: false,
            confirm_remove: false,
        });
        cx.notify();
    }

    pub fn close_accounts(&mut self, cx: &mut Context<Self>) {
        if self.accounts.take().is_some() {
            self.focus_list = true;
            cx.notify();
        }
    }

    pub(super) fn focus_accounts_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.focus_accounts)
            && let Some(sheet) = &self.accounts
        {
            let empty = sheet.handle.read(cx).value().is_empty();
            let field = if empty {
                &sheet.handle
            } else {
                &sheet.password
            };
            field.read(cx).focus(window, cx);
        }
    }

    /// Reads the account status again (handle and whether a password is stored).
    pub fn refresh_account(&mut self, cx: &mut Context<Self>) {
        let job = cx.background_executor().spawn(async { account::status() });
        cx.spawn(async move |this, cx| {
            let status = job.await;
            this.update(cx, |this, cx| {
                this.account = status.unwrap_or_default();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn save_account(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.accounts.as_mut() else {
            return;
        };
        if sheet.busy {
            return;
        }
        let handle = sheet.handle.read(cx).value().to_owned();
        let password = sheet.password.read(cx).value().to_owned();
        sheet.busy = true;
        let job = cx
            .background_executor()
            .spawn(async move { account::save(&handle, &password) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                if let Some(sheet) = this.accounts.as_mut() {
                    sheet.busy = false;
                    sheet.status = Some(match &result {
                        Ok(handle) => (format!("Saved for @{handle}"), false),
                        Err(error) => (error.clone(), true),
                    });
                    if result.is_ok() {
                        sheet
                            .password
                            .update(cx, |field, cx| field.set_text(String::new(), cx));
                    }
                }
                this.refresh_account(cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// The first press asks; the second removes. Not while saving, removing or
    /// posting.
    fn remove_account(&mut self, cx: &mut Context<Self>) {
        let sending = self
            .state
            .send
            .as_ref()
            .is_some_and(|s| s.step == super::state::SendStep::Sending);
        let Some(sheet) = self.accounts.as_mut() else {
            return;
        };
        if sheet.busy {
            return;
        }
        if sending {
            sheet.status = Some(("Wait for the post on its way.".into(), true));
            return cx.notify();
        }
        if !sheet.confirm_remove {
            sheet.confirm_remove = true;
            return cx.notify();
        }
        sheet.confirm_remove = false;
        sheet.busy = true;
        let job = cx.background_executor().spawn(async { account::remove() });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                if let Some(sheet) = this.accounts.as_mut() {
                    sheet.busy = false;
                    sheet.status = Some(match result {
                        Ok(Some(handle)) => (format!("Removed @{handle}"), false),
                        Ok(None) => ("No account was saved.".into(), false),
                        Err(error) => (error, true),
                    });
                    sheet
                        .handle
                        .update(cx, |field, cx| field.set_text(String::new(), cx));
                    sheet
                        .password
                        .update(cx, |field, cx| field.set_text(String::new(), cx));
                }
                this.refresh_account(cx);
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

pub(super) fn render(
    view: &DeckView,
    sheet: &AccountSheet,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let current = match &view.account {
        Some(a) if a.source == Source::Environment => format!(
            "Posting as @{} from {} and {} until they are unset.",
            a.handle,
            account::HANDLE_ENV,
            account::PASSWORD_ENV
        ),
        Some(a) if a.has_password => format!("Saved: @{} (password in the Keychain).", a.handle),
        Some(a) => format!("@{} has no password stored.", a.handle),
        None => "No Bluesky account yet.".into(),
    };
    div()
        .size_full()
        .min_w_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .h(px(40.))
                .flex()
                .items_end()
                .gap(px(10.))
                .px(px(20.))
                .pb(px(4.))
                .child(
                    div()
                        .flex_1()
                        .font_family(SANS)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(15.))
                        .line_height(px(20.))
                        .child("Accounts"),
                )
                .child(
                    div()
                        .id("deck-accounts-close")
                        .cursor_pointer()
                        .child(key_hint("esc"))
                        .on_click(cx.listener(|this, _, _, cx| this.close_accounts(cx))),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_h_0()
                .px(px(20.))
                .pt(px(14.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .font_family(SANS)
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(14.))
                        .child("Bluesky"),
                )
                .child(note(current, false))
                .child(field("Handle", sheet.handle.clone()))
                .child(field("App password", sheet.password.clone()))
                .child(
                    // A column, so the help text wraps inside the panel.
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(6.))
                        .child(note(HELP.into(), false))
                        .child(
                            link_action("deck-accounts-help", "Open app passwords ↗")
                                .on_click(|_, _, cx| cx.open_url(APP_PASSWORDS)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            accent_button("deck-accounts-save", if sheet.busy { "Saving…" } else { "Save" })
                                .on_click(cx.listener(|this, _, _, cx| this.save_account(cx))),
                        )
                        .child(
                            plain_button(
                                "deck-accounts-remove",
                                if sheet.confirm_remove { "Remove: are you sure?" } else { "Remove" },
                            )
                            .on_click(cx.listener(|this, _, _, cx| this.remove_account(cx))),
                        )
                        .child(
                            plain_button("deck-accounts-cancel", "Cancel")
                                .on_click(cx.listener(|this, _, _, cx| this.close_accounts(cx))),
                        ),
                )
                .children(sheet.status.clone().map(|(text, error)| note(text, error)))
                .child(note(
                    "Saving checks nothing over the network: the first post shows whether the password works."
                        .into(),
                    false,
                )),
        )
        .into_any_element()
}

fn field(label: &'static str, input: Entity<UrlInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .font_family(MONO)
                .text_size(px(11.))
                .text_color(rgb(MID))
                .child(label),
        )
        .child(input)
}

fn note(text: String, error: bool) -> Div {
    div()
        .font_family(SANS)
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(rgb(if error { ACC } else { MID }))
        .child(text)
}
