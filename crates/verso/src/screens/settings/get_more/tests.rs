//! The page's rules for search and order, what a row and its panel say in each
//! state, and what their tiles do.
use std::sync::Arc;

use verso_update::{CATALOG_FORMAT, Catalog, Languages, Pack};

use super::*;
use crate::dictionary::downloads::{Installed, Job, Status, Step};
use crate::geom::Rect;
use crate::gfx::TextRenderer;
use crate::screens::Screen as _;
use crate::screens::settings::frame::SettingsFrame;
use crate::screens::settings::testing::env;
use crate::screens::settings::tests::Bench;
use crate::store::Hand;
use crate::ui::fit::{Fills, SCREENS};
use crate::ui::theme::Theme;

pub(crate) fn pack(id: &str, from: &str, to: &str, download: u64) -> Pack {
    Pack {
        id: id.into(),
        version: "v1".into(),
        name: format!("{id} pack"),
        description: "Words with senses and examples.".into(),
        kind: if id.contains("thesaurus") { "thesaurus" } else { "dictionary" }.into(),
        languages: Languages { from: from.into(), to: to.into() },
        variant: "full".into(),
        download,
        unpacked: download * 3,
        sha256: "0".repeat(64),
        archive: format!("{id}-0000000000000000.tar.gz"),
        index_format: 2,
        licence: "CC BY-SA 4.0".into(),
        attribution: "From the English Wiktionary, by its contributors, extracted with Wiktextract (kaikki.org)."
            .into(),
        source_url: "https://en.wiktionary.org/".into(),
        min_app: "0.1.0".parse().unwrap(),
    }
}

fn ids(packs: &[Pack], items: &[Item]) -> Vec<String> {
    let l10n = L10n::default();
    items
        .iter()
        .map(|item| match item {
            Item::Heading(h) => format!("# {}", l10n.t(h)),
            Item::Pack(i) => packs[*i].id.clone(),
        })
        .collect()
}

fn catalog() -> Vec<Pack> {
    vec![
        pack("en-thesaurus", "en", "en", 10_000_000),
        pack("en-wiktionary", "en", "en", 150_000_000),
        pack("de-en", "de", "en", 20_000_000),
        pack("de", "de", "de", 30_000_000),
        pack("fr-en", "fr", "en", 15_000_000),
        pack("ru-en", "ru", "en", 12_000_000),
    ]
}

/// English and native language names find a language's packs, with or
/// without accents and in any case; a pair code only that pair; every
/// word typed must match.
#[test]
fn search_matches_english_and_native_names_and_pair_codes() {
    let packs = catalog();
    let found = |query| ids(&packs, &arrange(&packs, &[], query, L10n::english()));
    assert_eq!(found("German"), ["de", "de-en"]);
    assert_eq!(found("deutsch"), ["de", "de-en"]);
    assert_eq!(found("FRANCAIS"), ["fr-en"]);
    assert_eq!(found("français"), ["fr-en"]);
    assert_eq!(found("русский"), ["ru-en"]);
    assert_eq!(found("de-en"), ["de-en"]);
    assert_eq!(found("german english"), ["de-en"]);
    assert_eq!(found("thesaurus"), ["en-thesaurus"]);
    assert!(found("klingon").is_empty());
    assert_eq!(found("  ").len(), packs.len());
}

#[test]
fn language_counts_prefer_saved_detection_then_tags_and_break_ties_by_code() -> anyhow::Result<()> {
    use crate::library::language::{DETECTOR_VERSION, DetectedLanguage};
    use crate::library::{LibraryIndex, selection_tests::book};
    use crate::store::BookState;

    let dir = tempfile::tempdir()?;
    let store = Store::at(dir.path().to_owned());
    let mut books: Vec<_> = (0..5).map(book).collect();
    for (b, tag) in books.iter_mut().zip(["en", "ru", "fr", "de", "it"]) {
        b.metadata.language = tag.into();
    }
    books[4].available = false;
    store.save_library(&LibraryIndex { books, ..Default::default() })?;
    let detected = DetectedLanguage { code: "ru".into(), reliable: true, version: DETECTOR_VERSION };
    store.save_book("0", &BookState { language: Some(detected), ..Default::default() })?;
    assert_eq!(book_languages(&store), ["ru", "de", "fr"]);
    Ok(())
}

