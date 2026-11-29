//! The 56 px top bar (brand, search, view switch, Open file) and the tally line.

use super::state::{self, MineRow};
use super::style::*;
use super::{DeckEvent, DeckView, FocusSearch, ViewMode};
use gpui::{prelude::*, *};

const BAR_HEIGHT: f32 = 56.;
/// Room for the macOS traffic lights, which `main.rs` places at (15, 20).
const TRAFFIC_LIGHT_INSET: f32 = if cfg!(target_os = "macos") { 84. } else { 16. };

pub(super) fn bar(
    view: &DeckView,
    window: &mut Window,
    cx: &mut Context<DeckView>,
) -> Stateful<Div> {
    div()
        .id("deck-top-bar")
        // macOS leaves title-bar double-click to the app: follow the system
        // setting (zoom, minimise or nothing). The controls stop propagation, so
        // this only fires on the brand and the bar's empty space.
        .on_click(|event: &ClickEvent, window, _| {
            if event.click_count() == 2 {
                window.titlebar_double_click();
            }
        })
        .flex_none()
        .h(px(BAR_HEIGHT))
        .flex()
        .items_center()
        .gap(px(16.))
        .pl(px(TRAFFIC_LIGHT_INSET))
        .pr(px(16.))
        .border_b_1()
        .border_color(rgb(INK))
        .child(brand())
        .child(search(view, window, cx))
        // In a narrow window the key hints go, so the search field keeps its room.
        .child(switch(view.state.mode, !view.is_narrow(), cx))
        .child(
            plain_button("deck-open-file", "Open file")
                .when(!view.is_narrow(), |s| s.child(key_hint("⌘O")))
                .on_click(cx.listener(|_, _, _, cx| {
                    cx.stop_propagation();
                    cx.emit(DeckEvent::OpenFile)
                })),
        )
}

/// The brand doubles as the window's drag handle.
fn brand() -> impl IntoElement {
    div()
        .id("deck-drag-region")
        .window_control_area(WindowControlArea::Drag)
        .flex_none()
        .h_full()
        .flex()
        .items_center()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(14.))
        .child("DataDeck")
}

/// The search field (`DeckSearch`): ⌘K focuses it, typing filters both columns,
/// Esc clears, Enter or Down moves to the results, and a single link is captured.
fn search(view: &DeckView, window: &mut Window, cx: &mut Context<DeckView>) -> impl IntoElement {
    let on = view.search.read(cx).is_focused(window);
    let typed = !view.state.query.is_empty();
    div()
        .id("deck-search")
        .key_context("DeckSearch")
        .flex_1()
        .min_w_0()
        .h(px(36.))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .border_1()
        .rounded(px(RADIUS))
        .bg(rgb(if on || typed { PAPER } else { WASH }))
        .border_color(rgb(if on || typed { INK } else { RULE }))
        .font_family(MONO)
        .cursor_text()
        .on_click(cx.listener(|this, _, window, cx| {
            cx.stop_propagation();
            this.focus_search(&FocusSearch, window, cx)
        }))
        .child(div().flex_1().min_w_0().child(view.search.clone()))
        .child(key_hint(if typed { "esc" } else { "⌘K" }))
}

/// List / Wall / Triage (`.seg`): ink border, the current view filled with ink.
fn switch(current: ViewMode, hints: bool, cx: &mut Context<DeckView>) -> impl IntoElement {
    div()
        .flex_none()
        .flex()
        .border_1()
        .border_color(rgb(INK))
        .font_family(SANS)
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(13.))
        .children(ViewMode::ALL.into_iter().enumerate().map(|(index, mode)| {
            let on = mode == current;
            div()
                .id(mode.as_str())
                .flex()
                .items_center()
                .gap(px(7.))
                .px(px(12.))
                .py(px(7.))
                .line_height(px(17.))
                .cursor_pointer()
                .when(index > 0, |s| s.border_l_1().border_color(rgb(INK)))
                .bg(rgb(if on { INK } else { PAPER }))
                .text_color(rgb(if on { PAPER } else { MID }))
                .child(mode.label())
                .when(hints, |s| {
                    s.child(
                        div()
                            .font_family(MONO)
                            .font_weight(FontWeight::NORMAL)
                            .text_size(px(11.))
                            .opacity(0.6)
                            .child(mode.key_hint()),
                    )
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.set_mode(mode, cx)
                }))
        }))
}

