//! Tests of the dictionary pages: the order, dragged and in steps, sets and
//! their languages, deleting, what disappears, and word forms. The folders'
//! are in `tests/folders.rs`, deleting one from Get more in `tests/packs.rs`.
mod folders;
mod packs;

use std::fs;

use crate::dictionary::sets::{DEFAULT, Edit};
use crate::geom::{Point, Rect};
use crate::screens::settings::model::RowEvent;
use crate::screens::settings::tests::Bench;
use crate::screens::settings::{PageId, SettingsScreen};
use crate::screens::{Action, Screen};
use crate::store::Store;
use crate::ui::gesture::Gesture;

use super::shelf::{Item, wants_russian_forms};
use super::{About, SetPage, forms, row_of};

/// Writes a small dictionary of each name to `dir`.
pub(in crate::screens::settings) fn install(dir: &std::path::Path, names: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    for name in names {
        let ifo = format!(
            "StarDict's dict ifo file\nversion=2.4.2\nbookname={name}\nwordcount=1\nidxfilesize=14\nsametypesequence=m\n"
        );
        fs::write(dir.join(format!("{name}.ifo")), ifo).unwrap();
        fs::write(dir.join(format!("{name}.idx")), b"Hello\0\0\0\0\0\0\0\0\x07").unwrap();
        fs::write(dir.join(format!("{name}.dict")), b"meaning").unwrap();
    }
}

fn store(dir: &tempfile::TempDir, names: &[&str]) -> Store {
    let store = Store::at(dir.path().join("data"));
    store.save_dictionary_folders(&[]).unwrap();
    install(&store.dictionary_dir(), names);
    store
}

fn open(store: &Store, at: impl Into<SettingsScreen>) -> Bench {
    let mut bench = Bench::new(store, at);
    bench.settle();
    bench
}

fn of_set(set: &str) -> SettingsScreen {
    SettingsScreen::DictionarySet(set.into())
}

/// The dictionaries of the list, `-` before one that is off.
fn order(b: &Bench) -> String {
    let rows = b.frame.list().rows().filter(|row| row.id.is_some_and(|id| id.starts_with("dictionary:")));
    rows.map(|row| if row.switch == Some(true) { row.name.clone() } else { format!("-{}", row.name) })
        .collect::<Vec<_>>()
        .join(" ")
}

fn saved(store: &Store, set: &str) -> Vec<(String, bool)> {
    let bytes = fs::read(store.dictionary_preferences()).unwrap();
    let saved: crate::dictionary::sets::Preferences = serde_json::from_slice(&bytes).unwrap();
    let set = saved.sets.into_iter().find(|s| s.id == set).unwrap();
    set.dictionaries.into_iter().map(|d| (d.id, d.disabled)).collect()
}

impl Bench {
    /// A tap on the switch of dictionary `name`.
    fn switch(&mut self, name: &str) {
        let row = self.frame.control(row_of(&format!("{name}.ifo")));
        self.tap(Rect { x: row.right() - 100, w: 80, ..row });
    }

    /// A tap on its name.
    fn name(&mut self, name: &str) {
        self.press(row_of(&format!("{name}.ifo")));
    }

    /// Drags it by its three lines, or held by its name, to `y`.
    fn drag(&mut self, name: &str, y: i32, by_name: bool) {
        let row = self.frame.control(row_of(&format!("{name}.ifo")));
        let from = Point::new(if by_name { row.center().x } else { row.x + 20 }, row.center().y);
        self.gesture(Gesture::Down(from));
        if by_name {
            self.gesture(Gesture::LongPress(from));
        }
        self.gesture(Gesture::Move(Point::new(from.x, (from.y + y) / 2)));
        let before = order(self);
        self.gesture(Gesture::Move(Point::new(from.x, y)));
        assert_eq!(order(self), before, "the rows move when the finger lifts");
        assert!(!self.frame.can_auto_turn() && !self.frame.allows_top_drawer(), "not from under the finger");
        let to = Point::new(from.x, y);
        self.gesture(if by_name { Gesture::End(to) } else { Gesture::Cancel(to) });
    }

