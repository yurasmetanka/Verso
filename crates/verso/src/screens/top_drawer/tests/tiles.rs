//! Tiles: which show, their states and actions, the rotation panel,
//! closing, the light and drawing.

use super::*;
use crate::screens::settings::PageId;
use crate::ui::press::Target;
use crate::ui::theme::{INK_FILL, PAPER};
use crate::ui::widgets::stepper::Step;

#[test]
fn saved_tiles_show_in_their_order_and_ask_for_their_actions() {
    let (t, mut d) = drawer(net(Some(true), false));
    d.chosen = vec![Tile::Report, Tile::Bluetooth, Tile::Sleep, Tile::Wifi, Tile::Exit, Tile::Settings];
    d.place(&t);
    // No Bluetooth reading: its tile stays out.
    assert_eq!(d.tile_kinds(), [Tile::Report, Tile::Sleep, Tile::Wifi, Tile::Exit, Tile::Settings]);
    assert_eq!(d.tiles.len(), 5);
    let (report, sleep) = (tile_at(&d, Tile::Report), tile_at(&d, Tile::Sleep));
    assert!(report.y == sleep.y && report.x < sleep.x, "in reading order");
    assert_eq!(tap_tile(&mut d, Tile::Sleep), Some(DrawerEvent::Sleep));
    assert_eq!(tap_tile(&mut d, Tile::Exit), Some(DrawerEvent::Exit));
    assert_eq!(tap_tile(&mut d, Tile::Report), Some(DrawerEvent::Report));
    let mut canvas = Canvas::new(1272, 1696);
    let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
    d.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints));
    // Every tile, Bluetooth and Sync found: past the cap, the last ones
    // before Settings give way.
    d.chosen = crate::store::fix_drawer_tiles(Tile::ALL);
    d.sync = true;
    d.set_net(&t, NetState { bluetooth: Some(false), ..net(Some(true), false) }, Instant::now());
    let kinds = d.tile_kinds();
    assert_eq!(kinds.len(), MAX_DRAWER_TILES);
    let last = MAX_DRAWER_TILES - 1;
    assert_eq!(
        (kinds[0], kinds[1], kinds[last - 1], kinds[last]),
        (Tile::Wifi, Tile::Bluetooth, Tile::Calibre, Tile::Settings)
    );
    assert!(!kinds.contains(&Tile::Sleep) && !kinds.contains(&Tile::About), "the last before Settings give way");
    assert_eq!(d.tiles.len(), MAX_DRAWER_TILES);
}

#[test]
fn ssh_tile_is_always_shown_and_stays_when_the_server_stops() {
    let (t, mut d) = drawer(net(Some(true), false));
    assert_eq!(
        d.tile_kinds(),
        [Tile::Wifi, Tile::Ssh, Tile::DarkMode, Tile::Orientation, Tile::Refresh, Tile::Transfer, Tile::Settings]
    );
    let height = d.rect().h;
    d.set_net(&t, net(Some(true), true), Instant::now());
    assert_eq!(d.tile_kinds().len(), 7);
    assert_eq!(d.rect().h, height);
    d.set_net(&t, net(Some(true), false), Instant::now());
    assert_eq!(d.tile_kinds().len(), 7);
}

