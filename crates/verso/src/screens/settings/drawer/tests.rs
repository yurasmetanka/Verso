//! Moving tiles: by dragging, by tapping, and what neither changes. That the
//! page fits every screen is in `settings/tests.rs`, with `fit_errors` here for
//! every number of tiles.
use super::super::frame::SettingsFrame;
use super::super::testing::{env, with_cx};
use super::super::tests::Bench;
use super::*;
use crate::gfx::ColorMode;
use crate::platform::Update;
use crate::screens::Screen;
use crate::store::{Hand, MAX_DRAWER_TILES};
use crate::ui::fit::SCREENS;
use crate::ui::theme::PAPER;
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

/// Where the tiles and the lines are when `store`'s tiles show.
struct Spots {
    page: DrawerPage,
}

impl Spots {
    fn new(b: &Bench, store: &Store) -> Self {
        let mut page = DrawerPage::new(store);
        page.place_fill(b.screen, b.frame.panel_area(), &b.t);
        Self { page }
    }

    fn layout(&self) -> &Layout {
        self.page.layout.as_ref().unwrap()
    }

    fn tile(&self, tile: Tile) -> Point {
        self.page.tiles.iter().find(|(k, _)| *k == tile).expect("shown").1.rect().center()
    }

    /// Near the left or the right edge of `tile`.
    fn beside(&self, tile: Tile, after: bool) -> Point {
        let r = self.page.tiles.iter().find(|(k, _)| *k == tile).expect("shown").1.rect();
        Point::new(if after { r.right() - 5 } else { r.x + 5 }, r.center().y)
    }

    /// On the block's name, where no tile is.
    fn block(&self) -> Point {
        self.layout().block_label.center()
    }

    /// Right of the last tile, at the edge of the panel.
    fn empty(&self) -> Point {
        let last = self.layout().cells.last().unwrap();
        Point::new(self.layout().panel.rect().right() - 10, last.center().y)
    }

    /// Neither in the panel nor in the block.
    fn nowhere(&self) -> Point {
        self.layout().title.center()
    }
}

fn drag(b: &mut Bench, from: Point, to: Point) {
    hold(b, from, to);
    b.gesture(Gesture::End(to));
}

/// The finger is still down at `to`.
fn hold(b: &mut Bench, from: Point, to: Point) {
    for g in [Gesture::Down(from), Gesture::LongPress(from), Gesture::Move(to)] {
        b.gesture(g);
    }
}

fn tap(b: &mut Bench, p: Point) {
    b.gesture(Gesture::Down(p));
    b.gesture(Gesture::Tap(p));
}

/// A dragged tile goes into the gap the finger is nearest to, and the others
/// move along: from the block and within the panel, both ways, before the first
/// tile and after the last. Settings moves too. The other hand and a device on
/// its side only change where the tiles are.
#[test]
fn a_dragged_tile_is_put_where_the_line_is() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    for hand in [Hand::Right, Hand::Left] {
        store.update_settings(|s| s.set_hand(hand)).unwrap();
        for (tile, next_to, after, expected) in [
            (Sleep, Wifi, false, vec![Sleep, Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Settings]),
            (Sleep, TapTurns, true, vec![Wifi, DarkMode, TapTurns, Sleep, Refresh, Transfer, Exit, Settings]),
            (Sleep, Refresh, false, vec![Wifi, DarkMode, TapTurns, Sleep, Refresh, Transfer, Exit, Settings]),
            (Sleep, Settings, true, vec![Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit, Settings, Sleep]),
            (Wifi, Refresh, true, vec![DarkMode, TapTurns, Refresh, Wifi, Transfer, Exit, Settings]),
            (Exit, DarkMode, false, vec![Wifi, Exit, DarkMode, TapTurns, Refresh, Transfer, Settings]),
            (Settings, Wifi, false, vec![Settings, Wifi, DarkMode, TapTurns, Refresh, Transfer, Exit]),
        ] {
            set(&store, &SEVEN);
            let mut b = Bench::new(&store, PageId::TopDrawer);
            let spots = Spots::new(&b, &store);
            drag(&mut b, spots.tile(tile), spots.beside(next_to, after));
            assert_eq!(store.settings().drawer_tiles, expected, "{tile:?} by {next_to:?}, {hand:?}");
        }
    }
}

