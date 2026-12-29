//! The page beneath the overlays (`draw_page`), the lookup over it
//! (`draw_lookup`), Notes or a note (`draw_notes`), the bar while a selection is extended
//! (`draw_extending`), what the bars show
//! (`bar_data`) and whether a page draws as the one shown (`same_pixels`).
use super::selection::HANDLE_REACH_MM;
use super::*;
use crate::geom::Point;
use crate::ui::press::{Held, Look, Target};
use crate::ui::theme::{BAR, PAPER};

impl Reader {
    pub(super) fn draw_page(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        // Once per draw: the bars, the bookmark mark and the folded search bar.
        let geometry = self.page_geometry(t.dpi);
        // The Layout panel puts up the bars that are on itself, as tiles.
        let tiled = matches!(self.overlay, Overlay::Layout(_)) && !self.peek;
        if let Some(page) = &self.shown {
            if page.dark == self.dark {
                match page.color {
                    crate::gfx::ColorMode::Gray8 => cx.canvas.set_gray(&page.pixels),
                    crate::gfx::ColorMode::Color32 => cx.canvas.set_rgba_opaque(&page.pixels),
                }
            }
            let layout = &self.settings.page_layout;
            if layout.top.on || layout.bottom.on || layout.progress != crate::page_layout::ProgressLine::Off {
                let started = Instant::now();
                let mut data = bar_data(
                    &self.toc,
                    &self.metadata,
                    &self.page_map,
                    Some(page),
                    self.target,
                    self.pages,
                    &self.bars,
                    stable_pages(&self.bars, self.settings.page_chars(), self.pdf.is_some()),
                    cx.l10n,
                );
                let mut starts = None;
                if layout.chapter_marks && self.bars.chapter_starts.is_none() {
                    starts = Some(data.chapter_starts());
                    data.chapter_starts = starts.as_deref();
                }
                let own = match self.whole_covers(cx) {
                    _ if tiled => LayoutPanel::takes(layout, geometry),
                    // Also while the tab is away, so the bars don't move.
                    Some(tab) => bars::beside(geometry, tab, t),
                    None => geometry,
                };
                bars::draw(cx, layout, &own, &data, self.is_rtl());
                if let Some(starts) = starts {
                    self.bars.chapter_starts = Some(starts);
                }
                log::debug!("bars drawn in {} us", started.elapsed().as_micros());
            }
        } else if let Some(error) = &self.error {
            let width = self.screen.w - 2 * t.margin;
            let r = Rect::new(t.margin, self.screen.h / 2 - t.mm(10.0), width, t.mm(20.0));
            cx.paragraph(error, t.body, r, HAlign::Center);
        } else {
            self.opening_dots.draw_notice(cx, &cx.l10n.t("reader-opening-book"), self.screen.inset(t.margin));
        }
        let matching_page = self.shown.as_ref().is_some_and(|p| p.dark == self.dark);
        if let Some(page) = &self.shown
            && page.dark == self.dark
        {
            // About 0.2 mm on gray screens, half as thick again in colour so
            // a line reads at Kaleido's half-resolution colour.
            let line = t.mm(0.2).max(1);
            let line = if cx.canvas.mode() == crate::gfx::ColorMode::Color32 { line * 3 / 2 } else { line };
            crate::document::thread::Paint::draw(&page.painted, cx.canvas, line);
        }
        // Under a search hit's and the selection's inversion, so both show on
        // the marked word.
        if matching_page {
            self.draw_reading_mark(cx);
        }
        if matching_page && let Some((_, rects)) = &self.highlight {
            for rect in rects {
                cx.canvas.invert_rect(*rect);
            }
        }
        // Looked up at draw time, so toggling never renders the page again.
        let mark = self.mark_in(t, &geometry);
        if self.page_bookmarked() {
            cx.icons.draw(cx.canvas, Icon::BookmarkRibbon, mark, INK);
        }
        if self.extension.is_some() {
            return self.draw_extending(cx, matching_page);
        }
        self.page_targets(cx, mark);
        // A lookup says first how much of the page it hides (`draw_lookup`).
        if matching_page && !matches!(self.overlay, Overlay::Lookup(_)) {
            self.selection.draw(cx, &self.handle_covers(t));
        }
        // Small, the search bar stands under the text, in the place of the
        // page's bottom bar, or is a line on the bottom edge; with no page
        // there is nothing to stand under.
        let search_began = self.search_bar.as_ref().and_then(|_| self.search_began());
        if self.search_bar.as_ref().is_some_and(|bar| !bar.folded() || self.shown.is_some())
            && let Some(bar) = &mut self.search_bar
        {
            bar.place_folded(&geometry, t);
            bar.draw(cx, &self.search, search_began.as_deref());
        }
        // Where a lookup left the page, for the handle taken there.
        if matching_page && matches!(self.overlay, Overlay::None) {
            cx.canvas.shift_up(self.page_lift(t), PAPER);
        }
    }
    /// What a tap on the page does something with: links, highlights and the
    /// bookmark corner, where the ribbon `mark` is. `gesture` has the same
    /// order: a link, a highlight, the nearest link beside the finger.
    fn page_targets(&self, cx: &mut DrawCx, mark: Rect) {
        let free = matches!(self.overlay, Overlay::None)
            && self.selection.selected.is_none()
            && !self.selection.active()
            && !self.adjust_pending;
        let Some(page) = self.shown.as_ref().filter(|page| free && page.dark == self.dark) else { return };
        let (t, radius) = (cx.theme, cx.theme.mm(0.35));
        // A finger that slides from the page's edge changes the light.
        let on_edge = |r: &Rect| {
            let ends = [Point::new(r.x, r.y), Point::new(r.right() - 1, r.y)];
            self.edge_light.light.is_some() && ends.into_iter().any(|p| self.page_edge(p, t).is_some())
        };
        let mut add = |lines: Vec<Rect>, reach| {
            let held = if lines.iter().any(on_edge) { Held::Drags } else { Held::Once };
            let lines = lines.into_iter().map(|r| r.inset_xy(-radius, 0)).collect();
            cx.targets.push(Target::text(lines, reach, radius).held(held));
        };
        if self.annotations.paints_current(page.annotation_revision) {
            for (number, lines) in &page.annotations {
                if self.annotations.highlight(*number).is_some() {
                    add(lines.clone(), 0);
                }
            }
        }
        if page.generation == self.cache.generation && !self.layout.busy() {
            let mut links = page.links.clone();
            links.sort_by_key(|(link, _)| *link);
            for lines in links.chunk_by(|a, b| a.0 == b.0) {
                add(lines.iter().map(|(_, r)| *r).collect(), t.mm(super::gesture::NEAR_LINK_MM));
            }
        }
        if let Some(size) = self.bookmark_corner(t) {
            let corner = reader::bookmark_corner(self.screen, size);
            cx.tap(corner, Look::Inverted, mark.inset(-t.mm(0.7)), t.sizes.radius_tile);
        }
    }
    /// The page's own bars, which go whole where the page is cut, each with
    /// the progress line on it.
    fn own_bars(&self, t: &Theme) -> Vec<Rect> {
        let geometry = self.page_geometry(t.dpi);
        let line = geometry.progress_line;
        let mut bars: Vec<_> = [geometry.top_bar, geometry.bottom_bar].into_iter().flatten().collect();
        match bars.iter_mut().find(|bar| line.is_some_and(|line| line.y == bar.bottom() || line.bottom() == bar.y)) {
            Some(bar) => *bar = line.map_or(*bar, |line| bar.union(&line)),
            None => bars.extend(line),
        }
        bars
    }
    /// The bar over the page while the selection is extended. The page moves
    /// up when the selection's end would be under it, but not during a touch,
    /// which would lose the text under the finger.
    fn draw_extending(&mut self, cx: &mut DrawCx, matching_page: bool) {
        let (lines, bars) = (self.page_lines(), self.own_bars(cx.theme));
        let busy = self.selection.busy() || self.layout.running();
        let Some(bar) = &mut self.extension else { return };
        bar.follow(self.target, self.pages, busy);
        if !matching_page {
            return bar.draw(cx);
        }
        let (t, hint) = (cx.theme, bar.hint_rect(cx));
        if !busy && !self.selection.owns_touch() {
            let lift = self.selection.low_end().map(|(line, handle)| {
                let reach = t.mm(HANDLE_REACH_MM);
                // Its words, or its handle and what is touched around that.
                let (from, to) = (line.x.min(handle - reach), line.right().max(handle + reach));
                let under_hint = from < hint.right() && to > hint.x;
                lines.lift_over(line.y..line.bottom(), if under_hint { hint.y } else { bar.rect().y }, t)
            });
            self.held_lift = lift.unwrap_or(0);
        }
        self.selection.shade(cx);
        let (lift, end) = (self.held_lift, bar.rect().y + self.held_lift);
        lines.clear_cut_lines(self.screen, &bars, lift, lines.whole_above(end, t)..end, cx);
        cx.canvas.shift_up(lift, PAPER);
        // Nor does the top of a line stick out over the short message.
        let whole = lines.whole_above(hint.y + lift, t) - lift;
        cx.fill(Rect { y: whole, h: hint.y - whole, ..hint }, PAPER);
        bar.draw(cx);
        // Over the bar, so that one dragged there stays visible.
        self.selection.draw_handles(cx, &[], lift);
    }
    /// Notes, or what it has over the page: an open note moves that up when it
    /// would hide the passage.
    pub(super) fn draw_notes(&mut self, cx: &mut DrawCx, way_back: Option<&str>) {
        let (lines, bars, t) = (self.page_lines(), self.own_bars(cx.theme), cx.theme);
        let Overlay::Highlights(view) = &mut self.overlay else { return };
        if let Some((passage, top, new)) = view.note_over_page()
            && self.shown.as_ref().is_some_and(|page| page.dark == self.dark)
        {
            for rect in passage.iter().filter(|_| new) {
                cx.canvas.shade_rect(*rect, BAR);
            }
            if let Some(top) = top {
                let lift = lines.lift_to_show(passage, top, self.screen, t);
                let end = top + lift;
                lines.clear_cut_lines(self.screen, &bars, lift, lines.whole_above(end, t)..end, cx);
                cx.canvas.shift_up(lift, PAPER);
            }
        }
        let numbering = notes_numbering_for(&self.page_map, &self.bars, &self.settings, self.pdf.is_some());
        view.draw(cx, &self.annotations, numbering, self.layout.busy(), way_back);
    }
    /// The footnote over the page, which it moves up when it would hide the
    /// note's number.
    pub(super) fn draw_footnote(&mut self, cx: &mut DrawCx) {
        let bars = self.own_bars(cx.theme);
        let Overlay::Footnote(note) = &mut self.overlay else { return };
        note.prepare(cx);
        if self.shown.as_ref().is_some_and(|page| page.dark == self.dark) {
            note.mark_page(&bars, cx);
        }
        note.draw(cx);
    }
    /// The lookup over the page, which it moves up when it would hide the word.
    pub(super) fn draw_lookup(&mut self, cx: &mut DrawCx) {
        self.follow_selection();
        let bars = self.own_bars(cx.theme);
        let Overlay::Lookup(lookup) = &mut self.overlay else { return };
        lookup.prepare(cx);
        if self.shown.as_ref().is_some_and(|page| page.dark == self.dark) {
            lookup.clear_cut_lines(&bars, cx);
            self.selection.draw(cx, &self.handle_covers(cx.theme));
        }
        if let Overlay::Lookup(lookup) = &mut self.overlay {
            lookup.draw(cx);
        }
    }
}

