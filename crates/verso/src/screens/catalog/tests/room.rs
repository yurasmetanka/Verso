//! The room between buttons on every page, for both hands, and their labels
//! in every language.

use super::*;

/// Every page there is, with its name, on a catalog that has all of them.
fn pages(screen: Rect, hand: Hand, mut look: impl FnMut(&str, &mut Test)) {
    let words = "She was happily disposed to think well of everyone. ".repeat(120);
    let files = file("application/pdf", "/a.pdf") + &file("application/epub+zip", "/a.epub");
    let long = "A title that is far too long for the room it has on any page. ".repeat(4);
    let full = entry("a", &long, &(files + &format!("<summary>{words}</summary>")));
    let search = link("search", XML, "/search/{searchTerms}");
    let root = feed("Root", &(search + &full + &folder("Gone", "/gone") + &books(0..20)));
    let server = Server::answering(move |req| match req.path.as_str() {
        "/feed" => Http::Ok(root.clone()),
        "/b0.epub" => Http::Ok(EPUB.to_vec()),
        _ => Http::Status(500),
    });
    let mut test = Test::with(&server, Setup { screen, hand, ..Setup::default() });
    look("a list", &mut test);
    test.row(1);
    look("a page that didn't answer", &mut test);
    test.back();
    test.row(0);
    look("a book", &mut test);
    test.tap(test.page.book.as_ref().unwrap().others_rect().unwrap());
    look("the files of a book", &mut test);
    test.back();
    test.act(Act::Download(1));
    test.until(|test| matches!(test.state(), BookState::Failed(_)));
    look("a book that failed", &mut test);
    test.back();
    test.row(2);
    test.act(Act::Download(0));
    test.until(|test| *test.state() == BookState::InLibrary);
    look("a book that is there", &mut test);
}

/// All fills on the page that take a tap.
fn buttons(test: &Test) -> Vec<Rect> {
    let page = &test.page;
    let mut all = page.frame.buttons();
    match &page.book {
        Some(book) => {
            all.extend(book.tiles().iter().map(|tile| tile.rect()));
            match book.panel() {
                Some(panel) => all.extend(panel.buttons()),
                None => all.extend(book.turn_rects(&test.t)),
            }
        }
        None => {
            all.push(page.search.rect());
            all.extend(page.frame.head.arrow_rects(&test.t));
            all.extend(page.failed.as_ref().map(|_| page.retry.rect()));
        }
    }
    all
}

#[test]
fn buttons_never_touch() {
    let wide = Rect::new(0, 0, SCREEN.h, SCREEN.w);
    for (screen, hand) in [SCREEN, wide].into_iter().flat_map(|s| [(s, Hand::Right), (s, Hand::Left)]) {
        pages(screen, hand, |name, test| {
            let (all, gap) = (buttons(test), test.t.sizes.gap);
            assert!(gap >= test.t.mm(1.0));
            for (i, a) in all.iter().enumerate() {
                assert!(!a.is_empty() && screen.contains_rect(a), "{name}, {hand:?}: {a:?}");
                for b in &all[i + 1..] {
                    // Clear of it on one of the four sides.
                    let clear = (b.x - a.right()).max(a.x - b.right()).max(b.y - a.bottom()).max(a.y - b.bottom());
                    // Library's own places lie in one bar.
                    let bar = |r: &Rect| page_bar(test).contains(r);
                    assert!(clear >= gap || (bar(a) && bar(b)), "{name}, {hand:?}: {a:?} and {b:?} are {clear} apart");
                }
            }
            // Back is at the hand's edge, where Library has it.
            let (back, middle) = (test.page.frame.back_rect(), screen.w / 2);
            assert_eq!(back.center().x > middle, hand == Hand::Right, "{name}, {hand:?}: {back:?}");
        });
    }
}

/// A long text about a book gets a page worth reading on every screen, also
/// under a long title or beside it.
#[test]
fn a_long_text_has_room_on_every_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let long = "A title that is far too long for the room it has. ".repeat(4);
    let summary = "She was happily disposed to think well of everyone. ".repeat(120);
    let inside = file("application/epub+zip", "/a.epub") + &format!("<summary>{summary}</summary>");
    let xml = feed("Root", &entry("a", &long, &inside));
    let parsed = crate::opds::json::parse_any(&xml, "http://nas/feed", XML).unwrap();
    for (w, h, dpi) in crate::ui::fit::SCREENS {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let mut frame = Frame::new(&store, String::new());
        let failed = BookState::Failed(crate::opds::downloads::DownloadError::Login);
        let mut page = BookPage::new(&parsed.entries[0], failed, None, &t, L10n::english());
        page.place(&mut frame, screen, &t, L10n::english());
        let mut canvas = Canvas::new(w as u32, h as u32);
        let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
        page.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints), &mut frame);
        let body = page.text_rect();
        assert!(body.h >= 5 * t.mm(4.91), "{w}x{h}: {body:?}");
        assert!(body.bottom() <= frame.area(screen, &t).bottom(), "{w}x{h}: {body:?}");
    }
}

/// The labels of the buttons in every language, on the narrowest screens.
#[test]
fn labels_fit_their_buttons() {
    use crate::ui::fit::SCREENS;
    let entry = |sample: bool| {
        let file = |href: &str, access| crate::opds::feed::Acquisition {
            href: href.into(),
            format: Some(crate::library::format::BookFormat::Epub),
            length: Some(1_600_000),
            access,
            title: None,
        };
        let mut files = vec![file("/a.epub", crate::opds::feed::Access::Sample)];
        if !sample {
            files.push(file("/a.epub", crate::opds::feed::Access::Free));
            files.push(Acquisition {
                format: Some(crate::library::format::BookFormat::Mobi),
                ..file("/a.azw3", crate::opds::feed::Access::Free)
            });
        }
        Entry {
            id: "a".into(),
            title: "A".into(),
            authors: Vec::new(),
            summary: None,
            series: None,
            language: None,
            subjects: Vec::new(),
            cover: None,
            thumbnail: None,
            kind: EntryKind::Publication { acquisitions: files },
        }
    };
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (mut text, mut wrong) = (TextRenderer::new(), Vec::new());
    for &l10n in crate::i18n::locales() {
        for (w, h, dpi) in SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let failed = BookState::Failed(crate::opds::downloads::DownloadError::Login);
            for state in [BookState::Available, BookState::Waiting, BookState::InLibrary, failed] {
                for sample in [false, true] {
                    let mut frame = Frame::new(&store, String::new());
                    let mut page = BookPage::new(&entry(sample), state.clone(), None, &t, l10n);
                    page.place(&mut frame, screen, &t, l10n);
                    for (need, room) in page.tiles().iter().map(|tile| tile.label_fit(&t, &mut text)) {
                        if need > room {
                            wrong.push(format!("{} {w}x{h} {state:?}: {need} of {room}", l10n.code()));
                        }
                    }
                }
            }
            let mut panel =
                files::FilesPanel::new(files::files(&entry(false), l10n), crate::ui::widgets::side_panel::Side::Right);
            panel.place(screen, &t);
            for file in files::files(&entry(false), l10n) {
                let need = text.width(&file.line, t.text.detail.style).ceil() as i32;
                if need > panel.text_room(&t) {
                    wrong.push(format!("{} {w}x{h} {}: {need} of {}", l10n.code(), file.line, panel.text_room(&t)));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn page_bar(test: &Test) -> Vec<Rect> {
    let mut bar = test.page.frame.buttons();
    bar.pop();
    bar
}
