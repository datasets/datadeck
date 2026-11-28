//! Wall view (⌘2): every item with a chart, Mine and Found together, newest first,
//! as a contact sheet of equal cells divided by 1 px rules. The number of columns
//! follows the width (cells of at least 256 px); rows are a `uniform_list`.

use super::DeckView;
use super::list::{Mark, found_age, pipe, pipe_marks, posted_label, status_label};
use super::state::{ItemId, WallFilter, WallItem};
use super::style::*;
use super::thumbs::{WALL_THUMB, fit_inside, png_size};
use crate::factory::{MineItem, age_label};
use crate::library_view::FoundItem;
use gpui::{prelude::*, *};
use std::sync::Arc;

const CELL_W: f32 = 256.;
const CELL_H: f32 = 216.;
const IMAGE_H: f32 = 166.;
const PANEL_W: f32 = 420.;

pub(super) fn render(
    view: &DeckView,
    window: &mut Window,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let panel = view.state.post.is_some() || view.state.capture.is_some();
    let width = f32::from(window.viewport_size().width) - if panel { PANEL_W } else { 0. };
    let cols = ((width / CELL_W).floor() as usize).max(2);
    view.wall_cols.set(cols);
    let cell_w = width / cols as f32;
    let cells = view.wall_cells();
    let body = if cells.is_empty() {
        empty(view).into_any_element()
    } else {
        let rows = cells.len().div_ceil(cols);
        uniform_list(
            "deck-wall",
            rows,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let cells = this.wall_cells();
                range
                    .map(|row| {
                        let start = row * cols;
                        let end = (start + cols).min(cells.len());
                        div()
                            .h(px(CELL_H))
                            .flex()
                            .children(
                                cells[start..end]
                                    .iter()
                                    .map(|cell| render_cell(this, *cell, cell_w, cx)),
                            )
                            .into_any_element()
                    })
                    .collect()
            }),
        )
        .track_scroll(view.wall_scroll.clone())
        .flex_1()
        .min_h_0()
        .into_any_element()
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(filter_strip(view, cx))
        .child(body)
        .into_any_element()
}

/// "All charts 15 · Mine 9 · Found 6", then how many items stay in List.
fn filter_strip(view: &DeckView, cx: &mut Context<DeckView>) -> Div {
    let counts = view.wall_counts();
    let current = view.state.wall_filter;
    let tab = |id, label, count: usize, filter: WallFilter, cx: &mut Context<DeckView>| {
        strip_tab(id, label, count.to_string(), current == filter)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.set_wall_filter(filter, cx)))
    };
    let all = tab(
        "deck-wall-all",
        "All charts",
        counts.mine + counts.found,
        WallFilter::All,
        cx,
    );
    let mine = tab("deck-wall-mine", "Mine", counts.mine, WallFilter::Mine, cx);
    let found = tab(
        "deck-wall-found",
        "Found",
        counts.found,
        WallFilter::Found,
        cx,
    );
    let n = counts.imageless;
    strip()
        .child(all)
        .child(mine)
        .child(found)
        .child(div().flex_1())
        .when(n > 0, |s| {
            s.child(format!(
                "{n} {} no chart yet and {} in List",
                if n == 1 { "item has" } else { "items have" },
                if n == 1 { "stays" } else { "stay" }
            ))
        })
}

fn empty(view: &DeckView) -> Div {
    let text = if view.loading {
        "Reading Factory…".to_owned()
    } else if view.query().is_active() {
        format!("No charts match “{}”.", view.state.query.trim())
    } else {
        match view.state.wall_filter {
            WallFilter::Found => {
                "No captures with a preview yet. Paste a link with ⌘V to pin one here.".to_owned()
            }
            WallFilter::Mine => "Charts from your stories appear here.".to_owned(),
            WallFilter::All => "Charts from your stories and captures appear here.".to_owned(),
        }
    };
    div()
        .px(px(20.))
        .py(px(16.))
        .font_family(MONO)
        .text_size(px(12.))
        .text_color(rgb(MID))
        .child(text)
}

