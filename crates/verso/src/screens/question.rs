//! A question, the one panel for all of them: its title, a few lines on what
//! happens, and a tile for each answer, the one that acts first and the one
//! that leaves things as they are last. A tap outside is said apart
//! (`Reply::Outside`): nearly everywhere it means the last answer.
//!
//! It stands on the bottom bar, or on the screen's edge where there is none,
//! at the side of the hand; one that follows from a tap in an open panel says
//! that panel's side (`on_side`). Both come from the frame it is drawn in
//! (`DrawCx::ground`, `DrawCx::hand`), so it takes its place in each draw.
//!
//! Once accepted it can say so and take no touches (`start_working`), and one
//! that must count first opens at once with its first answer gray
//! (`Stage::Counting`). Work that takes longer has `screens::progress`.

use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer};
use crate::i18n::L10n;
use crate::screens::books::cut_where;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The widths a question has: 500, 544 and 660 px at 300 dpi.
pub(crate) const WIDTHS_MM: [f32; 3] = [42.3, 46.1, 55.9];
/// The width of one that is too long for a low screen.
const LOW_SCREEN_MM: f32 = 84.0;
/// The most lines its text has in a width before it takes the next one.
const GOOD_LINES: usize = 3;
/// The most lines a title takes, where a name or a translation is long.
const TITLE_LINES: usize = 2;
/// The title's row: 56 px, of which its line takes 48.
const TITLE_BELOW_MM: f32 = 0.68;
/// The lines a quoted note adds at the most.
const QUOTE_LINES: usize = 2;
/// Around the text: at its sides, over it, and under it where it fills its room.
const TEXT_SIDE_MM: f32 = 0.68;
const TEXT_ABOVE_MM: f32 = 0.34;
const TEXT_BELOW_MM: f32 = 0.68;

/// A question's title.
pub(crate) enum Title {
    /// A message with one argument, a name, which is cut where the two are
    /// longer than `TITLE_LINES`: what is asked about it stays whole.
    Named {
        key: &'static str,
        arg: &'static str,
        name: String,
    },
    Plain(String),
}

impl Title {
    pub fn named(key: &'static str, name: impl Into<String>) -> Self {
        Self::Named { key, arg: "name", name: name.into() }
    }

    pub fn plain(title: impl Into<String>) -> Self {
        Self::Plain(title.into())
    }

    /// All of it.
    #[cfg(test)]
    pub fn whole(&self, l10n: L10n) -> String {
        match self {
            Title::Plain(title) => title.clone(),
            Title::Named { key, arg, name } => l10n.fmt(key, &[(arg, name.as_str().into())]),
        }
    }

    fn fitted(&self, text: &mut TextRenderer, t: &Theme, width: i32, l10n: L10n) -> String {
        match self {
            Title::Plain(title) => title.clone(),
            Title::Named { key, arg, name } => {
                let said = |name: &str| l10n.fmt(key, &[(arg, name.into())]);
                cut_where(name, said, |s| title_lines(text, s, t, width) <= TITLE_LINES)
            }
        }
    }
}

/// How many lines `title` takes, `w` wide.
fn title_lines(text: &mut TextRenderer, title: &str, t: &Theme, w: i32) -> usize {
    text.line_starts(title, t.text.row_title.style, w).len()
}

/// The title and the text under it, as every question has them; the end of a
/// book has them over its own tiles.
pub(crate) struct Head {
    pub title: Title,
    pub text: String,
    /// More text, in a softer gray.
    pub soft: String,
    /// The note the text quotes, and the message that does: `text` once its
    /// width is known.
    quote: Option<(&'static str, String)>,
    /// The most lines of `text`: more is cut.
    most_lines: usize,
    title_rect: Rect,
    text_rect: Rect,
    soft_rect: Rect,
}

impl Head {
    pub fn new(title: Title, text: impl Into<String>) -> Self {
        let (soft, none) = (String::new(), Rect::default());
        Self {
            title,
            text: text.into(),
            soft,
            quote: None,
            most_lines: usize::MAX,
            title_rect: none,
            text_rect: none,
            soft_rect: none,
        }
    }

