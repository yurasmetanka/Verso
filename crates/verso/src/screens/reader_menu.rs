//! The Reader Menu: a side panel of tiles that grows out of the reading bar
//! at the bottom, with the status bar at the top. It opens on the side of the
//! hand; the page beside it stays as it is, and a tap there closes the menu.
//!
//! The panel is as wide as its columns and as high as its rows, in
//! millimetres: two columns upright, and more where the screen is too low for
//! that (`Grid::of`). `reading_bar` has the bar below it.
use crate::geom::Rect;
use crate::gfx::Icon;
#[cfg(test)]
use crate::gfx::TextRenderer;
use crate::i18n::L10n;
use crate::reader::bars::Lines;
use crate::screens::{LightStep, nav};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::{DrawCx, LightState, PressEvent};
use crate::ui::widgets::level_column::{LevelColumn, LevelEvent};
use crate::ui::widgets::progress::{Mark, Pieces};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::{StatusBar, Tile};
use reading_bar::{BarEvent, ReadingBar};
use std::time::{Duration, Instant};

mod reading_bar;

/// How long after a swipe opens the menu new touches on it don't count.
const SWIPE_SETTLE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEvent {
    /// Close the book and show the Library.
    Library,
    Close,
    Contents,
    Search,
    /// Toggle the bookmark on the page. The menu stays open.
    Bookmark,
    /// Highlights and bookmarks.
    Notes,
    /// The text sheet, or a PDF's Page view sheet.
    Text,
    /// Page layout: margins and reader bars.
    Layout,
    /// The battery: open the Top Drawer.
    QuickSettings,
    Page(usize),
    Chapter(isize),
    Light(LightStep),
    /// The word Auto: switch auto brightness.
    AutoBrightness(bool),
}
/// What the open book is, for the menu's controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookKind {
    /// EPUB and Markdown: the Text sheet.
    Text,
    /// The Page view sheet in place of Text.
    Pdf,
    /// As a PDF, without search and Contents: comics have no text or outline.
    Comic,
}

/// Book state `ReaderMenu::draw` shows for the knob's page.
pub struct MenuBook {
    pub lines: Lines,
    pub pages_ready: bool,
    /// Whether there's a chapter to go to before and after the page.
    pub ways: (bool, bool),
}

impl BookKind {
    /// The menu's tiles in order. The last stands alone.
    fn tiles(self) -> &'static [MenuEvent] {
        use MenuEvent::*;
        match self {
            BookKind::Text | BookKind::Pdf => &[Text, Layout, Contents, Notes, Search, Bookmark, Library],
            BookKind::Comic => &[Text, Layout, Notes, Bookmark, Library],
        }
    }
    /// A tile's icon and message, by the event it sends.
    fn tile(self, event: MenuEvent) -> (Icon, &'static str) {
        match event {
            MenuEvent::Text if self == BookKind::Text => (Icon::TextSize, "text-sheet-tab-text"),
            MenuEvent::Text => (Icon::Expand, "reader-menu-view"),
            MenuEvent::Layout => (Icon::Layout, "reader-menu-layout"),
            MenuEvent::Contents => (Icon::List, "reader-menu-contents"),
            MenuEvent::Notes => (Icon::Highlighter, "reader-menu-notes"),
            MenuEvent::Search => (Icon::Search, "lookup-bar-search"),
            MenuEvent::Bookmark => (Icon::Bookmark, "notes-bookmark-label"),
            _ => (Icon::Library, "library-title"),
        }
    }
}

/// How the panel's tiles share rows.
struct Grid {
    columns: usize,
    /// How many tiles each row has.
    rows: Vec<usize>,
    /// The light goes under the first row.
    light: bool,
}

