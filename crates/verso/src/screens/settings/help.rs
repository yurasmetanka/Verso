//! General → Help: the user guide as a book, the gestures, a problem report
//! (built on its own thread; a panel says where it was saved and where to send
//! it), first-time setup again, and About this Kindle.
use crate::report::Building;
use crate::screens::setup::SetupScreen;
use crate::screens::{Action, EventCx, unheard};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::report::SavedReport;
use super::{Env, PageId};

pub(super) struct HelpPage {
    env: Env,
    /// The report being built.
    report: Option<Building>,
    sheet: Option<SavedReport>,
}

impl HelpPage {
    pub(super) fn new(env: Env) -> Self {
        Self { env, report: None, sheet: None }
    }

    fn start_report(&mut self) {
        self.report = Some(Building::start(self.env.store.root(), self.env.waker.clone()));
    }
}

/// The app says that a report is there once the page can't.
impl Drop for HelpPage {
    fn drop(&mut self) {
        if let Some(report) = self.report.take() {
            unheard::leave_report(report);
        }
    }
}

#[cfg(test)]
impl HelpPage {
    pub(super) fn saved(&self) -> Option<&SavedReport> {
        self.sheet.as_ref()
    }
}

impl Page for HelpPage {
    fn id(&self) -> PageId {
        PageId::Help
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        let creating = self.report.is_some();
        let report = l10n.t(if creating { "help-creating-report" } else { "help-report" });
        vec![Section::new(vec![
            Row::link("guide", l10n.t("help-open-guide"))
                .sub(l10n.t("help-guide-line"))
                .keywords(l10n.keywords("help-kw-guide")),
            PageId::Gestures.link("gestures", store).sub(l10n.t("help-gestures-line")),
            Row::link("report", report)
                .sub(l10n.t("help-report-sends"))
                .search(l10n.t("help-report"))
                .keywords(l10n.keywords("help-kw-report"))
                .enabled(!creating),
            Row::link("setup", l10n.t("help-run-setup"))
                .sub(l10n.t("help-setup-about"))
                .keywords(l10n.keywords("help-kw-setup")),
            PageId::About.link("about", store).sub(l10n.t("help-about-line")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("guide", RowEvent::Tap) => return Action::OpenUserGuide,
            ("setup", RowEvent::Tap) => {
                let (store, waker) = (self.env.store.clone(), self.env.waker.clone());
                let setup = SetupScreen::new(cx.theme, cx.screen, store, waker, false);
                return Action::Push(Box::new(setup.with_open_book(self.env.open_book.clone())));
            }
            ("report", RowEvent::Tap) if self.report.is_none() => self.start_report(),
            _ => {}
        }
        Action::None
    }

    fn has_overlay(&self) -> bool {
        self.sheet.is_some()
    }

    fn asks(&self) -> bool {
        self.sheet.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(sheet) = &mut self.sheet {
            sheet.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, _cx: &mut EventCx) -> Action {
        if self.sheet.as_mut().is_some_and(|sheet| sheet.on_gesture(g)) {
            self.sheet = None;
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let Some(result) = self.report.as_ref().and_then(Building::finished) else { return };
        self.report = None;
        match result {
            Ok(filename) => self.sheet = Some(SavedReport::new(&filename, cx.l10n)),
            Err(e) => {
                log::error!("creating problem report: {e:#}");
                cx.toast_error(cx.l10n.t("report-failed"));
            }
        }
        cx.redraw();
    }

    /// A rebuilt page wouldn't hear of the report, and not show its name.
    fn can_auto_turn(&self) -> bool {
        self.report.is_none()
    }

    /// Scripted screenshots wait for the report.
    fn busy(&self) -> bool {
        self.report.is_some()
    }
}
