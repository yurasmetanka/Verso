//! What the reader has over a page about its text, for `screens/fit_tests.rs`:
//! the panel of a selected passage, the bar of Select more, the note editor
//! and a footnote, with the labels of every language.
use super::*;
use crate::{
    annotations::Mark,
    gfx::{Canvas, IconRenderer, TextRenderer},
    ui::fit::{Fills, Parts},
};

/// A passage of two lines in the middle of `screen`.
fn panels(t: &Theme, screen: Rect, hand: Side, l10n: crate::i18n::L10n) -> [SelectionActions; 2] {
    let line = Rect::new(screen.w / 4, screen.h / 4, screen.w / 2, t.mm(5.0));
    [false, true].map(|color| {
        let passage = Passage {
            screen,
            hand,
            rects: &[line, line.moved(0, t.mm(6.0))],
            lines: &PageLines::default(),
            text: "a few words",
            mark: Mark::default(),
            color,
        };
        SelectionActions::new(t, &passage, l10n)
    })
}

pub(in crate::screens) fn fills(
    t: &Theme,
    screen: Rect,
    hand: Side,
    text: &mut TextRenderer,
    l10n: crate::i18n::L10n,
) -> Vec<Fills> {
    let fills = |name: &str, buttons: Vec<Rect>, texts: Vec<Rect>| Fills { name: name.into(), buttons, texts };
    let mut all: Vec<Fills> = panels(t, screen, hand, l10n)
        .iter()
        .map(|panel| fills("Passage", panel.tiles().map(|tile| tile.rect()).collect(), Vec::new()))
        .collect();
    let (mut canvas, mut icons, mut hints) = (Canvas::new(1, 1), IconRenderer::default(), Vec::new());
    for adjusting in [false, true] {
        let mut bar = annotations::ExtendBar::new(t, screen, hand, l10n, adjusting);
        let hint = bar.hint_rect(&mut DrawCx::new(&mut canvas, text, &mut icons, t, l10n, &mut hints));
        all.push(fills("Select more", bar.buttons().iter().map(|button| button.rect()).collect(), vec![hint]));
    }
    all.extend(annotations::note_fills(t, screen, hand, l10n).map(|buttons| fills("Note", buttons, Vec::new())));
    all.extend(crate::screens::footnote::samples(t, screen, hand, text, l10n).iter().map(|note| note.fills(t)));
    all
}

/// The labels of the panel and the bar.
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut TextRenderer,
    l10n: crate::i18n::L10n,
) -> Vec<Parts> {
    let mut samples = Vec::new();
    for panel in panels(t, screen, side, l10n) {
        samples.push(Parts::new("Passage", panel.rect(), []));
        for tile in panel.tiles() {
            let (needed, room) = tile.label_fit(t, text);
            samples.push(Parts::new("Passage", panel.rect(), []).title(Rect { w: room, ..tile.rect() }, needed));
        }
    }
    for adjusting in [false, true] {
        let bar = annotations::ExtendBar::new(t, screen, side, l10n, adjusting);
        for button in bar.buttons() {
            let needed = text.width(&button.labels[0], t.text.nav_label.style).ceil() as i32;
            let room = Rect { w: button.label_width(t), ..button.rect() };
            samples.push(Parts::new("Select more", bar.rect(), []).title(room, needed));
        }
    }
    samples
}

/// Notes and the results of a search in the book, for a screen on its side.
pub(in crate::screens) fn wide_fills(t: &Theme, screen: Rect, hand: crate::store::Hand) -> Vec<Fills> {
    let side = Side::of_hand(hand);
    let mut all = annotations::wide_fills(t, screen, side);
    all.extend(search::wide_fills(t, screen, side));
    all
}