#[test]
fn device_only_tiles_appear_only_on_devices_with_them() {
    let (t, mut d) = drawer(net(Some(true), false));
    assert!(!d.tile_kinds().contains(&Tile::Bluetooth));
    d.set_net(&t, NetState { bluetooth: Some(false), ..net(Some(true), false) }, Instant::now());
    assert_eq!(d.tile_kinds()[..3], [Tile::Wifi, Tile::Bluetooth, Tile::Ssh]);
    assert_eq!(d.tiles.len(), 8);
    assert_eq!(tap_tile(&mut d, Tile::Bluetooth), Some(DrawerEvent::Bluetooth(true)));
    let pending = NetState { bluetooth: Some(false), bluetooth_pending: Some(true), ..net(Some(true), false) };
    d.set_net(&t, pending, Instant::now());
    assert_eq!(d.tile_state(Tile::Bluetooth), TileState::Pending);
    assert_eq!(tap_tile(&mut d, Tile::Bluetooth), None, "turning on ignores taps");
    let pending = NetState { bluetooth: Some(true), bluetooth_pending: Some(false), ..net(Some(true), false) };
    d.set_net(&t, pending, Instant::now());
    assert_eq!(d.tile_state(Tile::Bluetooth), TileState::Off, "turning off shows as off at once");
    assert_eq!(tap_tile(&mut d, Tile::Bluetooth), Some(DrawerEvent::Bluetooth(true)));
    // Page turn animation: saved, but shown only where the display can.
    d.chosen = vec![Tile::Wifi, Tile::PageAnimation, Tile::Settings];
    d.place(&t);
    assert_eq!(d.tile_kinds(), [Tile::Wifi, Tile::Settings]);
    let mut d = d.with_page_animation(&t, Some(false));
    assert_eq!(d.tile_kinds(), [Tile::Wifi, Tile::PageAnimation, Tile::Settings]);
    assert_eq!(d.tile_state(Tile::PageAnimation), TileState::Off);
    assert_eq!(tap_tile(&mut d, Tile::PageAnimation), Some(DrawerEvent::PageAnimation(true)));
    assert_eq!(d.tile_state(Tile::PageAnimation), TileState::On, "switches at once");
    d.set_page_animation(false);
    assert_eq!(d.tile_state(Tile::PageAnimation), TileState::Off, "back after a failed save");
    // Swap page buttons: only with page buttons.
    d.chosen = vec![Tile::SwapPageButtons, Tile::Settings];
    d.place(&t);
    assert_eq!(d.tile_kinds(), [Tile::Settings]);
    let mut d = d.with_swap_page_buttons(&t, Some(false));
    assert_eq!(d.tile_state(Tile::SwapPageButtons), TileState::Off);
    assert_eq!(tap_tile(&mut d, Tile::SwapPageButtons), Some(DrawerEvent::SwapPageButtons(true)));
    assert_eq!(d.tile_state(Tile::SwapPageButtons), TileState::On);
    // Swipe flash: only where the display can. Deep black: not on a color screen.
    d.chosen = vec![Tile::SwipeFlashes, Tile::DeepBlacks, Tile::Settings];
    d.place(&t);
    assert_eq!(d.tile_kinds(), [Tile::Settings]);
    let mut d = d.with_swipe_flashes(&t, Some(false)).with_deep_blacks(&t, Some(true));
    assert_eq!(d.tile_kinds(), [Tile::SwipeFlashes, Tile::DeepBlacks, Tile::Settings]);
    assert_eq!(tap_tile(&mut d, Tile::DeepBlacks), Some(DrawerEvent::DeepBlacks(false)));
    assert_eq!(tap_tile(&mut d, Tile::SwipeFlashes), Some(DrawerEvent::SwipeFlashes(true)));
    let states = [Tile::SwipeFlashes, Tile::DeepBlacks].map(|k| d.tile_state(k));
    assert_eq!(states, [TileState::On, TileState::Off]);
}

#[test]
fn orientation_tile_opens_the_rotation_panel_whose_sides_turn_the_screen() {
    let (t, mut d) = drawer(net(Some(true), false));
    let tiles = d.rect();
    assert_eq!(tap_tile(&mut d, Tile::Orientation), None, "opens the panel, no event");
    let left = d.rotation_side(Orientation::Landscape).expect("panel open");
    assert!(left.w >= t.target && left.h >= t.target);
    assert_eq!(d.rect(), tiles, "in the tiles' place, as high as it was");
    // Tiles don't take taps under the panel; back returns to them.
    let back = d.rotation_back().unwrap();
    assert_eq!(tap(&mut d, back.center()), None);
    assert_eq!(d.rotation_side(Orientation::Landscape), None);
    assert_eq!(tap_tile(&mut d, Tile::Orientation), None);
    assert_eq!(tap(&mut d, left.center()), Some(DrawerEvent::Orientation(Orientation::Landscape)));
    // The side that is up is black, but none while it turns by itself.
    let up = |d: &mut TopDrawer| {
        d.mark_states();
        let sides = &d.rotation.as_ref().unwrap().sides;
        sides.iter().filter(|(_, tile)| tile.on).map(|(side, _)| *side).collect::<Vec<_>>()
    };
    assert_eq!(up(&mut d), [Orientation::Portrait]);
    d.auto_rotate = Some(AutoRotate::Off);
    d.orientation = Orientation::LandscapeFlipped;
    assert_eq!(up(&mut d), [Orientation::LandscapeFlipped]);
    d.auto_rotate = Some(AutoRotate::All);
    assert_eq!(up(&mut d), []);
}