    /// The same, with the app ending the touch before the finger lifts.
    fn drag_cut_short(&mut self, name: &str, y: i32) {
        let row = self.frame.control(row_of(&format!("{name}.ifo")));
        let from = Point::new(row.x + 20, row.center().y);
        for g in [Gesture::Down(from), Gesture::Move(Point::new(from.x, y)), Gesture::Cancel(Point::default())] {
            self.gesture(g);
        }
    }
}

#[test]
fn dragging_and_moving_in_steps_give_the_same_order() {
    let mut orders = Vec::new();
    for way in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let store = store(&dir, &["a", "b", "c", "d"]);
        let mut b = open(&store, PageId::Lookup);
        assert_eq!(order(&b), "a b c d");
        let below = b.frame.control(row_of("c.ifo")).bottom() - 10;
        let above = b.frame.control(row_of("a.ifo")).y + 10;
        if way < 2 {
            // Below c, then d above all.
            b.drag("a", below, way == 1);
            assert_eq!(order(&b), "b c a d");
            b.drag("d", above, way == 1);
        } else {
            b.name("a");
            assert_eq!(b.frame.name(), "Dictionary");
            b.press("up");
            assert_eq!(order(&b), "a b c d", "the first stays first");
            b.press("down");
            b.press("down");
            assert_eq!(order(&b), "b c a d");
            b.tap(Rect::new(20, 200, 10, 10));
            b.name("d");
            (0..3).for_each(|_| drop(b.press("up")));
        }
        assert_eq!(order(&b), "d b c a", "way {way}");
        b.settle();
        assert_eq!(order(&b), "d b c a", "as the worker saved it");
        orders.push(saved(&store, DEFAULT));
    }
    assert!(orders.iter().all(|order| *order == orders[0]), "{orders:?}");
}

/// Dropped where it is, or only touched, a dictionary stays; the lines tapped
/// open its panel, as its name does.
#[test]
fn a_drag_that_goes_nowhere_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let mut b = open(&store, PageId::Lookup);
    let row = b.frame.control(row_of("b.ifo"));
    b.drag("b", row.y + 20, false);
    assert_eq!((order(&b).as_str(), b.frame.name()), ("a b", "Dictionaries"));
    let above = b.frame.control(row_of("a.ifo")).y + 10;
    b.drag_cut_short("b", above);
    assert_eq!((order(&b).as_str(), b.frame.can_auto_turn()), ("a b", true), "the Kindle slept mid-drag");
    b.tap(Rect { w: 40, ..row });
    assert_eq!(b.frame.name(), "Dictionary");
    assert!(!store.dictionary_preferences().exists() || !b.frame.busy(), "nothing was sent");
}

#[test]
fn a_switch_turns_a_dictionary_off_and_puts_it_last() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b", "c"]);
    let mut b = open(&store, PageId::Lookup);
    b.switch("a");
    assert_eq!(order(&b), "b c -a");
    assert!(b.frame.panel().is_none());
    let grip = |b: &Bench, name: &str| b.frame.list().rows().find(|row| row.name == name).unwrap().grip;
    assert!(grip(&b, "b") && !grip(&b, "a"), "only what is on has a place");
    b.name("a");
    let ids = b.ids();
    assert!(ids.contains(&"delete") && !ids.contains(&"up"), "{ids:?}");
    b.press("on");
    assert_eq!(order(&b), "b c a");
    b.settle();
    assert_eq!(order(&b), "b c a");
    // Another page of the list follows the dictionary moved over its edge.
    let names: Vec<String> = (0..20).map(|i| format!("d{i:02}")).collect();
    install(&store.dictionary_dir(), &names.iter().map(String::as_str).collect::<Vec<_>>());
    let mut b = open(&store, PageId::DictionaryFolders);
    b.press("look_again");
    b.settle();
    let mut b = open(&store, PageId::Lookup);
    assert!(b.frame.list().pages() > 1);
    let last = b.last_on_page();
    b.name(&last);
    b.press("down");
    assert_eq!(b.frame.list().page, 1);
    b.press("up");
    assert_eq!(b.frame.list().page, 0);
}

impl Bench {
    /// The last dictionary on the part of the list shown.
    fn last_on_page(&self) -> String {
        let list = self.frame.list();
        let shown = |name: &str| list.rect_of(|row| row.name == name).is_some();
        let dictionaries = list.rows().filter(|row| row.grip).map(|row| row.name.clone());
        dictionaries.filter(|name| shown(name)).last().unwrap()
    }
}

