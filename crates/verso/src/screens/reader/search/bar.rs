//! The bar on the page while going through the results. Large, it has the way
//! back to where the search began, the list, staying here, and the results
//! before and after, which are on the hand's side. A line at its top shows it
//! can be pulled down: small, it stands in the place of the page's own bottom
//! bar and never covers text. With that bar off only the line is left, on the
//! edge of the screen.
//!
//! A swipe to the side on the bar, large or small, does the same as ‹ and ›.
//!
//! It never goes small by itself, except when it opens over the word it is
//! about (`settle`).

use super::{Session, counter, next_hit};
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, isolate_bidi};
use crate::i18n::L10n;
use crate::page_layout::PageGeometry;
use crate::screens::book_page::back_labels;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::press::Look;
use crate::ui::theme::{BAR, INK, INK_OFF, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::tile::first_fitting;
use crate::ui::widgets::{NavButton, Tile};

#[derive(Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum BarEvent {
    Previous,
    Next,
    Results,
    /// Back to where the search began.
    Return,
    /// End the search and stay on this page.
    Stay,
    /// Pull the bar down: small.
    Fold,
    Unfold,
}

/// The large bar: above its buttons, and under them.
const TOP_MM: f32 = 3.55;
const BOTTOM_MM: f32 = 1.7;
/// Its three buttons, and the tiles of ‹ and ›, where there is room.
const BUTTON_W_MM: f32 = 16.6;
const ARROW_W_MM: f32 = 11.85;
/// Room for "500 of 500…" between them.
const COUNTER_W_MM: f32 = 18.0;
/// The small bar, where the page leaves that much free.
const SMALL_H_MM: f32 = 7.8;
/// The line at the top, and the gap over it.
const LINE_W_MM: f32 = 11.2;
const LINE_H_MM: f32 = 0.85;
const LINE_TOP_MM: f32 = 1.2;

/// The parts of the small bar.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Previous,
    /// The middle: it opens the bar.
    Middle,
    Next,
}

pub(in crate::screens::reader) struct SearchBar {
    screen: Rect,
    /// The large bar.
    hand: Side,
    rect: Rect,
    folded: bool,
    /// Just opened from the list: it may still go small (`settle`).
    opened: bool,
    /// The small bar; None with only the line on the edge. Set by
    /// `place_folded` before each draw.
    small: Option<Rect>,
    /// Page, Results and Stay here.
    buttons: [NavButton; 3],
    /// ‹ and ›.
    arrows: [Tile; 2],
    counter: Rect,
    /// The line of the large bar.
    line: Rect,
    /// Where the line takes a tap: at least a touch target.
    line_touch: Rect,
    line_press: Press,
    /// Where the small bar's parts take touches. Lower than a finger, they
    /// reach up over the last line of text.
    parts: Vec<(Part, Rect, Press)>,
    /// The touch started on the bar.
    owns: bool,
}

impl SearchBar {
    /// `hand`: the arrows are used most, so they are under its thumb.
    pub fn new(t: &Theme, screen: Rect, hand: Side, l10n: L10n) -> Self {
        let s = &t.sizes;
        let (top, bottom) = (t.mm(TOP_MM), t.mm(BOTTOM_MM));
        let rect = screen.split_bottom(top + s.nav_h + bottom).0;
        let row = Rect { y: rect.y + top, h: s.nav_h, ..rect.inset_xy(s.pad_panel, 0) };
        // On a narrow screen the buttons share what the counter leaves.
        let full = 3 * t.mm(BUTTON_W_MM) + 2 * t.mm(ARROW_W_MM);
        let room = (row.w - 5 * s.gap - t.mm(COUNTER_W_MM)).min(full);
        let (button_w, arrow_w) = (t.mm(BUTTON_W_MM) * room / full, t.mm(ARROW_W_MM) * room / full);
        let (buttons_w, arrows_w) = (3 * button_w + 2 * s.gap, 2 * arrow_w + s.gap);
        let (buttons_x, arrows_x) = match hand {
            Side::Right => (row.x, row.right() - arrows_w),
            Side::Left => (row.right() - buttons_w, row.x),
        };
        let button = |i: i32, icon, labels| {
            let mut button = NavButton::new(icon, labels);
            button.place(Rect { x: buttons_x + i * (button_w + s.gap), w: button_w, ..row });
            button
        };
        let buttons = [
            button(0, Icon::BookOpen, back_labels(None, l10n)),
            button(1, Icon::List, vec![l10n.t("search-results").into_owned()]),
            button(2, Icon::Check, vec![l10n.t("search-stay").into_owned()]),
        ];
        let mut arrows = [Tile::icon(Icon::ChevronLeft), Tile::icon(Icon::ChevronRight)];
        arrows[0].place(Rect { x: arrows_x, w: arrow_w, ..row });
        arrows[1].place(Rect { x: arrows_x + arrow_w + s.gap, w: arrow_w, ..row });
        let between = match hand {
            Side::Right => buttons_x + buttons_w,
            Side::Left => arrows_x + arrows_w,
        } + s.gap;
        let counter = Rect { x: between, w: row.w - buttons_w - arrows_w - 2 * s.gap, ..row };
        let line = line_at(rect, t.mm(LINE_TOP_MM), t);
        let line_touch = Rect::new(line.center().x - t.target, rect.y + top - t.target, 2 * t.target, t.target);
        Self {
            screen,
            hand,
            rect,
            folded: false,
            opened: false,
            small: None,
            buttons,
            arrows,
            counter,
            line,
            line_touch,
            line_press: Press::default(),
            parts: Vec::new(),
            owns: false,
        }
    }

