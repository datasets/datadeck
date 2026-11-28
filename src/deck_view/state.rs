//! Deck view state. No gpui here, so it can be unit tested with plain `#[test]`.

use crate::factory::{Channel, MineGroup, MineItem, MineKind};
use std::collections::HashSet;

/// The List's Mine groups, in order. `Fine` items appear only in search.
pub const LIST_GROUPS: [MineGroup; 4] = [
    MineGroup::CopyReadyUnposted,
    MineGroup::Stuck,
    MineGroup::Broken404,
    MineGroup::Datasets,
];

/// The three views of the same items, switched with ⌘1, ⌘2 and ⌘3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ViewMode {
    #[default]
    List,
    Wall,
    Triage,
}

impl ViewMode {
    pub const ALL: [Self; 3] = [Self::List, Self::Wall, Self::Triage];

    /// The value used by the `deck-view` preference and the `--view` flag.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Wall => "wall",
            Self::Triage => "triage",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        let value = value.trim().to_ascii_lowercase();
        Self::ALL.into_iter().find(|mode| mode.as_str() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::List => "List",
            Self::Wall => "Wall",
            Self::Triage => "Triage",
        }
    }

    /// The key hint shown beside the label, matching the `secondary-1/2/3` bindings.
    pub fn key_hint(self) -> &'static str {
        match self {
            Self::List => "⌘1",
            Self::Wall => "⌘2",
            Self::Triage => "⌘3",
        }
    }
}

/// One item on the Deck: a Factory story or dataset, or a Found capture by its id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ItemId {
    Mine(MineKind, String),
    Found(i64),
}

impl ItemId {
    /// Resolves a `--select` value: `found:ID` names a capture, anything else a Mine slug.
    pub fn of(item: &MineItem) -> Self {
        Self::Mine(item.kind, item.slug.clone())
    }

    pub fn resolve(value: &str, items: &[MineItem]) -> Option<Self> {
        if let Some(id) = value.strip_prefix("found:") {
            return id.trim().parse().ok().map(Self::Found);
        }
        items.iter().find(|item| item.slug == value).map(Self::of)
    }
}

/// One row of the Mine column: a group heading with its full count, or an item index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineRow {
    Header(MineGroup, usize),
    Item(usize),
}

/// How many rows a long group shows until "show all".
pub fn group_cap(group: MineGroup) -> Option<usize> {
    match group {
        MineGroup::Broken404 => Some(5),
        MineGroup::Datasets => Some(8),
        _ => None,
    }
}

/// Mine rows for the List: each non-empty group's heading, then its items (capped
/// unless the group is in `show_all`). Items keep their order within a group.
pub fn mine_rows(items: &[MineItem], show_all: &HashSet<MineGroup>) -> Vec<MineRow> {
    let mut rows = Vec::new();
    for group in LIST_GROUPS {
        let members: Vec<usize> = (0..items.len())
            .filter(|&i| items[i].group == group)
            .collect();
        if members.is_empty() {
            continue;
        }
        let shown = match group_cap(group) {
            Some(cap) if !show_all.contains(&group) => cap,
            _ => members.len(),
        };
        rows.push(MineRow::Header(group, members.len()));
        rows.extend(members.into_iter().take(shown).map(MineRow::Item));
    }
    rows
}

/// The selectable Mine items in row order, with their row index.
fn mine_ids(rows: &[MineRow], items: &[MineItem]) -> Vec<(usize, ItemId)> {
    rows.iter()
        .enumerate()
        .filter_map(|(row, entry)| match entry {
            MineRow::Item(i) => Some((row, ItemId::of(&items[*i]))),
            MineRow::Header(..) => None,
        })
        .collect()
}

/// The Post panel for one item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostState {
    pub item: ItemId,
    pub channel: Channel,
}

