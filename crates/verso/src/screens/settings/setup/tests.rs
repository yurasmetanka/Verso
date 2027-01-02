use std::path::Path;
use std::time::Duration;

use super::super::testing::{draw, settle, tap, with_cx};
use super::*;
use crate::screens::koreader_import::fullest;
use crate::store::{Hand, TapZones};
use crate::ui::fit::{Fills, SCREENS};
use crate::ui::theme::Theme;
use crate::ui::widgets::KeyboardLayout;

const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };
const BOTH: Imports = Imports { koreader: true, amazon: true };

fn store_in(dir: &tempfile::TempDir) -> Store {
    Store::at(dir.path().join("data"))
}

/// Setup on one screen, for tests to touch.
struct Bench {
    t: Theme,
    store: Store,
    setup: SetupScreen,
}

impl Bench {
    fn new(store: &Store) -> Self {
        Self::with(store, Imports::default())
    }

    fn with(store: &Store, imports: Imports) -> Self {
        let state = SetupResume { imports, ..SetupResume::default() };
        let t = Theme::for_dpi(300);
        let setup = SetupScreen::resume(&t, SCREEN, store.clone(), Waker::new(|| {}), &state);
        let mut this = Self { t, store: store.clone(), setup };
        this.draw();
        this
    }

    fn draw(&mut self) {
        draw(&mut self.setup, &self.t, SCREEN);
    }

    fn tap(&mut self, rect: Rect) -> Action {
        let (action, _) = tap(&mut self.setup, &self.t, SCREEN, rect);
        self.draw();
        action
    }

    fn go(&mut self, go: Go) -> Action {
        let rect = self.setup.bar.button(go).expect("in the bar").rect();
        self.tap(rect)
    }

    fn open(&mut self, page: Page) {
        while self.setup.current() != page {
            assert!(matches!(self.go(Go::Next), Action::None));
        }
    }

    fn choose(&mut self, target: Target) -> Action {
        let found = self.setup.targets.iter().find(|(at, _)| *at == target);
        let rect = found.unwrap_or_else(|| panic!("{target:?} isn't shown")).1;
        self.tap(rect)
    }

    fn row(&mut self, id: &str) -> Action {
        let rect = self.setup.lists.iter().find_map(|list| list.rect_of(|row| row.id == Some(id)));
        self.tap(rect.unwrap_or_else(|| panic!("{id} isn't shown")))
    }

    /// Whether the switch `id` is on.
    fn on(&self, id: &str) -> Option<bool> {
        self.setup.lists.iter().flat_map(RowList::rows).find(|row| row.id == Some(id)).and_then(|row| row.switch)
    }

    fn headings(&self) -> Vec<String> {
        let sections = self.setup.columns.iter().flat_map(|column| &column.sections);
        sections.filter_map(|section| section.label.as_ref().map(|label| label.to_string())).collect()
    }

    /// Waits until `done`, as the main loop would.
    fn wait(&mut self, what: &str, done: impl Fn(&SetupScreen) -> bool) {
        let started = Instant::now();
        while !done(&self.setup) {
            assert!(started.elapsed() < Duration::from_secs(20), "{what}");
            std::thread::sleep(Duration::from_millis(5));
            with_cx(&self.t, SCREEN, &mut false, |cx| self.setup.on_background(cx));
        }
        self.draw();
    }
}

#[test]
fn choices_save_at_once_and_only_skip_and_start_end_setup() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    assert!(due(&store.settings()));
    let mut b = Bench::new(&store);
    assert!(b.setup.bar.button(Go::Back).is_none(), "nothing before Welcome");
    b.open(Page::Turning);
    for (turn, zones, turns) in [
        (pictures::Turn::Half, TapZones::Halves, true),
        (pictures::Turn::Swipes, TapZones::Halves, false),
        (pictures::Turn::Side, TapZones::Standard, true),
        (pictures::Turn::Half, TapZones::Halves, true),
    ] {
        b.choose(Target::Turn(turn));
        assert_eq!((store.settings().tap_zones, store.settings().tap_turns), (zones, turns), "{turn:?}");
    }
    b.row("corner");
    b.open(Page::Ready);
    assert!(b.setup.bar.button(Go::Skip).is_none(), "Start ends it");
    b.row("updates");
    let saved = store.settings();
    assert_eq!((saved.bookmark_corner, saved.check_updates), (false, false));

    // Closed midway: setup is due again, from its first page, as it was left.
    b.setup.on_quit().unwrap();
    assert!(due(&store.settings()));
    let mut b = Bench::new(&store);
    assert_eq!(b.setup.current(), Page::Welcome);
    b.open(Page::Turning);
    assert_eq!(b.on("corner"), Some(false));
    b.open(Page::Ready);
    assert!(matches!(b.go(Go::Next), Action::Pop));
    assert!(!due(&store.settings()));

    // Run again it shows what is set, and stays done.
    let mut b = Bench::new(&store);
    b.open(Page::Ready);
    assert_eq!(b.on("updates"), Some(false));
    b.go(Go::Back);
    assert_eq!(b.setup.current(), Page::Books);

    // Skip ends it from any page with one.
    for page in [Page::Welcome, Page::Books] {
        store.update_settings(|s| s.setup_done = false).unwrap();
        let mut b = Bench::new(&store);
        b.open(page);
        assert!(matches!(b.go(Go::Skip), Action::Pop) && !due(&store.settings()), "{page:?}");
    }
}

