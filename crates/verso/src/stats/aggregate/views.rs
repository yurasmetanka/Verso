//! What the pages of Reading Stats are made of, beyond the plain sums: the
//! books behind a day's bar, when the reader reads, and what a week was
//! mostly about. Pure, like the rest of `aggregate`.

use super::{BookLine, Entry, History, Measure, Period};
use crate::clock::LocalTime;
use crate::stats::{Day, Totals};
use std::collections::HashMap;

/// A book read less than this on a day has no piece of its own in the day's
/// bar.
const MIN_PIECE_SECS: u64 = 5 * 60;
/// The most books one bar shows.
const MAX_PIECES: usize = 3;
/// The years All time lists before the rest become one "Before" line.
const MAX_YEARS: usize = 3;

/// A part of the day. A session counts in the one it started in, on the clock
/// where it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayPart {
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl DayPart {
    pub const ALL: [DayPart; 4] = [DayPart::Morning, DayPart::Afternoon, DayPart::Evening, DayPart::Night];

    fn at(hour: u8) -> Self {
        match hour {
            5..=11 => DayPart::Morning,
            12..=16 => DayPart::Afternoon,
            17..=21 => DayPart::Evening,
            _ => DayPart::Night,
        }
    }
}

/// How much of one book was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BookTime<'a> {
    pub id: &'a str,
    /// Empty when no record names the book.
    pub title: &'a str,
    pub totals: Totals,
}

/// One book's reading on a single day: from its first session's start to its
/// last one's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayBook<'a> {
    pub book: BookTime<'a>,
    pub from: LocalTime,
    pub to: LocalTime,
}

/// What stood out in a period: only what took at least half of its time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Highlights<'a> {
    pub part: Option<DayPart>,
    pub book: Option<BookTime<'a>>,
}

/// The years one line of All time stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Years {
    One(i32),
    /// Every year before this one.
    Before(i32),
    /// Every year after this one, read in while the clock was ahead.
    After(i32),
}

/// One line of All time's years.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct YearLine {
    pub years: Years,
    pub secs: u64,
}

/// Seconds read by part of the day (`DayPart::ALL`) and weekday, Monday first.
pub type Habit = [[u64; 7]; 4];

/// The weekday (0 is Monday) and part of the day read most, if any.
pub fn busiest(habit: &Habit) -> Option<(usize, DayPart)> {
    let cells = DayPart::ALL
        .iter()
        .zip(habit)
        .flat_map(|(&part, row)| row.iter().enumerate().map(move |(weekday, &secs)| (secs, (weekday, part))));
    let most = cells.filter(|(secs, _)| *secs > 0).reduce(|best, cell| if cell.0 > best.0 { cell } else { best });
    most.map(|(_, cell)| cell)
}

/// The books of a day's bar with their weights, most read first: at most
/// three, and one barely read joins the first.
pub fn pieces<'a>(books: &[BookTime<'a>], measure: Measure) -> Vec<(&'a str, u64)> {
    let paged = measure == Measure::Pages && books.iter().any(|b| b.totals.pages > 0);
    let weight = |b: &BookTime| if paged { b.totals.pages } else { b.totals.secs };
    let mut sorted: Vec<&BookTime> = books.iter().collect();
    sorted.sort_by_key(|b| std::cmp::Reverse(weight(b)));
    let mut out: Vec<(&str, u64)> = Vec::new();
    for book in sorted {
        let full = out.len() == MAX_PIECES || book.totals.secs < MIN_PIECE_SECS;
        match out.first_mut() {
            Some(first) if full => first.1 += weight(book),
            _ => out.push((book.id, weight(book))),
        }
    }
    out.sort_by_key(|(_, w)| std::cmp::Reverse(*w));
    out
}

/// At least half of `all`.
fn mostly(part: u64, all: u64) -> bool {
    part > 0 && part * 2 >= all
}

