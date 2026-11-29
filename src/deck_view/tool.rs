//! "Check with post tool" for Factory stories: the owner's `post.mjs` dry run for one
//! channel, shown compactly in the Post panel and Triage, and, when every gate
//! clears, "Post via post tool…" with a confirm step that shows the tool's own
//! payload. "Post now" runs the dry run again and runs `--post` only when the pack
//! hash and payload are what the user saw. The steps are the pure machine in
//! `flow.rs`. The tool posts and writes `posted:` into `PROMOTION.md`; the Deck then
//! reads Factory again. A run that may have posted, or posted without recording it,
//! is logged in `posts.jsonl` and blocks that story and channel until cleared.

use super::DeckView;
use super::flow::{self, ToolEffect, ToolEvent, ToolRun, ToolStep};
use super::state::ItemId;
use super::style::*;
use crate::bluesky::record::{self, PostRecord, Status};
use crate::factory::Channel;
use crate::post_tool::{self, Gates, Report, ToolConfig, ToolOutcome};
use gpui::{prelude::*, *};
use std::path::Path;

/// Why a dry run gave no report.
enum DryRunError {
    /// The output was not a report: its first lines.
    Unreadable(String),
    Failed(String),
}

/// `post.mjs <PROMOTION.md> --channel <id> --json` (blocking): the report for the
/// channel and its gates.
fn dry_run(
    config: &ToolConfig,
    promotion: &Path,
    channel: Channel,
) -> Result<(Report, Gates), DryRunError> {
    let argv = post_tool::check_argv(config, promotion, channel);
    let output = post_tool::run(&argv, post_tool::CHECK_TIMEOUT)
        .map_err(|e| DryRunError::Failed(e.to_string()))?;
    let reports = post_tool::parse_report(&output.stdout).map_err(|lines| {
        DryRunError::Unreadable(if output.stdout.trim().is_empty() {
            post_tool::cap(&post_tool::scrub(output.stderr.trim()), 800)
        } else {
            post_tool::scrub(&lines)
        })
    })?;
    let report = reports
        .into_iter()
        .find(|r| r.channel == channel.id())
        .ok_or_else(|| DryRunError::Failed("The report has no entry for this channel.".into()))?;
    let gates = post_tool::gates(&report, config, config.kill_switch().exists());
    Ok((report, gates))
}

impl DeckView {
    /// The story's `PROMOTION.md`, when the tool can post `channel` for it.
    fn tool_promotion(&self, id: &ItemId, channel: Channel) -> Option<std::path::PathBuf> {
        let config = self.tool_config.as_ref()?;
        let promo = self.mine_item(id)?.promotion.as_ref()?;
        (config.posts(channel) && promo.channels.iter().any(|c| c.id == channel))
            .then(|| promo.path.clone())
    }

    /// Whether "Check with post tool" is offered for this story and channel.
    pub fn tool_applies(&self, id: &ItemId, channel: Channel) -> bool {
        self.tool_promotion(id, channel).is_some()
    }

    pub fn tool_run(&self, id: &ItemId, channel: Channel) -> Option<&ToolRun> {
        self.tool
            .as_ref()
            .filter(|run| run.item == *id && run.channel == channel)
    }

    /// An earlier run that may have posted, or posted without recording it.
    fn tool_blocker(&self, id: &ItemId, channel: Channel) -> Option<&PostRecord> {
        record::blocking(&self.posts, &id.key(), channel.id())
    }

    fn blocked_reason(&self, id: &ItemId, channel: Channel) -> Option<String> {
        self.tool_blocker(id, channel).map(|r| {
            format!(
                "An earlier post-tool run ({}) {}, so the Deck will not post this story to {} until you clear it.",
                r.time,
                if r.status == Status::PostedUnrecorded {
                    "posted without recording it in PROMOTION.md"
                } else {
                    "may have posted"
                },
                channel.label()
            )
        })
    }

