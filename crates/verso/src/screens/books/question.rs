//! A question in a side panel, where a held item's own panel was: its title,
//! a few lines on what happens, and two tiles, to do it and to leave things
//! as they are. A tap outside leaves them too.
//!
//! The library asks with a `ConfirmRequest`, and other screens can with their
//! own. Once it is accepted the panel says so and takes no touches, and
//! `run_pending_work` acts when that frame is on screen. A question about what
//! a folder holds opens at once and is counted by the worker meanwhile
//! (`Stage::Counting`): only its first tile waits.
use super::held_place::Marked;
use super::home::draw_lines;
use super::panels::{PanelEvent, tapped, tapped_outside};
use super::text::cut_name;
use super::*;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// What the library asks about, and does once that is accepted.
#[derive(Clone, Debug)]
pub(super) enum ConfirmRequest {
    /// A held book or folder, or those selected.
    Delete(Vec<Target>),
    /// Mark these books (ids) finished or not.
    Mark(Marked, Vec<String>, bool),
}

/// The panel's width: 500 px at 300 dpi.
pub(super) const QUESTION_W_MM: f32 = 42.3;
/// Under the title, in its row.
const TITLE_BELOW_MM: f32 = 0.34;
/// Around the text: at its sides, and both over and under it.
const TEXT_SIDE_MM: f32 = 0.68;
const TEXT_ABOVE_MM: f32 = 0.34;
/// The room the text has at least. A longer one makes the panel higher.
const TEXT_LINES: i32 = 4;
/// Each answer: 124 px at 300 dpi.
const ANSWER_H_MM: f32 = 10.5;

/// A question's title.
pub(crate) enum Title {
    /// A message with a `$name`, which is cut where the two are too long.
    Named { key: &'static str, name: String },
    /// About several things: it names none.
    Plain(String),
}

/// What a question says.
pub(crate) struct Wording {
    pub title: Title,
    pub text: String,
    /// The answer that does what is asked: its icon and label.
    pub answer: (Icon, String),
    /// The answer that changes nothing.
    pub leave: String,
}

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

pub(crate) struct Question<T> {
    /// What is asked about.
    pub request: T,
    pub stage: Stage,
    title: Title,
    text: String,
    /// The lines of text the panel is laid out for.
    lines: i32,
    /// To do it, and to leave it.
    answers: [Tile; 2],
    side: Side,
    page: Rect,
    panel: SidePanel,
    title_rect: Rect,
    text_rect: Rect,
    /// Around the held item it is about, behind the panel.
    ring: Option<Rect>,
    outside: bool,
}

impl<T> Question<T> {
    /// `page` is the screen between its bars.
    pub(super) fn new(side: Side, page: Rect, request: T, wording: Wording, t: &Theme) -> Self {
        let Wording { title, text, answer: (icon, label), leave } = wording;
        let mut this = Self {
            request,
            stage: Stage::Asking,
            title,
            text,
            lines: TEXT_LINES,
            answers: [Tile::wide(icon, label), Tile::wide(Icon::ArrowLeft, leave)],
            side,
            page,
            panel: SidePanel::new(side, From::Bottom, 0, 0, page, t),
            title_rect: Rect::default(),
            text_rect: Rect::default(),
            ring: None,
            outside: false,
        };
        this.place(t);
        this
    }

    pub(super) fn with_ring(mut self, ring: Option<Rect>) -> Self {
        self.ring = ring;
        self
    }

    /// Lays it out for `lines` lines of text, growing up from the bar.
    fn place(&mut self, t: &Theme) {
        let title_h = t.text.row_title.line + t.mm(TITLE_BELOW_MM);
        let text_h = self.lines * t.text.detail.line + 2 * t.mm(TEXT_ABOVE_MM);
        let answer_h = t.mm(ANSWER_H_MM);
        let heights = [title_h, text_h, answer_h, answer_h];
        let h = SidePanel::height(From::Bottom, &heights, t);
        self.panel = SidePanel::new(self.side, From::Bottom, t.mm(QUESTION_W_MM), h, self.page, t);
        let rows = self.panel.rows(&heights, t);
        self.answers.iter_mut().zip(&rows[2..]).for_each(|(tile, row)| tile.place(*row));
        let side = t.mm(TEXT_SIDE_MM);
        self.title_rect = Rect { h: t.text.row_title.line, ..rows[0].inset_xy(side, 0) };
        self.text_rect = rows[1].split_bottom(rows[1].h - t.mm(TEXT_ABOVE_MM)).0.inset_xy(side, 0);
    }

    /// Makes room for all of the text. Only drawing can measure it.
    fn fit_text(&mut self, text: &mut crate::gfx::TextRenderer, t: &Theme) {
        let style = t.text.detail;
        // As many as a low screen has room for.
        let most = self.lines + (self.panel.rect().y - self.page.y) / style.line;
        let lines = text.line_starts(&self.text, style.style, self.text_rect.w).len() as i32;
        let lines = lines.min(most).max(TEXT_LINES);
        if lines != self.lines {
            self.lines = lines;
            self.place(t);
        }
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.answers.iter().position(Tile::is_pressed)
    }

