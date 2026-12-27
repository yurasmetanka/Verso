//! A gray panel at one side of the screen, for actions and choices. It grows
//! out of a bar: up from the bottom one (the book menu) or down from the
//! status bar (quick settings), and the corner where they meet curves inward,
//! so the two read as one shape. Its one free corner is rounded; the sides on
//! the screen edge and the bar stay square. No shadow, no outline. A panel over
//! a page being read (`beside`) has no bar to grow from: it touches only the
//! side of the screen, and both its free corners are rounded.
//!
//! The panel only draws its shape and says where its rows go; the screen
//! draws the bar and the tiles. A tap outside (`contains`) closes it.

use crate::geom::{Point, Rect};
use crate::gfx::Corner;
use crate::store::TapZones;
use crate::ui::theme::{BAR, Theme};
use crate::ui::widget::DrawCx;

/// The side of the screen a panel is on: the one that was swiped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// The side of the hand holding the device, where a panel opens.
    pub fn of_hand(zones: TapZones) -> Self {
        if zones == TapZones::Mirrored { Side::Left } else { Side::Right }
    }

    /// Where a swipe from `from` opens a panel for a hand on this side: here,
    /// or on the other side from that side's outer third.
    pub fn for_swipe(self, from: Point, screen: Rect) -> Self {
        let third = screen.w / 3;
        match self {
            Side::Left if from.x >= screen.right() - third => Side::Right,
            Side::Right if from.x < screen.x + third => Side::Left,
            hand => hand,
        }
    }
}

/// The bar a panel grows out of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// The status bar.
    Top,
    /// The bottom bar or the reading bar.
    Bottom,
    /// None: it stands beside the text.
    Nothing,
}

pub struct SidePanel {
    side: Side,
    from: From,
    rect: Rect,
    join: i32,
    content: Rect,
}

impl SidePanel {
    /// The width of a panel with `columns` columns of tiles: 376 px with
    /// two, 544 with three, at 300 dpi.
    pub fn width(columns: i32, t: &Theme) -> i32 {
        let s = &t.sizes;
        2 * s.pad_panel + columns * s.tile_w + (columns - 1) * s.gap
    }

    /// A panel of `w` × `h` between the bars: `page` is the screen without
    /// them. It never leaves `page`.
    pub fn new(side: Side, from: From, w: i32, h: i32, page: Rect, t: &Theme) -> Self {
        let (w, h) = (w.min(page.w), h.min(page.h));
        let x = if side == Side::Left { page.x } else { page.right() - w };
        let y = if from == From::Top { page.y } else { page.bottom() - h };
        Self::at(side, from, Rect::new(x, y, w, h), t)
    }

    /// A panel of `w` × `h` with its top at `y`, on no bar.
    pub fn beside(side: Side, y: i32, w: i32, h: i32, page: Rect, t: &Theme) -> Self {
        let place = Self::new(side, From::Nothing, w, h, page, t).rect;
        let y = y.min(page.bottom() - place.h).max(page.y);
        Self::at(side, From::Nothing, Rect { y, ..place }, t)
    }

    fn at(side: Side, from: From, rect: Rect, t: &Theme) -> Self {
        let Rect { x, y, w, h } = rect;
        let pad = t.sizes.pad_panel;
        let below = Self::pad_below(from, t);
        let content = Rect::new(x + pad, y + pad, w - 2 * pad, h - pad - below);
        Self { side, from, rect, join: t.sizes.radius_join, content }
    }

    /// Under the last row. It sits a little nearer the bottom bar than the
    /// pad: the bar has room of its own above its buttons.
    fn pad_below(from: From, t: &Theme) -> i32 {
        if from == From::Bottom { t.mm(1.85) } else { t.sizes.pad_panel }
    }

