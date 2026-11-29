//! Posting a capture's (or a Mine item's drafted) copy to Bluesky from the Post
//! panel: "Post to Bluesky…" opens a confirm step in the panel; only "Post now"
//! sends, on the background executor. Success records the post in `posts.jsonl` and,
//! for a capture, in its Markdown frontmatter (`posted:`).

use super::DeckView;
use super::post::{caption_box, link_action};
use super::state::{ItemId, SendState, SendStep, count_label, posted_label};
use super::style::*;
use super::thumbs::{fit_inside, png_size};
use crate::bluesky::{self, PostDraft, record};
use crate::factory::Channel;
use crate::library::PostedMark;
use gpui::{prelude::*, *};
use std::sync::Arc;

/// What a Bluesky post from the Deck would contain.
pub struct Outgoing {
    pub text: String,
    /// The preview, when it is large enough to attach (PNG bytes).
    pub image: Option<Arc<Image>>,
    pub alt: String,
}

impl DeckView {
    /// Where the item's last Bluesky post from the Deck went, as "url date": the
    /// capture's `posted:` frontmatter, else `posts.jsonl`.
    pub fn last_post(&self, id: &ItemId) -> Option<String> {
        if let ItemId::Found(found) = id
            && let Some(mark) = self
                .found_item(*found)
                .and_then(|f| f.posted.iter().rev().find(|m| m.channel == "bluesky"))
        {
            return Some(format!("{} {}", mark.url, mark.date));
        }
        record::for_item(&self.posts, &id.key())
            .into_iter()
            .rev()
            .find(|r| r.channel == "bluesky")
            .map(|r| format!("{} {}", r.url, r.time))
    }

    /// Whether the Deck can post this item to Bluesky itself: drafted copy (no
    /// `PROMOTION.md`) and an account with a password.
    pub fn can_post_bluesky(&self, id: &ItemId) -> bool {
        self.account.as_ref().is_some_and(|a| a.has_password)
            && self
                .draft(id)
                .is_some_and(|d| super::state::can_post_bluesky(&d))
    }

    /// Drafted copy with no account yet: the panel offers to add one.
    pub fn wants_bluesky_account(&self, id: &ItemId) -> bool {
        !self.account.as_ref().is_some_and(|a| a.has_password)
            && self
                .draft(id)
                .is_some_and(|d| super::state::can_post_bluesky(&d))
    }

    pub fn outgoing(&self, id: &ItemId) -> Option<Outgoing> {
        let text = self.draft(id)?.channel(Channel::Bluesky)?.text.clone();
        let (image, alt) = match id {
            ItemId::Found(found) => {
                let item = self.found_item(*found)?;
                let image = item.thumbnail.clone().filter(|image| {
                    png_size(image.bytes()).is_some_and(|(w, h)| bluesky::worth_attaching(w, h))
                });
                (image, item.title.clone())
            }
            ItemId::Mine(..) => (None, String::new()),
        };
        Some(Outgoing { text, image, alt })
    }

    /// "Post to Bluesky…": the confirm step (or the "posted before" question).
    pub fn start_send(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        if !self.can_post_bluesky(id) {
            if self.wants_bluesky_account(id) {
                self.open_accounts(cx);
            }
            return;
        }
        if self
            .state
            .send
            .as_ref()
            .is_some_and(|s| s.step == SendStep::Sending)
        {
            // One post at a time: its result must be recorded before the next.
            self.flash(id, "Wait for the post on its way", cx);
            return;
        }
        if let Some(post) = self.state.post.as_mut() {
            post.channel = Channel::Bluesky;
        }
        self.state.send = Some(SendState::start(id.clone(), self.last_post(id)));
        cx.notify();
    }

    fn set_step(&mut self, step: SendStep, cx: &mut Context<Self>) {
        if let Some(send) = self.state.send.as_mut() {
            send.step = step;
            cx.notify();
        }
    }