/// Whether `next` draws exactly as `shown` does, highlights included.
pub(super) fn same_pixels(shown: &Page, next: &Page) -> bool {
    let style = |p: &Page| (p.color, p.dark, p.contrast, p.hinting, p.deep_blacks);
    style(shown) == style(next)
        && shown
            .painted
            .iter()
            .map(|p| (p.rect, p.style, p.color))
            .eq(next.painted.iter().map(|p| (p.rect, p.style, p.color)))
        && *shown.pixels == *next.pixels
}
/// What the bars show for `page` (or the target page before one is shown).
#[allow(clippy::too_many_arguments)]
pub(super) fn bar_data<'a>(
    toc: &'a [TocEntry],
    metadata: &'a Metadata,
    page_map: &'a PageMap,
    page: Option<&Page>,
    target: usize,
    pages: usize,
    bars: &'a BarState,
    stable: crate::document::GeneratedPages,
    l10n: crate::i18n::L10n,
) -> reader::bars::BarData<'a> {
    let measured = bars.speed.value().or_else(|| bars.global_speed.value());
    // The reopened page comes from the cache still offsetless; the text map
    // carries its offset by position.
    let offset =
        page.and_then(|p| p.offset.or_else(|| bars.text.as_deref().and_then(|t| t.opened.get(&p.position.0).copied())));
    reader::bars::BarData {
        toc,
        title: &metadata.title,
        author: &metadata.authors,
        // A preview's number belongs to its partial layout, not to these
        // contents and page count: the anchor's page in them stands in. Its
        // progress counts text, the same in any layout.
        page: page.filter(|_| !bars.pages_stale).map_or(target, |p| p.number),
        pages,
        progress: page.map_or(0, |p| bars.progress(p)),
        offset,
        label_anchor: bars.anchor_offset(),
        text: bars.text.as_deref(),
        hidden: Some(&bars.hidden),
        chapter_starts: bars.chapter_starts.as_deref(),
        marks: bars.marks.as_deref(),
        // The book's own speed, else the one carried over from other books
        // (a book with a few samples of its own has started from neither),
        // else a typical one: time left shows from the first page.
        speed: Some(measured.unwrap_or(crate::reader::speed::TYPICAL_CHARS_PER_SEC)),
        speed_estimated: measured.is_none(),
        page_map: Some(page_map),
        stable,
        clock: bars.clock,
        battery: bars.battery,
        pages_stale: bars.pages_stale,
        piece: page.and_then(reader::bars::Piece::of),
        l10n,
    }
}
