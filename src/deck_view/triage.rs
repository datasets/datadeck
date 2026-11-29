//! Triage view (⌘3): one live story with copy ready at a time. The chart on the
//! left; on the right the caption for the first channel not yet posted (X unless it
//! is done), count, channels and the actions. Enter opens that channel's compose
//! page with the caption filled in (or copies it), C copies it, → skips, ← goes back.
//! Nothing is recorded: skips last for this session only.

use super::DeckView;
use super::list::{pipe, pipe_marks};
use super::post::{caption_box, channel_list, meta_line};
use super::state::{ItemId, bare_url, triage_label, triage_position};
use super::style::*;
use super::thumbs::{NEXT_THUMB, TRIAGE_THUMB, fit_inside, png_size};
use crate::factory::{Channel, MineItem, age_label};
use gpui::{prelude::*, *};

const CHART_W: f32 = 700.;
const NEXT_H: f32 = 58.;
/// Top bar, tally and strip above the body.
const CHROME_H: f32 = 56. + 48. + 34.;

pub(super) fn render(
    view: &DeckView,
    window: &mut Window,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let queue = view.triage_queue();
    let total = triage_position(&view.factory.items, &[]).1;
    let body = match queue.first() {
        Some(&current) => {
            let size = window.viewport_size();
            let height = f32::from(size.height) - CHROME_H - NEXT_H;
            // 700 px, less in a narrow window so the copy keeps its room.
            let width = CHART_W.min(f32::from(size.width) * 0.55);
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .child(chart(view, &view.factory.items[current], width, height))
                        .child(side(view, &view.factory.items[current], cx)),
                )
                .child(next_up(view, &queue[1..]))
                .into_any_element()
        }
        None if view.loading => quiet("Reading Factory…".into()).into_any_element(),
        None if total == 0 => quiet("Nothing is waiting to be posted.".into())
            .child(div().text_color(rgb(DIM)).child(if view.factory.missing {
                format!("No Factory directory at {}.", view.factory_dir.display())
            } else {
                "Live stories with copy ready in PROMOTION.md appear here.".into()
            }))
            .into_any_element(),
        None => finished(view.state.triage_skipped.len()).into_any_element(),
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(top_strip(view))
        .child(body)
        .into_any_element()
}

/// "To post 1 of 9", the other queues as plain counts, then the keys.
fn top_strip(view: &DeckView) -> Div {
    let (k, _) = triage_position(&view.factory.items, &view.state.triage_skipped);
    // The tally's numbers, so the strip and the line above it agree (the queue is
    // the tally's "with copy ready" group).
    let tally = view.tally();
    strip()
        .child(strip_tab(
            "deck-triage-to-post",
            "To post",
            triage_label(k, tally.copy_ready),
            true,
        ))
        .child(format!("In review {}", tally.review))
        .child(format!("404 pages {}", tally.broken))
        .child(div().flex_1())
        .when(!view.is_narrow(), |s| {
            s.child(hint("↵", primary_hint(view)))
                .child(hint("c", "copy"))
                .child(hint("→", "skip"))
                .child(hint("←", "back"))
                .child(hint("esc", "list"))
        })
}

/// What Enter does for the story on screen.
fn primary_hint(view: &DeckView) -> &'static str {
    let channel = view
        .triage_current()
        .and_then(|id| view.triage_channel(&id));
    match channel {
        Some(Channel::X) | None => "open in X",
        Some(Channel::Bluesky) => "open in Bluesky",
        Some(_) => "copy",
    }
}

fn quiet(text: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .px(px(20.))
        .py(px(16.))
        .font_family(MONO)
        .text_size(px(12.))
        .text_color(rgb(MID))
        .child(text)
}

/// The end of the queue: how many were skipped, and the ways on.
fn finished(skipped: usize) -> Div {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .font_family(SANS)
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(14.))
                .child(format!(
                    "Nothing left to post. {skipped} skipped this session."
                )),
        )
        .child(
            div()
                .flex()
                .gap(px(18.))
                .font_family(MONO)
                .text_size(px(11.5))
                .text_color(rgb(MID))
                .child(hint("→", "start again"))
                .child(hint("←", "back"))
                .child(hint("⌘1", "list")),
        )
}

/// The chart whole, centred in a 700 px column with 24 px padding.
fn chart(view: &DeckView, item: &MineItem, width: f32, height: f32) -> Div {
    let bounds = ((width - 48.).max(60.), (height - 48.).max(100.));
    let image = item
        .chart
        .as_ref()
        .and_then(|path| view.thumbnail(path, TRIAGE_THUMB))
        .map(|image| {
            let (w, h) = png_size(image.bytes())
                .map(|size| fit_inside(size, bounds))
                .unwrap_or(bounds);
            div()
                .w(px(w))
                .h(px(h))
                .child(img(image).size_full().object_fit(ObjectFit::Contain))
        });
    div()
        .w(px(width))
        .flex_none()
        .h_full()
        .p(px(24.))
        .border_r_1()
        .border_color(rgb(RULE))
        .flex()
        .items_center()
        .justify_center()
        .children(image)
        .when(item.chart.is_none(), |s| {
            s.font_family(MONO)
                .text_size(px(12.))
                .text_color(rgb(DIM))
                .child("No chart for this story yet.")
        })
}

