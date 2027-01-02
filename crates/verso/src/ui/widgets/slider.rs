//! A value on a track: tap to jump, or drag. Snaps to steps. Its screen draws it.
//! A touch that sets off mostly vertically is a swipe across the slider, not a
//! drag: the value goes back to what it was and the slider lets the touch go.

use crate::geom::{Point, Rect};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SliderEvent {
    /// The value changed while the finger is down, or went back because the
    /// touch turned out to be a vertical swipe.
    Moved(f32),
    /// The finger lifted; this is the final value.
    Released(f32),
}

/// The touch a slider is following.
#[derive(Clone, Copy)]
struct Drag {
    start: Point,
    /// The value before the touch.
    before: f32,
    /// Set off sideways, or held still: a drag wherever it goes next.
    locked: bool,
}

pub struct Slider {
    pub min: f32,
    pub max: f32,
    /// Values snap to multiples of this from `min` (0 = no snapping).
    pub step: f32,
    pub value: f32,
    /// Values run from the right edge to the left.
    pub rtl: bool,
    rect: Rect,
    hit: Rect,
    knob_r: i32,
    drag: Option<Drag>,
}

impl Slider {
    pub fn new(min: f32, max: f32, step: f32, value: f32) -> Self {
        Self { min, max, step, value, rtl: false, rect: Rect::default(), hit: Rect::default(), knob_r: 0, drag: None }
    }

    pub fn with_rtl(mut self, rtl: bool) -> Self {
        self.rtl = rtl;
        self
    }

