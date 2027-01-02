//! Moving tiles: with the button, by dragging, and what neither changes. That the
//! page fits every screen is in `settings/tests.rs`, with `fit_errors` here for
//! every number of tiles.
use super::super::frame::SettingsFrame;
use super::super::testing::{env, with_cx};
use super::super::tests::Bench;
use super::*;
use crate::gfx::ColorMode;
use crate::screens::Screen;
use crate::store::{Hand, MAX_DRAWER_TILES};
use crate::ui::fit::SCREENS;
use crate::ui::theme::INK_FILL;
use Tile::*;

/// Seven tiles in two columns, as in the design.
const SEVEN: [Tile; 7] = [Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Settings];

fn store_with(dir: &tempfile::TempDir, tiles: &[Tile]) -> Store {
    let store = Store::at(dir.path().join("data"));
    store.set_has_bluetooth();
    set(&store, tiles);
    store
}

fn set(store: &Store, tiles: &[Tile]) {
    store.update_settings(|s| s.drawer_tiles = tiles.to_vec()).unwrap();
}

fn page(b: &Bench) -> &DrawerPage {
    b.frame.page().expect("quick settings")
}

fn layout(b: &Bench) -> &Layout {
    page(b).layout.as_ref().expect("drawn")
}

/// The middle of `tile` where it shows now.
fn on(b: &Bench, tile: Tile) -> Point {
    page(b).tiles.iter().find(|(k, _)| *k == tile).expect("shown").1.rect().center()
}

/// On the block's name, where no tile is.
fn on_block(b: &Bench) -> Point {
    layout(b).block_label.center()
}

/// Neither in the panel nor in the block.
fn nowhere(b: &Bench) -> Point {
    layout(b).title.center()
}

/// The panel's tiles as they show.
fn shows(b: &Bench) -> Vec<Tile> {
    let n = layout(b).cells.len();
    page(b).tiles[..n].iter().map(|(tile, _)| *tile).collect()
}

/// The finger goes from `from` to `to` and is still down.
fn hold(b: &mut Bench, from: Point, to: Point) {
    b.gesture(Gesture::Down(from));
    b.gesture(Gesture::Move(to));
}

/// Without drawing what came of it: whether that is asked for.
fn undrawn(b: &mut Bench, g: Gesture) -> bool {
    let mut redraws = false;
    with_cx(&b.t, b.screen, &mut redraws, |cx| {
        b.frame.on_gesture(g, cx);
    });
    redraws
}

/// A slow drag, which the detector ends like this.
fn drag(b: &mut Bench, from: Point, to: Point) {
    hold(b, from, to);
    b.gesture(Gesture::Cancel(to));
}

fn tap(b: &mut Bench, p: Point) {
    b.gesture(Gesture::Down(p));
    b.gesture(Gesture::Tap(p));
}

/// A tap picks a tile, of the panel or the block, and its button puts it in
/// after the last one or takes it out. The tile stays picked. Another tap on it
/// lets go of it, one beside the tiles does nothing, and no tap moves a tile.
#[test]
fn the_button_puts_the_picked_tile_in_and_takes_it_out() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let saves = store.settings_saves();
    for (tile, button) in [(Sleep, true), (Settings, false), (Wifi, true), (About, true), (Sleep, true)] {
        let p = on(&b, tile);
        tap(&mut b, p);
        assert_eq!((page(&b).picked, page(&b).button.is_some()), (Some(tile), button));
    }
    let p = on_block(&b);
    tap(&mut b, p);
    assert_eq!((page(&b).picked, store.settings_saves()), (Some(Sleep), saves), "only picked so far");

    let p = page(&b).button.unwrap().center();
    tap(&mut b, p);
    assert_eq!(store.settings().drawer_tiles, [&SEVEN[..], &[Sleep]].concat());
    assert_eq!(page(&b).picked, Some(Sleep));
    // The block may be lower now, and the button with it.
    let p = page(&b).button.unwrap().center();
    tap(&mut b, p);
    assert_eq!((store.settings().drawer_tiles, page(&b).picked), (SEVEN.to_vec(), Some(Sleep)));

    let p = on(&b, Sleep);
    b.gesture(Gesture::Down(p));
    b.gesture(Gesture::LongPress(p));
    b.gesture(Gesture::End(p));
    assert_eq!((page(&b).picked, page(&b).button), (None, None), "a hold is a slow tap");
}

