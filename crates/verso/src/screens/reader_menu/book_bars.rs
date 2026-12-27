//! The status bar above and the reading bar below, around a panel over the
//! page: the Reader Menu, Text and View.
use super::reading_bar::{BarEvent, ReadingBar};
use super::{MenuBook, MenuEvent};
use crate::geom::{Point, Rect};
use crate::i18n::L10n;
use crate::screens::nav;
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::StatusBar;
use crate::ui::widgets::side_panel::Side;
use std::time::Instant;

/// What the bars start from.
#[derive(Clone, Copy)]
pub struct BarSetup {
    /// The main page the knob is at, of `pages`.
    pub page: usize,
    pub pages: usize,
    pub rtl: bool,
    /// The status bar's time is in 12 hours (`nav::twelve_hours`).
    pub twelve_hours: bool,
}

#[cfg(test)]
impl BarSetup {
    pub fn sample() -> Self {
        Self { page: 10, pages: 100, rtl: false, twelve_hours: false }
    }
}

pub struct BookBars {
    screen: Rect,
    l10n: L10n,
    status: StatusBar,
    twelve_hours: bool,
    /// The next minute, for the clock.
    clock_due: Instant,
    pub bar: ReadingBar,
}

impl BookBars {
    pub fn new(t: &Theme, screen: Rect, side: Side, setup: BarSetup, l10n: L10n, now: Instant) -> Self {
        let mut status = StatusBar::default();
        status.place(screen, t);
        let mut bars = Self {
            screen,
            l10n,
            status,
            twelve_hours: setup.twelve_hours,
            clock_due: now,
            bar: ReadingBar::new(t, screen, side, setup.page, setup.pages, setup.rtl),
        };
        bars.read_clock(now);
        bars
    }

    /// The screen between them.
    pub fn page(&self, t: &Theme) -> Rect {
        self.screen.split_top(t.sizes.status_h).1.split_bottom(t.sizes.reading_bar_h).1
    }

    pub fn contains(&self, p: Point) -> bool {
        self.bar.rect().contains(p) || self.status.rect().contains(p)
    }

    #[cfg(test)]
    pub fn status_rect(&self) -> Rect {
        self.status.rect()
    }

    fn read_clock(&mut self, now: Instant) {
        self.status.time = nav::clock_in(self.twelve_hours, self.l10n);
        self.clock_due = nav::next_minute(now);
    }

    /// The next minute.
    pub fn deadline(&self) -> Instant {
        self.clock_due
    }

    /// True when the clock moved on.
    pub fn on_tick(&mut self, now: Instant) -> bool {
        let ticked = now >= self.clock_due;
        if ticked {
            self.read_clock(now);
        }
        ticked
    }

    pub fn draw(&mut self, cx: &mut DrawCx, book: &MenuBook) {
        self.bar.set_ways(book.ways.0, book.ways.1);
        self.status.draw(cx);
        let waiting = (!book.pages_ready).then(|| cx.l10n.t("reader-laying-out"));
        self.bar.draw(cx, &book.lines, waiting.as_deref());
    }

    pub fn on_gesture(&mut self, g: &Gesture, pages_ready: bool) -> Option<MenuEvent> {
        if self.status.on_gesture(g) {
            return Some(MenuEvent::QuickSettings);
        }
        self.bar.on_gesture(g, pages_ready).map(|event| match event {
            BarEvent::Page(page) => MenuEvent::Page(page),
            BarEvent::Chapter(way) => MenuEvent::Chapter(way),
        })
    }
}