impl Grid {
    /// The fewest columns whose rows fit `height`: from two, or from three on
    /// a wide screen where there are tiles for them. The most compact when
    /// none do; `SidePanel::rows` then shrinks the rows.
    fn of(tiles: usize, light: bool, wide: bool, height: i32, t: &Theme) -> Self {
        let first = if wide && tiles > 5 { 3 } else { 2 };
        let grids = (first..=4).map(|columns| {
            let mut rows: Vec<usize> = (0..tiles - 1).step_by(columns).map(|i| columns.min(tiles - 1 - i)).collect();
            match rows.last_mut() {
                // Four columns are for the lowest screens: no row to spare.
                Some(last) if columns == 4 && *last < columns => *last += 1,
                _ => rows.push(1),
            }
            Self { columns, rows, light }
        });
        let grids: Vec<Self> = grids.collect();
        let fits = grids.iter().position(|g| g.height(t) <= height);
        let least = (0..grids.len()).min_by_key(|&i| grids[i].height(t));
        let chosen = fits.or(least).unwrap_or(0);
        grids.into_iter().nth(chosen).expect("at least one grid")
    }

    /// The rows' heights from the top, the light's among them.
    fn heights(&self, t: &Theme) -> Vec<i32> {
        let tiles = |&n: &usize| if n == 1 { t.sizes.nav_h } else { t.sizes.tile_h };
        let mut heights: Vec<i32> = self.rows.iter().map(tiles).collect();
        if self.light {
            heights.insert(1, LevelColumn::height(t));
        }
        heights
    }

    /// The panel's height around them.
    fn height(&self, t: &Theme) -> i32 {
        let heights = self.heights(t);
        let gaps = heights.len() as i32 - 1;
        t.sizes.pad_panel + heights.iter().sum::<i32>() + gaps * t.mm(1.3) + t.mm(1.85)
    }
}

pub struct ReaderMenu {
    screen: Rect,
    side: Side,
    kind: BookKind,
    l10n: L10n,
    status: StatusBar,
    /// The status bar's time is in 12 hours (`nav::twelve_hours`).
    twelve_hours: bool,
    /// The next minute, for the clock.
    clock_due: Instant,
    panel: SidePanel,
    tiles: Vec<(MenuEvent, Tile)>,
    bookmark: Bookmark,
    /// None until the first draw says there's a light, and without one.
    light: Option<LevelColumn>,
    warmth: Option<LevelColumn>,
    pub bar: ReadingBar,
    outside: bool,
    /// Touches that start before this are ignored (see `opened_by_swipe`).
    settled_at: Option<Instant>,
    ignoring: bool,
}

/// The Bookmark tile's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bookmark {
    on: bool,
    ready: bool,
}