#[test]
fn tiles_ask_for_their_actions_and_pending_tiles_ignore_taps() {
    let (t, mut d) = drawer(net(Some(false), false));
    assert_eq!(tap_tile(&mut d, Tile::Wifi), Some(DrawerEvent::Wifi(true)));
    assert_eq!(tap_tile(&mut d, Tile::Ssh), Some(DrawerEvent::Ssh(true)));
    assert_eq!(tap_tile(&mut d, Tile::DarkMode), Some(DrawerEvent::DarkMode(true)));
    d.dark = true;
    assert_eq!(tap_tile(&mut d, Tile::DarkMode), Some(DrawerEvent::DarkMode(false)));
    assert_eq!(tap_tile(&mut d, Tile::Refresh), Some(DrawerEvent::Refresh));
    assert_eq!(tap_tile(&mut d, Tile::Transfer), Some(DrawerEvent::Transfer));
    assert_eq!(tap_tile(&mut d, Tile::Settings), Some(DrawerEvent::Settings));
    let set = |d: &mut TopDrawer, net| d.set_net(&t, net, Instant::now());
    set(&mut d, NetState { wifi_pending: Some(true), ssh_pending: Some(true), ..net(Some(false), false) });
    assert_eq!(tap_tile(&mut d, Tile::Wifi), None, "a switch in flight ignores taps");
    assert_eq!(tap_tile(&mut d, Tile::Ssh), None);
    set(&mut d, NetState { probing: true, ..net(None, false) });
    assert_eq!(tap_tile(&mut d, Tile::Wifi), None, "still checking");
    set(&mut d, net(None, false));
    assert_eq!(tap_tile(&mut d, Tile::Wifi), Some(DrawerEvent::Probe), "unreadable: read again");
    set(&mut d, net(Some(true), true));
    assert_eq!(tap_tile(&mut d, Tile::Wifi), Some(DrawerEvent::Wifi(false)));
    assert_eq!(tap_tile(&mut d, Tile::Ssh), Some(DrawerEvent::Ssh(false)));
    let missing = ssh::Status { unavailable: Some(ssh::Unavailable::NotInstalled), ..status(false, true) };
    set(&mut d, NetState { ssh: missing, ..net(Some(true), false) });
    assert_eq!(tap_tile(&mut d, Tile::Ssh), None);
    // A switch finishing under a held press doesn't turn a dashed tile live.
    set(&mut d, NetState { wifi_pending: Some(true), ..net(Some(false), false) });
    let p = tile_at(&d, Tile::Wifi);
    touch(&mut d, Gesture::Down(p));
    set(&mut d, net(Some(false), false));
    assert_eq!(touch(&mut d, Gesture::Tap(p)), None, "acts on the state at Down");
    assert_eq!(tap_tile(&mut d, Tile::Wifi), Some(DrawerEvent::Wifi(true)), "the next press is live");
    // Sliding off a tile cancels it.
    let p = tile_at(&d, Tile::Refresh);
    touch(&mut d, Gesture::Down(p));
    touch(&mut d, Gesture::Move(Point::new(p.x + 200, p.y)));
    assert_eq!(touch(&mut d, Gesture::Cancel(Point::new(p.x + 200, p.y))), None);
    // About is opt-in, so it is tapped only once it has been chosen.
    d.chosen = vec![Tile::About, Tile::Settings];
    d.place(&t);
    assert_eq!(tap_tile(&mut d, Tile::About), Some(DrawerEvent::OpenSettings(PageId::About)));
}

