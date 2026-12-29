use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer};
use crate::platform::{Frontlight, LightRange};
use crate::ui::gesture::Direction;
use crate::ui::widgets::Step;
use crate::ui::widgets::progress::{Mark, Pieces};

const PW5: Rect = Rect::new(0, 0, 1236, 1648);

fn light(warmth: Option<u8>, auto: Option<bool>) -> LightState {
    LightState { light: Frontlight { brightness: 12, warmth }, range: LightRange::default(), auto }
}

/// A menu over a book of three chapters, as its first draw leaves it.
fn menu(t: &Theme, screen: Rect, side: Side, kind: BookKind, light: Option<LightState>) -> ReaderMenu {
    let mut menu = ReaderMenu::new(t, screen, side, BarSetup::sample(), kind, L10n::english(), Instant::now());
    if kind != BookKind::Comic {
        menu.bars.bar.set_marks([0.0, 0.3, 0.6].map(|at| Mark { at, level: 1 }).into(), t);
    }
    menu.set_light(light, t);
    menu
}

fn tap(menu: &mut ReaderMenu, p: Point) -> Option<MenuEvent> {
    menu.on_gesture(&Gesture::Down(p), true);
    menu.on_gesture(&Gesture::Tap(p), true)
}

/// Every rectangle that takes touches in the panel.
fn targets(menu: &ReaderMenu) -> Vec<Rect> {
    let columns = menu.columns().into_iter().flatten().map(LevelColumn::rect);
    menu.tiles.iter().map(|(_, tile)| tile.rect()).chain(columns).collect()
}

/// The places read off the design's pictures, on both sides.
#[test]
fn it_is_where_the_design_has_it() {
    let t = Theme::for_dpi(300);
    let both = light(Some(4), Some(true));
    let right = menu(&t, PW5, Side::Right, BookKind::Text, Some(both));
    assert_eq!(right.panel(), Rect::new(860, 336, 376, 1036));
    let at = |event| right.tile(event).unwrap().rect();
    assert_eq!(at(MenuEvent::Text), Rect::new(886, 362, 156, 144));
    assert_eq!(at(MenuEvent::Layout), Rect::new(1054, 362, 156, 144));
    let columns = right.columns().map(|c| c.unwrap().rect());
    assert_eq!(columns, [Rect::new(886, 521, 156, 372), Rect::new(1054, 521, 156, 372)]);
    assert_eq!((at(MenuEvent::Contents).y, at(MenuEvent::Notes).y), (908, 908));
    assert_eq!((at(MenuEvent::Search).y, at(MenuEvent::Bookmark).y), (1067, 1067));
    assert_eq!(at(MenuEvent::Library), Rect::new(886, 1226, 324, 124));
    assert_eq!(right.bars.bar.rect(), Rect::new(0, 1372, 1236, 276));
    assert_eq!(right.bars.bar.arrow_rects(), [Rect::new(916, 1398, 124, 106), Rect::new(1052, 1398, 124, 106)]);

    let left = menu(&t, PW5, Side::Left, BookKind::Text, Some(both));
    assert_eq!(left.panel(), Rect::new(0, 336, 376, 1036));
    assert_eq!(left.tile(MenuEvent::Text).unwrap().rect().x, 26, "the same order from the left");
    assert_eq!(left.bars.bar.arrow_rects().map(|r| r.x), [60, 196]);
}

#[test]
fn every_tile_fits_between_the_bars_on_every_screen() {
    let screens = [
        (1236, 1648, 300, 376),
        (1648, 1236, 300, 600),
        (1072, 1448, 300, 376),
        (1448, 1072, 300, 712),
        (600, 800, 167, 209),
        (800, 600, 167, 397),
        (2480, 1860, 300, 600),
    ];
    for (w, h, dpi, width) in screens {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for kind in [BookKind::Text, BookKind::Pdf, BookKind::Comic] {
            for state in [None, Some(light(None, None)), Some(light(Some(4), Some(false)))] {
                let menu = menu(&t, screen, Side::Right, kind, state);
                let what = format!("{w}x{h}@{dpi} {kind:?} {state:?}");
                let (panel, targets) = (menu.panel(), targets(&menu));
                assert_eq!(panel.bottom(), menu.bars.bar.rect().y, "{what}");
                assert!(panel.y >= menu.bars.status_rect().bottom(), "{what}");
                if kind == BookKind::Text && state.is_some() {
                    assert_eq!(panel.w, width, "{what}");
                }
                for (i, r) in targets.iter().enumerate() {
                    assert!(panel.contains_rect(r) && r.w >= t.target && r.h >= t.target, "{what}: {r:?}");
                    // Their own height, not one shrunk to a low screen.
                    assert!(r.h >= t.sizes.nav_h, "{what}: {r:?}");
                    assert!(targets[i + 1..].iter().all(|o| o.intersect(r).is_none()), "{what}: {r:?}");
                }
            }
        }
    }
}

