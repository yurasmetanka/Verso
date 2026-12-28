//! The tab at the screen's bottom edge, under the thumb, with the ways to
//! another page: where the phone is (`sync_pill`), under it the way back
//! after a jump, and lowest the way out of a comic's panel. The first two have
//! a cross of their own, at the screen's edge. It follows the hand with every
//! draw. The reader's side: `draw_ways`, `ways_gesture`, `whole_covers`.
use super::*;
use crate::gfx::TextStyle;
use crate::i18n::L10n;
use crate::screens::books::cut_name;
use crate::ui::widget::PressEvent;
use crate::ui::widgets::side_panel::{From, SidePanel};
use crate::ui::widgets::tile::Tile;
use crate::ui::widgets::toast::{TILE_EDGE_MM, edge_h};

/// The tab with two rows: 274 px at 300 dpi.
const TWO_ROWS_MM: f32 = 23.2;
/// Beside a tile's icon and label.
const TILE_SIDE_MM: f32 = 2.37;
/// The most the tab is wide.
const MOST_W_MM: f32 = 79.6;

/// Where a row leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    Phone,
    Back,
    /// From a panel or a quarter of a comic's page to the page. It has no
    /// cross: it stays as long as the comic is zoomed.
    Whole,
}

/// What a tap on the tab asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WayEvent {
    Go(Way),
    /// Its cross: stay here.
    Close(Way),
}

/// One way: the tile that goes there and its cross.
struct Row {
    way: Way,
    go: Tile,
    close: Option<Tile>,
}

/// The width a way's tile needs.
fn tile_width(tile: &Tile, text: &mut crate::gfx::TextRenderer, t: &Theme) -> i32 {
    tile.wide_width(text, t) + 2 * (t.mm(TILE_SIDE_MM) - t.sizes.gap)
}

/// Beside the tiles, from the panel's inner side and to the screen's edge.
fn around(t: &Theme) -> i32 {
    t.sizes.pad_panel + t.mm(TILE_EDGE_MM)
}

fn whole_tile(l10n: L10n) -> Tile {
    Tile::small(Icon::Expand, l10n.t("reader-whole-page"))
}

#[derive(Default)]
pub(super) struct WayTab {
    /// From the top; empty when the tab isn't on screen.
    rows: Vec<Row>,
    rect: Rect,
    /// The current touch started on it.
    touch: bool,
}

impl WayTab {
    /// Lays the tab out with a row for each of `ways` and draws it.
    fn draw(&mut self, cx: &mut DrawCx, ways: Vec<(Way, Tile)>) {
        let t = cx.theme;
        let (s, edge, screen) = (&t.sizes, t.mm(TILE_EDGE_MM), cx.bounds());
        // A cross and the space before it.
        let cross = |way: Way| if way == Way::Whole { 0 } else { s.gap + t.target };
        let most = screen.w.min(t.mm(MOST_W_MM)) - around(t);
        let needed = ways.iter().map(|(way, tile)| tile_width(tile, cx.text, t) + cross(*way)).max();
        let row_w = needed.unwrap_or(0).min(most);
        let count = ways.len() as i32;
        let h = match count {
            1 => edge_h(t),
            _ => t.mm(TWO_ROWS_MM) + (count - 2) * (t.target + s.gap),
        };
        let panel = SidePanel::new(cx.hand, From::Bottom, around(t) + row_w, h, screen, t);
        self.rect = panel.rect();
        panel.draw(cx);
        let top = self.rect.y + (self.rect.h - count * t.target - (count - 1) * s.gap) / 2;
        let old = std::mem::take(&mut self.rows);
        for (i, (way, mut go)) in (0..).zip(ways) {
            let y = top + i * (t.target + s.gap);
            let mut close = (way != Way::Whole).then(|| Tile::icon(Icon::Close));
            let go_w = row_w - cross(way);
            let (go_x, close_x) = match cx.hand {
                Side::Right => (self.rect.x + s.pad_panel, self.rect.right() - edge - t.target),
                Side::Left => (self.rect.right() - s.pad_panel - go_w, self.rect.x + edge),
            };
            go.place(Rect::new(go_x, y, go_w, t.target));
            if let Some(close) = &mut close {
                close.place(Rect::new(close_x, y, t.target, t.target));
            }
            if let Some(old) = old.iter().find(|row| row.way == way) {
                go.keep_press(&old.go);
                if let (Some(close), Some(old)) = (&mut close, &old.close) {
                    close.keep_press(old);
                }
            }
            go.draw(cx);
            if let Some(close) = &close {
                close.draw(cx);
            }
            self.rows.push(Row { way, go, close });
        }
    }

    pub fn hide(&mut self) {
        self.rows.clear();
        self.rect = Rect::default();
    }

    fn pressed(&self) -> Vec<[bool; 2]> {
        let close = |row: &Row| row.close.as_ref().is_some_and(Tile::is_pressed);
        self.rows.iter().map(|row| [row.go.is_pressed(), close(row)]).collect()
    }

