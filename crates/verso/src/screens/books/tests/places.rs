//! Folders and groups as places: series as headings on an author's page,
//! what holding a folder, group or heading offers, and Back.

use super::*;

const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };

/// One author, whose series `S1`, `S2`… have `series[i]` books each and
/// `others` in none. Ids count from 0, in that order.
fn author_fixture(label: &str, series: &[usize], others: usize) -> anyhow::Result<(Store, PathBuf)> {
    let root = temp_root(&format!("author-{label}"));
    let store = Store::at(root.clone());
    store.save_library_folders(vec!["/books".into()])?;
    let named =
        series.iter().enumerate().flat_map(|(s, &n)| (1..=n).map(move |k| (format!("S{}", s + 1), k.to_string())));
    let books = named.chain((0..others).map(|_| Default::default())).enumerate().map(|(i, (series, number))| {
        let mut b = book(i);
        b.path = format!("/books/{i:02}.epub").into();
        b.metadata.title = format!("Title {i:02}");
        b.metadata.creators = vec![library::Creator { name: "Ann Leckie".into(), sort: "Leckie, Ann".into() }];
        (b.metadata.series, b.metadata.series_index) = (series, number);
        b
    });
    store.save_library(&LibraryIndex { books: books.collect(), ..Default::default() })?;
    Ok((store, root))
}

fn open_first_group(books: &mut Books, browse: Browse, cx: &mut EventCx) {
    books.set_browse(browse, cx);
    let group = books.tiles[0].group.clone();
    books.open_group(Some(group), cx);
}

/// Each page's headings and how many books it has.
fn pages(books: &mut Books) -> Vec<(Vec<String>, usize)> {
    let page = books.grid.page;
    let pages = (0..books.grid.pages()).map(|page| {
        books.grid.page = page;
        let headings = books.grid.headings().iter().map(|&(part, _)| books.parts[part].name(books.l10n)).collect();
        (headings, books.grid.cells().len())
    });
    let pages = pages.collect();
    books.grid.page = page;
    pages
}

#[test]
fn an_authors_series_are_headings_on_the_page() -> anyhow::Result<()> {
    let t = Theme::for_dpi(300);
    let page = |headings: &[&str], books| (headings.iter().map(|h| h.to_string()).collect::<Vec<_>>(), books);
    type Pages<'a> = &'a [(&'a [&'a str], usize)];
    // (series, others, pages in Covers, pages in List)
    let cases: [(&[usize], usize, Pages, Pages); 6] = [
        // One part needs no heading, in a series or not; nor has a series of
        // one book its own.
        (&[3], 0, &[(&[], 3)], &[(&[], 3)]),
        (&[1], 2, &[(&[], 3)], &[(&[], 3)]),
        (&[3], 2, &[(&["S1", "Other books"], 5)], &[(&["S1", "Other books"], 5)]),
        // The heading of what doesn't fit goes over with its books.
        (&[3, 2], 1, &[(&["S1", "S2"], 5), (&["Other books"], 1)], &[(&["S1", "S2", "Other books"], 6)]),
        // A part that goes on repeats its heading.
        (&[9, 2], 0, &[(&["S1"], 8), (&["S1", "S2"], 3)], &[(&["S1"], 7), (&["S1", "S2"], 4)]),
        (
            &[2, 2, 2, 2, 2],
            3,
            &[(&["S1", "S2"], 4), (&["S3", "S4"], 4), (&["S5", "Other books"], 5)],
            &[(&["S1", "S2", "S3"], 6), (&["S4", "S5", "Other books"], 6), (&["Other books"], 1)],
        ),
    ];
    for (i, (series, others, covers, rows)) in cases.into_iter().enumerate() {
        let (store, root) = author_fixture(&format!("pages-{i}"), series, others)?;
        let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store);
        with_cx(&t, SCREEN, |cx| {
            open_first_group(&mut books, Browse::Authors, cx);
            for (view, expected) in [(LibraryView::Tiles, covers), (LibraryView::List, rows)] {
                books.set_view(view, cx);
                let expected: Vec<_> = expected.iter().map(|&(headings, n)| page(headings, n)).collect();
                assert_eq!(pages(&mut books), expected, "{series:?} and {others} in {view:?}");
                assert_eq!(books.pager.pages, expected.len());
                // A tap opens, and a tick marks, the book that is drawn there.
                let last = expected.len() - 1;
                books.go_to_page(last, cx);
                let (i, cell) = *books.grid.cells().last().unwrap();
                assert_eq!(i + 1, books.books.len());
                books.start_selection(Target::Book(books.shown_book(0).unwrap().id.clone()), cx);
                tap(&mut books, cell.center(), cx);
                let ticked = Target::Book(books.shown_book(i).unwrap().id.clone());
                assert!(books.selection.as_ref().unwrap().items.contains(&ticked), "{series:?} in {view:?}");
                books.end_selection(cx);
            }
        });
        std::fs::remove_dir_all(root)?;
    }
    Ok(())
}

