//! What must show whole in every language, for `screens/fit_tests.rs`: names,
//! titles and labels beside something they can't push away. Book titles,
//! authors and the week's sentence may be cut, and have their own rules.

use super::*;
use crate::gfx::Weight;
use crate::stats::aggregate::DayPart;
use crate::store::GoalKind;
use crate::ui::fit::Parts;
use crate::ui::theme::LineStyle;
use crate::ui::widgets::tile::stacked_style;

/// Lines of text and the room each has.
struct Lines<'a> {
    text: &'a mut TextRenderer,
    screen: Rect,
    parts: Vec<Parts>,
}

impl Lines<'_> {
    fn add(&mut self, name: &'static str, text: &str, style: LineStyle, room: i32) {
        let needed = self.text.width(text, style.style).ceil() as i32;
        let line = Rect::new(self.screen.x, self.screen.y, room, style.line);
        self.parts.push(Parts::new(name, self.screen, []).title(line, needed));
    }
}

fn bold(style: LineStyle) -> LineStyle {
    LineStyle { style: style.style.weight(Weight::SemiBold), ..style }
}

pub(in crate::screens) fn fit_samples(t: &Theme, screen: Rect, text: &mut TextRenderer, l10n: L10n) -> Vec<Parts> {
    let mut s = sample(t, screen, l10n);
    let mut lines = Lines { text, screen, parts: Vec::new() };
    header(&mut lines, &mut s, t, l10n);
    pages(&mut lines, &s, t, l10n);
    all_time(&mut lines, &s, t, l10n);
    panels(&mut lines, t, l10n);
    lines.parts
}

fn header(lines: &mut Lines, s: &mut StatsScreen, t: &Theme, l10n: L10n) {
    let w = s.tabs.tab_rect(Tab::Week).w;
    let style = super::super::tabs::name_style(lines.text, w, t, l10n);
    for tab in Tab::ALL {
        lines.add("Stats tab", &tab.name(l10n), style, w);
    }
    // Every week there can be, with a February of 28 and of 29 days, and a year
    // for Month and Year.
    let week = |d| Period { span: Span::Week, first: Day(d), last: Day(d + 6) };
    let days = crate::clock::days_from_civil(2027, 1, 1)..crate::clock::days_from_civil(2029, 1, 1);
    let mut dates: std::collections::BTreeSet<_> = days.map(|d| words::week_dates(week(d), l10n)).collect();
    dates.insert(2028.to_string());
    s.measure_dates(lines.text, t);
    for label in dates {
        s.header.dates = Some(Dates::new(label.clone(), true, true));
        let (_, room) = s.header.dates_fit(t, lines.text);
        lines.add("Stats dates", &label, t.text.detail, room);
    }
    let (_, room) = s.header.title_fit(t, lines.text);
    let week = ["stats-week-this", "stats-week-last", "stats-weeks-ago"];
    let year = ["stats-year-this", "stats-year-last", "stats-years-ago"];
    let ago = [0, 1, 2, 5, 48].map(|n| page::ago(n, week, l10n)).into_iter();
    for title in ago.chain([0, 1, 2, 5].map(|n| page::ago(n, year, l10n))) {
        lines.add("Stats title", &title, t.text.page_title, room);
    }
    for month in 1..=12 {
        let first = Day(crate::clock::days_from_civil(2026, month, 1));
        lines.add("Stats month", &words::month_name(week_month(first), l10n), t.text.page_title, room);
    }
}

fn week_month(first: Day) -> Period {
    Period { span: Span::Month, first, last: first }
}

fn pages(lines: &mut Lines, s: &StatsScreen, t: &Theme, l10n: L10n) {
    let wide = page::is_wide(s.body);
    let (chart, beside) = if wide { page::beside_chart(t, s.body) } else { (s.body, s.body) };
    let day = chart.w / 7;
    for i in 0..7 {
        let weekday = words::short_weekday(i, l10n);
        let today = week::today_label(lines.text, weekday, bold(t.text.author).style, day, l10n);
        lines.add("Stats today", &today, bold(t.text.author), day);
        lines.add("Stats weekday", &words::short_weekday(i, l10n), t.text.author, day);
    }
    let (row, read) = (words::days_in_a_row(365, l10n), words::pages(99_999, l10n));
    if wide {
        // Beside the chart what is long takes more lines.
        let month = [("days", words::days(31, l10n).into()), ("streak", 365.into())];
        for line in [row, read, l10n.fmt("stats-month-line", &month)] {
            lines.add("Stats line beside", &line, t.text.author, beside.w);
        }
    } else {
        for key in ["stats-week-nothing", "stats-week-nothing-past"] {
            lines.add("Stats empty week", &l10n.t(key), t.text.sentence, beside.w);
        }
        let small = [("streak", row.into()), ("pages", read.into())];
        lines.add("Stats week line", &l10n.fmt("stats-week-line", &small), t.text.author, beside.w);
    }

    let finished = l10n.count("stats-year-finished", 188);
    let less_more = l10n.t("stats-legend-less").into_owned() + &l10n.t("stats-legend-more");
    let legend =
        lines.text.width(&less_more, t.text.status.style).ceil() as i32 + 4 * page::px(t, 40) + page::px(t, 24);
    if !wide {
        lines.add("Stats books finished", &finished, t.text.row_title, beside.w - legend);
    }
    for month in 1..=12 {
        let name = crate::screens::format::short_month(month, l10n);
        lines.add("Stats short month", &name, bold(t.text.status), page::px(t, 80));
    }
}

