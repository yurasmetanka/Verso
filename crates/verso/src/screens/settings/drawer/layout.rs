//! Where everything on the page is: the panel at the top on the side of the
//! hand, as quick settings opens there, and the block of the other tiles on the
//! bottom bar. Upright the block is as wide as the screen; on its side it stands
//! beside the panel. Where the screen is too low, the tiles of both get lower
//! alike.
use crate::geom::{Point, Rect};
use crate::screens::top_drawer::{columns, width};
use crate::ui::theme::Theme;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};

/// The page's text: its top under the status bar's, its width and the height
/// of a line.
const TEXT_TOP_MM: f32 = 16.1;
const TEXT_W_MM: f32 = 57.6;
const TEXT_LINE_MM: f32 = 4.06;
/// Tiles beside each other in the block, at least, and how wide they are when
/// there is room for more.
const BLOCK_COLUMNS: usize = 4;
const BLOCK_TILE_MM: f32 = 24.3;
/// Lines of text that stay above a block beside the panel.
const LINES_BESIDE: i32 = 2;
/// The line that shows where a tile will go.
const LINE_MM: f32 = 0.85;

pub(super) struct Layout {
    pub(super) title: Rect,
    /// Down to the block.
    pub(super) text: Rect,
    pub(super) text_line: i32,
    pub(super) panel: SidePanel,
    pub(super) cells: Vec<Rect>,
    pub(super) block: Block,
    pub(super) block_label: Rect,
    /// One more than there are tiles, for the first that comes to an empty block.
    pub(super) block_cells: Vec<Rect>,
    line_w: i32,
    gap: i32,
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

fn grid_h(rows: usize, h: i32, gap: i32) -> i32 {
    rows as i32 * h + (rows as i32 - 1).max(0) * gap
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
        let (in_rows, block_rows) = (inside.div_ceil(in_columns), outside.div_ceil(block_columns).max(1));
        let head = t.text.status.line + gap;
        let (title_y, text_y) = (screen.y + s.title_y, screen.y + t.mm(TEXT_TOP_MM));
        let text_line = t.mm(TEXT_LINE_MM);

        let panel_h = |h| 2 * pad + grid_h(in_rows, h, gap);
        let block_h = |h| 2 * pad + head + grid_h(block_rows, h, gap);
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
        let mut h = tile_h(text_y + LINES_BESIDE * text_line + gap);
        if h < least {
            h = tile_h(title_y + t.target);
        }

        let panel = SidePanel::new(side, From::Top, panel_w, panel_h(h), area, t);
        let block = if wide {
            let other = if side == Side::Left { Side::Right } else { Side::Left };
            Block::Beside(SidePanel::new(other, From::Bottom, block_w, block_h(h), area, t))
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
        let text_w = if wide { free.w } else { free.w.min(t.mm(TEXT_W_MM)) };
        Self {
            title: Rect::new(free.x, title_y, free.w, t.target),
            text: Rect::new(free.x, text_y, text_w, block.rect().y - gap - text_y),
            text_line,
            cells: grid(panel.rect().inset(pad), in_columns, h, gap, inside),
            panel,
            block_cells: grid(inner.split_top(head).1, block_columns, h, gap, outside.max(1)),
            block_label: label,
            block,
            line_w: t.mm(LINE_MM),
            gap,
        }
    }

    /// The line in the gap before `cell`, or after it.
    fn line(&self, cell: Rect, after: bool) -> Rect {
        let x = if after { cell.right() + self.gap / 2 } else { cell.x - self.gap / 2 };
        Rect { x: x - self.line_w / 2, w: self.line_w, ..cell }
    }

    /// The gap in the panel nearest to `p`: the tile it is before (or their
    /// number, after the last one), and its line. None outside the panel.
    pub(super) fn gap_at(&self, p: Point) -> Option<(usize, Rect)> {
        if !self.panel.contains(p) {
            return None;
        }
        let off_row = |cell: &Rect| (cell.center().y - p.y).abs();
        let row = self.cells.iter().min_by_key(|cell| off_row(cell))?.y;
        let gaps = self.cells.iter().enumerate().filter(|(_, cell)| cell.y == row);
        gaps.flat_map(|(i, &cell)| [(i, self.line(cell, false)), (i + 1, self.line(cell, true))])
            .min_by_key(|(_, line)| (line.center().x - p.x).abs())
    }

    /// The line at the end of the block, which has `outside` tiles.
    pub(super) fn block_end(&self, outside: usize) -> Rect {
        self.line(self.block_cells[outside.saturating_sub(1)], outside > 0)
    }
}
