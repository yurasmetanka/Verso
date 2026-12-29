//! Settings → General → Quick settings: which tiles the panel has and in what
//! order (`Settings::drawer_tiles`). The panel stands where it opens, without
//! the light, and the tiles that aren't in it are in a block at the bottom.
//!
//! A held tile is dragged: only a line moves, to the nearest gap in the panel
//! or to the end of the block, and the tile goes there when the finger lifts.
//! Or a tap picks a tile, and the next tap says where it goes. Every change
//! saves at once. Tiles this device can't use aren't listed (`order.rs`).
mod layout;
mod order;
#[cfg(test)]
mod tests;

use crate::geom::{Point, Rect};
use crate::gfx::{Corner, HAlign, TextRenderer};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::screens::top_drawer::Tile;
use crate::screens::{Action, EventCx};
use crate::store::{Store, fix_drawer_tiles};
use crate::ui::gesture::Gesture;
use crate::ui::press::{self, Look, Target};
use crate::ui::theme::{BAR, INK, INK_FILL, INK_SOFT, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::Tile as TileButton;

use super::model::{Fill, Page, RowEvent, RowId, Section};
use super::{PageId, save};
use layout::{Block, Layout};
use order::Order;

/// The panel's tiles on this device: the count on General's row.
pub(super) fn summary(store: &Store) -> String {
    store.l10n().count("drawer-tiles-count", Order::read(store).shown().len())
}

/// Where a tile goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// Before the panel's tile with this number, or after the last.
    Panel(usize),
    Out,
}

/// How wide the frame of a pressed tile is.
const PRESS_FRAME_MM: f32 = 0.7;

/// The black tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// Tapped: the next tap says where it goes.
    Picked(Tile),
    /// Under the finger, and where it would go now, with the line there.
    Dragged(Tile, Option<(Place, Rect)>),
}

impl Held {
    fn tile(self) -> Tile {
        match self {
            Held::Picked(tile) | Held::Dragged(tile, _) => tile,
        }
    }
}

pub(super) struct DrawerPage {
    store: Store,
    screen: Rect,
    area: Rect,
    order: Order,
    /// None before it is first placed.
    layout: Option<Layout>,
    /// The panel's tiles, then the others.
    tiles: Vec<(Tile, TileButton)>,
    held: Option<Held>,
    /// The line drawn last.
    line: Option<Rect>,
    /// The finger went down on this page.
    touched: bool,
    /// The tile under the finger.
    pressed: Option<Tile>,
}

