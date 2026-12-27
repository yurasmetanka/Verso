//! A light or warmth column: `+` on top, the number in the middle, `−` below,
//! and a line at the left showing the level.
//!
//! The light column can have the word Auto under its number, bold when on and
//! gray when off. It has a place of its own, so nothing else moves with it.
//! Tapping the icon, the number or the word switches it. Holding `+` or `−`
//! repeats, as in every stepper.

use std::time::Instant;

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon};
use crate::platform::RefreshMode;
use crate::ui::damage::TILE;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_OFF, PAPER, TRACK, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::stepper::{REPEAT, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelEvent {
    /// One step up or down; the caller changes `value`.
    Step(Step),
    /// Auto was tapped.
    Auto,
}

pub struct LevelColumn {
    pub icon: Icon,
    pub value: i32,
    pub max: i32,
    /// Whether Auto light is on; None shows no word (warmth, or no sensor).
    pub auto: Option<bool>,
    /// The word itself.
    pub auto_label: String,
    rect: Rect,
    held: Option<LevelEvent>,
    repeat_at: Option<Instant>,
}

impl LevelColumn {
    pub fn new(icon: Icon, value: i32, max: i32) -> Self {
        Self {
            icon,
            value,
            max: max.max(1),
            auto: None,
            auto_label: String::new(),
            rect: Rect::default(),
            held: None,
            repeat_at: None,
        }
    }

    pub fn with_auto(mut self, on: bool, label: impl Into<String>) -> Self {
        (self.auto, self.auto_label) = (Some(on), label.into());
        self
    }

    /// The column's height: three cells.
    pub fn height(t: &Theme) -> i32 {
        3 * t.sizes.nav_h
    }

    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// What is held down.
    pub fn pressed(&self) -> Option<LevelEvent> {
        self.held
    }

    fn cell(&self, part: LevelEvent) -> Rect {
        let i = match part {
            LevelEvent::Step(Step::More) => 0,
            LevelEvent::Auto => 1,
            LevelEvent::Step(Step::Less) => 2,
        };
        self.rect.rows(3, 0)[i]
    }

    fn can(&self, part: LevelEvent) -> bool {
        match part {
            LevelEvent::Step(Step::More) => self.value < self.max,
            LevelEvent::Step(Step::Less) => self.value > 0,
            LevelEvent::Auto => self.auto.is_some(),
        }
    }

    fn part_at(&self, p: Point) -> Option<LevelEvent> {
        PARTS.into_iter().find(|&part| self.can(part) && self.cell(part).contains(p))
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<LevelEvent> {
        match *g {
            Gesture::Down(p) => {
                (self.held, self.repeat_at) = (self.part_at(p), None);
                None
            }
            // The level can change under a finger (Auto light), so ask again.
            Gesture::Tap(_) => self.held.take().filter(|&part| self.can(part)),
            Gesture::LongPress(_) => match self.held.filter(|&part| self.can(part))? {
                LevelEvent::Auto => None,
                step => {
                    // Step now, then keep stepping until the finger lifts.
                    self.repeat_at = Some(Instant::now() + REPEAT);
                    Some(step)
                }
            },
            Gesture::End(_) => {
                self.repeat_at = None;
                self.held.take().filter(|&part| part == LevelEvent::Auto && self.can(part))
            }
            Gesture::Move(_) | Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                (self.held, self.repeat_at) = (None, None);
                None
            }
        }
    }

    /// When `on_tick` wants to be called (while `+` or `−` is held).
    pub fn deadline(&self) -> Option<Instant> {
        self.repeat_at
    }

    pub fn on_tick(&mut self, now: Instant) -> Option<LevelEvent> {
        if now < self.repeat_at? {
            return None;
        }
        let step = self.held.filter(|&part| self.can(part));
        self.repeat_at = step.map(|_| now + REPEAT);
        step
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let s = &t.sizes;
        cx.canvas.fill_rounded_rect(self.rect, s.radius_tile as f32, PAPER);
        let line_x = self.rect.x + t.mm(1.35);
        self.draw_line(cx, line_x);
        for part in PARTS {
            // Centred in the room beside the line; a press fills only that.
            let cell = self.cell(part).split_right(self.rect.w - s.gap).0;
            let pressed = self.held == Some(part);
            if pressed {
                let mut left = line_x + 2 * s.bar_line;
                if part != LevelEvent::Auto {
                    // The line moves meanwhile: start past its last refresh
                    // tile, or its gray turns black or white with the button.
                    left = left.max((line_x + s.bar_line + TILE - 1) / TILE * TILE);
                }
                let fill = cell.split_right(self.rect.right() - left).0;
                cx.canvas.fill_rounded_rect(fill, s.radius_tile as f32, INK_FILL);
                cx.hint(fill, RefreshMode::Fast);
            }
            let ink = if pressed { PAPER } else { INK };
            match part {
                LevelEvent::Step(step) => {
                    let icon = if step == Step::More { Icon::ZoomIn } else { Icon::ZoomOut };
                    cx.icon(icon, cell, s.icon, if self.can(part) { ink } else { INK_OFF });
                }
                LevelEvent::Auto => self.draw_value(cx, cell, ink, pressed),
            }
        }
    }

    fn draw_line(&self, cx: &mut DrawCx, x: i32) {
        let t = cx.theme;
        let (w, inset) = (t.sizes.bar_line, t.sizes.radius_tile);
        let track = Rect::new(x, self.rect.y + inset, w, self.rect.h - 2 * inset);
        let radius = w as f32 / 2.0;
        cx.canvas.fill_rounded_rect(track, radius, TRACK);
        let level = self.value.clamp(0, self.max);
        let filled = track.split_bottom((track.h * level + self.max / 2) / self.max).0;
        if filled.is_empty() {
            return;
        }
        cx.canvas.fill_rounded_rect(filled, radius, INK);
        if level < self.max {
            // Only the line's own ends are round.
            cx.fill(filled.split_top(w / 2).0, INK);
        }
    }

    /// The icon and number, centred together, and Auto under them.
    fn draw_value(&self, cx: &mut DrawCx, cell: Rect, ink: u8, pressed: bool) {
        let t = cx.theme;
        let (size, gap, style) = (t.sizes.icon_small, t.mm(0.85), t.text.level);
        let number = self.value.to_string();
        let w = cx.text.width(&number, style.style).ceil() as i32;
        let x = cell.x + (cell.w - size - gap - w) / 2;
        cx.icon(self.icon, Rect::new(x, cell.y, size, cell.h), size, ink);
        cx.label(&number, style, ink, Rect::new(x + size + gap, cell.y, w, cell.h), HAlign::Left);
        if let Some(on) = self.auto {
            let (style, gray) = match on {
                true => (t.text.auto_on, ink),
                false => (t.text.auto_off, if pressed { ink } else { INK_OFF }),
            };
            let word = Rect::new(cell.x, cell.y + t.mm(7.55), cell.w, style.line);
            cx.label(&self.auto_label, style, gray, word, HAlign::Center);
        }
    }
}

const PARTS: [LevelEvent; 3] = [LevelEvent::Step(Step::More), LevelEvent::Auto, LevelEvent::Step(Step::Less)];

#[cfg(test)]
mod tests {
    use super::*;

    const MORE: Point = Point::new(80, 60);
    const MIDDLE: Point = Point::new(80, 180);
    const LESS: Point = Point::new(80, 300);

    fn column(value: i32) -> LevelColumn {
        let mut c = LevelColumn::new(Icon::Sun, value, 24);
        c.place(Rect::new(0, 0, 156, 372));
        c
    }

    fn tap(c: &mut LevelColumn, p: Point) -> Option<LevelEvent> {
        c.on_gesture(&Gesture::Down(p));
        c.on_gesture(&Gesture::Tap(p))
    }

    #[test]
    fn each_part_does_its_own_thing() {
        let mut c = column(12);
        assert_eq!(tap(&mut c, MORE), Some(LevelEvent::Step(Step::More)));
        assert_eq!(tap(&mut c, LESS), Some(LevelEvent::Step(Step::Less)));
        assert_eq!(tap(&mut c, MIDDLE), None, "no Auto: the number isn't a button");
        let mut c = c.with_auto(false, "Auto");
        assert_eq!(tap(&mut c, MIDDLE), Some(LevelEvent::Auto));
        assert_eq!(tap(&mut column(24), MORE), None, "nowhere to go");
        assert_eq!(tap(&mut column(0), LESS), None);
    }

    #[test]
    fn a_level_that_reaches_its_end_under_the_finger_goes_no_further() {
        for lift in [Gesture::Tap(MORE), Gesture::LongPress(MORE)] {
            let mut c = column(23);
            c.on_gesture(&Gesture::Down(MORE));
            c.value = 24;
            assert_eq!(c.on_gesture(&lift), None, "{lift:?}");
            assert_eq!(c.deadline(), None);
        }
    }

    #[test]
    fn holding_repeats_up_to_the_end() {
        let mut c = column(22);
        c.on_gesture(&Gesture::Down(MORE));
        assert_eq!(c.on_gesture(&Gesture::LongPress(MORE)), Some(LevelEvent::Step(Step::More)));
        c.value = 23;
        let at = c.deadline().expect("repeating");
        assert_eq!(c.on_tick(at), Some(LevelEvent::Step(Step::More)));
        c.value = 24;
        assert_eq!(c.on_tick(c.deadline().unwrap()), None, "at the end");
        assert_eq!(c.deadline(), None);
        assert_eq!(c.on_gesture(&Gesture::End(MORE)), None, "lifting adds no step");
    }
}
