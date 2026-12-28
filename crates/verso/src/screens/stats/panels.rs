//! Reading Stats' side panels: a day's books, a book, the daily goal, and
//! which books to list. Each grows out of the bottom bar on the side of the
//! hand, over the page and part of the tabs. A book opened from a day has Back
//! to it, at the edge of the screen where the thumb is.
//!
//! A panel is laid out as it is drawn, since a title takes one line or two;
//! touches use where the last drawing put things, as with a page's title.

use std::time::Instant;

use super::books::status;
use super::covers::Covers;
use super::goal::{GoalControl, GoalPick};
use super::page::{View, px};
use super::shelf::{Named, draw_cover};
use super::words::{
    clock_duration, duration, grouped, long_weekday, short_date, time_and_pages, title, title_or_untitled, weekday,
};
use crate::clock::civil_from_days;
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer, Weight};
use crate::i18n::L10n;
use crate::platform::RefreshMode;
use crate::stats::Day;
use crate::stats::aggregate::{BookLine, DayBook, Filter};
use crate::store::GoalKind;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{INK, INK_FILL, INK_OFF, INK_SOFT, LINE, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to_fit;
use crate::ui::widgets::side_panel::{From, Settle, Side, SidePanel};
use crate::ui::widgets::{Step, Tile, first_fitting};

/// Books of a day before page buttons.
const DAY_ROWS: usize = 4;
/// Sessions of a book on a page.
const SESSIONS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    Day(Day),
    Book(String),
    Goal,
    /// All books, or those finished.
    Filter,
}

/// What a touch in a panel asks of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Do {
    Close,
    /// A day's book.
    Show(String),
    /// The day the book was opened from.
    Back,
    List(Filter),
    Save(GoalPick),
    /// The panel's book.
    Open,
    Reset,
}

/// A day's panel under the book opened from it: Back shows it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenDay {
    pub day: Day,
    /// The page of its books.
    pub page: usize,
}

/// A row of a panel, from its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Head,
    /// A book of the day, by its place in the day's list.
    Book(usize),
    Stats,
    /// The book has no time recorded.
    Untimed,
    Sessions,
    Pager,
    Choices,
    Steps,
    Buttons,
}

pub struct Panel {
    pub kind: Kind,
    pub side: Side,
    /// Where Back leads; None without Back.
    pub from: Option<OpenDay>,
    /// The page of the day's books or of the book's sessions.
    pub page: usize,
    pages: usize,
    rect: Rect,
    rows: Vec<(String, Rect)>,
    row_press: Option<usize>,
    press: Press,
    tiles: Vec<(Do, Tile)>,
    arrows: [Tile; 2],
    outside: bool,
    settle: Settle,
}

/// What a panel shows, measured: its parts and their heights.
struct Plan {
    parts: Vec<(Part, i32)>,
    per_page: usize,
    pages: usize,
}

impl Panel {
    pub fn new(kind: Kind, side: Side) -> Self {
        Self {
            kind,
            side,
            from: None,
            page: 0,
            pages: 1,
            rect: Rect::default(),
            rows: Vec::new(),
            row_press: None,
            press: Press::default(),
            tiles: Vec::new(),
            arrows: [Tile::icon(Icon::ChevronLeft), Tile::icon(Icon::ChevronRight)],
            outside: false,
            settle: Settle::default(),
        }
    }

    /// The panel of book `id` of this day, in its place.
    pub fn show_book(&self, id: String) -> Self {
        let from = self.day().map(|day| OpenDay { day, page: self.page });
        Self { from, ..Self::new(Kind::Book(id), self.side) }
    }

    /// The panel of the day the book was opened from, as it was.
    pub fn back(&self) -> Option<Self> {
        let OpenDay { day, page } = self.from?;
        Some(Self { page, ..Self::new(Kind::Day(day), self.side) })
    }

    pub fn opened_by_swipe(mut self, now: Instant) -> Self {
        self.settle = Settle::from(now);
        self
    }

    pub fn day(&self) -> Option<Day> {
        if let Kind::Day(day) = self.kind { Some(day) } else { None }
    }

    pub fn book(&self) -> Option<&str> {
        if let Kind::Book(id) = &self.kind { Some(id) } else { None }
    }

    /// What shows pressed.
    pub fn pressed(&self) -> (Option<usize>, Vec<bool>, [bool; 2]) {
        let row = self.row_press.filter(|_| self.press.is_down());
        let tiles = self.tiles.iter().map(|(_, t)| t.is_pressed()).collect();
        (row, tiles, self.arrows.each_ref().map(Tile::is_pressed))
    }

