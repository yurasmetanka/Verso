//! Redraw scheduling and refresh modes: full and fast updates, debt,
//! toasts, stack changes and the dark refresh.

use super::*;
use crate::ui::widgets::side_panel::{From, SidePanel};

#[test]
fn full_updates_keep_flash_strength_and_do_not_swallow_stronger_local_updates() {
    let mut app = book_app(false);
    let bounds = app.canvas.bounds();
    app.refresh_all(RefreshMode::Page);
    app.forced.push(Update { rect: bounds, mode: RefreshMode::Full });
    app.forced.push(Update { rect: Rect::new(0, 0, 16, 16), mode: RefreshMode::Ui });
    assert_eq!(app.frame(), vec![Update { rect: bounds, mode: RefreshMode::Full }]);
    assert!(app.diff.is_baseline_deferred());
    app.refresh_all(RefreshMode::Page);
    let local = Update { rect: Rect::new(0, 0, 16, 16), mode: RefreshMode::Full };
    app.forced.push(local);
    assert_eq!(app.frame(), vec![Update { rect: bounds, mode: RefreshMode::Page }, local]);
    assert!(!app.diff.is_baseline_deferred());
    assert!(!app.diff.changed(&app.canvas).any());
}

#[test]
fn back_to_back_full_screen_frames_defer_baseline_until_partial_frame() {
    struct PageScreen {
        bg: Rc<Cell<u8>>,
        dot: Rc<Cell<bool>>,
        kept: Rc<Cell<bool>>,
    }
    impl Screen for PageScreen {
        fn fills_canvas(&self) -> bool {
            true
        }
        fn keeps_canvas(&self) -> bool {
            self.kept.get()
        }
        fn draw(&mut self, cx: &mut DrawCx) {
            // Like a book opening: drawing leaves the kept canvas.
            if self.kept.get() {
                return;
            }
            cx.canvas.fill(self.bg.get());
            if self.dot.get() {
                cx.fill(Rect::new(20, 20, 4, 4), 0);
            }
        }
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
    }
    let bg = Rc::new(Cell::new(240u8));
    let dot = Rc::new(Cell::new(false));
    let kept = Rc::new(Cell::new(false));
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let screen = PageScreen { bg: bg.clone(), dot: dot.clone(), kept: kept.clone() };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(screen));
    let initial_copies = app.diff.full_copies();
    // Multiple full-screen Page/Full frames copy `prev` 0 times.
    for (value, mode) in [(220, RefreshMode::Page), (200, RefreshMode::Page), (180, RefreshMode::Full)] {
        bg.set(value);
        app.refresh_all(mode);
        assert_eq!(app.frame(), vec![Update { rect: app.canvas.bounds(), mode }]);
        assert!(app.diff.is_baseline_deferred());
    }
    assert_eq!(app.diff.full_copies(), initial_copies, "back-to-back full frames never copy prev");
    // A screen keeping the canvas (a book opening) is neither drawn nor diffed.
    kept.set(true);
    bg.set(0);
    app.needs_redraw = true;
    assert!(app.frame().is_empty());
    let cleanup = Update { rect: Rect::new(0, 0, 16, 16), mode: RefreshMode::Ui };
    app.forced.push(cleanup);
    app.needs_redraw = true;
    assert_eq!(app.frame(), vec![cleanup], "forced refreshes still go out");
    assert_eq!((app.canvas.raw()[0], app.diff.full_copies()), (180, initial_copies));
    kept.set(false);
    bg.set(180);
    // A partial frame right after syncs once and diffs accurately against bg = 180.
    dot.set(true);
    app.needs_redraw = true;
    assert_eq!(app.frame(), vec![Update { rect: Rect::new(16, 16, 16, 16), mode: RefreshMode::Ui }]);
    assert!(!app.diff.is_baseline_deferred());
    assert_eq!(app.diff.full_copies(), initial_copies + 1);
    // Removing the dot diffs accurately back to bg = 180.
    dot.set(false);
    app.needs_redraw = true;
    assert_eq!(app.frame(), vec![Update { rect: Rect::new(16, 16, 16, 16), mode: RefreshMode::Ui }]);
    assert_eq!(app.diff.full_copies(), initial_copies + 1);
    // A toast drawn over a kept canvas doesn't stay once it's gone, nor
    // does the sleep screen after waking.
    kept.set(true);
    let px = |app: &App, p: Point| app.canvas.raw()[(p.y * app.canvas.width() as i32 + p.x) as usize];
    app.with_screen(|_, cx| {
        cx.toast("Saved", None);
        Action::None
    });
    assert!(!app.frame().is_empty());
    let toast = app.toast_rect.center();
    assert_ne!(px(&app, toast), 180);
    app.toast = None;
    app.needs_redraw = true;
    assert!(!app.frame().is_empty());
    assert_eq!(px(&app, toast), PAPER);
    app.canvas.fill(180);
    app.on_sleep();
    app.draw_sleep_screen();
    app.on_wake();
    let center = app.canvas.bounds().center();
    assert_eq!(app.frame(), vec![Update { rect: app.canvas.bounds(), mode: RefreshMode::Full }]);
    assert!((0..app.canvas.width() as i32).all(|x| px(&app, Point::new(x, center.y)) == PAPER));
}