impl ReaderMenu {
    /// The menu on `side` of `screen`, its knob at main page `page` of
    /// `pages`.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        t: &Theme,
        screen: Rect,
        side: Side,
        page: usize,
        pages: usize,
        kind: BookKind,
        rtl: bool,
        twelve_hours: bool,
        l10n: L10n,
        now: Instant,
    ) -> Self {
        let mut status = StatusBar::default();
        status.place(screen, t);
        let mut menu = Self {
            screen,
            side,
            kind,
            l10n,
            status,
            twelve_hours,
            clock_due: now,
            panel: SidePanel::new(side, From::Bottom, 0, 0, screen, t),
            tiles: Vec::new(),
            bookmark: Bookmark { on: false, ready: true },
            light: None,
            warmth: None,
            bar: ReadingBar::new(t, screen, side, page, pages, rtl),
            outside: false,
            settled_at: None,
            ignoring: false,
        };
        menu.read_clock(now);
        menu.place(t);
        menu
    }

    /// Lays the panel out for the light it has.
    fn place(&mut self, t: &Theme) {
        let s = &t.sizes;
        let page = self.screen.split_top(s.status_h).1.split_bottom(s.reading_bar_h).1;
        let events = self.kind.tiles();
        let wide = self.screen.w > self.screen.h;
        let grid = Grid::of(events.len(), self.light.is_some(), wide, page.h, t);
        let width = SidePanel::width(grid.columns as i32, t);
        self.panel = SidePanel::new(self.side, From::Bottom, width, grid.height(t), page, t);
        let mut rows = self.panel.rows(&grid.heights(t), t);
        if let Some(light) = &mut self.light {
            let row = rows.remove(1);
            match &mut self.warmth {
                Some(warmth) => {
                    let columns = row.columns(2, s.gap);
                    light.place(columns[0]);
                    warmth.place(columns[1]);
                }
                None => light.place(row),
            }
        }
        let mut events = events.iter();
        self.tiles.clear();
        for (row, &count) in rows.into_iter().zip(&grid.rows) {
            for (cell, &event) in row.columns(count, s.gap).into_iter().zip(events.by_ref().take(count)) {
                let (icon, label) = self.kind.tile(event);
                let label = self.l10n.t(label);
                let mut tile = if count == 1 { Tile::wide(icon, label) } else { Tile::new(icon, label) };
                tile.place(cell);
                self.tiles.push((event, tile));
            }
        }
        self.mark_bookmark();
    }

    #[cfg(test)]
    pub fn side(&self) -> Side {
        self.side
    }
    pub fn set_rtl(&mut self, rtl: bool) {
        self.bar.progress.rtl = rtl;
    }
    /// The contents along the reading bar.
    pub fn set_marks(&mut self, marks: Vec<Mark>, t: &Theme) {
        self.bar.set_marks(marks, t);
    }
    /// What the reading bar's pieces stand for (`BarData::lines`).
    pub fn pieces(&self) -> Pieces {
        self.bar.pieces()
    }

    /// The touch panel can lose a finger in the middle of the swipe, and a
    /// second swipe can land before the menu shows. Either would reach the
    /// controls under it, so touches count only after a moment.
    pub fn opened_by_swipe(&mut self, now: Instant) {
        self.settled_at = Some(now + SWIPE_SETTLE);
    }
    /// True while `g` belongs to a touch that started too soon after the
    /// opening swipe. Ask for every gesture, before `on_gesture`.
    pub fn ignores(&mut self, g: &Gesture, now: Instant) -> bool {
        if matches!(g, Gesture::Down(_)) {
            self.ignoring = self.settled_at.is_some_and(|t| now < t);
        }
        self.ignoring
    }

    /// The Bookmark tile: black when the page has a bookmark, gray (but still
    /// tappable, to say why) while the book checks its annotations.
    pub fn set_bookmark(&mut self, on: bool, ready: bool) {
        self.bookmark = Bookmark { on, ready };
        self.mark_bookmark();
    }
    fn mark_bookmark(&mut self) {
        if let Some((_, tile)) = self.tiles.iter_mut().find(|(event, _)| *event == MenuEvent::Bookmark) {
            tile.on = self.bookmark.on;
            tile.dimmed = !self.bookmark.ready;
        }
    }

    /// Takes in the light as the app has it now. The first reading, or one
    /// that shows a device has no warmth, moves the tiles.
    fn set_light(&mut self, state: Option<LightState>, t: &Theme) {
        let before = (self.light.is_some(), self.warmth.is_some());
        let sync = |column: &mut Option<LevelColumn>, icon, level: Option<u8>, max: u8| match level {
            None => *column = None,
            Some(level) => {
                let column = column.get_or_insert_with(|| LevelColumn::new(icon, 0, 1));
                (column.value, column.max) = (level.into(), i32::from(max).max(1));
            }
        };
        let range = state.map(|s| s.range).unwrap_or_default();
        sync(&mut self.light, Icon::Sun, state.map(|s| s.light.brightness), range.brightness);
        sync(&mut self.warmth, Icon::Flame, state.and_then(|s| s.light.warmth), range.warmth);
        if let Some(light) = &mut self.light {
            light.auto = state.and_then(|s| s.auto);
            if light.auto.is_some() && light.auto_label.is_empty() {
                light.auto_label = self.l10n.t("drawer-auto-brightness").into_owned();
            }
        }
        if (self.light.is_some(), self.warmth.is_some()) != before {
            self.place(t);
        }
    }

    fn read_clock(&mut self, now: Instant) {
        self.status.time = nav::clock_in(self.twelve_hours, self.l10n);
        self.clock_due = nav::next_minute(now);
    }

    /// The next minute, or the next step of a held `+` or `−`.
    pub fn deadline(&self) -> Instant {
        let held = [&self.light, &self.warmth].into_iter().flatten().filter_map(LevelColumn::deadline);
        held.min().map_or(self.clock_due, |at| at.min(self.clock_due))
    }
    /// True when the clock moved on; the event is a held button's.
    pub fn on_tick(&mut self, now: Instant) -> (bool, Option<MenuEvent>) {
        let ticked = now >= self.clock_due;
        if ticked {
            self.read_clock(now);
        }
        let light = self.light.as_mut().and_then(|c| c.on_tick(now)).and_then(|e| self.light_event(e));
        let warmth = || self.warmth.as_mut().and_then(|c| c.on_tick(now)).and_then(warmth_event);
        (ticked, light.or_else(warmth))
    }
    fn light_event(&self, event: LevelEvent) -> Option<MenuEvent> {
        match event {
            LevelEvent::Step(step) => Some(MenuEvent::Light(LightStep::Brightness(step))),
            LevelEvent::Auto => Some(MenuEvent::AutoBrightness(!self.light.as_ref()?.auto?)),
        }
    }

    pub fn draw(&mut self, cx: &mut DrawCx, book: &MenuBook) {
        let t = cx.theme;
        self.set_light(cx.light, t);
        self.bar.set_ways(book.ways.0, book.ways.1);
        self.status.draw(cx);
        let waiting = (!book.pages_ready).then(|| cx.l10n.t("reader-laying-out"));
        self.bar.draw(cx, &book.lines, waiting.as_deref());
        self.panel.draw(cx);
        self.tiles.iter().for_each(|(_, tile)| tile.draw(cx));
        [&self.light, &self.warmth].into_iter().flatten().for_each(|column| column.draw(cx));
    }

    /// Snapshot of visible control state that `on_gesture` can change without
    /// returning an event: what is pressed, and where the knob is.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(&self) -> (Option<usize>, [Option<LevelEvent>; 2], ([bool; 2], (u32, bool))) {
        let held = |column: &Option<LevelColumn>| column.as_ref().and_then(LevelColumn::pressed);
        let tile = self.tiles.iter().position(|(_, tile)| tile.is_pressed());
        (tile, [held(&self.light), held(&self.warmth)], self.bar.visual_state())
    }

    pub fn on_gesture(&mut self, g: &Gesture, pages_ready: bool) -> Option<MenuEvent> {
        if let Gesture::Down(p) = g {
            self.outside = ![self.panel.rect(), self.bar.rect(), self.status.rect()].iter().any(|r| r.contains(*p));
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(MenuEvent::Close);
        }
        if self.status.on_gesture(g) {
            return Some(MenuEvent::QuickSettings);
        }
        for (event, tile) in &mut self.tiles {
            if matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                return Some(*event);
            }
        }
        if let Some(event) = self.light.as_mut().and_then(|c| c.on_gesture(g)) {
            return self.light_event(event);
        }
        if let Some(event) = self.warmth.as_mut().and_then(|c| c.on_gesture(g)) {
            return warmth_event(event);
        }
        self.bar.on_gesture(g, pages_ready).map(|event| match event {
            BarEvent::Page(page) => MenuEvent::Page(page),
            BarEvent::Chapter(way) => MenuEvent::Chapter(way),
        })
    }

    #[cfg(test)]
    pub fn panel(&self) -> Rect {
        self.panel.rect()
    }
    #[cfg(test)]
    pub fn status_rect(&self) -> Rect {
        self.status.rect()
    }
    /// The tile that sends `event`.
    #[cfg(test)]
    pub fn tile(&self, event: MenuEvent) -> Option<&Tile> {
        self.tiles.iter().find(|(e, _)| *e == event).map(|(_, tile)| tile)
    }
    /// The light's and the warmth's column.
    #[cfg(test)]
    pub fn columns(&self) -> [Option<&LevelColumn>; 2] {
        [self.light.as_ref(), self.warmth.as_ref()]
    }
}