    /// Which hand it is placed for.
    pub fn hand(&self) -> Side {
        self.hand
    }

    /// Whether it is small.
    pub fn folded(&self) -> bool {
        self.folded
    }

    pub fn set_folded(&mut self, folded: bool) {
        (self.folded, self.opened) = (folded, false);
    }

    /// Large, for a result opened from the list.
    pub fn open(&mut self) {
        (self.folded, self.opened) = (false, true);
    }

    /// From one result to the next: it keeps its size.
    pub fn step(&mut self) {
        self.opened = false;
    }

    /// Where the word of the result opened is on the page. The bar that would
    /// open over it is small.
    pub fn settle(&mut self, word: &[Rect]) {
        if std::mem::take(&mut self.opened) {
            self.folded = word.iter().any(|r| r.intersect(&self.rect).is_some());
        }
    }

    /// Where the small bar goes: under the text, in what the page leaves
    /// free, when the page has a bottom bar whose place it takes. Call before
    /// each `draw`.
    pub fn place_folded(&mut self, page: &PageGeometry, t: &Theme) {
        let small = page.bottom_bar.map(|_| self.screen.split_bottom(page.bottom.min(t.mm(SMALL_H_MM))).0);
        if small == self.small && !self.parts.is_empty() {
            return;
        }
        self.small = small;
        let touch = self.screen.split_bottom(t.target.max(small.map_or(0, |r| r.h))).0;
        let part = |part, x, w| (part, Rect { x, w, ..touch }, Press::default());
        self.parts = if small.is_some() {
            let side = touch.w / 4;
            vec![
                part(Part::Previous, touch.x, side),
                part(Part::Middle, touch.x + side, touch.w - 2 * side),
                part(Part::Next, touch.right() - side, side),
            ]
        } else {
            vec![part(Part::Middle, touch.center().x - t.target, 2 * t.target)]
        };
    }

    /// Returns whether the bar owns this touch (it started on the bar, or on
    /// one of its touch areas).
    pub fn on_gesture(&mut self, g: &Gesture) -> (bool, Option<BarEvent>) {
        if let Gesture::Down(p) = *g {
            self.owns = if self.folded {
                self.parts.iter().any(|(_, r, _)| r.contains(p))
            } else {
                self.rect.contains(p) || self.line_touch.contains(p)
            };
        }
        if !self.owns {
            return (false, None);
        }
        if self.lets_go(g) {
            self.parts.iter_mut().for_each(|(.., press)| *press = Press::default());
            self.line_press = Press::default();
            self.owns = false;
            return (false, None);
        }
        if g.ends_touch() {
            self.owns = false;
        }
        let event = if self.folded { self.touch_small(g) } else { self.touch_large(g) };
        (true, event.or_else(|| self.swiped(g)))
    }

    /// Whether this touch is the page's after all: a hold or a swipe to the
    /// side, where the bar's touch areas are over the page. The small bar has
    /// no use for a hold anywhere.
    fn lets_go(&self, g: &Gesture) -> bool {
        if let Gesture::LongPress(p) = *g {
            return self.folded || !self.rect.contains(p);
        }
        let drawn = if self.folded { self.small } else { Some(self.rect) };
        g.sideways().is_some_and(|(_, from)| !drawn.is_some_and(|bar| bar.contains(from)))
    }

