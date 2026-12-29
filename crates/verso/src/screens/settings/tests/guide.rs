//! The user guide's pages: from its chapters to a text and through its links,
//! and back.
use super::super::testing::targets;
use super::*;

use crate::geom::Point;
use crate::guide::{Device, Guide};
use crate::ui::gesture::Direction;
use crate::ui::press::Target;

/// Each chapter of the guide, and each part, as `device` shows it.
fn headings(device: Device) -> Vec<String> {
    let guide = Guide::read(device).unwrap();
    let sections = guide.chapters.iter().flat_map(|c| std::iter::once(c).chain(&c.parts));
    sections.map(|s| s.slug.clone()).collect()
}

/// The links on the page of text shown.
fn links(b: &Bench) -> Vec<(String, Rect)> {
    b.frame.page::<crate::screens::settings::guide::GuidePage>().expect("a page of the guide").links()
}

/// Swipes to the next page of a text.
fn swipe_on(b: &mut Bench) {
    let from = b.screen.center();
    b.gesture(Gesture::Swipe { dir: Direction::Left, from, to: Point::new(from.x / 3, from.y) });
}

#[test]
fn a_chapter_opens_from_the_list_and_back_returns_to_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let mut b = Bench::new(&store(&dir), PageId::Help);
    b.press("guide");
    let title = |b: &Bench| b.frame.shown_title().to_owned();
    assert_eq!(title(&b), "User guide");
    let tap_name = |b: &mut Bench, name: &str| {
        let row = b.frame.list().rect_of(|row| row.name == name).unwrap_or_else(|| panic!("{name}"));
        b.tap(row);
    };
    tap_name(&mut b, "Start here");
    tap_name(&mut b, "The first things to know");
    assert_eq!(title(&b), "The first things to know");
    let (slug, link) = links(&b).remove(0);
    assert_eq!(slug, "book-menu");

    // It shows a press, and a finger that moved away does nothing.
    let targets = targets(&mut b.frame, &b.t, b.screen);
    assert!(Target::at(&targets, link.center()).is_some_and(|target| target.is_hit(link.center())));
    b.gesture(Gesture::Down(link.center()));
    b.gesture(Gesture::Move(link.center()));
    b.gesture(Gesture::Tap(link.center()));
    assert_eq!(title(&b), "The first things to know", "nothing is pressed any more");

    b.gesture(Gesture::Down(link.center()));
    b.gesture(Gesture::Tap(link.center()));
    assert_eq!(title(&b), "Book menu");
    let back = |b: &mut Bench| b.tap(b.frame.nav_button(LAST));
    for name in ["The first things to know", "Start here", "User guide", "Help"] {
        back(&mut b);
        assert_eq!(title(&b), name);
    }
}

/// Back from a link on a later page of a text returns to that page.
#[test]
fn back_from_a_link_keeps_the_page_of_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let part = "holding-a-book-or-folder";
    let mut b = Bench::new(&store, SettingsScreen::Guide(part.into()));
    while links(&b).is_empty() {
        swipe_on(&mut b);
    }
    let shown = b.shown();
    let (_, link) = links(&b).remove(0);
    b.gesture(Gesture::Down(link.center()));
    b.gesture(Gesture::Tap(link.center()));
    assert_eq!(b.frame.shown_title().to_owned(), "Selecting and moving");
    b.tap(b.frame.nav_button(LAST));
    assert_eq!(b.shown().gray_data(), shown.gray_data());
}

/// Every title fits beside the page buttons, and every page of every text can
/// be laid out, with all a device can have and on every kind of screen.
#[test]
fn every_chapter_fits_every_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir).with_page_buttons(true).with_frame_tap(true).with_accelerometer(true);
    let store = store.with_color(ColorMode::Color32);
    let env = env(&store);
    let slugs = headings(Device::of(&store));
    assert!(slugs.len() > 50);
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for (w, h, dpi) in SCREENS {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for slug in &slugs {
            let mut frame = SettingsFrame::at(&t, screen, env.clone(), SettingsScreen::Guide(slug.clone()));
            errors.extend(frame.fit_errors(&mut text, &t));
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
}