    /// `rect` spans the whole track including the knob at both ends.
    pub fn place(&mut self, rect: Rect, theme: &Theme) {
        self.rect = rect;
        self.hit = rect.at_least(0, theme.target);
        self.knob_r = theme.mm(2.2);
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The area the slider may draw in (the knob and ticks stick out of the track).
    pub fn bounds(&self) -> Rect {
        self.hit
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Takes a new value and range from outside. A knob under a finger stays
    /// there: it is at the new range's value for that place, and at `value` if
    /// the drag comes to nothing.
    pub fn follow(&mut self, value: f32, max: f32) {
        let at = self.frac();
        self.max = max;
        self.value = match &mut self.drag {
            Some(drag) => {
                drag.before = value;
                self.value_of(at)
            }
            None => value,
        };
    }

    /// Ends a drag with nothing chosen.
    pub fn let_go(&mut self) {
        if let Some(drag) = self.drag.take() {
            self.value = drag.before;
        }
    }

    /// What shows: the value and whether the track is in its dragged form.
    pub fn visual_state(&self) -> (u32, bool) {
        (self.value.to_bits(), self.is_dragging())
    }

    /// The track runs between the knob's centre at either end.
    fn track(&self) -> (i32, i32) {
        (self.rect.x + self.knob_r, self.rect.right() - self.knob_r)
    }

    fn value_at(&self, x: i32) -> f32 {
        let (x0, x1) = self.track();
        let frac = ((x - x0) as f32 / (x1 - x0).max(1) as f32).clamp(0.0, 1.0);
        self.value_of(if self.rtl { 1.0 - frac } else { frac })
    }

    /// The value `frac` of the way through the range.
    fn value_of(&self, frac: f32) -> f32 {
        let raw = self.min + frac * (self.max - self.min);
        if self.step > 0.0 {
            (self.min + ((raw - self.min) / self.step).round() * self.step).clamp(self.min, self.max)
        } else {
            raw
        }
    }

    fn frac(&self) -> f32 {
        if self.max > self.min { ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0) } else { 0.0 }
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<SliderEvent> {
        if let Gesture::Down(p) = *g {
            self.drag = self.hit.contains(p).then_some(Drag { start: p, before: self.value, locked: false });
            return self.drag.and_then(|_| self.set(p.x)).map(SliderEvent::Moved);
        }
        let drag = self.drag.as_mut()?;
        if matches!(g, Gesture::LongPress(_)) {
            drag.locked = true;
            return None;
        }
        let p = g.pos();
        if !drag.locked {
            if (p.y - drag.start.y).abs() > (p.x - drag.start.x).abs() {
                let before = drag.before;
                self.drag = None;
                return (self.value != before).then(|| {
                    self.value = before;
                    SliderEvent::Moved(before)
                });
            }
            drag.locked = true;
        }
        if g.ends_touch() {
            self.drag = None;
            self.set(p.x);
            return Some(SliderEvent::Released(self.value));
        }
        self.set(p.x).map(SliderEvent::Moved)
    }

    /// Moves the knob to `x`; returns the new value if it changed.
    fn set(&mut self, x: i32) -> Option<f32> {
        let v = self.value_at(x);
        (v != self.value).then(|| {
            self.value = v;
            v
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::gesture::Direction;

    fn slider() -> Slider {
        let theme = Theme::for_dpi(300);
        let mut s = Slider::new(0.0, 24.0, 1.0, 8.0);
        // Knob radius 26 px: the track runs from x = 126 to 1074 (948 px).
        s.place(Rect::new(100, 100, 1000, 60), &theme);
        s
    }

    #[test]
    fn a_new_value_and_range_leave_a_held_knob_where_it_is() {
        let mut s = slider();
        s.follow(6.0, 24.0);
        assert_eq!(s.value, 6.0);
        let p = Point::new(600, 130); // exactly halfway
        s.on_gesture(&Gesture::Down(p));
        s.follow(10.0, 48.0);
        assert_eq!((s.value, s.max), (24.0, 48.0));
        assert_eq!(s.on_gesture(&Gesture::Tap(p)), Some(SliderEvent::Released(24.0)));
        // Let go of with nothing chosen, it is at the new value.
        s.on_gesture(&Gesture::Down(p));
        s.follow(5.0, 24.0);
        s.let_go();
        assert_eq!((s.value, s.is_dragging()), (5.0, false));
    }

    #[test]
    fn tap_jumps_and_snaps() {
        let mut s = slider();
        let p = Point::new(600, 130); // exactly halfway
        assert_eq!(s.on_gesture(&Gesture::Down(p)), Some(SliderEvent::Moved(12.0)));
        assert!(s.is_dragging());
        assert_eq!(s.on_gesture(&Gesture::Tap(p)), Some(SliderEvent::Released(12.0)));
        assert!(!s.is_dragging());
    }

    #[test]
    fn drag_reports_each_change_and_clamps() {
        let mut s = slider();
        s.on_gesture(&Gesture::Down(Point::new(600, 130)));
        assert_eq!(s.on_gesture(&Gesture::Move(Point::new(610, 130))), None, "less than a step");
        assert_eq!(s.on_gesture(&Gesture::Move(Point::new(1500, 130))), Some(SliderEvent::Moved(24.0)));
        // Lifting far below the slider still finishes the drag.
        assert_eq!(
            s.on_gesture(&Gesture::Swipe { dir: Direction::Left, from: Point::new(600, 130), to: Point::new(0, 900) }),
            Some(SliderEvent::Released(0.0))
        );
    }

    #[test]
    fn a_vertical_swipe_puts_the_value_back() {
        let from = Point::new(600, 130);
        let swipe = |to| Gesture::Swipe { dir: Direction::Up, from, to };
        // Wherever it ends up, and also when no movement was reported.
        for rest in [
            vec![Gesture::Move(Point::new(610, 90)), swipe(Point::new(900, 20))],
            vec![Gesture::Move(Point::new(610, 170)), Gesture::Cancel(Point::new(900, 170))],
            vec![swipe(Point::new(620, 20))],
        ] {
            let mut s = slider();
            assert_eq!(s.on_gesture(&Gesture::Down(from)), Some(SliderEvent::Moved(12.0)));
            assert_eq!(s.on_gesture(&rest[0]), Some(SliderEvent::Moved(8.0)), "{rest:?}");
            assert!(!s.is_dragging());
            assert!(rest[1..].iter().all(|g| s.on_gesture(g).is_none()), "{rest:?}");
            assert_eq!(s.value, 8.0);
        }
        // A finger held on the slider is dragging it, however it moves next.
        let mut s = slider();
        s.on_gesture(&Gesture::Down(from));
        s.on_gesture(&Gesture::LongPress(from));
        assert_eq!(s.on_gesture(&Gesture::Move(Point::new(600, 120))), None);
        assert_eq!(s.on_gesture(&Gesture::End(Point::new(600, 120))), Some(SliderEvent::Released(12.0)));
    }

    #[test]
    fn touches_elsewhere_are_ignored() {
        let mut s = slider();
        assert_eq!(s.on_gesture(&Gesture::Down(Point::new(600, 400))), None);
        assert_eq!(s.on_gesture(&Gesture::Tap(Point::new(600, 400))), None);
        assert_eq!(s.value, 8.0);
    }

    #[test]
    fn rtl_maps_values_from_the_right() {
        let theme = Theme::for_dpi(300);
        let mut s = Slider::new(0.0, 24.0, 1.0, 6.0).with_rtl(true);
        // Track runs from x = 126 to 1074 (948 px).
        s.place(Rect::new(100, 100, 1000, 60), &theme);
        // Right end is min (0), left end is max (24), 3/4 from left is 6.
        assert_eq!(s.on_gesture(&Gesture::Down(Point::new(1074, 130))), Some(SliderEvent::Moved(0.0)));
        assert_eq!(s.on_gesture(&Gesture::Move(Point::new(126, 130))), Some(SliderEvent::Moved(24.0)));
        assert_eq!(s.on_gesture(&Gesture::Tap(Point::new(837, 130))), Some(SliderEvent::Released(6.0)));
    }
}
