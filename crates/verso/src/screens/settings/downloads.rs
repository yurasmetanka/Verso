//! General → Updates → Downloads: the optional parts of the newest release
//! (fonts, word forms), a row each with its name, its size and a button to
//! install or remove it. The list is the last check's (`state.json`), shown at
//! once; opening the page always checks again, since that list may come from an
//! older build or predate the newest release. Install and Remove ask in a sheet
//! (`ModuleSheet`), then the update screen stages the change and restarts Verso
//! for the launcher to switch the files.
use std::sync::Arc;

use verso_update::check::{Module, ModuleState, Offer};

use crate::i18n::L10n;
use crate::screens::downloads::{ModuleSheet, module_name};
use crate::screens::format::{self, check_error_plain, file_size};
use crate::screens::update::UpdateScreen;
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;
use crate::update::{CheckFailure, ModuleFile, Status, Updates};

use super::model::{End, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId};

/// "2 installed", for the row that opens the page.
pub(super) fn summary(store: &Store) -> String {
    let modules = store.updates().modules();
    match modules.iter().filter(|(_, state)| *state == ModuleState::Installed).count() {
        0 => String::new(),
        count => store.l10n().fmt("downloads-value-installed", &[("count", count.into())]),
    }
}

/// The line under a part's name. Its description is in the sheet: it would fit
/// in some rows and not others.
fn row_note(module: &Module, state: ModuleState, file: Option<&ModuleFile>, l10n: L10n) -> String {
    let size = |bytes| ("size", file_size(bytes, l10n).into());
    match (state, file) {
        (ModuleState::Available, Some(file)) => l10n.fmt(
            "downloads-line-from-file",
            &[size(file.part.file.size), ("device", crate::platform::device_name().into())],
        ),
        (ModuleState::Installed, _) => l10n.fmt("downloads-line-installed", &[size(module.unpacked)]),
        (ModuleState::Available, None) => file_size(module.download, l10n),
        (ModuleState::UpdateFirst, _) => l10n.fmt("downloads-line-update-first", &[size(module.download)]),
    }
}

/// Whether opening Downloads asks for a check: always with Wi-Fi on, and
/// with it off only when no file offer or kept manifest can supply the rows.
fn should_check(wifi_on: bool, file_offer: bool, kept_rows: bool) -> bool {
    wifi_on || !(file_offer || kept_rows)
}

pub(super) struct DownloadsPage {
    env: Env,
    updates: Arc<Updates>,
    status: Status,
    rows: Vec<(Module, ModuleState)>,
    /// The rows come from the installed release's kept manifest, so a newer
    /// file offer doesn't hold them back.
    kept_rows: bool,
    sheet: Option<ModuleSheet>,
}

impl DownloadsPage {
    /// `opened`: it shows, and looks for files and what is new.
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let updates = env.store.updates();
        if opened {
            updates.scan_files(&env.waker);
            // Every time: the list may predate this release (a state.json from
            // an older build has none) or the newest one. Not while a file
            // offer waits (or a kept manifest supplies the rows) and Wi-Fi is
            // off: that would turn it on (Automatic mode) and block installing
            // from the file.
            let wifi_on = env.store.wifi().status().state == Some(crate::platform::wifi::State::On);
            let file_offer = updates.status().file.as_ref().is_some_and(|f| f.offer().is_some());
            if should_check(wifi_on, file_offer, updates.has_kept_rows()) {
                updates.check_now(&env.waker);
            }
        }
        let (status, rows, kept_rows) = (updates.status(), updates.modules(), updates.has_kept_rows());
        Self { env, updates, status, rows, kept_rows, sheet: None }
    }

    fn refresh(&mut self) {
        self.status = self.updates.status();
        self.rows = self.updates.modules();
        self.kept_rows = self.updates.has_kept_rows();
    }

    /// The update that comes first: its release, not the installed one,
    /// supplies the rows.
    fn update_first(&self) -> Option<&Offer> {
        self.status.update().filter(|_| !self.kept_rows).map(|(offer, _)| offer)
    }

    /// The part file on the device that installs `module` without Wi-Fi.
    fn file(&self, module: &Module, state: ModuleState) -> Option<Arc<ModuleFile>> {
        (state == ModuleState::Available).then(|| self.updates.module_file(module)).flatten()
    }

    fn row(&self, module: &Module, state: ModuleState, l10n: L10n) -> Row {
        let line = row_note(module, state, self.file(module, state).as_deref(), l10n);
        let row = Row::link(row_for("module", &module.id), module_name(module)).sub(line);
        match state {
            ModuleState::UpdateFirst => row.still().end(End::Nothing),
            ModuleState::Installed => row.value(l10n.t("downloads-remove")).end(End::Button),
            ModuleState::Available => row.value(l10n.t("downloads-install")).end(End::Button),
        }
    }

    /// Below the rows: the check, or what Install and Remove do.
    fn note(&self, l10n: L10n) -> Option<String> {
        if self.status.checking {
            return Some(l10n.t("downloads-checking").into_owned());
        }
        if let Some(problem) = &self.status.problem {
            return Some(check_error_plain(problem, l10n));
        }
        if let Some(error) = &self.status.state.error {
            return Some(format::check_failure(CheckFailure::parse(error), l10n));
        }
        (!self.rows.is_empty()).then(|| l10n.t("downloads-restarts-note").into_owned())
    }

    #[cfg(test)]
    pub(super) fn with_rows(mut self, status: Status, rows: Vec<(Module, ModuleState)>) -> Self {
        (self.status, self.rows, self.kept_rows) = (status, rows, false);
        self
    }
}

