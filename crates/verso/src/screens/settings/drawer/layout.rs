//! Where the panel, the block and the text at the top are: the panel on the
//! side of the hand, as quick settings opens there, and the block of the other
//! tiles on the bottom bar. Upright the block is as wide as the screen; on its
//! side it stands beside the panel. Where the screen is too low, the tiles of
//! both get lower alike. What is said of the picked tile stands on the block
//! (`about.rs`).
use crate::geom::{Point, Rect};
use crate::screens::top_drawer::{TopDrawer, columns, width};
use crate::ui::theme::Theme;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};

use super::about;

/// The page's text: its top under the status bar's, and the height of a line.
const TEXT_TOP_MM: f32 = 15.1;
const TEXT_LINE_MM: f32 = 3.9;
/// Tiles beside each other in the block, at least, and how wide they are when
/// there is room for more.
const BLOCK_COLUMNS: usize = 4;
const BLOCK_TILE_MM: f32 = 24.3;

pub(super) struct Layout {
    pub(super) side: Side,
    pub(super) title: Rect,
    /// Down to the block.
    pub(super) text: Rect,
    pub(super) text_line: i32,
    pub(super) panel: SidePanel,
    pub(super) cells: Vec<Rect>,
    pub(super) block: Block,
    pub(super) block_label: Rect,
    pub(super) block_cells: Vec<Rect>,
}

/// The block of the tiles that aren't in the panel.
pub(super) enum Block {
    /// As wide as the screen.
    Across(Rect),
    Beside(SidePanel),
}

impl Block {
    pub(super) fn rect(&self) -> Rect {
        match self {
            Block::Across(rect) => *rect,
            Block::Beside(panel) => panel.rect(),
        }
    }
}

/// `n` cells of height `h` in rows of `columns`, from the top of `area`.
fn grid(area: Rect, columns: usize, h: i32, gap: i32, n: usize) -> Vec<Rect> {
    let row = |i: usize| Rect { y: area.y + (i / columns) as i32 * (h + gap), h, ..area };
    (0..n).map(|i| row(i).column(columns, gap, i % columns)).collect()
}

fn gaps(rows: usize, gap: i32) -> i32 {
    (rows as i32 - 1).max(0) * gap
}

impl Layout {
    /// For `inside` tiles in the panel and `outside` in the block. `area` is
    /// the screen between the bars.
    pub(super) fn new(side: Side, area: Rect, screen: Rect, inside: usize, outside: usize, t: &Theme) -> Self {
        let s = &t.sizes;
        let (gap, pad) = (s.gap, s.pad_panel);
        let wide = screen.w > screen.h;
        let in_columns = columns(wide, inside);
        let panel_w = width(wide, in_columns, t);
        let block_w = if wide { area.w - panel_w - s.gap_row } else { area.w };
        let block_tile = if wide { s.tile_w } else { t.mm(BLOCK_TILE_MM) };
        let fit = (block_w - 2 * pad + gap) / (block_tile + gap);
        let block_columns = if wide { fit.max(1) as usize } else { BLOCK_COLUMNS.max(fit as usize) };
        let block_rows = outside.div_ceil(block_columns).max(1);
        let head = t.text.status.line + gap;
        let (title_y, text_y) = (screen.y + s.title_y, screen.y + t.mm(TEXT_TOP_MM));

        // Rows as in quick settings: one tile alone is lower than the others.
        let counts = TopDrawer::rows_of(in_columns, inside);
        let row_h = |tiles: usize, h: i32| if tiles == 1 { h * s.nav_h / s.tile_h_quick } else { h };
        let in_rows = |h: i32| counts.iter().map(|&tiles| row_h(tiles, h)).collect::<Vec<_>>();
        let panel_h = |h: i32| 2 * pad + in_rows(h).iter().sum::<i32>() + gaps(counts.len(), gap);
        let block_h = |h: i32| 2 * pad + head + block_rows as i32 * h + gaps(block_rows, gap);
        // The highest tiles with which both fit, the block below `top`.
        let tile_h = |top: i32| {
            let fits = |h: &i32| match wide {
                true => panel_h(*h) <= area.h && block_h(*h) <= area.bottom() - top,
                false => panel_h(*h) + s.gap_row + block_h(*h) <= area.h,
            };
            (1..=s.tile_h_quick).rev().find(fits).unwrap_or(1)
        };
        // Beside the panel the text gives way before a tile is cut.
        let least = s.icon + gap + t.text.tile_label.line;
        let mut h = tile_h(title_y + t.target + about::room(t));
        if h < least {
            h = tile_h(title_y + t.target);
        }

        let panel = SidePanel::new(side, From::Top, panel_w, panel_h(h), area, t);
        let block = if wide {
            Block::Beside(SidePanel::new(side.across(), From::Bottom, block_w, block_h(h), area, t))
        } else {
            Block::Across(area.split_bottom(block_h(h)).0)
        };
        let inner = block.rect().inset(pad);
        let label = Rect { h: t.text.status.line, ..inner }.inset_xy(gap / 2, 0);
        let free = match side {
            Side::Left => Rect { x: panel.rect().right(), w: area.right() - panel.rect().right(), ..area },
            Side::Right => Rect { w: panel.rect().x - area.x, ..area },
        };
        let free = free.inset_xy(s.margin_page, 0);
        let rows = panel.rows(&in_rows(h), t);
        Self {
            side,
            title: Rect::new(free.x, title_y, free.w, t.target),
            text: Rect::new(free.x, text_y, free.w, block.rect().y - gap - text_y),
            text_line: t.mm(TEXT_LINE_MM),
            cells: rows.iter().zip(counts).flat_map(|(row, tiles)| row.columns(tiles, gap)).collect(),
            panel,
            block_cells: grid(inner.split_top(head).1, block_columns, h, gap, outside),
            block_label: label,
            block,
        }
    }

    /// The panel's tile under `p`, or the one nearest to it.
    pub(super) fn cell_at(&self, p: Point) -> usize {
        let beside = |from: i32, to: i32, at: i32| (from - at).max(at - to + 1).max(0);
        let off = |r: &Rect| (beside(r.y, r.bottom(), p.y), beside(r.x, r.right(), p.x));
        self.cells.iter().enumerate().min_by_key(|(_, cell)| off(cell)).map_or(0, |(i, _)| i)
    }
}