/// A dragged tile takes the place of the tile the finger is on, and the others
/// move along, for both hands. The page shows it before the finger lifts, and
/// the tile is the picked one. Settings moves too.
#[test]
fn a_dragged_tile_takes_the_place_under_the_finger() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    for (hand, tile, place, expected) in [
        (Hand::Right, Sleep, Wifi, vec![Sleep, Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Settings]),
        (Hand::Left, Sleep, Refresh, vec![Wifi, DarkMode, TapTurns, Sleep, Refresh, Transfer, Exit, Settings]),
        (Hand::Right, Wifi, Refresh, vec![DarkMode, TapTurns, Refresh, Wifi, Transfer, Exit, Settings]),
        (Hand::Left, Exit, DarkMode, vec![Wifi, Exit, DarkMode, TapTurns, Refresh, Transfer, Settings]),
        (Hand::Right, Wifi, Settings, vec![DarkMode, TapTurns, Refresh, Transfer, Exit, Settings, Wifi]),
        (Hand::Left, Settings, Wifi, vec![Settings, Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit]),
    ] {
        store.update_settings(|s| s.set_hand(hand)).unwrap();
        set(&store, &SEVEN);
        let mut b = Bench::new(&store, PageId::TopDrawer);
        let saves = store.settings_saves();
        let (from, to) = (on(&b, tile), on(&b, place));
        hold(&mut b, from, to);
        assert_eq!((shows(&b), page(&b).picked), (expected.clone(), Some(tile)), "{tile:?} on {place:?}");
        assert_eq!(store.settings_saves(), saves, "not before the finger lifts");
        b.gesture(Gesture::Cancel(to));
        assert_eq!((shows(&b), store.settings().drawer_tiles), (expected.clone(), expected));
    }
}

/// So quick that only the end of it was seen: still a drag, also where quick
/// settings opens elsewhere.
#[test]
fn a_flick_on_a_tile_drags_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let (from, to) = (on(&b, Wifi), on_block(&b));
    b.gesture(Gesture::Down(from));
    b.gesture(Gesture::Swipe { dir: crate::ui::gesture::Direction::Down, from, to });
    assert_eq!(store.settings().drawer_tiles, SEVEN[1..]);
    assert!(!b.frame.allows_top_drawer(), "a swipe down here opens nothing");
}

/// Wherever the finger is, its tile is under it when that is a place for it,
/// and a finger that stays there changes nothing more, though the panel and the
/// block have changed their size: with a ninth tile the panel gets a third
/// column and loses a row. Lifting keeps what shows.
#[test]
fn a_still_finger_never_moves_a_tile() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &[]);
    for n in [1, 2, 7, 8, 9, 10, 11, 12] {
        let tiles: Vec<Tile> = Tile::ALL.into_iter().filter(|&k| k != Settings).take(n - 1).chain([Settings]).collect();
        set(&store, &tiles);
        let mut b = Bench::new(&store, PageId::TopDrawer);
        for tile in [Some(tiles[0]), (n < MAX_DRAWER_TILES).then_some(Ssh)].into_iter().flatten() {
            let from = on(&b, tile);
            let all =
                (0..b.screen.h).step_by(41).flat_map(|y| (0..b.screen.w).step_by(67).map(move |x| Point::new(x, y)));
            for p in all.collect::<Vec<_>>() {
                undrawn(&mut b, Gesture::Down(from));
                undrawn(&mut b, Gesture::Move(p));
                let (now, spot) = (shows(&b), layout(&b).cells.iter().position(|cell| cell.contains(p)));
                if let Some(i) = spot {
                    assert_eq!(now[i], tile, "{n} tiles, at {p:?}");
                }
                for _ in 0..2 {
                    undrawn(&mut b, Gesture::Move(p));
                    assert_eq!(shows(&b), now, "{n} tiles, {tile:?} at {p:?}");
                }
                undrawn(&mut b, Gesture::Cancel(Point::default()));
            }
        }
    }
}