impl Page for DownloadsPage {
    fn id(&self) -> PageId {
        PageId::Downloads
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let mut sections = Vec::new();
        if let Some(offer) = self.update_first() {
            let version = offer.version.to_string();
            let text = l10n.fmt("downloads-update-first-note-place", &[("version", version.into())]);
            sections.push(Section::labelled(l10n.t("downloads-update-first"), vec![Row::text("update_first", text)]));
        }
        if self.rows.is_empty() {
            let text = Row::text("empty", l10n.t("downloads-empty-note"));
            sections.push(Section::labelled(l10n.t("downloads-empty-title"), vec![text]));
        } else {
            sections.push(Section::new(self.rows.iter().map(|(m, state)| self.row(m, *state, l10n)).collect()));
        }
        if let Some(note) = self.note(l10n) {
            sections.push(Section::new(vec![Row::text("note", note)]));
        }
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let found = row_key(id, "module").and_then(|key| self.rows.iter().find(|(m, _)| m.id == key)).cloned();
        if let (Some((module, state)), RowEvent::Tap) = (found, event)
            && state != ModuleState::UpdateFirst
        {
            let file = self.file(&module, state);
            let remove = state == ModuleState::Installed;
            self.sheet = Some(ModuleSheet::new(cx.theme, cx.screen, module, remove, file, cx.l10n));
        }
        Action::None
    }

    fn has_overlay(&self) -> bool {
        self.sheet.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(sheet) = &self.sheet {
            sheet.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let Some(sheet) = &mut self.sheet else { return Action::None };
        let Some(go) = sheet.on_gesture(g) else { return Action::None };
        let job = sheet.job();
        self.sheet = None;
        if !go {
            return Action::None;
        }
        let (updates, waker) = (self.updates.clone(), self.env.waker.clone());
        Action::Push(Box::new(UpdateScreen::new(cx.theme, cx.screen, updates, waker, job, cx)))
    }

    /// A check finished.
    fn on_background(&mut self, cx: &mut EventCx) {
        if self.updates.revision() != self.status.revision {
            self.refresh();
            cx.redraw();
        }
    }

    /// The update screen closed (cancelled or failed): the list may differ, and
    /// a file the job found changed or damaged may be gone or replaced.
    fn on_return(&mut self, _cx: &mut EventCx) {
        self.updates.scan_files(&self.env.waker);
        self.refresh();
    }

    /// Scripted screenshots wait for the check.
    fn busy(&self) -> bool {
        self.status.checking
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::Kind;
    use super::super::screen::tests::env;
    use super::super::tests::offer;
    use super::*;
    use crate::screens::downloads::sample_module_file;

    /// Each part has the button for its state, and none before an update that
    /// comes first.
    #[test]
    fn rows_install_and_remove() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::Store::at(dir.path().join("data"));
        let module = sample_module_file().0;
        let sections = |status: Status, state| {
            DownloadsPage::new(env(&store), false).with_rows(status, vec![(module.clone(), state)]).sections()
        };
        let status = store.updates().status();
        let button = |sections: &[Section]| match &sections[0].rows[0].kind {
            Kind::Link { value, sub } => (value.clone(), sub.clone().unwrap()),
            _ => panic!("a row"),
        };
        let shown = button(&sections(status.clone(), ModuleState::Installed));
        assert_eq!(shown, (Some("Remove".into()), "Installed, 9.8 MB".into()));
        let shown = button(&sections(status.clone(), ModuleState::Available));
        assert_eq!(shown, (Some("Install".into()), "4.2 MB".into()));
        let mut behind = status;
        behind.state.available = Some(offer());
        let sections = sections(behind, ModuleState::UpdateFirst);
        assert_eq!(sections[0].label.as_deref(), Some("Update Verso first"));
        assert_eq!(button(&sections[1..]), (None, "4.2 MB, update Verso first".into()));
    }

    #[test]
    fn opening_offline_checks_only_without_a_file_offer_or_kept_manifest() {
        assert!(should_check(true, true, true));
        assert!(!should_check(false, false, true));
        assert!(!should_check(false, true, false));
        assert!(should_check(false, false, false));
    }
}