/// A forced `Ui` refresh (a List page, `Fast` debt) sends its pixels at
/// `Ui` anyway: they are neither diffed nor binarized under a `Fast` hint
/// (`BusyDots`), while a change outside it still diffs.
#[test]
fn forced_ui_areas_are_not_diffed_or_binarized() {
    struct Busy {
        shade: Rc<Cell<u8>>,
        dot: Rc<Cell<bool>>,
    }
    impl Screen for Busy {
        fn draw(&mut self, cx: &mut DrawCx) {
            cx.fill(Rect::new(30, 30, 70, 70), self.shade.get());
            if self.dot.get() {
                cx.fill(Rect::new(300, 300, 4, 4), 0x44);
            }
            cx.hint(cx.bounds(), RefreshMode::Fast);
        }
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
    }
    let (shade, dot) = (Rc::new(Cell::new(PAPER)), Rc::new(Cell::new(false)));
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(Busy { shade: shade.clone(), dot: dot.clone() }));
    app.frame();
    let area = Rect::new(30, 30, 70, 70);
    shade.set(0x88);
    dot.set(true);
    app.forced.push(Update { rect: area, mode: RefreshMode::Ui });
    app.needs_redraw = true;
    assert_eq!(
        app.frame(),
        vec![
            Update { rect: Rect::new(288, 288, 16, 16), mode: RefreshMode::Fast },
            Update { rect: area, mode: RefreshMode::Ui }
        ]
    );
    let px = |app: &App, x: usize, y: usize| app.canvas.raw()[y * 600 + x];
    assert_eq!((px(&app, 60, 60), px(&app, 301, 301)), (0x88, 0), "grays kept only under the forced Ui");
    assert!(!app.diff.changed(&app.canvas).any(), "the skipped area is the baseline");
}

#[test]
fn non_visual_on_tick_does_not_schedule_a_redraw() {
    let ticks = Rc::new(Cell::new(0));
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let screen = TimedScreen { ticks: ticks.clone(), backgrounds: Rc::new(Cell::new(0)), due: Instant::now() };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(screen));
    app.frame();
    assert!(!app.needs_redraw);
    app.on_tick(Instant::now());
    assert_eq!(ticks.get(), 1);
    assert!(!app.needs_redraw, "non-visual tick must not redraw");
    assert!(app.frame().is_empty());
}

#[test]
fn partial_full_refresh_drops_inner_fast_debt_and_orders_outer_cleanup_first() {
    let mut app = book_app(false);
    app.frame();
    let grid = Rect::new(20, 30, 200, 150);
    let inner = Rect::new(40, 50, 32, 32);
    let outer = Rect::new(20, 220, 48, 32);
    app.fast_debt.push(inner);
    app.fast_debt.push(outer);
    app.forced.push(Update { rect: grid, mode: RefreshMode::Full });
    app.needs_redraw = true;
    let updates = app.frame();
    assert_eq!(
        updates,
        // In whole tiles.
        vec![
            Update { rect: Rect::new(16, 208, 64, 48), mode: RefreshMode::Tidy },
            Update { rect: grid, mode: RefreshMode::Full }
        ]
    );
    assert!(!app.diff.changed(&app.canvas).any());
}

