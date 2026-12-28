//! Sliding along the page's edge changes the light: what counts as a hold
//! there, the slide, the pop-up and when it goes, and that every other touch
//! does what it always does.

use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer, TextRenderer};
use crate::platform::{Frontlight, LightRange, Update};
use crate::ui::widget::LightState;
use crate::ui::widgets::{LightPart, LightPopup};

const HOLD: u64 = 300;
const LINGER: u64 = 2500;
const RIGHT: Point = Point::new(590, 400);
const LEFT: Point = Point::new(10, 400);

fn light() -> LightState {
    LightState {
        light: Frontlight { brightness: 12, warmth: Some(4) },
        range: LightRange { brightness: 24, warmth: 24 },
        auto: None,
    }
}

/// A reader on page 5 of 10 whose clock the test moves.
struct Script {
    r: Reader,
    theme: Theme,
    start: Instant,
    commands: std::sync::mpsc::Receiver<Command>,
    forced: Vec<Update>,
}

impl Script {
    fn new(name: &str) -> Self {
        let (mut r, commands) = test_reader(name);
        r.pages = 10;
        r.layout = LayoutState::Idle { trying: false };
        r.edge_light.light = Some(light());
        place(&mut r, 5);
        for number in 4..=6 {
            r.cache.insert(test_page(1, number), (5, 0));
        }
        Self { r, theme: Theme::for_dpi(150), start: Instant::now(), commands, forced: vec![] }
    }

    fn at<T>(&mut self, ms: u64, f: impl FnOnce(&mut Reader, &mut EventCx) -> T) -> T {
        f(
            &mut self.r,
            &mut EventCx {
                theme: &self.theme,
                screen: Rect::new(0, 0, 600, 800),
                now: self.start + Duration::from_millis(ms),
                toast: &mut None,
                forced: &mut self.forced,
                needs_redraw: &mut false,
                swipe: &mut None,
                battery: None,
                dark: false,
                l10n: L10n::default(),
            },
        )
    }

    /// The levels it moved and whether the light is to be saved.
    fn touch(&mut self, ms: u64, g: Gesture) -> Option<(LightPart, i32, bool)> {
        match self.at(ms, |r, cx| r.on_gesture(g, cx)) {
            Action::SlideLight { part, by, lifted } => Some((part, by, lifted)),
            _ => None,
        }
    }

    fn tick(&mut self, ms: u64) {
        self.at(ms, |r, cx| {
            r.on_tick(cx);
        });
    }

    /// Holds at `p` from `ms` until the pop-up is up.
    fn hold(&mut self, ms: u64, p: Point) {
        self.touch(ms, Gesture::Down(p));
        self.tick(ms + HOLD);
        assert!(self.r.edge_light.shown(), "held at {p:?}");
    }

    /// Where a finger that came down at `from` is `levels` up.
    fn up(&self, from: Point, levels: f32) -> Point {
        let popup = LightPopup::new(&self.theme, self.r.screen, Side::Right, from.y, true);
        Point::new(from.x, from.y - (levels * popup.level_height(light().range)).round() as i32)
    }

    /// Whether the page under the pop-up at `from` has been refreshed as a turn
    /// would since the last call.
    fn cleaned(&mut self, from: Point) -> bool {
        let side = if from == LEFT { Side::Left } else { Side::Right };
        let rect = LightPopup::new(&self.theme, self.r.screen, side, from.y, true).bounds();
        std::mem::take(&mut self.forced).contains(&Update { rect, mode: RefreshMode::Page })
    }

    fn draw(&mut self) -> (Vec<u8>, Vec<Update>) {
        let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
        let mut hints = vec![];
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &self.theme, &mut hints);
        cx.light = Some(light());
        self.r.draw(&mut cx);
        (canvas.gray_data().to_vec(), hints)
    }
}

fn swipe(dir: Direction, from: Point, to: Point) -> Gesture {
    Gesture::Swipe { dir, from, to }
}