#[test]
fn a_set_is_made_named_given_languages_and_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let mut b = open(&store, PageId::Lookup);
    b.press("sets");
    b.settle();
    assert_eq!(b.rows()[1], ("Default".into(), "For every other language".into(), "2 on".into()));
    b.press("new_set");
    b.type_and_save("");
    assert_eq!(b.frame.name(), "Dictionary sets", "a set needs a name");
    b.type_and_save("Russian books");
    b.settle();
    assert_eq!((b.frame.name(), order(&b).as_str()), ("Dictionary set", "-a -b"));
    b.switch("b");
    assert_eq!(order(&b), "b -a");
    b.press("name");
    b.type_and_save("Reading");
    b.press("languages");
    assert_eq!(b.frame.name(), "Dictionary set languages");
    for code in ["en", "ru"] {
        b.press(super::row_for("language", code));
    }
    b.press("codes");
    b.type_and_save("ru, not a code!");
    assert_eq!(b.settle(), None);
    assert!(b.frame.top_page().unwrap().typing().is_some(), "a code that isn't one stays in the field");
    b.type_and_save("ru, uk");
    let back = b.frame.back_button();
    b.tap(back);
    b.settle();
    assert_eq!(b.value("languages").as_deref(), Some("Russian, Ukrainian"));
    b.tap(back);
    b.settle();
    assert_eq!(b.rows()[2], ("Reading".into(), "Russian, Ukrainian".into(), "1 on".into()));

    // Default has no languages and stays.
    b.press(super::row_for("set", DEFAULT));
    b.settle();
    assert!(b.ids().contains(&"name") && !b.ids().contains(&"delete") && !b.ids().contains(&"languages"));
    b.tap(back);
    let id = saved_sets(&store)[1].clone();
    b.press(super::row_for("set", &id));
    b.settle();
    b.press("delete");
    b.answer(false);
    assert_eq!(saved_sets(&store).len(), 2);
    b.press("delete");
    b.answer(true);
    assert_eq!(b.frame.name(), "Dictionary sets");
    b.settle();
    assert!(b.rows().iter().all(|row| row.0 != "Reading"));
    assert_eq!(saved_sets(&store).len(), 1);
}

fn saved_sets(store: &Store) -> Vec<String> {
    let bytes = fs::read(store.dictionary_preferences()).unwrap();
    let saved: crate::dictionary::sets::Preferences = serde_json::from_slice(&bytes).unwrap();
    saved.sets.into_iter().map(|set| set.id).collect()
}

#[test]
fn deleting_waits_for_the_worker_and_lets_nothing_in_between() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let file = store.dictionary_dir().join("a.ifo");
    let mut b = open(&store, PageId::Lookup);
    b.name("a");
    b.press("delete");
    b.answer(false);
    assert!(file.is_file() && !b.frame.busy());
    b.press("delete");
    b.answer(true);
    let page = b.frame.top_page().unwrap();
    let rows: Vec<_> = page.sections().into_iter().flat_map(|s| s.rows).filter(|row| row.enabled).collect();
    assert!(rows.is_empty(), "nothing else can be changed: {:?}", rows.iter().map(|r| r.id).collect::<Vec<_>>());
    // On another page meanwhile, the list under it is still waited for.
    b.tap(Rect::new(b.screen.w / 2, 200, 1, 1));
    b.press("folders");
    assert_eq!((b.frame.name(), b.frame.can_auto_turn()), ("Dictionary folders", false));
    b.tap(b.frame.back_button());
    assert_eq!(b.settle(), None, "no word of a dictionary that isn't there");
    assert_eq!((b.frame.name(), order(&b).as_str()), ("Dictionaries", "b"));
    assert!(!file.exists());
}

/// A directory where the .idx belongs can't be removed as a file, so the
/// delete fails part way and the dictionary stays.
#[test]
fn a_failed_delete_says_so_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a"]);
    fs::remove_file(store.dictionary_dir().join("a.idx")).unwrap();
    fs::create_dir(store.dictionary_dir().join("a.idx")).unwrap();
    let mut b = open(&store, PageId::Lookup);
    b.name("a");
    assert!(b.ids().contains(&"retry"), "it can't be read");
    b.press("delete");
    b.answer(true);
    assert!(b.settle().is_some());
    assert_eq!(b.frame.name(), "Dictionary");
    assert!(b.frame.panel().unwrap().tile_named("delete").is_some());
}

