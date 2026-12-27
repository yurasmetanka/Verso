//! The Text panel, in the place of the Reader Menu: the font, four numbers
//! and More. The font list and More take its place and come back to it.
//!
//! The numbers, the paragraph choices and the fonts listed are those of
//! Settings (`screens/text_sheet`). "Ignore the book's" is worded the other
//! way round from what is saved: a black Margins means `book_margins` is off.

use super::{CAPTION_MM, CHOICE_MM, COLUMN_MM, Controls, PageTouch, PanelEvent, WIDE_MM};
use crate::document::{Alignment, FontFace, PUBLISHER_FONT, Typography};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::i18n::L10n;
use crate::platform::KeyAction;
use crate::screens::reader_menu::{BookBars, MenuBook};
use crate::screens::text_sheet::{
    FirstFont, Setting, choose_paragraphs, listed_fonts, paragraph_choice, paragraph_labels,
};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Tile;
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use std::time::Instant;

/// Fonts on one page of the list, where the screen is high enough.
const FONT_ROWS: usize = 7;
const FONTS_W_MM: f32 = 42.35;
/// The size of a font's name, in its own font.
const FONT_NAME_MM: f32 = 3.4;

/// The fonts the open book can be read in.
pub(in crate::screens::reader) struct BookFonts {
    pub fonts: Vec<FontFace>,
    /// The book has fonts of its own.
    pub publisher: bool,
    /// Its language, which picks the script fonts listed.
    pub language: String,
    /// Font packs are on offer.
    pub more: bool,
}
impl BookFonts {
    fn listed(&self, typography: &Typography) -> Vec<FontFace> {
        let first = if self.publisher { FirstFont::Publisher } else { FirstFont::None };
        listed_fonts(&self.fonts, first, &self.language, &typography.font)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum Part {
    Main,
    Fonts,
    More,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum Control {
    /// Shows a part: the font list, More, or back to the first.
    Open(Part),
    /// A row of the font list.
    Font(usize),
    /// The next page of it, or the one before.
    Page(bool),
    Paragraphs(usize),
    Alignment(Alignment),
    Hyphens,
    IgnoreMargins,
    IgnoreSpacing,
    IgnoreStyles,
}

pub(in crate::screens::reader) struct TextPanel {
    l10n: L10n,
    side: Side,
    pub bars: BookBars,
    panel: SidePanel,
    part: Part,
    controls: Controls<Control>,
    numbers: Vec<(Setting, LevelColumn)>,
    /// The fonts to choose from and what else the list needs.
    book: BookFonts,
    listed: Vec<FontFace>,
    page: usize,
    pages: usize,
    /// "1 of 2", between the arrows.
    counter: Rect,
    /// Where "Loading fonts…" goes while there is none to list.
    loading: Option<Rect>,
    touch: PageTouch,
}

impl TextPanel {
    pub fn new(t: &Theme, side: Side, bars: BookBars, book: BookFonts, typography: &Typography, l10n: L10n) -> Self {
        let listed = book.listed(typography);
        let mut panel = Self {
            l10n,
            side,
            panel: SidePanel::new(side, From::Bottom, 0, 0, bars.page(t), t),
            bars,
            part: Part::Main,
            controls: Controls::new(),
            numbers: Vec::new(),
            book,
            listed,
            page: 0,
            pages: 1,
            counter: Rect::default(),
            loading: None,
            touch: PageTouch::default(),
        };
        panel.show(Part::Main, t, typography);
        panel
    }

    /// Puts `part` in the panel's place. The font list opens on the page with
    /// the current font.
    fn show(&mut self, part: Part, t: &Theme, typography: &Typography) {
        self.part = part;
        self.controls = Controls::new();
        self.numbers.clear();
        self.loading = None;
        match part {
            Part::Main => self.place_main(t),
            Part::Fonts => {
                let current = self.listed.iter().position(|f| f.name == typography.font).unwrap_or(0);
                self.page = current / self.font_rows(t).0;
                self.place_fonts(t);
            }
            Part::More => self.place_more(t),
        }
        self.sync(typography);
    }

    /// The fonts came in, or changed, while the panel is open.
    pub fn set_fonts(&mut self, fonts: Vec<FontFace>, t: &Theme, typography: &Typography) {
        self.book.fonts = fonts;
        self.listed = self.book.listed(typography);
        self.show(self.part, t, typography);
    }

    fn back(&self) -> (Control, Tile) {
        (Control::Open(Part::Main), Tile::wide(Icon::ArrowLeft, self.l10n.t("text-panel-back")))
    }

    fn number(&mut self, setting: Setting, column: LevelColumn, rect: Rect) {
        let mut column = column;
        column.place(rect);
        self.numbers.push((setting, column));
    }

    fn column(&self, setting: Setting, name: &str) -> LevelColumn {
        LevelColumn::number(self.l10n.t(name), setting.steps.min, setting.steps.max)
    }

    fn place_main(&mut self, t: &Theme) {
        let (wide_h, column_h) = (t.sizes.nav_h, t.mm(COLUMN_MM));
        let page = self.bars.page(t);
        let gap = t.sizes.gap;
        let font = (Control::Open(Part::Fonts), Tile::choice(""));
        let more = (Control::Open(Part::More), Tile::wide(Icon::Menu, self.l10n.t("text-panel-more")));
        let names = [
            (Setting::WEIGHT, "text-panel-weight"),
            (Setting::CONTRAST, "page-view-contrast"),
            (Setting::SIZE, "text-panel-size"),
            (Setting::LINE_SPACING, "text-panel-line-spacing"),
        ];
        let heights = [wide_h, column_h, column_h, wide_h];
        let cells: Vec<Rect>;
        if SidePanel::height(From::Bottom, &heights, t) <= page.h {
            let w = SidePanel::width(2, t);
            let (panel, rows) = SidePanel::of_rows(self.side, From::Bottom, w, 0, &heights, 0, page, t);
            self.panel = panel;
            self.controls.row(rows[0], gap, [font]);
            cells = rows[1..3].iter().flat_map(|row| row.columns(2, gap)).collect();
            self.controls.row(rows[3], gap, [more]);
        } else {
            // A low screen has all four numbers side by side.
            let (w, heights) = (SidePanel::width(4, t), [wide_h, column_h]);
            let (panel, rows) = SidePanel::of_rows(self.side, From::Bottom, w, 0, &heights, 0, page, t);
            self.panel = panel;
            self.controls.row(rows[0], gap, [font, more]);
            cells = rows[1].columns(4, gap);
        }
        for ((setting, name), cell) in names.into_iter().zip(cells) {
            self.number(setting, self.column(setting, name), cell);
        }
    }

    /// Rows on one page of the font list, and whether it has pages to turn.
    fn font_rows(&self, t: &Theme) -> (usize, bool) {
        let total = self.listed.len() + usize::from(self.book.more);
        let fits = |rows: usize, turns: bool| {
            let choices = rows + usize::from(turns);
            let mut heights = vec![t.mm(CHOICE_MM); choices];
            heights.push(t.sizes.nav_h);
            SidePanel::height(From::Bottom, &heights, t) <= self.bars.page(t).h
        };
        if total <= FONT_ROWS && fits(total.max(1), false) {
            return (total.max(1), false);
        }
        ((1..=FONT_ROWS).rev().find(|&rows| fits(rows, true)).unwrap_or(1), true)
    }

    fn place_fonts(&mut self, t: &Theme) {
        self.controls = Controls::new();
        let (per, turns) = self.font_rows(t);
        let total = self.listed.len() + usize::from(self.book.more);
        self.pages = total.div_ceil(per).max(1);
        self.page = self.page.min(self.pages - 1);
        let mut heights = vec![t.mm(CHOICE_MM); per + usize::from(turns)];
        heights.push(t.sizes.nav_h);
        let w = t.mm(FONTS_W_MM);
        let (panel, rows) = SidePanel::of_rows(self.side, From::Bottom, w, 0, &heights, 0, self.bars.page(t), t);
        self.panel = panel;
        let gap = t.sizes.gap;
        for (i, row) in (self.page * per..total).zip(&rows[..per]) {
            self.controls.row(*row, gap, [(Control::Font(i), Tile::choice(""))]);
        }
        self.loading = self.listed.is_empty().then_some(rows[0]);
        if turns {
            let row = rows[per];
            let (left, rest) = row.split_left(t.sizes.tile_w);
            let (right, middle) = rest.split_right(t.sizes.tile_w);
            self.counter = middle;
            for (forward, icon, cell, on) in [
                (false, Icon::ChevronLeft, left, self.page > 0),
                (true, Icon::ChevronRight, right, self.page + 1 < self.pages),
            ] {
                let mut tile = Tile::icon(icon);
                tile.dimmed = !on;
                self.controls.row(cell, gap, [(Control::Page(forward), tile)]);
            }
        }
        self.controls.row(rows[rows.len() - 1], gap, [self.back()]);
    }

    /// Turns the font list's page; false at either end.
    fn turn(&mut self, forward: bool, t: &Theme, typography: &Typography) -> bool {
        let to = if forward { self.page + 1 } else { self.page.wrapping_sub(1) };
        if self.part != Part::Fonts || to >= self.pages {
            return false;
        }
        self.page = to;
        self.place_fonts(t);
        self.sync(typography);
        true
    }

    fn place_more(&mut self, t: &Theme) {
        let (choice, caption) = (t.mm(CHOICE_MM), t.mm(CAPTION_MM));
        let heights = [caption, choice, choice, caption, choice, choice, caption, choice, t.sizes.nav_h];
        let w = t.mm(WIDE_MM);
        let (panel, rows) = SidePanel::of_rows(self.side, From::Bottom, w, 0, &heights, 3, self.bars.page(t), t);
        self.panel = panel;
        let (l10n, gap) = (self.l10n, t.sizes.gap);
        let choice = |control: Control, label: &str| (control, Tile::choice(l10n.t(label)));

        self.controls.caption(rows[0], l10n.t("text-panel-paragraphs"), t);
        let labels = paragraph_labels(l10n);
        let paragraphs = std::array::from_fn::<_, 4, _>(|i| (Control::Paragraphs(i), Tile::choice(&*labels[i])));
        self.controls.row(rows[1], gap, paragraphs);
        let spacing = self.column(Setting::PARAGRAPH_SPACING, "text-panel-gap").lying();
        self.number(Setting::PARAGRAPH_SPACING, spacing, rows[2]);

        self.controls.caption(rows[3], l10n.t("text-panel-lines"), t);
        let alignment = [
            choice(Control::Alignment(Alignment::Book), "text-sheet-align-book"),
            choice(Control::Alignment(Alignment::Left), "text-sheet-align-left"),
            choice(Control::Alignment(Alignment::Justify), "text-sheet-align-justify"),
        ];
        self.controls.row(rows[4], gap, alignment);
        // Two thirds and one.
        let (words, hyphens) = rows[5].split_left((rows[5].w - gap) * 2 / 3);
        let spacing = self.column(Setting::WORD_SPACING, "text-sheet-word-spacing").lying();
        self.number(Setting::WORD_SPACING, spacing, words);
        let hyphens = Rect { x: hyphens.x + gap, w: hyphens.w - gap, ..hyphens };
        self.controls.row(hyphens, gap, [choice(Control::Hyphens, "text-panel-hyphens")]);

        self.controls.caption(rows[6], l10n.t("text-panel-ignore"), t);
        let ignore = [
            choice(Control::IgnoreMargins, "text-panel-ignore-margins"),
            choice(Control::IgnoreSpacing, "text-panel-ignore-spacing"),
            choice(Control::IgnoreStyles, "text-panel-ignore-styles"),
        ];
        self.controls.row(rows[7], gap, ignore);
        self.controls.row(rows[8], gap, [self.back()]);
    }

    /// Brings the controls in line with `typography`.
    pub fn sync(&mut self, typography: &Typography) {
        for (setting, column) in &mut self.numbers {
            let value = (setting.get)(typography);
            column.set(value, (setting.show)(value));
            column.enabled = (setting.enabled)(typography);
        }
        for (control, tile) in &mut self.controls.tiles {
            tile.on = match *control {
                Control::Open(_) | Control::Page(_) => false,
                Control::Font(i) => self.listed.get(i).is_some_and(|f| f.name == typography.font),
                Control::Paragraphs(i) => i == paragraph_choice(typography),
                Control::Alignment(alignment) => alignment == typography.alignment,
                Control::Hyphens => typography.hyphenate,
                Control::IgnoreMargins => !typography.book_margins,
                Control::IgnoreSpacing => !typography.book_line_spacing,
                Control::IgnoreStyles => !typography.book_styles,
            };
        }
    }

    pub fn deadline(&self) -> Instant {
        self.numbers.iter().filter_map(|(_, c)| c.deadline()).fold(self.bars.deadline(), Instant::min)
    }

    /// Whether the clock moved on, and whether a held button stepped.
    pub fn on_tick(&mut self, now: Instant, typography: &mut Typography) -> (bool, bool) {
        let clock = self.bars.on_tick(now);
        let mut stepped = false;
        for (setting, column) in &mut self.numbers {
            if let Some(LevelEvent::Step(step)) = column.on_tick(now) {
                setting.step(step, typography);
                stepped = true;
            }
        }
        if stepped {
            self.sync(typography);
        }
        (clock, stepped)
    }

    /// What touches can change without an event.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(&self) -> (Part, usize, Option<usize>, Vec<Option<LevelEvent>>, ([bool; 2], (u32, bool))) {
        let held = self.numbers.iter().map(|(_, c)| c.pressed()).collect();
        (self.part, self.page, self.controls.pressed(), held, self.bars.bar.visual_state())
    }

    /// Page buttons turn the font list's pages.
    pub fn on_key(&mut self, key: KeyAction, t: &Theme, typography: &Typography) -> bool {
        self.turn(key.step() > 0, t, typography)
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, typography: &mut Typography) -> Option<PanelEvent> {
        let (panel, bars) = (&self.panel, &self.bars);
        if let Some(event) = self.touch.take(g, |p| panel.contains(p) || bars.contains(p)) {
            return event;
        }
        // The bar is of use while a change is previewed: the reader closes
        // the panel first, and what was asked for waits for the layout.
        if let Some(event) = self.bars.on_gesture(g, true) {
            return Some(PanelEvent::Bars(event));
        }
        if let Gesture::Swipe { dir, from, .. } = *g
            && self.part == Part::Fonts
            && self.panel.contains(from)
            && let Direction::Left | Direction::Right = dir
        {
            self.controls.on_gesture(g);
            self.turn(dir == Direction::Left, t, typography);
            return None;
        }
        let before = typography.clone();
        for (setting, column) in &mut self.numbers {
            if let Some(LevelEvent::Step(step)) = column.on_gesture(g) {
                setting.step(step, typography);
            }
        }
        match self.controls.on_gesture(g) {
            Some(Control::Open(part)) => {
                self.show(part, t, typography);
                return None;
            }
            Some(Control::Page(forward)) => {
                self.turn(forward, t, typography);
                return None;
            }
            Some(Control::Font(i)) => match self.listed.get(i) {
                Some(font) => typography.font.clone_from(&font.name),
                None => return Some(PanelEvent::MoreFonts),
            },
            Some(Control::Paragraphs(i)) => choose_paragraphs(typography, i),
            Some(Control::Alignment(alignment)) => typography.alignment = alignment,
            Some(Control::Hyphens) => typography.hyphenate = !typography.hyphenate,
            Some(Control::IgnoreMargins) => typography.book_margins = !typography.book_margins,
            Some(Control::IgnoreSpacing) => typography.book_line_spacing = !typography.book_line_spacing,
            Some(Control::IgnoreStyles) => typography.book_styles = !typography.book_styles,
            None => {}
        }
        if *typography == before {
            return None;
        }
        self.sync(typography);
        Some(PanelEvent::Changed)
    }

    pub fn draw(&mut self, cx: &mut DrawCx, book: &MenuBook, typography: &Typography) {
        self.bars.draw(cx, book);
        self.panel.draw(cx);
        self.controls.draw(cx);
        self.numbers.iter().for_each(|(_, column)| column.draw(cx));
        let t = cx.theme;
        for (control, tile) in &self.controls.tiles {
            match *control {
                Control::Open(Part::Fonts) => self.draw_current_font(cx, tile, typography),
                Control::Font(i) => {
                    let rect = tile.rect().inset_xy(t.mm(2.5), 0);
                    match self.listed.get(i) {
                        Some(font) => draw_font_name(cx, font, tile.ink(), rect, HAlign::Left),
                        None => cx.label(&cx.l10n.t("font-more"), t.text.option, tile.ink(), rect, HAlign::Left),
                    }
                }
                _ => {}
            }
        }
        if self.part == Part::Fonts {
            if self.pages > 1 {
                let place = [("current", (self.page + 1).into()), ("total", self.pages.into())];
                cx.label(&cx.l10n.fmt("pager-counter", &place), t.text.detail, INK_SOFT, self.counter, HAlign::Center);
            }
            if let Some(rect) = self.loading {
                cx.label(&cx.l10n.t("font-loading"), t.text.detail, INK_SOFT, rect, HAlign::Center);
            }
        }
    }

    /// The font's name in itself, over "Font".
    fn draw_current_font(&self, cx: &mut DrawCx, tile: &Tile, typography: &Typography) {
        let t = cx.theme;
        let (name_h, under) = (t.mm(4.25), t.text.auto_off);
        let r = tile.rect().inset_xy(t.sizes.gap, 0);
        let top = r.y + (r.h - name_h - under.line) / 2;
        let face = self.book.fonts.iter().chain(&self.listed).find(|f| f.name == typography.font);
        let none = FontFace { name: typography.font.clone(), file: None };
        draw_font_name(cx, face.unwrap_or(&none), tile.ink(), Rect::new(r.x, top, r.w, name_h), HAlign::Center);
        let soft = if tile.is_pressed() { tile.ink() } else { INK_SOFT };
        let line = Rect::new(r.x, top + name_h, r.w, under.line);
        cx.label(&cx.l10n.t("text-sheet-font"), under, soft, line, HAlign::Center);
    }

    #[cfg(test)]
    pub fn part(&self) -> Part {
        self.part
    }
    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.panel.rect()
    }
    #[cfg(test)]
    pub fn tile(&self, control: Control) -> &Tile {
        &self.controls.tiles.iter().find(|(c, _)| *c == control).expect("the part has it").1
    }
    /// `+` and `−` of the number with these steps.
    #[cfg(test)]
    pub fn steps(&self, setting: Setting) -> [Rect; 2] {
        self.numbers.iter().find(|(s, _)| s.steps == setting.steps).expect("the part has it").1.steps()
    }
    /// Everything that takes touches in the panel.
    #[cfg(test)]
    pub fn targets(&self) -> Vec<Rect> {
        let numbers = self.numbers.iter().map(|(_, c)| c.rect());
        self.controls.tiles.iter().map(|(_, tile)| tile.rect()).chain(numbers).collect()
    }
}

/// A font's name in the font itself.
fn draw_font_name(cx: &mut DrawCx, font: &FontFace, ink: u8, rect: Rect, align: HAlign) {
    let t = cx.theme;
    let family = cx.text.book_family(&font.name, font.file.as_deref());
    let style = TextStyle::new(t.mm(FONT_NAME_MM) as f32, Weight::Regular, family);
    let style = LineStyle { style, line: t.mm(4.25) };
    if font.name == PUBLISHER_FONT {
        cx.label(&cx.l10n.t("font-publisher"), style, ink, rect, align);
    } else {
        cx.label(&font.name, style, ink, rect, align);
    }
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::screens::reader_menu::BarSetup;
    use crate::ui::fit::Parts;
    let typography = Typography::default();
    let bars = BookBars::new(t, screen, Side::Right, BarSetup::sample(), l10n, Instant::now());
    let book = BookFonts { fonts: Vec::new(), publisher: true, language: String::new(), more: true };
    let mut panel = TextPanel::new(t, Side::Right, bars, book, &typography, l10n);
    let mut samples = Vec::new();
    for (part, name) in [(Part::Main, "Text panel"), (Part::Fonts, "Text panel fonts"), (Part::More, "Text panel More")]
    {
        panel.show(part, t, &typography);
        samples.extend(super::fit_parts(name, panel.rect(), &panel.controls, t, text));
        for (_, column) in &panel.numbers {
            let (needed, room) = column.name_fit(t, text);
            samples.push(Parts::new(name, panel.rect(), []).title(Rect { w: room, ..column.rect() }, needed));
        }
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::screens::reader_menu::BarSetup;

    const PW5: Rect = Rect::new(0, 0, 1236, 1648);

    fn panel(screen: Rect, side: Side, fonts: usize, typography: &Typography) -> (Theme, TextPanel) {
        let (t, l10n) = (Theme::for_dpi(300), L10n::default());
        let bars = BookBars::new(&t, screen, side, BarSetup::sample(), l10n, Instant::now());
        let fonts = (0..fonts).map(|i| FontFace { name: format!("Font {i:02}"), file: None }).collect();
        let book = BookFonts { fonts, publisher: true, language: "en".into(), more: true };
        let panel = TextPanel::new(&t, side, bars, book, typography, l10n);
        (t, panel)
    }
    fn tap(p: &mut TextPanel, t: &Theme, typography: &mut Typography, at: Point) -> Option<PanelEvent> {
        p.on_gesture(&Gesture::Down(at), t, typography);
        p.on_gesture(&Gesture::Tap(at), t, typography)
    }

    #[test]
    fn each_part_stands_where_the_design_has_it_on_both_sides() {
        let typography = Typography::default();
        for side in [Side::Right, Side::Left] {
            let (t, mut p) = panel(PW5, side, 10, &typography);
            for (part, w, h) in [(Part::Main, 376, 1036), (Part::Fonts, 500, 1116), (Part::More, 620, 900)] {
                p.show(part, &t, &typography);
                let x = if side == Side::Left { 0 } else { PW5.w - w };
                assert_eq!(p.rect(), Rect::new(x, 1372 - h, w, h), "{side:?} {part:?}");
            }
        }
    }

    /// Everything can be reached on low and small screens too, a gap apart.
    #[test]
    fn every_control_fits_on_every_screen() {
        let mut typography = Typography::default();
        let screens = [(1236, 1648), (1648, 1236), (1072, 1448), (1448, 1072), (1860, 2480), (2480, 1860)];
        for (w, h) in screens {
            let (t, mut p) = panel(Rect::new(0, 0, w, h), Side::Right, 12, &typography);
            let mut listed = 0;
            for part in [Part::Main, Part::Fonts, Part::More] {
                p.show(part, &t, &typography);
                loop {
                    let (targets, page) = (p.targets(), p.bars.page(&t));
                    listed += p.controls.tiles.iter().filter(|(c, _)| matches!(c, Control::Font(_))).count();
                    for (i, a) in targets.iter().enumerate() {
                        assert!(page.contains_rect(a) && a.h >= t.mm(CHOICE_MM), "{w}x{h} {part:?}: {a:?}");
                        let clear = |b: &Rect| a.inset(1 - t.sizes.gap).intersect(b).is_none();
                        assert!(targets[i + 1..].iter().all(clear), "{w}x{h} {part:?}: {a:?} is too close");
                    }
                    if !p.turn(true, &t, &typography) {
                        break;
                    }
                }
            }
            // Twelve, the publisher's and More fonts…
            assert_eq!(listed, 14, "{w}x{h}");
        }
        // More leaves five lines of text above it.
        let (t, mut p) = panel(PW5, Side::Right, 0, &typography);
        p.show(Part::More, &t, &typography);
        typography.size_pt = Typography::default().size_pt;
        let line = typography.font_px(300.0) * typography.line_spacing / 100 * 6 / 5;
        assert!(p.rect().y - t.sizes.status_h >= 5 * line, "{} for lines of {line}", p.rect().y);
    }

    #[test]
    fn the_font_list_opens_at_the_font_in_use_and_turns_its_pages() {
        let mut typography = Typography { font: "Font 09".into(), ..Typography::default() };
        let (t, mut p) = panel(PW5, Side::Right, 12, &typography);
        p.show(Part::Fonts, &t, &typography);
        assert_eq!((p.page, p.pages), (1, 2));
        assert!(p.tile(Control::Page(true)).dimmed && !p.tile(Control::Page(false)).dimmed);
        // The publisher's own is first.
        assert!(p.tile(Control::Font(10)).on);
        let back = p.rect().center();
        p.on_gesture(&Gesture::Down(back), &t, &mut typography);
        let to = Point::new(back.x + 200, back.y);
        p.on_gesture(&Gesture::Swipe { dir: Direction::Right, from: back, to }, &t, &mut typography);
        assert_eq!(p.page, 0);
        let first = p.tile(Control::Font(0)).rect().center();
        assert!(matches!(tap(&mut p, &t, &mut typography, first), Some(PanelEvent::Changed)));
        assert_eq!((typography.font.as_str(), p.part), (PUBLISHER_FONT, Part::Fonts));
        assert!(p.on_key(KeyAction::PageNext, &t, &typography) && !p.on_key(KeyAction::PageNext, &t, &typography));
        let more = p.tile(Control::Font(13)).rect().center();
        assert!(matches!(tap(&mut p, &t, &mut typography, more), Some(PanelEvent::MoreFonts)));
        // One page of them has no page buttons, and none at all says so.
        for (fonts, loading) in [(3, false), (0, true)] {
            let (t, mut p) = panel(PW5, Side::Right, fonts, &typography);
            p.book.publisher = false;
            p.book.more = false;
            typography.font = "Font 00".into();
            p.listed = p.book.listed(&typography);
            p.show(Part::Fonts, &t, &typography);
            assert!(!p.controls.tiles.iter().any(|(c, _)| matches!(c, Control::Page(_))));
            assert_eq!(p.loading.is_some(), loading, "{fonts}");
        }
    }

    /// "Ignore the book's Margins" is the saved `book_margins` turned around:
    /// what is saved keeps its meaning.
    #[test]
    fn ignoring_the_books_own_is_the_saved_switch_turned_around() {
        type Saved = fn(&Typography) -> bool;
        let cases: [(Control, Saved); 3] = [
            (Control::IgnoreMargins, |t| t.book_margins),
            (Control::IgnoreSpacing, |t| t.book_line_spacing),
            (Control::IgnoreStyles, |t| t.book_styles),
        ];
        for (control, saved) in cases {
            for on in [true, false] {
                let mut typography =
                    Typography { book_margins: on, book_line_spacing: on, book_styles: on, ..Typography::default() };
                let (t, mut p) = panel(PW5, Side::Right, 0, &typography);
                p.show(Part::More, &t, &typography);
                assert_eq!(p.tile(control).on, !on, "{control:?}");
                let at = p.tile(control).rect().center();
                assert!(matches!(tap(&mut p, &t, &mut typography, at), Some(PanelEvent::Changed)));
                assert_eq!((saved(&typography), p.tile(control).on), (!on, on), "{control:?}");
                let changed = cases.iter().filter(|(_, saved)| saved(&typography) != on).count();
                assert_eq!(changed, 1, "{control:?} alone");
            }
        }
    }

    #[test]
    fn the_gap_between_paragraphs_steps_only_where_there_is_one() {
        let mut typography = Typography::default();
        let (t, mut p) = panel(PW5, Side::Right, 0, &typography);
        p.show(Part::More, &t, &typography);
        for (i, steps) in [(0, false), (1, false), (2, true), (3, true)] {
            let at = p.tile(Control::Paragraphs(i)).rect().center();
            tap(&mut p, &t, &mut typography, at);
            assert_eq!(paragraph_choice(&typography), i);
            let before = typography.paragraph_spacing;
            let [more, _] = p.steps(Setting::PARAGRAPH_SPACING);
            assert_eq!(tap(&mut p, &t, &mut typography, more.center()).is_some(), steps, "{i}");
            assert_eq!(typography.paragraph_spacing != before, steps, "{i}");
        }
    }
}
