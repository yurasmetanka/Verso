//! Pieces every widget shares: the drawing context and press tracking.
//!
//! Widgets are plain structs owned by their screen.
//! A screen places them (`place`), draws them, and passes each gesture to
//! them; a widget answers with a typed result (clicked, new value, row…).
//! Every widget gets every gesture, but only reacts to a touch that started
//! on it, so hit areas of different widgets must not overlap.

use crate::geom::Rect;
use crate::gfx::{Canvas, HAlign, Icon, IconRenderer, TextRenderer, TextStyle};
use crate::platform::{RefreshMode, Update};
use crate::ui::gesture::Gesture;
use crate::ui::press::{Look, Target};
use crate::ui::theme::{LineStyle, Theme};
use crate::ui::widgets::side_panel::Side;

/// The light as the app knows it, for what shows it (`DrawCx::light`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LightState {
    pub light: crate::platform::Frontlight,
    /// The top step of each level.
    pub range: crate::platform::LightRange,
    /// Whether auto brightness is on; None without a light sensor.
    pub auto: Option<bool>,
}

/// What this frame has drawn so far that a message or a question must keep
/// clear of. The bars, the keyboard and the panels say it as they draw, so it
/// is always true of what is on screen.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    /// Where the page ends: the top of the bottom bar or the keyboard, else
    /// the screen's own edge.
    pub bottom: i32,
    /// The open panel, the one drawn last: its side and all it covers.
    pub panel: Option<(Side, Rect)>,
    /// The top of a sheet over the page and its bar.
    pub sheet: Option<i32>,
}

/// How far a pressed row goes beyond its text.
const ROW_PRESS_PAD_MM: f32 = 1.2;
/// How thick the frame of a pressed cover is.
const COVER_PRESS_MM: f32 = 1.2;

/// Everything needed to draw a frame.
pub struct DrawCx<'a> {
    pub canvas: &'a mut Canvas,
    pub text: &'a mut TextRenderer,
    pub icons: &'a mut IconRenderer,
    pub theme: &'a Theme,
    pub l10n: crate::i18n::L10n,
    pub battery: Option<crate::platform::Battery>,
    /// None: no frontlight, or not read yet.
    pub light: Option<LightState>,
    /// The side of the hand holding the device: the one place a message or a
    /// question gets it from, asked again for every frame.
    pub hand: Side,
    /// Only the page: a question over everything takes the place of the panel,
    /// menu or keyboard that is open, which comes back when it closes.
    pub bare: bool,
    /// The app has a message of its own over this frame, where a screen would
    /// put one.
    pub said: bool,
    pub ground: Ground,
    /// What can be tapped, the last ones on top (`ui/press.rs`).
    pub targets: Vec<Target>,
    /// The panels, sheets, keyboards and messages drawn over the page. Where
    /// one is gone in the next frame, `App::frame` cleans up its shadow.
    pub panels: Vec<Rect>,
    hints: &'a mut Vec<Update>,
}

impl<'a> DrawCx<'a> {
    pub fn new(
        canvas: &'a mut Canvas,
        text: &'a mut TextRenderer,
        icons: &'a mut IconRenderer,
        theme: &'a Theme,
        l10n: crate::i18n::L10n,
        hints: &'a mut Vec<Update>,
    ) -> Self {
        let ground = Ground { bottom: canvas.bounds().bottom(), panel: None, sheet: None };
        Self {
            canvas,
            text,
            icons,
            theme,
            l10n,
            hints,
            battery: None,
            light: None,
            hand: Side::Right,
            bare: false,
            said: false,
            ground,
            targets: Vec::new(),
            panels: Vec::new(),
        }
    }

    /// `new` in English, for tests that draw a widget or screen alone.
    #[cfg(test)]
    pub fn english(
        canvas: &'a mut Canvas,
        text: &'a mut TextRenderer,
        icons: &'a mut IconRenderer,
        theme: &'a Theme,
        hints: &'a mut Vec<Update>,
    ) -> Self {
        Self::new(canvas, text, icons, theme, crate::i18n::L10n::english(), hints)
    }