/// Another folder's dictionary can only be turned off.
#[test]
fn another_folders_dictionary_has_no_delete() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &[]);
    let outside = dir.path().join("outside");
    install(&outside, &["e"]);
    store.save_dictionary_folders(std::slice::from_ref(&outside)).unwrap();
    let mut b = open(&store, PageId::Lookup);
    let row = b.frame.list().rows().find(|row| row.name == "e").unwrap().id.unwrap();
    b.press(row);
    assert_eq!(b.ids(), ["on", "details"]);
}

/// Details are a page over the list the dictionary was opened from, and say
/// only what there is to say. Turning the display keeps the page and its way
/// back.
#[test]
fn details_are_a_page_that_goes_back_to_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    fs::remove_file(store.dictionary_dir().join("b.idx")).unwrap();
    let mut b = open(&store, PageId::Lookup);
    b.name("a");
    b.press("details");
    assert_eq!(b.frame.name(), "Dictionary details");
    assert!(b.frame.panel().is_none(), "a page, not a panel");
    let place = |name: &str| {
        let folder = crate::screens::folders::display_folder(&store.dictionary_dir(), crate::i18n::L10n::default());
        ("Where it is".to_owned(), format!("The file {name}.ifo, in the folder {folder}."), String::new())
    };
    assert_eq!(b.rows(), [place("a")]);
    let back = |b: &mut Bench| b.tap(b.frame.back_button());
    back(&mut b);
    assert_eq!((b.frame.name(), order(&b)), ("Dictionaries", "a b".into()));

    b.name("b");
    b.press("details");
    let rows = b.rows();
    assert_eq!((rows[0].0.as_str(), &rows[1..]), ("Couldn’t be read", &[place("b")][..]));
    let mut turned = open(
        &store,
        SettingsScreen::DictionaryDetails(About::Dictionary { set: DEFAULT.into(), dictionary: "b.ifo".into() }),
    );
    assert_eq!(turned.rows(), rows);
    back(&mut turned);
    assert_eq!(turned.frame.name(), "Dictionaries");
}

/// The list can come after the page: its title follows then, too.
#[test]
fn the_title_of_details_follows_what_the_worker_finds() {
    use crate::screens::settings::testing::{Held, draw, env, settle};
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a"]);
    let (ifo, idx) = (store.dictionary_dir().join("a.ifo"), store.dictionary_dir().join("a.idx"));
    let index = fs::read(&idx).unwrap();
    fs::remove_file(&idx).unwrap();
    fs::write(&ifo, fs::read_to_string(&ifo).unwrap().replace("bookname=a", "bookname=Oxford")).unwrap();
    let (t, screen) = (crate::ui::theme::Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let shelf = super::shelf::Shelf::new(env(&store), DEFAULT, true);
    shelf.borrow_mut().wait();
    let about = About::Dictionary { set: DEFAULT.into(), dictionary: "a.ifo".into() };
    let mut page = Held::new(&t, screen, env(&store), super::DetailsPage::new(env(&store), shelf.clone(), about));
    draw(&mut *page, &t, screen);
    assert_eq!(page.shown_title(), "a", "it can't be read, so it has its file's name");
    fs::write(&idx, index).unwrap();
    shelf.borrow_mut().catalog(true);
    settle(&mut *page, &t, screen);
    draw(&mut *page, &t, screen);
    assert_eq!(page.shown_title(), "Oxford");
}

#[test]
fn what_disappears_says_missing_can_be_forgotten_and_closes_its_page() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let mut b = open(&store, PageId::Lookup);
    fs::remove_file(store.dictionary_dir().join("a.ifo")).unwrap();
    open(&store, PageId::DictionaryFolders).press("look_again");
    let mut again = open(&store, PageId::DictionaryFolders);
    again.press("look_again");
    again.settle();
    // Back from another page it is up to date.
    b.press("sets");
    let back = b.frame.back_button();
    b.tap(back);
    b.settle();
    assert_eq!(b.rows()[1], ("a.ifo".into(), "Missing".into(), String::new()));
    b.name("a");
    assert_eq!(b.ids(), ["on", "up", "down", "details", "forget"]);
    b.press("forget");
    assert_eq!((b.frame.name(), order(&b).as_str()), ("Dictionaries", "b"));
    b.settle();
    assert_eq!(saved(&store, DEFAULT).len(), 1);

    // A set that is gone: back to the sets.
    let b = open(&store, of_set("gone"));
    assert_eq!(b.frame.name(), "Dictionary sets");
}

