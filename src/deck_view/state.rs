//! Deck view state. No gpui here, so it can be unit tested with plain `#[test]`.

use crate::factory::{Channel, MineItem, MineKind};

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
    pub fn resolve(value: &str, items: &[MineItem]) -> Option<Self> {
        if let Some(id) = value.strip_prefix("found:") {
            return id.trim().parse().ok().map(Self::Found);
        }
        items
            .iter()
            .find(|item| item.slug == value)
            .map(|item| Self::Mine(item.kind, item.slug.clone()))
    }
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

    #[test]
    fn select_values_name_a_capture_or_a_mine_slug() {
        let item = MineItem {
            kind: MineKind::Story,
            slug: "arctic-sea-ice".into(),
            title: String::new(),
            short: String::new(),
            desc: String::new(),
            stage: None,
            group: MineGroup::Fine,
            reason: String::new(),
            live_at: None,
            url: None,
            updated: None,
            promotion: None,
            chart: None,
            broken: false,
            repo: false,
        };
        let items = [item];
        assert_eq!(ItemId::resolve("found:12", &items), Some(ItemId::Found(12)));
        assert_eq!(ItemId::resolve("found:x", &items), None);
        assert_eq!(
            ItemId::resolve("arctic-sea-ice", &items),
            Some(ItemId::Mine(MineKind::Story, "arctic-sea-ice".into()))
        );
        assert_eq!(ItemId::resolve("missing", &items), None);
    }
}