impl DrawerPage {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            order: Order::read(store),
            store: store.clone(),
            screen: Rect::default(),
            area: Rect::default(),
            layout: None,
            tiles: Vec::new(),
            held: None,
            line: None,
            touched: false,
            pressed: None,
        }
    }

    fn lay_out(&mut self, t: &Theme) {
        let (shown, others) = (self.order.shown(), self.order.others());
        let side = Side::of_hand(self.store.settings().hand());
        let layout = Layout::new(side, self.area, self.screen, shown.len(), others.len(), t);
        let full = self.order.is_full();
        let l10n = self.store.l10n();
        let button = |tile: Tile, cell: Rect, dimmed: bool| {
            let mut button = TileButton::new(tile.icon(), tile.label(l10n));
            button.dimmed = dimmed;
            button.place(cell);
            (tile, button)
        };
        let inside = shown.iter().zip(&layout.cells).map(|(&tile, &cell)| button(tile, cell, false));
        let outside = others.iter().zip(&layout.block_cells).map(|(&tile, &cell)| button(tile, cell, full));
        self.tiles = inside.chain(outside).collect();
        self.layout = Some(layout);
    }

    /// Reads the tiles again. A finger that is down lets go of what may have
    /// moved under it.
    fn reload(&mut self, cx: &mut EventCx) {
        let order = Order::read(&self.store);
        if order != self.order {
            self.order = order;
            self.let_go();
            self.lay_out(cx.theme);
            cx.redraw();
        }
    }

    fn let_go(&mut self) {
        (self.held, self.touched, self.pressed) = (None, false, None);
    }

    fn save(&mut self, tiles: Option<Vec<Tile>>, cx: &mut EventCx) {
        if let Some(tiles) = tiles {
            save(&self.store, cx, "settings-what-quick-settings", |s| s.drawer_tiles = fix_drawer_tiles(tiles));
            self.reload(cx);
        }
    }

    /// Puts `tile` in its new place.
    fn put(&mut self, tile: Tile, place: Place, cx: &mut EventCx) {
        let tiles = match place {
            Place::Panel(at) => self.order.placed(tile, at),
            Place::Out => self.order.without(tile),
        };
        self.save(tiles, cx);
    }

    fn is_in_panel(&self, tile: Tile) -> bool {
        self.order.shown().contains(&tile)
    }

    /// The tile at `p` that can be moved now.
    fn tile_at(&self, p: Point) -> Option<Tile> {
        let at = self.tiles.iter().find(|(_, button)| button.rect().contains(p) && !button.dimmed);
        at.map(|&(tile, _)| tile)
    }

    /// Where `tile` goes from `p`, and the line that says so.
    fn place_at(&self, tile: Tile, p: Point) -> Option<(Place, Rect)> {
        let layout = self.layout.as_ref()?;
        if let Some((at, line)) = layout.gap_at(p) {
            return Some((Place::Panel(at), line));
        }
        let out = layout.block.rect().contains(p) && self.order.without(tile).is_some();
        out.then(|| (Place::Out, layout.block_end(self.order.others().len())))
    }

    fn tap(&mut self, p: Point, cx: &mut EventCx) {
        let hit = self.tile_at(p);
        let Some(held) = self.held.take() else {
            self.held = hit.map(Held::Picked);
            return;
        };
        let tile = held.tile();
        match self.place_at(tile, p) {
            _ if hit == Some(tile) => {}
            // On a tile: before that one, wherever on it. Under them all: last.
            Some((Place::Panel(at), _)) => {
                let shown = self.order.shown();
                let under = self.tiles[..shown.len()].iter().all(|(_, button)| button.rect().bottom() <= p.y);
                let on = hit.and_then(|hit| shown.iter().position(|&k| k == hit));
                let at = on.unwrap_or(if under { shown.len() } else { at });
                self.put(tile, Place::Panel(at), cx);
            }
            Some((Place::Out, _)) => self.put(tile, Place::Out, cx),
            // Another of the tiles outside, in this one's place.
            None if !self.is_in_panel(tile) => self.held = hit.map(Held::Picked),
            None => {}
        }
    }

    fn gesture(&mut self, g: &Gesture, cx: &mut EventCx) {
        match *g {
            Gesture::Down(p) => {
                // Held, and lifted before the hold was noticed: as if tapped.
                self.held = self.held.map(|held| Held::Picked(held.tile()));
                self.touched = true;
                self.pressed = self.tile_at(p);
            }
            _ if !self.touched => {}
            Gesture::LongPress(_) => {
                if let Some(tile) = self.pressed.take() {
                    self.held = Some(Held::Dragged(tile, None));
                }
            }
            Gesture::Move(p) => {
                self.pressed = None;
                if let Some(Held::Dragged(tile, _)) = self.held {
                    self.held = Some(Held::Dragged(tile, self.place_at(tile, p)));
                }
            }
            Gesture::Tap(p) => self.tap(p, cx),
            // It goes where the line was.
            Gesture::End(_) => {
                if let Some(Held::Dragged(tile, place)) = self.held {
                    self.held = None;
                    if let Some((place, _)) = place {
                        self.put(tile, place, cx);
                    }
                }
            }
            Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                self.held = self.held.filter(|held| matches!(held, Held::Picked(_)));
            }
        }
        if g.ends_touch() {
            (self.touched, self.pressed) = (false, None);
        }
    }

    /// What the page says, and whether each part is in black.
    fn words(&self, l10n: L10n) -> [(String, u8); 2] {
        let first = if self.order.is_full() { "drawer-edit-full" } else { "drawer-edit-hold" };
        [(l10n.t(first).into_owned(), INK), (l10n.t("drawer-edit-how").into_owned(), INK_SOFT)]
    }

    /// The lines of the page's text, each part from a line of its own. A part
    /// without room for all of it is left out.
    fn text_lines(&self, text: &mut TextRenderer, t: &Theme, l10n: L10n, layout: &Layout) -> Vec<(String, u8)> {
        let room = (layout.text.h / layout.text_line).max(0) as usize;
        let mut lines = Vec::new();
        for (words, gray) in self.words(l10n) {
            let starts = text.line_starts(&words, t.text.author.style, layout.text.w);
            if lines.len() + starts.len() > room {
                break;
            }
            let ends = starts.iter().skip(1).copied().chain([words.len()]);
            lines.extend(starts.iter().zip(ends).map(|(&from, to)| (words[from..to].trim().to_owned(), gray)));
        }
        lines
    }

    fn draw_text(&self, cx: &mut DrawCx, layout: &Layout) {
        let t = cx.theme;
        let title = PageId::TopDrawer.heading(cx.l10n);
        cx.label(&title, t.text.page_title, INK, layout.title, HAlign::Left);
        let lines = self.text_lines(cx.text, t, cx.l10n, layout);
        for (i, (line, gray)) in lines.iter().enumerate() {
            let y = layout.text.y + i as i32 * layout.text_line;
            let rect = Rect { y, h: layout.text_line, ..layout.text };
            cx.label(line, t.text.author, *gray, rect, HAlign::Left);
        }
    }

    fn draw_block(cx: &mut DrawCx, layout: &Layout) {
        let t = cx.theme;
        match &layout.block {
            Block::Across(rect) => {
                let (left, right) = rect.split_left(rect.w / 2);
                cx.canvas.fill_rect_round_corner(left, Corner::TopLeft, t.sizes.radius_panel, BAR);
                cx.canvas.fill_rect_round_corner(right, Corner::TopRight, t.sizes.radius_panel, BAR);
            }
            Block::Beside(panel) => panel.draw(cx),
        }
        let label = cx.l10n.t("drawer-edit-out");
        cx.label(&label, t.text.status, INK_SOFT, layout.block_label, HAlign::Left);
    }

    /// Only the picked or dragged tile is black. A press shows as a frame, unlike
    /// on other tiles: black says that the hold is long enough to drag.
    fn mark_tiles(&mut self) {
        let held = self.held.map(Held::tile);
        for (tile, button) in &mut self.tiles {
            button.on = held == Some(*tile);
        }
    }

    /// The black tile and the line a drag draws must be quick. Where the line
    /// was is gray again, which `Fast` would show as a white stripe until the
    /// finger lifts: that place asks for `Ui`, also where it is next to the tile.
    fn draw_drag(&mut self, cx: &mut DrawCx) {
        let was = std::mem::take(&mut self.line);
        let Some(Held::Dragged(tile, place)) = self.held else { return };
        if let Some((_, button)) = self.tiles.iter().find(|(kind, _)| *kind == tile) {
            cx.hint(button.rect(), RefreshMode::Fast);
        }
        self.line = place.map(|(_, line)| line);
        if let Some(line) = self.line {
            cx.canvas.fill_rounded_rect(line, line.w as f32 / 2.0, INK_FILL);
            cx.hint(line, RefreshMode::Fast);
        }
        if let Some(was) = was.filter(|_| was != self.line) {
            cx.hint(was, RefreshMode::Ui);
        }
    }
}

