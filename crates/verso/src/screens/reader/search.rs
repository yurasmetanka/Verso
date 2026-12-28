//! Search in a book: the session (what was asked, the results, where it began)
//! and the reader's side of it: `open_search`, `open_hit`, `show_hit`,
//! `hit_shown`, `search_began`, `return_to_origin`, `on_bar`, `on_search`.
//! Results arrive in bounded batches from the book thread; only the reply for
//! the current request ID and layout generation is accepted.
//!
//! Children: `page` (the page with the field and the list), `results` (the
//! list), `snippet` (a result's lines) and `bar` (the bar on the page while
//! going through the results).
mod bar;
mod page;
mod results;
mod snippet;

use super::*;
use crate::document::{
    Position, SearchBatch, SearchHit, SearchStatus,
    thread::{Command, SearchRequest, Worker},
};
use crate::geom::Rect;
use crate::i18n::L10n;
use crate::screens::book_page::Place;
pub(super) use bar::{BarEvent, SearchBar};
pub(super) use page::{SearchEvent, SearchView};
use results::Results;

/// The page the reader showed when the user first opened a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Origin {
    pub position: Position,
    pub page: usize,
    pub generation: u64,
    /// The page's text offset, for generated page labels on the way back.
    /// Text offsets don't depend on the layout, so it stays valid across
    /// relayouts. None while the page was shown without counting.
    pub offset: Option<u64>,
}

#[derive(Default)]
pub(super) struct Session {
    pub query: String,
    request: Option<SearchRequest>,
    next_id: u64,
    pub hits: Vec<SearchHit>,
    /// None before the first search.
    pub status: Option<SearchStatus>,
    pub searched_pages: usize,
    pub pages: usize,
    pub error: Option<String>,
    /// Cancelled before finishing (sleep); resumed when search is used again.
    interrupted: bool,
    /// The last opened hit.
    pub current: Option<usize>,
    pub origin: Option<Origin>,
    /// A result on the page of the list that shows: the first, or the one
    /// opened last.
    pub list_top: usize,
    /// The list's rows. Kept while the list is closed: laying out hundreds of
    /// results takes a moment.
    results: Results,
}

impl Session {
    /// Starts a new query from the beginning of the book.
    pub fn start(&mut self, query: &str, generation: u64, worker: &Worker) {
        self.query = query.split_whitespace().collect::<Vec<_>>().join(" ");
        self.hits.clear();
        self.error = None;
        self.current = None;
        self.list_top = 0;
        self.searched_pages = 0;
        self.interrupted = false;
        if self.query.is_empty() {
            self.request = None;
            self.status = None;
            worker.send(Command::CancelSearch);
            return;
        }
        self.next_id += 1;
        let request = SearchRequest { generation, id: self.next_id };
        self.request = Some(request);
        self.status = Some(SearchStatus::Searching);
        worker.send(Command::Search { request, query: self.query.clone() });
    }

    /// Re-runs the query after a relayout or interruption. Results come back in
    /// the same order, so the opened hit, list page and origin stay meaningful.
    pub fn refresh(&mut self, generation: u64, worker: &Worker) {
        if self.request.is_none() || !self.interrupted && !self.stale(generation) {
            return;
        }
        self.refresh_after_layout(generation, worker);
    }

    /// A search queued during layout debounce can be dropped by the worker
    /// before it receives `Layout`. Reissue after that command is queued.
    pub fn refresh_after_layout(&mut self, generation: u64, worker: &Worker) {
        if self.request.is_none() {
            return;
        }
        let (current, list_top) = (self.current, self.list_top);
        let query = self.query.clone();
        self.start(&query, generation, worker);
        self.current = current;
        self.list_top = list_top;
    }

    pub fn stale(&self, generation: u64) -> bool {
        self.request.is_some_and(|r| r.generation != generation)
    }

    /// A search that runs again hasn't come to the results the list was at. A
    /// list that shows others meanwhile would move under the finger.
    fn catching_up(&self) -> bool {
        self.running() && self.list_top >= self.hits.len()
    }

    pub fn running(&self) -> bool {
        self.status == Some(SearchStatus::Searching) && !self.interrupted
    }

    pub fn cancel(&mut self, worker: &Worker) {
        if self.running() {
            worker.send(Command::CancelSearch);
            self.interrupted = true;
        }
    }

