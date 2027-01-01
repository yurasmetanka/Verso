//! The widget gallery (`--screen gallery` in the simulator): the shared parts,
//! on pages laid out as the parts are used: the book menu and quick settings on
//! both sides, a library page with its choices, and every state of the small
//! parts. A swipe or a page-turn button goes to the next page. Everything works,
//! but only on itself. The battery, a tap outside a panel and Home leave the
//! gallery.

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::{Family, HAlign, Icon, TextStyle, Weight};
use crate::platform::KeyAction;
use crate::screens::{Action, EventCx, Screen};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::page_header::{HeaderEvent, PageHeader};
use crate::ui::widgets::progress::{BarLook, Mark, draw_chapter_bar, draw_progress};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::{BottomBar, NavButton, Pager, StatusBar, Step, Tile};

const TEXT: &str = "The lamp in the harbour office had burned all night, and by morning the window was gray with \
    salt. Marta wiped a circle in it with her sleeve and counted the boats. Eleven. There had been twelve at dusk, \
    and nobody had heard an engine.\n\u{2003}She wrote the number in the book, under the others, and drew a line \
    below it as her father used to. Then she put on her coat, took the long glass from its hook and went down to ask \
    the ferryman what he had seen.\n\u{2003}He was mending a net and did not look up. \u{201c}You will want the \
    one with the green door,\u{201d} he said, before she had asked him anything at all.";

/// How long the chapters of a made-up book are, and its position.
const CHAPTERS: [u32; 12] = [50, 44, 25, 46, 39, 49, 43, 48, 43, 44, 48, 86];
const AT: f32 = 0.189;

/// The most light and warmth.
const LEVELS: i32 = 24;

/// A bar drawn on a page: where, for which contents, up to where, and how.
struct SampleBar {
    rect: Rect,
    marks: Vec<Mark>,
    at: f32,
    look: BarLook,
}

/// One page: the parts on it, drawn in this order.
#[derive(Default)]
struct Page {
    text: bool,
    header: Option<PageHeader>,
    bottom: Option<BottomBar>,
    /// Bands of `BAR` for parts that lie on one.
    bands: Vec<Rect>,
    reading_bar: Option<Rect>,
    panel: Option<SidePanel>,
    headings: Vec<(Rect, &'static str)>,
    tiles: Vec<Tile>,
    columns: Vec<LevelColumn>,
    /// Shown as they are: touches don't reach them.
    samples: Vec<Tile>,
    bars: Vec<SampleBar>,
}

pub struct Gallery {
    status: StatusBar,
    pages: Vec<Page>,
    pager: Pager,
}

impl Gallery {
    pub fn new(t: &Theme, screen: Rect) -> Self {
        let mut status = StatusBar::default();
        status.place(screen, t);
        let pages = vec![
            book_menu(t, screen, Side::Right),
            book_menu(t, screen, Side::Left),
            quick_settings(t, screen, Side::Right, 8, None),
            quick_settings(t, screen, Side::Left, 12, Some(0)),
            quick_settings(t, screen, Side::Left, 7, None),
            library(t, screen, Side::Right),
            library(t, screen, Side::Left),
            states(t, screen),
        ];
        Self { status, pager: Pager::new(pages.len()), pages }
    }

    /// What shows pressed, switched or counted, and on which page.
    fn visual_state(&self) -> Vec<i32> {
        let p = &self.pages[self.pager.page];
        let mut state = vec![self.pager.page as i32];
        state.extend(p.tiles.iter().flat_map(|t| [i32::from(t.is_pressed()), i32::from(t.on)]));
        for c in &p.columns {
            let held = c.pressed().map_or(0, |e| match e {
                LevelEvent::Step(Step::More) => 1,
                LevelEvent::Step(Step::Less) => 2,
                LevelEvent::Auto => 3,
            });
            state.extend([held, c.value, i32::from(c.auto == Some(true))]);
        }
        if let Some(h) = &p.header {
            state.extend(h.pressed().map(i32::from));
            state.push(h.page as i32);
        }
        if let Some(b) = &p.bottom {
            state.extend([b.pressed(), b.open].map(|i| i.map_or(-1, |i| i as i32)));
        }
        state
    }