/// Series were folders inside an author once, and a place saved in one opens
/// where its part starts now.
#[test]
fn a_place_saved_inside_a_series_opens_where_the_series_starts() -> anyhow::Result<()> {
    let t = Theme::for_dpi(300);
    let (store, root) = author_fixture("saved", &[2, 2, 2, 2, 2], 3)?;
    let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store.clone());
    with_cx(&t, SCREEN, |cx| open_first_group(&mut books, Browse::Authors, cx));
    let mut saved = books.navigation.clone();
    let series: Vec<String> =
        books.parts.iter().filter_map(|p| p.series.as_ref()).map(|(key, _)| key.clone()).collect();
    drop(books);
    for (key, page) in [(series[3].as_str(), 1), (series[4].as_str(), 2), ("gone", 0)] {
        saved.series = Some(key.to_owned());
        store.save_navigation(&saved)?;
        let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store.clone());
        assert_eq!((books.pager.page, books.navigation.series.as_deref()), (page, None), "{key}");
        assert_eq!(books.breadcrumb(), ["Authors", "Leckie, Ann"]);
        with_cx(&t, SCREEN, |cx| {
            let back = books.back_button();
            tap(&mut books, back, cx);
        });
        assert!(books.is_top_level(), "one Back leaves it");
    }
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// A held heading offers what a held series does, for its books only.
#[test]
fn holding_a_group_or_a_heading_searches_and_finishes_its_books() -> anyhow::Result<()> {
    let t = Theme::for_dpi(300);
    let (store, root) = author_fixture("held", &[3, 2], 2)?;
    store.save_book("3", &BookState { finished: true, ..Default::default() })?;
    let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store);
    let text = |books: &Books| books.menu().unwrap().text().clone();
    let place = |name: &str, lines: [&str; 2]| HeldText::Place {
        name: name.into(),
        lines: lines.map(str::to_owned).to_vec(),
        within: Vec::new(),
    };
    with_cx(&t, SCREEN, |cx| {
        books.set_browse(Browse::Authors, cx);
        let row = books.grid.cells()[0].1;
        let hold = |books: &mut Books, at: Point, cx: &mut EventCx| {
            for g in [Gesture::Down(at), Gesture::LongPress(at), Gesture::End(at)] {
                books.on_gesture(g, cx);
            }
        };
        hold(&mut books, row.center(), cx);
        assert_eq!(text(&books), place("Leckie, Ann", ["7 books", "1 finished"]));
        assert_eq!(books.menu_labels(), ["Search", "Finished"]);
        let panel = books.menu().unwrap();
        // Joined to the bottom bar: no book is being read here.
        assert_eq!(panel.rect(), Rect::new(860, books.nav.rect().y - 340, 376, 340), "the design's panel");
        let ring = panel.ring().unwrap();
        assert_eq!((ring.x, ring.right()), (24, 1212), "around the whole row, outside the margins");
        assert!(ring.y > row.y && ring.bottom() < row.bottom(), "clear of the lines between rows");
        books.overlay = None;

        tap(&mut books, row.center(), cx);
        let headings = books.grid.headings().to_vec();
        hold(&mut books, headings[1].1.center(), cx);
        assert_eq!(text(&books), place("S2", ["2 books", "1 finished"]));
        assert!(headings[1].1.intersect(&books.menu().unwrap().ring().unwrap()).is_some());
        books.tap_menu("Finished", cx);
        let question = books.ask().unwrap();
        assert_eq!(question.title(cx.l10n), "Finish “S2”?");
        assert!(question.text().starts_with("The book not finished yet"), "{}", question.text());
        let ConfirmRequest::Mark(_, ids, true) = &question.request else { panic!("marks them finished") };
        assert_eq!(ids, &["3", "4"]);
        books.overlay = None;
        // Its Search finds only its books, and closes to the author's page.
        hold(&mut books, headings[0].1.center(), cx);
        assert_eq!(text(&books), place("S1", ["3 books", ""]), "none finished says nothing");
        books.tap_menu("Search", cx);
        books.search_for("Title", cx);
        assert_eq!(books.shown_books().map(|b| b.id.as_str()).collect::<Vec<_>>(), ["0", "1", "2"]);
        books.open_browse_panel(books.hand(), &t);
        let here = books.browse_panel().unwrap().tile(BrowseChoice::Here).unwrap();
        assert_eq!((here.label(), here.on), ("S1", true));
        books.overlay = None;
        books.toggle_search(cx);
        assert_eq!(books.breadcrumb(), ["Authors", "Leckie, Ann"]);
        // Not while selecting.
        books.start_selection(Target::Book("0".into()), cx);
        hold(&mut books, headings[0].1.center(), cx);
        assert!(books.menu().is_none());
    });
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// A series' row says how many of its books are finished once every state is
/// known, and reads none for it.
#[test]
fn series_rows_fill_in_how_many_books_are_finished() -> anyhow::Result<()> {
    let t = Theme::for_dpi(300);
    let (store, root) = author_fixture("rows", &[4, 2], 3)?;
    store.save_book("1", &BookState { finished: true, ..Default::default() })?;
    let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store.clone());
    // As at a start: the folder's page has read its own books' states.
    books.states.clear();
    with_cx(&t, SCREEN, |cx| books.set_browse(Browse::Series, cx));
    let lines = |b: &Books| b.tiles.iter().map(|tile| b.group_line(tile, b.l10n)).collect::<Vec<_>>();
    let expected = |end: &str| {
        let line = |line: &str, end: &str| (line.to_owned(), end.to_owned());
        vec![line("Ann Leckie, 4 books", end), line("Ann Leckie, 2 books", ""), line("3 books", "")]
    };
    assert!(books.states.is_empty(), "drawn without them");
    assert_eq!(lines(&books), expected(""));
    assert_eq!(books.states_seq, Some(books.warm_seq), "the worker is asked");
    let ids: Vec<String> = (0..9).map(|i| i.to_string()).collect();
    crate::screens::books::opening::load_states(
        &store,
        &mut books.states,
        &mut books.states_loaded,
        ids.iter().map(String::as_str),
    );
    assert_eq!(lines(&books), expected("Finished: 1 of 4"));
    assert_eq!(books.tiles[2].name, "Not in a series");
    assert_eq!(books.library_subtitle(), "2 series", "the books in none aren't one");
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn a_held_folder_says_where_it_is_and_back_climbs_out_one_level_at_a_time() -> anyhow::Result<()> {
    let root = temp_root("deep");
    let store = Store::at(root.clone());
    store.save_library_folders(vec!["/mnt/documents".into(), "/mnt/usb/documents".into()])?;
    let paths = ["Fiction/Mystery/Doyle/a", "Fiction/Mystery/b", "Fiction/c", "d"];
    let mut list: Vec<Book> = (0..5).map(book).collect();
    for (b, path) in list.iter_mut().zip(paths) {
        b.path = format!("/mnt/documents/{path}.epub").into();
    }
    list[4].path = "/mnt/usb/documents/e.epub".into();
    let empty_folders = vec![PathBuf::from("/mnt/documents/Empty")];
    store.save_library(&LibraryIndex { books: list, empty_folders, ..Default::default() })?;
    let t = Theme::for_dpi(300);
    let mut books = browsing_books(&t, SCREEN, Rc::new(Worker::stub()), store);
    books.scanning = false;
    let at = |path: &str| PathBuf::from("/mnt/documents").join(path);
    let held = |books: &mut Books, path: PathBuf| {
        books.open_folder_menu(path, Point::new(200, 300), &t);
        let HeldText::Place { name, lines, within } = books.menu().unwrap().text().clone() else { panic!() };
        (name, lines.join(" "), within.join(" › "))
    };
    let said = |name: &str, line: &str, within: &str| (name.to_owned(), line.to_owned(), within.to_owned());
    with_cx(&t, SCREEN, |cx| {
        // Two top folders have one name: the whole path tells them apart.
        assert_eq!(held(&mut books, "/mnt/documents".into()), said("documents", "4 books", "/mnt"));
        books.navigate(Some("/mnt/documents".into()), cx);
        assert_eq!(held(&mut books, at("Fiction")), said("Fiction", "3 books", "/mnt/documents"));
        assert_eq!(books.menu_labels(), ["Search", "Select", "Finished", "Rename", "Move", "Delete"]);
        let (panel, cover) = (books.menu().unwrap(), books.grid.cells()[1].1);
        assert_eq!((panel.rect().w, panel.rect().bottom()), (376, books.nav.rect().y));
        assert!(panel.ring().unwrap().contains_rect(&Rect { h: 333, ..cover }), "around the folder's place");
        assert_eq!(held(&mut books, at("Fiction/Mystery")), said("Mystery", "2 books", "/mnt/documents › Fiction"));
        assert_eq!(held(&mut books, at("Empty")), said("Empty", "No books", "/mnt/documents"));
        assert!(books.menu_tile("Finished").dimmed, "nothing to finish");
        books.overlay = None;

        for path in ["Fiction", "Fiction/Mystery", "Fiction/Mystery/Doyle"] {
            books.navigate(Some(at(path)), cx);
        }
        for path in ["Fiction/Mystery", "Fiction", ""] {
            let back = books.back_button();
            tap(&mut books, back, cx);
            assert_eq!(books.navigation.folder, Some(PathBuf::from("/mnt/documents").join(path)));
        }
        assert_eq!(books.library_subtitle(), "2 folders, 1 book", "what is listed here");
        let back = books.back_button();
        tap(&mut books, back, cx);
        assert!(books.is_top_level() && books.frame.back.is_none());
        assert_eq!(books.library_subtitle(), "2 folders");
    });
    std::fs::remove_dir_all(root)?;
    Ok(())
}
