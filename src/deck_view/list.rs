//! List view (⌘1): one ledger of Mine (Factory stories and datasets, grouped by what
//! needs you) then Found (captures), filtered All / Mine / Found, beside the
//! selected item: its chart and draft posts, or the capture and its note. Every
//! row, heading or item, is 34 px.

use super::DeckView;
use super::state::{Filter, ItemId, ListRow, Query, file_name, group_cap};
use super::style::*;
use super::thumbs::ROW_THUMB;
use crate::factory::{MineGroup, MineItem, MineKind, Stage, age_label};
use crate::library_view::{FoundItem, FoundStatus};
use chrono::DateTime;
use gpui::{prelude::*, *};

const ROW: f32 = 34.;
const POSTED_W: f32 = 34.;
/// About the mockup's live-at (236); long addresses end in an ellipsis so the grey
/// subtitle keeps its room.
const LIVE_AT_W: f32 = 240.;
/// Matched words in titles and file names.
const MATCH_BG: u32 = 0xfed7aa;
const AGE_W: f32 = 30.;
/// Mine takes 1.72 parts of the width to Found's 1.
const MINE_GROW: f32 = 1.72;

pub(super) fn render(
    view: &DeckView,
    window: &mut Window,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let right = if let Some(panel) = view.accounts_panel(cx) {
        panel
    } else if view.state.post.is_some() {
        super::post::render(view, window, cx)
    } else if view.state.capture.is_some() {
        super::capture::render(view, window, cx)
    } else {
        div().into_any_element()
    };
    div()
        .size_full()
        .flex()
        .child(list_column(view, cx))
        .child(column().flex_1().child(right))
        .into_any_element()
}

fn column() -> Div {
    div().h_full().min_w_0().overflow_hidden().flex().flex_col()
}

/// "All 24 · Mine 15 · Found 9": the same filter as the Wall's (A, M, F).
fn filter_strip(view: &DeckView, cx: &mut Context<DeckView>) -> Div {
    let mine = view
        .mine_rows()
        .iter()
        .filter(|r| matches!(r, ListRow::Mine(_)))
        .count();
    let found = view.found_ids().len();
    let current = view.state.filter;
    let tab = |id, label, count: usize, filter: Filter, cx: &mut Context<DeckView>| {
        strip_tab(id, label, count.to_string(), current == filter)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
    };
    strip()
        .child(tab("deck-list-all", "All", mine + found, Filter::All, cx))
        .child(tab("deck-list-mine", "Mine", mine, Filter::Mine, cx))
        .child(tab("deck-list-found", "Found", found, Filter::Found, cx))
}

fn list_column(view: &DeckView, cx: &mut Context<DeckView>) -> Div {
    let mut col = column()
        .border_r_1()
        .border_color(rgb(RULE))
        .child(filter_strip(view, cx));
    col.style().flex_grow = Some(MINE_GROW);
    col.style().flex_shrink = Some(1.);
    col.style().flex_basis = Some(relative(0.).into());
    let wants_mine = view.state.filter != Filter::Found;
    if wants_mine && view.factory.missing {
        col = col.child(view.missing_hint());
    }
    // A renamed column or a broken file would otherwise just empty the list.
    let col = col.children(
        super::state::warning_line(&view.factory.warnings)
            .filter(|_| wants_mine)
            .map(|text| {
                div()
                    .flex_none()
                    .px(px(20.))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(rgb(RULE))
                    .map(one_line)
                    .font_family(MONO)
                    .text_size(px(11.5))
                    .line_height(px(16.))
                    .text_color(rgb(ACC))
                    .child(text)
            }),
    );
    let rows = view.list_rows();
    if rows.is_empty() {
        if view.query().is_active() {
            return col.child(quiet_line(nothing_matches(view)));
        }
        return match view.state.filter {
            Filter::Found => col.child(empty_found()),
            _ if view.loading => col.child(quiet_line("Reading Factory…".to_owned())),
            _ if view.factory.missing => col,
            _ => col.child(quiet_line("Nothing in Factory needs you.".to_owned())),
        };
    }
    let count = rows.len();
    col.child(
        uniform_list(
            "deck-list",
            count,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                let rows = this.list_rows();
                let query = this.query();
                range
                    .filter_map(|ix| rows.get(ix).map(|row| list_row(this, ix, *row, &query, cx)))
                    .collect()
            }),
        )
        .track_scroll(view.mine_scroll.clone())
        .flex_1()
        .min_h_0(),
    )
}

