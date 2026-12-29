//! The two side panels of Library: `BrowsePanel` (where Library is, what to
//! show, in what order and how, new folders, rescan; in Search only the order
//! and where to look) and `HeldPanel`, a held book's, folder's or group's
//! actions, which Home and Search open too, Search also for an earlier search.
//!
//! Both only lay out tiles and say which was tapped; `actions`, `held_place`
//! and `search_page` decide what they hold and what a tap does. A tap outside
//! closes a panel and does nothing else.
use super::*;
use crate::ui::theme::{INK_SOFT, LineStyle, PAPER};
use crate::ui::widgets::page_header::page_button_fill;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The browse panel's width with two columns of tiles.
const BROWSE_W_MM: f32 = 42.3;
/// Between the page buttons and the browse panel under them.
const BROWSE_ABOVE_MM: f32 = 0.68;
/// Between the browse panel's lines, and under its last one.
const BROWSE_GAP_MM: f32 = 1.54;
const BROWSE_BELOW_MM: f32 = 1.02;
/// Under the last tile of a panel with one column.
const COLUMN_BELOW_MM: f32 = 1.85;
/// A heading is set in from the tiles' edge, a held book's title too.
const TEXT_INSET_MM: f32 = 0.5;
/// Between the held panel's title and its rows of tiles.
const HELD_GAP_MM: f32 = 1.2;
/// Around a held place's name and lines, and its tiles' height.
const PLACE_SIDE_MM: f32 = 0.68;
const PLACE_ABOVE_MM: f32 = 0.34;
const PLACE_BELOW_MM: f32 = 1.02;
const PLACE_TILE_H_MM: f32 = 11.5;
/// Between a held cover and the outside of its ring.
const RING_MM: f32 = 1.0;
/// How far a ring around a whole row goes outside the margins, and how far
/// inside the row it is at its top and bottom, clear of the lines there.
const RING_OUT_MM: f32 = 2.03;
const ROW_RING_OVER_MM: f32 = 0.34;
const ROW_RING_UNDER_MM: f32 = 0.34;
/// Between a held heading and the outside of its ring.
const HEADING_RING_MM: f32 = 0.85;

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
    /// Where Library is, over the first heading: only inside a folder.
    path: Option<(String, Rect)>,
    headings: Vec<(String, Rect)>,
    tiles: Vec<(BrowseChoice, Tile)>,
    /// The touch started outside.
    outside: bool,
}

impl BrowsePanel {
    /// `page` is the screen between its bars.
    pub(super) fn new(side: Side, page: Rect, path: Option<String>, sections: Vec<Section>, t: &Theme) -> Self {
        Self::with_columns(2, side, page, path, sections, t)
    }

    /// Search's: one column of wide tiles where the page is high enough.
    pub(super) fn column(side: Side, page: Rect, sections: Vec<Section>, t: &Theme) -> Self {
        Self::with_columns(1, side, page, None, sections, t)
    }

    fn with_columns(
        least: usize,
        side: Side,
        page: Rect,
        path: Option<String>,
        sections: Vec<Section>,
        t: &Theme,
    ) -> Self {
        let s = &t.sizes;
        let heading_h = t.text.status.line;
        let (gap, below) =
            if least == 1 { (s.gap, t.mm(COLUMN_BELOW_MM)) } else { (t.mm(BROWSE_GAP_MM), t.mm(BROWSE_BELOW_MM)) };
        // How high tiles can be in `columns` columns, and the whole panel then,
        // with the least between its lines and as designed.
        let fit = |columns: usize| {
            let rows: usize = sections.iter().map(|sec| sec.tiles.len().div_ceil(columns)).sum();
            let (rows, headings) = (rows.max(1) as i32, (sections.len() + usize::from(path.is_some())) as i32);
            let gaps = rows + headings - 1;
            let fixed = s.pad_panel + below + headings * heading_h;
            let tile_h = ((page.h - fixed - gaps * s.gap) / rows).clamp(1, t.target);
            (tile_h, [s.gap, gap].map(|gap| fixed + rows * tile_h + gaps * gap))
        };
        // One more column where the tiles would be much too low: landscape.
        let columns = (least..3).find(|&columns| fit(columns).0 * 100 >= t.target * 85).unwrap_or(3);
        let (tile_h, [tight, h]) = fit(columns);
        // The page buttons above it are never cut in half: its lines come nearer
        // to each other, as under a folder's path, or it covers them whole.
        let header = Rect::new(page.x, page.y - s.status_h + s.title_y, page.w, t.target);
        let room = page.bottom() - page_button_fill(header, t).bottom() - t.mm(BROWSE_ABOVE_MM);
        let h = match (tight <= room, h <= room) {
            (_, true) => h,
            (true, _) => room,
            _ => page.h,
        };
        let two = t.mm(BROWSE_W_MM);
        let tile_w = (two - 2 * s.pad_panel - s.gap) / 2;
        let w = match columns {
            1 => SidePanel::width(2, t),
            _ => two + (columns as i32 - 2) * (tile_w + s.gap),
        };
        let panel = SidePanel::new(side, From::Bottom, w, h, page, t).with_pad_below(below);

        let mut heights: Vec<i32> = path.iter().map(|_| heading_h).collect();
        for section in &sections {
            heights.push(heading_h);
            heights.extend(std::iter::repeat_n(tile_h, section.tiles.len().div_ceil(columns)));
        }
        let mut rows = panel.rows(&heights, t).into_iter();
        let path = path.map(|path| (path, rows.next().unwrap_or_default().inset_xy(t.mm(TEXT_INSET_MM), 0)));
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
        Self { side, panel, path, headings, tiles, outside: false }
    }

    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.tiles.iter().position(|(_, tile)| tile.is_pressed())
    }

    #[cfg(test)]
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
        if let Some((path, rect)) = &self.path {
            let style = cx.theme.text.status;
            // The folder open now is at its end.
            let path = path_tail(cx.text, path, style.style, rect.w);
            cx.label(&path, style, INK, *rect, HAlign::Left);
        }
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