#[test]
fn unchanged_gestures_and_background_wakeups_do_not_draw() {
    let mut app = book_app(false);
    app.frame();
    let p = crate::geom::Point::new(500, 400);
    for g in [Gesture::Down(p), Gesture::Move(p), Gesture::Cancel(p), Gesture::Tap(p)] {
        app.on_gesture(g);
        assert!(!app.needs_redraw);
        assert!(app.frame().is_empty());
    }
    app.on_background();
    assert!(!app.needs_redraw);
    app.with_screen(|_, cx| {
        cx.redraw();
        Action::None
    });
    assert!(app.needs_redraw);
    app.frame();
    app.with_screen(|_, cx| {
        cx.refresh(Rect::new(0, 0, 20, 20), RefreshMode::Ui);
        Action::None
    });
    assert_eq!(app.frame(), vec![Update { rect: Rect::new(0, 0, 20, 20), mode: RefreshMode::Ui }]);
}
#[test]
fn touch_release_cleans_fast_debt_without_a_screen_change() {
    let mut app = book_app(false);
    app.frame();
    let p = crate::geom::Point::new(300, 400);
    let rect = Rect::new(0, 0, 32, 16);
    app.on_gesture(Gesture::Down(p));
    app.fast_debt.push(rect);
    app.on_gesture(Gesture::Move(p));
    assert!(app.frame().is_empty());
    app.on_gesture(Gesture::End(p));
    assert_eq!(app.frame(), vec![Update { rect, mode: RefreshMode::Tidy }]);
    assert!(app.fast_debt.is_empty());
}

/// Where a panel was is tidied up, and all else in that frame with
/// it, so that no refresh waits for another.
#[test]
fn a_closed_panel_is_cleaned_up_and_the_page_beside_it_left_alone() {
    struct Panels {
        open: Vec<(Side, i32)>,
        shade: u8,
        /// Hinted `Fast`.
        dots: Rect,
    }
    impl Screen for Panels {
        fn draw(&mut self, cx: &mut DrawCx) {
            cx.canvas.fill(PAPER);
            cx.fill(Rect::new(0, 0, 600, 16), self.shade);
            cx.hint(self.dots, RefreshMode::Fast);
            for &(side, h) in &self.open {
                let page = cx.bounds();
                SidePanel::new(side, From::Bottom, 200, h, page, cx.theme).draw(cx);
            }
        }
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
    }
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let show = |app: &mut App, open: &[(Side, i32)], shade| {
        app.stack = vec![Box::new(Panels { open: open.to_vec(), shade, dots: Rect::default() })];
        app.needs_redraw = true;
        app.frame()
    };
    let (left, right) = ((Side::Left, 400), (Side::Right, 400));
    let mut app =
        App::new(&info, Theme::for_dpi(150), Box::new(Panels { open: vec![], shade: PAPER, dots: Rect::default() }));
    app.frame();
    let covers = SidePanel::new(Side::Right, From::Bottom, 200, 400, app.canvas.bounds(), &app.theme).covers();

    let opened = show(&mut app, &[left, right], PAPER);
    assert!(opened.iter().all(|u| u.mode == RefreshMode::Ui), "{opened:?}");
    let closed = show(&mut app, &[left], 100);
    let [top, panel] = closed[..] else { panic!("{closed:?}") };
    assert_eq!(top, Update { rect: Rect::new(0, 0, 600, 16), mode: RefreshMode::Tidy }, "the rest of the frame too");
    assert!(panel.mode == RefreshMode::Tidy && panel.rect.contains_rect(&covers), "{panel:?}");
    assert!(covers.x - panel.rect.x < 16, "not the page beside it: {panel:?}");
    // Dots that still move don't use the clean-up up.
    let dots = Rect::new(16, 32, 32, 16);
    app.fast_debt.push(dots);
    app.stack = vec![Box::new(Panels { open: vec![left], shade: 100, dots })];
    app.needs_redraw = true;
    assert_eq!(app.frame(), [Update { rect: dots, mode: RefreshMode::Tidy }]);
    // Nothing is left to clean up, and what stays open isn't.
    let next = show(&mut app, &[left], PAPER);
    assert_eq!(next, [Update { rect: Rect::new(0, 0, 600, 16), mode: RefreshMode::Ui }]);
    // Under a finger only once it lifts.
    let p = Point::new(300, 200);
    app.on_gesture(Gesture::Down(p));
    let held = show(&mut app, &[], PAPER);
    assert!(!held.is_empty() && held.iter().all(|u| u.mode == RefreshMode::Ui), "{held:?}");
    app.on_gesture(Gesture::End(p));
    let lifted = app.frame();
    assert!(matches!(lifted[..], [Update { mode: RefreshMode::Tidy, .. }]), "{lifted:?}");
}

