//! One test for each way a tap can go: an answer at once, another screen, a
//! slow one, none.

use std::cell::Cell;
use std::rc::Rc;

use super::*;
use crate::platform::DeviceInfo;
use crate::screens::{Action, EventCx, Screen};
use crate::ui::press::Look;
use crate::ui::theme::{INK, PAPER, Theme};
use crate::ui::widget::DrawCx;

/// Switches between white and black.
const TILE: Rect = Rect::new(16, 16, 160, 64);
/// Opens another screen.
const ROW: Rect = Rect::new(16, 160, 160, 64);
/// Asks for something that takes a while, and says so on the screen.
const SLOW: Rect = Rect::new(16, 320, 160, 64);
/// Does nothing.
const DEAD: Rect = Rect::new(16, 480, 160, 64);
/// Something over one end of it, as a message is.
const OVER: Rect = Rect::new(136, 480, 80, 64);
/// Where the screen says that it is busy.
const BUSY: Rect = Rect::new(320, 480, 64, 64);

/// Black once it is dragged, which it is without a hold.
const GRIP: Rect = Rect::new(320, 16, 160, 64);

#[derive(Default)]
struct Buttons {
    on: bool,
    dragged: bool,
    /// Taps on `SLOW`, and whether what it asked for is still on its way.
    asked: Rc<Cell<usize>>,
    pending: Rc<Cell<bool>>,
    /// A second tap on `SLOW` counts too, as on a word in a book.
    twice: bool,
    swiped: Rc<Cell<bool>>,
}

impl Screen for Buttons {
    fn draw(&mut self, cx: &mut DrawCx) {
        cx.fill(TILE, if self.on { INK } else { PAPER });
        cx.fill(BUSY, if self.pending.get() { INK } else { PAPER });
        for rect in [TILE, ROW, SLOW, DEAD] {
            cx.tap(rect, Look::Inverted, rect, 0);
        }
        cx.fill(GRIP, if self.dragged { INK } else { PAPER });
        cx.targets.push(Target::new(GRIP, Look::Inverted, GRIP, 0).held(Held::Follows));
        cx.cover_touches(OVER);
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        self.swiped.set(self.swiped.get() || matches!(g, Gesture::Swipe { .. }));
        if matches!(g, Gesture::Move(p) if GRIP.contains(p)) {
            self.dragged = true;
            cx.redraw();
        }
        let Gesture::Tap(p) = g else { return Action::None };
        if TILE.contains(p) {
            self.on = !self.on;
            cx.redraw();
        } else if SLOW.contains(p) {
            self.asked.set(self.asked.get() + 1);
            self.pending.set(true);
            cx.redraw();
        } else if ROW.contains(p) {
            return Action::Push(Box::new(Page));
        }
        Action::None
    }

    fn tap_pending(&self) -> bool {
        self.pending.get()
    }

    fn awaits_second_tap(&self) -> bool {
        self.twice && self.pending.get()
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.pending.set(false);
        cx.redraw();
    }
}

struct Page;

impl Screen for Page {
    fn draw(&mut self, _: &mut DrawCx) {}
    fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
        Action::None
    }
}

struct Bench {
    app: App,
    asked: Rc<Cell<usize>>,
    swiped: Rc<Cell<bool>>,
}

impl Bench {
    fn new() -> Self {
        Self::of(Buttons::default())
    }

    fn of(screen: Buttons) -> Self {
        let info =
            DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
        let (asked, swiped) = (Rc::clone(&screen.asked), Rc::clone(&screen.swiped));
        let mut app = App::new(&info, Theme::for_dpi(150), Box::new(screen));
        app.frame();
        Self { app, asked, swiped }
    }

    fn down(&mut self, rect: Rect) {
        self.app.on_gesture(Gesture::Down(rect.center()));
    }

    fn tap(&mut self, rect: Rect) {
        self.down(rect);
        self.app.on_gesture(Gesture::Tap(rect.center()));
    }

