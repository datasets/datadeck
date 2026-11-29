//! The Deck shell: top bar, tally and the List, Wall and Triage views over Factory
//! items (Mine) and captures (Found). Each view lives in its own file and draws into
//! the body via `render(&DeckView, window, cx)`.

mod accounts;
mod capture;
mod flow;
mod list;
mod post;
mod send;
pub mod state;
mod style;
pub mod thumbs;
mod tool;
mod topbar;
mod triage;
mod wall;

use crate::factory::{self, Channel, Factory, MineItem};
use crate::library_view::{FoundItem, LibraryView};
use crate::source::{UrlEvent, UrlInput};
use crate::web_links;
use chrono::NaiveDate;
use gpui::{prelude::*, *};
use state::{
    DeckState, Draft, Filter, FoundText, GridMove, ItemId, ListRow, PostState, Primary, Query,
    ViewMode, WallFound as WallCapture, WallItem,
};
use std::cell::Cell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use style::*;
use thumbs::ThumbSize;

actions!(
    datadeck_deck,
    [
        ShowList,
        ShowWall,
        ShowTriage,
        FocusSearch,
        ReloadFactory,
        SelectNext,
        SelectPrevious,
        SwitchColumn,
        SelectLeft,
        SelectRight,
        OpenSelected,
        OpenPost,
        CopyText,
        CopyImage,
        OpenStory,
        PrimaryAction,
        TriageSkip,
        WallAll,
        WallMine,
        WallFound,
        Back,
        ResultsFromSearch
    ]
);

const CONTEXT: &str = "DeckShell";
/// Plain keys that move around the lists; the search field (`DeckSearch`) and the
/// note editor (both `DatasetInput`) keep them for typing.
const LIST_KEYS: &str = "DeckShell && !DeckSearch && !DatasetInput";
const SEARCH_HINT: &str = "Search everything, or paste a link to capture it";
const VIEW_PREFERENCE: &str = "deck-view";
const TODAY_ENV: &str = "DATADECK_TODAY";
const NARROW: f32 = 1000.;
const VERY_NARROW: f32 = 820.;
/// Coming back to the window reads Factory again when the last read is this old.
const STALE_AFTER: Duration = Duration::from_secs(60);

/// Every Deck shortcut. They apply only while focus is inside the Deck, where they
/// take precedence over the window-wide bindings in `main.rs`.
pub fn bind_keys(cx: &mut App) {
    let context = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("secondary-1", ShowList, context),
        KeyBinding::new("secondary-2", ShowWall, context),
        KeyBinding::new("secondary-3", ShowTriage, context),
        KeyBinding::new("secondary-k", FocusSearch, context),
        KeyBinding::new("secondary-r", ReloadFactory, context),
        KeyBinding::new("secondary-v", crate::PasteData, context),
        KeyBinding::new("down", SelectNext, Some(LIST_KEYS)),
        KeyBinding::new("j", SelectNext, Some(LIST_KEYS)),
        KeyBinding::new("up", SelectPrevious, Some(LIST_KEYS)),
        KeyBinding::new("k", SelectPrevious, Some(LIST_KEYS)),
        KeyBinding::new("left", SelectLeft, Some(LIST_KEYS)),
        KeyBinding::new("right", SelectRight, Some(LIST_KEYS)),
        KeyBinding::new("tab", SwitchColumn, Some(LIST_KEYS)),
        KeyBinding::new("enter", OpenSelected, Some(LIST_KEYS)),
        KeyBinding::new("p", OpenPost, Some(LIST_KEYS)),
        KeyBinding::new("c", CopyText, Some(LIST_KEYS)),
        KeyBinding::new("i", CopyImage, Some(LIST_KEYS)),
        KeyBinding::new("o", OpenStory, Some(LIST_KEYS)),
        KeyBinding::new("x", PrimaryAction, Some(LIST_KEYS)),
        KeyBinding::new("s", TriageSkip, Some(LIST_KEYS)),
        KeyBinding::new("secondary-enter", PrimaryAction, Some(LIST_KEYS)),
        KeyBinding::new("a", WallAll, Some(LIST_KEYS)),
        KeyBinding::new("m", WallMine, Some(LIST_KEYS)),
        KeyBinding::new("f", WallFound, Some(LIST_KEYS)),
        // Text fields handle Escape first; the note editor lets it through to close
        // the capture panel.
        KeyBinding::new("escape", Back, context),
        KeyBinding::new("down", ResultsFromSearch, Some("DeckSearch")),
    ]);
}

pub enum DeckEvent {
    /// Open a file path or URL in the viewer.
    OpenData(String),
    /// Save a link typed or pasted into the search field.
    Capture(web_links::Capture),
    OpenFile,
}

/// What the command line asks the Deck to show once Factory has loaded.
#[derive(Clone, Debug, Default)]
pub struct Startup {
    pub select: Option<String>,
    pub post: bool,
    /// The Post panel's channel tab (`--channel bluesky`).
    pub channel: Option<Channel>,
    /// Open the Bluesky confirm step (screenshots; nothing is sent).
    pub confirm_post: bool,
    /// Open the accounts sheet.
    pub accounts: bool,
    /// Run the post tool's dry run for the selected story's channel.
    pub check_tool: bool,
    /// Open the selected item as Enter would (a capture's panel).
    pub open: bool,
}