    /// `Close` to leave things as they are, `Chosen` to do what was asked.
    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent<()>> {
        if self.stage == Stage::Working {
            return None;
        }
        if tapped_outside(&mut self.outside, &self.panel, g)? {
            return Some(PanelEvent::Close);
        }
        tapped(self.answers.iter_mut().enumerate(), g).map(|i| match i {
            0 => PanelEvent::Chosen(()),
            _ => PanelEvent::Close,
        })
    }

    /// Opens before it is known what the question is about.
    pub(super) fn counting(mut self) -> Self {
        self.stage = Stage::Counting(None);
        self.answers[0].dimmed = true;
        self
    }

    /// The count is in: asks with all it has to say.
    pub(super) fn counted(&mut self, text: String) {
        self.text = text;
        self.stage = Stage::Asking;
        self.answers[0].dimmed = false;
    }

    /// Says that it is being done, until `apply_…` closes the panel.
    pub(super) fn start_working(&mut self, text: String) {
        self.text = text;
        self.stage = Stage::Working;
        self.answers.iter_mut().for_each(|tile| tile.dimmed = true);
    }

    pub(super) fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        // What is being done is said in the room the question had.
        if self.stage != Stage::Working {
            self.fit_text(cx.text, t);
        }
        if let Some(ring) = self.ring {
            cx.canvas.stroke_rounded_rect(ring, 0.0, t.sizes.ring as f32, INK);
        }
        self.panel.draw(cx);
        let title = self.fitted_title(cx);
        cx.label(&title, t.text.row_title, INK, self.title_rect, HAlign::Left);
        draw_lines(cx, &self.text, t.text.detail, INK, self.text_rect);
        self.answers.iter().for_each(|tile| tile.draw(cx));
    }

    /// The title with as much of the name as there is room for: what is asked
    /// about it stays whole.
    fn fitted_title(&self, cx: &mut DrawCx) -> String {
        let (style, l10n) = (cx.theme.text.row_title.style, cx.l10n);
        match &self.title {
            Title::Plain(title) => title.clone(),
            Title::Named { key, name } => {
                cut_name(cx.text, style, self.title_rect.w, name, |name| l10n.fmt(key, &[("name", name.into())]))
            }
        }
    }

    #[cfg(test)]
    pub(super) fn answers(&self) -> &[Tile; 2] {
        &self.answers
    }

    #[cfg(test)]
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    #[cfg(test)]
    pub(super) fn title(&self, l10n: L10n) -> String {
        match &self.title {
            Title::Plain(title) => title.clone(),
            Title::Named { key, name } => l10n.fmt(key, &[("name", name.as_str().into())]),
        }
    }

    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }
}

/// The questions Finished and Delete ask, about a great many books, and Go to
/// a page's panel, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let s = &t.sizes;
    let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
    let jump = |pages| JumpPanel::new(Side::Right, page, vec![('A', 0)], (0, pages), t);
    let mut samples: Vec<_> = [9, 99, 999].into_iter().flat_map(|n| jump(n).fit_samples(text, l10n, t)).collect();
    let mark = || ConfirmRequest::Mark(Marked::Several(1), Vec::new(), true);
    let named = |key| Title::Named { key, name: String::new() };
    let several = |key| Title::Plain(l10n.count(key, 1234));
    let everything = files::Contents { books: 1234, folders: 123, other_files: 1234 };
    let delete = "library-action-delete";
    let leave = "library-leave-as-is";
    for (title, body, answer, leave) in [
        (named("library-finish-title"), l10n.count("library-finish-body", 1234), "book-status-finished", leave),
        (named("library-unfinish-title"), l10n.count("library-unfinish-body", 1234), "library-not-finished", leave),
        (several("library-finish-several-title"), String::new(), "book-status-finished", leave),
        (named("library-delete-title"), folder_delete_message(&everything, l10n), delete, "library-keep"),
        (
            several("library-delete-several-title"),
            selection::selection_delete_message(&everything, l10n),
            delete,
            "library-keep",
        ),
    ] {
        let answer = (Icon::Check, l10n.t(answer).into_owned());
        let wording = Wording { title, text: body, answer, leave: l10n.t(leave).into_owned() };
        let mut ask = Question::new(Side::Right, page, mark(), wording, t);
        ask.fit_text(text, t);
        let lines = text.line_starts(&ask.text, t.text.detail.style, ask.text_rect.w).len() as i32;
        samples.push(Parts::new("Question", ask.rect(), []).body(ask.text_rect, lines * t.text.detail.line));
        // The name in the title goes first.
        let title = text.width(&ask.title(l10n), t.text.row_title.style).ceil() as i32;
        samples.push(Parts::new("Question title", ask.rect(), []).title(ask.title_rect, title));
        for tile in &ask.answers {
            let (needed, room) = tile.label_fit(t, text);
            samples.push(Parts::new("Question answer", ask.rect(), []).title(Rect { w: room, ..tile.rect() }, needed));
        }
    }
    samples
}
