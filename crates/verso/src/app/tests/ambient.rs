//! Auto brightness in the app: the level the Kindle picked moves the app's
//! light and an open drawer's column, and is never written back; samples
//! while asleep, off, or without a frontlight do nothing; steps leave auto
//! on, one of the brightness giving the Kindle its level.

use super::*;
use crate::app::drawer::tests::light_buttons;
use crate::platform::ambient::Sample;
use crate::platform::{Frontlight, StartupLight};
use crate::ui::widgets::LightPart;

fn at(level: u8) -> Sample {
    Sample { level, lux: Some(50), auto: Some(true) }
}

fn ambient_app() -> crate::app::drawer::tests::DrawerApp {
    let mut d = drawer_app(true, true);
    d.app.set_initial_frontlight(StartupLight {
        light: Some(Frontlight { brightness: 12, warmth: Some(4) }),
        sensor: true,
    });
    d.app.set_auto_brightness(true);
    d
}

/// The brightness an open drawer shows, and the word Auto.
fn brightness(app: &App) -> (i32, Option<bool>) {
    let column = app.drawer.as_ref().unwrap().columns()[0].expect("a light");
    (column.value, column.auto)
}

/// Lets the time after a step pass in which samples are skipped.
fn settle(d: &mut crate::app::drawer::tests::DrawerApp) {
    let (_, last) = d.app.auto_stepped.as_mut().expect("a step with auto on");
    *last -= AUTO_STEP_SETTLE;
}

#[test]
fn the_kindles_level_is_taken_in_with_warmth_unchanged_and_never_written_back() {
    let mut d = ambient_app();
    d.app.on_auto_light(at(8));
    assert_eq!(d.app.frontlight, Some(Frontlight { brightness: 8, warmth: Some(4) }));
    assert_eq!(d.app.light_request(), None, "a write would compete with powerd");
}

#[test]
fn a_level_moves_an_open_drawers_column_and_refreshes_only_there() {
    let mut d = ambient_app();
    tap(&mut d.app, Point::new(300, 600));
    d.app.frame();
    let column = d.app.drawer.as_ref().unwrap().columns()[0].unwrap().rect();
    assert_eq!(brightness(&d.app), (12, Some(true)));
    d.app.on_auto_light(at(8));
    assert!(d.app.needs_redraw);
    let updates = d.app.frame();
    assert_eq!(brightness(&d.app), (8, Some(true)));
    // The frame diff refreshes what moved (the bar and the number) with Ui,
    // in tiles at the column.
    assert!(!updates.is_empty());
    for u in &updates {
        assert_eq!(u.mode, RefreshMode::Ui, "{updates:?}");
        assert!(u.rect.intersect(&column).is_some() && u.rect.h < column.h, "at {column:?}: {updates:?}");
    }
}

#[test]
fn levels_asleep_off_or_without_a_frontlight_do_nothing() {
    let twelve = Some(Frontlight { brightness: 12, warmth: Some(4) });
    let mut d = ambient_app();
    d.app.set_auto_brightness(false);
    d.app.on_auto_light(at(8));
    assert_eq!(d.app.frontlight, twelve, "off");

    let mut d = ambient_app();
    d.app.on_sleep();
    d.app.on_auto_light(at(8));
    assert_eq!(d.app.frontlight, twelve, "asleep: a queued sample is dropped");
    d.app.on_wake();
    d.app.on_auto_light(at(8));
    assert_eq!(d.app.frontlight, Some(Frontlight { brightness: 8, warmth: Some(4) }));

    let mut d = drawer_app(true, true);
    d.app.set_auto_brightness(true);
    d.app.on_auto_light(at(8));
    assert_eq!(d.app.frontlight, None, "no frontlight reading yet");
}

#[test]
fn steps_leave_auto_on_and_give_the_kindle_its_level() {
    let mut d = ambient_app();
    let store = d.store.clone();
    store.update_settings(|s| s.auto_brightness = true).unwrap();
    tap(&mut d.app, Point::new(300, 600));
    d.app.on_auto_light(at(8));
    let [[more, ..], [warmer, ..]] = light_buttons(&d.app);
    tap(&mut d.app, warmer);
    let warmed = Some(Frontlight { brightness: 8, warmth: Some(5) });
    assert_eq!(d.app.frontlight, warmed, "warmth steps with the brightness the Kindle chose");
    assert_eq!(d.app.auto_level_request(), None, "which isn't written");
    tap(&mut d.app, more);
    assert_eq!(d.app.auto_level_request(), Some(9), "a level for the Kindle to work from");
    assert!(d.app.auto_brightness() && store.settings().auto_brightness);
    assert_eq!(d.app.auto_brightness_request(), None);

    // Just after a step a sample may be from before it.
    let stepped = d.app.frontlight;
    d.app.on_auto_light(at(3));
    assert_eq!(d.app.frontlight, stepped);
    settle(&mut d);
    d.app.on_auto_light(at(3));
    assert_eq!(d.app.frontlight.map(|l| l.brightness), Some(3));
    d.app.frame();
    assert_eq!(brightness(&d.app), (3, Some(true)), "and the drawer follows");
}

