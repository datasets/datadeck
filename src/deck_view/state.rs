//! Deck view state. No gpui here, so it can be unit tested with plain `#[test]`.

use crate::factory::{Channel, MineGroup, MineItem, MineKind, Stage};
use chrono::NaiveDate;
use std::collections::HashSet;
use std::ops::Range;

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

    /// The item's id in `posts.jsonl`: `found:42`, `story:<slug>`, `dataset:<slug>`.
    pub fn key(&self) -> String {
        match self {
            Self::Found(id) => format!("found:{id}"),
            Self::Mine(MineKind::Story, slug) => format!("story:{slug}"),
            Self::Mine(MineKind::Dataset, slug) => format!("dataset:{slug}"),
        }
    }
}

/// Posting drafted copy to Bluesky from the Post panel: see `flow.rs`.
pub use super::flow::{SendState, SendStep};

/// One row of the List: a Mine group heading with its full count, a Mine item by
/// index, the Found heading with its count, or a capture by id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListRow {
    Header(MineGroup, usize),
    Mine(usize),
    FoundHeader(usize),
    Found(i64),
}

/// The List's rows for the filter: the Mine groups (see `mine_rows`), then the
/// captures under one Found heading.
pub fn list_rows(
    items: &[MineItem],
    found: &[i64],
    query: &Query,
    show_all: &HashSet<MineGroup>,
    filter: Filter,
) -> Vec<ListRow> {
    let mut rows = if filter == Filter::Found {
        Vec::new()
    } else {
        mine_rows(items, query, show_all)
    };
    if filter != Filter::Mine && !found.is_empty() {
        rows.push(ListRow::FoundHeader(found.len()));
        rows.extend(found.iter().copied().map(ListRow::Found));
    }
    rows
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
///
/// With an active query only matching items are listed, no group is capped, and
/// `Fine` items appear too (under "Other matches").
pub fn mine_rows(items: &[MineItem], query: &Query, show_all: &HashSet<MineGroup>) -> Vec<ListRow> {
    let searching = query.is_active();
    let groups: &[MineGroup] = if searching {
        &MineGroup::ALL
    } else {
        &LIST_GROUPS
    };
    let mut rows = Vec::new();
    for &group in groups {
        let members: Vec<usize> = (0..items.len())
            .filter(|&i| items[i].group == group && (!searching || query.matches_mine(&items[i])))
            .collect();
        if members.is_empty() {
            continue;
        }
        let shown = match group_cap(group) {
            Some(cap) if !searching && !show_all.contains(&group) => cap,
            _ => members.len(),
        };
        rows.push(ListRow::Header(group, members.len()));
        rows.extend(members.into_iter().take(shown).map(ListRow::Mine));
    }
    rows
}

/// Which column a `mine:` or `found:` filter keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Mine,
    Found,
}

/// `is:` filters. They describe Factory items, so any of them hides Found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsFilter {
    Review,
    Unposted,
    NotFound,
    Live,
}

impl IsFilter {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "review" => Some(Self::Review),
            "unposted" => Some(Self::Unposted),
            "404" => Some(Self::NotFound),
            "live" => Some(Self::Live),
            _ => None,
        }
    }

    fn keeps(self, item: &MineItem) -> bool {
        match self {
            Self::Review => item.stage == Some(Stage::Review),
            Self::Live => item.stage == Some(Stage::Live),
            Self::NotFound => item.broken,
            Self::Unposted => item
                .promotion
                .as_ref()
                .is_some_and(|p| !p.channels.is_empty() && p.posted_count() < p.channels.len()),
        }
    }
}

/// A parsed search: lower-case words that must all match, plus filters.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub words: Vec<String>,
    pub scope: Option<Scope>,
    pub filters: Vec<IsFilter>,
}

/// Splits the search text into words and filters: `mine:`, `found:`, `is:review`,
/// `is:unposted`, `is:404`, `is:live`. `mine:co2` is `mine:` plus the word `co2`;
/// an unknown `is:` value is searched as a word.
pub fn parse_query(text: &str) -> Query {
    let mut query = Query::default();
    for token in text.split_whitespace() {
        let token = token.to_lowercase();
        let rest = if let Some(rest) = token.strip_prefix("mine:") {
            query.scope = Some(Scope::Mine);
            rest
        } else if let Some(rest) = token.strip_prefix("found:") {
            query.scope = Some(Scope::Found);
            rest
        } else if let Some(filter) = token.strip_prefix("is:").and_then(IsFilter::parse) {
            if !query.filters.contains(&filter) {
                query.filters.push(filter);
            }
            ""
        } else {
            &token
        };
        if !rest.is_empty() {
            query.words.push(rest.to_owned());
        }
    }
    query
}

impl Query {
    pub fn is_active(&self) -> bool {
        !self.words.is_empty() || self.scope.is_some() || !self.filters.is_empty()
    }

    fn words_in(&self, fields: &[&str]) -> bool {
        let haystack = fields.join("\n").to_lowercase();
        self.words
            .iter()
            .all(|word| haystack.contains(word.as_str()))
    }

    /// Title, short title, slug, description, reason and live URL.
    pub fn matches_mine(&self, item: &MineItem) -> bool {
        self.scope != Some(Scope::Found)
            && self.filters.iter().all(|f| f.keeps(item))
            && self.words_in(&[
                &item.title,
                &item.short,
                &item.slug,
                &item.desc,
                &item.reason,
                item.url.as_deref().unwrap_or_default(),
                item.live_at.as_deref().unwrap_or_default(),
            ])
    }

    /// Title, host, data file names and note.
    pub fn matches_found(&self, found: &FoundText) -> bool {
        if self.scope == Some(Scope::Mine) || !self.filters.is_empty() {
            return false;
        }
        let mut fields = vec![found.title, found.host, found.note];
        fields.extend(found.files.iter().map(|f| file_name(f)));
        self.words_in(&fields)
    }

    /// Byte ranges of `text` that match a search word, merged, for highlighting.
    pub fn highlights(&self, text: &str) -> Vec<Range<usize>> {
        // ASCII lower-casing keeps byte offsets aligned with `text`.
        let lower = text.to_ascii_lowercase();
        let mut ranges: Vec<Range<usize>> = Vec::new();
        for word in &self.words {
            let word = word.to_ascii_lowercase();
            if word.is_empty() {
                continue;
            }
            let mut from = 0;
            while let Some(at) = lower[from..].find(&word) {
                let start = from + at;
                ranges.push(start..start + word.len());
                from = start + word.len();
            }
        }
        ranges.sort_by_key(|r| r.start);
        let mut merged: Vec<Range<usize>> = Vec::new();
        for range in ranges {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        merged
    }
}

/// The searchable text of one Found capture (kept free of gpui types).
#[derive(Clone, Copy, Debug)]
pub struct FoundText<'a> {
    pub title: &'a str,
    pub host: &'a str,
    pub files: &'a [String],
    pub note: &'a str,
}

