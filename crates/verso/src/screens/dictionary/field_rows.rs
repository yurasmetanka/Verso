//! What the lookup's field lists instead of text: Wikipedia's matches, each
//! with a line about it, or the languages to translate into while none is
//! chosen. The pager under the field turns its pages.
use super::*;
use crate::ui::{
    press::Look,
    widgets::{Grid, GridEvent},
};

/// Between a row's name and what stands at its right.
const VALUE_GAP_MM: f32 = 3.0;

pub(super) struct FieldRow {
    pub(super) label: String,
    /// A second, smaller line.
    pub(super) sub: String,
    /// At the right, in gray.
    pub(super) value: String,
}

pub(super) struct FieldRows {
    pub(super) rows: Vec<FieldRow>,
    pub(super) grid: Grid,
    /// Even one row fits where they are placed.
    fits: bool,
}

impl FieldRows {
    pub(super) fn new(rows: Vec<FieldRow>) -> Self {
        Self { grid: Grid::new(rows.len(), 1, 1), rows, fits: false }
    }

    pub(super) fn place(&mut self, rect: Rect, row_h: i32) {
        self.fits = rect.h >= row_h;
        self.grid.place_rows(rect, row_h);
    }

    pub(super) fn tapped(&mut self, g: &Gesture) -> Option<usize> {
        match self.grid.on_gesture(g) {
            Some(GridEvent::Tapped(i)) => Some(i),
            _ => None,
        }
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        if self.fits {
            self.grid.draw(cx, |cx, i, r| draw_row(cx, &self.rows[i], r));
        }
    }
}

fn draw_row(cx: &mut DrawCx, row: &FieldRow, r: Rect) {
    let t = cx.theme;
    cx.tap(r, Look::Inverted, r, 0);
    let mut text = r;
    if !row.value.is_empty() {
        let style = t.body.gray(INK2);
        let w = (cx.text.width(&row.value, style).ceil() as i32).min(r.w / 2);
        let (at, rest) = r.split_right(w);
        cx.line(&row.value, style, at, HAlign::Right);
        text.w = rest.w - t.mm(VALUE_GAP_MM);
    }
    let mut label = text;
    if !row.sub.is_empty() {
        let sub;
        (label, sub) = two_lines(t, text);
        cx.line(&row.sub, t.small.gray(INK2), sub, HAlign::Left);
    }
    cx.line(&row.label, t.body.gray(INK), label, HAlign::Left);
    cx.hline(r.bottom() - t.hairline / 2 - 1, r.x, r.right(), t.hairline, LINE);
}

/// Where a row's two lines go in `text`. Lower rows center the pair, which
/// would overlap otherwise.
fn two_lines(t: &Theme, text: Rect) -> (Rect, Rect) {
    if text.h >= t.mm(placing::TALL_ROW_MM) {
        let (top, bottom) = text.split_top(text.h / 2 + t.mm(0.4));
        return (top.moved(0, t.mm(1.2)), bottom.moved(0, -t.mm(1.0)));
    }
    let (label_h, sub_h) = ((t.body.size * 1.2) as i32, (t.small.size * 1.2) as i32);
    let top = text.y + (text.h - label_h - sub_h) / 2;
    (Rect::new(text.x, top, text.w, label_h), Rect::new(text.x, top + label_h, text.w, sub_h))
}