/// The two cases above that are easy to get wrong, one by one: a ninth tile
/// dropped on the row that goes away when it comes, and the ninth leaving to a
/// block that is lower without it.
#[test]
fn the_panel_changes_its_columns_under_the_finger() {
    let dir = tempfile::tempdir().unwrap();
    let eight = [Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Sleep, Settings];
    let store = store_with(&dir, &eight);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let fourth_row = on(&b, Settings);
    let from = on(&b, About);
    hold(&mut b, from, fourth_row);
    let last_row = layout(&b).cells[6].y;
    assert!(layout(&b).cells.len() == 9 && fourth_row.y > last_row, "three rows now");
    assert!(shows(&b)[6..].contains(&About), "in the row nearest to the finger");
    let now = shows(&b);
    b.gesture(Gesture::Cancel(fourth_row));
    assert_eq!(store.settings().drawer_tiles, now);

    // And out again: the block grows upward under the finger, or shrinks.
    let (from, to) = (on(&b, About), on_block(&b));
    hold(&mut b, from, to);
    b.gesture(Gesture::Move(to));
    assert_eq!((shows(&b).len(), layout(&b).cells[7].y > last_row), (8, true));
    b.gesture(Gesture::Cancel(to));
    assert_eq!(store.settings().drawer_tiles.len(), 8);
}

/// What a tile makes the panel or the block bigger by is a place for it too,
/// once it is in there.
#[test]
fn a_tile_moves_on_in_what_grew_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let eight = [Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Sleep, Settings];
    let store = store_with(&dir, &eight);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let (panel, block) = (layout(&b).panel.rect(), layout(&b).block.rect());

    let (from, to) = (on(&b, About), on(&b, Settings));
    hold(&mut b, from, to);
    let third_column = layout(&b).cells[0].center();
    assert!(!panel.contains(third_column) && shows(&b)[0] != About);
    b.gesture(Gesture::Move(third_column));
    assert_eq!(shows(&b)[0], About);
    b.gesture(Gesture::Cancel(Point::default()));

    let (from, to) = (on(&b, Wifi), on_block(&b));
    hold(&mut b, from, to);
    let third_row = on_block(&b);
    assert!(!block.contains(third_row));
    b.gesture(Gesture::Move(third_row));
    assert_eq!(shows(&b), eight[1..]);
}

/// Taken out and back, a tile is where it was, and nothing is saved. Nor does a
/// drag that ends beside both blocks or is cut short by the app, by sleep or by
/// another touch, or Settings on the block. The tile stays picked.
#[test]
fn a_drag_that_comes_to_nothing_puts_all_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let saves = store.settings_saves();
    let (wifi, exit) = (on(&b, Wifi), on(&b, Exit));
    let (block, nowhere) = (on_block(&b), nowhere(&b));

    hold(&mut b, wifi, block);
    assert_eq!(shows(&b), SEVEN[1..]);
    let others = Order::read(&store).without(Wifi).unwrap().others();
    assert!(others.iter().map(|&k| Tile::ALL.iter().position(|&a| a == k)).is_sorted() && others.contains(&Wifi));
    b.gesture(Gesture::Move(nowhere));
    assert_eq!(shows(&b), SEVEN);
    b.gesture(Gesture::Move(wifi));
    b.gesture(Gesture::Cancel(wifi));
    drag(&mut b, wifi, nowhere);

    let settings = on(&b, Settings);
    drag(&mut b, settings, block);
    assert_eq!(page(&b).picked, Some(Settings));

    hold(&mut b, wifi, exit);
    b.gesture(Gesture::Cancel(Point::default()));
    assert_eq!((shows(&b), page(&b).picked), (SEVEN.to_vec(), Some(Wifi)));
    hold(&mut b, wifi, exit);
    b.frame.on_sleep();
    b.draw();
    assert_eq!(shows(&b), SEVEN);
    b.gesture(Gesture::Cancel(exit));
    hold(&mut b, wifi, exit);
    b.gesture(Gesture::Down(nowhere));
    b.gesture(Gesture::Tap(nowhere));
    assert_eq!((shows(&b), store.settings_saves()), (SEVEN.to_vec(), saves));
}

