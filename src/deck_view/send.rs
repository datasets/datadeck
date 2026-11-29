//! Posting a capture's (or a Mine item's drafted) copy to Bluesky from the Post
//! panel: "Post to Bluesky…" opens a confirm step in the panel; only "Post now"
//! sends, on the background executor. The steps are the pure machine in `flow.rs`;
//! this file feeds it events and carries out its one effect. Success records the
//! post in `posts.jsonl` and, for a capture, in its Markdown frontmatter
//! (`posted:`); an unknown outcome is recorded as `may-have-posted`.

use super::DeckView;
use super::flow::{self, Previous, SendEffect, SendEvent, SendOutcome};
use super::post::{caption_box, link_action};
use super::state::{ItemId, SendState, SendStep, count_label, posted_label};
use super::style::*;
use super::thumbs::{fit_inside, png_size};
use crate::bluesky::record::{self, PostRecord, Status};
use crate::bluesky::{self, PostDraft};
use crate::factory::{self, Channel};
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

/// A finished send: the outcome, the `posts.jsonl` line written for it (if any) and
/// whether writing it worked.
type Sent = (SendOutcome, Option<PostRecord>, Result<(), String>);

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
            .find(|r| r.channel == "bluesky" && r.status == Status::Posted)
            .map(|r| format!("{} {}", r.url, r.time))
    }

    /// What the Deck knows about an earlier post of this item: the latest line in
    /// `posts.jsonl` says the outcome is unknown, or a post is on record.
    fn previous_post(&self, id: &ItemId) -> Option<Previous> {
        let latest = record::for_item(&self.posts, &id.key())
            .into_iter()
            .rev()
            .find(|r| r.channel == "bluesky" && r.status != Status::Cleared);
        if let Some(r) = latest.filter(|r| r.status == Status::MayHavePosted) {
            return Some(Previous::Unknown(r.time.clone()));
        }
        self.last_post(id).map(Previous::Posted)
    }

    /// The built-in poster's rule for this item, against Factory as last loaded.
    pub fn builtin_poster_allowed(&self, id: &ItemId) -> bool {
        flow::builtin_poster_allowed(id, self.mine_item(id)).is_ok()
    }

    fn drafted_bluesky(&self, id: &ItemId) -> bool {
        self.builtin_poster_allowed(id)
            && self
                .draft(id)
                .is_some_and(|d| super::state::can_post_bluesky(&d))
    }

    /// Whether the Deck can post this item to Bluesky itself: drafted copy, no
    /// `PROMOTION.md` in its release (readable or not), and an account with a password.
    pub fn can_post_bluesky(&self, id: &ItemId) -> bool {
        self.account.as_ref().is_some_and(|a| a.has_password) && self.drafted_bluesky(id)
    }

    /// Drafted copy with no account yet: the panel offers to add one.
    pub fn wants_bluesky_account(&self, id: &ItemId) -> bool {
        !self.account.as_ref().is_some_and(|a| a.has_password) && self.drafted_bluesky(id)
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
        self.state.send = Some(SendState::start(id.clone(), self.previous_post(id)));
        cx.notify();
    }

    fn send_event(&mut self, event: SendEvent, cx: &mut Context<Self>) -> Option<SendEffect> {
        let (next, effect) = flow::send_step(self.state.send.take(), event);
        self.state.send = next;
        cx.notify();
        effect
    }

    pub fn cancel_send(&mut self, cx: &mut Context<Self>) {
        self.send_event(SendEvent::Cancel, cx);
    }

    /// "Post now": checks everything again against the state as it is now (Factory
    /// as last loaded and a fresh look for `PROMOTION.md` on disk), then sends on the
    /// background executor as the handle the confirm step showed. The password is
    /// read from the Keychain there and never leaves that task.
    fn send_now(&mut self, id: ItemId, cx: &mut Context<Self>) {
        let out = self.outgoing(&id);
        let text = match &out {
            Some(out) => bluesky::validate_text(&out.text).map_err(|e| e.to_string()),
            None => Err("There is nothing to post.".into()),
        };
        let slug = match &id {
            ItemId::Mine(_, slug) => Some(slug.clone()),
            ItemId::Found(_) => None,
        };
        let factory_dir = self.factory_dir.clone();
        let fresh = slug
            .as_deref()
            .is_some_and(|slug| factory::promotion_file_exists(&factory_dir, slug));
        let shown = self
            .account
            .as_ref()
            .filter(|a| a.has_password)
            .map(|a| a.handle.clone());
        let check = flow::send_check(
            &id,
            self.mine_item(&id),
            fresh,
            shown.as_deref(),
            text,
            crate::preferences_read_only(),
        );
        let event = SendEvent::PostNow {
            item: id.clone(),
            check,
        };
        let (Some(SendEffect::Send { handle }), Some(out)) = (self.send_event(event, cx), out)
        else {
            return;
        };
        let image = out.image.as_ref().map(|i| i.bytes().to_vec());
        let key = id.key();
        let job = cx.background_executor().spawn(async move {
            let not_posted = |why: String| (SendOutcome::NotPosted(why), None, Ok(()));
            let creds = match bluesky::account::credentials() {
                Ok((creds, _)) => creds,
                Err(why) => return not_posted(why),
            };
            if let Err(why) = flow::same_account(&handle, &creds.handle) {
                return not_posted(why);
            }
            // The last look before anything is sent.
            if slug
                .as_deref()
                .is_some_and(|slug| factory::promotion_file_exists(&factory_dir, slug))
            {
                return not_posted(
                    "A PROMOTION.md has appeared for this story, so only the owner's post tool posts it."
                        .into(),
                );
            }
            let image = match image.map(|bytes| bluesky::prepare_image(&bytes)).transpose() {
                Ok(image) => image,
                Err(why) => return not_posted(format!("The image could not be prepared: {why}")),
            };
            let draft = PostDraft {
                text: out.text,
                image,
                alt: out.alt,
            };
            let outcome = SendOutcome::of(bluesky::post(&creds, &draft).map(|p| p.url));
            let (url, status) = match &outcome {
                SendOutcome::Posted { url } => (url.clone(), Status::Posted),
                SendOutcome::MayHavePosted(_) => (String::new(), Status::MayHavePosted),
                SendOutcome::NotPosted(_) => return (outcome, None, Ok(())),
            };
            let entry = PostRecord {
                item: key,
                channel: "bluesky".into(),
                url,
                time: bluesky::now(),
                handle: creds.handle,
                status,
            };
            // The post may be out: a failure to record it is reported, not fatal.
            let recorded = match record::path() {
                Some(path) => record::append(&path, &entry),
                None => Err("there is no configuration directory".into()),
            };
            (outcome, Some(entry), recorded)
        });
        // Detached, so the result is always recorded, even if the panel moves on.
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| this.sent(id, result, cx)).ok();
        })
        .detach();
    }

    fn sent(&mut self, id: ItemId, (outcome, entry, recorded): Sent, cx: &mut Context<Self>) {
        let unrecorded = recorded.err().map(|error| {
            format!(
                " It could not be recorded in posts.jsonl ({error}), so after a restart the Deck will not know about it."
            )
        });
        // A notice, so the result is still on screen after the selection moves on.
        self.notice = Some(match &outcome {
            SendOutcome::Posted { url } => format!(
                "Posted to Bluesky: {url}.{}",
                unrecorded.clone().unwrap_or_default()
            ),
            SendOutcome::NotPosted(why) => format!("Not posted to Bluesky: {why}"),
            SendOutcome::MayHavePosted(why) => format!(
                "A Bluesky post may have gone out: {why}{}",
                unrecorded.clone().unwrap_or_default()
            ),
        });
        if let Some(entry) = entry {
            self.posts.push(entry);
        }
        if let (SendOutcome::Posted { url }, ItemId::Found(found)) = (&outcome, &id) {
            let mark = PostedMark {
                channel: "bluesky".into(),
                url: url.clone(),
                date: chrono::Local::now().format("%Y-%m-%d").to_string(),
            };
            let found = *found;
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
        self.send_event(SendEvent::Finished { item: id, outcome }, cx);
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
    let again = |cx: &mut Context<DeckView>| {
        buttons()
            .child(
                plain_button("deck-send-again", "Post again…").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.send_event(SendEvent::PostAgain, cx);
                    },
                )),
            )
            .child(cancel(cx))
    };
    match &send.step {
        SendStep::Again(last) => block
            .child(heading(format!("Already {}", posted_label(last))))
            .child(plain_line("Post it to Bluesky again?"))
            .child(again(cx)),
        SendStep::MaybeAgain(when) => block
            .child(heading("This may already be on Bluesky".into()))
            .child(plain_line(&format!(
                "An earlier post ({when}) may have gone out: its result is unknown. Check your profile before posting it again."
            )))
            .child(again(cx)),
        SendStep::Confirm => {
            let Some(out) = view.outgoing(&id) else {
                return block;
            };
            let (count, over) = count_label(Channel::Bluesky, &out.text);
            let refusal = bluesky::validate_text(&out.text).err();
            let send_id = id.clone();
            block
                .child(heading(format!("Post as @{handle}?")))
                .child(caption_box(&out.text))
                .child(
                    div()
                        .font_family(MONO)
                        .text_size(px(11.5))
                        .line_height(px(16.))
                        .text_color(rgb(if over || refusal.is_some() { ACC } else { MID }))
                        .child(count),
                )
                .children(refusal.as_ref().map(|why| plain_line(&why.to_string())))
                .child(image_line(&out))
                .child(
                    buttons()
                        .when(refusal.is_none(), |s| {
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
                        .child(heading(flow::send_heading(&send.step).unwrap_or_default().into()))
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
                .child(buttons().child(done(cx)))
        }
        SendStep::Failed(error) => block
            .child(heading(flow::send_heading(&send.step).unwrap_or_default().into()))
            .child(plain_line(error))
            .child(
                buttons()
                    .child(accent_button("deck-send-retry", "Try again").on_click(
                        cx.listener(|this, _, _, cx| {
                            this.send_event(SendEvent::Retry, cx);
                        }),
                    ))
                    .child(cancel(cx)),
            ),
        SendStep::MayHavePosted(error) => {
            let profile = format!("https://bsky.app/profile/{handle}");
            block
                .child(heading(flow::send_heading(&send.step).unwrap_or_default().into()))
                .child(plain_line(error))
                .child(plain_line(
                    "It is recorded as “may have posted”: the Deck asks before posting this again.",
                ))
                .child(
                    buttons()
                        .child(
                            accent_button("deck-send-profile", "Open profile ↗")
                                .on_click(move |_, _, cx| cx.open_url(&profile)),
                        )
                        .child(plain_button("deck-send-retry", "Try again…").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.send_event(SendEvent::Retry, cx);
                            }),
                        ))
                        .child(done(cx)),
                )
        }
    }
}

fn done(cx: &mut Context<DeckView>) -> Stateful<Div> {
    plain_button("deck-send-close", "Done")
        .on_click(cx.listener(|this, _, _, cx| this.cancel_send(cx)))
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