pub struct DeckView {
    pub state: DeckState,
    pub factory: Factory,
    pub factory_dir: PathBuf,
    /// Factory is being read on a background thread.
    pub loading: bool,
    /// Captures from the Library, newest first.
    pub found: Vec<FoundItem>,
    /// "Today" for ages (`DATADECK_TODAY` fixes it).
    pub today: NaiveDate,
    pub focus: FocusHandle,
    pub mine_scroll: UniformListScrollHandle,
    pub wall_scroll: UniformListScrollHandle,
    /// Columns in the Wall's last render, for moving up and down the grid.
    pub wall_cols: Cell<usize>,
    /// The window's width at the last render; narrow windows drop columns and labels.
    pub width: Cell<f32>,
    /// The Library owns captures, their note editors and note saving.
    library: Entity<LibraryView>,
    search: Entity<UrlInput>,
    /// Focus the capture panel's note editor as soon as it exists.
    focus_note: bool,
    /// The capture whose note was last asked of the Library, so a note still
    /// loading is not asked for again on every render.
    note_asked: Option<i64>,
    /// Scroll to the selection on the next render, once the list has its rows.
    scroll_pending: Cell<bool>,
    /// Focus to move on the next render (search events arrive without a window).
    focus_list: bool,
    startup: Option<Startup>,
    notice: Option<String>,
    load_task: Option<Task<()>>,
    /// When Factory was last read; `None` until the Deck is first shown.
    loaded_at: Option<Instant>,
    /// Decoded charts, with the file's modification time when it was read.
    thumbs: HashMap<(PathBuf, ThumbSize), (Option<SystemTime>, Arc<Image>)>,
    /// A brief confirmation ("Copied") for the item it was about.
    pub flash: Option<(ItemId, String)>,
    flash_task: Option<Task<()>>,
    /// The Bluesky account, without its password; `None` when none is set up.
    pub account: Option<crate::bluesky::account::Account>,
    /// `posts.jsonl`: posts made from DataDeck.
    pub posts: Vec<crate::bluesky::record::PostRecord>,
    accounts: Option<accounts::AccountSheet>,
    focus_accounts: bool,
    /// The owner's post tool, when it and `node` are on this Mac.
    pub tool_config: Option<crate::post_tool::ToolConfig>,
    /// The post tool's last dry run or post, for one story and channel.
    pub tool: Option<flow::ToolRun>,
    tool_task: Option<Task<()>>,
}

impl EventEmitter<DeckEvent> for DeckView {}

impl Focusable for DeckView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl DeckView {
    pub fn new(
        state: DeckState,
        startup: Startup,
        library: Entity<LibraryView>,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = state.query.clone();
        let search = cx.new(|cx| {
            let mut field = UrlInput::search(SEARCH_HINT, cx);
            field.set_text(query, cx);
            field
        });
        cx.subscribe(&search, |this, _, event, cx| this.search_event(event, cx))
            .detach();
        Self {
            state,
            factory: Factory::default(),
            factory_dir: factory::factory_dir(),
            loading: false,
            found: Vec::new(),
            today: today(),
            focus: cx.focus_handle(),
            mine_scroll: UniformListScrollHandle::new(),
            wall_scroll: UniformListScrollHandle::new(),
            wall_cols: Cell::new(5),
            width: Cell::new(1280.),
            library,
            search,
            focus_note: false,
            note_asked: None,
            scroll_pending: Cell::new(false),
            focus_list: false,
            startup: Some(startup),
            notice: None,
            load_task: None,
            loaded_at: None,
            thumbs: HashMap::new(),
            flash: None,
            flash_task: None,
            // Read once here (an environment check, a preference and a Keychain
            // lookup of attributes only, never the password), so a scripted launch
            // can show the Bluesky actions at once.
            account: crate::bluesky::account::status().unwrap_or_default(),
            posts: crate::bluesky::record::path()
                .map(|p| crate::bluesky::record::read(&p))
                .unwrap_or_default(),
            accounts: None,
            focus_accounts: false,
            tool_config: crate::post_tool::config(),
            tool: None,
            tool_task: None,
        }
    }

    /// The Deck came into view: read Factory the first time, and give an open
    /// capture panel its note editor back (leaving for the Library clears it).
    pub fn shown(&mut self, cx: &mut Context<Self>) {
        if self.loaded_at.is_none() && !self.loading {
            self.load_factory(cx);
        }
        if let Some(id) = self.state.capture {
            // The Library may have selected another capture meanwhile.
            self.note_asked = None;
            self.open_capture(id, cx);
        }
    }

    /// The window became active again: move "today" on and re-read a stale Factory.
    pub fn window_activated(&mut self, cx: &mut Context<Self>) {
        let today = today();
        if today != self.today {
            self.today = today;
            cx.notify();
        }
        if !self.loading && self.loaded_at.is_some_and(|at| at.elapsed() >= STALE_AFTER) {
            self.load_factory(cx);
        }
    }

    /// Whether the capture panel's note editor has focus, so pasted text and images
    /// belong in it. A capture merely highlighted in the List does not take pastes.
    pub fn capture_note_focused(&self, window: &Window, cx: &App) -> bool {
        self.state.capture.is_some_and(|id| {
            self.library
                .read(cx)
                .note_editor(id)
                .is_some_and(|editor| editor.focus_handle(cx).contains_focused(window, cx))
        })
    }

    /// The view mode remembered from the last session, if any.
    pub fn saved_mode() -> Option<ViewMode> {
        crate::read_preference(VIEW_PREFERENCE).and_then(|v| ViewMode::parse(&v))
    }

    pub fn focus(&self, window: &mut Window) {
        window.focus(&self.focus);
    }

    pub fn set_found(&mut self, found: Vec<FoundItem>, cx: &mut Context<Self>) {
        self.found = found;
        self.apply_startup(cx);
        if let Some(id) = self.state.capture
            && !self.found.iter().any(|f| f.id == id)
        {
            self.state.capture = None;
        }
        self.keep_selection();
        cx.notify();
    }

    pub fn set_notice(&mut self, notice: String, cx: &mut Context<Self>) {
        self.notice = Some(notice);
        cx.notify();
    }

    /// The parsed search. A link waiting to be captured is not a search, so the
    /// lists stay as they are under the "↵ Capture" line.
    pub fn query(&self) -> Query {
        if self.search_link().is_some() {
            return Query::default();
        }
        state::parse_query(&self.state.query)
    }