    /// True when the reply belongs to the current request.
    pub fn receive(&mut self, request: SearchRequest, result: Result<SearchBatch, String>) -> bool {
        if self.request != Some(request) || self.interrupted {
            return false;
        }
        match result {
            Ok(batch) => {
                self.hits.extend(batch.hits);
                self.searched_pages = batch.searched_pages;
                self.pages = batch.pages;
                self.status = Some(batch.status);
            }
            Err(message) => {
                log::warn!("search: {message}");
                self.error = Some(message);
                self.status = Some(SearchStatus::Finished);
            }
        }
        true
    }

    /// How much was found, for the field: "23 found", or that the search broke
    /// off after some. Empty when nothing was found: the page says that.
    fn found(&self, l10n: L10n) -> String {
        let n = self.hits.len();
        match self.status {
            _ if self.error.is_some() && n == 0 => String::new(),
            _ if self.error.is_some() => l10n.t("search-failed").into_owned(),
            Some(SearchStatus::Searching) => {
                let percent = (self.searched_pages * 100).checked_div(self.pages).unwrap_or(0);
                if n == 0 {
                    l10n.fmt("search-searching", &[("percent", percent.into())])
                } else {
                    l10n.fmt("search-found-so-far", &[("count", n.into()), ("percent", percent.into())])
                }
            }
            Some(SearchStatus::Finished) if n > 0 => l10n.count("search-found", n),
            Some(SearchStatus::Limited) => l10n.count("search-first-matches", n),
            None | Some(SearchStatus::Finished) => String::new(),
        }
    }
}

/// Which result is open, "10 of 200", and shorter; with `…` while the search
/// runs.
fn counter(session: &Session, l10n: L10n) -> [String; 2] {
    let total = if session.running() { format!("{}…", session.hits.len()) } else { session.hits.len().to_string() };
    // No hit of a new query opened yet, or while a restarted search streams
    // hits again, the opened one may not be back yet.
    match session.current {
        Some(current) if current < session.hits.len() => counter_forms(current + 1, total, l10n),
        _ => [total.clone(), total],
    }
}
fn counter_forms(current: usize, total: String, l10n: L10n) -> [String; 2] {
    let short = format!("{current}/{total}");
    [l10n.fmt("search-counter", &[("current", current.into()), ("total", total.into())]), short]
}

/// The hit › opens: the first one when none of this query's is open.
fn next_hit(session: &Session) -> usize {
    session.current.map_or(0, |c| c + 1)
}

