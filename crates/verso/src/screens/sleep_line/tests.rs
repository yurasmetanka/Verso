//! What the line says for what is known of a book, how two texts share its
//! width, and where it is in the strip under a cover.
use super::*;
use crate::store::SleepText::*;

fn book() -> Book {
    let mut book = crate::library::selection_tests::book(1);
    book.metadata.title = "The Adventures".into();
    book
}

fn known() -> ReadingInfo {
    ReadingInfo {
        chapter_head: "A Case of Identity".into(),
        left: 12,
        chapter_page: "4 / 16".into(),
        main_page: 108,
        main_pages: 1566,
        chapter_minutes: Some(31),
        book_minutes: Some(450),
        marks: vec![(0, 1), (900, 1), (1700, 1)],
        ..Default::default()
    }
}

fn at(info: ReadingInfo) -> Status {
    Status { reading_info: Some(Box::new(info)), has_position: true, progress: 1853, ..Default::default() }
}

fn settings(texts: &[SleepText], progress: SleepProgress) -> Settings {
    Settings { sleep_line_texts: texts.to_vec(), sleep_line_progress: progress, ..Settings::default() }
}

/// The whole texts for `texts`, or None without a line.
fn says(texts: &[SleepText], book: &Book, status: &Status) -> Option<Vec<String>> {
    let line = SleepLine::of(&settings(texts, SleepProgress::None), book, status, L10n::default())?;
    Some(line.texts.iter().map(Text::full).collect())
}

#[test]
fn each_choice_says_what_is_known_or_the_next_best() {
    let (epub, mut comic) = (book(), book());
    comic.path = "/books/holmes.cbz".into();
    let no_time = ReadingInfo { chapter_minutes: None, book_minutes: None, ..known() };
    // Without Contents the name is the book's, as a text file's first line has it.
    let no_chapters = ReadingInfo { chapter_head: "Chapter 1. A Case".into(), marks: Vec::new(), ..known() };
    let nothing = Status { has_position: true, progress: 1853, ..Default::default() };
    for (book, status, choice, said) in [
        (&epub, at(known()), ChapterTime, "31 min left in this chapter"),
        (&epub, at(known()), ChapterPages, "12 pages left in this chapter"),
        (&epub, at(known()), ChapterTitle, "A Case of Identity"),
        (&epub, at(known()), BookPercent, "18%"),
        (&epub, at(known()), BookTime, "7 h 30 min left in the book"),
        (&epub, at(known()), BookPages, "1,458 pages left in the book"),
        (&epub, at(ReadingInfo { estimated: true, ..known() }), ChapterTime, "~31 min left in this chapter"),
        (&epub, at(ReadingInfo { left: 1, ..known() }), ChapterPages, "1 page left in this chapter"),
        (&epub, at(ReadingInfo { left: 0, ..known() }), ChapterPages, "Last page of this chapter"),
        (&epub, at(no_time.clone()), ChapterTime, "12 pages left in this chapter"),
        (&epub, at(no_time), BookTime, "1,458 pages left in the book"),
        (&epub, at(no_chapters.clone()), ChapterTime, "7 h 30 min left in the book"),
        (&epub, at(no_chapters.clone()), ChapterPages, "1,458 pages left in the book"),
        (&epub, at(no_chapters.clone()), ChapterTitle, "The Adventures"),
        (&comic, at(no_chapters), ChapterTime, "1,458 pages left in the book"),
        (&epub, nothing.clone(), BookTime, "18%"),
        (&epub, nothing, ChapterTitle, "The Adventures"),
    ] {
        assert_eq!(says(&[choice], book, &status), Some(vec![said.to_owned()]), "{choice:?} of {status:?}");
    }
    // The same twice is said once.
    let status = at(ReadingInfo { chapter_minutes: None, ..known() });
    assert_eq!(says(&[ChapterTime, ChapterPages], &epub, &status).unwrap().len(), 1);
    assert_eq!(says(&[BookPercent, ChapterTime], &epub, &at(known())).unwrap()[0], "18%", "the first chosen is first");
}

#[test]
fn a_finished_book_says_so_and_a_new_one_has_no_line() {
    let en = L10n::default();
    let line = |settings: &Settings, status: &Status| SleepLine::of(settings, &book(), status, en);
    let both = settings(&[ChapterTime, BookPercent], SleepProgress::Book);
    let done = Status { finished: true, ..at(known()) };
    let finished = line(&both, &done).unwrap();
    assert_eq!((finished.texts, finished.bar.unwrap().at), (vec![Text::plain("Finished".into())], 1.0));
    let again = Status { rereading: true, ..done };
    assert_eq!(line(&both, &again).unwrap().texts.len(), 2, "a book read again is at a page");
    assert_eq!(line(&both, &Status { last_opened: 5, ..Default::default() }), None);
    assert_eq!(line(&settings(&[], SleepProgress::None), &at(known())), None);
    assert_eq!(line(&Settings { sleep_line: false, ..both }, &at(known())), None);
}

