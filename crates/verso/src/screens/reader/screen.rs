//! `impl Screen` for `Reader`: `draw`, keys, touches (through `gesture`),
//! batches, ticks, idle and background work, presenting, sleep and quit.
use super::draw::bar_data;
use super::*;

impl Screen for Reader {
    fn set_dark(&mut self, dark: bool, cx: &mut EventCx) {
        self.settings.dark_mode = dark;
        self.settings_seen = self.store.settings_saves();
        if self.dark == dark {
            return;
        }
        self.dark = dark;
        self.worker.set_dark(dark);
        self.cache.reset(self.cache.generation);
        self.opening_notice_at = None;
        if self.shown.is_none() {
            cx.redraw();
        }
        if !self.layout.busy() && self.pages > 0 {
            self.request_target();
        }
    }

    /// Plain reading only: no menu, sheet, selection or search bar. Not
    /// while the book is laid out either, so turning back and forth doesn't
    /// stack relayouts.
    fn can_auto_turn(&self) -> bool {
        !self.layout.running() && self.plain_reading()
    }
    fn waiting_for_dark(&self) -> bool {
        self.error.is_none() && self.shown.as_ref().is_some_and(|p| p.dark != self.dark)
    }

    fn fills_canvas(&self) -> bool {
        self.shown.as_ref().is_some_and(|p| p.dark == self.dark) || self.waiting_for_open()
    }

    fn keeps_canvas(&self) -> bool {
        self.waiting_for_open()
    }

    /// The lists in a book count with those outside it; its own pages have a
    /// count of their own (`Screen::paces_flashes`).
    fn take_page_change(&mut self) -> bool {
        match &mut self.overlay {
            Overlay::Contents(contents) => contents.take_turned(),
            Overlay::Highlights(notes) => notes.take_turned(),
            Overlay::Search(search) => search.take_turned(),
            _ => false,
        }
    }

    /// The bars keep the reading of the reader's last own redraw (see
    /// `draw`); only the Reader Menu, its panels, Contents,
    /// Notes and Search show it live.
    fn shows_live_battery(&self) -> bool {
        match &self.overlay {
            Overlay::Menu(_)
            | Overlay::Text(_)
            | Overlay::View(_)
            | Overlay::Layout(_)
            | Overlay::Contents(_)
            | Overlay::Search(_) => true,
            Overlay::Highlights(view) => view.on_list(),
            _ => false,
        }
    }

    fn shows_light(&self) -> bool {
        self.edge_light.shown()
    }

    fn sliding_light(&self) -> bool {
        self.edge_light.sliding()
    }

    /// Plain reading (no selection, highlight extension or search bar) and
    /// the Reader Menu and its panels, which the drawer replaces, unless the
    /// finger has the reading bar's knob.
    fn allows_top_drawer(&self) -> bool {
        let knob_held = |bars: &BookBars| bars.bar.progress.is_dragging();
        match &self.overlay {
            _ if self.peek => false,
            Overlay::Menu(menu) => !knob_held(&menu.bars),
            Overlay::Text(panel) => !panel.bars.as_ref().is_some_and(knob_held),
            Overlay::View(panel) => !knob_held(&panel.bars),
            Overlay::Layout(_) | Overlay::Contents(_) => true,
            Overlay::Highlights(view) => view.on_list(),
            Overlay::Search(view) => !view.typing(),
            // A slide down from the top of the edge ends as the swipe that
            // opens the drawer.
            _ => self.plain_reading() && !self.edge_light.sliding(),
        }
    }

