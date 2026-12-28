//! Reading Stats' All time: the hours, a bar a year, the days of the week and
//! parts of the day read most, and four numbers.

use super::page::{Hit, View, draw_total, is_wide, px, spaces, stacked_total_h, total_h};
use super::words::{clock_duration, duration, habit, hours, month_and_year, pages, part_name, short_weekday};
use crate::clock::days_from_civil;
use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Weight};
use crate::i18n::L10n;
use crate::stats::Day;
use crate::stats::aggregate::{DayPart, Habit, Span, YearLine, Years, busiest, mins};
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, LINE, PAPER, Theme};
use crate::ui::widget::DrawCx;

/// The spaces of the design's page, of its 1222 px, that shrink to a screen.
const TOP: i32 = 26;
const AFTER_TOTAL: i32 = 38;
const YEAR_STEP: i32 = 74;
const DOT_STEP: i32 = 112;
const NUMBERS: i32 = 104;

pub struct Layout {
    pub total: Rect,
    /// One a year.
    pub years: Vec<Rect>,
    /// The thin lines between the parts; none beside each other when turned.
    lines: Vec<i32>,
    pub title: Rect,
    /// What is read most: at the end of the title's line, or under it.
    pub habit: Rect,
    /// The four parts of the day; each row's dots are in its middle.
    parts: Vec<Rect>,
    names_w: i32,
    weekdays: Rect,
    pub numbers: Vec<Rect>,
}

impl Layout {
    pub fn new(t: &Theme, body: Rect, years: usize) -> Self {
        let years_n = years.max(1) as i32;
        let (row, small) = (t.text.row_title.line, t.text.detail.line);
        let names_w = px(t, 182);
        if is_wide(body) {
            // The dots at the left, the numbers beside them.
            let gap = t.mm(5.0);
            let (left, right) = body.split_left((body.w - gap) / 2);
            let right = Rect::new(right.x + gap, right.y, right.w - gap, right.h);
            let total = Rect::new(right.x, right.y, right.w, stacked_total_h(t));
            let numbers_h = numbers_h(t).max(px(t, NUMBERS));
            let two = 2 * numbers_h + px(t, 16);
            let years_y = total.bottom() + px(t, 16);
            let room = right.bottom() - px(t, 16) - two - px(t, 16) - years_y;
            let step = (room / years_n).clamp(1, px(t, YEAR_STEP));
            let years = (0..years_n).map(|i| Rect::new(right.x, years_y + i * step, right.w, step)).collect();
            let grid = Rect::new(right.x, right.bottom() - px(t, 16) - two, right.w, two);
            let numbers = [0, numbers_h + px(t, 16)]
                .into_iter()
                .flat_map(|y| number_columns(t, Rect::new(grid.x, grid.y + y, grid.w, numbers_h), 2));
            let title = Rect::new(left.x, left.y + px(t, 8), left.w, row);
            let habit = Rect::new(left.x, title.bottom(), left.w, small);
            let rest = left.bottom() - px(t, 16) - small - habit.bottom();
            let step = (rest / 4).min(px(t, DOT_STEP));
            let parts = (0..4).map(|i| Rect::new(left.x, habit.bottom() + i * step, left.w, step)).collect::<Vec<_>>();
            let weekdays = Rect::new(left.x, habit.bottom() + 4 * step, left.w, small);
            let numbers = numbers.collect();
            return Self { total, years, lines: vec![], title, habit, parts, names_w, weekdays, numbers };
        }
        // Of the design's height: what is fixed, and what gives way, first
        // the spaces and then the dots.
        let numbers_h = numbers_h(t).max(px(t, NUMBERS));
        let fixed = total_h(t) + years_n * px(t, YEAR_STEP) + row + small + numbers_h;
        let dots = px(t, DOT_STEP);
        let design = [TOP, AFTER_TOTAL, 32, 26, 13, 8, 33, 52, 50];
        let [top, after_total, years_end, before_title, after_title, before_days, days_end, before_numbers, _] =
            spaces(t, design, body.h - fixed - 4 * dots);
        let used = [top, after_total, years_end, before_title, after_title, before_days, days_end, before_numbers];
        let dots = ((body.h - fixed - used.iter().sum::<i32>() - px(t, 10)) / 4).min(dots);
        let total = Rect::new(body.x, body.y + top, body.w, total_h(t));
        let years_y = total.bottom() + after_total;
        let step = px(t, YEAR_STEP);
        let years: Vec<_> = (0..years_n).map(|i| Rect::new(body.x, years_y + i * step, body.w, step)).collect();
        let first_line = years_y + years_n * step + years_end;
        let title = Rect::new(body.x, first_line + before_title, body.w, row);
        let dots_y = title.bottom() + after_title;
        let parts: Vec<_> = (0..4).map(|i| Rect::new(body.x, dots_y + i * dots, body.w, dots)).collect();
        let weekdays = Rect::new(body.x, dots_y + 4 * dots + before_days, body.w, small);
        let second_line = weekdays.bottom() + days_end;
        let numbers = number_columns(t, Rect::new(body.x, second_line + before_numbers, body.w, numbers_h), 4);
        Self {
            total,
            years,
            lines: vec![first_line, second_line],
            title,
            habit: title,
            parts,
            names_w,
            weekdays,
            numbers,
        }
    }