    /// As if the swipe that opened it was long ago.
    #[cfg(test)]
    pub fn settle(&mut self) {
        self.settle = Settle::default();
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Where the tile that asks for `what` is.
    #[cfg(test)]
    pub fn tile(&self, what: &Do) -> Option<Rect> {
        self.tiles.iter().find(|(d, _)| d == what).map(|(_, t)| t.rect())
    }

    #[cfg(test)]
    pub fn row(&self, i: usize) -> Rect {
        self.rows[i].1
    }

    /// The page before or after. Whether there was one.
    pub fn turn(&mut self, delta: isize) -> bool {
        let to = self.page.checked_add_signed(delta).filter(|&p| p < self.pages);
        self.page = to.unwrap_or(self.page);
        to.is_some()
    }

    pub fn on_gesture(&mut self, g: &Gesture, goal: &mut GoalControl, now: Instant) -> Option<Do> {
        if self.settle.ignores(g, now) {
            return None;
        }
        if let Gesture::Down(p) = g {
            self.outside = !self.rect.contains(*p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(Do::Close);
        }
        if let Gesture::Swipe { dir, .. } = g {
            match dir {
                Direction::Left => self.turn(1),
                Direction::Right => self.turn(-1),
                _ => false,
            };
        }
        let tapped = |event| matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd));
        for (what, tile) in &mut self.tiles {
            if tapped(tile.on_gesture(g)) {
                return Some(what.clone());
            }
        }
        for (i, delta) in [(0, -1), (1, 1)] {
            if !self.arrows[i].dimmed && tapped(self.arrows[i].on_gesture(g)) {
                self.turn(delta);
                return None;
            }
        }
        if let Some(i) = self.row_tap(g) {
            return self.rows.get(i).map(|(id, _)| Do::Show(id.clone()));
        }
        (self.kind == Kind::Goal).then(|| goal.on_gesture(g)).flatten().map(Do::Save)
    }