impl Page for DrawerPage {
    fn id(&self) -> PageId {
        PageId::TopDrawer
    }

    fn sections(&self) -> Vec<Section> {
        Vec::new()
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn fill(&self) -> Option<Fill> {
        Some(Fill::All)
    }

    fn place_fill(&mut self, screen: Rect, area: Rect, t: &Theme) {
        (self.screen, self.area) = (screen, area);
        self.let_go();
        self.lay_out(t);
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        self.mark_tiles();
        let Some(layout) = &self.layout else { return };
        self.draw_text(cx, layout);
        layout.panel.draw(cx);
        Self::draw_block(cx, layout);
        for (_, button) in &self.tiles {
            button.draw(cx);
        }
        cx.take_touches();
        let (t, line) = (cx.theme, cx.theme.mm(PRESS_FRAME_MM));
        for (_, button) in self.tiles.iter().filter(|(_, button)| !button.dimmed) {
            let rect = button.rect();
            let target = Target::new(rect, Look::Framed(line), rect.inset(line), t.sizes.radius_tile - line);
            cx.targets.push(target.held(press::Held::Drags));
        }
        self.draw_drag(cx);
    }

    fn fill_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let before = self.held;
        self.gesture(g, cx);
        if self.held != before {
            cx.redraw();
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.reload(cx);
    }

    /// A swipe down from the panel is a drag that began too early.
    fn allows_drawer(&self) -> bool {
        false
    }

    fn on_sleep(&mut self) {
        self.let_go();
    }

    #[cfg(test)]
    fn fill_fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        self.fit_errors(text, t)
    }
}
