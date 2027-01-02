//! Times, counts and dates as Reading Stats writes them, and the places
//! outside it that show the same figures.

use crate::clock::{civil_from_days, days_from_civil};
use crate::gfx::{TextRenderer, TextStyle};
use crate::i18n::L10n;
use crate::screens::format;
use crate::stats::Day;
use crate::stats::Totals;
use crate::stats::aggregate::{BookLine, DayPart, Measure, Period, Span, mins};

/// Monday first.
const SHORT_WEEKDAYS: [&str; 7] = [
    "weekday-short-1",
    "weekday-short-2",
    "weekday-short-3",
    "weekday-short-4",
    "weekday-short-5",
    "weekday-short-6",
    "weekday-short-7",
];
const LONG_WEEKDAYS: [&str; 7] = [
    "weekday-long-1",
    "weekday-long-2",
    "weekday-long-3",
    "weekday-long-4",
    "weekday-long-5",
    "weekday-long-6",
    "weekday-long-7",
];

/// `6 h 12 min`, `45 min`, `< 1 min`, `0 min`.
pub(super) fn duration(secs: u64, l10n: L10n) -> String {
    if secs == 0 {
        return l10n.t("stats-zero-mins").into_owned();
    }
    let m = mins(secs);
    match (m / 60, m % 60) {
        (0, 0) => l10n.t("duration-under-min").into_owned(),
        (0, m) => l10n.fmt("duration-min", &[("minutes", m.into())]),
        (h, 0) => l10n.fmt("duration-hours", &[("hours", h.into())]),
        (h, m) => l10n.fmt("duration-hours-min", &[("hours", h.into()), ("minutes", m.into())]),
    }
}

/// `3 h 12`: a time among large numbers, where the minutes need no unit.
pub(super) fn clock_duration(secs: u64, l10n: L10n) -> String {
    let m = mins(secs);
    if m < 60 || m.is_multiple_of(60) {
        return duration(secs, l10n);
    }
    let minutes = format!("{:02}", m % 60);
    l10n.fmt("stats-hours-and", &[("hours", (m / 60).into()), ("minutes", minutes.into())])
}

/// `221 h`: whole hours, and a time under one hour in minutes.
pub(super) fn hours(secs: u64, l10n: L10n) -> String {
    match mins(secs) {
        m if m < 60 => duration(secs, l10n),
        m => l10n.fmt("duration-hours", &[("hours", ((m + 30) / 60).into())]),
    }
}

/// `45m`, `1h`, `1h 15m`: where room is short.
pub fn short_mins(mins: u64, l10n: L10n) -> String {
    match (mins / 60, mins % 60) {
        (0, m) => l10n.fmt("stats-compact-min", &[("minutes", m.into())]),
        (h, 0) => l10n.fmt("stats-short-hours", &[("hours", h.into())]),
        (h, m) => l10n.fmt("stats-short-hours-min", &[("hours", h.into()), ("minutes", m.into())]),
    }
}

/// A day's amount over its bar: `1h 10m`, or `45p` for a goal in pages.
pub(super) fn bar_amount(totals: &Totals, measure: Measure, l10n: L10n) -> String {
    match measure {
        Measure::Time if mins(totals.secs) == 0 => l10n.t("stats-under-min-short").into_owned(),
        Measure::Time => short_mins(mins(totals.secs), l10n),
        Measure::Pages => l10n.fmt("stats-compact-pages", &[("pages", grouped(totals.pages, l10n).into())]),
    }
}

/// `11,020`.
pub fn grouped(n: u64, l10n: L10n) -> String {
    let sep = l10n.t("stats-thousands-sep");
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(&sep);
        }
        out.push(c);
    }
    out
}

pub(super) fn days(n: u32, l10n: L10n) -> String {
    l10n.count("stats-days", n as usize)
}

pub(super) fn pages(n: u64, l10n: L10n) -> String {
    l10n.fmt("stats-pages", &[("count", n.into()), ("formatted", grouped(n, l10n).into())])
}

/// `1 h 10 min, 45 pages`.
pub(super) fn time_and_pages(totals: &Totals, l10n: L10n) -> String {
    let (time, read) = (duration(totals.secs, l10n), pages(totals.pages, l10n));
    l10n.fmt("stats-time-pages", &[("time", time.into()), ("pages", read.into())])
}

/// `29 Nov 2026`.
pub fn long_date(day: Day, l10n: L10n) -> String {
    let (y, m, d) = civil_from_days(day.0);
    format::date_ymd(y, m, d, l10n)
}

