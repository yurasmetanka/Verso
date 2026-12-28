//! The grid of sleep pictures: what a tap saves, what a new pass changes, how
//! its parts turn, and what a cell draws.
use std::path::PathBuf;

use super::super::Page;
use super::*;
use crate::geom::Point;
use crate::platform::KeyAction;
use crate::screens::settings::frame::SettingsFrame;
use crate::screens::settings::screen::tests::{draw, env, tap, with_cx};
use crate::screens::settings::tests::Bench;
use crate::ui::fit::SCREENS;
use crate::ui::gesture::Direction;

pub(in crate::screens::settings::sleep) fn ready(names: &[&str]) -> Arc<sleep::Pictures> {
    let one = |name: &&str| sleep::Ready { name: (*name).to_owned(), path: PathBuf::new(), thumb: PathBuf::new() };
    Arc::new(sleep::Pictures { ready: names.iter().map(one).collect(), skipped: 0, subfolders: 0 })
}

/// Where picture `i` is in the grid that `b` shows.
pub(in crate::screens::settings::sleep) fn cell(b: &Bench, store: &Store, i: usize) -> Rect {
    let mut page = SleepPicturePage::new(env(store));
    page.place_fill(b.screen, b.frame.fill_area(&b.t), &b.t);
    page.grid.cell_rect(i).expect("on the part shown")
}

/// A grid of `pictures` as the frame places it on `screen`.
fn placed(store: &Store, pictures: Arc<sleep::Pictures>, t: &Theme, screen: Rect) -> SleepPicturePage {
    let page = |pictures| SleepPicturePage { pictures, ..SleepPicturePage::new(env(store)) };
    let frame = SettingsFrame::showing(t, screen, env(store), Box::new(page(pictures.clone())));
    let mut page = page(pictures);
    page.place_fill(screen, frame.fill_area(t), t);
    page
}

fn drawn(page: &mut SleepPicturePage, t: &Theme, screen: Rect, dark: bool) -> crate::gfx::Canvas {
    let (mut text, mut icons) = (crate::gfx::TextRenderer::new(), crate::gfx::IconRenderer::default());
    let mut canvas = crate::gfx::Canvas::new(screen.w as u32, screen.h as u32);
    canvas.fill(PAPER);
    canvas.set_dark(dark);
    page.draw_fill(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut Vec::new()));
    canvas
}

fn paperwhite() -> (Theme, Rect) {
    (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648))
}

fn sixty() -> Vec<String> {
    (0..60).map(|i| format!("p{i}.png")).collect()
}

/// A failed save keeps the grid open, with the check on what is stored.
#[test]
fn a_failed_save_keeps_the_grid_open() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let store = Store::at(data.clone());
    let (t, screen) = paperwhite();
    store.update_settings(|s| s.sleep_picture = Some("cat.png".into())).unwrap();
    // A directory where the temporary file goes makes every save fail.
    std::fs::create_dir_all(data.join("settings.json.tmp")).unwrap();
    let mut page = placed(&store, ready(&["cat.png", "dog.png"]), &t, screen);
    let dog = page.grid.cell_rect(1).unwrap().center();
    let toast = with_cx(&t, screen, &mut false, |cx| {
        page.fill_gesture(&Gesture::Down(dog), cx);
        page.fill_gesture(&Gesture::Tap(dog), cx);
    });
    assert_eq!(toast.as_deref(), Some("Couldn't save sleep screen"));
    assert!(page.next().is_none(), "it stays open");
    assert_eq!(store.settings().sleep_picture.as_deref(), Some("cat.png"));
}

/// With no pictures the page says where they go, and only Back does anything.
#[test]
fn an_empty_grid_says_where_pictures_go() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (t, screen) = paperwhite();
    let mut page = placed(&store, ready(&[]), &t, screen);
    assert!(drawn(&mut page, &t, screen, false).gray_data().iter().any(|&p| p < PAPER), "the note is drawn");
    let mut frame = SettingsFrame::showing(&t, screen, env(&store), Box::new(page));
    draw(&mut frame, &t, screen);
    let middle = frame.fill_area(&t);
    tap(&mut frame, &t, screen, middle);
    assert_eq!(crate::screens::Screen::name(&frame), "Sleep picture");
}

/// A pass that finishes while the grid is open shows at once: the part shown is
/// kept, clamped when there are fewer, and the thumbnails go with the old list.
#[test]
fn a_background_pass_refreshes_the_grid() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (t, screen) = paperwhite();
    let worker = crate::library::worker::Worker::stub();
    store.install_library_worker(&worker);
    let mut page = placed(&store, ready(&["cat.png"]), &t, screen);
    drawn(&mut page, &t, screen, false);
    assert_eq!(page.thumbs.len(), 1);
    let many = sixty();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let publish = |page: &mut SleepPicturePage, names: &[&str]| {
        worker.set_sleep_pictures((*ready(names)).clone());
        let mut redraw = false;
        with_cx(&t, screen, &mut redraw, |cx| page.on_background(cx));
        assert!(redraw);
        assert_eq!((page.grid.count, page.thumbs.len()), (names.len(), 0));
    };
    publish(&mut page, &many);
    assert!(page.parts().1 > 1);
    with_cx(&t, screen, &mut false, |cx| page.show_part(1, cx));
    publish(&mut page, &many);
    assert_eq!(page.parts().0, 1, "kept");
    publish(&mut page, &["dog.png"]);
    assert_eq!(page.parts(), (0, 1), "clamped");
}