impl Reader {
    /// Opens Search from the page or the menu: Contents and Notes start afresh
    /// from there.
    pub(super) fn open_search(&mut self, prefill: Option<&str>, cx: &mut EventCx) {
        (self.kept_contents, self.kept_notes) = (None, None);
        self.show_search(prefill, cx);
    }
    pub(super) fn show_search(&mut self, prefill: Option<&str>, cx: &mut EventCx) {
        let generation = self.cache.generation;
        let query = prefill.map(|q| q.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
        if !query.is_empty() {
            self.store.typed().add_search(SearchedIn::Book(&self.id), &query);
        }
        if !query.is_empty() && query != self.search.query {
            self.start_query(&query);
        } else {
            self.search.refresh(generation, &self.worker);
        }
        self.selection.clear();
        let open = page::Open {
            screen: self.screen,
            setup: self.page_setup(cx.now),
            store: &self.store,
            book: &self.id,
            rtl: self.book_rtl(),
            l10n: cx.l10n,
        };
        let typing = self.search.query.is_empty();
        let view = SearchView::new(cx.theme, open, &mut self.search, typing);
        self.overlay = Overlay::Search(Box::new(view));
        cx.redraw();
    }
    /// Opens hit `index`; `unfold` shows the bar large (from the list) rather
    /// than keeping its size (stepping from the bar).
    pub(super) fn open_hit(&mut self, index: usize, unfold: bool, cx: &mut EventCx) {
        let Some(hit) = self.search.hits.get(index).cloned() else { return };
        let Some(shown) = self.shown.clone() else { return };
        // During a relayout the page numbers are about to change: queue the
        // hit's stable text position, like any other jump.
        let relayout = self.layout.busy();
        if !relayout && self.search.stale(self.cache.generation) {
            return;
        }
        let shown_offset = self.shown_offset();
        self.search.origin.get_or_insert_with(|| Origin {
            position: shown.position.clone(),
            page: shown.number,
            generation: shown.generation,
            offset: shown_offset,
        });
        self.search.current = Some(index);
        // The search bar has the way back from hits.
        self.back = None;
        self.overlay = Overlay::None;
        let hand = self.hand();
        let bar = self.search_bar.get_or_insert_with(|| SearchBar::new(cx.theme, self.screen, hand, cx.l10n));
        if unfold {
            bar.open()
        } else {
            bar.step()
        }
        self.highlight = None;
        self.highlight_found = None;
        if self.jump_position(Some(hit.page), hit.range.start.clone(), cx) && !relayout {
            self.next_highlight += 1;
            let request = SelectionRequest {
                generation: self.cache.generation,
                page: hit.page,
                id: HIGHLIGHT_ID | self.next_highlight,
            };
            self.highlight_pending = Some(request);
            let query = if self.pdf.is_some() {
                SelectionQuery::Boxes { at: hit.range.start.clone(), boxes: hit.boxes.clone() }
            } else {
                SelectionQuery::Range(hit.range.clone())
            };
            self.worker.send(Command::Select { request, query });
        }
        cx.redraw();
    }
    /// Highlights a search hit on the displayed page.
    pub(super) fn show_hit(&mut self, request: SelectionRequest, rects: Vec<Rect>) {
        if let Some(bar) = &mut self.search_bar {
            bar.settle(&rects);
        }
        self.highlight = Some((request, rects));
    }
    /// The highlight of a search hit for `request` fits the displayed page
    /// in the current layout (and, in a PDF, the part `at` names).
    pub(super) fn hit_shown(&self, request: SelectionRequest, at: &Position) -> bool {
        if self.layout.busy() {
            return false;
        }
        self.shown.as_ref().is_some_and(|p| {
            (p.generation, p.number) == (self.cache.generation, request.page)
                && p.generation == request.generation
                && (self.pdf.is_none() || pdf::parse_position(at).is_some_and(|(_, part)| part == p.part))
        })
    }
    /// The number of the page where the search began, for the way back to it.
    /// None when it isn't known, as after a new layout.
    pub(super) fn search_began(&self) -> Option<String> {
        let origin = self.search.origin.as_ref()?;
        let numbering = self.page_numbering();
        let known = origin.generation == self.cache.generation || numbering.uses_generated() && origin.offset.is_some();
        numbering.point_label(origin.page, origin.offset).filter(|_| known)
    }
    fn return_to_origin(&mut self, cx: &mut EventCx) {
        let Some(origin) = self.search.origin.clone() else { return };
        let page = (origin.generation == self.cache.generation).then_some(origin.page);
        if self.jump_position(page, origin.position, cx) {
            self.search.origin = None;
            self.search_bar = None;
            self.highlight = None;
            self.highlight_pending = None;
            self.highlight_found = None;
            self.overlay = Overlay::None;
        }
        cx.redraw();
    }
    pub(super) fn on_bar(&mut self, event: BarEvent, cx: &mut EventCx) {
        // After a relayout the old hits are useless, so restart first; during
        // the layout debounce the book thread would drop that, so on_tick
        // restarts it once Layout is queued and a hit opened meanwhile goes by
        // its text position. After a sleep interruption the hits are still
        // valid: step through them, then restart the search so it streams the
        // rest. Closing the bar or returning never restarts it.
        let restart = matches!(event, BarEvent::Previous | BarEvent::Next) && self.layout.due().is_none();
        let stale = self.search.stale(self.cache.generation);
        if restart && stale {
            self.search.refresh(self.cache.generation, &self.worker);
        }
        match event {
            BarEvent::Previous => {
                if let Some(current) = self.search.current.filter(|&c| c > 0) {
                    self.open_hit(current - 1, false, cx);
                }
            }
            BarEvent::Next => self.open_hit(next_hit(&self.search), false, cx),
            BarEvent::Results => self.open_search(None, cx),
            BarEvent::Return => self.return_to_origin(cx),
            BarEvent::Stay => {
                self.search.origin = None;
                self.search_bar = None;
                self.highlight = None;
                self.highlight_pending = None;
                self.highlight_found = None;
            }
            BarEvent::Fold | BarEvent::Unfold => {
                if let Some(bar) = &mut self.search_bar {
                    bar.set_folded(matches!(event, BarEvent::Fold));
                }
            }
        }
        if restart && !stale {
            self.search.refresh(self.cache.generation, &self.worker);
        }
    }
    /// Places the bar on the page again, as large or small as it is: for
    /// another font, or the other hand.
    pub(super) fn rebuild_search_bar(&mut self, t: &Theme) {
        let hand = self.hand();
        if let Some(bar) = &mut self.search_bar {
            let folded = bar.folded();
            *bar = SearchBar::new(t, self.screen, hand, self.store.l10n());
            bar.set_folded(folded);
        }
    }
    /// A new query: the old one's hit mark goes, but the bar and the way
    /// back to where searching began stay until a hit of the new one opens.
    fn start_query(&mut self, query: &str) {
        self.search_redraw = None;
        self.highlight = None;
        self.highlight_pending = None;
        self.highlight_found = None;
        self.search.start(query, self.cache.generation, &self.worker);
    }
    pub(super) fn on_search(&mut self, event: SearchEvent, cx: &mut EventCx) {
        match event {
            SearchEvent::Go(Place::Page) if self.search.origin.is_some() => self.return_to_origin(cx),
            SearchEvent::Go(place) => self.go_to_place(place, cx),
            // The caller opens them.
            SearchEvent::QuickSettings => {}
            SearchEvent::Submit(query) => self.start_query(&query),
            // The bar on the page still goes through the results.
            SearchEvent::Cleared if self.search_bar.is_some() => {}
            SearchEvent::Cleared => self.start_query(""),
            SearchEvent::Open(index) => self.open_hit(index, true, cx),
        }
        cx.redraw();
    }
}

#[cfg(test)]
pub(super) use tests::wide_fills;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::TextRange;

