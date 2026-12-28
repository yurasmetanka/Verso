//! The Text files panel: whether `.txt` files show in the library and the
//! smallest that does (`TextFiles`), stepped through a few sizes or typed in KB
//! in a panel above the keyboard. `Books` rescans with the new rule when Settings
//! closes, as for the library folders.
use crate::geom::Rect;
use crate::i18n::L10n;
use crate::library::format::TextFiles;
use crate::platform::TextInput;
use crate::screens::stats::grouped;
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Step;

use super::input_panel::{InputPanel, PanelEvent};
use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{PageId, PendingSave};

/// The sizes − and + go through, in KB. One typed between them stays until it
/// is changed.
const SIZES: [u32; 8] = [0, 10, 20, 50, 100, 200, 500, 1000];

/// The next size from `kb`.
fn stepped(kb: u32, step: Step) -> u32 {
    let next = match step {
        Step::Less => SIZES.iter().rev().find(|&&size| size < kb),
        Step::More => SIZES.iter().find(|&&size| size > kb),
    };
    *next.unwrap_or(&kb)
}

fn size_name(kb: u32, l10n: L10n) -> String {
    match kb {
        0 => l10n.t("text-files-any-size").into_owned(),
        kb => l10n.fmt("text-files-kb", &[("kb", grouped(kb.into(), l10n).into())]),
    }
}

/// The Text files row's value: "Over 50 KB", "Any size" or "Off".
pub(super) fn summary(s: &Settings, l10n: L10n) -> String {
    match (s.text_files, s.text_files_min_kb) {
        (false, _) => l10n.t("switch-off").into_owned(),
        (true, 0) => l10n.t("text-files-any-size").into_owned(),
        (true, kb) => l10n.fmt("text-files-over-kb", &[("kb", grouped(kb.into(), l10n).into())]),
    }
}

/// A typed minimum in KB, when it is one.
fn parse_min_kb(typed: &str) -> Option<u32> {
    typed.parse().ok().filter(|&kb| kb <= TextFiles::MAX_MIN_KB)
}

pub(super) struct TextFilesPage {
    store: Store,
    /// The size stepped to while − or + is held.
    size: PendingSave<u32>,
    panel: InputPanel,
}

fn save_size(kb: u32, s: &mut Settings) {
    s.text_files_min_kb = kb;
}

impl TextFilesPage {
    pub(super) fn new(t: &Theme, screen: Rect, store: Store) -> Self {
        let l10n = store.l10n();
        let panel = InputPanel::new(
            t,
            screen,
            &store,
            l10n.t("text-files-min-heading"),
            l10n.t("text-files-min-placeholder"),
            l10n,
        )
        .numbers();
        Self { size: PendingSave::new(&store), store, panel }
    }

    fn open_panel(&mut self, t: &Theme) {
        let kb = self.store.settings().text_files_min_kb;
        let digits = TextFiles::MAX_MIN_KB.to_string().len();
        self.panel.open(t, &kb.to_string(), digits);
    }

    /// Saves a minimum in range. The panel's Save is disabled for any
    /// other, but the keyboard's own Save key isn't, so it says why.
    fn save_min(&mut self, cx: &mut EventCx) {
        let Some(kb) = parse_min_kb(self.panel.field.value()) else {
            return cx.toast(cx.l10n.t("text-files-range-error"), None);
        };
        if super::save(&self.store, cx, "settings-what-text-files", |s| s.text_files_min_kb = kb) {
            self.panel.close();
        }
    }

    /// Digits only: anything else typed is dropped.
    fn apply_input(&mut self, input: &TextInput, cx: &mut EventCx) {
        match input {
            TextInput::Submit => return self.save_min(cx),
            TextInput::Insert(text) => {
                let digits: String = text.chars().filter(char::is_ascii_digit).collect();
                self.panel.field.edit(&TextInput::Insert(digits));
            }
            other => {
                self.panel.field.edit(other);
            }
        }
        self.panel.save.enabled = parse_min_kb(self.panel.field.value()).is_some();
    }
}

