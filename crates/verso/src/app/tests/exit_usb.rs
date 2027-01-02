//! Exit and SSH dialogs, USB mode, and the device buttons.

use super::*;

/// The middle of the exit question's answers, once it is drawn.
fn exit_answers(app: &mut App) -> Vec<crate::geom::Point> {
    app.needs_redraw = true;
    app.frame();
    app.exit_prompt.as_ref().expect("asks").answers().iter().map(|tile| tile.rect().center()).collect()
}

fn usb_answers(app: &mut App) -> Vec<crate::geom::Point> {
    app.needs_redraw = true;
    app.frame();
    app.usb_prompt.as_ref().expect("asks").answers().iter().map(|tile| tile.rect().center()).collect()
}

#[test]
fn failed_exit_keeps_the_app_and_error_visible_for_retry() {
    struct FailsOnce(bool);
    impl Screen for FailsOnce {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn on_quit(&mut self) -> anyhow::Result<()> {
            anyhow::ensure!(std::mem::replace(&mut self.0, true), "Couldn't save your place");
            Ok(())
        }
    }
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(FailsOnce(false)));
    app.frame();
    app.exit = true;
    assert!(!app.on_quit());
    assert!(!app.wants_exit());
    assert!(app.toast.is_some());
    assert!(!app.frame().is_empty());
    assert!(app.on_quit());
}
#[test]
fn refused_exit_from_pending_work_does_not_loop_without_input() {
    struct Leaving(bool);
    impl Screen for Leaving {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn has_pending_work(&self) -> bool {
            self.0
        }
        fn run_pending_work(&mut self, _: &mut EventCx) -> Action {
            Action::ExitWith(86)
        }
        fn exit_refused(&mut self) {
            self.0 = false;
        }
        fn on_quit(&mut self) -> anyhow::Result<()> {
            anyhow::bail!("Couldn't save your place")
        }
    }
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(Leaving(true)));
    app.frame();
    assert!(app.has_pending_work());
    app.run_pending_work();
    assert!(app.wants_exit());
    assert!(!app.on_quit());
    assert!(!app.wants_exit() && !app.has_pending_work(), "the main loop reaches next_event again");
    assert_eq!(app.exit_code(), 0, "no stale launcher code");
}

/// General's Exit row does what the quick settings tile does: it leaves at
/// once, or asks the same question first.
#[test]
fn the_exit_row_in_settings_asks_as_the_tile_does() {
    use crate::screens::settings::{PageId, control};
    use crate::screens::top_drawer::{Tile, tests::FakeNet};
    let asked = |by_row: bool, confirm_exit: bool, ssh: bool| {
        let mut d = drawer_app(true, true);
        d.app.services.as_mut().unwrap().net = std::sync::Arc::new(FakeNet::new(false, ssh));
        d.store.update_settings(|s| (s.confirm_exit, s.drawer_tiles) = (confirm_exit, vec![Tile::Exit])).unwrap();
        let at = if by_row {
            d.app.open_settings(Some(PageId::General.into()));
            d.app.frame();
            control(&d.app.theme, d.app.canvas.bounds(), &d.store, PageId::General, "exit").center()
        } else {
            tap(&mut d.app, Point::new(300, 600));
            super::drawer::tests::tile(&d.app, Tile::Exit)
        };
        tap(&mut d.app, at);
        (d.app.wants_exit(), d.app.exit_prompt.as_ref().map(|prompt| prompt.ssh))
    };
    for (confirm, ssh, expected) in
        [(false, true, (true, None)), (true, true, (false, Some(true))), (true, false, (false, Some(false)))]
    {
        for by_row in [false, true] {
            assert_eq!(asked(by_row, confirm, ssh), expected, "row: {by_row}, asks: {confirm}, SSH: {ssh}");
        }
    }
}

#[test]
fn ssh_exit_dialog_captures_input_and_dismissal_cancels_exit() {
    let mut app = book_app(false);
    app.frame();
    app.show_exit_prompt(true);
    assert!(!app.wants_exit());
    assert!(!app.frame().is_empty());
    // Background work and persistence keep running under the modal.
    app.on_background();
    app.after_present();
    assert!(app.on_text_input(&TextInput::Insert("q".into())));
    assert!(!app.wants_exit());
    // Stay, a tap outside, and Escape each keep Verso open.
    let stay = exit_answers(&mut app)[2];
    for p in [stay, crate::geom::Point::new(300, 100)] {
        tap(&mut app, p);
        assert!(app.exit_prompt.is_none());
        assert!(!app.wants_exit());
        app.show_exit_prompt(true);
        app.answer_frame();
    }
    // Sleep leaves the question open, and it is there again on wake.
    app.on_sleep();
    app.on_wake();
    assert!(app.exit_prompt.is_some());
    assert!(app.on_text_input(&TextInput::Dismiss));
    assert!(app.exit_prompt.is_none());
    assert!(!app.wants_exit());
    app.show_exit_prompt(true);
    let exit = exit_answers(&mut app)[1];
    tap(&mut app, exit);
    assert!(app.wants_exit());
    assert!(!app.stop_ssh_on_exit);
    assert!(app.on_quit());
}