    pub(super) fn hit(before: &str, matched: &str, after: &str) -> SearchHit {
        SearchHit {
            range: TextRange { start: Position("s".into()), end: Position("e".into()) },
            page: 3,
            before: before.into(),
            matched: matched.into(),
            after: after.into(),
            boxes: Vec::new(),
            offset: None,
        }
    }

    /// The small bar never draws over text: only under it, where the page has
    /// a bottom bar, or in the bottom millimetre when that is off.
    #[test]
    fn a_folded_bar_draws_only_in_the_bottom_bar_or_on_the_edge() {
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        use crate::page_layout::{Margins, PageLayout, ProgressLine};
        use crate::ui::theme::PAPER;
        let default = PageLayout::default();
        let low = PageLayout { progress: ProgressLine::Top, text_to_footer: true, ..default.clone() };
        let high = PageLayout { margins: Margins { bottom: 12, ..default.margins }, ..default.clone() };
        let mut off = default.clone();
        off.bottom.on = false;
        // The heights of the screen and its density, and what the bar gets.
        for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 150)] {
            let t = Theme::for_dpi(dpi);
            let screen = Rect::new(0, 0, w, h);
            let session = Session {
                query: "a long query that cannot fit before the counter ".repeat(3),
                hits: vec![hit("a ", "Ada", " b"); 200],
                current: Some(9),
                ..Session::default()
            };
            for (name, layout) in [("default", &default), ("low", &low), ("high", &high), ("off", &off)] {
                let page = layout.geometry(w, h, dpi as f32);
                let free = if name == "off" { t.mm(1.0) } else { page.bottom.min(t.mm(7.8)) };
                let inside = screen.split_bottom(free).0;
                let mut canvas = Canvas::new(w as u32, h as u32);
                canvas.fill(PAPER);
                let mut bar = SearchBar::new(&t, screen, Side::Right, L10n::default());
                bar.set_folded(true);
                bar.place_folded(&page, &t);
                assert_eq!(bar.small().is_some(), name != "off", "{name}");
                for touch in bar.folded_touch() {
                    assert!(touch.h >= t.target && touch.w >= t.target, "{name}: {touch:?}");
                }
                let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
                let mut hints = vec![];
                let cx = &mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
                bar.draw(cx, &session, Some("95"));
                let pixels = canvas.gray_data();
                let ink = |r: Rect| {
                    (r.y..r.bottom())
                        .flat_map(|y| (r.x..r.right()).map(move |x| pixels[(y * w + x) as usize]))
                        .filter(|&p| p < PAPER)
                        .count()
                };
                let all = ink(screen);
                assert!(all > 0);
                assert_eq!(ink(inside), all, "{name} at {w}×{h}: nothing outside {inside:?}");
            }
        }
    }

    /// The large bar's buttons stand apart and on the screen, wherever it is.
    #[test]
    fn everything_on_the_bar_can_be_tapped_on_every_screen() {
        for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 167), (800, 600, 167), (1860, 2480, 300)] {
            let t = Theme::for_dpi(dpi);
            for hand in [Side::Right, Side::Left] {
                let bar = SearchBar::new(&t, Rect::new(0, 0, w, h), hand, L10n::default());
                let mut controls = bar.controls();
                // For the left hand the arrows come first.
                if hand == Side::Left {
                    controls.rotate_right(2);
                }
                for (i, r) in controls.iter().enumerate() {
                    assert!(r.h >= t.target && r.w >= t.mm(8.0), "{i} at {w}×{h}: {r:?}");
                    assert_eq!(bar.rect().intersect(r), Some(*r));
                }
                assert!(controls.windows(2).all(|pair| pair[0].right() < pair[1].x), "{controls:?}");
                assert!(controls.iter().all(|r| r.intersect(&bar.line_touch()).is_none()));
                assert!(bar.line_touch().h >= t.target);
            }
        }
    }

    #[test]
    fn session_accepts_only_current_replies_and_refreshes_stale_layouts() {
        let (worker, commands) = Worker::recording_stub();
        let mut session = Session::default();
        session.start("  Ada   Lovelace ", 4, &worker);
        assert_eq!(session.query, "Ada Lovelace");
        let first = match commands.try_recv().unwrap() {
            Command::Search { request, query } => {
                assert_eq!(query, "Ada Lovelace");
                request
            }
            _ => panic!("expected a search"),
        };
        let batch = |n: usize, status| SearchBatch {
            hits: (0..n).map(|_| hit("", "Ada", "")).collect(),
            searched_pages: 5,
            pages: 10,
            status,
        };
        assert!(session.receive(first, Ok(batch(2, SearchStatus::Searching))));
        let l10n = L10n::default();
        assert_eq!(session.found(l10n), "2 found, 50%");
        let broken = Session { hits: vec![hit("", "Ada", "")], error: Some("broken".into()), ..Session::default() };
        assert_eq!(broken.found(l10n), "Couldn’t search this book", "not all of them");
        session.current = Some(1);
        session.start("other", 4, &worker);
        assert!(!session.receive(first, Ok(batch(3, SearchStatus::Finished))), "obsolete request");
        assert!(session.hits.is_empty() && session.current.is_none());
        let second = match commands.try_recv().unwrap() {
            Command::Search { request, .. } => request,
            _ => panic!("expected a search"),
        };
        assert!(second.id > first.id);
        session.cancel(&worker);
        assert!(matches!(commands.try_recv(), Ok(Command::CancelSearch)));
        assert!(!session.receive(second, Ok(batch(1, SearchStatus::Finished))), "cancelled before sleep");
        // Using search again resumes an interrupted or relaid-out session,
        // keeping the opened hit.
        session.current = Some(0);
        session.refresh(4, &worker);
        let third = match commands.try_recv().unwrap() {
            Command::Search { request, .. } => request,
            _ => panic!("expected a resumed search"),
        };
        assert_eq!(session.current, Some(0));
        assert!(session.receive(third, Ok(batch(1, SearchStatus::Finished))));
        assert_eq!(session.found(l10n), "1 found");
        session.refresh(4, &worker);
        assert!(commands.try_recv().is_err(), "fresh results are kept");
        session.refresh(5, &worker);
        assert!(matches!(
            commands.try_recv(),
            Ok(Command::Search { request: SearchRequest { generation: 5, .. }, .. })
        ));
        assert!(session.stale(4) && !session.stale(5));
        session.start("   ", 5, &worker);
        assert!(matches!(commands.try_recv(), Ok(Command::CancelSearch)));
        assert_eq!(session.found(l10n), "");
    }

    /// The results of a search, what was searched before, and the keyboard.
    pub(in crate::screens::reader) fn wide_fills(t: &Theme, screen: Rect, hand: Side) -> Vec<crate::ui::fit::Fills> {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        for query in ["Ada", "Hosmer", "Selden"] {
            store.typed().add_search(SearchedIn::Book("book"), query);
        }
        let found = Session {
            query: "Ada".into(),
            hits: vec![hit("a ", "Ada", " b"); 60],
            status: Some(SearchStatus::Finished),
            ..Session::default()
        };
        let mut all = Vec::new();
        for (mut session, typing) in [(found, false), (Session::default(), false), (Session::default(), true)] {
            let places = crate::screens::book_page::places(crate::screens::reader_menu::BookKind::Text, true, hand);
            let setup =
                crate::screens::book_page::Setup { places, twelve_hours: false, hand, side: hand, now: Instant::now() };
            let open = page::Open { screen, setup, store: &store, book: "book", rtl: false, l10n: L10n::default() };
            let mut view = SearchView::new(t, open, &mut session, typing);
            let toc: Arc<[TocEntry]> = Arc::from([]);
            all.push(crate::ui::fit::drawn("Search in the book", t, screen, |cx| {
                view.draw(cx, &mut session, &toc, Some("7"), None)
            }));
        }
        all
    }
}
