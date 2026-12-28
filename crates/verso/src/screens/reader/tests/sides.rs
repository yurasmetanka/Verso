//! The side of the hand, for everything a book shows at the bottom of its
//! page: the ways back and on, another device's place, the end of the book, a
//! bookmark with a note, and what is only read.

use super::*;
use crate::document::Position;
use crate::ui::widgets::side_panel::Side;

/// Draws the reader for `hand` and returns what its frame knows of its panels.
fn draw_for(r: &mut Reader, theme: &Theme, hand: Side) -> Option<(Side, Rect)> {
    ground(r, theme, hand).panel
}

fn ground(r: &mut Reader, theme: &Theme, hand: Side) -> crate::ui::widget::Ground {
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
    let mut hints = vec![];
    let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, theme, &mut hints);
    cx.hand = hand;
    r.draw(&mut cx);
    cx.ground
}

#[test]
fn what_a_book_shows_at_the_bottom_follows_the_hand() {
    let theme = Theme::for_dpi(150);
    let name = "reader-sides";
    let (mut r, _commands) = test_reader(name);
    r.pages = 20;
    r.layout = LayoutState::Idle { trying: false };
    place(&mut r, 3);
    let origin = || Origin { position: Position::default(), page: 9, generation: 1, offset: None };
    let end = || Overlay::End(Box::new(end::EndPanel::new("Emma", None, None, L10n::default())));
    let ask = || {
        Overlay::RemoveBookmark(Box::new(marks::remove_noted(false, marks::Noted::Bookmark, "A note", L10n::default())))
    };
    let phone = || crate::sync::Remote {
        position: Some(Position("/s".into())),
        percent: Some(0.45),
        device: "Phone".into(),
        device_id: "P".into(),
        timestamp: 100,
        ..Default::default()
    };
    let offer = || {
        let source = offer::Source::Server(phone(), 0);
        offer::Card::new(source, 9, "10", false, 45, (1, 3), None, L10n::default())
    };
    type Open<'a> = &'a dyn Fn(&mut Reader);
    let kinds: [(&str, Open); 4] = [
        ("another device", &|r| r.offer.show(offer())),
        ("the way back", &|r| r.back = Some(origin())),
        ("the end", &|r| r.overlay = end()),
        ("a bookmark", &|r| r.overlay = ask()),
    ];
    for (kind, open) in kinds {
        (r.back, r.overlay) = (None, Overlay::None);
        r.offer.take_card();
        open(&mut r);
        // The same panel, without opening it again.
        for hand in [Side::Right, Side::Left, Side::Right] {
            let (side, rect) = draw_for(&mut r, &theme, hand).unwrap_or_else(|| panic!("{kind} is drawn"));
            assert_eq!(side, hand, "{kind}");
            let edge = if hand == Side::Left { rect.x == 0 } else { rect.right() == 600 };
            assert!(edge && rect.bottom() == 800, "{kind} at {rect:?}");
        }
    }
    // Mirrored, the cross is at the screen's edge on either side.
    (r.back, r.overlay) = (Some(origin()), Overlay::None);
    draw_for(&mut r, &theme, Side::Right);
    let [go, close] = r.ways.tiles(way_tab::Way::Back);
    assert!(go.right() < close.x);
    draw_for(&mut r, &theme, Side::Left);
    let [go, close] = r.ways.tiles(way_tab::Way::Back);
    assert!(close.right() < go.x);
    drop(r);
    remove_store(name);
}

/// A message stands on them, not over their buttons.
#[test]
fn the_page_ends_at_the_bars_of_the_reader() {
    let theme = Theme::for_dpi(150);
    let name = "reader-bars-ground";
    let (mut r, _commands) = searching::searching(name, 3);
    let ends = |r: &mut Reader| ground(r, &theme, Side::Right).bottom;
    assert_eq!(ends(&mut r), 800, "reading");
    test_cx(&theme, |cx| r.menu(Side::Right, cx));
    let Overlay::Menu(menu) = &r.overlay else { unreachable!() };
    let bar = menu.bars.bar.rect();
    assert_eq!((ends(&mut r), bar.bottom()), (bar.y, 800), "the menu");
    r.overlay = Overlay::None;
    r.extension = Some(annotations::ExtendBar::new(&theme, r.screen, Side::Right, L10n::default(), false));
    assert!(ends(&mut r) < 800 - theme.target, "extending");
    r.extension = None;
    test_cx(&theme, |cx| r.open_hit(1, true, cx));
    r.shown = Some(test_page(1, 1));
    let bar = r.search_bar.as_ref().expect("the search bar").rect();
    assert_eq!(ends(&mut r), bar.y, "searching");
    drop(r);
    remove_store(name);
}
