//! Placing the drawer from the screen size: the rows of tiles, the light
//! under them, and the rotation panel in the tiles' place.

use super::*;

/// Tiles in two columns; more take three.
const TWO_COLUMNS_MAX: usize = 8;

/// The columns of a panel with this many tiles, on an upright or a `wide`
/// screen.
pub fn columns(wide: bool, tiles: usize) -> usize {
    if wide || tiles > TWO_COLUMNS_MAX { 3 } else { 2 }
}

/// The panel's width with those columns.
pub fn width(wide: bool, columns: usize, t: &Theme) -> i32 {
    SidePanel::width_with_light(wide, columns as i32, t)
}

impl TopDrawer {
    /// How many tiles each row has. An odd last tile takes its whole row, and
    /// the last two of three columns share theirs.
    fn rows_of(columns: usize, tiles: usize) -> Vec<usize> {
        (0..tiles).step_by(columns).map(|i| columns.min(tiles - i)).collect()
    }

    /// Lays out the panel for the tiles and the light it has. Every row has
    /// its own height; on a screen too low for them `SidePanel::rows` shrinks
    /// the rows alike and keeps the gaps.
    pub(super) fn place(&mut self, t: &Theme) {
        let s = &t.sizes;
        let page = self.screen.split_top(s.status_h).1;
        let kinds = self.tile_kinds();
        let wide = self.screen.w > self.screen.h;
        let columns = columns(wide, kinds.len());
        let width = width(wide, columns, t);
        let gap_mm = if wide { 1.4 } else { 1.3 };
        let gaps = |n: usize| t.mm(gap_mm * n.saturating_sub(1) as f32);
        let height = |rows: &[i32]| 2 * s.pad_panel + rows.iter().sum::<i32>() + gaps(rows.len());

        let counts = Self::rows_of(columns, kinds.len());
        let tiles: Vec<i32> = counts.iter().map(|&n| if n == 1 { s.nav_h } else { s.tile_h_quick }).collect();
        let light = LevelColumn::height(t);
        let mut heights = tiles.clone();
        let mut has_light = self.light.is_shown();
        if self.rotation.is_some() {
            heights = RotationPanel::rows(t, self.auto_rotate.is_some());
            // The panel stays as high as it was if the picker has room in it.
            // The light gives way where a low screen has none.
            let whole = |rows: &[i32]| if has_light { height(&[rows, &[light]].concat()) } else { height(rows) };
            let more = whole(&tiles) - whole(&heights);
            heights[RotationPanel::CARD] += more.max(0);
            has_light = has_light && whole(&heights) <= page.h;
        }
        // Under the tiles, and above the rotation panel's Back.
        let light_row = heights.len() - usize::from(self.rotation.is_some());
        if has_light {
            heights.insert(light_row, light);
        }
        self.panel = SidePanel::new(self.side, From::Top, width, height(&heights), page, t);
        let mut rows = self.panel.rows(&heights, t);
        self.light_placed = has_light;
        if let Some(row) = has_light.then(|| rows.remove(light_row)) {
            self.light.place(row, t);
        }
        self.tiles.clear();
        if let Some(rotation) = &mut self.rotation {
            rotation.picker.orientation = self.orientation;
            rotation.place(&rows, self.side, columns, t);
        } else {
            let mut kinds = kinds.into_iter();
            for (row, count) in rows.into_iter().zip(counts) {
                for (cell, kind) in row.columns(count, s.gap).into_iter().zip(kinds.by_ref().take(count)) {
                    let (icon, label) = (kind.icon(), kind.label(self.l10n));
                    let mut tile =
                        if count == 1 { TileButton::wide(icon, label) } else { TileButton::new(icon, label) };
                    tile.place(cell);
                    self.tiles.push((kind, tile));
                }
            }
        }
        self.mark_states();
    }
}

impl RotationPanel {
    /// The picker's card among `rows`.
    const CARD: usize = 0;

    pub(super) fn new(orientation: Orientation, has_sensor: bool, l10n: L10n) -> Self {
        let mode = |mode| (mode, TileButton::choice(format::auto_rotate_label(mode, l10n)));
        Self {
            back: TileButton::icon(Icon::ArrowLeft),
            card: Rect::default(),
            hint: Rect::default(),
            picker: RotationPicker::new(orientation),
            modes: if has_sensor { AutoRotate::ALL.map(mode).into() } else { Vec::new() },
            modes_label: Rect::default(),
        }
    }

    /// Room for the hint above the picker, in three lines.
    fn hint_h(t: &Theme) -> i32 {
        3 * t.small.line_height().ceil() as i32
    }

    /// The heights it needs: the picker's card and, with a motion sensor,
    /// Auto-rotate's name and its modes in two rows; last, the way back.
    fn rows(t: &Theme, has_sensor: bool) -> Vec<i32> {
        let card = 3 * t.sizes.gap + Self::hint_h(t) + RotationPicker::size(t).1;
        let mut rows = vec![card];
        if has_sensor {
            rows.extend([t.text.status.line, t.target, t.target]);
        }
        rows.push(t.target);
        rows
    }

    /// `rows` without the light's; Back takes one of the `columns`, the one at
    /// the edge of the screen the panel is on.
    fn place(&mut self, rows: &[Rect], side: Side, columns: usize, t: &Theme) {
        let gap = t.sizes.gap;
        let [card, modes @ .., lowest] = rows else { return };
        self.card = *card;
        self.back.place(lowest.column(columns, gap, if side == Side::Left { 0 } else { columns - 1 }));
        let (w, h) = RotationPicker::size(t);
        // The hint and the picker, in the middle of the card.
        let top = self.card.y + (self.card.h - Self::hint_h(t) - gap - h) / 2;
        self.hint = Rect::new(self.card.x + 2 * gap, top, self.card.w - 4 * gap, Self::hint_h(t));
        self.picker.place(Point::new(self.card.x + (self.card.w - w) / 2, self.hint.bottom() + gap), t);
        if let [label, modes @ ..] = modes {
            self.modes_label = *label;
            let cells = modes.iter().flat_map(|row| row.columns(2, gap));
            self.modes.iter_mut().zip(cells).for_each(|((_, tile), cell)| tile.place(cell));
        }
    }
}
