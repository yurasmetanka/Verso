//! The bar while a selection is extended across pages, or a saved highlight
//! adjusted: Page back, Page on, Cancel and Done, with a line that says how in
//! a tab on it, across from the hand. A swipe to the side on the bar turns the
//! page as Page back and Page on do; on the page it would select.

use super::*;
use crate::ui::widgets::{BottomBar, NavButton, Toast, side_panel::Side};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum Extend {
    PageBack,
    PageOn,
    Cancel,
    Done,
}

impl ExtendBar {
    /// `adjusting`: a saved highlight is being edited, so the last button
    /// saves it instead of finishing a new selection.
    pub fn new(t: &Theme, screen: Rect, hand: Side, l10n: L10n, adjusting: bool) -> Self {
        // Done is under the thumb, with Cancel beside it.
        let order = match hand {
            Side::Right => [Extend::PageBack, Extend::PageOn, Extend::Cancel, Extend::Done],
            Side::Left => [Extend::Done, Extend::Cancel, Extend::PageBack, Extend::PageOn],
        };
        let buttons = order.map(|button| {
            let (icon, key) = match button {
                Extend::PageBack => (Icon::ChevronLeft, "extend-page-back"),
                Extend::PageOn => (Icon::ChevronRight, "extend-page-on"),
                Extend::Cancel => (Icon::Close, "extend-cancel"),
                Extend::Done => (Icon::Check, if adjusting { "extend-save" } else { "extend-done" }),
            };
            NavButton::new(icon, vec![l10n.t(key).into_owned()])
        });
        let mut bar = BottomBar::new(buttons, None);
        bar.place(screen, false, t);
        Self { bar, order, hint: Toast::working(l10n.t("extend-hint")), hint_at: Rect::default(), owns: false }
    }
    pub fn rect(&self) -> Rect {
        self.bar.rect()
    }
    /// Where a button is, and what it says.
    #[cfg(test)]
    pub fn button(&self, button: Extend) -> (Rect, &str) {
        let button = &self.bar.buttons[self.order.iter().position(|b| *b == button).unwrap()];
        (button.rect(), &button.labels[0])
    }
    /// The bar's buttons, for the test of the room between them.
    #[cfg(test)]
    pub fn buttons(&self) -> &[NavButton] {
        &self.bar.buttons
    }
    /// Which buttons there is something for, on `page` of `pages`. Done waits
    /// for the selection's text, which the next step acts on.
    pub fn follow(&mut self, page: usize, pages: usize, busy: bool) {
        for (button, what) in self.bar.buttons.iter_mut().zip(self.order) {
            button.off = match what {
                Extend::PageBack => busy || page == 0,
                Extend::PageOn => busy || page + 1 >= pages,
                Extend::Cancel => false,
                Extend::Done => busy,
            };
        }
    }
    /// Where the line that says how goes. It stands on the bar.
    pub fn hint_rect(&mut self, cx: &mut DrawCx) -> Rect {
        cx.page_ends(self.bar.rect().y);
        self.hint_at = self.hint.rect(cx);
        self.hint_at
    }
    pub fn draw(&self, cx: &mut DrawCx) {
        self.bar.draw(cx);
        // The app's own message has the same place.
        if !cx.said {
            let hint = self.hint.draw(cx);
            cx.cover_touches(hint);
        }
    }
    /// Returns whether the bar, or its line, owns this touch. Ownership is decided by where
    /// the touch starts, so a drag that began on a selection handle (which
    /// takes priority over the buttons under it) is never swallowed on its way
    /// through the strip, and a touch that began on the bar never reaches the
    /// selection.
    pub fn gesture(&mut self, g: &Gesture, on_handle: bool) -> (bool, Option<Extend>) {
        if let Gesture::Down(p) = *g {
            self.owns = (self.bar.rect().contains(p) || self.hint_at.contains(p)) && !on_handle;
        }
        if !self.owns {
            return (false, None);
        }
        if g.ends_touch() {
            self.owns = false;
        }
        (true, self.bar.on_gesture(g).map(|i| self.order[i]).or_else(|| self.swiped(g)))
    }
    /// The button that a swipe to the side stands for, unless it is off.
    fn swiped(&self, g: &Gesture) -> Option<Extend> {
        let (by, _) = g.sideways()?;
        let way = if by < 0 { Extend::PageBack } else { Extend::PageOn };
        let on = self.order.iter().zip(&self.bar.buttons).any(|(what, button)| *what == way && !button.off);
        on.then_some(way)
    }
}