    /// Asks for `mode` wherever `rect` changed in this frame (see `ui::damage`).
    /// Hints are for widget-level `Fast` or `Ui` feedback; stronger modes
    /// (`Page`, `Full`) belong in `EventCx::refresh` so `App::frame` can decide
    /// full-screen bypasses before mutating the canvas.
    pub fn hint(&mut self, rect: Rect, mode: RefreshMode) {
        debug_assert!(mode <= RefreshMode::Ui, "DrawCx::hint only supports Fast or Ui; got {mode:?}");
        self.hints.push(Update { rect, mode });
    }

    /// Something that can be tapped: in `hit`, and `rect` with corners of
    /// `radius` shows the press.
    pub fn tap(&mut self, hit: Rect, look: Look, rect: Rect, radius: i32) {
        self.targets.push(Target::new(hit, look, rect, radius));
    }

    /// A row on paper: pressed, it is black a little beyond its text.
    pub fn tap_row(&mut self, row: Rect) {
        self.targets.push(self.row_target(row));
    }

    /// `tap_row` with a picture that stays as it is.
    pub fn tap_row_with(&mut self, row: Rect, picture: Rect) {
        self.targets.push(self.row_target(row).keeping(picture));
    }

    /// `tap_row`, for a row with something more to say.
    pub fn row_target(&self, row: Rect) -> Target {
        let (s, pad) = (&self.theme.sizes, self.theme.mm(ROW_PRESS_PAD_MM));
        let shown = Rect::new(row.x - pad, row.y + s.divider, row.w + 2 * pad, row.h - s.divider);
        Target::new(row, Look::Inverted, shown, s.radius_tile)
    }

    /// A cover: pressed, it has a thick frame.
    pub fn tap_cover(&mut self, hit: Rect, cover: Rect) {
        self.tap(hit, Look::Framed(self.theme.mm(COVER_PRESS_MM)), cover, 0);
    }

    /// What is drawn from here on takes every touch: nothing drawn before it
    /// can be tapped now.
    pub fn take_touches(&mut self) {
        self.targets.clear();
    }

    /// Nothing drawn before in `area` can be tapped: something covers it.
    pub fn cover_touches(&mut self, area: Rect) {
        self.targets.push(Target { parts: Vec::new(), ..Target::new(area, Look::Inverted, area, 0) });
    }

    /// The page ends at `y`: a bar or the keyboard starts there.
    pub fn page_ends(&mut self, y: i32) {
        self.ground.bottom = self.ground.bottom.min(y);
    }

    pub fn bounds(&self) -> Rect {
        self.canvas.bounds()
    }

    pub fn fill(&mut self, rect: Rect, gray: u8) {
        self.canvas.fill_rect(rect, gray);
    }

    /// A highlight colour's square sample: its fill (as the page shows it,
    /// light or dark) inside an `outline` that keeps pale fills visible.
    pub fn swatch(&mut self, rect: Rect, tint: crate::gfx::Tint, outline: u8) {
        self.canvas.fill_rect_color(rect, tint.shades(self.canvas.is_dark()).0);
        self.canvas.stroke_rounded_rect(rect, 0.0, self.theme.hairline.max(1) as f32, outline);
    }

    /// One line of text, cut short with "…" if needed.
    pub fn line(&mut self, text: &str, style: TextStyle, rect: Rect, align: HAlign) {
        self.text.line(self.canvas, text, style, rect, align);
    }

    /// One line in one of the redesign's text styles, cut short with "…" if
    /// needed, placed in the height of `rect` as its line is.
    pub fn label(&mut self, text: &str, style: LineStyle, gray: u8, rect: Rect, align: HAlign) {
        self.line(text, style.style.gray(gray), rect.moved(0, style.drop()), align);
    }

    /// A name and a smaller line under it, both halfway up `room`, or the name
    /// alone where `line` is empty. Each with its gray.
    pub fn name_over_line(&mut self, (name, style, gray): (&str, LineStyle, u8), (line, soft): (&str, u8), room: Rect) {
        let detail = self.theme.text.detail;
        let line_h = if line.is_empty() { 0 } else { detail.line };
        let first = Rect { y: room.y + (room.h - style.line - line_h) / 2, h: style.line, ..room };
        self.label(name, style, gray, first, HAlign::Left);
        if line_h > 0 {
            self.label(line, detail, soft, Rect { y: first.bottom(), h: line_h, ..room }, HAlign::Left);
        }
    }