/// With twelve in the panel the others can still be picked, but have no button
/// and don't come in, and the page says so. The twelve still move, and one that
/// leaves makes room.
#[test]
fn a_full_panel_takes_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let twelve =
        [Wifi, Bluetooth, DarkMode, Orientation, Refresh, Transfer, Calibre, TapTurns, Sleep, Exit, Report, Settings];
    let store = store_with(&dir, &twelve);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let (about, wifi) = (on(&b, About), on(&b, Wifi));
    hold(&mut b, about, wifi);
    assert_eq!((shows(&b), page(&b).picked), (twelve.to_vec(), Some(About)));
    let says = |b: &Bench| {
        let (_, about) = page(b).words(page(b).picked, &mut TextRenderer::new(), &b.t, layout(b));
        about.unwrap().words().join(" ")
    };
    assert!(says(&b).contains("12 is the most. Take one out first."));
    b.gesture(Gesture::Cancel(wifi));
    assert_eq!((page(&b).button, store.settings().drawer_tiles), (None, twelve.to_vec()));

    let to = on(&b, Settings);
    drag(&mut b, wifi, to);
    assert_eq!(store.settings().drawer_tiles, [&twelve[1..], &twelve[..1]].concat());
    let p = page(&b).button.expect("Take it out").center();
    tap(&mut b, p);
    assert_eq!(store.settings().drawer_tiles, twelve[1..]);
    let (from, to) = (on(&b, About), on(&b, Bluetooth));
    drag(&mut b, from, to);
    assert_eq!(store.settings().drawer_tiles, [&[About], &twelve[1..]].concat());
}

/// Tiles this device can't use aren't listed or counted and keep their place in
/// what is saved, whatever moves around them. They come back when it can, even
/// while the page is open: a finger that is down then lets go.
#[test]
fn hidden_tiles_keep_their_place() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    set(&store, &[Bluetooth, Wifi, Sync, DarkMode, SwapPageButtons, Settings]);
    assert_eq!(summary(&store), "3 tiles");
    let order = Order::read(&store);
    for hidden in [Bluetooth, Sync, SwapPageButtons, PageAnimation, SwipeFlashes] {
        assert!(!order.shown().contains(&hidden) && !order.others().contains(&hidden), "{hidden:?}");
    }
    assert!(order.others().contains(&DeepBlacks));
    let color = Order::read(&store.clone().with_color(ColorMode::Color32));
    assert!(!color.others().contains(&DeepBlacks), "blacks are deeper on gray screens only");
    let more = Order::read(&store.clone().with_page_animation(true).with_page_buttons(true));
    assert!(more.others().contains(&PageAnimation) && more.others().contains(&SwipeFlashes));
    assert!(more.shown().contains(&SwapPageButtons));

    // Within the panel, in from the block at the end, and out.
    assert_eq!(order.placed(Wifi, 1).unwrap().saved(), [Bluetooth, Sync, DarkMode, SwapPageButtons, Wifi, Settings]);
    assert_eq!(
        order.placed(Sleep, 1).unwrap().saved(),
        [Bluetooth, Wifi, Sync, Sleep, DarkMode, SwapPageButtons, Settings]
    );
    let at_end = [Bluetooth, Wifi, Sync, DarkMode, SwapPageButtons, Settings, Sleep];
    assert_eq!(order.placed(Sleep, 3).unwrap().saved(), at_end);
    assert_eq!(order.without(DarkMode).unwrap().saved(), [Bluetooth, Wifi, Sync, SwapPageButtons, Settings]);

    let mut b = Bench::new(&store, PageId::TopDrawer);
    let (from, to) = (on(&b, Wifi), on(&b, Settings));
    hold(&mut b, from, to);
    store.set_has_bluetooth();
    with_cx(&b.t, b.screen, &mut false, |cx| b.frame.on_background(cx));
    let saves = store.settings_saves();
    b.gesture(Gesture::Cancel(to));
    assert_eq!(store.settings_saves(), saves);
    assert_eq!(Order::read(&store).shown(), [Bluetooth, Wifi, DarkMode, Settings]);
}