fn nothing_matches(view: &DeckView) -> String {
    format!("Nothing matches “{}”.", view.state.query.trim())
}

/// `text` with the search words on an orange wash.
fn marked(text: String, query: &Query) -> StyledText {
    let ranges = query.highlights(&text);
    let style = HighlightStyle {
        background_color: Some(rgb(MATCH_BG).into()),
        ..Default::default()
    };
    StyledText::new(text).with_highlights(ranges.into_iter().map(|r| (r, style)))
}

fn quiet_line(text: String) -> Div {
    div()
        .px(px(20.))
        .py(px(16.))
        .font_family(MONO)
        .text_size(px(12.))
        .text_color(rgb(MID))
        .child(text)
}

fn list_row(
    view: &DeckView,
    ix: usize,
    row: ListRow,
    query: &Query,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    match row {
        ListRow::Header(group, total) => group_header(view, ix, group, total, cx),
        ListRow::Mine(i) => item_row(view, &view.factory.items[i], cx),
        ListRow::FoundHeader(total) => found_header(ix, total, view),
        ListRow::Found(id) => match view.found_item(id) {
            Some(item) => found_row(view, item, query, cx),
            None => div().h(px(ROW)).into_any_element(),
        },
    }
}

/// The Found heading, a group heading like Mine's.
fn found_header(ix: usize, total: usize, view: &DeckView) -> AnyElement {
    section_line()
        .child(
            div()
                .min_w_0()
                .map(one_line)
                .font_weight(FontWeight::MEDIUM)
                .child("Found: links you captured"),
        )
        .child(
            div()
                .flex_none()
                .text_color(rgb(DIM))
                .child(total.to_string()),
        )
        .child(div().flex_1())
        .when(ix == 0, |s| s.child(column_labels(!view.is_narrow())))
        .into_any_element()
}

fn section_line() -> Div {
    div()
        .w_full()
        .h(px(ROW))
        .flex()
        .items_end()
        .gap(px(8.))
        .px(px(20.))
        .pb(px(6.))
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(rgb(MID))
        .overflow_hidden()
}

/// A group heading (`.sec`), bottom-aligned in a 34 px row. The first carries the
/// column labels; capped groups carry "show all".
fn group_header(
    view: &DeckView,
    ix: usize,
    group: MineGroup,
    total: usize,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let capped = group_cap(group).is_some_and(|cap| total > cap);
    let expanded = view.state.show_all.contains(&group);
    let count = match group_cap(group) {
        Some(cap) if capped && !expanded => format!("{cap} of {total}"),
        _ => total.to_string(),
    };
    div()
        .id(("deck-group", ix))
        .w_full()
        .h(px(ROW))
        .flex()
        .items_end()
        .gap(px(8.))
        .px(px(20.))
        .pb(px(6.))
        .border_b_1()
        .border_color(rgb(RULE))
        .font_family(MONO)
        .text_size(px(11.))
        .line_height(px(14.))
        .text_color(rgb(MID))
        .overflow_hidden()
        .child(
            div()
                .min_w_0()
                .map(one_line)
                .font_weight(FontWeight::MEDIUM)
                .child(if group == MineGroup::Fine {
                    "Other matches"
                } else {
                    group.label()
                }),
        )
        .child(div().flex_none().text_color(rgb(DIM)).child(count))
        .child(div().flex_1())
        .when(ix == 0, |s| s.child(column_labels(!view.is_narrow())))
        .when(capped && !view.query().is_active(), |s| {
            s.child(
                div()
                    .id(("deck-show-all", ix))
                    .cursor_pointer()
                    .text_color(rgb(DIM))
                    .hover(|s| s.text_color(rgb(INK)))
                    .child(if expanded {
                        "show fewer".to_owned()
                    } else {
                        format!("show all {total}")
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle_show_all(group, cx))),
            )
        })
        .into_any_element()
}

fn column_labels(live_at: bool) -> Div {
    div()
        .flex_none()
        .flex()
        .gap(px(12.))
        .text_color(rgb(DIM))
        .child(
            div()
                .w(px(POSTED_W))
                .flex()
                .justify_center()
                .child("posted"),
        )
        .when(live_at, |s| {
            s.child(div().w(px(LIVE_AT_W)).flex().justify_end().child("live at"))
        })
        .child(div().w(px(AGE_W)).flex().justify_end().child("chg"))
}

