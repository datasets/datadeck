use super::*;

impl Deck {
    /// No path opens the Deck, `--library` the bookmark library, a path the viewer.
    pub(super) fn open_initial(
        &mut self,
        launch: launch::Launch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(path) = launch.path {
            self.open_location(path, cx);
        } else if launch.library {
            self.toggle_library(&ShowLibrary, window, cx);
        } else {
            self.show_deck(&ShowDeck, window, cx);
        }
    }

    pub(super) fn show_deck(&mut self, _: &ShowDeck, window: &mut Window, cx: &mut Context<Self>) {
        self.link_probe = None;
        self.leave_library(cx);
        self.url_open = false;
        self.deck_open = true;
        // The Library reads the inbox for the Found count.
        self.library.update(cx, |v, cx| v.refresh(cx));
        // Factory is read the first time the Deck shows; leaving for the Library
        // cleared its selection, so an open capture panel asks for its note again.
        self.deck.update(cx, |deck, cx| deck.shown(cx));
        self.deck.read(cx).focus(window);
        cx.notify();
    }

    /// Whether a capture result belongs to the Deck (see `deck_captures`).
    pub(super) fn take_deck_capture(&mut self) -> bool {
        let pending = self.deck_captures > 0;
        self.deck_captures = self.deck_captures.saturating_sub(1);
        pending
    }

    pub(super) fn deck_event(
        &mut self,
        _: &Entity<DeckView>,
        event: &DeckEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            DeckEvent::OpenData(source) => self.open_location(source.clone(), cx),
            DeckEvent::Capture(item) => self.capture_link(item.clone(), cx),
            DeckEvent::OpenFile => self.choose(&OpenFile, window, cx),
        }
    }

    pub(super) fn toggle_library(
        &mut self,
        _: &ShowLibrary,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.link_probe = None;
        self.deck_open = false;
        if self.library_open {
            self.leave_library(cx);
        } else {
            self.library_open = true;
        }
        if self.library_open {
            self.url_open = false;
            self.library.update(cx, |v, cx| v.refresh(cx));
            self.library.read(cx).focus(window);
        } else if self.query_open {
            self.editor.read(cx).focus(window, cx);
        } else if self.overview_open {
            self.overview.focus_handle(cx).focus(window);
        } else if self.source.is_empty() {
            self.focus.focus(window);
        } else {
            self.active_grid().focus_handle(cx).focus(window);
        }
        cx.notify();
    }

    /// Leaves the Deck or the library for the viewer.
    pub(super) fn leave_library(&mut self, cx: &mut Context<Self>) {
        self.deck_open = false;
        if self.library_open {
            self.library.update(cx, |view, cx| view.leave(cx));
            self.library_open = false;
        }
    }

    pub(super) fn bookmark(&mut self, url: String, cx: &mut Context<Self>) {
        self.capture_link(
            web_links::Capture {
                url,
                note: String::new(),
            },
            cx,
        );
    }

    /// Saves a pasted, dropped or typed link. On the Deck the user stays there: the
    /// capture appears at the top of Found with its note open (see
    /// `DeckView::captured`), and a link to a data file also opens in the viewer as a
    /// preview. Elsewhere the Library shows the new capture, as before.
    pub(super) fn capture_link(&mut self, item: web_links::Capture, cx: &mut Context<Self>) {
        self.link_probe = None;
        self.url_open = false;
        self.error = None;
        let data = web_links::web_url(&item.url).filter(web_links::looks_like_table);
        if self.deck_open {
            self.deck_captures += 1;
            self.library
                .update(cx, |v, cx| v.capture(item.url, item.note, cx));
            if let Some(url) = data {
                self.load(url.into(), None, cx);
            }
        } else {
            self.library_open = true;
            self.focus_library = true;
            self.library
                .update(cx, |v, cx| v.capture(item.url, item.note, cx));
        }
        cx.notify();
    }

    pub(super) fn open_location(&mut self, source: String, cx: &mut Context<Self>) {
        self.link_probe = None;
        if let Some(url) = web_links::web_url(&source) {
            if !web_links::looks_like_table(&url) {
                let probe = cx
                    .background_executor()
                    .spawn(async move { web_links::is_page(&url) });
                self.link_probe = Some(cx.spawn(async move |this, cx| {
                    let is_page = probe.await;
                    let _ = this.update(cx, |s, cx| {
                        if is_page {
                            s.bookmark(source, cx)
                        } else {
                            s.load(source, None, cx)
                        }
                    });
                }));
                cx.notify();
                return;
            }
        } else if Path::new(&source)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("webloc"))
        {
            match web_links::read_webloc(Path::new(&source)) {
                Ok(link) => self.bookmark(link, cx),
                Err(e) => {
                    self.error = Some(e);
                    cx.notify();
                }
            }
            return;
        }
        self.load(source, None, cx);
    }
}