    /// The arrow that a swipe to the side stands for, unless it is gray.
    fn swiped(&self, g: &Gesture) -> Option<BarEvent> {
        let (by, _) = g.sideways()?;
        let (arrow, event) =
            if by < 0 { (&self.arrows[0], BarEvent::Previous) } else { (&self.arrows[1], BarEvent::Next) };
        (!arrow.dimmed).then_some(event)
    }

    fn touch_small(&mut self, g: &Gesture) -> Option<BarEvent> {
        let mut event = matches!(g, Gesture::Swipe { dir: Direction::Up, .. }).then_some(BarEvent::Unfold);
        let on = |i: usize| !self.arrows[i].dimmed;
        let (back, forward) = (on(0), on(1));
        for (part, area, press) in &mut self.parts {
            if tapped(press, g, *area) {
                event = match part {
                    Part::Previous => back.then_some(BarEvent::Previous),
                    Part::Middle => Some(BarEvent::Unfold),
                    Part::Next => forward.then_some(BarEvent::Next),
                };
            }
        }
        event
    }

    fn touch_large(&mut self, g: &Gesture) -> Option<BarEvent> {
        let mut event = matches!(g, Gesture::Swipe { dir: Direction::Down, .. }).then_some(BarEvent::Fold);
        if tapped(&mut self.line_press, g, self.line_touch) {
            event = Some(BarEvent::Fold);
        }
        for (button, go) in self.buttons.iter_mut().zip([BarEvent::Return, BarEvent::Results, BarEvent::Stay]) {
            if button.on_gesture(g) {
                event = Some(go);
            }
        }
        for (arrow, go) in self.arrows.iter_mut().zip([BarEvent::Previous, BarEvent::Next]) {
            if matches!(arrow.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) && !arrow.dimmed {
                event = Some(go);
            }
        }
        event
    }

    /// `way_back` names the page where the search began.
    pub fn draw(&mut self, cx: &mut DrawCx, session: &Session, way_back: Option<&str>) {
        self.arrows[0].dimmed = session.current.is_none_or(|c| c == 0);
        self.arrows[1].dimmed = next_hit(session) >= session.hits.len();
        if self.folded {
            return self.draw_small(cx, session);
        }
        let t = cx.theme;
        self.buttons[0].labels = back_labels(way_back, cx.l10n);
        cx.fill(self.rect, BAR);
        cx.page_ends(self.rect.y);
        cx.cover_touches(self.rect);
        cx.tap(self.line_touch, Look::Inverted, self.line.inset(-t.mm(0.35)), t.mm(0.35));
        draw_line(cx, self.line);
        self.buttons.iter().for_each(|button| button.draw(cx, false));
        self.arrows.iter().for_each(|arrow| arrow.draw(cx));
        let style = t.text.bar_title;
        let forms = counter(session, cx.l10n);
        let label = first_fitting(cx.text, &forms, style.style, self.counter.w);
        cx.label(label, style, INK, self.counter, HAlign::Center);
    }

    /// Where a touch opens the small bar.
    fn middle(&self) -> Rect {
        self.parts.iter().find(|(part, ..)| matches!(part, Part::Middle)).map_or(Rect::default(), |(_, area, _)| *area)
    }