fn item_row(view: &DeckView, item: &MineItem, cx: &mut Context<DeckView>) -> AnyElement {
    let id = ItemId::of(item);
    let selected = view.state.selected.as_ref() == Some(&id);
    let hot_reason = item.group == MineGroup::Broken404;
    let posted = posted_label(item);
    selectable(row_key(&id), selected, id, cx)
        .h(px(ROW))
        .overflow_hidden()
        .items_center()
        .gap(px(12.))
        .px(px(20.))
        .text_size(px(13.))
        .child(pipe(pipe_marks(item)))
        .child(
            div()
                .w(px(12.))
                .flex_none()
                .font_family(MONO)
                .text_size(px(11.))
                .text_color(rgb(DIM))
                .child(match item.kind {
                    MineKind::Story => "S",
                    MineKind::Dataset => "D",
                }),
        )
        .child(chart_thumb(view, item))
        .child(
            div()
                .min_w_0()
                .map(one_line)
                .font_weight(FontWeight::MEDIUM)
                .child(marked(item.short.clone(), &view.query())),
        )
        // Narrow windows drop the live-at column first, then the subtitle.
        .when(!view.is_very_narrow(), |s| {
            s.child(
                div()
                    .flex_1()
                    .min_w(px(40.))
                    .map(one_line)
                    .text_size(px(12.5))
                    .text_color(rgb(if hot_reason { ACC } else { MID }))
                    .child(subtitle(item)),
            )
        })
        .when(view.is_very_narrow(), |s| s.child(div().flex_1()))
        .child(
            mono_cell(POSTED_W)
                .justify_center()
                .text_color(rgb(if posted.is_some() { ACC } else { DIM }))
                .child(posted.unwrap_or_else(|| "—".into())),
        )
        .when(!view.is_narrow(), |s| {
            s.child(
                mono_cell(LIVE_AT_W)
                    .justify_end()
                    .child(one_line(div().min_w_0()).child(live_at(item))),
            )
        })
        .child(
            mono_cell(AGE_W).justify_end().child(
                item.updated
                    .map(|d| age_label(d, view.today))
                    .unwrap_or_default(),
            ),
        )
        .into_any_element()
}

/// A row that selects on click and opens on double-click, with the selection look:
/// accent wash and a 3 px accent bar drawn as a child.
fn selectable(
    id: impl Into<ElementId>,
    selected: bool,
    item: ItemId,
    cx: &mut Context<DeckView>,
) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .relative()
        .flex()
        .border_b_1()
        .border_color(rgb(RULE))
        .when(selected, |s| {
            s.bg(rgb(ACC_WASH)).child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(3.))
                    .bg(rgb(ACC_FILL)),
            )
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            if event.click_count() >= 2 {
                this.open(&item, cx);
            } else {
                this.select(item.clone(), cx);
            }
        }))
}

fn row_key(id: &ItemId) -> ElementId {
    ElementId::Name(match id {
        ItemId::Mine(kind, slug) => format!("deck-mine-{kind:?}-{slug}").into(),
        ItemId::Found(found) => format!("deck-found-{found}").into(),
    })
}

fn mono_cell(width: f32) -> Div {
    div()
        .w(px(width))
        .flex_none()
        .flex()
        .overflow_hidden()
        .font_family(MONO)
        .text_size(px(11.5))
        .text_color(rgb(MID))
}

