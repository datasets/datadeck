//! Wall view (⌘2). Placeholder until the Wall package: how many cells it will show.

use super::DeckView;
use super::style::*;
use gpui::{prelude::*, *};

pub(super) fn render(view: &DeckView, _: &mut Window, _: &mut Context<DeckView>) -> AnyElement {
    let charts = view
        .factory
        .items
        .iter()
        .filter(|item| item.chart.is_some())
        .count();
    placeholder(
        "Wall",
        format!(
            "{charts} Mine items with a chart · {} Found captures",
            view.found.len()
        ),
    )
    .into_any_element()
}
