//! Layout fits: grid columns, tiles, the header row and badges across
//! screen sizes.

use super::super::home::{LeadText, home_row_cover, notice_titles};
use super::*;
use crate::screens::books::cover_draw::{cover_labels, cover_title_style};
use crate::screens::books::rows::{Items, library_area, library_grid};
use crate::store::ProgressStyle;
use crate::store::SearchedIn;
use crate::ui::widgets::first_fitting;

#[test]
fn library_grid_columns_follow_the_screen_size() {
    let cases = [
        ((600, 800, 167), (4, 3)),
        ((800, 600, 167), (6, 2)),
        ((1072, 1448, 300), (4, 3)),
        ((1448, 1072, 300), (6, 2)),
        ((1236, 1648, 300), (4, 3)),
        ((1272, 1696, 300), (4, 3)),
        ((1696, 1272, 300), (6, 2)),
        ((1860, 2480, 300), (6, 5)),
        ((2480, 1860, 300), (9, 3)),
    ];
    for ((w, h, dpi), want) in cases {
        let t = Theme::for_dpi(dpi);
        let screen = Rect::new(0, 0, w, h);
        let area = library_area(screen, &t);
        let grid = library_grid(screen, area, Items::Count(100), LibraryView::Tiles, &t);
        let cells = grid.cells();
        let cols = cells.iter().filter(|(_, c)| c.y == cells[0].1.y).count();
        assert_eq!((cols, cells.len() / cols), want, "{w}x{h} @ {dpi}");
        // Covers stay about the Paperwhite's size, never tiny, and with their
        // titles never leave the area.
        let cover = grid_cover_rect(&grid, cells[0].1, &t);
        let cover_mm = cover.w as f32 * 25.4 / t.dpi;
        assert!((14.0..=19.0).contains(&cover_mm), "{w}x{h}: cover {cover_mm} mm wide");
        let last = grid_cover_rect(&grid, cells[cells.len() - 1].1, &t);
        assert!(area.contains_rect(&last.union(&cover_labels(last, &t).1)), "{w}x{h}: {last:?} in {area:?}");
        if (w, h) == (1236, 1648) {
            // The design's covers.
            let covers: Vec<Rect> = cells.iter().map(|(_, c)| grid_cover_rect(&grid, *c, &t)).collect();
            assert_eq!(covers[..4].iter().map(|c| c.x).collect::<Vec<_>>(), [48, 354, 660, 966]);
            assert_eq!([0, 4, 8].map(|i| covers[i].y), [164, 565, 966]);
            assert!(covers.iter().all(|c| (c.w, c.h) == (222, 333)));
        }
    }
}

#[test]
fn small_text_covers_shrink_the_title_instead_of_breaking_words() {
    let mut text = crate::gfx::TextRenderer::new();
    let t = Theme::for_dpi(167);
    // A 3 × 3 grid cover on the 6" 167 dpi Basic, inside its insets.
    let width = 76;
    for title in ["Footnotes fixture", "Selection fixture", "Internationalization"] {
        let style = cover_title_style(&mut text, title, width, &t);
        assert!(style.size >= t.pt(5.5) && style.size <= t.heading.size, "{title}");
        if style.size > t.pt(5.5) {
            for word in title.split_whitespace() {
                assert!(text.width(word, style) <= width as f32, "{title}: {word} at {}", style.size);
            }
        }
    }
    // Short titles keep the full 10 pt.
    assert_eq!(cover_title_style(&mut text, "Dune", width, &t).size, t.heading.size);
}