impl PostState {
    pub fn new(item: ItemId) -> Self {
        Self {
            item,
            channel: Channel::X,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckState {
    pub mode: ViewMode,
    pub query: String,
    pub selected: Option<ItemId>,
    pub post: Option<PostState>,
    /// Capped groups the user expanded with "show all".
    pub show_all: HashSet<MineGroup>,
}

impl DeckState {
    /// The row index of the selected Mine item, for scrolling.
    pub fn selected_row(&self, rows: &[MineRow], items: &[MineItem]) -> Option<usize> {
        let selected = self.selected.as_ref()?;
        mine_ids(rows, items)
            .into_iter()
            .find(|(_, id)| id == selected)
            .map(|(row, _)| row)
    }

    /// The position of the selected Found capture in `found`.
    pub fn selected_found(&self, found: &[i64]) -> Option<usize> {
        match self.selected {
            Some(ItemId::Found(id)) => found.iter().position(|f| *f == id),
            _ => None,
        }
    }

    /// Keeps a visible selection: the first Mine item, else the first capture.
    pub fn ensure_selection(&mut self, rows: &[MineRow], items: &[MineItem], found: &[i64]) {
        let visible =
            self.selected_row(rows, items).is_some() || self.selected_found(found).is_some();
        if !visible {
            self.selected = first_mine(rows, items).or_else(|| first_found(found));
        }
    }

    /// Up and down within the current column, stopping at either end.
    pub fn move_selection(
        &mut self,
        delta: isize,
        rows: &[MineRow],
        items: &[MineItem],
        found: &[i64],
    ) {
        if let Some(index) = self.selected_found(found) {
            let next = step(index, delta, found.len());
            self.selected = Some(ItemId::Found(found[next]));
            return;
        }
        let ids = mine_ids(rows, items);
        let current = self
            .selected
            .as_ref()
            .and_then(|s| ids.iter().position(|(_, id)| id == s));
        match current {
            Some(index) => self.selected = Some(ids[step(index, delta, ids.len())].1.clone()),
            None => self.ensure_selection(rows, items, found),
        }
    }

    /// Moves between Mine and Found, landing on the other column's first item.
    pub fn toggle_column(&mut self, rows: &[MineRow], items: &[MineItem], found: &[i64]) {
        let next = if self.selected_found(found).is_some() {
            first_mine(rows, items)
        } else {
            first_found(found)
        };
        if next.is_some() {
            self.selected = next;
        }
    }
}

fn first_mine(rows: &[MineRow], items: &[MineItem]) -> Option<ItemId> {
    mine_ids(rows, items).into_iter().next().map(|(_, id)| id)
}

fn first_found(found: &[i64]) -> Option<ItemId> {
    found.first().copied().map(ItemId::Found)
}

fn step(index: usize, delta: isize, len: usize) -> usize {
    index
        .saturating_add_signed(delta)
        .min(len.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::{MineGroup, MineItem};

    #[test]
    fn view_modes_round_trip_through_their_preference_value() {
        for mode in ViewMode::ALL {
            assert_eq!(ViewMode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(ViewMode::parse(" Wall\n"), Some(ViewMode::Wall));
        assert_eq!(ViewMode::parse("grid"), None);
        assert_eq!(ViewMode::default(), ViewMode::List);
    }

    fn item(slug: &str, kind: MineKind, group: MineGroup) -> MineItem {
        MineItem {
            kind,
            slug: slug.into(),
            title: String::new(),
            short: String::new(),
            desc: String::new(),
            stage: None,
            group,
            reason: String::new(),
            live_at: None,
            url: None,
            updated: None,
            promotion: None,
            chart: None,
            broken: false,
            repo: false,
        }
    }

    fn sample() -> Vec<MineItem> {
        let mut items = vec![
            item("a", MineKind::Story, MineGroup::CopyReadyUnposted),
            item("b", MineKind::Story, MineGroup::Stuck),
            item("hidden", MineKind::Story, MineGroup::Fine),
        ];
        for n in 0..10 {
            items.push(item(
                &format!("d{n}"),
                MineKind::Dataset,
                MineGroup::Datasets,
            ));
        }
        items
    }

    fn mine(slug: &str, kind: MineKind) -> Option<ItemId> {
        Some(ItemId::Mine(kind, slug.into()))
    }

    #[test]
    fn mine_rows_group_in_order_cap_long_groups_and_hide_fine() {
        let items = sample();
        let rows = mine_rows(&items, &HashSet::new());
        assert_eq!(rows[0], MineRow::Header(MineGroup::CopyReadyUnposted, 1));
        assert_eq!(rows[1], MineRow::Item(0));
        assert_eq!(rows[2], MineRow::Header(MineGroup::Stuck, 1));
        assert_eq!(rows[4], MineRow::Header(MineGroup::Datasets, 10));
        assert_eq!(rows.len(), 5 + 8);
        assert!(!rows.contains(&MineRow::Item(2)));
        let all = mine_rows(&items, &HashSet::from([MineGroup::Datasets]));
        assert_eq!(all.len(), 5 + 10);
        assert!(mine_rows(&[], &HashSet::new()).is_empty());
    }

    #[test]
    fn selection_moves_over_items_skipping_headers_and_stops_at_the_ends() {
        let items = sample();
        let rows = mine_rows(&items, &HashSet::new());
        let found = [7, 9];
        let mut state = DeckState::default();
        state.ensure_selection(&rows, &items, &found);
        assert_eq!(state.selected, mine("a", MineKind::Story));
        state.move_selection(-1, &rows, &items, &found);
        assert_eq!(state.selected, mine("a", MineKind::Story));
        state.move_selection(1, &rows, &items, &found);
        assert_eq!(state.selected, mine("b", MineKind::Story));
        assert_eq!(state.selected_row(&rows, &items), Some(3));
        state.move_selection(1, &rows, &items, &found);
        assert_eq!(state.selected, mine("d0", MineKind::Dataset));
        state.move_selection(100, &rows, &items, &found);
        assert_eq!(state.selected, mine("d7", MineKind::Dataset));
    }

    #[test]
    fn columns_toggle_between_mine_and_found() {
        let items = sample();
        let rows = mine_rows(&items, &HashSet::new());
        let found = [7, 9];
        let mut state = DeckState::default();
        state.ensure_selection(&rows, &items, &found);
        state.toggle_column(&rows, &items, &found);
        assert_eq!(state.selected, Some(ItemId::Found(7)));
        state.move_selection(1, &rows, &items, &found);
        assert_eq!(state.selected, Some(ItemId::Found(9)));
        state.move_selection(1, &rows, &items, &found);
        assert_eq!(state.selected, Some(ItemId::Found(9)));
        state.toggle_column(&rows, &items, &found);
        assert_eq!(state.selected, mine("a", MineKind::Story));
        let mut empty = DeckState::default();
        empty.ensure_selection(&[], &[], &found);
        assert_eq!(empty.selected, Some(ItemId::Found(7)));
        empty.toggle_column(&[], &[], &found);
        assert_eq!(empty.selected, Some(ItemId::Found(7)));
    }

    #[test]
    fn select_values_name_a_capture_or_a_mine_slug() {
        let items = [item("arctic-sea-ice", MineKind::Story, MineGroup::Fine)];
        assert_eq!(ItemId::resolve("found:12", &items), Some(ItemId::Found(12)));
        assert_eq!(ItemId::resolve("found:x", &items), None);
        assert_eq!(
            ItemId::resolve("arctic-sea-ice", &items),
            Some(ItemId::Mine(MineKind::Story, "arctic-sea-ice".into()))
        );
        assert_eq!(ItemId::resolve("missing", &items), None);
    }
}