impl Page for TextFilesPage {
    fn id(&self) -> PageId {
        PageId::TextFiles
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.store.settings();
        let l10n = self.store.l10n();
        let kb = self.size.pending().copied().unwrap_or(s.text_files_min_kb);
        let ends = (stepped(kb, Step::Less) != kb, stepped(kb, Step::More) != kb);
        vec![
            Section::new(vec![
                Row::switch("show", l10n.t("text-files-show-tile"), s.text_files)
                    .search(l10n.t("text-files-show"))
                    .keywords(l10n.keywords("text-files-kw-show")),
            ]),
            Section::labelled(
                l10n.t("text-files-smallest"),
                vec![
                    Row::stepper("min_size", l10n.t("text-files-min-size"), size_name(kb, l10n), ends)
                        .typed()
                        .enabled(s.text_files)
                        .note(l10n.t("text-files-small-note"))
                        .keywords(l10n.keywords("text-files-kw-min")),
                ],
            ),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("show", RowEvent::Switch(on)) => {
                super::save(&self.store, cx, "settings-what-text-files", |s| s.text_files = on);
            }
            ("min_size", RowEvent::Tap) => self.open_panel(cx.theme),
            ("min_size", RowEvent::Step(step)) => {
                let kb = self.size.pending().copied().unwrap_or_else(|| self.store.settings().text_files_min_kb);
                self.size.mark(stepped(kb, step));
            }
            ("min_size", RowEvent::Release) => {
                self.size.flush(&self.store, cx, "settings-what-text-files", save_size);
            }
            _ => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.size.flush_on_sleep(&self.store, "text file size", save_size);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        match cx {
            Some(cx) => {
                self.size.flush(&self.store, cx, "settings-what-text-files", save_size);
                Ok(())
            }
            None => self.size.flush_on_quit(&self.store, save_size),
        }
    }

    fn can_auto_turn(&self) -> bool {
        !self.size.is_pending()
    }

    fn has_overlay(&self) -> bool {
        self.panel.open
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        self.panel.draw(cx);
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        match self.panel.on_gesture(g, cx.theme) {
            Some(PanelEvent::Input(input)) => self.apply_input(&input, cx),
            Some(PanelEvent::Cancel) => self.panel.close(),
            Some(PanelEvent::Save) => self.save_min(cx),
            None => {}
        }
        Action::None
    }

    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if !self.panel.open {
            return false;
        }
        cx.redraw();
        self.apply_input(input, cx);
        true
    }
}

/// The panel for typing the minimum, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let _ = store.update_settings(|s| s.language = l10n.code().to_owned());
    let mut page = TextFilesPage::new(t, screen, store);
    page.open_panel(t);
    page.panel.fit_parts("Text files size panel", text, t, l10n)
}

#[cfg(test)]
mod tests {
    use super::super::screen::tests::with_cx;
    use super::super::tests::Bench;
    use super::*;
    use crate::screens::Screen;

    /// The size goes through a few steps, and a typed one between them stays
    /// until the next step from it.
    #[test]
    fn sizes_step_from_any_size() {
        use Step::{Less, More};
        for (from, step, to) in [
            (50, More, 100),
            (50, Less, 20),
            (75, More, 100),
            (75, Less, 50),
            (0, Less, 0),
            (1_000, More, 1_000),
            (4_000, Less, 1_000),
            (4_000, More, 4_000),
        ] {
            assert_eq!(stepped(from, step), to, "{from} {step:?}");
        }
    }

    /// The switch and the smallest size save the rule `Books` rescans with. A tap
    /// on the size opens it for typing: digits only, and Save only from 0 to
    /// 100,000.
    #[test]
    fn text_files_panel_saves_the_rule() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let mut b = Bench::new(&store, PageId::TextFiles);
        let rule = || store.settings().text_files();
        let (_, value, more) = b.frame.panel().unwrap().steps("min_size").unwrap();
        b.press("show");
        assert_eq!(b.value("text_files").as_deref(), Some("Off"));
        b.tap(more);
        b.tap(value);
        assert_eq!(rule(), TextFiles { show: false, min_kb: 50 }, "gray while text files are off");
        assert!(b.frame.can_auto_turn(), "nothing opened");
        b.press("show");
        b.tap(more);
        assert_eq!(rule(), TextFiles { show: true, min_kb: 100 });

        let type_in = |b: &mut Bench, input: TextInput| {
            with_cx(&b.t, b.screen, &mut false, |cx| assert!(b.frame.on_text_input(&input, cx)))
        };
        b.tap(value);
        assert!(!b.frame.can_auto_turn(), "typed text would be lost");
        type_in(&mut b, TextInput::Clear);
        type_in(&mut b, TextInput::Insert("1a0-0001".into()));
        // The keyboard's own Save key says why instead of saving.
        let toast = type_in(&mut b, TextInput::Submit);
        assert_eq!(toast.as_deref(), Some("Enter 0 to 100,000"));
        type_in(&mut b, TextInput::Clear);
        type_in(&mut b, TextInput::Insert("75".into()));
        type_in(&mut b, TextInput::Submit);
        assert!(b.frame.can_auto_turn());
        assert_eq!(rule(), TextFiles { show: true, min_kb: 75 });
        b.draw();
        assert_eq!(b.value("text_files").as_deref(), Some("Over 75 KB"));
        b.tap(more);
        assert_eq!(rule().min_kb, 100);
    }
}