    /// The height of a panel whose rows are exactly `heights`, a gap apart.
    pub fn height(from: From, heights: &[i32], t: &Theme) -> i32 {
        let gaps = (heights.len() as i32 - 1).max(0) * t.sizes.gap;
        t.sizes.pad_panel + heights.iter().sum::<i32>() + gaps + Self::pad_below(from, t)
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn content(&self) -> Rect {
        self.content
    }

    pub fn contains(&self, p: Point) -> bool {
        self.rect.contains(p)
    }

    /// Rows of the given heights from the top of the panel to its bottom, with
    /// equal gaps. On a screen too low for them they shrink alike, and the
    /// gaps stay.
    pub fn rows(&self, heights: &[i32], t: &Theme) -> Vec<Rect> {
        let c = self.content;
        let gaps = (heights.len() as i32 - 1).max(0);
        let total: i32 = heights.iter().sum();
        let room = (c.h - gaps * t.sizes.gap).max(0);
        let scaled = |h: i32| if total > room { h * room / total.max(1) } else { h };
        let free = c.h - heights.iter().map(|&h| scaled(h)).sum::<i32>();
        let mut y = 0;
        (0..)
            .zip(heights)
            .map(|(i, &h)| {
                let h = scaled(h);
                let row = Rect::new(c.x, c.y + y + free * i / gaps.max(1), c.w, h);
                y += h;
                row
            })
            .collect()
    }

    /// The inward curve beside the panel, in the angle between it and its bar.
    fn join(&self) -> (Rect, Corner) {
        let (r, j) = (self.rect, self.join);
        let x = if self.side == Side::Left { r.right() } else { r.x - j };
        let y = if self.from == From::Top { r.y } else { r.bottom() - j };
        let corner = match (self.side, self.from) {
            (Side::Left, From::Top) => Corner::TopLeft,
            (Side::Right, From::Top) => Corner::TopRight,
            (Side::Right, _) => Corner::BottomRight,
            (Side::Left, _) => Corner::BottomLeft,
        };
        (Rect::new(x, y, j, j), corner)
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let radius = cx.theme.sizes.radius_panel;
        if self.from == From::Nothing {
            let (top, bottom) = self.rect.split_top(self.rect.h / 2);
            let corners = match self.side {
                Side::Left => [(top, Corner::TopRight), (bottom, Corner::BottomRight)],
                Side::Right => [(top, Corner::TopLeft), (bottom, Corner::BottomLeft)],
            };
            for (half, corner) in corners {
                cx.canvas.fill_rect_round_corner(half, corner, radius, BAR);
            }
            return;
        }
        let free = match (self.side, self.from) {
            (Side::Left, From::Top) => Corner::BottomRight,
            (Side::Right, From::Top) => Corner::BottomLeft,
            (Side::Right, _) => Corner::TopLeft,
            (Side::Left, _) => Corner::TopRight,
        };
        cx.canvas.fill_rect_round_corner(self.rect, free, radius, BAR);
        let (square, corner) = self.join();
        cx.canvas.fill_inward_corner(square, corner, BAR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::ui::theme::PAPER;

    const PAGE: Rect = Rect::new(0, 47, 1236, 1325);

    #[test]
    fn it_grows_from_its_bar_on_its_side() {
        let t = Theme::for_dpi(300);
        assert_eq!((SidePanel::width(2, &t), SidePanel::width(3, &t)), (376, 544));
        let menu = SidePanel::new(Side::Right, From::Bottom, 376, 1036, PAGE, &t);
        assert_eq!(menu.rect(), Rect::new(860, 336, 376, 1036));
        let rows = menu.rows(&[144, 372, 144, 144, 124], &t);
        let at: Vec<(i32, i32)> = rows.iter().map(|r| (r.y, r.bottom())).collect();
        assert_eq!(at, [(362, 506), (521, 893), (908, 1052), (1067, 1211), (1226, 1350)]);
        let quick = SidePanel::new(Side::Left, From::Top, 544, 1029, PAGE, &t);
        assert_eq!(quick.rect(), Rect::new(0, 47, 544, 1029));
    }

    #[test]
    fn the_hand_picks_the_side_and_the_other_third_overrules_it() {
        let screen = Rect::new(0, 0, 1236, 1648);
        let at = |hand: Side| [100, 411, 412, 823, 824, 1200].map(|x| hand.for_swipe(Point::new(x, 900), screen));
        use Side::{Left, Right};
        assert_eq!(at(Side::of_hand(TapZones::Standard)), [Left, Left, Right, Right, Right, Right]);
        assert_eq!(at(Side::of_hand(TapZones::Mirrored)), [Left, Left, Left, Left, Right, Right]);
    }

    #[test]
    fn rows_shrink_to_a_low_screen() {
        let t = Theme::for_dpi(300);
        let page = Rect::new(0, 47, 1648, 800);
        let panel = SidePanel::new(Side::Right, From::Bottom, 376, 1036, page, &t);
        assert_eq!(panel.rect().h, page.h);
        let rows = panel.rows(&[144, 372, 144, 144, 124], &t);
        for pair in rows.windows(2) {
            assert!(pair[1].y - pair[0].bottom() >= t.sizes.gap);
        }
        assert!(rows.iter().all(|r| r.h > 0 && panel.content().contains_rect(r)));
    }

    /// The rounded corner and the curve into the bar, on each side and from
    /// each bar.
    #[test]
    fn its_corners_curve_on_every_side() {
        let t = Theme::for_dpi(300);
        for side in [Side::Left, Side::Right] {
            for from in [From::Top, From::Bottom] {
                let panel = SidePanel::new(side, from, 376, 600, PAGE, &t);
                let mut canvas = Canvas::new(1236, 1648);
                canvas.fill(PAPER);
                let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), vec![]);
                panel.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints));
                let at = |x: i32, y: i32| canvas.gray_data()[(y * 1236 + x) as usize];
                let r = panel.rect();
                // The column just inside, then just outside, the inner side.
                let (inside, outside) = if side == Side::Left { (r.right() - 1, r.right()) } else { (r.x, r.x - 1) };
                let edge = if side == Side::Left { r.x } else { r.right() - 1 };
                let (bar, free) = if from == From::Top { (r.y, r.bottom() - 1) } else { (r.bottom() - 1, r.y) };
                let what = format!("{side:?} {from:?}");
                assert_eq!(at(inside, free), PAPER, "{what}: the free corner is round");
                assert_eq!(at(edge, free), BAR, "{what}: square on the screen edge");
                assert_eq!(at(edge, bar), BAR, "{what}: square on the bar");
                assert_eq!(at(inside, bar), BAR, "{what}");
                assert_eq!(at(outside, bar), BAR, "{what}: the join fills the angle");
                let away = if from == From::Top { bar + 27 } else { bar - 27 };
                assert_eq!(at(outside, r.center().y), PAPER, "{what}: and nothing past it");
                assert!(at(outside + (outside - inside) * 14, away) == PAPER, "{what}: it curves inward");
            }
        }
    }
}
