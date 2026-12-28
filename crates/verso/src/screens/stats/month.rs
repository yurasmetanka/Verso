//! Reading Stats' Month: its time and days read, and a calendar whose days
//! show the covers of the books read, with the day's number in the corner,
//! white on black once the goal was met.

use super::covers::Covers;
use super::page::{Hit, View, beside_chart, is_wide, px, spaces};
use super::shelf::{Named, draw_cover};
use super::words::{days, duration, short_weekday};
use crate::clock::civil_from_days;
use crate::geom::Rect;
use crate::gfx::{Corner, HAlign};
use crate::i18n::L10n;
use crate::screens::books::cover_outline;
use crate::stats::Day;
use crate::stats::aggregate::{Period, shade};
use crate::ui::theme::{INK, INK_FILL, INK_OFF, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;

pub struct Layout {
    /// The time read, and the days: at the end of its line, or under it beside
    /// the calendar.
    time: Rect,
    days: Rect,
    weekdays: Rect,
    /// The first cell of the first row.
    first: Rect,
    step_x: i32,
    step_y: i32,
}

impl Layout {
    pub fn new(t: &Theme, body: Rect, rows: usize) -> Self {
        let (row, small) = (t.text.row_title.line, t.text.author.line);
        if is_wide(body) {
            let (left, right) = beside_chart(t, body);
            let weekdays = Rect::new(left.x, left.y + px(t, 16), left.w, t.text.status.line);
            let time = Rect { y: weekdays.y, h: row, ..right };
            let days = Rect { y: time.bottom(), h: small, ..right };
            let below = px(t, 20);
            return Self::cells(t, left, (time, days), weekdays, (px(t, 14), below), rows);
        }
        let labels = row + t.text.status.line;
        // Five weeks at their full height come before the spaces.
        let left = body.h - labels - 5 * px(t, 212);
        let [above, before_days, before_cells, below] = spaces(t, [16, 28, 14, 20], left);
        let line = Rect::new(body.x, body.y + above, body.w, row);
        let weekdays = Rect::new(body.x, line.bottom() + before_days, body.w, t.text.status.line);
        Self::cells(t, body, (line, line), weekdays, (before_cells, below), rows)
    }

    /// The calendar under `weekdays`, down to the end of `body`.
    fn cells(
        t: &Theme,
        body: Rect,
        (time, days): (Rect, Rect),
        weekdays: Rect,
        (above, below): (i32, i32),
        rows: usize,
    ) -> Self {
        let top = weekdays.bottom() + above;
        let rows = rows.max(1) as i32;
        // Six weeks and a low screen get lower cells; the space between two
        // of them stays.
        let step_y = ((body.bottom() - below - top) / rows).min(px(t, 212));
        let inset = px(t, 9);
        let cell_w = px(t, 134);
        let h = step_y - t.sizes.gap;
        // Turned, a cell is no wider than a cover is for its height.
        let w = cell_w.max((body.w - 2 * inset) / 7 - px(t, 30)).min((h * 5 / 6).max(cell_w));
        // Never touching the next one, on a narrow screen.
        let w = w.min((body.w - 2 * inset - 6 * t.sizes.gap) / 7);
        let step_x = (body.w - 2 * inset - w) / 6;
        Self { time, days, weekdays, first: Rect::new(body.x + inset, top, w, h), step_x, step_y }
    }

    fn cell(&self, i: usize) -> Rect {
        let (row, column) = ((i / 7) as i32, (i % 7) as i32);
        self.first.moved(column * self.step_x, row * self.step_y)
    }

    fn weekday(&self, i: usize) -> Rect {
        let cell = self.cell(i);
        Rect::new(cell.center().x - self.step_x / 2, self.weekdays.y, self.step_x, self.weekdays.h)
    }
}

/// Days with reading, by their cell.
pub fn targets(t: &Theme, v: &View, month: Period) -> Vec<(Rect, Hit)> {
    let calendar = v.history.calendar(month);
    let l = Layout::new(t, v.body, calendar.rows());
    let days = calendar.days.iter().enumerate().filter(|(_, (_, read))| read.secs > 0);
    days.map(|(i, (day, _))| (l.cell(calendar.lead + i), Hit::Day(*day))).collect()
}

/// `22 days, 8 in a row`: the days in a row only for this month, from two.
fn days_line(v: &View, month: Period, l10n: L10n) -> String {
    let read = v.history.summary(month).days_read;
    let row = v.history.streaks(v.goal).current;
    if month.contains(v.history.today()) && row > 1 && read > 0 {
        l10n.fmt("stats-month-line", &[("days", days(read, l10n).into()), ("streak", row.into())])
    } else {
        days(read, l10n)
    }
}

pub fn draw(cx: &mut DrawCx, v: &View, covers: &mut Covers, month: Period) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let calendar = v.history.calendar(month);
    let l = Layout::new(t, v.body, calendar.rows());
    let time = duration(v.history.summary(month).totals.secs, l10n);
    let read = days_line(v, month, l10n);
    let read_w = cx.text.width(&read, t.text.author.style).ceil() as i32;
    let (room, align) = match l.time == l.days {
        true => ((l.time.w - read_w - t.mm(2.7)).max(0), HAlign::Right),
        false => (l.time.w, HAlign::Left),
    };
    cx.label(&time, t.text.row_title, INK, Rect { w: room, ..l.time }, HAlign::Left);
    cx.label(&read, t.text.author, INK_SOFT, l.days, align);
    for i in 0..7 {
        cx.label(&short_weekday(i, l10n), t.text.status, INK_SOFT, l.weekday(i), HAlign::Center);
    }
    for (i, (day, read)) in calendar.days.iter().enumerate() {
        let cell = l.cell(calendar.lead + i);
        if read.secs == 0 {
            let ink = if *day > v.history.today() { INK_OFF } else { INK_SOFT };
            let mut style = t.text.row_title;
            style.style = style.style.weight(crate::gfx::Weight::Regular);
            cx.label(&number(*day), style, ink, cell, HAlign::Center);
        } else {
            draw_day(cx, v, covers, *day, cell);
            draw_number(cx, &number(*day), shade(read, v.goal) >= 2, cell);
        }
        // Today's ring goes to the day whose panel is open.
        if v.day.unwrap_or(v.history.today()) == *day {
            ring(cx, cell);
        }
    }
}