/// Positions of the captures that match `query` (all of them when it is empty).
pub fn found_hits(found: &[FoundText], query: &Query) -> Vec<usize> {
    (0..found.len())
        .filter(|&i| !query.is_active() || query.matches_found(&found[i]))
        .collect()
}

/// The last path segment of a file URL or path, without query or fragment.
pub fn file_name(file: &str) -> &str {
    let path = file.split(['?', '#']).next().unwrap_or(file);
    let path = path.trim_end_matches('/');
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether the search text is a link to capture rather than a search: one web
/// address (optionally with a note after a full `https://` URL). A bare host such as
/// `datahub.io` is a search for that host; it needs a scheme, `www.` or a path
/// (`datahub.io/core/x`) to count as a link. (⌘V anywhere keeps the looser rule of
/// `capture::capture_text`.)
pub fn search_capture(text: &str) -> Option<crate::capture::Capture> {
    let text = text.trim();
    let single = !text.chars().any(char::is_whitespace) || text.contains("://");
    let has_filter = text
        .split_whitespace()
        .any(|t| t.starts_with("mine:") || t.starts_with("found:") || t.starts_with("is:"));
    if !single || has_filter || !looks_like_link(text.split_whitespace().next()?) {
        return None;
    }
    crate::capture::capture_text(text)
}

fn looks_like_link(token: &str) -> bool {
    let lower = token.to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("www.")
        || token
            .split_once('/')
            .is_some_and(|(host, path)| !host.is_empty() && !path.is_empty())
}

/// Only web pages are handed to the browser; anything else from a CSV stays put.
pub fn is_web_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

/// The notice for Factory files that could not be read: the first problem and how
/// many there were in all.
pub fn warning_line(warnings: &[String]) -> Option<String> {
    let first = warnings.first()?;
    Some(match warnings.len() {
        1 => format!("Factory: {first}"),
        n => format!("Factory: {first} (1 of {n} problems)"),
    })
}

/// `host/path` of a URL without the scheme or a trailing slash, for labels.
pub fn bare_url(url: &str) -> String {
    url.trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_end_matches('/')
        .to_owned()
}

/// Which items the Wall shows: everything with a chart, or one side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Filter {
    #[default]
    All,
    Mine,
    Found,
}

/// One Wall cell: a Mine item or a Found capture, by position in its list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallItem {
    Mine(usize),
    Found(usize),
}

/// What the Wall needs to know about a capture.
#[derive(Clone, Copy, Debug)]
pub struct WallFound<'a> {
    pub text: FoundText<'a>,
    pub captured: Option<NaiveDate>,
    pub has_image: bool,
    /// Still being fetched: shown as an empty cell until its preview arrives.
    pub capturing: bool,
}

/// Every Mine item with a chart and every capture with a thumbnail (or still being
/// captured) that the search keeps, newest first, Mine and Found interleaved by date. Items on the same day
/// keep their order, Mine first; undated items go last.
pub fn wall_items(
    mine: &[MineItem],
    found: &[WallFound],
    filter: Filter,
    query: &Query,
) -> Vec<WallItem> {
    let searching = query.is_active();
    let mut dated: Vec<(Option<NaiveDate>, WallItem)> = Vec::new();
    if filter != Filter::Found {
        dated.extend(
            mine.iter()
                .enumerate()
                .filter(|(_, m)| m.chart.is_some() && (!searching || query.matches_mine(m)))
                .map(|(i, m)| (m.updated, WallItem::Mine(i))),
        );
    }
    if filter != Filter::Mine {
        dated.extend(
            found
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    (f.has_image || f.capturing) && (!searching || query.matches_found(&f.text))
                })
                .map(|(i, f)| (f.captured, WallItem::Found(i))),
        );
    }
    // `None` sorts before any date, so reversing the comparison puts it last.
    dated.sort_by(|a, b| b.0.cmp(&a.0));
    dated.into_iter().map(|(_, item)| item).collect()
}

/// Counts for the Wall's strip: cells per side, and the items the search keeps that
/// have no image and so stay in List.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WallCounts {
    pub mine: usize,
    pub found: usize,
    pub imageless: usize,
}

pub fn wall_counts(mine: &[MineItem], found: &[WallFound], query: &Query) -> WallCounts {
    let all = wall_items(mine, found, Filter::All, query);
    let on_wall_mine = all
        .iter()
        .filter(|i| matches!(i, WallItem::Mine(_)))
        .count();
    let on_wall_found = all.len() - on_wall_mine;
    let searching = query.is_active();
    let matching_mine = mine
        .iter()
        .filter(|m| !searching || query.matches_mine(m))
        .count();
    let matching_found = found
        .iter()
        .filter(|f| !searching || query.matches_found(&f.text))
        .count();
    WallCounts {
        mine: on_wall_mine,
        found: on_wall_found,
        imageless: matching_mine + matching_found - all.len(),
    }
}

/// A direction for moving the selection around a grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridMove {
    Left,
    Right,
    Up,
    Down,
}

/// The cell reached from `index` in a grid of `len` cells, `cols` wide, read row by
/// row. Left and right run on through the rows; up and down keep the column, and
/// down onto a short last row lands on its last cell. Moves past an edge stay put.
pub fn grid_step(index: usize, len: usize, cols: usize, step: GridMove) -> usize {
    if len == 0 {
        return 0;
    }
    let cols = cols.max(1);
    let index = index.min(len - 1);
    match step {
        GridMove::Left => index.saturating_sub(1),
        GridMove::Right => (index + 1).min(len - 1),
        GridMove::Up => index.checked_sub(cols).unwrap_or(index),
        GridMove::Down if index + cols < len => index + cols,
        GridMove::Down if index / cols < (len - 1) / cols => len - 1,
        GridMove::Down => index,
    }
}

/// The selectable items in row order, with their row index.
fn list_ids(rows: &[ListRow], items: &[MineItem]) -> Vec<(usize, ItemId)> {
    rows.iter()
        .enumerate()
        .filter_map(|(row, entry)| match entry {
            ListRow::Mine(i) => Some((row, ItemId::of(&items[*i]))),
            ListRow::Found(id) => Some((row, ItemId::Found(*id))),
            ListRow::Header(..) | ListRow::FoundHeader(_) => None,
        })
        .collect()
}

