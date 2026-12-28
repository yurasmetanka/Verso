//! The folders with dictionaries: added, removed and listed as on disk.
use std::path::{Path, PathBuf};

use crate::i18n::L10n;
use crate::screens::folders::{FolderPicker, FolderTarget};
use crate::screens::settings::testing::{env, with_cx};
use crate::screens::settings::tests::Bench;
use crate::screens::settings::{PageId, SettingsScreen};
use crate::screens::{Action, Screen};
use crate::store::Store;
use crate::ui::gesture::Gesture;

use super::super::About;
use super::super::folders::Places;
use super::open;

/// KOReader's folder on a Kindle, as the preset.
const KOREADER: &str = "/mnt/us/koreader/data/dict";

struct Fixture {
    root: PathBuf,
    store: Store,
    b: Bench,
    _dir: tempfile::TempDir,
}

impl Fixture {
    fn new(folders: impl Fn(&Path) -> Vec<PathBuf>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let store = Store::at(root.join("data"));
        store.save_dictionary_folders(&folders(&root)).unwrap();
        let b = Bench::new(&store, PageId::General);
        Self { root, store, b, _dir: dir }
    }

    fn places(&self) -> std::rc::Rc<std::cell::RefCell<Places>> {
        let places = Places::new(env(&self.store), true, Some(PathBuf::from(KOREADER)));
        places.borrow().shelf.borrow_mut().wait();
        places
    }

    fn on_disk(&self) -> Vec<PathBuf> {
        self.store.dictionary_folders().folders
    }

    fn with(&self, f: impl FnOnce(&mut crate::screens::EventCx)) -> Option<String> {
        with_cx(&self.b.t, self.b.screen, &mut false, f)
    }
}

#[test]
fn versos_own_are_fixed_and_others_are_added_and_removed() {
    let mut f = Fixture::new(|_| Vec::new());
    let l10n = L10n::default();
    let parent = f.root.join("dicts");
    let child = parent.join("en");
    std::fs::create_dir_all(&child).unwrap();
    let mut b = Bench::new(&f.store, PageId::DictionaryFolders);
    b.settle();
    let names = |b: &Bench| b.rows().into_iter().map(|row| (row.0, row.1)).collect::<Vec<_>>();
    let none = "Always included · No dictionaries".to_owned();
    assert_eq!(names(&b)[..2], [("Verso".into(), none.clone()), ("Downloads".into(), none)]);
    b.press(super::super::row_for("folder", "verso"));
    assert_eq!((b.frame.name(), b.ids()), ("Dictionary folder", vec!["status", "details"]));

    // Added through the picker's target; the page notices when it returns.
    let places = f.places();
    let mut target = places.borrow().target();
    assert!(target.check(&parent, l10n).0 && target.add(&parent, l10n).is_ok());
    assert!(target.add(&child, l10n).is_ok());
    assert_eq!(f.on_disk(), [parent.clone(), child.clone()]);
    b.tap(crate::geom::Rect::new(20, 1400, 10, 10));
    b.settle();
    assert_eq!(names(&b)[3].0, "en");
    assert!(names(&b)[2].1.starts_with("No dictionaries · "), "{:?}", names(&b)[2]);
    for (key, folder) in [("downloads", f.store.dictionary_downloads_dir()), ("verso", f.store.dictionary_dir())] {
        let details = open(&f.store, SettingsScreen::DictionaryDetails(About::Folder(key.into())));
        let place = crate::screens::folders::display_folder(&folder, l10n);
        assert!(details.rows().iter().any(|row| row.0 == "Where it is" && row.1 == place));
    }

    // Removing the parent keeps the child added by itself.
    b.press(super::super::row_for("folder", &parent.to_string_lossy()));
    let remove = b.frame.control("remove");
    assert!(b.tap(remove).1.unwrap().starts_with("Removed"));
    assert!(b.frame.panel().is_none());
    assert_eq!(f.on_disk(), [child]);
    f.b = b;
}

