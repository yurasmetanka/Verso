//! The Reading tab: the book page's looks and what turns it; and its panels
//! Page numbers, Highlights and marks, and Tapping the page.
use std::borrow::Cow;

use crate::annotations::{Color, Style};
use crate::dictionary::worker::Worker;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::page_layout::PageNumbers;
use crate::screens::format::color_name;
use crate::screens::stats::grouped;
use crate::screens::{Action, EventCx};
use crate::store::{Hand, Settings, Store, TapZones};
use crate::ui::widgets::Step;

use super::model::{Face, Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, PendingSave, save};

pub(super) fn pages_summary(s: &Settings, l10n: L10n) -> String {
    page_number_names(l10n)[page_numbers_index(s.page_numbers())].clone().into_owned()
}

fn page_number_names(l10n: L10n) -> [Cow<'static, str>; 2] {
    [l10n.t("pages-screen"), l10n.t("pages-book")]
}

fn page_numbers_index(mode: PageNumbers) -> usize {
    PageNumbers::ALL.iter().position(|&m| m == mode).unwrap_or(0)
}

pub(super) struct ReadingPage {
    env: Env,
    /// Counts the dictionaries, on `verso-dictionary`; None for search.
    dictionaries: Option<Worker>,
}

impl ReadingPage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let dictionaries = opened.then(|| {
            let worker = Worker::new(env.store.clone(), env.waker.clone());
            worker.catalog(false);
            worker
        });
        Self { env, dictionaries }
    }
}

impl Page for ReadingPage {
    fn id(&self) -> PageId {
        PageId::Reading
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let s = store.settings();
        let l10n = store.l10n();
        let mut turning = vec![
            PageId::TapZones.link("by_tap", store),
            Row::switch("fast_turns", l10n.t("refresh-fast-turns"), s.fast_page_turns)
                .note(l10n.t("reading-fast-turns-line"))
                .keywords(l10n.keywords("refresh-kw-fast-turns")),
        ];
        if store.has_page_animation() {
            turning.push(
                Row::switch("animation", l10n.t("display-page-animation"), s.page_animation)
                    .note(l10n.t("display-page-animation-note"))
                    .keywords(l10n.keywords("display-kw-animation")),
            );
        }
        turning.push(
            Row::switch("rtl_page_turns", l10n.t("reading-rtl-turns"), s.rtl_page_turns)
                .keywords(l10n.keywords("zones-kw-rtl")),
        );
        if store.has_page_buttons() {
            turning.push(
                Row::switch("swap", l10n.t("reading-swap-buttons"), s.swap_page_buttons)
                    .note(l10n.t("reading-swap-buttons-note"))
                    .keywords(l10n.keywords("reading-kw-swap")),
            );
        }
        if store.has_frame_tap() {
            turning.push(
                Row::switch("double_tap", l10n.t("reading-double-tap"), s.double_tap_turn)
                    .note(l10n.t("reading-double-tap-note"))
                    .keywords(l10n.keywords("reading-kw-double-tap")),
            );
        }
        vec![
            Section::new(vec![
                PageId::Text.link("text", store),
                PageId::PageLayout.link("page_layout", store),
                PageId::Pages.link("pages", store),
                PageId::Highlights.link("highlights", store),
                PageId::Lookup.link("lookup", store),
            ]),
            Section::labelled(l10n.t("reading-turning-pages"), turning),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let RowEvent::Switch(on) = event else { return Action::None };
        let store = &self.env.store;
        match id {
            "fast_turns" => save(store, cx, "settings-what-fast-turns", |s| s.fast_page_turns = on),
            "animation" => save(store, cx, "settings-what-page-animation", |s| s.page_animation = on),
            "rtl_page_turns" => save(store, cx, "settings-what-rtl-turns", |s| s.rtl_page_turns = on),
            "swap" => save(store, cx, "settings-what-page-buttons", |s| s.swap_page_buttons = on),
            "double_tap" => save(store, cx, "settings-what-double-tap", |s| s.double_tap_turn = on),
            _ => false,
        };
        Action::None
    }

    fn on_background(&mut self, _cx: &mut EventCx) {
        while let Some(reply) = self.dictionaries.as_ref().and_then(Worker::receive) {
            self.env.store.set_dictionaries_found(reply.dictionaries.len());
        }
    }

    /// Back from Dictionaries, maybe with one more.
    fn on_return(&mut self, _cx: &mut EventCx) {
        if let Some(worker) = &self.dictionaries {
            worker.catalog(false);
        }
    }

    fn busy(&self) -> bool {
        self.dictionaries.is_some() && self.env.store.dictionaries_found().is_none()
    }
}

/// Page numbers: Screen pages or Book pages, how long a book page without
/// the publisher's numbers is, and the notes left out of progress (the
/// default for books without their own choice) and skipped by page turns.
pub(super) struct PagesPage {
    store: Store,
    chars: PendingSave<u32>,
}

impl PagesPage {
    pub(super) fn new(store: Store) -> Self {
        Self { chars: PendingSave::new(&store), store }
    }