#[test]
fn toasts_invalidate_on_show_dismiss_and_expiry() {
    let mut app = book_app(false);
    app.frame();
    let show = |app: &mut App| {
        app.with_screen(|_, cx| {
            cx.toast("Saved", None);
            Action::None
        });
        assert!(!app.frame().is_empty());
    };
    show(&mut app);
    let p = app.toast_rect.center();
    app.on_gesture(Gesture::Down(p));
    assert!(!app.needs_redraw);
    app.on_gesture(Gesture::Tap(p));
    assert!(app.toast.is_none());
    assert!(!app.frame().is_empty());
    show(&mut app);
    app.on_tick(app.toast.as_ref().unwrap().until.unwrap());
    assert!(app.toast.is_none());
    assert!(!app.frame().is_empty());
}
#[test]
fn stack_changes_invalidate_without_a_screen_request() {
    let mut app = book_app(false);
    app.frame();
    app.with_screen(|_, _| {
        Action::Push(Box::new(TimedScreen {
            ticks: Rc::new(Cell::new(0)),
            backgrounds: Rc::new(Cell::new(0)),
            due: Instant::now() + Duration::from_secs(60),
        }))
    });
    assert!(app.needs_redraw);
    assert!(!app.frame().is_empty());
    app.with_screen(|_, _| Action::Pop);
    assert!(app.needs_redraw);
    assert!(!app.frame().is_empty());
}

/// `screen_flash` flashes the whole screen on every Nth screen change: a
/// push, a pop or a list's page. A screen that paces its own flashes (the
/// reader) counts only for a list's page, and a large flash of its own starts
/// the count over.
#[test]
fn screen_changes_flash_every_screen_flash() {
    struct Paged {
        shade: u8,
        paces: bool,
        page: Rc<Cell<bool>>,
        kept: Rc<Cell<bool>>,
    }
    impl Screen for Paged {
        fn keeps_canvas(&self) -> bool {
            self.kept.get()
        }
        fn draw(&mut self, cx: &mut DrawCx) {
            cx.canvas.fill(self.shade);
        }
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn paces_flashes(&self) -> bool {
            self.paces
        }
        fn take_page_change(&mut self) -> bool {
            self.page.take()
        }
    }
    let mut d = super::drawer_app(false, false);
    let page = Rc::new(Cell::new(false));
    let kept = Rc::new(Cell::new(false));
    let screen = |shade, paces| Box::new(Paged { shade, paces, page: page.clone(), kept: kept.clone() });
    let full = |app: &mut App| app.frame().iter().any(|u| u.mode == RefreshMode::Full && u.rect == app.canvas.bounds());
    let change = |app: &mut App, action: Action| {
        app.apply(action);
        full(app)
    };
    // Off by default.
    assert!(!change(&mut d.app, Action::Push(screen(200, false))));
    assert!(!change(&mut d.app, Action::Pop));

    d.store.update_settings(|s| s.screen_flash = 3).unwrap();
    assert!(!change(&mut d.app, Action::Push(screen(200, false))));
    page.set(true);
    d.app.needs_redraw = true;
    assert!(!full(&mut d.app), "a list's page counts as the second");
    assert!(change(&mut d.app, Action::OpenSettings(None)), "the third flashes; Settings counts like any push");

    // A large flash (library covers) starts the count over.
    assert!(!change(&mut d.app, Action::Push(screen(180, false))));
    assert!(!change(&mut d.app, Action::Pop));
    d.app.forced.push(Update { rect: Rect::new(0, 100, 600, 600), mode: RefreshMode::Clean });
    assert!(!change(&mut d.app, Action::Push(screen(160, false))));
    assert!(!change(&mut d.app, Action::Pop));
    assert!(!change(&mut d.app, Action::Push(screen(140, false))));
    // One that keeps the screen before it for a moment flashes once it shows.
    kept.set(true);
    assert!(!change(&mut d.app, Action::Push(screen(120, false))));
    kept.set(false);
    d.app.needs_redraw = true;
    assert!(full(&mut d.app));

    // The reader paces its own: changes onto it don't count.
    for shade in [100, 90, 80] {
        assert!(!change(&mut d.app, Action::Push(screen(shade, true))));
    }
    // The lists in it do.
    for flashes in [false, false, true] {
        page.set(true);
        d.app.needs_redraw = true;
        assert_eq!(full(&mut d.app), flashes);
    }
}