    /// The day's row tapped.
    fn row_tap(&mut self, g: &Gesture) -> Option<usize> {
        if let Gesture::Down(p) = g {
            self.row_press = self.rows.iter().position(|(_, r)| r.contains(*p));
        }
        let i = self.row_press?;
        let rect = self.rows.get(i)?.1;
        let event = self.press.on_gesture(g, rect);
        matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd)).then_some(i)
    }

    /// The panel's title and the gray lines under it, where they have `w`.
    fn head(&self, text: &mut TextRenderer, v: &View, l10n: L10n, w: i32, t: &Theme) -> (String, Vec<String>) {
        match &self.kind {
            Kind::Day(day) => {
                let (_, _, d) = civil_from_days(day.0);
                let name = long_weekday(weekday(*day), l10n);
                let heading = l10n.fmt("stats-day-heading", &[("weekday", name.into()), ("day", d.into())]);
                (heading, vec![time_and_pages(&v.history.totals_on(*day), l10n)])
            }
            Kind::Book(id) => match v.history.book(id) {
                Some(book) => (title(book, l10n), book_note(text, v, book, l10n, w, t)),
                None => (title_or_untitled("", l10n), vec![String::new()]),
            },
            Kind::Goal => (l10n.t("stats-goal-title").into_owned(), vec![l10n.t("stats-goal-note").into_owned()]),
            Kind::Filter => {
                let all = v.history.books(Filter::All).len();
                (l10n.t("stats-tab-books").into_owned(), vec![l10n.count("stats-books-count", all)])
            }
        }
    }

    fn plan(&self, text: &mut TextRenderer, v: &View, l10n: L10n, page: Rect, t: &Theme) -> Plan {
        let s = &t.sizes;
        let title_w = width(t) - 2 * s.pad_panel - 2 * px(t, 8);
        let (title, notes) = self.head(text, v, l10n, title_w, t);
        let lines = lines(text, &title, t.text.row_title, title_w);
        let detail = t.text.detail.line;
        let head = px(t, 60).max(detail + px(t, 16)) + wrapped_h(lines as i32, t.text.row_title);
        let head = head + (notes.len() as i32 - 1).max(0) * detail;
        let pad = s.pad_panel + t.mm(1.85);
        // What is left for the rows of a list, beside parts of these heights.
        let left = |parts: &[i32]| page.h - pad - parts.iter().map(|h| h + s.gap).sum::<i32>();
        let mut parts = vec![(Part::Head, head)];
        match &self.kind {
            Kind::Day(day) => {
                let books = v.history.day_books(*day).len();
                let row = day_row_h(t);
                let fit = |room: i32| (((room + s.gap) / (row + s.gap)).max(1) as usize).min(DAY_ROWS);
                let one = fit(left(&[head]));
                let per_page = if books <= one { one } else { fit(left(&[head, s.nav_h])) };
                let pages = books.div_ceil(per_page).max(1);
                let page = self.page.min(pages - 1);
                // The buttons stay where they are on a last page with fewer.
                let shown = if pages > 1 { per_page } else { books };
                parts.extend((0..shown).map(|i| (Part::Book(page * per_page + i), row)));
                if pages > 1 {
                    parts.push((Part::Pager, t.target));
                }
                Plan { parts, per_page, pages }
            }
            Kind::Book(id) => {
                let sessions = v.history.session_indices(id).len();
                let openable = v.shelf.openable(id).is_some();
                let has_buttons = openable || sessions > 0 || self.from.is_some();
                let buttons = has_buttons.then_some((Part::Buttons, s.tile_h));
                if sessions == 0 {
                    parts.push((Part::Untimed, t.target));
                    parts.extend(buttons);
                    return Plan { parts, per_page: 1, pages: 1 };
                }
                let stats = stats_h(t);
                let room = left(&[head, stats, t.target, s.tile_h]);
                let fit = ((room - sessions_h(0, t)) / session_h(t)).clamp(1, SESSIONS as i32) as usize;
                let pages = sessions.div_ceil(fit);
                let shown = if pages > 1 { fit } else { sessions };
                parts.extend([(Part::Stats, stats), (Part::Sessions, sessions_h(shown as i32, t))]);
                if pages > 1 {
                    parts.push((Part::Pager, t.target));
                }
                parts.extend(buttons);
                Plan { parts, per_page: fit, pages }
            }
            Kind::Goal => {
                parts.extend([(Part::Choices, t.target), (Part::Steps, t.target)]);
                Plan { parts, per_page: 1, pages: 1 }
            }
            Kind::Filter => {
                parts.push((Part::Choices, t.target));
                Plan { parts, per_page: 1, pages: 1 }
            }
        }
    }

    /// `page` is the screen between the status bar and the bottom bar.
    pub fn draw(&mut self, cx: &mut DrawCx, v: &View, covers: &mut Covers, goal: &mut GoalControl, page: Rect) {
        let t = cx.theme;
        let plan = self.plan(cx.text, v, cx.l10n, page, t);
        self.pages = plan.pages;
        self.page = self.page.min(plan.pages - 1);
        let heights: Vec<i32> = plan.parts.iter().map(|&(_, h)| h).collect();
        let gaps = t.sizes.gap * (heights.len() as i32 - 1);
        let h = heights.iter().sum::<i32>() + gaps + t.sizes.pad_panel + t.mm(1.85);
        let shape = SidePanel::new(self.side, From::Bottom, width(t), h, page, t);
        shape.draw(cx);
        self.rect = shape.rect();
        self.rows.clear();
        let books = self.day().map(|day| v.history.day_books(day)).unwrap_or_default();
        let mut tiles = 0;
        for (&(part, _), row) in plan.parts.iter().zip(shape.rows(&heights, t)) {
            match part {
                Part::Head => self.draw_head(cx, v, row),
                Part::Book(i) => {
                    let Some(book) = books.get(i) else { continue };
                    let down = self.row_press == Some(self.rows.len()) && self.press.is_down();
                    draw_day_book(cx, v, covers, book, row, down);
                    self.rows.push((book.book.id.to_owned(), row));
                }
                Part::Stats => draw_stats(cx, v, self.book(), row),
                Part::Untimed => {
                    cx.canvas.fill_rounded_rect(row, t.sizes.radius_tile as f32, PAPER);
                    let inner = row.inset_xy(px(t, 26), 0);
                    cx.label(&cx.l10n.t("stats-no-time-logged"), t.text.detail, INK_SOFT, inner, HAlign::Left);
                }
                Part::Sessions => draw_sessions(cx, v, self.book(), self.page * plan.per_page, plan.per_page, row),
                Part::Pager => self.draw_pager(cx, row),
                Part::Steps => draw_steps(cx, goal, row),
                Part::Choices | Part::Buttons => {
                    let choices = self.tiles_of(part, v, goal, cx.l10n);
                    let cells = row.columns(choices.len().max(1), t.sizes.gap);
                    for ((what, tile), cell) in choices.into_iter().zip(cells) {
                        // The tile that was there keeps its finger.
                        if self.tiles.get(tiles).is_some_and(|(old, _)| *old == what) {
                            self.tiles[tiles].1.on = tile.on;
                        } else {
                            self.tiles.truncate(tiles);
                            self.tiles.push((what, tile));
                        }
                        self.tiles[tiles].1.place(cell);
                        self.tiles[tiles].1.draw(cx);
                        tiles += 1;
                    }
                }
            }
        }
        self.tiles.truncate(tiles);
    }

    fn tiles_of(&self, part: Part, v: &View, goal: &GoalControl, l10n: L10n) -> Vec<(Do, Tile)> {
        match (part, &self.kind) {
            (Part::Choices, Kind::Goal) => {
                let name = |kind| match kind {
                    GoalKind::Time => l10n.t("stats-goal-kind-time"),
                    GoalKind::Pages => l10n.t("stats-goal-kind-pages"),
                };
                let tile = |kind| Tile::choice(name(kind)).switched(goal.kind == kind);
                GoalControl::KINDS.map(|kind| (Do::Save(GoalPick::Kind(kind)), tile(kind))).into()
            }
            (Part::Choices, _) => {
                let tile =
                    |key: &str, filter| (Do::List(filter), Tile::choice(l10n.t(key)).switched(v.filter == filter));
                vec![tile("stats-filter-all", Filter::All), tile("stats-filter-finished", Filter::Finished)]
            }
            (_, Kind::Book(id)) => {
                let open = Tile::new(Icon::BookOpen, l10n.t("library-action-open"));
                let reset = Tile::new(Icon::Sync, l10n.t("stats-reset"));
                let timed = v.history.book(id).is_some_and(|b| b.sessions > 0);
                let open = v.shelf.openable(id).is_some().then_some((Do::Open, open));
                let mut tiles: Vec<_> = open.into_iter().chain(timed.then_some((Do::Reset, reset))).collect();
                if self.from.is_some() {
                    let back = (Do::Back, Tile::new(Icon::ArrowLeft, l10n.t("library-back")));
                    tiles.insert(if self.side == Side::Left { 0 } else { tiles.len() }, back);
                }
                tiles
            }
            _ => Vec::new(),
        }
    }

    fn draw_head(&self, cx: &mut DrawCx, v: &View, row: Rect) {
        let t = cx.theme;
        let inner = Rect::new(row.x + px(t, 8), row.y + px(t, 4), row.w - 2 * px(t, 8), row.h);
        let (heading, notes) = self.head(cx.text, v, cx.l10n, inner.w, t);
        let n = draw_wrapped(cx, &heading, t.text.row_title, INK, inner);
        let line = t.text.detail.line;
        let mut under = Rect::new(inner.x, inner.y + wrapped_h(n as i32, t.text.row_title), inner.w, line);
        for note in &notes {
            cx.label(note, t.text.detail, INK_SOFT, under, HAlign::Left);
            under = under.moved(0, line);
        }
    }

    fn draw_pager(&mut self, cx: &mut DrawCx, row: Rect) {
        let t = cx.theme;
        let w = px(t, 130);
        let (left, right) = (row.split_left(w).0, row.split_right(w).0);
        for (tile, rect, on) in [(0, left, self.page > 0), (1, right, self.page + 1 < self.pages)] {
            self.arrows[tile].place(rect);
            self.arrows[tile].dimmed = !on;
            self.arrows[tile].draw(cx);
        }
        let (page, pages) = ((self.page + 1).to_string(), self.pages.to_string());
        let count = cx.l10n.fmt("pager-counter", &[("current", page.into()), ("total", pages.into())]);
        cx.label(&count, t.text.detail, INK, row, HAlign::Center);
    }
}