    fn top_drawer_opened(&mut self, cx: &mut EventCx) {
        self.reading_mark.drop_waiting();
        self.close_light(cx);
        self.offer_answer(offer::Answer::Stay, None);
        // Settings opens from the drawer: a pending text or layout save would
        // otherwise be written over what it changes. A failure shows in the pill.
        let _ = self.flush_text_settings();
        match &mut self.overlay {
            Overlay::Menu(_) => self.overlay = Overlay::None,
            Overlay::Text(_) | Overlay::View(_) | Overlay::Layout(_) => self.close_panel(),
            Overlay::Contents(contents) => contents.close_panel(),
            Overlay::Highlights(view) => view.close_panel(),
            Overlay::Search(view) => view.close_panel(),
            _ => {}
        }
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        self.edge_light.light = cx.light;
        if self.waiting_for_open() {
            return;
        }
        let t = cx.theme;
        // The clock and battery change only with the reader's own redraws
        // (a new page, closing an overlay, wake), never with a battery poll
        // alone. The Layout panel shows them live.
        let bare = matches!(self.overlay, Overlay::None);
        if self.bars.live_due || bare && !self.bars.drawn_bare || matches!(self.overlay, Overlay::Layout(_)) {
            self.bars.clock = crate::clock::LocalTime::now();
            self.bars.battery = cx.battery;
            self.bars.live_due = false;
        }
        self.bars.drawn_bare = bare;
        if let Overlay::ImageViewer(viewer) = &mut self.overlay {
            viewer.draw(cx);
            return;
        }
        // These views paint the whole canvas. Keep the tab's hit areas and
        // shared notices up to date even when the page is hidden.
        let covered = match &self.overlay {
            Overlay::Contents(_) | Overlay::Search(_) => true,
            Overlay::Highlights(view) => !view.shows_page(),
            _ => false,
        };
        if !covered {
            self.draw_page(cx);
        }
        if self.peek || cx.bare && !covered {
            // The page as while reading: until the finger lifts, or under a
            // question that takes the place of what is over it.
            self.ways.hide();
            return;
        }
        if !matches!(self.overlay, Overlay::None) {
            // A tap beside it closes it.
            cx.take_touches();
        }
        self.draw_ways(cx);
        if self.card_visible()
            && let Some(card) = self.offer.card_mut()
        {
            card.draw(cx);
        }
        let (geometry, rtl) = (self.page_geometry(t.dpi), self.is_rtl());
        let way_back = match &self.overlay {
            Overlay::Contents(_) | Overlay::Highlights(_) => self.way_back(),
            // From the results the way back is to where the search began.
            Overlay::Search(_) if self.search.origin.is_some() => self.search_began(),
            Overlay::Search(_) => self.way_back(),
            _ => None,
        };
        match &mut self.overlay {
            Overlay::None => self.edge_light.draw(cx),
            Overlay::Menu(_) | Overlay::Text(_) | Overlay::View(_) => self.draw_in_bars(cx),
            Overlay::Layout(panel) => {
                let data = bar_data(
                    &self.toc,
                    &self.metadata,
                    &self.page_map,
                    self.shown.as_deref(),
                    self.target,
                    self.pages,
                    &self.bars,
                    stable_pages(&self.bars, self.settings.page_chars(), self.pdf.is_some()),
                    cx.l10n,
                );
                panel.draw(cx, &self.settings.page_layout, &geometry, &data, rtl);
            }
            Overlay::Contents(contents) => {
                let data = bar_data(
                    &self.toc,
                    &self.metadata,
                    &self.page_map,
                    self.shown.as_deref(),
                    self.target,
                    self.pages,
                    &self.bars,
                    stable_pages(&self.bars, self.settings.page_chars(), self.pdf.is_some()),
                    cx.l10n,
                );
                contents.draw(cx, &data, way_back.as_deref());
            }
            Overlay::Lookup(_) => self.draw_lookup(cx),
            Overlay::SelectionActions(actions) => actions.draw(cx),
            Overlay::Search(view) => {
                let numbering = page_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
                let numbers = (!self.search.stale(self.cache.generation)).then_some(numbering);
                view.draw(cx, &mut self.search, &self.toc, way_back.as_deref(), numbers);
            }
            Overlay::Highlights(_) => self.draw_notes(cx, way_back.as_deref()),
            Overlay::Footnote(_) => self.draw_footnote(cx),
            Overlay::RemoveBookmark(confirm) => confirm.draw(cx),
            Overlay::Install(sheet) => sheet.draw(cx),
            Overlay::End(end) => end.draw(cx),
            Overlay::ImageViewer(_) => {}
        }
        // Drawing the card may have taken a reply that matched another span.
        self.fit_selection();
        // Without a page, the centred message above is the only one.
        let settings_failed = self.settings_save_pending && self.settings_save_at.is_none();
        if self.shown.is_some()
            && (self.layout_notice() || self.error.is_some() || self.save_error.is_some() || settings_failed)
        {
            let message: std::borrow::Cow<'_, str> = self
                .error
                .as_deref()
                .map(std::borrow::Cow::Borrowed)
                .or_else(|| self.save_error.as_ref().map(|_| cx.l10n.t("reader-save-place-error")))
                .or_else(|| settings_failed.then(|| cx.l10n.t("reader-save-text-error")))
                .unwrap_or_else(|| cx.l10n.t("reader-laying-out"));
            // The app's own message has the same place.
            if !cx.said {
                Toast::working(message).draw(cx);
            }
        }
    }
    /// Page buttons turn pages in plain reading, like a tap on a page-turn
    /// zone, and page an open list or card as a swipe on it would; over a
    /// selection or other overlays they do nothing.
    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        self.waiting_tap_acts(cx);
        self.close_light(cx);
        if self.card_visible() {
            self.offer_answer(offer::Answer::Stay, Some(cx));
        }
        // Over the end-of-book panel, back closes it and turns back.
        if matches!(self.overlay, Overlay::End(_)) {
            if key.step() < 0 {
                self.overlay = Overlay::None;
                cx.redraw();
                self.step(key.step(), cx);
            }
            return Action::None;
        }
        let paged = match &mut self.overlay {
            Overlay::None => {
                if self.selection.selected.is_none() && !self.selection.extending && self.extension.is_none() {
                    self.step(key.step(), cx);
                }
                false
            }
            Overlay::Contents(contents) => contents.on_key(key),
            _ if self.peek => false,
            Overlay::Text(panel) => panel.on_key(key, cx.theme, &self.settings.typography),
            Overlay::Search(view) => view.on_key(key, &mut self.search),
            Overlay::Highlights(view) => view.on_key(key),
            Overlay::Lookup(lookup) => lookup.on_key(key, cx.theme),
            Overlay::Footnote(note) => note.on_key(key),
            _ => false,
        };
        if paged {
            cx.redraw();
        }
        Action::None
    }
    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let action = self.gesture(g, cx);
        // Menus, selection and lookups interrupt reading: the page shown
        // now isn't timed for reading speed.
        if !matches!(self.overlay, Overlay::None) || self.selection.selected.is_some() || self.selection.extending {
            self.bars.sampler.reset();
        }
        action
    }
    fn begin_batch(&mut self) {
        self.batching = true;
    }
    fn finish_batch(&mut self, cx: &mut EventCx) {
        self.batching = false;
        if self.pending_turn {
            self.commit_turn(cx);
        }
    }
    fn busy(&self) -> bool {
        self.annotations.resolving
            || self.offer.busy()
            || matches!(&self.overlay, Overlay::End(end) if end.busy())
            || self.language.busy()
            || self.annotations.paint_pending
            || self.annotations.importing
            || self.annotations.exporting
            || self.annotations.pending
            || self.annotations.service.is_some() && !self.annotations.ready && self.annotations.load_error.is_none()
            || matches!(&self.overlay, Overlay::Lookup(lookup) if lookup.busy())
            || matches!(&self.overlay, Overlay::Search(_)) && self.search.running()
            || self.highlight_pending.is_some()
            || self.link_pending.is_some()
            || self.image_pending.is_some()
            || self.panel_pending.is_some()
            || self.reading_mark.waiting()
            || self.jump != 0
            || self.selection.busy()
            || self.layout.busy()
            || self.awaits_page()
            || self.shown.as_ref().is_some_and(|p| p.dark != self.dark)
    }
    fn turning(&self) -> bool {
        !self.layout.busy() && self.awaits_page()
    }
    fn tap_pending(&self) -> bool {
        self.link_pending.is_some()
            || self.image_pending.is_some()
            || self.panel_pending.is_some()
            || self.reading_mark.waiting()
            || self.adjust_pending
            || self.jump != 0
    }
    fn awaits_second_tap(&self) -> bool {
        self.reading_mark.waiting()
    }
    fn deadline(&self) -> Option<Instant> {
        let step = match &self.overlay {
            Overlay::Menu(menu) => Some(menu.deadline()),
            Overlay::Contents(contents) => Some(contents.deadline()),
            Overlay::Highlights(view) => view.deadline(),
            Overlay::Search(view) => Some(view.deadline()),
            Overlay::Text(panel) => panel.deadline(),
            Overlay::View(panel) => Some(panel.deadline()),
            Overlay::Layout(panel) => panel.deadline(),
            _ => None,
        };
        let opening_dots =
            (self.shown.is_none() && self.error.is_none()).then(|| self.opening_dots.deadline()).flatten();
        [
            self.layout.due(),
            match self.layout.notice() {
                Notice::At(at) => Some(at),
                _ => None,
            },
            step,
            self.opening_notice_at,
            opening_dots,
            self.dictionary_prepare_at,
            self.language.detect_at,
            self.settings_save_at,
            self.reading_mark.deadline(),
            self.edge_light.deadline(),
        ]
        .into_iter()
        .flatten()
        .min()
    }
    fn has_idle_work(&self) -> bool {
        matches!(&self.overlay, Overlay::Lookup(lookup) if lookup.paginating())
    }
    fn on_idle(&mut self, text: &mut crate::gfx::TextRenderer) -> bool {
        if let Overlay::Lookup(lookup) = &mut self.overlay { lookup.on_idle(text) } else { false }
    }
    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.reading_mark.deadline().is_some_and(|t| cx.now >= t) {
            self.waiting_tap_acts(cx);
        }
        self.light_tick(cx);
        let clock = match &mut self.overlay {
            Overlay::Menu(menu) => menu.on_tick(cx.now),
            Overlay::Contents(contents) => contents.on_tick(cx.now),
            Overlay::Highlights(view) => view.on_tick(cx.now),
            Overlay::Search(view) => view.on_tick(cx.now),
            _ => false,
        };
        if clock {
            cx.redraw();
        }
        if let Overlay::Text(panel) = &mut self.overlay {
            let typography = self.settings.typography.clone();
            let (clock, stepped) = panel.on_tick(cx.now, &mut self.settings.typography);
            if stepped {
                self.text_changed(&typography);
            }
            if clock || stepped {
                cx.redraw();
            }
        }
        if let Overlay::View(panel) = &mut self.overlay {
            let mut view = self.pdf.clone().unwrap_or_default();
            let (clock, stepped) = panel.on_tick(cx.now, &mut view);
            if stepped {
                self.pdf_changed(view);
            }
            if clock || stepped {
                cx.redraw();
            }
        }
        if let Overlay::Layout(panel) = &mut self.overlay {
            let layout = self.settings.page_layout.clone();
            if panel.on_tick(cx.now, cx.theme, &mut self.settings.page_layout) {
                self.layout_changed(&layout);
                cx.redraw();
            }
        }
        // A failure shows in the pill.
        if self.settings_save_at.is_some_and(|t| cx.now >= t) && self.flush_text_settings().is_err() {
            cx.redraw();
        }
        if self.opening_notice_at.is_some_and(|t| cx.now >= t) {
            self.opening_notice_at = None;
            if self.shown.is_none() && self.error.is_none() {
                cx.refresh(self.screen, RefreshMode::Ui);
            }
        }
        if self.shown.is_none() && self.error.is_none() {
            if self.opening_dots.on_tick(cx.now) {
                cx.redraw();
            }
        } else {
            self.opening_dots.stop();
        }
        if self.dictionary_prepare_at.is_some_and(|t| cx.now >= t) {
            self.dictionary_prepare_at = None;
            let selection = self.dictionary_selection(&self.store.book(&self.id));
            self.dictionary_service().prepare(selection);
        }
        if self.language.detect_at.is_some_and(|t| cx.now >= t) {
            self.language.detect_at = None;
            self.start_language_detection();
        }
        if self.layout.due().is_some_and(|t| cx.now >= t) {
            // Over the Text or Layout panel, a preview: partial where the book allows.
            let preview = self.trying_text();
            let (trying, notice) = match self.layout.notice() {
                Notice::Hidden if preview => (true, Notice::At(cx.now + LAYOUT_NOTICE_DELAY)),
                notice => (preview || self.layout.trying(), notice),
            };
            self.layout = LayoutState::Running { trying, notice };
            self.send_layout(preview);
        }
        if let LayoutState::Debouncing { notice, .. } | LayoutState::Running { notice, .. } = &mut self.layout
            && matches!(notice, Notice::At(t) if cx.now >= *t)
        {
            *notice = Notice::Shown;
            cx.redraw();
        }
        Action::None
    }
    fn on_return(&mut self, cx: &mut EventCx) {
        if self.store.settings_saves() != self.settings_seen {
            let saved = self.store.settings();
            self.sync_settings(&saved);
            self.sync_lookup(&saved, cx);
            cx.redraw();
        }
        // Settings showed a page of the book in the look it was changing.
        if self.worker.take_borrowed() {
            self.relayout();
        }
        self.follow_hand(cx);
        // Dictionaries may have been downloaded.
        if matches!(self.overlay, Overlay::Lookup(_)) {
            let has_language = self.has_dictionary_for_book();
            if let Overlay::Lookup(lookup) = &mut self.overlay {
                lookup.set_language(has_language);
            }
        }
        // A pull *Sync now* asked for while Settings was on top.
        self.receive_sync(cx);
    }
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.store.settings_saves() != self.settings_seen {
            // Settings (perhaps opened over this book) saved: apply what the
            // reader reads from them on its own.
            let saved = self.store.settings();
            let before_rtl = self.is_rtl();
            let before_hide = self.effective_hide_notes();
            self.sync_settings(&saved);
            if self.is_rtl() != before_rtl || self.effective_hide_notes() != before_hide {
                cx.redraw();
            }
            self.sync_lookup(&saved, cx);
        }
        self.follow_hand(cx);
        if let Overlay::End(end) = &mut self.overlay
            && end.cover_arrived()
        {
            cx.redraw();
        }
        if let Overlay::Lookup(lookup) = &mut self.overlay {
            lookup.receive(cx);
        }
        let bookmarked = self.page_bookmarked();
        if self.annotations.drain(self.cache.generation, &self.worker, cx) {
            self.sync_annotated();
            if let Overlay::Highlights(view) = &mut self.overlay {
                let numbering = notes_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
                view.refresh(&self.annotations, numbering);
            }
            self.redraw_for_annotations(bookmarked, cx);
        }
        if let Some(result) = self.annotations.koreader.take() {
            self.koreader_checked(result, cx);
        }
        if let Some(result) = self.annotations.amazon.take() {
            self.amazon_checked(result, cx);
        }
        let before_rtl = self.is_rtl();
        self.receive_language();
        if self.is_rtl() != before_rtl {
            cx.redraw();
        }
        self.receive_sync(cx);
        let had_error = self.save_error.is_some();
        for result in self.persistence.drain() {
            self.save_error = result.err().map(|e| format!("{e:#}"));
            if self.save_error.is_some() {
                // Report even a failure followed by a successful later save
                // in this same batch of worker replies.
                cx.toast_error(cx.l10n.t("reader-save-place-error"));
            }
        }
        // A failure that persists stays in the pill `draw` shows; it isn't toasted again on every wakeup.
        if had_error && self.save_error.is_none() {
            cx.redraw();
        }
    }
    fn on_text_input(&mut self, input: &crate::platform::TextInput, cx: &mut EventCx) -> bool {
        match &mut self.overlay {
            Overlay::Lookup(lookup) => lookup.on_text_input(input, cx),
            Overlay::Highlights(view) => {
                let (consumed, event) = view.input(input);
                if consumed {
                    cx.redraw();
                }
                if let Some(event) = event {
                    self.annotation_event(event, cx);
                }
                consumed
            }
            Overlay::Search(view) => {
                let (consumed, event) = view.on_text_input(input, cx.theme);
                if consumed {
                    cx.redraw();
                }
                if let Some(event) = event {
                    self.on_search(event, cx);
                }
                consumed
            }
            _ => false,
        }
    }
    fn take_page_turn(&mut self) -> bool {
        std::mem::take(&mut self.turned)
    }
    fn after_present(&mut self) {
        if self.shown.is_some()
            && let Some(started) = self.opened_at.take()
        {
            log::info!("startup stage: book first page requested elapsed_us={}", started.elapsed().as_micros());
            let at = Instant::now() + DICTIONARY_PREPARE_DELAY;
            // Nothing is looked up in a PDF.
            self.dictionary_prepare_at = self.pdf.is_none().then_some(at);
            if self.language.needs_detection() {
                self.language.detect_at = Some(at);
            }
        }
        self.save();
        self.send_page_status();
        self.track_reading(Moment::now());
        self.sync_presented(Instant::now());
    }
    fn set_covered(&mut self, covered: bool) {
        self.covered = covered;
        if covered {
            self.stats.pause(Moment::now());
        }
    }
    fn on_sleep(&mut self) {
        // The page comes back with the highlight's shading while asleep, so
        // it shows on wake; close and quit don't ask for it.
        self.end_adjustment(true);
        self.stop_pending();
        self.peek = false;
        // The end sheet is dropped below, so its mark goes too: it waits for
        // the sheet to reach the screen. A forward turn's stays, like the
        // position, and is sent when its page shows after wake.
        if self.page_status == Some(paging::PageStatus::End) {
            self.page_status = None;
        }
        // Tried settings are laid out in full, not waited for.
        if self.trying_text() {
            self.close_text();
        }
        // Failures stay pending and show after wake; the log keeps them too.
        if let Err(e) = self.save_all() {
            log::error!("saving before sleep: {e:#}");
        }
        self.sync_sleep();
        // Sleep interrupts reading; after wake the bars show the new time.
        self.bars.sampler.reset();
        self.bars.live_due = true;
        // Dropping the controls cancels held steppers and slider drags. An open
        // note editor stays, so typed text survives sleep.
        if !matches!(&self.overlay, Overlay::Highlights(view) if view.editing_note()) {
            self.overlay = Overlay::None;
        }
    }
    fn on_wake(&mut self, _now: Instant) {
        self.sync_on_wake();
    }
    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.stop_pending();
        // Saved first, as at close: the sync thread reads `sync_seen`.
        let saved = self.save_all_and_dictionary(true);
        self.sync_quit();
        if saved.is_ok() {
            self.tell_amazon();
        }
        saved
    }
}