/// More tiles than there is room for: those that show are what a change saves,
/// so none turns up unasked when another leaves.
#[test]
fn a_tile_without_room_does_not_turn_up_later() {
    let dir = tempfile::tempdir().unwrap();
    let mut tiles = vec![Settings, Wifi, DarkMode, Orientation, Refresh, Transfer, Calibre, TapTurns, Sleep, Exit];
    tiles.extend([Report, Screenshot, Bluetooth, DeepBlacks]);
    let store = store_with(&dir, &tiles);
    let order = Order::read(&store);
    assert_eq!(order.shown(), tiles[..MAX_DRAWER_TILES]);
    assert_eq!(order.without(Wifi).unwrap().saved(), [&tiles[..1], &tiles[2..MAX_DRAWER_TILES]].concat());
}

/// The picked tile is black, and so is a dragged one. Only a move that changes
/// its place is drawn, and nothing asks for `Fast`, which would make the gray
/// around the tiles white. Where it was black on the way is cleaned up after.
#[test]
fn a_drag_is_drawn_only_when_the_tile_changes_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let corner = |r: Rect| Point::new(r.x + r.w / 2, r.y + 8);
    let gray = |b: &mut Bench, p: Point| b.shown().gray_data()[(p.y * 1236 + p.x) as usize];
    let (sleep, wifi) = (on(&b, Sleep), on(&b, Wifi));
    undrawn(&mut b, Gesture::Down(sleep));
    assert!(undrawn(&mut b, Gesture::Move(Point { x: sleep.x + 30, ..sleep })), "it is black");
    assert!(!undrawn(&mut b, Gesture::Move(Point { x: sleep.x + 60, ..sleep })));
    assert!(undrawn(&mut b, Gesture::Move(wifi)));
    let first = layout(&b).cells[0];
    assert_eq!(gray(&mut b, corner(first)), INK_FILL);
    assert!(!undrawn(&mut b, Gesture::Move(Point { x: wifi.x + 30, ..wifi })));
    let block = on_block(&b);
    assert!(undrawn(&mut b, Gesture::Move(block)));
    assert_ne!(gray(&mut b, corner(first)), INK_FILL);
    assert_eq!(page(&b).stains.len(), 2, "black in the block and in the panel");
    undrawn(&mut b, Gesture::Cancel(block));
    assert!(page(&b).stains.is_empty());
}

