//! Go to a letter, and Go to a page: the panel a tap on "3 of 9" opens in
//! Library and in Search. A letter goes to the page it starts on and closes
//! the panel; `−` and `+`, or a swipe to the side on the panel, turn the page
//! behind it and leave it open. While a button is held only the number
//! changes, and the page turns on release: an e-ink page takes longer to draw
//! than the next step.
//!
//! Letters are only there for an alphabetical listing (`letters`), and then
//! all of them, whatever pages they start on.
use super::panels::PanelEvent;
use super::*;
use crate::ui::theme::INK_SOFT;
use crate::ui::widgets::side_panel::tapped_outside;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;
use crate::ui::widgets::tile::tapped_tile;

/// The panel's width with four letters in a row, and with six.
const FOUR_W_MM: f32 = 42.3;
const SIX_W_MM: f32 = 55.9;
/// More letters than this go six in a row.
const MOST_IN_FOURS: usize = 24;
/// `−` and `+` beside a number of one digit, and how much narrower each more
/// digit makes them, down to a touch target.
const STEP_W_MM: f32 = 12.7;
const DIGIT_W_MM: f32 = 1.9;
/// The lowest a letter's button gets where they are too many: 60 px.
const LEAST_H_MM: f32 = 5.1;
/// A heading is set in from the buttons' edge.
const TEXT_INSET_MM: f32 = 0.5;
/// Time between steps while `−` or `+` is held.
const REPEAT: std::time::Duration = std::time::Duration::from_millis(350);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum JumpEvent {
    /// Go to this page and close.
    Go(usize),
    /// Go to this page behind the panel.
    Turn(usize),
}

pub(super) struct JumpPanel {
    pub side: Side,
    panel: SidePanel,
    /// Each letter's page, and its button.
    letters: Vec<(usize, Tile)>,
    /// `−` and `+`.
    steps: [Tile; 2],
    letters_heading: Option<Rect>,
    pages_heading: Rect,
    /// Between `−` and `+`.
    number: Rect,
    /// The page the number says.
    page: usize,
    pages: usize,
    /// Which step is held, and when it repeats.
    held: Option<(usize, std::time::Instant)>,
    outside: bool,
}