/// The Post panel for one item: which channel's copy it shows.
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

    /// Steps through the draft's channel tabs, wrapping at either end.
    pub fn cycle_channel(&mut self, draft: &Draft, delta: isize) {
        let n = draft.channels.len();
        if n == 0 {
            return;
        }
        let at = draft.index_of(self.channel) as isize;
        let next = (at + delta).rem_euclid(n as isize) as usize;
        self.channel = draft.channels[next].id;
    }
}

/// Where a caption came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftSource {
    /// Written in the story's `PROMOTION.md`.
    Promotion,
    /// Drafted here from a Mine item's title and link (not saved).
    Title,
    /// Drafted here from a capture's note and link (not saved).
    Note,
}

impl DraftSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Promotion => "from PROMOTION.md",
            Self::Title => "drafted from the title",
            Self::Note => "drafted from your note",
        }
    }
}

/// What `PROMOTION.md` says about one channel. Display only: the Deck never writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelState {
    Posted(String),
    Approved,
    DraftReady,
    /// Drafted in memory by the Deck.
    Drafted,
}

impl ChannelState {
    pub fn label(&self) -> String {
        match self {
            Self::Posted(at) => posted_label(at),
            Self::Approved => "approved".into(),
            Self::DraftReady => "draft ready".into(),
            Self::Drafted => "drafted here, not saved".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftChannel {
    pub id: Channel,
    /// The caption, links included, exactly as it would be posted.
    pub text: String,
    pub state: ChannelState,
}

/// The copy the Post panel and Triage show for one item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// X first, then the order of `PROMOTION.md`.
    pub channels: Vec<DraftChannel>,
    pub source: DraftSource,
    pub has_alt: bool,
}

impl Draft {
    fn index_of(&self, id: Channel) -> usize {
        self.channels.iter().position(|c| c.id == id).unwrap_or(0)
    }

    /// The channel's copy, or the first channel's when it has none.
    pub fn channel(&self, id: Channel) -> Option<&DraftChannel> {
        self.channels.get(self.index_of(id))
    }
}

/// A story's copy from `PROMOTION.md`; otherwise "<title> <link>" drafted for X and
/// Bluesky. `posted` is where the drafted Bluesky post went, if it was posted from
/// the Deck (`posts.jsonl`).
pub fn mine_draft(item: &MineItem, posted: Option<String>) -> Draft {
    if let Some(promo) = item.promotion.as_ref().filter(|p| !p.channels.is_empty()) {
        let mut channels: Vec<DraftChannel> = promo
            .channels
            .iter()
            .map(|c| DraftChannel {
                id: c.id,
                text: c.body.clone(),
                state: match (&c.posted, &c.approve) {
                    (Some(posted), _) => ChannelState::Posted(posted.clone()),
                    (None, Some(_)) => ChannelState::Approved,
                    (None, None) => ChannelState::DraftReady,
                },
            })
            .collect();
        // Stable: X moves to the front, the rest keep the file's order.
        channels.sort_by_key(|c| c.id != Channel::X);
        return Draft {
            channels,
            source: DraftSource::Promotion,
            has_alt: !promo.alt.trim().is_empty(),
        };
    }
    let title = if item.title.is_empty() {
        &item.short
    } else {
        &item.title
    };
    drafted(title, item.url.as_deref(), DraftSource::Title, posted)
}

/// A capture's note (its first paragraph, or the title when there is no note) with
/// its link, for X and Bluesky. `posted` is the last Bluesky post about it.
pub fn found_draft(title: &str, url: &str, note: &str, posted: Option<String>) -> Draft {
    let note = note.trim();
    let (text, source) = if note.is_empty() {
        (title, DraftSource::Title)
    } else {
        (note, DraftSource::Note)
    };
    drafted(text, Some(url), source, posted)
}

fn drafted(text: &str, url: Option<&str>, source: DraftSource, posted: Option<String>) -> Draft {
    let text = text.trim();
    let text = match url.map(str::trim).filter(|u| !u.is_empty()) {
        Some(url) if !text.is_empty() => format!("{text} {url}"),
        Some(url) => url.to_owned(),
        None => text.to_owned(),
    };
    Draft {
        channels: vec![
            DraftChannel {
                id: Channel::X,
                text: text.clone(),
                state: ChannelState::Drafted,
            },
            DraftChannel {
                id: Channel::Bluesky,
                text,
                state: posted.map_or(ChannelState::Drafted, ChannelState::Posted),
            },
        ],
        source,
        has_alt: false,
    }
}

/// Whether this draft's Bluesky copy is drafted (not from `PROMOTION.md`). The Deck
/// posts it itself only when `flow::builtin_poster_allowed` also agrees, which
/// refuses any item whose release has a `PROMOTION.md`, readable or not.
pub fn can_post_bluesky(draft: &Draft) -> bool {
    draft.source != DraftSource::Promotion
        && draft.channels.iter().any(|c| c.id == Channel::Bluesky)
}

/// X's limit, counting each link as 23.
pub const X_LIMIT: usize = 280;

/// "X · 267 / 280" or "Bluesky · 120 / 300" (and whether it is over the limit), or a
/// plain character count.
pub fn count_label(channel: Channel, text: &str) -> (String, bool) {
    match channel {
        Channel::X => {
            let n = crate::factory::x_length(text);
            (format!("X · {n} / {X_LIMIT}"), n > X_LIMIT)
        }
        Channel::Bluesky => {
            let n = crate::bluesky::grapheme_len(text);
            let limit = crate::bluesky::MAX_GRAPHEMES;
            (format!("Bluesky · {n} / {limit}"), n > limit)
        }
        other => {
            let n = text.chars().count();
            (format!("{} · {n} characters", other.label()), false)
        }
    }
}

/// The Post panel's primary button: open a compose page with the text filled in,
/// post drafted copy to Bluesky from the app (after a confirm step), or copy the text
/// where no compose link exists.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Primary {
    Open {
        label: &'static str,
        url: String,
    },
    PostBluesky,
    /// A Factory story whose post-tool dry run cleared every gate.
    PostViaTool,
    CopyText,
}

impl Primary {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Open { label, .. } => label,
            Self::PostBluesky => "Post to Bluesky…",
            Self::PostViaTool => "Post via post tool…",
            Self::CopyText => "Copy text",
        }
    }
}

/// `can_post` is true when the copy is drafted (no `PROMOTION.md`) and a Bluesky
/// account is set up.
pub fn primary_action(channel: Channel, text: &str, can_post: bool) -> Primary {
    match channel {
        Channel::X => Primary::Open {
            label: "Open in X ↗",
            url: crate::factory::x_intent_url(text),
        },
        Channel::Bluesky if can_post => Primary::PostBluesky,
        Channel::Bluesky => Primary::Open {
            label: "Open in Bluesky ↗",
            url: crate::factory::bluesky_intent_url(text),
        },
        _ => Primary::CopyText,
    }
}

