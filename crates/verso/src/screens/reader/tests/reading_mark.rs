//! The reading mark: a double tap marks, moves and unmarks a word, a page turn
//! clears it, and single taps wait only where a second one could mark a word.

use super::*;
use crate::document::{FoundWord, TextRange, WordPlace};
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer, TextRenderer};
use crate::ui::gesture::Direction;
use crate::ui::theme::INK_FILL;

const TAP_WAIT: Duration = Duration::from_millis(301);

/// On page 5 of 10, with the mark on.
fn ready_reader(name: &str) -> (Reader, std::sync::mpsc::Receiver<Command>, Theme) {
    let (mut r, commands) = test_reader(name);
    r.settings.reading_mark = true;
    r.pages = 10;
    r.layout = LayoutState::Idle { trying: false };
    r.target = 5;
    r.shown = Some(test_page(1, 5));
    for number in 4..=6 {
        r.cache.insert(test_page(1, number), (5, 0));
    }
    (r, commands, Theme::for_dpi(150))
}

fn range(name: &str) -> TextRange {
    TextRange { start: Position(format!("{name}-start")), end: Position(format!("{name}-end")) }
}

fn place_of(name: &str) -> WordPlace {
    WordPlace::Text(range(name))
}

fn word(name: &str, rect: Rect) -> Option<FoundWord> {
    Some(FoundWord { place: place_of(name), rects: vec![rect] })
}

/// The book thread's answer to the last tap it was asked about.
fn answer(
    r: &mut Reader,
    commands: &std::sync::mpsc::Receiver<Command>,
    theme: &Theme,
    now: Instant,
    found: Option<FoundWord>,
) {
    let asked = commands.try_iter().filter_map(|c| if let Command::Word(request) = c { Some(request) } else { None });
    let request = asked.last().expect("the book thread was asked for a word");
    at(now, theme, |cx| r.receive(Reply::Word { request, result: Ok(found) }, cx));
}

fn tap_then(r: &mut Reader, theme: &Theme, now: Instant, p: Point) {
    at(now, theme, |cx| {
        r.on_gesture(Gesture::Down(p), cx);
        r.on_gesture(Gesture::Tap(p), cx);
    });
}

fn tick(r: &mut Reader, theme: &Theme, now: Instant) {
    at(now, theme, |cx| {
        r.on_tick(cx);
    });
}

fn swipe() -> Gesture {
    Gesture::Swipe { dir: Direction::Left, from: Point::new(420, 310), to: Point::new(200, 310) }
}

const LEFT: Rect = Rect { x: 100, y: 300, w: 60, h: 20 };
const RIGHT: Rect = Rect { x: 400, y: 300, w: 60, h: 20 };

#[test]
fn a_double_tap_marks_moves_and_unmarks_a_word() {
    let (mut r, commands, theme) = ready_reader("mark-double-tap");
    let start = Instant::now();
    let ms = |ms| start + Duration::from_millis(ms);

    // The word is known before the second tap.
    tap_then(&mut r, &theme, ms(0), Point::new(420, 310));
    answer(&mut r, &commands, &theme, ms(20), word("right", RIGHT));
    assert_eq!((r.target, &r.reading_mark.mark), (5, &None), "a tap alone marks nothing");
    tap_then(&mut r, &theme, ms(200), Point::new(425, 312));
    assert_eq!(r.reading_mark.mark, Some(place_of("right")));

    // It is known only after it: the mark moves.
    tap_then(&mut r, &theme, ms(2000), Point::new(120, 310));
    tap_then(&mut r, &theme, ms(2150), Point::new(120, 310));
    answer(&mut r, &commands, &theme, ms(2400), word("left", LEFT));
    assert_eq!(r.reading_mark.mark, Some(place_of("left")));
    r.flush_position().unwrap();
    assert_eq!(r.store.book("book").reading_mark, Some(place_of("left")));

    // On the marked word, even if the engine names the place another way.
    tap_then(&mut r, &theme, ms(4000), Point::new(120, 310));
    answer(&mut r, &commands, &theme, ms(4020), word("left again", LEFT));
    tap_then(&mut r, &theme, ms(4200), Point::new(120, 310));
    assert_eq!(r.reading_mark.mark, None);
    r.flush_position().unwrap();
    assert_eq!(r.store.book("book").reading_mark, None);

    assert_eq!((r.target, r.jump), (5, 0), "none of the taps turned the page");
    tick(&mut r, &theme, ms(9000));
    assert_eq!(r.target, 5, "nor does one later");
    remove_store("mark-double-tap");
}

