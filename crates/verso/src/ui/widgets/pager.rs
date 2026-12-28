//! ‹ "1 of 6" › — moves between pages of content. Swiping left or right on
//! the content does the same; screens pass swipes to `on_swipe`. The arrows
//! wrap around (‹ on the first page goes to the last) once the page count is
//! final; swipes stop at the ends. Library and Search have their pages in the
//! page's title instead (`page_header`).

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon};
use crate::i18n::L10n;
use crate::platform::KeyAction;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::theme::{INK2, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::button::IconButton;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PagerEvent {
    /// An arrow moved to this page.
    Changed(usize),
}

pub struct Pager {
    pub page: usize,
    pub pages: usize,
    /// More pages are being laid out; the available pages remain navigable.
    pub incomplete: bool,
    rect: Rect,
    prev: IconButton,
    next: IconButton,
    turned: bool,
}

impl Pager {
    pub fn new(pages: usize) -> Self {
        Self {
            page: 0,
            pages: pages.max(1),
            incomplete: false,
            rect: Rect::default(),
            prev: IconButton::new(Icon::ChevronLeft),
            next: IconButton::new(Icon::ChevronRight),
            turned: false,
        }
    }

    /// True when the pager is drawn (more than one page, or still paginating).
    pub fn visible(&self) -> bool {
        self.pages > 1 || self.incomplete
    }

    pub fn place(&mut self, rect: Rect, theme: &Theme) {
        self.rect = rect;
        let cy = rect.center().y;
        self.prev.place_at(Point::new(rect.x + theme.target / 2, cy), theme);
        self.next.place_at(Point::new(rect.right() - theme.target / 2, cy), theme);
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Snapshot of visible state that gestures can change without emitting an event.
    pub fn visual_state(&self) -> (usize, usize, bool, bool) {
        (self.page, self.pages, self.prev.is_pressed(), self.next.is_pressed())
    }

    pub fn set(&mut self, page: usize, pages: usize) {
        self.pages = pages.max(1);
        self.page = page.min(self.pages - 1);
    }

    /// Reports a page change from the arrows.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<PagerEvent> {
        self.sync();
        let wrap = !self.incomplete;
        if self.prev.on_gesture(g) {
            return self.go(-1, wrap).map(PagerEvent::Changed);
        }
        if self.next.on_gesture(g) {
            return self.go(1, wrap).map(PagerEvent::Changed);
        }
        None
    }

    /// Swipe left for the next page, right for the previous one.
    pub fn on_swipe(&mut self, dir: Direction) -> Option<usize> {
        match dir {
            Direction::Left => self.go(1, false),
            Direction::Right => self.go(-1, false),
            _ => None,
        }
    }

    /// A page-turn button: like a swipe, it stops at the first and last page.
    pub fn on_key(&mut self, key: KeyAction) -> Option<usize> {
        self.go(key.step(), false)
    }

    /// Moves one page; `wrap` steps past either end to the other one.
    fn go(&mut self, delta: isize, wrap: bool) -> Option<usize> {
        let new = match self.page.checked_add_signed(delta).filter(|&p| p < self.pages) {
            Some(p) => p,
            None if wrap && self.pages > 1 => (self.page as isize + delta).rem_euclid(self.pages as isize) as usize,
            None => return None,
        };
        self.page = new;
        self.turned = true;
        self.sync();
        Some(new)
    }

    /// Whether a page was turned here since this was last asked, for
    /// `Screen::take_page_change`.
    pub fn take_turned(&mut self) -> bool {
        std::mem::take(&mut self.turned)
    }

    fn sync(&mut self) {
        // While pages are still being counted, "the last page" isn't known yet.
        let wrap = !self.incomplete && self.pages > 1;
        self.prev.enabled = wrap || self.page > 0;
        self.next.enabled = wrap || self.page + 1 < self.pages;
    }

    /// The counter: "2 of 6", with "…" for the total while pages are still
    /// being counted.
    fn label(&self, l10n: L10n) -> String {
        let total = if self.incomplete { "…".to_owned() } else { self.pages.to_string() };
        l10n.fmt("pager-counter", &[("current", (self.page + 1).to_string().into()), ("total", total.into())])
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        self.sync();
        if !self.visible() {
            return;
        }
        self.prev.draw(cx);
        self.next.draw(cx);
        let label = self.label(cx.l10n);
        cx.line(&label, cx.theme.small.gray(INK2), self.rect, HAlign::Center);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_page_draws_nothing_and_the_counter_is_worded_in_the_interface_language() {
        use crate::gfx::{Canvas, IconRenderer, TextRenderer};
        use crate::ui::theme::PAPER;
        let theme = Theme::for_dpi(300);
        let mut p = Pager::new(1);
        p.place(Rect::new(0, 224, 1272, 120), &theme);
        let mut canvas = Canvas::new(1272, 400);
        canvas.fill(PAPER);
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        p.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &theme, &mut vec![]));
        assert!(canvas.gray_data().iter().all(|&px| px == PAPER));
        p.set(0, 2);
        let ru = crate::i18n::locale("ru");
        assert_eq!((p.label(L10n::english()), p.label(ru)), ("1 of 2".to_owned(), "1 из 2".to_owned()));
        p.incomplete = true;
        assert_eq!((p.label(L10n::english()), p.label(ru)), ("1 of …".to_owned(), "1 из …".to_owned()));
    }

    #[test]
    fn arrows_wrap_around_and_swipes_stop_at_the_ends() {
        let theme = Theme::for_dpi(300);
        let mut p = Pager::new(3);
        p.place(Rect::new(0, 1500, 1272, 120), &theme);
        let next = Point::new(1272 - 20, 1560);
        p.on_gesture(&Gesture::Down(next));
        assert_eq!(p.on_gesture(&Gesture::Tap(next)), Some(PagerEvent::Changed(1)));
        assert_eq!(p.on_swipe(Direction::Left), Some(2));
        assert_eq!(p.on_swipe(Direction::Left), None, "already on the last page");
        assert_eq!(p.on_swipe(Direction::Up), None);
        assert_eq!(p.on_swipe(Direction::Right), Some(1));
        let prev = Point::new(20, 1560);
        p.on_gesture(&Gesture::Down(prev));
        assert_eq!(p.on_gesture(&Gesture::Tap(prev)), Some(PagerEvent::Changed(0)));
        assert_eq!(p.on_swipe(Direction::Right), None, "swipes stop on the first page");
        p.on_gesture(&Gesture::Down(prev));
        assert_eq!(p.on_gesture(&Gesture::Tap(prev)), Some(PagerEvent::Changed(2)), "wraps to the last");
        p.on_gesture(&Gesture::Down(next));
        assert_eq!(p.on_gesture(&Gesture::Tap(next)), Some(PagerEvent::Changed(0)), "wraps to the first");
        p.incomplete = true;
        p.on_gesture(&Gesture::Down(prev));
        assert_eq!(p.on_gesture(&Gesture::Tap(prev)), None, "no last page to wrap to yet");
        p.incomplete = false;
        p.set(0, 1);
        p.on_gesture(&Gesture::Down(next));
        assert_eq!(p.on_gesture(&Gesture::Tap(next)), None, "one page doesn't wrap onto itself");
    }
}