impl JumpPanel {
    /// `area` is the screen between its bars; `letters` have the page each
    /// starts on.
    pub(super) fn new(
        side: Side,
        area: Rect,
        letters: Vec<(char, usize)>,
        (page, pages): (usize, usize),
        t: &Theme,
    ) -> Self {
        let (s, heading_h) = (&t.sizes, t.text.status.line);
        let (mut columns, mut w) = match letters.len() {
            0..=MOST_IN_FOURS => (4, t.mm(FOUR_W_MM)),
            _ => (6, t.mm(SIX_W_MM)),
        };
        let tile_w = (w - 2 * s.pad_panel - (columns - 1) * s.gap) / columns;
        // What the panel has besides the letters.
        let pages_h = 2 * s.pad_panel + heading_h + s.gap + t.target;
        let room = area.h - pages_h - heading_h - s.gap;
        let rows_at = |columns: i32| (letters.len() as i32 + columns - 1) / columns;
        // Two alphabets on a low screen: more in a row, then lower ones.
        while rows_at(columns) * (t.target + s.gap) > room && w + tile_w + s.gap <= area.w {
            (columns, w) = (columns + 1, w + tile_w + s.gap);
        }
        let most = (columns * (room / (t.mm(LEAST_H_MM) + s.gap))).max(1) as usize;
        let letters = thinned(letters, most);
        let rows = (letters.len() as i32 + columns - 1) / columns;
        let letter_h = (room / rows.max(1) - s.gap).clamp(1, t.target);

        let mut heights = vec![heading_h, t.target];
        if rows > 0 {
            heights.splice(0..0, std::iter::once(heading_h).chain(std::iter::repeat_n(letter_h, rows as usize)));
        }
        let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * s.gap;
        let panel = SidePanel::new(side, From::Bottom, w, h, area, t).with_pad_below(s.pad_panel);
        let mut places = panel.rows(&heights, t).into_iter();
        let mut next = || places.next().unwrap_or_default();
        let inset = |row: Rect| row.inset_xy(t.mm(TEXT_INSET_MM), 0);
        let letters_heading = (rows > 0).then(|| inset(next()));
        let lines: Vec<Rect> = (0..rows).map(|_| next()).collect();
        let letters = letters.into_iter().enumerate().map(|(i, (letter, page))| {
            let mut tile = Tile::choice(letter.to_string());
            tile.place(lines[i / columns as usize].column(columns as usize, s.gap, i % columns as usize));
            (page, tile)
        });
        let letters = letters.collect();
        let pages_heading = inset(next());
        let row = next();
        let more_digits = pages.max(1).ilog10() as f32;
        let step_w = t.mm(STEP_W_MM - DIGIT_W_MM * more_digits).max(t.target);
        let (less, rest) = row.split_left(step_w);
        let (more, number) = rest.split_right(step_w);
        let mut steps = [Icon::ZoomOut, Icon::ZoomIn].map(Tile::icon);
        steps.iter_mut().for_each(|tile| tile.repeats = true);
        steps.iter_mut().zip([less, more]).for_each(|(tile, place)| tile.place(place));
        let mut this = Self {
            side,
            panel,
            letters,
            steps,
            letters_heading,
            pages_heading,
            number,
            page,
            pages: pages.max(1),
            held: None,
            outside: false,
        };
        this.show(page, pages);
        this
    }

    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }

    /// Shows `page` of `pages`: a step has nowhere to go at either end.
    pub(super) fn show(&mut self, page: usize, pages: usize) {
        self.pages = pages.max(1);
        self.page = page.min(self.pages - 1);
        self.steps[0].dimmed = self.page == 0;
        self.steps[1].dimmed = self.page + 1 == self.pages;
    }

    /// What is pressed, and the page the number says.
    pub(super) fn visual_state(&self) -> (Option<usize>, [bool; 2], usize) {
        let letter = self.letters.iter().position(|(_, tile)| tile.is_pressed());
        (letter, self.steps.each_ref().map(Tile::is_pressed), self.page)
    }

    fn step(&mut self, which: usize) {
        let page = if which == 0 { self.page.saturating_sub(1) } else { self.page + 1 };
        self.show(page, self.pages);
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture, now: std::time::Instant) -> Option<PanelEvent<JumpEvent>> {
        if tapped_outside(&mut self.outside, |p| self.panel.contains(p), g)? {
            return Some(PanelEvent::Close);
        }
        let turned = |page| Some(PanelEvent::Chosen(JumpEvent::Turn(page)));
        for which in 0..2 {
            // A step that reached the end while held still ends its hold.
            if self.steps[which].dimmed && self.held.is_none_or(|(held, _)| held != which) {
                continue;
            }
            match self.steps[which].on_gesture(g) {
                Some(PressEvent::Tap) => {
                    self.step(which);
                    return turned(self.page);
                }
                Some(PressEvent::LongPress) => {
                    self.step(which);
                    self.held = Some((which, now + REPEAT));
                }
                Some(PressEvent::LongPressEnd) | None => {}
            }
        }
        // Lifted, or moved off the button: the page follows the number.
        if self.held.is_some_and(|(which, _)| !self.steps[which].is_pressed()) {
            self.held = None;
            return turned(self.page);
        }
        let letters = self.letters.iter_mut().map(|(page, tile)| (*page, tile));
        if let Some(page) = tapped_tile(letters, g) {
            return Some(PanelEvent::Chosen(JumpEvent::Go(page)));
        }
        let which = usize::from(g.sideways()?.0 > 0);
        if self.steps[which].dimmed {
            return None;
        }
        self.step(which);
        turned(self.page)
    }

    /// When `on_tick` wants to be called, while a step is held.
    pub(super) fn deadline(&self) -> Option<std::time::Instant> {
        self.held.filter(|&(which, _)| !self.steps[which].dimmed).map(|(_, at)| at)
    }

    /// Steps the number again; true when it changed.
    pub(super) fn on_tick(&mut self, now: std::time::Instant) -> bool {
        let Some(at) = self.deadline().filter(|&at| now >= at) else { return false };
        let Some((which, _)) = self.held else { return false };
        self.step(which);
        // From when it was due, so late frames don't slow it, but never in
        // the past.
        self.held = Some((which, (at + REPEAT).max(now)));
        true
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        let t = cx.theme;
        let status = t.text.status;
        if let Some(rect) = self.letters_heading {
            cx.label(&cx.l10n.t("library-go-to-a-letter"), status, INK_SOFT, rect, HAlign::Left);
        }
        self.letters.iter().for_each(|(_, tile)| tile.draw(cx));
        cx.label(&cx.l10n.t("library-go-to-a-page"), status, INK_SOFT, self.pages_heading, HAlign::Left);
        self.steps.iter().for_each(|tile| tile.draw(cx));
        let (page, pages) = ((self.page + 1).to_string(), self.pages.to_string());
        let number = cx.l10n.fmt("pager-counter", &[("current", page.into()), ("total", pages.into())]);
        cx.label(&number, t.text.bar_title, INK, self.number, HAlign::Center);
        if self.held.is_some() {
            let middle = self.number.center_box(self.number.w, t.text.bar_title.line);
            cx.hint(middle, RefreshMode::Fast);
        }
    }

    #[cfg(test)]
    pub(super) fn letters(&self) -> Vec<(&str, usize, Rect)> {
        self.letters.iter().map(|(page, tile)| (tile.label(), *page, tile.rect())).collect()
    }

    #[cfg(test)]
    pub(super) fn steps(&self) -> [Rect; 2] {
        self.steps.each_ref().map(Tile::rect)
    }

    #[cfg(test)]
    pub(super) fn page(&self) -> usize {
        self.page
    }

    /// The headings and the number in their rows.
    #[cfg(test)]
    pub(super) fn fit_samples(
        &self,
        text: &mut crate::gfx::TextRenderer,
        l10n: L10n,
        t: &Theme,
    ) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::fit::Parts;
        let number = l10n.fmt("pager-counter", &[("current", self.pages.into()), ("total", self.pages.into())]);
        let rows = [
            (self.letters_heading.unwrap_or_default(), l10n.t("library-go-to-a-letter").into_owned(), t.text.status),
            (self.pages_heading, l10n.t("library-go-to-a-page").into_owned(), t.text.status),
            (self.number.inset_xy(t.sizes.gap, 0), number, t.text.bar_title),
        ];
        let sample = |(rect, label, style): (Rect, String, crate::ui::theme::LineStyle)| {
            let needed = text.width(&label, style.style).ceil() as i32;
            Parts::new("JumpPanel", self.panel.rect(), []).title(rect, needed)
        };
        rows.into_iter().map(sample).collect()
    }
}

/// At most `most` of `letters`, evenly picked. Only a listing in a script
/// with no alphabet (Chinese titles have hundreds of first characters) has
/// more than a screen takes.
fn thinned(letters: Vec<(char, usize)>, most: usize) -> Vec<(char, usize)> {
    let n = letters.len();
    if n <= most {
        return letters;
    }
    (0..most).map(|i| letters[i * n / most]).collect()
}
