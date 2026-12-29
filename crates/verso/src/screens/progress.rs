//! The panel for work that takes a while: what is being done, one line on how
//! far it is, a line that fills, and Stop where the work can be stopped. It
//! stands where a question does (`screens::question`), whose title and text it
//! has.
//!
//! It keeps its place and its size from the start: it is made for the longest
//! line it can show, and the room of the filling line stays while the total
//! isn't known, that of Stop once there is nothing left to stop. A tap beside
//! it does nothing. Only `set` changes it, and says whether that shows, so
//! that its owner draws no frame for nothing.

use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer};
use crate::i18n::L10n;
use crate::screens::question::{Head, Title, WIDTHS_MM, page_area};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK_FILL, TRACK_ON_BAR, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The row of its text: one line, 52 px at 300 dpi.
const TEXT_MM: f32 = 4.4;
/// The row of the filling line, the line in it, and what is above it and at
/// its sides: 34, 12 and 8 px.
const BAR_ROW_MM: f32 = 2.88;
const BAR_MM: f32 = 1.02;
const BAR_PAD_MM: f32 = 0.68;

pub(crate) struct ProgressPanel {
    head: Head,
    /// Every line it can show, at its longest.
    lines: Vec<String>,
    /// How much is done, of a thousand; None while that isn't known.
    done: Option<u16>,
    /// The work can be stopped, or could.
    stop: Option<Tile>,
    /// There is nothing left to stop.
    past_stop: bool,
    /// The widths it may have: the first where each of its lines is one.
    widths: &'static [f32],
    panel: Option<SidePanel>,
    bar: Rect,
}

