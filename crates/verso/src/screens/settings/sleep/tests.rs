//! What a sleeping device shows: the rows on the Screen tab, their panels and
//! the grid of pictures. An old setting keeps its meaning in the new rows; a
//! cover's change prepares the cover and a picture's the pictures; and the grid
//! follows what the worker published.
use super::grid::tests::{cell, ready};
use super::*;
use crate::library::worker::Worker;
use crate::screens::Screen;
use crate::screens::settings::tests::Bench;

/// Each row's value, and whether it is gray.
fn rows(b: &Bench) -> Vec<(String, bool)> {
    let ids = ["sleep_show", "sleep_cover", "sleep_pictures"];
    let row = |id| b.frame.list().rows().find(|row| row.id == Some(id)).expect(id);
    ids.map(|id| (row(id).value.clone().unwrap_or_default(), row(id).gray)).into()
}

fn gray(value: &str) -> (String, bool) {
    (value.into(), true)
}

fn black(value: &str) -> (String, bool) {
    (value.into(), false)
}

/// Every old setting reads as it did, and a row is gray while nothing it sets
/// can show: a cover stands in for pictures there are none of.
#[test]
fn old_sleep_settings_keep_their_meaning_in_the_rows() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let worker = Worker::stub();
    store.install_library_worker(&worker);
    let shown = |change: &dyn Fn(&mut Settings)| {
        store.update_settings(|s| change(s)).unwrap();
        rows(&Bench::new(&store, PageId::Screen))
    };
    assert_eq!(shown(&|_| {}), [black("Book cover"), black("Whole, black sides"), gray("Shuffled")]);
    assert_eq!(
        shown(&|s| (s.sleep_show, s.sleep_cover_background) = (SleepShow::Pictures, SleepBackground::White)),
        [black("Pictures"), black("Whole, white sides"), black("Shuffled")],
        "no pictures: the cover shows",
    );
    worker.set_sleep_pictures((*ready(&["cat.png"])).clone());
    assert_eq!(
        shown(&|s| (s.sleep_order, s.sleep_cover_fit) = (SleepOrder::InOrder, SleepFit::Fill)),
        [black("Pictures"), gray("Fill"), black("In order")]
    );
    let one = |s: &mut Settings| (s.sleep_order, s.sleep_picture) = (SleepOrder::Selected, Some("gone.png".into()));
    assert_eq!(
        shown(&|s| {
            s.sleep_show = SleepShow::CoverWhileReading;
            one(s);
        }),
        [black("Cover in a book, else pictures"), black("Fill"), black("gone.png")],
        "a name no picture has now is a hint of what to fix",
    );
    assert_eq!(shown(&|s| s.sleep_picture = None)[2], black("Always the same one"));
    assert_eq!(shown(&|s| s.sleep_show = SleepShow::Pictures)[1], black("Fill"), "the cover shows for none chosen");
    assert_eq!(shown(&|s| s.sleep_picture = Some("cat.png".into()))[1], gray("Fill"));
}

/// Each choice saves and has the worker prepare what it changed. A tap on a
/// gray one does nothing.
#[test]
fn the_panels_save_and_prepare_what_shows() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let worker = Worker::stub();
    store.install_library_worker(&worker);
    let mut b = Bench::new(&store, PageId::SleepPictures);
    b.choose("order", 1);
    b.press("picture");
    assert_eq!((store.settings().sleep_order, b.frame.name()), (SleepOrder::Shuffle, "Sleep pictures"));

    let mut b = Bench::new(&store, PageId::SleepCover);
    b.choose("cover_sides", 1);
    b.choose("cover_fit", 1);
    let s = store.settings();
    assert_eq!((s.sleep_cover_background, s.sleep_cover_fit), (SleepBackground::White, SleepFit::Fill));
    assert!(worker.sleep_cover_pending() && !worker.sleep_pictures_pending(), "the cover alone");

    let mut b = Bench::new(&store, PageId::SleepShow);
    for (i, show) in [(2, SleepShow::CoverWhileReading), (0, SleepShow::BookCover), (1, SleepShow::Pictures)] {
        b.choose("show", i);
        assert_eq!((store.settings().sleep_show, b.chosen("show")), (show, Some(i)));
    }
    assert!(worker.sleep_pictures_pending());

    let mut b = Bench::new(&store, PageId::SleepPictures);
    b.choose("order", 1);
    b.choose("fit", 1);
    for (i, background) in [(1, SleepBackground::Black), (2, SleepBackground::Transparent), (0, SleepBackground::White)]
    {
        b.choose("background", i);
        assert_eq!(store.settings().sleep_background, background);
    }
    let s = store.settings();
    assert_eq!((s.sleep_order, s.sleep_fit), (SleepOrder::InOrder, SleepFit::Fit));
}

