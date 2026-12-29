//! The menu and the sheets that change how the book reads: `menu` and the side
//! it opens on (`hand`, `swipe_side`), `kind`, `text`, `page_view`,
//! `close_panel`, `saved_pdf_view`, `pdf_changed`, `layout_changed`; saving
//! and applying text settings: `text_changed`, `save_text_later`,
//! `apply_contrast`, `send_contrast`, `draw_pages_again`, `contrast`,
//! `hinting`, `relayout`, `flush_text_settings`, `sync_settings`.
use super::*;
use crate::screens::book_page::{self, Place};
use crate::screens::contents;

impl Reader {
    /// Generated pages for this book: its text length at the configured
    /// characters per page. Screen pages with a publisher page list, a PDF,
    /// a book with no text, or a picture book averaging under 100 characters
    /// per screen page when the text map arrived; waiting while outstanding.
    pub(super) fn stable_pages(&self) -> crate::document::GeneratedPages {
        if !self.page_map.is_empty() {
            return crate::document::GeneratedPages::Screen;
        }
        stable_pages(&self.bars, self.settings.page_chars(), self.pdf.is_some())
    }
    /// Offset for generated labels, pinned across relayouts until navigation.
    pub(super) fn shown_offset(&self) -> Option<u64> {
        let page = self.shown.as_deref()?;
        self.bars
            .anchor_offset()
            .or(page.offset)
            .or_else(|| self.bars.text.as_deref().and_then(|t| t.opened.get(&page.position.0).copied()))
    }
    /// This open's picture-book decision from the just-arrived text map and
    /// the page count then standing. A relayout before the map with no pages
    /// yet leaves it unset for the next arrival.
    pub(super) fn latch_stable_screen(&mut self) {
        if self.bars.stable_screen.is_some() || self.pdf.is_some() {
            return;
        }
        let Some(text) = self.bars.text.as_deref() else { return };
        if self.pages == 0 {
            return;
        }
        let pages = self.pages as u64 * u64::from(self.columns);
        self.bars.stable_screen = Some(text.length == 0 || text.length / pages < 100);
    }
    /// Page numbers as the reader shows them: main pages when notes are
    /// left out of progress.
    pub(super) fn page_numbering(&self) -> PageNumbering<'_> {
        page_numbering(&self.page_map, &self.bars.hidden, self.settings.page_numbers(), self.stable_pages())
    }
    /// Page numbers for highlights and notes, which keep raw numbers.
    pub(super) fn notes_numbering(&self) -> PageNumbering<'_> {
        notes_numbering(&self.page_map, self.settings.page_numbers(), self.stable_pages())
    }
    /// Opens Contents: as the reader left it for Notes, or at the current
    /// chapter.
    pub(super) fn open_contents(&mut self, theme: &Theme, now: Instant) {
        let hide_notes =
            self.bars.text.as_ref().is_some_and(|t| t.has_non_linear_flows).then(|| self.effective_hide_notes());
        // PDFs have no text offsets to leave an entry out by.
        let left_out = self.pdf.is_none().then(|| {
            let hidden: std::collections::HashSet<(&str, usize)> =
                self.hidden_sections.iter().map(|s| (s.position.as_str(), s.level)).collect();
            self.toc.iter().map(|e| hidden.contains(&(e.position.0.as_str(), e.level))).collect()
        });
        let book = contents::Book {
            toc: Arc::clone(&self.toc),
            numbering: self.page_numbering(),
            text: self.bars.text.as_deref(),
            current: self.target,
            pages: self.pages,
            pending: self.contents_pending,
            hide_notes,
            left_out,
            rtl: self.book_rtl(),
        };
        let mut contents = Contents::new(theme, self.screen, self.page_setup(now), book, self.store.l10n());
        if let Some(kept) = self.kept_contents.take() {
            contents.restore(&kept);
        }
        self.overlay = Overlay::Contents(Box::new(contents));
    }
    /// Opens Contents again, for a table or a book that changed under it.
    pub(super) fn reopen_contents(&mut self, theme: &Theme, now: Instant) {
        if let Overlay::Contents(contents) = &self.overlay {
            self.kept_contents = Some(contents.kept()).filter(contents::Kept::touched);
            self.open_contents(theme, now);
        }
    }
    /// The buttons of the bar on Contents, Notes and Search.
    pub(super) fn bar_places(&self) -> Vec<Place> {
        let kind = self.kind();
        // Until the table is there, a book of text or a PDF may have one.
        let coming = kind != BookKind::Comic && (self.contents_pending || self.pages == 0);
        book_page::places(kind, !self.toc.is_empty() || coming, self.hand())
    }
    /// The bars and panel side of Contents, Notes and Search.
    pub(super) fn page_setup(&self, now: Instant) -> book_page::Setup {
        book_page::Setup {
            places: self.bar_places(),
            twelve_hours: crate::screens::nav::twelve_hours(&self.settings.page_layout),
            hand: self.hand(),
            side: self.last_side(),
            now,
        }
    }
    /// The number of the page being read, for the way back to it. None while
    /// it isn't known.
    pub(super) fn way_back(&self) -> Option<String> {
        let numbering = self.page_numbering();
        if self.bars.pages_stale && !numbering.uses_generated() {
            return None;
        }
        let label = numbering.position_label(self.target, self.shown_offset(), self.pages)?;
        Some(book_page::page_number(&label))
    }
    /// A button of the book's bottom bar, on Contents, Notes or Search. Only
    /// this way do Contents and Notes come back as they were left.
    pub(super) fn go_to_place(&mut self, place: Place, cx: &mut EventCx) {
        match std::mem::replace(&mut self.overlay, Overlay::None) {
            // The open page's own button: only a subset has a full list to go to.
            open @ Overlay::Contents(_) if place == Place::Contents => return self.overlay = open,
            open @ Overlay::Search(_) if place == Place::Search => return self.overlay = open,
            Overlay::Highlights(view) if place == Place::Notes && !view.is_subset() => {
                return self.overlay = Overlay::Highlights(view);
            }
            Overlay::Contents(contents) => self.kept_contents = Some(contents.kept()),
            Overlay::Highlights(view) => self.kept_notes = view.kept(),
            _ => {}
        }
        match place {
            Place::Page => self.overlay = Overlay::None,
            Place::Contents => self.open_contents(cx.theme, cx.now),
            Place::Notes => self.open_highlights(None, cx),
            Place::Search => self.show_search(None, cx),
        }
    }
    /// The side of the hand holding the device, where the menu opens.
    pub(super) fn hand(&self) -> Side {
        Side::of_hand(self.settings.hand())
    }
    /// The bars are placed for the hand holding the device. Places the ones
    /// that are up again when Settings, opened over this book, changed it.
    pub(super) fn follow_hand(&mut self, cx: &mut EventCx) {
        let hand = self.hand();
        if self.search_bar.as_ref().is_some_and(|bar| bar.hand() != hand) {
            self.rebuild_search_bar(cx.theme);
            cx.redraw();
        }
        let places = self.bar_places();
        let moved = match &mut self.overlay {
            Overlay::Contents(contents) => contents.follow_hand(hand, places, cx.theme),
            Overlay::Highlights(view) => view.follow_hand(hand, places, cx.theme),
            Overlay::Search(view) => view.follow_hand(hand, places, cx.theme),
            Overlay::Lookup(lookup) => lookup.follow_hand(hand, cx.theme),
            _ => false,
        };
        if moved {
            cx.redraw();
        }
    }
    /// The side a panel was last on.
    pub(super) fn last_side(&self) -> Side {
        self.menu_side.unwrap_or_else(|| self.hand())
    }
    /// Where a swipe from `from` opens the menu (`Side::for_swipe`).
    pub(super) fn swipe_side(&self, from: crate::geom::Point) -> Side {
        self.hand().for_swipe(from, self.screen)
    }
    pub(super) fn menu(&mut self, side: Side, cx: &EventCx) {
        self.menu_side = Some(side);
        let setup = self.bar_setup();
        let menu = ReaderMenu::new(cx.theme, self.screen, side, setup, self.kind(), cx.l10n, cx.now);
        self.overlay = Overlay::Menu(Box::new(menu));
    }
    /// What the bars around the menu, Text and View start from.
    fn bar_setup(&self) -> BarSetup {
        BarSetup {
            page: self.bars.hidden.main_index(self.target, self.pages),
            pages: self.bars.hidden.main_total(self.pages),
            rtl: self.is_rtl(),
            twelve_hours: crate::screens::nav::twelve_hours(&self.settings.page_layout),
        }
    }
    pub(super) fn sync_overlay_rtl(&mut self) {
        let rtl = self.is_rtl();
        if let Some(bars) = self.overlay.book_bars() {
            bars.bar.progress.rtl = rtl;
        }
    }
    /// A book of text, a PDF or a comic (a PDF opened from a comic file or a
    /// picture book).
    pub(super) fn kind(&self) -> BookKind {
        let comic = || {
            self.metadata.comic
                || self.book_path.as_deref().and_then(crate::library::format::BookFormat::from_path)
                    == Some(crate::library::format::BookFormat::Comic)
        };
        match &self.pdf {
            None => BookKind::Text,
            Some(_) if comic() => BookKind::Comic,
            Some(_) => BookKind::Pdf,
        }
    }
    /// Whether a text map of this generation is of this reader's book: its own,
    /// or one Settings' page of the book took first, never the last book's.
    pub(super) fn is_own_text_map(&self, generation: u64) -> bool {
        let borrowed = generation >= crate::document::thread::FIRST_BORROWER;
        if borrowed { generation > self.bars.borrower } else { generation >= self.bars.opened }
    }
    /// By its name, which says so before the book has opened.
    fn is_fixed_file(&self) -> bool {
        use crate::library::format::BookFormat;
        let format = self.book_path.as_deref().and_then(BookFormat::from_path);
        matches!(format, Some(BookFormat::Pdf | BookFormat::Comic))
    }
    /// What a screen over the book needs to show a page of it.
    pub fn open_book(&self) -> crate::document::thread::OpenBook {
        crate::document::thread::OpenBook {
            fixed: self.pdf.is_some() || self.is_fixed_file(),
            opened: self.bars.opened,
            metadata: self.metadata.clone(),
            language: self.book_language(),
            toc: self.toc.clone(),
            page_map: self.page_map.clone(),
            pages: self.pages,
            current: self.target,
            text: self.bars.text.clone(),
            page: self.shown.clone(),
        }
    }
    /// Opens Text in the place of the menu.
    pub(super) fn text(&mut self, t: &Theme, now: Instant) {
        let (side, l10n) = (self.last_side(), self.store.l10n());
        let book = panels::text::BookFonts {
            fonts: self.fonts.clone(),
            publisher: self.metadata.publisher_fonts,
            language: self.book_language(),
            more: more_fonts(&self.store.updates().offers()),
        };
        let bars = BookBars::new(t, self.screen, side, self.bar_setup(), l10n, now);
        let part = panels::text::Part::at(self.store.text_part());
        let panel = TextPanel::new(
            t,
            side,
            panels::text::Around::Book(Box::new(bars)),
            book,
            part,
            &self.settings.typography,
            l10n,
        );
        self.overlay = Overlay::Text(Box::new(panel));
    }
    /// The engine's fonts are known, or changed.
    pub fn fonts_arrived(&mut self, fonts: Vec<FontFace>, cx: &mut EventCx) {
        if let Overlay::Text(panel) = &mut self.overlay {
            panel.set_fonts(fonts.clone(), cx.theme, &self.settings.typography);
            cx.redraw();
        }
        self.fonts = fonts;
    }
    /// Closes Text, View or Layout onto the page.
    pub(super) fn close_panel(&mut self) {
        if self.trying_text() { self.close_text() } else { self.overlay = Overlay::None }
    }
    /// Whether Panels view is on: saved on and the book a comic (`panels`
    /// on a PDF acts as off, as on `verso-book`).
    pub(super) fn panels_on(&self) -> bool {
        self.kind() == BookKind::Comic && self.pdf.as_ref().is_some_and(|v| v.panels)
    }
    /// Whether pages show as Grid quarters: Grid view with Panels off.
    pub(super) fn grid_on(&self) -> bool {
        !self.panels_on() && self.pdf.as_ref().is_some_and(|v| v.view == pdf::View::Grid)
    }
    /// Opens View, a PDF's or comic's, in the place of the menu.
    pub(super) fn page_view(&mut self, t: &Theme, now: Instant) {
        let view = self.pdf.clone().unwrap_or_default();
        let comic = self.kind() == BookKind::Comic;
        let declared_rtl = self.comic_progression == Some(crate::library::PageProgression::Rtl);
        let (side, l10n) = (self.last_side(), self.store.l10n());
        let bars = BookBars::new(t, self.screen, side, self.bar_setup(), l10n, now);
        self.overlay = Overlay::View(Box::new(ViewPanel::new(t, side, bars, &view, comic, declared_rtl, l10n)));
    }
    /// The view saved for this book, which it opens in.
    pub fn saved_pdf_view(&mut self, view: Option<PdfView>) {
        self.saved_pdf = view;
    }
    /// The View panel changed the PDF's view, crop or contrast: saved,
    /// and the PDF laid out again at the same page, redrawn with `Full`. A
    /// contrast-only change keeps the layout: the page is drawn again, also
    /// with `Full` (`display`). While a layout is due or under way, it lays
    /// out again too: that layout's `Opened` would bring back the view it
    /// was sent with, contrast and all.
    pub(super) fn pdf_changed(&mut self, view: PdfView) {
        let contrast_only =
            self.pdf.as_ref().is_some_and(|old| *old == PdfView { contrast: old.contrast, ..view.clone() });
        // Switching Panels, Grid or direction re-anchors to the page's
        // first part: a Width part 2 must not land on panel 2 or the third
        // quarter. (A page drawn in the other mode that lands after this is
        // caught in `display`.)
        let grid = |v: &PdfView| v.view == pdf::View::Grid;
        if self
            .pdf
            .as_ref()
            .is_some_and(|old| old.panels != view.panels || old.direction != view.direction || grid(old) != grid(&view))
        {
            self.anchor = pdf::position(self.target, 0);
        }
        self.saved_pdf = Some(view.clone());
        self.persistence.save_pdf_view(view.clone());
        self.pdf = Some(view);
        self.sync_overlay_rtl();
        if contrast_only && !self.layout.busy() {
            self.send_contrast();
        } else {
            self.relayout();
        }
    }
    /// The Layout panel changed the page layout from `before`. The book is
    /// laid out again only for what moves the text; a bar's parts are drawn
    /// with the next frame.
    pub(super) fn layout_changed(&mut self, before: &PageLayout) {
        let layout = &self.settings.page_layout;
        let moves = if self.pdf.is_some() {
            layout.moves_fixed(before)
        } else {
            layout.moves_text(before, self.screen.w, self.screen.h, self.font_px(), self.book_rtl())
        };
        if moves {
            self.relayout();
        }
        self.save_text_later();
    }
    /// The Text panel changed the text settings from `before`.
    pub(super) fn text_changed(&mut self, before: &Typography) {
        let rest = Typography { contrast: before.contrast, ..self.settings.typography.clone() };
        if rest == *before {
            self.contrast_changed();
        } else {
            self.relayout();
        }
        self.save_text_later();
    }
    /// Text settings and the page layout are saved together, once the panel's
    /// buttons rest; a failure stays pending, shows a message and is retried
    /// on the next change, sleep and exit.
    fn save_text_later(&mut self) {
        self.settings_save_pending = true;
        self.settings_save_at = Some(Instant::now() + TEXT_SAVE_DELAY);
    }
    /// Contrast only changes how pages draw: the page on screen is drawn
    /// again in the same layout, and its neighbours once it shows.
    fn contrast_changed(&mut self) {
        self.apply_contrast();
    }
    fn apply_contrast(&mut self) {
        // A PDF keeps its own contrast, in its view (`pdf_changed`).
        if self.pdf.is_some() {
            return;
        }
        self.send_contrast();
    }
    /// Pages are drawn at `contrast()` from now on, the one shown again.
    fn send_contrast(&mut self) {
        self.worker.send(Command::Contrast(self.contrast()));
        self.draw_pages_again();
    }
    fn draw_pages_again(&mut self) {
        // Every page cached or on its way has the old contrast, hinting or picture tone.
        self.cache.reset(self.cache.generation);
        // A page asked for now would end the preview with a full layout: the
        // page is previewed again instead.
        if self.layout.trying() {
            self.relayout();
            return;
        }
        // A layout under way draws its first page again when it arrives.
        if !self.layout.busy() && self.pages > 0 {
            self.request_target();
        }
    }
    /// The hinting pages are drawn in: a PDF has none to choose.
    pub(super) fn hinting(&self) -> crate::document::FontHinting {
        if self.pdf.is_some() { Default::default() } else { self.settings.font_hinting }
    }
    /// Whether `page` was drawn with the current contrast, hinting and
    /// picture tone.
    pub(super) fn in_style(&self, page: &crate::document::thread::Page) -> bool {
        page.contrast == self.contrast()
            && page.hinting == self.hinting()
            && page.deep_blacks == self.settings.deep_blacks
    }
    /// The contrast pages are drawn with: the PDF view's, or the text settings'.
    pub(super) fn contrast(&self) -> i32 {
        match &self.pdf {
            Some(view) => view.contrast,
            None => Typography::CONTRAST.clamp(self.settings.typography.contrast),
        }
    }
    /// Lays the book out again (debounced) for new text settings.
    pub(super) fn relayout(&mut self) {
        self.offer_answer(offer::Answer::Stay, None);
        let dropped = self.offer.abandon();
        self.offer_dropped(dropped);
        self.pending_turn = false;
        if self.jump != 0 {
            self.pending_position = self.jump_destination.take();
            self.jump = 0;
        }
        self.extension = None;
        self.selection.clear();
        self.end_adjustment(false);
        self.highlight = None;
        self.highlight_pending = None;
        self.highlight_found = None;
        // A panel or image query from the old layout gets no reply (the
        // book thread drops it by generation): clear it here so `busy()`
        // doesn't wait on it forever.
        self.panel_pending = None;
        self.image_pending = None;
        self.reading_mark.drop_waiting();
        // A short debounce makes several quick taps one layout.
        self.annotations.invalidate_import(&self.store.l10n().t("notes-import-text-changed"));
        self.cache.reset(self.cache.generation + 1);
        self.layout.debounce(Instant::now() + Duration::from_millis(180));
    }
    pub(super) fn flush_text_settings(&mut self) -> anyhow::Result<()> {
        self.settings_save_at = None;
        if !self.settings_save_pending {
            return Ok(());
        }
        // Other screens or background writers may have saved while this reader was retained.
        self.store
            .update_settings(|settings| {
                settings.typography = self.settings.typography.clone();
                settings.page_layout = self.settings.page_layout.clone();
            })
            .map_err(|e| {
                log::error!("saving typography: {e:#}");
                anyhow::anyhow!("{}: {e:#}", self.store.l10n().t("reader-save-text-error"))
            })?;
        self.settings_save_pending = false;
        // Includes any other screen's saves read above.
        let saved = self.store.settings();
        self.sync_settings(&saved);
        Ok(())
    }
    /// Takes settings saved by another screen over an open book, including
    /// `page_layout` and `typography` (unless this reader's own text/layout
    /// edits are still waiting to be saved).
    pub(super) fn sync_settings(&mut self, saved: &Settings) {
        self.settings_seen = self.store.settings_saves();
        (self.settings.tap_zones, self.settings.hand) = (saved.tap_zones, saved.hand);
        self.settings.tap_turns = saved.tap_turns;
        self.settings.bookmark_corner = saved.bookmark_corner;
        if let Overlay::Highlights(view) = &mut self.overlay {
            view.set_corner(self.settings.corner_bookmarks());
        }
        self.settings.reading_mark = saved.reading_mark;
        self.settings.rtl_page_turns = saved.rtl_page_turns;
        self.sync_overlay_rtl();
        let page_numbers_changed = self.settings.page_numbers() != saved.page_numbers();
        self.settings.page_numbers = saved.page_numbers;
        let page_chars_changed = self.settings.page_chars() != saved.page_chars();
        self.settings.page_chars = saved.page_chars;
        if page_numbers_changed || page_chars_changed {
            match &mut self.overlay {
                Overlay::Contents(contents) => {
                    let numbering = page_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
                    contents.refresh_labels(numbering, self.bars.text.as_deref());
                }
                Overlay::Highlights(view) => {
                    let numbering = notes_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
                    view.refresh(&self.annotations, numbering);
                }
                _ => {}
            }
        }
        self.settings.developer = saved.developer;
        self.settings.page_animation = saved.page_animation;
        self.settings.swipe_flashes = saved.swipe_flashes;
        self.settings.fast_page_turns = saved.fast_page_turns;
        if saved.progress_sync != self.settings.progress_sync {
            self.sync_config_changed(&saved.progress_sync);
        }
        // The reader never edits hinting or Deeper blacks, so a pending text save doesn't hold
        // it back. Sent before any layout or contrast below, so the page they
        // ask for is drawn once, in the new mode.
        let mut style_redraw = saved.font_hinting != self.settings.font_hinting && self.pdf.is_none();
        self.settings.font_hinting = saved.font_hinting;
        if style_redraw {
            self.worker.send(Command::Hinting(self.settings.font_hinting));
        }
        if saved.deep_blacks != self.settings.deep_blacks {
            self.settings.deep_blacks = saved.deep_blacks;
            self.worker.send(Command::DeepBlacks(saved.deep_blacks));
            style_redraw = true;
        }
        if !self.settings_save_pending {
            let mut needs_relayout = false;
            let mut contrast_only = false;
            if saved.page_layout != self.settings.page_layout {
                needs_relayout |= if self.pdf.is_some() {
                    saved.page_layout.moves_fixed(&self.settings.page_layout)
                } else {
                    // The decision at the saved font size: that is the
                    // layout about to be applied, tracking any size change
                    // saved with it (which relayouts below regardless).
                    saved.page_layout.moves_text(
                        &self.settings.page_layout,
                        self.screen.w,
                        self.screen.h,
                        saved.typography.font_px(self.dpi as f32),
                        self.book_rtl(),
                    )
                };
                self.settings.page_layout = saved.page_layout.clone();
            }
            if saved.typography != self.settings.typography {
                let rest = Typography { contrast: self.settings.typography.contrast, ..saved.typography.clone() };
                let only_contrast = rest == self.settings.typography;
                self.settings.typography = saved.typography.clone();
                if self.pdf.is_none() {
                    if only_contrast {
                        contrast_only = true;
                    } else {
                        needs_relayout = true;
                    }
                }
            }
            if saved.text_shaping != self.settings.text_shaping {
                let before = self.effective_shaping();
                self.settings.text_shaping = saved.text_shaping;
                if self.pdf.is_none() && self.effective_shaping() != before {
                    needs_relayout = true;
                }
            }
            if needs_relayout {
                self.relayout();
            } else if contrast_only {
                self.apply_contrast();
                style_redraw = false;
            }
        }
        if style_redraw {
            self.draw_pages_again();
        }
        if self.settings.page_flash != saved.page_flash {
            self.settings.page_flash = saved.page_flash;
            self.refresh.set_every(saved.page_flash);
        }
        if (self.settings.dark_page_flash, self.settings.dark_chapter_flash)
            != (saved.dark_page_flash, saved.dark_chapter_flash)
        {
            self.settings.dark_page_flash = saved.dark_page_flash;
            self.settings.dark_chapter_flash = saved.dark_chapter_flash;
            self.refresh.set_dark(saved.dark_page_flash, saved.dark_chapter_flash);
        }
        if self.settings.skip_hidden != saved.skip_hidden {
            self.settings.skip_hidden = saved.skip_hidden;
            // The next turns land elsewhere: render those pages ahead.
            self.prefetch_settled();
        }
        if saved.hide_notes != self.settings.hide_notes {
            self.settings.hide_notes = saved.hide_notes;
            if self.hide_notes.is_none() {
                self.rebuild_hidden();
                if self.bars.text.as_ref().is_some_and(|t| !t.marked_hidden.is_empty()) {
                    self.save_pending = true;
                }
                let on = self.effective_hide_notes();
                if let Overlay::Contents(contents) = &mut self.overlay {
                    contents.set_hide_notes(on);
                }
            }
        }
    }
}