/// What a held item's panel says over its tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum HeldText {
    /// A book's title, on up to two lines.
    Title(String),
    /// A folder's or group's name, and lines about it.
    Place {
        name: String,
        lines: Vec<String>,
        /// The folders around it, from the outermost: "In documents › Fiction",
        /// on up to two lines. Empty for none.
        within: Vec<String>,
    },
}
impl HeldText {
    /// The height it is given, in a panel with `w` for it.
    fn height(&self, w: i32, t: &Theme) -> i32 {
        let detail = t.text.detail;
        let Self::Place { lines, within, .. } = self else { return 2 * t.text.strip_title.line };
        // Nothing measures text here: a letter is a little over half as wide
        // as it is high, a Chinese or Japanese one all of it. A line that
        // turns out longer is cut from the left.
        let em = |c: char| if c >= '\u{1100}' { 1.0 } else { 0.55 };
        // "In " or the first folders' "… › ", and " › ".
        let ems: f32 = within.iter().map(|name| name.chars().map(em).sum::<f32>() + 3.0 * em(' ')).sum();
        let within = match ems * detail.style.size {
            0.0 => 0,
            long if long > w as f32 => 2,
            _ => 1,
        };
        let lines = lines.len() as i32 + within;
        t.mm(PLACE_ABOVE_MM) + t.text.row_title.line + lines * detail.line + t.mm(PLACE_BELOW_MM)
    }
}

pub(super) struct HeldPanel {
    panel: SidePanel,
    text: HeldText,
    text_rect: Rect,
    pub tiles: Vec<Tile>,
    /// Around the held item, behind the panel.
    ring: Option<Rect>,
    outside: bool,
}

/// The heights of a `HeldPanel`'s parts, and where it grows from.
struct HeldHeights {
    from: From,
    /// Around the text, at its sides.
    inset: i32,
    text: i32,
    gap: i32,
    /// All of the panel but its tiles.
    fixed: i32,
    rows: i32,
    /// A tile that isn't cut.
    tile: i32,
}
impl HeldHeights {
    fn whole(&self) -> i32 {
        self.fixed + self.rows * self.tile
    }
}

impl HeldPanel {
    /// How a panel saying `text` over `tiles` in `columns` is laid out.
    fn heights(text: &HeldText, tiles: usize, columns: usize, t: &Theme) -> HeldHeights {
        let s = &t.sizes;
        let (from, gap, tile, inset) = match text {
            HeldText::Title(_) => (From::Edge, t.mm(HELD_GAP_MM), s.tile_h, t.mm(TEXT_INSET_MM)),
            HeldText::Place { .. } => (From::Bottom, s.gap, t.mm(PLACE_TILE_H_MM), t.mm(PLACE_SIDE_MM)),
        };
        // A title has room for two lines, the most a panel shows.
        let text = text.height(SidePanel::width(2, t) - 2 * s.pad_panel - 2 * inset, t);
        let rows = tiles.div_ceil(columns) as i32;
        let fixed = s.pad_panel + SidePanel::pad_below(from, t) + text + rows * gap;
        HeldHeights { from, inset, text, gap, fixed, rows, tile }
    }
    /// `ring` goes around the held item on the page, and `page` is the screen
    /// between its bars. A book's panel is by the edge of the screen; that of
    /// a place grows out of the bottom bar. In one column the tiles are wide,
    /// as a last one alone in its row is in two.
    pub(super) fn new(
        side: Side,
        page: Rect,
        text: HeldText,
        tiles: Vec<HeldTile>,
        columns: usize,
        ring: Option<Rect>,
        t: &Theme,
    ) -> Self {
        let s = &t.sizes;
        let HeldHeights { from, inset, text: title_h, gap, fixed, rows, tile } =
            Self::heights(&text, tiles.len(), columns, t);
        let tile_h = ((page.h - fixed) / rows.max(1)).clamp(1, tile);
        let panel = SidePanel::new(side, from, SidePanel::width(2, t), fixed + rows * tile_h, page, t);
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
            text,
            text_rect: Rect { h: title_h, ..content }.inset_xy(inset, 0),
            tiles: tiles.collect(),
            ring,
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
        match &self.text {
            HeldText::Title(title) => {
                // One line of title sits in the middle of the room for two.
                let style = cx.theme.text.strip_title;
                let one_line = cx.text.line_starts(title, style.style, self.text_rect.w).len() < 2;
                let room = self.text_rect.inset_xy(0, if one_line { style.line / 2 } else { 0 });
                cx.lines(title, style, INK, room);
            }
            HeldText::Place { name, lines, within } => self.draw_place(cx, name, lines, within),
        }
        self.tiles.iter().for_each(|tile| tile.draw(cx));
    }