/// `29 Nov`, with the year when it isn't this one: `3 Mar 2025`.
pub(super) fn short_date(day: Day, today: Day, l10n: L10n) -> String {
    let (y, m, d) = civil_from_days(day.0);
    format::date_short_or_year(y, m, d, today.year(), l10n)
}

/// `21 – 27 Dec`, or `28 Dec – 3 Jan` across two months.
pub(super) fn week_dates(week: Period, l10n: L10n) -> String {
    let (_, m1, d1) = civil_from_days(week.first.0);
    let (_, m2, d2) = civil_from_days(week.last.0);
    let month = |m| format::short_month(m, l10n);
    if m1 == m2 {
        return l10n.fmt("stats-week-dates", &[("d1", d1.into()), ("d2", d2.into()), ("month", month(m2).into())]);
    }
    let args = [("d1", d1.into()), ("m1", month(m1).into()), ("d2", d2.into()), ("m2", month(m2).into())];
    l10n.fmt("stats-week-dates-months", &args)
}

/// The width in `style` of the longest dates [`week_dates`] can write.
pub(super) fn week_dates_w(text: &mut TextRenderer, style: TextStyle, l10n: L10n) -> i32 {
    // All the weeks that a month's end can cut in two, and one inside each month.
    // February ends on the 29th in 2028 and on the 28th in 2027.
    let months = (1..=12).map(|month| (2028, month)).chain([(2027, 3)]);
    let weeks = months.flat_map(|(year, month)| {
        let first = days_from_civil(year, month, 1);
        (1..=6).map(move |before| first - before).chain([first + 21])
    });
    let week = |first| Period { span: Span::Week, first: Day(first), last: Day(first + 6) };
    // One text with a line for each is one layout.
    let lines: Vec<String> = weeks.map(|first| week_dates(week(first), l10n)).collect();
    text.width(&lines.join("\n"), style).ceil() as i32
}

/// `December`, as a title: with a capital also where months have none in a
/// sentence.
pub(super) fn month_name(month: Period, l10n: L10n) -> String {
    format::capitalized(&format::long_month(civil_from_days(month.first.0).1, l10n))
}

/// `March 2025`.
pub(super) fn month_and_year(day: Day, l10n: L10n) -> String {
    let (year, month, _) = civil_from_days(day.0);
    let month = format::long_month(month, l10n).to_string();
    l10n.fmt("stats-period-month", &[("month", month.into()), ("year", year.to_string().into())])
}

/// 0 (Monday) to 6.
pub(super) fn weekday(day: Day) -> usize {
    (day.0 - day.monday().0) as usize
}

pub(super) fn short_weekday(weekday: usize, l10n: L10n) -> String {
    l10n.t(SHORT_WEEKDAYS[weekday]).into_owned()
}

pub(super) fn long_weekday(weekday: usize, l10n: L10n) -> String {
    l10n.t(LONG_WEEKDAYS[weekday]).into_owned()
}

/// `Morning`.
pub(super) fn part_name(part: DayPart, l10n: L10n) -> String {
    let key = match part {
        DayPart::Morning => "stats-part-morning",
        DayPart::Afternoon => "stats-part-afternoon",
        DayPart::Evening => "stats-part-evening",
        DayPart::Night => "stats-part-night",
    };
    l10n.t(key).into_owned()
}

/// `Mostly on Sunday evenings`: a message for each part of the day.
pub(super) fn habit(weekday: usize, part: DayPart, l10n: L10n) -> String {
    let key = match part {
        DayPart::Morning => "stats-habit-morning",
        DayPart::Afternoon => "stats-habit-afternoon",
        DayPart::Evening => "stats-habit-evening",
        DayPart::Night => "stats-habit-night",
    };
    l10n.fmt(key, &[("weekday", long_weekday(weekday, l10n).into())])
}

/// A book's title from the statistics, or "Untitled".
pub(super) fn title(book: &BookLine, l10n: L10n) -> String {
    title_or_untitled(&book.title, l10n)
}

pub(super) fn title_or_untitled(title: &str, l10n: L10n) -> String {
    if title.trim().is_empty() { l10n.t("stats-untitled").into_owned() } else { title.to_owned() }
}

/// `8 days in a row`.
pub(super) fn days_in_a_row(n: u32, l10n: L10n) -> String {
    l10n.count("stats-days-in-a-row", n as usize)
}