/// A swipe goes to the page Back or Next would, through a page's parts first,
/// and never ends setup.
#[test]
fn swipes_go_from_page_to_page_and_never_end_setup() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let t = Theme::for_dpi(300);
    // Upright every page is whole; on the low screen some have parts.
    for (screen, parts) in [(SCREEN, false), (Rect { h: 700, ..SCREEN }, true)] {
        let mut setup = SetupScreen::resume(&t, screen, store.clone(), Waker::new(|| {}), &SetupResume::default());
        let mut swipe = |dir| {
            draw(&mut setup, &t, screen);
            let from = screen.center();
            with_cx(&t, screen, &mut false, |cx| {
                setup.on_gesture(Gesture::Down(from), cx);
                assert!(matches!(setup.on_gesture(Gesture::Swipe { dir, from, to: from }, cx), Action::None));
            });
            draw(&mut setup, &t, screen);
            (setup.current(), setup.header.page, setup.header.pages)
        };
        let mut on = vec![swipe(Direction::Right)];
        assert_eq!((on[0].0, on[0].1), (Page::Welcome, 0), "nothing before the first page");
        while on.len() < 2 || on[on.len() - 1] != on[on.len() - 2] {
            on.push(swipe(Direction::Left));
        }
        on.pop();
        let whole: Vec<_> = on.iter().filter(|(_, part, _)| *part == 0).map(|(page, ..)| *page).collect();
        assert_eq!(whole, [Page::Welcome, Page::Turning, Page::Books, Page::Ready]);
        assert_eq!(on.len(), whole.iter().map(|page| on.iter().find(|(at, ..)| at == page).unwrap().2).sum::<usize>());
        assert_eq!(on.len() > whole.len(), parts, "{on:?}");
        assert!(due(&store.settings()), "only Start ends it");
        for _ in 0..on[on.len() - 1].1 {
            assert_eq!(swipe(Direction::Right).0, Page::Ready);
        }
        assert_eq!(swipe(Direction::Right).0, Page::Books);
    }
}

/// The hand changes the bar and the sides at once, and where a panel stands;
/// halves are the same for both.
#[test]
fn the_hand_moves_next_the_panels_and_the_sides() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let mut b = Bench::new(&store);
    for (hand, zones) in [(Hand::Left, TapZones::Mirrored), (Hand::Right, TapZones::Standard)] {
        b.choose(Target::Hand(hand));
        assert_eq!((store.settings().hand(), store.settings().tap_zones), (hand, zones));
        let left = |rect: Rect| rect.center().x < SCREEN.w / 2;
        let next = b.setup.bar.button(Go::Next).unwrap().rect();
        let skip = b.setup.bar.button(Go::Skip).unwrap().rect();
        assert_eq!((left(next), left(skip)), (hand == Hand::Left, false), "{hand:?}");
        b.row("language");
        let Some(Over::Language(panel)) = &b.setup.over else { panic!("the languages") };
        assert_eq!(left(panel.rect()), hand == Hand::Left);
        // A tap beside it closes it and does nothing else.
        b.tap(next);
        assert!(b.setup.over.is_none() && b.setup.current() == Page::Welcome);
    }
    store.update_settings(|s| s.set_tap_zones(TapZones::Halves)).unwrap();
    b.choose(Target::Hand(Hand::Left));
    assert_eq!(store.settings().tap_zones, TapZones::Halves);
    // Changed in Settings, opened over setup.
    let next = |b: &Bench| b.setup.bar.button(Go::Next).unwrap().rect().x;
    let left = next(&b);
    store.update_settings(|s| s.set_hand(Hand::Right)).unwrap();
    b.draw();
    assert!(next(&b) > left);
}