impl Reader {
    /// The menu, Text or View, with what its reading bar shows for the page
    /// its knob is at.
    fn draw_in_bars(&mut self, cx: &mut DrawCx) {
        let shown_off = self.shown_offset();
        // A preview's page has no number in the layout the knob runs over.
        let stale = self.bars.pages_stale;
        let current = self.shown.as_ref().map(|p| if stale { self.target } else { p.number });
        let Some(around) = self.overlay.book_bars() else { return };
        // The knob runs over main pages; at the page on screen's place (a
        // hidden page sits at the main page after it), it stands for that page.
        let hidden = &self.bars.hidden;
        let index = around.bar.progress.value as usize;
        let here = current.filter(|&page| hidden.main_index(page, self.pages) == index);
        let page = here.unwrap_or_else(|| hidden.main_page(index, self.pages));
        let text = self.bars.text.as_deref();
        let offset = crate::screens::reader_menu::slider_offset(&self.toc, text, current, shown_off, page, self.pages);
        let stable = stable_pages(&self.bars, self.settings.page_chars(), self.pdf.is_some());
        let mut data = bar_data(
            &self.toc,
            &self.metadata,
            &self.page_map,
            self.shown.as_deref(),
            self.target,
            self.pages,
            &self.bars,
            stable,
            cx.l10n,
        );
        if here.is_none() {
            // Dragged off the page on screen: an estimate.
            data.page = page;
            data.offset = offset;
            data.label_anchor = None;
            data.progress = match (offset, text) {
                (Some(offset), Some(text)) => hidden.main_progress(offset, text.length),
                _ => (index * 10_000 / hidden.main_total(self.pages).max(1)) as u32,
            };
        }
        around.bar.set_marks(data.knob_marks(), cx.theme);
        let numbering = page_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
        let label = (!stale || numbering.uses_generated())
            .then(|| numbering.position_label(page, offset, self.pages))
            .flatten();
        let ways = (
            self.toc.first().is_some_and(|c| c.page < self.target),
            self.toc.last().is_some_and(|c| c.page > self.target),
        );
        let lines = data.lines(around.bar.pieces(), label);
        let laid_out = !self.layout.busy();
        let book = MenuBook { lines, pages_ready: laid_out, ways };
        match &mut self.overlay {
            Overlay::Menu(menu) => {
                let on = self.shown.as_ref().is_some_and(|p| self.annotations.bookmarked(p.number));
                menu.set_bookmark(on, laid_out && !self.annotations.checking());
                menu.draw(cx, &book);
            }
            // The page itself shows each change: the bar never waits.
            Overlay::Text(panel) => {
                panel.draw(cx, Some(&MenuBook { pages_ready: true, ..book }));
            }
            Overlay::View(panel) => panel.draw(cx, &book),
            _ => {}
        }
    }
}
