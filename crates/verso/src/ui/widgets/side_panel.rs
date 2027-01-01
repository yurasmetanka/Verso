//! A gray panel at one side of the screen, for actions and choices. It grows
//! out of a bar: up from the bottom one (the book menu, Library's browse
//! panel) or down from the status bar (quick settings), and the corner where
//! they meet curves inward, so the two read as one shape. A held book's panel
//! and one beside text on a page being read (`beside`) touch neither bar. Its
//! free corners are rounded; the sides on the screen edge and the bar stay
//! square. No shadow, no outline.
//!
//! The panel only draws its shape and says where its rows go; the screen
//! draws the bar and the tiles. A tap outside (`contains`) closes it.

use std::time::{Duration, Instant};

use crate::geom::{Point, Rect};
use crate::gfx::Corner;
use crate::store::Hand;
use crate::ui::gesture::Gesture;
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
    pub fn of_hand(hand: Hand) -> Self {
        match hand {
            Hand::Left => Side::Left,
            Hand::Right => Side::Right,
        }
    }

    /// The other side: for what a finger or a panel on this one would cover.
    pub fn across(self) -> Self {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
        }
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
    /// Neither: only the screen's edge, a little above the page's middle or
    /// where `SidePanel::beside` puts it.
    Edge,
}

/// The width of a panel of rows that say two lines each (580 px at 300 dpi),
/// and what is beside the text of such a row.
pub const ROWS_W_MM: f32 = 49.1;
pub const ROW_PAD_MM: f32 = 2.37;

/// How long after a swipe opens a panel new touches on it don't count.
pub const SWIPE_SETTLE: Duration = Duration::from_millis(250);

/// Whose touch it is right after a swipe opened a panel. The touch panel can
/// lose a finger in the middle of the swipe, and a second swipe can land
/// before the panel shows. Either would reach the controls under it, so
/// touches count only after a moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Settle {
    until: Option<Instant>,
    ignoring: bool,
}

impl Settle {
    /// For a panel that a swipe opened at `now`.
    pub fn from(now: Instant) -> Self {
        Self { until: Some(now + SWIPE_SETTLE), ignoring: false }
    }

    /// True while `g` belongs to a touch that started too soon after the
    /// swipe. Ask for every gesture.
    pub fn ignores(&mut self, g: &Gesture, now: Instant) -> bool {
        if matches!(g, Gesture::Down(_)) {
            self.ignoring = self.until.is_some_and(|t| now < t);
        }
        self.ignoring
    }
}

pub struct SidePanel {
    side: Side,
    from: From,
    rect: Rect,
    /// As high as the page: it meets the bar at its other end too.
    touches_both: bool,
    join: i32,
    content: Rect,
}

/// The least width of the book menu and quick settings on a wide screen.
const WIDE_MM: f32 = 50.8;

impl SidePanel {
    /// The width of a panel with `columns` columns of tiles: 376 px with
    /// two, 544 with three, at 300 dpi.
    pub fn width(columns: i32, t: &Theme) -> i32 {
        let s = &t.sizes;
        2 * s.pad_panel + columns * s.tile_w + (columns - 1) * s.gap
    }

    /// The width of the book menu and quick settings. On a `wide` screen three
    /// columns are a little wider than upright.
    pub fn width_of_tiles(wide: bool, columns: i32, t: &Theme) -> i32 {
        let w = Self::width(columns, t);
        if wide { w.max(t.mm(WIDE_MM)) } else { w }
    }

    /// A panel of `w` × `h` between the bars: `page` is the screen without
    /// them. It never leaves `page`.
    pub fn new(side: Side, from: From, w: i32, h: i32, page: Rect, t: &Theme) -> Self {
        let (w, h) = (w.min(page.w), h.min(page.h));
        let x = if side == Side::Left { page.x } else { page.right() - w };
        let y = match from {
            From::Top => page.y,
            From::Bottom => page.bottom() - h,
            From::Edge => (page.y + (page.h - h) / 2 - t.mm(1.1)).max(page.y),
        };
        let touches_both = h == page.h && from != From::Edge;
        Self { touches_both, ..Self::at(side, from, Rect::new(x, y, w, h), t) }
    }