/// Trying the field changes nothing but the field.
#[test]
fn the_field_says_what_a_tap_does_there() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let mut b = Bench::new(&store);
    b.open(Page::Turning);
    let field = b.setup.targets.iter().find(|(target, _)| *target == Target::Try).unwrap().1;
    let part = |x: i32, y: i32| Rect::new(field.x + field.w * x / 100, field.y + field.h * y / 100, 1, 1);
    let saves = store.settings_saves();
    let corner = Rect::new(field.right() - 20, field.y + 20, 1, 1);
    for (at, zone) in [
        (part(10, 50), Zone::Back),
        (part(90, 50), Zone::Forward),
        (part(50, 50), Zone::Menu),
        (corner, Zone::Bookmark),
    ] {
        b.tap(at);
        assert_eq!(b.setup.tried, Some(zone));
    }
    assert_eq!(store.settings_saves(), saves);
    b.choose(Target::Turn(pictures::Turn::Half));
    assert_eq!(b.setup.tried, None, "another choice, nothing tapped yet");
    // No tap does anything, on the corner either.
    let corner_on =
        |b: &Bench| b.setup.lists.iter().flat_map(|l| l.rows()).any(|r| r.id == Some("corner") && r.enabled);
    assert!(corner_on(&b));
    b.choose(Target::Turn(pictures::Turn::Swipes));
    assert!(!corner_on(&b));
    b.tap(corner);
    assert_ne!(b.setup.tried, Some(Zone::Bookmark));
}

/// A page only for the readers that are there, and each part only with its
/// own; the display turning keeps the page.
#[test]
fn steps_that_dont_apply_are_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    for (koreader, amazon) in [(false, false), (true, false), (false, true), (true, true)] {
        let imports = Imports { koreader, amazon };
        let mut b = Bench::with(&store, imports);
        assert_eq!(b.setup.pages.len(), if imports.any() { 5 } else { 4 });
        if !imports.any() {
            continue;
        }
        b.open(Page::Readers);
        assert_eq!(b.on("amazon").is_some(), amazon);
        assert_eq!(b.setup.blocks().count() > 0, koreader);
        let mut state = RelayoutState::default();
        b.setup.relayout_state(&mut state);
        let state = state.setup.unwrap();
        let turned = Rect { w: SCREEN.h, h: SCREEN.w, ..SCREEN };
        let setup = SetupScreen::resume(&b.t, turned, store.clone(), Waker::new(|| {}), &state);
        assert_eq!((setup.current(), setup.pages.len()), (Page::Readers, 5));
    }
    // No light, no gesture for it.
    let gestures = |b: &mut Bench| {
        b.open(Page::Ready);
        b.setup.blocks().count()
    };
    let without = gestures(&mut Bench::new(&store));
    store.set_has_light();
    assert_eq!([without, gestures(&mut Bench::new(&store))], [4, 5]);
}

/// The heading over Wi-Fi transfer and Catalogs asks only once the walk found
/// no books.
#[test]
fn your_books_says_when_there_are_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let (books, more) = (dir.path().join("Books"), dir.path().join("More"));
    std::fs::create_dir_all(&books).unwrap();
    std::fs::create_dir_all(&more).unwrap();
    store.save_library_folders(vec![books.clone(), more.clone()]).unwrap();
    let mut b = Bench::new(&store);
    b.open(Page::Books);
    b.wait("the walk", |s| !s.folders.busy());
    assert_eq!(b.headings(), [format!("No books on the {} yet?", crate::platform::device_name())]);
    std::fs::write(books.join("a.epub"), b"").unwrap();
    with_cx(&b.t, SCREEN, &mut false, |cx| b.setup.on_return(cx));
    b.wait("the walk", |s| !s.folders.busy());
    assert_eq!(b.headings(), ["More books"]);
    assert!(matches!(b.row("transfer"), Action::Push(_)));
    assert!(matches!(b.row("catalogs"), Action::Push(_)));
    let Action::Push(page) = b.choose(Target::AddFolder) else { panic!("a page opens") };
    assert_eq!(page.name(), "Add folder");
    // A folder's switch, saved at once.
    let id = b.setup.lists[0].rows().find(|row| row.name == "Books").and_then(|row| row.id).unwrap();
    b.row(id);
    assert_eq!(store.settings().library_folders, Some(vec![more]));
}

