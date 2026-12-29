//! What says where a problem report made from Settings was saved: a question
//! with one answer.
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::screens::question::{Question, Title};

pub(super) fn saved(filename: &str, l10n: L10n) -> Question<()> {
    let text = l10n.fmt("report-sheet-saved", &[("path", crate::report::shown_path(filename).into())]);
    let ok = vec![(Icon::Check, l10n.t("action-ok").into_owned())];
    Question::new((), Title::plain(l10n.t("report-saved-title")), text, ok)
}

/// The panel, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &crate::ui::theme::Theme,
    screen: crate::geom::Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    saved("report-20261122-123000.txt", l10n).fit_parts("Report saved", t, screen, side, text, l10n)
}
