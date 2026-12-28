//! A question in a side panel, where a held item's own panel was: its title,
//! a line or two on what happens, and two tiles, to do it and to leave things
//! as they are. A tap outside leaves them too.
//!
//! What was asked is a `ConfirmRequest`, as in `ConfirmDelete`: once it is
//! accepted the panel says so and takes no touches, and `run_pending_work`
//! acts when that frame is on screen.
use super::home::draw_lines;
use super::panels::{PanelEvent, tapped, tapped_outside};
use super::*;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// The panel's width: 500 px at 300 dpi.
pub(super) const QUESTION_W_MM: f32 = 42.3;
/// Under the title, in its row.
const TITLE_BELOW_MM: f32 = 0.34;
/// Around the text: at its sides, and both over and under it.
const TEXT_SIDE_MM: f32 = 0.68;
const TEXT_ABOVE_MM: f32 = 0.34;
/// The most lines of text.
const TEXT_LINES: i32 = 4;
/// Each answer: 124 px at 300 dpi.
const ANSWER_H_MM: f32 = 10.5;

/// A title with a name in it, which is cut where the two are too long.
pub(super) struct NamedTitle {
    /// A message with a `$name`.
    pub key: &'static str,
    pub name: String,
}

/// What a question says.
pub(super) struct Wording {
    pub title: NamedTitle,
    pub text: String,
    /// The answer that does what is asked: its icon and label.
    pub answer: (Icon, String),
}

pub(super) struct Question {
    pub request: ConfirmRequest,
    title: NamedTitle,
    text: String,
    /// To do it, and to leave it.
    answers: [Tile; 2],
    panel: SidePanel,
    title_rect: Rect,
    text_rect: Rect,
    outside: bool,
    /// It is being done; the panel takes no touches.
    pub working: bool,
}

impl Question {
    /// `page` is the screen between its bars.
    pub(super) fn new(
        side: Side,
        page: Rect,
        request: ConfirmRequest,
        wording: Wording,
        l10n: L10n,
        t: &Theme,
    ) -> Self {
        let Wording { title, text, answer: (icon, label) } = wording;
        let title_h = t.text.row_title.line + t.mm(TITLE_BELOW_MM);
        let text_h = TEXT_LINES * t.text.detail.line + 2 * t.mm(TEXT_ABOVE_MM);
        let answer_h = t.mm(ANSWER_H_MM);
        let heights = [title_h, text_h, answer_h, answer_h];
        let pads = t.sizes.pad_panel + SidePanel::pad_below(From::Bottom, t);
        let h = pads + heights.iter().sum::<i32>() + 3 * t.sizes.gap;
        let panel = SidePanel::new(side, From::Bottom, t.mm(QUESTION_W_MM), h, page, t);
        let rows = panel.rows(&heights, t);
        let mut answers = [Tile::wide(icon, label), Tile::wide(Icon::ArrowLeft, l10n.t("library-leave-as-is"))];
        answers.iter_mut().zip(&rows[2..]).for_each(|(tile, row)| tile.place(*row));
        let side = t.mm(TEXT_SIDE_MM);
        let title_rect = Rect { h: t.text.row_title.line, ..rows[0].inset_xy(side, 0) };
        let text_rect = rows[1].split_bottom(rows[1].h - t.mm(TEXT_ABOVE_MM)).0.inset_xy(side, 0);
        Self { request, title, text, answers, panel, title_rect, text_rect, outside: false, working: false }
    }

    pub(super) fn pressed(&self) -> Option<usize> {
        self.answers.iter().position(Tile::is_pressed)
    }

    /// `Close` to leave things as they are, `Chosen` to do what was asked.
    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<PanelEvent<()>> {
        if self.working {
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

    /// Says that it is being done, until `apply_…` closes the panel.
    pub(super) fn start_working(&mut self, text: String) {
        self.text = text;
        self.working = true;
        self.answers.iter_mut().for_each(|tile| tile.dimmed = true);
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        let t = cx.theme;
        let title = self.fitted_title(cx);
        cx.label(&title, t.text.row_title, INK, self.title_rect, HAlign::Left);
        draw_lines(cx, &self.text, t.text.detail, INK, self.text_rect);
        self.answers.iter().for_each(|tile| tile.draw(cx));
    }

    /// The title with as much of the name as there is room for: what is asked
    /// about it stays whole.
    fn fitted_title(&self, cx: &mut DrawCx) -> String {
        let (style, l10n) = (cx.theme.text.row_title.style, cx.l10n);
        let name = &self.title.name;
        let titled = |name: &str| l10n.fmt(self.title.key, &[("name", name.into())]);
        let whole = titled(name);
        let room = self.title_rect.w as f32;
        if cx.text.width(&whole, style) <= room {
            return whole;
        }
        let cuts: Vec<usize> = name.char_indices().map(|(i, _)| i).collect();
        let cut = |i: usize| titled(&format!("{}…", name[..cuts[i]].trim_end()));
        let mut fits = 0;
        let mut too_long = cuts.len();
        while fits + 1 < too_long {
            let middle = (fits + too_long) / 2;
            if cx.text.width(&cut(middle), style) <= room { fits = middle } else { too_long = middle }
        }
        if cuts.is_empty() { whole } else { cut(fits) }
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
        l10n.fmt(self.title.key, &[("name", self.title.name.as_str().into())])
    }

    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        self.panel.rect()
    }
}

/// Both questions Finished asks, about a great many books, and Go to a page's
/// panel, for `screens/fit_tests.rs`.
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
    for (key, body, answer) in [
        ("library-finish-title", "library-finish-body", "book-status-finished"),
        ("library-unfinish-title", "library-unfinish-body", "library-not-finished"),
    ] {
        let title = NamedTitle { key, name: String::new() };
        let request = ConfirmRequest::Mark(String::new(), Vec::new(), true);
        let answer = (Icon::Check, l10n.t(answer).into_owned());
        let wording = Wording { title, text: l10n.count(body, 1234), answer };
        let ask = Question::new(Side::Right, page, request, wording, l10n, t);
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
