//! − value +, each sign on its own white tile. Holding one repeats.
//! A disabled stepper is gray and ignores touches, a held press included.

use std::time::{Duration, Instant};

use crate::geom::{Point, Rect};
use crate::gfx::HAlign;
use crate::ui::gesture::Gesture;
use crate::ui::press::{Held, Look, Target};
use crate::ui::theme::{INK, INK_OFF, LineStyle, PAPER};
use crate::ui::widget::DrawCx;

/// Time between repeats while a side is held.
pub const REPEAT: Duration = Duration::from_millis(350);
/// The lines of − and +.
const SIGN_LONG_MM: f32 = 2.9;
const SIGN_THICK_MM: f32 = 0.34;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Less,
    More,
}

pub struct Stepper {
    /// The current value, as shown in the middle.
    pub value: String,
    pub can_less: bool,
    pub can_more: bool,
    /// Off: gray, and touches do nothing.
    pub enabled: bool,
    rect: Rect,
    side_w: i32,
    pressed: Option<Step>,
    repeat_at: Option<Instant>,
}

impl Stepper {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            can_less: true,
            can_more: true,
            enabled: true,
            rect: Rect::default(),
            side_w: 0,
            pressed: None,
            repeat_at: None,
        }
    }

    /// `side_w` is the width of each tappable side.
    pub fn place(&mut self, rect: Rect, side_w: i32) {
        self.rect = rect;
        self.side_w = side_w;
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn pressed(&self) -> Option<Step> {
        self.pressed.filter(|_| self.enabled)
    }

    /// Takes over the touch under way on `other`, the same stepper in a panel
    /// laid out again.
    pub fn keep_press(&mut self, other: &Stepper) {
        (self.pressed, self.repeat_at) = (other.pressed, other.repeat_at);
    }

    /// −, the value and +.
    pub fn parts(&self) -> (Rect, Rect, Rect) {
        let (less, rest) = self.rect.split_left(self.side_w);
        let (more, middle) = rest.split_right(self.side_w);
        (less, middle, more)
    }

    fn side_at(&self, p: Point) -> Option<Step> {
        let (less, _, more) = self.parts();
        if !self.enabled {
            None
        } else if less.contains(p) && self.can_less {
            Some(Step::Less)
        } else if more.contains(p) && self.can_more {
            Some(Step::More)
        } else {
            None
        }
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<Step> {
        if !self.enabled {
            // A press that was under way must not outlive being disabled.
            self.pressed = None;
            self.repeat_at = None;
            return None;
        }
        match *g {
            Gesture::Down(p) => {
                self.pressed = self.side_at(p);
                None
            }
            Gesture::Tap(_) => {
                self.repeat_at = None;
                self.pressed.take()
            }
            Gesture::LongPress(_) => {
                // Step now, then keep stepping until the finger lifts.
                let step = self.pressed?;
                self.repeat_at = Some(Instant::now() + REPEAT);
                Some(step)
            }
            Gesture::End(_) | Gesture::Move(_) | Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                self.pressed = None;
                self.repeat_at = None;
                None
            }
        }
    }

    /// When `on_tick` wants to be called (while a side is held).
    pub fn deadline(&self) -> Option<Instant> {
        self.repeat_at.filter(|_| self.enabled)
    }

    pub fn on_tick(&mut self, now: Instant) -> Option<Step> {
        let at = self.repeat_at?;
        if !self.enabled {
            self.pressed = None;
            self.repeat_at = None;
            return None;
        }
        if now < at {
            return None;
        }
        let step = self.pressed?;
        let can = match step {
            Step::Less => self.can_less,
            Step::More => self.can_more,
        };
        if !can {
            self.repeat_at = None;
            return None;
        }
        self.repeat_at = Some(now + REPEAT);
        Some(step)
    }

    /// Draws it, its value in `style`.
    pub fn draw(&self, cx: &mut DrawCx, style: LineStyle) {
        let t = cx.theme;
        let radius = t.sizes.radius_tile;
        let (less, value, more) = self.parts();
        for (side, step, can) in [(less, Step::Less, self.can_less), (more, Step::More, self.can_more)] {
            let on = can && self.enabled;
            let ink = if on { INK } else { INK_OFF };
            cx.canvas.fill_rounded_rect(side, radius as f32, PAPER);
            if on {
                cx.targets.push(Target::new(side, Look::Inverted, side, radius).held(Held::Repeats));
            }
            let (long, thick) = (t.mm(SIGN_LONG_MM), t.mm(SIGN_THICK_MM).max(1));
            cx.fill(Rect::centered(side.center(), long, thick), ink);
            if step == Step::More {
                cx.fill(Rect::centered(side.center(), thick, long), ink);
            }
        }
        let ink = if self.enabled { INK } else { INK_OFF };
        cx.label(&self.value, style, ink, value, HAlign::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stepper() -> Stepper {
        let mut s = Stepper::new("10 pt");
        s.place(Rect::new(0, 0, 600, 100), 150);
        s
    }

    #[test]
    fn tap_each_side() {
        let mut s = stepper();
        let (l, m) = (Point::new(20, 50), Point::new(580, 50));
        s.on_gesture(&Gesture::Down(l));
        assert_eq!(s.on_gesture(&Gesture::Tap(l)), Some(Step::Less));
        s.on_gesture(&Gesture::Down(m));
        assert_eq!(s.on_gesture(&Gesture::Tap(m)), Some(Step::More));
        let mid = Point::new(300, 50);
        s.on_gesture(&Gesture::Down(mid));
        assert_eq!(s.on_gesture(&Gesture::Tap(mid)), None, "the value in the middle isn't a button");
    }

    #[test]
    fn holding_repeats_until_lifted() {
        let mut s = stepper();
        let p = Point::new(580, 50);
        s.on_gesture(&Gesture::Down(p));
        assert_eq!(s.on_gesture(&Gesture::LongPress(p)), Some(Step::More));
        let first = s.deadline().expect("repeating");
        assert_eq!(s.on_tick(first - Duration::from_millis(1)), None);
        assert_eq!(s.on_tick(first), Some(Step::More));
        assert!(s.deadline().unwrap() > first);
        s.on_gesture(&Gesture::End(p));
        assert_eq!(s.deadline(), None);
        assert_eq!(s.on_tick(first + Duration::from_secs(5)), None);
    }

    #[test]
    fn a_disabled_side_does_nothing() {
        let mut s = stepper();
        s.can_less = false;
        let p = Point::new(20, 50);
        s.on_gesture(&Gesture::Down(p));
        assert_eq!(s.on_gesture(&Gesture::Tap(p)), None);
    }

    #[test]
    fn a_disabled_stepper_ignores_taps_and_drops_a_held_press() {
        let mut s = stepper();
        let p = Point::new(580, 50);
        s.enabled = false;
        s.on_gesture(&Gesture::Down(p));
        assert_eq!(s.on_gesture(&Gesture::Tap(p)), None);
        s.enabled = true;
        s.on_gesture(&Gesture::Down(p));
        assert_eq!(s.on_gesture(&Gesture::LongPress(p)), Some(Step::More));
        let next = s.deadline().expect("repeating");
        s.enabled = false;
        assert_eq!((s.deadline(), s.pressed()), (None, None));
        assert_eq!(s.on_tick(next), None);
        s.enabled = true;
        assert_eq!(s.on_tick(next + REPEAT), None, "the press doesn't come back");
    }

    #[test]
    fn only_what_can_be_tapped_shows_a_press_and_it_goes_on_while_held() {
        let t = crate::ui::theme::Theme::for_dpi(300);
        let (mut canvas, mut text, mut icons) =
            (crate::gfx::Canvas::new(600, 200), crate::gfx::TextRenderer::new(), crate::gfx::IconRenderer::default());
        let mut s = stepper();
        s.can_more = false;
        let (less, ..) = s.parts();
        let mut hints = Vec::new();
        let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hints);
        s.draw(&mut cx, t.text.bar_title);
        let [target] = &cx.targets[..] else { panic!("only what can be tapped: {:?}", cx.targets) };
        assert_eq!((&target.hits[..], target.held), (&[less][..], Held::Repeats));
        s.enabled = false;
        cx.targets.clear();
        s.draw(&mut cx, t.text.bar_title);
        assert!(cx.targets.is_empty());
    }
}