    fn displayed_chars(&self) -> u32 {
        self.chars.pending().copied().unwrap_or_else(|| self.store.settings().page_chars())
    }
}

fn save_chars(chars: u32, s: &mut Settings) {
    s.page_chars = Some(chars);
}

impl Page for PagesPage {
    fn id(&self) -> PageId {
        PageId::Pages
    }

    fn panel_mm(&self) -> f32 {
        super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let l10n = self.store.l10n();
        let chars = self.displayed_chars();
        let ends = (chars > Settings::PAGE_CHARS_MIN, chars < Settings::PAGE_CHARS_MAX);
        let numbers = page_number_names(l10n);
        vec![
            Section::new(vec![
                // The panel's own name says what it is: search has that.
                Row::choice("page_numbers", "", numbers, Some(page_numbers_index(s.page_numbers())))
                    .note(l10n.t("pages-numbers-note")),
            ]),
            Section::labelled(
                l10n.t("pages-letters-label"),
                vec![
                    // A stepper shows only its value: the line under it says of what.
                    Row::stepper("page_chars", l10n.t("pages-letters"), grouped(u64::from(chars), l10n), ends)
                        .note(l10n.t("pages-letters"))
                        .keywords(l10n.keywords("pages-kw-chars")),
                ],
            ),
            Section::labelled(
                l10n.t("pages-notes-label"),
                vec![
                    Row::switch("hide_notes", l10n.t("pages-notes-out"), s.hide_notes)
                        .search(l10n.t("pages-notes-out-search"))
                        .keywords(l10n.keywords("pages-kw-hide-notes")),
                    Row::switch("skip_hidden", l10n.t("pages-notes-skip"), s.skip_hidden)
                        .search(l10n.t("pages-notes-skip-search"))
                        .keywords(l10n.keywords("pages-kw-skip-hidden")),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("page_numbers", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-page-numbers", |s| s.page_numbers = Some(PageNumbers::ALL[i]));
            }
            ("hide_notes", RowEvent::Switch(on)) => {
                save(&self.store, cx, "settings-what-notes-progress", |s| s.hide_notes = on);
            }
            ("skip_hidden", RowEvent::Switch(on)) => {
                save(&self.store, cx, "settings-what-skip-hidden", |s| s.skip_hidden = on);
            }
            ("page_chars", RowEvent::Step(step)) => {
                let chars = self.displayed_chars();
                self.chars.mark(match step {
                    Step::Less => chars.saturating_sub(Settings::PAGE_CHARS_STEP).max(Settings::PAGE_CHARS_MIN),
                    Step::More => (chars + Settings::PAGE_CHARS_STEP).min(Settings::PAGE_CHARS_MAX),
                });
            }
            ("page_chars", RowEvent::Release) => {
                self.chars.flush(&self.store, cx, "settings-what-page-chars", save_chars);
            }
            _ => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.chars.flush_on_sleep(&self.store, "page chars", save_chars);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        match cx {
            Some(cx) => {
                self.chars.flush(&self.store, cx, "settings-what-page-chars", save_chars);
                Ok(())
            }
            None => self.chars.flush_on_quit(&self.store, save_chars),
        }
    }

    fn can_auto_turn(&self) -> bool {
        !self.chars.is_pending()
    }
}

/// Tapping the page: whether a tap there does something, and the areas that
/// turn it. The hand is a setting of its own (Your hand), so there are two
/// layouts here for the three values of `Settings::tap_zones`.
pub(super) struct TapZonesPage {
    store: Store,
}

impl TapZonesPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

/// The layouts, in the panel's order.
const SIDE: usize = 0;
const HALF: usize = 1;
/// Whether a tap on the page does something, as the panel lists it.
const ON: usize = 0;
const OFF: usize = 1;

impl Page for TapZonesPage {
    fn id(&self) -> PageId {
        PageId::TapZones
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let l10n = self.store.l10n();
        let right = s.hand() == Hand::Right;
        let layout = if s.tap_zones == TapZones::Halves { HALF } else { SIDE };
        let on = if s.tap_turns { ON } else { OFF };
        // Search finds it by the panel's own name.
        let taps = Row::choice("tap_turns", "", ["switch-on", "switch-off"].map(|key| l10n.t(key)), Some(on))
            .columns(1)
            .search("");
        if !s.tap_turns {
            // The layout is kept for when taps are on again.
            return vec![Section::new(vec![taps.note(l10n.t("zones-off-note"))])];
        }
        vec![
            Section::new(vec![taps]),
            Section::labelled(
                l10n.t("zones-back"),
                vec![
                    Row::choice("zones", "", [l10n.t("zones-side"), l10n.t("zones-half")], Some(layout))
                        // Half is the same for both hands: the left half goes back.
                        .faces([Face::Taps { half: false, right }, Face::Taps { half: true, right: true }])
                        .search(l10n.t("zones-back"))
                        .keywords(l10n.keywords("zones-kw-label")),
                    Row::text("swipes", l10n.t("zones-swipes-note")),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("zones", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-tap-zones", |s| {
                    let zones = if i == HALF { TapZones::Halves } else { s.hand().side_zones() };
                    s.set_tap_zones(zones);
                });
            }
            ("tap_turns", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-page-taps", |s| s.tap_turns = i == ON);
            }
            _ => {}
        }
        Action::None
    }
}

/// Whether highlights show their colours: only colour screens pick one.
fn colour_screen(store: &Store) -> bool {
    store.color_mode() == crate::gfx::ColorMode::Color32
}

/// Highlights and marks: the style and, on colour screens, the colour that
/// Highlight saves with (`Settings::highlight`), which picking in a
/// highlight's details also changes; and the touches that mark a place.
pub(super) struct HighlightsPage {
    store: Store,
}

impl HighlightsPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for HighlightsPage {
    fn id(&self) -> PageId {
        PageId::Highlights
    }

    fn panel_title(&self, _l10n: L10n) -> Option<Cow<'static, str>> {
        None
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let mark = s.highlight;
        let l10n = self.store.l10n();
        let styles = Style::ALL.map(|style| match style {
            Style::Highlight => (l10n.t("highlights-mark"), Icon::Highlighter),
            Style::Underline => (l10n.t("annotation-style-underline"), Icon::Underline),
            Style::Strikethrough => (l10n.t("notes-strike-short"), Icon::Strikethrough),
        });
        let names = styles.iter().map(|(name, _)| name.clone());
        let mut new = vec![
            Row::choice("style", "", names, Style::ALL.iter().position(|&s| s == mark.style))
                .faces(styles.iter().map(|&(_, icon)| Face::Icon(icon)))
                .search(l10n.t("highlights-style-search"))
                .keywords(l10n.keywords("highlights-kw-style")),
        ];
        if colour_screen(&self.store) {
            let colours = Color::ALL.map(|c| color_name(c, l10n));
            new.push(
                Row::choice("color", "", colours, Color::ALL.iter().position(|&c| c == mark.color))
                    .swatches(Color::ALL.map(Color::tint))
                    .search(l10n.t("highlights-colour-search"))
                    .keywords(l10n.keywords("highlights-kw-colour")),
            );
        }
        let mut marks = vec![
            Row::switch("reading_mark", l10n.t("highlights-reading-mark"), s.reading_mark)
                .keywords(l10n.keywords("zones-kw-word-mark")),
        ];
        // Off with every tap on the page.
        if s.tap_turns {
            marks.push(
                Row::switch("corner", l10n.t("highlights-corner"), s.bookmark_corner)
                    .keywords(l10n.keywords("zones-kw-corner")),
            );
        }
        vec![Section::labelled(l10n.t("highlights-new"), new), Section::labelled(l10n.t("highlights-marks"), marks)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("style", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-highlight-style", |s| s.highlight.style = Style::ALL[i])
            }
            ("color", RowEvent::Choose(i)) => {
                save(&self.store, cx, "settings-what-highlight-colour", |s| s.highlight.color = Color::ALL[i])
            }
            ("corner", RowEvent::Switch(on)) => {
                save(&self.store, cx, "settings-what-corner-tap", |s| s.bookmark_corner = on)
            }
            ("reading_mark", RowEvent::Switch(on)) => {
                save(&self.store, cx, "settings-what-reading-mark", |s| s.reading_mark = on)
            }
            _ => false,
        };
        Action::None
    }
}
