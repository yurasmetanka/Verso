//! Where messages and questions stand: the side of the hand or across from
//! it, clear of open panels, bars and keys, and whose touches they take.

use super::*;
use crate::screens::prompts::{ExitPrompt, UsbPrompt};
use crate::screens::top_drawer::SCREENSHOT_DELAY;
use crate::store::Hand;
use crate::ui::widgets::side_panel::{From, SidePanel};

const SCREEN: Rect = Rect { x: 0, y: 0, w: 600, h: 800 };

/// The side `r` stands against.
fn side_of(r: Rect) -> Side {
    match (r.x == SCREEN.x, r.right() == SCREEN.right()) {
        (true, false) => Side::Left,
        (false, true) => Side::Right,
        _ => panic!("{r:?} is at neither side"),
    }
}

fn redraw(app: &mut App) {
    app.needs_redraw = true;
    app.frame();
}

/// What an answer's panel is on, by the middle of the answer.
fn half(answers: &[crate::ui::widgets::tile::Tile]) -> Side {
    if answers[0].rect().center().x < SCREEN.w / 2 { Side::Left } else { Side::Right }
}

#[test]
fn a_change_of_hand_moves_every_message_and_question_at_once() {
    let mut d = drawer_app(true, false);
    let now = Instant::now();
    let counting = || Toast { stoppable: true, ..Toast::new("Screenshot in 5 seconds", None, now) };
    let only_read = [
        Toast::new("Saved", None, now),
        Toast::error("Couldn’t save", now),
        Toast::error("Can’t open “Tax return 2025”", now).with_detail("This PDF has a password."),
        Toast::working("Looking for books…"),
        Toast::error("A sentence much too long for a single line, so that it goes on under it. ".repeat(2), now),
    ];
    let messages = only_read.into_iter().map(|toast| (toast, true)).chain([(counting(), false)]);
    for (toast, across) in messages {
        let text = toast.text.clone();
        d.app.toast = Some(toast);
        for (hand, side) in [(Hand::Right, Side::Right), (Hand::Left, Side::Left), (Hand::Right, Side::Right)] {
            d.store.update_settings(|s| s.set_hand(hand)).unwrap();
            redraw(&mut d.app);
            let expected = if across { side.across() } else { side };
            assert_eq!(side_of(d.app.toast_rect), expected, "{text}, {hand:?}");
        }
    }
    d.app.toast = None;
    let l10n = d.app.l10n;
    for (hand, side) in [(Hand::Left, Side::Left), (Hand::Right, Side::Right)] {
        for ssh in [false, true] {
            d.app.exit_prompt.get_or_insert_with(|| ExitPrompt::new(ssh, None, l10n));
            d.store.update_settings(|s| s.set_hand(hand)).unwrap();
            redraw(&mut d.app);
            assert_eq!(half(d.app.exit_prompt.take().unwrap().answers()), side, "exit, {hand:?}");
        }
        d.app.usb_prompt = Some(UsbPrompt::new(l10n));
        redraw(&mut d.app);
        assert_eq!(half(d.app.usb_prompt.take().unwrap().answers()), side, "USB, {hand:?}");
        // From a panel it takes that panel's place, whatever the hand.
        d.app.exit_prompt = Some(ExitPrompt::new(false, Some(side.across()), l10n));
        redraw(&mut d.app);
        assert_eq!(half(d.app.exit_prompt.take().unwrap().answers()), side.across(), "exit from a panel, {hand:?}");
    }
}

/// A page with a bar or keys at its end, `bar` px high, and a panel.
#[derive(Default)]
struct Page {
    /// Like a book opening, it leaves what was there before.
    kept: Rc<Cell<bool>>,
    bar: i32,
    panel: Option<(Side, i32)>,
    taps: Rc<Cell<usize>>,
}

impl Page {
    fn panel(&self, theme: &Theme) -> Option<SidePanel> {
        let page = Rect { h: SCREEN.h - self.bar, ..SCREEN };
        self.panel.map(|(side, w)| SidePanel::new(side, From::Bottom, w, 300, page, theme))
    }
}

impl Screen for Page {
    fn keeps_canvas(&self) -> bool {
        self.kept.get()
    }
    fn draw(&mut self, cx: &mut DrawCx) {
        if self.kept.get() {
            return;
        }
        cx.canvas.fill(PAPER);
        if self.bar > 0 {
            cx.page_ends(SCREEN.h - self.bar);
        }
        if let Some(panel) = self.panel(cx.theme) {
            panel.draw(cx);
        }
    }
    fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
        self.taps.set(self.taps.get() + 1);
        Action::None
    }
}