    /// Cuts the text after `lines`.
    pub fn cut_after(self, lines: usize) -> Self {
        Self { most_lines: lines, ..self }
    }

    /// How many lines the text and the soft text take, `w` wide.
    fn shown_lines(&self, text: &mut TextRenderer, t: &Theme, w: i32) -> [usize; 2] {
        [Self::lines(text, &self.text, t, w).min(self.most_lines), Self::lines(text, &self.soft, t, w)]
    }

    fn lines(text: &mut TextRenderer, s: &str, t: &Theme, w: i32) -> usize {
        if s.is_empty() { 0 } else { text.line_starts(s, t.text.detail.style, w).len() }
    }

    /// Writes the text around as much of the note it quotes as goes on
    /// `QUOTE_LINES` more lines, in content `w` wide.
    fn quote(&mut self, text: &mut TextRenderer, w: i32, t: &Theme, l10n: L10n) {
        let Some((key, note)) = &self.quote else { return };
        let w = Self::inner(w, t);
        let said = |note: &str| l10n.fmt(key, &[("note", note.into())]);
        let most = Self::lines(text, &said(""), t, w) + QUOTE_LINES;
        self.text = cut_where(note, said, |s| Self::lines(text, s, t, w) <= most);
    }

    /// Its text's width in a panel whose content is `w` wide.
    fn inner(w: i32, t: &Theme) -> i32 {
        w - 2 * t.mm(TEXT_SIDE_MM)
    }

    /// How many lines `s` takes as its text, in content `w` wide.
    pub fn lines_of(&self, text: &mut TextRenderer, s: &str, w: i32, t: &Theme) -> usize {
        Self::lines(text, s, t, Self::inner(w, t))
    }

    /// Whether its title is one line in content `w` wide.
    pub fn title_fits(&self, text: &mut TextRenderer, w: i32, t: &Theme) -> bool {
        match &self.title {
            Title::Plain(title) => text.width(title, t.text.row_title.style) <= Self::inner(w, t) as f32,
            Title::Named { .. } => true,
        }
    }

    /// Whether all of it is short in content `w` wide.
    pub fn reads_well(&self, text: &mut TextRenderer, w: i32, t: &Theme) -> bool {
        self.title_fits(text, w, t) && self.shown_lines(text, t, Self::inner(w, t)).iter().sum::<usize>() <= GOOD_LINES
    }

    /// The heights of its two rows, the title's and the text's, in content `w`
    /// wide. The text's is at least `room`.
    pub fn heights(&self, text: &mut TextRenderer, w: i32, room: i32, t: &Theme, l10n: L10n) -> [i32; 2] {
        let w = Self::inner(w, t);
        let title = self.title.fitted(text, t, w, l10n);
        let title_lines = title_lines(text, &title, t, w).clamp(1, TITLE_LINES) as i32;
        let lines: usize = self.shown_lines(text, t, w).iter().sum();
        let needed = t.mm(TEXT_ABOVE_MM) + lines as i32 * t.text.detail.line;
        let text_h = if needed <= room { room } else { needed + t.mm(TEXT_BELOW_MM) };
        [title_lines * t.text.row_title.line + t.mm(TITLE_BELOW_MM), text_h]
    }

    /// Puts it in its two rows.
    pub fn place(&mut self, text: &mut TextRenderer, rows: [Rect; 2], t: &Theme) {
        let [title, body] = rows.map(|row| row.inset_xy(t.mm(TEXT_SIDE_MM), 0));
        self.title_rect = Rect { h: title.h - t.mm(TITLE_BELOW_MM), ..title };
        let body = body.split_top(t.mm(TEXT_ABOVE_MM)).1;
        let lines = self.shown_lines(text, t, body.w)[0] as i32;
        let split = (lines * t.text.detail.line).min(body.h);
        (self.text_rect, self.soft_rect) = body.split_top(split);
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let title = self.title.fitted(cx.text, t, self.title_rect.w, cx.l10n);
        cx.lines(&title, t.text.row_title, INK, self.title_rect);
        cx.lines(&self.text, t.text.detail, INK, self.text_rect);
        cx.lines(&self.soft, t.text.detail, INK_SOFT, self.soft_rect);
    }

