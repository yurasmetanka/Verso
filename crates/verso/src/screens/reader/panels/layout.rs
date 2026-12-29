//! The Layout panel: the bars, the progress line and the margins, changed on
//! the page itself. It has no bars around it; each part of the page's own bars
//! is a gray tile at the edge of the screen instead, and a tap on one turns
//! the panel into the list of what that part can show.
//!
//! The tiles stay at the edge whatever the margins are, and the progress line
//! beside a bar moves with them. They need more room than the bars they stand
//! for, so a line of text they would cut is left out while the panel is open.

use super::{CAPTION_MM, CHOICE_MM, COLUMN_MM, Controls, PageTouch, PanelEvent, WIDE_MM};
use crate::geom::{Point, Rect};
use crate::gfx::HAlign;
use crate::i18n::L10n;
use crate::page_layout::{Bar, BarItem, Margins, PIECES_MM, PageGeometry, PageLayout, ProgressLine};
use crate::reader::bars::{BarData, ItemText};
use crate::screens::reader::bars::{self, BarStyle};
use crate::screens::reader::progress_line;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::Tile;
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::stepper::Step;
use crate::ui::widgets::tile::stacked_style;
use std::time::Instant;

/// How far above the edge of the screen the panel and the list stand, clear
/// of the bottom bar's tiles.
const ABOVE_EDGE_MM: f32 = 13.2;
const LIST_ABOVE_EDGE_MM: f32 = 15.9;
/// The list is as high as the panel's place, 1050 px at 300 dpi.
const LIST_H_MM: f32 = 88.9;
/// Kept free at the top for the top bar's tiles.
const BELOW_TOP_MM: f32 = 12.0;
/// The tiles of a bar's parts: their height, and their place from the edge.
const PART_H_MM: f32 = 6.95;
const PART_EDGE_MM: f32 = 2.0;
/// From the progress line's far edge to the tiles.
const LINE_MM: f32 = 2.0;
/// How much further than the tiles the page is cleared, at most, to not cut
/// a line of text in two.
const CLEAR_MM: f32 = 12.0;

/// What Chapter marks does, in one line (`fit_samples`).
const MARKS_NOTE: &str = "layout-chapter-marks-note";

/// A bar of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Edge {
    Top,
    Bottom,
}
impl Edge {
    const BOTH: [Edge; 2] = [Edge::Top, Edge::Bottom];

