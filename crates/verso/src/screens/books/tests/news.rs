//! News on Home (`news.rs`): from the files the crash report, the launcher and
//! the update check leave, to the row and what a tap on it does.
use super::*;
use crate::screens::books::news::Kind;
use crate::screens::settings::{PageId, SettingsScreen};

fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// All five wait, as an older Verso and the launcher leave them.
fn everything(root: &std::path::Path) {
    let device = root.join("device");
    write(device.join("verso/reports/crash-20261222-214700.txt"), "Verso crashed");
    let installed = verso_update::Installed {
        format: verso_update::FORMAT,
        version: env!("CARGO_PKG_VERSION").parse().unwrap(),
        dev: false,
        components: Vec::new(),
    };
    write(device.join(verso_update::INSTALLED_PATH), &serde_json::to_string(&installed).unwrap());
    write(device.join(crate::update::whats_new::SEEN_PATH), "0.6.0\n");
    write(
        device.join(verso_update::launcher::ROLLBACK_PATH),
        r#"{"format":1,"from":"99.0.1","to":"0.6.8","reason":"exit","status":101,"log":["a line"]}"#,
    );
    let offer = verso_update::check::Offer {
        version: "99.0.0".parse().unwrap(),
        released: "2026-12-01".into(),
        notes: "Faster page turns.".into(),
        components: vec!["app".into()],
        download: 6_100_000,
        unpacked: 7_000_000,
    };
    let state = verso_update::check::State {
        releases_of: Some(crate::update::RELEASES_OF.into()),
        available: Some(offer),
        ..Default::default()
    };
    write(device.join(verso_update::check::STATE_PATH), &serde_json::to_string(&state).unwrap());
}

/// A start of Verso, on a model it wasn't tested on.
fn start(root: &std::path::Path) -> (Books, Theme, Rect) {
    let model = crate::platform::DeviceModel {
        name: "Kindle Basic 4 (2022)".into(),
        untested: true,
        key: "basic".into(),
        ..Default::default()
    };
    let store = Store::at(root.to_owned()).with_untested_model(&model);
    store.update_settings(|s| s.setup_done = true).unwrap();
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let books = Books::with_library(&t, screen, Rc::new(Worker::stub()), store, Some(LibraryWorker::stub()));
    (books, t, screen)
}

fn row(books: &Books) -> Option<(String, String)> {
    books.news.row(L10n::english()).map(|mut row| (row.titles.remove(0), row.line))
}

/// Taps the row; what it opens.
fn open(books: &mut Books, cx: &mut EventCx) -> Action {
    let row = books.home_view.news.expect("a row").center();
    press(books, row, cx)
}

fn press(books: &mut Books, p: Point, cx: &mut EventCx) -> Action {
    books.on_gesture(Gesture::Down(p), cx);
    books.on_gesture(Gesture::Tap(p), cx)
}

fn answer(books: &mut Books, screen: Rect, t: &Theme, i: usize, cx: &mut EventCx) -> Action {
    let Some(Overlay::News(panel)) = &mut books.overlay else { panic!("a panel is open") };
    let at = panel.stand(screen, t)[i];
    press(books, at, cx)
}

