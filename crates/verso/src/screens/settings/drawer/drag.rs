//! A tile that follows the finger, and where it would stay.
//!
//! Its place is the cell under the finger, counted in the panel as it is with
//! the tile in it. As the tile comes and goes, the panel and the block change
//! their size under the finger: with a ninth tile the panel gets wider, but
//! lower. A finger that stays still must not change them back. So both count
//! where they were before the drag, and where they are now only as long as the
//! tile is in them.
use crate::geom::Point;
use crate::screens::top_drawer::Tile;

use super::layout::Layout;
use super::order::Order;

/// Where the finger is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    /// On the panel's tile with this number.
    Panel(usize),
    Block,
    Elsewhere,
}

pub(super) struct Drag {
    tile: Tile,
    was_in_panel: bool,
    /// With the tile in the panel, and with it in the block.
    within: Layout,
    without: Layout,
    spot: Spot,
    /// The tiles with it there. None while they are as before.
    now: Option<Order>,
}

impl Drag {
    pub(super) fn new(tile: Tile, was_in_panel: bool, within: Layout, without: Layout) -> Self {
        Self { tile, was_in_panel, within, without, spot: Spot::Elsewhere, now: None }
    }

    pub(super) fn now(&self) -> Option<&Order> {
        self.now.as_ref()
    }

    /// The finger is at `p`. True when that changes the tiles, which were in
    /// `order` before.
    pub(super) fn follow(&mut self, p: Point, order: &Order) -> bool {
        self.spot = self.spot_at(p);
        let now = match self.spot {
            Spot::Panel(at) => order.placed(self.tile, at),
            Spot::Block => order.without(self.tile),
            Spot::Elsewhere => None,
        };
        let changed = now != self.now;
        self.now = now;
        changed
    }

    fn spot_at(&self, p: Point) -> Spot {
        let before = if self.was_in_panel { &self.within } else { &self.without };
        let is_in_panel = matches!(self.spot, Spot::Panel(_)) && self.within.panel.contains(p);
        if before.panel.contains(p) || is_in_panel {
            return Spot::Panel(self.within.cell_at(p));
        }
        let is_in_block = self.spot == Spot::Block && self.without.block.rect().contains(p);
        if before.block.rect().contains(p) || is_in_block { Spot::Block } else { Spot::Elsewhere }
    }
}