    fn gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let p = &mut self.pages[self.pager.page];
        if let Gesture::Swipe { dir, .. } = *g {
            self.pager.on_swipe(dir);
        }
        if self.status.on_gesture(g) {
            return Action::Exit;
        }
        for i in 0..p.tiles.len() {
            if p.tiles[i].tapped(g) {
                p.tiles[i].on ^= true;
            }
        }
        for column in &mut p.columns {
            if let Some(event) = column.on_gesture(g) {
                change(column, event);
            }
        }
        match p.header.as_mut().and_then(|h| h.on_gesture(g, cx.theme)) {
            Some(HeaderEvent::Title) => cx.toast("The title", None),
            Some(HeaderEvent::Jump) => cx.toast("Go to page", None),
            Some(HeaderEvent::Changed(_) | HeaderEvent::Step { .. }) | None => {}
        }
        if let Some(bar) = &mut p.bottom
            && let Some(i) = bar.on_gesture(g)
        {
            if i == 0 {
                return Action::Exit;
            }
            bar.open = Some(i);
        }
        let outside = matches!(*g, Gesture::Tap(at) if p.panel.as_ref().is_some_and(|panel| {
            let bars = [p.reading_bar, p.bottom.as_ref().map(BottomBar::rect), p.header.as_ref().map(PageHeader::rect)];
            !panel.contains(at) && !bars.into_iter().flatten().any(|bar| bar.contains(at))
        }));
        if outside { Action::Exit } else { Action::None }
    }
}

impl Screen for Gallery {
    fn draw(&mut self, cx: &mut DrawCx) {
        let screen = cx.bounds();
        cx.fill(screen, PAPER);
        self.pages[self.pager.page].draw(cx);
        self.status.draw(cx, false);
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if self.pager.on_key(key).is_some() {
            cx.redraw();
        }
        Action::None
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.visual_state();
        let action = self.gesture(&g, cx);
        if !matches!(g, Gesture::Move(_)) || !matches!(action, Action::None) || self.visual_state() != before {
            cx.redraw();
        }
        action
    }

    fn deadline(&self) -> Option<Instant> {
        self.pages.iter().flat_map(|p| &p.columns).filter_map(LevelColumn::deadline).min()
    }

    /// A held `+` or `−` steps.
    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        for column in self.pages.iter_mut().flat_map(|p| &mut p.columns) {
            if let Some(event) = column.on_tick(cx.now) {
                change(column, event);
                cx.redraw();
            }
        }
        Action::None
    }
}

/// Does what a light column's screen would.
fn change(column: &mut LevelColumn, event: LevelEvent) {
    match event {
        LevelEvent::Step(Step::More) => column.value += 1,
        LevelEvent::Step(Step::Less) => column.value -= 1,
        LevelEvent::Auto => column.auto = column.auto.map(|on| !on),
    }
}

impl Page {
    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        let screen = cx.bounds();
        if self.text {
            let style = TextStyle::new(t.pt(10.5), Weight::Regular, Family::Serif);
            let page = screen.inset_xy(t.sizes.margin_page, t.sizes.status_h + t.mm(1.0));
            let h = cx.text.measure(TEXT, style, Some(page.w as f32)).1.ceil() as i32;
            cx.paragraph(TEXT, style, Rect { h: h.min(page.h), ..page }, HAlign::Left);
        }
        for band in &self.bands {
            cx.fill(*band, BAR);
        }
        if let Some(header) = &mut self.header {
            header.draw(cx);
        }
        if let Some(bar) = &self.bottom {
            bar.draw(cx);
            if let Some(strip) = bar.strip() {
                cx.canvas.fill_rounded_rect(strip, t.sizes.radius_tile as f32, PAPER);
                let text = strip.inset_xy(t.mm(2.7), 0);
                cx.label("Room for the current book", t.text.strip_title, INK, text, HAlign::Left);
            }
        }
        if let Some(bar) = self.reading_bar {
            draw_reading_bar(cx, bar);
        }
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        for (rect, heading) in &self.headings {
            cx.label(heading, t.text.status, INK_SOFT, *rect, HAlign::Left);
        }
        self.tiles.iter().chain(&self.samples).for_each(|tile| tile.draw(cx));
        self.columns.iter().for_each(|column| column.draw(cx));
        for bar in &self.bars {
            if bar.marks.is_empty() {
                draw_progress(cx, bar.rect, bar.at, bar.look);
            } else {
                let pieces = bar.look.pieces(&bar.marks, bar.rect.w, t);
                draw_chapter_bar(cx, bar.rect, &pieces, bar.at, bar.look);
            }
        }
    }
}

