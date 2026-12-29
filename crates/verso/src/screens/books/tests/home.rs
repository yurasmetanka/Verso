//! The Home screen: its layout, messages, settings, deferred updates and
//! the Stats button's label.

use super::super::home::{LeadText, home_row_cover};
use super::*;
use crate::screens::nav::Place;
use crate::ui::press::{Look, Target};

/// Home on the screen the design is drawn for, over a stubbed scan.
fn paperwhite_home(store: &Store) -> (Books, Theme, Rect) {
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let books = Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    (books, t, screen)
}

/// Opened states for the first `n` books: the newest first, `started` of
/// them with a position.
fn open_books(store: &Store, index: &LibraryIndex, n: usize, started: usize) -> anyhow::Result<()> {
    for (i, b) in index.books.iter().take(n).enumerate() {
        let state = BookState {
            position: if i < started { crate::document::Position("p1".into()) } else { Default::default() },
            progress: if i < started { 3400 } else { 0 },
            last_opened: 100 - i as u64,
            ..Default::default()
        };
        store.save_book(&b.id, &state)?;
    }
    store.rebuild_home_summary(index)?;
    Ok(())
}

/// The Stats button's label, in its longest form.
fn stats_label(books: &Books) -> &str {
    &books.nav.buttons[Place::Stats.index()].labels[0]
}