    /// Wrapped text in one of the redesign's text styles, as many lines as
    /// `rect` has room for, the last cut short with "…".
    pub fn lines(&mut self, text: &str, style: LineStyle, gray: u8, rect: Rect) {
        let fit = (rect.h / style.line.max(1)) as usize;
        let starts = self.text.line_starts(text, style.style, rect.w);
        for (i, &start) in starts.iter().enumerate().take(fit) {
            let end = if i + 1 == fit { text.len() } else { starts.get(i + 1).copied().unwrap_or(text.len()) };
            let line = Rect { y: rect.y + i as i32 * style.line, h: style.line, ..rect };
            self.label(text[start..end].trim(), style, gray, line, HAlign::Left);
        }
    }

    /// One line without a width limit, from the left of `rect` and clipped
    /// to it. Reuses the layout `text.width` measured.
    pub fn line_measured(&mut self, text: &str, style: TextStyle, rect: Rect) {
        self.text.line_measured(self.canvas, text, style, rect);
    }

    /// Wrapped text, as many lines as fit.
    pub fn paragraph(&mut self, text: &str, style: TextStyle, rect: Rect, align: HAlign) {
        self.text.draw(self.canvas, text, style, rect, align);
    }

    /// An icon of `size` centred in `rect`.
    pub fn icon(&mut self, icon: Icon, rect: Rect, size: i32, gray: u8) {
        self.icons.draw(self.canvas, icon, rect.center_box(size, size), gray);
    }

    /// A horizontal line of the given thickness, centred on `y`.
    pub fn hline(&mut self, y: i32, x0: i32, x1: i32, thickness: i32, gray: u8) {
        self.canvas.fill_rect(Rect::new(x0, y - thickness / 2, x1 - x0, thickness), gray);
    }

    /// A battery outline filled to its level, or with a bolt while charging.
    pub fn battery_icon(&mut self, square: Rect, battery: crate::platform::Battery, gray: u8) {
        if square.is_empty() {
            return;
        }
        let icon = if battery.charging { Icon::BatteryCharging } else { Icon::Battery };
        self.icons.draw(self.canvas, icon, square, gray);
        if !battery.charging {
            // Inside the 24-unit outline (body x 2–18, y 7–17, 2-unit stroke),
            // one unit clear of the stroke: x 4–16, y 9–15.
            let unit = square.w as f32 / 24.0;
            let full = 12.0 * unit;
            let w = (full * battery.percent.min(100) as f32 / 100.0).round() as i32;
            let x = square.x + (4.0 * unit).round() as i32;
            let y = square.y + (9.0 * unit).round() as i32;
            self.fill(Rect::new(x, y, w.max(1), (6.0 * unit).round() as i32), gray);
        }
    }
}

pub(super) fn battery_label(battery: crate::platform::Battery) -> String {
    format!("{}%", battery.percent.min(100))
}

/// Tracks a finger on something you can tap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    down: bool,
}

/// How a touch on a pressable thing ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressEvent {
    Tap,
    /// Held still; the finger is still down.
    LongPress,
    /// Lifted after a long-press.
    LongPressEnd,
}

impl Press {
    /// True while a finger that started on the widget is down and hasn't
    /// moved away. The widget shows this as pressed (inverted).
    pub fn is_down(&self) -> bool {
        self.down
    }

    /// Feeds a gesture. `area` is the touch area.
    pub fn on_gesture(&mut self, g: &Gesture, area: Rect) -> Option<PressEvent> {
        match *g {
            Gesture::Down(p) => {
                self.down = area.contains(p);
                None
            }
            // Moving away means it's no longer a tap.
            Gesture::Move(_) | Gesture::Swipe { .. } | Gesture::Cancel(_) => {
                self.down = false;
                None
            }
            Gesture::Tap(_) if self.down => {
                self.down = false;
                Some(PressEvent::Tap)
            }
            Gesture::LongPress(_) if self.down => Some(PressEvent::LongPress),
            Gesture::End(_) if self.down => {
                self.down = false;
                Some(PressEvent::LongPressEnd)
            }
            _ => None,
        }
    }

