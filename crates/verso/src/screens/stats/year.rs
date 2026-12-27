//! Reading Stats' Year: its hours, a square a day in a row a month, and the
//! books finished.

use super::covers::Covers;
use super::page::{Hit, View, draw_total, is_wide, px, spaces, stacked_total_h, total_h};
use super::shelf::{Named, draw_cover};
use super::words::{days, pages};
use crate::clock::{civil_from_days, days_from_civil};
use crate::geom::Rect;
use crate::gfx::{HAlign, Weight};
use crate::screens::format::short_month;
use crate::stats::Day;
use crate::stats::aggregate::{Period, Span, shade};
use crate::ui::theme::{BAR, INK, INK_FILL, INK_OFF, INK_SOFT, LINE, PAPER, Theme};
use crate::ui::widget::DrawCx;

/// Covers in the row of books finished.
const SHOWN: usize = 5;

pub struct Layout {
    pub total: Rect,
    /// The twelve rows of days, right under each other.
    pub months: Rect,
    /// Beside them, their names.
    names_w: i32,
    pub legend: Rect,
    /// The line that says how many books were finished.
    finished: Rect,
    covers: Rect,
}

impl Layout {
    pub fn new(t: &Theme, body: Rect) -> Self {
        let (row, total) = (t.text.row_title.line, total_h(t));
        let names_w = px(t, 84);
        if is_wide(body) {
            // Turned: the days at the left, the hours and the books beside
            // them, which leaves the squares their size.
            let gap = t.mm(4.0);
            let (left, right) = body.split_left((body.w - gap) * 58 / 100);
            let right = Rect::new(right.x + gap, right.y, right.w - gap, right.h);
            let months_h = (left.h - px(t, 8) - px(t, 60)).min(px(t, 46) * 12);
            let months = Rect::new(left.x, left.y + px(t, 8), left.w, months_h / 12 * 12);
            let legend = Rect::new(left.x, months.bottom() + px(t, 10), left.w, px(t, 40));
            let top = Rect::new(right.x, right.y, right.w, stacked_total_h(t));
            let finished = Rect::new(right.x, top.bottom() + px(t, 24), right.w, row);
            let covers_y = finished.bottom() + px(t, 12);
            let covers = Rect::new(right.x, covers_y, right.w, (body.bottom() - px(t, 20) - covers_y).min(px(t, 264)));
            return Self { total: top, months, names_w, legend, finished, covers };
        }
        let days_h = px(t, 46) * 12;
        let left = body.h - total - days_h - row - px(t, 264);
        let [above, before_days, before_finished, before_covers, below] = spaces(t, [26, 45, 48, 15, 40], left);
        let top = Rect::new(body.x, body.y + above, body.w, total);
        let months = Rect::new(body.x, top.bottom() + before_days, body.w, days_h);
        let line = Rect::new(body.x, months.bottom() + before_finished, body.w, row);
        let covers_y = line.bottom() + before_covers;
        let covers = Rect::new(body.x, covers_y, body.w, (body.bottom() - below - covers_y).min(px(t, 264)));
        Self { total: top, months, names_w, legend: line, finished: line, covers }
    }

    pub fn month(&self, month: usize) -> Rect {
        let h = self.months.h / 12;
        Rect::new(self.months.x, self.months.y + month as i32 * h, self.months.w, h)
    }

    fn square(&self, month: usize, day: usize, t: &Theme) -> Rect {
        let row = self.month(month);
        let x = row.x + self.names_w;
        let (w, h) = (px(t, 29), px(t, 35).min(row.h - px(t, 6)));
        let step = (row.right() - x - w) as f32 / 30.0;
        Rect::new(x + (day as f32 * step).round() as i32, row.y + (row.h - h) / 2, w.min(step as i32 - 1), h)
    }

    fn cover(&self, i: usize, t: &Theme) -> Rect {
        let gap = t.sizes.gap;
        let w = (self.covers.h * 2 / 3).min((self.covers.w - gap * (SHOWN as i32 - 1)) / SHOWN as i32);
        let step = (self.covers.w - w) / (SHOWN as i32 - 1);
        Rect::new(self.covers.x + i as i32 * step, self.covers.y, w, w * 3 / 2)
    }
}

/// The twelve months of `year`, by their first days.
fn months(year: Period) -> impl Iterator<Item = Day> {
    let y = year.first.year();
    (1..=12).map(move |m| Day(days_from_civil(y, m, 1)))
}