    #[cfg(test)]
    pub fn fit_parts(
        &self,
        name: &'static str,
        panel: Rect,
        text: &mut TextRenderer,
        l10n: L10n,
        t: &Theme,
    ) -> Vec<Parts> {
        let line = t.text.detail.line;
        let lines = self.shown_lines(text, t, self.text_rect.w);
        let body = |lines: usize, rect: Rect| Parts::new(name, panel, []).body(rect, lines as i32 * line);
        let mut parts = vec![body(lines[0], self.text_rect), body(lines[1], self.soft_rect)];
        let title = self.title.fitted(text, t, self.title_rect.w, l10n);
        let style = t.text.row_title;
        let lines = text.line_starts(&title, style.style, self.title_rect.w).len() as i32;
        parts.push(Parts::new(name, panel, []).body(self.title_rect, lines * style.line));
        parts
    }
}

#[cfg(test)]
use crate::ui::fit::Parts;

/// How far a question is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// What it is about is still being counted, by this request once the
    /// worker has it: the first answer waits.
    Counting(Option<u64>),
    Asking,
    /// It is being done; the panel takes no touches.
    Working,
}

/// What a touch on a question, or beside it, said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reply {
    /// This answer, from the first.
    Answer(usize),
    /// A tap outside.
    Outside,
}

impl Reply {
    /// The first answer: to do what was asked.
    pub fn accepts(self) -> bool {
        self == Reply::Answer(0)
    }
}

pub(crate) struct Question<T> {
    /// What is asked about.
    pub request: T,
    pub stage: Stage,
    pub head: Head,
    answers: Vec<Tile>,
    /// The widths it may have: the first where all of it is short and every
    /// answer has room, else the last.
    widths: &'static [f32],
    /// The room its text has at least, in mm.
    room_mm: f32,
    side: Option<Side>,
    /// None until the first draw.
    panel: Option<SidePanel>,
    /// Around the held item it is about, behind the panel.
    ring: Option<Rect>,
    outside: bool,
    /// What it stands over still takes touches.
    pub leaves_page: bool,
}

impl<T> Question<T> {
    /// Each answer is an icon and a label, the one that acts first.
    pub fn new(request: T, title: Title, text: impl Into<String>, answers: Vec<(Icon, String)>) -> Self {
        Self {
            request,
            stage: Stage::Asking,
            head: Head::new(title, text),
            answers: answers.into_iter().map(|(icon, label)| Tile::wide(icon, label)).collect(),
            widths: &WIDTHS_MM,
            room_mm: 0.0,
            side: None,
            panel: None,
            ring: None,
            outside: false,
            leaves_page: false,
        }
    }

    /// Asks before something is removed: `answer` does it, "Keep" doesn't.
    pub fn removing(request: T, title: Title, text: impl Into<String>, answer: &str, l10n: L10n) -> Self {
        let answers = [(Icon::Trash, answer), (Icon::ArrowLeft, "library-keep")];
        Self::new(request, title, text, answers.map(|(icon, key)| (icon, l10n.t(key).into_owned())).into())
    }

    /// The widths it may have, from `WIDTHS_MM`, and the least room its text
    /// has, in mm: as it was drawn.
    pub fn sized(mut self, widths: &'static [f32], room_mm: f32) -> Self {
        (self.widths, self.room_mm) = (widths, room_mm);
        self
    }

