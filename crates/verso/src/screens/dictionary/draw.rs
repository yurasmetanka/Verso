//! Laying out and drawing. `prepare` comes first: it takes in a reply and
//! lays out the text (`paginate`) and the foot, so the reader knows what of
//! the page is hidden before it draws the selection's handles. `draw` then
//! moves the page up and puts the block over it. Also the title
//! (`draw_heading`), `resolve_word`, the idle pagination `on_idle`, `busy`,
//! `paginating`, and a dictionary's `title`.
use super::*;
use crate::ui::theme::BAR;
use content::{Shown, headword, said};

/// From the title to its pencil, and how far that is below the middle.
const PENCIL_GAP_MM: f32 = 1.52;
const PENCIL_DOWN_MM: f32 = 0.25;

impl Lookup {
    /// The name, plus its source when another dictionary has the same name.
    pub(super) fn title(&self, d: &Dictionary) -> String {
        if self.catalog.iter().filter(|o| o.name == d.name).count() > 1 {
            let source = self.sources.get(d.source).map_or_else(String::new, Source::label);
            format!("{} · {}", crate::gfx::isolate_bidi(&d.name), crate::gfx::isolate_bidi(&source))
        } else {
            d.name.clone()
        }
    }
    pub fn busy(&self) -> bool {
        // "Connecting to Wi-Fi…" is settled enough for a screenshot.
        let online = self.tabs.waiting() && !self.tabs.joining();
        let waiting = if self.on_dictionary() { !self.complete || self.pending } else { online };
        let laid_out = self.pages.is_some() || self.layout_error.is_some() || self.list.is_some();
        // Nothing is laid out while typing.
        waiting || !laid_out && !self.keyboard.visible || self.paginating()
    }
    pub fn paginating(&self) -> bool {
        self.pages.as_ref().is_some_and(|p| !p.is_complete())
    }
    /// One bounded piece per idle turn, after the visible page was presented.
    pub fn on_idle(&mut self, text: &mut TextRenderer) -> bool {
        let Some(pages) = self.pages.as_mut().filter(|p| !p.is_complete()) else { return false };
        let had_next = self.pager.page + 1 < pages.pages().len();
        let started = std::time::Instant::now();
        let step = text.paginate_styled_step(pages);
        self.layout_timing.1 += started.elapsed();
        if let Err(e) = step {
            self.layout_error = Some(self.l10n.fmt("lookup-layout-error", &[("error", e.to_string().into())]));
            self.pages = None;
            self.pager.set(0, 1);
            self.pager.incomplete = false;
            return true;
        }
        self.pager.set(self.pager.page, pages.pages().len());
        self.pager.incomplete = !pages.is_complete();
        if pages.is_complete() {
            log::debug!(
                "dictionary pagination complete: {} pages, {} pieces, layout {:?}, wall {:?}",
                pages.pages().len(),
                pages.paragraphs().len(),
                self.layout_timing.1,
                self.layout_timing.0.elapsed()
            );
        }
        pages.is_complete() || !had_next && self.pager.page + 1 < pages.pages().len()
    }
    /// What is still going on in the dictionaries, for the log.
    fn status(&self) -> String {
        let shown = self.match_index().map_or(0, |i| i + 1);
        let doing = match (self.complete, &self.preparing) {
            (true, _) => "complete",
            (false, Some(_)) => "preparing",
            (false, None) => "searching",
        };
        format!("{shown} / {}, {doing}", self.matches.len())
    }
    /// Finds the pressed word on the page drawn last, and looks it up if the
    /// finger already lifted; true when it looked one up.
    fn resolve_word(&mut self, cx: &mut DrawCx) -> bool {
        let Some(press) = &mut self.word_press else { return false };
        if press.hit.is_none() {
            press.hit = Some(self.pages.as_mut().and_then(|pages| {
                cx.text.hit_test_styled_page(pages, self.pager.page, self.body, press.at, cx.theme.mm(2.0))
            }));
        }
        if press.released {
            let hit = press.hit.take().flatten();
            self.word_press = None;
            if let Some(hit) = hit {
                self.look_up_word(hit.query, hit.context);
                return true;
            }
        }
        false
    }
    /// What the text is about: the headword or the article, or the words
    /// looked up while there is none, as one line and as much as may show.
    fn heading_text(&self) -> String {
        let words = match self.tabs.current() {
            Tab::Translate => return self.l10n.t("lookup-translate-into-which").into_owned(),
            Tab::Dictionary if !self.pending => headword(&self.state).unwrap_or(self.shown_query()),
            Tab::Wikipedia => self.tabs.wikipedia().title().unwrap_or(self.shown_query()),
            Tab::Dictionary => self.shown_query(),
        };
        one_line(&words.chars().take(QUERY_LIMIT).collect::<String>())
    }
    /// The words looked up can be changed: they are the title, and not a
    /// passage.
    pub(super) fn has_pencil(&self) -> bool {
        let title = match self.tabs.current() {
            Tab::Dictionary => true,
            Tab::Wikipedia => self.tabs.wikipedia().title().is_none(),
            Tab::Translate => false,
        };
        title && !too_long(&self.query)
    }
    /// Opposite the title: how the word is said, where the article is from,
    /// or the length of a passage.
    fn heading_side(&self) -> String {
        match self.tabs.current() {
            // Characters, as Translate counts: not every script has spaces.
            Tab::Dictionary if too_long(&self.query) => {
                self.l10n.count("lookup-char-count", self.query.trim().chars().count())
            }
            Tab::Dictionary => self.said.clone().unwrap_or_default(),
            Tab::Wikipedia if self.tabs.wikipedia().title().is_some() => {
                self.l10n.t("lookup-tab-wikipedia").into_owned()
            }
            Tab::Wikipedia => self
                .tabs
                .wikipedia()
                .listing()
                .map_or_else(String::new, |hits| self.l10n.count("lookup-wiki-result-count", hits.len())),
            Tab::Translate => String::new(),
        }
    }
    /// The room a title has beside what is opposite it.
    fn title_room(&self, side: &str, text: &mut TextRenderer, t: &Theme) -> i32 {
        let side = if side.is_empty() {
            0
        } else {
            text.width(side, t.text.author.style).ceil() as i32 + 1 + t.mm(PENCIL_GAP_MM)
        };
        let pencil = if self.has_pencil() { t.mm(PENCIL_GAP_MM) + t.sizes.icon_small } else { 0 };
        self.heading.w - side - pencil
    }
    fn draw_heading(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let (r, side) = (self.heading, self.heading_side());
        let label = self.heading_text();
        // A question is quieter than a word.
        let style = if self.tabs.needs_target() { t.text.bar_title } else { t.text.page_title };
        let room = self.title_room(&side, cx.text, t).max(0);
        let w = (cx.text.width(&label, style.style).ceil() as i32 + 1).min(room);
        let gap = t.mm(PENCIL_GAP_MM);
        let ink = if self.heading_press.is_down() {
            let after = if self.has_pencil() { gap + t.sizes.icon_small } else { 0 };
            let pill = Rect { w: w + after, ..r }.inset_xy(-t.sizes.gap, 0);
            cx.canvas.fill_rounded_rect(pill, t.sizes.radius_tile as f32, INK_FILL);
            cx.hint(pill, RefreshMode::Fast);
            PAPER
        } else {
            INK
        };
        cx.label(&label, style, ink, Rect { w, ..r }, HAlign::Left);
        if self.has_pencil() {
            let icon = t.sizes.icon_small;
            let beside = Rect::new(r.x + w + gap, r.y + t.mm(PENCIL_DOWN_MM), icon, r.h);
            cx.icon(Icon::Pencil, beside, icon, ink);
        }
        cx.label(&side, t.text.author, INK_SOFT, r, HAlign::Right);
    }
    /// The theme for the content: prose at the chosen size, or the largest
    /// whose lines fit the body (a short one while typing).
    pub(super) fn prose(&self, t: &Theme) -> Theme {
        let fits = |pt: &i32| t.with_dictionary_size(*pt).dictionary_headword.line_height() <= self.body_full.h as f32;
        let smallest = crate::store::Settings::DICTIONARY_SIZE.min;
        t.with_dictionary_size((smallest..=self.text_size.pt()).rev().find(fits).unwrap_or(smallest))
    }
    /// Lays out the first page. Text that fits one page has the arrows' room
    /// too; a longer one gives it back, re-breaking the lines already shaped.
    fn paginate(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        if let Some(pages) = &self.pages {
            let want = if self.paged { self.body_paged } else { self.body_full };
            if pages.size() != (want.w, want.h) {
                // The block was pulled up or down, or the foot changed: the
                // same text stays.
                if self.restore_page.is_none() && self.restore_at.is_none() {
                    self.restore_at = pages.page_start(self.pager.page);
                }
                self.pages = None;
            }
        }
        if self.pages.is_some() || self.layout_error.is_some() || self.list.is_some() {
            return;
        }
        let started = std::time::Instant::now();
        // After Back, lay out as far as the page that was showing.
        let waiting = if self.on_dictionary() { self.pending } else { self.tabs.waiting() };
        let target = if waiting { 0 } else { self.restore_page.take().unwrap_or(0) };
        let at = if waiting { None } else { self.restore_at.take() };
        // A title cut short, or no room beside it: these are in the text.
        self.said = None;
        let mut whole_title = false;
        if self.on_dictionary() && !self.pending {
            let label = self.heading_text();
            let width = |text: &mut TextRenderer| text.width(&label, t.text.page_title.style).ceil() as i32 + 1;
            whole_title = width(cx.text) <= self.title_room("", cx.text, t);
            let side = said(&self.state).filter(|_| whole_title && headword(&self.state).is_some());
            self.said = side.filter(|side| width(cx.text) <= self.title_room(side, cx.text, t)).map(str::to_owned);
        }
        let (mut result, mut bytes);
        loop {
            let prose = self.prose(t);
            let blocks = if self.on_dictionary() {
                let shown = Shown {
                    state: &self.state,
                    pending: self.pending,
                    long: too_long(&self.query),
                    warnings: &self.warnings,
                    forms_hint: self.forms_hint(),
                    asked: self.catalog.iter().filter(|d| !d.disabled).count(),
                    title: headword(&self.state).filter(|_| whole_title),
                    said: self.said.is_some(),
                };
                shown.blocks(&prose, cx.l10n)
            } else {
                self.tabs.content(&prose, cx.l10n)
            };
            bytes =
                blocks.iter().map(|b| if let StyledBlock::Paragraph(p) = b { p.text.len() } else { 0 }).sum::<usize>();
            let (full, paged_h) = (self.body_full, self.body_paged.h);
            result = StyledPagination::new(blocks, full.w, full.h).and_then(|mut pages| {
                cx.text.paginate_styled_until(&mut pages, 1)?;
                let paged = !(pages.is_complete() && pages.pages().len() <= 1);
                if paged {
                    pages.repage(paged_h)?;
                    cx.text.paginate_styled_until(&mut pages, 1)?;
                }
                let target = match at {
                    Some(at) => cx.text.paginate_styled_to(&mut pages, at)?,
                    None => target,
                };
                cx.text.paginate_styled_until(&mut pages, target + 1)?;
                Ok((pages, paged, target))
            });
            // A message too long for the low block it usually has.
            if matches!(&result, Ok((_, true, _))) && !self.grew && !self.is_tall() && self.on_wikipedia() {
                self.grew = true;
                self.place(t);
                continue;
            }
            break;
        }
        match result {
            Ok((pages, paged, target)) => {
                self.paged = paged;
                let count = pages.pages().len();
                self.pager.set(target.min(count.saturating_sub(1)), count);
                self.pager.incomplete = !pages.is_complete();
                self.pages = Some(pages);
            }
            Err(e) => {
                self.layout_error = Some(cx.l10n.fmt("lookup-layout-error", &[("error", e.to_string().into())]));
                self.paged = false;
                self.pager.set(0, 1);
                self.pager.incomplete = false;
            }
        }
        self.place(t);
        self.layout_timing = (started, started.elapsed());
        log::debug!(
            "dictionary first page pagination: {:?}, {bytes} text bytes, {} pages, complete {}",
            self.layout_timing.1,
            self.pages.as_ref().map_or(0, |p| p.pages().len()),
            self.pages.as_ref().is_some_and(StyledPagination::is_complete)
        );
    }
    /// How high the foot is with these buttons, without the arrows and with
    /// them: the text ends above it.
    fn measure_foot(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.foot.set(self.foot_chips(), self.foot_note());
        let (area, counted) = (self.foot_area(t), !self.landscape());
        // As wide as the count gets, so that it never takes another row.
        let count = [("current", "00".into()), ("total", "00".into())];
        let turns = Turns { back: true, on: true, count: self.l10n.fmt("pager-counter", &count) };
        let mut height = |turns: Option<Turns>| {
            let empty = self.foot.is_empty() && turns.is_none();
            self.foot.set_turns(turns);
            Some(if empty { 0 } else { area.bottom() - self.foot.lay_out(area, counted, cx.text, t) })
        };
        let (with, without) = (height(Some(turns)), height(None));
        // With another dictionary to go to, the arrows always show.
        self.foot_heights = [if self.has_neighbours() { with } else { without }, with];
    }
    /// Takes in what came and lays everything out. Before the page's
    /// selection is drawn, which `covers` hides a part of.
    pub fn prepare(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.place(t);
        // On the page the finger touched, before a reply replaces it.
        if self.resolve_word(cx) {
            self.place(t);
        }
        // Drawing the cached book page takes long enough that a warm lookup
        // may have finished since. Consume it before laying out, so the first
        // update can contain the definition. The reply, or a request it
        // repeated, may change what else shows.
        let request = self.request;
        if self.take_reply(true) || self.request != request {
            self.place(t);
        }
        log::debug!("dictionary status draw: {}, set {}", self.status(), self.active_set);
        if self.keyboard.visible {
            return;
        }
        self.measure_foot(cx);
        self.place(t);
        self.paginate(cx);
        let turns = self.turns();
        // Measured again: a message that grew the block has another foot.
        self.foot.set_turns(turns);
        self.foot.lay_out(self.foot_area(t), !self.landscape(), cx.text, t);
    }
    /// Leaves out the lines that only a part of would show of: at the top once
    /// the page is moved up, and over the keyboard. The page's own `bars`
    /// too. Before the selection is drawn, whose handles may reach there.
    pub fn clear_cut_lines(&self, bars: &[Rect], cx: &mut DrawCx) {
        let t = cx.theme;
        let lift = self.lift(t);
        let cut = |y: i32| bars.iter().find(|bar| bar.y < y && y < bar.bottom());
        if lift > 0 {
            let line = lift + self.cut_line(lift, t);
            let h = cut(self.screen.y + lift).map_or(line, |bar| line.max(bar.bottom() - self.screen.y));
            cx.fill(Rect { h, ..self.screen }, PAPER);
        }
        // On the page, before it is moved up.
        let end = lift
            + if self.keyboard.visible {
                self.keyboard.rect().y
            } else if self.landscape() {
                self.page().bottom()
            } else {
                self.block.y
            };
        let line = if self.keyboard.visible { self.page_end(lift, t) + lift } else { end };
        let from = cut(end).map_or(line, |bar| line.min(bar.y));
        cx.fill(Rect { y: from, h: end - from, ..self.screen }, PAPER);
    }
    /// The page as it is, moved up so that the word stays in view.
    fn draw_moved_page(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let lift = self.lift(t);
        if lift > 0 {
            cx.canvas.shift_up(lift, PAPER);
        }
        if !self.landscape() && !self.keyboard.visible {
            // Nothing of the page shows beside the round corners.
            let top = self.block.y;
            cx.fill(Rect { y: top, h: self.screen.bottom() - top, ..self.screen }, PAPER);
        }
    }
    fn draw_block(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let b = self.block;
        if self.landscape() {
            SidePanel::new(
                self.side(t),
                From::Bottom,
                b.w,
                b.h,
                Rect { h: b.bottom() - self.screen.y, ..self.screen },
                t,
            )
            .draw(cx);
        } else {
            let radius = t.sizes.radius_panel;
            cx.canvas.fill_rounded_rect(Rect { h: b.h + radius, ..b }, radius as f32, BAR);
            cx.ground.sheet = Some(b.y);
        }
        cx.canvas.fill_rounded_rect(self.field_rect, t.sizes.radius_tile as f32, PAPER);
        if let Some(line) = self.pull_line(t) {
            let ink = if self.pull.is_some() { INK } else { INK_OFF };
            cx.canvas.fill_rounded_rect(line, line.h as f32 / 2.0, ink);
            if self.pull.is_some() {
                cx.hint(line, RefreshMode::Fast);
            }
        }
        if !self.on_wikipedia() {
            let deeper = !self.history.is_empty();
            for (i, tile) in self.tools.iter().enumerate() {
                if i == HIGHLIGHT && deeper { &self.back } else { tile }.draw(cx);
            }
        }
    }
    /// Over the page, after `prepare`.
    pub fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.draw_moved_page(cx);
        if self.keyboard.visible {
            self.keyboard.draw(cx);
            self.typed.draw(cx, true, "");
            return;
        }
        self.draw_block(cx);
        if self.tabs.current() != Tab::Translate || self.tabs.needs_target() {
            self.draw_heading(cx);
        }
        if let Some(pages) = &mut self.pages {
            let started = std::time::Instant::now();
            // Keep accents, italic overhangs and descenders in the gaps.
            let clip = self.body.inset(-t.mm(0.5).max(2));
            if let Err(e) = cx.text.draw_styled_page(cx.canvas, pages, self.pager.page, self.body, clip, t.hairline) {
                log::error!("dictionary page draw: {e:#}");
            }
            log::debug!("dictionary page draw: {:?}", started.elapsed());
        }
        if let Some(WordPress { hit: Some(Some(hit)), .. }) = &self.word_press {
            for r in &hit.rects {
                let r = r.inset_xy(-t.mm(0.5), 0);
                cx.canvas.invert_rect(r);
                cx.hint(r, RefreshMode::Fast);
            }
        }
        if let Some(list) = self.list.as_ref().filter(|l| l.fits()) {
            list.draw(cx);
        }
        if let Some(error) = &self.layout_error {
            cx.text.draw(cx.canvas, error, t.body, self.body, HAlign::Left);
        }
        match &self.style_picker {
            Some(picker) => picker.draw(cx),
            None => self.foot.draw(cx, !self.landscape()),
        }
        self.bar.draw(cx);
        if let Some((_, choices)) = &self.choices {
            choices.draw(cx);
        }
    }
}
