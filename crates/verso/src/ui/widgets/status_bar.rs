//! The status bar of the redesign: the time on the left, the battery on the
//! right, on `BAR`. The same height, place and gray on every page, and in a
//! book while a panel is open. It holds nothing else. It reads the time as it is
//! drawn; its page waits for the next minute (`deadline`) to draw it again.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::clock::LocalTime;
use crate::geom::Rect;
use crate::gfx::HAlign;
use crate::ui::gesture::Gesture;
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent, battery_label};

#[derive(Default)]
pub struct StatusBar {
    /// When the time it shows is another: None until it is drawn.
    due: Option<Instant>,
    rect: Rect,
    battery: Rect,
    battery_press: Press,
}

impl StatusBar {
    /// Places the bar across the top of `screen`. Pages start right under
    /// it, so the battery's touch area is no taller than the bar.
    pub fn place(&mut self, screen: Rect, t: &Theme) {
        self.rect = screen.split_top(t.sizes.status_h).0;
        self.battery = self.rect.split_right(t.sizes.margin_page + t.target).0;
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// True when the battery was tapped, which opens quick settings.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        self.battery_press.on_gesture(g, self.battery) == Some(PressEvent::Tap)
    }

    #[cfg(test)]
    pub(crate) fn battery_rect(&self) -> Rect {
        self.battery
    }

    /// When the page is due to draw it again.
    pub fn deadline(&self) -> Option<Instant> {
        self.due
    }

    /// Whether the time it shows is another by `now`, said once.
    pub fn take_due(&mut self, now: Instant) -> bool {
        self.due.take_if(|at| now >= *at).is_some()
    }

    /// The time can be any other since it was drawn: the device slept, or
    /// another screen was open.
    pub fn outdated(&mut self, now: Instant) {
        self.due = Some(now);
    }

    /// With the time in 12 hours (`twelve`) or in 24 (`screens::nav::twelve_hours`).
    pub fn draw(&mut self, cx: &mut DrawCx, twelve: bool) {
        let time = LocalTime::now().map(|now| if twelve { now.h12(cx.l10n) } else { now.h24() });
        self.due = Some(next_minute(Instant::now()));
        let t = cx.theme;
        cx.fill(self.rect, BAR);
        let row = self.rect.inset_xy(t.sizes.margin_page, 0);
        let mut left = row;
        if let Some(battery) = cx.battery {
            let label = battery_label(battery);
            let w = cx.text.width(&label, t.text.status.style).ceil() as i32;
            let (text, rest) = row.split_right(w);
            cx.label(&label, t.text.status, INK, text, HAlign::Left);
            let icon = t.mm(3.05);
            let square = Rect::new(text.x - t.mm(0.7) - icon, row.y + (row.h - icon) / 2, icon, icon);
            cx.battery_icon(square, battery, INK);
            // White like the buttons in the bars.
            let shown = Rect::new(square.x, row.y, row.right() - square.x, row.h).inset_xy(-t.mm(1.2), t.border);
            cx.tap(self.battery, Look::White, shown, t.sizes.radius_tile);
            left = Rect { w: (square.x - t.sizes.gap - rest.x).max(0), ..rest };
        }
        if let Some(time) = &time {
            cx.label(time, t.text.status, INK, left, HAlign::Left);
        }
    }
}

/// When the time next changes.
fn next_minute(now: Instant) -> Instant {
    let unix = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    now + Duration::from_secs(60 - unix % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};

    #[test]
    fn the_time_is_due_once_a_minute_after_it_was_drawn() {
        let t = Theme::for_dpi(300);
        let mut bar = StatusBar::default();
        assert_eq!(bar.deadline(), None, "nothing shows yet");
        let (mut text, mut icons, mut canvas) = (TextRenderer::new(), IconRenderer::default(), Canvas::new(200, 50));
        let mut draw = |bar: &mut StatusBar| {
            bar.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut Vec::new()), false);
            bar.deadline().expect("the next minute")
        };
        let before = Instant::now();
        let due = draw(&mut bar);
        assert!(due > before && due <= Instant::now() + Duration::from_secs(60));
        assert!(!bar.take_due(before) && bar.take_due(due));
        assert!(!bar.take_due(due), "until it is drawn again");
        draw(&mut bar);
        bar.outdated(before);
        assert!(bar.take_due(before));
    }

    #[test]
    fn only_the_battery_end_takes_taps() {
        let t = Theme::for_dpi(300);
        let mut bar = StatusBar::default();
        bar.place(Rect::new(0, 0, 1236, 1648), &t);
        let mut tap = |x: i32, y: i32| {
            let p = Point::new(x, y);
            bar.on_gesture(&Gesture::Down(p));
            bar.on_gesture(&Gesture::Tap(p))
        };
        assert!(tap(1160, 20));
        assert!(tap(1235, 0), "up to the corner of the screen");
        assert!(!tap(80, 20), "the time isn't a button");
        assert!(!tap(1160, 60), "a page's own buttons start under the bar");
    }
}