impl History {
    /// The sessions of `first` to `last`, oldest first.
    fn entries_in(&self, first: Day, last: Day) -> impl Iterator<Item = Entry<'_>> {
        let from = self.sessions.partition_point(|(d, _)| *d < first);
        let to = self.sessions.partition_point(|(d, _)| *d <= last);
        self.sessions[from..to.max(from)].iter().map(|(day, session)| self.entry(*day, session))
    }

    /// The books read from `first` to `last`, most time first (then title,
    /// then id).
    pub fn books_read(&self, first: Day, last: Day) -> Vec<BookTime<'_>> {
        let mut by_id: HashMap<&str, BookTime> = HashMap::new();
        for entry in self.entries_in(first, last) {
            let id = entry.session.book_id.as_str();
            let book = by_id.entry(id).or_insert(BookTime { id, title: entry.title, totals: Totals::default() });
            book.totals = book.totals.plus(entry.session.totals());
        }
        let mut books: Vec<_> = by_id.into_values().collect();
        books.sort_by(|a, b| b.totals.secs.cmp(&a.totals.secs).then((a.title, a.id).cmp(&(b.title, b.id))));
        books
    }

    /// The books of one day, most time first.
    pub fn day_books(&self, day: Day) -> Vec<DayBook<'_>> {
        let mut times: HashMap<&str, (LocalTime, LocalTime)> = HashMap::new();
        for entry in self.entries_in(day, day) {
            let (from, to) = entry.times();
            times.entry(&entry.session.book_id).and_modify(|t| t.1 = to).or_insert((from, to));
        }
        let books = self.books_read(day, day).into_iter();
        books.filter_map(|book| times.get(book.id).map(|&(from, to)| DayBook { book, from, to })).collect()
    }

    /// The part of the day and the book that took at least half of `period`.
    pub fn highlights(&self, period: Period) -> Highlights<'_> {
        let all = self.summary(period).totals.secs;
        let mut parts = [0; 4];
        for entry in self.entries_in(period.first, period.last) {
            parts[DayPart::at(entry.times().0.hour) as usize] += entry.session.secs;
        }
        let part = DayPart::ALL.into_iter().max_by_key(|&p| (parts[p as usize], std::cmp::Reverse(p as usize)));
        let book = self.books_read(period.first, period.last).first().copied();
        Highlights {
            part: part.filter(|&p| mostly(parts[p as usize], all)),
            book: book.filter(|b| mostly(b.totals.secs, all)),
        }
    }

    /// When everything recorded was read.
    pub fn habit(&self) -> Habit {
        let mut habit = Habit::default();
        for (day, session) in &self.sessions {
            let part = DayPart::at(self.entry(*day, session).times().0.hour);
            let weekday = (day.0 - day.monday().0) as usize;
            habit[part as usize][weekday] += session.secs;
        }
        habit
    }

    /// The most time read on one day.
    pub fn longest_day_secs(&self) -> u64 {
        self.days.values().map(|t| t.secs).max().unwrap_or(0)
    }

    /// The first day with any reading.
    pub fn first_read(&self) -> Option<Day> {
        self.sessions.first().map(|(day, _)| *day)
    }

    /// The books finished in `period`, latest finish first, each once.
    pub fn finished_in(&self, period: Period) -> Vec<&BookLine> {
        let finish = |b: &BookLine| b.finished_dates.iter().rev().find(|&&d| period.contains(d)).copied();
        let mut books: Vec<_> = self.lines.iter().filter_map(|b| Some((finish(b)?, b))).collect();
        books.sort_by(|a, b| b.0.cmp(&a.0).then((&a.1.title, &a.1.id).cmp(&(&b.1.title, &b.1.id))));
        books.into_iter().map(|(_, book)| book).collect()
    }

    /// The years read in, newest first, from the first one with reading to
    /// this one: three lines at most, the last for everything before. What was
    /// read while the clock was ahead takes one line, however far that was.
    pub fn year_lines(&self) -> Vec<YearLine> {
        let this = self.today.year();
        let year = |y: i32| YearLine { years: Years::One(y), secs: self.year_secs(y, y) };
        let mut lines = Vec::new();
        let ahead = |(day, _): (&Day, &Totals)| Some(day.year()).filter(|&y| y > this);
        if let Some(last) = self.days.last_key_value().and_then(ahead) {
            let secs = self.year_secs(this + 1, last);
            let only = self.year_secs(last, last) == secs;
            lines.push(YearLine { years: if only { Years::One(last) } else { Years::After(this) }, secs });
        }
        let first = self.first_read().unwrap_or(self.today).year().min(this);
        let years: Vec<i32> = (first..=this).rev().collect();
        let room = MAX_YEARS - lines.len();
        if years.len() <= room {
            lines.extend(years.into_iter().map(year));
            return lines;
        }
        let (listed, rest) = years.split_at(room - 1);
        lines.extend(listed.iter().map(|&y| year(y)));
        lines.push(YearLine { years: Years::Before(rest[0] + 1), secs: self.year_secs(first, rest[0]) });
        lines
    }

    fn year_secs(&self, first: i32, last: i32) -> u64 {
        let day = |y, m, d| Day(crate::clock::days_from_civil(y, m, d));
        self.totals(day(first, 1, 1), day(last, 12, 31)).secs
    }
}

