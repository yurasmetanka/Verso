//! Deleting a dictionary from Get more while downloads run: they come first,
//! one at a time. The jobs only wait here until a test runs them.
use std::fs;

use super::{open, order};
use crate::dictionary::downloads::{Job, Step};
use crate::screens::Screen;
use crate::screens::settings::PageId;
use crate::screens::settings::get_more::tests::{pretend, with_french};
use crate::screens::settings::model::RowId;
use crate::screens::settings::tests::Bench;
use crate::store::Store;

const PACK: &str = "fr-en";

fn downloading(pack: &str) -> Option<(String, Step)> {
    Some((pack.into(), Step::Downloading { done: 1, total: 100 }))
}

impl Bench {
    /// The row of the dictionary `name`: whether it can be touched, and the
    /// line under it.
    fn dictionary(&self, name: &str) -> (RowId, bool, Option<String>) {
        let row = self.frame.list().rows().find(|row| row.name == name).unwrap();
        (row.id.unwrap(), row.enabled, row.sub.clone())
    }

    /// Whether Delete in the open panel can be tapped.
    fn can_delete(&self) -> bool {
        let sections = self.frame.panel().unwrap().page.sections();
        sections.iter().flat_map(|s| &s.rows).find(|row| row.id == "delete").unwrap().enabled
    }

    /// Asks to delete "French", up to the question.
    fn ask_to_delete_french(&mut self) {
        self.press(self.dictionary("French").0);
        self.press("delete");
    }
}

/// The removal's turn comes: it runs here as on the download thread.
fn remove_now(store: &Store) {
    pretend(store, |s| s.working = None);
    store.dictionary_downloads().run(&Job::Remove(PACK.into()), None);
}

fn is_installed(store: &Store) -> bool {
    store.dictionary_downloads_dir().join(PACK).is_dir()
}

#[test]
fn a_dictionary_being_updated_isnt_deleted_and_nothing_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    b.ask_to_delete_french();
    // The update starts under the question.
    pretend(&store, |s| s.working = downloading(PACK));
    let (_, said) = b.answer(true);
    assert_eq!((said, b.settle()), (None, None), "it isn't removed");
    assert!(!b.can_delete() && b.frame.can_auto_turn());
    pretend(&store, |s| s.working = None);
    assert_eq!(b.settle(), None);
    assert!(b.can_delete() && is_installed(&store));
    assert!(order(&b).contains("French"));
}

#[test]
fn a_delete_that_waits_for_a_download_locks_only_its_own_row() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    pretend(&store, |s| s.working = downloading("de"));
    b.ask_to_delete_french();
    b.answer(true);
    assert_eq!(b.settle(), None, "it isn't removed yet");
    assert_eq!(store.dictionary_downloads().status().queued, [Job::Remove(PACK.into())]);
    b.tap(crate::geom::Rect::new(20, 200, 10, 10));
    let deleting = (false, Some("Deleting…".to_owned()));
    let (_, on, sub) = b.dictionary("French");
    assert_eq!((on, sub), deleting);
    assert!(b.dictionary("Oxford").1);
    b.switch("Oxford");
    b.settle();
    assert!(order(&b).contains("-Oxford"), "the others can be changed");
    assert!(b.frame.can_auto_turn());

    // Turned, the page is a new one and still knows.
    let mut b = open(&store, PageId::Lookup);
    let (_, on, sub) = b.dictionary("French");
    assert_eq!((on, sub), deleting);
    pretend(&store, |s| {
        s.queued.clear();
        s.working = Some((PACK.into(), Step::Removing));
    });
    assert!(!b.frame.can_auto_turn(), "how it went would be lost");
    pretend(&store, |s| s.queued = vec![Job::Remove(PACK.into())]);
    remove_now(&store);
    assert!(!b.frame.can_auto_turn(), "it isn't said yet");
    assert_eq!(b.settle().as_deref(), Some("Removed fr-en pack"));
    assert_eq!(order(&b), "-Oxford");
    assert!(!is_installed(&store) && b.frame.can_auto_turn());
}

/// Removed in Get more, it is followed here too once the list shows again.
#[test]
fn the_list_follows_a_removal_asked_for_in_get_more() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    b.press("get_more");
    b.settle();
    b.press(crate::screens::settings::get_more::row_of(PACK));
    b.press("remove");
    b.tap(b.frame.back_button());
    b.settle();
    assert_eq!(b.dictionary("French").2.as_deref(), Some("Deleting…"));
    remove_now(&store);
    b.settle();
    assert_eq!(order(&b), "Oxford");
}

/// Its panel closes with it, without a word about a dictionary that went away.
#[test]
fn a_deleted_dictionarys_panel_closes() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    b.ask_to_delete_french();
    b.answer(true);
    remove_now(&store);
    assert_eq!(b.settle().as_deref(), Some("Removed fr-en pack"));
    assert_eq!((b.frame.name(), order(&b).as_str()), ("Dictionaries", "Oxford"));
}

#[test]
fn a_delete_that_was_stopped_or_failed_never_says_removed() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    b.ask_to_delete_french();
    b.answer(true);
    // Stop in Get more.
    store.dictionary_downloads().cancel(PACK);
    assert_eq!(b.settle(), None);
    assert!(b.can_delete());

    b.press("delete");
    b.answer(true);
    // A file where the folder for what is being removed belongs.
    fs::write(store.dictionary_downloads_dir().join(".removing"), "").unwrap();
    remove_now(&store);
    let said = b.settle().unwrap();
    assert!(said.starts_with("Couldn’t delete the dictionary."), "{said}");
    assert!(b.can_delete() && is_installed(&store));
    assert!(order(&b).contains("French"));
}