/// The note says how many there are, how many aren't used, and where they go.
#[test]
fn the_note_counts_the_pictures() {
    let en = L10n::default();
    let note = |ready_: usize, skipped, subfolders| {
        let mut pictures = (*ready(&vec!["a.png"; ready_])).clone();
        (pictures.skipped, pictures.subfolders) = (skipped, subfolders);
        pictures_note(&pictures, true, en)
    };
    assert_eq!(note(24, 0, 0), "24 pictures. Put more in verso/sleep by USB or Wi-Fi transfer.");
    assert_eq!(note(1, 2, 0), "1 picture. Skipped: 2. Put more in verso/sleep by USB or Wi-Fi transfer.");
    assert!(note(0, 0, 0).starts_with("No pictures yet, so the book cover shows. Put"));
    let unknown = pictures_note(&ready(&[]), false, en);
    assert_eq!(unknown, "Put pictures in verso/sleep by USB or Wi-Fi transfer.", "nobody looked in the folder");
    assert!(note(3, 0, 1).ends_with(" Pictures in subfolders of verso/sleep aren’t used."));
}

/// "Always the same one" opens the pictures. The one chosen shows from then on,
/// and Back, or the choice, returns to the Screen tab.
#[test]
fn one_picture_is_chosen_from_the_grid() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let worker = Worker::stub();
    store.install_library_worker(&worker);
    worker.set_sleep_pictures((*ready(&["cat.png", "dog.png"])).clone());
    store.update_settings(|s| s.sleep_show = SleepShow::Pictures).unwrap();
    let mut b = Bench::new(&store, PageId::SleepPictures);
    b.press("picture");
    assert_eq!((b.frame.name(), b.frame.tab()), ("Sleep picture", PageId::Screen));
    let back = b.frame.back_button();
    b.tap(back);
    assert_eq!(b.frame.name(), "Screen settings");
    assert_eq!(store.settings().sleep_order, SleepOrder::Shuffle, "nothing chosen, nothing changed");

    let mut b = Bench::new(&store, PageId::SleepPictures);
    b.press("picture");
    b.tap(cell(&b, &store, 1));
    assert_eq!(b.frame.name(), "Screen settings");
    let s = store.settings();
    assert_eq!((s.sleep_order, s.sleep_picture.as_deref()), (SleepOrder::Selected, Some("dog.png")));
    assert!(worker.sleep_pictures_pending());
    assert_eq!(rows(&b)[2], black("dog.png"));

    // Shuffled again keeps the name, and the tile is it again at once.
    store.update_settings(|s| s.sleep_order = SleepOrder::Shuffle).unwrap();
    let mut b = Bench::new(&store, PageId::SleepPictures);
    b.press("picture");
    assert_eq!(store.settings().sleep_order, SleepOrder::Selected);
}