#[test]
fn the_word_auto_saves_and_requests_the_platform() {
    let mut d = ambient_app();
    let store = d.store.clone();
    d.app.set_auto_brightness(false);
    store.update_settings(|s| s.auto_brightness = false).unwrap();
    tap(&mut d.app, Point::new(300, 600));
    let [[more, auto, _], _] = light_buttons(&d.app);
    let tap_drawn = |app: &mut App, p| {
        tap(app, p);
        app.frame();
    };
    d.app.frame();
    assert_eq!(brightness(&d.app), (12, Some(false)));
    // On: saved and the platform told.
    tap_drawn(&mut d.app, auto);
    assert!(d.app.auto_brightness() && store.settings().auto_brightness, "saved on");
    assert_eq!(d.app.auto_brightness_request(), Some(true), "the platform is told");
    assert_eq!(brightness(&d.app), (12, Some(true)));
    d.app.on_auto_light(at(8));
    // Off: the same, and the drawer stays open.
    tap_drawn(&mut d.app, auto);
    assert!(!d.app.auto_brightness() && !store.settings().auto_brightness, "saved off");
    assert_eq!(d.app.auto_brightness_request(), Some(false));
    assert_eq!(brightness(&d.app), (8, Some(false)));
    // The light moved after the last sample: its last level still lands, once.
    d.app.on_light_level(10);
    d.app.frame();
    assert_eq!(brightness(&d.app), (10, Some(false)));
    d.app.on_light_level(11);
    assert_eq!(d.app.frontlight.map(|l| l.brightness), Some(10));
    // Off again, then a step before the level arrives: the step's own stays.
    tap_drawn(&mut d.app, auto);
    tap_drawn(&mut d.app, auto);
    assert!(!d.app.auto_brightness());
    tap_drawn(&mut d.app, more);
    assert_eq!(d.app.auto_level_request(), None, "auto is off: an ordinary level");
    d.app.on_light_level(8);
    assert_eq!(d.app.frontlight.map(|l| l.brightness), Some(11));
}

#[test]
fn a_kindle_that_refuses_auto_brightness_turns_the_word_off_with_a_message() {
    let mut d = ambient_app();
    d.store.update_settings(|s| s.auto_brightness = true).unwrap();
    tap(&mut d.app, Point::new(300, 600));
    d.app.on_auto_brightness_refused();
    d.app.frame();
    assert_eq!(brightness(&d.app).1, Some(false));
    assert!(!d.store.settings().auto_brightness, "saved off");
    assert_eq!(d.app.auto_brightness_request(), Some(false));
    assert!(d.app.toast.is_some());
}

#[test]
fn a_drawer_opened_before_the_startup_reading_gets_the_light_and_the_apps_auto() {
    // Auto on in the app but not in the saved settings (as after a failed
    // save): the word shows what the app does.
    let mut d = drawer_app(true, true);
    d.app.set_auto_brightness(true);
    tap(&mut d.app, Point::new(300, 600));
    d.app.frame();
    assert!(d.app.drawer.as_ref().unwrap().columns()[0].is_none(), "no probe yet");
    d.app.set_initial_frontlight(StartupLight {
        light: Some(Frontlight { brightness: 12, warmth: Some(4) }),
        sensor: true,
    });
    d.app.frame();
    assert_eq!(brightness(&d.app), (12, Some(true)));
}