#[test]
fn a_long_press_opens_the_tiles_page_and_the_lift_does_nothing() {
    let (t, mut d) = drawer(net(Some(false), false));
    // Every tile can show.
    d.net.bluetooth = Some(false);
    d.page_animation = Some(false);
    d.swap_page_buttons = Some(false);
    d.swipe_flashes = Some(false);
    d.deep_blacks = Some(false);
    d.sync = true;
    for tile in Tile::ALL {
        d.chosen = if tile == Tile::Settings { vec![tile] } else { vec![tile, Tile::Settings] };
        d.place(&t);
        let p = tile_at(&d, tile);
        assert_eq!(touch(&mut d, Gesture::Down(p)), None);
        let opened = tile.settings_page().map(DrawerEvent::OpenSettings);
        assert_eq!(touch(&mut d, Gesture::LongPress(p)), opened, "{tile:?}");
        assert_eq!(touch(&mut d, Gesture::End(p)), None, "{tile:?}: the lift does nothing");
        assert!(d.rotation.is_none(), "{tile:?}: no rotation panel");
        let switches = (d.page_animation, d.swap_page_buttons, d.swipe_flashes, d.deep_blacks, d.tap_turns);
        assert_eq!(switches, (Some(false), Some(false), Some(false), Some(false), true), "{tile:?}: not switched");
    }
    assert_eq!(Tile::DarkMode.settings_page(), Some(PageId::DarkMode));
    // A switch in flight ignores taps, not the way to its settings.
    d.chosen = vec![Tile::Wifi, Tile::Settings];
    d.place(&t);
    d.net.wifi_pending = Some(true);
    let p = tile_at(&d, Tile::Wifi);
    touch(&mut d, Gesture::Down(p));
    assert_eq!(touch(&mut d, Gesture::LongPress(p)), Some(DrawerEvent::OpenSettings(PageId::Wifi)));
}

#[test]
fn tile_states_follow_what_they_switch() {
    use TileState::{Off, On, Pending, Unknown};
    let (_, mut d) = drawer(net(None, false));
    assert_eq!(d.tile_state(Tile::Wifi), Unknown, "not read");
    let mut wifi = |on, pending| {
        d.net = NetState { wifi_pending: pending, ..net(Some(on), false) };
        d.tile_state(Tile::Wifi)
    };
    assert_eq!([wifi(false, None), wifi(true, None)], [Off, On]);
    assert_eq!([wifi(false, Some(true)), wifi(true, Some(false))], [Pending, Pending]);
    let mut ssh = |running, pending| {
        d.net = NetState { ssh_pending: pending, ..net(Some(true), running) };
        d.tile_state(Tile::Ssh)
    };
    assert_eq!([ssh(false, None), ssh(true, None)], [Off, On]);
    assert_eq!([ssh(false, Some(true)), ssh(true, Some(false))], [Pending, Pending]);
    d.net = net(Some(true), false);
    d.net.ssh.unavailable = Some(crate::platform::ssh::Unavailable::NotInstalled);
    assert_eq!(d.tile_state(Tile::Ssh), Unknown, "it can't run here");
    assert_eq!(d.tile_state(Tile::DarkMode), Off);
    d.dark = true;
    assert_eq!(d.tile_state(Tile::DarkMode), On);
    let rotate = [None, Some(AutoRotate::Off), Some(AutoRotate::All)].map(|mode| {
        d.auto_rotate = mode;
        d.tile_state(Tile::Orientation)
    });
    assert_eq!(rotate, [Off, Off, On], "black while the screen turns by itself");
}

#[test]
fn a_swipe_up_or_a_tap_outside_closes() {
    let (_, mut d) = drawer(net(Some(true), false));
    let panel = d.panel();
    for outside in [Point::new(300, 900), Point::new(panel.center().x, panel.bottom() + 100)] {
        assert_eq!(tap(&mut d, outside), Some(DrawerEvent::Close), "{outside:?}");
    }
    // Between the tiles, and on the status bar.
    for on_it in [Point::new(panel.x + 5, 900), Point::new(300, 20)] {
        assert_eq!(tap(&mut d, on_it), None, "{on_it:?}");
    }
    let light = d.columns()[0].unwrap().rect();
    for from in [Point::new(300, 1500), tile_at(&d, Tile::Wifi), light.center()] {
        touch(&mut d, Gesture::Down(from));
        let up = Gesture::Swipe { dir: Direction::Up, from, to: Point::new(from.x, 10) };
        assert_eq!(touch(&mut d, up), Some(DrawerEvent::Close), "from {from:?}");
    }
    let from = Point::new(600, 50);
    touch(&mut d, Gesture::Down(from));
    let down = Gesture::Swipe { dir: Direction::Down, from, to: Point::new(600, 900) };
    assert_eq!(touch(&mut d, down), None, "pulling down again does nothing");
}