impl ProgressPanel {
    /// `lines`: all it may say, each at its longest, so that none moves it.
    pub fn new(title: Title, line: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            head: Head::new(title, line),
            lines,
            done: None,
            stop: None,
            past_stop: false,
            widths: &WIDTHS_MM,
            panel: None,
            bar: Rect::default(),
        }
    }

    pub fn sized(mut self, widths: &'static [f32]) -> Self {
        self.widths = widths;
        self
    }

    /// The work can be stopped.
    pub fn stoppable(mut self, l10n: L10n) -> Self {
        self.stop = Some(Tile::wide(Icon::Close, l10n.t("progress-stop")));
        self
    }

    /// Says how far it is. Whether that shows.
    pub fn set(&mut self, line: impl Into<String>, done: Option<u16>) -> bool {
        let (line, done) = (line.into(), done.map(|done| done.min(1000)));
        if (&line, done) == (&self.head.text, self.done) {
            return false;
        }
        (self.head.text, self.done) = (line, done);
        true
    }

    /// Stop was tapped, and the work ends when it can.
    pub fn stopping(&mut self, line: impl Into<String>) {
        self.head.text = line.into();
        if let Some(stop) = &mut self.stop {
            stop.dimmed = true;
        }
    }

    /// From here on it can't be stopped.
    pub fn past_stop(&mut self) {
        self.past_stop = true;
    }

    /// The work it was made for can be stopped.
    pub fn stops(&self) -> bool {
        self.stop.is_some()
    }

    /// The Stop that shows.
    fn shown_stop(&self) -> Option<&Tile> {
        self.stop.as_ref().filter(|_| !self.past_stop)
    }

    fn place(&mut self, text: &mut TextRenderer, page: Rect, side: Side, t: &Theme, l10n: L10n) {
        let s = &t.sizes;
        let content = |mm: f32| t.mm(mm).min(page.w) - 2 * s.pad_panel;
        let head = &self.head;
        let one_line = |text: &mut TextRenderer, w: i32| {
            head.title_fits(text, w, t) && self.lines.iter().all(|line| head.lines_of(text, line, w, t) <= 1)
        };
        let last = self.widths[self.widths.len() - 1];
        let mm = self.widths.iter().copied().find(|&mm| one_line(text, content(mm))).unwrap_or(last);
        let w = content(mm);
        let lines = self.lines.iter().map(|line| head.lines_of(text, line, w, t)).max().unwrap_or(1);
        let text_h = t.mm(TEXT_MM) + (lines.max(1) as i32 - 1) * t.text.detail.line;
        let [title_h, _] = self.head.heights(text, w, text_h, t, l10n);
        // Without a tile the rows stand a little apart, as drawn.
        let apart = if self.stop.is_some() { 0 } else { s.gap / 2 };
        let (title_h, text_h) = (title_h + apart, text_h + apart);
        let heights: Vec<i32> =
            [title_h, text_h, t.mm(BAR_ROW_MM)].into_iter().chain(self.stop.as_ref().map(|_| s.nav_h)).collect();
        let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * s.gap;
        let panel = SidePanel::new(side, From::Bottom, t.mm(mm), h, page, t).with_pad_below(s.pad_panel);
        let rows = panel.rows(&heights, t);
        self.head.place(text, [rows[0], rows[1]], t);
        let pad = t.mm(BAR_PAD_MM);
        self.bar = Rect::new(rows[2].x + pad, rows[2].y + pad, rows[2].w - 2 * pad, t.mm(BAR_MM));
        if let Some((stop, row)) = self.stop.as_mut().zip(rows.get(3)) {
            stop.place(*row);
        }
        self.panel = Some(panel);
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        if cx.bare {
            return;
        }
        let t = cx.theme;
        self.place(cx.text, page_area(cx), cx.hand, t, cx.l10n);
        cx.take_touches();
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        self.head.draw(cx);
        if let Some(done) = self.done {
            cx.fill(self.bar, TRACK_ON_BAR);
            cx.fill(Rect { w: self.bar.w * i32::from(done) / 1000, ..self.bar }, INK_FILL);
        }
        if let Some(stop) = self.shown_stop() {
            stop.draw(cx);
        }
    }

    pub fn is_pressed(&self) -> bool {
        self.shown_stop().is_some_and(Tile::is_pressed)
    }

    /// Whether Stop was tapped.
    pub fn on_gesture(&mut self, g: &Gesture) -> bool {
        let stop = self.stop.as_mut().filter(|stop| !self.past_stop && !stop.dimmed);
        stop.is_some_and(|stop| matches!(stop.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)))
    }

    #[cfg(test)]
    pub fn line(&self) -> &str {
        &self.head.text
    }

    #[cfg(test)]
    pub fn done(&self) -> Option<u16> {
        self.done
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.panel.as_ref().map(SidePanel::rect).unwrap_or_default()
    }

    /// Where Stop is, while it takes touches.
    #[cfg(test)]
    pub fn stop_rect(&self) -> Option<Rect> {
        self.shown_stop().filter(|stop| !stop.dimmed).map(Tile::rect)
    }

    /// Laid out on a page between bars with each of its lines, for
    /// `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn fit_parts(
        mut self,
        name: &'static str,
        t: &Theme,
        screen: Rect,
        side: Side,
        text: &mut TextRenderer,
        l10n: L10n,
    ) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::fit::Parts;
        let s = &t.sizes;
        let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
        self.place(text, page, side, t, l10n);
        let panel = self.rect();
        assert!(panel.inset(s.pad_panel).contains_rect(&self.bar), "{name}: {:?} in {panel:?}", self.bar);
        let mut parts = Vec::new();
        for line in self.lines.clone() {
            self.head.text = line;
            self.place(text, page, side, t, l10n);
            parts.extend(self.head.fit_parts(name, panel, text, l10n, t));
        }
        if let Some(stop) = &self.stop {
            let (needed, room) = stop.label_fit(t, text);
            parts.push(Parts::new(name, panel, []).title(Rect { w: room, ..stop.rect() }, needed));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer};

    /// It is as in the design (230 px high, 354 with Stop), stands still
    /// whatever it says, and takes only taps on a Stop that still helps.
    #[test]
    fn keeps_its_place_and_stops_only_where_it_can() {
        let t = Theme::for_dpi(300);
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        let mut draw = |panel: &mut ProgressPanel| {
            let mut canvas = Canvas::new(1236, 1648);
            panel.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]));
            panel.rect()
        };
        let new = || ProgressPanel::new(Title::plain("From KOReader"), "0 of 4 books", vec!["88 of 88 books".into()]);
        let near = |a: i32, b: i32| (a - b).abs() <= 6;
        let mut writes = new().sized(&WIDTHS_MM[2..]);
        let at = draw(&mut writes);
        assert!(near(at.w, 660) && near(at.h, 230), "{at:?}");
        assert!(writes.set("2 of 4 books", Some(500)) && !writes.set("2 of 4 books", Some(500)));
        assert_eq!(draw(&mut writes), at);

        let mut stops = new().stoppable(L10n::english());
        let at = draw(&mut stops);
        assert!(near(at.w, 500) && near(at.h, 354), "{at:?}");
        let tap = |panel: &mut ProgressPanel, p| {
            panel.on_gesture(&Gesture::Down(p));
            panel.on_gesture(&Gesture::Tap(p))
        };
        let stop = stops.stop_rect().unwrap().center();
        assert!(!tap(&mut stops, crate::geom::Point::new(20, 700)), "beside it");
        assert!(tap(&mut stops, stop));
        stops.stopping("Stopping…");
        assert!(!tap(&mut stops, stop) && draw(&mut stops) == at);
        let mut late = new().stoppable(L10n::english());
        draw(&mut late);
        late.past_stop();
        assert!(!tap(&mut late, stop) && draw(&mut late) == at);
    }
}