/// The values of the row, and what the panel's taps do to it: two texts at
/// most, a third in place of the older; Off keeps them; and the room under the
/// cover is made again. The row is gray while no cover can show.
#[test]
fn the_line_is_put_together_in_its_panel() {
    use crate::store::{SleepProgress, SleepText::*};
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let worker = Worker::stub();
    store.install_library_worker(&worker);
    let row = || Bench::new(&store, PageId::Screen).value("sleep_line").unwrap();
    assert_eq!(row(), "Time left, progress");
    let mut b = Bench::new(&store, PageId::SleepLine);
    assert!(!b.ids().contains(&"line_picture"), "no book, no picture");
    let texts = || store.settings().sleep_line_texts;
    b.choose("line_book", 0);
    assert_eq!((texts(), row()), (vec![ChapterTime, BookPercent], "Time left, percent, progress".into()));
    b.choose("line_chapter", 1);
    assert_eq!(texts(), [BookPercent, ChapterPages], "the older goes");
    b.choose("line_book", 0);
    b.choose("line_progress", 0);
    assert_eq!((texts(), row()), (vec![ChapterPages], "Pages left".into()));
    assert!(worker.sleep_cover_pending());
    b.press("line_show");
    b.choose("line_book", 2);
    b.choose("line_progress", 2);
    let s = store.settings();
    assert_eq!(
        (s.sleep_line, s.sleep_line_texts, s.sleep_line_progress),
        (false, vec![ChapterPages], SleepProgress::None)
    );
    assert_eq!((row(), b.chosen("line_progress")), ("Off".into(), None));
    b.press("line_show");
    b.choose("line_chapter", 1);
    assert_eq!((texts(), row()), (vec![], "Off".into()), "nothing chosen is no line");

    let is_gray = || {
        let b = Bench::new(&store, PageId::Screen);
        b.frame.list().rows().find(|row| row.id == Some("sleep_line")).unwrap().gray
    };
    assert!(!is_gray());
    worker.set_sleep_pictures((*ready(&["cat.png"])).clone());
    store.update_settings(|s| s.sleep_show = SleepShow::Pictures).unwrap();
    assert!(is_gray(), "only pictures show");
}

/// The panel's picture is there from the start on the sides' colour, takes the
/// cover when the worker has made it, and follows each tap.
#[test]
fn the_lines_picture_follows_the_cover_and_the_taps() {
    use crate::library::covers::CoverImage;
    use crate::library::worker::SleepPreview;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data")).with_panel((1236, 1648));
    let book = crate::library::selection_tests::book(1);
    let index = crate::library::LibraryIndex { books: vec![book.clone()], ..Default::default() };
    store.save_library(&index).unwrap();
    let position = crate::document::Position("anchor".into());
    let state = crate::store::BookState { last_opened: 5, progress: 5000, position, ..Default::default() };
    store.save_book(&book.id, &state).unwrap();
    store.rebuild_home_summary(&index).unwrap();
    let worker = Worker::stub();
    store.install_library_worker(&worker);
    let mut b = Bench::new(&store, PageId::SleepLine);
    let rect = b.frame.control("line_picture");
    assert_eq!((rect.w, rect.h), (608, 236));
    // The lines black, dark gray and white leave in it, from its top.
    let shades = |b: &mut Bench| {
        let canvas = b.shown();
        let row = |y: i32| canvas.gray_data()[((rect.y + y) * 1236 + rect.x) as usize..][..rect.w as usize].to_vec();
        (row(20)[304], row(236 - 44).contains(&255), row(236 - 20).contains(&255))
    };
    assert_eq!(shades(&mut b), (0, true, true), "the line at once, on black");
    // Its foot, which the line would cut off if the cover didn't get lower.
    let shade = |_, y| image::Luma([if y < 552 { 102 } else { 180 }]);
    let cover = CoverImage::Gray(image::GrayImage::from_fn(400, 600, shade));
    worker.set_sleep_preview(SleepPreview { id: "another".into(), cover: None });
    b.settle();
    assert_eq!(shades(&mut b).0, 0, "another book's is not it");
    worker.set_sleep_preview(SleepPreview { id: book.id.clone(), cover: Some(cover) });
    b.settle();
    assert_eq!(shades(&mut b), (102, true, true));
    b.press("line_show");
    assert_eq!(shades(&mut b), (102, false, false), "off, the cover has all of it");
    store.update_settings(|s| (s.sleep_line, s.sleep_cover_background) = (true, SleepBackground::White)).unwrap();
    assert_eq!(shades(&mut b).0, 102);
    store.update_settings(|s| s.sleep_cover_fit = SleepFit::Fill).unwrap();
    let above_the_line = ((rect.y + 236 - 60) * 1236 + rect.x + 304) as usize;
    assert!(b.shown().gray_data()[above_the_line] > 150, "filling, it shows as low as without the line");
}
