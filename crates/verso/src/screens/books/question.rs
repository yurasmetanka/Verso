//! What the library asks about (`screens::question`): deleting, and marking
//! several books finished. Once a question is accepted its panel says so, and
//! `run_pending_work` acts when that frame is on screen. What a folder holds
//! is counted by the worker while its question is open.
use super::held_place::Marked;
use super::*;
use crate::screens::question::{Question, Title, WIDTHS_MM};

/// What the library asks about, and does once that is accepted.
#[derive(Clone, Debug)]
pub(super) enum ConfirmRequest {
    /// A held book or folder, or those selected.
    Delete(Vec<Target>),
    /// Mark these books (ids) finished or not.
    Mark(Marked, Vec<String>, bool),
}

/// Room for four lines, which what a folder holds takes: 164 px at 300 dpi.
const ROOM_MM: f32 = 13.9;

pub(super) fn ask(
    request: ConfirmRequest,
    title: Title,
    text: String,
    answer: (Icon, String),
    leave: String,
) -> Question<ConfirmRequest> {
    Question::new(request, title, text, vec![answer, (Icon::ArrowLeft, leave)]).sized(&WIDTHS_MM[..1], ROOM_MM)
}

/// The questions Finished and Delete ask, about a great many books, and Go to
/// a page's panel, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let s = &t.sizes;
    let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
    let jump = |pages| JumpPanel::new(side, page, vec![('A', 0)], (0, pages), t);
    let mut samples: Vec<_> = [9, 99, 999].into_iter().flat_map(|n| jump(n).fit_samples(text, l10n, t)).collect();
    let mark = || ConfirmRequest::Mark(Marked::Several(1), Vec::new(), true);
    let named = |key| Title::named(key, "");
    let several = |key| Title::Plain(l10n.count(key, 1234));
    let everything = files::Contents { books: 1234, folders: 123, other_files: 1234 };
    let delete = "library-action-delete";
    let leave = "library-leave-as-is";
    for (title, body, answer, leave) in [
        (named("library-finish-title"), l10n.count("library-finish-body", 1234), "library-finish-answer", leave),
        (named("library-unfinish-title"), l10n.count("library-unfinish-body", 1234), "library-unfinish-answer", leave),
        (several("library-finish-several-title"), String::new(), "library-finish-answer", leave),
        (named("library-delete-title"), folder_delete_message(&everything, l10n), delete, "library-keep"),
        (
            several("library-delete-several-title"),
            selection::selection_delete_message(&everything, l10n),
            delete,
            "library-keep",
        ),
    ] {
        let answer = (Icon::Check, l10n.t(answer).into_owned());
        let question = ask(mark(), title, body, answer, l10n.t(leave).into_owned());
        samples.extend(question.fit_parts("Question", t, screen, side, text, l10n));
    }
    samples
}
