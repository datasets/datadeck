//! The posting rules and the two posting flows as pure state machines (state + event
//! → state and at most one effect), so that their guarantees are tested rather than
//! read off the UI code:
//!
//! - nothing is sent except from the final "Post now" of a confirm step;
//! - a second post of the same item always asks once more first;
//! - a failure that may have posted never reads as "not posted";
//! - an item with a `PROMOTION.md` never uses the built-in poster, checked again at
//!   the moment of sending;
//! - the post tool runs `--post` only after a fresh dry run shows the same pack hash
//!   and payload the user confirmed.
//!
//! `send.rs` and `tool.rs` feed events in and carry out the effects.

use super::state::ItemId;
use crate::factory::{Channel, MineItem};
use crate::post_tool::{Gates, Report, ToolOutcome};

// ---------- the rule ----------

/// Whether the built-in Bluesky poster may post this item: any capture, and a Mine
/// item only when its release directory has no `PROMOTION.md` (parsed or not, with
/// or without channel sections). `mine` is the item as last loaded from Factory;
/// `None` for a Mine id means it is no longer there.
pub fn builtin_poster_allowed(id: &ItemId, mine: Option<&MineItem>) -> Result<(), String> {
    match (id, mine) {
        (ItemId::Found(_), _) => Ok(()),
        (ItemId::Mine(..), None) => Err("This item is no longer in Factory.".into()),
        (ItemId::Mine(..), Some(item)) if item.promotion_file || item.promotion.is_some() => Err(
            "This story has a PROMOTION.md, so only the owner's post tool posts it; the Deck's own poster never does, even when the file cannot be read."
                .into(),
        ),
        (ItemId::Mine(..), Some(_)) => Ok(()),
    }
}

/// Everything checked again when "Post now" is pressed, against the state as it is
/// then. `fresh_promotion_file` is a new look at the disk for a Mine item. Returns
/// the handle the post goes out as (the one the confirm step showed).
pub fn send_check(
    id: &ItemId,
    mine: Option<&MineItem>,
    fresh_promotion_file: bool,
    shown_handle: Option<&str>,
    text: Result<(), String>,
    read_only: bool,
) -> Result<String, String> {
    if read_only {
        return Err("A scripted launch does not post.".into());
    }
    builtin_poster_allowed(id, mine)?;
    if fresh_promotion_file {
        return Err(
            "A PROMOTION.md has appeared for this story, so only the owner's post tool posts it."
                .into(),
        );
    }
    text?;
    shown_handle
        .filter(|h| !h.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "No Bluesky account is set up.".into())
}

/// The handle the Keychain or environment gives at sending time must be the one the
/// confirm step showed.
pub fn same_account(shown: &str, current: &str) -> Result<(), String> {
    if crate::bluesky::normalize_handle(shown) == crate::bluesky::normalize_handle(current) {
        Ok(())
    } else {
        Err(format!(
            "The account changed to @{current} after the confirm step showed @{shown}. Nothing was sent; check and try again."
        ))
    }
}

// ---------- the built-in poster ----------

