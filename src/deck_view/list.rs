//! List view (⌘1). Placeholder until the List package: counts and the selection.

use super::DeckView;
use super::state::ItemId;
use super::style::*;
use gpui::{prelude::*, *};

pub(super) fn render(view: &DeckView, _: &mut Window, _: &mut Context<DeckView>) -> AnyElement {
    let mut detail = format!(
        "{} Mine items · {} Found captures",
        view.factory.items.len(),
        view.found
    );
    if view.loading {
        detail.push_str(" · reading Factory…");
    }
    if !view.state.query.is_empty() {
        detail.push_str(&format!(" · search “{}”", view.state.query));
    }
    placeholder("List", detail)
        .children(view.state.selected.as_ref().map(selected_row))
        .into_any_element()
}

/// The selected row's look: accent wash with a 2 px accent bar.
fn selected_row(item: &ItemId) -> impl IntoElement {
    let name = match item {
        ItemId::Mine(_, slug) => slug.clone(),
        ItemId::Found(id) => format!("found:{id}"),
    };
    div()
        .h(px(34.))
        .flex()
        .items_center()
        .gap(px(12.))
        .bg(rgb(ACC_WASH))
        .border_t_1()
        .border_b_1()
        .border_color(rgb(RULE))
        .child(div().w(px(2.)).h_full().bg(rgb(ACC_FILL)))
        .child(div().text_size(px(13.)).child(name))
}
