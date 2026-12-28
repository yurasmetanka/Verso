//! When a touch redraws, here and on the other screens that used to redraw on
//! every one, and that a save made elsewhere shows.
use super::*;
use crate::geom::Point;

/// A touch: whether it asked for a redraw.
fn redraws(s: &mut dyn Screen, t: &Theme, screen: Rect, g: Gesture) -> bool {
    let mut redraw = false;
    with_cx(t, screen, &mut redraw, |cx| {
        s.on_gesture(g, cx);
    });
    redraw
}

/// A press and its release redraw; touches that change nothing don't.
#[test]
fn only_touches_that_change_something_redraw() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(&store(&dir), PageId::Library);
    let (t, screen) = (b.t.clone(), b.screen);
    let plain = draw(&mut b.frame, &t, screen);
    let row = b.frame.control("folders").center();
    assert!(redraws(&mut b.frame, &t, screen, Gesture::Down(row)));
    assert_ne!(draw(&mut b.frame, &t, screen).gray_data(), plain.gray_data(), "drawn pressed");
    assert!(redraws(&mut b.frame, &t, screen, Gesture::Move(row)));
    assert_eq!(draw(&mut b.frame, &t, screen).gray_data(), plain.gray_data(), "drawn released");
    assert!(!redraws(&mut b.frame, &t, screen, Gesture::Move(row)));
    assert!(!redraws(&mut b.frame, &t, screen, Gesture::Cancel(row)));
}

/// The rows kept between draws are built again for a save made elsewhere.
#[test]
fn a_save_made_elsewhere_shows() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Sync);
    let (t, screen) = (b.t.clone(), b.screen);
    let before = draw(&mut b.frame, &t, screen);
    store.update_settings(|s| s.koreader_progress = !s.koreader_progress).unwrap();
    assert_ne!(draw(&mut b.frame, &t, screen).gray_data(), before.gray_data());
}

/// The screens that used to redraw on every touch: a finger move
/// redraws only when it lifts a press — a move over nothing held, and
/// a second move after the lift, change no pressed state and redraw
/// nothing. The press point is each screen's back arrow unless its
/// name says otherwise (UsbPrompt's Exit, SetupScreen's language
/// button on Welcome, UpdateScreen's Stop while it waits).
#[test]
fn move_redraws_only_when_pressed_state_changes() {
    use crate::i18n::L10n;
    use crate::platform::Waker;
    use crate::screens::{
        developer::DeveloperScreen,
        folders::{FolderPicker, LibraryFolders},
        gallery::Gallery,
        prompts::UsbPrompt,
        setup::SetupScreen,
        stats::StatsScreen,
        update::UpdateScreen,
    };
    use std::rc::Rc;

    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
    let waker = || Waker::new(|| {});
    let back_p = back(&t).center();

    // UpdateScreen reads a job's start from its event context.
    let version: verso_update::Version = "0.3.0".parse().unwrap();
    let mut update_redraw = false;
    let mut update = None;
    with_cx(&t, screen, &mut update_redraw, |cx| {
        update = Some(UpdateScreen::new(store.updates(), waker(), crate::update::Job::Update(version), cx));
    });

    let settings_close = Point::new(screen.w * 11 / 12, screen.bottom() - t.sizes.nav_bar_h / 2);
    let lang_w = t.mm(34.0).min(screen.w - 2 * t.margin);
    let rows: Vec<(&str, Box<dyn Screen>, Point)> = vec![
        ("Developer", Box::new(DeveloperScreen::new(&t, screen, L10n::default())), back_p),
        (
            "FolderPicker",
            Box::new(FolderPicker::at(
                &t,
                screen,
                Box::new(LibraryFolders { store: store.clone(), folders: Vec::new() }),
                dir.path().to_path_buf(),
                dir.path().to_path_buf(),
                L10n::default(),
            )),
            back_p,
        ),
        ("Settings", PageId::Reading.open(&t, screen, &env(&store)), settings_close),
        ("Get more", PageId::GetMore.open(&t, screen, &env(&store)), settings_close),
        (
            "UsbPrompt",
            Box::new(UsbPrompt::new(L10n::default())),
            // Keep reading, the last tile.
            Point::new(screen.right() - t.mm(20.0), screen.bottom() - t.mm(7.0)),
        ),
        ("Gallery", Box::new(Gallery::new(&t, screen, Rc::new(crate::document::thread::Worker::stub()))), back_p),
        (
            "Stats",
            Box::new(StatsScreen::new(&t, screen, store.clone(), waker())),
            Point::new(screen.w / 8, screen.bottom() - t.sizes.nav_bar_h / 2),
        ),
        (
            "Setup",
            Box::new(SetupScreen::new(&t, screen, store.clone(), waker(), false)),
            Point::new(screen.right() - t.margin - lang_w / 2, screen.y + t.margin + t.button_h / 2),
        ),
        (
            "Update",
            Box::new(update.expect("built above")),
            // Stop, at the bottom of its panel.
            Point::new(screen.right() - t.mm(20.0), screen.bottom() - t.mm(7.0)),
        ),
        ("Drawer", Box::new(super::super::drawer::DrawerScreen::new(&t, screen, store.clone())), back_p),
    ];

    for (name, mut s, p) in rows {
        draw(&mut *s, &t, screen);
        assert!(!redraws(&mut *s, &t, screen, Gesture::Move(p)), "{name}: a move with nothing held");
        assert!(redraws(&mut *s, &t, screen, Gesture::Down(p)), "{name}: pressing redraws");
        assert!(redraws(&mut *s, &t, screen, Gesture::Move(p)), "{name}: the move lifting the press");
        assert!(!redraws(&mut *s, &t, screen, Gesture::Move(p)), "{name}: a second move changes nothing");
    }
}