/// One line of counts (`.tally`): numerals 20 px medium, labels 13 px mono. While
/// searching it becomes the results line, or says what Enter will capture.
pub(super) fn tally(view: &DeckView, cx: &mut Context<DeckView>) -> AnyElement {
    if let Some(link) = view.search_link() {
        return capture_line(&link.url, cx).into_any_element();
    }
    if view.query().is_active() {
        return results(view).into_any_element();
    }
    let t = view.tally();
    let (narrow, very_narrow) = (view.is_narrow(), view.is_very_narrow());
    line()
        .child(count(t.stories, "stories", false))
        .child(count(t.live, "live", false))
        .child(copy_ready(t.copy_ready, t.posted))
        .child(count(t.review, "in review", false))
        .child(div().flex_1())
        .when(!very_narrow, |s| s.child(count(t.repos, "repos", false)))
        .child(count(
            t.broken,
            if narrow {
                "return 404"
            } else {
                "return 404 on DataHub"
            },
            true,
        ))
        .when(!very_narrow, |s| s.child(count(t.found, "found", false)))
        .into_any_element()
}

fn line() -> Div {
    div()
        .flex_none()
        .h(px(48.))
        .flex()
        .items_end()
        .gap(px(26.))
        .px(px(20.))
        .pb(px(7.))
        .overflow_hidden()
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(MONO)
        .text_size(px(13.))
        .text_color(rgb(MID))
}

/// "5 results for “co2” · 3 mine · 2 found", then the filter words.
fn results(view: &DeckView) -> Div {
    let mine = view
        .mine_rows()
        .iter()
        .filter(|r| matches!(r, MineRow::Item(_)))
        .count();
    let found = view.visible_found().len();
    line()
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(8.))
                .child(numeral(mine + found, INK))
                .child(label_text(
                    &format!("results for “{}”", view.state.query.trim()),
                    MID,
                )),
        )
        .child(count(mine, "mine", false))
        .child(count(found, "found", false))
        .child(div().flex_1())
        .when(!view.is_narrow(), |s| {
            s.child(
                div()
                    .flex()
                    .items_end()
                    .gap(px(8.))
                    .child(label_text("narrow with", DIM))
                    .child(label_text("mine: found: is:review is:unposted is:404", INK)),
            )
        })
}

/// "↵ Capture datahub.io/core/gold-prices": what Enter does with a link.
fn capture_line(url: &str, cx: &mut Context<DeckView>) -> Stateful<Div> {
    let link = state::bare_url(url);
    line()
        .id("deck-capture-hint")
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(8.))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(20.))
                        .line_height(px(24.))
                        .text_color(rgb(ACC))
                        .child("↵"),
                )
                .child(label_text("Capture", ACC))
                .child(
                    div()
                        .min_w_0()
                        .map(one_line)
                        .line_height(px(18.))
                        .text_color(rgb(INK))
                        .child(link),
                ),
        )
        .child(div().flex_1())
        .child(label_text("press Enter to save this link to Found", DIM))
        .on_click(cx.listener(|this, _, _, cx| {
            if let Some(link) = this.search_link() {
                this.search
                    .update(cx, |f, cx| f.set_text(String::new(), cx));
                cx.emit(DeckEvent::Capture(link));
            }
        }))
}

fn count(value: usize, label: &str, hot: bool) -> Div {
    let colour = if hot { ACC } else { INK };
    div()
        .flex()
        .items_end()
        .gap(px(8.))
        .child(numeral(value, colour))
        .child(label_text(label, if hot { ACC } else { MID }))
}

/// "10 with copy ready, 0 posted": the whole phrase takes the accent.
fn copy_ready(ready: usize, posted: usize) -> Div {
    div()
        .flex()
        .items_end()
        .gap(px(8.))
        .child(numeral(ready, ACC))
        .child(label_text("with copy ready,", ACC))
        .child(numeral(posted, ACC))
        .child(label_text("posted", ACC))
}

fn numeral(value: usize, colour: u32) -> Div {
    div()
        .text_size(px(20.))
        .line_height(px(24.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(colour))
        .child(value.to_string())
}

fn label_text(text: &str, colour: u32) -> Div {
    div()
        .line_height(px(18.))
        .text_color(rgb(colour))
        .child(text.to_owned())
}
