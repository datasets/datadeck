//! The Deck shell: top bar, tally and the List, Wall and Triage views over Factory
//! items (Mine) and captures (Found). Each view lives in its own file and draws into
//! the body via `render(&DeckView, window, cx)`.

mod list;
mod post;
pub mod state;
mod style;
mod topbar;
mod triage;
mod wall;

use crate::factory::{self, Factory};
use crate::web_links;
use chrono::NaiveDate;
use gpui::{prelude::*, *};
use state::{DeckState, ItemId, PostState, ViewMode};
use std::path::PathBuf;
use style::*;

actions!(
    datadeck_deck,
    [ShowList, ShowWall, ShowTriage, FocusSearch, ReloadFactory]
);

const CONTEXT: &str = "DeckShell";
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
    ]);
}

// OpenData, OpenFound and Capture are emitted by the List, search and capture packages.
#[allow(dead_code)]
pub enum DeckEvent {
    /// Open a file path or URL in the viewer.
    OpenData(String),
    /// Show a capture's notes.
    OpenFound(i64),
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
    /// Number of Found captures in the Library.
    pub found: usize,
    pub focus: FocusHandle,
    search_focus: FocusHandle,
    startup: Option<Startup>,
    notice: Option<String>,
    load_task: Option<Task<()>>,
}

impl EventEmitter<DeckEvent> for DeckView {}

impl Focusable for DeckView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl DeckView {
    pub fn new(state: DeckState, startup: Startup, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            state,
            factory: Factory::default(),
            factory_dir: factory::factory_dir(),
            loading: false,
            found: 0,
            focus: cx.focus_handle(),
            search_focus: cx.focus_handle(),
            startup: Some(startup),
            notice: None,
            load_task: None,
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

    pub fn set_found(&mut self, found: usize, cx: &mut Context<Self>) {
        if self.found != found {
            self.found = found;
            cx.notify();
        }
    }

    pub fn tally(&self) -> factory::Tally {
        factory::tally(&self.factory.items, self.found)
    }

    /// Reads Factory off the main thread; the Deck shows zeros until it arrives.
    pub fn load_factory(&mut self, cx: &mut Context<Self>) {
        self.loading = true;
        self.factory_dir = factory::factory_dir();
        let dir = self.factory_dir.clone();
        let job = cx
            .background_executor()
            .spawn(async move { factory::load(&dir, today()) });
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
        window.focus(&self.search_focus);
        cx.notify();
    }

    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.factory.missing {
            return self.missing_hint().into_any_element();
        }
        match self.state.mode {
            ViewMode::List => list::render(self, window, cx),
            ViewMode::Wall => wall::render(self, window, cx),
            ViewMode::Triage => triage::render(self, window, cx),
        }
    }

    fn missing_hint(&self) -> impl IntoElement {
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
        let post = self
            .state
            .post
            .is_some()
            .then(|| post::render(self, window, cx));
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
            .on_action(cx.listener(|s, _: &ReloadFactory, _, cx| s.load_factory(cx)))
            .child(topbar::bar(self, window, cx))
            .child(topbar::tally(self))
            .children(self.notice_line(cx))
            .child(
                div()
                    .id("deck-body")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, window, _| this.focus(window)),
                    )
                    .child(div().flex_1().min_w_0().child(self.body(window, cx)))
                    .children(post),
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