#[test]
fn stop_ssh_exit_saves_first_and_keeps_the_dialog_on_save_failure() {
    struct SavesOnce(bool);
    impl Screen for SavesOnce {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn on_quit(&mut self) -> anyhow::Result<()> {
            anyhow::ensure!(std::mem::replace(&mut self.0, true), "Couldn't save your place");
            Ok(())
        }
    }
    let mut app = book_app(false);
    app.stack = vec![Box::new(SavesOnce(false))];
    app.show_exit_prompt(true);
    let stop = exit_answers(&mut app)[0];
    tap(&mut app, stop);
    assert!(app.wants_exit() && app.stop_ssh_on_exit);
    assert!(!app.frame().is_empty(), "show Turning SSH off before the save and stop");
    assert!(!app.on_quit());
    assert!(!app.wants_exit() && !app.stop_ssh_on_exit);
    assert!(app.exit_prompt.is_some());
    // Retrying the same choice is enabled after a failed save.
    app.answer_frame();
    tap(&mut app, stop);
    assert!(app.wants_exit() && app.stop_ssh_on_exit);
    assert!(app.on_quit());
    assert!(!app.stop_ssh_on_exit);
}
#[test]
fn usb_controls_keep_immediate_press_and_cancel_feedback() {
    let mut app = book_app(false);
    app.frame();
    app.on_usb(true);
    app.frame();
    let p = usb_answers(&mut app)[1];
    app.on_gesture(Gesture::Down(p));
    assert!(app.frame().iter().any(|u| u.mode == RefreshMode::Fast));
    app.on_gesture(Gesture::Cancel(p));
    assert!(app.frame().iter().any(|u| u.mode == RefreshMode::Tidy));
    assert!(app.usb_prompt.is_some());
    app.on_gesture(Gesture::Down(p));
    app.frame();
    app.on_gesture(Gesture::Tap(p));
    assert!(!app.frame().is_empty());
    assert!(app.usb_prompt.is_none());
}
#[test]
fn usb_is_modal_but_keeps_worker_results_and_saves_running() {
    let touches = Rc::new(Cell::new(0));
    let backgrounds = Rc::new(Cell::new(0));
    let saves = Rc::new(Cell::new(0));
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let mut app = App::new(
        &info,
        Theme::for_dpi(150),
        Box::new(BookScreen {
            touches: touches.clone(),
            backgrounds: backgrounds.clone(),
            saves: saves.clone(),
            cover: false,
        }),
    );
    app.on_usb(true);
    app.on_background();
    app.frame();
    app.after_present();
    assert_eq!(backgrounds.get(), 1);
    assert_eq!(saves.get(), 1);
    let p = crate::geom::Point::new(300, 400);
    app.on_gesture(Gesture::Down(p));
    app.on_gesture(Gesture::Tap(p)); // outside the question: dismiss, no page turn
    assert_eq!(touches.get(), 0);
    assert!(app.usb_prompt.is_none());
    app.on_usb(true); // duplicates must not reopen a dismissed prompt
    assert!(app.usb_prompt.is_none());
    app.on_usb(false);
    app.on_sleep();
    app.on_usb(true);
    assert!(app.frame().is_empty());
    app.on_wake();
    assert!(app.usb_prompt.is_some());
    app.on_usb(false);
    assert!(app.usb_prompt.is_none());
    app.on_usb(true);
    let exit = usb_answers(&mut app)[0];
    app.on_gesture(Gesture::Down(exit));
    app.on_gesture(Gesture::Tap(exit));
    assert!(app.wants_exit());
    assert_eq!(touches.get(), 0);
}

#[test]
fn swapping_turns_the_buttons_only_double_taps_need_their_setting() -> anyhow::Result<()> {
    use KeyAction::{PageNext, PagePrev};
    struct Keys(Rc<std::cell::RefCell<Vec<KeyAction>>>);
    impl Screen for Keys {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn on_key(&mut self, key: KeyAction, _: &mut EventCx) -> Action {
            self.0.borrow_mut().push(key);
            Action::None
        }
    }
    let mut d = drawer_app(false, false);
    let keys = Rc::new(std::cell::RefCell::new(Vec::new()));
    d.app.push_screen(Box::new(Keys(keys.clone())));
    for on in [false, true] {
        let settings = crate::store::Settings { swap_page_buttons: on, double_tap_turn: on, ..d.store.settings() };
        d.store.save_settings(&settings)?;
        d.app.on_key(PageNext, KeyFrom::Button);
        d.app.on_key(PageNext, KeyFrom::Remote);
        d.app.on_key(PageNext, KeyFrom::FrameTap);
    }
    // Off: the double-tap is dropped. On: it goes forward, never swapped.
    assert_eq!(*keys.borrow(), [PageNext, PageNext, PagePrev, PageNext, PageNext]);
    Ok(())
}

#[test]
fn passcode_exit_flushes_every_screen_and_keeps_exit_code_on_save_error() {
    use std::cell::Cell;
    struct ScreenStub {
        fail: bool,
        quit_calls: Rc<Cell<usize>>,
    }
    impl Screen for ScreenStub {
        fn draw(&mut self, _: &mut DrawCx) {}
        fn on_gesture(&mut self, _: Gesture, _: &mut EventCx) -> Action {
            Action::None
        }
        fn on_quit(&mut self) -> anyhow::Result<()> {
            self.quit_calls.set(self.quit_calls.get() + 1);
            anyhow::ensure!(!self.fail, "disk full");
            Ok(())
        }
    }
    let info =
        DeviceInfo { name: "test".into(), width: 600, height: 800, dpi: 150, color: crate::gfx::ColorMode::Gray8 };
    let calls = Rc::new(Cell::new(0));
    let mut app = App::new(&info, Theme::for_dpi(150), Box::new(ScreenStub { fail: true, quit_calls: calls.clone() }));
    app.push_screen(Box::new(ScreenStub { fail: false, quit_calls: calls.clone() }));
    app.on_sleep();
    app.on_passcode_exit(verso_update::launcher::EXIT_PASSCODE);
    assert_eq!(calls.get(), 2);
    assert!(app.wants_exit());
    assert_eq!(app.exit_code(), verso_update::launcher::EXIT_PASSCODE);
}
