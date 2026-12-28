//! The small pictures of setup and Gestures: a page of the device with what a
//! hand does on it, drawn in the units of the design and scaled to their place.

use crate::geom::Rect;
use crate::ui::theme::{INK, LINE, PAPER};
use crate::ui::widget::DrawCx;

/// A point in the picture's units.
pub(super) type At = (f32, f32);

/// The page of a picture, in its units: its size with the outline, the outline
/// and the radius of its corners.
pub(super) struct Page {
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) line: f32,
    pub(super) radius: f32,
}

/// The lines of text on a page: from `top`, one every `step`, `h` high and `w`
/// wide from `x`. The fourth and the eighth end a paragraph.
pub(super) struct Lines {
    pub(super) count: usize,
    pub(super) x: f32,
    pub(super) top: f32,
    pub(super) step: f32,
    pub(super) w: f32,
    pub(super) last: f32,
    pub(super) h: f32,
}

pub(super) struct Sketch<'a, 'b> {
    cx: &'a mut DrawCx<'b>,
    at: Rect,
    scale: f32,
}

impl<'a, 'b> Sketch<'a, 'b> {
    /// A picture as wide as `at`, `units` wide.
    pub(super) fn new(cx: &'a mut DrawCx<'b>, at: Rect, units: f32) -> Self {
        Self { cx, at, scale: at.w as f32 / units }
    }

    pub(super) fn px(&self, units: f32) -> f32 {
        units * self.scale
    }

    pub(super) fn rect(&self, (x, y): At, w: f32, h: f32) -> Rect {
        let (x0, y0) = (self.px(x).round() as i32, self.px(y).round() as i32);
        let (x1, y1) = (self.px(x + w).round() as i32, self.px(y + h).round() as i32);
        Rect::new(self.at.x + x0, self.at.y + y0, x1 - x0, y1 - y0)
    }

    fn point(&self, (x, y): At) -> At {
        (self.at.x as f32 + self.px(x), self.at.y as f32 + self.px(y))
    }

    pub(super) fn paper(&mut self, page: &Page) {
        let (rect, radius) = (self.rect((0.0, 0.0), page.w, page.h), self.px(page.radius));
        self.cx.canvas.fill_rounded_rect(rect, radius, PAPER);
    }

    /// The page's edge, over what is on it.
    pub(super) fn outline(&mut self, page: &Page) {
        let (rect, radius) = (self.rect((0.0, 0.0), page.w, page.h), self.px(page.radius));
        let line = self.px(page.line).round().max(1.0);
        self.cx.canvas.stroke_rounded_rect(rect, radius, line, INK);
    }

    pub(super) fn lines(&mut self, lines: &Lines) {
        for i in 0..lines.count {
            let w = if i % 4 == 3 { lines.last } else { lines.w };
            let rect = self.rect((lines.x, lines.top + i as f32 * lines.step), w, lines.h);
            self.cx.fill(Rect { h: rect.h.max(1), ..rect }, LINE);
        }
    }

    pub(super) fn fill(&mut self, at: At, w: f32, h: f32, gray: u8) {
        let rect = self.rect(at, w, h);
        self.cx.fill(rect, gray);
    }

    pub(super) fn tile(&mut self, at: At, w: f32, h: f32, radius: f32, gray: u8) {
        let (rect, radius) = (self.rect(at, w, h), self.px(radius));
        self.cx.canvas.fill_rounded_rect(rect, radius, gray);
    }

    pub(super) fn dot(&mut self, at: At, r: f32, gray: u8) {
        let (x, y) = self.point(at);
        let r = self.px(r);
        self.cx.canvas.fill_circle(x, y, r, gray);
    }

    /// A circle's line, its middle `r` from `at`.
    pub(super) fn ring(&mut self, at: At, r: f32, line: f32) {
        let (x, y) = self.point(at);
        let (r, line) = (self.px(r + line / 2.0), self.px(line).max(1.0));
        self.cx.canvas.stroke_circle(x, y, r, line, INK);
    }

    /// A line with round ends.
    fn stroke(&mut self, from: At, to: At, line: f32) {
        let ((x0, y0), (x1, y1)) = (self.point(from), self.point(to));
        let half = self.px(line).max(1.0) / 2.0;
        let length = (x1 - x0).hypot(y1 - y0).max(f32::EPSILON);
        let (dx, dy) = ((y1 - y0) / length * half, (x0 - x1) / length * half);
        let sides = [(x0 + dx, y0 + dy), (x1 + dx, y1 + dy), (x1 - dx, y1 - dy), (x0 - dx, y0 - dy)];
        self.cx.canvas.fill_polygon(&sides, INK);
        self.cx.canvas.fill_circle(x0, y0, half, INK);
        self.cx.canvas.fill_circle(x1, y1, half, INK);
    }

    /// An arrow up, down or across; its head reaches `head` back and aside.
    pub(super) fn arrow(&mut self, from: At, to: At, head: f32, line: f32) {
        self.stroke(from, to, line);
        let back = |a: f32, b: f32| if a == b { 0.0 } else { (a - b).signum() * head };
        let (dx, dy) = (back(from.0, to.0), back(from.1, to.1));
        for side in [head, -head] {
            let end = if dx == 0.0 { (to.0 + side, to.1 + dy) } else { (to.0 + dx, to.1 + side) };
            self.stroke(end, to, line);
        }
    }
}