/// Dragged to the block a tile leaves the panel, but Settings doesn't. A drag
/// that ends elsewhere, in its own place, without moving, or that sleep or a
/// second touch cuts short changes nothing, nor does a swipe that was no hold.
#[test]
fn a_tile_leaves_through_the_block_and_nothing_else_changes_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let spots = Spots::new(&b, &store);
    let saves = store.settings_saves();
    let (wifi, sleep) = (spots.tile(Wifi), spots.tile(Sleep));
    drag(&mut b, wifi, spots.nowhere());
    drag(&mut b, wifi, spots.beside(Wifi, true));
    drag(&mut b, sleep, spots.block());
    drag(&mut b, spots.tile(Settings), spots.block());
    b.gesture(Gesture::Down(wifi));
    b.gesture(Gesture::LongPress(wifi));
    b.gesture(Gesture::End(wifi));
    hold(&mut b, wifi, spots.tile(Exit));
    b.frame.on_sleep();
    b.gesture(Gesture::End(spots.tile(Exit)));
    hold(&mut b, wifi, spots.tile(Exit));
    b.gesture(Gesture::Cancel(spots.tile(Exit)));
    // From the panel's top down, as quick settings opens elsewhere.
    b.gesture(Gesture::Down(wifi));
    b.gesture(Gesture::Move(spots.block()));
    b.gesture(Gesture::Swipe { dir: crate::ui::gesture::Direction::Down, from: wifi, to: spots.block() });
    assert_eq!((store.settings_saves(), store.settings().drawer_tiles), (saves, SEVEN.to_vec()));
    assert!(!b.frame.allows_top_drawer(), "a swipe down here opens nothing");

    drag(&mut b, wifi, spots.block());
    assert_eq!(store.settings().drawer_tiles, SEVEN[1..]);
    // It is where it always is among the others.
    let others = Order::read(&store).others();
    assert!(others.iter().map(|&k| Tile::ALL.iter().position(|&a| a == k)).is_sorted() && others.contains(&Wifi));
}

/// A tap picks a tile. The next goes before the tapped tile, to the end on an
/// empty place, or out on the block. The black tile again, a tap elsewhere, and
/// Settings on the block change nothing; another tile of the block is picked
/// instead.
#[test]
fn tapping_moves_a_tile_as_dragging_does() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let run = |taps: &dyn Fn(&Spots) -> Vec<Point>| {
        set(&store, &SEVEN);
        let mut b = Bench::new(&store, PageId::TopDrawer);
        let spots = Spots::new(&b, &store);
        taps(&spots).into_iter().for_each(|p| tap(&mut b, p));
        store.settings().drawer_tiles
    };
    let same = SEVEN.to_vec();
    let before_refresh = vec![Wifi, DarkMode, TapTurns, Sleep, Refresh, Transfer, Exit, Settings];
    // Anywhere on the tile, also right of its middle.
    assert_eq!(run(&|s| vec![s.tile(Sleep), s.beside(Refresh, true)]), before_refresh);
    let at_end = vec![DarkMode, TapTurns, Refresh, Transfer, Exit, Settings, Wifi];
    assert_eq!(run(&|s| vec![s.tile(Wifi), s.empty()]), at_end);
    let under = |s: &Spots| Point { y: s.layout().panel.rect().bottom() - 5, ..s.beside(Settings, false) };
    assert_eq!(run(&|s| vec![s.tile(Wifi), under(s)]), at_end);
    assert_eq!(run(&|s| vec![s.tile(Wifi), s.block()]), SEVEN[1..]);
    assert_eq!(run(&|s| vec![s.tile(Wifi), s.tile(Sleep)]), SEVEN[1..], "a tile there counts as the block");
    assert_eq!(run(&|s| vec![s.tile(About), s.tile(Sleep), s.tile(Refresh)]), before_refresh);
    assert_eq!(run(&|s| vec![s.tile(Settings), s.block()]), same);
    for let_be in [Spots::nowhere, |s: &Spots| s.tile(Sleep)] {
        // Nothing is picked after it: the next tap only picks.
        assert_eq!(run(&|s| vec![s.tile(Sleep), let_be(s), s.tile(Refresh)]), same);
    }
}

/// With twelve in the panel the others are gray and can't come in, and the page
/// says so; the twelve still move, and one that leaves makes room.
#[test]
fn a_full_panel_takes_no_more() {
    let dir = tempfile::tempdir().unwrap();
    let twelve =
        [Wifi, Bluetooth, DarkMode, Orientation, Refresh, Transfer, Calibre, TapTurns, Sleep, Exit, Report, Settings];
    let store = store_with(&dir, &twelve);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let spots = Spots::new(&b, &store);
    let l10n = store.l10n();
    assert_eq!(spots.page.words(l10n)[0].0, "12 is the most. Take one out first.");
    assert!(spots.page.tiles[MAX_DRAWER_TILES..].iter().all(|(_, button)| button.dimmed));
    drag(&mut b, spots.tile(About), spots.tile(Wifi));
    tap(&mut b, spots.tile(About));
    tap(&mut b, spots.tile(Wifi));
    assert_eq!(store.settings().drawer_tiles, twelve, "Wi-Fi was only picked");
    tap(&mut b, spots.empty());
    assert_eq!(store.settings().drawer_tiles, [&twelve[1..], &twelve[..1]].concat());
    let spots = Spots::new(&b, &store);
    drag(&mut b, spots.tile(Report), spots.block());
    let spots = Spots::new(&b, &store);
    assert!(!spots.page.order.is_full());
    drag(&mut b, spots.tile(About), spots.beside(Wifi, false));
    assert_eq!(store.settings().drawer_tiles.len(), MAX_DRAWER_TILES);
    assert!(store.settings().drawer_tiles.contains(&About));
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
    assert_eq!(order.placed(Wifi, 2).unwrap(), [Bluetooth, Sync, DarkMode, SwapPageButtons, Wifi, Settings]);
    assert_eq!(order.placed(Sleep, 1).unwrap(), [Bluetooth, Wifi, Sync, Sleep, DarkMode, SwapPageButtons, Settings]);
    let at_end = [Bluetooth, Wifi, Sync, DarkMode, SwapPageButtons, Settings, Sleep];
    assert_eq!(order.placed(Sleep, 3).unwrap(), at_end);
    assert_eq!(order.without(DarkMode).unwrap(), [Bluetooth, Wifi, Sync, SwapPageButtons, Settings]);

    let mut b = Bench::new(&store, PageId::TopDrawer);
    let spots = Spots::new(&b, &store);
    hold(&mut b, spots.tile(Wifi), spots.beside(Settings, true));
    store.set_has_bluetooth();
    with_cx(&b.t, b.screen, &mut false, |cx| b.frame.on_background(cx));
    let saves = store.settings_saves();
    b.gesture(Gesture::End(spots.beside(Settings, true)));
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
    assert_eq!(order.without(Wifi).unwrap(), [&tiles[..1], &tiles[2..MAX_DRAWER_TILES]].concat());
}