fn number(day: Day) -> String {
    civil_from_days(day.0).2.to_string()
}

/// A square ring a little away from `rect`.
pub fn ring(cx: &mut DrawCx, rect: Rect) {
    let t = cx.theme;
    let (w, away) = (t.sizes.ring, px(t, 4));
    let out = rect.inset(-(w + away));
    for side in [
        Rect { h: w, ..out },
        Rect { y: out.bottom() - w, h: w, ..out },
        Rect { w, ..out },
        Rect { x: out.right() - w, w, ..out },
    ] {
        cx.fill(side, INK);
    }
}

/// The two books most read that day, one over the other by their time.
fn draw_day(cx: &mut DrawCx, v: &View, covers: &mut Covers, day: Day, cell: Rect) {
    let t = cx.theme;
    let books = v.history.books_read(day, day);
    let (gap, least) = (px(t, 4), px(t, 40));
    let secs: Vec<u64> = books.iter().take(2).map(|b| b.totals.secs).collect();
    let parts = match secs[..] {
        [first, second] => {
            let (top, rest) = cell.split_top(split(cell.h - gap, first, second, least));
            vec![top, Rect::new(rest.x, rest.y + gap, rest.w, rest.h - gap)]
        }
        _ => vec![cell],
    };
    for (book, part) in books.iter().zip(parts) {
        let authors = v.history.book(book.id).map_or("", |b| b.authors.as_str());
        draw_cover(cx, v.shelf, covers, Named { id: book.id, title: book.title, authors }, part);
    }
}

/// How much of `h` the book most read gets, leaving the other `least`.
fn split(h: i32, first: u64, second: u64, least: i32) -> i32 {
    let share = (first * h as u64 / (first + second).max(1)) as i32;
    share.min(h - least).max(h / 2)
}

/// The day's number on a tab in the cell's corner.
fn draw_number(cx: &mut DrawCx, number: &str, met: bool, cell: Rect) {
    let t = cx.theme;
    let mut style = t.text.status;
    style.style = style.style.weight(crate::gfx::Weight::SemiBold);
    let w = (cx.text.width(number, style.style).ceil() as i32 + 2 * px(t, 9)).max(px(t, 50));
    let tab = Rect::new(cell.x, cell.y, w, px(t, 42).max(style.line));
    let radius = px(t, 14);
    let outline = cover_outline(t);
    cx.canvas.fill_rect_round_corner(tab, Corner::BottomRight, radius, INK_FILL);
    if !met {
        let inner = Rect::new(tab.x + outline, tab.y + outline, tab.w - 2 * outline, tab.h - 2 * outline);
        cx.canvas.fill_rect_round_corner(inner, Corner::BottomRight, radius - outline, PAPER);
    }
    cx.label(number, style, if met { PAPER } else { INK }, tab, HAlign::Center);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::aggregate::{History, Span};
    use crate::ui::fit::SCREENS;

    #[test]
    fn two_books_share_a_day_and_the_smaller_one_can_be_seen() {
        assert_eq!(split(196, 60, 40, 40), 117);
        assert_eq!(split(196, 99, 1, 40), 156);
        assert_eq!(split(70, 1, 1, 40), 35, "a low cell is halved");
    }

    #[test]
    fn four_to_six_weeks_fit_every_screen() {
        for (w, h, dpi) in SCREENS {
            let t = Theme::for_dpi(dpi);
            let body = Rect::new(0, 0, w, h).inset_xy(t.sizes.margin_page, 0);
            let top = t.sizes.title_y + t.target;
            let body = Rect::new(body.x, top, body.w, h - t.sizes.nav_bar_h - t.target - top);
            for rows in 4..=6usize {
                let l = Layout::new(&t, body, rows);
                let what = format!("{rows} weeks at {w}×{h}: {:?}", l.first);
                assert!(l.cell(rows * 7 - 1).bottom() <= body.bottom(), "{what}");
                assert!(l.step_y - l.first.h >= t.sizes.gap && l.step_x - l.first.w >= t.sizes.gap, "{what}");
                assert!(l.first.h >= px(&t, 60), "{what}");
                assert!(l.cell(6).right() <= body.right(), "{what}");
            }
        }
        // February 2027 has four weeks, August 2026 six.
        let rows = |text: &str| {
            let day = |text| Day::parse(text).unwrap();
            let history = History::new(vec![], Default::default(), Some(day("2026-12-01")));
            history.calendar(history.around(Span::Month, day(text))).rows()
        };
        assert_eq!([rows("2027-02-01"), rows("2026-08-01")], [4, 6]);
    }
}
