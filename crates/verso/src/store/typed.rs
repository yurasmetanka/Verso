//! What was typed, kept in `typed.json`: the keyboard's last language and the
//! last searches in the library. Both are small conveniences, so a missing or
//! damaged file reads as nothing and a failed write is only logged.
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

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
struct Record {
    #[serde(skip_serializing_if = "Option::is_none")]
    keyboard: Option<KeyboardLayout>,
    /// Searches in the library, newest first.
    library: Vec<String>,
}

impl Record {
    /// Field by field, so one bad value loses only itself.
    fn read(path: &Path) -> Self {
        let Some(value) = atomic::read::<serde_json::Value>(path) else { return Self::default() };
        let texts = value["library"].as_array().map(Vec::as_slice).unwrap_or_default();
        let mut library = Vec::new();
        for text in texts.iter().rev().filter_map(|text| text.as_str()) {
            remember(&mut library, text);
        }
        Self { keyboard: KeyboardLayout::deserialize(&value["keyboard"]).ok(), library }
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

    /// The last searches in the library, newest first.
    pub fn searches(&self) -> Vec<String> {
        self.look(|r| r.library.clone())
    }

    pub fn add_search(&self, words: &str) {
        self.change(|r| remember(&mut r.library, words));
    }

    pub fn remove_search(&self, words: &str) {
        self.change(|r| r.library.retain(|kept| kept != words));
    }

    pub fn clear_searches(&self) {
        self.change(|r| r.library.clear());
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

    #[test]
    fn the_last_five_searches_are_kept_once_each_over_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let typed = Typed::new(dir.path());
        assert!(typed.searches().is_empty() && typed.keyboard().is_none(), "no file yet");
        for words in ["dune", "Лем", "poe", "  ", "Dune ", "le  guin", "verne", "wells"] {
            typed.add_search(words);
        }
        let kept = ["wells", "verne", "le guin", "Dune", "poe"];
        assert_eq!(typed.searches(), kept);
        typed.set_keyboard(KeyboardLayout::Uk);
        typed.flush();

        let typed = Typed::new(dir.path());
        assert_eq!((typed.searches(), typed.keyboard()), (kept.map(String::from).to_vec(), Some(KeyboardLayout::Uk)));
        typed.remove_search("verne");
        assert_eq!(typed.searches(), ["wells", "le guin", "Dune", "poe"]);
        typed.clear_searches();
        typed.flush();
        assert!(Typed::new(dir.path()).searches().is_empty());
    }

    #[test]
    fn a_damaged_file_loses_only_what_is_damaged() {
        let dir = tempfile::tempdir().unwrap();
        for (file, searches, keyboard) in [
            ("{", vec![], None),
            ("[]", vec![], None),
            (r#"{"keyboard": "xx", "library": ["a", 3, "b", "A"]}"#, vec!["a", "b"], None),
            (r#"{"keyboard": "ru", "library": 5}"#, vec![], Some(KeyboardLayout::Ru)),
        ] {
            std::fs::write(dir.path().join("typed.json"), file).unwrap();
            let typed = Typed::new(dir.path());
            assert_eq!(
                (typed.searches(), typed.keyboard()),
                (searches.iter().map(|s| s.to_string()).collect(), keyboard)
            );
        }
    }
}