#[test]
fn touches_right_after_the_swipe_that_opened_it_do_nothing() {
    let (t, mut d) = drawer(net(Some(true), false));
    let (p, opened) = (tile_at(&d, Tile::Refresh), Instant::now());
    d.opened_by_swipe(opened);
    let mut tap = |after| {
        let now = opened + Duration::from_millis(after);
        d.on_gesture(&Gesture::Down(p), &t, now);
        d.on_gesture(&Gesture::Tap(p), &t, now)
    };
    assert_eq!([tap(100), tap(400)], [None, Some(DrawerEvent::Refresh)]);
}

#[test]
fn the_light_steps_and_auto_switches_without_moving_anything() {
    let (t, mut d) = drawer(net(Some(true), false));
    let [light, warmth] = d.columns().map(|c| c.unwrap().rect());
    let at = |column: Rect, part: i32| Point::new(column.center().x, column.y + column.h * part / 6);
    let step = |step| Some(DrawerEvent::Light(step));
    assert_eq!(tap(&mut d, at(light, 1)), step(LightStep::Brightness(Step::More)));
    assert_eq!(tap(&mut d, at(light, 5)), step(LightStep::Brightness(Step::Less)));
    assert_eq!(tap(&mut d, at(warmth, 1)), step(LightStep::Warmth(Step::More)));
    // Without a sensor the level in the middle is no button.
    assert_eq!(tap(&mut d, at(light, 3)), None);
    let places = |d: &TopDrawer| {
        let tiles = d.tiles.iter().map(|(_, tile)| tile.rect());
        (d.panel(), tiles.chain(d.columns().into_iter().flatten().map(LevelColumn::rect)).collect::<Vec<_>>())
    };
    let before = places(&d);
    for on in [false, true] {
        d.set_light(Some(LightState { auto: Some(on), ..LIGHT }), &t);
        assert_eq!(tap(&mut d, at(light, 3)), Some(DrawerEvent::AutoBrightness(!on)));
        assert_eq!(places(&d), before);
    }
}

#[test]
fn drawing_shows_on_and_waiting_tiles_and_what_can_be_pressed() {
    let (t, d) = drawer(net(Some(true), true));
    let mut d = d.with_update(true);
    d.set_net(&t, NetState { ssh_pending: Some(false), ..net(Some(true), true) }, Instant::now());
    let mut canvas = Canvas::new(1272, 1696);
    canvas.fill(0x77);
    let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
    let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
    cx.light = Some(LIGHT);
    d.draw(&mut cx);
    let pressed = |tile: Tile| {
        Target::at(&cx.targets, d.tile(tile).rect().center()).is_some_and(|target| !target.parts.is_empty())
    };
    assert!(pressed(Tile::Refresh));
    assert!(!pressed(Tile::Ssh), "nothing to tap while it switches");
    let px = |x: i32, y: i32| canvas.gray_data()[y as usize * 1272 + x as usize];
    let inside = |tile: Tile| {
        let r = d.tile(tile).rect();
        px(r.x + t.mm(3.0), r.y + t.mm(0.6))
    };
    assert_eq!(inside(Tile::Wifi), INK_FILL, "on: dark gray, never 0 (i.MX skips unchanged pixels)");
    assert_eq!(inside(Tile::Ssh), PAPER, "switching: white in a dashed outline");
    assert_eq!(inside(Tile::Orientation), PAPER, "off");
    assert!(d.tile(Tile::Ssh).waiting && !d.tile(Tile::Wifi).waiting);
    assert_eq!(d.tiles.iter().filter(|(_, tile)| tile.dot).count(), 1, "the update's dot");
    assert!(d.tile(Tile::Settings).dot);
    // It draws on its own area and the status bar only.
    let covers = d.rect();
    for (x, y) in [(covers.x - 1, 60), (300, 900), (covers.center().x, covers.bottom())] {
        assert_eq!(px(x, y), 0x77, "({x}, {y}) is the page's");
    }
}