    /// The middle of a dot.
    fn dot(&self, part: usize, weekday: usize) -> Point {
        let row = self.parts[part];
        let step = (row.w - self.names_w) / 7;
        Point::new(row.x + self.names_w + step * weekday as i32 + step / 2, row.center().y)
    }

    /// The biggest dot there is room for.
    fn dot_max(&self, t: &Theme) -> i32 {
        let step = (self.parts[0].w - self.names_w) / 7;
        px(t, 107).min(self.parts[0].h - px(t, 2)).min(step - px(t, 6)).max(1)
    }
}

/// A large number over what it is.
fn numbers_h(t: &Theme) -> i32 {
    t.text.page_title.line + t.text.detail.line
}

/// From the thin line before a number to the number.
fn number_pad(t: &Theme) -> i32 {
    px(t, 28) + t.sizes.divider
}

/// Columns with the same room for text: all but the first start with a line.
fn number_columns(t: &Theme, row: Rect, n: i32) -> Vec<Rect> {
    let pad = number_pad(t);
    let w = (row.w - pad * (n - 1)) / n;
    let cell =
        |i: i32| if i == 0 { Rect { w, ..row } } else { Rect::new(row.x + i * (w + pad) - pad, row.y, w + pad, row.h) };
    (0..n).map(cell).collect()
}

/// What was read while the clock was ahead of today has its bar but doesn't
/// open: no page goes past today.
pub fn targets(t: &Theme, v: &View) -> Vec<(Rect, Hit)> {
    let this = v.history.today().year();
    let years = v.history.year_lines();
    let l = Layout::new(t, v.body, years.len());
    let opens = |line: &YearLine| match line.years {
        Years::One(year) => Some(year).filter(|&year| year <= this),
        Years::Before(year) => Some(year - 1),
        Years::After(_) => None,
    };
    let hit = |(&rect, line)| Some((rect, Hit::Year(Day(days_from_civil(opens(line)?, 1, 1)))));
    l.years.iter().zip(&years).filter_map(hit).collect()
}

pub fn draw(cx: &mut DrawCx, v: &View) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let years = v.history.year_lines();
    let l = Layout::new(t, v.body, years.len());
    let sum = v.history.summary(v.history.period(Span::AllTime));
    let since = v.history.first_read().map(|d| month_and_year(d, l10n));
    let since = since.map_or(String::new(), |m| l10n.fmt("stats-since", &[("month", m.into())]));
    draw_total(cx, l.total, sum.totals.secs, [&pages(sum.totals.pages, l10n), &since]);
    draw_years(cx, &l, &years);
    for &y in &l.lines {
        cx.fill(Rect::new(v.body.x, y, v.body.w, t.sizes.divider), LINE);
    }
    draw_habit(cx, &l, &v.history.habit());
    draw_numbers(cx, v, &l);
}

