//! Triage view (⌘3). Placeholder until the Triage package: how many items wait.

use super::DeckView;
use super::style::*;
use crate::factory::MineGroup;
use gpui::{prelude::*, *};

pub(super) fn render(view: &DeckView, _: &mut Window, _: &mut Context<DeckView>) -> AnyElement {
    let waiting = view
        .factory
        .items
        .iter()
        .filter(|item| item.group == MineGroup::CopyReadyUnposted)
        .count();
    placeholder(
        "Triage",
        format!("{waiting} live stories with copy ready, waiting to be posted"),
    )
    .into_any_element()
}