/// A `posted:` value as a label: "posted 2026-11-29 · bsky.app/profile/…" when it
/// carries a date or time after the link, else "posted x.com/…".
pub fn posted_label(value: &str) -> String {
    let mut words = value.split_whitespace();
    let url = words.next().map(bare_url).unwrap_or_default();
    match words.next().map(|w| w.chars().take(10).collect::<String>()) {
        Some(date) if date.len() == 10 && date.as_bytes()[4] == b'-' => {
            format!("posted {date} · {url}")
        }
        _ => format!("posted {url}"),
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeckState {
    pub mode: ViewMode,
    pub query: String,
    pub selected: Option<ItemId>,
    /// The item `ensure_selection` last picked on its own. While the selection
    /// still equals it, a Found default gives way to Mine once Factory loads.
    pub defaulted: Option<ItemId>,
    pub post: Option<PostState>,
    /// Posting the Post panel's Bluesky copy: confirm, sending, done or failed.
    pub send: Option<SendState>,
    /// The Found capture shown in the capture panel (List's right column).
    pub capture: Option<i64>,
    /// Capped groups the user expanded with "show all".
    pub show_all: HashSet<MineGroup>,
    pub filter: Filter,
    /// Whether the Wall shows the selected item in its side panel. The List always
    /// does; Esc hides the Wall's and a click or `P` brings it back.
    pub detail: bool,
    /// Stories skipped in Triage this session, in the order skipped. Memory only.
    pub triage_skipped: Vec<ItemId>,
}

impl DeckState {
    /// The row index of the selected item, for scrolling.
    pub fn selected_row(&self, rows: &[ListRow], items: &[MineItem]) -> Option<usize> {
        let selected = self.selected.as_ref()?;
        list_ids(rows, items)
            .into_iter()
            .find(|(_, id)| id == selected)
            .map(|(row, _)| row)
    }

    /// Keeps a visible selection: the first item in the list.
    pub fn ensure_selection(&mut self, rows: &[ListRow], items: &[MineItem]) {
        let visible = self.selected_row(rows, items).is_some();
        let found_default = self.selected.is_some()
            && self.selected == self.defaulted
            && matches!(self.selected, Some(ItemId::Found(_)));
        let first = list_ids(rows, items).into_iter().next().map(|(_, id)| id);
        let mine_first = matches!(first, Some(ItemId::Mine(..)));
        if !visible || (found_default && mine_first) {
            self.selected = first;
            self.defaulted = self.selected.clone();
        }
    }

    /// Up and down the list, stopping at either end.
    pub fn move_selection(&mut self, delta: isize, rows: &[ListRow], items: &[MineItem]) {
        let ids = list_ids(rows, items);
        let current = self
            .selected
            .as_ref()
            .and_then(|s| ids.iter().position(|(_, id)| id == s));
        match current {
            Some(index) => self.selected = Some(ids[step(index, delta, ids.len())].1.clone()),
            None => self.ensure_selection(rows, items),
        }
    }

    /// Keeps the side panels in step after the selection or the items change. The
    /// List, and the Wall while its panel is shown, show the selected item: the
    /// Post panel for Mine, the capture panel for Found. Otherwise the Post panel
    /// follows the selected item (or closes when nothing is selected or its item is
    /// gone), and the capture panel closes when its capture is gone.
    pub fn settle_panels(&mut self, exists: impl Fn(&ItemId) -> bool) {
        let follow = match self.mode {
            ViewMode::List => true,
            ViewMode::Wall => self.detail,
            ViewMode::Triage => false,
        };
        if follow {
            match self.selected.clone().filter(|s| exists(s)) {
                // P on a capture shows its Post panel; keep it while it is selected.
                Some(selected @ ItemId::Found(_))
                    if self.post.as_ref().map(|p| &p.item) == Some(&selected) =>
                {
                    self.capture = None;
                }
                Some(ItemId::Found(id)) => {
                    self.post = None;
                    self.capture = Some(id);
                }
                Some(id) => {
                    self.capture = None;
                    if self.post.as_ref().map(|p| &p.item) != Some(&id) {
                        self.post = Some(PostState::new(id));
                    }
                }
                None => {
                    self.post = None;
                    self.capture = None;
                }
            }
        }
        if let Some(post) = self.post.take() {
            self.post = match &self.selected {
                Some(selected) if exists(selected) => Some(if post.item == *selected {
                    post
                } else {
                    PostState::new(selected.clone())
                }),
                _ => None,
            };
        }
        if let Some(id) = self.capture
            && !exists(&ItemId::Found(id))
        {
            self.capture = None;
        }
        // A confirm step belongs to its item; a post on its way is left to finish.
        if let Some(send) = &self.send
            && send.step != SendStep::Sending
            && self.post.as_ref().map(|p| &p.item) != Some(&send.item)
        {
            self.send = None;
        }
    }

    /// Drops skips for stories that are no longer waiting (posted, or gone after a
    /// reload), so ← never steps back to something Triage cannot show.
    pub fn prune_triage_skips(&mut self, items: &[MineItem]) {
        let waiting = triage_queue(items, &[]);
        self.triage_skipped
            .retain(|id| waiting.iter().any(|&i| ItemId::of(&items[i]) == *id));
    }
}

/// The channel Triage offers for a story: the first not yet posted that has a
/// compose page (X, Bluesky), else the first not yet posted, else the first.
pub fn triage_channel(draft: &Draft) -> Option<Channel> {
    let unposted = || {
        draft
            .channels
            .iter()
            .filter(|c| !matches!(c.state, ChannelState::Posted(_)))
    };
    unposted()
        .find(|c| matches!(primary_action(c.id, "", false), Primary::Open { .. }))
        .or_else(|| unposted().next())
        .or_else(|| draft.channels.first())
        .map(|c| c.id)
}

/// Triage's queue: the live stories with copy ready and not all posted, in List
/// order, less those skipped this session. The first is the one on screen.
pub fn triage_queue(items: &[MineItem], skipped: &[ItemId]) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| {
            items[i].group == MineGroup::CopyReadyUnposted
                && !skipped.contains(&ItemId::of(&items[i]))
        })
        .collect()
}

/// Where Triage stands: the position of the item on screen (1-based) and how many
/// wait in all. Past the end the position is `total + 1`.
pub fn triage_position(items: &[MineItem], skipped: &[ItemId]) -> (usize, usize) {
    let total = triage_queue(items, &[]).len();
    let left = triage_queue(items, skipped).len();
    (total - left + 1, total)
}

/// The "To post" count on Triage's strip: "3 of 10", "done" past the end, "0" when
/// nothing waits.
pub fn triage_label(position: usize, total: usize) -> String {
    match total {
        0 => "0".into(),
        _ if position > total => "done".into(),
        _ => format!("{position} of {total}"),
    }
}