fn width(t: &Theme) -> i32 {
    px(t, 580)
}

fn day_row_h(t: &Theme) -> i32 {
    px(t, 156).max(3 * t.text.detail.line + px(t, 20))
}

fn session_h(t: &Theme) -> i32 {
    px(t, 90).max(t.text.detail.line)
}

/// The white tile around `n` sessions.
fn sessions_h(n: i32, t: &Theme) -> i32 {
    // The design has room for three in 314 px.
    n * session_h(t) + px(t, 44)
}

fn stats_h(t: &Theme) -> i32 {
    2 * (t.text.row_title.line + t.text.detail.line) + px(t, 18 + 2 * 22)
}

/// `Arthur Conan Doyle, 64%`, or on two lines where `w` is too little for that:
/// only the author may be cut.
pub(super) fn book_note(
    text: &mut TextRenderer,
    v: &View,
    book: &BookLine,
    l10n: L10n,
    w: i32,
    t: &Theme,
) -> Vec<String> {
    let mut state = status(book, v.shelf, l10n);
    if let Some(&day) = book.finished_dates.last().filter(|_| book.finished) {
        let date = short_date(day, v.history.today(), l10n);
        state = l10n.fmt("stats-finished-on", &[("date", date.into())]);
    }
    if book.authors.trim().is_empty() {
        return vec![state];
    }
    let author = crate::gfx::isolate_bidi(&book.authors);
    let both = l10n.fmt("stats-author-status", &[("author", author.into()), ("status", state.as_str().into())]);
    if text.width(&both, t.text.detail.style) <= w as f32 { vec![both] } else { vec![book.authors.clone(), state] }
}