fn year_name(years: Years, l10n: L10n) -> String {
    let around = |key, year: i32| l10n.fmt(key, &[("year", year.to_string().into())]);
    match years {
        Years::One(year) => year.to_string(),
        Years::Before(year) => around("stats-before-year", year),
        Years::After(year) => around("stats-after-year", year),
    }
}

fn draw_years(cx: &mut DrawCx, l: &Layout, years: &[YearLine]) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let style = t.text.row_title;
    let names: Vec<String> = years.iter().map(|y| year_name(y.years, l10n)).collect();
    let amounts: Vec<String> = years.iter().map(|y| hours(y.secs, l10n)).collect();
    let mut widest =
        |texts: &[String]| texts.iter().map(|n| cx.text.width(n, style.style).ceil() as i32).max().unwrap_or(0);
    let gap = px(t, 24);
    let name_w = (widest(&names) + gap).max(px(t, 122));
    let amount_w = (widest(&amounts) + gap).max(px(t, 168));
    let most = years.iter().map(|y| y.secs).max().unwrap_or(0).max(1);
    for ((row, year), (name, amount)) in l.years.iter().zip(years).zip(names.iter().zip(&amounts)) {
        cx.label(name, style, INK, *row, HAlign::Left);
        cx.label(amount, style, INK, *row, HAlign::Right);
        let room = (row.w - name_w - amount_w).max(0);
        let w = (room as u64 * year.secs / most) as i32;
        let h = px(t, 42).min(row.h - px(t, 8));
        let bar =
            Rect::new(row.x + name_w, row.y + (row.h - h) / 2, w.max(if year.secs > 0 { px(t, 4) } else { 0 }), h);
        draw_bar(cx, bar, px(t, 12), INK_FILL);
    }
}

/// A bar from the left, round at its end.
pub fn draw_bar(cx: &mut DrawCx, bar: Rect, radius: i32, gray: u8) {
    if bar.w <= 0 || bar.h <= 0 {
        return;
    }
    let radius = radius.min(bar.w / 2).min(bar.h / 2);
    cx.canvas.fill_rounded_rect(bar, radius as f32, gray);
    cx.fill(Rect { w: bar.w - radius, ..bar }, gray);
}

/// The width of a dot whose area is `secs` of the `most`.
fn dot_d(secs: u64, most: u64, max: i32, min: i32) -> i32 {
    if secs == 0 {
        return 0;
    }
    ((secs as f64 / most.max(1) as f64).sqrt() * f64::from(max)).round().max(f64::from(min)) as i32
}

fn draw_habit(cx: &mut DrawCx, l: &Layout, read: &Habit) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let title = l10n.t("stats-when-title");
    cx.label(&title, t.text.row_title, INK, l.title, HAlign::Left);
    if let Some((weekday, part)) = busiest(read) {
        let under = l.habit.y > l.title.y;
        let left = cx.text.width(&title, t.text.row_title.style).ceil() as i32 + px(t, 24);
        let room = if under { l.habit } else { l.title.split_right((l.title.w - left).max(0)).0 };
        let align = if under { HAlign::Left } else { HAlign::Right };
        cx.label(&habit(weekday, part, l10n), t.text.detail, INK_SOFT, room, align);
    }
    let most = read.iter().flatten().copied().max().unwrap_or(0);
    let max = l.dot_max(t);
    let mut inside = t.text.detail;
    inside.style = inside.style.weight(Weight::SemiBold);
    for (part, row) in DayPart::ALL.into_iter().zip(&l.parts) {
        cx.label(&part_name(part, l10n), t.text.author, INK, Rect { w: l.names_w, ..*row }, HAlign::Left);
        for (weekday, &secs) in read[part as usize].iter().enumerate() {
            let d = dot_d(secs, most, max, px(t, 18));
            let dot = Rect::centered(l.dot(part as usize, weekday), d, d);
            cx.canvas.fill_rounded_rect(dot, d as f32 / 2.0, INK_FILL);
            let hours = (mins(secs) + 30) / 60;
            let count = l10n.fmt("stats-short-hours", &[("hours", hours.into())]);
            if mins(secs) >= 30 && d >= px(t, 60) && cx.text.width(&count, inside.style) <= d as f32 * 0.8 {
                cx.label(&count, inside, PAPER, dot, HAlign::Center);
            }
        }
    }
    for i in 0..7 {
        let x = l.dot(0, i).x;
        let step = (l.weekdays.w - l.names_w) / 7;
        let name = Rect::new(x - step / 2, l.weekdays.y, step, l.weekdays.h);
        cx.label(&short_weekday(i, l10n), t.text.detail, INK_SOFT, name, HAlign::Center);
    }
}