    /// Feeds a gesture. Whether it ended as a tap, a slow one too.
    pub fn tapped(&mut self, g: &Gesture, area: Rect) -> bool {
        matches!(self.on_gesture(g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    const AREA: Rect = Rect::new(0, 0, 100, 100);
    const IN: Point = Point::new(50, 50);
    const OUT: Point = Point::new(150, 50);

    #[test]
    fn tap_on_it() {
        let mut p = Press::default();
        assert_eq!(p.on_gesture(&Gesture::Down(IN), AREA), None);
        assert!(p.is_down());
        assert_eq!(p.on_gesture(&Gesture::Tap(IN), AREA), Some(PressEvent::Tap));
        assert!(!p.is_down());
    }

    #[test]
    fn touches_elsewhere_are_ignored() {
        let mut p = Press::default();
        p.on_gesture(&Gesture::Down(OUT), AREA);
        assert!(!p.is_down());
        assert_eq!(p.on_gesture(&Gesture::Tap(OUT), AREA), None);
        // A touch that started elsewhere (a long press that opened this
        // screen) moves onto it and lifts there: no Down, so nothing.
        let mut p = Press::default();
        assert_eq!(p.on_gesture(&Gesture::Move(IN), AREA), None);
        assert_eq!(p.on_gesture(&Gesture::End(IN), AREA), None);
        assert!(!p.is_down());
    }

    #[test]
    fn moving_away_cancels() {
        let mut p = Press::default();
        p.on_gesture(&Gesture::Down(IN), AREA);
        p.on_gesture(&Gesture::Move(OUT), AREA);
        assert!(!p.is_down());
        assert_eq!(p.on_gesture(&Gesture::Cancel(OUT), AREA), None);
    }

    #[test]
    fn long_press_then_end() {
        let mut p = Press::default();
        p.on_gesture(&Gesture::Down(IN), AREA);
        assert_eq!(p.on_gesture(&Gesture::LongPress(IN), AREA), Some(PressEvent::LongPress));
        assert!(p.is_down(), "still pressed while held");
        assert_eq!(p.on_gesture(&Gesture::End(IN), AREA), Some(PressEvent::LongPressEnd));
        assert!(!p.is_down());
    }

    #[test]
    fn battery_icon_fills_by_level_shows_bolt_and_stays_in_bounds() {
        use crate::platform::Battery;
        use crate::ui::theme::PAPER;
        let t = Theme::for_dpi(300);
        let slot = Rect::new(460, 0, t.top_bar, t.top_bar);
        let render = |battery: Option<Battery>, rect: Rect| {
            let mut canvas = Canvas::new(800, t.top_bar as u32);
            canvas.fill(PAPER);
            let (mut text, mut icons, mut hits) = (TextRenderer::new(), IconRenderer::default(), vec![]);
            let mut cx = DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut hits);
            if let Some(battery) = battery {
                cx.battery_icon(rect, battery, 0);
            }
            canvas.gray_data().to_vec()
        };
        let ink = |pixels: &[u8], r: Rect| {
            (r.y..r.bottom())
                .flat_map(|y| (r.x..r.right()).map(move |x| pixels[y as usize * 800 + x as usize]))
                .filter(|&p| p < PAPER)
                .count()
        };
        let full_screen = Rect::new(0, 0, 800, t.top_bar);
        let none = render(None, slot);
        assert_eq!(ink(&none, full_screen), 0);
        let low = render(Some(Battery { percent: 15, charging: false }), slot);
        let high = render(Some(Battery { percent: 95, charging: false }), slot);
        let charging = render(Some(Battery { percent: 95, charging: true }), slot);
        assert!(ink(&high, slot) > ink(&low, slot), "fill grows with charge");
        assert_ne!(high, charging, "charging draws the bolt instead of the fill");
        assert_eq!(ink(&high, slot), ink(&high, full_screen), "nothing overflows the battery slot");
        assert_eq!(ink(&charging, slot), ink(&charging, full_screen), "charging never overflows either");
    }
}
