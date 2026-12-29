//! The Reader Menu: a side panel of tiles that grows out of the reading bar
//! at the bottom, with the status bar at the top. It opens on the side of the
//! hand; the page beside it stays as it is, and a tap there closes the menu.
//!
//! The panel is as wide as its columns and as high as its rows, in
//! millimetres: two columns upright, and three on a wide screen where there are
//! tiles for them. `book_bars` has the bars above and below it, which stay
//! around the Text and View panels that open in its place.
use crate::geom::Rect;
use crate::gfx::Icon;
#[cfg(test)]
use crate::gfx::TextRenderer;
use crate::i18n::L10n;
use crate::reader::bars::Lines;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::Tile;
use crate::ui::widgets::side_panel::{From, Settle, Side, SidePanel};
pub use book_bars::{BarSetup, BookBars};
use std::time::Instant;

mod book_bars;
mod reading_bar;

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
    /// The Text panel, or a PDF's View.
    Text,
    /// Page layout: margins and reader bars.
    Layout,
    /// The battery: open the Top Drawer.
    QuickSettings,
    Page(usize),
    Chapter(isize),
}
/// What the open book is, for the menu's controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BookKind {
    /// EPUB and Markdown: the Text panel.
    Text,
    /// View in place of Text.
    Pdf,
    /// As a PDF, without search and Contents: comics have no text or outline.
    Comic,
}

/// Book state the reading bar shows for the knob's page.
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

/// How many of `tiles` each row of `columns` has. The last tile has its own.
fn rows_of(columns: usize, tiles: usize) -> Vec<usize> {
    let shared = tiles - 1;
    (0..shared).step_by(columns).map(|i| columns.min(shared - i)).chain([1]).collect()
}

pub struct ReaderMenu {
    screen: Rect,
    side: Side,
    kind: BookKind,
    l10n: L10n,
    pub bars: BookBars,
    panel: SidePanel,
    tiles: Vec<(MenuEvent, Tile)>,
    bookmark: Bookmark,
    outside: bool,
    settle: Settle,
}

/// The Bookmark tile's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bookmark {
    on: bool,
    ready: bool,
}

impl ReaderMenu {
    /// The menu on `side` of `screen`.
    pub fn new(t: &Theme, screen: Rect, side: Side, setup: BarSetup, kind: BookKind, l10n: L10n, now: Instant) -> Self {
        let mut menu = Self {
            screen,
            side,
            kind,
            l10n,
            bars: BookBars::new(t, screen, side, setup, l10n, now),
            panel: SidePanel::new(side, From::Bottom, 0, 0, screen, t),
            tiles: Vec::new(),
            bookmark: Bookmark { on: false, ready: true },
            outside: false,
            settle: Settle::default(),
        };
        menu.place(t);
        menu
    }

    fn place(&mut self, t: &Theme) {
        let s = &t.sizes;
        let page = self.bars.page(t);
        let events = self.kind.tiles();
        let wide = self.screen.w > self.screen.h;
        let columns = if wide && events.len() > 5 { 3 } else { 2 };
        let counts = rows_of(columns, events.len());
        let heights: Vec<i32> = counts.iter().map(|&n| if n == 1 { s.nav_h } else { s.tile_h }).collect();
        let gaps = (heights.len() as i32 - 1) * t.mm(1.3);
        let height = s.pad_panel + heights.iter().sum::<i32>() + gaps + t.mm(1.85);
        let width = SidePanel::width_of_tiles(wide, columns as i32, t);
        self.panel = SidePanel::new(self.side, From::Bottom, width, height, page, t);
        let rows = self.panel.rows(&heights, t);
        let mut events = events.iter();
        self.tiles.clear();
        for (row, count) in rows.into_iter().zip(counts) {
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
    /// The swipe that opened it was at `now`: touches count a moment later.
    pub fn opened_by_swipe(&mut self, now: Instant) {
        self.settle = Settle::from(now);
    }
    /// Whether `g` is of a touch too soon after that (`Settle::ignores`).
    pub fn ignores(&mut self, g: &Gesture, now: Instant) -> bool {
        self.settle.ignores(g, now)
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
            (tile.dimmed, tile.says_why) = (!self.bookmark.ready, true);
        }
    }

    /// The next minute, for the clock.
    pub fn deadline(&self) -> Instant {
        self.bars.deadline()
    }
    /// True when the clock moved on.
    pub fn on_tick(&mut self, now: Instant) -> bool {
        self.bars.on_tick(now)
    }

    pub fn draw(&mut self, cx: &mut DrawCx, book: &MenuBook) {
        self.bars.draw(cx, book);
        self.panel.draw(cx);
        self.tiles.iter().for_each(|(_, tile)| tile.draw(cx));
    }

    /// Snapshot of visible control state that `on_gesture` can change without
    /// returning an event: what is pressed, and where the knob is.
    #[allow(clippy::type_complexity)]
    pub fn visual_state(&self) -> (Option<usize>, ([bool; 2], (u32, bool))) {
        let tile = self.tiles.iter().position(|(_, tile)| tile.is_pressed());
        (tile, self.bars.bar.visual_state())
    }

    pub fn on_gesture(&mut self, g: &Gesture, pages_ready: bool) -> Option<MenuEvent> {
        if let Gesture::Down(p) = g {
            self.outside = !self.panel.contains(*p) && !self.bars.contains(*p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(MenuEvent::Close);
        }
        for (event, tile) in &mut self.tiles {
            if matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                return Some(*event);
            }
        }
        self.bars.on_gesture(g, pages_ready)
    }

    #[cfg(test)]
    pub fn panel(&self) -> Rect {
        self.panel.rect()
    }
    /// The tile that sends `event`.
    #[cfg(test)]
    pub fn tile(&self, event: MenuEvent) -> Option<&Tile> {
        self.tiles.iter().find(|(e, _)| *e == event).map(|(_, tile)| tile)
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
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let mut samples = Vec::new();
    for kind in [BookKind::Text, BookKind::Pdf] {
        let menu = ReaderMenu::new(t, screen, side, BarSetup::sample(), kind, l10n, Instant::now());
        for (_, tile) in &menu.tiles {
            let (needed, _) = tile.label_fit(t, text);
            samples.push(Parts::new("ReaderMenu tile", menu.panel(), []).title(tile.rect(), needed));
        }
    }
    samples.push(reading_bar::fit_sample(t, screen, text, l10n));
    samples
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::wide_fills;