#[test]
fn a_hold_on_either_edge_slides_the_light_and_saves_it_as_the_finger_lifts() {
    use LightPart::Brightness;
    let mut s = Script::new("light-slide");
    let mut start = 0;
    for from in [RIGHT, LEFT] {
        s.touch(start, Gesture::Down(from));
        s.tick(start + HOLD - 1);
        assert!(!s.r.edge_light.shown(), "not yet");
        assert_eq!(s.r.deadline(), Some(s.start + Duration::from_millis(start + HOLD)));
        s.tick(start + HOLD);
        assert!(s.r.edge_light.shown() && s.r.shows_light());

        // The long-press after it is the slide's too, and a finger resting
        // between two levels stays on the one it was at.
        assert_eq!(s.touch(start + 500, Gesture::LongPress(from)), None);
        assert_eq!(s.touch(start + 510, Gesture::Move(s.up(from, 0.6))), None);
        assert_eq!(s.touch(start + 520, Gesture::Move(s.up(from, 1.0))), Some((Brightness, 1, false)));
        assert_eq!(s.touch(start + 530, Gesture::Move(s.up(from, 0.4))), None);
        assert_eq!(s.touch(start + 540, Gesture::Move(s.up(from, 5.0))), Some((Brightness, 4, false)));
        assert_eq!(s.touch(start + 550, Gesture::Move(s.up(from, -2.0))), Some((Brightness, -7, false)));

        // It lifts far from the edge.
        let end = Point::new(300, s.up(from, -3.0).y);
        assert_eq!(s.touch(start + 600, Gesture::End(end)), Some((Brightness, -1, true)));
        s.tick(start + 600 + LINGER - 1);
        assert!(s.r.edge_light.shown());
        s.forced.clear();
        s.tick(start + 600 + LINGER);
        assert!(!s.r.edge_light.shown() && !s.r.shows_light());
        let [Update { rect, mode: RefreshMode::Page }] = s.forced[..] else { panic!("{:?}", s.forced) };
        assert!(rect.w < 150 && rect.h < 450, "only the pop-up's area: {rect:?}");
        assert_eq!(s.r.edge_light.deadline(), None);
        start += 10_000;
    }
    assert_eq!((s.r.target, s.r.selection.active()), (5, false), "the page saw none of it");
    assert!(s.commands.try_iter().all(|c| !matches!(c, Command::Select { .. })), "nor was a word looked up");
    remove_store("light-slide");
}

/// A fast slide right after the hold ends as a swipe, and a hold let go before
/// a long-press as a tap: both are still the slide's. The app cancels a touch
/// at (0, 0) as the device sleeps, which is no slide to the top.
#[test]
fn a_slide_is_one_however_the_touch_ends() {
    for (end, by) in [
        (swipe(Direction::Up, RIGHT, Point::new(590, 100)), true),
        (Gesture::Cancel(Point::default()), false),
        (Gesture::Tap(RIGHT), false),
    ] {
        let mut s = Script::new("light-ends");
        s.hold(0, RIGHT);
        assert!(!s.r.allows_top_drawer(), "a slide down from the top isn't the drawer's");
        assert!(s.r.sliding_light());
        let slid = s.touch(400, end).expect("the light is saved");
        assert_eq!((slid.1 > 0, slid.2), (by, true), "{end:?}");
        assert!(matches!(s.r.overlay, Overlay::None) && s.r.target == 5, "{end:?}");
        assert!(s.r.allows_top_drawer() && !s.r.sliding_light());
    }
    // A lift the app was late for is reported as the long-press alone; the next
    // touch is a new one.
    let mut s = Script::new("light-ends");
    s.hold(0, RIGHT);
    s.touch(510, Gesture::LongPress(RIGHT));
    let left = Point::new(300, 700);
    assert_eq!(s.touch(900, Gesture::Down(left)), None);
    assert_eq!(s.touch(950, swipe(Direction::Left, left, Point::new(100, 700))), None);
    assert_eq!((s.r.target, s.r.edge_light.shown()), (6, false));
    remove_store("light-ends");
}

/// A footnote asked for just before the hold can arrive during it.
#[test]
fn a_late_reply_opens_nothing_over_the_pop_up() {
    use crate::document::{Link, Note};
    let mut s = Script::new("light-late");
    let mut page = (*test_page(1, 5)).clone();
    page.links = vec![(4, Rect::new(200, 300, 10, 12))];
    s.r.shown = Some(Arc::new(page));
    let marker = Point::new(205, 306);
    s.touch(0, Gesture::Down(marker));
    s.touch(50, Gesture::Tap(marker));
    let request = s.commands.try_iter().find_map(|c| if let Command::Link(r) = c { Some(r) } else { None });
    s.hold(100, RIGHT);
    let note = Note { label: "12".into(), html: "<div>The note.</div>".into() };
    let link = Link { target: Position("note-12".into()), note: Some(note) };
    let reply = Reply::Link { request: request.expect("the marker is followed"), result: Ok(Some(link)) };
    s.at(500, |r, cx| r.receive(reply, cx));
    assert!(matches!(s.r.overlay, Overlay::None) && s.r.edge_light.shown());
    remove_store("light-late");
}