impl DrawerPage {
    /// What isn't inside its block, is under another part, or is cut.
    pub(super) fn fit_errors(&self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        let Some(layout) = &self.layout else { return vec!["not placed".into()] };
        let l10n = self.store.l10n();
        let (panel, block) = (layout.panel.rect(), layout.block.rect());
        let n = self.order.shown().len();
        let mut errors = Vec::new();
        let mut check = |ok: bool, what: String| {
            if !ok {
                errors.push(format!("with {n} tiles {what}"));
            }
        };
        check(self.area.contains_rect(&panel) && self.area.contains_rect(&block), "a block leaves the page".into());
        check(panel.intersect(&block).is_none(), "the blocks meet".into());
        check(self.tiles.len() == n + self.order.others().len(), "a tile is missing".into());
        for (i, (tile, button)) in self.tiles.iter().enumerate() {
            let r = button.rect();
            check(if i < n { panel } else { block }.contains_rect(&r), format!("{tile:?} leaves its block"));
            let least = t.sizes.icon + t.sizes.gap + t.text.tile_label.line;
            check(r.h >= least, format!("{tile:?} is {} high, of {least}", r.h));
            let (needs, room) = button.label_fit(t, text);
            check(needs <= room, format!("{tile:?} needs {needs} of {room}"));
        }
        let title = text.width(&PageId::TopDrawer.heading(l10n), t.text.page_title.style);
        check(title <= layout.title.w as f32, format!("the title needs {title} of {}", layout.title.w));
        let label = text.width(&l10n.t("drawer-edit-out"), t.text.status.style);
        check(label <= layout.block_label.w as f32, format!("the block's name needs {label}"));
        let upright = self.screen.h > self.screen.w;
        for part in [layout.title, layout.text] {
            check(part.is_empty() || part.intersect(&panel).is_none(), format!("{part:?} is under the panel"));
            check(part.is_empty() || part.intersect(&block).is_none(), format!("{part:?} is under the block"));
        }
        // With no tile picked, and with each.
        for picked in [None].into_iter().chain(self.tiles.iter().map(|&(tile, _)| Some(tile))) {
            let (lines, about) = self.words(picked, text, t, layout);
            // Only a low screen on its side has no room for all it says.
            check(
                picked.is_some() || !upright || lines.iter().any(|line| line.1 == INK_SOFT),
                "the text is cut".into(),
            );
            let Some(about) = about else { continue };
            let what = format!("what {:?} does", picked.unwrap());
            let r = about.rect;
            let room = Rect { y: layout.title.bottom(), h: self.area.bottom() - layout.title.bottom(), ..self.area };
            check(room.contains_rect(&r), format!("{what} leaves the page: {r:?}"));
            for other in [panel, block].into_iter().chain(lines.iter().map(|line| line.2)) {
                check(r.intersect(&other).is_none(), format!("{what} meets {other:?}: {r:?}"));
            }
            if let Some(button) = about.button() {
                let apart = button.inset(-t.sizes.gap);
                check(apart.intersect(&panel).is_none(), format!("the button for {picked:?} touches the panel"));
                check(apart.intersect(&block).is_none(), format!("the button for {picked:?} touches the block"));
            }
            let cut = about.cut(text, t, l10n);
            check(cut.is_empty(), format!("{what} is cut: {cut:?}"));
        }
        errors
    }
}

/// Every number of tiles fits every kind of screen, for both hands, with
/// everything a device can have.
#[test]
fn any_number_of_tiles_fits_every_screen() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN).with_page_buttons(true).with_page_animation(true);
    store.update_settings(|s| s.progress_sync.on = true).unwrap();
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for (w, h, dpi) in SCREENS.into_iter().chain([(1236, 1648, 300), (1648, 1236, 300), (2480, 1860, 300)]) {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for n in 1..=MAX_DRAWER_TILES {
            let hand = if n % 2 == 0 { Hand::Left } else { Hand::Right };
            let others = Tile::ALL.into_iter().filter(|&k| k != Settings);
            let tiles: Vec<Tile> = others.take(n - 1).chain([Settings]).collect();
            store.update_settings(|s| s.set_hand(hand)).unwrap();
            set(&store, &tiles);
            let mut frame = SettingsFrame::at(&t, screen, env(&store), PageId::TopDrawer);
            errors.extend(frame.fit_errors(&mut text, &t));
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
}
