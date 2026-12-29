//! What Search in the library and in a book share: the earlier searches, on
//! the page while the field is empty, and what it says when nothing is found.
//! The field and the keyboard are widgets (`SearchField`, `Keyboard`).

use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::platform::RefreshMode;
use crate::screens::books::{draw_divider, list_grid};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_FILL, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::search_field::quiet_words;
use crate::ui::widgets::tile::Tile;
use crate::ui::widgets::{Grid, GridEvent};

/// An earlier search's row.
const ROW_MM: f32 = 9.5;
/// Above the heading of the earlier searches, and above their rows.
const HEADING_TOP_MM: f32 = 0.5;
const HEADING_GAP_MM: f32 = 1.0;
/// Above "Nothing found".
const NOTHING_TOP_MM: f32 = 2.7;
/// Around a pressed row's words.
const PRESS_PAD_MM: f32 = 1.2;
/// The most lines under "Nothing found".
const NOTHING_LINES: i32 = 3;
/// From the top of the page to a button under one line of that text.
const WAY_OUT_TOP_MM: f32 = 15.07;
const WAY_OUT_H_MM: f32 = 6.94;

/// The height of a heading on the page of an empty field.
pub fn heading_h(t: &Theme) -> i32 {
    t.mm(HEADING_TOP_MM) + t.text.detail.line
}

/// The least the earlier searches need: their heading and one row.
pub fn least_h(t: &Theme) -> i32 {
    heading_h(t) + t.mm(HEADING_GAP_MM) + t.mm(ROW_MM)
}

/// A heading at the top of `area`.
pub fn draw_heading(cx: &mut DrawCx, area: Rect, text: &str) {
    let t = cx.theme;
    let line = Rect { y: area.y + t.mm(HEADING_TOP_MM), h: t.text.detail.line, ..area };
    cx.label(text, t.text.detail, INK_SOFT, line, HAlign::Left);
}

/// The earlier searches, newest first, and their rows.
pub struct SearchedBefore {
    words: Vec<String>,
    /// The page's text column.
    area: Rect,
    rows: Grid,
}

impl Default for SearchedBefore {
    fn default() -> Self {
        Self { words: Vec::new(), area: Rect::default(), rows: Grid::new(0, 1, 1) }
    }
}

impl SearchedBefore {
    /// Lays `words` out in `area`, the page's text column.
    pub fn place(&mut self, words: Vec<String>, screen: Rect, area: Rect, t: &Theme) {
        let heading = heading_h(t) + t.mm(HEADING_GAP_MM);
        let rows = Rect { y: area.y + heading, h: area.h - heading, ..area };
        self.rows = list_grid(screen, rows, words.len(), t.mm(ROW_MM), t);
        (self.words, self.area) = (words, area);
    }

    /// The row held down.
    pub fn pressed(&self) -> Option<usize> {
        self.rows.pressed()
    }

    /// The search tapped, or held.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<(String, bool)> {
        let (row, held) = match self.rows.on_gesture(g)? {
            GridEvent::Tapped(row) => (row, false),
            GridEvent::LongPressed(row) => (row, true),
            // They have no parts.
            GridEvent::HeadingHeld(_) => return None,
        };
        if held {
            // A panel gets the rest of the touch, so the row would stay
            // pressed under it.
            self.rows.on_gesture(&Gesture::Cancel(g.pos()));
        }
        Some((self.words.get(row)?.clone(), held))
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        if self.words.is_empty() {
            return;
        }
        let t = cx.theme;
        draw_heading(cx, self.area, &cx.l10n.t("library-search-before"));
        let words = quiet_words(t);
        let top = self.rows.rect().y;
        self.rows.draw(cx, |cx, i, row, pressed| {
            if row.y > top {
                draw_divider(cx, row);
            }
            let ink = if pressed {
                let fill = row.inset(-t.mm(PRESS_PAD_MM)).inset_xy(0, 2 * t.mm(PRESS_PAD_MM));
                cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
                PAPER
            } else {
                INK
            };
            cx.label(&self.words[i], words, ink, row, HAlign::Left);
        });
    }

    #[cfg(test)]
    pub fn rows(&self) -> &Grid {
        &self.rows
    }
}

/// `title` ("Nothing found") and what to try, at the top of `area`.
pub fn draw_nothing(cx: &mut DrawCx, area: Rect, title: &str, line: &str) {
    let t = cx.theme;
    let head = Rect { y: area.y + t.mm(NOTHING_TOP_MM), h: t.text.row_title.line, ..area };
    cx.label(title, t.text.row_title, INK, head, HAlign::Left);
    let rest = Rect { y: head.bottom() + t.mm(0.35), h: NOTHING_LINES * t.text.detail.line, ..area };
    cx.lines(line, t.text.detail, INK_SOFT, rest);
}

/// The button under what `draw_nothing` says.
pub fn way_out(label: impl Into<String>) -> Tile {
    let mut tile = Tile::choice(label);
    tile.ground = BAR;
    tile
}

/// Places and draws `tile` (`way_out`) under `line` in `area`.
pub fn draw_way_out(cx: &mut DrawCx, area: Rect, line: &str, tile: &mut Tile) {
    let t = cx.theme;
    let lines = cx.text.line_starts(line, t.text.detail.style, area.w).len() as i32;
    let more = lines.clamp(1, NOTHING_LINES) - 1;
    let (y, h) = (area.y + t.mm(WAY_OUT_TOP_MM) + more * t.text.detail.line, t.mm(WAY_OUT_H_MM));
    let w = tile.choice_width(cx.text, t).min(area.w);
    tile.place(Rect::new(area.x, y, w, h));
    // Lower than a finger needs.
    let out = (t.target - h).max(0) / 2;
    tile.reach(Rect::new(area.x, y - out, w, h + 2 * out));
    tile.draw(cx);
}