#[test]
fn quick_touches_on_the_edge_are_the_pages() {
    let mut s = Script::new("light-quick");
    // A tap a moment before the hold.
    s.touch(0, Gesture::Down(RIGHT));
    s.touch(290, Gesture::Tap(RIGHT));
    assert_eq!(s.r.target, 6);
    // A swipe, slow to lift.
    s.touch(1000, Gesture::Down(RIGHT));
    s.touch(1100, Gesture::Move(Point::new(500, 400)));
    s.tick(1000 + HOLD);
    assert!(!s.r.edge_light.shown(), "the finger moved on");
    s.touch(1600, swipe(Direction::Left, RIGHT, Point::new(300, 400)));
    assert_eq!(s.r.target, 7);
    s.touch(2000, Gesture::Down(LEFT));
    s.touch(2050, Gesture::Move(Point::new(10, 300)));
    s.touch(2100, swipe(Direction::Up, LEFT, Point::new(10, 200)));
    assert!(matches!(s.r.overlay, Overlay::Menu(_)));
    remove_store("light-quick");
}

#[test]
fn the_edge_is_only_the_lights_on_a_free_page() {
    let holds = |setup: fn(&mut Reader), p: Point| {
        let mut s = Script::new("light-where");
        setup(&mut s.r);
        s.touch(0, Gesture::Down(p));
        s.tick(HOLD);
        s.r.edge_light.shown()
    };
    assert!(holds(|_| {}, RIGHT));
    assert!(!holds(|_| {}, Point::new(540, 400)), "8 mm in");
    assert!(!holds(|r| r.edge_light.light = None, RIGHT), "no light");
    assert!(!holds(|r| r.settings.bookmark_corner = true, Point::new(590, 10)), "the bookmark corner");
    assert!(holds(|r| r.settings.bookmark_corner = true, Point::new(10, 10)), "the other corner");
    let footer = |r: &mut Reader| r.settings.page_layout.bottom.on = true;
    assert!(!holds(footer, Point::new(590, 795)), "the footer opens Layout");
    assert!(holds(|_| {}, Point::new(590, 795)), "without one");
    assert!(!holds(|r| r.shown = None, RIGHT), "no page");
    remove_store("light-where");
}

#[test]
fn a_page_turn_right_after_a_slide_works_and_takes_the_pop_up_away() {
    let mut s = Script::new("light-turn");
    s.hold(0, RIGHT);
    s.touch(600, Gesture::End(RIGHT));
    s.touch(700, Gesture::Down(Point::new(550, 500)));
    assert!(s.r.edge_light.shown() && !s.cleaned(RIGHT));
    s.touch(800, swipe(Direction::Left, Point::new(550, 500), Point::new(300, 500)));
    assert_eq!((s.r.target, s.r.edge_light.shown()), (6, false));
    assert!(s.cleaned(RIGHT), "a page still on its way doesn't clean it");

    // One that starts on the pop-up; up or down on it opens no menu.
    s.hold(1000, RIGHT);
    s.touch(1500, Gesture::End(RIGHT));
    let on = Point::new(430, 400);
    s.touch(1600, Gesture::Down(on));
    s.touch(1700, swipe(Direction::Up, on, Point::new(430, 200)));
    assert!(matches!(s.r.overlay, Overlay::None) && s.r.edge_light.shown());
    s.touch(1800, Gesture::Down(on));
    s.touch(1900, swipe(Direction::Right, on, Point::new(580, 400)));
    assert_eq!((s.r.target, s.r.edge_light.shown()), (5, false));
    assert!(s.cleaned(RIGHT));

    // On the edge as well, where the touch could have become another hold.
    s.hold(2000, RIGHT);
    s.touch(2600, Gesture::End(RIGHT));
    s.touch(2700, Gesture::Down(RIGHT));
    s.touch(2750, Gesture::Tap(RIGHT));
    assert_eq!((s.r.target, s.r.edge_light.shown()), (6, false));

    s.hold(4000, RIGHT);
    s.touch(4600, Gesture::End(RIGHT));
    s.at(4700, |r, cx| r.on_key(KeyAction::PagePrev, cx));
    assert_eq!((s.r.target, s.r.edge_light.shown()), (5, false), "with a button");
    remove_store("light-turn");
}

