//! A number stepped by `+` and `−`, on a white tile. A column has `+` on top,
//! the number in the middle and `−` below, with a line at the left showing the
//! level between its limits: the light, the warmth, and the text's numbers
//! (`number`), which have their name below the number. In a row on its own
//! (`lying`) `−` is at the left and `+` at the right, without the line.
//!
//! The light column can have the word Auto under its number, bold when on and
//! gray when off. The number is a little higher then, on or off, and so is the
//! one in the column beside it (`raised`). Tapping the icon, the number or the
//! word switches it. Holding `+` or `−` repeats, as in every stepper.
//!
//! A press is black behind what is pressed: the same size for all three, with
//! equal space beside it, and what is on it in its middle (`press_fill`).

use std::time::Instant;

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, TextRenderer, TextStyle};
use crate::platform::RefreshMode;
use crate::ui::damage::TILE;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_OFF, INK_SOFT, LineStyle, PAPER, TRACK, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::stepper::{REPEAT, Step};
use crate::ui::widgets::tile::{choice_lines, stacked_style};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelEvent {
    /// One step up or down; the caller changes `value`.
    Step(Step),
    /// Auto was tapped.
    Auto,
}

/// What the middle cell shows.
enum Face {
    /// The icon beside the value.
    Icon(Icon),
    /// The value as it is worded, over the number's name.
    Number { text: String, name: String },
}

pub struct LevelColumn {
    face: Face,
    pub value: i32,
    min: i32,
    pub max: i32,
    /// Off: gray, and touches do nothing.
    pub enabled: bool,
    lying: bool,
    /// The least width of `−` and `+` in a row; they are square otherwise.
    ends: i32,
    /// Whether Auto light is on; None shows no word (warmth, or no sensor).
    pub auto: Option<bool>,
    /// The word itself.
    pub auto_label: String,
    /// The number is as high as the one with Auto in the column beside it.
    pub raised: bool,
    rect: Rect,
    held: Option<LevelEvent>,
    repeat_at: Option<Instant>,
}

impl LevelColumn {
    pub fn new(icon: Icon, value: i32, max: i32) -> Self {
        Self::with_face(Face::Icon(icon), value, 0, max)
    }

    /// A column for a number from `min` to `max`, called `name`. `set` gives
    /// it its value.
    pub fn number(name: impl Into<String>, min: i32, max: i32) -> Self {
        Self::with_face(Face::Number { text: String::new(), name: name.into() }, min, min, max)
    }

    /// The same number in one row: `−`, the value over its name, `+`.
    pub fn lying(mut self) -> Self {
        self.lying = true;
        self
    }

    /// In a row, with `−` and `+` at least `ends` wide.
    pub fn lying_wide(self, ends: i32) -> Self {
        Self { ends, ..self.lying() }
    }

    /// The number's value, and how it reads ("120%").
    pub fn set(&mut self, value: i32, shown: String) {
        self.value = value;
        if let Face::Number { text, .. } = &mut self.face {
            *text = shown;
        }
    }