/// Generated pages from the bars' text map once this open's picture-book
/// decision is latched (`stable_screen`): generated pages unless the book
/// has no text or averages under 100 characters per screen page, waiting
/// while the map or its decision is outstanding, and screen pages for a PDF.
pub(super) fn stable_pages(bars: &BarState, chars: u32, pdf: bool) -> crate::document::GeneratedPages {
    use crate::document::{GeneratedPages, StablePages};
    if pdf {
        return GeneratedPages::Screen;
    }
    let Some(text) = bars.text.as_deref() else { return GeneratedPages::Waiting };
    match bars.stable_screen {
        None => GeneratedPages::Waiting,
        Some(true) => GeneratedPages::Screen,
        Some(false) => GeneratedPages::Generated(StablePages { length: text.length, chars }),
    }
}
/// Page numbers from the fields they read, so a site holding `overlay`
/// mutably can still build them.
pub(super) fn page_numbering<'a>(
    map: &'a PageMap,
    hidden: &'a Hidden,
    mode: crate::page_layout::PageNumbers,
    stable: crate::document::GeneratedPages,
) -> PageNumbering<'a> {
    PageNumbering { map, mode, hidden, stable }
}
pub(super) fn notes_numbering<'a>(
    map: &'a PageMap,
    mode: crate::page_layout::PageNumbers,
    stable: crate::document::GeneratedPages,
) -> PageNumbering<'a> {
    PageNumbering { map, mode, hidden: Hidden::none(), stable }
}
/// Page numbers from disjoint fields, for a site holding overlay
/// mutably: hidden pages counted, generated pages from stable_pages.
pub(super) fn page_numbering_for<'a>(
    map: &'a PageMap,
    bars: &'a BarState,
    settings: &Settings,
    pdf: bool,
) -> PageNumbering<'a> {
    page_numbering(map, &bars.hidden, settings.page_numbers(), stable_pages(bars, settings.page_chars(), pdf))
}
/// Notes numbers from disjoint fields: raw numbers, with highlights and
/// notes left out of hidden counting.
pub(super) fn notes_numbering_for<'a>(
    map: &'a PageMap,
    bars: &'a BarState,
    settings: &Settings,
    pdf: bool,
) -> PageNumbering<'a> {
    PageNumbering { hidden: Hidden::none(), ..page_numbering_for(map, bars, settings, pdf) }
}