/// The reading bar's text beside its two arrows. The bar itself comes with
/// the book menu's own page.
fn draw_reading_bar(cx: &mut DrawCx, bar: Rect) {
    let t = cx.theme;
    cx.fill(bar, BAR);
    let row = Rect::new(bar.x + t.sizes.pad_reading_bar, bar.y + t.mm(2.2), bar.w - 2 * t.sizes.pad_reading_bar, 0);
    let text_w = row.w - 2 * t.sizes.nav_h - t.sizes.gap - t.mm(3.7);
    let first = Rect::new(row.x, row.y + t.mm(0.7), text_w, t.text.bar_title.line);
    let second = Rect::new(row.x, first.bottom() + t.mm(0.5), text_w, t.text.detail.line);
    cx.label("The Green Door", t.text.bar_title, INK, first, HAlign::Left);
    cx.label("18%", t.text.bar_title, INK, first, HAlign::Right);
    cx.label("12 pages left in chapter", t.text.detail, INK_SOFT, second, HAlign::Left);
    cx.label("7 h 30 min left", t.text.detail, INK_SOFT, second, HAlign::Right);
    let next = Rect::new(row.right() - t.sizes.nav_h, row.y, t.sizes.nav_h, t.target);
    for (rect, icon) in [(next.moved(-(next.w + t.sizes.gap), 0), Icon::ChevronLeft), (next, Icon::ChevronRight)] {
        cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, PAPER);
        cx.icon(icon, rect, t.sizes.icon, INK);
    }
}

/// Entries at `level` where chapters of these lengths start.
fn marks(lengths: &[u32], level: usize) -> Vec<Mark> {
    let total: u32 = lengths.iter().sum();
    let mut sum = 0;
    let start = |&len: &u32| {
        let at = sum as f32 / total as f32;
        sum += len;
        Mark { at, level }
    };
    lengths.iter().map(start).collect()
}

/// `screen` between the status bar and a bottom bar `bar_h` high.
fn between_bars(t: &Theme, screen: Rect, bar_h: i32) -> Rect {
    screen.split_top(t.sizes.status_h).1.split_bottom(bar_h).1
}

/// Puts `tiles` in rows of `columns`; a row that isn't full shares its width.
fn place_rows(tiles: &mut [Tile], columns: usize, rows: &[Rect], t: &Theme) {
    for (row, tiles) in rows.iter().zip(tiles.chunks_mut(columns)) {
        let cells = row.columns(tiles.len(), t.sizes.gap);
        for (tile, rect) in tiles.iter_mut().zip(cells) {
            tile.place(rect);
        }
    }
}

/// Light with Auto, and warmth, side by side in `row`.
fn light_columns(row: Rect, light: i32, warmth: i32, auto: bool, t: &Theme) -> Vec<LevelColumn> {
    let mut columns = vec![
        LevelColumn::new(Icon::Sun, light, LEVELS).with_auto(auto, "Auto"),
        LevelColumn::new(Icon::Flame, warmth, LEVELS),
    ];
    columns[1].raised = true;
    for (column, rect) in columns.iter_mut().zip(row.columns(2, t.sizes.gap)) {
        column.place(rect);
    }
    columns
}

/// The book menu, growing out of a reading bar with the bar to drag.
fn book_menu(t: &Theme, screen: Rect, side: Side) -> Page {
    let s = &t.sizes;
    let page = between_bars(t, screen, s.reading_bar_h);
    let panel = SidePanel::new(side, From::Bottom, SidePanel::width(2, t), t.mm(54.95), page, t);
    let rows = panel.rows(&[s.tile_h, s.tile_h, s.tile_h, s.nav_h], t);
    let mut tiles = vec![
        Tile::new(Icon::TextSize, "Text"),
        Tile::new(Icon::Layout, "Layout"),
        Tile::new(Icon::List, "Contents"),
        Tile::new(Icon::Highlighter, "Notes"),
        Tile::new(Icon::Search, "Search"),
        Tile::new(Icon::Bookmark, "Bookmark"),
        Tile::wide(Icon::Library, "Library"),
    ];
    place_rows(&mut tiles, 2, &rows, t);
    let bar = screen.split_bottom(s.reading_bar_h).0;
    let seek = bar.inset_xy(s.pad_reading_bar, 0).split_bottom(t.target + t.mm(1.2)).0.split_top(t.target).0;
    let look = BarLook { on_bar: true, knob: true, ..BarLook::default() };
    Page {
        text: true,
        reading_bar: Some(bar),
        panel: Some(panel),
        tiles,
        bars: vec![SampleBar { rect: seek, marks: marks(&CHAPTERS, 1), at: AT, look }],
        ..Page::default()
    }
}