impl DeckState {
    /// Skips the story on screen. Past the end, starts again from the first.
    pub fn triage_skip(&mut self, items: &[MineItem]) {
        match triage_queue(items, &self.triage_skipped).first() {
            Some(&current) => self.triage_skipped.push(ItemId::of(&items[current])),
            None => self.triage_skipped.clear(),
        }
    }

    /// Back to the story skipped last.
    pub fn triage_back(&mut self) {
        self.triage_skipped.pop();
    }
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
            promotion_file: false,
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
        let rows = mine_rows(&items, &Query::default(), &HashSet::new());
        assert_eq!(rows[0], ListRow::Header(MineGroup::CopyReadyUnposted, 1));
        assert_eq!(rows[1], ListRow::Mine(0));
        assert_eq!(rows[2], ListRow::Header(MineGroup::Stuck, 1));
        assert_eq!(rows[4], ListRow::Header(MineGroup::Datasets, 10));
        assert_eq!(rows.len(), 5 + 8);
        assert!(!rows.contains(&ListRow::Mine(2)));
        let all = mine_rows(
            &items,
            &Query::default(),
            &HashSet::from([MineGroup::Datasets]),
        );
        assert_eq!(all.len(), 5 + 10);
        assert!(mine_rows(&[], &Query::default(), &HashSet::new()).is_empty());
    }

    fn rows_for(items: &[MineItem], found: &[i64], filter: Filter) -> Vec<ListRow> {
        list_rows(items, found, &Query::default(), &HashSet::new(), filter)
    }

    #[test]
    fn selection_moves_over_items_skipping_headers_and_stops_at_the_ends() {
        let items = sample();
        let rows = rows_for(&items, &[7, 9], Filter::All);
        let mut state = DeckState::default();
        state.ensure_selection(&rows, &items);
        assert_eq!(state.selected, mine("a", MineKind::Story));
        state.move_selection(-1, &rows, &items);
        assert_eq!(state.selected, mine("a", MineKind::Story));
        state.move_selection(1, &rows, &items);
        assert_eq!(state.selected, mine("b", MineKind::Story));
        assert_eq!(state.selected_row(&rows, &items), Some(3));
        state.move_selection(1, &rows, &items);
        assert_eq!(state.selected, mine("d0", MineKind::Dataset));
        // Past the last dataset, on through the Found heading to the captures.
        state.move_selection(8, &rows, &items);
        assert_eq!(state.selected, Some(ItemId::Found(7)));
        state.move_selection(100, &rows, &items);
        assert_eq!(state.selected, Some(ItemId::Found(9)));
    }

    #[test]
    fn the_list_puts_found_after_mine_and_filters_either_away() {
        let items = sample();
        let all = rows_for(&items, &[7, 9], Filter::All);
        assert_eq!(
            all[all.len() - 3..],
            [
                ListRow::FoundHeader(2),
                ListRow::Found(7),
                ListRow::Found(9)
            ]
        );
        let mine_only = rows_for(&items, &[7, 9], Filter::Mine);
        assert!(
            !mine_only
                .iter()
                .any(|r| matches!(r, ListRow::Found(_) | ListRow::FoundHeader(_)))
        );
        assert_eq!(mine_only.len(), all.len() - 3);
        assert_eq!(
            rows_for(&items, &[7, 9], Filter::Found),
            [
                ListRow::FoundHeader(2),
                ListRow::Found(7),
                ListRow::Found(9)
            ]
        );
        // No captures, no Found heading.
        assert_eq!(rows_for(&items, &[], Filter::All).len(), mine_only.len());
        assert!(rows_for(&items, &[], Filter::Found).is_empty());
    }

    #[test]
    fn a_default_found_selection_gives_way_to_mine_when_factory_arrives() {
        let found = [7, 9];
        let mut state = DeckState::default();
        state.ensure_selection(&rows_for(&[], &found, Filter::All), &[]);
        assert_eq!(state.selected, Some(ItemId::Found(7)));
        let items = sample();
        let rows = rows_for(&items, &found, Filter::All);
        state.ensure_selection(&rows, &items);
        assert_eq!(state.selected, mine("a", MineKind::Story));

        // A capture the user chose is kept when Factory arrives.
        let mut chosen = DeckState::default();
        let early = rows_for(&[], &found, Filter::All);
        chosen.ensure_selection(&early, &[]);
        chosen.move_selection(1, &early, &[]);
        chosen.ensure_selection(&rows, &items);
        assert_eq!(chosen.selected, Some(ItemId::Found(9)));
    }

    #[test]
    fn the_list_always_shows_the_selected_item_beside_it() {
        let ice = ItemId::Mine(MineKind::Story, "ice".into());
        let mut state = DeckState {
            selected: Some(ice.clone()),
            ..Default::default()
        };
        state.settle_panels(|_| true);
        assert_eq!(state.post.as_ref().map(|p| &p.item), Some(&ice));
        assert_eq!(state.capture, None);
        state.selected = Some(ItemId::Found(4));
        state.settle_panels(|_| true);
        assert!(state.post.is_none());
        assert_eq!(state.capture, Some(4));
        // P on a capture: its Post panel stays until the selection moves.
        state.post = Some(PostState::new(ItemId::Found(4)));
        state.settle_panels(|_| true);
        assert_eq!(
            state.post.as_ref().map(|p| &p.item),
            Some(&ItemId::Found(4))
        );
        assert_eq!(state.capture, None);
        // The Wall shows its panel only once asked (a click, P), and Esc hides it.
        let mut wall = DeckState {
            mode: ViewMode::Wall,
            selected: Some(ice.clone()),
            ..Default::default()
        };
        wall.settle_panels(|_| true);
        assert!(wall.post.is_none());
        wall.detail = true;
        wall.settle_panels(|_| true);
        assert_eq!(wall.post.as_ref().map(|p| &p.item), Some(&ice));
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

    #[test]
    fn queries_split_into_words_and_filters() {
        let q = parse_query("  CO2 is:review mine:peak is:nonsense is:review ");
        assert_eq!(q.words, ["co2", "peak", "is:nonsense"]);
        assert_eq!(q.scope, Some(Scope::Mine));
        assert_eq!(q.filters, [IsFilter::Review]);
        let q = parse_query("found: is:404 is:live is:unposted");
        assert_eq!(q.scope, Some(Scope::Found));
        assert_eq!(
            q.filters,
            [IsFilter::NotFound, IsFilter::Live, IsFilter::Unposted]
        );
        assert!(q.words.is_empty() && q.is_active());
        assert!(!parse_query("   ").is_active());
    }

    #[test]
    fn search_lists_every_matching_item_uncapped_including_fine() {
        let mut items = sample();
        items[2].title = "Hidden gem".into();
        for (n, item) in items.iter_mut().enumerate().skip(3) {
            item.desc = format!("Dataset number {n}");
        }
        let rows = mine_rows(&items, &parse_query("gem"), &HashSet::new());
        assert_eq!(
            rows,
            [ListRow::Header(MineGroup::Fine, 1), ListRow::Mine(2)]
        );
        let rows = mine_rows(&items, &parse_query("dataset NUMBER"), &HashSet::new());
        assert_eq!(rows[0], ListRow::Header(MineGroup::Datasets, 10));
        assert_eq!(rows.len(), 11);
        assert!(mine_rows(&items, &parse_query("found:"), &HashSet::new()).is_empty());
        assert!(mine_rows(&items, &parse_query("gem zebra"), &HashSet::new()).is_empty());
    }

    #[test]
    fn filters_pick_stage_posting_and_broken_pages() {
        let mut items = sample();
        items[1].stage = Some(Stage::Review);
        items[3].broken = true;
        let only = |q: &str| -> Vec<String> {
            mine_rows(&items, &parse_query(q), &HashSet::new())
                .into_iter()
                .filter_map(|r| match r {
                    ListRow::Mine(i) => Some(items[i].slug.clone()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(only("is:review"), ["b"]);
        assert_eq!(only("is:404"), ["d0"]);
        assert!(only("is:unposted").is_empty());
        assert!(only("is:live").is_empty());
    }

    fn found(
        title: &'static str,
        host: &'static str,
        files: &'static [String],
    ) -> FoundText<'static> {
        FoundText {
            title,
            host,
            files,
            note: "",
        }
    }

    #[test]
    fn co2_finds_the_fixture_stories_datasets_and_captures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/factory");
        let factory =
            crate::factory::load(&dir, chrono::NaiveDate::from_ymd_opt(2026, 11, 28).unwrap());
        let query = parse_query("co2");
        let rows = mine_rows(&factory.items, &query, &HashSet::new());
        let slugs: Vec<&str> = rows
            .iter()
            .filter_map(|r| match r {
                ListRow::Mine(i) => Some(factory.items[*i].slug.as_str()),
                _ => None,
            })
            .collect();
        assert!(slugs.contains(&"china-co2-peak"), "{slugs:?}");
        assert!(slugs.contains(&"co2-ppm"), "{slugs:?}");
        assert!(!slugs.contains(&"arctic-sea-ice"));
        // Posts are not Mine items, so the post about CO2 data is not listed.
        assert!(slugs.iter().all(|s| s.contains("co2")), "{slugs:?}");

        static ATMOSPHERIC: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
            vec!["https://datahub.io/core/co2-ppm/_r/-/data/co2-mm-mlo.csv".into()]
        });
        static EMISSIONS: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
            vec!["https://ourworldindata.org/grapher/annual-co2-emissions-per-country.csv".into()]
        });
        static TEMPERATURE: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
            vec!["https://datahub.io/core/global-temp/_r/-/data/annual.csv".into()]
        });
        let captures = [
            found("Global temperature time series", "datahub.io", &TEMPERATURE),
            found("Carbon dioxide emissions", "ourworldindata.org", &EMISSIONS),
            found("Atmospheric carbon dioxide", "datahub.io", &ATMOSPHERIC),
            found("Gapminder data", "www.gapminder.org", &[]),
        ];
        assert_eq!(found_hits(&captures, &query), [1, 2]);
        assert_eq!(found_hits(&captures, &parse_query("datahub")), [0, 2]);
        assert!(found_hits(&captures, &parse_query("co2 mine:")).is_empty());
        assert!(found_hits(&captures, &parse_query("is:review")).is_empty());
        assert_eq!(found_hits(&captures, &Query::default()), [0, 1, 2, 3]);
    }

    #[test]
    fn highlights_cover_each_match_once() {
        let query = parse_query("co2 c");
        assert_eq!(query.highlights("China CO2 peak"), [0..1, 6..9]);
        assert!(parse_query("zz").highlights("China").is_empty());
        assert_eq!(file_name("https://x.org/a/co2-mm.csv?raw=1"), "co2-mm.csv");
    }

    #[test]
    fn a_single_link_in_the_search_field_is_a_capture_not_a_search() {
        let link = search_capture("https://datahub.io/core/gold-prices").unwrap();
        assert_eq!(link.url, "https://datahub.io/core/gold-prices");
        assert!(search_capture("datahub.io/core/gold-prices").is_some());
        assert_eq!(
            search_capture("https://example.org/a nice chart")
                .unwrap()
                .note,
            "nice chart"
        );
        assert!(search_capture("co2 datahub.io").is_none());
        assert!(search_capture("co2").is_none());
        assert!(search_capture("mine: https://example.org").is_none());
        // A bare host filters by host; a scheme, `www.` or a path makes it a link.
        assert!(search_capture("datahub.io").is_none());
        assert!(search_capture("datahub.io/").is_none());
        assert!(search_capture("www.datahub.io").is_some());
        assert!(search_capture("http://datahub.io").is_some());
        assert_eq!(bare_url("https://datahub.io/core/x/"), "datahub.io/core/x");
    }

    #[test]
    fn only_web_addresses_open_in_the_browser() {
        assert!(is_web_url("https://datahub.io/core/x"));
        assert!(is_web_url(" HTTP://a.org"));
        assert!(!is_web_url("file:///etc/passwd"));
        assert!(!is_web_url("javascript:alert(1)"));
        assert!(!is_web_url("datahub.io"));
    }

    #[test]
    fn factory_warnings_show_the_first_and_a_count() {
        assert_eq!(warning_line(&[]), None);
        assert_eq!(
            warning_line(&["Skipped a row".into()]).unwrap(),
            "Factory: Skipped a row"
        );
        assert_eq!(
            warning_line(&["a".into(), "b".into(), "c".into()]).unwrap(),
            "Factory: a (1 of 3 problems)"
        );
    }

    #[test]
    fn panels_follow_the_selection_and_close_when_their_item_goes() {
        let ice = ItemId::Mine(MineKind::Story, "ice".into());
        let ev = ItemId::Mine(MineKind::Story, "ev".into());
        // The Wall with its panel hidden: P opened the Post panel.
        let mut state = DeckState {
            mode: ViewMode::Wall,
            selected: Some(ev.clone()),
            post: Some(PostState::new(ice.clone())),
            ..Default::default()
        };
        // A search moved the selection: the panel shows the highlighted row.
        state.settle_panels(|_| true);
        assert_eq!(state.post.as_ref().map(|p| &p.item), Some(&ev));
        // The same item keeps its channel tab.
        state.post.as_mut().unwrap().channel = Channel::Bluesky;
        state.settle_panels(|_| true);
        assert_eq!(state.post.as_ref().unwrap().channel, Channel::Bluesky);
        // A reload removed the item: the panel closes rather than going blank.
        state.settle_panels(|id| *id != ev);
        assert!(state.post.is_none());
        state.post = Some(PostState::new(ice));
        state.selected = None;
        state.settle_panels(|_| true);
        assert!(state.post.is_none());

        state.capture = Some(4);
        state.settle_panels(|id| *id == ItemId::Found(4));
        assert_eq!(state.capture, Some(4));
        state.settle_panels(|_| false);
        assert_eq!(state.capture, None);
    }

    #[test]
    fn triage_offers_the_first_channel_not_yet_posted() {
        let mut draft = mine_draft(&promoted(), None);
        // X, Bluesky (approved), Discord (posted).
        assert_eq!(triage_channel(&draft), Some(Channel::X));
        draft.channels[0].state = ChannelState::Posted("https://x.com/1".into());
        assert_eq!(triage_channel(&draft), Some(Channel::Bluesky));
        draft.channels[1].state = ChannelState::Posted("https://bsky.app/1".into());
        draft.channels[2].state = ChannelState::DraftReady;
        assert_eq!(triage_channel(&draft), Some(Channel::Discord));
        draft.channels[2].state = ChannelState::Posted("https://discord.com/1".into());
        assert_eq!(triage_channel(&draft), Some(Channel::X));
    }

    #[test]
    fn skips_for_stories_no_longer_waiting_are_dropped_on_reload() {
        let mut items = sample();
        items.push(item("e", MineKind::Story, MineGroup::CopyReadyUnposted));
        let mut state = DeckState::default();
        state.triage_skip(&items);
        state.triage_skip(&items);
        assert_eq!(state.triage_skipped.len(), 2);
        // "a" was posted elsewhere and left the queue.
        items[0].group = MineGroup::Fine;
        state.prune_triage_skips(&items);
        assert_eq!(
            state.triage_skipped,
            [ItemId::Mine(MineKind::Story, "e".into())]
        );
        assert_eq!(triage_position(&items, &state.triage_skipped), (2, 1));
    }

    fn charted(slug: &str, day: u32) -> MineItem {
        let mut m = item(slug, MineKind::Story, MineGroup::CopyReadyUnposted);
        m.chart = Some(format!("{slug}.png").into());
        m.updated = NaiveDate::from_ymd_opt(2026, 11, day);
        m.title = slug.into();
        m
    }

    fn captured(title: &'static str, day: Option<u32>, has_image: bool) -> WallFound<'static> {
        WallFound {
            text: found(title, "example.org", &[]),
            captured: day.and_then(|d| NaiveDate::from_ymd_opt(2026, 11, d)),
            has_image,
            capturing: false,
        }
    }

    #[test]
    fn the_wall_interleaves_charts_and_captures_newest_first() {
        let mut mine = vec![charted("ice", 15), charted("ev", 15), charted("birth", 8)];
        mine.push(item("no-chart", MineKind::Story, MineGroup::Stuck));
        let found = [
            captured("temperature", Some(24), true),
            captured("penguins", Some(21), true),
            captured("plain page", Some(20), false),
            captured("undated", None, true),
        ];
        let all = wall_items(&mine, &found, Filter::All, &Query::default());
        use WallItem::{Found as F, Mine as M};
        assert_eq!(all, [F(0), F(1), M(0), M(1), M(2), F(3)]);
        assert_eq!(
            wall_items(&mine, &found, Filter::Mine, &Query::default()),
            [M(0), M(1), M(2)]
        );
        assert_eq!(
            wall_items(&mine, &found, Filter::Found, &Query::default()),
            [F(0), F(1), F(3)]
        );
        assert_eq!(
            wall_items(&mine, &found, Filter::All, &parse_query("e")),
            [F(0), F(1), M(0), M(1), F(3)]
        );
        assert_eq!(
            wall_items(&mine, &found, Filter::All, &parse_query("found: pen")),
            [F(1)]
        );
        let counts = wall_counts(&mine, &found, &Query::default());
        assert_eq!(
            counts,
            WallCounts {
                mine: 3,
                found: 3,
                imageless: 2
            }
        );
        assert!(wall_items(&[], &[], Filter::All, &Query::default()).is_empty());

        // A capture still being fetched has a cell (empty until its preview comes).
        let mut fetching = captured("new page", Some(28), false);
        fetching.capturing = true;
        assert_eq!(
            wall_items(&[], &[fetching], Filter::Found, &Query::default()),
            [F(0)]
        );
        assert_eq!(
            wall_counts(&[], &[fetching], &Query::default()).imageless,
            0
        );
    }

    #[test]
    fn grid_moves_keep_columns_and_stop_at_edges() {
        use GridMove::*;
        // 12 cells, 5 wide: rows 0-4, 5-9, 10-11.
        assert_eq!(grid_step(0, 12, 5, Left), 0);
        assert_eq!(grid_step(4, 12, 5, Right), 5);
        assert_eq!(grid_step(11, 12, 5, Right), 11);
        assert_eq!(grid_step(2, 12, 5, Up), 2);
        assert_eq!(grid_step(7, 12, 5, Up), 2);
        assert_eq!(grid_step(2, 12, 5, Down), 7);
        assert_eq!(grid_step(8, 12, 5, Down), 11);
        assert_eq!(grid_step(11, 12, 5, Down), 11);
        assert_eq!(grid_step(3, 4, 5, Down), 3);
        assert_eq!(grid_step(9, 0, 5, Down), 0);
    }

    fn promoted() -> MineItem {
        let dir = std::path::Path::new("/factory/releases/ice");
        let text = "---\ntitle: Ice\nurl: https://datahub.io/blog/ice\nalt: A chart\n---\n\n## bluesky\n\nIce is low. {link}\n\napprove: abc123\nposted:\n\n## x\n\nIce minimum: 4.60. Data: {link}\n\napprove:\nposted:\n\n## discord\n\nLonger words.\n\napprove:\nposted: https://discord.com/x/1\n";
        let mut item = charted("ice", 15);
        item.promotion = Some(crate::factory::parse_promotion(text, dir).unwrap());
        item.url = Some("https://datahub.io/blog/ice".into());
        item
    }

    #[test]
    fn promoted_drafts_put_x_first_and_keep_links_and_states() {
        let draft = mine_draft(&promoted(), None);
        let ids: Vec<Channel> = draft.channels.iter().map(|c| c.id).collect();
        assert_eq!(ids, [Channel::X, Channel::Bluesky, Channel::Discord]);
        assert_eq!(draft.source, DraftSource::Promotion);
        assert!(draft.has_alt);
        let x = draft.channel(Channel::X).unwrap();
        assert_eq!(
            x.text,
            "Ice minimum: 4.60. Data: https://datahub.io/blog/ice?utm_source=x&utm_medium=social"
        );
        assert_eq!(x.state, ChannelState::DraftReady);
        assert_eq!(
            draft.channel(Channel::Bluesky).unwrap().state,
            ChannelState::Approved
        );
        assert_eq!(
            draft.channel(Channel::Discord).unwrap().state.label(),
            "posted discord.com/x/1"
        );
        // A channel the file lacks falls back to the first tab.
        assert_eq!(draft.channel(Channel::Reddit).unwrap().id, Channel::X);
        let links = crate::factory::link_ranges(&x.text);
        assert_eq!(
            &x.text[links[0].clone()],
            "https://datahub.io/blog/ice?utm_source=x&utm_medium=social"
        );
    }

    #[test]
    fn channel_tabs_cycle_both_ways() {
        let draft = mine_draft(&promoted(), None);
        let mut post = PostState::new(ItemId::Found(1));
        post.cycle_channel(&draft, 1);
        assert_eq!(post.channel, Channel::Bluesky);
        post.cycle_channel(&draft, 1);
        post.cycle_channel(&draft, 1);
        assert_eq!(post.channel, Channel::X);
        post.cycle_channel(&draft, -1);
        assert_eq!(post.channel, Channel::Discord);
    }

    #[test]
    fn items_without_copy_are_drafted_from_title_or_note() {
        let mut dataset = item("oil-prices", MineKind::Dataset, MineGroup::Datasets);
        dataset.title = "Oil prices".into();
        dataset.url = Some("https://datahub.io/core/oil-prices".into());
        let draft = mine_draft(&dataset, None);
        assert_eq!(draft.source, DraftSource::Title);
        assert_eq!(draft.channels.len(), 2);
        assert_eq!(draft.channels[1].id, Channel::Bluesky);
        assert!(can_post_bluesky(&draft));
        assert_eq!(
            draft.channels[0].text,
            "Oil prices https://datahub.io/core/oil-prices"
        );
        assert_eq!(draft.channels[0].state, ChannelState::Drafted);
        dataset.url = None;
        assert_eq!(mine_draft(&dataset, None).channels[0].text, "Oil prices");

        let note = found_draft(
            "Penguins",
            "https://a.org/p",
            "  Bills and flippers. ",
            None,
        );
        assert_eq!(note.source, DraftSource::Note);
        assert_eq!(note.channels[0].text, "Bills and flippers. https://a.org/p");
        assert_eq!(note.channels[1].text, "Bills and flippers. https://a.org/p");
        assert_eq!(note.channels[1].state, ChannelState::Drafted);
        let title = found_draft("Penguins", "https://a.org/p", "", None);
        assert_eq!(title.source, DraftSource::Title);
        assert_eq!(title.channels[0].text, "Penguins https://a.org/p");
        let posted = found_draft(
            "P",
            "https://a.org/p",
            "",
            Some("https://bsky.app/profile/a.test/post/1 2026-11-29".into()),
        );
        assert_eq!(
            posted.channels[1].state.label(),
            "posted 2026-11-29 · bsky.app/profile/a.test/post/1"
        );
        assert!(!can_post_bluesky(&mine_draft(&promoted(), None)));
    }

    #[test]
    fn counts_and_primary_actions_follow_the_channel() {
        let text = format!(
            "{} https://datahub.io/blog/a-long-story-name",
            "a".repeat(250)
        );
        assert_eq!(
            count_label(Channel::X, &text),
            ("X · 274 / 280".into(), false)
        );
        let long = format!("{} https://x.org", "b".repeat(260));
        assert!(count_label(Channel::X, &long).1);
        assert_eq!(
            count_label(Channel::Discord, "hello"),
            ("Discord · 5 characters".into(), false)
        );
        assert_eq!(
            primary_action(Channel::X, "Ice & snow https://a.b/c?d=1", true),
            Primary::Open {
                label: "Open in X ↗",
                url: "https://x.com/intent/post?text=Ice%20%26%20snow%20https%3A%2F%2Fa.b%2Fc%3Fd%3D1"
                    .into()
            }
        );
        assert_eq!(
            primary_action(Channel::Bluesky, "km² #data", false),
            Primary::Open {
                label: "Open in Bluesky ↗",
                url: "https://bsky.app/intent/compose?text=km%C2%B2%20%23data".into()
            }
        );
        assert_eq!(
            primary_action(Channel::Reddit, "x", true),
            Primary::CopyText
        );
        assert_eq!(
            primary_action(Channel::Bluesky, "km²", true).label(),
            "Post to Bluesky…"
        );
        let over = "é".repeat(301);
        assert_eq!(
            count_label(Channel::Bluesky, &over),
            ("Bluesky · 301 / 300".into(), true)
        );
    }

    #[test]
    fn triage_walks_the_copy_ready_stories_with_skip_back_and_wrap() {
        let mut items = sample();
        items.insert(1, item("c", MineKind::Story, MineGroup::CopyReadyUnposted));
        items.push(item("e", MineKind::Story, MineGroup::CopyReadyUnposted));
        let last = items.len() - 1;
        let mut state = DeckState::default();
        assert_eq!(triage_queue(&items, &state.triage_skipped), [0, 1, last]);
        assert_eq!(triage_position(&items, &state.triage_skipped), (1, 3));
        state.triage_skip(&items);
        assert_eq!(triage_queue(&items, &state.triage_skipped), [1, last]);
        assert_eq!(triage_position(&items, &state.triage_skipped), (2, 3));
        state.triage_back();
        assert_eq!(triage_queue(&items, &state.triage_skipped)[0], 0);
        state.triage_back();
        assert!(state.triage_skipped.is_empty());
        for _ in 0..3 {
            state.triage_skip(&items);
        }
        assert!(triage_queue(&items, &state.triage_skipped).is_empty());
        assert_eq!(triage_position(&items, &state.triage_skipped), (4, 3));
        state.triage_back();
        assert_eq!(triage_queue(&items, &state.triage_skipped), [last]);
        state.triage_skip(&items);
        // Past the end, skipping starts again from the first.
        state.triage_skip(&items);
        assert!(state.triage_skipped.is_empty());
        assert_eq!(triage_queue(&items, &state.triage_skipped)[0], 0);
        assert!(triage_queue(&[], &[]).is_empty());
        assert_eq!(triage_label(4, 10), "4 of 10");
        assert_eq!(triage_label(11, 10), "done");
        assert_eq!(triage_label(1, 0), "0");
    }
}