    fn bar(self, layout: &PageLayout) -> &Bar {
        if self == Edge::Top { &layout.top } else { &layout.bottom }
    }
    fn bar_mut(self, layout: &mut PageLayout) -> &mut Bar {
        if self == Edge::Top { &mut layout.top } else { &mut layout.bottom }
    }
    /// The progress line on this side.
    fn line(self) -> ProgressLine {
        if self == Edge::Top { ProgressLine::Top } else { ProgressLine::Bottom }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Margin {
    Top,
    Side,
    Bottom,
}
impl Margin {
    const ALL: [(Margin, &'static str); 3] = [
        (Margin::Top, "layout-margin-top"),
        (Margin::Side, "layout-margin-side"),
        (Margin::Bottom, "layout-margin-bottom"),
    ];

    fn of(self, margins: &mut Margins) -> &mut u32 {
        match self {
            Margin::Top => &mut margins.top,
            Margin::Side => &mut margins.sides,
            Margin::Bottom => &mut margins.bottom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Control {
    TwoPages,
    ExtendText,
    ChapterMarks,
    Bar(Edge),
    Line(ProgressLine),
    ResetMargins,
    /// What the part tapped shows.
    Item(Option<BarItem>),
    /// From a part's list to the panel, and from the panel to the menu.
    Back,
}

/// One of a bar's three parts.
type Part = (Edge, usize);

/// Where Back goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens) enum Way {
    /// To the menu the panel was opened from.
    Menu,
    /// Held open from the bottom bar there was none before it, and Back
    /// closes the panel.
    Page,
    /// In Settings, whose own bar has Back: only a part's list has one.
    Nowhere,
}

pub(in crate::screens) struct LayoutPanel {
    l10n: L10n,
    screen: Rect,
    side: Side,
    /// A PDF or comic: margins, one more line and two pages do nothing for it.
    fixed: bool,
    way: Way,
    panel: SidePanel,
    controls: Controls<Control>,
    /// Where the line about Chapter marks is, if there is room for it.
    marks_note: Option<Rect>,
    margins: Vec<(Margin, LevelColumn)>,
    /// The parts of the bars that are on.
    parts: Vec<(Part, Tile)>,
    /// The part whose list is open.
    picked: Option<Part>,
    touch: PageTouch,
}

impl LayoutPanel {
    pub fn new(t: &Theme, screen: Rect, side: Side, fixed: bool, way: Way, layout: &PageLayout, l10n: L10n) -> Self {
        let mut panel = Self {
            l10n,
            screen,
            side,
            fixed,
            way,
            panel: SidePanel::new(side, From::Edge, 0, 0, screen, t),
            controls: Controls::new(),
            marks_note: None,
            margins: Vec::new(),
            parts: Vec::new(),
            picked: None,
            touch: PageTouch::default(),
        };
        panel.place(t);
        panel.sync(t, layout);
        panel
    }

    /// Where the panel may be, `above` mm over the bottom edge.
    fn page(&self, above: f32, t: &Theme) -> Rect {
        self.screen.split_top(t.mm(BELOW_TOP_MM)).1.split_bottom(t.mm(above)).1
    }

    /// Puts up the panel, or the list for the part tapped.
    fn place(&mut self, t: &Theme) {
        self.controls = Controls::new();
        self.marks_note = None;
        self.margins.clear();
        if self.picked.is_some() { self.place_list(t) } else { self.place_panel(t) }
    }

    fn place_panel(&mut self, t: &Theme) {
        let (l10n, gap) = (self.l10n, t.sizes.gap);
        let (choice, caption) = (t.mm(CHOICE_MM), t.mm(CAPTION_MM));
        let bars = [choice, caption, choice];
        let (w, page) = (SidePanel::width(3, t), self.page(ABOVE_EDGE_MM, t));
        // The first column's rows, and all of them, with or without the note.
        let rows = |note: &[i32]| {
            let first = [&[choice, choice], note, &bars].concat();
            let all = [&first[..], &[caption, t.mm(COLUMN_MM), choice]].concat();
            (first.len(), all)
        };
        let low = |heights: &[i32]| SidePanel::height(From::Edge, heights, t) <= page.h;
        let (split, plain) = rows(&[]);
        let (split_noted, noted) = rows(&[t.text.detail.line]);
        // The note never costs the panel its one column, nor its rows their height.
        let has_note = !self.fixed && if low(&plain) { low(&noted) } else { low(&noted[..split_noted]) };
        let (split, heights) = match (self.fixed, has_note) {
            (true, _) => (0, [&bars[..], &[choice]].concat()),
            (_, true) => (split_noted, noted),
            _ => (split, plain),
        };
        let (panel, rows) = SidePanel::of_rows(self.side, From::Edge, w, 0, &heights, split, page, t);
        self.panel = panel;
        let mut rows = rows.into_iter();
        let mut row = || rows.next().unwrap_or_default();
        let tile = |control: Control, label: &str| (control, Tile::choice(l10n.t(label)));

        let marks = tile(Control::ChapterMarks, "layout-chapter-marks");
        // Beside Back at the end, where a book of text has Reset margins.
        let marks_last = if self.fixed {
            Some(marks)
        } else {
            self.controls.row(row(), gap, [tile(Control::TwoPages, "layout-two-pages")]);
            self.controls.row(row(), gap, [tile(Control::ExtendText, "layout-panel-one-more-line"), marks]);
            self.marks_note = has_note.then(&mut row).map(|r| r.inset_xy(t.mm(0.5), 0));
            None
        };
        let bars =
            [tile(Control::Bar(Edge::Top), "layout-bar-top"), tile(Control::Bar(Edge::Bottom), "layout-bar-bottom")];
        self.controls.row(row(), gap, bars);
        self.controls.caption(row(), l10n.t("layout-panel-progress-line"), t);
        let line = [
            tile(Control::Line(ProgressLine::Off), "layout-progress-off"),
            tile(Control::Line(ProgressLine::Top), "layout-progress-top"),
            tile(Control::Line(ProgressLine::Bottom), "layout-progress-bottom"),
        ];
        self.controls.row(row(), gap, line);
        let last = marks_last.unwrap_or_else(|| {
            self.controls.caption(row(), l10n.t("layout-panel-margins"), t);
            for ((margin, name), cell) in Margin::ALL.into_iter().zip(row().columns(3, gap)) {
                let mut column = LevelColumn::number(l10n.t(name), Margins::STEPS.min, Margins::STEPS.max);
                column.place(cell);
                self.margins.push((margin, column));
            }
            tile(Control::ResetMargins, "layout-panel-reset-margins")
        });
        if self.way == Way::Nowhere {
            return self.controls.row(row(), gap, [last]);
        }
        // Over two of the three columns, and Back under the third.
        self.controls.row_with_back(row(), gap, self.side, 3, [last], Control::Back);
    }

    fn place_list(&mut self, t: &Theme) {
        use BarItem::*;
        let (choice, caption, gap) = (t.mm(CHOICE_MM), t.mm(CAPTION_MM), t.sizes.gap);
        let heights = [caption, choice, choice, choice, caption, choice, choice, choice, caption, choice];
        let page = self.page(LIST_ABOVE_EDGE_MM, t);
        let (w, least) = (t.mm(WIDE_MM), t.mm(LIST_H_MM));
        let (panel, rows) = SidePanel::of_rows(self.side, From::Edge, w, least, &heights, 4, page, t);
        self.panel = panel;
        let tile = |item: Option<BarItem>| (Control::Item(item), Tile::choice(""));
        let pair = |a: BarItem, b: Option<BarItem>| [tile(Some(a)), tile(b)];
        let l10n = self.l10n;
        self.controls.caption(rows[0], l10n.t("layout-part-chapter"), t);
        self.controls.row(rows[1], gap, pair(ChapterTitle, Some(ChapterPagesLeft)));
        self.controls.row(rows[2], gap, pair(PagesLeft, Some(PageInChapter)));
        self.controls.row(rows[3], gap, pair(TimeLeftChapter, None));
        self.controls.caption(rows[4], l10n.t("layout-part-book"), t);
        self.controls.row(rows[5], gap, pair(BookTitle, Some(Author)));
        self.controls.row(rows[6], gap, pair(PageTotal, Some(BookPage)));
        self.controls.row(rows[7], gap, pair(Percent, Some(TimeLeftBook)));
        self.controls.caption(rows[8], l10n.t("layout-part-kindle"), t);
        let kindle = [Clock24, Clock12, Battery].map(|item| tile(Some(item)));
        self.controls.row_with_back(rows[9], gap, self.side, 4, kindle, Control::Back);
    }

    /// The tiles of `edge`'s bar: a row near the edge of the screen.
    fn part_row(&self, edge: Edge, t: &Theme) -> Rect {
        let (h, from_edge) = (t.mm(PART_H_MM), t.mm(PART_EDGE_MM));
        let y = if edge == Edge::Top { self.screen.y + from_edge } else { self.screen.bottom() - from_edge - h };
        Rect::new(self.screen.x, y, self.screen.w, h).inset_xy(t.sizes.pad_panel, 0)
    }

    /// Brings the controls and the bars' tiles in line with `layout`.
    pub fn sync(&mut self, t: &Theme, layout: &PageLayout) {
        let on = |(edge, _): &Part| edge.bar(layout).on;
        let shown: Vec<Part> =
            Edge::BOTH.into_iter().flat_map(|edge| (0..3).map(move |slot| (edge, slot))).filter(on).collect();
        if !shown.iter().eq(self.parts.iter().map(|(part, _)| part)) {
            let tile = |part: Part| {
                let (edge, slot) = part;
                let mut tile = Tile::choice("");
                tile.ground = BAR;
                let cell = self.part_row(edge, t).column(3, t.sizes.gap, slot);
                tile.place(cell);
                // Low tiles: the strip to the edge of the screen is theirs too.
                let (top, bottom) =
                    if edge == Edge::Top { (self.screen.y, cell.bottom()) } else { (cell.y, self.screen.bottom()) };
                tile.reach(Rect { y: top, h: bottom - top, ..cell });
                (part, tile)
            };
            self.parts = shown.into_iter().map(tile).collect();
        }
        for (part, tile) in &mut self.parts {
            tile.on = self.picked == Some(*part);
        }
        let item = self.picked.map(|(edge, slot)| edge.bar(layout).slots[slot]);
        for (control, tile) in &mut self.controls.tiles {
            (tile.on, tile.dimmed) = match *control {
                Control::TwoPages => (layout.two_pages, false),
                Control::ExtendText => (layout.text_to_footer && layout.has_footer(), !layout.has_footer()),
                Control::ChapterMarks => {
                    let line = layout.progress != ProgressLine::Off;
                    (layout.chapter_marks && line, !line)
                }
                Control::Bar(edge) => (edge.bar(layout).on, false),
                Control::Line(line) => (layout.progress == line, false),
                Control::ResetMargins => (false, layout.margins == Margins::default()),
                Control::Item(shown) => (item == Some(shown), false),
                Control::Back => (false, false),
            };
        }
        let mut margins = layout.margins;
        for (margin, column) in &mut self.margins {
            let mm = *margin.of(&mut margins);
            column.set(mm as i32, mm.to_string());
        }
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.margins.iter().filter_map(|(_, column)| column.deadline()).min()
    }

    /// A held margin button steps on; true when one did.
    pub fn on_tick(&mut self, now: Instant, t: &Theme, layout: &mut PageLayout) -> bool {
        let before = layout.margins;
        for (margin, column) in &mut self.margins {
            if let Some(event) = column.on_tick(now) {
                step(*margin, event, &mut layout.margins);
            }
        }
        if layout.margins == before {
            return false;
        }
        self.sync(t, layout);
        true
    }

    /// What touches can change without an event.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(&self) -> (Option<Part>, Option<usize>, Option<usize>, Vec<Option<LevelEvent>>) {
        let part = self.parts.iter().position(|(_, tile)| tile.is_pressed());
        (self.picked, self.controls.pressed(), part, self.margins.iter().map(|(_, c)| c.pressed()).collect())
    }

    fn contains(&self, p: Point, t: &Theme) -> bool {
        let edge = |edge: Edge| {
            let row = self.part_row(edge, t);
            if edge == Edge::Top { p.y < row.bottom() } else { p.y >= row.y }
        };
        self.panel.contains(p) || Edge::BOTH.into_iter().any(|e| edge(e) && self.parts.iter().any(|(p, _)| p.0 == e))
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, layout: &mut PageLayout) -> Option<PanelEvent> {
        let ours = matches!(g, Gesture::Down(p) if self.contains(*p, t));
        if let Some(event) = self.touch.take(g, |_| ours) {
            return event;
        }
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        let part = self.parts.iter_mut().find_map(|(part, tile)| tapped(tile).then_some(*part));
        if let Some(part) = part {
            // The black one again: back to the panel.
            self.pick((self.picked != Some(part)).then_some(part), t, layout);
            return None;
        }
        let before = layout.clone();
        for (margin, column) in &mut self.margins {
            if let Some(event) = column.on_gesture(g) {
                step(*margin, event, &mut layout.margins);
            }
        }
        match self.controls.on_gesture(g) {
            Some(Control::TwoPages) => layout.two_pages = !layout.two_pages,
            Some(Control::ExtendText) => layout.text_to_footer = !layout.text_to_footer,
            Some(Control::ChapterMarks) => layout.chapter_marks = !layout.chapter_marks,
            Some(Control::Bar(edge)) => {
                let bar = edge.bar_mut(layout);
                bar.on = !bar.on;
            }
            Some(Control::Line(line)) => layout.progress = line,
            Some(Control::ResetMargins) => layout.margins = Margins::default(),
            Some(Control::Item(item)) => {
                if let Some((edge, slot)) = self.picked {
                    edge.bar_mut(layout).slots[slot] = item;
                }
            }
            Some(Control::Back) if self.picked.is_some() => {
                self.pick(None, t, layout);
                return None;
            }
            Some(Control::Back) => {
                return Some(if self.way == Way::Menu { PanelEvent::Back } else { PanelEvent::Close });
            }
            None => {}
        }
        if *layout == before {
            return None;
        }
        self.sync(t, layout);
        Some(PanelEvent::Changed)
    }

    /// Opens the list of `part`, or the panel again.
    fn pick(&mut self, part: Option<Part>, t: &Theme, layout: &PageLayout) {
        self.picked = part;
        self.place(t);
        self.sync(t, layout);
    }

    /// The page's bars and line that `draw` puts up in its own way.
    pub fn takes(layout: &PageLayout, geometry: PageGeometry) -> PageGeometry {
        let line = Edge::BOTH.into_iter().any(|edge| edge.bar(layout).on && layout.progress == edge.line());
        PageGeometry {
            top_bar: None,
            bottom_bar: None,
            progress_line: geometry.progress_line.filter(|_| !line),
            ..geometry
        }
    }

    /// Over the page drawn without them (`takes`): the bars' tiles and the
    /// line beside them, then the panel.
    pub fn draw(&self, cx: &mut DrawCx, layout: &PageLayout, geometry: &PageGeometry, data: &BarData, rtl: bool) {
        for edge in Edge::BOTH {
            if edge.bar(layout).on {
                self.draw_edge(cx, edge, layout, geometry, data, rtl);
            }
        }
        let t = cx.theme;
        let style = BarStyle::scaled(t, 1.0, t.text.status.style);
        for ((edge, slot), tile) in &self.parts {
            tile.draw(cx);
            let text = edge.bar(layout).slots[*slot].and_then(|item| data.text(item));
            centred(cx, text, tile.ink(), tile.rect().inset_xy(t.sizes.gap, 0), &style);
        }
        self.panel.draw(cx);
        self.controls.draw(cx);
        if let Some(rect) = self.marks_note {
            cx.label(&cx.l10n.t(MARKS_NOTE), t.text.detail, INK, rect, HAlign::Left);
        }
        self.margins.iter().for_each(|(_, column)| column.draw(cx));
        for (control, tile) in &self.controls.tiles {
            if let Control::Item(item) = *control {
                self.draw_item(cx, item, tile, data);
            }
        }
    }

    /// Clears the page under `edge`'s tiles and draws the line beside them.
    fn draw_edge(
        &self,
        cx: &mut DrawCx,
        edge: Edge,
        layout: &PageLayout,
        geometry: &PageGeometry,
        data: &BarData,
        rtl: bool,
    ) {
        let t = cx.theme;
        let (row, top) = (self.part_row(edge, t), edge == Edge::Top);
        let strip = (layout.progress == edge.line()).then(|| {
            let (h, away) = (t.mm(PIECES_MM), t.mm(LINE_MM));
            let y = if top { row.bottom() + away - h } else { row.y - away };
            Rect::new(self.screen.x, y, self.screen.w, h).inset_xy(geometry.side, 0)
        });
        let gap = t.sizes.gap;
        let taken = row.inset(-gap).union(&strip.map_or(row, |strip| strip.inset(-gap)));
        // On to the first row without ink, not to leave half a line of text.
        let mut inner = if top { taken.bottom() } else { taken.y - 1 };
        let blank = |inner: i32| cx.canvas.row_is_paper(inner);
        if let Some(clear) = (0..t.mm(CLEAR_MM)).map(|d| if top { inner + d } else { inner - d }).find(|&y| blank(y)) {
            inner = clear;
        }
        let (from, to) = if top { (self.screen.y, inner) } else { (inner + 1, self.screen.bottom()) };
        cx.fill(Rect::new(self.screen.x, from, self.screen.w, to - from), PAPER);
        if let Some(strip) = strip {
            progress_line::draw(cx, strip, !top, layout.chapter_marks, rtl, data);
        }
    }

    /// What a part can show, over its value now.
    fn draw_item(&self, cx: &mut DrawCx, item: Option<BarItem>, tile: &Tile, data: &BarData) {
        let t = cx.theme;
        let (name, value) = (t.text.option, t.text.auto_off);
        let r = tile.rect().inset_xy(t.mm(0.5), 0);
        let top = r.y + (r.h - name.line - value.line) / 2;
        let label = cx.l10n.t(item_name(item));
        let style = LineStyle { style: stacked_style(cx.text, &label, name.style, r.w, 0), ..name };
        cx.label(&label, style, tile.ink(), Rect::new(r.x, top, r.w, name.line), HAlign::Center);
        let text = match item {
            Some(item) => data.value(item),
            None => Some(ItemText::short(cx.l10n.t("layout-part-empty").into_owned())),
        };
        let soft = if tile.ink() == PAPER { PAPER } else { INK_SOFT };
        let under = Rect::new(r.x, top + name.line, r.w, value.line).inset_xy(t.mm(0.5), 0);
        centred(cx, text, soft, under, &BarStyle::scaled(t, 1.0, value.style));
    }

    #[cfg(test)]
    pub fn is_fixed(&self) -> bool {
        self.fixed
    }
    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.panel.rect()
    }
    #[cfg(test)]
    pub fn tile(&self, control: Control) -> &Tile {
        &self.controls.tiles.iter().find(|(c, _)| *c == control).expect("the panel has it").1
    }
    #[cfg(test)]
    pub fn part(&self, edge: Edge, slot: usize) -> Rect {
        self.parts.iter().find(|(part, _)| *part == (edge, slot)).expect("its bar is on").1.rect()
    }
    /// `+` and `−` of a margin.
    #[cfg(test)]
    pub fn steps(&self, margin: Margin) -> [Rect; 2] {
        self.margins.iter().find(|(m, _)| *m == margin).expect("a book of text").1.steps()
    }
}

fn step(margin: Margin, event: LevelEvent, margins: &mut Margins) {
    if let LevelEvent::Step(step) = event {
        let mm = margin.of(margins);
        *mm = Margins::step(*mm, step == Step::More);
    }
}

/// A bar's item in the middle of `rect`. A title too long for it is cut at a
/// word, with what follows it right after.
fn centred(cx: &mut DrawCx, text: Option<ItemText>, ink: u8, rect: Rect, style: &BarStyle) {
    let text = text.map(|mut text| {
        let mut width = |s: &str| cx.text.width(s, style.text).ceil() as i32;
        let (head, room) = (width(&text.head), rect.w - width(&text.tail));
        if head > room && !text.tail.is_empty() {
            text.head = cx.text.wrap(&text.head, style.text, room, 1).lines.pop().map_or(text.head, |line| line.text);
        }
        (text, ink)
    });
    // Alone in its row: nothing to keep a gap from.
    bars::slots(cx, &[None, text, None], rect, &BarStyle { gap: 0, ..*style });
}

/// What an item is called in its group.
fn item_name(item: Option<BarItem>) -> &'static str {
    let Some(item) = item else { return "layout-picker-nothing" };
    match item {
        BarItem::ChapterTitle | BarItem::BookTitle => "layout-part-title",
        BarItem::ChapterPagesLeft => "layout-part-title-pages-left",
        BarItem::Author => "bar-item-author",
        BarItem::PagesLeft => "layout-part-pages-left",
        BarItem::PageInChapter | BarItem::PageTotal => "layout-part-page",
        BarItem::TimeLeftChapter | BarItem::TimeLeftBook => "layout-part-time-left",
        BarItem::Percent => "bar-item-percent",
        BarItem::BookPage => "bar-item-book-page",
        BarItem::Clock24 => "layout-part-24-hours",
        BarItem::Clock12 => "layout-part-12-hours",
        BarItem::Battery => "bar-item-battery",
    }
}

#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let mut panel = LayoutPanel::new(t, screen, side, false, Way::Menu, &PageLayout::default(), l10n);
    let mut samples = super::fit_parts("Layout panel", panel.rect(), &panel.controls, t, text);
    for (_, column) in &panel.margins {
        let (needed, room) = column.name_fit(t, text);
        samples.push(Parts::new("Layout panel", panel.rect(), []).title(Rect { w: room, ..column.rect() }, needed));
    }
    if let Some(rect) = panel.marks_note {
        let needed = text.width(&l10n.t(MARKS_NOTE), t.text.detail.style).ceil() as i32;
        samples.push(Parts::new("Layout panel", panel.rect(), []).title(rect, needed));
    }
    panel.picked = Some((Edge::Bottom, 0));
    panel.place(t);
    for (control, tile) in &panel.controls.tiles {
        let Control::Item(item) = *control else { continue };
        let (label, rect) = (l10n.t(item_name(item)), tile.rect().inset_xy(t.mm(0.5), 0));
        let style = stacked_style(text, &label, t.text.option.style, rect.w, 0);
        let needed = text.width(&label, style).ceil() as i32;
        samples.push(Parts::new("Layout panel list", panel.rect(), []).title(rect, needed));
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0, 0, 1236, 1648);

    fn panel(layout: &PageLayout, side: Side, fixed: bool) -> LayoutPanel {
        LayoutPanel::new(&Theme::for_dpi(300), SCREEN, side, fixed, Way::Menu, layout, L10n::default())
    }
    fn tap(p: &mut LayoutPanel, layout: &mut PageLayout, at: Point) -> bool {
        let t = Theme::for_dpi(300);
        p.on_gesture(&Gesture::Down(at), &t, layout);
        matches!(p.on_gesture(&Gesture::Tap(at), &t, layout), Some(PanelEvent::Changed))
    }

    #[test]
    fn it_stands_where_the_design_has_it_on_both_sides() {
        let mut layout = PageLayout::default();
        let mut p = panel(&layout, Side::Right, false);
        assert_eq!((p.rect().x, p.rect().w, p.rect().bottom()), (692, 544, 1492));
        assert_eq!(panel(&layout, Side::Left, false).rect(), Rect { x: 0, ..p.rect() });
        // Reset margins under two columns, Back under the third.
        let [reset, back] = [Control::ResetMargins, Control::Back].map(|c| p.tile(c).rect());
        assert_eq!((reset, back), (Rect::new(718, 1360, 324, 106), Rect::new(1054, 1360, 156, 106)));
        assert_eq!(p.rect().y, 354);
        // On the left Back is first, at the edge of the screen.
        let mut left = panel(&layout, Side::Left, false);
        let [reset_left, back_left] = [Control::ResetMargins, Control::Back].map(|c| left.tile(c).rect());
        assert_eq!((back_left, reset_left), (Rect::new(26, 1360, 156, 106), Rect::new(194, 1360, 324, 106)));
        let at = left.part(Edge::Bottom, 1).center();
        tap(&mut left, &mut layout, at);
        let clock = Control::Item(Some(BarItem::Clock24));
        assert_eq!([Control::Back, clock].map(|c| left.tile(c).rect().x), [26, 171]);
        // The default bottom bar's three parts.
        let part = p.part(Edge::Bottom, 1);
        assert_eq!((p.parts.len(), part.y, part.bottom()), (3, 1542, 1624));
        assert!(!tap(&mut p, &mut layout, part.center()), "opening the list changes nothing");
        assert_eq!((p.rect().x, p.rect().w, p.rect().bottom()), (616, 620, 1648 - 188));
        let row = [Some(BarItem::Clock24), Some(BarItem::Clock12), Some(BarItem::Battery)].map(Control::Item);
        for (i, control) in row.into_iter().chain([Control::Back]).enumerate() {
            assert_eq!(p.tile(control).rect(), Rect::new(642 + i as i32 * 145, 1328, 133, 106));
        }
        // A PDF's is shorter, on the same line, with Back in the same place.
        let fixed = panel(&layout, Side::Right, true);
        assert_eq!(fixed.tile(Control::Back).rect(), back);
        assert_eq!((fixed.rect().bottom(), fixed.controls.tiles.len()), (1492, 7));
    }

    #[test]
    fn a_part_of_a_bar_shows_what_is_chosen_from_its_list() {
        let mut layout = PageLayout::default();
        let mut p = panel(&layout, Side::Right, false);
        // At the very edge of the screen: below the tile.
        let last = p.part(Edge::Bottom, 2);
        tap(&mut p, &mut layout, Point::new(last.center().x, SCREEN.bottom() - 1));
        let listed: Vec<_> = p.controls.tiles.iter().map(|(control, _)| *control).collect();
        for item in BarItem::ALL.map(Some).into_iter().chain([None]) {
            assert!(listed.contains(&Control::Item(item)), "{item:?}");
        }
        assert!(p.tile(Control::Item(Some(BarItem::Percent))).on);
        let clock = p.tile(Control::Item(Some(BarItem::Clock24))).rect().center();
        assert!(tap(&mut p, &mut layout, clock));
        assert_eq!(layout.bottom.slots[2], Some(BarItem::Clock24));
        // The list stays; another part is changed by it next, to nothing.
        let first = p.part(Edge::Bottom, 0).center();
        tap(&mut p, &mut layout, first);
        let nothing = p.tile(Control::Item(None)).rect().center();
        assert!(tap(&mut p, &mut layout, nothing));
        assert_eq!(layout.bottom.slots, [None, Some(BarItem::PageTotal), Some(BarItem::Clock24)]);
        // The black part again: back to the panel, whose top bar brings three more.
        tap(&mut p, &mut layout, first);
        let top = p.tile(Control::Bar(Edge::Top)).rect().center();
        assert!(tap(&mut p, &mut layout, top));
        assert!(layout.top.on && p.parts.len() == 6);
        assert_eq!(p.part(Edge::Top, 0).y, 24);
    }

    #[test]
    fn what_does_nothing_is_gray_and_the_margins_step_and_reset() {
        let mut layout = PageLayout { progress: ProgressLine::Off, text_to_footer: true, ..PageLayout::default() };
        layout.bottom.on = false;
        let mut p = panel(&layout, Side::Right, false);
        for control in [Control::ExtendText, Control::ChapterMarks, Control::ResetMargins] {
            let tile = p.tile(control);
            assert!(tile.dimmed && !tile.on, "{control:?}");
            let at = tile.rect().center();
            assert!(!tap(&mut p, &mut layout, at), "{control:?}");
        }
        let [more, less] = p.steps(Margin::Side).map(|r| r.center());
        assert!(tap(&mut p, &mut layout, more));
        assert_eq!(layout.margins.sides, 4);
        let [_, top_less] = p.steps(Margin::Top).map(|r| r.center());
        assert!(!tap(&mut p, &mut layout, top_less), "at its smallest");
        assert!(tap(&mut p, &mut layout, less) && layout.margins == Margins::default());
        tap(&mut p, &mut layout, more);
        let reset = p.tile(Control::ResetMargins).rect().center();
        assert!(tap(&mut p, &mut layout, reset) && layout.margins == Margins::default());
        // Nothing at the edges: a touch there is the page's.
        assert!(p.parts.is_empty() && !p.contains(Point::new(600, 1640), &Theme::for_dpi(300)));
    }
}
