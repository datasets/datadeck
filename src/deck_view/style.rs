//! Colours, type and small shared elements for the Deck, from `docs/mockups/chosen.html`.

use gpui::{prelude::*, *};

pub const PAPER: u32 = 0xffffff;
pub const INK: u32 = 0x141414;
pub const MID: u32 = 0x5c5c58;
pub const DIM: u32 = 0x9a9a94;
pub const RULE: u32 = 0xe7e6e1;
pub const WASH: u32 = 0xf6f5f1;
/// Accent text and marks on white.
pub const ACC: u32 = 0xea580c;
/// Accent fills, with ink text.
pub const ACC_FILL: u32 = 0xfb923c;
/// The selected row.
pub const ACC_WASH: u32 = 0xfff7ed;

pub const SANS: &str = "IBM Plex Sans";
pub const MONO: &str = crate::MONO;

/// Square-ish corners: the mockup uses 2 px on fields, buttons and key hints.
pub const RADIUS: f32 = 2.;

/// A key hint chip such as `⌘K` (`.key`).
pub fn key_hint(label: &'static str) -> Div {
    div()
        .flex_none()
        .px(px(5.))
        .py(px(1.))
        .border_1()
        .border_color(rgb(RULE))
        .rounded(px(RADIUS))
        .bg(rgb(PAPER))
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(rgb(MID))
        .child(label)
}

/// A plain button (`.btn`): white, rule border, Plex Sans 500 13 px, 32 px high.
pub fn plain_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    button_frame(id, label)
        .bg(rgb(PAPER))
        .border_color(rgb(RULE))
        .text_color(rgb(INK))
        .hover(|s| s.bg(rgb(WASH)))
}

/// The primary action (`.btn.acc`): accent fill with ink text.
pub fn accent_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    button_frame(id, label)
        .bg(rgb(ACC_FILL))
        .border_color(rgb(ACC_FILL))
        .text_color(rgb(INK))
        .hover(|s| s.bg(rgb(0xf97316)))
}

fn button_frame(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .h(px(32.))
        .px(px(12.))
        .flex()
        .items_center()
        .gap(px(8.))
        .border_1()
        .rounded(px(RADIUS))
        .cursor_pointer()
        .font_family(SANS)
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(13.))
        .child(label)
}

/// A view heading with one line of detail, for views still to be built.
pub fn placeholder(title: &'static str, detail: String) -> Div {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .font_family(SANS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(16.))
                .child(title),
        )
        .child(
            div()
                .font_family(MONO)
                .text_size(px(12.))
                .text_color(rgb(MID))
                .child(detail),
        )
}

/// One line of text cut with an ellipsis. GPUI 0.2.2's `truncate()` keeps the first
/// (unconstrained) measurement in flex rows; a one-line clamp re-measures at the
/// final width, so the ellipsis lands where the text is cut.
pub fn one_line<E: Styled>(element: E) -> E {
    element.overflow_hidden().text_ellipsis().line_clamp(1)
}

/// The 34 px strip under the tally (`.strip`): view tabs on the left, a note or key
/// hints on the right. Mono 11.5 px.
pub fn strip() -> Div {
    div()
        .flex_none()
        .h(px(34.))
        .flex()
        .items_center()
        .gap(px(18.))
        .px(px(20.))
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(MONO)
        .text_size(px(11.5))
        .text_color(rgb(MID))
        .whitespace_nowrap()
}

/// One strip tab: "All charts 15". The active tab is ink with a 2 px accent
/// underline drawn as a child.
pub fn strip_tab(id: &'static str, label: &'static str, count: usize, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .h_full()
        .flex()
        .items_center()
        .gap(px(7.))
        .text_color(rgb(if on { INK } else { MID }))
        .child(
            div()
                .when(on, |s| s.font_weight(FontWeight::MEDIUM))
                .child(label),
        )
        .child(count.to_string())
        .when(on, |s| {
            s.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(2.))
                    .bg(rgb(ACC_FILL)),
            )
        })
}
