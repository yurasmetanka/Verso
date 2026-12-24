//! Places from Amazon's reader for the whole library at once
//! (`koreader::bulk`): which of them Verso takes, and how a book's record
//! holds one until the book opens. No layout engine runs in the import, so a
//! place in a text is saved as its words, and found as the book opens.
use super::{Found, Place, Saved, TextPlace, look_up, newest, read_place};
use crate::document::{Position, pdf};
use crate::koreader::marks_finished;
use crate::store::BookState;
use anyhow::Result;
use std::path::Path;

/// What starts a [`Position`] that is words to find: then how many visible
/// characters come before, `:` and the words.
const WORDS: &str = "amazon:";
/// The progress from which a place is at the book's end. Never 100%: the place
/// is where the last page starts, with a page or a short back matter after it.
/// 42 finished books on a Kindle were at 99.3% to 99.95%, the next at 91%.
const END: u32 = 9_900;

/// How a place of Amazon's compares with Verso's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Import {
    /// The book has no place in Verso.
    NotStarted,
    /// Read on in Amazon's reader since.
    Newer,
    /// Answered, imported or written by Verso.
    Known,
    /// Read on in Verso since.
    Older,
}
fn compare(state: &BookState, raw: &str, modified: u64) -> Import {
    let seen = state.amazon_seen.as_ref();
    if state.position.0.is_empty() {
        Import::NotStarted
    } else if seen.is_some_and(|s| s.position.0 == raw || (modified <= s.modified && !s.position.0.is_empty())) {
        Import::Known
    // Not `is_new`: a place that waits for an answer may be from before the
    // book was read on in Verso. Opening the book still offers it.
    } else if modified > state.last_opened {
        Import::Newer
    } else {
        Import::Older
    }
}

/// Whether Amazon's reader keeps a file of places for the book.
pub fn has_place(book: &Path) -> bool {
    newest(book).is_ok_and(|file| file.is_some())
}

/// Whether a known place at the end still has to mark its book finished:
/// earlier imports only took the place. Not once the book's status
/// was set in Verso.
fn awaits_finish(state: &BookState) -> bool {
    state.progress >= END && state.status_at == 0 && !state.finished && !state.did_not_finish
}

/// The place Amazon's reader has for a book and how it compares, looked up in
/// the book only when Verso may take something from it. None without one.
pub fn find(book: &Path, state: &BookState, cancelled: &dyn Fn() -> bool) -> Result<Option<(Import, Option<Saved>)>> {
    let Some((path, modified)) = newest(book)? else { return Ok(None) };
    let Some(raw) = read_place(&path)? else { return Ok(None) };
    match compare(state, &raw, modified) {
        found @ (Import::NotStarted | Import::Newer) => {
            Ok(look_up(book, &path, raw, modified, cancelled)?.map(|saved| (found, Some(saved))))
        }
        Import::Known if awaits_finish(state) => {
            let saved = look_up(book, &path, raw, modified, cancelled)?;
            Ok(Some((Import::Known, saved.filter(|saved| progress(saved) >= END))))
        }
        found => Ok(Some((found, None))),
    }
}

fn progress(saved: &Saved) -> u32 {
    (saved.found.percent.clamp(0.0, 1.0) * 10_000.0).round() as u32
}

/// The book's record with the place taken; None when there is nothing to
/// take. The time is Amazon's, so Continue reading and Recent follow it. A
/// place at the end marks the book finished then, by KOReader's rule
/// ([`marks_finished`]); a finished book stays finished.
pub fn decide(state: &BookState, saved: &Saved) -> Option<BookState> {
    let at_end = progress(saved) >= END;
    let mut next = match compare(state, &saved.raw.0, saved.modified) {
        Import::NotStarted | Import::Newer => with_place(state, saved),
        Import::Known if at_end && awaits_finish(state) => state.clone(),
        Import::Known | Import::Older => return None,
    };
    if at_end && marks_finished(state, saved.modified) {
        next.mark_finished(true, saved.modified);
    }
    Some(next)
}

fn with_place(state: &BookState, saved: &Saved) -> BookState {
    BookState {
        position: opening(&saved.found),
        progress: progress(saved),
        // Known once the book is laid out.
        raw_progress: None,
        reading_info: None,
        page: 0,
        last_opened: saved.modified,
        hidden_from_continue: false,
        amazon_seen: Some(saved.seen()),
        ..state.clone()
    }
}

/// The position to open at for a place found.
pub fn opening(found: &Found) -> Position {
    match &found.place {
        Place::Page(page) => pdf::position(*page, 0),
        Place::Text(place) => Position(format!("{WORDS}{}:{}", place.before, place.text)),
        Place::Unknown => Position(format!("{WORDS}0:")),
    }
}
/// The words `position` stands for, when it is one of [`opening`]'s. Without
/// any, only the progress saved with it is known.
pub fn text_of(position: &Position) -> Option<TextPlace> {
    let (before, text) = position.0.strip_prefix(WORDS)?.split_once(':')?;
    Some(TextPlace { before: before.parse().ok()?, text: text.to_owned() })
}