#[test]
fn home_is_summary_only_and_defers_updates_under_touch_and_details() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-lazy")?;
    let index = store.library();
    for (i, b) in index.books.iter().take(6).enumerate() {
        store.save_book(
            &b.id,
            &BookState {
                position: crate::document::Position("exact".into()),
                last_opened: i as u64 + 1,
                progress: 4321,
                ..Default::default()
            },
        )?;
    }
    store.rebuild_home_summary(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = Books::with_store(&t, screen, Rc::new(Worker::stub()), store.clone());
    assert!(books.is_home());
    assert!(!books.browsing_ready);
    assert!(books.index.books.is_empty() && books.states.is_empty() && books.collections.folders.is_empty());
    assert_eq!(books.home_view.lead_id.as_deref(), Some("5"));
    assert_eq!(books.books.len(), 4);
    with_cx(&t, screen, |cx| {
        let point = books.home_view.lead.center();
        books.on_gesture(Gesture::Down(point), cx);
        books.pending_home = Some(Summary::default());
        books.pending = Some(Snapshot { index: Arc::new(index.clone()), ..Default::default() });
        books.apply_pending(cx);
        assert_eq!(books.home_view.lead_id.as_deref(), Some("5"));
        books.on_gesture(Gesture::LongPress(point), cx);
        books.on_gesture(Gesture::End(point), cx);
        assert!(books.menu().is_some());
        books.apply_pending(cx);
        assert!(books.pending_home.is_some());
        books.overlay = None;
        books.open_browse_panel(crate::ui::widgets::side_panel::Side::Right, &t);
        books.apply_pending(cx);
        assert!(books.pending_home.is_some());
        books.overlay = None;
        assert!(books.apply_pending(cx));
        assert!(books.books.is_empty() && books.home_view.lead_id.is_none());
        assert!(books.pending.is_some());
        assert!(!books.browsing_ready && books.states.is_empty());
        // Search from Home prepares the index once, then closes back to Home.
        books.toggle_search(cx);
        assert!(books.browsing_ready);
        assert_eq!(books.search.as_ref().unwrap().scope, Scope::All);
        assert!(books.search.as_ref().unwrap().here.is_none());
        books.toggle_search(cx);
        assert!(books.is_home());
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn home_puts_the_large_book_the_rows_and_the_news_where_the_design_has_them() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-portrait-spec")?;
    let index = store.library();
    open_books(&store, &index, 6, 2)?;
    let (mut books, t, screen) = paperwhite_home(&store);
    assert_eq!(books.home_view.lead_id.as_deref(), Some("0"));
    assert_eq!(books.home_view.lead_cover, Rect::new(48, 88, 304, 456));
    let rows: Vec<_> = books.grid.cells().into_iter().map(|(_, cell)| cell).collect();
    assert_eq!(rows, [592, 804, 1016, 1228].map(|y| Rect::new(48, y, 1140, 212)));
    assert_eq!(home_row_cover(rows[0], &t), Rect::new(48, 612, 116, 174));
    assert_eq!(books.nav.rect().y, 1484);
    assert!(books.home_view.news.is_none());

    // News takes the last row's place, or the one after the last row.
    books.news.update = Some(("0.9.0".parse()?, false));
    books.refresh(&t);
    assert_eq!((books.books.len(), books.home_view.news), (3, Some(rows[3])));
    books.home.books.truncate(2);
    books.refresh(&t);
    assert_eq!((books.books.len(), books.home_view.news), (1, Some(rows[1])));

    // A pressed row keeps its cover as it is, and holding it opens its menu.
    let point = rows[0].center();
    with_cx(&t, screen, |cx| _ = books.on_gesture(Gesture::Down(point), cx));
    let (mut canvas, mut text, mut icons) = renderers(screen.w, screen.h);
    let mut hints = Vec::new();
    let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
    books.draw(&mut cx);
    let pressed = Target::at(&cx.targets, point).expect("the row");
    assert_eq!((pressed.look, &pressed.pictures[..]), (Look::Inverted, &[home_row_cover(rows[0], &t)][..]));
    with_cx(&t, screen, |cx| _ = books.on_gesture(Gesture::LongPress(point), cx));
    assert!(books.menu().is_some());
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn a_wide_home_has_two_rows_under_the_large_book_and_four_beside_it() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-landscape-spec")?;
    open_books(&store, &store.library(), 8, 1)?;
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1648, 1236));
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    let rows = |books: &Books| books.grid.cells().iter().map(|(_, r)| (r.x, r.y, r.w)).collect::<Vec<_>>();
    assert_eq!(books.home_view.lead, Rect::new(48, 88, 752, 456));
    let under = [592, 804].map(|y| (48, y, 752));
    let beside = [74, 286, 498, 710].map(|y| (848, y, 752));
    assert_eq!(rows(&books), [&under[..], &beside].concat());

    // A synopsis takes the place of the first two beside it.
    let lead = books.home_lead().unwrap().book.clone();
    books.home_synopsis = Some(crate::store::Synopsis { id: lead.id, stamp: lead.stamp, text: "Words.".into() });
    books.refresh(&t);
    assert_eq!(books.home_view.synopsis, Some(Rect::new(848, 88, 752, 380)));
    assert_eq!(rows(&books), [&under[..], &beside[2..]].concat());
    // And the news of the last row.
    books.news.update = Some(("0.9.0".parse()?, false));
    books.refresh(&t);
    assert_eq!((books.books.len(), books.home_view.news), (3, Some(Rect::new(848, 710, 752, 212))));
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_synopsis_gets_the_whole_lines_left_between_author_and_chapter() {
    let t = Theme::for_dpi(300);
    let area = Rect::new(400, 88, 788, 456);
    let line = LeadText::synopsis_style(&t).line;
    assert_eq!(line, 38);
    for (title_lines, want) in [(1, 5), (2, 3), (3, 0)] {
        let at = LeadText::at(area, title_lines, true, true, &t);
        assert_eq!(at.synopsis.h / line, want, "under {title_lines} title lines");
        assert_eq!(at.synopsis.y - at.author.bottom(), 16);
        assert!(at.author.bottom() <= at.place.y, "{title_lines} title lines");
        assert!(want == 0 || at.place.y - at.synopsis.bottom() >= 20);
    }
    // One line would say too little: the place stays empty.
    let short = Rect { h: area.h - 3 * line, ..area };
    assert_eq!(LeadText::at(short, 1, true, true, &t).synopsis.h / line, 2);
    let shorter = Rect { h: area.h - 4 * line, ..area };
    assert_eq!(LeadText::at(shorter, 1, true, true, &t).synopsis.h, 0);
}

/// Today, when it lasts another minute; just before midnight, tomorrow.
fn a_day_that_lasts() -> crate::stats::Day {
    let day_at = |unix| crate::stats::Day::at(unix, crate::clock::utc_offset).expect("the clock is set");
    loop {
        let now = crate::update::unix_now();
        if day_at(now) == day_at(now + 60) {
            return day_at(now);
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

/// What the label says is `screens::nav`'s; here, when it is read again.
#[test]
fn the_stats_button_follows_a_book_a_goal_a_wake_and_the_clock() -> anyhow::Result<()> {
    use crate::stats::Day;
    let (store, root) = collection_fixture("stats-label")?;
    let today = a_day_that_lasts();
    let read_on = |day: Day, mins: u64| {
        let summary = crate::stats::store::StatsSummary {
            version: 1,
            date: day.to_string(),
            today_secs: mins * 60,
            today_pages: Some(mins),
            week_start: day.monday().to_string(),
            week_secs: mins * 60,
            week_pages: Some(mins),
        };
        std::fs::create_dir_all(crate::stats::store::dir(&root))?;
        crate::store::atomic(&crate::stats::store::dir(&root).join("summary.json"), &summary)
    };
    let read = |mins| read_on(today, mins);
    store.update_settings(|s| (s.daily_reading_goal_mins, s.daily_reading_goal_pages) = (30, 50))?;
    open_books(&store, &store.library(), 1, 1)?;
    let (mut books, t, screen) = paperwhite_home(&store);
    assert_eq!(stats_label(&books), "0 of 30 min");
    with_cx(&t, screen, |cx| {
        let lead = books.home_view.lead.center();
        tap(&mut books, lead, cx);
        assert!(books.reader.is_some());
        read(20).unwrap();
        books.returned(cx);
        assert_eq!(stats_label(&books), "20 of 30 min", "after a book");
        // Stats was over Home and its goal changed kind.
        store.update_settings(|s| s.daily_goal_kind = crate::store::GoalKind::Pages).unwrap();
        books.on_return(cx);
        assert_eq!(stats_label(&books), "20 of 50 pages");
    });
    read(50)?;
    books.on_wake(std::time::Instant::now());
    assert_eq!(stats_label(&books), "Goal met");
    // With the clock too: after midnight what was read is yesterday's.
    read_on(Day(today.0 - 1), 50)?;
    with_cx(&t, screen, |cx| {
        books.clock_due = Some(cx.now);
        books.on_tick(cx);
        assert!(*cx.needs_redraw);
    });
    assert_eq!(stats_label(&books), "0 of 50 pages");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn the_bottom_bar_opens_each_place_and_stats_goes_over_books() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("bottom-bar")?;
    let (mut books, t, screen) = paperwhite_home(&store);
    let columns = books.nav.rect().columns(4, 0);
    let tap_place = |books: &mut Books, place: Place| {
        let mut action = Action::None;
        with_cx(&t, screen, |cx| {
            let point = columns[place.index()].center();
            books.on_gesture(Gesture::Down(point), cx);
            action = books.on_gesture(Gesture::Tap(point), cx);
        });
        action
    };
    tap_place(&mut books, Place::Library);
    assert!(!books.is_home() && books.search.is_none());
    assert_eq!(books.nav.open, Some(Place::Library.index()));
    assert!(matches!(tap_place(&mut books, Place::Stats), Action::Push(_)));
    tap_place(&mut books, Place::Home);
    assert!(books.is_home());
    assert_eq!(books.nav.open, Some(Place::Home.index()));
    tap_place(&mut books, Place::Search);
    assert!(books.search.is_some() && books.typing());
    // The keyboard stands where the bar is; without it Search is a place like
    // the others, and coming back to it starts empty.
    with_cx(&t, screen, |cx| books.search_for("Title", cx));
    assert_eq!(books.nav.open, Some(Place::Search.index()));
    assert!(matches!(tap_place(&mut books, Place::Stats), Action::Push(_)));
    // From Stats, over whatever Books shows.
    with_cx(&t, screen, |cx| {
        assert!(books.is_home(), "the page Search was opened from");
        for place in [Place::Search, Place::Home, Place::Search] {
            assert!(matches!(books.open_place(place, cx), Action::None));
        }
        assert_eq!(books.search.as_ref().unwrap().field.value(), "");
        assert!(books.asks_nothing());
        books.open_place(Place::Library, cx);
        assert!(!books.is_home());
        books.open_place(Place::Library, cx);
        assert!(!books.is_home(), "the open one does nothing");
        // From a page over Books, whose bar has Stats too.
        assert!(matches!(books.open_place(Place::Stats, cx), Action::Push(_)));
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn a_home_without_books_says_why_and_offers_ways_to_get_some() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-states")?;
    let (mut books, t, screen) = paperwhite_home(&store);
    let ways = |books: &Books| books.home_view.ways.iter().map(|w| w.way).collect::<Vec<_>>();
    // Before the first scan ends, there is nothing to tap.
    assert!(books.home_view.lead_id.is_none() && books.books.is_empty());
    assert_eq!((books.home_view.message, ways(&books)), (Some(HomeMessage::Finding), vec![]));
    // The worker calls the unscanned Home complete. Only a finished scan
    // of these folders says there are no books.
    books.home.complete = true;
    let mut redraw = false;
    with_cx(&t, screen, |cx| {
        books.on_background(cx);
        redraw = *cx.needs_redraw;
    });
    assert!(!redraw, "nothing new to show");
    books.scanning = false;
    for roots in [None, Some(vec![PathBuf::from("/old")])] {
        books.scanned = roots;
        assert_eq!(books.home_message(), Some(HomeMessage::Finding));
    }
    books.scanned = Some(books.roots.clone());
    for waiting in [true, false] {
        books.pending_home = waiting.then(Summary::default);
        let message = if waiting { HomeMessage::Finding } else { HomeMessage::NoBooks };
        assert_eq!(books.home_message(), Some(message));
    }
    books.changes = vec![(1, PathChange::Remove("/books/x.epub".into()))];
    assert_eq!(books.home_message(), Some(HomeMessage::Finding), "the worker's Home may still bring books");
    books.changes.clear();
    with_cx(&t, screen, |cx| {
        books.redraw_home_message(cx);
        assert!(*cx.needs_redraw, "an empty scan changes no book, but the message");
    });
    // No books: a row for each way to get some, tappable anywhere. Choose
    // folders opens Settings' Folders page alone, so Back comes back here.
    assert_eq!(ways(&books), [Way::Transfer, Way::Folders]);
    let tap_way = |books: &mut Books, i: usize| {
        let row = books.home_view.ways[i].rect;
        assert_eq!(row, Rect::new(48, 592 + 212 * i as i32, 1140, 212));
        let point = Point::new(row.right() - 10, row.bottom() - 10);
        let mut action = Action::None;
        with_cx(&t, screen, |cx| {
            books.on_gesture(Gesture::Down(point), cx);
            action = books.on_gesture(Gesture::Tap(point), cx);
        });
        action
    };
    use crate::screens::settings::PageId;
    for (i, id) in [PageId::Transfer, PageId::LibraryFolders].into_iter().enumerate() {
        assert!(matches!(tap_way(&mut books, i), Action::OpenSettings(page) if page == Some(id.into())));
    }
    // Catalogues are a third way once one is set up.
    store.update_catalogs(|catalogs| {
        catalogs.push(crate::store::Catalog {
            id: "one".into(),
            name: "One".into(),
            url: "http://127.0.0.1/opds".into(),
            username: String::new(),
            password: String::new(),
            preset: "other".into(),
        })
    })?;
    with_cx(&t, screen, |cx| books.on_return(cx));
    assert_eq!(ways(&books), [Way::Transfer, Way::Folders, Way::Catalogs]);
    assert!(matches!(tap_way(&mut books, 2), Action::Push(_)));
    // A 6" screen on its side has room for them too, beside, under the news.
    books.news.update = Some(("0.9.0".parse()?, false));
    books.screen = Rect::new(0, 0, 800, 600);
    books.refresh(&Theme::for_dpi(167));
    assert!(books.home_view.news.is_some());
    assert_eq!(ways(&books), [Way::Transfer, Way::Folders]);
    (books.news.update, books.screen) = (None, screen);
    books.refresh(&t);
    // A folder that isn't there can only be chosen again.
    books.missing_roots = vec!["/books".into()];
    with_cx(&t, screen, |cx| books.redraw_home_message(cx));
    assert_eq!((books.home_view.message, ways(&books)), (Some(HomeMessage::FolderMissing), vec![Way::Folders]));
    books.missing_roots.clear();

    // Nothing opened yet: the newest book large, four more under it. The
    // first one opened takes its place, and with the second only those show.
    let index = store.library();
    for (opened, lead, shown) in [(0, None, 4), (1, Some("1"), 4), (2, Some("2"), 1)] {
        if opened > 0 {
            let state = BookState {
                position: crate::document::Position("p".into()),
                last_opened: opened,
                ..Default::default()
            };
            store.save_book(&index.books[opened as usize].id, &state)?;
        }
        store.rebuild_home_summary(&index)?;
        books.home = store.home_summary().unwrap();
        books.refresh(&t);
        let first = books.home.shelf(1).first().map(|e| e.book.id.clone());
        let lead = lead.map(str::to_owned).or(first);
        assert!(lead.is_some());
        assert_eq!((&books.home_view.lead_id, books.books.len()), (&lead, shown), "{opened} opened");
        assert!(books.shown_books().all(|b| Some(&b.id) != lead.as_ref()), "the large book isn't a row too");
        assert_eq!((books.home_message(), ways(&books)), (None, vec![]));
    }
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn home_settings_hide_recent_books_and_reading_stats() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-settings")?;
    let mut index = store.library();
    for (i, b) in index.books.iter_mut().take(5).enumerate() {
        b.cover = library::Cover::Ready(format!("cover-{i}.png"));
    }
    open_books(&store, &index, 5, 1)?;
    store.update_settings(|s| {
        (s.home_recent_books, s.home_reading_stats, s.daily_reading_goal_mins) = (false, false, 30);
    })?;
    let (mut books, t, screen) = paperwhite_home(&store);
    assert!(books.home_view.lead_id.is_some() && books.books.is_empty(), "the current book alone");
    let cover = books.home_view.lead_cover;
    let covers = books.home_covers(&t);
    assert_eq!(covers.len(), 1);
    let hero = covers::needs_hero(cover.w as u32, cover.h as u32);
    assert_eq!(covers[0].fit, if hero { Fit::Hero } else { Fit::Cover });
    assert_eq!(stats_label(&books), "Stats");

    // With nothing in progress, Home asks to open a book from Library.
    let unopened = index.books.iter().map(|b| library::home::Entry::new(b, &BookState::default()));
    books.home = Summary::select(unopened);
    books.refresh(&t);
    assert!(books.home_view.lead_id.is_none() && books.books.is_empty());
    assert_eq!(books.home_view.message, Some(HomeMessage::OpenLibrary));

    // Turned back on in Settings, both are there again.
    store.update_settings(|s| (s.home_recent_books, s.home_reading_stats) = (true, true))?;
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert_eq!(stats_label(&books), "0 of 30 min");
    assert!(books.home_view.lead_id.is_some() && !books.books.is_empty());
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn home_hero_cover_falls_back_then_upgrades_when_ready() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-hero-upgrade")?;
    store.update_settings(|s| (s.home_recent_books, s.home_reading_stats) = (false, false))?;
    let mut index = store.library();
    let book = &mut index.books[0];
    book.cover = Cover::Ready(book.id.clone());
    let key = book.id.clone();
    store.save_library(&index)?;
    store.save_book(
        &key,
        &BookState {
            position: crate::document::Position("p1".into()),
            progress: 2500,
            last_opened: 10,
            ..Default::default()
        },
    )?;
    store.rebuild_home_summary(&index)?;
    image::GrayImage::from_pixel(covers::WIDTH, covers::HEIGHT, image::Luma([187]))
        .save(crate::library::covers::in_shard(store.cover_path(&key)))?;

    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    let cover = books.home_view.lead_cover;
    assert!(covers::needs_hero(cover.w as u32, cover.h as u32));

    // First draw: hero PNG absent -> falls back to the 288x432 thumbnail and requests the hero once.
    let (_, mut text, mut icons) = renderers(1, 1);
    let mut canvas = crate::gfx::Canvas::new(screen.w as u32, screen.h as u32);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    let (cw, ch) = (cover.w as u32, cover.h as u32);
    let cache_key = (key.clone(), cover.w, cover.h, Fit::Hero);
    assert_eq!(books.thumbnails.images[&cache_key].cover.sample_pixel(cw / 2, ch / 2), 187);
    // Second draw before hero finishes does not duplicate the request.
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    assert!(books.thumbnails.take_hero_request().is_none());

    // Once the worker writes the hero PNG and notifies, the fallback entry is evicted and replaced.
    std::fs::create_dir_all(store.hero_cover_dir())?;
    image::GrayImage::from_pixel(cw, ch, image::Luma([221])).save(store.hero_cover_path(&key, cw, ch))?;
    books.thumbnails.hero_ready(&[(key.clone(), cw, ch)]);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    assert_eq!(books.thumbnails.images[&cache_key].cover.sample_pixel(cw / 2, ch / 2), 221);
    assert!(books.thumbnails.take_hero_request().is_none());

    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn noop_gestures_and_settled_home_status_do_not_redraw_but_presses_do() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("noop-redraws")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.home_active = true;
    books.home.complete = true;
    books.refresh(&t);
    let run = |books: &mut Books, g: Gesture| {
        let mut redraw = false;
        with_cx(&t, screen, |cx| {
            books.on_gesture(g, cx);
            redraw = *cx.needs_redraw;
        });
        redraw
    };
    // No-op touch on empty corner changes nothing visually.
    let empty = Point::new(1, 1);
    assert!(!run(&mut books, Gesture::Down(empty)));
    assert!(!run(&mut books, Gesture::Move(empty)));
    assert!(!run(&mut books, Gesture::Cancel(empty)));
    // Pressing and cancelling a button of the bottom bar keeps immediate feedback.
    let button = books.nav.rect().columns(4, 0)[Place::Library.index()].center();
    assert!(run(&mut books, Gesture::Down(button)), "a press on the bar redraws");
    assert!(run(&mut books, Gesture::Cancel(button)), "its cancel redraws");
    assert!(!run(&mut books, Gesture::Cancel(button)), "second cancel is a no-op");
    // Pressing and cancelling a grid cover in Library keeps immediate feedback.
    with_cx(&t, screen, |cx| books.open_library(cx));
    let cell = books.grid.cells()[0].1.center();
    assert!(run(&mut books, Gesture::Down(cell)), "press on grid item redraws");
    assert!(run(&mut books, Gesture::Cancel(cell)), "cancel on grid item redraws");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn changing_library_folders_forgets_the_counts_until_the_new_scan_finishes() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-folder-change")?;
    let index = store.library();
    store.rebuild_home_summary(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    let old_roots = books.roots.clone();
    assert!(!books.browsing_ready);
    assert!(books.home.library_books > 0);
    assert!(!books.library_counts_scanning);

    // 1. Replacing the library folder before Library was opened clears stale
    // counts until the new folder's pass finishes.
    let other = root.join("other");
    std::fs::create_dir_all(&other)?;
    store.save_library_folders(vec![other.clone()])?;
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert_eq!((books.home.library_folders, books.home.library_books), (0, 0));
    assert!(books.library_counts_scanning);

    // Reopening before the new scan finishes does not show stale counts from home.json.
    let reopened = Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    assert!(reopened.library_counts_scanning);
    assert_eq!((reopened.home.library_folders, reopened.home.library_books), (0, 0));
    drop(reopened);

    // An earlier pass finishing for the old roots changes nothing.
    books.library.post_scanned(old_roots.clone());
    books.library.post_status(crate::library::worker::Status { scanning: false, working: false, ..Default::default() });
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert!(books.library_counts_scanning);

    // Once the new folder's pass finishes, its result counts.
    books.library.post_scanned(vec![other.clone()]);
    books.library.post_status(crate::library::worker::Status { scanning: false, working: false, ..Default::default() });
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert!(!books.library_counts_scanning);
    assert_eq!((books.home.library_folders, books.home.library_books), (0, 0));

    // 2. The same with browsing_ready and existing counts > 0, and a second
    // folder added.
    books.index = Arc::new(index);
    books.roots = old_roots.clone();
    books.scanned = Some(old_roots.clone());
    books.browsing_ready = true;
    books.rebuild_collections();
    books.home.set_library_counts(books.collections.top_level_counts(&books.roots));
    assert!(books.home.library_books > 0);
    let added = vec![old_roots[0].clone(), other];
    store.save_library_folders(added.clone())?;
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert!(books.home.library_books > 0, "existing folder's books remain in collections");
    assert!(books.library_counts_scanning);

    let mut updated = Summary::default();
    updated.set_library_counts((2, 2, 9));
    books.library.post_home(updated, 0);
    books.library.post_scanned(added);
    books.library.post_status(crate::library::worker::Status { scanning: false, working: false, ..Default::default() });
    with_cx(&t, screen, |cx| books.on_background(cx));
    assert!(!books.library_counts_scanning);
    assert_eq!(books.home.library_books, 9);

    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn home_book_opens_from_its_summary_without_library_json() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("home-summary-open")?;
    let mut index = store.library();
    let id = index.books[0].id.clone();
    let b = &mut index.books[0];
    (b.metadata.language, b.metadata.series, b.metadata.series_index) = ("ru".into(), "Mistborn".into(), "1".into());
    b.fingerprint = "f".repeat(64);
    store.save_library(&index)?;
    let state = BookState { position: crate::document::Position("exact".into()), last_opened: 9, ..Default::default() };
    store.save_book(&id, &state)?;
    store.rebuild_home_summary(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let open = |store: &Store| {
        let (worker, commands) = Worker::recording_stub();
        let mut books = Books::with_library(&t, screen, Rc::new(worker), store.clone(), Some(LibraryWorker::stub()));
        assert!(books.is_home() && !books.browsing_ready);
        with_cx(&t, screen, |cx| books.open(id.clone(), cx));
        assert!(books.reader.is_some());
        let language = commands.try_iter().find_map(|c| match c {
            Command::Open { language, .. } => Some(language),
            _ => None,
        });
        (books, language)
    };
    // Opening a Home book doesn't read library.json: it would say "de".
    let mut other = index.clone();
    other.books[0].metadata.language = "de".into();
    store.save_library(&other)?;
    let (books, language) = open(&store);
    assert_eq!(language.as_deref(), Some("ru"));
    drop(books);
    // Details on Home before any snapshot reads the full record.
    store.save_library(&index)?;
    let mut books =
        Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
    let about = books.known(&id, &t).about;
    assert!(!books.browsing_ready);
    assert!(about.iter().any(|(_, value)| value.contains("Mistborn")), "{about:?}");
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