/// Packs for the books' languages come first, most books first, under a
/// heading; the others follow A–Z by language, a language's own
/// dictionaries before its translations. No books, no headings.
#[test]
fn book_languages_come_first() {
    let packs = catalog();
    let order = |books: &[&str], query| {
        let books: Vec<String> = books.iter().map(|s| s.to_string()).collect();
        ids(&packs, &arrange(&packs, &books, query, L10n::english()))
    };
    assert_eq!(order(&[], ""), ["en-thesaurus", "en-wiktionary", "fr-en", "de", "de-en", "ru-en"]);
    assert_eq!(
        order(&["ru", "de", "ja"], ""),
        [
            "# In your books’ languages",
            "ru-en",
            "de",
            "de-en",
            "# Other languages",
            "en-thesaurus",
            "en-wiktionary",
            "fr-en"
        ]
    );
    assert_eq!(
        order(&["ru", "de"], "english"),
        ["# In your books’ languages", "ru-en", "de-en", "# Other languages", "en-thesaurus", "en-wiktionary", "fr-en"]
    );
    assert_eq!(order(&["ja"], "german"), ["de", "de-en"]);
}

/// Settings at `at` with `packs` offered by a list that was just fetched.
fn open(dir: &tempfile::TempDir, packs: Vec<Pack>, at: impl Into<SettingsScreen>) -> (Bench, Store) {
    let store = Store::at(dir.path().join("data"));
    let catalog = Catalog { format: CATALOG_FORMAT, generated: "2026-12-02".into(), packs };
    pretend(&store, |s| (s.catalog, s.fresh, s.fetching) = (Some(Arc::new(catalog)), true, true));
    let mut b = Bench::new(&store, at);
    pretend(&store, |s| s.fetching = false);
    b.settle();
    (b, store)
}

pub(crate) fn pretend(store: &Store, change: impl FnOnce(&mut Status)) {
    store.dictionary_downloads().pretend(change);
}

/// What stands at the end of a pack's row: its word, or its picture.
fn row_end(b: &Bench, pack: &str) -> (Option<String>, End) {
    let row = b.frame.list().rows().find(|row| row.id == Some(row_of(pack))).unwrap_or_else(|| panic!("{pack}"));
    (row.value.clone(), row.end)
}

/// A tap on a pack's row, on whichever part of the list it is.
fn open_row(b: &mut Bench, pack: &str) {
    while b.frame.list().rect_of(|row| row.id == Some(row_of(pack))).is_none() {
        b.turn_page();
    }
    b.press(row_of(pack));
}

/// The rows of the open panel with the texts of its notes.
fn panel(b: &Bench) -> Vec<(RowId, String)> {
    let sections = b.frame.panel().expect("a panel").page.sections();
    let rows = sections.into_iter().flat_map(|s| s.rows);
    rows.map(|r| (r.id, [r.note, r.small_print].into_iter().flatten().collect::<Vec<_>>().join(" "))).collect()
}

fn no_space() -> InstallError {
    InstallError::NotEnoughSpace { needed: 600_000_000, free: 200_000_000 }
}