#[test]
fn dark_refresh_action_queues_platform_update_without_flashing() {
    struct VariantScreen(DarkRefresh);
    impl Screen for VariantScreen {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
            if matches!(g, Gesture::Tap(_)) { Action::DarkRefresh(self.0) } else { Action::None }
        }
    }
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let full = DarkRefresh { full_updates: true, ..DarkRefresh::default() };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(VariantScreen(full)));
    app.frame();

    tap(&mut app, Point::new(100, 100));
    assert_eq!(app.dark_refresh_request(), Some(full));
    assert_eq!(app.dark_refresh_request(), None);
    assert!(app.frame().is_empty(), "nor in light mode");

    app.set_dark(true);
    let driver = DarkRefresh { pictures: crate::platform::DarkPictures::Full, ..full };
    app.stack[0] = Box::new(VariantScreen(driver));
    tap(&mut app, Point::new(100, 100));
    assert_eq!(app.dark_refresh_request(), Some(driver));
    assert!(app.frame().is_empty(), "the next frame takes the new waveforms; nothing flashes");
}

/// A gray page that turns fast on a page key, as the reader does with
/// `Settings::fast_page_turns`.
struct FlipScreen {
    waiting: Rc<Cell<bool>>,
}
impl Screen for FlipScreen {
    fn fills_canvas(&self) -> bool {
        true
    }
    fn paces_flashes(&self) -> bool {
        true
    }
    fn turning(&self) -> bool {
        self.waiting.get()
    }
    fn draw(&mut self, cx: &mut DrawCx) {
        cx.canvas.fill(200);
        cx.fill(Rect::new(0, 0, 40, 40), 90);
    }
    fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
        Action::None
    }
    fn on_key(&mut self, _: KeyAction, cx: &mut EventCx) -> Action {
        cx.refresh(cx.screen, RefreshMode::Fast);
        Action::None
    }
}
fn flip_app() -> (App, Rc<Cell<bool>>) {
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let waiting = Rc::new(Cell::new(false));
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(FlipScreen { waiting: waiting.clone() }));
    app.refresh_all(RefreshMode::Full);
    app.frame();
    (app, waiting)
}
fn flip(app: &mut App) -> Vec<Update> {
    app.on_key(KeyAction::PageNext, KeyFrom::Button);
    app.frame()
}
/// The page's background and text as the canvas has them.
fn grays(app: &App) -> (u8, u8) {
    (app.canvas.raw()[600 * 400], app.canvas.raw()[0])
}

