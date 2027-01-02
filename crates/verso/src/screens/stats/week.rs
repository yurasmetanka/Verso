//! Reading Stats' Week: a sentence about it, the days in a row, and a bar per
//! day made of the covers of the books read that day, each as tall as its
//! share, the most read at the bottom.

use super::covers::Covers;
use super::page::{Hit, View, beside_chart, is_wide, px, spaces};
use super::sentence;
use super::shelf::{Named, draw_cover, round_top};
use super::words::{bar_amount, days_in_a_row, pages, short_weekday, weekday};
use crate::geom::Rect;
use crate::gfx::{HAlign, StyledParagraph, TextRenderer, TextStyle, Weight};
use crate::i18n::L10n;
use crate::screens::books::cover_outline;
use crate::stats::Day;
use crate::stats::aggregate::{Measure, Period, pieces};
use crate::ui::theme::{INK, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::tile::first_fitting;

/// A bar is as tall as the space at this much or more, so a week of short
/// days doesn't look like a week of long ones.
const FULL_MINS: u64 = 30;
const FULL_PAGES: u64 = 20;

pub struct Layout {
    pub sentence: Rect,
    /// The lines the sentence may have.
    lines: usize,
    /// Under a sentence of that many lines: the days in a row and the pages,
    /// or with the chart beside it one under the other.
    small: Vec<Rect>,
    /// The black line the bars stand on.
    base: Rect,
    /// The days' columns, Monday first.
    columns: Vec<Rect>,
    /// The tallest a bar can be.
    bar_h: i32,
    bar_w: i32,
}

impl Layout {
    pub fn new(t: &Theme, body: Rect) -> Self {
        let line = t.text.author.line;
        if is_wide(body) {
            let (left, right) = beside_chart(t, body);
            let text = t.text.sentence.line * sentence::LINES_BESIDE as i32;
            let sentence = Rect::new(right.x, right.y + px(t, 16), right.w, text);
            let small = Rect::new(right.x, sentence.bottom() + px(t, 18), right.w, line);
            let base_y = left.bottom() - line - 2 * px(t, 16);
            let small = vec![small, small.moved(0, line)];
            return Self::bars(t, left, (sentence, sentence::LINES_BESIDE, small), left.y, base_y);
        }
        let text = t.text.sentence.line * sentence::LINES as i32;
        // The bars give way before the spaces do, down to this.
        let bars = px(t, 600);
        let labels = px(t, 4) + t.text.row_title.line + px(t, 16) + line;
        let left = body.h - text - line - labels - bars;
        let [above, before_line, before_bars, below] = spaces(t, [22, 18, 60, 78], left);
        let sentence = Rect::new(body.x, body.y + above, body.w, text);
        let small = Rect::new(body.x, sentence.bottom() + before_line, body.w, line);
        let base_y = body.bottom() - line - px(t, 16) - below;
        let columns = Rect::new(body.x, small.bottom(), body.w, body.bottom() - small.bottom());
        Self::bars(t, columns, (sentence, sentence::LINES, vec![small]), small.bottom() + before_bars, base_y)
    }

    /// The days' bars in `area`, standing at `base_y`, the highest with its
    /// amount under `top`.
    fn bars(t: &Theme, area: Rect, (sentence, lines, small): (Rect, usize, Vec<Rect>), top: i32, base_y: i32) -> Self {
        let base = Rect::new(area.x, base_y, area.w, t.hairline);
        let top = top + t.text.row_title.line + px(t, 4);
        let columns = area.columns(7, 0);
        let bar_w = px(t, 144).min(columns[0].w - t.sizes.gap);
        Self { sentence, lines, small, base, columns, bar_h: (base_y - top).clamp(1, px(t, 740)), bar_w }
    }

    fn bar(&self, weekday: usize, h: i32) -> Rect {
        let column = self.columns[weekday];
        Rect::new(column.x + (column.w - self.bar_w) / 2, self.base.y - h, self.bar_w, h)
    }

    fn day_label(&self, weekday: usize, t: &Theme) -> Rect {
        Rect { y: self.base.y + px(t, 16), h: t.text.author.line, ..self.columns[weekday] }
    }
}

/// How tall each day's bar is, out of `bar_h`.
fn heights(v: &View, week: Period, bar_h: i32) -> [i32; 7] {
    let measure = v.goal.measure;
    let amount = |i: i64| {
        let totals = v.history.totals_on(Day(week.first.0 + i));
        let read = if measure == Measure::Time { totals.secs } else { totals.pages };
        (totals.secs > 0).then_some(read)
    };
    let full = if measure == Measure::Time { FULL_MINS * 60 } else { FULL_PAGES };
    let most = (0..7).filter_map(amount).max().unwrap_or(0).max(full);
    std::array::from_fn(|i| {
        // A day read in at all has a bar to tap.
        amount(i as i64).map_or(0, |a| ((a * bar_h as u64 / most) as i32).max(bar_h / 60 + 1))
    })
}

/// The heights of a bar's pieces, `gap` apart, the biggest first. A small one
/// takes what it needs to be seen from the biggest.
fn piece_heights(weights: &[u64], h: i32, gap: i32) -> Vec<i32> {
    let room = (h - gap * (weights.len() as i32 - 1)).max(1);
    let all = weights.iter().sum::<u64>().max(1);
    let mut heights: Vec<i32> = weights.iter().map(|w| ((w * room as u64 / all) as i32).max(3 * gap)).collect();
    let rest: i32 = heights.iter().skip(1).sum();
    if let Some(first) = heights.first_mut() {
        *first = room - rest;
    }
    // No room for them all: the whole bar is the book most read.
    if heights.first().is_some_and(|&first| first < 3 * gap) { vec![h] } else { heights }
}

/// Days with reading, by their bar and its labels.
pub fn targets(t: &Theme, v: &View, week: Period) -> Vec<(Rect, Hit)> {
    let l = Layout::new(t, v.body);
    let read = heights(v, week, l.bar_h);
    let day = |i: usize| (l.columns[i], Hit::Day(Day(week.first.0 + i as i64)));
    (0..7).filter(|&i| read[i] > 0).map(day).collect()
}

/// The bars of those days, in their order.
pub fn bars(t: &Theme, v: &View, week: Period) -> Vec<Rect> {
    let l = Layout::new(t, v.body);
    let read = heights(v, week, l.bar_h).into_iter().enumerate();
    read.filter(|&(_, h)| h > 0).map(|(i, h)| l.bar(i, h)).collect()
}

/// The sentence about a week with reading.
pub fn sentence(text: &mut TextRenderer, t: &Theme, v: &View, week: Period, l10n: L10n) -> Option<StyledParagraph> {
    let secs = v.history.summary(week).totals.secs;
    let found = v.history.highlights(week);
    let current = week.contains(v.history.today());
    let title = found.book.map(|b| super::words::title_or_untitled(b.title, l10n));
    let what = sentence::Week { current, secs, part: found.part, book: title.as_deref() };
    let l = Layout::new(t, v.body);
    (secs > 0).then(|| sentence::compose(text, what, (l.sentence.w, l.lines), t, l10n))
}

/// `8 days in a row, 115 pages`, on as many `lines`: the days only for this
/// week, from two.
fn small_lines(v: &View, week: Period, lines: usize, l10n: L10n) -> Vec<String> {
    let read = v.history.summary(week).totals.pages;
    let current = week.contains(v.history.today());
    let row = Some(v.history.streaks(v.goal).current).filter(|&n| current && n > 1).map(|n| days_in_a_row(n, l10n));
    let read = (read > 0).then(|| pages(read, l10n));
    match (row, read) {
        (Some(row), Some(read)) if lines == 1 => {
            vec![l10n.fmt("stats-week-line", &[("streak", row.into()), ("pages", read.into())])]
        }
        (row, read) => row.into_iter().chain(read).collect(),
    }
}

pub fn draw(cx: &mut DrawCx, v: &View, covers: &mut Covers, week: Period, said: Option<&StyledParagraph>) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let l = Layout::new(t, v.body);
    let current = week.contains(v.history.today());
    let style = t.text.sentence;
    let lines = match said {
        Some(said) => {
            sentence::draw(cx, said, l.sentence);
            sentence::lines(cx.text, said, l.sentence.w).min(l.lines)
        }
        None => {
            let nothing = l10n.t(if current { "stats-week-nothing" } else { "stats-week-nothing-past" });
            let lines = cx.text.wrap(&nothing, style.style, l.sentence.w, l.lines).lines;
            for (i, line) in (0..).zip(&lines) {
                let rect = Rect { y: l.sentence.y + i * style.line, h: style.line, ..l.sentence };
                cx.label(&line.text, style, INK, rect, HAlign::Left);
            }
            lines.len()
        }
    };
    // Right under a shorter sentence too.
    let up = (l.lines - lines) as i32 * style.line;
    for (line, rect) in small_lines(v, week, l.small.len(), l10n).iter().zip(&l.small) {
        cx.label(line, t.text.author, INK_SOFT, rect.moved(0, -up), HAlign::Left);
    }
    let heights = heights(v, week, l.bar_h);
    for (i, h) in heights.into_iter().enumerate() {
        let day = Day(week.first.0 + i as i64);
        if h > 0 {
            draw_bar(cx, v, covers, day, l.bar(i, h));
        }
        let (mut style, mut label, mut ink) = (t.text.author, short_weekday(weekday(day), l10n), INK_SOFT);
        let rect = l.day_label(i, t);
        if day == v.history.today() {
            (style.style, ink) = (style.style.weight(Weight::SemiBold), INK);
            label = today_label(cx.text, label, style.style, rect.w, l10n);
        }
        cx.label(&label, style, ink, rect, HAlign::Center);
    }
    cx.fill(l.base, INK);
}