const QUICK: [(Icon, &str); 12] = [
    (Icon::Wifi, "Wi-Fi"),
    (Icon::Bluetooth, "Bluetooth"),
    (Icon::Moon, "Dark"),
    (Icon::Refresh, "Rotate"),
    (Icon::Sync, "Refresh"),
    (Icon::Terminal, "SSH"),
    (Icon::Power, "Sleep"),
    (Icon::Settings, "Settings"),
    (Icon::Transfer, "Transfer"),
    (Icon::Contrast, "Deep black"),
    (Icon::Library, "Calibre"),
    (Icon::Camera, "Screenshot"),
];

/// Quick settings with the first `count` tiles, hanging from the status bar:
/// two columns up to eight tiles, three up to twelve, and an odd last one as
/// wide as the panel.
fn quick_settings(t: &Theme, screen: Rect, side: Side, count: usize, waiting: Option<usize>) -> Page {
    let s = &t.sizes;
    let columns = if count > 8 { 3 } else { 2 };
    let mut tiles: Vec<Tile> = QUICK[..count].iter().map(|&(icon, label)| Tile::new(icon, label)).collect();
    let alone = count % columns == 1;
    if alone {
        let (icon, label) = QUICK[count - 1];
        tiles[count - 1] = Tile::wide(icon, label);
    }
    tiles[1].on = true;
    if let Some(i) = waiting {
        tiles[i].waiting = true;
    }
    let mut heights = vec![s.tile_h_quick; count.div_ceil(columns)];
    if alone {
        heights[count / columns] = s.nav_h;
    }
    heights.push(LevelColumn::height(t));
    // A gap of 1.3 mm between the rows.
    let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * t.mm(1.3);
    let page = screen.split_top(s.status_h).1;
    let panel = SidePanel::new(side, From::Top, SidePanel::width(columns as i32, t), h, page, t);
    let rows = panel.rows(&heights, t);
    place_rows(&mut tiles, columns, &rows, t);
    let levels = light_columns(rows[rows.len() - 1], 12, 4, !alone, t);
    Page { text: true, panel: Some(panel), tiles, columns: levels, ..Page::default() }
}

fn nav_bar(t: &Theme, screen: Rect, open: usize, strip: bool) -> BottomBar {
    let button = |icon, labels: &[&str]| NavButton::new(icon, labels.iter().map(|l| (*l).to_owned()).collect());
    let mut bar = BottomBar::new(
        [
            button(Icon::Home, &["Home"]),
            button(Icon::Library, &["Library"]),
            button(Icon::Search, &["Search"]),
            button(Icon::BarChart, &["24 of 30 min", "24m/30m", "80%"]),
        ],
        Some(open),
    );
    bar.place(screen, strip, t);
    bar
}