/// What is known about an earlier post of this item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Previous {
    /// Posted: "url date".
    Posted(String),
    /// A post whose outcome is unknown, at this time.
    Unknown(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendStep {
    /// Already posted (the value says where and when): asks once more first.
    Again(String),
    /// An earlier post may have gone out: asks once more first.
    MaybeAgain(String),
    /// "Post as @handle?" with the final text, image and alt text.
    Confirm,
    Sending,
    Done {
        url: String,
    },
    /// Certainly not posted, and why.
    Failed(String),
    /// May have been posted: the request went out and its result is unknown.
    MayHavePosted(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendState {
    pub item: ItemId,
    pub step: SendStep,
}

impl SendState {
    /// The first step: an extra question when the item was posted, or may have
    /// been, before.
    pub fn start(item: ItemId, previous: Option<Previous>) -> Self {
        let step = match previous {
            None => SendStep::Confirm,
            Some(Previous::Posted(last)) => SendStep::Again(last),
            Some(Previous::Unknown(at)) => SendStep::MaybeAgain(at),
        };
        Self { item, step }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendOutcome {
    Posted { url: String },
    NotPosted(String),
    MayHavePosted(String),
}

impl SendOutcome {
    /// From the client's result: an ambiguous error is never "not posted".
    pub fn of(result: Result<String, crate::bluesky::PostError>) -> Self {
        match result {
            Ok(url) => Self::Posted { url },
            Err(error) if error.may_have_posted() => Self::MayHavePosted(error.to_string()),
            Err(error) => Self::NotPosted(error.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendEvent {
    /// "Post again…" on the extra question.
    PostAgain,
    /// "Post now", with [`send_check`]'s verdict.
    PostNow {
        item: ItemId,
        check: Result<String, String>,
    },
    Finished {
        item: ItemId,
        outcome: SendOutcome,
    },
    /// "Try again" after a result.
    Retry,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SendEffect {
    /// Send the post as this handle.
    Send { handle: String },
}

pub fn send_step(
    state: Option<SendState>,
    event: SendEvent,
) -> (Option<SendState>, Option<SendEffect>) {
    use SendStep::*;
    let at = |item: &ItemId, step| {
        Some(SendState {
            item: item.clone(),
            step,
        })
    };
    match (state, event) {
        // A result always lands, even if the panel moved on.
        (_, SendEvent::Finished { item, outcome }) => {
            let step = match outcome {
                SendOutcome::Posted { url } => Done { url },
                SendOutcome::NotPosted(why) => Failed(why),
                SendOutcome::MayHavePosted(why) => MayHavePosted(why),
            };
            (at(&item, step), None)
        }
        (Some(s), SendEvent::Cancel) if s.step == Sending => (Some(s), None),
        (_, SendEvent::Cancel) => (None, None),
        (Some(s), SendEvent::PostAgain) if matches!(s.step, Again(_) | MaybeAgain(_)) => {
            (at(&s.item, Confirm), None)
        }
        (Some(s), SendEvent::PostNow { item, check }) if s.step == Confirm && s.item == item => {
            match check {
                Ok(handle) => (at(&item, Sending), Some(SendEffect::Send { handle })),
                Err(why) => (at(&item, Failed(why)), None),
            }
        }
        (Some(s), SendEvent::Retry) => match &s.step {
            Failed(_) => (at(&s.item, Confirm), None),
            // It may be out already: ask again first.
            MayHavePosted(why) => (at(&s.item, MaybeAgain(why.clone())), None),
            _ => (Some(s), None),
        },
        (state, _) => (state, None),
    }
}

/// The heading for a step's result, so that the wording is tested too.
pub fn send_heading(step: &SendStep) -> Option<&'static str> {
    match step {
        SendStep::Done { .. } => Some("Posted"),
        SendStep::Failed(_) => Some("Not posted"),
        SendStep::MayHavePosted(_) => Some("May have been posted — check your Bluesky profile"),
        _ => None,
    }
}

// ---------- the owner's post tool ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolStep {
    Checking,
    Checked(Report, Gates),
    /// The output was not a report: its first lines.
    Unreadable(String),
    /// "Post via post tool?" with the tool's own payload.
    Confirm(Report),
    /// The dry run again, just before `--post`, compared with this report.
    Rechecking(Report),
    Posting,
    Finished(ToolOutcome),
    /// Stopped before `--post`: nothing was posted.
    Aborted(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRun {
    pub item: ItemId,
    pub channel: Channel,
    pub step: ToolStep,
}

impl ToolRun {
    pub fn busy(&self) -> bool {
        matches!(
            self.step,
            ToolStep::Checking | ToolStep::Rechecking(_) | ToolStep::Posting
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolEvent {
    /// The first dry run finished.
    Checked(ToolStep),
    /// "Post via post tool…". `blocked` is an earlier unknown or unrecorded post.
    ConfirmRequested {
        blocked: Option<String>,
    },
    /// "Post now" on the confirm step.
    PostNow {
        blocked: Option<String>,
        read_only: bool,
    },
    /// The dry run just before posting.
    Rechecked(Result<(Report, Gates), String>),
    Posted(ToolOutcome),
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolEffect {
    /// Run the dry run again.
    Recheck,
    /// Run the tool with `--post`.
    Post,
}

pub fn tool_step(run: Option<ToolRun>, event: ToolEvent) -> (Option<ToolRun>, Option<ToolEffect>) {
    use ToolStep::*;
    let Some(mut run) = run else {
        return (None, None);
    };
    let effect = match (&run.step, event) {
        (Checking, ToolEvent::Checked(step)) => {
            run.step = step;
            None
        }
        (Checked(report, gates), ToolEvent::ConfirmRequested { blocked }) if gates.clear() => {
            run.step = match blocked {
                Some(why) => Aborted(why),
                None => Confirm(report.clone()),
            };
            None
        }
        (Confirm(report), ToolEvent::PostNow { blocked, read_only }) => {
            if read_only {
                run.step = Aborted("A scripted launch does not post.".into());
                None
            } else if let Some(why) = blocked {
                run.step = Aborted(why);
                None
            } else {
                run.step = Rechecking(report.clone());
                Some(ToolEffect::Recheck)
            }
        }
        (Rechecking(seen), ToolEvent::Rechecked(result)) => match recheck_verdict(seen, result) {
            Ok(()) => {
                run.step = Posting;
                Some(ToolEffect::Post)
            }
            Err(why) => {
                run.step = Aborted(why);
                None
            }
        },
        (Posting, ToolEvent::Posted(outcome)) => {
            run.step = Finished(outcome);
            None
        }
        (_, ToolEvent::Cancel) if !run.busy() => return (None, None),
        _ => None,
    };
    (Some(run), effect)
}

/// The fresh dry run must show what the user confirmed: same pack hash, same payload,
/// every gate still clear.
fn recheck_verdict(seen: &Report, result: Result<(Report, Gates), String>) -> Result<(), String> {
    let (fresh, gates) = result
        .map_err(|e| format!("The check before posting failed, so nothing was posted: {e}"))?;
    if fresh.hash != seen.hash || fresh.payload != seen.payload {
        return Err(format!(
            "The copy changed after you confirmed it (pack hash {} → {}), so nothing was posted. Check it again.",
            seen.hash, fresh.hash
        ));
    }
    if !gates.clear() {
        return Err(format!(
            "A gate no longer clears, so nothing was posted: {}",
            gates.reasons.join("; ")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bluesky::PostError;
    use crate::factory::{MineGroup, MineKind};
    use serde_json::json;

    fn story(promotion_file: bool) -> MineItem {
        MineItem {
            kind: MineKind::Story,
            slug: "ice".into(),
            title: "Ice".into(),
            short: "ice".into(),
            desc: String::new(),
            stage: None,
            group: MineGroup::Fine,
            reason: String::new(),
            live_at: None,
            url: Some("https://datahub.io/blog/ice".into()),
            updated: None,
            promotion: None,
            promotion_file,
            chart: None,
            broken: false,
            repo: false,
        }
    }

    fn ice() -> ItemId {
        ItemId::Mine(MineKind::Story, "ice".into())
    }

    fn all_steps() -> Vec<SendStep> {
        vec![
            SendStep::Again("u 2026-11-29".into()),
            SendStep::MaybeAgain("2026-11-29".into()),
            SendStep::Confirm,
            SendStep::Sending,
            SendStep::Done { url: "u".into() },
            SendStep::Failed("x".into()),
            SendStep::MayHavePosted("x".into()),
        ]
    }

    fn all_events(item: &ItemId) -> Vec<SendEvent> {
        vec![
            SendEvent::PostAgain,
            SendEvent::PostNow {
                item: item.clone(),
                check: Ok("me.test".into()),
            },
            SendEvent::PostNow {
                item: ItemId::Found(99),
                check: Ok("me.test".into()),
            },
            SendEvent::PostNow {
                item: item.clone(),
                check: Err("no".into()),
            },
            SendEvent::Finished {
                item: item.clone(),
                outcome: SendOutcome::Posted { url: "u".into() },
            },
            SendEvent::Retry,
            SendEvent::Cancel,
        ]
    }

    #[test]
    fn only_post_now_on_the_confirm_step_sends() {
        let item = ItemId::Found(1);
        for step in all_steps() {
            for event in all_events(&item) {
                let state = Some(SendState {
                    item: item.clone(),
                    step: step.clone(),
                });
                let sends_now = step == SendStep::Confirm
                    && matches!(&event, SendEvent::PostNow { item: i, check: Ok(_) } if *i == item);
                let (next, effect) = send_step(state, event.clone());
                assert_eq!(effect.is_some(), sends_now, "{step:?} + {event:?}");
                if sends_now {
                    assert_eq!(next.unwrap().step, SendStep::Sending);
                    assert_eq!(
                        effect,
                        Some(SendEffect::Send {
                            handle: "me.test".into()
                        })
                    );
                }
            }
        }
        // With no confirm step on screen, nothing sends either.
        for event in all_events(&item) {
            assert_eq!(send_step(None, event).1, None);
        }
    }

    #[test]
    fn a_post_on_its_way_cannot_be_cancelled_or_sent_twice() {
        let sending = Some(SendState {
            item: ItemId::Found(1),
            step: SendStep::Sending,
        });
        let (kept, _) = send_step(sending.clone(), SendEvent::Cancel);
        assert_eq!(kept, sending);
    }

    #[test]
    fn a_second_post_always_asks_again_first() {
        let item = ItemId::Found(1);
        let post_now = || SendEvent::PostNow {
            item: ItemId::Found(1),
            check: Ok("me.test".into()),
        };
        for previous in [
            Previous::Posted("https://bsky.app/x 2026-11-29".into()),
            Previous::Unknown("2026-11-29T10:00:00Z".into()),
        ] {
            let state = SendState::start(item.clone(), Some(previous));
            assert_ne!(state.step, SendStep::Confirm);
            // "Post now" cannot skip the question.
            let (state, effect) = send_step(Some(state), post_now());
            assert_eq!(effect, None);
            let (state, _) = send_step(state, SendEvent::PostAgain);
            assert_eq!(state.as_ref().unwrap().step, SendStep::Confirm);
            assert!(send_step(state, post_now()).1.is_some());
        }
        // After an unknown outcome, "Try again" asks again too.
        let unknown = Some(SendState {
            item: item.clone(),
            step: SendStep::MayHavePosted("timeout".into()),
        });
        let (state, effect) = send_step(unknown, SendEvent::Retry);
        assert_eq!(effect, None);
        assert_eq!(state.unwrap().step, SendStep::MaybeAgain("timeout".into()));
        // A certain failure goes back to the confirm step, which still needs "Post now".
        let failed = Some(SendState {
            item,
            step: SendStep::Failed("refused".into()),
        });
        assert_eq!(
            send_step(failed, SendEvent::Retry).0.unwrap().step,
            SendStep::Confirm
        );
    }

    #[test]
    fn an_ambiguous_failure_never_reads_as_not_posted() {
        let outcome = SendOutcome::of(Err(PostError::Uncertain("timeout".into())));
        assert!(matches!(outcome, SendOutcome::MayHavePosted(_)));
        let (state, _) = send_step(
            Some(SendState {
                item: ItemId::Found(1),
                step: SendStep::Sending,
            }),
            SendEvent::Finished {
                item: ItemId::Found(1),
                outcome,
            },
        );
        let step = state.unwrap().step;
        let heading = send_heading(&step).unwrap();
        assert!(heading.starts_with("May have been posted"), "{heading}");
        assert_ne!(heading, "Not posted");
        // Refusals before the post are plain failures.
        let refused = SendOutcome::of(Err(PostError::Refused {
            step: "login",
            status: 401,
            message: "bad".into(),
        }));
        assert!(matches!(refused, SendOutcome::NotPosted(_)));
    }

    #[test]
    fn a_result_lands_even_after_the_panel_moved_on() {
        let (state, _) = send_step(
            None,
            SendEvent::Finished {
                item: ItemId::Found(3),
                outcome: SendOutcome::MayHavePosted("lost reply".into()),
            },
        );
        assert_eq!(
            state,
            Some(SendState {
                item: ItemId::Found(3),
                step: SendStep::MayHavePosted("lost reply".into()),
            })
        );
    }

    #[test]
    fn a_promotion_file_blocks_the_built_in_poster_however_it_reads() {
        // Unparsable (no promotion) and empty-sections files both set the flag.
        assert!(builtin_poster_allowed(&ice(), Some(&story(true))).is_err());
        assert!(builtin_poster_allowed(&ice(), Some(&story(false))).is_ok());
        let mut empty = story(false);
        empty.promotion = Some(
            crate::factory::parse_promotion(
                "---\ntitle: Ice\nurl: https://datahub.io/blog/ice\n---\n\nNotes only.\n",
                std::path::Path::new("/f/releases/ice"),
            )
            .unwrap(),
        );
        assert!(empty.promotion.as_ref().unwrap().channels.is_empty());
        assert!(builtin_poster_allowed(&ice(), Some(&empty)).is_err());
        assert!(builtin_poster_allowed(&ice(), None).is_err());
        assert!(builtin_poster_allowed(&ItemId::Found(1), None).is_ok());
    }

    #[test]
    fn a_reload_during_the_confirm_step_stops_the_post() {
        let item = story(false);
        let ok = |mine: &MineItem, fresh: bool| {
            send_check(&ice(), Some(mine), fresh, Some("me.test"), Ok(()), false)
        };
        let confirm = SendState::start(ice(), None);
        assert_eq!(ok(&item, false), Ok("me.test".into()));
        // Factory was read again while the confirm step was open: PROMOTION.md now exists.
        let reloaded = story(true);
        let (state, effect) = send_step(
            Some(confirm.clone()),
            SendEvent::PostNow {
                item: ice(),
                check: ok(&reloaded, false),
            },
        );
        assert_eq!(effect, None);
        assert!(
            matches!(state.unwrap().step, SendStep::Failed(why) if why.contains("PROMOTION.md"))
        );
        // Not reloaded yet, but the file is on disk now: the fresh look stops it too.
        let (state, effect) = send_step(
            Some(confirm),
            SendEvent::PostNow {
                item: ice(),
                check: ok(&item, true),
            },
        );
        assert_eq!(effect, None);
        assert!(
            matches!(state.unwrap().step, SendStep::Failed(why) if why.contains("PROMOTION.md"))
        );
    }

    #[test]
    fn send_check_refuses_scripted_launches_bad_text_and_no_account() {
        let found = ItemId::Found(1);
        assert!(send_check(&found, None, false, Some("a.test"), Ok(()), true).is_err());
        assert_eq!(
            send_check(
                &found,
                None,
                false,
                Some("a.test"),
                Err("too long".into()),
                false
            ),
            Err("too long".into())
        );
        assert!(send_check(&found, None, false, None, Ok(()), false).is_err());
        assert_eq!(same_account("@A.test", "a.test"), Ok(()));
        assert!(
            same_account("a.test", "b.test")
                .unwrap_err()
                .contains("Nothing was sent")
        );
    }

    // ---------- the post tool ----------

    fn report(hash: &str, text: &str) -> Report {
        Report {
            channel: "bluesky".into(),
            mode: "automated".into(),
            hash: hash.into(),
            approval: "approved".into(),
            payload: json!({"channel": "bluesky", "text": text}),
            ..Report::default()
        }
    }

    fn clear() -> Gates {
        Gates { reasons: vec![] }
    }

    fn run(step: ToolStep) -> Option<ToolRun> {
        Some(ToolRun {
            item: ice(),
            channel: Channel::Bluesky,
            step,
        })
    }

    fn post_now() -> ToolEvent {
        ToolEvent::PostNow {
            blocked: None,
            read_only: false,
        }
    }

    #[test]
    fn the_tool_posts_only_after_confirm_and_a_matching_recheck() {
        let seen = report("abc", "Ice is low.");
        let (state, effect) = tool_step(
            run(ToolStep::Checked(seen.clone(), clear())),
            ToolEvent::ConfirmRequested { blocked: None },
        );
        assert_eq!(effect, None);
        assert_eq!(
            state.as_ref().unwrap().step,
            ToolStep::Confirm(seen.clone())
        );
        // "Post now" re-runs the dry run first; it does not post.
        let (state, effect) = tool_step(state, post_now());
        assert_eq!(effect, Some(ToolEffect::Recheck));
        let (state, effect) = tool_step(state, ToolEvent::Rechecked(Ok((seen.clone(), clear()))));
        assert_eq!(effect, Some(ToolEffect::Post));
        assert_eq!(state.as_ref().unwrap().step, ToolStep::Posting);
        let outcome = ToolOutcome::Posted { url: "u".into() };
        let (state, effect) = tool_step(state, ToolEvent::Posted(outcome.clone()));
        assert_eq!(effect, None);
        assert_eq!(state.unwrap().step, ToolStep::Finished(outcome));
    }

    #[test]
    fn no_other_step_or_event_runs_post() {
        let seen = report("abc", "t");
        let steps = [
            ToolStep::Checking,
            ToolStep::Checked(seen.clone(), clear()),
            ToolStep::Unreadable("x".into()),
            ToolStep::Confirm(seen.clone()),
            ToolStep::Posting,
            ToolStep::Finished(ToolOutcome::NotPosted { reason: "r".into() }),
            ToolStep::Aborted("a".into()),
        ];
        let events = [
            ToolEvent::Checked(ToolStep::Checked(seen.clone(), clear())),
            ToolEvent::ConfirmRequested { blocked: None },
            post_now(),
            ToolEvent::Rechecked(Ok((seen.clone(), clear()))),
            ToolEvent::Posted(ToolOutcome::Posted { url: "u".into() }),
            ToolEvent::Cancel,
        ];
        for step in &steps {
            for event in &events {
                let (_, effect) = tool_step(run(step.clone()), event.clone());
                assert_ne!(effect, Some(ToolEffect::Post), "{step:?} + {event:?}");
            }
        }
    }

    #[test]
    fn a_changed_pack_or_gate_aborts_before_posting() {
        let seen = report("abc", "Ice is low.");
        for fresh in [
            Ok((report("def", "Ice is low."), clear())),
            Ok((report("abc", "Ice is lower."), clear())),
            Ok((
                seen.clone(),
                Gates {
                    reasons: vec!["Kill switch is on".into()],
                },
            )),
            Err("timed out".into()),
        ] {
            let (state, effect) = tool_step(
                run(ToolStep::Rechecking(seen.clone())),
                ToolEvent::Rechecked(fresh),
            );
            assert_eq!(effect, None);
            let ToolStep::Aborted(why) = state.unwrap().step else {
                panic!("not aborted");
            };
            assert!(why.contains("nothing was posted"), "{why}");
        }
    }

    #[test]
    fn an_unknown_earlier_post_or_a_scripted_launch_blocks_the_tool() {
        let seen = report("abc", "t");
        let (state, _) = tool_step(
            run(ToolStep::Checked(seen.clone(), clear())),
            ToolEvent::ConfirmRequested {
                blocked: Some("may have posted".into()),
            },
        );
        assert_eq!(
            state.unwrap().step,
            ToolStep::Aborted("may have posted".into())
        );
        for event in [
            ToolEvent::PostNow {
                blocked: Some("unrecorded".into()),
                read_only: false,
            },
            ToolEvent::PostNow {
                blocked: None,
                read_only: true,
            },
        ] {
            let (state, effect) = tool_step(run(ToolStep::Confirm(seen.clone())), event);
            assert_eq!(effect, None);
            assert!(matches!(state.unwrap().step, ToolStep::Aborted(_)));
        }
        // A run in progress cannot be cancelled away.
        assert!(
            tool_step(run(ToolStep::Posting), ToolEvent::Cancel)
                .0
                .is_some()
        );
        assert!(
            tool_step(run(ToolStep::Confirm(seen)), ToolEvent::Cancel)
                .0
                .is_none()
        );
    }
}