    /// The dry run said every gate clears: the primary action posts via the tool.
    pub fn tool_clears(&self, id: &ItemId, channel: Channel) -> bool {
        matches!(
            self.tool_run(id, channel).map(|r| &r.step),
            Some(ToolStep::Checked(_, gates)) if gates.clear()
        ) && self.tool_blocker(id, channel).is_none()
    }

    fn tool_busy(&self) -> bool {
        self.tool.as_ref().is_some_and(ToolRun::busy)
    }

    fn tool_event(&mut self, event: ToolEvent, cx: &mut Context<Self>) -> Option<ToolEffect> {
        let (next, effect) = flow::tool_step(self.tool.take(), event);
        self.tool = next;
        cx.notify();
        effect
    }

    /// Runs the dry run on the background executor (it reads the story link once).
    pub fn check_with_tool(&mut self, id: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        let (Some(config), Some(promotion)) =
            (self.tool_config.clone(), self.tool_promotion(id, channel))
        else {
            return;
        };
        if self.tool_busy() {
            return;
        }
        self.tool = Some(ToolRun {
            item: id.clone(),
            channel,
            step: ToolStep::Checking,
        });
        let job = cx.background_executor().spawn(async move {
            match dry_run(&config, &promotion, channel) {
                Ok((report, gates)) => ToolStep::Checked(report, gates),
                Err(DryRunError::Unreadable(raw) | DryRunError::Failed(raw)) => {
                    ToolStep::Unreadable(raw)
                }
            }
        });
        self.tool_task = Some(cx.spawn(async move |this, cx| {
            let step = job.await;
            this.update(cx, |this, cx| {
                this.tool_event(ToolEvent::Checked(step), cx);
            })
            .ok();
        }));
        cx.notify();
    }

    /// "Post via post tool…": the confirm step. Nothing runs before "Post now".
    pub fn confirm_tool_post(&mut self, cx: &mut Context<Self>) {
        let blocked = self
            .tool
            .as_ref()
            .and_then(|run| self.blocked_reason(&run.item, run.channel));
        self.tool_event(ToolEvent::ConfirmRequested { blocked }, cx);
    }

    /// Esc on the post tool's confirm step goes back to the dry run's result.
    pub fn cancel_tool_confirm(&mut self, cx: &mut Context<Self>) -> bool {
        if matches!(
            self.tool.as_ref().map(|r| &r.step),
            Some(ToolStep::Confirm(_))
        ) {
            self.tool_event(ToolEvent::Cancel, cx);
            return true;
        }
        false
    }

    fn cancel_tool(&mut self, cx: &mut Context<Self>) {
        self.tool_event(ToolEvent::Cancel, cx);
    }

    /// "Post now": the dry run again; only when it matches does `--post` run.
    fn tool_post(&mut self, cx: &mut Context<Self>) {
        let Some((item, channel)) = self.tool.as_ref().map(|r| (r.item.clone(), r.channel)) else {
            return;
        };
        let blocked = self.blocked_reason(&item, channel);
        let event = ToolEvent::PostNow {
            blocked,
            read_only: crate::preferences_read_only(),
        };
        if self.tool_event(event, cx) == Some(ToolEffect::Recheck) {
            self.tool_recheck(&item, channel, cx);
        }
    }

    fn abort_tool(&mut self, why: &str, cx: &mut Context<Self>) {
        if let Some(run) = self.tool.as_mut() {
            run.step = ToolStep::Aborted(why.into());
            cx.notify();
        }
    }

