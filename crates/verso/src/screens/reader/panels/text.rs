//! The Text panel, in the place of the Reader Menu: Font, Size and Lines, one
//! at a time, over a row that picks the part and has Back. The row stays where
//! it is; only the panel's height changes with the part. In Settings, whose own
//! bar has Back, the parts have the row to themselves.
//!
//! The numbers, the paragraph choices and the fonts listed are those of
//! Settings (`screens/text_choices`). "Ignore the book's" is worded the other
//! way round from what is saved: a black Margins means `book_margins` is off.

use super::{CHOICE_MM, Controls, PageTouch, PanelEvent, WIDE_MM, two_and_one};
use crate::document::{Alignment, FontFace, PUBLISHER_FONT, Typography};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::i18n::L10n;
use crate::platform::KeyAction;
use crate::screens::reader_menu::{BookBars, MenuBook};
use crate::screens::text_choices::{
    FirstFont, Setting, choose_paragraphs, listed_fonts, paragraph_choice, paragraph_labels,
};
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Tile;
use crate::ui::widgets::button::shrink_to;
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::CHOICE_LEAST_MM;
use std::time::Instant;

/// Fonts on one page of the list, where the screen is high enough.
const FONT_ROWS: usize = 4;
const FONT_COLUMNS: usize = 2;
const FONT_MM: f32 = 9.65;
/// The rows of fonts stand this much further apart than a gap.
const FONT_APART_MM: f32 = 0.3;
/// The size of a font's name, in its own font.
const FONT_NAME_MM: f32 = 3.22;
/// A number's row in Size, and its `−` and `+`.
const NUMBER_MM: f32 = 9.3;
const NUMBER_END_MM: f32 = 12.7;
/// The captions of Lines.
const LINES_CAPTION_MM: f32 = 2.37;