/// A screen with the light's levels on it, as the Reader Menu has: a tap in
/// the top half is `+`, one in the bottom half the word Auto.
struct Levels {
    shown: Rc<Cell<bool>>,
    drawn: Rc<Cell<Option<crate::ui::widget::LightState>>>,
    sliding: bool,
}
impl Screen for Levels {
    fn draw(&mut self, cx: &mut DrawCx) {
        self.drawn.set(cx.light);
    }
    fn shows_light(&self) -> bool {
        self.shown.get()
    }
    fn sliding_light(&self) -> bool {
        self.sliding
    }
    fn on_gesture(&mut self, g: Gesture, _: &mut EventCx) -> Action {
        self.sliding = !g.ends_touch();
        match g {
            Gesture::Tap(p) if p.y < 400 => Action::StepLight(LightStep::Brightness(Step::More)),
            Gesture::Move(p) => Action::SlideLight { part: LightPart::Warmth, by: p.y, lifted: false },
            Gesture::End(p) => Action::SlideLight { part: LightPart::Warmth, by: p.y, lifted: true },
            Gesture::Tap(_) => Action::AutoBrightness(!self.drawn.get().unwrap().auto.unwrap()),
            _ => Action::None,
        }
    }
}

#[test]
fn a_screen_with_the_levels_steps_them_follows_the_kindle_and_saves_once_closed() {
    let mut d = ambient_app();
    let services = d.app.services.as_mut().unwrap();
    services.store = services.store.clone().with_keeps_light(true);
    let (shown, drawn) = (Rc::new(Cell::new(true)), Rc::new(Cell::new(None)));
    d.app.push_screen(Box::new(Levels { shown: shown.clone(), drawn: drawn.clone(), sliding: false }));
    let level = |app: &mut App| {
        app.frame();
        drawn.get().unwrap().light.brightness
    };
    assert_eq!(level(&mut d.app), 12);
    assert!(d.app.auto_light_shown(), "the platform follows the level closely");
    tap(&mut d.app, Point::new(300, 100));
    assert_eq!(level(&mut d.app), 13);
    assert_eq!(d.app.light_request().map(|l| (l.brightness, l.warmth)), Some((13, Some(4))));
    assert_eq!(d.app.auto_level_request(), Some(13), "a level for the Kindle to work from");
    assert!(d.app.auto_brightness(), "which leaves auto on");

    settle(&mut d);
    d.app.on_auto_light(at(8));
    assert!(d.app.needs_redraw);
    assert_eq!(level(&mut d.app), 8);
    assert_eq!(d.app.light_request(), None);

    tap(&mut d.app, Point::new(300, 700));
    d.app.frame();
    assert_eq!(drawn.get().unwrap().auto, Some(false));
    assert!(!d.store.settings().auto_brightness && !d.app.auto_brightness());

    // Up to the top step and no further; saved when the levels go.
    for _ in 0..30 {
        tap(&mut d.app, Point::new(300, 100));
    }
    assert_eq!(level(&mut d.app), 24);
    assert_eq!(d.store.settings().light, None, "not on every step");
    shown.set(false);
    tap(&mut d.app, Point::new(300, 700));
    d.app.frame();
    assert_eq!(d.store.settings().light.map(|l| l.brightness), Some(24));
}

#[test]
fn a_slide_moves_a_level_as_far_as_it_goes_and_saves_as_the_finger_lifts() {
    let mut d = ambient_app();
    let services = d.app.services.as_mut().unwrap();
    services.store = services.store.clone().with_keeps_light(true);
    d.app.push_screen(Box::new(Levels { shown: Rc::new(Cell::new(true)), drawn: Rc::default(), sliding: false }));
    let mut slide = |g| {
        d.app.on_gesture(g);
        d.app.frame();
        (d.app.light_request().and_then(|l| l.warmth), d.store.settings().light.and_then(|l| l.warmth))
    };
    slide(Gesture::Down(Point::new(5, 5)));
    let by = |y| Point::new(5, y);
    assert_eq!(slide(Gesture::Move(by(3))), (Some(7), None));
    assert_eq!(slide(Gesture::Move(by(90))), (Some(24), None), "no further than the top");
    assert_eq!(slide(Gesture::Move(by(-1))), (Some(23), None), "and back from there at once");
    assert_eq!(slide(Gesture::End(by(0))), (None, Some(23)));
}

#[test]
fn the_kindles_level_waits_while_a_finger_slides_the_light() {
    let mut d = ambient_app();
    d.app.push_screen(Box::new(Levels { shown: Rc::new(Cell::new(true)), drawn: Rc::default(), sliding: false }));
    let level = |app: &App| app.frontlight.map(|l| l.brightness);
    // Held still: no step just before that would skip the sample.
    d.app.on_gesture(Gesture::Down(Point::new(5, 5)));
    d.app.on_auto_light(at(8));
    assert_eq!(level(&d.app), Some(12));
    d.app.on_gesture(Gesture::End(Point::new(5, 0)));
    d.app.on_auto_light(at(8));
    assert_eq!(level(&d.app), Some(8), "the next one after it lifts");
}