    /// The link Enter in the search field would capture, if the text is one.
    pub fn search_link(&self) -> Option<web_links::Capture> {
        state::search_capture(&self.state.query)
    }

    /// Positions in `found` of the captures the search shows (all without a query).
    pub fn visible_found(&self) -> Vec<usize> {
        let texts: Vec<FoundText> = self
            .found
            .iter()
            .map(|f| FoundText {
                title: &f.title,
                host: &f.host,
                files: &f.files,
                note: &f.note,
            })
            .collect();
        state::found_hits(&texts, &self.query())
    }

    pub fn found_item(&self, id: i64) -> Option<&FoundItem> {
        self.found.iter().find(|f| f.id == id)
    }

    /// A link was saved (pasted, dropped or typed): show it at the top of Found,
    /// selected, with its note open for typing or dictation.
    pub fn captured(&mut self, id: i64, cx: &mut Context<Self>) {
        // Read the Library now: its change notification may not have reached us yet.
        self.found = self.library.read(cx).found_items();
        if !self.state.query.is_empty() {
            self.search
                .update(cx, |field, cx| field.set_text(String::new(), cx));
            self.state.query.clear();
        }
        self.state.selected = Some(ItemId::Found(id));
        self.state.detail = true;
        self.open_capture(id, cx);
        self.scroll_to_selection();
        cx.notify();
    }

    /// Shows a capture in the right column with its note editor focused.
    pub fn open_capture(&mut self, id: i64, cx: &mut Context<Self>) {
        self.state.post = None;
        self.state.capture = Some(id);
        self.library
            .update(cx, |library, cx| library.open_note(id, cx));
        self.note_asked = Some(id);
        self.focus_note = true;
        cx.notify();
    }

