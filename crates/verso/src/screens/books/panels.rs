//! The two side panels of Library: `BrowsePanel` (what to show, in what
//! order and how, new folders, rescan; in Search only the order and where to
//! look) and `HeldPanel`, a held book's, folder's or group's actions, which
//! Home and Search open too, Search also for an earlier search.
//!
//! Both only lay out tiles and say which was tapped; `actions`, `browse` and
//! `search_page` decide what they hold and what a tap does. A tap outside
//! closes a panel and does nothing else.
use super::home::draw_lines;
use super::*;
use crate::store::TapZones;
use crate::ui::theme::{INK_SOFT, PAPER};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The browse panel's width with two columns of tiles.
const BROWSE_W_MM: f32 = 42.3;
/// Between the browse panel's lines, and under its last one.
const BROWSE_GAP_MM: f32 = 1.54;
const BROWSE_BELOW_MM: f32 = 1.02;
/// Under the last tile of a panel with one column.
const COLUMN_BELOW_MM: f32 = 1.85;
/// A heading is set in from the tiles' edge, a held book's title too.
const TEXT_INSET_MM: f32 = 0.5;
/// Between the held panel's title and its rows of tiles.
const HELD_GAP_MM: f32 = 1.2;
/// Between a held cover and the outside of its ring.
const RING_MM: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BrowseChoice {
    By(Browse),
    Sort(Sort),
    View(LibraryView),
    NewFolder,
    Rescan,
    Catalogs,
    /// Search where Search was opened, or everywhere.
    Here,
    AllBooks,
}

/// What a panel does with a touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PanelEvent<T> {
    Close,
    Chosen(T),
}

/// A heading and the tiles under it.
pub(super) struct Section {
    pub heading: String,
    pub tiles: Vec<(BrowseChoice, Tile)>,
}

pub(super) struct BrowsePanel {
    pub side: Side,
    panel: SidePanel,
    headings: Vec<(String, Rect)>,
    tiles: Vec<(BrowseChoice, Tile)>,
    /// The touch started outside.
    outside: bool,
}

impl BrowsePanel {
    /// `page` is the screen between its bars.
    pub(super) fn new(side: Side, page: Rect, sections: Vec<Section>, t: &Theme) -> Self {
        Self::with_columns(2, side, page, sections, t)
    }

    /// Search's: one column of wide tiles where the page is high enough.
    pub(super) fn column(side: Side, page: Rect, sections: Vec<Section>, t: &Theme) -> Self {
        Self::with_columns(1, side, page, sections, t)
    }

    fn with_columns(least: usize, side: Side, page: Rect, sections: Vec<Section>, t: &Theme) -> Self {
        let s = &t.sizes;
        let heading_h = t.text.status.line;
        let (gap, below) =
            if least == 1 { (s.gap, t.mm(COLUMN_BELOW_MM)) } else { (t.mm(BROWSE_GAP_MM), t.mm(BROWSE_BELOW_MM)) };
        // How high tiles can be in `columns` columns, and the whole panel then.
        let fit = |columns: usize| {
            let rows: usize = sections.iter().map(|sec| sec.tiles.len().div_ceil(columns)).sum();
            let (rows, headings) = (rows.max(1) as i32, sections.len() as i32);
            let gaps = rows + headings - 1;
            let fixed = s.pad_panel + below + headings * heading_h;
            let tile_h = ((page.h - fixed - gaps * s.gap) / rows).clamp(1, t.target);
            (tile_h, fixed + rows * tile_h + gaps * gap)
        };
        // One more column where the tiles would be much too low: landscape.
        let columns = (least..3).find(|&columns| fit(columns).0 * 100 >= t.target * 85).unwrap_or(3);
        let (tile_h, h) = fit(columns);
        let two = t.mm(BROWSE_W_MM);
        let tile_w = (two - 2 * s.pad_panel - s.gap) / 2;
        let w = match columns {
            1 => SidePanel::width(2, t),
            _ => two + (columns as i32 - 2) * (tile_w + s.gap),
        };
        let panel = SidePanel::new(side, From::Bottom, w, h, page, t).with_pad_below(below);

        let mut heights = Vec::new();
        for section in &sections {
            heights.push(heading_h);
            heights.extend(std::iter::repeat_n(tile_h, section.tiles.len().div_ceil(columns)));
        }
        let mut rows = panel.rows(&heights, t).into_iter();
        let (mut headings, mut tiles) = (Vec::new(), Vec::new());
        for section in sections {
            headings.push((section.heading, rows.next().unwrap_or_default().inset_xy(t.mm(TEXT_INSET_MM), 0)));
            let mut left = section.tiles.into_iter().peekable();
            while left.peek().is_some() {
                let row = rows.next().unwrap_or_default();
                let line: Vec<_> = left.by_ref().take(columns).collect();
                let places = row.columns(line.len(), s.gap);
                tiles.extend(line.into_iter().zip(places).map(|((choice, mut tile), place)| {
                    tile.place(place);
                    (choice, tile)
                }));
            }
        }
        Self { side, panel, headings, tiles, outside: false }
    }

    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.tiles.iter().position(|(_, tile)| tile.is_pressed())
    }

    pub(super) fn tile(&self, choice: BrowseChoice) -> Option<&Tile> {
        self.tiles.iter().find(|(c, _)| *c == choice).map(|(_, tile)| tile)
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent<BrowseChoice>> {
        if tapped_outside(&mut self.outside, &self.panel, g)? {
            return Some(PanelEvent::Close);
        }
        let tiles = self.tiles.iter_mut().map(|(choice, tile)| (*choice, tile));
        tapped(tiles, g).map(PanelEvent::Chosen)
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        for (heading, rect) in &self.headings {
            cx.label(heading, cx.theme.text.status, INK_SOFT, *rect, HAlign::Left);
        }
        self.tiles.iter().for_each(|(_, tile)| tile.draw(cx));
    }
}