    fn draw_place(&self, cx: &mut DrawCx, name: &str, lines: &[String], within: &[String]) {
        let t = cx.theme;
        let (title, detail) = (t.text.row_title, t.text.detail);
        let mut line = Rect { y: self.text_rect.y + t.mm(PLACE_ABOVE_MM), h: title.line, ..self.text_rect };
        cx.label(name, title, INK, line, HAlign::Left);
        line = Rect { y: line.bottom(), h: detail.line, ..line };
        for text in lines {
            cx.label(text, detail, INK_SOFT, line, HAlign::Left);
            line.y += line.h;
        }
        if !within.is_empty() {
            let room = Rect { h: self.text_rect.bottom() - line.y, ..line };
            let text = fitted_place(cx, within, detail, room);
            cx.lines(&text, detail, INK_SOFT, room);
        }
    }

    /// Says `text` in the same room; true when that changed something.
    pub(super) fn set_text(&mut self, text: HeldText) -> bool {
        std::mem::replace(&mut self.text, text.clone()) != text
    }

    #[cfg(test)]
    pub(super) fn text(&self) -> &HeldText {
        &self.text
    }

    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }

    #[cfg(test)]
    pub(super) fn ring(&self) -> Option<Rect> {
        self.ring
    }
}

/// "In documents › Fiction", without its first folders where the whole is
/// longer than the lines of `room`, and without the start of the last one's
/// name where even that is.
fn fitted_place(cx: &mut DrawCx, within: &[String], style: LineStyle, room: Rect) -> String {
    use crate::gfx::isolate_bidi;
    let l10n = cx.l10n;
    let lines = (room.h / style.line.max(1)) as usize;
    let said = |place: String| l10n.fmt("library-held-in", &[("place", place.into())]);
    let from = |first: usize| {
        let cut = if first > 0 { "… › " } else { "" };
        let names: Vec<_> = within[first..].iter().map(|name| isolate_bidi(name)).collect();
        said(format!("{cut}{}", names.join(" › ")))
    };
    let mut fits = |text: &String| cx.text.line_starts(text, style.style, room.w).len() <= lines;
    if let Some(whole) = (0..within.len()).map(from).find(&mut fits) {
        return whole;
    }
    let name = within.last().map_or("", String::as_str);
    let ends = name.char_indices().skip(1).map(|(i, _)| said(format!("…{}", isolate_bidi(name[i..].trim_start()))));
    ends.into_iter().find(fits).unwrap_or_default()
}

/// Every label of both panels in its tile, for `ui::fit`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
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
    let browse = BrowsePanel::new(side, page, Some(String::new()), names.iter().map(section).collect(), t);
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
    let held = HeldPanel::new(side, page, HeldText::Title(String::new()), tiles, 2, None, t);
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
pub(super) fn tapped_outside(outside: &mut bool, panel: &SidePanel, g: &Gesture) -> Option<bool> {
    if let Gesture::Down(p) = g {
        *outside = !panel.contains(*p);
    }
    if *outside {
        return matches!(g, Gesture::Tap(_)).then_some(true);
    }
    Some(false)
}