/// The scan waits for the folders chosen before; while the import writes
/// nothing leaves the page, and then what came over is in the button's place.
#[test]
fn bring_over_waits_for_the_folders_and_then_says_what_came() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    // A book in each folder; only the second has KOReader progress.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let (first, second) = (dir.path().join("us/First"), dir.path().join("us/Second"));
    for (folder, name) in [(&first, "library2.epub"), (&second, "library3.epub")] {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::copy(fixtures.join(name), folder.join(name)).unwrap();
    }
    let sidecar = crate::koreader::metadata_path(&second.join("library3.epub")).unwrap();
    std::fs::create_dir_all(sidecar.parent().unwrap()).unwrap();
    std::fs::write(&sidecar, "return { last_xpointer = '/k', percent_finished = 0.5 }").unwrap();
    store.save_library_folders(vec![first.clone()]).unwrap();

    let mut b = Bench::with(&store, BOTH);
    // Your books added the second folder.
    store.save_library_folders(vec![first, second]).unwrap();
    b.open(Page::Readers);
    assert!(b.setup.busy(), "waits for the library's scan");
    settle(&mut b.setup, &b.t, SCREEN);
    b.wait("the scans", |s| !s.busy());
    assert!(!b.setup.readers.offers(Origin::Amazon), "no place from Amazon's reader");

    let bring = Target::BringOver(Origin::Koreader);
    let button = |b: &Bench, label: &str| match &b.setup.over {
        Some(Over::Import(_, panel)) => panel.button(label),
        _ => None,
    };
    // Not now keeps what was found.
    b.choose(bring);
    let not_now = button(&b, "Not now").expect("the panel asks");
    b.tap(not_now);
    assert!(b.setup.over.is_none() && b.setup.readers.offers(Origin::Koreader));

    b.choose(bring);
    let yes = button(&b, "Bring over").expect("the panel asks");
    b.tap(yes);
    assert!(b.setup.importing());
    for go in [Go::Back, Go::Skip, Go::Next] {
        assert!(b.setup.bar.button(go).unwrap().off, "{go:?} is gray");
        assert!(matches!(b.go(go), Action::None));
    }
    assert_eq!(b.setup.current(), Page::Readers);
    b.wait("the import", |s| s.over.is_none());
    b.wait("the scans", |s| !s.busy());
    assert!(!b.setup.bar.button(Go::Next).unwrap().off);
    assert!(!b.setup.readers.offers(Origin::Koreader), "nothing more to bring over");
    assert!(b.setup.targets.is_empty(), "the button went");
    let said = b.setup.readers.says(Origin::Koreader, b.setup.l10n);
    assert!(said.contains("for 1 book"), "{said}");
    // Still so once the display turned.
    let mut state = RelayoutState::default();
    b.setup.relayout_state(&mut state);
    let turned = SetupScreen::resume(&b.t, SCREEN, store.clone(), Waker::new(|| {}), &state.setup.unwrap());
    b.setup = turned.with_open_book(None);
    b.draw();
    assert_eq!(b.setup.readers.says(Origin::Koreader, b.setup.l10n), said);
    // Not in another language, which is saved before setup is built again.
    store.update_settings(|s| s.language = "uk".into()).unwrap();
    let mut state = RelayoutState::default();
    b.setup.relayout_state(&mut state);
    let again = SetupScreen::resume(&b.t, SCREEN, store.clone(), Waker::new(|| {}), &state.setup.unwrap());
    assert_ne!(again.readers.says(Origin::Koreader, again.l10n), said);
    b.open(Page::Ready);
}

#[test]
fn welcome_takes_the_untested_notice_and_marks_it_seen() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let model = DeviceModel { name: "Kindle X".into(), key: "Kindle X".into(), untested: true, ..Default::default() };
    assert!(take_untested(&store, &model));
    assert!(!untested::due(&store.settings(), &model), "no notice after setup");
    assert!(!take_untested(&store, &model));
    assert!(!take_untested(&store, &DeviceModel { untested: false, ..model }));
}