    /// The gray in the middle of `rect`.
    fn gray(&self, rect: Rect) -> u8 {
        let p = rect.center();
        self.app.canvas.gray_data()[p.y as usize * self.app.canvas.width() as usize + p.x as usize]
    }

    /// `BUSY_AFTER` passes.
    fn wait(&mut self) {
        let pending = self.app.marks.tapped.first_mut().and_then(|m| m.pending.as_mut());
        *pending.expect("something on its way") -= BUSY_AFTER;
    }
}

fn mark(rect: Rect) -> Vec<Update> {
    vec![Update { rect, mode: RefreshMode::Fast }]
}

fn unmark(rect: Rect) -> Vec<Update> {
    vec![Update { rect, mode: RefreshMode::Tidy }]
}

#[test]
fn a_quick_tap_is_seen_before_its_result_and_nothing_shows_in_between() {
    let mut b = Bench::new();
    b.app.set_mark_time(Duration::from_millis(30));
    // The finger is up before the first frame.
    b.tap(TILE);
    assert_eq!(b.app.frame(), mark(TILE));
    assert!(b.app.only_marked() && b.gray(TILE) == INK);
    assert_eq!(b.app.frame(), []);
    assert!(b.app.deadline().is_some_and(|due| due > Instant::now()), "wakes when it can go on");
    std::thread::sleep(Duration::from_millis(31));
    let result = b.app.frame();
    assert!(!b.app.only_marked() && b.app.take_answered());
    // It is black now, as its mark was: that only gets its clean-up.
    assert!(result.iter().all(|u| u.mode == RefreshMode::Tidy) && b.gray(TILE) == INK, "{result:?}");
    b.app.set_mark_time(Duration::ZERO);
    b.tap(TILE);
    assert_eq!(b.app.frame(), mark(TILE));
    assert_eq!(b.gray(TILE), PAPER, "a black one turns white, and stays that");
    b.app.answer_frame();
    assert_eq!(b.gray(TILE), PAPER);
}

#[test]
fn a_finger_that_goes_away_and_a_tap_without_a_result_take_the_mark_back() {
    let mut b = Bench::new();
    b.down(TILE);
    assert_eq!(b.app.frame(), mark(TILE));
    b.app.on_gesture(Gesture::Move(ROW.center()));
    assert_eq!(b.app.frame(), unmark(TILE));
    b.app.on_gesture(Gesture::Cancel(ROW.center()));
    assert!(b.app.frame().is_empty() && b.gray(TILE) == PAPER);

    b.tap(DEAD);
    assert_eq!(b.app.frame(), mark(DEAD));
    let end = DEAD.intersect(&OVER).unwrap();
    assert_eq!((b.gray(DEAD), b.gray(end)), (INK, PAPER), "what lies over it stays as it is");
    assert_eq!(b.app.frame(), unmark(DEAD));
    assert!(b.gray(DEAD) == PAPER && !b.app.busy());
}

/// Black from the touch on, without going white in between.
#[test]
fn what_follows_the_finger_stays_marked_until_it_is_drawn_dragged() {
    let mut b = Bench::new();
    b.down(GRIP);
    assert_eq!(b.app.frame(), mark(GRIP));
    assert!(b.app.follows_finger() && b.app.button_under_finger().is_empty());
    b.app.on_gesture(Gesture::Move(GRIP.center()));
    assert_eq!(b.gray(GRIP), INK);
    let dragged = b.app.answer_frame();
    assert!(dragged.iter().all(|u| u.mode == RefreshMode::Tidy) && b.gray(GRIP) == INK, "{dragged:?}");

    // Nothing came of the move.
    let mut b = Bench::new();
    b.down(GRIP);
    b.app.frame();
    b.app.on_gesture(Gesture::Move(ROW.center()));
    assert_eq!((b.app.frame(), b.gray(GRIP)), (unmark(GRIP), PAPER));
}