/// One of a held item's actions, before it has a place.
pub(super) struct HeldTile {
    pub icon: Icon,
    pub label: String,
    /// It is so already: a tap undoes it.
    pub on: bool,
    /// Not for this item.
    pub off: bool,
}

pub(super) struct HeldPanel {
    panel: SidePanel,
    title: String,
    title_rect: Rect,
    pub tiles: Vec<Tile>,
    /// Around the held cover, behind the panel.
    ring: Option<Rect>,
    outside: bool,
}

impl HeldPanel {
    /// How high the panel is without its tiles, how many rows of them it has,
    /// and the height of one that isn't cut.
    fn heights(tiles: usize, columns: usize, t: &Theme) -> (i32, i32, i32) {
        // Two lines of title: the most a panel shows, and every panel has.
        let title_h = 2 * t.text.strip_title.line;
        let rows = tiles.div_ceil(columns) as i32;
        (2 * t.sizes.pad_panel + title_h + rows * t.mm(HELD_GAP_MM), rows, t.sizes.tile_h)
    }
    /// `cover` is the held item's on the page, and `page` the screen between
    /// its bars. In one column the tiles are wide, as a last one alone in its
    /// row is in two.
    pub(super) fn new(
        side: Side,
        page: Rect,
        title: String,
        tiles: Vec<HeldTile>,
        columns: usize,
        cover: Option<Rect>,
        t: &Theme,
    ) -> Self {
        let s = &t.sizes;
        let gap = t.mm(HELD_GAP_MM);
        let title_h = 2 * t.text.strip_title.line;
        let (fixed, rows, tile_h) = Self::heights(tiles.len(), columns, t);
        let tile_h = ((page.h - fixed) / rows.max(1)).clamp(1, tile_h);
        let panel = SidePanel::new(side, From::Edge, SidePanel::width(2, t), fixed + rows * tile_h, page, t);
        let content = panel.content();
        let count = tiles.len();
        let tiles = tiles.into_iter().enumerate().map(|(i, tile)| {
            let y = content.y + title_h + gap + (i / columns) as i32 * (tile_h + gap);
            let row = Rect { y, h: tile_h, ..content };
            let alone = columns == 1 || i + 1 == count && i % 2 == 0;
            let (mut placed, place) = if alone {
                (Tile::wide(tile.icon, tile.label), row)
            } else {
                (Tile::new(tile.icon, tile.label), row.column(2, s.gap, i % 2))
            };
            (placed.on, placed.dimmed) = (tile.on, tile.off);
            placed.place(place);
            placed
        });
        Self {
            title,
            title_rect: Rect { h: title_h, ..content }.inset_xy(t.mm(TEXT_INSET_MM), 0),
            tiles: tiles.collect(),
            ring: cover.map(|c| c.inset(-t.mm(RING_MM))),
            panel,
            outside: false,
        }
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.tiles.iter().position(Tile::is_pressed)
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent<usize>> {
        if tapped_outside(&mut self.outside, &self.panel, g)? {
            return Some(PanelEvent::Close);
        }
        tapped(self.tiles.iter_mut().enumerate(), g).map(PanelEvent::Chosen)
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        if let Some(ring) = self.ring {
            cx.canvas.stroke_rounded_rect(ring, 0.0, cx.theme.sizes.ring as f32, INK);
        }
        self.panel.draw(cx);
        // One line of title sits in the middle of the room for two.
        let style = cx.theme.text.strip_title;
        let one_line = cx.text.line_starts(&self.title, style.style, self.title_rect.w).len() < 2;
        let room = self.title_rect.inset_xy(0, if one_line { style.line / 2 } else { 0 });
        draw_lines(cx, &self.title, style, INK, room);
        self.tiles.iter().for_each(|tile| tile.draw(cx));
    }
}

/// Every label of both panels in its tile, for `ui::fit`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::screens::format::{browse_label, sort_label};
    use crate::ui::fit::Parts;
    use crate::ui::widgets::tile::stacked_style;
    let s = &t.sizes;
    let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
    let label = |key: &str| l10n.t(key).into_owned();
    let names = [
        Browse::ALL.map(|b| browse_label(b, l10n).into_owned()).to_vec(),
        Sort::ALL.map(|s| sort_label(s, l10n).into_owned()).to_vec(),
        ["library-view-covers", "library-view-list"].map(label).to_vec(),
        ["library-new-folder-title", "library-rescan", "settings-page-catalogs"].map(label).to_vec(),
    ];
    // Which choice a tile makes doesn't change its place.
    let tile = |name: &String| (BrowseChoice::Rescan, Tile::choice(name.clone()));
    let section = |names: &Vec<String>| Section { heading: String::new(), tiles: names.iter().map(tile).collect() };
    let browse = BrowsePanel::new(Side::Right, page, names.iter().map(section).collect(), t);
    let held_names = [
        "library-action-details",
        "library-action-synopsis",
        "book-status-finished",
        "library-gave-up",
        "library-pin",
        "library-action-select",
        "library-action-move",
        "library-action-delete",
        "library-search-title",
        "library-new-folder-title",
        "library-rename",
        "library-off-home",
    ]
    .map(label);
    let tiles = held_names.iter().map(|name| super::actions::held(Icon::Check, name)).collect();
    let held = HeldPanel::new(Side::Right, page, String::new(), tiles, 2, None, t);
    let mut samples = Vec::new();
    let mut add = |what, panel: Rect, tile: &Tile, name: &str, style: crate::gfx::TextStyle| {
        let style = stacked_style(text, name, style, tile.rect().w, s.gap);
        samples.push(Parts::new(what, panel, []).title(tile.rect(), text.width(name, style).ceil() as i32));
    };
    for ((_, tile), name) in browse.tiles.iter().zip(names.iter().flatten()) {
        add("BrowsePanel tile", browse.rect(), tile, name, t.text.option.style);
    }
    for (tile, name) in held.tiles.iter().zip(&held_names) {
        add("HeldPanel tile", held.panel.rect(), tile, name, t.text.tile_label.style);
    }
    samples
}

