//! What was typed, kept in `typed.json`: the keyboard's last language, and the
//! last searches in the library and in each book. All are small conveniences,
//! so a missing or damaged file reads as nothing and a failed write is only
//! logged.
//!
//! The record is read once, at first use, and changed in memory. A synced
//! write takes up to a second on the Kindle, so a short-lived `verso-typed`
//! thread does it: changes made meanwhile go into its next write. Quitting
//! waits for it (`flush`).
use super::atomic;
use crate::lock::MutexExt;
use crate::ui::widgets::KeyboardLayout;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// The searches kept in each list.
pub const MAX_SEARCHES: usize = 5;
/// The books whose searches are kept: the ones searched last.
const MAX_BOOKS: usize = 200;

/// Where something was searched for: each place has its own list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchedIn<'a> {
    Library,
    /// In the book with this id.
    Book(&'a str),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Record {
    #[serde(skip_serializing_if = "Option::is_none")]
    keyboard: Option<KeyboardLayout>,
    /// Searches in the library, newest first.
    library: Vec<String>,
    /// Searches in books, the book searched last first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    books: Vec<BookSearches>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct BookSearches {
    book: String,
    searches: Vec<String>,
}

impl Record {
    /// Field by field, so one bad value loses only itself.
    fn read(path: &Path) -> Self {
        let Some(value) = atomic::read::<serde_json::Value>(path) else { return Self::default() };
        let list = |value: &serde_json::Value| value.as_array().cloned().unwrap_or_default();
        let searches = |value: &serde_json::Value| {
            let mut searches = Vec::new();
            for text in list(value).iter().rev().filter_map(|text| text.as_str()) {
                remember(&mut searches, text);
            }
            searches
        };
        let mut record = Self {
            keyboard: KeyboardLayout::deserialize(&value["keyboard"]).ok(),
            library: searches(&value["library"]),
            books: Vec::new(),
        };
        for entry in list(&value["books"]) {
            let Some(book) = entry["book"].as_str() else { continue };
            let searches = searches(&entry["searches"]);
            if !searches.is_empty() && record.searches(SearchedIn::Book(book)).is_empty() {
                record.books.push(BookSearches { book: book.into(), searches });
            }
        }
        record.books.truncate(MAX_BOOKS);
        record
    }

    fn searches(&self, place: SearchedIn) -> &[String] {
        match place {
            SearchedIn::Library => &self.library,
            SearchedIn::Book(id) => self.books.iter().find(|b| b.book == id).map_or(&[], |b| &b.searches),
        }
    }

    /// Puts `searches` in place of the ones there. A book's go first among
    /// the books.
    fn set_searches(&mut self, place: SearchedIn, searches: Vec<String>) {
        match place {
            SearchedIn::Library => self.library = searches,
            SearchedIn::Book(id) => {
                self.books.retain(|b| b.book != id);
                if !searches.is_empty() {
                    self.books.insert(0, BookSearches { book: id.into(), searches });
                    self.books.truncate(MAX_BOOKS);
                }
            }
        }
    }
}

/// Puts `words` first in `searches`. The same words, whatever their capitals
/// and spaces, are kept once, as typed last.
fn remember(searches: &mut Vec<String>, words: &str) {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.is_empty() {
        return;
    }
    let same = words.to_lowercase();
    searches.retain(|kept| kept.to_lowercase() != same);
    searches.insert(0, words);
    searches.truncate(MAX_SEARCHES);
}

#[derive(Default)]
struct State {
    /// None until first used.
    record: Option<Record>,
    /// Changed since the last write began.
    dirty: bool,
    /// A writer is running and will look at `dirty` again.
    writing: bool,
    writer: Option<JoinHandle<()>>,
}

/// A handle; clones share the record.
#[derive(Clone)]
pub struct Typed {
    path: PathBuf,
    state: Arc<Mutex<State>>,
}

impl Typed {
    pub(super) fn new(root: &Path) -> Self {
        Self { path: root.join("typed.json"), state: Default::default() }
    }

    /// The language typed in last.
    pub fn keyboard(&self) -> Option<KeyboardLayout> {
        self.look(|r| r.keyboard)
    }

    pub fn set_keyboard(&self, layout: KeyboardLayout) {
        self.change(|r| r.keyboard = Some(layout));
    }

    /// The last searches in `place`, newest first.
    pub fn searches(&self, place: SearchedIn) -> Vec<String> {
        self.look(|r| r.searches(place).to_vec())
    }

    pub fn add_search(&self, place: SearchedIn, words: &str) {
        self.change_searches(place, |searches| remember(searches, words));
    }

    pub fn remove_search(&self, place: SearchedIn, words: &str) {
        self.change_searches(place, |searches| searches.retain(|kept| kept != words));
    }

    pub fn clear_searches(&self, place: SearchedIn) {
        self.change_searches(place, Vec::clear);
    }

    fn change_searches(&self, place: SearchedIn, change: impl FnOnce(&mut Vec<String>)) {
        self.change(|r| {
            let mut searches = r.searches(place).to_vec();
            change(&mut searches);
            r.set_searches(place, searches);
        });
    }

    /// Waits until everything changed so far is written.
    pub fn flush(&self) {
        let writer = self.state.lock_unpoisoned().writer.take();
        if let Some(writer) = writer {
            let _ = writer.join();
        }
    }