/// The average day read, the longest one, the most days in a row and the
/// books finished, each with what it is.
fn numbers(v: &View, l10n: L10n) -> [(String, String); 4] {
    let sum = v.history.summary(v.history.period(Span::AllTime));
    let streak = v.history.streaks(v.goal).longest;
    let longest = clock_duration(v.history.longest_day_secs(), l10n);
    [
        (duration_short(sum.secs_per_reading_day(), l10n), l10n.t("stats-per-day").into_owned()),
        (longest, l10n.t("stats-longest-day").into_owned()),
        (streak.to_string(), l10n.count("stats-most-in-a-row", streak as usize)),
        (sum.books_finished.to_string(), l10n.count("stats-books-finished", sum.books_finished as usize)),
    ]
}

/// `47 min` or `1 h 12`.
fn duration_short(secs: u64, l10n: L10n) -> String {
    if mins(secs) < 60 { duration(secs, l10n) } else { clock_duration(secs, l10n) }
}

fn draw_numbers(cx: &mut DrawCx, v: &View, l: &Layout) {
    let t = cx.theme;
    let (large, small) = (t.text.page_title, t.text.detail);
    for ((number, what), cell) in numbers(v, cx.l10n).into_iter().zip(&l.numbers) {
        let starts_row = cell.x == l.numbers[0].x;
        let text = if starts_row { *cell } else { cell.split_right((cell.w - number_pad(t)).max(0)).0 };
        if !starts_row {
            cx.fill(Rect { w: t.sizes.divider, ..*cell }, LINE);
        }
        let free = (text.h - large.line - small.line).max(0);
        let top = Rect::new(text.x, text.y + free / 2, text.w, large.line);
        cx.label(&number, large, INK, top, HAlign::Left);
        cx.label(&what, small, INK_SOFT, Rect::new(text.x, top.bottom(), text.w, small.line), HAlign::Left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::fit::SCREENS;

    #[test]
    fn a_dots_area_is_its_time() {
        assert_eq!(dot_d(100, 100, 100, 18), 100);
        assert_eq!(dot_d(25, 100, 100, 18), 50);
        assert_eq!(dot_d(1, 1_000, 100, 18), 18, "one that can be seen");
        assert_eq!(dot_d(0, 100, 100, 18), 0);
    }

    #[test]
    fn one_to_three_years_fit_every_screen() {
        for (w, h, dpi) in SCREENS {
            let t = Theme::for_dpi(dpi);
            let top = t.sizes.title_y + t.target;
            let margin = t.sizes.margin_page;
            let body = Rect::new(margin, top, w - 2 * margin, h - t.sizes.nav_bar_h - t.target - top);
            for years in 1..=3 {
                let l = Layout::new(&t, body, years);
                let what = format!("{years} years at {w}×{h}");
                for r in l.years.iter().chain(&l.parts).chain(&l.numbers).chain([&l.total, &l.title, &l.weekdays]) {
                    assert!(body.contains_rect(r), "{what}: {r:?} in {body:?}");
                }
                assert!(l.dot_max(&t) >= px(&t, 60), "{what}: hours fit a dot of {}", l.dot_max(&t));
                assert!(l.years[0].h >= t.text.row_title.line, "{what}");
            }
        }
    }
}
