//! The rows of a catalog's pages: a name over a line about it, and at the
//! right a › where a tap opens something, or how far a book is.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::opds::feed::{Entry, EntryKind};
use crate::platform::RefreshMode;
use crate::screens::books::draw_divider;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, PAPER};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Grid;
use crate::ui::widgets::search_field::quiet_words;

/// Between a row's text and what stands at its right.
const END_GAP_MM: f32 = 2.71;
/// Around a pressed row's text.
const PRESS_PAD_MM: f32 = 1.2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) name: String,
    /// Under the name, in gray. Empty for none.
    pub(super) line: String,
    /// It opens another page of rows.
    pub(super) opens: bool,
}

impl Row {
    /// A folder with what the catalog says about it, or a book with its
    /// author.
    pub(super) fn of(entry: &Entry) -> Self {
        let (line, opens) = match &entry.kind {
            EntryKind::Navigation { .. } => (entry.summary.as_deref().map(plain).unwrap_or_default(), true),
            EntryKind::Publication { .. } => (entry.authors.join(", "), false),
        };
        Self { name: entry.title.clone(), line, opens }
    }
}

/// The text of an HTML summary on one line.
fn plain(html: &str) -> String {
    let blocks = crate::dictionary::html_blocks(html);
    let words: Vec<&str> = blocks.iter().flat_map(|block| block.text.split_whitespace()).collect();
    words.join(" ")
}

/// The rows on the grid's page. `end` says how far the book in a row is.
pub(super) fn draw(cx: &mut DrawCx, grid: &Grid, rows: &[Row], end: impl Fn(usize) -> String) {
    let top = grid.rect().y;
    grid.draw(cx, |cx, i, cell, pressed| {
        let Some(row) = rows.get(i) else { return };
        if cell.y > top {
            draw_divider(cx, cell);
        }
        draw_row(cx, row, &end(i), cell, pressed);
    });
}

fn draw_row(cx: &mut DrawCx, row: &Row, end: &str, cell: Rect, pressed: bool) {
    let t = cx.theme;
    let (ink, soft) = if pressed {
        let pad = t.mm(PRESS_PAD_MM);
        let fill = cell.inset(-pad).inset_xy(0, 2 * pad);
        cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
        cx.hint(fill, RefreshMode::Fast);
        (PAPER, PAPER)
    } else {
        (INK, INK_SOFT)
    };
    let mut text = cell;
    if row.opens {
        let icon = t.sizes.icon_small;
        let (at, rest) = cell.split_right(icon);
        cx.icon(Icon::ChevronRight, at, icon, ink);
        text.w = rest.w - t.mm(END_GAP_MM);
    } else if !end.is_empty() {
        let style = t.text.detail;
        // A long name is cut, not this.
        let w = (cx.text.width(end, style.style).ceil() as i32 + 1).min(cell.w / 2);
        let (at, rest) = cell.split_right(w);
        cx.label(end, style, soft, at, HAlign::Right);
        text.w = rest.w - t.mm(END_GAP_MM);
    }
    let (name, detail) = (quiet_words(t), t.text.detail);
    let line_h = if row.line.is_empty() { 0 } else { detail.line };
    let first = Rect { y: text.y + (text.h - name.line - line_h) / 2, h: name.line, ..text };
    cx.label(&row.name, name, ink, first, HAlign::Left);
    if line_h > 0 {
        cx.label(&row.line, detail, soft, Rect { y: first.bottom(), h: line_h, ..text }, HAlign::Left);
    }
}
