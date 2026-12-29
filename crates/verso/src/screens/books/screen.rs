//! `impl Screen` for `Books`: drawing, keys, ticks, background work,
//! sleep and wake, and the sleep picture or cover.
use super::*;
use crate::library::home::Status;
use crate::screens::sleep_line::{SleepLine, Under};
use crate::store::SleepBackground;

impl Books {
    /// Beside Library's page buttons: how many folders and books are listed
    /// here, not those inside the folders. A scan is told in a toast
    /// (`rescan`) or by `draw_finding`, not here.
    #[cfg(test)]
    pub(super) fn library_subtitle(&self) -> String {
        self.library_subtitle_with(self.l10n)
    }
    pub(super) fn library_subtitle_with(&self, l10n: L10n) -> String {
        if self.in_groups() {
            self.group_subtitle(l10n)
        } else {
            smart_counts(self.folders.len(), self.books.len(), l10n)
        }
    }
    /// A question that waits for its frame to be on screen: before its count
    /// is asked for, or what was accepted is done.
    fn waiting_question(&self) -> Option<&Question<ConfirmRequest>> {
        let Some(Overlay::Ask(question)) = &self.overlay else { return None };
        matches!(question.stage, Stage::Counting(None) | Stage::Working).then_some(question)
    }
    /// Where the keys under a folder's name start: what would be cut there
    /// isn't drawn. Search has its own room above its keyboard.
    pub(super) fn keys_top(&self) -> i32 {
        if let Some(Overlay::Name(naming)) = &self.overlay { naming.keyboard.rect().y } else { i32::MAX }
    }
    /// The one menu, panel or sheet over the page.
    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if cx.bare {
            return;
        }
        if self.overlay.is_some() {
            cx.take_touches();
        }
        match &mut self.overlay {
            Some(Overlay::Menu(_, panel)) => panel.draw(cx),
            Some(Overlay::Browse(panel)) => panel.draw(cx),
            Some(Overlay::SameName(panel)) => panel.draw(cx),
            Some(Overlay::Name(naming)) => naming.draw(cx),
            Some(Overlay::News(panel)) => panel.draw(cx),
            Some(Overlay::Stopped(panel)) => panel.draw(cx),
            Some(Overlay::Jump(jump)) => jump.draw(cx),
            Some(Overlay::Ask(question)) => question.draw(cx),
            None => {}
        }
    }
    /// Every page has one, but not an open book.
    fn shows_status_bar(&self) -> bool {
        self.reader.is_none()
    }
    /// A scan is on that may still find what belongs here.
    pub(super) fn finding_books(&self) -> bool {
        self.shows_nothing() && self.scanning && (self.in_groups() || (self.is_top_level() && !self.missing_shown()))
    }
    /// Library's "Finding books…", and in which folders.
    fn draw_finding(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let area = self.grid.rect();
        self.scanning_dots.draw_notice(cx, &cx.l10n.t("library-finding-books"), area);
        if self.in_groups() || self.roots.is_empty() {
            return;
        }
        let roots = self.roots.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" • ");
        let sub_y = area.y + area.h / 2 + (t.heading.line_height() / 2.0).ceil() as i32 + t.mm(2.0);
        let sub_h = ((t.small.line_height() * 2.0).ceil() as i32).min((area.bottom() - sub_y).max(0));
        if sub_h > 0 {
            let place = Rect::new(area.x, sub_y, area.w, sub_h);
            cx.paragraph(&roots, t.small.gray(INK2), place, HAlign::Center);
        }
    }
    /// The next sleep picture, or none (no ready pictures, or the one chosen
    /// doesn't load). In order, its name is saved once it's on the panel,
    /// also when it doesn't load, so the next sleep moves past it.
    fn sleep_picture(&mut self, width: u32, height: u32, settings: &crate::store::Settings) -> Option<SleepArt> {
        let order = settings.sleep_order;
        let pictures = self.library.sleep_pictures();
        let last = match order {
            SleepOrder::InOrder => std::fs::read_to_string(self.store.sleep_cache_dir().join(sleep::LAST)).ok(),
            SleepOrder::Shuffle | SleepOrder::Selected => None,
        };
        let selected = match order {
            SleepOrder::Selected => settings.sleep_picture.as_deref(),
            SleepOrder::Shuffle | SleepOrder::InOrder => None,
        };
        let ready = self.sleep_chooser.next(&pictures.ready, order, last.as_deref().map(str::trim), selected)?;
        if order == SleepOrder::InOrder {
            self.sleep_shown = Some(ready.name.clone());
        }
        match sleep::load(&ready.path, width, height, self.store.color_mode()) {
            Ok(picture) => Some(SleepArt::Picture(picture, settings.sleep_background)),
            Err(e) => {
                log::warn!("sleep picture unavailable: {e:#}");
                None
            }
        }
    }
    /// The open book's cover, or the last-read one, or its title; with the
    /// line of how far it is.
    fn sleep_cover(&self, width: u32, height: u32) -> Option<SleepArt> {
        let entry = |id: &str| self.home.books.iter().find(|e| e.book.id == id);
        let (book, status) = if let Some(reader) = &self.reader {
            let book = if self.browsing_ready {
                self.index.books.iter().find(|b| b.id == reader.book_id() && b.available)?
            } else {
                self.book(reader.book_id())?
            };
            (book, reader.status_now())
        } else if self.is_home() {
            let books = self.home.books.iter().filter(|e| e.book.available && e.status.last_opened > 0);
            let entry = books.max_by_key(|e| e.status.last_opened)?;
            (&entry.book, entry.status.clone())
        } else {
            // Only shown books have cached states. The Home summary holds the
            // most recently opened books, so together they find the newest.
            let summary: HashMap<_, _> =
                self.home.books.iter().map(|e| (e.book.id.as_str(), e.status.last_opened)).collect();
            let opened = |b: &Book| {
                let cached = self.states.get(&b.id).map_or(0, |s| s.last_opened);
                cached.max(summary.get(b.id.as_str()).copied().unwrap_or(0))
            };
            let book = self.index.books.iter().filter(|b| b.available && opened(b) > 0).max_by_key(|b| opened(b))?;
            let cached = self.states.get(&book.id);
            let summed = entry(&book.id).filter(|e| cached.is_none_or(|s| s.last_opened <= e.status.last_opened));
            let status = summed.map(|e| e.status.clone()).or_else(|| cached.map(Status::from));
            (book, status.unwrap_or_default())
        };
        let color = self.store.color_mode();
        let settings = self.store.settings();
        let fill = settings.sleep_cover_fit == crate::store::SleepFit::Fill;
        let line = SleepLine::of(&settings, book, &status, self.store.l10n());
        let strip = if line.is_some() { covers::sleep_strip(&settings, self.store.panel_dpi()) } else { 0 };
        let white = |background| background == SleepBackground::White;
        let mut ready = covers::prepared_sleep(&self.store, &covers::key(book, color, false), width, height, fill);
        // The chosen cover may not be ready yet, say just after a change: the
        // other background's, then one with other room at the bottom, where
        // the line is left out, beat the title until the worker renders it.
        let last = |p: &covers::Prepared| (p.strip != strip, p.strip != 0);
        ready.sort_by_key(|p| (last(p), white(p.background) != white(settings.sleep_cover_background)));
        for prepared in ready {
            match covers::load_sleep(&prepared.path, width, height, color) {
                Ok(image) => {
                    let (cover_width, white) = (prepared.cover_width, white(prepared.background));
                    let line = line.filter(|_| prepared.strip == strip);
                    return Some(SleepArt::Cover(image, line.map(|line| (line, Under { strip, cover_width, white }))));
                }
                Err(e) => log::debug!("prepared sleep cover unavailable: {e:#}"),
            }
        }
        let title = crate::screens::reader::book_title(book);
        Some(SleepArt::Title { title, authors: book.metadata.authors.clone(), line })
    }
}