#[test]
fn number_badges_follow_the_setting_and_multiselect() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("badges")?;
    std::fs::create_dir_all(store.cover_path("x").parent().unwrap())?;
    let mut index = store.library();
    for (k, b) in index.books.iter_mut().filter(|b| b.path.starts_with("/books/Fiction/Nested")).enumerate() {
        b.metadata.series = "Saga".into();
        b.metadata.series_index = format!("{}", k + 1);
        b.cover = Cover::Ready(b.id.clone());
        image::GrayImage::from_pixel(covers::WIDTH, covers::HEIGHT, image::Luma([0xcc]))
            .save(crate::library::covers::in_shard(store.cover_path(&b.id)))?;
    }
    store.save_library(&index)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.scanning = false;
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
    });
    assert_eq!(books.sort, Sort::Title);
    let cover0 = books.cover_rect(books.grid.cells()[0].1, &t);
    let inset = t.mm(1.0);
    let badge_h = t.mm(4.0);
    // Right edge of the top-right number badge interior (away from any digit stroke center).
    let sample = (cover0.right() - inset - 2, cover0.y + inset + badge_h / 2);
    let draw_px = |books: &mut Books| {
        let (mut canvas, mut text, mut icons) = renderers(1272, 1696);
        canvas.fill(PAPER);
        books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        canvas.gray_data()[sample.1 as usize * 1272 + sample.0 as usize]
    };

    assert_eq!(draw_px(&mut books), INK_FILL, "number badge draws in Title sort");
    let first_id = books.shown_book(0).unwrap().id.clone();
    let second_id = books.shown_book(1).unwrap().id.clone();
    with_cx(&t, screen, |cx| books.start_selection(Target::Book(first_id), cx));
    assert_eq!(draw_px(&mut books), 0xcc, "number badge hides during multi-select");
    // Carrying hides the selection tick and shows the number badge again.
    with_cx(&t, screen, |cx| books.start_move(vec![Target::Book(second_id)], cx));
    assert!(books.carrying());
    assert_eq!(draw_px(&mut books), INK_FILL, "number badge returns while carrying");
    with_cx(&t, screen, |cx| books.end_selection(cx));
    let mut settings = store.settings();
    settings.series_badges = false;
    store.save_settings(&settings)?;
    let mut forced = Vec::new();
    books.apply_folder_changes(&mut EventCx {
        theme: &t,
        screen,
        l10n: L10n::default(),
        now: std::time::Instant::now(),
        toast: &mut None,
        forced: &mut forced,
        needs_redraw: &mut false,
        swipe: &mut None,
        battery: None,
        dark: false,
    });
    assert!(forced.is_empty(), "covers don't flash for a badge: {forced:?}");
    assert_eq!(draw_px(&mut books), 0xcc, "the setting turns number badges off");

    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn list_view_keeps_the_first_item_and_loads_covers_at_a_rows_size() -> anyhow::Result<()> {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let shows = |books: &Books, item: usize| books.grid.cells().iter().any(|(i, _)| *i == item);
    let (store, root) = collection_fixture("list-view")?;
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        books.navigate(Some("/books/Fiction/Nested".into()), cx);
        books.go_to_page(1, cx);
        // Switching either way shows the page holding the first item on screen.
        for view in [LibraryView::List, LibraryView::Tiles, LibraryView::List] {
            let first = books.grid.cells()[0].0;
            books.set_view(view, cx);
            assert!(shows(&books, first), "{view:?} shows item {first}");
            assert_eq!(books.navigation.page(), books.grid.page);
        }
        // Eight rows, as in the design, for folders too.
        assert_eq!(books.grid.cells().len(), 8);
        let row = books.grid.base_cell_size();
        books.navigate(None, cx);
        assert_eq!(books.grid.base_cell_size(), row);
    });
    drop(books);
    std::fs::remove_dir_all(root)?;

    // Folders with art and books with covers: List picks previews for its
    // small stacks, and decodes, prefetches and warms covers at a row's size.
    let (store, root) = preview_fixture("list-view")?;
    store.update_settings(|s| s.library_view = LibraryView::List)?;
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    let (mut canvas, mut text, mut icons) = renderers(1272, 1696);
    for folder in [None, Some("/books/F00")] {
        with_cx(&t, screen, |cx| books.navigate(folder.map(PathBuf::from), cx));
        books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        assert!(books.previews.get(std::path::Path::new("/books/F00")).is_some(), "{folder:?}");
        assert!(!books.thumbnails.images.is_empty() || !books.thumbnails.requests.is_empty(), "{folder:?}");
    }
    let book = books.shown_book(0).unwrap();
    let warm = WarmResult {
        seq: books.warm_seq,
        page: 0,
        total_items: 1,
        tiles: vec![WarmTile::Book { id: book.id.clone(), cover: book.cover.clone() }],
        states: None,
        states_complete: false,
        opened_ranks: None,
        reads: 0,
        listed: false,
        elapsed: std::time::Duration::ZERO,
    };
    let row = books.cover_rect(books.grid.cells()[0].1, &t);
    assert_eq!(books.warm_covers(&warm, &t), CoverSpec::of(&book.id, &book.cover, row, Fit::Cover).as_slice());
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn books_layout_fits_six_screens() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("layout-sweep")?;
    let index = store.library();
    for (i, b) in index.books.iter().take(5).enumerate() {
        store.save_book(
            &b.id,
            &BookState {
                position: if i == 0 { crate::document::Position("p1".into()) } else { Default::default() },
                progress: 4500,
                last_opened: 50 - i as u64,
                ..Default::default()
            },
        )?;
    }
    store.rebuild_home_summary(&index)?;
    // What was searched before: as many as are kept.
    ["one", "two", "three", "four", "five"]
        .iter()
        .for_each(|words| store.typed().add_search(SearchedIn::Library, words));
    let offer = Offer {
        version: "0.9.0".parse()?,
        released: "2026-12-01".into(),
        notes: "Update notes.".into(),
        components: vec!["app".into()],
        download: 1_000_000,
        unpacked: 1_500_000,
    };
    let long_version = Offer { version: "0.10.12".parse()?, ..offer.clone() };
    let (_, mut text, mut icons) = renderers(1, 1);
    for (w, h, dpi) in
        [(1272, 1696, 300), (1696, 1272, 300), (1072, 1448, 300), (1448, 1072, 300), (600, 800, 167), (800, 600, 167)]
    {
        let t = Theme::for_dpi(dpi);
        let screen = Rect::new(0, 0, w, h);
        let landscape = w > h;
        let mut books =
            Books::with_library(&t, screen, Rc::new(Worker::stub()), store.clone(), Some(LibraryWorker::stub()));
        books.notice = Some((offer.clone(), None));

        // Home: the large book, its texts, the rows and the notice clear each
        // other and the bottom bar.
        books.refresh(&t);
        let mut canvas = crate::gfx::Canvas::new(w as u32, h as u32);
        let shelf = Summary::select(index.books.iter().map(|b| library::home::Entry::new(b, &BookState::default())));
        for home in [std::mem::take(&mut books.home), shelf] {
            books.home = home;
            books.refresh(&t);
            let view = &books.home_view;
            let (lead, cover, notice) = (view.lead, view.lead_cover, view.notice.unwrap());
            assert!(view.lead_id.is_some() && !books.books.is_empty(), "{w}x{h}");
            assert!(lead.y >= books.status.rect().bottom() && lead.contains_rect(&cover), "{w}x{h}");
            assert!(lead.bottom() <= books.nav.rect().y && notice.bottom() <= books.nav.rect().y, "{w}x{h}");
            let first = books.grid.cells()[0].1;
            if landscape {
                assert!(lead.right() < first.x, "{w}x{h}: rows beside the large book");
                assert!((home_row_cover(first, &t).y - cover.y).abs() <= t.sizes.divider, "{w}x{h}: covers level");
            } else {
                assert!(cover.bottom() < first.y, "{w}x{h}: rows under the large book");
            }
            assert_eq!(
                notice,
                first.moved(0, books.books.len() as i32 * first.h),
                "{w}x{h}: the notice is the next row"
            );
            // A one-line title leaves room for a synopsis everywhere; three
            // lines and the author still clear the chapter.
            let area = Rect { x: cover.right() + t.sizes.margin_page, w: lead.right() - cover.right(), ..lead };
            assert!(!LeadText::at(area, 1, true, true, &t).synopsis.is_empty(), "{w}x{h}");
            let at = LeadText::at(area, 3, true, true, &t);
            assert!(at.author.bottom() <= at.place.y, "{w}x{h}: {at:?}");
            // The update notice, from a file too, fits its row in every language.
            let room = first.right() - home_row_cover(first, &t).right() - t.sizes.gap_row;
            for &l10n in crate::i18n::locales() {
                for from_file in [false, true] {
                    let titles = notice_titles(&long_version, from_file, l10n);
                    let style = t.text.row_title.style;
                    let shown = first_fitting(&mut text, &titles, style, room);
                    assert!(text.width(shown, style) <= room as f32, "{w}x{h}: {shown}");
                }
            }
            books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        }

        // Search: the page, the field and the keys or the bar clear each other,
        // empty, and with books above the keyboard and without it.
        books.home_active = false;
        books.refresh(&t);
        with_cx(&t, screen, |cx| {
            books.navigate(Some("/books/Fiction".into()), cx);
            books.toggle_search(cx);
            let layout = |books: &mut Books, what: &str| {
                let search = books.search.as_ref().unwrap();
                let block = if search.typing() { search.keyboard.rect() } else { books.nav.rect() };
                let what = format!("{w}x{h} {what}");
                assert!(block.contains_rect(&search.field.rect()), "{what}");
                assert!(books.frame.head.rect().bottom() <= books.grid.rect().y, "{what}");
                let shown = if books.books.is_empty() { search.rows() } else { &books.grid };
                assert!(!shown.cells().is_empty() && shown.rect().bottom() <= block.y, "{what}");
                (shown.cells().len(), shown.count)
            };
            let (shown, all) = layout(&mut books, "searched before");
            assert!(shown == all || landscape && shown >= 2, "{w}x{h}: {shown} of {all}");
            books.edit_search(&TextInput::Insert("Title".into()), cx);
            books.apply_search(cx);
            layout(&mut books, "typing");
            // With too little room above the keyboard for a held book's
            // panel, the keyboard goes away.
            let held = books.grid.cells()[0].1.center();
            for g in [Gesture::Down(held), Gesture::LongPress(held), Gesture::End(held)] {
                books.on_gesture(g, cx);
            }
            let tiles = &books.menu().unwrap().tiles;
            let whole = tiles.iter().all(|tile| tile.rect().h == t.sizes.tile_h);
            assert!(if books.typing() { whole } else { landscape }, "{w}x{h}");
            books.overlay = None;
            books.show_keyboard(true, &t);
            books.edit_search(&TextInput::Submit, cx);
            layout(&mut books, "keyboard away");
            let titles: Vec<_> = books.shown_books().map(|b| sort::Natural::new(&b.metadata.title)).collect();
            assert!(titles.is_sorted(), "{w}x{h}: fixed Title order");
        });
        books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
        drop(books);

        // Library tiles: folder previews inside their tile, selection badges inside
        // their cover and clear of the count badge.
        let grid = library_grid(screen, library_area(screen, &t), Items::Count(12), LibraryView::Tiles, &t);
        let cell = grid.cells()[0].1;
        let r = grid_folder_rect(&grid, cell, false, &t);
        let count_w = text.width("999", t.caption.weight(Weight::SemiBold).gray(INK)).ceil() as i32;
        // Stack previews of 1, 2 and 3 books pin the front cover to the bottom-left:
        // one badge spot for all.
        let stack3 = folder_tile::layout(FolderPreview::Stack, 3, r, &t).unwrap();
        let b3 = selection::badge_rect(stack3.front, &t);
        for books in [1, 2] {
            let l = folder_tile::layout(FolderPreview::Stack, books, r, &t).unwrap();
            assert_eq!(selection::badge_rect(l.front, &t), b3, "{w}x{h} Stack({books})");
        }
        for mode in [FolderPreview::Stack, FolderPreview::Latest, FolderPreview::Covers] {
            let l = folder_tile::layout(mode, 4, r, &t).unwrap();
            assert!(r.contains_rect(&l.bounds), "{w}x{h} {mode:?}: {:?} inside {r:?}", l.bounds);
            assert!(l.covers.iter().all(|c| !c.1.is_empty() && l.bounds.contains_rect(&c.1)), "{w}x{h} {mode:?}");
            let sel = selection::badge_rect(l.front, &t);
            let count = folder_tile::count_badge_rect(l.front, count_w, &t);
            assert!(l.front.contains_rect(&sel), "{w}x{h} {mode:?}: badge {sel:?} inside {:?}", l.front);
            assert!(sel.intersect(&count).is_none(), "{w}x{h} {mode:?}: {sel:?} clear of the count {count:?}");
        }
        // Icon tiles put the badge in the top-left of the tile; book tiles on the cover.
        assert!(r.contains_rect(&selection::badge_rect(r, &t)), "{w}x{h} Icon");
        let cover = grid_cover_rect(&grid, cell, &t);
        assert!(cover.contains_rect(&selection::badge_rect(cover, &t)), "{w}x{h} Book");

        // The selection controls' buttons fit their full labels in the strip's place.
        let strip = screen.inset_xy(t.sizes.pad_panel, 0).split_top(t.sizes.strip_h).0;
        for &l10n in crate::i18n::locales() {
            for carrying in [false, true] {
                let area = strip.inset_xy(t.mm(1.2), 0);
                let mut sel = Selection::new_for_test(&t, area, l10n);
                sel.carrying = carrying;
                sel.place(area, &t);
                let picking = [&sel.all, &sel.move_items, &sel.delete, &sel.cancel];
                for btn in if carrying { vec![&sel.paste, &sel.cancel] } else { picking.into() } {
                    let label_w = text.width(&btn.label, t.button).ceil() as i32;
                    assert!(
                        label_w <= btn.rect().w - 2 * t.mm(2.0),
                        "{w}x{h} ({}): {:?} ({label_w} px) clips (avail {} px)",
                        l10n.code(),
                        btn.label,
                        btn.rect().w - 2 * t.mm(2.0)
                    );
                }
            }
        }
    }
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// The bar's upper row holds the current book's strip, Back at its right end
/// inside a folder, or Back alone; the grid never moves for it.
#[test]
fn back_and_the_strip_share_the_bars_upper_row() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("library-frame")?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1236, 1648);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    let nested = || Some(PathBuf::from("/books/Fiction/Nested"));
    let grid = with_cx_ret(&t, screen, |cx| {
        assert!(books.frame.back.is_none() && books.frame.book.is_none(), "nothing read, at the top");
        assert_eq!(books.nav.rect().h, t.sizes.nav_bar_h);
        books.navigate(nested(), cx);
        let back = books.frame.back.as_ref().unwrap().rect();
        assert_eq!((back.x, back.w, back.h), (26, 1236 - 2 * 26, 112), "alone it is as wide as the strip");
        assert_eq!(books.library_heading(cx.l10n), "Nested");
        assert_eq!((books.frame.head.page, books.frame.head.pages), (0, 2));
        books.grid.rect()
    });
    drop(books);
    let state = BookState { position: crate::document::Position("p".into()), last_opened: 5, ..Default::default() };
    store.save_book("3", &state)?;
    store.rebuild_home_summary(&store.library())?;
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store);
    with_cx(&t, screen, |cx| {
        assert_eq!(books.frame.strip, Rect::new(26, 1386, 1184, 112), "the design's strip");
        books.navigate(nested(), cx);
        let (strip, back) = (books.frame.strip, books.frame.back.as_ref().unwrap().rect());
        assert_eq!((strip.right() + t.sizes.gap, back.right(), back.h), (back.x, 1210, strip.h));
        assert_eq!(books.grid.rect(), grid);
        // A slow press opens it too, as it does Back.
        let at = strip.center();
        for g in [Gesture::Down(at), Gesture::LongPress(at), Gesture::End(at)] {
            books.on_gesture(g, cx);
        }
        assert!(books.reader.is_some(), "the strip opens the book");
    });
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn library_book_tiles_dimensions_outlines_and_progress_bars() -> anyhow::Result<()> {
    let (store, root) = collection_fixture("library-book-tiles")?;
    std::fs::create_dir_all(store.cover_path("x").parent().unwrap())?;
    let mut index = store.library();
    for b in index.books.iter_mut().filter(|b| b.path.starts_with("/books/Fiction/Nested")) {
        b.cover = Cover::Ready(b.id.clone());
        image::GrayImage::from_pixel(covers::WIDTH, covers::HEIGHT, image::Luma([0xcc]))
            .save(crate::library::covers::in_shard(store.cover_path(&b.id)))?;
    }
    store.save_library(&index)?;
    let resumable =
        BookState { position: crate::document::Position("exact".into()), last_opened: 5, ..Default::default() };
    store.save_book(&index.books[0].id, &resumable)?;
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let mut books = browsing_books(&t, screen, Rc::new(Worker::stub()), store.clone());
    books.scanning = false;
    books.navigation.folder = Some("/books/Fiction/Nested".into());
    books.refresh(&t);
    assert!(books.home_view.lead_id.is_none(), "the large book stays on Home only");
    // Set book 0 in progress (50%), book 1 finished, book 2 unread.
    let id0 = books.shown_book(0).unwrap().id.clone();
    let id1 = books.shown_book(1).unwrap().id.clone();
    let id2 = books.shown_book(2).unwrap().id.clone();
    books.set_book_state(
        id0,
        BookState { position: crate::document::Position("p".into()), progress: 5000, ..Default::default() },
    );
    books.set_book_state(
        id1,
        BookState { position: crate::document::Position("done".into()), finished: true, ..Default::default() },
    );
    books.remove_book_state(&id2);
    let id3 = books.shown_book(3).unwrap().id.clone();
    books.set_book_state(
        id3,
        BookState {
            position: crate::document::Position("again".into()),
            progress: 5000,
            finished: true,
            rereading: true,
            ..Default::default()
        },
    );
    let cells = books.grid.cells();
    assert_eq!(cells.len(), 12);
    for (_, cell) in &cells {
        let cover = books.cover_rect(*cell, &t);
        assert_eq!(cover.x, cell.x, "book covers are left-aligned in the cell");
        assert_eq!((cover.w, cover.h), (222, 333), "Paperwhite 4 × 3 book cover dimensions");
    }
    let (mut canvas, mut text, mut icons) = renderers(1272, 1696);
    canvas.fill(PAPER);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    let px = |x: i32, y: i32| canvas.gray_data()[y as usize * 1272 + x as usize];
    // Book 0 (in progress, 50%): the outline, then the bar 8 px under it.
    let c0 = books.cover_rect(cells[0].1, &t);
    assert_eq!(px(c0.x, c0.y), INK);
    assert_eq!(px(c0.x + 1, c0.y + 1), INK);
    assert_eq!(px(c0.x + 5, c0.y + 5), 0xcc);
    let bar = |c: Rect| cover_labels(c, &t).0;
    let track = crate::ui::theme::TRACK;
    assert_eq!((bar(c0).y - c0.bottom(), bar(c0).h), (8, 8));
    assert_eq!(px(c0.x + 10, c0.bottom() + 4), PAPER, "a gap above the bar");
    let halves = |c: Rect| (px(c.x + 10, bar(c).center().y), px(c.right() - 10, bar(c).center().y));
    assert_eq!(halves(c0), (INK, track));
    assert!(books.states.get(&books.shown_book(0).unwrap().id).is_some_and(|s| !s.finished));
    // Left of the badge's tick.
    let badge = |c: Rect| {
        let (size, inset) = (t.mm(4.4), t.mm(4.4) / 5);
        px(c.right() - inset - size + 6, c.bottom() - inset - size / 2)
    };
    assert_eq!(badge(c0), 0xcc, "an unfinished cover has no badge");
    // Book 1 (finished): a tick, no bar. Book 2 (unread): neither.
    let c1 = books.cover_rect(cells[1].1, &t);
    assert_eq!(halves(c1), (PAPER, PAPER));
    assert_eq!(badge(c1), PAPER, "a finished cover has a white badge");
    let c2 = books.cover_rect(cells[2].1, &t);
    assert_eq!((halves(c2), badge(c2)), ((PAPER, PAPER), 0xcc));
    // Book 3 (finished, re-reading at 50%): its real bar, and the badge stays.
    let c3 = books.cover_rect(cells[3].1, &t);
    assert_eq!((halves(c3), badge(c3)), ((INK, track), PAPER));
    // By length, the unread book (length unknown) shows its full-width track.
    books.progress = progress::Look { style: ProgressStyle::Dotted, by_length: true };
    canvas.fill(PAPER);
    books.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()));
    let px = |x: i32, y: i32| canvas.gray_data()[y as usize * 1272 + x as usize];
    assert_eq!(px(c0.x + 1, bar(c0).y - 1), PAPER);
    let marked = |c: Rect| (c.x..c.right()).any(|x| px(x, bar(c).center().y) != PAPER);
    assert!(marked(c0) && marked(c2));
    drop(books);
    std::fs::remove_dir_all(root)?;
    Ok(())
}