    fn draw_small(&self, cx: &mut DrawCx, session: &Session) {
        let t = cx.theme;
        let Some(bar) = self.small else {
            // Rises from the edge of the screen: only its top corners are round.
            let line = line_at(self.screen, self.screen.h - t.mm(LINE_H_MM), t);
            cx.tap(self.middle(), Look::Inverted, line.inset(-t.mm(0.35)), t.mm(0.35));
            draw_line(cx, line);
            let foot = Rect { y: line.y + line.h / 2, h: line.h - line.h / 2, ..line };
            return cx.fill(foot, INK_OFF);
        };
        cx.fill(bar, BAR);
        cx.page_ends(bar.y);
        // The gap over the line is less in a lower bar.
        let line = line_at(bar, t.mm(LINE_TOP_MM) * bar.h / t.mm(SMALL_H_MM), t);
        cx.tap(self.middle(), Look::Inverted, line.inset(-t.mm(0.35)), t.mm(0.35));
        draw_line(cx, line);
        let style = t.text.status;
        let under = Rect { y: line.bottom(), h: bar.bottom() - line.bottom(), ..bar };
        // The words go before the line does.
        let has_words = under.h >= style.line;
        let row = if has_words { under } else { bar }.inset_xy(t.sizes.margin_page, 0);
        let icon = t.sizes.icon_small.min(row.h);
        for (part, touch, _) in &self.parts {
            let (at, icon_name, arrow) = match part {
                Part::Previous => (row.split_left(icon).0, Icon::ChevronLeft, &self.arrows[0]),
                Part::Next => (row.split_right(icon).0, Icon::ChevronRight, &self.arrows[1]),
                Part::Middle => continue,
            };
            let ink = if arrow.dimmed {
                INK_OFF
            } else {
                let fill = Rect::new(at.x - t.sizes.gap, bar.y, icon + 2 * t.sizes.gap, bar.h);
                cx.tap(*touch, Look::White, fill, t.sizes.radius_tile);
                INK
            };
            cx.icon(icon_name, at, icon, ink);
        }
        if has_words {
            let room = row.inset_xy(icon + t.sizes.gap, 0);
            let words = small_label(cx, session, room.w, t);
            cx.label(&words, style, INK, room, HAlign::Center);
        }
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.rect
    }
    #[cfg(test)]
    pub fn small(&self) -> Option<Rect> {
        self.small
    }
    #[cfg(test)]
    pub fn results_label(&self) -> &str {
        &self.buttons[1].labels[0]
    }
    /// Where the way back, Results, Stay here, ‹ and › are.
    #[cfg(test)]
    pub fn controls(&self) -> [Rect; 5] {
        let [a, b, c] = self.buttons.each_ref().map(NavButton::rect);
        let [d, e] = self.arrows.each_ref().map(Tile::rect);
        [a, b, c, d, e]
    }
    #[cfg(test)]
    pub fn line_touch(&self) -> Rect {
        self.line_touch
    }
    /// The small bar's touch areas: ‹, the middle and ›, or the middle alone.
    #[cfg(test)]
    pub fn folded_touch(&self) -> Vec<Rect> {
        self.parts.iter().map(|(_, r, _)| *r).collect()
    }
    /// The labels, and the longest counter, for `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn fit_samples(
        &self,
        t: &Theme,
        text: &mut crate::gfx::TextRenderer,
        l10n: L10n,
    ) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::fit::Parts;
        use crate::ui::widgets::tile::stacked_style;
        let back = NavButton::new(Icon::BookOpen, back_labels(Some("[1888]"), l10n));
        let labels = self.buttons.iter().chain([&back]).map(|button| button.labels.last().map_or("", String::as_str));
        let room = self.buttons[0].label_width(t);
        let mut samples: Vec<Parts> = labels
            .map(|label| {
                let style = stacked_style(text, label, t.text.nav_label.style, room, t.mm(0.7));
                let needed = text.width(label, style).ceil() as i32;
                Parts::new("SearchBar button", self.rect, []).title(Rect { w: room, ..self.rect }, needed)
            })
            .collect();
        let [_, short] = super::counter_forms(500, "500…".into(), l10n);
        let needed = text.width(&short, t.text.bar_title.style).ceil() as i32;
        samples.push(Parts::new("SearchBar counter", self.rect, []).title(self.counter, needed));
        samples
    }
}

fn tapped(press: &mut Press, g: &Gesture, area: Rect) -> bool {
    matches!(press.on_gesture(g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd))
}

/// The line that shows a bar can be pulled, `top` under the top of `bar`.
fn line_at(bar: Rect, top: i32, t: &Theme) -> Rect {
    let w = t.mm(LINE_W_MM);
    Rect::new(bar.center().x - w / 2, bar.y + top, w, t.mm(LINE_H_MM).max(1))
}

fn draw_line(cx: &mut DrawCx, line: Rect) {
    cx.canvas.fill_rounded_rect(line, line.h as f32 / 2.0, INK_OFF);
}

/// "Hosmer, 1 of 23" in `room`: the words are cut before the number is.
fn small_label(cx: &mut DrawCx, session: &Session, room: i32, t: &Theme) -> String {
    let style = t.text.status.style;
    let [counter, _] = counter(session, cx.l10n);
    let label = |words: &str| {
        cx.l10n.fmt("search-bar-small", &[("query", isolate_bidi(words).into()), ("counter", counter.as_str().into())])
    };
    let whole = label(&session.query);
    if cx.text.width(&whole, style) <= room as f32 {
        return whole;
    }
    let left = room - cx.text.width(&label(""), style).ceil() as i32;
    let words = cx.text.wrap(&session.query, style, left.max(1), 1);
    match words.lines.first() {
        Some(line) if left > t.mm(6.0) => label(&line.text),
        _ => counter,
    }
}