/// The page in each state it has: with packs of both headings, a panel in each
/// state of its pack with the longest texts there are, and the field over the
/// keys and in the bar.
fn states(t: &Theme, screen: Rect, hand: Hand, l10n: L10n) -> Vec<(&'static str, SettingsFrame)> {
    let dir = tempfile::tempdir().unwrap();
    let mut long = pack("en-gcide", "en", "en", 182_400_000);
    long.name = "English (classic, Webster's 1913)".into();
    long.description = "English words with pronunciation, short definitions, synonyms and examples, from Open English \
                        WordNet."
        .into();
    long.attribution = "From GCIDE 0.54, the GNU Collaborative International Dictionary of English, by Patrick J. \
                        Cassidy, Sergey Poznyakoff and its contributors: Webster's Revised Unabridged Dictionary \
                        (1913) with additions from WordNet and others."
        .into();
    let newer = Pack { id: "en-newer".into(), min_app: "99.0.0".parse().unwrap(), ..long.clone() };
    let offered = Pack { version: "v2".into(), ..long.clone() };
    let (_, store) = open(&dir, [catalog(), vec![offered, newer]].concat(), PageId::Reading);
    store
        .update_settings(|s| {
            s.language = l10n.code().into();
            s.set_hand(hand);
        })
        .unwrap();
    let env = env(&store);
    let page = |change: &dyn Fn(&mut Status), at: SettingsScreen| {
        pretend(&store, |s| {
            (s.fetching, s.working, s.queued, s.failed) = (true, None, Vec::new(), Vec::new());
            s.installed.packs.clear();
            change(s);
        });
        SettingsFrame::at(t, screen, env.clone(), at)
    };
    let panel = |change: &dyn Fn(&mut Status)| page(change, SettingsScreen::DictionaryPack("en-gcide".into()));
    let working = |step: Step| panel(&move |s| s.working = Some(("en-gcide".into(), step.clone())));
    let failed = |s: &mut Status| s.failed = vec![("en-gcide".into(), no_space())];
    let all = |s: &mut Status| {
        failed(s);
        s.installed.packs = vec![pack("fr-en", "fr", "en", 1)];
        s.working = Some(("de".into(), Step::Downloading { done: 100, total: 100 }));
        s.catalog_error = Some(InstallError::Network(crate::update::CheckError::NotConnected));
        s.fresh = false;
    };
    let finding = |words: &str, typing: bool| {
        let mut frame = page(&|_| {}, PageId::GetMore.into());
        let field = SearchField::new(l10n.t("get-dicts-search-placeholder")).closing();
        let page = frame.page_mut::<GetMorePage>().unwrap();
        page.finder = Some(Finder::new(&store, field, words));
        if typing {
            page.finder.as_mut().unwrap().type_on();
        }
        page.on_find();
        frame
    };
    vec![
        ("the page", page(&all, PageId::GetMore.into())),
        ("get", panel(&|_| {})),
        ("failed", panel(&failed)),
        ("update", panel(&|s| s.installed.packs = vec![long.clone()])),
        (
            "installed",
            page(
                &|s| s.installed.packs = vec![pack("fr-en", "fr", "en", 1)],
                SettingsScreen::DictionaryPack("fr-en".into()),
            ),
        ),
        ("waiting", panel(&|s| s.queued = vec![Job::Install("en-gcide".into())])),
        ("installing", working(Step::Installing)),
        ("removing", working(Step::Removing)),
        ("needs a newer Verso", page(&|_| {}, SettingsScreen::DictionaryPack("en-newer".into()))),
        ("typing", finding("en", true)),
        ("found", finding("en", false)),
        ("nothing found", finding("klingon", true)),
    ]
}