/// Follows a touch outside `panel`: true when it ends as a tap there, None
/// while it goes on or ends as anything else. False for a touch inside.
fn tapped_outside(outside: &mut bool, panel: &SidePanel, g: &Gesture) -> Option<bool> {
    if let Gesture::Down(p) = g {
        *outside = !panel.contains(*p);
    }
    if *outside {
        return matches!(g, Gesture::Tap(_)).then_some(true);
    }
    Some(false)
}

/// The tile tapped. One that is off takes no touch.
fn tapped<'a, T>(tiles: impl Iterator<Item = (T, &'a mut Tile)>, g: &Gesture) -> Option<T> {
    let mut chosen = None;
    for (what, tile) in tiles.filter(|(_, tile)| !tile.dimmed) {
        if matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
            chosen = Some(what);
        }
    }
    chosen
}

impl Books {
    /// The side of the hand holding the device, as the book menu has it.
    pub(super) fn hand(&self) -> Side {
        if self.store.settings().tap_zones == TapZones::Mirrored { Side::Left } else { Side::Right }
    }
    /// Where a swipe from `from` opens the browse panel: the hand's side, or
    /// the other one from its outer third.
    pub(super) fn swipe_side(&self, from: Point) -> Side {
        let third = self.screen.w / 3;
        match self.hand() {
            Side::Left if from.x >= self.screen.right() - third => Side::Right,
            Side::Right if from.x < self.screen.x + third => Side::Left,
            hand => hand,
        }
    }
    /// The screen between its bars, where panels open.
    pub(super) fn page_area(&self) -> Rect {
        let top = self.status.rect().bottom();
        let bottom = match &self.search {
            Some(search) if search.typing() => search.keyboard.rect().y,
            _ => self.nav.rect().y,
        };
        Rect { y: top, h: bottom - top, ..self.screen }
    }
    pub(super) fn open_browse_panel(&mut self, side: Side, t: &Theme) {
        if self.search.is_some() {
            self.open_search_panel(side, t);
            return;
        }
        let choice = |choice: BrowseChoice, label: String, on: bool| (choice, Tile::choice(label).switched(on));
        let l10n = self.l10n;
        let text = |key: &str| l10n.t(key).into_owned();
        let mut sections = Vec::new();
        // What is being moved goes into a folder: no other view until then.
        if !self.carrying() {
            let tiles = Browse::ALL.map(|b| {
                let label = crate::screens::format::browse_label(b, l10n).into_owned();
                choice(BrowseChoice::By(b), label, b == self.navigation.browse)
            });
            sections.push(Section { heading: text("library-browse-by"), tiles: tiles.into() });
        }
        // A series has its own order.
        let ordered = self.in_series();
        let tiles = Sort::ALL.map(|s| {
            let label = crate::screens::format::sort_label(s, l10n).into_owned();
            let (choice, mut tile) = choice(BrowseChoice::Sort(s), label, s == self.sort && !ordered);
            tile.dimmed = ordered;
            (choice, tile)
        });
        sections.push(Section { heading: text("library-browse-sort"), tiles: tiles.into() });
        let tiles = LibraryView::ALL.map(|v| {
            let key = match v {
                LibraryView::Tiles => "library-view-covers",
                LibraryView::List => "library-view-list",
            };
            choice(BrowseChoice::View(v), text(key), v == self.view)
        });
        sections.push(Section { heading: text("library-browse-show"), tiles: tiles.into() });
        let (new_folder, mut tile) = choice(BrowseChoice::NewFolder, text("library-new-folder-title"), false);
        tile.dimmed = self.new_folder_parent().is_none();
        let mut tiles = vec![(new_folder, tile)];
        if !self.carrying() {
            tiles.push(choice(BrowseChoice::Rescan, text("library-rescan"), false));
            if self.has_catalogs {
                tiles.push(choice(BrowseChoice::Catalogs, text("settings-page-catalogs"), false));
            }
        }
        sections.push(Section { heading: text("library-browse-files"), tiles });
        self.overlay = Some(Overlay::Browse(BrowsePanel::new(side, self.page_area(), sections, t)));
        self.grid.on_gesture(&Gesture::Cancel(Point::default()));
    }
    /// Opens the panel of a held book, folder, group or earlier search.
    pub(super) fn open_held(
        &mut self,
        target: MenuTarget,
        title: String,
        tiles: Vec<HeldTile>,
        anchor: Point,
        t: &Theme,
    ) {
        let columns = if matches!(target, MenuTarget::Search(_)) { 1 } else { 2 };
        // In landscape there can be too little room above the keyboard.
        let (fixed, rows, tile_h) = HeldPanel::heights(tiles.len(), columns, t);
        if self.typing() && fixed + rows * tile_h > self.page_area().h {
            self.show_keyboard(false, t);
        }
        let cover = self.held_cover(&target, t);
        let panel = HeldPanel::new(self.hand(), self.page_area(), title, tiles, columns, cover, t);
        self.overlay = Some(Overlay::Menu(target, panel));
        self.home_view.lead_press = Press::default();
        self.grid.on_gesture(&Gesture::Cancel(anchor));
    }
    /// The picture of `target` on the page.
    fn held_cover(&self, target: &MenuTarget, t: &Theme) -> Option<Rect> {
        if let MenuTarget::Book(id, _) = target
            && self.is_home()
            && self.home_view.lead_id.as_ref() == Some(id)
        {
            return Some(self.home_view.lead_cover);
        }
        let held = |i: usize| match target {
            MenuTarget::Search(_) => false,
            MenuTarget::Book(id, _) => self.grid_book(i).is_some_and(|b| &b.id == id),
            MenuTarget::Folder(path, _) => self.folders.get(i) == Some(path),
            MenuTarget::Group(group, series, _) => {
                self.tile(i).is_some_and(|tile| &tile.group == group && &tile.series == series)
            }
        };
        let (i, cell) = self.grid.cells().into_iter().find(|&(i, _)| held(i))?;
        if self.is_home() {
            return Some(home::home_row_cover(cell, t));
        }
        if self.list() {
            return Some(match target {
                MenuTarget::Book(..) => rows::row_cover(cell, t),
                _ => rows::row_icon(cell, t),
            });
        }
        let picks = if let Some(path) = self.folders.get(i) {
            self.preview_books(path).count()
        } else if let Some(tile) = self.tile(i) {
            self.tile_previews(tile).len()
        } else {
            return Some(self.cover_rect(cell, t));
        };
        let parent_line = self.folders.get(i).is_some_and(|p| self.shared_names.contains(&collections::name(p)));
        let r = self.folder_rect(cell, parent_line, t);
        Some(folder_tile::layout(self.folder_preview, picks, r, t).map_or(r, |l| l.bounds))
    }
}

/// Draws a white tile behind something in the bottom bar.
pub(super) fn draw_strip_tile(cx: &mut DrawCx, rect: Rect) {
    cx.canvas.fill_rounded_rect(rect, cx.theme.sizes.radius_tile as f32, PAPER);
}