/// A lookup opens the set it used, alone: Back returns to the book.
#[test]
fn opened_from_a_lookup_back_returns_there() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a"]);
    for (set, name) in [(None, "Dictionaries"), (Some(DEFAULT), "Dictionaries")] {
        let mut b = open(&store, PageId::Reading);
        let at = crate::screens::settings::dictionaries_of(set);
        let env = crate::screens::settings::testing::env(&store);
        b.frame = crate::screens::settings::frame::SettingsFrame::new(&b.t, b.screen, env, &at).alone();
        b.draw();
        assert_eq!(b.frame.name(), name);
        let back = b.frame.back_button();
        assert!(matches!(b.tap(back).0, Action::Pop));
    }
}

/// An edit made elsewhere moves the rows: the touch under way opens nothing.
#[test]
fn a_reply_that_moves_rows_drops_a_held_press() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let mut b = open(&store, PageId::Lookup);
    let at = b.frame.control(row_of("a.ifo")).center();
    b.gesture(Gesture::Down(at));
    let worker = crate::dictionary::worker::Worker::new(store.clone(), crate::platform::Waker::new(|| {}));
    worker.edit(Edit::MoveDictionary { set: DEFAULT.into(), dictionary: "b.ifo".into(), position: 0 });
    worker.flush().unwrap();
    crate::screens::settings::testing::with_cx(&b.t, b.screen, &mut false, |cx| b.frame.on_return(cx));
    b.settle();
    assert_eq!(order(&b), "b a");
    b.gesture(Gesture::Tap(at));
    assert!(b.frame.panel().is_none());
}

#[test]
fn the_lookup_text_size_is_the_books_or_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &[]);
    let mut b = Bench::new(&store, PageId::Lookup);
    b.press("text_size");
    let more = b.frame.panel().unwrap().steps("size").unwrap().2;
    b.tap(more);
    let size = store.settings().dictionary_size_pt;
    assert!(size.is_some(), "a step leaves the book's size");
    b.press("same_size");
    assert_eq!(store.settings().dictionary_size_pt, None);
    b.press("same_size");
    assert_eq!(store.settings().dictionary_size_pt, size.map(|pt| pt - 1), "from the size it had");
}

#[test]
fn offered_russian_forms_open_the_install_sheet() {
    use crate::dictionary::sets::Set;
    use crate::dictionary::{WordFormsSource, WordFormsStatus};
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &[]);
    let set = |languages: &[&str]| Set {
        id: "x".into(),
        name: "X".into(),
        languages: languages.iter().map(|l| (*l).to_owned()).collect(),
        dictionaries: vec![],
    };
    let ru = |source| [WordFormsStatus { language: "ru".into(), source, files: vec![], unused: vec![] }];
    let missing = ru(WordFormsSource::NotInstalled);
    assert!(wants_russian_forms(&[set(&["en", "ru"])], &missing));
    assert!(!wants_russian_forms(&[set(&["en"])], &missing), "no set covers Russian");
    assert!(!wants_russian_forms(&[set(&["ru"])], &ru(WordFormsSource::Pack(String::new()))), "it is installed");
    assert!(!wants_russian_forms(&[set(&["ru"])], &ru(WordFormsSource::Error(String::new()))), "it needs no download");

    let env = crate::screens::settings::testing::env(&store);
    let mut page = forms::FormsPage::new(env, true);
    page.wait();
    page.offer(verso_update::check::Module {
        id: super::shelf::RUSSIAN_FORMS.into(),
        name: "Russian word forms".into(),
        description: String::new(),
        download: 2_800_000,
        unpacked: 9_000_000,
        min_app: None,
        hash: String::new(),
        install: "verso/wordforms".into(),
    });
    let l10n = crate::i18n::L10n::default();
    assert_eq!(page.summary(l10n), ("English".into(), Some("Russian available".into())));
    let mut b = Bench::new(&store, PageId::WordForms);
    b.settle();
    crate::screens::settings::testing::with_cx(&b.t, b.screen, &mut false, |cx| {
        use crate::screens::settings::model::Page;
        page.on_row(super::row_for("forms", "ru"), RowEvent::Tap, cx);
        assert!(page.has_overlay() && page.next().is_none(), "the install sheet, not the details");
    });
    b.press(super::row_for("forms", "ru"));
    assert_eq!(b.frame.name(), "Word forms of a language", "not offered here: its page says where to find it");
}

