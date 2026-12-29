//! A book's page: what is on it, its files and its cover.

use super::files::files;
use super::worker::COVER_LIMIT;
use super::*;
use crate::library::format::BookFormat;
use crate::opds::feed::Access;

/// A book with all a catalog can say.
fn full(summary: &str) -> String {
    let inside = [
        "<language>en</language>",
        r#"<category term="PR" scheme="http://purl.org/dc/terms/LCC"/><category term="Love stories"/><category term="x" label="England"/>"#,
        &format!("<summary>{summary}</summary>"),
        &file("application/pdf", "/emma.pdf"),
        &file("application/epub+zip", "/emma.epub"),
        &link("http://opds-spec.org/acquisition/sample", "application/epub+zip", "/part.epub"),
        &link("http://opds-spec.org/image", "image/png", "/cover.png"),
    ];
    entry("emma", "Emma", &inside.concat())
}

fn serve(book: String, cover: Vec<u8>) -> Server {
    Server::answering(move |req| match req.path.as_str() {
        "/cover.png" => Http::Ok(cover.clone()),
        path if path.ends_with(".epub") || path.ends_with(".pdf") => Http::Status(404),
        _ => Http::Ok(feed("Root", &book)),
    })
}

fn png() -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::GrayImage::from_pixel(60, 90, image::Luma([90])).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn the_cover_comes_later_into_its_frame() {
    // A picture, one that is too big, and none.
    let big = vec![7; COVER_LIMIT as usize + 1024];
    for (cover, comes) in [(png(), true), (big, false)] {
        let server = serve(full("Short."), cover);
        let mut test = Test::open(&server);
        test.tap(test.page.grid.cell_rect(0).unwrap());
        assert!(test.book().cover.is_none() && test.page.busy(), "the page is there first");
        test.settle();
        assert_eq!(test.book().cover.is_some(), comes);
    }
    let server = serve(book("emma"), Vec::new());
    let mut test = Test::open(&server);
    let asked = server.paths().len();
    test.row(0);
    assert_eq!(server.paths().len(), asked, "a book without a cover asks for none");
}

#[test]
fn only_a_long_text_has_page_buttons() {
    let words = "She was happily disposed to think well of everyone. ";
    for (summary, long) in [(String::new(), false), (words.into(), false), (words.repeat(120), true)] {
        let server = serve(full(&summary), png());
        let mut test = Test::open(&server);
        test.row(0);
        assert_eq!(test.book().text().is_empty(), summary.is_empty());
        let turns = test.book().turn_rects(&test.t);
        assert_eq!(!turns.is_empty(), long, "{} bytes", summary.len());
        let Some(&later) = turns.last() else { continue };
        // The button, a swipe and a key each turn a page.
        test.tap(later);
        assert_eq!(test.book().text().pager.page, 1);
        test.swipe(Direction::Right);
        assert_eq!(test.book().text().pager.page, 0);
        test.event(|page, cx| page.on_key(KeyAction::PageNext, cx));
        assert_eq!(test.book().text().pager.page, 1);
    }
}

#[test]
fn other_files_opens_a_panel_where_a_tap_downloads() {
    let server = serve(full("Short."), png());
    let mut test = Test::open(&server);
    test.row(0);
    let others = test.book().others_rect().expect("three files");
    test.tap(others);
    let panel = test.book().panel().expect("the panel");
    assert_eq!(panel.row_rects().len(), 3);
    // Quick settings take its place.
    assert!(test.page.allows_top_drawer());
    test.event(|page, cx| page.top_drawer_opened(cx));
    test.draw();
    assert!(test.page.book.is_some() && test.book().panel().is_none());
    test.tap(others);
    // Back, the button and a tap beside it, on the battery too, close only
    // the panel.
    let beside = Rect::new(SCREEN.w / 4, SCREEN.h / 3, 2, 2);
    let battery = test.page.frame.battery_rect();
    for close in [test.page.frame.back_rect(), others, beside, battery] {
        assert!(matches!(test.tap(close), Action::None), "{close:?}");
        assert!(test.page.book.is_some() && test.book().panel().is_none(), "{close:?}");
        test.tap(others);
    }
    let pdf = test.book().panel().unwrap().row_rects()[1];
    test.tap(pdf);
    assert!(test.book().panel().is_none());
    test.until(|test| matches!(test.state(), BookState::Failed(_)));
    assert_eq!(server.paths().last().map(String::as_str), Some("/emma.pdf"));
    // Try again gets the same file again, after another look at the list too.
    test.back();
    test.row(0);
    assert_eq!(test.book().act().map(|(act, _)| act), Some(Act::Download(0)));
}