    fn with_face(face: Face, value: i32, min: i32, max: i32) -> Self {
        Self {
            face,
            value,
            min,
            max: max.max(min + 1),
            enabled: true,
            lying: false,
            ends: 0,
            auto: None,
            auto_label: String::new(),
            raised: false,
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

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The width the name needs and the one it has, for `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn name_fit(&self, t: &Theme, text: &mut TextRenderer) -> (i32, i32) {
        let Face::Number { name, .. } = &self.face else { return (0, self.rect.w) };
        let (style, lines) = self.name_lines(text, name, t);
        let needed = lines.into_iter().map(|line| text.width(line, style).ceil() as i32).max();
        (needed.unwrap_or(0), self.name_room(t))
    }

    /// `+` and `−`, for tests that tap them.
    #[cfg(test)]
    pub fn steps(&self) -> [Rect; 2] {
        [Step::More, Step::Less].map(|step| self.cell(LevelEvent::Step(step)))
    }

    /// What is held down.
    pub fn pressed(&self) -> Option<LevelEvent> {
        self.held
    }

    fn cell(&self, part: LevelEvent) -> Rect {
        if self.lying {
            let side = self.rect.h.max(self.ends).min(self.rect.w / 3);
            let (less, rest) = self.rect.split_left(side);
            let (more, middle) = rest.split_right(side);
            return match part {
                LevelEvent::Step(Step::Less) => less,
                LevelEvent::Auto => middle,
                LevelEvent::Step(Step::More) => more,
            };
        }
        let i = match part {
            LevelEvent::Step(Step::More) => 0,
            LevelEvent::Auto => 1,
            LevelEvent::Step(Step::Less) => 2,
        };
        self.rect.rows(3, 0)[i]
    }

    /// Where the line ends and the rest begins.
    fn line_end(&self, t: &Theme) -> i32 {
        self.rect.x + t.mm(LINE_X_MM) + t.sizes.bar_line
    }

    /// The part's cell without the line's room: what is in it is centred there.
    fn face_cell(&self, part: LevelEvent, t: &Theme) -> Rect {
        let cell = self.cell(part);
        if self.lying { cell } else { cell.split_right(self.rect.right() - self.line_end(t)).0 }
    }

    /// The black of a press.
    fn press_fill(&self, part: LevelEvent, t: &Theme) -> Rect {
        let (cell, inset) = (self.face_cell(part, t), t.mm(PRESS_INSET_MM));
        if self.lying {
            // Not under the ends of a long name either.
            return cell.inset(inset);
        }
        let down = if part == LevelEvent::Auto { t.mm(AUTO_UP_MM) } else { 0 };
        cell.inset_xy(t.mm(PRESS_SIDE_MM), inset).moved(0, down)
    }

    /// What of that black refreshes fast. The line moves while `+` or `−` is
    /// held: the fast part starts past its last refresh tile, or the line's
    /// gray turns black or white with the button.
    fn fast_part(&self, part: LevelEvent, t: &Theme) -> Rect {
        let fill = self.press_fill(part, t);
        if self.lying || part == LevelEvent::Auto {
            return fill;
        }
        let clear = (self.line_end(t) + TILE - 1) / TILE * TILE;
        fill.split_right(fill.right() - fill.x.max(clear)).0
    }

    fn can(&self, part: LevelEvent) -> bool {
        let can = match part {
            LevelEvent::Step(Step::More) => self.value < self.max,
            LevelEvent::Step(Step::Less) => self.value > self.min,
            LevelEvent::Auto => self.auto.is_some(),
        };
        can && self.enabled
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
        if !self.lying {
            self.draw_line(cx, self.rect.x + t.mm(LINE_X_MM));
        }
        for part in PARTS {
            let cell = self.face_cell(part, t);
            let pressed = self.held == Some(part) && self.enabled;
            if pressed {
                // `Fast` makes it all black: so is the edge that isn't fast.
                let fill = self.press_fill(part, t);
                cx.canvas.fill_rounded_rect(fill, s.radius_tile as f32, INK);
                cx.hint(self.fast_part(part, t), RefreshMode::Fast);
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
        let range = self.max - self.min;
        let level = self.value.clamp(self.min, self.max) - self.min;
        let filled = track.split_bottom((track.h * level + range / 2) / range).0;
        if filled.is_empty() {
            return;
        }
        cx.canvas.fill_rounded_rect(filled, radius, INK);
        if level < range {
            // Only the line's own ends are round.
            cx.fill(filled.split_top(w / 2).0, INK);
        }
    }

    fn name_room(&self, t: &Theme) -> i32 {
        self.face_cell(LevelEvent::Auto, t).w + if self.lying { 2 * t.mm(PRESS_INSET_MM) } else { -t.sizes.gap / 2 }
    }

    /// The name, smaller where it has to be. In a row, which has less room
    /// for it, it can take two lines.
    fn name_lines<'a>(&self, text: &mut TextRenderer, name: &'a str, t: &Theme) -> (TextStyle, Vec<&'a str>) {
        let (style, room) = (t.text.auto_off.style, self.name_room(t));
        if self.lying {
            return choice_lines(text, name, style, room, t);
        }
        (stacked_style(text, name, style, room, 0), vec![name])
    }

    /// The value over the number's name, centred together.
    fn draw_number(&self, cx: &mut DrawCx, cell: Rect, text: &str, name: &str) {
        let t = cx.theme;
        let value = match text.chars().count() {
            _ if self.lying => t.text.row_title,
            0..4 => t.text.level,
            _ => t.text.level_small,
        };
        let label = t.text.auto_off;
        let line = if self.lying { t.mm(3.4) } else { t.mm(4.4) };
        let (style, names) = self.name_lines(cx.text, name, t);
        let under = if names.len() > 1 { label.line * 9 / 10 } else { label.line };
        let top = cell.y + (cell.h - line - t.border - under * names.len() as i32) / 2;
        let (ink, soft) = if self.enabled { (INK, INK_SOFT) } else { (INK_OFF, INK_OFF) };
        cx.label(text, value, ink, Rect::new(cell.x, top, cell.w, line), HAlign::Center);
        for (y, name) in (top + line + t.border..).step_by(under.max(1) as usize).zip(names) {
            let rect = Rect::new(cell.x, y, cell.w, under).inset_xy((cell.w - self.name_room(t)) / 2, 0);
            cx.label(name, LineStyle { style, line: under }, soft, rect, HAlign::Center);
        }
    }

    /// The word Auto's, bold when on: smaller where a translation is wider than
    /// the black of a press.
    fn auto_style(&self, text: &mut TextRenderer, on: bool, t: &Theme) -> LineStyle {
        let look = if on { t.text.auto_on } else { t.text.auto_off };
        let room = self.press_fill(LevelEvent::Auto, t).w;
        LineStyle { style: stacked_style(text, &self.auto_label, look.style, room, 0), ..look }
    }

    /// The icon and number, centred together, and Auto under them. Together
    /// with the word they are in the middle of `press_fill`.
    fn draw_value(&self, cx: &mut DrawCx, cell: Rect, ink: u8, pressed: bool) {
        let icon = match &self.face {
            Face::Icon(icon) => *icon,
            Face::Number { text, name } => return self.draw_number(cx, cell, text, name),
        };
        let t = cx.theme;
        let up = if self.auto.is_some() || self.raised { t.mm(AUTO_UP_MM) } else { 0 };
        let cell = Rect { y: cell.y - up, ..cell };
        let (size, gap, style) = (t.sizes.icon_small, t.mm(0.85), t.text.level);
        let number = self.value.to_string();
        let w = cx.text.width(&number, style.style).ceil() as i32;
        let x = cell.x + (cell.w - size - gap - w) / 2;
        cx.icon(icon, Rect::new(x, cell.y, size, cell.h), size, ink);
        cx.label(&number, style, ink, Rect::new(x + size + gap, cell.y, w, cell.h), HAlign::Left);
        if let Some(on) = self.auto {
            let gray = if on || pressed { ink } else { INK_OFF };
            let style = self.auto_style(cx.text, on, t);
            let word = Rect::new(cell.x, cell.y + t.mm(7.55), cell.w, style.line);
            cx.label(&self.auto_label, style, gray, word, HAlign::Center);
        }
    }
}

/// From the tile's left edge to the line.
const LINE_X_MM: f32 = 1.35;
/// White around the black of a press: above and below it, and in a row on all
/// sides. A long name in a row reaches as far over the ends of the cells
/// beside it.
const PRESS_INSET_MM: f32 = 0.85;
/// The white beside it in a column, to the line and to the tile's edge.
const PRESS_SIDE_MM: f32 = 0.75;
/// How far the number moves up for the word under it, and the black behind
/// the two down, so that they meet in the middle.
const AUTO_UP_MM: f32 = 0.7;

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

    /// The design's pixels: even space beside the black, one size for all three,
    /// and room for the highest number. In every place across the refresh tiles
    /// the fast part keeps off the line's.
    #[test]
    fn a_press_is_even_and_as_large_on_every_part() {
        let (mut text, t) = (TextRenderer::new(), Theme::for_dpi(300));
        let mut c = column(24).with_auto(true, "Auto");
        c.place(Rect::new(886, 0, 156, 372));
        let fills = PARTS.map(|part| c.press_fill(part, &t));
        assert_eq!(fills, [10, 142, 258].map(|y| Rect::new(919, y, 114, 104)));
        assert_eq!((fills[0].x - c.line_end(&t), c.rect.right() - fills[0].right()), (9, 9));
        let face = t.sizes.icon_small + t.mm(0.85) + text.width("24", t.text.level.style).ceil() as i32;
        assert!(face < 114, "{face}");
        for &l10n in crate::i18n::locales() {
            c.auto_label = l10n.t("drawer-auto-brightness").into_owned();
            for on in [false, true] {
                let style = c.auto_style(&mut text, on, &t).style;
                assert!(text.width(&c.auto_label, style) <= 114.0, "[{}] {}", l10n.code(), c.auto_label);
            }
        }
        for x in 0..TILE {
            c.place(Rect::new(x, 0, 156, 372));
            for part in [Step::More, Step::Less].map(LevelEvent::Step) {
                let (fill, fast) = (c.press_fill(part, &t), c.fast_part(part, &t));
                assert!(fill.contains_rect(&fast) && fast.right() == fill.right(), "at {x}: {fast:?}");
                assert!(fast.x / TILE > (c.line_end(&t) - 1) / TILE, "at {x}: {fast:?}");
            }
        }
        let row = LevelColumn::number("Contrast", 0, 9).lying();
        let row = LevelColumn { rect: Rect::new(0, 0, 324, 106), ..row };
        let fills = [Step::Less, Step::More].map(|step| row.press_fill(LevelEvent::Step(step), &t));
        assert_eq!(fills, [0, 218].map(|x| Rect::new(x, 0, 106, 106).inset(10)));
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
    fn a_number_steps_between_its_own_limits_upright_and_lying() {
        for lying in [false, true] {
            let mut c = LevelColumn::number("Contrast", -5, 34);
            if lying {
                c = c.lying();
            }
            c.place(if lying { Rect::new(0, 0, 324, 106) } else { Rect::new(0, 0, 156, 352) });
            let [more, less] = c.steps().map(|r| r.center());
            assert_eq!(tap(&mut c, less), None, "the lowest");
            assert_eq!(tap(&mut c, more), Some(LevelEvent::Step(Step::More)));
            c.set(0, "0".into());
            assert_eq!(tap(&mut c, less), Some(LevelEvent::Step(Step::Less)), "below zero");
            c.enabled = false;
            assert_eq!(tap(&mut c, more), None, "it does nothing now");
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