    /// Esc from a capture: saves the note and returns to the list. The List keeps
    /// showing the capture, since its right column always shows the selection.
    fn close_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.library
            .update(cx, |library, cx| library.flush_notes(cx));
        if self.state.mode != ViewMode::List {
            self.state.capture = None;
            self.state.detail = false;
        }
        self.focus_note = false;
        window.focus(&self.focus);
        self.scroll_to_selection();
        cx.notify();
    }

    /// Closes the capture or Post panel, if one is open.
    fn close_panel(&mut self, cx: &mut Context<Self>) -> bool {
        if self.state.mode == ViewMode::List {
            return false;
        }
        self.state.detail = false;
        if self.state.capture.is_some() {
            self.library
                .update(cx, |library, cx| library.flush_notes(cx));
            self.state.capture = None;
            self.focus_note = false;
        } else if self.state.post.is_some() {
            self.state.post = None;
        } else {
            return false;
        }
        self.scroll_to_selection();
        cx.notify();
        true
    }

    /// Esc: close the capture panel, else the Post panel, else clear the search.
    fn back(&mut self, _: &Back, window: &mut Window, cx: &mut Context<Self>) {
        if self.accounts.is_some() {
            self.close_accounts(cx);
            return;
        }
        if self
            .state
            .send
            .as_ref()
            .is_some_and(|s| s.step != state::SendStep::Sending)
        {
            self.cancel_send(cx);
            return;
        }
        if self.cancel_tool_confirm(cx) {
            return;
        }
        if self.state.capture.is_some()
            && (self.state.mode != ViewMode::List || !self.focus.is_focused(window))
        {
            self.close_capture(window, cx);
            return;
        }
        if self.close_panel(cx) {
            return;
        }
        if self.state.mode == ViewMode::Triage {
            self.set_mode(ViewMode::List, cx);
        } else if !self.state.query.is_empty() {
            self.search
                .update(cx, |field, cx| field.set_text(String::new(), cx));
            window.focus(&self.focus);
        }
    }

    /// Pasted text that is not a link: a note for the open capture, else a search.
    pub fn paste_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.capture_note_focused(window, cx) {
            self.library
                .update(cx, |library, cx| library.append_note(text, window, cx));
            return;
        }
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        self.search.update(cx, |field, cx| field.set_text(line, cx));
        self.search.read(cx).focus(window, cx);
    }

    /// Takes an image out of a capture's note and deletes its file.
    pub fn remove_image(&mut self, id: i64, path: String, cx: &mut Context<Self>) {
        self.library
            .update(cx, |library, cx| library.remove_image(id, path, cx));
    }

    pub fn open_markdown(&mut self, id: i64, cx: &mut Context<Self>) {
        self.library
            .update(cx, |library, cx| library.open_markdown(id, cx));
    }

    pub fn retry_details(&mut self, id: i64, cx: &mut Context<Self>) {
        self.library
            .update(cx, |library, cx| library.retry_details(id, cx));
    }

    fn search_event(&mut self, event: &UrlEvent, cx: &mut Context<Self>) {
        match event {
            UrlEvent::Changed(text) => {
                if *text == self.state.query {
                    return;
                }
                self.state.query.clone_from(text);
                self.keep_selection();
                self.mine_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            UrlEvent::Open(text) => match state::search_capture(text) {
                Some(link) => {
                    self.search
                        .update(cx, |field, cx| field.set_text(String::new(), cx));
                    cx.emit(DeckEvent::Capture(link));
                }
                None => self.first_result(),
            },
            // Esc in the field closes an open panel first, then clears the search.
            UrlEvent::Cancel => {
                if self.accounts.is_some() {
                    self.close_accounts(cx);
                } else if !self.close_panel(cx) {
                    self.search
                        .update(cx, |field, cx| field.set_text(String::new(), cx));
                    self.focus_list = true;
                }
            }
        }
        cx.notify();
    }

    /// Moves from the search field to the first result.
    fn first_result(&mut self) {
        self.state.selected = None;
        self.keep_selection();
        self.scroll_to_selection();
        self.focus_list = true;
    }

    pub fn tally(&self) -> factory::Tally {
        factory::tally(&self.factory.items, self.found.len())
    }

    /// The List's Mine rows for the current search and `show_all`.
    pub fn mine_rows(&self) -> Vec<ListRow> {
        state::mine_rows(&self.factory.items, &self.query(), &self.state.show_all)
    }

    /// The List's rows for the current search, filter and `show_all`.
    pub fn list_rows(&self) -> Vec<ListRow> {
        state::list_rows(
            &self.factory.items,
            &self.found_ids(),
            &self.query(),
            &self.state.show_all,
            self.state.filter,
        )
    }

    /// The ids of the captures the search keeps, in order.
    pub fn found_ids(&self) -> Vec<i64> {
        self.visible_found()
            .into_iter()
            .map(|i| self.found[i].id)
            .collect()
    }

    /// The Wall's cells for the current filter and search.
    pub fn wall_cells(&self) -> Vec<WallItem> {
        state::wall_items(
            &self.factory.items,
            &self.wall_found(),
            self.state.filter,
            &self.query(),
        )
    }

    pub fn wall_counts(&self) -> state::WallCounts {
        state::wall_counts(&self.factory.items, &self.wall_found(), &self.query())
    }

    fn wall_found(&self) -> Vec<WallCapture<'_>> {
        self.found
            .iter()
            .map(|f| WallCapture {
                text: FoundText {
                    title: &f.title,
                    host: &f.host,
                    files: &f.files,
                    note: &f.note,
                },
                captured: list::captured_day(f),
                has_image: f.thumbnail.is_some(),
                capturing: f.status == crate::library_view::FoundStatus::Fetching,
            })
            .collect()
    }

    pub fn wall_id(&self, cell: WallItem) -> ItemId {
        match cell {
            WallItem::Mine(i) => ItemId::of(&self.factory.items[i]),
            WallItem::Found(i) => ItemId::Found(self.found[i].id),
        }
    }

    fn wall_ids(&self) -> Vec<ItemId> {
        self.wall_cells()
            .into_iter()
            .map(|c| self.wall_id(c))
            .collect()
    }

    fn set_filter(&mut self, filter: Filter, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Triage || self.state.filter == filter {
            return;
        }
        self.state.filter = filter;
        self.keep_selection();
        self.wall_scroll.scroll_to_item(0, ScrollStrategy::Top);
        self.mine_scroll.scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// Moves around the Wall's grid.
    fn wall_step(&mut self, step: GridMove, cx: &mut Context<Self>) {
        let ids = self.wall_ids();
        let current = self
            .state
            .selected
            .as_ref()
            .and_then(|s| ids.iter().position(|id| id == s));
        let next = match current {
            Some(index) => state::grid_step(index, ids.len(), self.wall_cols.get(), step),
            None => 0,
        };
        if let Some(id) = ids.get(next) {
            self.state.selected = Some(id.clone());
            self.follow_selection();
        }
        self.scroll_to_selection();
        cx.notify();
    }

    /// The side panels show the selected item, so they follow the selection.
    fn follow_selection(&mut self) {
        let mut state = std::mem::take(&mut self.state);
        state.settle_panels(|id| match id {
            ItemId::Mine(..) => self.mine_item(id).is_some(),
            ItemId::Found(found) => self.found_item(*found).is_some(),
        });
        self.state = state;
    }

    /// `P`: the Post panel for the selected item.
    fn open_post(&mut self, _: &OpenPost, _: &mut Window, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Triage {
            return;
        }
        let Some(selected) = self.state.selected.clone() else {
            return;
        };
        if self.state.capture.is_some() {
            self.library
                .update(cx, |library, cx| library.flush_notes(cx));
            self.state.capture = None;
        }
        self.state.detail = true;
        self.state.post = Some(PostState::new(selected));
        cx.notify();
    }

    fn select_sideways(&mut self, step: GridMove, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Triage {
            return if step == GridMove::Left {
                self.triage_back(cx)
            } else {
                self.triage_skip(cx)
            };
        }
        // The Wall's arrows move around the grid (Tab cycles channels there); the
        // List has one column, so ← and → cycle the Post panel's channels.
        if self.state.mode == ViewMode::Wall {
            return self.wall_step(step, cx);
        }
        if self.state.post.is_some() {
            let delta = if step == GridMove::Left { -1 } else { 1 };
            self.cycle_channel(delta, cx);
        }
    }

    /// The copy for an item: from `PROMOTION.md`, or drafted from its title or note.
    pub fn draft(&self, id: &ItemId) -> Option<Draft> {
        match id {
            ItemId::Mine(..) => self
                .mine_item(id)
                .map(|item| state::mine_draft(item, self.last_post(id))),
            ItemId::Found(found) => self
                .found_item(*found)
                .map(|f| state::found_draft(&f.title, &f.url, &f.paragraph, self.last_post(id))),
        }
    }

    fn cycle_channel(&mut self, delta: isize, cx: &mut Context<Self>) {
        let Some(post) = self.state.post.clone() else {
            return;
        };
        if let Some(draft) = self.draft(&post.item)
            && let Some(post) = self.state.post.as_mut()
        {
            post.cycle_channel(&draft, delta);
            cx.notify();
        }
    }

    pub fn set_post_channel(&mut self, channel: Channel, cx: &mut Context<Self>) {
        if let Some(post) = self.state.post.as_mut() {
            post.channel = channel;
            cx.notify();
        }
    }

    /// The primary action for an item's channel, with the Deck's own Bluesky posting
    /// when the copy is drafted and an account is set up.
    pub fn primary_for(&self, id: &ItemId, channel: Channel, text: &str) -> Primary {
        if self.tool_clears(id, channel) {
            return Primary::PostViaTool;
        }
        state::primary_action(channel, text, self.can_post_bluesky(id))
    }

    /// The item and channel the copy and open keys act on: the Post panel's, or in
    /// Triage the item on screen (X).
    fn action_target(&self) -> Option<(ItemId, Channel)> {
        if self.state.mode == ViewMode::Triage {
            let id = self.triage_current()?;
            let channel = self.triage_channel(&id)?;
            return Some((id, channel));
        }
        let post = self.state.post.as_ref()?;
        Some((post.item.clone(), post.channel))
    }

    /// The channel Triage offers for a story: the first one not yet posted.
    pub fn triage_channel(&self, id: &ItemId) -> Option<Channel> {
        state::triage_channel(&self.draft(id)?)
    }

    /// The caption the panel shows for `channel` (the first channel if it has none).
    fn caption(&self, id: &ItemId, channel: Channel) -> Option<(Channel, String)> {
        let draft = self.draft(id)?;
        let copy = draft.channel(channel)?;
        Some((copy.id, copy.text.clone()))
    }

    /// Puts the caption, link included, on the clipboard.
    pub fn copy_text(&mut self, id: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        if let Some((_, text)) = self.caption(id, channel) {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
            self.flash(id, "Copied text ✓", cx);
        }
    }

    /// Puts the chart (or a capture's preview) on the clipboard as an image. A chart
    /// file is read off the main thread.
    pub fn copy_image(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        let chart = match id {
            ItemId::Mine(..) => self.mine_item(id).and_then(|item| item.chart.clone()),
            ItemId::Found(found) => {
                let image = self
                    .found_item(*found)
                    .and_then(|f| f.thumbnail.as_deref().cloned());
                return self.put_image(id, image, cx);
            }
        };
        let Some(path) = chart else {
            return self.put_image(id, None, cx);
        };
        let read = cx.background_executor().spawn(async move {
            let format = image_format(&path)?;
            Some(Image::from_bytes(format, std::fs::read(&path).ok()?))
        });
        let id = id.clone();
        cx.spawn(async move |this, cx| {
            let image = read.await;
            this.update(cx, |this, cx| this.put_image(&id, image, cx))
                .ok();
        })
        .detach();
    }

    fn put_image(&mut self, id: &ItemId, image: Option<Image>, cx: &mut Context<Self>) {
        match image {
            Some(image) => {
                cx.write_to_clipboard(ClipboardItem::new_image(&image));
                self.flash(id, "Copied image ✓", cx);
            }
            None => self.flash(id, "No image to copy", cx),
        }
    }

    /// The story's live page, a dataset's page or a capture's source page: web
    /// addresses only, since the values come from CSV and Markdown files.
    pub fn page_url(&self, id: &ItemId) -> Option<String> {
        match id {
            ItemId::Mine(..) => self.mine_item(id).and_then(|item| {
                item.url
                    .clone()
                    .filter(|u| state::is_web_url(u))
                    .or_else(|| item.promotion.as_ref().map(|p| p.url.clone()))
            }),
            ItemId::Found(found) => self.found_item(*found).map(|f| f.url.clone()),
        }
        .filter(|u| state::is_web_url(u))
    }

    pub fn open_story(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        match self.page_url(id) {
            Some(url) => cx.open_url(&url),
            None => self.flash(id, "No page to open yet", cx),
        }
    }

    /// Opens the compose page for X or Bluesky with the caption filled in (the user
    /// posts it there), or copies the text for other channels.
    pub fn primary(&mut self, id: &ItemId, channel: Channel, cx: &mut Context<Self>) {
        let Some((channel, text)) = self.caption(id, channel) else {
            return;
        };
        match self.primary_for(id, channel, &text) {
            Primary::Open { url, .. } => cx.open_url(&url),
            Primary::PostBluesky => self.start_send(id, cx),
            Primary::PostViaTool => self.confirm_tool_post(cx),
            Primary::CopyText => self.copy_text(id, channel, cx),
        }
    }

    fn flash(&mut self, id: &ItemId, text: &str, cx: &mut Context<Self>) {
        self.flash = Some((id.clone(), text.to_owned()));
        self.flash_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(1800))
                .await;
            this.update(cx, |this, cx| {
                this.flash = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// The confirmation to show for `id`, if one is showing.
    pub fn flash_for(&self, id: &ItemId) -> Option<&str> {
        self.flash
            .as_ref()
            .filter(|(about, _)| about == id)
            .map(|(_, text)| text.as_str())
    }

    fn act(&mut self, action: KeyAction, cx: &mut Context<Self>) {
        let Some((id, channel)) = self.action_target() else {
            return;
        };
        match action {
            KeyAction::CopyText => self.copy_text(&id, channel, cx),
            KeyAction::CopyImage => self.copy_image(&id, cx),
            KeyAction::OpenStory => self.open_story(&id, cx),
            KeyAction::Primary => self.primary(&id, channel, cx),
        }
    }

    /// Triage's queue (positions in `factory.items`); the first is on screen.
    pub fn triage_queue(&self) -> Vec<usize> {
        state::triage_queue(&self.factory.items, &self.state.triage_skipped)
    }

    /// The story Triage shows.
    pub fn triage_current(&self) -> Option<ItemId> {
        self.triage_queue()
            .first()
            .map(|&i| ItemId::of(&self.factory.items[i]))
    }

    /// → or S: on to the next story; nothing is recorded.
    pub fn triage_skip(&mut self, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Triage {
            self.state.triage_skip(&self.factory.items);
            cx.notify();
        }
    }

    /// ←: back to the story skipped last.
    pub fn triage_back(&mut self, cx: &mut Context<Self>) {
        self.state.triage_back();
        cx.notify();
    }

    pub fn mine_item(&self, id: &ItemId) -> Option<&MineItem> {
        let ItemId::Mine(kind, slug) = id else {
            return None;
        };
        self.factory
            .items
            .iter()
            .find(|i| i.kind == *kind && i.slug == *slug)
    }

    /// A cached thumbnail, if `request_thumbnails` has produced it.
    pub fn thumbnail(&self, path: &Path, size: ThumbSize) -> Option<Arc<Image>> {
        self.thumbs
            .get(&(path.to_owned(), size))
            .map(|(_, image)| image.clone())
    }

    /// Decodes and crops the images on a background thread, once per path and size.
    pub fn request_thumbnails(
        &mut self,
        paths: Vec<PathBuf>,
        size: ThumbSize,
        cx: &mut Context<Self>,
    ) {
        let paths: Vec<PathBuf> = paths
            .into_iter()
            .filter(|p| !self.thumbs.contains_key(&(p.clone(), size)))
            .collect();
        if paths.is_empty() {
            return;
        }
        let (tx, rx) = async_channel::unbounded();
        cx.background_executor()
            .spawn(async move {
                for path in paths {
                    let modified = thumbs::modified(&path);
                    if let Some(png) = thumbs::load(&path, size)
                        && tx.send((path, modified, png)).await.is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        // Ends when the decoder is done (the channel closes) or the view is gone.
        cx.spawn(async move |this, cx| {
            while let Ok((path, modified, png)) = rx.recv().await {
                let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));
                let stored = this.update(cx, |this, cx| {
                    this.thumbs.insert((path, size), (modified, image));
                    cx.notify();
                });
                if stored.is_err() {
                    break;
                }
            }
        })
        .detach();
    }

    pub fn select(&mut self, id: ItemId, cx: &mut Context<Self>) {
        self.state.selected = Some(id);
        self.state.detail = true;
        self.follow_selection();
        self.scroll_to_selection();
        cx.notify();
    }

    /// Opens an item: a story's live page, a dataset's DataHub page, a capture's panel.
    pub fn open(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        match id {
            ItemId::Found(found) => self.open_capture(*found, cx),
            ItemId::Mine(..) => match self
                .mine_item(id)
                .and_then(|i| i.url.clone())
                .filter(|u| state::is_web_url(u))
            {
                Some(url) => cx.open_url(&url),
                None => {
                    self.notice = Some("This item has no page to open yet.".into());
                    cx.notify();
                }
            },
        }
    }

    /// Keeps a visible selection after the search, filter or items change, and the
    /// panels in step with it.
    fn keep_selection(&mut self) {
        if self.state.mode == ViewMode::Wall {
            let ids = self.wall_ids();
            if !ids.is_empty()
                && !self
                    .state
                    .selected
                    .as_ref()
                    .is_some_and(|s| ids.contains(s))
            {
                self.state.selected = ids.first().cloned();
            }
        } else {
            let rows = self.list_rows();
            self.state.ensure_selection(&rows, &self.factory.items);
        }
        self.follow_selection();
    }

    fn scroll_to_selection(&self) {
        if self.state.mode == ViewMode::Wall {
            if let Some(index) = self
                .state
                .selected
                .as_ref()
                .and_then(|s| self.wall_ids().iter().position(|id| id == s))
            {
                let row = index / self.wall_cols.get().max(1);
                self.wall_scroll.scroll_to_item(row, ScrollStrategy::Top);
            }
            return;
        }
        if let Some(row) = self
            .state
            .selected_row(&self.list_rows(), &self.factory.items)
        {
            self.mine_scroll.scroll_to_item(row, ScrollStrategy::Top);
        }
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Wall {
            let step = if delta < 0 {
                GridMove::Up
            } else {
                GridMove::Down
            };
            return self.wall_step(step, cx);
        }
        let rows = self.list_rows();
        self.state.move_selection(delta, &rows, &self.factory.items);
        self.follow_selection();
        self.scroll_to_selection();
        cx.notify();
    }

    /// Tab: the Post panel's next channel.
    fn next_channel(&mut self, cx: &mut Context<Self>) {
        if self.state.post.is_some() {
            self.cycle_channel(1, cx);
        }
    }

    fn open_selected(&mut self, cx: &mut Context<Self>) {
        if self.state.mode == ViewMode::Triage {
            return self.act(KeyAction::Primary, cx);
        }
        if let Some(id) = self.state.selected.clone() {
            self.open(&id, cx);
        }
    }

    /// Shows or caps a long Mine group.
    pub fn toggle_show_all(&mut self, group: factory::MineGroup, cx: &mut Context<Self>) {
        if !self.state.show_all.remove(&group) {
            self.state.show_all.insert(group);
        }
        self.keep_selection();
        cx.notify();
    }

    /// Reads Factory off the main thread; the Deck shows zeros until it arrives.
    pub fn load_factory(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.loaded_at = Some(Instant::now());
        self.today = today();
        self.factory_dir = factory::factory_dir();
        let dir = self.factory_dir.clone();
        let today = self.today;
        let job = cx.background_executor().spawn(async move {
            let factory = factory::load(&dir, today);
            let modified: HashMap<PathBuf, Option<SystemTime>> = factory
                .items
                .iter()
                .filter_map(|i| i.chart.clone())
                .map(|path| {
                    let time = thumbs::modified(&path);
                    (path, time)
                })
                .collect();
            (factory, modified)
        });
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let (loaded, modified) = job.await;
            this.update(cx, |this, cx| this.finish_load(loaded, modified, cx))
                .ok();
        }));
        cx.notify();
    }

    fn finish_load(
        &mut self,
        loaded: Factory,
        modified: HashMap<PathBuf, Option<SystemTime>>,
        cx: &mut Context<Self>,
    ) {
        self.loading = false;
        self.factory = loaded;
        // Charts that changed on disk (or left Factory) are decoded again.
        self.thumbs
            .retain(|(path, _), (time, _)| modified.get(path) == Some(time));
        self.state.prune_triage_skips(&self.factory.items);
        self.apply_startup(cx);
        self.keep_selection();
        self.scroll_after_load();
        let charts: Vec<PathBuf> = self
            .factory
            .items
            .iter()
            .filter_map(|i| i.chart.clone())
            .collect();
        // Small sizes first: rows and cells show before the larger panel images.
        for size in [thumbs::ROW_THUMB, thumbs::WALL_THUMB, thumbs::POST_THUMB] {
            self.request_thumbnails(charts.clone(), size, cx);
        }
        // Triage's larger images, only for the stories it shows.
        let waiting: Vec<PathBuf> = state::triage_queue(&self.factory.items, &[])
            .into_iter()
            .filter_map(|i| self.factory.items[i].chart.clone())
            .collect();
        for size in [thumbs::NEXT_THUMB, thumbs::TRIAGE_THUMB] {
            self.request_thumbnails(waiting.clone(), size, cx);
        }
        cx.notify();
    }

    /// Applies the command line's selection once both Factory and the inbox have
    /// been read (a `found:ID` needs the captures).
    fn apply_startup(&mut self, cx: &mut Context<Self>) {
        if self.loading || self.loaded_at.is_none() || !self.library.read(cx).is_ready() {
            return;
        }
        let Some(startup) = self.startup.take() else {
            return;
        };
        if startup.accounts {
            self.open_accounts(cx);
        }
        let Some(select) = startup.select.clone() else {
            return;
        };
        let selected = ItemId::resolve(&select, &self.factory.items).filter(|id| match id {
            ItemId::Found(found) => self.found_item(*found).is_some(),
            ItemId::Mine(..) => true,
        });
        self.state.selected = selected.clone();
        match selected {
            None => self.notice = Some(format!("Nothing named “{select}” to select.")),
            Some(ItemId::Found(id)) if startup.open => self.open_capture(id, cx),
            Some(id) if startup.post || startup.confirm_post => {
                let mut post = PostState::new(id.clone());
                if let Some(channel) = startup.channel {
                    post.channel = channel;
                }
                let channel = post.channel;
                self.state.post = Some(post);
                if startup.confirm_post {
                    self.start_send(&id, cx);
                }
                if startup.check_tool {
                    self.check_with_tool(&id, channel, cx);
                }
            }
            Some(_) => {}
        }
        self.keep_selection();
        self.scroll_after_load();
    }

    /// Scrolls to the selection after a load, unless it is among the first rows. The
    /// list may not have its final height yet in that frame, and a scroll then can
    /// push a row that is already in view under the column heading.
    fn scroll_after_load(&self) {
        const FIRST_ROWS: usize = 6;
        let row = if self.state.mode == ViewMode::Wall {
            self.state
                .selected
                .as_ref()
                .and_then(|s| self.wall_ids().iter().position(|id| id == s))
                .map(|i| i / self.wall_cols.get().max(1))
        } else {
            self.state
                .selected_row(&self.list_rows(), &self.factory.items)
        };
        if row.is_some_and(|row| row >= FIRST_ROWS) {
            // In this frame the list may still have its rows from before the load.
            self.scroll_pending.set(true);
        } else if self.state.mode == ViewMode::List {
            // Captures load before Factory, so the List may have scrolled to a
            // capture that a Mine item has since replaced at the top.
            self.mine_scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
    }

    fn set_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        if self.state.mode == mode {
            return;
        }
        self.state.mode = mode;
        if mode == ViewMode::Triage {
            // Triage shows its own copy; a Post panel would hide behind it.
            self.state.post = None;
        }
        if mode == ViewMode::Wall && !self.state.detail {
            self.state.post = None;
            self.state.capture = None;
        }
        self.keep_selection();
        self.scroll_to_selection();
        if let Err(error) = crate::save_preference(VIEW_PREFERENCE, mode.as_str()) {
            self.notice = Some(format!("Could not remember the view: {error}"));
        }
        cx.notify();
    }

    fn focus_search(&mut self, _: &FocusSearch, window: &mut Window, cx: &mut Context<Self>) {
        self.search.read(cx).focus(window, cx);
        cx.notify();
    }

    fn results_from_search(
        &mut self,
        _: &ResultsFromSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.first_result();
        window.focus(&self.focus);
        self.focus_list = false;
        cx.notify();
    }

    /// Moves focus asked for by events that arrived without a window.
    fn settle_focus(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.focus_list) {
            window.focus(&self.focus);
        }
        self.focus_accounts_field(window, cx);
        if self.scroll_pending.take() {
            self.scroll_to_selection();
        }
        if self.state.capture.is_none() {
            self.note_asked = None;
        }
        if let Some(id) = self.state.capture
            && self.note_asked != Some(id)
        {
            self.note_asked = Some(id);
            self.library
                .update(cx, |library, cx| library.flush_notes(cx));
            self.library
                .update(cx, |library, cx| library.open_note(id, cx));
        }
        if self.focus_note
            && let Some(id) = self.state.capture
            && let Some(editor) = self.library.read(cx).note_editor(id)
        {
            self.focus_note = false;
            editor.focus_handle(cx).focus(window);
        }
    }

    /// The accounts sheet, when open: it takes the right column from the other panels.
    pub(crate) fn accounts_panel(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.accounts
            .as_ref()
            .map(|sheet| accounts::render(self, sheet, cx))
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.state.mode {
            ViewMode::List => list::render(self, window, cx),
            ViewMode::Wall => wall::render(self, window, cx),
            ViewMode::Triage => triage::render(self, window, cx),
        }
    }

    /// Below this window width the List drops its live-at column and the tally its
    /// longer labels.
    pub fn is_narrow(&self) -> bool {
        self.width.get() < NARROW
    }

    /// Below this width the List also drops the grey subtitle.
    pub fn is_very_narrow(&self) -> bool {
        self.width.get() < VERY_NARROW
    }

    pub(crate) fn missing_hint(&self) -> Div {
        div()
            .px(px(20.))
            .py(px(16.))
            .font_family(MONO)
            .text_size(px(12.))
            .text_color(rgb(MID))
            .child(format!(
                "No Factory directory at {}. Set DATADECK_FACTORY_DIR to point at one.",
                self.factory_dir.display()
            ))
    }

    fn notice_line(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let notice = self.notice.clone()?;
        Some(
            div()
                .id("deck-notice")
                .flex_none()
                .px(px(20.))
                .py(px(8.))
                .border_b_1()
                .border_color(rgb(RULE))
                .font_family(MONO)
                .text_size(px(12.))
                .text_color(rgb(MID))
                .cursor_pointer()
                .child(notice)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.notice = None;
                    cx.notify();
                })),
        )
    }
}