    /// A panel of `w` × `h` with its top at `y`, on no bar.
    pub fn beside(side: Side, y: i32, w: i32, h: i32, page: Rect, t: &Theme) -> Self {
        let place = Self::new(side, From::Edge, w, h, page, t).rect;
        let y = y.min(page.bottom() - place.h).max(page.y);
        Self::at(side, From::Edge, Rect { y, ..place }, t)
    }

    fn at(side: Side, from: From, rect: Rect, t: &Theme) -> Self {
        let Rect { x, y, w, h } = rect;
        let pad = t.sizes.pad_panel;
        let below = Self::pad_below(from, t);
        let content = Rect::new(x + pad, y + pad, w - 2 * pad, h - pad - below);
        Self { side, from, rect, touches_both: false, join: t.sizes.radius_join, content }
    }

    /// Leaves `below` under the last row instead.
    pub fn with_pad_below(mut self, below: i32) -> Self {
        self.content.h = self.rect.bottom() - below - self.content.y;
        self
    }

    /// Under the last row. It sits a little nearer the bottom bar than the
    /// pad: the bar has room of its own above its buttons.
    pub fn pad_below(from: From, t: &Theme) -> i32 {
        if from == From::Bottom { t.mm(1.85) } else { t.sizes.pad_panel }
    }

    /// The height of a panel whose rows are exactly `heights`, a gap apart.
    pub fn height(from: From, heights: &[i32], t: &Theme) -> i32 {
        let gaps = (heights.len() as i32 - 1).max(0) * t.sizes.gap;
        t.sizes.pad_panel + heights.iter().sum::<i32>() + gaps + Self::pad_below(from, t)
    }