    fn tool_recheck(&mut self, item: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        let (Some(config), Some(promotion)) =
            (self.tool_config.clone(), self.tool_promotion(item, channel))
        else {
            return self.abort_tool(
                "The story's PROMOTION.md is gone, so nothing was posted.",
                cx,
            );
        };
        let job = cx.background_executor().spawn(async move {
            dry_run(&config, &promotion, channel).map_err(|e| match e {
                DryRunError::Unreadable(raw) | DryRunError::Failed(raw) => raw,
            })
        });
        let item = item.clone();
        self.tool_task = Some(cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                if this.tool_event(ToolEvent::Rechecked(result), cx) == Some(ToolEffect::Post) {
                    this.tool_run_post(&item, channel, cx);
                }
            })
            .ok();
        }));
    }

    /// `dotenvx run --quiet --strict -f <env> -- node <tool> <PROMOTION.md> --channel
    /// <id> --post`. The tool applies every gate again before it sends.
    fn tool_run_post(&mut self, item: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        let argv = self
            .tool_config
            .as_ref()
            .zip(self.tool_promotion(item, channel))
            .and_then(|(config, promotion)| post_tool::post_argv(config, &promotion, channel));
        let Some(argv) = argv else {
            return self.abort_tool(
                "The post tool cannot run (no dotenvx or no PROMOTION.md), so nothing was posted.",
                cx,
            );
        };
        let key = item.key();
        let job = cx.background_executor().spawn(async move {
            let result = post_tool::run(&argv, post_tool::POST_TIMEOUT);
            let outcome = post_tool::classify_post(channel, &result);
            let Some(status) = outcome.blocking_status() else {
                return (outcome, None, Ok(()));
            };
            let url = match &outcome {
                ToolOutcome::PostedUnrecorded { url: Some(url), .. } => url.clone(),
                _ => String::new(),
            };
            let entry = PostRecord {
                item: key,
                channel: channel.id().into(),
                url,
                time: crate::bluesky::now(),
                handle: "post tool".into(),
                status,
            };
            let recorded = match record::path() {
                Some(path) => record::append(&path, &entry),
                None => Err("there is no configuration directory".into()),
            };
            (outcome, Some(entry), recorded)
        });
        self.tool_task = Some(cx.spawn(async move |this, cx| {
            let (outcome, entry, recorded) = job.await;
            this.update(cx, |this, cx| {
                let unrecorded = recorded
                    .err()
                    .map(|e| format!(" It could not be logged in posts.jsonl ({e}): do not post it again."))
                    .unwrap_or_default();
                this.notice = Some(match &outcome {
                    ToolOutcome::Posted { url } => {
                        format!("Posted to {} via the post tool: {url}", channel.label())
                    }
                    ToolOutcome::PostedUnrecorded { .. } => format!(
                        "Posted to {} via the post tool, but not recorded in PROMOTION.md.{unrecorded}",
                        channel.label()
                    ),
                    ToolOutcome::MayHavePosted { .. } => format!(
                        "The post tool may have posted to {}: check it before anything else.{unrecorded}",
                        channel.label()
                    ),
                    ToolOutcome::NotPosted { .. } => {
                        format!("The post tool did not post to {}.", channel.label())
                    }
                });
                if let Some(entry) = entry {
                    this.posts.push(entry);
                }
                this.tool_event(ToolEvent::Posted(outcome), cx);
                // The tool writes `posted:`; read Factory again to show it.
                this.load_factory(cx);
            })
            .ok();
        }));
    }

    /// "I have checked: clear": a `cleared` line in `posts.jsonl` lifts the block.
    fn clear_tool_block(&mut self, id: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        if crate::preferences_read_only() {
            self.notice = Some("A scripted launch does not change posts.jsonl.".into());
            return cx.notify();
        }
        let entry = PostRecord {
            item: id.key(),
            channel: channel.id().into(),
            url: String::new(),
            time: crate::bluesky::now(),
            handle: "post tool".into(),
            status: Status::Cleared,
        };
        let line = entry.clone();
        let job = cx.background_executor().spawn(async move {
            record::path()
                .ok_or_else(|| "there is no configuration directory".to_owned())
                .and_then(|path| record::append(&path, &line))
        });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            this.update(cx, |this, cx| {
                match result {
                    Ok(()) => this.posts.push(entry),
                    Err(e) => this.notice = Some(format!("Could not clear it: {e}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

/// The dry run's result, the confirm step or the tool's outcome, and any block from
/// an earlier run, for the Post panel and Triage. `None` when there is nothing to
/// show for this story and channel.
pub(super) fn render(
    view: &DeckView,
    id: &ItemId,
    channel: Channel,
    cx: &mut Context<DeckView>,
) -> Option<Div> {
    let run = view.tool_run(id, channel);
    let blocker = view.tool_blocker(id, channel).cloned();
    if run.is_none() && blocker.is_none() {
        return None;
    }
    let block = div()
        .flex_none()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pt(px(10.))
        .border_t_1()
        .border_color(rgb(RULE));
    let block = match blocker {
        Some(r) => block.child(blocked_box(id, channel, &r, cx)),
        None => block,
    };
    let Some(run) = run else {
        return Some(block);
    };
    Some(match &run.step {
        ToolStep::Checking => block.child(title("Checking with the post tool…")),
        ToolStep::Checked(report, gates) => {
            let checks = if report.errors.is_empty() {
                "checks pass"
            } else {
                "checks fail"
            };
            let block = block
                .child(title(&format!("Post tool · {checks}")))
                .child(mono(hash_line(report)));
            let block = if gates.clear() {
                block.child(line(
                    "Every gate clears. The tool checks its credentials when it posts.",
                    INK,
                ))
            } else {
                block.child(line("Not posting:", INK)).children(
                    gates
                        .reasons
                        .iter()
                        .flat_map(|reason| sentences(reason))
                        .map(|sentence| line(&sentence, MID)),
                )
            };
            block.children(
                report
                    .warnings
                    .iter()
                    .map(|w| line(&format!("warning: {w}"), DIM)),
            )
        }
        ToolStep::Unreadable(raw) => block
            .child(title("The post tool's output could not be read"))
            .child(mono(raw.clone())),
        ToolStep::Confirm(report) => {
            let caption = view
                .draft(id)
                .and_then(|d| d.channel(channel).map(|c| c.text.clone()));
            let differs = post_tool::payload_text(&report.payload)
                .zip(caption.as_deref())
                .is_some_and(|(tool, deck)| tool.trim() != deck.trim());
            block
                .child(title(&format!(
                    "Post to {} as the DataHub account via the post tool? It will write the post URL into PROMOTION.md.",
                    channel.label()
                )))
                .child(line("The tool will post exactly this:", INK))
                .children(
                    post_tool::payload_lines(&report.payload)
                        .into_iter()
                        .map(|(label, value)| payload_row(label, value)),
                )
                .child(mono(hash_line(report)))
                .children(differs.then(|| {
                    line(
                        "The caption above differs from the tool's text (Factory changed since it was read); the tool's text is what goes out.",
                        ACC,
                    )
                }))
                .child(line(
                    "Post now checks again first and stops if the copy changed.",
                    DIM,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.))
                        .pt(px(4.))
                        .child(
                            accent_button("deck-tool-post-now", "Post now")
                                .on_click(cx.listener(|this, _, _, cx| this.tool_post(cx))),
                        )
                        .child(
                            plain_button("deck-tool-cancel", "Cancel")
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_tool(cx))),
                        ),
                )
        }
        ToolStep::Rechecking(_) => block.child(title("Checking again before posting…")),
        ToolStep::Posting => block.child(title("Posting via the post tool…")),
        ToolStep::Finished(outcome) => match outcome {
            ToolOutcome::Posted { url } => block
                .child(title(&format!(
                    "Posted to {} via the post tool",
                    channel.label()
                )))
                .child(mono(url.clone())),
            ToolOutcome::PostedUnrecorded { detail, .. } => block
                .child(title(
                    "Posted, but the tool could not record it in PROMOTION.md",
                ))
                .child(mono(detail.clone())),
            ToolOutcome::MayHavePosted { detail } => block
                .child(title(&format!(
                    "May have posted: check {} before anything else",
                    channel.label()
                )))
                .child(mono(detail.clone())),
            ToolOutcome::NotPosted { reason } => block
                .child(title("The post tool did not post"))
                .child(mono(reason.clone())),
        },
        ToolStep::Aborted(why) => block.child(title("Not posted")).child(line(why, MID)),
    })
}

/// What is known about an earlier run that blocks this story and channel, and the
/// button that clears it.
fn blocked_box(id: &ItemId, channel: Channel, r: &PostRecord, cx: &mut Context<DeckView>) -> Div {
    let unrecorded = r.status == Status::PostedUnrecorded;
    let (head, body) = if unrecorded {
        (
            format!(
                "Posted to {} ({}), not recorded in PROMOTION.md",
                channel.label(),
                r.time
            ),
            format!(
                "Record it with the tool's --mark-posted{}, then clear this. Until then the Deck will not post this story to {}.",
                if r.url.is_empty() {
                    " and the post's URL".to_owned()
                } else {
                    format!(" {}", r.url)
                },
                channel.label()
            ),
        )
    } else {
        (
            format!(
                "The post tool may have posted to {} ({})",
                channel.label(),
                r.time
            ),
            format!(
                "Its result is unknown. Look for the post on {}; if it is there, record it with the tool's --mark-posted. Until you clear this, the Deck will not post this story to {}.",
                channel.label(),
                channel.label()
            ),
        )
    };
    let clear_id = id.clone();
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(title(&head))
        .child(line(&body, MID))
        .child(div().flex().pt(px(2.)).child(
            plain_button("deck-tool-clear", "I have checked: clear").on_click(
                cx.listener(move |this, _, _, cx| this.clear_tool_block(&clear_id, channel, cx)),
            ),
        ))
}

fn hash_line(report: &Report) -> String {
    format!(
        "hash {} · approval {} · fact check {}{}",
        report.hash,
        or_none(&report.approval),
        or_none(&report.factcheck),
        report
            .length
            .zip(report.limit)
            .map(|(n, l)| format!(" · {n}/{l}"))
            .unwrap_or_default()
    )
}

fn payload_row(label: &str, value: String) -> Div {
    div()
        .flex()
        .gap(px(8.))
        .font_family(SANS)
        .text_size(px(12.5))
        .line_height(px(17.))
        .child(
            div()
                .flex_none()
                .w(px(78.))
                .text_color(rgb(DIM))
                .child(label.to_owned()),
        )
        .child(div().flex_1().min_w_0().text_color(rgb(INK)).child(value))
}

fn or_none(value: &str) -> &str {
    if value.is_empty() { "none" } else { value }
}

fn title(text: &str) -> Div {
    div()
        .font_family(SANS)
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(13.))
        .line_height(px(18.))
        .child(text.to_owned())
}

fn line(text: &str, colour: u32) -> Div {
    div()
        .font_family(SANS)
        .text_size(px(12.5))
        .line_height(px(17.))
        .text_color(rgb(colour))
        .child(text.to_owned())
}

fn mono(text: String) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(15.))
        .text_color(rgb(MID))
        .child(text)
}

/// A gate reason split into sentences, one line each, so a long reason from
/// the post tool stays readable in the narrow panel.
fn sentences(reason: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = reason.trim();
    while let Some(end) = rest.find(". ") {
        out.push(format!("· {}", &rest[..=end]));
        rest = rest[end + 2..].trim_start();
    }
    if !rest.is_empty() {
        out.push(format!("· {rest}"));
    }
    out
}

#[cfg(test)]
mod sentence_tests {
    #[test]
    fn reasons_split_into_one_line_per_sentence() {
        assert_eq!(
            super::sentences("Not cleared. Rufus can approve it. Or fact check"),
            vec![
                "· Not cleared.",
                "· Rufus can approve it.",
                "· Or fact check"
            ]
        );
        assert_eq!(super::sentences("One"), vec!["· One"]);
    }
}