/// A library page: header, choices in a wider panel, and the taller bottom
/// bar with its strip.
fn library(t: &Theme, screen: Rect, side: Side) -> Page {
    let s = &t.sizes;
    let mut header = PageHeader::new("All books");
    (header.menu, header.note, header.pages) = (true, "16 books".into(), 2);
    header.place(screen, t);
    let page = between_bars(t, screen, s.reading_bar_h);
    let line = t.text.status.line;
    // Each group: its heading, then its choices two to a row.
    let groups: [(&'static str, &[&str]); 3] = [
        ("Browse by", &["All books", "Folders", "Authors", "Series", "Genres", "Status"]),
        ("Sort", &["Title", "Author", "Series", "Recently read", "Recently added"]),
        ("Show", &["Covers", "List"]),
    ];
    let heights: Vec<i32> =
        groups.iter().flat_map(|(_, c)| [line].into_iter().chain(vec![t.target; c.len().div_ceil(2)])).collect();
    let h = heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * t.mm(1.5) + 2 * s.pad_panel;
    let panel = SidePanel::new(side, From::Bottom, t.mm(42.3), h, page, t);
    let rows = panel.rows(&heights, t);
    let (mut headings, mut tiles, mut row) = (Vec::new(), Vec::new(), 0);
    for (heading, choices) in groups {
        headings.push((rows[row].inset_xy(t.mm(0.5), 0), heading));
        let used = choices.len().div_ceil(2);
        let mut group: Vec<Tile> = choices.iter().map(|c| Tile::choice(*c)).collect();
        group[0].on = true;
        place_rows(&mut group, 2, &rows[row + 1..=row + used], t);
        tiles.extend(group);
        row += used + 1;
    }
    Page {
        header: Some(header),
        bottom: Some(nav_bar(t, screen, 1, true)),
        panel: Some(panel),
        headings,
        tiles,
        ..Page::default()
    }
}

/// The states side by side: tiles, light columns and progress bars.
fn states(t: &Theme, screen: Rect) -> Page {
    let s = &t.sizes;
    let mut header = PageHeader::new("Parts");
    (header.page, header.pages) = (1, 3);
    header.place(screen, t);
    let mut p = Page { header: Some(header), bottom: Some(nav_bar(t, screen, 0, false)), ..Page::default() };
    let area = screen.inset_xy(s.margin_page, 0);
    let (heading_h, gap) = (t.text.status.line + t.mm(0.8), t.mm(2.6));

    // Progress on paper: plain, by chapter, short chapters joined, by part,
    // counted, right to left.
    let mut y = screen.y + s.content_y;
    let short = [50, 44, 2, 46, 39, 49, 1, 48, 43, 44, 48, 86];
    let mut parts = marks(&[30, 20, 18, 15, 22, 40], 1);
    parts.extend(marks(&[1; 300], 2));
    let paper = BarLook::default();
    let bars: [(&'static str, Vec<Mark>, BarLook); 6] = [
        ("Plain", Vec::new(), paper),
        ("By chapter", marks(&CHAPTERS, 1), paper),
        ("Two short chapters joined to a neighbour", marks(&short, 1), paper),
        ("300 chapters: by part", parts, paper),
        ("2,400 chapters without parts: plain", marks(&[1; 2400], 1), paper),
        ("Right to left", marks(&CHAPTERS, 1), BarLook { rtl: true, ..paper }),
    ];
    // Two columns of three.
    let columns = area.columns(2, gap);
    let step = heading_h + s.bar_line + gap;
    for (i, (heading, marks, look)) in bars.into_iter().enumerate() {
        let (column, y) = (columns[i / 3], y + (i as i32 % 3) * step);
        p.headings.push((Rect::new(column.x, y, column.w, t.text.status.line), heading));
        let rect = Rect::new(column.x, y + heading_h, column.w, s.bar_line);
        p.bars.push(SampleBar { rect, marks, at: AT, look });
    }
    y += 3 * step;

    // Every tile, then the columns, on a gray band down to the bottom bar.
    let bottom = p.bottom.as_ref().map_or(screen.bottom(), |b| b.rect().y);
    let band = Rect::new(screen.x, y, screen.w, bottom - y - gap);
    p.bands.push(band);
    let inner = band.inset_xy(s.margin_page, s.pad_panel);
    let state = |tile: Tile, i: usize| {
        let mut tile = tile.switched(i == 1);
        tile.waiting = i == 3;
        tile
    };
    let mut y = inner.y;
    let kinds: [(fn() -> Tile, i32); 3] = [
        (|| Tile::new(Icon::Wifi, "Wi-Fi"), s.tile_h),
        (|| Tile::wide(Icon::Library, "Library"), s.nav_h),
        (|| Tile::choice("Recently read"), t.target),
    ];
    for (i, rect) in inner.columns(4, s.gap).into_iter().enumerate() {
        let heading = ["Normal", "On", "Pressed", "Waiting"][i];
        p.headings.push((Rect::new(rect.x, y, rect.w, t.text.status.line), heading));
        let mut y = y + heading_h;
        for (tile, h) in kinds {
            let mut tile = state(tile(), i);
            tile.place(Rect::new(rect.x, y, rect.w, h));
            if i == 2 {
                tile.on_gesture(&Gesture::Down(tile.rect().center()));
            }
            y += h + s.gap;
            p.samples.push(tile);
        }
    }
    y += heading_h + s.tile_h + s.nav_h + t.target + 3 * s.gap;
    let row = Rect::new(inner.x, y, inner.w, LevelColumn::height(t).min(inner.bottom() - y));
    let [on, off] = [0, 1].map(|i| row.column(2, gap, i));
    p.columns = light_columns(on, 24, 0, true, t);
    p.columns.extend(light_columns(off, 18, 9, false, t));
    p
}
