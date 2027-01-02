//! The bar at the top of a page that isn't redesigned: a back arrow, the title,
//! and a line under it. The others have `page_header`.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::button::IconButton;

pub struct TopBar {
    pub title: String,
    back: IconButton,
    rect: Rect,
}

impl TopBar {
    pub fn new(title: impl Into<String>) -> Self {
        Self { title: title.into(), back: IconButton::new(Icon::ArrowLeft), rect: Rect::default() }
    }

    /// Places the bar across the top of `screen`.
    pub fn place(&mut self, screen: Rect, theme: &Theme) {
        self.rect = screen.split_top(theme.top_bar).0;
        let x = screen.x + theme.margin + theme.target / 2 - theme.mm(2.0);
        self.back.place_at(Point::new(x, self.rect.center().y), theme);
    }

    pub fn is_pressed(&self) -> bool {
        self.back.is_pressed()
    }

    /// True when the back arrow was tapped.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        self.back.on_gesture(g)
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.back.draw(cx);
        let x = self.rect.x + t.margin + t.target - t.mm(1.0);
        let title = Rect::new(x, self.rect.y, self.rect.right() - t.margin - x, self.rect.h);
        cx.line(&self.title, t.title, title, HAlign::Left);
        cx.hline(self.rect.bottom(), self.rect.x, self.rect.right(), t.border, INK);
    }
}
