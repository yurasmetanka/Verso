//! Every sheet fits every screen: one sweep over `ui::fit::SCREENS` and the
//! samples each screen module builds (see `ui/fit.rs`), in Inter and in a
//! serif interface font (Literata), which is scaled to Inter's capitals. And
//! buttons never touch: the same screens, for both hands.

use crate::geom::Rect;
use crate::gfx::TextRenderer;
use crate::store::Hand;
use crate::ui::fit::{SCREENS, check, crowded};
use crate::ui::theme::Theme;
use crate::ui::widgets::side_panel::Side;

#[test]
fn every_sheet_fits_every_screen() {
    let mut serif = TextRenderer::new();
    let literata = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts/Literata-Regular.ttf");
    assert!(serif.set_ui_font(Some(("Literata", &literata))));
    let mut errors = Vec::new();
    for &loc in crate::i18n::locales() {
        for (font, text) in [("Inter", &mut TextRenderer::new()), ("Literata", &mut serif)] {
            for (w, h, dpi) in SCREENS {
                let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
                for hand in [Hand::Right, Hand::Left] {
                    let side = Side::of_hand(hand);
                    let mut samples = super::books::fit_samples(&t, screen, side, text, loc);
                    samples.extend(super::settings::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::prompts::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::update::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::koreader_import::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::footnote::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::reader_menu::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::contents::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::reader::fit_samples(&t, screen, side, text, loc));
                    samples.extend(super::dictionary::fit_samples(&t, screen, side, text, loc));
                    // The same for both hands.
                    if hand == Hand::Right {
                        samples.extend(super::stats::fit_samples(&t, screen, text, loc));
                    }
                    for parts in &samples {
                        let wrong = check(&t, screen, parts).into_iter();
                        errors.extend(wrong.map(|e| format!("[{}] {font}, {hand:?}: {e}", loc.code())));
                    }
                }
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// A screen adds itself here with a `fills`: every state it has, with the
/// places of all that takes a tap (`ui::fit::Fills`).
#[test]
fn buttons_never_touch_on_any_screen() {
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    for &loc in crate::i18n::locales() {
        // And the Paperwhite 5 the design is drawn for.
        for (w, h, dpi) in SCREENS.into_iter().chain([(1236, 1648, 300), (1648, 1236, 300)]) {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            for hand in [Hand::Right, Hand::Left] {
                let mut all = super::dictionary::fills(&t, screen, Side::of_hand(hand), &mut text, loc);
                all.extend(super::settings::fills(&t, screen, hand, &mut text, loc));
                all.extend(super::reader::fills(&t, screen, Side::of_hand(hand), &mut text, loc));
                all.extend(super::setup::fills(&t, screen, hand, &mut text, loc));
                let wrong = all.iter().flat_map(|fills| crowded(&t, screen, fills));
                errors.extend(wrong.map(|e| format!("[{}] {hand:?}: {e}", loc.code())));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// The pages as they are drawn on a screen on its side, where a second column
/// brings buttons next to each other that upright are one above the other.
/// A module's `wide_fills` gives the states its pages have. The catalogs have
/// a test of their own (`catalog/tests/room.rs`).
#[test]
fn buttons_never_touch_on_any_wide_page() {
    let mut errors = Vec::new();
    for (w, h, dpi) in [(1648, 1236, 300), (1448, 1072, 300), (2480, 1860, 300), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for hand in [Hand::Right, Hand::Left] {
            let pages = [
                super::books::wide_fills(&t, screen, hand),
                super::contents::wide_fills(&t, screen, hand),
                super::reader::wide_fills(&t, screen, hand),
                super::reader_menu::wide_fills(&t, screen, hand),
                super::top_drawer::wide_fills(&t, screen, hand),
                super::stats::wide_fills(&t, screen, hand),
                super::prompts::wide_fills(&t, screen, hand),
                super::settings::wide_fills(&t, screen, hand),
            ];
            for all in &pages {
                // Not each of them: the bar of Move has no fills.
                assert!(all.iter().any(|fills| fills.buttons.len() > 1), "{} has no buttons", all[0].name);
                let wrong = all.iter().flat_map(|fills| crowded(&t, screen, fills));
                errors.extend(wrong.map(|e| format!("{hand:?}: {e}")));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