/// The months up to this one, back to the first one with anything to open,
/// and the books finished. A row is lower than a finger, so a tap just above
/// the first of them or just below the last still opens it.
pub fn targets(t: &Theme, v: &View, year: Period) -> Vec<(Rect, Hit)> {
    let l = Layout::new(t, v.body);
    let open = |m: &(usize, Day)| v.history.reaches(v.history.around(Span::Month, m.1));
    let rows: Vec<_> = months(year).enumerate().filter(open).map(|(i, m)| (l.month(i), Hit::Month(m))).collect();
    let mut hits = rows.clone();
    let books = v.history.finished_in(year);
    let shown = if books.len() > SHOWN { SHOWN - 1 } else { books.len() };
    hits.extend(books.iter().take(shown).enumerate().map(|(i, b)| (l.cover(i, t), Hit::Book(b.id.clone()))));
    if books.len() > SHOWN {
        hits.push((l.cover(SHOWN - 1, t), Hit::Finished));
    }
    // After the rows and covers, which come first where they overlap.
    for (row, hit) in rows.first().into_iter().chain(rows.last()) {
        hits.push((row.inset_xy(0, -(t.target - row.h).max(0) / 2), hit.clone()));
    }
    hits
}

pub fn draw(cx: &mut DrawCx, v: &View, covers: &mut Covers, year: Period) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let l = Layout::new(t, v.body);
    let sum = v.history.summary(year);
    draw_total(cx, l.total, sum.totals.secs, [&days(sum.days_read, l10n), &pages(sum.totals.pages, l10n)]);
    let today = v.history.today();
    for (i, first) in months(year).enumerate() {
        let current = v.history.around(Span::Month, first);
        let mut style = t.text.status;
        let this = current.contains(today);
        if this {
            style.style = style.style.weight(Weight::SemiBold);
        }
        let row = l.month(i);
        let name = Rect { w: l.names_w, ..row };
        let month = civil_from_days(first.0).1;
        cx.label(&short_month(month, l10n), style, if this { INK } else { INK_SOFT }, name, HAlign::Left);
        for (d, day) in (first.0..=current.last.0).enumerate() {
            let day = Day(day);
            let square = l.square(i, d, t);
            if day > today {
                empty_square(cx, square, LINE);
            } else {
                draw_shade(cx, square, shade(&v.history.totals_on(day), v.goal));
            }
        }
    }
    draw_legend(cx, l.legend);
    draw_finished(cx, v, covers, &l, year);
}

/// A day's square: white with an outline, or one of three grays.
fn draw_shade(cx: &mut DrawCx, square: Rect, shade: u8) {
    let gray = match shade {
        0 => return empty_square(cx, square, INK_OFF),
        1 => BAR,
        2 => INK_OFF,
        _ => INK_FILL,
    };
    cx.canvas.fill_rounded_rect(square, px(cx.theme, 6) as f32, gray);
}

fn empty_square(cx: &mut DrawCx, square: Rect, outline: u8) {
    let (radius, line) = (px(cx.theme, 6) as f32, cx.theme.sizes.divider as f32);
    cx.canvas.fill_rounded_rect(square, radius, PAPER);
    cx.canvas.stroke_rounded_rect(square, radius, line, outline);
}

/// `Less ▢▢▢▢ More`, at the right of its line.
fn draw_legend(cx: &mut DrawCx, line: Rect) {
    let t = cx.theme;
    let (gap, w, h) = (px(t, 10), px(t, 30), px(t, 34));
    let style = t.text.status;
    let more = cx.l10n.t("stats-legend-more");
    let mut x = line.right() - cx.text.width(&more, style.style).ceil() as i32;
    cx.label(&more, style, INK_SOFT, Rect::new(x, line.y, line.right() - x, line.h), HAlign::Left);
    for shade in (0..4).rev() {
        x -= gap + w;
        draw_shade(cx, Rect::new(x, line.y + (line.h - h) / 2, w, h), shade);
    }
    let less = Rect::new(line.x, line.y, x - gap - line.x, line.h);
    cx.label(&cx.l10n.t("stats-legend-less"), style, INK_SOFT, less, HAlign::Right);
}

fn draw_finished(cx: &mut DrawCx, v: &View, covers: &mut Covers, l: &Layout, year: Period) {
    let t = cx.theme;
    let books = v.history.finished_in(year);
    if books.is_empty() {
        return;
    }
    let count = cx.l10n.count("stats-year-finished", books.len());
    cx.label(&count, t.text.row_title, INK, l.finished, HAlign::Left);
    let more = books.len() > SHOWN;
    for (i, book) in books.iter().take(if more { SHOWN - 1 } else { SHOWN }).enumerate() {
        let named = Named { id: &book.id, title: &book.title, authors: &book.authors };
        let rect = l.cover(i, t);
        draw_cover(cx, v.shelf, covers, named, rect);
        if v.book == Some(book.id.as_str()) {
            super::month::ring(cx, rect);
        }
    }
    if more {
        let tile = l.cover(SHOWN - 1, t);
        cx.canvas.fill_rounded_rect(tile, t.sizes.radius_tile as f32, BAR);
        cx.label(&format!("+{}", books.len() - (SHOWN - 1)), t.text.page_title, INK, tile, HAlign::Center);
    }
}