fn warmth_event(event: LevelEvent) -> Option<MenuEvent> {
    match event {
        LevelEvent::Step(step) => Some(MenuEvent::Light(LightStep::Warmth(step))),
        LevelEvent::Auto => None,
    }
}

/// While the slider is dragged off the shown page, its label's offset is an
/// estimate: linear by screen page between the nearest known points
/// (chapter starts from the text map at their Contents pages, the shown
/// page, page 0 at offset 0 and the last page at the book's length). On a
/// known point, and on the shown page, it is exact.
pub(super) fn slider_offset(
    toc: &[crate::document::TocEntry],
    text: Option<&crate::reader::TextMap>,
    shown_page: Option<usize>,
    shown_offset: Option<u64>,
    page: usize,
    pages: usize,
) -> Option<u64> {
    if let Some(off) = shown_offset.filter(|_| shown_page == Some(page)) {
        return Some(off);
    }
    let text = text?;
    if text.length == 0 || page >= pages {
        return None;
    }
    if page == 0 {
        return Some(0);
    }
    if page == pages - 1 {
        return Some(text.length);
    }
    // Keep just the nearest points. Page boundaries and the actual reading
    // position take precedence over chapters starting on the same page.
    let mut before = (0, 0);
    let mut after = (pages - 1, text.length);
    if let (Some(p), Some(off)) = (shown_page, shown_offset) {
        if p > 0 && p < page {
            before = (p, off);
        } else if p > page && p < after.0 {
            after = (p, off);
        }
    }
    for e in toc {
        if e.page <= before.0 || e.page >= after.0 {
            continue;
        }
        let Some(&off) = text.starts.get(&e.position.0) else { continue };
        match e.page.cmp(&page) {
            std::cmp::Ordering::Less => before = (e.page, off),
            std::cmp::Ordering::Greater => after = (e.page, off),
            std::cmp::Ordering::Equal => return Some(off),
        }
    }
    // Weight both endpoints so out-of-order text offsets cannot underflow.
    let weighted = u128::from(before.1) * (after.0 - page) as u128 + u128::from(after.1) * (page - before.0) as u128;
    Some((weighted / (after.0 - before.0) as u128) as u64)
}

/// The menu's labels and lines in this language, for `screens/fit_tests.rs`.
/// Where the tiles and arrows go is in `tests`.
#[cfg(test)]
pub(super) fn fit_samples(t: &Theme, screen: Rect, text: &mut TextRenderer, l10n: L10n) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    use crate::ui::widgets::tile::stacked_style;
    let mut samples = Vec::new();
    for kind in [BookKind::Text, BookKind::Pdf] {
        let menu = ReaderMenu::new(t, screen, Side::Right, 10, 100, kind, false, false, l10n, Instant::now());
        for (event, tile) in &menu.tiles {
            let label = l10n.t(kind.tile(*event).1);
            let style = match event {
                MenuEvent::Library => t.text.tile_wide.style,
                _ => stacked_style(text, &label, t.text.tile_label.style, tile.rect().w, t.sizes.gap),
            };
            let needed = text.width(&label, style).ceil() as i32;
            samples.push(Parts::new("ReaderMenu tile", menu.panel(), []).title(tile.rect(), needed));
        }
    }
    samples.push(reading_bar::fit_sample(t, screen, text, l10n));
    samples
}

#[cfg(test)]
mod tests;
