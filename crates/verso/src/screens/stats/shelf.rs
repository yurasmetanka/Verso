//! What Reading Stats knows of a book beyond its sessions: the library's
//! record (its cover, and whether it can be opened) and how far it is read.
//! A book deleted in Verso has neither, only the name the statistics keep.

use std::collections::HashMap;
use std::sync::Arc;

use super::covers::{Covers, Picture};
use super::words::title_or_untitled;
use crate::geom::Rect;
use crate::gfx::Corner;
use crate::library::covers::CoverImage;
use crate::library::{Book, Cover, LibraryIndex};
use crate::screens::books::{cover_outline, draw_title_card};
use crate::stats::aggregate::History;
use crate::store::{BookStateIds, Store};
use crate::ui::theme::{INK, PAPER};
use crate::ui::widget::DrawCx;

#[derive(Default)]
pub struct Shelf {
    library: Option<Arc<LibraryIndex>>,
    /// Indexes into the library's books; the first copy that can be opened.
    by_id: HashMap<String, usize>,
    kept: BookStateIds,
    /// Reading progress in percent, of the books kept.
    percents: HashMap<String, u32>,
}

/// The reading states of the history's books, from disk.
pub type Marks = (BookStateIds, HashMap<String, u32>);

/// Reads how far each book of `history` is read: off the main thread, with
/// the history.
pub fn read_marks(store: &Store, history: &History) -> Marks {
    let kept = store.saved_book_ids();
    let books = history.books(crate::stats::aggregate::Filter::All);
    let percent = |id: &str| kept.book(store, id).progress.min(10_000) / 100;
    let percents = books.iter().filter(|b| kept.contains(&b.id)).map(|b| (b.id.clone(), percent(&b.id))).collect();
    (kept, percents)
}

impl Shelf {
    pub fn set_marks(&mut self, (kept, percents): Marks) {
        (self.kept, self.percents) = (kept, percents);
    }

    /// Whether it has this very version of the library.
    pub fn has(&self, library: &Arc<LibraryIndex>) -> bool {
        self.library.as_ref().is_some_and(|own| Arc::ptr_eq(own, library))
    }

    /// The library as its worker last published it.
    pub fn set_library(&mut self, library: Option<Arc<LibraryIndex>>) {
        self.by_id.clear();
        for (i, book) in library.iter().flat_map(|l| l.books.iter().enumerate()) {
            let at = self.by_id.entry(book.id.clone()).or_insert(i);
            if book.available && library.as_ref().is_some_and(|l| !l.books[*at].available) {
                *at = i;
            }
        }
        self.library = library;
    }

    fn record(&self, id: &str) -> Option<&Book> {
        self.library.as_ref()?.books.get(*self.by_id.get(id)?)
    }

    /// The book, when it can be opened.
    pub fn openable(&self, id: &str) -> Option<&Book> {
        self.record(id).filter(|b| b.available)
    }

    /// Deleted in Verso: its reading state went with it, and the library has
    /// no such book.
    pub fn is_removed(&self, id: &str) -> bool {
        !self.kept.contains(id) && self.record(id).is_none()
    }

    /// What the pages show of the library's record of a book: its cover, and
    /// whether it can be opened. None without one.
    pub fn shown(&self, id: &str) -> Option<(Option<String>, bool)> {
        self.record(id).map(|book| (self.cover_key(id).map(str::to_owned), book.available))
    }

    pub fn percent(&self, id: &str) -> Option<u32> {
        self.percents.get(id).copied()
    }

    fn cover_key(&self, id: &str) -> Option<&str> {
        match &self.record(id)?.cover {
            Cover::Ready(key) => Some(key),
            _ => None,
        }
    }
}

/// A book as a page names it.
#[derive(Clone, Copy)]
pub struct Named<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub authors: &'a str,
}

/// The middle of the book's cover in `rect`, with the 2 px outline covers
/// have in the library. Until it is decoded only the outline shows; a book
/// without one has the library's drawn cover.
pub fn draw_cover(cx: &mut DrawCx, shelf: &Shelf, covers: &mut Covers, book: Named, rect: Rect) {
    draw_picture(cx, covers, shelf.cover_key(book.id), (book.title, book.authors), rect);
}

/// `draw_cover` for the stored cover `key` of a book by its title and authors.
pub(crate) fn draw_picture(
    cx: &mut DrawCx,
    covers: &mut Covers,
    key: Option<&str>,
    (title, authors): (&str, &str),
    rect: Rect,
) {
    let outline = cover_outline(cx.theme);
    match key.map(|key| covers.get(key, rect.w, rect.h)) {
        Some(Picture::Ready(CoverImage::Gray(image))) => {
            cx.canvas.blit_dithered_gray_picture(rect, image.as_raw(), rect.w as usize);
        }
        Some(Picture::Ready(image)) => image.blit(cx.canvas, rect),
        Some(Picture::Coming) => cx.fill(rect, PAPER),
        Some(Picture::Missing) | None => {
            cx.fill(rect, PAPER);
            // A thin slice of a bar has no room for words.
            if rect.h >= cx.theme.mm(6.0) {
                draw_title_card(cx, &title_or_untitled(title, cx.l10n), authors, rect, None, false);
            }
        }
    }
    cx.canvas.stroke_rounded_rect(rect, 0.0, outline as f32, INK);
}

/// Rounds the top corners of what is drawn in `rect`, keeping its outline of
/// `outline` px, on paper.
pub fn round_top(cx: &mut DrawCx, rect: Rect, radius: i32, outline: i32) {
    let r = radius.min(rect.w / 2).min(rect.h);
    let inner = r - outline;
    for (corner, x, inner_x) in
        [(Corner::TopLeft, rect.x, rect.x + outline), (Corner::TopRight, rect.right() - r, rect.right() - r)]
    {
        if inner > 0 {
            cx.canvas.fill_inward_corner(Rect::new(inner_x, rect.y + outline, inner, inner), corner, INK);
        }
        cx.canvas.fill_inward_corner(Rect::new(x, rect.y, r, r), corner, PAPER);
    }
}
