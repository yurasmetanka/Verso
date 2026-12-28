//! Setup's bottom bar: Back, how far it is, Skip setup, and Next in white
//! under the thumb. For the left hand Next is the first of them.

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::store::Hand;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK_SOFT, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::NavButton;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Go {
    Back,
    Skip,
    /// Start on the last page.
    Next,
}

#[derive(Default)]
pub(super) struct Bar {
    rect: Rect,
    /// The one it is for, once it is placed.
    hand: Option<Hand>,
    count: Rect,
    of: String,
    buttons: Vec<(Go, NavButton)>,
}

impl Bar {
    /// The bar of page `page` of `pages`, across the bottom of `screen`.
    pub(super) fn new((page, pages): (usize, usize), hand: Hand, screen: Rect, t: &Theme, l10n: L10n) -> Self {
        let s = &t.sizes;
        let rect = screen.split_bottom(s.nav_bar_h).0;
        let row = rect.inset_xy(s.pad_panel, (rect.h - s.nav_h) / 2);
        // Back's place and Skip's stay empty where there is nothing for them.
        let places: Vec<Rect> = row.columns(4, s.gap).into_iter().collect();
        let [next, back, count, skip] = if hand == Hand::Left { [0, 1, 2, 3] } else { [3, 0, 1, 2] };
        let last = page + 1 == pages;
        let button = |go, place: usize, icon, labels: &[&str]| {
            let labels = labels.iter().map(|label| l10n.t(label).into_owned()).collect();
            let mut button = NavButton::new(icon, labels);
            button.place(places[place]);
            (go, button)
        };
        let mut buttons = Vec::new();
        if page > 0 {
            buttons.push(button(Go::Back, back, Icon::ChevronLeft, &["setup-back"]));
        }
        if last {
            buttons.push(button(Go::Next, next, Icon::Check, &["setup-start"]));
        } else {
            buttons.push(button(Go::Skip, skip, Icon::Close, &["setup-skip-setup", "setup-skip"]));
            buttons.push(button(Go::Next, next, Icon::ChevronRight, &["setup-next"]));
        }
        let of = l10n.fmt("setup-page-count", &[("current", (page + 1).into()), ("total", pages.into())]);
        Self { rect, hand: Some(hand), count: places[count], of, buttons }
    }

    pub(super) fn rect(&self) -> Rect {
        self.rect
    }

    pub(super) fn is_for(&self, hand: Hand) -> bool {
        self.hand == Some(hand)
    }

    /// Gray, without touches: nothing leaves the page now.
    pub(super) fn set_off(&mut self, off: bool) {
        self.buttons.iter_mut().for_each(|(_, button)| button.off = off);
    }

    pub(super) fn pressed(&self) -> Option<Go> {
        self.buttons.iter().find(|(_, button)| button.is_pressed()).map(|(go, _)| *go)
    }

    pub(super) fn let_go(&mut self) {
        self.on_gesture(&Gesture::Cancel(Default::default()));
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<Go> {
        let mut tapped = None;
        for (go, button) in &mut self.buttons {
            if button.on_gesture(g) {
                tapped = Some(*go);
            }
        }
        tapped
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        cx.fill(self.rect, BAR);
        cx.page_ends(self.rect.y);
        cx.label(&self.of, cx.theme.text.author, INK_SOFT, self.count, HAlign::Center);
        for (go, button) in &self.buttons {
            button.draw(cx, *go == Go::Next);
        }
    }

    #[cfg(test)]
    pub(super) fn button(&self, go: Go) -> Option<&NavButton> {
        self.buttons.iter().find(|(at, _)| *at == go).map(|(_, button)| button)
    }

    #[cfg(test)]
    pub(super) fn count_rect(&self) -> Rect {
        self.count
    }
}