#[test]
fn a_tap_waits_only_where_a_second_could_mark_a_word() {
    let (mut r, commands, theme) = ready_reader("mark-tap-waits");
    let start = Instant::now();
    let right = Point::new(420, 310);
    let turned = |r: &mut Reader| {
        std::mem::replace(&mut r.target, 5) == 6 && {
            place(r, 5);
            r.pending_turn = false;
            true
        }
    };

    tap_then(&mut r, &theme, start, right);
    answer(&mut r, &commands, &theme, start, word("right", RIGHT));
    tick(&mut r, &theme, start + Duration::from_millis(250));
    assert_eq!(r.target, 5, "still waiting");
    assert!(r.deadline().is_some() && r.busy());
    tick(&mut r, &theme, start + TAP_WAIT);
    assert!(turned(&mut r), "then it turns the page");

    tap_then(&mut r, &theme, start, right);
    answer(&mut r, &commands, &theme, start, None);
    assert!(turned(&mut r), "no word there: as soon as that is known");

    // A touch that isn't the second tap: the first acts, then that one does.
    tap_then(&mut r, &theme, start, right);
    answer(&mut r, &commands, &theme, start, word("right", RIGHT));
    at(start, &theme, |cx| {
        r.on_gesture(Gesture::Down(Point::new(120, 600)), cx);
    });
    assert!(turned(&mut r), "a touch elsewhere");

    tap_then(&mut r, &theme, start, Point::new(596, 310));
    assert!(turned(&mut r), "in the page's margin");

    r.settings.reading_mark = false;
    tap_then(&mut r, &theme, start, right);
    assert!(turned(&mut r), "with the mark off");
    r.settings.reading_mark = true;
    assert!(commands.try_iter().all(|c| !matches!(c, Command::Word(_))), "nothing asked for the last two");

    let mut page = (*test_page(1, 5)).clone();
    page.links = vec![(0, RIGHT)];
    r.shown = Some(Arc::new(page));
    tap_then(&mut r, &theme, start, right);
    assert!(r.link_pending.take().is_some(), "a link");
    r.shown = Some(test_page(1, 5));

    at(start, &theme, |cx| {
        r.on_gesture(Gesture::Down(right), cx);
        r.on_gesture(swipe(), cx);
    });
    assert!(turned(&mut r), "a swipe");

    r.pdf = Some(crate::document::pdf::PdfView::default());
    r.metadata.comic = true;
    tap_then(&mut r, &theme, start, right);
    assert!(turned(&mut r), "a comic");
    remove_store("mark-tap-waits");
}

#[test]
fn the_mark_covers_its_word_and_leaves_the_highlight_under_it() {
    let (mut r, commands, theme) = ready_reader("mark-drawing");
    let mut page = (*test_page(1, 5)).clone();
    // A stroke of ink in the word.
    let ink = (310 * 600 + 430) as usize;
    let mut pixels = vec![255; 600 * 800];
    pixels[ink] = 0;
    // A full stop 4 pixels after it, and nothing before it.
    let stop = (310 * 600 + RIGHT.right() + 4) as usize;
    pixels[stop] = 0;
    page.pixels = pixels.into();
    r.shown = Some(Arc::new(page));
    let draw = |r: &mut Reader| {
        let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
        let mut hints = vec![];
        r.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &theme, &mut hints));
        assert!(hints.is_empty());
        canvas.gray_data().to_vec()
    };
    let before = draw(&mut r);
    let double_tap = |r: &mut Reader| {
        let now = Instant::now();
        tap_then(r, &theme, now, Point::new(420, 310));
        answer(r, &commands, &theme, now, word("right", RIGHT));
        tap_then(r, &theme, now, Point::new(420, 310));
    };
    double_tap(&mut r);
    let marked = draw(&mut r);
    assert_eq!((marked[ink], marked[ink + 1]), (255, INK_FILL));
    assert_eq!((marked[stop - 3], marked[stop - 2], marked[stop]), (INK_FILL, 255, 0), "punctuation isn't cut");
    assert_eq!(marked[(310 * 600 + RIGHT.x - 4) as usize], INK_FILL);
    let around = RIGHT.inset(-theme.mm(1.0));
    let changed = |(i, _): &(usize, _)| Point::new(*i as i32 % 600, *i as i32 / 600);
    let outside = before.iter().zip(&marked).enumerate().filter(|(_, (a, b))| a != b);
    assert!(outside.map(|(i, v)| changed(&(i, v))).all(|p| around.contains(p)), "only the word changes");
    double_tap(&mut r);
    assert!(draw(&mut r) == before, "and comes back as it was");

    // A page laid out again brings the word's new place with it.
    double_tap(&mut r);
    let mut page = (*test_page(2, 7)).clone();
    let moved = Rect { x: 200, y: 500, ..RIGHT };
    page.mark = word("right", moved);
    r.cache.generation = 2;
    r.target = 7;
    r.shown = Some(Arc::new(page));
    let marked = draw(&mut r);
    assert_eq!((marked[510 * 600 + 220], marked[310 * 600 + 420]), (INK_FILL, 255));
    r.settings.reading_mark = false;
    assert_eq!(draw(&mut r)[510 * 600 + 220], 255, "hidden with the setting off");
    remove_store("mark-drawing");
}

#[test]
fn a_page_turn_clears_the_mark_and_a_jump_keeps_it() {
    let (mut r, _commands, theme) = ready_reader("mark-page-turn");
    let mark = place_of("saved");
    r.persistence.save_reading_mark(Some(mark.clone()));
    r.reading_mark(Some(mark.clone()));
    assert_eq!(r.worker.mark(), Some(mark.clone()), "the book thread looks for it on every page");

    test_cx(&theme, |cx| r.go_to(6, false, cx));
    test_cx(&theme, |cx| r.go_to(5, false, cx));
    r.flush_position().unwrap();
    assert_eq!(r.store.book("book").reading_mark, Some(mark), "a jump keeps it");

    test_cx(&theme, |cx| {
        r.on_gesture(swipe(), cx);
    });
    assert_eq!((r.target, &r.reading_mark.mark, r.worker.mark()), (6, &None, None));
    r.flush_position().unwrap();
    assert_eq!(r.store.book("book").reading_mark, None);
    remove_store("mark-page-turn");
}