/// A tile turns black when it can be dragged, not before, and then the line
/// follows the finger. Both are refreshed in `Fast`, but not the gray the line
/// has left: `Fast` would make it white. When the tile lands nothing asks for
/// `Fast`, so the blocks get their one clean refresh.
#[test]
fn a_drag_shows_the_tile_and_the_line_in_fast() {
    use crate::gfx::{Canvas, IconRenderer};
    let dir = tempfile::tempdir().unwrap();
    let store = store_with(&dir, &SEVEN);
    let mut b = Bench::new(&store, PageId::TopDrawer);
    let spots = Spots::new(&b, &store);
    let width = b.screen.w;
    let at = |canvas: &Canvas, p: Point| canvas.gray_data()[(p.y * width + p.x) as usize];
    let shot = |b: &mut Bench| {
        let (mut canvas, mut text, mut icons) =
            (Canvas::new(b.screen.w as u32, b.screen.h as u32), TextRenderer::new(), IconRenderer::default());
        let mut hints = Vec::new();
        b.frame.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &b.t, &mut hints));
        (canvas, hints)
    };
    let sleep = spots.beside(Sleep, true);
    b.gesture(Gesture::Down(sleep));
    let (canvas, hints) = shot(&mut b);
    assert!(at(&canvas, sleep) == PAPER && hints.is_empty(), "only touched");
    b.gesture(Gesture::LongPress(sleep));
    assert_eq!(at(&shot(&mut b).0, sleep), INK_FILL, "held");
    b.gesture(Gesture::Move(spots.beside(Wifi, true)));
    let (canvas, dragging) = shot(&mut b);
    let line = spots.layout().gap_at(spots.beside(Wifi, true)).unwrap().1;
    let mode = |hints: &[Update], p: Point| hints.iter().filter(|h| h.rect.contains(p)).map(|h| h.mode).max();
    assert_eq!([line.center(), sleep].map(|p| mode(&dragging, p)), [Some(RefreshMode::Fast); 2]);
    assert_eq!(at(&canvas, line.center()), INK_FILL);
    let (on, off) = ((INK_FILL, Some(RefreshMode::Fast)), (BAR, Some(RefreshMode::Ui)));
    for (to, shows) in [(spots.nowhere(), off), (spots.beside(Wifi, true), on), (spots.beside(Wifi, false), off)] {
        // Not `Bench::gesture`: the first draw after the move is the one that asks.
        with_cx(&b.t, b.screen, &mut false, |cx| {
            b.frame.on_gesture(Gesture::Move(to), cx);
        });
        let (canvas, dragging) = shot(&mut b);
        assert_eq!((at(&canvas, line.center()), mode(&dragging, line.center())), shows, "{to:?}");
    }
    b.gesture(Gesture::Move(spots.beside(Wifi, true)));
    b.gesture(Gesture::End(spots.beside(Wifi, true)));
    assert!(shot(&mut b).1.is_empty());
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
        let grays: Vec<u8> = self.text_lines(text, t, l10n, layout).iter().map(|line| line.1).collect();
        // Only a low screen on its side has no room for all it says; that the
        // panel is full it always says.
        let upright = self.screen.h > self.screen.w;
        check(grays.contains(&INK_SOFT) || !upright, "how to move them is left out".into());
        check(grays.contains(&INK) || !(upright || self.order.is_full()), "what it says is left out".into());
        for part in [layout.title, layout.text] {
            check(part.is_empty() || part.intersect(&panel).is_none(), format!("{part:?} is under the panel"));
            check(part.is_empty() || part.intersect(&block).is_none(), format!("{part:?} is under the block"));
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
