//! The saved tiles and the changes the page makes to them. Tiles that this
//! device can't use aren't shown and keep their place in the saved list.
use crate::gfx::ColorMode;
use crate::screens::top_drawer::{Tile, TileSupport, shown_tiles};
use crate::store::{MAX_DRAWER_TILES, Store};

/// The tiles this device can show.
fn support(store: &Store) -> TileSupport {
    TileSupport {
        bluetooth: store.has_bluetooth(),
        page_animation: store.has_page_animation(),
        swipe_flashes: store.has_page_animation(),
        page_buttons: store.has_page_buttons(),
        deep_blacks: store.color_mode() == ColorMode::Gray8,
        sync: store.settings().progress_sync.on,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Order {
    saved: Vec<Tile>,
    support: TileSupport,
}

impl Order {
    pub(super) fn read(store: &Store) -> Self {
        Self { saved: store.settings().drawer_tiles, support: support(store) }
    }

    /// The panel's tiles.
    pub(super) fn shown(&self) -> Vec<Tile> {
        shown_tiles(&self.saved, self.support)
    }

    /// The device's other tiles, in `Tile::ALL` order.
    pub(super) fn others(&self) -> Vec<Tile> {
        let shown = self.shown();
        Tile::ALL.into_iter().filter(|&t| !shown.contains(&t) && self.support.has(t)).collect()
    }

    pub(super) fn is_full(&self) -> bool {
        self.shown().len() >= MAX_DRAWER_TILES
    }

    /// What is saved, without `tile` and without what the panel has no room
    /// for: a tile that isn't seen here must not turn up when another leaves.
    fn rest(&self, tile: Tile) -> Vec<Tile> {
        let shown = self.shown();
        let kept = |k: Tile| k != tile && (shown.contains(&k) || !self.support.has(k));
        self.saved.iter().copied().filter(|&k| kept(k)).collect()
    }

    /// The tiles without `tile`; None for Settings, which stays.
    pub(super) fn without(&self, tile: Tile) -> Option<Vec<Tile>> {
        (tile != Tile::Settings && self.shown().contains(&tile)).then(|| self.rest(tile))
    }

    /// The tiles with `tile` before the panel's tile `at`, or after its last;
    /// the others move along. None when that changes nothing, or when the panel
    /// is full.
    pub(super) fn placed(&self, tile: Tile, at: usize) -> Option<Vec<Tile>> {
        let shown = self.shown();
        match shown.iter().position(|&k| k == tile) {
            Some(from) if at == from || at == from + 1 => return None,
            None if self.is_full() => return None,
            _ => {}
        }
        let mut tiles = self.rest(tile);
        let place = |tiles: &[Tile], tile: Tile| tiles.iter().position(|&k| k == tile);
        let before = shown.iter().skip(at).find(|&&k| k != tile);
        let after = shown.iter().rfind(|&&k| k != tile);
        let index = match before {
            Some(&next) => place(&tiles, next),
            None => after.and_then(|&last| place(&tiles, last)).map(|i| i + 1),
        };
        tiles.insert(index.unwrap_or(tiles.len()), tile);
        Some(tiles)
    }
}
