//! The capture panel: one Found item in the List's right column (or beside the Wall
//! and Triage), with its note editor focused so the user can type or dictate while
//! the title, thumbnail and data files arrive. The note is the Library's own editor,
//! so it saves to the same Markdown file with the same conflict handling.

use super::state::{bare_url, file_name};
use super::style::*;
use super::{DeckEvent, DeckView, list::status_label};
use crate::library_view::{FoundItem, FoundStatus};
use gpui::{prelude::*, *};

pub(super) fn render(view: &DeckView, _: &mut Window, cx: &mut Context<DeckView>) -> AnyElement {
    let Some(item) = view.state.capture.and_then(|id| view.found_item(id)) else {
        return div().into_any_element();
    };
    let editor = view.library.read(cx).note_editor(item.id);
    div()
        .size_full()
        .min_w_0()
        .flex()
        .flex_col()
        .child(header(item, cx))
        .child(
            div()
                .id("deck-capture-body")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(px(20.))
                .pt(px(12.))
                .pb(px(20.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(thumbnail(item))
                .child(
                    div()
                        .font_family(SANS)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(18.))
                        .line_height(px(24.))
                        .child(item.title.clone()),
                )
                .child(page_link(item))
                .children(status(item, cx))
                .children(files(item, cx))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(small_label("Note"))
                        .child(match editor {
                            Some(editor) => editor.into_any_element(),
                            None => div()
                                .font_family(MONO)
                                .text_size(px(12.))
                                .text_color(rgb(DIM))
                                .child("Opening the note…")
                                .into_any_element(),
                        }),
                )
                .child(footer(item, cx)),
        )
        .into_any_element()
}

/// "Found · datahub.io" with the Esc hint, which also closes the panel.
fn header(item: &FoundItem, cx: &mut Context<DeckView>) -> Div {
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
                .flex_none()
                .font_family(SANS)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(15.))
                .line_height(px(20.))
                .child("Found"),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(MONO)
                .text_size(px(12.))
                .line_height(px(18.))
                .text_color(rgb(DIM))
                .child(format!("· {}", item.host)),
        )
        .child(
            div()
                .id("deck-capture-close")
                .flex_none()
                .cursor_pointer()
                .child(key_hint("esc"))
                .on_click(cx.listener(|this, _, window, cx| this.close_capture(window, cx))),
        )
}

/// The page's preview, whole (contain) on white inside a rule.
fn thumbnail(item: &FoundItem) -> Option<Div> {
    let frame = div()
        .w_full()
        .h(px(180.))
        .flex_none()
        .border_1()
        .border_color(rgb(RULE))
        .bg(rgb(PAPER))
        .overflow_hidden();
    match (item.thumbnail.clone(), item.status) {
        (Some(image), _) => {
            Some(frame.child(img(image).size_full().object_fit(ObjectFit::Contain)))
        }
        (None, FoundStatus::Fetching) => Some(
            frame
                .bg(rgb(WASH))
                .flex()
                .items_center()
                .justify_center()
                .font_family(MONO)
                .text_size(px(12.))
                .text_color(rgb(DIM))
                .child("fetching a preview…"),
        ),
        (None, _) => None,
    }
}

fn page_link(item: &FoundItem) -> Stateful<Div> {
    let url = item.url.clone();
    div()
        .id("deck-capture-url")
        .cursor_pointer()
        .font_family(MONO)
        .text_size(px(12.))
        .line_height(px(17.))
        .text_color(rgb(MID))
        .hover(|s| s.text_color(rgb(INK)).underline())
        .child(format!("{} ↗", bare_url(&item.url)))
        .on_click(move |_, _, cx| cx.open_url(&url))
}

/// Says plainly that the page is still being read, or that it could not be.
fn status(item: &FoundItem, cx: &mut Context<DeckView>) -> Option<Div> {
    let line = div()
        .flex()
        .flex_wrap()
        .gap_x(px(10.))
        .font_family(MONO)
        .text_size(px(12.))
        .line_height(px(17.));
    match item.status {
        FoundStatus::Ready => None,
        FoundStatus::Fetching => Some(
            line.children(status_label(item.status)).child(
                div()
                    .text_color(rgb(DIM))
                    .child("title, preview and data files"),
            ),
        ),
        FoundStatus::Unavailable => {
            let id = item.id;
            Some(
                line.child(
                    div()
                        .text_color(rgb(MID))
                        .child("Could not read this page. The link and your note are saved."),
                )
                .child(
                    div()
                        .id("deck-capture-retry")
                        .flex_none()
                        .cursor_pointer()
                        .text_color(rgb(INK))
                        .underline()
                        .child("Retry")
                        .on_click(cx.listener(move |this, _, _, cx| this.retry_details(id, cx))),
                ),
            )
        }
    }
}

/// Data files as underlined mono rows; each opens in the viewer.
fn files(item: &FoundItem, cx: &mut Context<DeckView>) -> Option<Div> {
    if item.files.is_empty() {
        return None;
    }
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(small_label(if item.files.len() == 1 {
                "Data file"
            } else {
                "Data files"
            }))
            .children(item.files.iter().enumerate().map(|(i, file)| {
                let source = file.clone();
                div()
                    .id(("deck-capture-file", i))
                    .flex()
                    .gap(px(10.))
                    .cursor_pointer()
                    .font_family(MONO)
                    .text_size(px(12.))
                    .line_height(px(18.))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(INK))
                            .underline()
                            .child(file_name(file).to_owned()),
                    )
                    .child(div().flex_none().text_color(rgb(DIM)).child("preview →"))
                    .hover(|s| s.bg(rgb(WASH)))
                    .on_click(
                        cx.listener(move |_, _, _, cx| {
                            cx.emit(DeckEvent::OpenData(source.clone()))
                        }),
                    )
            })),
    )
}

fn footer(item: &FoundItem, cx: &mut Context<DeckView>) -> Div {
    let url = item.url.clone();
    let id = item.id;
    div()
        .pt(px(4.))
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(
            plain_button("deck-capture-open", "Open page ↗")
                .on_click(move |_, _, cx| cx.open_url(&url)),
        )
        .child(
            plain_button("deck-capture-markdown", "Open Markdown file")
                .on_click(cx.listener(move |this, _, _, cx| this.open_markdown(id, cx))),
        )
}

fn small_label(text: &'static str) -> Div {
    div()
        .font_family(MONO)
        .font_weight(FontWeight::MEDIUM)
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(rgb(MID))
        .child(text)
}
