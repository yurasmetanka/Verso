//! How something that can be tapped shows a finger on it: one way for all of
//! them.
//!
//! While a screen draws, it says what can be tapped and how that looks pressed
//! (`DrawCx::tap`). `App` keeps the list of the frame on the panel, finds in it
//! what a finger comes down on, and marks only those pixels, in a frame of
//! their own and without drawing the screen again (`app/marks.rs`). So a widget
//! never draws itself pressed.
//!
//! The marks are black and white only, as the panel's `Fast` mode is.

use crate::geom::{Point, Rect};
use crate::gfx::Canvas;
use crate::ui::theme::{INK, PAPER};

/// How something looks while it is pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Light turns black and dark white: rows and most buttons.
    Inverted,
    /// White, what is on it black: buttons in a gray bar, as the open tab is.
    White,
    /// Inverted, with a line this wide around it: a black button on a white
    /// page.
    Outlined(i32),
    /// A black frame this wide around it: covers, which stay as they are, and
    /// what is black for something else.
    Framed(i32),
}

/// What a finger does to it besides tapping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Held {
    /// A hold does something once, or nothing.
    #[default]
    Once,
    /// A hold goes on doing it (`+`, a key): it stays pressed for that long.
    Repeats,
    /// It can be dragged from here: a finger that slides isn't tapping it.
    Drags,
    /// As `Drags`, and it follows the finger at once, without a hold
    /// (`GestureDetector::drag_soon`).
    Follows,
}

/// Something that can be tapped, as it is on the panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Where a finger hits it.
    pub hits: Vec<Rect>,
    /// How far beside it a finger still does, where it hits nothing else.
    pub reach: i32,
    /// What shows the press, each with its corners' radius.
    pub parts: Vec<(Rect, i32)>,
    pub look: Look,
    pub held: Held,
    /// Pictures on it, which stay as they are.
    pub pictures: Vec<Rect>,
}

impl Target {
    pub fn new(hit: Rect, look: Look, rect: Rect, radius: i32) -> Self {
        Self { hits: vec![hit], reach: 0, parts: vec![(rect, radius)], look, held: Held::Once, pictures: Vec::new() }
    }

    /// Something in the text of a page, over several lines: links, highlights.
    /// Touches within `reach` of it count.
    pub fn text(lines: Vec<Rect>, reach: i32, radius: i32) -> Self {
        Self {
            reach,
            parts: lines.iter().map(|&r| (r, radius)).collect(),
            hits: lines,
            look: Look::Inverted,
            held: Held::Once,
            pictures: Vec::new(),
        }
    }

    pub fn held(mut self, held: Held) -> Self {
        self.held = held;
        self
    }

    pub fn keeping(mut self, picture: Rect) -> Self {
        self.pictures.push(picture);
        self
    }

    /// The one at `p`: the topmost, or else the nearest within its reach.
    pub fn at(targets: &[Self], p: Point) -> Option<&Self> {
        let hit = targets.iter().rev().find(|t| t.hits.iter().any(|hit| hit.contains(p)));
        let near = || targets.iter().filter(|t| t.is_hit(p)).min_by_key(|t| t.far(p));
        hit.or_else(near)
    }

    /// Whether a finger at `p` is on this one and not on another of `targets`.
    pub fn is_at(&self, targets: &[Self], p: Point) -> bool {
        self.hits.iter().any(|r| r.contains(p)) || Self::at(targets, p).is_some_and(|t| t.hits == self.hits)
    }

    pub fn is_hit(&self, p: Point) -> bool {
        self.far(p) <= i64::from(self.reach).pow(2)
    }

    /// How far `p` is from it, squared.
    fn far(&self, p: Point) -> i64 {
        self.hits.iter().map(|r| r.distance_squared(p)).min().unwrap_or(i64::MAX)
    }