#[test]
fn a_fast_turn_is_cleaned_up_once_after_a_pause_and_a_new_turn_cancels_it() {
    let (mut app, waiting) = flip_app();
    let whole = |mode| vec![Update { rect: Rect::new(0, 0, 600, 800), mode }];
    assert_eq!(app.deadline(), None);
    // Quick turns: black and white, one refresh each, no clean-up between.
    for _ in 0..3 {
        assert_eq!(flip(&mut app), whole(RefreshMode::Fast));
        assert_eq!(grays(&app), (255, 0));
        app.on_tick(Instant::now());
        assert!(app.frame().is_empty());
    }
    let first = app.deadline().unwrap();
    std::thread::sleep(Duration::from_millis(2));
    flip(&mut app);
    let due = app.deadline().unwrap();
    assert!(due > first, "a new turn starts the pause over");
    app.on_tick(first);
    assert!(app.frame().is_empty());
    // A finger down or a page on its way holds it back, without a timer.
    let p = crate::geom::Point::new(300, 400);
    app.on_gesture(Gesture::Down(p));
    assert_eq!(app.deadline(), None);
    app.on_tick(due);
    assert!(app.frame().is_empty());
    app.on_gesture(Gesture::Cancel(p));
    waiting.set(true);
    assert_eq!(app.deadline(), None);
    app.on_tick(due);
    assert!(app.frame().is_empty());
    waiting.set(false);
    // The pause: one clean refresh with the grays, then nothing more to do.
    app.on_tick(due);
    assert_eq!(app.frame(), whole(RefreshMode::Page));
    assert_eq!(grays(&app), (200, 90));
    assert_eq!(app.deadline(), None);
    app.on_tick(due + Duration::from_secs(60));
    assert!(app.frame().is_empty());
}

#[test]
fn other_frames_pay_for_a_fast_turns_clean_up() {
    let page = Update { rect: Rect::new(0, 0, 600, 800), mode: RefreshMode::Page };
    let local = Update { rect: Rect::new(40, 80, 200, 160), mode: RefreshMode::Full };
    let full = Update { mode: RefreshMode::Full, ..page };
    // What comes after the turn, and what it sends.
    type Case = (fn(&mut App), Vec<Update>);
    let cases: [Case; 4] = [
        (|app| app.needs_redraw = true, vec![page]),
        (|app| app.toast = Some(Toast::new("Saved", None, Instant::now())), vec![page]),
        (
            |app| app.forced.push(Update { rect: Rect::new(40, 80, 200, 160), mode: RefreshMode::Full }),
            vec![page, local],
        ),
        (|app| app.refresh_all(RefreshMode::Full), vec![full]),
    ];
    for (i, (then, sent)) in cases.into_iter().enumerate() {
        let (mut app, _) = flip_app();
        flip(&mut app);
        then(&mut app);
        app.needs_redraw = true;
        assert_eq!(app.frame(), sent, "case {i}");
        assert_eq!(grays(&app), (200, 90), "case {i}");
        assert_eq!(app.turn_debt, None, "case {i}");
    }
    // A turn takes over the clean-up of a pressed control.
    let (mut app, _) = flip_app();
    app.fast_debt.push(Rect::new(0, 0, 32, 32));
    assert_eq!(flip(&mut app), vec![Update { mode: RefreshMode::Fast, ..page }]);
    assert!(app.fast_debt.is_empty());
    // And that of the light's pop-up, which goes as the page turns.
    let (mut app, _) = flip_app();
    app.forced.push(Update { rect: Rect::new(400, 200, 150, 400), mode: RefreshMode::Page });
    assert_eq!(flip(&mut app), vec![Update { mode: RefreshMode::Fast, ..page }]);
    // Sleep: the canvas a transparent sleep picture shows has its grays, and
    // nothing is left to wake for.
    app.on_sleep();
    assert_eq!(grays(&app), (200, 90));
    assert_eq!((app.turn_debt, app.deadline()), (None, None));
}

#[test]
fn a_fast_turn_under_an_overlay_beside_a_flash_or_in_dark_mode_comes_in_clean() {
    let whole = |mode| Update { rect: Rect::new(0, 0, 600, 800), mode };
    type Case = (fn(&mut App), RefreshMode);
    let cases: [Case; 3] = [
        (|app| app.show_exit_prompt(false), RefreshMode::Page),
        (|app| app.forced.push(Update { rect: app.canvas.bounds(), mode: RefreshMode::Full }), RefreshMode::Full),
        (|app| app.canvas.set_dark(true), RefreshMode::Page),
    ];
    for (i, (before, mode)) in cases.into_iter().enumerate() {
        let (mut app, _) = flip_app();
        before(&mut app);
        app.forced.push(whole(RefreshMode::Fast));
        app.needs_redraw = true;
        assert_eq!(app.frame(), vec![whole(mode)], "case {i}");
        assert_eq!(app.turn_debt, None, "case {i}");
    }
}