#[test]
fn a_language_is_saved_and_asks_to_be_shown() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let mut b = Bench::new(&store);
    b.row("language");
    let Some(Over::Language(panel)) = &b.setup.over else { panic!("the languages") };
    let mut tiles = (0..).map_while(|i| panel.tile("language", i));
    let tile = tiles.find(|tile| tile.label() == "Українська").expect("on the panel").rect();
    assert!(matches!(b.tap(tile), Action::Language));
    assert_eq!(b.store.settings().language, "uk");
    assert!(store.settings().keyboard_layouts.contains(&KeyboardLayout::Uk), "and its keyboard");
}

/// Setup with all that its pages can show, for the sweeps: `screen`'s pages one
/// after another, laid out.
fn sweep(
    t: &Theme,
    screen: Rect,
    hand: Hand,
    text: &mut TextRenderer,
    l10n: L10n,
    mut each: impl FnMut(&mut SetupScreen, &mut TextRenderer),
) {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir).with_model_name("Kindle Paperwhite Signature Edition (2024)".into());
    store.set_has_light();
    store
        .update_settings(|s| {
            s.language = l10n.code().into();
            s.set_hand(hand);
        })
        .unwrap();
    store.save_library_folders(["Books", "documents", "My Library"].map(|name| dir.path().join(name)).into()).unwrap();
    let state = SetupResume { untested: true, ..SetupResume::default() };
    let mut setup = SetupScreen::resume(t, screen, store.clone(), Waker::new(|| {}), &state);
    // Without the library they would be read from.
    setup.readers.imports = BOTH;
    setup.pages.insert(3, Page::Readers);
    for origin in [Origin::Koreader, Origin::Amazon] {
        setup.readers.set(origin, fullest(origin, store.clone()));
    }
    for page in 0..setup.pages.len() {
        setup.go(page, t);
        setup.lay_out(text, t);
        for part in 0..setup.header.pages {
            setup.header.page = part;
            setup.stale = true;
            setup.lay_out(text, t);
            each(&mut setup, text);
        }
    }
}

/// Every page's buttons, for `screens/fit_tests.rs`.
pub(in crate::screens) fn fills(
    t: &Theme,
    screen: Rect,
    hand: Hand,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<Fills> {
    let mut all = Vec::new();
    sweep(t, screen, hand, text, l10n, |setup, text| {
        let mut buttons: Vec<Rect> = [Go::Back, Go::Skip, Go::Next]
            .into_iter()
            .filter_map(|go| setup.bar.button(go))
            .map(|b| b.rect())
            .collect();
        buttons.extend(setup.header.arrow_rects(t));
        let mut texts = vec![setup.bar.count_rect()];
        for list in &setup.lists {
            let (more, words) = list.fills(text, t);
            buttons.extend(more);
            texts.extend(words);
        }
        for (block, rect) in setup.blocks() {
            let (more, words) = block.fills(setup.shown(), rect, text, t);
            buttons.extend(more);
            texts.extend(words);
        }
        all.push(Fills { name: format!("Setup {:?}", setup.current()), buttons, texts });
    });
    all
}

/// Every page fits every screen in every language, the usual ones in one part.
#[test]
fn every_page_fits() {
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for &l10n in crate::i18n::locales() {
        for (w, h, dpi) in SCREENS.into_iter().chain([(1236, 1648, 300)]) {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            sweep(&t, screen, Hand::Right, &mut text, l10n, |setup, text| {
                let mut found: Vec<String> = setup.lists.iter().flat_map(|list| list.fit_errors(text, &t)).collect();
                for (block, rect) in setup.blocks() {
                    found.extend(block.fit_errors(setup.shown(), rect, l10n, text, &t));
                }
                let (needs, room) = setup.header.title_fit(&t, text);
                if needs > room {
                    found.push(format!("the title needs {needs} of {room}"));
                }
                if h > w && setup.header.pages > 1 {
                    found.push(format!("it has {} parts", setup.header.pages));
                }
                for button in [Go::Back, Go::Skip, Go::Next].into_iter().filter_map(|go| setup.bar.button(go)) {
                    let (label, room) = (button.labels.last().unwrap(), button.label_width(&t));
                    let style = t.text.nav_label.style;
                    let style = crate::ui::widgets::tile::stacked_style(text, label, style, room, t.mm(0.7));
                    if text.width(label, style) > room as f32 {
                        found.push(format!("{label:?} is cut in the bar"));
                    }
                }
                let page = setup.current();
                errors.extend(found.into_iter().map(|what| format!("[{}] {page:?} at {w}x{h}: {what}", l10n.code())));
            });
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
}