#[test]
fn duplicates_point_to_the_folder_there_and_cancel_changes_nothing() {
    let f = Fixture::new(|root| vec![root.join("real")]);
    let real = f.root.join("real");
    std::fs::create_dir_all(&real).unwrap();
    std::os::unix::fs::symlink(&real, f.root.join("alias")).unwrap();
    let l10n = L10n::default();
    let places = f.places();
    let mut target = places.borrow().target();
    for same in [real.clone(), f.root.join("real/./"), f.root.join("alias")] {
        let (ok, note) = target.check(&same, l10n);
        assert!(!ok && note.contains("Already in your dictionary folders"), "{note}");
        assert!(target.add(&same, l10n).is_err());
    }
    let (ok, note) = target.check(&f.store.dictionary_dir(), l10n);
    assert!(!ok && note.contains("always included"), "{note}");

    let t = &f.b.t;
    let (root, target) = (f.root.clone(), Box::new(places.borrow().target()));
    let mut picker = FolderPicker::at(t, f.b.screen, target, root.clone(), root, l10n);
    let back = crate::screens::settings::testing::back(t).center();
    f.with(|cx| {
        picker.on_gesture(Gesture::Down(back), cx);
        assert!(matches!(picker.on_gesture(Gesture::Tap(back), cx), Action::Pop));
    });
    assert_eq!(f.on_disk(), [real]);
}

#[test]
fn a_symlinked_child_its_parent_covers_reports_its_dictionaries() {
    let f = Fixture::new(|root| vec![root.join("real"), root.join("alias/child")]);
    let real = f.root.join("real");
    super::install(&real.join("child"), &["words"]);
    super::install(&real.join("sibling"), &["words"]);
    std::os::unix::fs::symlink(&real, f.root.join("alias")).unwrap();
    let alias = f.root.join("alias/child").to_string_lossy().into_owned();
    let places = f.places();
    let places = places.borrow();
    let l10n = L10n::default();
    let status = places.status(&real.to_string_lossy(), l10n);
    assert!(status.starts_with("2 dictionaries"), "{status} {:?}", places.shelf.borrow().sources);
    assert!(places.status(&alias, l10n).starts_with("1 dictionary"));
    let details = places.details(&alias, l10n);
    assert_eq!(details[1].rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["words"]);
}

#[test]
fn koreaders_folder_is_offered_until_it_is_added() {
    let f = Fixture::new(|_| Vec::new());
    let places = f.places();
    let mut places = places.borrow_mut();
    assert!(places.preset_offered());
    assert_eq!(f.with(|cx| places.add_preset(cx)).as_deref(), Some("Added KOReader"));
    assert_eq!(f.on_disk(), [PathBuf::from(KOREADER)]);
    assert!(!places.preset_offered());
    assert_eq!(places.label(KOREADER, L10n::default()), "KOReader");
    places.shelf.borrow_mut().wait();
    if !Path::new(KOREADER).exists() {
        assert!(places.status(KOREADER, L10n::default()).starts_with("Not installed · "));
    }
    f.with(|cx| places.remove(KOREADER, cx));
    assert!(f.on_disk().is_empty() && places.preset_offered(), "it stays removed");
}

#[test]
fn failed_saves_say_so_and_keep_what_is_on_disk() {
    let f = Fixture::new(|root| vec![root.join("kept")]);
    let kept = f.root.join("kept");
    let places = f.places();
    let mut places = places.borrow_mut();
    // A directory where the temporary file goes makes every save fail.
    std::fs::create_dir_all(f.root.join("data/dictionary-folders.json.tmp")).unwrap();
    let error = "Couldn’t save dictionary folders";
    assert_eq!(f.with(|cx| places.remove(&kept.to_string_lossy(), cx)).as_deref(), Some(error));
    assert_eq!(f.with(|cx| places.add_preset(cx)).as_deref(), Some(error));
    let other = f.root.join("other");
    std::fs::create_dir_all(&other).unwrap();
    assert_eq!(places.target().add(&other, L10n::default()), Err(error.into()));
    assert_eq!(f.on_disk(), std::slice::from_ref(&kept));
    assert_eq!(places.keys(), ["verso".to_owned(), "downloads".into(), kept.to_string_lossy().into_owned()]);
}

#[test]
fn a_damaged_list_is_said_and_only_replaced_by_an_add() {
    let f = Fixture::new(|_| Vec::new());
    let file = f.root.join("data/dictionary-folders.json");
    std::fs::write(&file, "{broken").unwrap();
    let mut b = Bench::new(&f.store, SettingsScreen::Page(PageId::DictionaryFolders));
    b.settle();
    assert!(b.rows().last().unwrap().0.contains("couldn’t be read"));
    assert_eq!(b.rows()[0].0, "Dictionary problems", "and in the first row: {:?}", b.rows());
    assert_eq!(std::fs::read_to_string(file).unwrap(), "{broken");
}