    /// It follows from a tap in a panel on this side.
    pub fn on_side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    pub fn with_soft(mut self, soft: impl Into<String>) -> Self {
        self.head.soft = soft.into();
        self
    }

    /// Its text is the message `key` around the first words of `note`.
    pub fn quoting(mut self, key: &'static str, note: &str) -> Self {
        self.head.quote = Some((key, note.split_whitespace().collect::<Vec<_>>().join(" ")));
        self
    }

    pub fn with_ring(mut self, ring: Option<Rect>) -> Self {
        self.ring = ring;
        self
    }

    /// Its first answer is gray and takes no touches: the text says why.
    pub fn refused(mut self) -> Self {
        self.answers[0].dimmed = true;
        self
    }

    /// Takes its place on `page`, the screen between its bars, growing up.
    fn place(&mut self, text: &mut TextRenderer, page: Rect, side: Side, t: &Theme, l10n: L10n) {
        let s = &t.sizes;
        let content = |mm: f32| t.mm(mm).min(page.w) - 2 * s.pad_panel;
        let good = |text: &mut TextRenderer, w: i32| {
            self.head.reads_well(text, w, t) && self.answers.iter().all(|tile| tile.has_room(text, w, t))
        };
        let last = self.widths[self.widths.len() - 1];
        let mut mm = self.widths.iter().copied().find(|&mm| good(text, content(mm))).unwrap_or(last);
        self.head.quote(text, content(mm), t, l10n);
        let count = self.answers.len() as i32;
        let tiles = 2 * s.pad_panel + count * s.nav_h + (count + 1) * s.gap;
        let mut heights = self.head.heights(text, content(mm), t.mm(self.room_mm), t, l10n);
        if tiles + heights.iter().sum::<i32>() > page.h {
            // Too long for a low screen, which has room beside it.
            mm = LOW_SCREEN_MM;
            heights = self.head.heights(text, content(mm), t.mm(self.room_mm), t, l10n);
        }
        let [title_h, mut text_h] = heights;
        let rest = tiles + title_h;
        // On a low screen the text is cut before a tile gets lower.
        text_h = text_h.min((page.h - rest).max(t.mm(TEXT_ABOVE_MM) + t.text.detail.line));
        let panel = SidePanel::new(side, From::Bottom, t.mm(mm), rest + text_h, page, t).with_pad_below(s.pad_panel);
        let heights: Vec<i32> = [title_h, text_h].into_iter().chain((0..count).map(|_| s.nav_h)).collect();
        let rows = panel.rows(&heights, t);
        self.head.place(text, [rows[0], rows[1]], t);
        self.answers.iter_mut().zip(&rows[2..]).for_each(|(tile, row)| tile.place(*row));
        self.panel = Some(panel);
    }

    /// How many answers it has.
    pub fn count(&self) -> usize {
        self.answers.len()
    }