    pub fn cancel_send(&mut self, cx: &mut Context<Self>) {
        if self
            .state
            .send
            .as_ref()
            .is_some_and(|s| s.step != SendStep::Sending)
        {
            self.state.send = None;
            cx.notify();
        }
    }

    /// "Post now": sends on the background executor. The password is read from the
    /// Keychain there and never leaves that task.
    fn send_now(&mut self, id: ItemId, cx: &mut Context<Self>) {
        // Only from the confirm step on screen for this item: a second click lands
        // on "Sending" and does nothing.
        if self
            .state
            .send
            .as_ref()
            .is_none_or(|s| s.item != id || s.step != SendStep::Confirm)
        {
            return;
        }
        let Some(out) = self.outgoing(&id) else {
            return;
        };
        if bluesky::validate_text(&out.text).is_err() {
            return;
        }
        self.set_step(SendStep::Sending, cx);
        let image = out.image.as_ref().map(|i| i.bytes().to_vec());
        let key = id.key();
        let job = cx.background_executor().spawn(async move {
            let (creds, _) = bluesky::account::credentials()?;
            let image = match image {
                Some(bytes) => Some(bluesky::prepare_image(&bytes)?),
                None => None,
            };
            let draft = PostDraft {
                text: out.text,
                image,
                alt: out.alt,
            };
            let posted = bluesky::post(&creds, &draft).map_err(|e| e.to_string())?;
            let entry = record::PostRecord {
                item: key,
                channel: "bluesky".into(),
                url: posted.url.clone(),
                time: bluesky::now(),
                handle: creds.handle,
            };
            // The post is out: a failure to record it is reported, not fatal.
            let recorded = match record::path() {
                Some(path) => record::append(&path, &entry),
                None => Err("no configuration directory".into()),
            };
            Ok::<_, String>((posted.url, entry, recorded))
        });
        // Detached, so the result is always recorded, even if the panel moves on.
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| this.sent(id, result, cx)).ok();
        })
        .detach();
    }

    fn sent(
        &mut self,
        id: ItemId,
        result: Result<(String, record::PostRecord, Result<(), String>), String>,
        cx: &mut Context<Self>,
    ) {
        let step = match result {
            Ok((url, entry, recorded)) => {
                if let Err(error) = recorded {
                    self.notice = Some(format!("Posted, but {error}"));
                }
                self.posts.push(entry);
                if let ItemId::Found(found) = id {
                    let mark = PostedMark {
                        channel: "bluesky".into(),
                        url: url.clone(),
                        date: chrono::Local::now().format("%Y-%m-%d").to_string(),
                    };
                    let task = self
                        .library
                        .update(cx, |library, cx| library.record_post(found, mark, cx));
                    cx.spawn(async move |this, cx| {
                        if let Err(error) = task.await {
                            this.update(cx, |this, cx| {
                                this.notice = Some(format!(
                                    "Posted, but could not add it to the capture's file: {error}"
                                ));
                                cx.notify();
                            })
                            .ok();
                        }
                    })
                    .detach();
                }
                SendStep::Done { url }
            }
            Err(error) => SendStep::Failed(error),
        };
        match self.state.send.as_mut() {
            Some(send) if send.item == id => send.step = step,
            _ => {
                self.state.send = Some(SendState { item: id, step });
            }
        }
        cx.notify();
    }
}