/// "Today", or its weekday where the word is wider than the day's column.
pub(super) fn today_label(text: &mut TextRenderer, weekday: String, style: TextStyle, w: i32, l10n: L10n) -> String {
    first_fitting(text, &[l10n.t("stats-today").into_owned(), weekday], style, w).to_owned()
}

/// A day's bar with its amount above, in a ring while its panel is open.
fn draw_bar(cx: &mut DrawCx, v: &View, covers: &mut Covers, day: Day, bar: Rect) {
    let t = cx.theme;
    let (gap, radius) = (px(t, 4), px(t, 14));
    let mut above = bar.y;
    if v.day == Some(day) {
        let out = t.sizes.ring + gap;
        let ring = Rect::new(bar.x - out, bar.y - out, bar.w + 2 * out, bar.h + out);
        cx.fill(ring, INK);
        round_top(cx, ring, px(t, 22), 0);
        let inner = Rect::new(ring.x + t.sizes.ring, ring.y + t.sizes.ring, bar.w + 2 * gap, bar.h + gap);
        cx.fill(inner, PAPER);
        for (corner, x) in
            [(crate::gfx::Corner::TopLeft, inner.x), (crate::gfx::Corner::TopRight, inner.right() - px(t, 16))]
        {
            let square = Rect::new(x, inner.y, px(t, 16), px(t, 16));
            cx.canvas.fill_inward_corner(square, corner, INK);
        }
        above = ring.y;
    }
    let label = t.text.row_title;
    let wide = bar.w + 2 * px(t, 20);
    let amount = bar_amount(&v.history.totals_on(day), v.goal.measure, cx.l10n);
    let line = Rect::new(bar.center().x - wide / 2, above - label.line - px(t, 4), wide, label.line);
    cx.label(&amount, label, INK, line, HAlign::Center);

    let books = v.history.books_read(day, day);
    let pieces = pieces(&books, v.goal.measure);
    let weights: Vec<u64> = pieces.iter().map(|&(_, w)| w).collect();
    let mut bottom = bar.bottom();
    let mut top = bar;
    for ((id, _), h) in pieces.iter().zip(piece_heights(&weights, bar.h, gap)) {
        let piece = Rect::new(bar.x, bottom - h, bar.w, h);
        let line = v.history.book(id);
        let (title, authors) = line.map_or(("", ""), |b| (b.title.as_str(), b.authors.as_str()));
        draw_cover(cx, v.shelf, covers, Named { id, title, authors }, piece);
        (top, bottom) = (piece, piece.y - gap);
    }
    round_top(cx, top, radius, cover_outline(t));
}

#[cfg(test)]
mod tests {
    use super::piece_heights;

    #[test]
    fn a_bars_pieces_fill_it_and_a_small_one_can_be_seen() {
        assert_eq!(piece_heights(&[100], 740, 4), [740]);
        assert_eq!(piece_heights(&[60, 30], 304, 4), [200, 100]);
        assert_eq!(piece_heights(&[590, 5, 5], 608, 4), [576, 12, 12]);
        assert_eq!(piece_heights(&[10, 10, 10], 20, 4), [20], "too low for three");
        assert_eq!(piece_heights(&[0], 5, 4), [5]);
    }
}