/// The lines `text` takes at `width`: one or two.
fn lines(text: &mut TextRenderer, what: &str, style: LineStyle, width: i32) -> usize {
    text.line_starts(what, style.style, width).len().min(2)
}

/// From a title's first line to its second, closer than two lines of a list.
fn second_step(style: LineStyle) -> i32 {
    style.line * 12 / 13
}

fn wrapped_h(lines: i32, style: LineStyle) -> i32 {
    style.line + (lines - 1) * second_step(style)
}

/// `text` in one line or two, the second cut with "…". How many it took.
fn draw_wrapped(cx: &mut DrawCx, text: &str, style: LineStyle, ink: u8, rect: Rect) -> usize {
    let starts = cx.text.line_starts(text, style.style, rect.w);
    let line = Rect { h: style.line, ..rect };
    let second = starts.get(1).copied().unwrap_or(text.len());
    cx.label(text[..second].trim_end(), style, ink, line, HAlign::Left);
    if second == text.len() {
        return 1;
    }
    cx.label(&text[second..], style, ink, line.moved(0, second_step(style)), HAlign::Left);
    2
}

fn semibold(style: LineStyle) -> LineStyle {
    LineStyle { style: style.style.weight(Weight::SemiBold), ..style }
}

fn draw_day_book(cx: &mut DrawCx, v: &View, covers: &mut Covers, book: &DayBook, row: Rect, down: bool) {
    let t = cx.theme;
    let (fill, ink, soft) = if down { (INK_FILL, PAPER, PAPER) } else { (PAPER, INK, INK_SOFT) };
    cx.canvas.fill_rounded_rect(row, t.sizes.radius_tile as f32, fill);
    if down {
        cx.hint(row, RefreshMode::Fast);
    }
    let cover_h = px(t, 120).min(row.h - px(t, 16));
    let cover = Rect::new(row.x + px(t, 16), row.y + (row.h - cover_h) / 2, cover_h * 2 / 3, cover_h);
    let authors = v.history.book(book.book.id).map_or("", |b| b.authors.as_str());
    draw_cover(cx, v.shelf, covers, Named { id: book.book.id, title: book.book.title, authors }, cover);
    let x = cover.right() + px(t, 22);
    let w = row.right() - px(t, 22) - x;
    let name = title_or_untitled(book.book.title, cx.l10n);
    let (style, line) = (semibold(t.text.detail), t.text.detail.line);
    let n = lines(cx.text, &name, style, w) as i32;
    let text = Rect::new(x, row.y + (row.h - wrapped_h(n, style) - line) / 2, w, line);
    draw_wrapped(cx, &name, style, ink, text);
    let time = duration(book.book.totals.secs, cx.l10n);
    let args = [("time", time.clone().into()), ("from", book.from.h24().into()), ("to", book.to.h24().into())];
    let forms = [cx.l10n.fmt("stats-time-range", &args), time];
    let form = first_fitting(cx.text, &forms, t.text.detail.style, w);
    cx.label(form, t.text.detail, soft, text.moved(0, wrapped_h(n, style)), HAlign::Left);
}