fn all_time(lines: &mut Lines, s: &StatsScreen, t: &Theme, l10n: L10n) {
    let l = super::super::all_time::Layout::new(t, s.body, 3);
    // The hours beside what is at the right of them.
    let unit = l10n.count("stats-total-hours", 9_999);
    let number = lines.text.width(&words::grouped(9_999, l10n), t.text.total.style.tracking(-0.015)).ceil() as i32;
    let unit = lines.text.width(&unit, t.text.total_unit.style).ceil() as i32;
    let wide = page::is_wide(s.body);
    lines.add("Stats hours", "", t.text.row_title, l.total.w - number - unit - page::px(t, 8));
    let room = if wide { l.total.w } else { l.total.w - number - unit - page::px(t, 8) - t.mm(2.0) };
    lines.add("Stats days read", &words::days(366, l10n), t.text.row_title, room);
    lines.add("Stats pages read", &words::pages(999_999, l10n), t.text.row_title, room);
    for month in 1..=12 {
        let month = words::month_and_year(Day(crate::clock::days_from_civil(2025, month, 1)), l10n);
        lines.add("Stats since", &l10n.fmt("stats-since", &[("month", month.into())]), t.text.detail, room);
    }
    let title = l10n.t("stats-when-title");
    lines.add("Stats habit title", &title, t.text.row_title, l.title.w);
    let beside = l.title.w - lines.text.width(&title, t.text.row_title.style).ceil() as i32 - page::px(t, 24);
    let room = if wide { l.habit.w } else { beside };
    for part in DayPart::ALL {
        lines.add("Stats part of the day", &words::part_name(part, l10n), t.text.author, page::px(t, 182));
        for weekday in 0..7 {
            lines.add("Stats habit", &words::habit(weekday, part, l10n), t.text.detail, room);
        }
    }
    let keys = [l10n.t("stats-per-day").into_owned(), l10n.t("stats-longest-day").into_owned()];
    let counts = ["stats-most-in-a-row", "stats-books-finished"].map(|key| l10n.count(key, 365));
    let room = l.numbers[0].w;
    for what in keys.into_iter().chain(counts) {
        lines.add("Stats number", &what, t.text.detail, room);
    }
    lines.add("Stats longest day", &words::clock_duration(11 * 3600 + 55 * 60, l10n), t.text.page_title, room);
}

fn panels(lines: &mut Lines, t: &Theme, l10n: L10n) {
    let inside = page::px(t, 580) - 2 * t.sizes.pad_panel;
    lines.add("Stats goal note", &l10n.t("stats-goal-note"), t.text.detail, inside - page::px(t, 16));
    lines.add("Stats no time", &l10n.t("stats-no-time-logged"), t.text.detail, inside - page::px(t, 52));
    // When a book was finished, this year and in another.
    for (month, today) in (1..=12).flat_map(|month| [(month, 2026), (month, 2027)]) {
        let [day, today] =
            [(2026, month, 28), (today, 12, 31)].map(|(y, m, d)| Day(crate::clock::days_from_civil(y, m, d)));
        let date = words::short_date(day, today, l10n);
        let finished = l10n.fmt("stats-finished-on", &[("date", date.into())]);
        lines.add("Stats finished on", &finished, t.text.detail, inside - page::px(t, 16));
    }
    let half = (inside - t.sizes.gap) / 2;
    for key in ["stats-goal-kind-time", "stats-goal-kind-pages", "stats-filter-all", "stats-filter-finished"] {
        lines.add("Stats choice", &l10n.t(key), t.text.option, half);
    }
    for key in ["library-action-open", "stats-reset"] {
        lines.add("Stats button", &l10n.t(key), t.text.tile_label, half);
    }
    // With Back to the day beside them, a long one is drawn smaller.
    let third = (inside - 2 * t.sizes.gap) / 3;
    for key in ["library-action-open", "stats-reset", "library-back"] {
        let label = l10n.t(key);
        let style = stacked_style(lines.text, &label, t.text.tile_label.style, third, t.sizes.gap);
        lines.add("Stats button of three", &label, LineStyle { style, ..t.text.tile_label }, third);
    }
    let value = inside - 2 * page::px(t, 130);
    for (kind, goal) in [(GoalKind::Time, 7 * 60 + 45), (GoalKind::Pages, 1000)] {
        let label = super::super::goal::goal_label(kind, goal, l10n);
        let style = super::super::panels::goal_style(lines.text, &label, value, t);
        lines.add("Stats goal", &label, style, value);
    }
    let cell = (inside - page::px(t, 52)) / 2;
    let words = [
        l10n.t("stats-book-read").into_owned(),
        l10n.count("stats-book-days", 365),
        l10n.count("stats-book-pages", 9_999),
        l10n.t("stats-book-pace").into_owned(),
    ];
    for what in words {
        lines.add("Stats of a book", &what, t.text.detail, cell);
    }
    lines.add("Stats time of a book", &words::clock_duration(999 * 3600 + 55 * 60, l10n), t.text.row_title, cell);
}