#[cfg(test)]
mod tests {
    use super::super::Span;
    use super::super::tests::{day, history, record, session, totals};
    use super::*;

    fn book(id: &str, mins: u64, pages: u64) -> BookTime<'_> {
        BookTime { id, title: id, totals: totals(mins * 60, pages) }
    }

    #[test]
    fn a_bar_has_three_books_at_most_and_none_barely_read() {
        let time = |books: &[BookTime<'static>]| -> Vec<_> {
            pieces(books, Measure::Time).into_iter().map(|(id, secs)| (id, secs / 60)).collect()
        };
        assert_eq!(time(&[book("a", 20, 9), book("b", 5, 9)]), [("a", 20), ("b", 5)]);
        assert_eq!(time(&[book("a", 20, 9), book("b", 4, 9)]), [("a", 24)], "under 5 min joins the biggest");
        assert_eq!(time(&[book("a", 3, 9), book("b", 2, 9)]), [("a", 5)], "even with nothing longer");
        let five = [book("a", 30, 1), book("b", 20, 2), book("c", 10, 3), book("d", 9, 4), book("e", 8, 5)];
        assert_eq!(time(&five), [("a", 47), ("b", 20), ("c", 10)]);
        // Under a page goal a bar counts pages, so its pieces do.
        assert_eq!(pieces(&[book("a", 30, 5), book("b", 20, 40)], Measure::Pages), [("b", 40), ("a", 5)]);
        assert_eq!(pieces(&[book("a", 30, 0)], Measure::Pages), [("a", 1800)], "no page turned: by time");
        assert!(pieces(&[], Measure::Time).is_empty());
    }

    #[test]
    fn highlights_took_at_least_half_of_the_time() {
        let of = |sessions: &[(&str, u64, u64)]| {
            let sessions = sessions.iter().map(|&(b, hour, mins)| session(b, "2026-12-01", hour, mins)).collect();
            let h = history(sessions, &[], "2026-12-01");
            let found = h.highlights(h.period(Span::Week));
            (found.part, found.book.map(|b| b.id.to_owned()))
        };
        let evening = Some(DayPart::Evening);
        assert_eq!(of(&[("a", 18, 30), ("b", 8, 30)]), (Some(DayPart::Morning), Some("a".into())), "half is enough");
        assert_eq!(of(&[("a", 18, 20), ("b", 21, 20), ("c", 8, 20)]), (evening, None));
        assert_eq!(of(&[("a", 6, 20), ("a", 13, 20), ("a", 23, 20)]), (None, Some("a".into())));
        assert_eq!(of(&[]), (None, None));
        // The hours the parts start at.
        for (hour, part) in [
            (4, DayPart::Night),
            (5, DayPart::Morning),
            (11, DayPart::Morning),
            (12, DayPart::Afternoon),
            (16, DayPart::Afternoon),
            (17, DayPart::Evening),
            (21, DayPart::Evening),
            (22, DayPart::Night),
            (0, DayPart::Night),
        ] {
            assert_eq!(of(&[("a", hour, 10)]).0, Some(part), "{hour}:00");
        }
    }

    #[test]
    fn the_habit_counts_each_session_where_and_when_it_started() {
        // 23:30 on Sunday where it was read, though Monday in UTC.
        let mut late = session("a", "2026-11-29", 0, 40);
        late.start = day("2026-11-30").start(0) + 4 * 3600 + 1800;
        late.end = late.start + 2400;
        late.tz_offset_mins = -300;
        // Just after midnight counts for its own date, Tuesday.
        let sessions = vec![late, session("a", "2026-12-01", 0, 30), session("b", "2026-11-23", 16, 50)];
        let h = history(sessions, &[], "2026-12-01");
        let habit = h.habit();
        assert_eq!(habit[DayPart::Night as usize], [0, 1800, 0, 0, 0, 0, 2400]);
        assert_eq!(habit[DayPart::Afternoon as usize], [3000, 0, 0, 0, 0, 0, 0]);
        assert_eq!(busiest(&habit), Some((0, DayPart::Afternoon)));
        assert_eq!(busiest(&Habit::default()), None);
    }

    #[test]
    fn a_day_lists_its_books_from_first_start_to_last_end() {
        let sessions = vec![
            session("a", "2026-12-01", 8, 5),
            session("b", "2026-12-01", 9, 10),
            session("a", "2026-12-01", 12, 15),
            session("b", "2026-11-30", 9, 50),
        ];
        let h = history(sessions, &[("a", record("Golden Son", false, &[]))], "2026-12-01");
        let books: Vec<_> = h
            .day_books(day("2026-12-01"))
            .iter()
            .map(|b| (b.book.title.to_owned(), b.book.totals.secs / 60, b.from.h24(), b.to.h24()))
            .collect();
        assert_eq!(
            books,
            [
                ("Golden Son".into(), 20, "08:00".to_string(), "12:15".to_string()),
                (String::new(), 10, "09:00".into(), "09:10".into())
            ]
        );
        assert_eq!(h.longest_day_secs(), 50 * 60);
    }

    #[test]
    fn years_past_the_second_join_into_one_line() {
        let lines = |dates: &[&str]| {
            let sessions = dates.iter().map(|d| session("a", d, 9, 10)).collect();
            // An old finish without reading lists no year of its own.
            let h = history(sessions, &[("old", record("Kim", true, &["2015-03-01"]))], "2026-12-01");
            let lines = h.year_lines();
            lines.iter().map(|l| (l.years, l.secs / 60)).collect::<Vec<_>>()
        };
        use Years::{After, Before, One};
        assert_eq!(lines(&["2026-01-01"]), [(One(2026), 10)]);
        assert_eq!(lines(&["2024-01-01", "2026-01-01"]), [(One(2026), 10), (One(2025), 0), (One(2024), 10)]);
        let five = ["2022-01-01", "2023-05-01", "2024-01-01", "2025-01-01", "2026-01-01"];
        assert_eq!(lines(&five), [(One(2026), 10), (One(2025), 10), (Before(2025), 30)]);
        assert_eq!(lines(&[]), [(One(2026), 0)], "only finished books");
        // Read while the clock was ahead, by a year or by decades: one line.
        assert_eq!(lines(&["2026-01-01", "2027-01-01"]), [(One(2027), 10), (One(2026), 10)]);
        assert_eq!(lines(&["2026-01-01", "2090-01-01"]), [(One(2090), 10), (One(2026), 10)]);
        let ahead = [&five[..], &["2027-01-01", "2090-01-01"]].concat();
        assert_eq!(lines(&ahead), [(After(2026), 20), (One(2026), 10), (Before(2026), 40)]);
    }

    #[test]
    fn a_period_lists_its_finishes_latest_first() {
        let h = history(
            vec![],
            &[
                ("a", record("Emma", true, &["2025-03-01", "2026-02-24", "2026-11-24"])),
                ("b", record("Dune", true, &["2026-11-29"])),
                ("c", record("Kim", true, &[])),
            ],
            "2026-12-01",
        );
        let of = |date: &str| {
            let books = h.finished_in(h.around(Span::Year, day(date)));
            books.iter().map(|b| b.title.clone()).collect::<Vec<_>>()
        };
        assert_eq!(of("2026-01-01"), ["Dune", "Emma"]);
        assert_eq!(of("2025-01-01"), ["Emma"]);
        assert!(of("2024-01-01").is_empty());
    }
}