    /// A panel around rows of `heights`, `w` wide, standing at the bottom of `page`,
    /// and the rows' places. It is at least `least` high. Where `page` is too
    /// low for them, the rows from `split` on go in a second column beside
    /// the first, and the panel is as wide as both.
    #[allow(clippy::too_many_arguments)]
    pub fn of_rows(
        side: Side,
        from: From,
        w: i32,
        least: i32,
        heights: &[i32],
        split: usize,
        page: Rect,
        t: &Theme,
    ) -> (Self, Vec<Rect>) {
        let standing = |w: i32, h: i32| match from {
            From::Edge => Self::beside(side, page.bottom(), w, h, page, t),
            _ => Self::new(side, from, w, h, page, t),
        };
        let one = Self::height(from, heights, t);
        if one <= page.h || split == 0 || split >= heights.len() {
            let panel = standing(w, one.max(least));
            let rows = panel.rows(heights, t);
            return (panel, rows);
        }
        let (first, second) = heights.split_at(split);
        let h = Self::height(from, first, t).max(Self::height(from, second, t));
        let panel = standing(2 * w - 2 * t.sizes.pad_panel + t.sizes.gap, h);
        let columns = panel.content.columns(2, t.sizes.gap);
        // The shorter column keeps to the top, with the same gaps.
        let place = |heights: &[i32], column: Rect| {
            let gaps = (heights.len() as i32 - 1) * t.sizes.gap;
            let h = (heights.iter().sum::<i32>() + gaps).min(column.h);
            Self { content: Rect { h, ..column }, ..Self::at(side, from, panel.rect, t) }.rows(heights, t)
        };
        let mut rows = place(first, columns[0]);
        rows.extend(place(second, columns[1]));
        (panel, rows)
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// All it draws on: the panel and the curves beside it.
    pub fn covers(&self) -> Rect {
        let r = self.rect;
        let x = if self.side == Side::Left { r.x } else { r.x - self.join };
        Rect { x, w: r.w + self.join, ..r }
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

    /// The top corner on the panel's inner side, then the bottom one, and
    /// whether the panel meets a bar there.
    fn ends(&self) -> [(Corner, bool); 2] {
        let (top, bottom) = match self.side {
            Side::Left => (Corner::TopRight, Corner::BottomRight),
            Side::Right => (Corner::TopLeft, Corner::BottomLeft),
        };
        [(top, self.from == From::Top || self.touches_both), (bottom, self.from == From::Bottom || self.touches_both)]
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        cx.ground.panel = Some((self.side, self.covers()));
        cx.cover_touches(self.covers());
        cx.panels.push(self.covers());
        // Of a button half under the panel only the panel takes the touch.
        #[cfg(test)]
        cx.canvas.rounded.retain(|(under, _)| self.covers().intersect(under).is_none());
        let (r, j) = (self.rect, self.join);
        let (top, bottom) = r.split_top(r.h / 2);
        for (half, (corner, joined)) in [top, bottom].into_iter().zip(self.ends()) {
            if !joined {
                cx.canvas.fill_rect_round_corner(half, corner, cx.theme.sizes.radius_panel, BAR);
                continue;
            }
            // Square, with an inward curve beside it in the angle to the bar.
            cx.fill(half, BAR);
            let x = if self.side == Side::Left { r.right() } else { r.x - j };
            let y = if corner.is_top() { r.y } else { r.bottom() - j };
            let angle = match (self.side, corner.is_top()) {
                (Side::Left, true) => Corner::TopLeft,
                (Side::Right, true) => Corner::TopRight,
                (Side::Right, false) => Corner::BottomRight,
                (Side::Left, false) => Corner::BottomLeft,
            };
            cx.canvas.fill_inward_corner(Rect::new(x, y, j, j), angle, BAR);
        }
    }
}

/// Follows a touch that began outside (`outside` keeps that), where `inside`
/// says what isn't: true when it ends as a tap there, None while it goes on or
/// ends as anything else. False for a touch that began inside.
pub fn tapped_outside(outside: &mut bool, inside: impl FnOnce(Point) -> bool, g: &Gesture) -> Option<bool> {
    if let Gesture::Down(p) = *g {
        *outside = !inside(p);
    }
    if *outside {
        return matches!(g, Gesture::Tap(_)).then_some(true);
    }
    Some(false)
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
        assert_eq!(at(Side::of_hand(Hand::Right)), [Left, Left, Right, Right, Right, Right]);
        assert_eq!(at(Side::of_hand(Hand::Left)), [Left, Left, Left, Left, Right, Right]);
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

    /// A held book's panel has two round corners; one as high as the page
    /// curves into both bars.
    #[test]
    fn it_can_touch_neither_bar_or_both() {
        let t = Theme::for_dpi(300);
        let held = SidePanel::new(Side::Right, From::Edge, 376, 768, PAGE, &t);
        assert_eq!(held.rect(), Rect::new(860, 312, 376, 768));
        let high = SidePanel::new(Side::Right, From::Bottom, 376, 5000, PAGE, &t).with_pad_below(12);
        assert_eq!(high.content().bottom(), 1360);
        for (panel, inside, outside) in [(&held, PAPER, PAPER), (&high, BAR, BAR)] {
            let mut canvas = Canvas::new(1236, 1648);
            canvas.fill(PAPER);
            let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), vec![]);
            panel.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints));
            let at = |x: i32, y: i32| canvas.gray_data()[(y * 1236 + x) as usize];
            let r = panel.rect();
            for y in [r.y, r.bottom() - 1] {
                assert_eq!((at(r.x, y), at(r.x - 1, y)), (inside, outside), "{:?} at {y}", panel.from);
            }
        }
    }

    #[test]
    fn a_low_screen_puts_the_last_rows_beside_the_first() {
        let t = Theme::for_dpi(300);
        let heights = [106, 106, 352, 106];
        let of = |h: i32| SidePanel::of_rows(Side::Right, From::Bottom, 376, 0, &heights, 2, Rect { h, ..PAGE }, &t);
        let (tall, rows) = of(1325);
        assert_eq!((tall.rect().w, tall.rect().h, rows.len()), (376, 26 + 670 + 36 + 22, 4));
        let (low, rows) = of(600);
        assert_eq!((low.rect().w, low.rect().h), (2 * 324 + 12 + 52, 26 + 470 + 22));
        assert_eq!((rows[2].x, rows[2].y), (rows[0].right() + 12, rows[0].y));
        assert!(rows.iter().zip(heights).all(|(r, h)| r.h == h && low.content().contains_rect(r)));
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