/// A book's time, days, pages and, when it is known, pace.
fn draw_stats(cx: &mut DrawCx, v: &View, book: Option<&str>, row: Rect) {
    let (t, l10n) = (cx.theme, cx.l10n);
    cx.canvas.fill_rounded_rect(row, t.sizes.radius_tile as f32, PAPER);
    let Some(book) = book.and_then(|id| v.history.book(id)) else { return };
    let mut stats = vec![
        (clock_duration(book.totals.secs, l10n), l10n.t("stats-book-read").into_owned()),
        (book.days_read.to_string(), l10n.count("stats-book-days", book.days_read as usize)),
        (grouped(book.totals.pages, l10n), l10n.count("stats-book-pages", book.totals.pages as usize)),
    ];
    if let Some(pace) = book.totals.words_per_min() {
        stats.push((grouped(u64::from(pace), l10n), l10n.t("stats-book-pace").into_owned()));
    }
    let (large, small) = (t.text.row_title, t.text.detail);
    let inner = row.inset_xy(px(t, 26), 0);
    let pair = large.line + small.line;
    let gap = px(t, 18).min((row.h - 2 * pair) / 3).max(0);
    let top = row.y + (row.h - 2 * pair - gap) / 2;
    for (i, (value, what)) in stats.into_iter().enumerate() {
        let cell = inner.columns(2, 0)[i % 2];
        let line = Rect::new(cell.x, top + (i / 2) as i32 * (pair + gap), cell.w, large.line);
        cx.label(&value, large, INK, line, HAlign::Left);
        cx.label(&what, small, INK_SOFT, Rect::new(line.x, line.bottom(), line.w, small.line), HAlign::Left);
    }
}

/// A page of a book's sessions, newest first: when each started and its time.
fn draw_sessions(cx: &mut DrawCx, v: &View, book: Option<&str>, first: usize, n: usize, row: Rect) {
    let (t, l10n) = (cx.theme, cx.l10n);
    cx.canvas.fill_rounded_rect(row, t.sizes.radius_tile as f32, PAPER);
    let Some(id) = book else { return };
    let indices = v.history.session_indices(id);
    let shown = &indices[first.min(indices.len())..(first + n).min(indices.len())];
    let inner = row.inset_xy(px(t, 26), 0);
    let h = session_h(t).min(row.h / n.max(1) as i32);
    let top = row.y + px(t, 8).min((row.h - h * n as i32) / 2);
    for (i, entry) in v.history.sessions_at(shown).iter().enumerate() {
        let line = Rect::new(inner.x, top + i as i32 * h, inner.w, h);
        if i > 0 {
            cx.fill(Rect { h: t.sizes.divider, ..line }, LINE);
        }
        let date = short_date(entry.day, v.history.today(), l10n);
        let start = [("date", date.into()), ("time", entry.times().0.h24().into())];
        cx.label(&l10n.fmt("stats-session-start", &start), semibold(t.text.detail), INK, line, HAlign::Left);
        cx.label(&duration(entry.session.secs, l10n), t.text.detail, INK_SOFT, line, HAlign::Right);
    }
}

/// − 30 min +.
fn draw_steps(cx: &mut DrawCx, goal: &mut GoalControl, row: Rect) {
    let t = cx.theme;
    goal.steps.place(row, px(t, 130));
    let (less, value, more) = goal.steps.parts();
    let pressed = goal.steps.pressed();
    for (rect, step, on) in [(less, Step::Less, goal.steps.can_less), (more, Step::More, goal.steps.can_more)] {
        let down = pressed == Some(step);
        let (fill, ink) = match (down, on) {
            (true, _) => (INK_FILL, PAPER),
            (_, true) => (PAPER, INK),
            _ => (PAPER, INK_OFF),
        };
        cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, fill);
        if down {
            cx.hint(rect, RefreshMode::Fast);
        }
        let (long, thick) = (px(t, 34), px(t, 4));
        cx.fill(Rect::centered(rect.center(), long, thick), ink);
        if step == Step::More {
            cx.fill(Rect::centered(rect.center(), thick, long), ink);
        }
    }
    let label = goal.label(cx.l10n);
    let style = goal_style(cx.text, &label, value.w, t);
    cx.label(&label, style, INK, value, HAlign::Center);
}

/// The goal between its buttons, a little smaller where a language needs it.
pub(super) fn goal_style(text: &mut TextRenderer, label: &str, w: i32, t: &Theme) -> LineStyle {
    let line = t.text.row_title;
    LineStyle { style: shrink_to_fit(text, label, line.style, w), ..line }
}
