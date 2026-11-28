//! The 56 px top bar (brand, search, view switch, Open file) and the tally line.

use super::style::*;
use super::{DeckEvent, DeckView, FocusSearch, ViewMode};
use gpui::{prelude::*, *};

const BAR_HEIGHT: f32 = 56.;
/// Room for the macOS traffic lights, which `main.rs` places at (15, 20).
const TRAFFIC_LIGHT_INSET: f32 = if cfg!(target_os = "macos") { 84. } else { 16. };
const SEARCH_HINT: &str = "Search everything, or paste a link to capture it";

pub(super) fn bar(view: &DeckView, window: &mut Window, cx: &mut Context<DeckView>) -> Div {
    div()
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
        .child(switch(view.state.mode, cx))
        .child(
            plain_button("deck-open-file", "Open file")
                .child(key_hint("⌘O"))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(DeckEvent::OpenFile))),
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

/// A placeholder until the search package: it takes focus (⌘K) and shows the hint.
fn search(view: &DeckView, window: &mut Window, cx: &mut Context<DeckView>) -> impl IntoElement {
    let on = view.search_focus.is_focused(window);
    div()
        .id("deck-search")
        .key_context("DeckSearch")
        .track_focus(&view.search_focus)
        .flex_1()
        .min_w_0()
        .h(px(36.))
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(12.))
        .border_1()
        .rounded(px(RADIUS))
        .bg(rgb(if on { PAPER } else { WASH }))
        .border_color(rgb(if on { INK } else { RULE }))
        .font_family(MONO)
        .text_size(px(14.))
        .text_color(rgb(DIM))
        .cursor_text()
        .on_click(cx.listener(|this, _, window, cx| this.focus_search(&FocusSearch, window, cx)))
        .child(div().flex_1().min_w_0().truncate().child(SEARCH_HINT))
        .child(key_hint("⌘K"))
}

/// List / Wall / Triage (`.seg`): ink border, the current view filled with ink.
fn switch(current: ViewMode, cx: &mut Context<DeckView>) -> impl IntoElement {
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
                .child(
                    div()
                        .font_family(MONO)
                        .font_weight(FontWeight::NORMAL)
                        .text_size(px(11.))
                        .opacity(0.6)
                        .child(mode.key_hint()),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx)))
        }))
}

/// One line of counts (`.tally`): numerals 20 px medium, labels 13 px mono.
pub(super) fn tally(view: &DeckView) -> impl IntoElement {
    let t = view.tally();
    div()
        .flex_none()
        .h(px(48.))
        .flex()
        .items_end()
        .gap(px(26.))
        .px(px(20.))
        .pb(px(7.))
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(MONO)
        .text_size(px(13.))
        .text_color(rgb(MID))
        .child(count(t.stories, "stories", false))
        .child(count(t.live, "live", false))
        .child(copy_ready(t.copy_ready, t.posted))
        .child(count(t.review, "in review", false))
        .child(div().flex_1())
        .child(count(t.repos, "repos", false))
        .child(count(t.broken, "return 404 on DataHub", true))
        .child(count(t.found, "found", false))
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