    /// Whether the touch is the tab's: then nothing under it may see it.
    fn on_gesture(&mut self, g: &Gesture) -> (bool, Option<WayEvent>) {
        if let Gesture::Down(p) = g {
            self.touch = self.rect.contains(*p);
        }
        if !self.touch {
            return (false, None);
        }
        self.touch = !g.ends_touch();
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        let mut event = None;
        for row in &mut self.rows {
            if tapped(&mut row.go) {
                event = Some(WayEvent::Go(row.way));
            }
            if row.close.as_mut().is_some_and(tapped) {
                event = Some(WayEvent::Close(row.way));
            }
        }
        // The way out of a panel stays up while reading, so a swipe from it
        // turns pages and opens menus as from anywhere else on the page.
        let stays = self.rows.iter().all(|row| row.way == Way::Whole);
        (!(stays && matches!(g, Gesture::Swipe { .. })), event)
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The tile that goes `way` and its cross; empty when there is none.
    #[cfg(test)]
    pub fn tiles(&self, way: Way) -> [Rect; 2] {
        let row = self.rows.iter().find(|row| row.way == way);
        row.map_or([Rect::default(); 2], |row| [row.go.rect(), row.close.as_ref().map_or(Rect::default(), Tile::rect)])
    }
}

impl Reader {
    /// Draws the tab with the ways there are, or takes it away, and remembers
    /// the page the phone's way was first shown over.
    pub(super) fn draw_ways(&mut self, cx: &mut DrawCx) {
        let mut ways = Vec::new();
        let t = cx.theme;
        if self.pill_visible() {
            let room = cx.bounds().w.min(t.mm(MOST_W_MM)) - t.mm(20.0) - t.sizes.icon_small;
            let label = self.pill_label(cx.text, t.text.tile_wide.style, room);
            ways.push((Way::Phone, Tile::leading(label, Icon::ChevronRight)));
            let here = self.shown.as_ref().map(|p| (p.generation, p.number));
            if let Some(pill) = &mut self.sync.pill {
                pill.over = pill.over.or(here);
            }
        }
        if self.back_visible() {
            ways.push((Way::Back, Tile::wide(Icon::ArrowLeft, self.back_label())));
        }
        if self.whole_visible() {
            ways.push((Way::Whole, whole_tile(cx.l10n)));
        }
        if ways.is_empty() {
            self.ways.hide();
        } else {
            self.ways.draw(cx, ways);
        }
    }

    /// What the tab with only the way out of a panel covers, whether or not
    /// it is up at the moment; None on a page that isn't zoomed.
    pub(super) fn whole_covers(&self, cx: &mut DrawCx) -> Option<Rect> {
        let t = cx.theme;
        self.shown.as_ref().filter(|page| page.zoomed)?;
        let w = around(t) + tile_width(&whole_tile(cx.l10n), cx.text, t);
        Some(SidePanel::new(cx.hand, From::Bottom, w, edge_h(t), cx.bounds(), t).covers())
    }

    /// "Phone: page 214", the name cut where the two are wider than `room`.
    pub(super) fn pill_label(&self, text: &mut crate::gfx::TextRenderer, style: TextStyle, room: i32) -> String {
        let Some(pill) = &self.sync.pill else { return String::new() };
        let l10n = self.store.l10n();
        let device = offer::device_name(&pill.remote, l10n);
        cut_name(text, style, room, &device, |device| {
            l10n.fmt("reader-way-device", &[("device", device.into()), ("page", (pill.page + 1).into())])
        })
    }

    /// Touches that start on the tab are its own (true): they never turn
    /// pages or select text, but for a swipe from one that stays.
    pub(super) fn ways_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> bool {
        // What it was last drawn with may have gone since.
        if matches!(g, Gesture::Down(_)) && !self.pill_visible() && !self.back_visible() && !self.whole_visible() {
            self.ways.hide();
        }
        let before = self.ways.pressed();
        let (owned, event) = self.ways.on_gesture(g);
        if self.ways.pressed() != before {
            cx.redraw();
        }
        match event {
            Some(WayEvent::Go(Way::Phone)) => self.pill_go(cx),
            Some(WayEvent::Close(Way::Phone)) => self.pill_close(cx),
            Some(WayEvent::Go(Way::Back)) => {
                if self.pending_turn {
                    self.commit_turn(cx);
                }
                self.go_back(cx);
            }
            Some(WayEvent::Go(Way::Whole)) => {
                if self.pending_turn {
                    self.commit_turn(cx);
                }
                self.show_whole_page();
                cx.redraw();
            }
            // It has no cross.
            Some(WayEvent::Close(Way::Whole)) => {}
            // Stay here, as the next page turn would.
            Some(WayEvent::Close(Way::Back)) => {
                self.back = None;
                cx.redraw();
            }
            None => {}
        }
        owned
    }
}