/// They come one at a time and in order. A tap beside a panel leaves its row,
/// OK or its page ends it, and it stays gone after a restart.
#[test]
fn five_at_once_come_in_order_and_stay_gone() {
    let root = temp_root("news-order");
    everything(&root);
    let app = env!("CARGO_PKG_VERSION");
    let expected = [
        (Kind::Crash, "The app closed by itself".to_owned(), "A report was saved"),
        (Kind::Back, "Back to Verso 0.6.8".to_owned(), "Version 99.0.1 didn’t start"),
        (Kind::WhatsNew, format!("Updated to version {app}"), "See what’s new"),
        (Kind::Untested, "Not tested on this Kindle yet".to_owned(), "What to do if something looks wrong"),
        (Kind::Update, "Version 99.0.0 is ready".to_owned(), "What’s new, and the update"),
    ];
    for (kind, title, line) in expected {
        // Started anew for each: what was ended stays so.
        let (mut books, t, screen) = start(&root);
        assert_eq!(books.news.first(), Some(kind));
        assert_eq!(row(&books), Some((title, line.to_owned())), "{kind:?}");
        with_cx(&t, screen, |cx| match open(&mut books, cx) {
            Action::OpenSettings(Some(SettingsScreen::WhatsNew(versions))) => {
                assert_eq!(kind, Kind::WhatsNew);
                assert_eq!(versions[0].to_string(), app);
                assert_ne!(books.news.first(), Some(kind));
            }
            Action::OpenSettings(Some(SettingsScreen::Page(page))) => {
                assert_eq!((kind, page), (Kind::Update, PageId::Updates));
                assert_eq!(books.news.first(), Some(kind), "it is answered there");
            }
            Action::None => {
                let Some(Overlay::News(panel)) = &mut books.overlay else { panic!("{kind:?}") };
                panel.stand(screen, &t);
                press(&mut books, Point::new(200, 300), cx);
                assert!(books.overlay.is_none());
                assert_eq!(books.news.first(), Some(kind), "a tap beside it leaves the row");
                open(&mut books, cx);
                let Some(Overlay::News(panel)) = &books.overlay else { panic!("{kind:?}") };
                let count = panel.count();
                assert_eq!(count, if kind == Kind::Untested { 1 } else { 2 });
                if count == 2 {
                    match (kind, answer(&mut books, screen, &t, 0, cx)) {
                        (Kind::Crash, Action::OpenSettings(Some(SettingsScreen::Page(PageId::Transfer)))) => {}
                        (Kind::Back, Action::OpenSettings(Some(SettingsScreen::RollbackLog))) => {}
                        _ => panic!("{kind:?}"),
                    }
                    assert!(books.overlay.is_some(), "it is still there on the way back");
                }
                answer(&mut books, screen, &t, count - 1, cx);
                assert!(books.overlay.is_none());
                assert_ne!(books.news.first(), Some(kind));
            }
            _ => panic!("{kind:?}"),
        });
    }
    // Later on the page, and none is left.
    let (mut books, t, screen) = start(&root);
    books.updates.postpone(&"99.0.0".parse().unwrap());
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert!(books.news.first().is_none() && books.home_view.news.is_none());
    drop(books);
    // Later is saved on a thread of its own.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while start(&root).0.news.first().is_some() {
        assert!(std::time::Instant::now() < deadline, "it stays gone after a restart");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // What came while its panel was open shows as soon as that closes.
    everything(&root);
    let (mut books, t, screen) = start(&root);
    with_cx(&t, screen, |cx| {
        open(&mut books, cx);
        let update = books.news.update.take();
        books.update_revision = u64::MAX;
        answer(&mut books, screen, &t, 1, cx);
        assert!(books.overlay.is_none() && update.is_some());
        assert_eq!(books.news.update, update);
    });
    drop(books);
    std::fs::remove_dir_all(root).ok();
}

/// Without books the row is above the buttons, all of them still there; with
/// one it comes after it. Verso started in a book tells it back on Home.
#[test]
fn the_row_is_there_without_books_with_one_and_after_a_book() -> anyhow::Result<()> {
    let root = temp_root("news-empty");
    everything(&root);
    let (mut books, t, screen) = start(&root);
    let row = books.home_view.news.expect("no books");
    let (mut canvas, mut text, mut icons) = renderers(screen.w, screen.h);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    assert!(books.home_view.ways.iter().all(|w| w.rect.y >= row.bottom() && w.rect.bottom() <= books.nav.rect().y));
    drop(books);
    std::fs::remove_dir_all(root).ok();

    let (store, root) = collection_fixture("news-one-book")?;
    let mut index = store.library();
    index.books.truncate(1);
    store.save_library(&index)?;
    store.rebuild_home_summary(&index)?;
    let id = index.books[0].id.clone();
    everything(&store.root());
    let (mut books, t, screen) = start(&store.root());
    let row = books.home_view.news.expect("one book");
    assert!(books.home_view.lead_id.is_some() && row.y >= books.home_view.lead.bottom());
    with_cx(&t, screen, |cx| {
        books.open(id, cx);
        assert!(books.reader.is_some() && books.overlay.is_none(), "nothing opens by itself");
        books.reader = None;
        books.returned(cx);
        assert!(books.home_view.news.is_some());
    });
    drop(books);
    std::fs::remove_dir_all(root).ok();
    Ok(())
}