/// Where no page turn follows either: the menu, a hold on the other edge, and
/// Quick settings opened by a swipe that starts on the pop-up.
#[test]
fn the_page_under_it_is_cleaned_however_it_goes() {
    type Case = (&'static str, fn(&mut Script));
    let gone: [Case; 3] = [
        ("the menu", |s| {
            let middle = Point::new(300, 400);
            s.touch(1000, Gesture::Down(middle));
            s.touch(1050, Gesture::Tap(middle));
            assert!(matches!(s.r.overlay, Overlay::Menu(_)));
        }),
        ("the other edge", |s| s.hold(1000, LEFT)),
        ("the drawer", |s| s.at(1000, |r, cx| r.top_drawer_opened(cx))),
    ];
    for (name, go) in gone {
        let mut s = Script::new("light-gone");
        s.hold(0, RIGHT);
        s.touch(600, Gesture::End(RIGHT));
        assert!(!s.cleaned(RIGHT));
        go(&mut s);
        assert!(s.cleaned(RIGHT), "{name}");
    }
    remove_store("light-gone");
}

#[test]
fn its_button_switches_to_warmth_until_it_goes() {
    let mut s = Script::new("light-warmth");
    s.hold(0, RIGHT);
    s.touch(600, Gesture::End(RIGHT));
    let bounds = LightPopup::new(&s.theme, s.r.screen, Side::Right, RIGHT.y, true).bounds();
    let button = Point::new(bounds.center().x, bounds.bottom() - 30);
    s.touch(2000, Gesture::Down(button));
    s.tick(600 + LINGER);
    assert!(s.r.edge_light.shown(), "not from under a finger");
    s.touch(3200, Gesture::Tap(button));
    assert_eq!(s.r.target, 5, "a touch on it is no page turn");

    // Another hold on that side goes on with it, even past its time.
    s.touch(3200 + LINGER - 100, Gesture::Down(RIGHT));
    s.tick(3200 + LINGER + 200);
    let to = s.up(RIGHT, 2.0);
    assert_eq!(s.touch(6200, Gesture::Move(to)), Some((LightPart::Warmth, 2, false)));
    s.touch(6300, Gesture::End(to));
    s.tick(6300 + LINGER);
    s.hold(10_000, RIGHT);
    assert_eq!(s.touch(10_600, Gesture::Move(to)), Some((LightPart::Brightness, 2, false)), "the next is the light");
    remove_store("light-warmth");
}

/// #98's mark is placed by tapping twice, on the edge too.
#[test]
fn the_reading_mark_still_works_on_the_edge() {
    use crate::document::{FoundWord, TextRange, WordPlace};
    let mut s = Script::new("light-mark");
    s.r.settings.reading_mark = true;
    let word = Point::new(570, 400);
    let found = || FoundWord {
        place: WordPlace::Text(TextRange { start: Position("a".into()), end: Position("b".into()) }),
        rects: vec![Rect::new(540, 390, 40, 20)],
    };
    let answer = |s: &mut Script, ms| {
        let asked = s.commands.try_iter().filter_map(|c| if let Command::Word(r) = c { Some(r) } else { None }).last();
        let reply = Reply::Word { request: asked.expect("asked for the word"), result: Ok(Some(found())) };
        s.at(ms, |r, cx| r.receive(reply, cx));
    };
    let tap = |s: &mut Script, ms| {
        s.touch(ms, Gesture::Down(word));
        s.touch(ms + 60, Gesture::Tap(word));
    };
    tap(&mut s, 0);
    answer(&mut s, 80);
    tap(&mut s, 200);
    assert_eq!(s.r.reading_mark.mark, Some(found().place));
    s.tick(200 + HOLD);
    assert_eq!((s.r.target, s.r.edge_light.shown()), (5, false));

    // Held the second time: the first tap was one, and then it is the light's.
    tap(&mut s, 2000);
    answer(&mut s, 2080);
    s.touch(2200, Gesture::Down(word));
    s.touch(2700, Gesture::LongPress(word));
    assert_eq!((s.r.target, s.r.edge_light.shown()), (6, true));
    remove_store("light-mark");
}

#[test]
fn the_page_is_intact_after_it_and_only_the_bar_goes_out_fast() {
    let mut s = Script::new("light-draw");
    let mut page = (*test_page(1, 5)).clone();
    page.pixels = (0..600 * 800).map(|i| if i % 7 < 3 { 0 } else { 255 }).collect::<Vec<u8>>().into();
    s.r.shown = Some(Arc::new(page));
    let (before, _) = s.draw();
    for (start, from) in [(0, RIGHT), (10_000, LEFT)] {
        s.hold(start, from);
        let (up, hints) = s.draw();
        assert_eq!(hints, [], "it comes up in its grays");
        let side = if from == LEFT { Side::Left } else { Side::Right };
        let bounds = LightPopup::new(&s.theme, s.r.screen, side, from.y, true).bounds();
        for (i, _) in up.iter().zip(&before).enumerate().filter(|(_, (a, b))| a != b) {
            assert!(bounds.contains(Point::new(i as i32 % 600, i as i32 / 600)), "outside it at {i}");
        }
        s.touch(start + 600, Gesture::Move(s.up(from, 3.0)));
        let (_, hints) = s.draw();
        let [Update { rect, mode: RefreshMode::Fast }] = hints[..] else { panic!("{hints:?}") };
        assert!(rect.w * 3 < bounds.w && bounds.contains_rect(&rect), "{rect:?} of {bounds:?}");
        s.touch(start + 700, Gesture::End(from));
        assert_eq!(s.draw().1, [], "the lift brings the grays back");
        s.tick(start + 700 + LINGER);
        assert!(s.draw().0 == before, "the page as it was");
    }
    remove_store("light-draw");
}
