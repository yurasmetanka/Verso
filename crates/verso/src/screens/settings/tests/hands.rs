//! Your hand: the side the panels stand on, and the tap areas, which its two
//! layouts keep for either hand.
use super::*;
use crate::store::TapZones;

const LEFT: usize = 0;
const RIGHT: usize = 1;
const SIDE: usize = 0;
const HALF: usize = 1;
const ON: usize = 0;
const OFF: usize = 1;

/// The panel stands at the edge of the hand, on the bottom bar, and Close is
/// there too, at once. The tabs keep their order.
#[test]
fn panels_and_close_are_beside_the_hand() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::Hand);
    let bar = b.frame.nav_button(0).y - b.t.sizes.gap;
    let gap = |b: &Bench, hand| {
        let rect = b.frame.panel().unwrap().rect();
        assert!(rect.bottom() <= bar && bar - rect.bottom() < b.t.mm(2.0), "{rect:?} over {bar}");
        if hand == LEFT { rect.x } else { b.screen.right() - rect.right() }
    };
    let bar_order = |b: &Bench| {
        let mut buttons: Vec<usize> = (0..=LAST).collect();
        buttons.sort_by_key(|&i| b.frame.nav_button(i).x);
        buttons
    };
    assert_eq!(bar_order(&b), [0, 1, 2, 3, 4, LAST]);
    let right = gap(&b, RIGHT);
    assert!(right < b.t.mm(2.0), "beside the right edge");
    b.choose("hand", LEFT);
    assert_eq!((store.settings().hand(), b.chosen("hand")), (Hand::Left, Some(LEFT)));
    assert_eq!(gap(&b, LEFT), right, "mirrored, and still open");
    assert_eq!(bar_order(&b), [LAST, 0, 1, 2, 3, 4]);
    for id in PageId::ALL.into_iter().filter(|id| id.shape() == Shape::Panel) {
        assert_eq!(gap(&Bench::new(&store, id), LEFT), right, "{id:?}");
    }
}

/// Side follows the hand and Half stays, whichever is chosen first; the saved
/// value is one of the three there have always been.
#[test]
fn both_layouts_keep_their_meaning_for_both_hands() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for (hand, layout, zones) in [
        (RIGHT, SIDE, TapZones::Standard),
        (LEFT, SIDE, TapZones::Mirrored),
        (LEFT, HALF, TapZones::Halves),
        (RIGHT, HALF, TapZones::Halves),
    ] {
        for hand_first in [true, false] {
            store.update_settings(|s| (s.hand, s.tap_zones) = (Some(Hand::Right), TapZones::Standard)).unwrap();
            let pick_hand = || Bench::new(&store, PageId::Hand).choose("hand", hand);
            if hand_first {
                pick_hand();
            }
            Bench::new(&store, PageId::TapZones).choose("zones", layout);
            if !hand_first {
                pick_hand();
            }
            assert_eq!(store.settings().tap_zones, zones, "hand {hand}, layout {layout}, hand first: {hand_first}");
            assert_eq!(Bench::new(&store, PageId::TapZones).chosen("zones"), Some(layout));
        }
    }
}

/// With taps off the layouts aren't shown, and keep the choice; nor is the
/// bookmark corner, which is a tap too.
#[test]
fn taps_off_keep_the_layout() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut b = Bench::new(&store, PageId::TapZones);
    b.choose("zones", HALF);
    let corner = || Bench::new(&store, PageId::Highlights).ids().contains(&"corner");
    assert!(corner());
    b.choose("tap_turns", OFF);
    assert!(!store.settings().tap_turns && !b.ids().contains(&"zones") && !corner());
    assert_eq!(b.value("by_tap").as_deref(), Some("Off"), "the row behind changes at once");
    b.choose("tap_turns", ON);
    assert_eq!((store.settings().tap_zones, b.chosen("zones")), (TapZones::Halves, Some(HALF)));
    assert!(store.settings().corner_bookmarks() && corner());
}