/// The fonts the open book can be read in.
pub(in crate::screens) struct BookFonts {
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
        let first = self.publisher.then_some(FirstFont::Publisher);
        listed_fonts(&self.fonts, first, &self.language, &typography.font)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Part {
    Font,
    Size,
    Lines,
}
impl Part {
    /// In the order of their buttons.
    const ALL: [(Part, &'static str); 3] =
        [(Part::Font, "text-sheet-font"), (Part::Size, "text-panel-size"), (Part::Lines, "text-panel-lines")];

    /// The part at `index` of `ALL`; Size where there is none.
    pub fn at(index: usize) -> Self {
        Self::ALL.get(index).map_or(Part::Size, |(part, _)| *part)
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Control {
    /// Shows a part in the place of the one open.
    Open(Part),
    /// To the menu.
    Back,
    /// A font of the list; past its end, More fonts….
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

/// What stands above and below the panel.
pub(in crate::screens) enum Around {
    /// The status bar and the reading bar, which are the panel's.
    Book(Box<BookBars>),
    /// The bars of Settings, which leave this.
    Frame(Rect),
}

pub(in crate::screens) struct TextPanel {
    l10n: L10n,
    side: Side,
    /// None in Settings.
    pub bars: Option<BookBars>,
    /// The screen between the bars.
    area: Rect,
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
    pub fn new(
        t: &Theme,
        side: Side,
        around: Around,
        book: BookFonts,
        part: Part,
        typography: &Typography,
        l10n: L10n,
    ) -> Self {
        let listed = book.listed(typography);
        let (area, bars) = match around {
            Around::Book(bars) => (bars.page(t), Some(*bars)),
            Around::Frame(area) => (area, None),
        };
        let mut panel = Self {
            l10n,
            side,
            panel: SidePanel::new(side, From::Bottom, 0, 0, area, t),
            bars,
            area,
            part,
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
        panel.show(part, t, typography);
        panel
    }

    /// Shows `part`. The font list opens on the page with the current font.
    fn show(&mut self, part: Part, t: &Theme, typography: &Typography) {
        self.part = part;
        self.controls = Controls::new();
        self.numbers.clear();
        self.loading = None;
        match part {
            Part::Font => {
                let current = self.listed.iter().position(|f| f.name == typography.font).unwrap_or(0);
                self.page = current / (self.font_rows(t).0 * FONT_COLUMNS);
                self.place_fonts(t);
            }
            Part::Size => self.place_size(t),
            Part::Lines => self.place_lines(t),
        }
        self.sync(typography);
    }

    /// The height of the row that picks the part, with the space over it.
    fn below(t: &Theme) -> i32 {
        t.mm(CHOICE_MM) + 3 * t.sizes.gap
    }

    /// Stands the panel around rows of `heights`, `apart` further from each
    /// other than a gap, with the row of parts and Back under them. Where the
    /// page is too low, the rows from `split` on go beside the first ones.
    /// The row of parts keeps its size and its place at the screen's edge.
    fn stand(&mut self, heights: &[i32], apart: i32, split: usize, t: &Theme) -> Vec<Rect> {
        let (page, below, gap) = (self.area, Self::below(t), t.sizes.gap);
        let (side, w) = (self.side, t.mm(WIDE_MM));
        let least = SidePanel::height(From::Bottom, heights, t) + apart;
        let above = page.split_bottom(below).1;
        let (upper, rows) = SidePanel::of_rows(side, From::Bottom, w, least, heights, split, above, t);
        self.panel = SidePanel::new(side, From::Bottom, upper.rect().w, upper.rect().h + below, page, t);

        let (content, row_w) = (self.panel.content(), (w - 2 * t.sizes.pad_panel).min(self.panel.content().w));
        let x = if side == Side::Left { content.x } else { content.right() - row_w };
        let row = Rect { x, w: row_w, ..content.split_bottom(t.mm(CHOICE_MM)).0 };
        let parts = Part::ALL.map(|(part, name)| (Control::Open(part), Tile::choice(self.l10n.t(name))));
        if self.bars.is_some() {
            self.controls.row_with_back(row, gap, side, 4, parts, Control::Back);
        } else {
            self.controls.row(row, gap, parts);
        }
        rows
    }

    /// The fonts came in, or changed, while the panel is open.
    pub fn set_fonts(&mut self, fonts: Vec<FontFace>, t: &Theme, typography: &Typography) {
        self.book.fonts = fonts;
        self.listed = self.book.listed(typography);
        self.show(self.part, t, typography);
    }

    fn number(&mut self, setting: Setting, column: LevelColumn, rect: Rect) {
        let mut column = column;
        column.place(rect);
        self.numbers.push((setting, column));
    }

    fn column(&self, setting: Setting, name: &str) -> LevelColumn {
        LevelColumn::number(self.l10n.t(name), setting.steps.min, setting.steps.max)
    }

    /// The number used most is the lowest, nearest to the thumb.
    fn place_size(&mut self, t: &Theme) {
        let rows = self.stand(&[t.mm(NUMBER_MM); 4], 0, 2, t);
        let names = [
            (Setting::WEIGHT, "text-panel-weight"),
            (Setting::CONTRAST, "page-view-contrast"),
            (Setting::LINE_SPACING, "text-panel-line-spacing"),
            (Setting::SIZE, "text-panel-size"),
        ];
        for ((setting, name), row) in names.into_iter().zip(rows) {
            self.number(setting, self.column(setting, name).lying_wide(t.mm(NUMBER_END_MM)), row);
        }
    }

    /// The fonts and More fonts…, or none while they load.
    fn choices(&self) -> usize {
        self.listed.len() + usize::from(self.book.more && !self.listed.is_empty())
    }

    /// The list's rows of fonts, and of the page buttons where it has them,
    /// and how much further apart they are than a gap in all.
    fn font_heights(rows: usize, turns: bool, t: &Theme) -> (Vec<i32>, i32) {
        let mut heights = vec![t.mm(FONT_MM); rows];
        heights.extend(turns.then(|| t.mm(CHOICE_MM)));
        let apart = t.mm(FONT_APART_MM * (heights.len() - 1) as f32);
        (heights, apart)
    }

    /// Rows on one page of the font list, and whether it has pages to turn.
    fn font_rows(&self, t: &Theme) -> (usize, bool) {
        let fits = |rows: usize, turns: bool| {
            let (heights, apart) = Self::font_heights(rows, turns, t);
            SidePanel::height(From::Bottom, &heights, t) + apart + Self::below(t) <= self.area.h
        };
        let all = self.choices().div_ceil(FONT_COLUMNS).max(1);
        if all <= FONT_ROWS && fits(all, false) {
            return (all, false);
        }
        ((1..=FONT_ROWS).rev().find(|&rows| fits(rows, true)).unwrap_or(1), true)
    }

    fn place_fonts(&mut self, t: &Theme) {
        self.controls = Controls::new();
        let (per_page, turns) = self.font_rows(t);
        let (total, per) = (self.choices(), per_page * FONT_COLUMNS);
        self.pages = total.div_ceil(per).max(1);
        self.page = self.page.min(self.pages - 1);
        let (heights, apart) = Self::font_heights(per_page, turns, t);
        let rows = self.stand(&heights, apart, 0, t);
        let gap = t.sizes.gap;
        let cells = rows[..per_page].iter().flat_map(|row| row.columns(FONT_COLUMNS, gap));
        for (i, cell) in (self.page * per..total).zip(cells) {
            let label = if i < self.listed.len() { "".into() } else { self.l10n.t("font-more") };
            self.controls.row(cell, gap, [(Control::Font(i), Tile::choice(label))]);
        }
        self.loading = self.listed.is_empty().then_some(rows[0]);
        if turns {
            let (left, rest) = rows[per_page].split_left(t.sizes.tile_w);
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
    }

    /// Turns the font list's page; false at either end.
    fn turn(&mut self, forward: bool, t: &Theme, typography: &Typography) -> bool {
        let to = if forward { self.page + 1 } else { self.page.wrapping_sub(1) };
        if self.part != Part::Font || to >= self.pages {
            return false;
        }
        self.page = to;
        self.place_fonts(t);
        self.sync(typography);
        true
    }

    fn place_lines(&mut self, t: &Theme) {
        let (choice, caption) = (t.mm(CHOICE_MM), t.mm(LINES_CAPTION_MM));
        let heights = [caption, choice, choice, caption, choice, choice, caption, choice];
        let rows = self.stand(&heights, 0, 3, t);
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
        let [words, hyphens] = two_and_one(rows[5], gap);
        let spacing = self.column(Setting::WORD_SPACING, "text-sheet-word-spacing").lying();
        self.number(Setting::WORD_SPACING, spacing, words);
        self.controls.row(hyphens, gap, [choice(Control::Hyphens, "text-panel-hyphens")]);

        self.controls.caption(rows[6], l10n.t("text-panel-ignore"), t);
        let ignore = [
            choice(Control::IgnoreMargins, "text-panel-ignore-margins"),
            choice(Control::IgnoreSpacing, "text-panel-ignore-spacing"),
            choice(Control::IgnoreStyles, "text-panel-ignore-styles"),
        ];
        self.controls.row(rows[7], gap, ignore);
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
                Control::Open(part) => part == self.part,
                Control::Back | Control::Page(_) => false,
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

    pub fn deadline(&self) -> Option<Instant> {
        let clock = self.bars.as_ref().map(BookBars::deadline);
        self.numbers.iter().filter_map(|(_, c)| c.deadline()).chain(clock).min()
    }

    /// Whether the clock moved on, and whether a held button stepped.
    pub fn on_tick(&mut self, now: Instant, typography: &mut Typography) -> (bool, bool) {
        let clock = self.bars.as_mut().is_some_and(|bars| bars.on_tick(now));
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
    pub fn visual_state(
        &self,
    ) -> (Part, usize, Option<usize>, Vec<Option<LevelEvent>>, Option<([bool; 2], (u32, bool))>) {
        let held = self.numbers.iter().map(|(_, c)| c.pressed()).collect();
        (self.part, self.page, self.controls.pressed(), held, self.bars.as_ref().map(|bars| bars.bar.visual_state()))
    }

    /// Page buttons turn the font list's pages.
    pub fn on_key(&mut self, key: KeyAction, t: &Theme, typography: &Typography) -> bool {
        self.turn(key.step() > 0, t, typography)
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, typography: &mut Typography) -> Option<PanelEvent> {
        let (panel, bars) = (&self.panel, &self.bars);
        if let Some(event) =
            self.touch.take(g, |p| panel.contains(p) || bars.as_ref().is_some_and(|bars| bars.contains(p)))
        {
            return event;
        }
        // The bar is of use while a change is previewed: the reader closes
        // the panel first, and what was asked for waits for the layout.
        if let Some(event) = self.bars.as_mut().and_then(|bars| bars.on_gesture(g, true)) {
            return Some(PanelEvent::Bars(event));
        }
        if let Gesture::Swipe { dir, from, .. } = *g
            && self.part == Part::Font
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
                if part != self.part {
                    self.show(part, t, typography);
                }
                return None;
            }
            Some(Control::Back) => return Some(PanelEvent::Back),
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

    /// `book`: for the bars around it.
    pub fn draw(&mut self, cx: &mut DrawCx, book: Option<&MenuBook>) {
        if let Some((bars, book)) = self.bars.as_mut().zip(book) {
            bars.draw(cx, book);
        }
        self.panel.draw(cx);
        self.controls.draw(cx);
        self.numbers.iter().for_each(|(_, column)| column.draw(cx));
        let t = cx.theme;
        for (control, tile) in &self.controls.tiles {
            if let Control::Font(i) = *control
                && let Some(font) = self.listed.get(i)
            {
                draw_font_name(cx, font, tile.ink(), tile.rect().inset_xy(t.sizes.gap, 0));
            }
        }
        if self.part == Part::Font {
            if self.pages > 1 {
                let place = [("current", (self.page + 1).into()), ("total", self.pages.into())];
                cx.label(&cx.l10n.fmt("pager-counter", &place), t.text.detail, INK, self.counter, HAlign::Center);
            }
            if let Some(rect) = self.loading {
                cx.label(&cx.l10n.t("font-loading"), t.text.detail, INK_SOFT, rect, HAlign::Center);
            }
        }
    }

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

/// A font's name in the font itself, smaller where it is long and then cut.
fn draw_font_name(cx: &mut DrawCx, font: &FontFace, ink: u8, rect: Rect) {
    let t = cx.theme;
    let family = cx.text.book_family(&font.name, font.file.as_deref());
    let style = TextStyle::new(t.mm(FONT_NAME_MM) as f32, Weight::Regular, family);
    let publisher = (font.name == PUBLISHER_FONT).then(|| cx.l10n.t("font-publisher"));
    let name = publisher.as_deref().unwrap_or(&font.name);
    let style = shrink_to(cx.text, name, style, rect.w, CHOICE_LEAST_MM / FONT_NAME_MM);
    cx.label(name, LineStyle { style, line: t.mm(4.25) }, ink, rect, HAlign::Center);
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::screens::reader_menu::BarSetup;
    use crate::ui::fit::Parts;
    let typography = Typography::default();
    let bars = BookBars::new(t, screen, side, BarSetup::sample(), l10n, Instant::now());
    let book = BookFonts { fonts: Vec::new(), publisher: true, language: String::new(), more: true };
    let mut panel = TextPanel::new(t, side, Around::Book(Box::new(bars)), book, Part::Size, &typography, l10n);
    let mut samples = Vec::new();
    for (part, name) in
        [(Part::Font, "Text panel, Font"), (Part::Size, "Text panel, Size"), (Part::Lines, "Text panel, Lines")]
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
        let panel = TextPanel::new(&t, side, Around::Book(Box::new(bars)), book, Part::Size, typography, l10n);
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
            let x = if side == Side::Left { 0 } else { PW5.w - 620 };
            for (part, h) in [(Part::Size, 666), (Part::Font, 814), (Part::Lines, 888)] {
                p.show(part, &t, &typography);
                assert_eq!(p.rect(), Rect::new(x, 1372 - h, 620, h), "{side:?} {part:?}");
                // The same row under each, with the open part black and Back
                // at the edge of the screen.
                let mut row =
                    [Control::Open(Part::Font), Control::Open(Part::Size), Control::Open(Part::Lines), Control::Back];
                if side == Side::Left {
                    row.rotate_right(1);
                }
                for (i, control) in row.into_iter().enumerate() {
                    let tile = p.tile(control);
                    assert_eq!(tile.rect(), Rect::new(x + 26 + i as i32 * 145, 1244, 133, 106), "{side:?} {part:?}");
                    assert_eq!(tile.on, control == Control::Open(part), "{control:?}");
                }
                let lowest = p.targets().iter().filter(|r| r.y < 1244).map(Rect::bottom).max();
                assert_eq!(lowest, Some(1208), "{part:?}: more room over that row");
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
            for part in [Part::Font, Part::Size, Part::Lines] {
                p.show(part, &t, &typography);
                loop {
                    let (targets, page) = (p.targets(), p.area);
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
        // The highest leaves five lines of text above it.
        let (t, mut p) = panel(PW5, Side::Right, 0, &typography);
        p.show(Part::Lines, &t, &typography);
        typography.size_pt = Typography::default().size_pt;
        let line = typography.font_px(300.0) * typography.line_spacing / 100 * 6 / 5;
        assert!(p.rect().y - t.sizes.status_h >= 5 * line, "{} for lines of {line}", p.rect().y);
    }

    #[test]
    fn the_font_list_opens_at_the_font_in_use_and_turns_its_pages() {
        let mut typography = Typography { font: "Font 09".into(), ..Typography::default() };
        let (t, mut p) = panel(PW5, Side::Right, 12, &typography);
        p.show(Part::Font, &t, &typography);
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
        assert_eq!((typography.font.as_str(), p.part), (PUBLISHER_FONT, Part::Font));
        assert!(p.on_key(KeyAction::PageNext, &t, &typography) && !p.on_key(KeyAction::PageNext, &t, &typography));
        let more = p.tile(Control::Font(13)).rect().center();
        assert!(matches!(tap(&mut p, &t, &mut typography, more), Some(PanelEvent::MoreFonts)));
        // One page of them has no page buttons, and none at all says so.
        for (fonts, loading, h) in [(8, false, 693), (3, false, 434), (0, true, 304)] {
            let (t, mut p) = panel(PW5, Side::Right, fonts, &typography);
            p.book.publisher = false;
            p.book.more = false;
            typography.font = "Font 00".into();
            p.listed = p.book.listed(&typography);
            p.show(Part::Font, &t, &typography);
            assert_eq!(p.rect().h, h, "{fonts} fonts: lower without them");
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
                p.show(Part::Lines, &t, &typography);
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
        p.show(Part::Lines, &t, &typography);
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