#[test]
fn the_progress_line_is_the_books_or_the_chapters() {
    let bar =
        |progress, info| SleepLine::of(&settings(&[], progress), &book(), &at(info), L10n::default()).unwrap().bar;
    let whole = bar(SleepProgress::Book, known()).unwrap();
    assert_eq!((whole.marks.len(), whole.at), (3, 0.1853));
    let chapter = bar(SleepProgress::Chapter, known()).unwrap();
    assert_eq!((chapter.marks.len(), chapter.at), (0, 0.25));
    let hidden = bar(SleepProgress::Chapter, ReadingInfo { chapter_page: "[1 / 2]".into(), ..known() });
    assert_eq!(hidden.unwrap().at, 0.5);
    let plain = ReadingInfo { chapter_head: String::new(), marks: Vec::new(), ..known() };
    let plain = bar(SleepProgress::Chapter, plain).unwrap();
    assert_eq!((plain.marks.len(), plain.at), (0, 0.1853), "no chapters: the book");
}

/// Two texts give way in turn: a number's words, then a title, which is cut,
/// its part first, then the second number. A number is always whole.
#[test]
fn texts_give_way_in_turn() {
    let (mut text, t) = (TextRenderer::new(), Theme::for_dpi(300));
    let style = t.text.row_title.style;
    let number = |full: &str, short: &str| Text::Number { full: full.into(), short: short.into() };
    let time = || number("31 min left in this chapter", "31 min left");
    let pages = || number("1,458 pages left in the book", "1,458 pages left");
    let title = |head: &str, tail: &str| Text::Title { head: head.into(), tail: tail.into() };
    let mut said = |texts: &[Text], w| {
        let fitted = fit(texts, w, 35, style, &mut text);
        let taken: i32 = fitted.iter().map(|(_, w)| w + 35).sum::<i32>() - 35;
        assert!(taken <= w, "{fitted:?} in {w}");
        fitted.into_iter().map(|(text, _)| text).collect::<Vec<_>>()
    };
    assert_eq!(said(&[time(), pages()], 1024), ["31 min left in this chapter", "1,458 pages left in the book"]);
    assert_eq!(said(&[time(), pages()], 742), ["31 min left", "1,458 pages left"]);
    assert_eq!(said(&[time(), pages()], 300), ["31 min left"]);
    let long = "The Strange Adventure of the Gentleman Who Was Never at Home on a Wednesday";
    let cut = said(&[title(long, ""), time()], 742);
    assert!(cut[0].starts_with("The Strange") && cut[0].ends_with('…') && cut[1] == "31 min left", "{cut:?}");
    let cut = said(&[time(), title(long, " · VIII")], 742);
    assert!(cut[1].ends_with("… · VIII"), "the chapter's own number stays: {cut:?}");
    assert!(said(&[title(long, "")], 742)[0].ends_with('…'));
}

/// The line is as wide as the cover, but never too narrow or at the edges; it
/// is white on black and black on white, and only in the strip.
#[test]
fn the_line_keeps_to_the_strip_and_the_cover() {
    let t = Theme::for_dpi(300);
    assert_eq!(span(1236, 1024, 1.0, &t), (106, 1024));
    assert_eq!(span(1236, 1236, 1.0, &t), (48, 1140), "a cover that fills the screen");
    assert_eq!(span(1236, 300, 1.0, &t), (247, 741), "a very narrow one");
    let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
    let line = SleepLine::of(&Settings::default(), &book(), &at(known()), L10n::default()).unwrap();
    for (white, rgb) in [(false, false), (true, false), (false, true)] {
        let mut cover = if rgb {
            CoverImage::Rgb(image::RgbImage::from_pixel(1236, 1648, image::Rgb([90, 60, 30])))
        } else {
            CoverImage::Gray(image::GrayImage::from_pixel(1236, 1648, image::Luma([90])))
        };
        let above = cover.clone();
        let mut pens = Pens { text: &mut text, icons: &mut icons, theme: &t, l10n: L10n::default() };
        line.put_under(&mut cover, Under { strip: 112, cover_width: 1024, white }, 1.0, &mut pens);
        let pixel = |cover: &CoverImage, x: u32, y: u32| match cover {
            CoverImage::Gray(i) => i.get_pixel(x, y)[0],
            CoverImage::Rgb(i) => i.get_pixel(x, y)[0],
        };
        for (x, y) in [(0, 0), (600, 1535), (1235, 1535)] {
            assert_eq!(pixel(&cover, x, y), pixel(&above, x, y), "the cover stays");
        }
        let (ground, read, rest) = if white { (255, 0, TRACK) } else { (0, 255, TRACK_ON_BLACK) };
        // Right under the cover, in the bar's first and last pieces, and beside it.
        for (x, y, gray) in [(110, 1536, ground), (106, 1560, read), (1129, 1560, rest), (1131, 1560, ground)] {
            assert_eq!(pixel(&cover, x, y), gray, "{x}, {y} on white {white}");
        }
        let row = |y| (0..1236).filter(|&x| pixel(&cover, x, y) != ground).collect::<Vec<_>>();
        let words: Vec<u32> = (1574..1626).flat_map(row).collect();
        assert!(words.iter().all(|&x| (106..620).contains(&x)) && words.len() > 1000, "one text, on the left");
    }
}