/// The title's page buttons, a swipe and the device's own turn the grid, which
/// loads the thumbnails of the part it shows.
#[test]
fn the_grid_turns_like_a_page() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let worker = crate::library::worker::Worker::stub();
    store.install_library_worker(&worker);
    let many = sixty();
    worker.set_sleep_pictures((*ready(&many.iter().map(String::as_str).collect::<Vec<_>>())).clone());
    let mut b = Bench::new(&store, PageId::SleepPicture);
    let part = |b: &Bench| b.frame.top_page().unwrap().parts().0;
    let from = b.frame.fill_area(&b.t).center();
    let to = Point::new(from.x - b.t.mm(20.0), from.y);
    b.gesture(Gesture::Down(from));
    b.gesture(Gesture::Swipe { dir: Direction::Left, from, to });
    assert_eq!((part(&b), store.settings().sleep_picture), (1, None));
    for (key, at) in [(KeyAction::PagePrev, 0), (KeyAction::PageNext, 1)] {
        with_cx(&b.t, b.screen, &mut false, |cx| {
            crate::screens::Screen::on_key(&mut b.frame, key, cx);
        });
        b.draw();
        assert_eq!(part(&b), at, "{key:?}");
    }
    let (t, screen) = paperwhite();
    let mut page = placed(&store, worker.sleep_pictures(), &t, screen);
    drawn(&mut page, &t, screen, false);
    let first = page.thumbs.len();
    with_cx(&t, screen, &mut false, |cx| page.show_part(1, cx));
    assert_eq!((page.thumbs.len(), first > 0), (0, true), "the old part's are gone");
}

/// A picture whose thumbnail can't be loaded shows an outline and its name, and
/// a redraw doesn't open the file again.
#[test]
fn a_cell_without_a_thumbnail_draws_an_outline_and_the_name() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (t, screen) = paperwhite();
    let mut page = placed(&store, ready(&["cat.png"]), &t, screen);
    let (area, name) = page.cell_parts(page.grid.cell_rect(0).unwrap(), &t);
    let canvas = drawn(&mut page, &t, screen, false);
    assert!(page.thumbs.values().all(Option::is_none) && page.thumbs.len() == 1, "the failure is cached");
    let at = |x: i32, y: i32| canvas.gray_data()[y as usize * screen.w as usize + x as usize];
    assert_eq!((at(area.x, area.y), at(area.center().x, area.center().y)), (INK, PAPER));
    assert!((name.y..name.bottom()).any(|y| (name.x..name.right()).any(|x| at(x, y) < PAPER)), "the name is drawn");
}

/// A see-through picture's bars show what is behind it as the panel does at
/// sleep: White and Black in light and dark mode, Page the page's own color.
#[test]
fn a_see_through_picture_shows_what_is_behind_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let (t, screen) = (Theme::for_dpi(167), Rect::new(0, 0, 600, 800));
    // Whole's bars over and under a gray picture, its color already on black.
    let thumb = dir.path().join("thumb.png");
    let image = image::RgbaImage::from_fn(60, 80, |_, y| {
        if (20..60).contains(&y) { image::Rgba([100, 100, 100, 255]) } else { image::Rgba([0, 0, 0, 0]) }
    });
    image.save(&thumb).unwrap();
    let pictures = Arc::new(sleep::Pictures {
        ready: vec![sleep::Ready { name: "cat.png".into(), path: PathBuf::new(), thumb }],
        skipped: 0,
        subfolders: 0,
    });
    // On a dark canvas PAPER is what the panel shows black.
    for (background, dark, bar) in [
        (SleepBackground::White, false, PAPER),
        (SleepBackground::White, true, 0),
        (SleepBackground::Black, false, 0),
        (SleepBackground::Black, true, PAPER),
        (SleepBackground::Transparent, false, PAPER),
        (SleepBackground::Transparent, true, PAPER),
    ] {
        store.update_settings(|s| s.sleep_background = background).unwrap();
        let mut page = placed(&store, pictures.clone(), &t, screen);
        let (area, name) = page.cell_parts(page.grid.cell_rect(0).unwrap(), &t);
        let canvas = drawn(&mut page, &t, screen, dark);
        let at = |x: i32, y: i32| canvas.gray_data()[y as usize * screen.w as usize + x as usize];
        assert_eq!(at(area.x + 2, area.y + t.mm(3.0)), bar, "{background:?} dark {dark}: the bar");
        assert_eq!(at(name.x + 2, name.y - 1), PAPER, "{background:?} dark {dark}: the page around it");
        // Dithered to the panel's grays, so within a step.
        let shown = at(area.center().x, area.center().y) ^ if dark { 0xff } else { 0 };
        assert!((100 - i32::from(shown)).abs() <= 17, "{background:?} dark {dark}: the picture shows {shown}");
    }
}

/// The cells stay between the title and the bar on every screen, with the
/// pictures at the panel's aspect and a long name in its band.
#[test]
fn the_grid_fits_every_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let long = "صورة-كتاب-مدرسة-طويلة-جداً-مع-اسم-ملف-عربي-كبير-للاختبار.png";
    let many = sixty();
    let names: Vec<&str> = [long].into_iter().chain(many.iter().map(String::as_str)).collect();
    for (w, h, dpi) in SCREENS {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let page = placed(&store, ready(&names), &t, screen);
        let area = SettingsFrame::at(&t, screen, env(&store), PageId::SleepPicture).fill_area(&t);
        let (aw, ah) = page.panel_aspect();
        assert!(page.parts().1 > 1);
        for (i, cell) in page.grid.cells() {
            assert!(area.contains_rect(&cell), "{w}x{h} cell {i} {cell:?} leaves {area:?}");
            let (picture, name) = page.cell_parts(cell, &t);
            assert!(cell.contains_rect(&picture) && cell.contains_rect(&name), "{w}x{h} {picture:?} {name:?}");
            let off = (picture.w * ah - picture.h * aw).abs();
            assert!(off <= aw.max(ah), "{w}x{h} {picture:?} isn't {aw}:{ah}");
        }
    }
}