#[test]
fn everything_does_what_it_says() {
    let t = Theme::for_dpi(300);
    let mut text = menu(&t, PW5, Side::Right, BookKind::Text, Some(light(Some(4), Some(true))));
    for &event in BookKind::Text.tiles() {
        let at = text.tile(event).unwrap().rect().center();
        text.on_gesture(&Gesture::Down(at), true);
        assert!(text.visual_state().0.is_some(), "{event:?} shows the press");
        assert_eq!(text.on_gesture(&Gesture::Tap(at), true), Some(event));
    }
    let [sun, flame] = text.columns().map(|c| c.unwrap().rect());
    let part = |column: Rect, i: usize| column.rows(3, 0)[i].center();
    assert_eq!(tap(&mut text, part(sun, 0)), Some(MenuEvent::Light(LightStep::Brightness(Step::More))));
    assert_eq!(tap(&mut text, part(sun, 1)), Some(MenuEvent::AutoBrightness(false)));
    assert_eq!(tap(&mut text, part(flame, 2)), Some(MenuEvent::Light(LightStep::Warmth(Step::Less))));
    assert_eq!(tap(&mut text, part(flame, 1)), None, "warmth has no Auto");
    // Held, a step repeats.
    let more = part(sun, 0);
    text.on_gesture(&Gesture::Down(more), true);
    let step = MenuEvent::Light(LightStep::Brightness(Step::More));
    assert_eq!(text.on_gesture(&Gesture::LongPress(more), true), Some(step));
    assert_eq!(text.on_tick(text.deadline()).1, Some(step));
    text.on_gesture(&Gesture::End(more), true);

    let battery = Point::new(PW5.right() - 80, 20);
    assert_eq!(tap(&mut text, battery), Some(MenuEvent::QuickSettings));
    assert_eq!(tap(&mut text, Point::new(400, 800)), Some(MenuEvent::Close), "the page beside the panel");
    assert_eq!(tap(&mut text, Point::new(400, 1390)), None, "the bar's own room isn't outside");

    // The bookmark says why it waits: it takes the tap while gray.
    text.set_bookmark(true, false);
    let bookmark = text.tile(MenuEvent::Bookmark).unwrap();
    assert!(bookmark.on && bookmark.dimmed);
    let at = bookmark.rect().center();
    assert_eq!(tap(&mut text, at), Some(MenuEvent::Bookmark));

    // A comic has no text to search and no Contents.
    let comic = menu(&t, PW5, Side::Right, BookKind::Comic, None);
    let events: Vec<_> = comic.tiles.iter().map(|(event, _)| *event).collect();
    assert_eq!(events, BookKind::Comic.tiles());
    assert!(comic.tile(MenuEvent::Search).is_none() && comic.tile(MenuEvent::Contents).is_none());
}