fn side(view: &DeckView, item: &MineItem, cx: &mut Context<DeckView>) -> Div {
    let id = ItemId::of(item);
    let draft = view.draft(&id);
    // The first channel not yet posted (X unless it is done).
    let copy = draft
        .as_ref()
        .zip(view.triage_channel(&id))
        .and_then(|(d, channel)| d.channel(channel))
        .cloned();
    let url = view.page_url(&id);
    let age = item
        .updated
        .map(|d| format!("live {}", age_label(d, view.today)));
    let mut side = div()
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pt(px(18.))
        .px(px(20.))
        .pb(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .whitespace_nowrap()
                .font_family(MONO)
                .text_size(px(11.5))
                .line_height(px(16.))
                .text_color(rgb(MID))
                .child(pipe(pipe_marks(item)))
                .child("story")
                .children(age)
                .children(url.map(|url| {
                    let open = url.clone();
                    div()
                        .id("deck-triage-url")
                        .min_w_0()
                        .overflow_hidden()
                        .cursor_pointer()
                        .hover(|s| s.text_color(rgb(INK)))
                        .child(format!("{} ↗", bare_url(&url)))
                        .on_click(move |_, _, cx| cx.open_url(&open))
                })),
        )
        .child(
            div()
                .font_family(SANS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(21.))
                .line_height(px(25.6))
                .child(if item.title.is_empty() {
                    item.short.clone()
                } else {
                    item.title.clone()
                }),
        );
    if let (Some(draft), Some(copy)) = (draft, copy) {
        side = side
            .child(caption_box(&copy.text))
            .child(meta_line(view, &id, &draft, &copy))
            .child(channel_list(&draft, None, cx))
            .children(super::tool::render(view, &id, copy.id, cx))
            .child(div().flex_1())
            .child(actions(view, &id, &copy.text, copy.id, cx));
    }
    side
}

/// "Open in X ↗ ↵" (wide, accent), "Copy text c", "Skip →".
fn actions(
    view: &DeckView,
    id: &ItemId,
    text: &str,
    channel: Channel,
    cx: &mut Context<DeckView>,
) -> Div {
    let label = view.primary_for(id, channel, text).label();
    let (open_id, copy_id) = (id.clone(), id.clone());
    div()
        .flex_none()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            accent_button("deck-triage-primary", label)
                .flex_1()
                .h(px(38.))
                .justify_center()
                .child(key_note("↵"))
                .on_click(cx.listener(move |this, _, _, cx| this.primary(&open_id, channel, cx))),
        )
        .child(
            plain_button("deck-triage-copy", "Copy text")
                .h(px(38.))
                .child(key_hint("c"))
                .on_click(cx.listener(move |this, _, _, cx| this.copy_text(&copy_id, channel, cx))),
        )
        .when(view.tool_applies(id, channel), |s| {
            let check_id = id.clone();
            s.child(
                plain_button("deck-triage-check-tool", "Check with post tool")
                    .h(px(38.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.check_with_tool(&check_id, channel, cx)
                    })),
            )
        })
        .child(
            plain_button("deck-triage-skip", "Skip")
                .h(px(38.))
                .child(key_hint("→"))
                .on_click(cx.listener(|this, _, _, cx| this.triage_skip(cx))),
        )
}

fn key_note(key: &'static str) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(11.))
        .opacity(0.8)
        .child(key)
}

/// "Next up" and the next six stories, each a small chart and its short title.
fn next_up(view: &DeckView, rest: &[usize]) -> Div {
    div()
        .flex_none()
        .h(px(NEXT_H))
        .flex()
        .items_center()
        .border_t_1()
        .border_color(rgb(INK))
        .child(
            div()
                .flex_none()
                .pl(px(20.))
                .pr(px(16.))
                .font_family(MONO)
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(11.))
                .text_color(rgb(MID))
                .child("Next up"),
        )
        .children(rest.iter().take(6).map(|&i| {
            let item = &view.factory.items[i];
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .items_center()
                .gap(px(10.))
                .px(px(12.))
                .border_l_1()
                .border_color(rgb(RULE))
                .child(
                    div()
                        .w(px(44.))
                        .h(px(32.))
                        .flex_none()
                        .border_1()
                        .border_color(rgb(RULE))
                        .bg(rgb(WASH))
                        .children(
                            item.chart
                                .as_ref()
                                .and_then(|p| view.thumbnail(p, NEXT_THUMB))
                                .map(|image| img(image).size_full().object_fit(ObjectFit::Cover)),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .map(one_line)
                        .font_family(SANS)
                        .text_size(px(12.))
                        .line_height(px(15.))
                        .text_color(rgb(MID))
                        .child(item.short.clone()),
                )
        }))
        // Empty slots keep the six columns when fewer stories are left.
        .children(
            (rest.len().min(6)..6)
                .filter(|_| !rest.is_empty())
                .map(|_| div().flex_1().h_full().border_l_1().border_color(rgb(RULE))),
        )
        .when(rest.is_empty(), |s| {
            s.child(
                div()
                    .px(px(12.))
                    .font_family(MONO)
                    .text_size(px(11.5))
                    .text_color(rgb(DIM))
                    .child("this is the last one"),
            )
        })
}