impl Screen for Books {
    fn name(&self) -> &'static str {
        match &self.reader {
            Some(reader) => reader.name(),
            None if self.search.is_some() => "Search",
            None if self.is_home() => "Home",
            None => "Library",
        }
    }
    fn fills_canvas(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::fills_canvas)
    }
    fn keeps_canvas(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::keeps_canvas)
    }
    fn paces_flashes(&self) -> bool {
        self.reader.is_some()
    }
    fn take_page_change(&mut self) -> bool {
        let changed = std::mem::take(&mut self.page_changed);
        self.reader.as_mut().map_or(changed, Screen::take_page_change)
    }
    fn take_reader(&mut self) -> Option<KeptReader> {
        let (reader, path) = (self.reader.take()?, self.reader_path.take()?);
        Some(KeptReader { reader, path })
    }
    fn book_thread(&self) -> Option<crate::document::thread::BookThread> {
        if self.engine_error.is_some() {
            return None;
        }
        let open = self.reader.as_ref().map(Reader::open_book);
        Some(crate::document::thread::BookThread { engine: self.worker.clone(), open })
    }
    /// The index Books would show: a newer finished snapshot waiting
    /// behind Home wins over the applied one; the worker's published
    /// index covers a Books that has applied neither yet. Never a wait,
    /// and the applied index is shared, not cloned: while Home is up a
    /// partial pass must not hide the library folders a scan found, so
    /// only a finished snapshot
    /// displaces the applied index, which starts empty.
    fn library_snapshot(&self) -> Option<Arc<LibraryIndex>> {
        if let Some(snapshot) = &self.pending
            && !snapshot.partial
        {
            return Some(snapshot.index.clone());
        }
        if self.browsing_ready || !self.index.books.is_empty() {
            return Some(self.index.clone());
        }
        self.library.current_nowait()
    }
    fn relayout_state(&self, state: &mut RelayoutState) {
        state.open_book = self.open_book_id().map(str::to_owned);
        state.next_book = self.reader.as_ref().and_then(Reader::cached_next_book).cloned();
        state.library_open = self.is_in_library();
        state.library_screen = Some(self.screen);
        let page = self.grid.page;
        // A scan can have put another place on.
        let before = self.first_before_turn.filter(|&i| self.grid.page_of(i) == page);
        state.library_first = (self.is_in_library() && self.search.is_none())
            .then(|| before.unwrap_or_else(|| self.grid.first_item(page)));
        state.book_generation = self.reader.as_ref().map_or(self.generation, Reader::generation);
    }
    fn shows_light(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::shows_light)
    }
    fn sliding_light(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::sliding_light)
    }
    /// The pages, also with a panel that only offers things: not while one
    /// asks something, nor while typing, selecting or moving.
    fn allows_top_drawer(&self) -> bool {
        if let Some(reader) = &self.reader {
            return reader.allows_top_drawer();
        }
        (!self.overlay_open() || self.panel_open()) && !self.typing() && !self.choosing()
    }
    fn draw(&mut self, cx: &mut DrawCx) {
        if let Some(reader) = &mut self.reader {
            reader.draw(cx);
            return;
        }
        if self.moving.is_some() {
            self.pictures_drawn = false;
            self.draw_move_page(cx);
            self.draw_overlay(cx);
            return;
        }
        let t = cx.theme;
        self.thumbnails.home = self.is_home();
        if self.thumbnails.set_deep_blacks(self.store.settings().deep_blacks) {
            self.neighbours_due = true;
        }
        if self.is_home() {
            self.draw_home(cx);
        } else if self.search.is_some() {
            self.draw_search_page(cx);
        } else {
            self.draw_head(cx);
        }
        let mut cells = if self.is_home() { Vec::new() } else { self.grid.cells() };
        let above = self.keys_top();
        cells.retain(|(_, cell)| cell.bottom() <= above);
        self.pictures_drawn = !self.is_home() && self.has_pictures();
        if !self.is_home() {
            self.draw_headings(cx);
        }
        let later = self.asks_nothing();
        self.covers_due = false;
        if later {
            self.decode_later(t);
        }
        for (i, cell) in cells {
            if self.list() {
                self.draw_row(cx, i, cell);
                continue;
            }
            if let Some(path) = self.folders.get(i) {
                let folder = &self.collections.folders[path];
                let name = folder_name(path, cx.l10n);
                // The collision check uses the folder's own name; shared_names
                // never counts the store folder.
                let parent_line = self.shared_names.contains(&collections::name(path));
                let r = self.folder_rect(cell, parent_line, t);
                // Fields, not preview_books, so the cache can be borrowed too.
                let picks: Vec<&Book> = self
                    .previews
                    .get(path)
                    .unwrap_or_default()
                    .iter()
                    .take(self.folder_preview.slots())
                    .filter_map(|&i| self.index.books.get(i))
                    .collect();
                let tile = folder_tile::Tile {
                    mode: self.folder_preview,
                    books: &picks,
                    count: folder.count,
                    r,
                    cell,
                    name: &name,
                    subtitle: folder_subtitle(folder, cx.l10n),
                };
                let picture = folder_tile::draw_tile(cx, tile, &self.store, &mut self.thumbnails);
                if self.selection.is_none() || !self.folder_protected(path) {
                    cx.tap_cover(cell, picture);
                }
                if parent_line {
                    let context = path.parent().map(|p| p.display().to_string()).unwrap_or_default();
                    let context = path_tail(cx.text, &context, t.caption, cell.w);
                    // Under the name, to the end of the cell.
                    let y = cover_labels(r, t).1.bottom();
                    let line = Rect::new(cell.x, y, cell.w, cell.bottom() - y);
                    cx.line(&context, t.caption.gray(INK2), line, HAlign::Left);
                }
                if self.selection.is_some() {
                    self.draw_target_circle(cx, &Target::Folder(path.clone()), picture, None);
                }
                continue;
            }
            let Some(book) = self.books.get(&self.index.books, i - self.lead()) else { continue };
            let cover = self.cover_rect(cell, t);
            let tag = format_tag(book).filter(|_| self.format_tags);
            if later && self.thumbnails.is_decoding(book, cover) {
                cx.canvas.stroke_rounded_rect(cover, 0.0, cover_outline(t) as f32, INK);
                self.covers_due = true;
            } else {
                draw_cover(cx, book, cover, &self.store, &mut self.thumbnails, tag);
            }
            cx.hint(cover, RefreshMode::Ui);
            if self.selection.is_none() || !selection::book_protected(book) {
                cx.tap_cover(cell, cover);
            }
            let state = self.shown_state(book);
            let state = state.as_deref();
            let finished = state.is_some_and(|s| s.finished);
            if finished {
                draw_finished_badge(cx, cover);
            }
            // Its corner is the circle's.
            let badge = self.series_badges && self.selection.is_none();
            if let Some(number) = library::series_badge(book).filter(|_| badge) {
                draw_number_badge(cx, cover, &number);
            }
            let (bar, title) = cover_labels(cover, t);
            if let Some(fill) = progress::Fill::of(state, self.progress) {
                progress::draw(cx, bar, book.metadata.length, fill, self.progress);
            }
            cx.label(&book.metadata.title, t.text.detail, INK, title, HAlign::Left);
            if self.selection.is_some() && !selection::book_protected(book) {
                self.draw_target_circle(cx, &Target::Book(book.id.clone()), cover, None);
            }
        }
        if self.search.is_some() {
            // `draw_search_page` says what it has in place of books.
        } else if self.finding_books() {
            self.draw_finding(cx);
        } else {
            self.draw_empty(cx);
        }
        if let Some(selection) = &self.selection {
            selection.draw(cx);
        } else if self.search.is_some() {
            self.draw_search_field(cx);
        } else {
            self.nav.draw(cx);
            if !self.is_home() {
                self.draw_upper_row(cx);
            }
        }
        self.draw_overlay(cx);
        if !self.thumbnails.requests.is_empty() {
            self.library.repair(std::mem::take(&mut self.thumbnails.requests));
        }
        if let Some((id, w, h)) = self.thumbnails.take_hero_request() {
            self.library.request_hero(id, w, h);
        }
        let sizes = self.thumbnails.take_new_sizes();
        if !sizes.is_empty() {
            self.library.drew_cover_sizes(sizes);
        }
        // Home's own covers and the warm-up's own the prefetcher there.
        if !self.is_home() && std::mem::take(&mut self.neighbours_due) {
            let neighbours = self.neighbour_covers(t);
            self.thumbnails.prefetch(neighbours);
        }
    }
    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let action = self.handle_gesture(g, cx);
        if matches!(action, Action::None) && g.ends_touch() {
            self.place_synopsis(cx);
        }
        action
    }
    fn begin_batch(&mut self) {
        if let Some(reader) = &mut self.reader {
            reader.begin_batch();
        }
    }
    fn finish_batch(&mut self, cx: &mut EventCx) {
        if let Some(reader) = &mut self.reader {
            reader.finish_batch(cx);
        }
    }
    /// Page buttons turn an open book's pages; in the library they page the
    /// browsing grid as a swipe would.
    fn on_key(&mut self, key: crate::platform::KeyAction, cx: &mut EventCx) -> Action {
        self.last_input = cx.now;
        if let Some(reader) = &mut self.reader {
            return reader.on_key(key, cx);
        }
        match &mut self.overlay {
            Some(_) => {}
            None => {
                let page = if let Some(moving) = &mut self.moving {
                    moving.head.on_key(key)
                } else if self.is_home() {
                    None
                } else {
                    self.frame.head.on_key(key)
                };
                if let Some(page) = page {
                    self.go_to_page(page, cx);
                }
            }
        }
        Action::None
    }
    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if let Some(reader) = &mut self.reader {
            return reader.on_text_input(input, cx);
        }
        if let Some(Overlay::Name(naming)) = &mut self.overlay {
            match naming.edit(input, cx.theme) {
                Some(NameEvent::Submit) => self.submit_name(cx),
                Some(NameEvent::Close) => self.overlay = None,
                None => {}
            }
            cx.redraw();
            return true;
        }
        if matches!(self.overlay, Some(Overlay::Ask(_))) || self.moving.is_some() {
            return true;
        }
        if self.search.is_none() {
            return false;
        }
        // Entry overlays retain ownership until their touch is released.
        if self.overlay.is_some() || self.touching {
            return true;
        }
        if !self.typing() {
            return false;
        }
        self.edit_search(input, cx);
        self.apply_pending(cx);
        true
    }
    /// Scripted screenshots also wait for a running update check, search
    /// debounce or covers being decoded.
    fn busy(&self) -> bool {
        self.reader.as_ref().map_or(
            self.working
                || !self.pending_marks.is_empty()
                || !self.pending_deletes.is_empty()
                || self.stats_reset.borrow().running()
                || self.updates.checking()
                || self.covers_due
                || self.search.as_ref().is_some_and(|s| s.debounce_at.is_some()),
            Screen::busy,
        )
    }
    fn has_pending_work(&self) -> bool {
        if self.amazon_open.is_some() {
            return true;
        }
        self.reader.is_none()
            && self.pending_deletes.is_empty()
            && self.pending_marks.is_empty()
            && self.waiting_question().is_some()
    }
    fn run_pending_work(&mut self, cx: &mut EventCx) -> Action {
        if let Some(location) = self.amazon_open.take() {
            return self.leave_for_amazon(&crate::platform::storage::paths().temp, &location, cx);
        }
        if !self.pending_deletes.is_empty() || !self.pending_marks.is_empty() {
            return Action::None;
        }
        let Some(question) = self.waiting_question() else { return Action::None };
        match (question.stage, question.request.clone()) {
            (Stage::Working, request) => self.carry_out(request, cx),
            (_, ConfirmRequest::Delete(targets)) => self.count_delete_target(&targets, cx),
            (_, ConfirmRequest::Mark(..)) => {}
        }
        Action::None
    }
    fn deadline(&self) -> Option<std::time::Instant> {
        // A failed navigation write is reported at the next tick.
        if let Some((at, _)) = &self.navigation_error {
            return Some(*at);
        }
        if let Some(reader) = &self.reader {
            return reader.deadline();
        }
        let scanning_dots = self.showing_finding_notice().then(|| self.scanning_dots.deadline()).flatten();
        let debounce = self.search.as_ref().and_then(|s| s.debounce_at);
        let clock = self.shows_status_bar().then_some(self.clock_due).flatten();
        let held_step = if let Some(Overlay::Jump(jump)) = &self.overlay { jump.deadline() } else { None };
        [debounce, self.prelayout_at(), self.warm_at(), scanning_dots, self.count_held_until, clock, held_step]
            .into_iter()
            .flatten()
            .min()
    }
    fn has_idle_work(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::has_idle_work)
    }
    fn on_idle(&mut self, text: &mut crate::gfx::TextRenderer) -> bool {
        self.reader.as_mut().is_some_and(|r| r.on_idle(text))
    }
    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if let Some((_, error)) = self.navigation_error.take() {
            cx.toast_error(error);
        }
        if let Some(reader) = &mut self.reader {
            return reader.on_tick(cx);
        }
        if self.search.as_ref().and_then(|s| s.debounce_at).is_some_and(|at| cx.now >= at) {
            self.apply_search(cx);
        }
        if let Some(Overlay::Jump(jump)) = &mut self.overlay
            && jump.on_tick(cx.now)
        {
            cx.redraw();
        }
        if self.count_held_until.is_some_and(|at| cx.now >= at) {
            self.take_deletes(cx);
        }
        if self.warm_at().is_some_and(|at| cx.now >= at) {
            self.warm_library(cx.theme);
        }
        if self.prelayout_at().is_some_and(|at| cx.now >= at) {
            self.start_prelayout(cx);
        }
        if self.shows_status_bar() && self.clock_due.is_some_and(|at| cx.now >= at) {
            // The draw reads the time and when it next changes. At midnight
            // today's reading starts over.
            self.clock_due = None;
            self.reload_stats_label();
            cx.redraw();
        }
        if self.showing_finding_notice() {
            self.scanning_dots.ensure_started(cx.now);
            if self.scanning_dots.on_tick(cx.now) {
                cx.redraw();
            }
        } else {
            self.scanning_dots.stop();
        }
        Action::None
    }
    fn open_place(&mut self, place: crate::screens::nav::Place, cx: &mut EventCx) -> Action {
        self.go_to(place, cx)
    }
    fn open_book(&mut self, book: &crate::library::Book, cx: &mut EventCx) -> bool {
        self.open_downloaded(book, cx)
    }
    fn top_drawer_opened(&mut self, cx: &mut EventCx) {
        self.flush_navigation();
        if let Some(reader) = &mut self.reader {
            reader.top_drawer_opened(cx);
        } else if self.panel_open() {
            self.overlay = None;
            cx.redraw();
            // What waited for the panel to close.
            self.apply_pending(cx);
        }
    }
    /// Back from Settings or Wi-Fi transfer: take in the KOReader import's
    /// states, and leave a book whose file the transfer deleted.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.sync_catalogs_action(cx);
        self.reload_bulk_states(cx);
        // Settings may have changed the hand, which has Back at its side.
        self.place_controls(cx.theme);
        if self.reload_stats_label() {
            cx.redraw();
        }
        while let Some(result) = self.library.take_mark_finished() {
            self.apply_mark_finished(result, cx);
        }
        self.apply_stats_reset(cx);
        // A synopsis read that finished while Settings was up lands here.
        self.take_synopsis(cx);
        self.take_deletes(cx);
        // Settings opened a book to show a page of it, which ends the layouts
        // made ahead.
        if self.borrower_seen != self.worker.borrower() {
            self.borrower_seen = self.worker.borrower();
            self.prelayout_due = true;
        }
        let Some(reader) = &mut self.reader else { return };
        if self.reader_path.as_ref().is_none_or(|path| path.exists()) {
            reader.on_return(cx);
            return;
        }
        log::info!("open book removed: {:?}", self.reader_path);
        if let Err(e) = reader.close() {
            log::warn!("closing a removed book: {e:#}");
        }
        self.returned(cx);
        cx.toast(cx.l10n.t("library-open-book-removed"), None);
    }
    fn stats_were_reset(&mut self, cx: &mut EventCx) {
        self.reload_reset_stats(cx);
    }
    fn on_background(&mut self, cx: &mut EventCx) {
        if let Some(e) = self.navigation_writer.errors().last() {
            self.navigation_failed(e);
        }
        // Before the Home the same pass left first: a status taken here never
        // announces a finished scan whose Home isn't in hand.
        let status = self.library.take_status();
        self.scanned = self.library.scanned();
        let started_scan = self.apply_settings_changes(cx);
        if let Some((mut home, revision)) = self.library.take_home() {
            // Reading records can change after the worker assembled this summary.
            for entry in &mut home.books {
                entry.status = (&self.store.book(&entry.book.id)).into();
            }
            self.pending_home = Some(home);
            self.pending_home_revision = revision;
            self.worker_home_revision = revision;
            self.prune_changes();
        }
        if self.library.take_opened_changed() {
            self.previews.forget_order();
            self.opened_touched = true;
            if self.is_home() {
                if self.sort == Sort::RecentlyRead || self.folder_preview != FolderPreview::Icon {
                    self.warm_seq = self.warm_seq.wrapping_add(1);
                    self.warm_due = true;
                }
            } else {
                self.pending_opened = true;
            }
        }
        while let Some(result) = self.library.take_mark_finished() {
            self.apply_mark_finished(result, cx);
        }
        self.apply_stats_reset(cx);
        self.take_synopsis(cx);
        self.take_deletes(cx);
        if let Some(warm) = self.library.take_warm() {
            let waiting = self.status_waiting();
            self.apply_warm(warm, cx.theme);
            let relabelled = self.relabel_mark_all();
            // Its rows can say now how many books are finished.
            let series = self.reader.is_none() && self.at_groups() && self.navigation.browse == Browse::Series;
            if relabelled || (series && !self.is_home()) {
                cx.redraw();
            }
            if waiting && self.reader.is_none() && !self.is_home() {
                let old_grid = self.grid.rect();
                self.refresh(cx.theme);
                self.refresh_grid(cx, old_grid);
            }
        }
        let repaired = self.library.take_repaired();
        if !repaired.is_empty() {
            // Pixels change in place; no item moves beneath a touch or overlay.
            self.thumbnails.repaired(&repaired);
            // A repaired neighbour is decoded off the UI thread, not at the page turn.
            self.neighbours_due = true;
            if self.reader.is_none() {
                cx.redraw();
            }
        }
        if self.reader.is_none() {
            self.show_decoded(cx);
        }
        let heroes = self.library.take_hero_ready();
        if !heroes.is_empty() {
            self.thumbnails.hero_ready(&heroes);
            if self.reader.is_none() && self.is_home() {
                cx.redraw();
            }
        }
        self.apply_pending(cx);
        if let Some(r) = &mut self.reader {
            r.on_background(cx);
        }
        // Status only redraws an empty Library, which says whether a scan is on.
        if let Some(status) = status {
            let was_scanning = self.scanning;
            // An earlier pass ending doesn't end the asked rescan or a folder/text-file change.
            let asked = self.manual_rescan.filter(|&asked| status.rescan < asked);
            let waiting_roots = self.library_counts_scanning && self.scanned.as_ref() != Some(&self.roots);
            self.scanning = status.scanning || asked.is_some() || started_scan || waiting_roots;
            self.working = status.working || asked.is_some() || started_scan || waiting_roots;
            if !self.scanning && self.pending_home.is_none() && self.scanned.as_ref() == Some(&self.roots) {
                self.library_counts_scanning = false;
            }
            if self.reader.is_none()
                && was_scanning != self.scanning
                && !self.is_home()
                && self.search.is_none()
                && self.shows_nothing()
            {
                cx.redraw();
            }
            // A wake's rescan repeats what is already known; Refresh announces it all.
            let shown = self.wake_rescan.as_ref().filter(|_| self.manual_rescan.is_none()).map(|(_, e)| e);
            for error in &status.errors {
                if !self.errors.contains(error) && !shown.is_some_and(|shown| shown.contains(error)) {
                    log::warn!("{error}");
                    cx.toast_error(error.clone());
                }
            }
            if !status.scanning && self.wake_rescan.as_ref().is_some_and(|&(asked, _)| status.rescan >= asked) {
                self.wake_rescan = None;
            }
            if was_scanning && !self.scanning && self.manual_rescan.is_some() {
                self.manual_rescan = None;
                cx.end_working_toast();
                if status.errors.is_empty() {
                    cx.toast(cx.l10n.t("library-updated"), None);
                }
            }
            if status.missing != self.missing_roots {
                self.missing_roots = status.missing;
                if self.reader.is_none() {
                    self.refresh(cx.theme);
                    cx.redraw();
                }
            }
            self.errors = status.errors;
        }
        self.redraw_home_message(cx);
        if let Some(snapshot) = self.library.take() {
            self.receive(snapshot, cx);
        }
        self.sync_scanning_dots(cx.now);
        for reply in self.worker.drain() {
            match reply {
                Reply::Fonts(fonts) => {
                    self.fonts = fonts.clone();
                    if let Some(r) = &mut self.reader {
                        r.fonts_arrived(fonts, cx);
                    }
                }
                Reply::Error { generation: 0, message } => {
                    self.engine_error = Some(message.clone());
                    cx.toast_error(message);
                    if self.reader.is_some() {
                        self.worker.send(Command::Close);
                        self.returned(cx);
                    }
                }
                reply => self.reader_reply(reply, cx),
            }
        }
    }
    fn after_present(&mut self) {
        self.persist_navigation();
        if let Some(r) = &mut self.reader {
            r.after_present();
        }
    }
    fn set_covered(&mut self, covered: bool) {
        if let Some(r) = &mut self.reader {
            r.set_covered(covered);
        }
    }
    fn turning(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::turning)
    }
    fn tap_pending(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::tap_pending)
    }
    fn awaits_second_tap(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::awaits_second_tap)
    }
    fn take_page_turn(&mut self) -> bool {
        self.reader.as_mut().is_some_and(|r| r.take_page_turn())
    }
    fn update_prelayout(&mut self, battery: Option<crate::platform::Battery>) {
        self.prelayout_due = opening::prelayout_allowed(self.store.settings().prelayout, battery);
        if !self.prelayout_due {
            self.worker.send(Command::StopPrelayout);
        }
    }
    fn on_sleep(&mut self) {
        // A question about a taken name can wait through sleep, and power can fail meanwhile.
        self.persist_paste();
        self.flush_navigation();
        self.touching = false;
        // Nothing runs while asleep; it starts over after waking.
        self.worker.send(Command::StopPrelayout);
        self.prelayout_due = true;
        if let Some(r) = &mut self.reader {
            r.on_sleep();
        }
    }
    fn on_wake(&mut self, now: std::time::Instant) {
        // Waking is usually for reading: wait for the idle delay again.
        self.last_input = now;
        // A library folder that went missing may be back (a computer
        // restored it, or the storage is ready now).
        if !self.missing_roots.is_empty() {
            // A wake during an earlier wake's pass finds the errors cleared
            // by its start, so it keeps what that wake had shown.
            let mut shown = self.wake_rescan.take().map(|(_, shown)| shown).unwrap_or_default();
            for error in &self.errors {
                if !shown.contains(error) {
                    shown.push(error.clone());
                }
            }
            self.wake_rescan = Some((self.library.rescan_without_retry(), shown));
        }
        // A new day since the label was drawn; the wake redraws.
        self.reload_stats_label();
        // The open book asks the server for its position after a wake.
        if let Some(r) = &mut self.reader {
            r.on_wake(now);
        }
    }
    fn set_dark(&mut self, dark: bool, cx: &mut EventCx) {
        self.worker.set_dark(dark);
        if let Some(reader) = &mut self.reader {
            reader.set_dark(dark, cx);
        }
    }
    fn waiting_for_dark(&self) -> bool {
        self.reader.as_ref().is_some_and(Screen::waiting_for_dark)
    }
    /// Plain reading, or Home or Library with nothing open over them. Not
    /// Search, which a turn would close.
    fn can_auto_turn(&self) -> bool {
        match &self.reader {
            Some(reader) => reader.can_auto_turn(),
            None => self.search.is_none() && !self.overlay_open() && !self.choosing(),
        }
    }
    fn sleep_art(&mut self, width: u32, height: u32) -> Option<SleepArt> {
        let settings = self.store.settings();
        let picture = match settings.sleep_show {
            SleepShow::BookCover => false,
            SleepShow::Pictures => true,
            SleepShow::CoverWhileReading => self.reader.is_none(),
        };
        if picture && let Some(art) = self.sleep_picture(width, height, &settings) {
            return Some(art);
        }
        self.sleep_cover(width, height)
    }
    fn after_sleep_present(&mut self) {
        if let Some(name) = self.sleep_shown.take() {
            let path = self.store.sleep_cache_dir().join(sleep::LAST);
            if let Err(e) = crate::store::atomic_bytes(&path, name.as_bytes()) {
                log::warn!("saving the last sleep picture: {e:#}");
            }
        }
    }
    fn exit_refused(&mut self) {
        amazon::forget_request(&crate::platform::storage::paths().temp);
    }
    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.persist_paste();
        // A failed navigation save is shown but doesn't keep the app open.
        self.flush_navigation();
        if let Some(r) = &mut self.reader {
            r.on_quit()?;
        }
        Ok(())
    }
}