/// Stories show their chart (or a dashed empty box); datasets leave the space blank.
fn chart_thumb(view: &DeckView, item: &MineItem) -> Div {
    let frame = div().w(px(40.)).h(px(26.)).flex_none();
    if item.kind == MineKind::Dataset {
        return frame;
    }
    let frame = frame.border_1().border_color(rgb(RULE)).bg(rgb(WASH));
    match item.chart.as_ref() {
        Some(path) => frame.children(
            view.thumbnail(path, ROW_THUMB)
                .map(|image| img(image).size_full().object_fit(ObjectFit::Cover)),
        ),
        None => frame.border_dashed(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Filled,
    Empty,
    /// The next stage, waiting on you.
    Next,
    /// Does not apply.
    Blank,
    /// The page is broken.
    Bad,
}

/// Three squares for draft, review and live.
pub(super) fn pipe_marks(item: &MineItem) -> [Mark; 3] {
    if item.broken {
        return [Mark::Filled, Mark::Filled, Mark::Bad];
    }
    let Some(stage) = item.stage else {
        return [Mark::Blank; 3];
    };
    let reached = match stage {
        Stage::Draft => 0,
        Stage::Review => 1,
        Stage::Live => 2,
    };
    let waiting = item.group == MineGroup::Stuck;
    std::array::from_fn(|i| {
        if i <= reached {
            Mark::Filled
        } else if i == reached + 1 && waiting {
            Mark::Next
        } else {
            Mark::Empty
        }
    })
}

pub(super) fn pipe(marks: [Mark; 3]) -> Div {
    div()
        .flex_none()
        .flex()
        .gap(px(2.))
        .children(marks.map(|mark| {
            let (border, fill) = match mark {
                Mark::Filled => (INK, INK),
                Mark::Empty => (INK, PAPER),
                Mark::Next => (ACC, PAPER),
                Mark::Blank => (RULE, PAPER),
                Mark::Bad => (ACC, ACC),
            };
            div()
                .size(px(7.))
                .border_1()
                .border_color(rgb(border))
                .bg(rgb(fill))
        }))
}

/// The grey text after the title: why the item is stuck or broken, else its full title
/// or description.
fn subtitle(item: &MineItem) -> String {
    if matches!(item.group, MineGroup::Stuck | MineGroup::Broken404) && !item.reason.is_empty() {
        return item.reason.clone();
    }
    if !item.title.is_empty() && item.title != item.short {
        return item.title.clone();
    }
    item.desc.clone()
}

/// `0/6` for a story with copy; `None` where there is nothing to post.
pub(super) fn posted_label(item: &MineItem) -> Option<String> {
    let promo = item.promotion.as_ref().filter(|p| !p.channels.is_empty())?;
    Some(format!("{}/{}", promo.posted_count(), promo.channels.len()))
}

/// Where an item lives, without the scheme: a story's page, or a dataset's
/// collection (`datahub.io/core`).
fn live_at(item: &MineItem) -> String {
    let Some(url) = item.url.as_deref() else {
        return String::new();
    };
    let bare = url
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/');
    match (item.kind, bare.rsplit_once('/')) {
        (MineKind::Dataset, Some((collection, _))) => collection.to_owned(),
        _ => bare.to_owned(),
    }
}

fn empty_found() -> Div {
    div()
        .px(px(20.))
        .py(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_size(px(13.))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child("Nothing captured yet."),
        )
        .child(
            div()
                .text_color(rgb(MID))
                .child("Press ⌘V anywhere to save a link."),
        )
}

/// A capture, in the same 34 px ledger row as Mine: thumbnail, title, note or data
/// files, host and age. The capture panel shows the rest.
fn found_row(
    view: &DeckView,
    item: &FoundItem,
    query: &Query,
    cx: &mut Context<DeckView>,
) -> AnyElement {
    let id = ItemId::Found(item.id);
    let selected = view.state.selected.as_ref() == Some(&id);
    let detail = status_text(item.status)
        .map(str::to_owned)
        .or_else(|| {
            item.note
                .lines()
                .find(|l| !l.trim().is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| files_text(&item.files));
    selectable(row_key(&id), selected, id, cx)
        .h(px(ROW))
        .overflow_hidden()
        .items_center()
        .gap(px(12.))
        .px(px(20.))
        .text_size(px(13.))
        .child(pipe([Mark::Blank; 3]).invisible())
        .child(
            div()
                .w(px(12.))
                .flex_none()
                .font_family(MONO)
                .text_size(px(11.))
                .text_color(rgb(DIM))
                .child("F"),
        )
        .child(
            div()
                .w(px(40.))
                .h(px(26.))
                .flex_none()
                .border_1()
                .border_color(rgb(RULE))
                .bg(rgb(WASH))
                .overflow_hidden()
                .children(
                    item.thumbnail
                        .clone()
                        .map(|image| img(image).size_full().object_fit(ObjectFit::Cover)),
                ),
        )
        .child(
            div()
                .min_w_0()
                .map(one_line)
                .font_weight(FontWeight::MEDIUM)
                .child(marked(item.title.clone(), query)),
        )
        .when(!view.is_very_narrow(), |s| {
            s.child(
                div()
                    .flex_1()
                    .min_w(px(40.))
                    .map(one_line)
                    .text_size(px(12.5))
                    .text_color(rgb(MID))
                    .child(marked(detail, query)),
            )
        })
        .when(view.is_very_narrow(), |s| s.child(div().flex_1()))
        .child(mono_cell(POSTED_W))
        .when(!view.is_narrow(), |s| {
            s.child(
                mono_cell(LIVE_AT_W)
                    .justify_end()
                    .child(one_line(div().min_w_0()).child(item.host.clone())),
            )
        })
        .child(mono_cell(AGE_W).justify_end().child(found_age(view, item)))
        .into_any_element()
}

/// The day a capture was made, in local time.
pub(super) fn captured_day(item: &FoundItem) -> Option<chrono::NaiveDate> {
    item.captured_at
        .and_then(DateTime::from_timestamp_millis)
        .map(|t| t.with_timezone(&chrono::Local).date_naive())
}

/// How long ago a capture was made: `4d`, `2w`.
pub(super) fn found_age(view: &DeckView, item: &FoundItem) -> String {
    captured_day(item)
        .map(|day| age_label(day, view.today))
        .unwrap_or_default()
}

/// "capturing…" while the page is fetched; a plain note when it could not be.
pub(super) fn status_label(status: FoundStatus) -> Option<Div> {
    let (text, colour) = match status {
        FoundStatus::Ready => return None,
        FoundStatus::Fetching => ("capturing…", ACC),
        FoundStatus::Unavailable => ("page details unavailable", MID),
    };
    Some(div().flex_none().text_color(rgb(colour)).child(text))
}

fn status_text(status: FoundStatus) -> Option<&'static str> {
    match status {
        FoundStatus::Ready => None,
        FoundStatus::Fetching => Some("capturing…"),
        FoundStatus::Unavailable => Some("page details unavailable"),
    }
}

/// Data file names, or "page, no data files".
fn files_text(files: &[String]) -> String {
    if files.is_empty() {
        return "page, no data files".to_owned();
    }
    files
        .iter()
        .map(|f| file_name(f))
        .collect::<Vec<_>>()
        .join("  ")
}

#[cfg(test)]
mod tests {
    use super::{Mark, live_at, pipe_marks, subtitle};
    use crate::factory::{MineGroup, MineItem, MineKind, Stage};

    fn item(kind: MineKind, stage: Option<Stage>, group: MineGroup) -> MineItem {
        MineItem {
            kind,
            slug: "keeling-curve".into(),
            title: "The Keeling Curve".into(),
            short: "Keeling curve".into(),
            desc: "Monthly CO2".into(),
            stage,
            group,
            reason: "In review for 7 weeks".into(),
            live_at: None,
            url: Some("https://datahub.io/core/co2-ppm/".into()),
            updated: None,
            promotion: None,
            promotion_file: false,
            chart: None,
            broken: false,
            repo: false,
        }
    }

    #[test]
    fn stage_squares_fill_to_the_stage_and_flag_what_waits() {
        use Mark::*;
        let live = item(MineKind::Story, Some(Stage::Live), MineGroup::Fine);
        assert_eq!(pipe_marks(&live), [Filled, Filled, Filled]);
        let stuck = item(MineKind::Story, Some(Stage::Review), MineGroup::Stuck);
        assert_eq!(pipe_marks(&stuck), [Filled, Filled, Next]);
        let draft = item(MineKind::Story, Some(Stage::Draft), MineGroup::Fine);
        assert_eq!(pipe_marks(&draft), [Filled, Empty, Empty]);
        let mut broken = item(MineKind::Dataset, None, MineGroup::Broken404);
        assert_eq!(pipe_marks(&broken), [Blank, Blank, Blank]);
        broken.broken = true;
        assert_eq!(pipe_marks(&broken), [Filled, Filled, Bad]);
    }

    #[test]
    fn row_text_shows_reasons_titles_and_where_items_live() {
        let stuck = item(MineKind::Story, Some(Stage::Review), MineGroup::Stuck);
        assert_eq!(subtitle(&stuck), "In review for 7 weeks");
        let story = item(
            MineKind::Story,
            Some(Stage::Live),
            MineGroup::CopyReadyUnposted,
        );
        assert_eq!(subtitle(&story), "The Keeling Curve");
        assert_eq!(live_at(&story), "datahub.io/core/co2-ppm");
        let dataset = item(MineKind::Dataset, Some(Stage::Live), MineGroup::Datasets);
        assert_eq!(live_at(&dataset), "datahub.io/core");
    }
}
