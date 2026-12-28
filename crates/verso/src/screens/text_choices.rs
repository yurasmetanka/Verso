//! What can be chosen for the text, for whoever shows it: the numbers with
//! their ranges (`Setting`), the paragraph choices, and the fonts to list
//! (`fonts.rs`). An open book and Settings show them in one panel
//! (`screens/reader/panels/text.rs`); the interface font has its own page.

mod fonts;

use std::borrow::Cow;

use crate::document::{Paragraphs, Steps, Typography};
use crate::i18n::L10n;
use crate::screens::format::signed;
use crate::ui::widgets::Step;

pub(crate) use fonts::{FirstFont, INTER, listed_fonts, more_fonts};

/// A number of the typography: its range, and how to read, set and word it.
#[derive(Clone, Copy)]
pub struct Setting {
    pub steps: Steps,
    pub get: fn(&Typography) -> i32,
    pub set: fn(&mut Typography, i32),
    /// The value without its unit.
    pub show: fn(i32) -> String,
    /// Whether it does anything now; off grays its buttons.
    pub enabled: fn(&Typography) -> bool,
}

fn percent(v: i32) -> String {
    format!("{v}%")
}

impl Setting {
    pub const SIZE: Self = Self {
        steps: Typography::SIZE,
        get: |t| t.size_pt.round() as i32,
        set: |t, v| t.size_pt = v as f32,
        show: |v| v.to_string(),
        enabled: |_| true,
    };
    pub const WEIGHT: Self = Self {
        steps: Typography::WEIGHT,
        get: |t| t.weight,
        set: |t, v| t.weight = v,
        show: |v| v.to_string(),
        enabled: |_| true,
    };
    pub const LINE_SPACING: Self = Self {
        steps: Typography::LINE_SPACING,
        get: |t| t.line_spacing,
        set: |t, v| t.line_spacing = v,
        show: percent,
        enabled: |_| true,
    };
    pub const CONTRAST: Self = Self {
        steps: Typography::CONTRAST,
        get: |t| t.contrast,
        set: |t, v| t.contrast = v,
        show: signed,
        enabled: |_| true,
    };
    pub const WORD_SPACING: Self = Self {
        steps: Typography::WORD_SPACING,
        get: |t| t.word_spacing,
        set: |t, v| t.word_spacing = v,
        show: percent,
        enabled: |_| true,
    };
    pub const PARAGRAPH_SPACING: Self = Self {
        steps: Typography::PARAGRAPH_SPACING,
        get: |t| t.paragraph_spacing,
        set: |t, v| t.paragraph_spacing = v,
        show: percent,
        enabled: |t| t.paragraphs == Paragraphs::Spaced,
    };

    /// One step up or down.
    pub fn step(&self, step: Step, t: &mut Typography) {
        (self.set)(t, self.steps.next((self.get)(t), step == Step::More));
    }
}

/// The paragraph choices: `paragraphs` and `spaced_indent`.
const PARAGRAPHS: [(Paragraphs, bool); 4] =
    [(Paragraphs::Book, false), (Paragraphs::Indented, false), (Paragraphs::Spaced, false), (Paragraphs::Spaced, true)];
pub(crate) fn paragraph_labels(l10n: L10n) -> [Cow<'static, str>; 4] {
    [
        l10n.t("text-sheet-para-book"),
        l10n.t("text-sheet-para-indent"),
        l10n.t("text-sheet-para-spaced"),
        l10n.t("text-sheet-para-both"),
    ]
}
/// Which of them `t` has.
pub(crate) fn paragraph_choice(t: &Typography) -> usize {
    let choice = (t.paragraphs, t.spaced_indent && t.paragraphs == Paragraphs::Spaced);
    PARAGRAPHS.iter().position(|&c| c == choice).unwrap_or(0)
}
pub(crate) fn choose_paragraphs(t: &mut Typography, i: usize) {
    (t.paragraphs, t.spaced_indent) = PARAGRAPHS[i];
}