    pub fn pressed(&self) -> Option<usize> {
        self.answers.iter().position(Tile::is_pressed)
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<Reply> {
        let panel = self.panel.as_ref().filter(|_| self.stage != Stage::Working)?;
        if let Gesture::Down(p) = g {
            self.outside = !panel.contains(*p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(Reply::Outside);
        }
        let mut chosen = None;
        for (i, tile) in self.answers.iter_mut().enumerate().filter(|(_, tile)| !tile.dimmed) {
            if matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                chosen = Some(Reply::Answer(i));
            }
        }
        chosen
    }

    /// Opens before it is known what the question is about.
    pub fn counting(mut self) -> Self {
        self.stage = Stage::Counting(None);
        self.answers[0].dimmed = true;
        self
    }

    /// The count is in: asks with all it has to say.
    pub fn counted(&mut self, text: String) {
        self.head.text = text;
        self.stage = Stage::Asking;
        self.answers[0].dimmed = false;
    }

    /// Says that it is being done, in the room the question had.
    pub fn start_working(&mut self, text: impl Into<String>) {
        self.head.text = text.into();
        self.head.soft.clear();
        self.stage = Stage::Working;
        self.answers.iter_mut().for_each(|tile| tile.dimmed = true);
    }

    /// It couldn't be done: asks again.
    pub fn stop_working(&mut self, text: impl Into<String>) {
        self.head.text = text.into();
        self.stage = Stage::Asking;
        self.answers.iter_mut().for_each(|tile| tile.dimmed = false);
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        if cx.bare {
            // Another one, over everything, has its place.
            return;
        }
        let t = cx.theme;
        if !self.leaves_page {
            cx.take_touches();
        }
        // A question that is being carried out keeps its place and its size.
        if self.stage != Stage::Working || self.panel.is_none() {
            let page = page_area(cx);
            self.place(cx.text, page, self.side.unwrap_or(cx.hand), t, cx.l10n);
        }
        if let Some(ring) = self.ring {
            cx.canvas.stroke_rounded_rect(ring, 0.0, t.sizes.ring as f32, INK);
        }
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        self.head.draw(cx);
        self.answers.iter().for_each(|tile| tile.draw(cx));
    }

    /// Where it is; empty until it is drawn.
    pub fn rect(&self) -> Rect {
        self.panel.as_ref().map(SidePanel::rect).unwrap_or_default()
    }

    #[cfg(test)]
    pub fn answers(&self) -> &[Tile] {
        &self.answers
    }

    /// Stands on `screen` as a draw would put it; the middle of each answer.
    #[cfg(test)]
    pub fn stand(&mut self, screen: Rect, t: &Theme) -> Vec<crate::geom::Point> {
        self.place(&mut TextRenderer::new(), screen, Side::Right, t, L10n::english());
        self.answers.iter().map(|tile| tile.rect().center()).collect()
    }

    #[cfg(test)]
    pub fn text(&self) -> &str {
        &self.head.text
    }

    #[cfg(test)]
    pub fn title(&self, l10n: L10n) -> String {
        self.head.title.whole(l10n)
    }

    /// Laid out on a page between bars, for `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn fit_parts(
        mut self,
        name: &'static str,
        t: &Theme,
        screen: Rect,
        side: Side,
        text: &mut TextRenderer,
        l10n: L10n,
    ) -> Vec<Parts> {
        let s = &t.sizes;
        let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
        self.place(text, page, side, t, l10n);
        let panel = self.rect();
        let mut parts = self.head.fit_parts(name, panel, text, l10n, t);
        for tile in &self.answers {
            let (needed, room) = tile.label_fit(t, text);
            parts.push(Parts::new(name, panel, []).title(Rect { w: room, ..tile.rect() }, needed));
        }
        parts
    }
}

/// The page between the status bar's place and what this frame has drawn at
/// the bottom, where a question and the end of a book stand.
pub(crate) fn page_area(cx: &DrawCx) -> Rect {
    let (screen, top) = (cx.bounds(), cx.theme.sizes.status_h);
    Rect { y: screen.y + top, h: cx.ground.bottom - screen.y - top, ..screen }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name is cut only where the title takes more than two lines, and what
    /// is asked stays whole.
    #[test]
    fn a_long_name_takes_a_second_line_of_the_title() {
        let (t, l10n, mut text) = (Theme::for_dpi(300), L10n::default(), TextRenderer::new());
        let w = t.mm(WIDTHS_MM[0]);
        let mut title = |name: &str| {
            let title = Title::named("library-delete-title", name).fitted(&mut text, &t, w, l10n);
            (title_lines(&mut text, &title, &t, w), title)
        };
        assert_eq!(title("Emma"), (1, "Delete “Emma”?".into()));
        let two = "The Memoirs of Sherlock Holmes";
        assert_eq!(title(two), (2, format!("Delete “{two}”?")));
        let (lines, cut) = title(&two.repeat(4));
        assert!(lines == 2 && cut.starts_with("Delete “The Memoirs") && cut.ends_with("…”?"), "{cut}");
    }
}
