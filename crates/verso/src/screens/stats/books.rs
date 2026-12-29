//! Reading Stats' Books: every book read or finished, or only those finished,
//! most time first, with a bar against the first of them. A book finished
//! without time recorded here (before statistics, or imported from KOReader)
//! shows its finish date in place of the time.

use super::all_time::draw_bar;
use super::covers::Covers;
use super::month::ring;
use super::page::{Hit, View, draw_nothing, is_wide, px};
use super::shelf::{Named, Shelf, draw_cover};
use super::words::{duration, short_date, title};
use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::i18n::L10n;
use crate::stats::aggregate::BookLine;
use crate::ui::layout::list_columns;
use crate::ui::theme::{INK, INK_SOFT, LINE, Theme};
use crate::ui::widget::DrawCx;

/// The page's books and where each one is: down one column, then the next.
pub struct Layout {
    pub rows: Vec<Rect>,
    /// The rows of a column.
    per_column: usize,
}

impl Layout {
    pub fn new(t: &Theme, body: Rect) -> Self {
        let top = body.y + px(t, 16).min(body.h / 40);
        let h = row_h(t);
        let n = ((body.bottom() - top) / h).max(1);
        let columns = if is_wide(body) { list_columns(body, body.w, t) } else { 1 };
        let columns = body.columns(columns, t.sizes.margin_page);
        let rows = columns.iter().flat_map(|c| (0..n).map(move |i| Rect { y: top + i * h, h, ..*c })).collect();
        Self { rows, per_column: n as usize }
    }

    /// Books on a page.
    pub fn len(&self) -> usize {
        self.rows.len()
    }
}

/// Where in a row a cover goes, and the lines beside it.
struct Row {
    cover: Rect,
    title: Rect,
    note: Rect,
    bar: Rect,
}

fn text_h(t: &Theme) -> i32 {
    t.text.row_title.line + t.text.detail.line + px(t, 10) + px(t, 14)
}

fn row_h(t: &Theme) -> i32 {
    px(t, 168).max(text_h(t) + 2 * px(t, 14))
}

impl Row {
    fn new(row: Rect, t: &Theme) -> Self {
        let cover = Rect::new(row.x, row.y + (row.h - px(t, 132)) / 2, px(t, 88), px(t, 132));
        let x = row.x + px(t, 118);
        let y = row.y + (row.h - text_h(t)) / 2;
        let title = Rect::new(x, y, row.right() - x, t.text.row_title.line);
        let note = Rect::new(x, title.bottom(), title.w, t.text.detail.line);
        Self { cover, title, note, bar: Rect::new(x, note.bottom() + px(t, 10), title.w, px(t, 14)) }
    }
}

/// How far a book is: `64%`, `Finished`, or `Removed`.
pub fn status(book: &BookLine, shelf: &Shelf, l10n: L10n) -> String {
    if shelf.is_removed(&book.id) {
        l10n.t("stats-removed-tag").into_owned()
    } else if book.finished {
        l10n.t("stats-status-finished").into_owned()
    } else {
        format!("{}%", shelf.percent(&book.id).unwrap_or(0))
    }
}

fn shown<'a>(v: &View<'a>, page: usize, len: usize) -> Vec<&'a BookLine> {
    v.history.books(v.filter).into_iter().skip(page * len).take(len).collect()
}

pub fn targets(t: &Theme, v: &View, page: usize) -> Vec<(Rect, Hit)> {
    let l = Layout::new(t, v.body);
    let books = shown(v, page, l.len());
    l.rows.iter().zip(books).map(|(&row, b)| (row, Hit::Book(b.id.clone()))).collect()
}

/// The covers in those rows.
pub fn covers(t: &Theme, v: &View) -> Vec<Rect> {
    Layout::new(t, v.body).rows.iter().map(|&row| Row::new(row, t).cover).collect()
}

pub fn draw(cx: &mut DrawCx, v: &View, covers: &mut Covers, page: usize) {
    let (t, l10n) = (cx.theme, cx.l10n);
    let l = Layout::new(t, v.body);
    let books = shown(v, page, l.len());
    if books.is_empty() {
        draw_nothing(cx, &l10n.t("stats-books-empty-finished"), v.body);
        return;
    }
    let most = v.history.books(v.filter).iter().map(|b| b.totals.secs).max().unwrap_or(0).max(1);
    for (i, (book, &rect)) in books.iter().zip(&l.rows).enumerate() {
        if i % l.per_column > 0 {
            cx.fill(Rect { h: t.sizes.divider, ..rect }, LINE);
        }
        let row = Row::new(rect, t);
        let named = Named { id: &book.id, title: &book.title, authors: &book.authors };
        draw_cover(cx, v.shelf, covers, named, row.cover);
        if v.book == Some(book.id.as_str()) {
            ring(cx, row.cover);
        }
        let read = book.totals.secs > 0;
        let amount = match book.finished_dates.last() {
            _ if read => duration(book.totals.secs, l10n),
            Some(&day) => short_date(day, v.history.today(), l10n),
            None => String::new(),
        };
        let style = t.text.row_title;
        let amount_w = cx.text.width(&amount, style.style).ceil() as i32;
        let gap = if amount_w > 0 { px(t, 32) } else { 0 };
        let name = Rect { w: (row.title.w - amount_w - gap).max(0), ..row.title };
        cx.label(&title(book, l10n), style, INK, name, HAlign::Left);
        cx.label(&amount, style, INK, row.title, HAlign::Right);
        cx.label(&status(book, v.shelf, l10n), t.text.detail, INK_SOFT, row.note, HAlign::Left);
        if read {
            let w = (row.bar.w as u64 * book.totals.secs / most) as i32;
            draw_bar(cx, Rect { w: w.max(px(t, 8)), ..row.bar }, px(t, 7), INK);
        }
    }
}