#[test]
fn the_arrows_go_by_chapter_and_the_knob_by_page() {
    let t = Theme::for_dpi(300);
    let mut menu = menu(&t, PW5, Side::Right, BookKind::Text, None);
    let [left, right] = menu.bars.bar.arrow_rects().map(|r| r.center());
    let seek = menu.bars.bar.progress.rect();
    let quarter = Point::new(60 + 1116 / 4, seek.center().y);
    menu.bars.bar.set_ways(true, true);
    assert_eq!([tap(&mut menu, left), tap(&mut menu, right)], [-1, 1].map(|way| Some(MenuEvent::Chapter(way))));
    assert_eq!(tap(&mut menu, quarter), Some(MenuEvent::Page(25)));
    // A swipe above the chapter bar is an arrow too; on it, it drags the knob.
    let swipe = |menu: &mut ReaderMenu, from: Point, dir| {
        menu.on_gesture(&Gesture::Down(from), true);
        menu.on_gesture(&Gesture::Swipe { dir, from, to: Point::new(quarter.x, from.y) }, true)
    };
    let title = Point::new(300, left.y);
    let both = [Direction::Right, Direction::Left];
    assert_eq!(both.map(|dir| swipe(&mut menu, title, dir)), [-1, 1].map(|way| Some(MenuEvent::Chapter(way))));
    assert_eq!(swipe(&mut menu, Point::new(900, quarter.y), Direction::Right), Some(MenuEvent::Page(25)));
    assert_eq!(swipe(&mut menu, right, Direction::Right), Some(MenuEvent::Chapter(-1)));
    assert_eq!(menu.bars.bar.visual_state().0, [false, false], "and the arrow under the finger lets go");
    assert_eq!(swipe(&mut menu, Point::new(seek.x - 8, quarter.y), Direction::Right), None, "a drag beside the knob");
    // An arrow that runs out of chapters lets go of a finger on it.
    menu.on_gesture(&Gesture::Down(right), true);
    menu.bars.bar.set_ways(true, false);
    assert_eq!(menu.bars.bar.visual_state().0, [false, false]);
    // Read from right to left, all of it is the other way round.
    menu.bars.bar.progress.rtl = true;
    menu.bars.bar.set_ways(true, false);
    assert_eq!(tap(&mut menu, left), None, "nothing after the last chapter");
    assert_eq!(tap(&mut menu, right), Some(MenuEvent::Chapter(-1)));
    assert_eq!(both.map(|dir| swipe(&mut menu, title, dir)), [None, Some(MenuEvent::Chapter(-1))]);
    assert_eq!(tap(&mut menu, quarter), Some(MenuEvent::Page(74)));
    // Both ends of the bar are its first and last page.
    menu.bars.bar.progress.rtl = false;
    assert_eq!(tap(&mut menu, Point::new(60, quarter.y)), Some(MenuEvent::Page(0)));
    assert_eq!(tap(&mut menu, Point::new(1176, quarter.y)), Some(MenuEvent::Page(99)));

    // Without chapters there's nothing for arrows to go to.
    menu.bars.bar.set_marks(Vec::new(), &t);
    assert_eq!(menu.bars.bar.pieces(), Pieces::None);
    assert!(menu.bars.bar.arrow_rects().iter().all(Rect::is_empty));
    assert_eq!(tap(&mut menu, right), None);
    menu.bars.bar.set_ways(true, true);
    assert_eq!(both.map(|dir| swipe(&mut menu, title, dir)), [None, None]);
}

/// `Fast` sends only black and white, so a dragged bar has no gray to lose.
#[test]
fn the_dragged_bar_is_black_and_white() {
    let t = Theme::for_dpi(300);
    let mut menu = menu(&t, PW5, Side::Right, BookKind::Text, None);
    let mut canvas = Canvas::new(PW5.w as u32, PW5.h as u32);
    let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
    let strip = menu.bars.bar.progress.rect();
    let mut grays = |menu: &mut ReaderMenu| {
        let mut hints = Vec::new();
        let book = MenuBook { lines: Lines::default(), pages_ready: true, ways: (true, true) };
        menu.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints), &book);
        let row = strip.center().y * PW5.w;
        // Right of the knob, where the bar is empty.
        let gray = (900..1150).any(|x| !matches!(canvas.gray_data()[(row + x) as usize], 0 | 0xff));
        (gray, hints.iter().any(|h| h.mode == crate::platform::RefreshMode::Fast && h.rect == strip))
    };
    assert_eq!(grays(&mut menu), (true, false));
    menu.on_gesture(&Gesture::Down(Point::new(300, strip.center().y)), true);
    assert_eq!(grays(&mut menu), (false, true));
}

/// The menu of each kind of book, with a light and without.
pub(in crate::screens) fn wide_fills(t: &Theme, screen: Rect, hand: crate::store::Hand) -> Vec<crate::ui::fit::Fills> {
    let mut all = Vec::new();
    for kind in [BookKind::Text, BookKind::Pdf, BookKind::Comic] {
        for light in [None, Some(light(Some(4), Some(true)))] {
            let mut menu = menu(t, screen, Side::of_hand(hand), kind, light);
            let book = MenuBook { lines: Lines::default(), pages_ready: true, ways: (true, true) };
            all.push(crate::ui::fit::drawn("Book menu", t, screen, |cx| {
                cx.light = light;
                menu.draw(cx, &book);
            }));
        }
    }
    all
}