/// The tile tapped. One that is off takes no touch.
pub(super) fn tapped<'a, T>(tiles: impl Iterator<Item = (T, &'a mut Tile)>, g: &Gesture) -> Option<T> {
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
        Side::of_hand(self.store.settings().hand())
    }
    /// Where a swipe from `from` opens the browse panel: the hand's side, or
    /// the other one from its outer third.
    pub(super) fn swipe_side(&self, from: Point) -> Side {
        self.hand().for_swipe(from, self.screen)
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
        let tiles = Browse::ALL.map(|b| {
            let label = crate::screens::format::browse_label(b, l10n).into_owned();
            choice(BrowseChoice::By(b), label, b == self.navigation.browse)
        });
        sections.push(Section { heading: text("library-browse-by"), tiles: tiles.into() });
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
        let mut tiles = vec![(new_folder, tile), choice(BrowseChoice::Rescan, text("library-rescan"), false)];
        if self.has_catalogs {
            tiles.push(choice(BrowseChoice::Catalogs, text("settings-page-catalogs"), false));
        }
        sections.push(Section { heading: text("library-browse-files"), tiles });
        let folder = self.navigation.folder.as_deref().filter(|_| !self.in_groups() && !self.is_top_level());
        let path = folder.map(|folder| {
            let trail = self.folder_trail(folder);
            trail.iter().map(|name| crate::gfx::isolate_bidi(name)).collect::<Vec<_>>().join(" › ")
        });
        self.overlay = Some(Overlay::Browse(BrowsePanel::new(side, self.page_area(), path, sections, t)));
        self.grid.on_gesture(&Gesture::Cancel(Point::default()));
    }
    /// Opens the panel of a held book, folder, group or earlier search.
    pub(super) fn open_held(
        &mut self,
        target: MenuTarget,
        text: HeldText,
        tiles: Vec<HeldTile>,
        anchor: Point,
        t: &Theme,
    ) {
        let columns = if matches!(target, MenuTarget::Search(_)) { 1 } else { 2 };
        // In landscape there can be too little room above the keyboard.
        if self.typing() && HeldPanel::heights(&text, tiles.len(), columns, t).whole() > self.page_area().h {
            self.show_keyboard(false, t);
        }
        let ring = self.held_ring(&target, t);
        let panel = HeldPanel::new(self.hand(), self.page_area(), text, tiles, columns, ring, t);
        self.overlay = Some(Overlay::Menu(target, panel));
        self.home_view.lead_press = Press::default();
        self.grid.on_gesture(&Gesture::Cancel(anchor));
    }
    /// The ring around a held book or folder a question is about.
    pub(super) fn target_ring(&self, target: &Target, t: &Theme) -> Option<Rect> {
        let target = match target {
            Target::Book(id) => MenuTarget::Book(id.clone(), Vec::new()),
            Target::Folder(path) => MenuTarget::Folder(path.clone(), Vec::new()),
        };
        self.held_ring(&target, t)
    }
    /// The outside of the ring around `target` on the page: around a book's or
    /// folder's picture, and a group's whole row or a series' heading.
    fn held_ring(&self, target: &MenuTarget, t: &Theme) -> Option<Rect> {
        let around = |r: Rect, over: f32, under: f32| {
            let out = t.mm(RING_OUT_MM);
            Rect { x: r.x - out, w: r.w + 2 * out, y: r.y + t.mm(over), h: r.h - t.mm(over) - t.mm(under) }
        };
        match target {
            MenuTarget::Group(_, Some(series), _) => {
                let is_held = |part: &Part| part.series.as_ref().is_some_and(|(key, _)| key == series);
                let mut headings = self.grid.headings().iter();
                let &(_, room) = headings.find(|&&(part, _)| self.parts.get(part).is_some_and(is_held))?;
                Some(around(rows::heading_line(room, t), -HEADING_RING_MM, -HEADING_RING_MM))
            }
            MenuTarget::Group(group, None, _) => {
                let is_held = |i: usize| self.tile(i).is_some_and(|tile| &tile.group == group);
                let (_, cell) = self.grid.cells().into_iter().find(|&(i, _)| is_held(i))?;
                Some(around(cell, ROW_RING_OVER_MM, ROW_RING_UNDER_MM))
            }
            _ => self.held_cover(target, t).map(|cover| cover.inset(-t.mm(RING_MM))),
        }
    }
    /// The picture of a held book or folder on the page.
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
            MenuTarget::Group(..) => false,
        };
        let (i, cell) = self.grid.cells().into_iter().find(|&(i, _)| held(i))?;
        if self.is_home() {
            return Some(home::home_row_cover(cell, t));
        }
        let Some(path) = self.folders.get(i) else { return Some(self.cover_rect(cell, t)) };
        let r = self.folder_rect(cell, self.shared_names.contains(&collections::name(path)), t);
        let icon = if self.list() { rows::row_icon(cell, t) } else { r };
        let picture = folder_tile::layout(self.folder_preview, self.preview_books(path).count(), r, t);
        Some(picture.map_or(icon, |l| l.bounds))
    }
}

/// Draws a white tile behind something in the bottom bar.
pub(super) fn draw_strip_tile(cx: &mut DrawCx, rect: Rect) {
    cx.canvas.fill_rounded_rect(rect, cx.theme.sizes.radius_tile as f32, PAPER);
}