#[test]
fn the_screen_a_row_opens_has_no_mark() {
    let mut b = Bench::new();
    b.tap(ROW);
    assert_eq!(b.app.frame(), mark(ROW));
    assert!(!b.app.frame().is_empty() && !b.app.only_marked());
    assert_eq!((b.gray(ROW), b.app.stack.len()), (PAPER, 2));
    // Before it is on the panel, a tap would fall on what nobody has seen.
    let mut b = Bench::new();
    b.app.set_mark_time(Duration::from_secs(60));
    b.tap(ROW);
    b.app.frame();
    b.tap(TILE);
    assert!(b.app.frame().is_empty() && b.gray(TILE) == PAPER && b.app.marks.outdated);
}

#[test]
fn sleep_takes_marks_off_the_picture() {
    let mut b = Bench::new();
    b.tap(SLOW);
    b.app.frame();
    b.down(DEAD);
    b.app.on_sleep();
    assert_eq!((b.gray(SLOW), b.gray(DEAD)), (PAPER, PAPER));
    b.app.on_wake();
    b.app.answer_frame();
    assert!(b.gray(DEAD) == PAPER && !b.app.busy());
}

#[test]
fn a_slow_one_stays_marked_until_its_result() {
    let mut b = Bench::new();
    b.tap(SLOW);
    assert_eq!(b.app.frame(), mark(SLOW));
    // For a second nothing else shows, and a second tap does nothing.
    assert!(b.app.frame().is_empty() && b.app.deadline().is_some());
    b.tap(SLOW);
    assert!(b.app.frame().is_empty());
    assert_eq!((b.asked.get(), b.gray(SLOW), b.gray(BUSY)), (1, INK, PAPER));
    // Then the screen may say that it is busy, around the mark.
    b.wait();
    assert!(!b.app.frame().is_empty());
    assert_eq!((b.gray(SLOW), b.gray(BUSY)), (INK, INK));
    b.tap(SLOW);
    assert_eq!(b.asked.get(), 1);
    b.app.on_background();
    b.app.answer_frame();
    assert_eq!((b.gray(SLOW), b.gray(BUSY)), (PAPER, PAPER));
    b.tap(SLOW);
    assert_eq!(b.asked.get(), 2, "answered, it can be tapped again");
    // A swipe that begins on it is no second tap.
    b.down(SLOW);
    b.app.on_gesture(Gesture::Swipe {
        dir: crate::ui::gesture::Direction::Left,
        from: SLOW.center(),
        to: BUSY.center(),
    });
    assert!(b.swiped.get());

    let mut b = Bench::of(Buttons { twice: true, ..Buttons::default() });
    b.tap(SLOW);
    b.tap(SLOW);
    assert_eq!(b.asked.get(), 2, "the first waits for a second one");
}

#[test]
fn other_buttons_work_while_one_waits_and_an_error_answers_it() {
    let mut b = Bench::new();
    b.tap(SLOW);
    b.app.frame();
    // Within the second in which the picture waits.
    b.down(TILE);
    assert_eq!(b.app.frame(), mark(TILE));
    b.app.on_gesture(Gesture::Tap(TILE.center()));
    assert!(!b.app.frame().is_empty() && !b.app.only_marked());
    assert_eq!((b.gray(TILE), b.gray(SLOW), b.gray(BUSY)), (INK, INK, INK), "on, still marked, busy");
    b.tap(DEAD);
    b.app.answer_frame();
    assert_eq!((b.gray(DEAD), b.gray(SLOW)), (PAPER, INK));
    b.app.on_background();
    b.app.answer_frame();
    assert_eq!(b.gray(SLOW), PAPER);

    let mut b = Bench::new();
    b.tap(SLOW);
    b.app.answer_frame();
    b.app.toast = Some(crate::ui::widgets::Toast::error("It failed", Instant::now()));
    b.app.needs_redraw = true;
    assert!(!b.app.answer_frame().is_empty());
    assert_eq!(b.gray(SLOW), PAPER);
}