#[test]
fn a_message_is_clear_of_an_open_panel_the_bar_and_the_keys() {
    let mut d = drawer_app(true, false);
    let theme = Theme::for_dpi(150);
    let messages = ["Saved", "A sentence much too long for the room that a wide panel leaves beside it."];
    // The reading bar draws at the screen's edge and isn't counted; the
    // buttons of Library, and a keyboard.
    for bar in [0, theme.sizes.nav_bar_h, 330] {
        for panel in [None, Some(250), Some(330), Some(590)] {
            for side in [Side::Left, Side::Right] {
                for (hand, text) in [Hand::Left, Hand::Right].into_iter().flat_map(|h| messages.map(|m| (h, m))) {
                    let page = Page { bar, panel: panel.map(|w| (side, w)), ..Page::default() };
                    let covers = page.panel(&theme).map(|p| p.rect());
                    d.app.stack = vec![Box::new(page)];
                    d.store.update_settings(|s| s.set_hand(hand)).unwrap();
                    d.app.toast = Some(Toast::new(text, None, Instant::now()));
                    redraw(&mut d.app);
                    let at = d.app.toast_rect;
                    let case = format!("{at:?} over {covers:?}, bar {bar}, {side:?}, {hand:?}, {text}");
                    assert!(SCREEN.contains_rect(&at) && at.bottom() <= SCREEN.h - bar, "{case}");
                    match covers {
                        Some(covers) => {
                            assert!(at.intersect(&covers).is_none(), "{case}");
                            assert_eq!(side_of(at), side.across(), "{case}");
                        }
                        None => assert_eq!(at.bottom(), SCREEN.h - bar, "{case}"),
                    }
                }
            }
        }
    }
}

#[test]
fn a_message_keeps_its_place_while_a_book_opens_over_the_kept_page() {
    let mut d = drawer_app(true, false);
    let kept: Rc<Cell<bool>> = Rc::default();
    d.app.stack = vec![Box::new(Page { bar: 100, kept: kept.clone(), ..Page::default() })];
    d.app.toast = Some(Toast::new("Pinned to Home", None, Instant::now()));
    redraw(&mut d.app);
    let before = d.app.toast_rect;
    kept.set(true);
    redraw(&mut d.app);
    assert_eq!(d.app.toast_rect, before);
}

#[test]
fn a_touch_that_starts_on_a_message_never_reaches_the_page() {
    let mut d = drawer_app(true, false);
    let touches: Rc<Cell<usize>> = Rc::default();
    d.app.stack = vec![Box::new(Page { taps: touches.clone(), ..Page::default() })];
    let far = Point::new(300, 200);
    let ends: [fn(Point, Point) -> Vec<Gesture>; 3] = [
        |p, _| vec![Gesture::Tap(p)],
        |p, to| vec![Gesture::Move(to), Gesture::Swipe { dir: crate::ui::gesture::Direction::Up, from: p, to }],
        |p, _| vec![Gesture::LongPress(p), Gesture::End(p)],
    ];
    for end in ends {
        d.app.toast = Some(Toast::new("Saved", None, Instant::now()));
        redraw(&mut d.app);
        let p = d.app.toast_rect.center();
        d.app.on_gesture(Gesture::Down(p));
        for g in end(p, far) {
            d.app.on_gesture(g);
        }
        assert_eq!(touches.get(), 0);
        d.app.answer_frame();
    }
    // Beside it, the page has its touches.
    d.app.on_gesture(Gesture::Down(far));
    d.app.on_gesture(Gesture::Tap(far));
    assert_eq!(touches.get(), 2);
}

#[test]
fn an_error_stays_longer_and_what_is_under_way_until_it_is_done() {
    let mut d = drawer_app(true, false);
    let now = Instant::now();
    let shown_at = |app: &mut App, toast: Toast, secs: f32| {
        app.toast = Some(toast);
        app.on_tick(now + Duration::from_secs_f32(secs));
        app.toast.is_some()
    };
    assert!(shown_at(&mut d.app, Toast::new("Saved", None, now), 2.4));
    assert!(!shown_at(&mut d.app, Toast::new("Saved", None, now), 2.6));
    assert!(shown_at(&mut d.app, Toast::error("Couldn’t save", now), 5.9));
    assert!(!shown_at(&mut d.app, Toast::error("Couldn’t save", now), 6.1));
    assert!(shown_at(&mut d.app, Toast::working("Looking for books…"), 600.0));
    // Nobody is left to say that it is done after the screen turned.
    let size =
        DeviceInfo { name: "test".into(), width: 800, height: 600, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    d.app.relayout(&size, Orientation::Landscape, |_, _| vec![Box::new(Page::default())]);
    assert!(d.app.toast.is_none());
    d.app.toast = Some(Toast::working("Looking for books…"));
    // It is about the page it was asked for on, so it doesn't follow the
    // reader onto another.
    d.app.apply(Action::Push(Box::new(Page::default())));
    assert!(d.app.toast.is_none());
    assert_eq!(SCREENSHOT_DELAY, Duration::from_secs(5), "as the message says");
}