#[test]
fn paragraphs_have_room_between_them_and_broken_lines_none() {
    let mut entry = with_files(Vec::new());
    entry.summary = Some("<p>One<br>two</p><p>Three</p>\n<P>Four</P>".into());
    let page = BookPage::new(&entry, BookState::Available, None, &Theme::for_dpi(300), L10n::english());
    let shape: Vec<&str> = page
        .text()
        .blocks()
        .iter()
        .map(|block| match block {
            crate::gfx::StyledBlock::Paragraph(paragraph) => paragraph.text.as_str(),
            _ => "",
        })
        .collect();
    assert_eq!(shape, ["One", "two", "", "Three", "", "Four"]);
}

fn acquisition(href: &str, format: Option<BookFormat>, access: Access, length: Option<u64>) -> Acquisition {
    Acquisition { href: format!("http://x/{href}"), format, length, access, title: None }
}

fn with_files(acquisitions: Vec<Acquisition>) -> Entry {
    Entry {
        id: "b".into(),
        title: "The Book".into(),
        authors: vec!["An Author".into()],
        summary: None,
        series: None,
        language: None,
        subjects: Vec::new(),
        cover: None,
        thumbnail: None,
        kind: EntryKind::Publication { acquisitions },
    }
}

#[test]
fn the_best_file_comes_first_and_no_kind_twice() {
    use Access::{Free, Other, Sample};
    use BookFormat::{Epub, Mobi, Pdf};
    let entry = with_files(vec![
        acquisition("a.pdf", Some(Pdf), Free, Some(2_000_000)),
        acquisition("b.azw3?key=1", Some(Mobi), Free, None),
        acquisition("c.epub", Some(Epub), Free, Some(420_000)),
        acquisition("d.epub", Some(Epub), Sample, None),
        acquisition("e.epub", Some(Epub), Sample, None),
        acquisition("f.epub", Some(Epub), Other, None),
        acquisition("g.lit", None, Free, None),
    ]);
    let found = files(&entry, L10n::english());
    let shown: Vec<_> = found.iter().map(|file| (file.acquisition, file.name.as_str(), file.sample)).collect();
    assert_eq!(
        shown,
        [(2, "EPUB", false), (0, "PDF", false), (1, "Kindle, AZW3", false), (3, "The first chapters", true)]
    );
    // Nothing to download: no button, and Back has the row.
    let l10n = L10n::english();
    let t = Theme::for_dpi(300);
    let store = Store::at(tempfile::tempdir().unwrap().path().join("data"));
    let mut frame = Frame::new(&store, String::new());
    let mut page = BookPage::new(&with_files(Vec::new()), BookState::Available, None, &t, l10n);
    page.place(&mut frame, SCREEN, &t, l10n);
    assert!(page.act().is_none() && page.others_rect().is_none());
}

#[test]
fn many_files_page_in_their_panel_on_a_small_screen() {
    use BookFormat::*;
    let kinds = [Epub, Pdf, Comic, Fb2, Mobi, Kfx, Text, Markdown];
    let mut all: Vec<_> = kinds.map(|kind| acquisition("x", Some(kind), Access::Free, None)).to_vec();
    all.extend(kinds.map(|kind| acquisition("x", Some(kind), Access::Sample, None)));
    let count = all.len();
    let found = files(&with_files(all), L10n::english());
    let t = Theme::for_dpi(167);
    let page = Rect::new(0, 40, 800, 460);
    let mut panel = files::FilesPanel::new(found, crate::ui::widgets::side_panel::Side::Right);
    panel.place(page, &t);
    let mut reached = 0;
    loop {
        assert!(page.contains_rect(&panel.rect()));
        reached += panel.row_rects().len();
        if reached >= count {
            break;
        }
        let later = *panel.buttons().last().unwrap();
        let before = panel.pressed().0;
        for g in [Gesture::Down(later.center()), Gesture::Tap(later.center())] {
            assert_eq!(panel.on_gesture(&g, page, &t), None);
        }
        assert_eq!(panel.pressed().0, before + 1);
    }
    assert_eq!(reached, count);

    // A swipe on the panel does what the arrows do, and stops where they do.
    let (last, inside) = (panel.pressed().0, panel.rect().center());
    let mut swipe = |from: Point, dir| {
        panel.on_gesture(&Gesture::Down(from), page, &t);
        assert_eq!(panel.on_gesture(&Gesture::Swipe { dir, from, to: from }, page, &t), None);
        panel.pressed().0
    };
    assert_eq!(swipe(inside, Direction::Left), last, "nothing after the last page");
    assert_eq!(swipe(Point::new(5, 300), Direction::Right), last, "beside the panel");
    let back: Vec<_> = (0..=last).map(|_| swipe(inside, Direction::Right)).collect();
    assert_eq!(back, (0..last).rev().chain([0]).collect::<Vec<_>>());
    assert_eq!(swipe(inside, Direction::Left), 1);
}