/// The send steps, drawn in place of the caption and meta lines.
pub(super) fn render(view: &DeckView, send: &SendState, cx: &mut Context<DeckView>) -> Div {
    let id = send.item.clone();
    let handle = view
        .account
        .as_ref()
        .map(|a| a.handle.clone())
        .unwrap_or_default();
    let block = div().flex_none().flex().flex_col().gap(px(12.));
    match &send.step {
        SendStep::Again(last) => block
            .child(heading(format!("Already {}", posted_label(last))))
            .child(plain_line("Post it to Bluesky again?"))
            .child(
                buttons()
                    .child(plain_button("deck-send-again", "Post again…").on_click(
                        cx.listener(|this, _, _, cx| this.set_step(SendStep::Confirm, cx)),
                    ))
                    .child(cancel(cx)),
            ),
        SendStep::Confirm => {
            let Some(out) = view.outgoing(&id) else {
                return block;
            };
            let (count, over) = count_label(Channel::Bluesky, &out.text);
            let send_id = id.clone();
            block
                .child(heading(format!("Post as @{handle}?")))
                .child(caption_box(&out.text))
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .text_color(rgb(if over { ACC } else { MID }))
                        .child(count),
                )
                .children(over.then(|| {
                    plain_line(
                        "Too long for Bluesky, which allows 300 characters. Shorten the note, then try again.",
                    )
                }))
                .child(image_line(&out))
                .child(
                    buttons()
                        .when(!over, |s| {
                            s.child(accent_button("deck-send-now", "Post now").on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.send_now(send_id.clone(), cx)
                                }),
                            ))
                        })
                        .child(cancel(cx)),
                )
        }
        SendStep::Sending => block
            .child(heading(format!("Posting as @{handle}…")))
            .child(plain_line("Sending to Bluesky. This takes a few seconds.")),
        SendStep::Done { url } => {
            let (open, copy) = (url.clone(), url.clone());
            block
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(heading("Posted".into()))
                        .child(
                            link_action("deck-send-open", "Open post ↗")
                                .on_click(move |_, _, cx| cx.open_url(&open)),
                        ),
                )
                .child(
                    div()
                        .id("deck-send-url")
                        .cursor_pointer()
                        .font_family(MONO)
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .text_color(rgb(MID))
                        .hover(|s| s.text_color(rgb(INK)))
                        .child(format!("{url}  (click to copy)"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                            let id = this.state.send.as_ref().map(|s| s.item.clone());
                            if let Some(id) = id {
                                this.flash(&id, "Copied link ✓", cx);
                            }
                        })),
                )
                .child(
                    buttons().child(
                        plain_button("deck-send-close", "Done").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.state.send = None;
                                cx.notify();
                            },
                        )),
                    ),
                )
        }
        SendStep::Failed(error) => block
            .child(heading("Not posted".into()))
            .child(plain_line(error))
            .child(
                buttons()
                    .child(accent_button("deck-send-retry", "Try again").on_click(
                        cx.listener(|this, _, _, cx| this.set_step(SendStep::Confirm, cx)),
                    ))
                    .child(cancel(cx)),
            ),
    }
}

fn heading(text: String) -> Div {
    div()
        .font_family(SANS)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(15.))
        .line_height(px(20.))
        .child(text)
}

fn plain_line(text: &str) -> Div {
    div()
        .font_family(SANS)
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(rgb(MID))
        .child(text.to_owned())
}

fn buttons() -> Div {
    div().flex().flex_wrap().items_center().gap(px(8.))
}

fn cancel(cx: &mut Context<DeckView>) -> Stateful<Div> {
    plain_button("deck-send-cancel", "Cancel")
        .on_click(cx.listener(|this, _, _, cx| this.cancel_send(cx)))
}

/// The image that goes with the post and its alt text, or why there is none.
fn image_line(out: &Outgoing) -> Div {
    let Some(image) = out.image.clone() else {
        return plain_line("No image: the preview is too small to attach, or there is none.");
    };
    let (w, h) = png_size(image.bytes())
        .map(|size| fit_inside(size, (120., 80.)))
        .unwrap_or((120., 80.));
    div()
        .flex()
        .items_start()
        .gap(px(10.))
        .child(
            div()
                .flex_none()
                .w(px(w))
                .h(px(h))
                .border_1()
                .border_color(rgb(RULE))
                .child(img(image).size_full().object_fit(ObjectFit::Contain)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(SANS)
                .text_size(px(12.5))
                .line_height(px(17.))
                .text_color(rgb(MID))
                .child(if out.alt.trim().is_empty() {
                    "No alt text".to_owned()
                } else {
                    format!("Alt text: {}", out.alt.trim())
                }),
        )
}