#[test]
fn hunspell_languages_have_rows_with_their_files_and_errors() {
    use crate::dictionary::{install_hunspell_fixture, write_hunspell, write_pack};
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &[]);
    let hunspell = store.hunspell_dir();
    install_hunspell_fixture(&hunspell.join("de"), "de_DE");
    install_hunspell_fixture(&hunspell, "de_DE");
    fs::rename(hunspell.join("de_DE.aff"), hunspell.join("de_DE_frami.aff")).unwrap();
    fs::rename(hunspell.join("de_DE.dic"), hunspell.join("de_DE_frami.dic")).unwrap();
    write_hunspell(&hunspell, "fr_FR", "SET KOI8-R\n", "1\nmot\n");
    write_hunspell(&hunspell, "it_IT", "SET UTF-8\n", "no count\n");
    write_hunspell(&hunspell, "en_US", "SET UTF-8\n", "1\nword\n");
    let mut b = open(&store, PageId::Lookup);
    let row = b.rows().into_iter().find(|row| row.0 == "Word forms").unwrap();
    assert_eq!((row.1.as_str(), row.2.as_str()), ("2 need attention", "English, German"));
    b.press("word_forms");
    b.settle();
    let mut rows = b.rows();
    rows.pop();
    let row = |name: &str, sub: &str| (name.to_owned(), sub.to_owned(), String::new());
    let expected = [
        row("English", "Built-in"),
        row("French", "Unsupported encoding KOI8-R · use a UTF-8 copy"),
        row("German", "Hunspell de_DE"),
        row("Italian", "Couldn’t be read · Tap for details"),
        row("Russian", "Not installed"),
    ];
    assert_eq!(rows, expected);
    for (language, name, words) in [
        ("en", "Where they are from", "Built into the app."),
        ("en", "Not used", "en_US.aff. This language has its own word forms."),
        ("fr", "The Hunspell dictionary fr_FR uses the KOI8-R encoding", ""),
        ("fr", "Files in the hunspell folder", "fr_FR.aff, fr_FR.dic"),
        ("de", "Where they are from", "The Hunspell dictionary de_DE (UTF-8)."),
        ("de", "Files in the hunspell folder", "de/de_DE.aff, de/de_DE.dic"),
        ("de", "Not used", "de_DE_frami.aff. Only the first one by name is used."),
        ("it", "Couldn’t be read", "doesn't start with a word count"),
        ("it", "Words in this language get no base forms until it can be read.", ""),
    ] {
        let rows = open(&store, SettingsScreen::DictionaryDetails(About::WordForms(language.into()))).rows();
        let has = rows.iter().any(|row| row.0.starts_with(name) && row.1.contains(words));
        assert!(has, "{name}: {words}\n{rows:?}");
    }

    // Look again opens a pack put there meanwhile.
    write_pack(&store.wordforms_dir().join("ru.vwf"), "ru", &[("кошки", &["кошка"])]);
    let mut folders = open(&store, PageId::DictionaryFolders);
    folders.press("look_again");
    folders.settle();
    let b = open(&store, PageId::WordForms);
    assert_eq!(b.rows()[4].1, "Test pack, 2026-11-17");
}

/// A dictionary's place in the list can be lost between two replies: nothing is
/// sent then, and nothing breaks.
#[test]
fn an_order_that_doesnt_match_moves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir, &["a", "b"]);
    let page = SetPage::main(crate::screens::settings::testing::env(&store), true);
    let mut shelf = page.shelf.borrow_mut();
    let b = Bench::new(&store, PageId::Reading);
    let toast = crate::screens::settings::testing::with_cx(&b.t, b.screen, &mut false, |cx| {
        shelf.wait();
        shelf.sets[0].dictionaries.clear();
        shelf.place("a.ifo", 1, cx);
    });
    assert!(toast.is_some() && !shelf.is_pending());
    assert!(matches!(shelf.item("a.ifo"), Some(Item::Found(_))));
}
