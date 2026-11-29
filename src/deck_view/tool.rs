//! "Check with post tool" for Factory stories: the owner's `post.mjs` dry run for one
//! channel, shown compactly in the Post panel and Triage, and, when every gate
//! clears, "Post via post tool…" with a confirm step. The tool posts and writes
//! `posted:` into `PROMOTION.md`; the Deck then reads Factory again.

use super::DeckView;
use super::state::ItemId;
use super::style::*;
use crate::factory::Channel;
use crate::post_tool::{self, Gates, Report};
use gpui::{prelude::*, *};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolStep {
    Checking,
    Checked(Report, Gates),
    /// The output was not a report: its first lines.
    Unreadable(String),
    Confirm(Report),
    Posting,
    Posted(String),
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRun {
    pub item: ItemId,
    pub channel: Channel,
    pub step: ToolStep,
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

    /// The dry run said every gate clears: the primary action posts via the tool.
    pub fn tool_clears(&self, id: &ItemId, channel: Channel) -> bool {
        matches!(
            self.tool_run(id, channel).map(|r| &r.step),
            Some(ToolStep::Checked(_, gates)) if gates.clear()
        )
    }

    fn tool_busy(&self) -> bool {
        matches!(
            self.tool.as_ref().map(|r| &r.step),
            Some(ToolStep::Checking | ToolStep::Posting)
        )
    }

    /// Runs `post.mjs <PROMOTION.md> --channel <id> --json` on the background
    /// executor (a dry run; it reads the story link once).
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
        let argv = post_tool::check_argv(&config, &promotion, channel);
        let job = cx.background_executor().spawn(async move {
            let output = post_tool::run(&argv, post_tool::CHECK_TIMEOUT)?;
            let reports = match post_tool::parse_report(&output.stdout) {
                Ok(reports) => reports,
                Err(lines) => {
                    let raw = if output.stdout.trim().is_empty() {
                        post_tool::cap(output.stderr.trim(), 800)
                    } else {
                        lines
                    };
                    return Ok(ToolStep::Unreadable(raw));
                }
            };
            let report = reports
                .into_iter()
                .find(|r| r.channel == channel.id())
                .ok_or("The report has no entry for this channel.")?;
            let gates = post_tool::gates(&report, &config, config.kill_switch().exists());
            Ok::<_, String>(ToolStep::Checked(report, gates))
        });
        self.tool_task = Some(cx.spawn(async move |this, cx| {
            let step = job.await.unwrap_or_else(ToolStep::Unreadable);
            this.update(cx, |this, cx| this.set_tool_step(step, cx))
                .ok();
        }));
        cx.notify();
    }

    fn set_tool_step(&mut self, step: ToolStep, cx: &mut Context<Self>) {
        if let Some(run) = self.tool.as_mut() {
            run.step = step;
            cx.notify();
        }
    }

    /// "Post via post tool…": the confirm step. Nothing runs before "Post now".
    pub fn confirm_tool_post(&mut self, cx: &mut Context<Self>) {
        if let Some(ToolRun {
            step: ToolStep::Checked(report, gates),
            ..
        }) = &self.tool
            && gates.clear()
        {
            let report = report.clone();
            self.set_tool_step(ToolStep::Confirm(report), cx);
        }
    }

    /// Esc on the post tool's confirm step goes back to the dry run's result.
    pub fn cancel_tool_confirm(&mut self, cx: &mut Context<Self>) -> bool {
        if matches!(
            self.tool.as_ref().map(|r| &r.step),
            Some(ToolStep::Confirm(_))
        ) {
            self.tool = None;
            cx.notify();
            return true;
        }
        false
    }

    fn cancel_tool(&mut self, cx: &mut Context<Self>) {
        if !self.tool_busy() {
            self.tool = None;
            cx.notify();
        }
    }

    /// "Post now": `dotenvx run --quiet --strict -f <env> -- node <tool> <PROMOTION.md>
    /// --channel <id> --post`. The tool applies every gate again before it sends.
    fn tool_post(&mut self, cx: &mut Context<Self>) {
        let Some(run) = self.tool.clone() else {
            return;
        };
        if !matches!(run.step, ToolStep::Confirm(_)) {
            return;
        }
        let (Some(config), Some(promotion)) = (
            self.tool_config.clone(),
            self.tool_promotion(&run.item, run.channel),
        ) else {
            return;
        };
        let Some(argv) = post_tool::post_argv(&config, &promotion, run.channel) else {
            return;
        };
        self.set_tool_step(ToolStep::Posting, cx);
        let job = cx
            .background_executor()
            .spawn(async move { post_tool::run(&argv, post_tool::POST_TIMEOUT) });
        self.tool_task = Some(cx.spawn(async move |this, cx| {
            let step = match job.await {
                Ok(output) if output.success => ToolStep::Posted(output.shown()),
                Ok(output) => ToolStep::Failed(output.shown()),
                Err(error) => ToolStep::Failed(error),
            };
            this.update(cx, |this, cx| {
                this.set_tool_step(step, cx);
                // The tool writes `posted:`; read Factory again to show it.
                this.load_factory(cx);
            })
            .ok();
        }));
    }
}

/// The dry run's result, the confirm step or the tool's output, for the Post panel
/// and Triage. `None` when the tool has not run for this story and channel.
pub(super) fn render(
    view: &DeckView,
    id: &ItemId,
    channel: Channel,
    cx: &mut Context<DeckView>,
) -> Option<Div> {
    let run = view.tool_run(id, channel)?;
    let block = div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(6.))
        .pt(px(10.))
        .border_t_1()
        .border_color(rgb(RULE));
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
                .child(mono(format!(
                    "hash {} · approval {} · fact check {}{}",
                    report.hash,
                    or_none(&report.approval),
                    or_none(&report.factcheck),
                    report
                        .length
                        .zip(report.limit)
                        .map(|(n, l)| format!(" · {n}/{l}"))
                        .unwrap_or_default()
                )));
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
                        .map(|reason| line(&format!("· {reason}"), MID)),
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
        ToolStep::Confirm(_) => block
            .child(title(&format!(
                "Post to {} as the DataHub account via the post tool? It will write the post URL into PROMOTION.md.",
                channel.label()
            )))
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
            ),
        ToolStep::Posting => block.child(title("Posting via the post tool…")),
        ToolStep::Posted(output) => block
            .child(title("The post tool finished"))
            .child(mono(output.clone())),
        ToolStep::Failed(output) => block
            .child(title("The post tool did not post"))
            .child(mono(output.clone())),
    })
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