    fn look<T>(&self, look: impl FnOnce(&Record) -> T) -> T {
        look(self.state.lock_unpoisoned().record.get_or_insert_with(|| Record::read(&self.path)))
    }

    fn change(&self, change: impl FnOnce(&mut Record)) {
        let mut state = self.state.lock_unpoisoned();
        let before = state.record.get_or_insert_with(|| Record::read(&self.path)).clone();
        let mut after = before.clone();
        change(&mut after);
        if after == before {
            return;
        }
        state.record = Some(after);
        state.dirty = true;
        if state.writing {
            return;
        }
        let this = self.clone();
        match std::thread::Builder::new().name("verso-typed".into()).spawn(move || this.write()) {
            Ok(writer) => {
                state.writing = true;
                state.writer = Some(writer);
            }
            // The next change tries again.
            Err(e) => log::warn!("saving what was typed: {e}"),
        }
        // Tests delete their folder when they end, and a write still running
        // would fail that.
        #[cfg(test)]
        {
            drop(state);
            self.flush();
        }
    }

    /// Writes until nothing is left to.
    fn write(&self) {
        loop {
            let record = {
                let mut state = self.state.lock_unpoisoned();
                if !std::mem::take(&mut state.dirty) {
                    state.writing = false;
                    return;
                }
                state.record.clone().unwrap_or_default()
            };
            if let Err(e) = atomic::atomic(&self.path, &record) {
                log::warn!("saving what was typed: {e:#}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SearchedIn::{Book, Library};

    #[test]
    fn the_last_five_searches_are_kept_once_each_over_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let typed = Typed::new(dir.path());
        assert!(typed.searches(Library).is_empty() && typed.keyboard().is_none(), "no file yet");
        for words in ["dune", "Лем", "poe", "  ", "Dune ", "le  guin", "verne", "wells"] {
            typed.add_search(Library, words);
        }
        let kept = ["wells", "verne", "le guin", "Dune", "poe"];
        assert_eq!(typed.searches(Library), kept);
        typed.set_keyboard(KeyboardLayout::Uk);
        typed.flush();

        let typed = Typed::new(dir.path());
        assert_eq!(
            (typed.searches(Library), typed.keyboard()),
            (kept.map(String::from).to_vec(), Some(KeyboardLayout::Uk))
        );
        typed.remove_search(Library, "verne");
        assert_eq!(typed.searches(Library), ["wells", "le guin", "Dune", "poe"]);
        typed.clear_searches(Library);
        typed.flush();
        assert!(Typed::new(dir.path()).searches(Library).is_empty());
    }

    #[test]
    fn each_book_keeps_its_own_searches() {
        let dir = tempfile::tempdir().unwrap();
        let typed = Typed::new(dir.path());
        typed.add_search(Library, "holmes");
        for words in ["one", "two", "three", "four", "five", "six"] {
            typed.add_search(Book("a"), words);
        }
        typed.add_search(Book("b"), "Hosmer");
        typed.flush();

        let typed = Typed::new(dir.path());
        assert_eq!(typed.searches(Library), ["holmes"]);
        assert_eq!(typed.searches(Book("a")), ["six", "five", "four", "three", "two"]);
        assert_eq!(typed.searches(Book("b")), ["Hosmer"]);
        assert!(typed.searches(Book("c")).is_empty());
        typed.remove_search(Book("a"), "six");
        typed.clear_searches(Book("b"));
        assert_eq!(typed.searches(Book("a")).len(), 4);
        assert!(typed.searches(Book("b")).is_empty() && typed.searches(Library) == ["holmes"]);
        // The book searched longest ago goes when there are too many.
        for i in 0..MAX_BOOKS {
            typed.add_search(Book(&format!("book {i}")), "x");
        }
        assert!(typed.searches(Book("a")).is_empty() && !typed.searches(Book("book 0")).is_empty());
        typed.flush();
    }

    #[test]
    fn a_damaged_file_loses_only_what_is_damaged() {
        let dir = tempfile::tempdir().unwrap();
        for (file, searches, keyboard) in [
            ("{", vec![], None),
            ("[]", vec![], None),
            (r#"{"keyboard": "xx", "library": ["a", 3, "b", "A"]}"#, vec!["a", "b"], None),
            (r#"{"keyboard": "ru", "library": 5}"#, vec![], Some(KeyboardLayout::Ru)),
            (r#"{"library": ["a"], "books": 1}"#, vec!["a"], None),
        ] {
            std::fs::write(dir.path().join("typed.json"), file).unwrap();
            let typed = Typed::new(dir.path());
            assert_eq!(
                (typed.searches(Library), typed.keyboard()),
                (searches.iter().map(|s| s.to_string()).collect(), keyboard)
            );
        }
        let books = r#"{"books": [3, {"book": "a"}, {"book": "b", "searches": ["x", 1]}, {"searches": ["y"]}]}"#;
        std::fs::write(dir.path().join("typed.json"), books).unwrap();
        let typed = Typed::new(dir.path());
        assert_eq!((typed.searches(Book("a")), typed.searches(Book("b"))), (vec![], vec!["x".to_string()]));
    }
}
