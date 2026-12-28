//! The bottom bar while Library or Search selects or moves: what is being
//! done and a hint over a row of actions. It is as high as the bar with the
//! current book's strip, so nothing on the page moves when it takes that
//! bar's place.
use super::*;
use crate::ui::theme::INK_SOFT;
use crate::ui::widgets::NavButton;
use crate::ui::widgets::side_panel::Side;

/// The text's distance from the strip's ends: on the page's margins.
const TEXT_SIDE_MM: f32 = 1.86;
/// Between the text at the left and the hint.
const HINT_GAP_MM: f32 = 2.7;

pub(super) struct ActionBar<T> {
    bar: BottomBar,
    actions: Vec<T>,
}

impl<T: Copy + PartialEq> ActionBar<T> {
    /// `leave` is the action that ends it, at the edge where the hand is.
    pub(super) fn new(side: Side, actions: Vec<(T, Icon, String)>, leave: (T, Icon, String)) -> Self {
        let mut all = actions;
        let at = if side == Side::Left { 0 } else { all.len() };
        all.insert(at, leave);
        let (actions, buttons): (Vec<_>, Vec<_>) =
            all.into_iter().map(|(action, icon, label)| (action, NavButton::new(icon, vec![label]))).unzip();
        Self { bar: BottomBar::new(buttons, None), actions }
    }

    pub(super) fn place(&mut self, screen: Rect, t: &Theme) {
        self.bar.place(screen, true, t);
    }

    /// Grays `action`, or gives it back.
    pub(super) fn set_off(&mut self, action: T, off: bool) {
        if let Some(i) = self.actions.iter().position(|&a| a == action) {
            self.bar.buttons[i].off = off;
        }
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.bar.pressed()
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<T> {
        self.bar.on_gesture(g).map(|i| self.actions[i])
    }

    /// The line over the buttons.
    pub(super) fn line(&self, t: &Theme) -> Rect {
        self.bar.strip().unwrap_or_default().inset_xy(t.mm(TEXT_SIDE_MM), 0)
    }

    /// `title` says what is done, and `hint`, in gray, more about it where
    /// there is room beside it.
    pub(super) fn draw(&self, cx: &mut DrawCx, title: &str, hint: &str) {
        self.bar.draw(cx);
        let t = cx.theme;
        let line = self.line(t);
        cx.label(title, t.text.bar_title, INK, line, HAlign::Left);
        if hint_fits(cx, title, hint, line) {
            cx.label(hint, t.text.detail, INK_SOFT, line, HAlign::Right);
        }
    }

    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        self.bar.rect()
    }

    #[cfg(test)]
    pub(super) fn action(&self, action: T) -> (Rect, bool) {
        let i = self.actions.iter().position(|&a| a == action).expect("an action of this bar");
        (self.bar.button_rect(i), self.bar.buttons[i].off)
    }

    /// Every button's label in the room it has, for `ui::fit`.
    #[cfg(test)]
    pub(super) fn fit_samples(&self, text: &mut crate::gfx::TextRenderer, t: &Theme) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::widgets::tile::stacked_style;
        let room = self.bar.label_width(t);
        let sample = |(i, button): (usize, &NavButton)| {
            let label = &button.labels[0];
            let style = stacked_style(text, label, t.text.nav_label.style, room, t.mm(0.7));
            let needed = text.width(label, style).ceil() as i32;
            let rect = Rect { w: room, ..self.bar.button_rect(i) };
            crate::ui::fit::Parts::new("ActionBar", self.bar.rect(), []).title(rect, needed)
        };
        self.bar.buttons.iter().enumerate().map(sample).collect()
    }
}

/// Whether `hint` has room at the right of `title` in `line`.
fn hint_fits(cx: &mut DrawCx, title: &str, hint: &str, line: Rect) -> bool {
    let t = cx.theme;
    let used = cx.text.width(title, t.text.bar_title.style) + cx.text.width(hint, t.text.detail.style);
    used.ceil() as i32 + t.mm(HINT_GAP_MM) <= line.w
}
