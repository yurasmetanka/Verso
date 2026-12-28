//! What Reading Stats' pages share: what they show (`View`), what a tap on
//! them means (`Hit`), and the large number at the top of Year and All time.
//!
//! The pages hold nothing. Each has a `Layout` made from the space it gets,
//! which both drawing it and finding what was tapped use.

use super::shelf::Shelf;
use super::words::grouped;
use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, TextStyle};
use crate::i18n::L10n;
use crate::stats::Day;
use crate::stats::aggregate::{Filter, Goal, History, mins};
use crate::ui::theme::{INK, INK_SOFT, Theme};
use crate::ui::widget::DrawCx;

/// What a page shows, and where.
pub struct View<'a> {
    pub history: &'a History,
    pub shelf: &'a Shelf,
    pub goal: Goal,
    /// The books listed under Books.
    pub filter: Filter,
    /// Between the title and the tabs, inside the page's margins.
    pub body: Rect,
    /// The day whose panel is open.
    pub day: Option<Day>,
    /// The book whose panel is open.
    pub book: Option<&'a str>,
}

/// What a tap on a page opens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hit {
    /// A day's panel.
    Day(Day),
    /// A book's panel.
    Book(String),
    /// The month that holds the day.
    Month(Day),
    /// The year that holds the day.
    Year(Day),
    /// Books, only those finished.
    Finished,
}

/// The one of `targets` under `p`.
pub fn hit(targets: Vec<(Rect, Hit)>, p: Point) -> Option<Hit> {
    targets.into_iter().find(|(rect, _)| rect.contains(p)).map(|(_, hit)| hit)
}

/// The design's pixels at 300 dpi, on this screen: the pages are drawn from
/// its measurements.
pub fn px(t: &Theme, design: i32) -> i32 {
    t.mm(design as f32 * 25.4 / 300.0)
}

/// The design's distances on this screen, all shrunk alike, to no less than
/// half, where only `left` is left for them.
pub fn spaces<const N: usize>(t: &Theme, design: [i32; N], left: i32) -> [i32; N] {
    let full = design.map(|d| px(t, d));
    let all = full.iter().sum::<i32>().max(1);
    if left >= all { full } else { full.map(|d| d * left.max(all / 2) / all) }
}

/// Two columns side by side on a screen that is wider than it is high.
pub fn is_wide(body: Rect) -> bool {
    body.w > body.h * 3 / 2
}

/// Such a screen's columns: the chart at the left, the words and the numbers
/// beside it.
pub fn beside_chart(t: &Theme, body: Rect) -> (Rect, Rect) {
    let gap = t.mm(4.0);
    let (left, right) = body.split_left((body.w - gap) * 58 / 100);
    (left, Rect::new(right.x + gap, right.y, right.w - gap, right.h))
}

/// The height of `draw_total` with its two lines beside the number.
pub fn total_h(t: &Theme) -> i32 {
    px(t, 140)
}

/// And with them under it, in a narrow column.
pub fn stacked_total_h(t: &Theme) -> i32 {
    total_h(t) + t.text.row_title.line + t.text.detail.line
}

/// A box whose centred capitals stand on `baseline`.
fn on_baseline(style: TextStyle, x: i32, w: i32, baseline: i32) -> Rect {
    let h = style.line_height() as i32;
    // Literata's capitals, as everywhere text is centred on them.
    Rect::new(x, baseline - (style.size * 0.35).round() as i32 - h / 2, w, h)
}

/// `307 hours`, large, with two lines at the right that end where it does,
/// or under it when `r` is higher.
pub fn draw_total(cx: &mut DrawCx, r: Rect, secs: u64, right: [&str; 2]) {
    let t = cx.theme;
    let l10n = cx.l10n;
    let m = mins(secs);
    // Under an hour it is the minutes that are large.
    let (n, key) = if m < 60 && m > 0 { (m, "stats-total-minutes") } else { ((m + 30) / 60, "stats-total-hours") };
    let number = grouped(n, l10n);
    let unit = l10n.count(key, n as usize);
    let (big, small) = (t.text.total.style.tracking(-0.015), t.text.total_unit.style);
    let stacked = r.h > total_h(t);
    let baseline = r.y + total_h(t) - px(t, 10);
    let w = cx.text.width(&number, big).ceil() as i32;
    cx.line(&number, big.gray(INK), on_baseline(big, r.x, w + px(t, 4), baseline), HAlign::Left);
    let x = r.x + w + px(t, 8);
    let unit_w = cx.text.width(&unit, small).ceil() as i32;
    cx.line(&unit, small.gray(INK), on_baseline(small, x, unit_w + px(t, 4), baseline), HAlign::Left);

    let (row, detail) = (t.text.row_title, t.text.detail);
    let left = if stacked { r.x } else { x + unit_w + t.mm(2.0) };
    let second = Rect::new(left, r.bottom() - detail.line, (r.right() - left).max(0), detail.line);
    let first = Rect { y: second.y - row.line, h: row.line, ..second };
    let align = if stacked { HAlign::Left } else { HAlign::Right };
    cx.label(right[0], row, INK, first, align);
    cx.label(right[1], detail, INK_SOFT, second, align);
}

/// Says that there is nothing to show, in the middle of `r`.
pub fn draw_nothing(cx: &mut DrawCx, text: &str, r: Rect) {
    let style = cx.theme.text.author;
    let line = Rect::new(r.x, r.y + (r.h - style.line) / 2, r.w, style.line);
    cx.label(text, style, INK_SOFT, line, HAlign::Center);
}

/// `This week`, `Last week`, `3 weeks ago`, by the keys of a span.
pub fn ago(n: i32, keys: [&str; 3], l10n: L10n) -> String {
    match n {
        ..=0 => l10n.t(keys[0]).into_owned(),
        1 => l10n.t(keys[1]).into_owned(),
        n => l10n.count(keys[2], n as usize),
    }
}
