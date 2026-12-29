//! The reading bar: the chapter and the pages and time left on two lines,
//! `‹ ›` by chapter beside them, and the chapter bar with its knob below.
//!
//! The arrows are on the menu's side, near the hand. A book without chapters
//! has none, and the lines take the whole width. A swipe to the side above the
//! chapter bar does the same as they do.
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::platform::RefreshMode;
use crate::reader::bars::Lines;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{BAR, INK, INK_SOFT, PAPER, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::progress::{BarLook, ChapterBar, Mark, Pieces, draw_chapter_bar};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::first_fitting;
use crate::ui::widgets::{Slider, SliderEvent, Tile};

pub enum BarEvent {
    /// The knob was let go at this main page.
    Page(usize),
    /// An arrow: the next chapter (1) or the one before (-1).
    Chapter(isize),
}

pub struct ReadingBar {
    side: Side,
    rect: Rect,
    /// Follows the finger over main pages; `draw` draws the chapter bar in
    /// its place.
    pub progress: Slider,
    marks: Vec<Mark>,
    bar: ChapterBar,
    /// The arrows by their side of the screen: `‹`, then `›`.
    arrows: [Tile; 2],
    /// The two lines' place.
    lines: Rect,
}

impl ReadingBar {
    /// The bar across the bottom of `screen`, its knob at main page `page` of
    /// `pages`.
    pub fn new(t: &Theme, screen: Rect, side: Side, page: usize, pages: usize, rtl: bool) -> Self {
        let rect = screen.split_bottom(t.sizes.reading_bar_h).0;
        let mut progress = Slider::new(0.0, pages.saturating_sub(1) as f32, 1.0, page as f32).with_rtl(rtl);
        // The slider keeps its knob inside its track by this much; here the
        // knob's centre reaches both ends of the bar.
        let reach = t.mm(2.2);
        let seek = Self::seek(rect, t);
        progress.place(Rect::new(seek.x - reach, seek.y, seek.w + 2 * reach, seek.h), t);
        let mut new = Self {
            side,
            rect,
            progress,
            marks: Vec::new(),
            bar: ChapterBar::plain(seek.w),
            arrows: [Tile::icon(Icon::ChevronLeft), Tile::icon(Icon::ChevronRight)],
            lines: Rect::default(),
        };
        new.place(t);
        new
    }

    /// The chapter bar's place, as high as a touch target.
    fn seek(rect: Rect, t: &Theme) -> Rect {
        rect.inset_xy(t.sizes.pad_reading_bar, 0).split_bottom(t.target + t.mm(1.2)).0.split_top(t.target).0
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// What the chapter bar's pieces stand for, which `BarData::lines` words
    /// the lines by.
    pub fn pieces(&self) -> Pieces {
        self.bar.kind
    }

    /// The contents along the bar.
    pub fn set_marks(&mut self, marks: Vec<Mark>, t: &Theme) {
        if marks != self.marks {
            self.bar = self.look().pieces(&marks, self.bar.width(), t);
            self.marks = marks;
            self.place(t);
        }
    }

    /// Whether there's a chapter to go to before and after this page.
    pub fn set_ways(&mut self, before: bool, after: bool) {
        let [left, right] = if self.progress.rtl { [after, before] } else { [before, after] };
        for (arrow, on) in self.arrows.iter_mut().zip([left, right]) {
            if !on && !arrow.dimmed {
                // It takes no more touches: drop one it already has.
                arrow.on_gesture(&Gesture::Cancel(arrow.rect().center()));
            }
            arrow.dimmed = !on;
        }
    }

    fn look(&self) -> BarLook {
        BarLook { on_bar: true, knob: true, rtl: self.progress.rtl, dragged: self.progress.is_dragging() }
    }

    fn place(&mut self, t: &Theme) {
        let s = &t.sizes;
        let row = self.rect.inset_xy(s.pad_reading_bar, t.mm(2.2)).split_top(t.target).0;
        self.lines = row;
        if self.bar.kind == Pieces::None {
            self.arrows.iter_mut().for_each(|arrow| arrow.place(Rect::default()));
            return;
        }
        let both = 2 * s.nav_h + s.gap;
        let (arrows, lines) = if self.side == Side::Left { row.split_left(both) } else { row.split_right(both) };
        let between = t.mm(3.7);
        let x = if self.side == Side::Left { lines.x + between } else { lines.x };
        // Centred against the arrows' height.
        self.lines = Rect::new(x, lines.y + t.mm(0.7), (lines.w - between).max(0), lines.h);
        for (arrow, cell) in self.arrows.iter_mut().zip(arrows.columns(2, s.gap)) {
            arrow.place(cell);
        }
    }

    /// The arrows, `‹` then `›`; empty without chapters.
    #[cfg(test)]
    pub fn arrow_rects(&self) -> [Rect; 2] {
        [self.arrows[0].rect(), self.arrows[1].rect()]
    }

    /// Visible state that `on_gesture` changes without an event.
    pub fn visual_state(&self) -> ([bool; 2], (u32, bool)) {
        ([self.arrows[0].is_pressed(), self.arrows[1].is_pressed()], self.progress.visual_state())
    }

    /// The arrow that a swipe to the side stands for, unless it is gray or not
    /// there. Only above the slider: beside it, a swipe is a drag that missed
    /// the knob.
    fn swiped(&self, g: &Gesture) -> Option<usize> {
        let (by, from) = g.sideways()?;
        let on_lines = self.rect.contains(from) && from.y < self.progress.bounds().y;
        let arrow = usize::from(by > 0);
        (on_lines && self.bar.kind != Pieces::None && !self.arrows[arrow].dimmed).then_some(arrow)
    }

    pub fn on_gesture(&mut self, g: &Gesture, pages_ready: bool) -> Option<BarEvent> {
        let mut way = self.swiped(g);
        for (i, arrow) in self.arrows.iter_mut().enumerate() {
            // An arrow with nowhere to go is no button.
            if !arrow.dimmed && matches!(arrow.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                way = Some(i);
            }
        }
        if let Some(i) = way {
            let forward = (i == 1) != self.progress.rtl;
            return Some(BarEvent::Chapter(if forward { 1 } else { -1 }));
        }
        if !pages_ready {
            // Pages began to change under the finger.
            if g.ends_touch() {
                self.progress.let_go();
            }
            return None;
        }
        match self.progress.on_gesture(g) {
            Some(SliderEvent::Released(v)) => Some(BarEvent::Page(v as usize)),
            _ => None,
        }
    }

    /// `waiting` replaces the chapter bar while the book is laid out.
    pub fn draw(&mut self, cx: &mut DrawCx, lines: &Lines, waiting: Option<&str>) {
        let t = cx.theme;
        cx.fill(self.rect, BAR);
        cx.page_ends(self.rect.y);
        let (title, detail) = (t.text.bar_title, t.text.detail);
        let first = self.lines.split_top(title.line).0;
        let second = Rect::new(first.x, first.bottom() + t.mm(0.5), first.w, detail.line);
        let mut width = |text: &str, style| match text {
            "" => 0,
            text => cx.text.width(text, style).ceil() as i32 + t.sizes.gap,
        };
        let (percent, time) = (width(&lines.percent, title.style), width(&lines.time, detail.style));
        cx.label(&lines.title, title, INK, Rect { w: (first.w - percent).max(0), ..first }, HAlign::Left);
        cx.label(&lines.percent, title, INK, first, HAlign::Right);
        let room = (second.w - time).max(0);
        let left = first_fitting(cx.text, &lines.left, detail.style, room);
        cx.label(left, detail, INK_SOFT, Rect { w: room, ..second }, HAlign::Left);
        cx.label(&lines.time, detail, INK_SOFT, second, HAlign::Right);
        if self.bar.kind != Pieces::None {
            self.arrows.iter().for_each(|arrow| arrow.draw(cx));
        }
        let seek = Self::seek(self.rect, t);
        if let Some(text) = waiting {
            cx.label(text, detail, INK_SOFT, seek, HAlign::Center);
            return;
        }
        if self.progress.is_dragging() {
            // `Fast` has no gray: the bar's would turn white in patches, so
            // the whole strip is white while the finger is down.
            let strip = self.progress.rect();
            cx.canvas.fill_rounded_rect(strip, t.sizes.radius_tile as f32, PAPER);
            cx.hint(strip, RefreshMode::Fast);
        }
        let at = if self.progress.max > 0.0 { self.progress.value / self.progress.max } else { 1.0 };
        draw_chapter_bar(cx, seek, &self.bar, at, self.look());
    }
}

/// The second line with its shortest wording beside a long time, next to the
/// arrows.
#[cfg(test)]
pub(super) fn fit_sample(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: crate::i18n::L10n,
) -> crate::ui::fit::Parts {
    let mut bar = ReadingBar::new(t, screen, Side::Right, 10, 100, false);
    bar.set_marks(vec![Mark { at: 0.5, level: 1 }], t);
    let time = format!("~{}", crate::screens::format::duration(3600.0 * 48.0 + 60.0 * 48.0, l10n));
    let time = l10n.fmt("reading-bar-time-left", &[("time", time.into())]);
    let left = l10n.count("reader-bar-pages-left", 888);
    let needed: i32 = [left, time].iter().map(|s| text.width(s, t.text.detail.style).ceil() as i32).sum();
    crate::ui::fit::Parts::new("ReadingBar", bar.rect, []).title(bar.lines, needed + t.sizes.gap)
}