pub(in crate::screens::settings) fn fills(
    t: &Theme,
    screen: Rect,
    hand: Hand,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<Fills> {
    let name = |name| format!("Get dictionaries, {name}");
    states(t, screen, hand, l10n).into_iter().map(|(at, mut frame)| frame.tappable_fills(&name(at), text, t)).collect()
}

#[test]
fn every_state_fits_every_screen() {
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for &l10n in crate::i18n::locales() {
        for (w, h, dpi) in SCREENS.into_iter().chain([(1236, 1648, 300), (1648, 1236, 300)]) {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            for (name, mut frame) in states(&t, screen, Hand::Right, l10n) {
                errors.extend(frame.fit_errors(&mut text, &t).into_iter().map(|e| format!("{name}: {e}")));
                // The small print may go, not what stands in the way.
                let newer = l10n.fmt(
                    "pack-sheet-needs-newer-original",
                    &[("version", "99.0.0".into()), ("based", crate::update::upstream_version().to_string().into())],
                );
                let must = match name {
                    "failed" => install_error_plain(&no_space(), l10n),
                    "needs a newer Verso" => newer,
                    _ => continue,
                };
                let says = frame.panel().unwrap().says();
                if !says.contains(&must.split_whitespace().collect::<String>()) {
                    errors.push(format!("{name}: [{}] at {w}x{h} it doesn't say why", l10n.code()));
                }
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// Each state of a pack, on its row and in its panel. A pack the catalog
/// dropped stays, to be removed; from 100 MB the panel asks for the charger; an
/// error is in the panel, with what the pack is still good for.
#[test]
fn a_row_and_its_panel_say_where_a_pack_stands() {
    let dir = tempfile::tempdir().unwrap();
    let mut offered = catalog();
    offered[2].version = "v2".into();
    offered.push(Pack { min_app: "99.0.0".parse().unwrap(), ..pack("it-en", "it", "en", 9_000_000) });
    let (mut b, store) = open(&dir, offered, PageId::GetMore);
    let step = |step: Step| Some(("ru-en".to_owned(), step));
    pretend(&store, |s| {
        s.installed.packs = ["de-en", "fr-en", "la-en"].map(|id| pack(id, &id[..2], "en", 1_000_000)).into();
        s.queued = vec![Job::Install("de".into())];
        s.failed = vec![("en-thesaurus".into(), InstallError::LowBattery(12))];
    });
    let icon = End::Icon(Icon::Download);
    let word = |word: &str| (Some(word.to_owned()), End::Nothing);
    let about = |b: &Bench| panel(b).remove(0).1;
    for (id, end, tiles) in [
        ("en-wiktionary", (None, icon), &["charge", "get"][..]),
        ("ru-en", (None, icon), &["get"]),
        ("de-en", word("Update"), &["update"]),
        ("fr-en", word("Installed"), &["dictionaries", "remove"]),
        ("la-en", word("Installed"), &["dictionaries", "remove"]),
        ("de", word("Waiting"), &["stop"]),
        ("en-thesaurus", word("Failed"), &["error", "again"]),
        ("it-en", word("Needs a newer Verso"), &["needs_newer"]),
    ] {
        b.settle();
        assert_eq!(row_end(&b, id), end, "{id}");
        open_row(&mut b, id);
        assert_eq!(panel(&b)[1..].iter().map(|(id, _)| *id).collect::<Vec<_>>(), tiles, "{id}");
        if id == "en-thesaurus" {
            assert!(panel(&b)[1].1.contains("battery is at 12%"));
        }
        b.close_panel();
    }
    open_row(&mut b, "en-wiktionary");
    assert_eq!(
        about(&b),
        "Words with senses and examples. 150 MB, 450 MB on the Kindle. From the English Wiktionary, by its \
         contributors, extracted with Wiktextract (kaikki.org), CC BY-SA 4.0."
    );
    // The panel follows the job that runs.
    b.close_panel();
    open_row(&mut b, "ru-en");
    let half = Step::Downloading { done: 40, total: 100 };
    for (now, end, tiles) in [
        (Step::Preparing, word("Preparing"), "stop"),
        (half, (Some("40%".into()), End::Progress(40)), "stop"),
        (Step::Unpacking, word("Unpacking"), "stop"),
        (Step::Installing, word("Installing"), "step"),
        (Step::Removing, word("Removing"), "step"),
    ] {
        pretend(&store, |s| s.working = step(now.clone()));
        b.settle();
        assert_eq!(row_end(&b, "ru-en"), end);
        assert_eq!(panel(&b)[1].0, tiles, "{now:?}");
    }
    // The catalog has it no more, and it isn't installed: nothing to show.
    pretend(&store, |s| (s.working, s.catalog) = (None, None));
    b.settle();
    assert!(b.frame.panel().is_none());
}

/// A second one waits for the first, also after the page was left; Stop takes
/// it out of the line, or stops the one that runs.
#[test]
fn two_wait_in_line_and_stop_ends_them() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = open(&dir, catalog(), PageId::Lookup);
    let downloads = store.dictionary_downloads();
    b.press("get_more");
    for id in ["fr-en", "de"] {
        b.press(row_of(id));
        b.press("get");
        assert!(b.frame.panel().is_none(), "its row shows how it goes");
        assert_eq!(row_end(&b, id).0.as_deref(), Some("Waiting"), "without news of the first");
    }
    assert_eq!(downloads.status().queued, ["fr-en", "de"].map(|id| Job::Install(id.into())));
    b.tap(b.frame.back_button());
    pretend(&store, |s| {
        s.queued.remove(0);
        s.working = Some(("fr-en".into(), Step::Downloading { done: 62, total: 100 }));
    });
    b.press("get_more");
    b.settle();
    assert_eq!(row_end(&b, "fr-en"), (Some("62%".into()), End::Progress(62)));
    assert_eq!(row_end(&b, "de").0.as_deref(), Some("Waiting"));
    b.press(row_of("de"));
    b.press("stop");
    b.settle();
    assert!(downloads.status().queued.is_empty() && !downloads.is_stopping());
    assert_eq!(row_end(&b, "de"), (None, End::Icon(Icon::Download)));
    b.press(row_of("fr-en"));
    b.press("stop");
    assert!(downloads.is_stopping());
    // An update that was stopped leaves the old one, and isn't "ready".
    pretend(&store, |s| {
        s.working = None;
        s.installed.packs = vec![Pack { version: "v0".into(), ..pack("fr-en", "fr", "en", 1) }];
    });
    assert_eq!(b.settle(), None);
    assert_eq!(row_end(&b, "fr-en").0.as_deref(), Some("Update"));
    pretend(&store, |s| s.working = Some(("fr-en".into(), Step::Installing)));
    b.settle();
    // It says so once one is ready.
    pretend(&store, |s| {
        s.working = None;
        s.installed.packs = vec![pack("fr-en", "fr", "en", 1)];
    });
    assert_eq!(b.settle().as_deref(), Some("fr-en pack is ready"));
}

/// Dictionaries with one of the reader's own and the pack "fr-en" installed.
pub(crate) fn with_french(dir: &tempfile::TempDir) -> (Bench, Store) {
    use crate::screens::settings::dictionaries::tests::install;
    let store = Store::at(dir.path().join("data"));
    store.save_dictionary_folders(&[]).unwrap();
    install(&store.dictionary_dir(), &["Oxford"]);
    install(&store.dictionary_downloads_dir().join("fr-en"), &["French"]);
    let installed = Installed { packs: vec![pack("fr-en", "fr", "en", 15_000_000)], ..Default::default() };
    // Without this the recovery at the start drops the record.
    let itself = serde_json::json!({"id": "fr-en", "version": "v1"}).to_string();
    std::fs::write(store.dictionary_downloads_dir().join("fr-en/pack.json"), itself).unwrap();
    let file = store.dictionary_downloads_dir().join("installed.json");
    std::fs::write(file, serde_json::to_vec(&installed).unwrap()).unwrap();
    let (mut b, store) = open(dir, catalog(), PageId::Lookup);
    pretend(&store, |s| s.installed = installed);
    b.settle();
    (b, store)
}

/// The panel of an installed pack says where it is in the list, and leads
/// there: back to the page it was opened from, or a step deeper from elsewhere.
/// Remove asks nothing.
#[test]
fn an_installed_pack_leads_to_the_list_or_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = with_french(&dir);
    let names: Vec<_> = b.rows().into_iter().map(|(name, ..)| name).collect();
    let last = names.iter().position(|n| n == "French").unwrap() == 1;
    b.press("get_more");
    b.settle();
    b.press(row_of("fr-en"));
    b.settle();
    let place = if last { "last" } else { "first" };
    assert_eq!(panel(&b)[0].1, format!("45 MB on the Kindle. It’s {place} in your list of dictionaries."));
    b.press("dictionaries");
    assert_eq!(b.frame.name(), PageId::Lookup.log_name());
    b.tap(b.frame.back_button());
    assert_eq!(b.frame.name(), PageId::Reading.log_name(), "it wasn't opened a second time");

    // From the lookup: Back returns there, by way of this page.
    let at = SettingsScreen::DictionaryPack("fr-en".into());
    b.frame = SettingsFrame::at(&b.t, b.screen, env(&store), at).alone();
    b.draw();
    b.press("dictionaries");
    assert_eq!(b.frame.name(), PageId::Lookup.log_name());
    b.tap(b.frame.back_button());
    assert_eq!(b.frame.name(), PageId::GetMore.log_name());
    b.press(row_of("fr-en"));
    b.press("remove");
    assert_eq!(store.dictionary_downloads().status().queued, [Job::Remove("fr-en".into())]);
}

/// With a set for its language, a pack is turned on there and not in the
/// Default list: that is the place the panel speaks of and leads to. Where it
/// is on only in the Default one, that is.
#[test]
fn a_pack_of_a_language_with_its_own_set_leads_to_the_list_it_is_on_in() {
    let own = SettingsScreen::DictionarySet("french".into());
    let table = [
        (true, false, "first", own.clone()),
        (false, true, "last", PageId::Lookup.into()),
        (true, true, "turned off", own),
    ];
    for (off_in_default, off_in_own, place, list) in table {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        let id = Store::at(data.clone()).dictionary_downloads_dir().join("fr-en/French.ifo");
        let set = |of: &str, languages: &[&str], disabled: bool| {
            let oxford = serde_json::json!({ "id": "Oxford.ifo", "disabled": of != "default" });
            let french = serde_json::json!({ "id": id, "disabled": disabled });
            serde_json::json!({ "id": of, "name": of, "languages": languages, "dictionaries": [oxford, french] })
        };
        let sets = [set("default", &[], off_in_default), set("french", &["fr"], off_in_own)];
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("dictionaries.json"), serde_json::json!({ "sets": sets }).to_string()).unwrap();
        let (mut b, _store) = with_french(&dir);
        b.press("get_more");
        b.settle();
        b.press(row_of("fr-en"));
        b.settle();
        assert_eq!(panel(&b)[0].1, format!("45 MB on the Kindle. It’s {place} in your list of dictionaries."));
        b.press("dictionaries");
        let page = b.frame.page::<crate::screens::settings::dictionaries::SetPage>().unwrap();
        assert_eq!(page.relayout_screen(), list);
    }
}

/// The field above the keys finds as it is typed in, and says how many; its ×
/// empties it and then closes it, as Back does. A row opens its panel over what
/// was found.
#[test]
fn a_field_finds_packs_and_closes_again() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, _store) = open(&dir, catalog(), PageId::GetMore);
    let all = b.rows().len();
    let find = |b: &mut Bench| {
        let button = b.frame.find_button(&b.t);
        b.tap(button);
        assert!(b.frame.finder_shown().is_some_and(Finder::is_typing));
    };
    let count = |b: &Bench| b.frame.page::<GetMorePage>().unwrap().found(L10n::default());
    find(&mut b);
    assert_eq!(b.rows().len(), all);
    b.type_words("germ");
    assert_eq!((b.rows().len(), count(&b).0.as_str()), (2, "2 dictionaries"));
    assert!(!b.frame.can_auto_turn());
    b.press(row_of("de-en"));
    assert_eq!(panel(&b).last().unwrap().0, "get");
    assert!(b.frame.finder_shown().is_some_and(|finder| !finder.is_typing()), "in the bar, with what was found");
    b.close_panel();
    assert_eq!(b.rows().len(), 2);
    let clear = |b: &Bench| b.frame.finder_shown().unwrap().clear_rect(&b.t).unwrap();
    b.tap(clear(&b));
    assert!(b.frame.finder_shown().is_none(), "nothing is typed, and no keyboard to type");
    assert_eq!(b.rows().len(), all);

    find(&mut b);
    b.type_words("klingon");
    assert_eq!(count(&b), ("0 dictionaries".into(), Some("No dictionaries match".into())));
    b.tap(clear(&b));
    assert!(b.frame.finder_shown().is_some());
    // Backspace held on nothing.
    crate::screens::settings::testing::type_text(&mut b.frame, &b.t, b.screen, crate::platform::TextInput::Clear);
    assert!(b.frame.finder_shown().is_some_and(Finder::is_typing));
    b.tap(clear(&b));
    assert!(b.frame.finder_shown().is_none());

    find(&mut b);
    b.type_words("french");
    b.tap(Rect::new(b.screen.w / 2, 700, 1, 1));
    b.tap(b.frame.back_button());
    assert_eq!((b.frame.finder_shown().is_none(), b.rows().len()), (true, all));
    assert_eq!(b.frame.name(), PageId::GetMore.log_name(), "Back only closed the search");
}

/// Offline the saved list shows, with a line above it.
#[test]
fn offline_the_saved_list_shows_with_a_line_above() {
    let dir = tempfile::tempdir().unwrap();
    let (mut b, store) = open(&dir, catalog(), PageId::GetMore);
    let rows = b.rows().len();
    assert!(!b.ids().contains(&"note"));
    let error = InstallError::Network(crate::update::CheckError::NotConnected);
    pretend(&store, |s| (s.fresh, s.catalog_error) = (false, Some(error)));
    b.settle();
    assert!(b.rows()[0].0.starts_with("Showing the list from"), "{:?}", b.rows()[0]);
    assert_eq!(b.rows().len(), rows + 1);
}