impl Render for DeckView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.settle_focus(window, cx);
        self.width.set(f32::from(window.viewport_size().width));
        // The List draws the Post or capture panel as its right column; other views
        // add the panel at the side.
        let side = (self.state.mode != ViewMode::List)
            .then(|| {
                if let Some(panel) = self.accounts_panel(cx) {
                    Some(panel)
                } else if self.state.post.is_some() && self.state.mode != ViewMode::Triage {
                    Some(post::render(self, window, cx))
                } else {
                    self.state
                        .capture
                        .map(|_| capture::render(self, window, cx))
                }
            })
            .flatten();
        div()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(rgb(PAPER))
            .text_color(rgb(INK))
            .font_family(SANS)
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|s, _: &ShowList, _, cx| s.set_mode(ViewMode::List, cx)))
            .on_action(cx.listener(|s, _: &ShowWall, _, cx| s.set_mode(ViewMode::Wall, cx)))
            .on_action(cx.listener(|s, _: &ShowTriage, _, cx| s.set_mode(ViewMode::Triage, cx)))
            .on_action(cx.listener(Self::focus_search))
            // The viewer binds ⌘K window-wide to Query; on the Deck it means search.
            .on_action(
                cx.listener(|s, _: &crate::ShowQuery, w, cx| s.focus_search(&FocusSearch, w, cx)),
            )
            .on_action(cx.listener(|s, _: &ReloadFactory, _, cx| s.load_factory(cx)))
            .on_action(cx.listener(|s, _: &SelectNext, _, cx| s.move_selection(1, cx)))
            .on_action(cx.listener(|s, _: &SelectPrevious, _, cx| s.move_selection(-1, cx)))
            .on_action(cx.listener(|s, _: &SwitchColumn, _, cx| s.next_channel(cx)))
            .on_action(
                cx.listener(|s, _: &SelectLeft, _, cx| s.select_sideways(GridMove::Left, cx)),
            )
            .on_action(
                cx.listener(|s, _: &SelectRight, _, cx| s.select_sideways(GridMove::Right, cx)),
            )
            .on_action(cx.listener(Self::open_post))
            .on_action(cx.listener(|s, _: &CopyText, _, cx| s.act(KeyAction::CopyText, cx)))
            .on_action(cx.listener(|s, _: &CopyImage, _, cx| s.act(KeyAction::CopyImage, cx)))
            .on_action(cx.listener(|s, _: &OpenStory, _, cx| s.act(KeyAction::OpenStory, cx)))
            .on_action(cx.listener(|s, _: &PrimaryAction, _, cx| s.act(KeyAction::Primary, cx)))
            .on_action(cx.listener(|s, _: &TriageSkip, _, cx| s.triage_skip(cx)))
            .on_action(cx.listener(|s, _: &WallAll, _, cx| s.set_filter(Filter::All, cx)))
            .on_action(cx.listener(|s, _: &WallMine, _, cx| s.set_filter(Filter::Mine, cx)))
            .on_action(cx.listener(|s, _: &WallFound, _, cx| s.set_filter(Filter::Found, cx)))
            .on_action(cx.listener(|s, _: &OpenSelected, _, cx| s.open_selected(cx)))
            .on_action(cx.listener(Self::back))
            .on_action(cx.listener(Self::results_from_search))
            .child(topbar::bar(self, window, cx))
            .child(topbar::tally(self, cx))
            .children(self.notice_line(cx))
            .child(
                div()
                    .id("deck-body")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    // Capture phase, so a field inside (the note editor) can take
                    // focus afterwards in its own handler.
                    .capture_any_mouse_down(cx.listener(|this, _, window, _| this.focus(window)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.body(window, cx)),
                    )
                    .children(side.map(|panel| {
                        div()
                            .w(px(420.))
                            .flex_none()
                            .border_l_1()
                            .border_color(rgb(RULE))
                            .child(panel)
                    })),
            )
    }
}

#[derive(Clone, Copy)]
enum KeyAction {
    CopyText,
    CopyImage,
    OpenStory,
    Primary,
}

/// The clipboard format for a chart file, from its extension.
fn image_format(path: &Path) -> Option<ImageFormat> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some(ImageFormat::Png),
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "gif" => Some(ImageFormat::Gif),
        "webp" => Some(ImageFormat::Webp),
        _ => None,
    }
}

/// "Today" for ages: `DATADECK_TODAY=YYYY-MM-DD` fixes it for stable screenshots.
fn today() -> NaiveDate {
    parse_today(std::env::var(TODAY_ENV).ok().as_deref())
        .unwrap_or_else(|| chrono::Local::now().date_naive())
}

fn parse_today(value: Option<&str>) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(value?.trim(), "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::parse_today;
    use chrono::NaiveDate;

    #[test]
    fn today_can_be_fixed_for_stable_ages() {
        assert_eq!(
            parse_today(Some("2026-11-28")),
            NaiveDate::from_ymd_opt(2026, 11, 28)
        );
        assert_eq!(parse_today(Some("28/11/2026")), None);
        assert_eq!(parse_today(None), None);
    }
}