fn render_cell(
    view: &DeckView,
    cell: WallItem,
    width: f32,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let id = view.wall_id(cell);
    let selected = view.state.selected.as_ref() == Some(&id);
    let bounds = (width - 20., IMAGE_H - 14.);
    let (image, title, meta) = match cell {
        WallItem::Mine(i) => {
            let item = &view.factory.items[i];
            let image = item
                .chart
                .as_ref()
                .and_then(|path| view.thumbnail(path, WALL_THUMB))
                .map(|image| picture(image, bounds, false));
            (image, item.short.clone(), mine_meta(view, item))
        }
        WallItem::Found(i) => {
            let item = &view.found[i];
            // Still being captured: a ruled empty cell naming the host until the
            // preview arrives.
            let image = Some(match item.thumbnail.clone() {
                Some(image) => picture(image, bounds, true),
                None => pending(item, bounds),
            });
            (image, item.title.clone(), found_meta(view, item))
        }
    };
    let click_id = id.clone();
    div()
        .id(cell_key(&id))
        .relative()
        .w(px(width))
        .h(px(CELL_H))
        .flex_none()
        .flex()
        .flex_col()
        .border_r_1()
        .border_b_1()
        .border_color(rgb(RULE))
        .cursor_pointer()
        .when(selected, |s| s.bg(rgb(ACC_WASH)))
        .child(
            div()
                .flex_none()
                .h(px(IMAGE_H))
                .pt(px(10.))
                .px(px(10.))
                .pb(px(4.))
                .flex()
                .items_center()
                .justify_center()
                .children(image),
        )
        .child(
            div()
                .mx(px(12.))
                .w(px(width - 24.))
                .map(one_line)
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(12.5))
                .line_height(px(17.))
                .child(title),
        )
        .child(meta)
        .when(selected, |s| {
            s.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .border_2()
                    .border_color(rgb(ACC_FILL)),
            )
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            if event.click_count() >= 2 {
                this.open(&click_id, cx);
            } else {
                this.select(click_id.clone(), cx);
            }
        }))
        .into_any_element()
}

/// The image whole, centred in its area; captures get a 1 px rule around it.
fn picture(image: Arc<Image>, bounds: (f32, f32), framed: bool) -> Div {
    let (w, h) = png_size(image.bytes())
        .map(|size| fit_inside(size, bounds))
        .unwrap_or(bounds);
    div()
        .flex_none()
        .w(px(w))
        .h(px(h))
        .when(framed, |s| s.border_1().border_color(rgb(RULE)))
        .child(img(image).size_full().object_fit(ObjectFit::Contain))
}

fn pending(item: &FoundItem, bounds: (f32, f32)) -> Div {
    div()
        .w(px(bounds.0))
        .h(px(bounds.1))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(2.))
        .border_1()
        .border_color(rgb(RULE))
        .bg(rgb(WASH))
        .font_family(MONO)
        .text_size(px(11.))
        .text_color(rgb(DIM))
        .child(div().max_w_full().map(one_line).child(item.host.clone()))
        .children(status_label(item.status))
}

fn meta() -> Div {
    div()
        .px(px(12.))
        .pt(px(3.))
        .flex()
        .items_center()
        .gap(px(8.))
        .overflow_hidden()
        .whitespace_nowrap()
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(15.))
        .text_color(rgb(MID))
}

/// Stage squares, "0/6 posted" in the accent, age.
fn mine_meta(view: &DeckView, item: &MineItem) -> Div {
    let marks = pipe_marks(item);
    meta()
        .when(marks != [Mark::Blank; 3], |s| s.child(pipe(marks)))
        .children(
            posted_label(item).map(|p| div().text_color(rgb(ACC)).child(format!("{p} posted"))),
        )
        .children(item.updated.map(|d| age_label(d, view.today)))
}

/// "found datahub.io 4d".
fn found_meta(view: &DeckView, item: &FoundItem) -> Div {
    meta()
        .child("found")
        .child(div().min_w_0().map(one_line).child(item.host.clone()))
        .child(div().flex_none().child(found_age(view, item)))
}

fn cell_key(id: &ItemId) -> ElementId {
    ElementId::Name(match id {
        ItemId::Mine(kind, slug) => format!("deck-cell-{kind:?}-{slug}").into(),
        ItemId::Found(found) => format!("deck-cell-found-{found}").into(),
    })
}