    /// What lies over it, drawn after it (`DrawCx::cover_touches`).
    pub fn covers<'a>(&self, targets: &'a [Self]) -> impl Iterator<Item = Rect> + use<'a> {
        let above = targets.iter().rposition(|t| t.hits == self.hits).map_or(targets.len(), |i| i + 1);
        targets[above..].iter().filter(|t| t.parts.is_empty()).flat_map(|t| t.hits.iter().copied())
    }

    /// Where a finger is still on it.
    pub fn touch_areas(&self) -> Vec<Rect> {
        self.hits.iter().map(|r| r.inset(-self.reach)).collect()
    }

    /// All of a canvas of `bounds` that is pressed.
    pub fn area(&self, bounds: Rect) -> Rect {
        let grown = match self.look {
            Look::Framed(w) => w,
            _ => 0,
        };
        let parts = self.parts.iter().map(|(rect, _)| rect.inset(-grown));
        parts.reduce(|a, b| a.union(&b)).and_then(|area| area.intersect(&bounds)).unwrap_or_default()
    }

    /// The parts of that area that change: a frame's sides, a text's lines.
    pub fn changes(&self, bounds: Rect) -> Vec<Rect> {
        let parts = self.parts.iter().flat_map(|&(rect, radius)| match self.look {
            Look::Framed(w) if radius == 0 => crate::geom::frame_sides(rect.inset(-w), w).to_vec(),
            Look::Framed(w) => vec![rect.inset(-w)],
            _ => vec![rect],
        });
        parts.filter_map(|rect| rect.intersect(&bounds)).collect()
    }

    /// Shows it pressed on `canvas`.
    pub fn mark(&self, canvas: &mut Canvas) {
        for &(rect, radius) in &self.parts {
            match self.look {
                Look::Inverted => canvas.two_tone(rect, radius, PAPER, INK, &self.pictures),
                Look::White => canvas.two_tone(rect, radius, INK, PAPER, &self.pictures),
                Look::Outlined(line) => {
                    canvas.two_tone(rect, radius, PAPER, INK, &self.pictures);
                    canvas.outline(rect, radius, line, INK);
                }
                Look::Framed(w) if radius > 0 => canvas.outline(rect.inset(-w), radius + w, w, INK),
                Look::Framed(w) => {
                    for side in crate::geom::frame_sides(rect.inset(-w), w) {
                        canvas.fill_rect(side, INK);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{BAR, INK_FILL, INK_OFF};

    /// The gray at the corner, on the button and in its label, pressed.
    fn pressed(ground: u8, fill: u8, ink: u8, look: Look) -> [u8; 3] {
        let mut canvas = Canvas::new(100, 100);
        canvas.fill(ground);
        canvas.fill_rounded_rect(Rect::new(20, 20, 60, 60), 12.0, fill);
        canvas.fill_rect(Rect::new(40, 40, 20, 20), ink);
        let rect = Rect::new(20, 20, 60, 60);
        let target = Target::new(rect, look, rect, 12);
        assert_eq!(target.area(canvas.bounds()), rect.inset(if let Look::Framed(w) = look { -w } else { 0 }));
        target.mark(&mut canvas);
        [(20, 20), (30, 50), (50, 50)].map(|(x, y)| canvas.gray_data()[y * 100 + x])
    }

    #[test]
    fn a_press_is_black_and_white_and_legible_on_every_ground() {
        // The corner outside the rounding keeps the ground.
        assert_eq!(pressed(PAPER, PAPER, INK, Look::Inverted), [PAPER, INK, PAPER], "a row");
        assert_eq!(pressed(PAPER, BAR, INK_OFF, Look::Inverted), [PAPER, INK, PAPER], "a gray button, its label too");
        assert_eq!(pressed(BAR, BAR, INK, Look::White), [BAR, PAPER, INK], "a button in a bar");
        assert_eq!(pressed(BAR, INK_FILL, PAPER, Look::Inverted), [BAR, PAPER, INK], "a tile that is on");
        assert_eq!(pressed(PAPER, INK_FILL, PAPER, Look::Outlined(3)), [PAPER, PAPER, INK], "a black button");
        assert_eq!(pressed(PAPER, 0x66, 0x77, Look::Framed(3)), [PAPER, 0x66, 0x77], "a cover stays");
    }

    #[test]
    fn a_cover_changes_only_beside_itself() {
        let cover = Rect::new(20, 20, 60, 60);
        let target = Target::new(cover, Look::Framed(3), cover, 0);
        let mut canvas = Canvas::new(100, 100);
        canvas.fill(PAPER);
        target.mark(&mut canvas);
        let changes = target.changes(canvas.bounds());
        for (i, &gray) in canvas.gray_data().iter().enumerate() {
            let p = Point::new(i as i32 % 100, i as i32 / 100);
            assert_eq!(gray == INK, changes.iter().any(|r| r.contains(p)), "{p:?}");
            assert!(gray == PAPER || !cover.contains(p), "{p:?}");
        }
    }

    #[test]
    fn a_finger_is_on_the_topmost_or_else_on_the_nearest_in_reach() {
        let button = |x: i32| Target::new(Rect::new(x, 0, 20, 20), Look::Inverted, Rect::new(x, 0, 20, 20), 0);
        let link = |x: i32| Target::text(vec![Rect::new(x, 50, 10, 10)], 15, 0);
        let targets = [button(0), button(10), link(0), link(30)];
        let at = |x: i32, y: i32| Target::at(&targets, Point::new(x, y)).map(|t| t.hits[0].x);
        assert_eq!(at(15, 5), Some(10), "on both buttons, the one drawn last");
        assert_eq!(at(31, 5), None, "a button has no reach");
        assert_eq!([at(18, 55), at(22, 55)], [Some(0), Some(30)], "between two links");
        assert_eq!(at(60, 55), None, "beside them all");
        let first = |x: i32| targets[2].is_at(&targets, Point::new(x, 55));
        assert_eq!([first(5), first(18), first(22)], [true, true, false], "in reach of the first, nearer the second");
    }

    #[test]
    fn a_picture_on_a_row_stays_as_it_is() {
        let mut canvas = Canvas::new(100, 20);
        canvas.fill(PAPER);
        canvas.fill_rect(Rect::new(10, 0, 20, 20), 0x66);
        let row = canvas.bounds();
        Target::new(row, Look::Inverted, row, 0).keeping(Rect::new(10, 0, 20, 20)).mark(&mut canvas);
        assert_eq!([5, 20, 50].map(|x| canvas.gray_data()[x]), [INK, 0x66, INK]);
    }
}
