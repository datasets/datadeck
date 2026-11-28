//! The Deck shell: top bar, tally and the List, Wall and Triage views over Factory
//! items (Mine) and captures (Found). Each view lives in its own file and draws into
//! the body via `render(&DeckView, window, cx)`.

mod capture;
mod list;
mod post;
pub mod state;
mod style;
pub mod thumbs;
mod topbar;
mod triage;
mod wall;

use crate::factory::{self, Factory, MineItem};
use crate::library_view::{FoundItem, LibraryView};
use crate::source::{UrlEvent, UrlInput};
use crate::web_links;
use chrono::NaiveDate;
use gpui::{prelude::*, *};
use state::{DeckState, FoundText, ItemId, MineRow, PostState, Query, ViewMode};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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
        OpenSelected,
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
        KeyBinding::new("left", SwitchColumn, Some(LIST_KEYS)),
        KeyBinding::new("right", SwitchColumn, Some(LIST_KEYS)),
        KeyBinding::new("tab", SwitchColumn, Some(LIST_KEYS)),
        KeyBinding::new("enter", OpenSelected, Some(LIST_KEYS)),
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
    pub found_scroll: UniformListScrollHandle,
    /// The Library owns captures, their note editors and note saving.
    library: Entity<LibraryView>,
    search: Entity<UrlInput>,
    /// Focus the capture panel's note editor as soon as it exists.
    focus_note: bool,
    /// Focus to move on the next render (search events arrive without a window).
    focus_list: bool,
    startup: Option<Startup>,
    notice: Option<String>,
    load_task: Option<Task<()>>,
    thumbs: HashMap<(PathBuf, ThumbSize), Arc<Image>>,
    thumb_tasks: Vec<Task<()>>,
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
        let mut view = Self {
            state,
            factory: Factory::default(),
            factory_dir: factory::factory_dir(),
            loading: false,
            found: Vec::new(),
            today: today(),
            focus: cx.focus_handle(),
            mine_scroll: UniformListScrollHandle::new(),
            found_scroll: UniformListScrollHandle::new(),
            library,
            search,
            focus_note: false,
            focus_list: false,
            startup: Some(startup),
            notice: None,
            load_task: None,
            thumbs: HashMap::new(),
            thumb_tasks: Vec::new(),
        };
        view.load_factory(cx);
        view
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
        self.focus_note = true;
        cx.notify();
    }

    fn close_capture(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.library
            .update(cx, |library, cx| library.flush_notes(cx));
        self.state.capture = None;
        self.focus_note = false;
        window.focus(&self.focus);
        self.scroll_to_selection();
        cx.notify();
    }

    /// Esc: close the capture panel, else the Post panel, else clear the search.
    fn back(&mut self, _: &Back, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.capture.is_some() {
            self.close_capture(window, cx);
        } else if self.state.post.is_some() {
            self.state.post = None;
            cx.notify();
        } else if !self.state.query.is_empty() {
            self.search
                .update(cx, |field, cx| field.set_text(String::new(), cx));
            window.focus(&self.focus);
        }
    }

    /// Pasted text that is not a link: a note for the open capture, else a search.
    pub fn paste_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.state.capture
            && self.library.read(cx).note_editor(id).is_some()
        {
            self.library
                .update(cx, |library, cx| library.append_note(text, window, cx));
            return;
        }
        let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
        self.search.update(cx, |field, cx| field.set_text(line, cx));
        self.search.read(cx).focus(window, cx);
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
                self.found_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            UrlEvent::Open(text) => match state::search_capture(text) {
                Some(link) => {
                    self.search
                        .update(cx, |field, cx| field.set_text(String::new(), cx));
                    cx.emit(DeckEvent::Capture(link));
                }
                None => self.first_result(),
            },
            UrlEvent::Cancel => {
                self.search
                    .update(cx, |field, cx| field.set_text(String::new(), cx));
                self.focus_list = true;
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
    pub fn mine_rows(&self) -> Vec<MineRow> {
        state::mine_rows(&self.factory.items, &self.query(), &self.state.show_all)
    }

    /// The ids of the captures the Found column shows, in order.
    pub fn found_ids(&self) -> Vec<i64> {
        self.visible_found()
            .into_iter()
            .map(|i| self.found[i].id)
            .collect()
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
        self.thumbs.get(&(path.to_owned(), size)).cloned()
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
                    if let Some(png) = thumbs::load(&path, size)
                        && tx.send((path, png)).await.is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        self.thumb_tasks.push(cx.spawn(async move |this, cx| {
            while let Ok((path, png)) = rx.recv().await {
                let image = Arc::new(Image::from_bytes(ImageFormat::Png, png));
                let stored = this.update(cx, |this, cx| {
                    this.thumbs.insert((path, size), image);
                    cx.notify();
                });
                if stored.is_err() {
                    break;
                }
            }
        }));
    }

    pub fn select(&mut self, id: ItemId, cx: &mut Context<Self>) {
        self.state.selected = Some(id);
        self.scroll_to_selection();
        cx.notify();
    }

    /// Opens an item: a story's live page, a dataset's DataHub page, a capture's panel.
    pub fn open(&mut self, id: &ItemId, cx: &mut Context<Self>) {
        match id {
            ItemId::Found(found) => self.open_capture(*found, cx),
            ItemId::Mine(..) => match self.mine_item(id).and_then(|i| i.url.clone()) {
                Some(url) => cx.open_url(&url),
                None => {
                    self.notice = Some("This item has no page to open yet.".into());
                    cx.notify();
                }
            },
        }
    }

    fn keep_selection(&mut self) {
        let rows = self.mine_rows();
        let found = self.found_ids();
        self.state
            .ensure_selection(&rows, &self.factory.items, &found);
    }

    fn scroll_to_selection(&self) {
        let found = self.found_ids();
        if let Some(index) = self.state.selected_found(&found) {
            self.found_scroll.scroll_to_item(index, ScrollStrategy::Top);
        } else if let Some(row) = self
            .state
            .selected_row(&self.mine_rows(), &self.factory.items)
        {
            self.mine_scroll.scroll_to_item(row, ScrollStrategy::Top);
        }
    }

    fn move_selection(&mut self, delta: isize, cx: &mut Context<Self>) {
        let (rows, found) = (self.mine_rows(), self.found_ids());
        self.state
            .move_selection(delta, &rows, &self.factory.items, &found);
        self.scroll_to_selection();
        cx.notify();
    }

    fn switch_column(&mut self, cx: &mut Context<Self>) {
        let (rows, found) = (self.mine_rows(), self.found_ids());
        self.state.toggle_column(&rows, &self.factory.items, &found);
        self.scroll_to_selection();
        cx.notify();
    }

    fn open_selected(&mut self, cx: &mut Context<Self>) {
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
        self.factory_dir = factory::factory_dir();
        let dir = self.factory_dir.clone();
        let today = self.today;
        let job = cx
            .background_executor()
            .spawn(async move { factory::load(&dir, today) });
        self.load_task = Some(cx.spawn(async move |this, cx| {
            let loaded = job.await;
            this.update(cx, |this, cx| this.finish_load(loaded, cx))
                .ok();
        }));
        cx.notify();
    }

    fn finish_load(&mut self, loaded: Factory, cx: &mut Context<Self>) {
        self.loading = false;
        self.factory = loaded;
        if let Some(startup) = self.startup.take() {
            self.apply_startup(startup);
        }
        self.keep_selection();
        self.scroll_to_selection();
        let charts = self
            .factory
            .items
            .iter()
            .filter_map(|i| i.chart.clone())
            .collect();
        self.request_thumbnails(charts, thumbs::ROW_THUMB, cx);
        cx.notify();
    }

    fn apply_startup(&mut self, startup: Startup) {
        let Some(select) = startup.select else { return };
        self.state.selected = ItemId::resolve(&select, &self.factory.items);
        if self.state.selected.is_none() {
            self.notice = Some(format!("Nothing named “{select}” to select."));
        } else if startup.post {
            self.state.post = self.state.selected.clone().map(PostState::new);
        }
    }

    fn set_mode(&mut self, mode: ViewMode, cx: &mut Context<Self>) {
        if self.state.mode == mode {
            return;
        }
        self.state.mode = mode;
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
        if self.focus_note
            && let Some(id) = self.state.capture
            && let Some(editor) = self.library.read(cx).note_editor(id)
        {
            self.focus_note = false;
            editor.focus_handle(cx).focus(window);
        }
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.state.mode {
            ViewMode::List => list::render(self, window, cx),
            _ if self.factory.missing => self.missing_hint().into_any_element(),
            ViewMode::Wall => wall::render(self, window, cx),
            ViewMode::Triage => triage::render(self, window, cx),
        }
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
        // The List swaps its Found column for the Post or capture panel; other views
        // add the panel at the side.
        let side = (self.state.mode != ViewMode::List)
            .then(|| {
                if self.state.post.is_some() {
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
            .on_action(cx.listener(|s, _: &SwitchColumn, _, cx| s.switch_column(cx)))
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
                    .child(div().flex_1().min_w_0().child(self.body(window, cx)))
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
