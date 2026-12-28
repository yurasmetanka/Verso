//! Pages of plain reading over General → Updates: what's new, one heading per
//! version, the newest first; the same for the version that can be installed
//! (*All changes*); and the log of a start that failed. Each fills the frame,
//! whose title has page buttons where the text needs them.
use std::borrow::Cow;

use verso_update::Version;

use crate::geom::Rect;
use crate::gfx::{StyledBlock, TextRenderer};
use crate::i18n::L10n;
use crate::screens::paged_text::PagedText;
use crate::screens::release_notes::NotesLook;
use crate::screens::{Action, EventCx};
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use crate::update::{rollback_details, whats_new};

use super::model::{Fill, Page, RowEvent, RowId, Section};
use super::{Env, PageId, SettingsScreen};

/// Over the first line.
const TOP_MM: f32 = 1.2;

/// What one shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Subject {
    /// The notes this build has of these versions, the newest first.
    WhatsNew(Vec<Version>),
    /// Those of the version that can be installed.
    AllChanges,
    /// The log of the start after which the launcher went back.
    RollbackLog,
}

pub(super) struct NotesPage {
    subject: Subject,
    text: PagedText,
}

impl NotesPage {
    pub fn new(subject: Subject, env: &Env, t: &Theme) -> Self {
        let l10n = env.store.l10n();
        let look = NotesLook::page(t);
        let versions = |notes: &[(Version, Cow<str>)]| -> Vec<StyledBlock> {
            notes.iter().flat_map(|(version, notes)| look.version(version, notes, l10n)).collect()
        };
        let blocks = match &subject {
            Subject::WhatsNew(shown) => {
                let notes = shown.iter().map(|v| (v.clone(), whats_new::notes_for(v).unwrap_or_default().into()));
                versions(&notes.collect::<Vec<_>>())
            }
            Subject::AllChanges => {
                let status = env.store.updates().status();
                let offer = status.update().map(|(offer, _)| (offer.version.clone(), offer.notes.clone().into()));
                versions(offer.as_slice())
            }
            Subject::RollbackLog => {
                let log = env.store.updates().rollback().map(|back| back.log).unwrap_or_default();
                look.lines(&rollback_details(&log, usize::MAX))
            }
        };
        Self { subject, text: PagedText::new(blocks, "notes page").with_pager_elsewhere() }
    }
}

impl Page for NotesPage {
    /// It stands for the page it is read from.
    fn id(&self) -> PageId {
        PageId::Updates
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        l10n.t(match self.subject {
            Subject::WhatsNew(_) | Subject::AllChanges => "updates-whats-new",
            Subject::RollbackLog => "common-details",
        })
    }

    fn screen_name(&self) -> &'static str {
        match self.subject {
            Subject::WhatsNew(_) => "What's new",
            Subject::AllChanges => "All changes",
            Subject::RollbackLog => "Rollback log",
        }
    }

    fn relayout_screen(&self) -> SettingsScreen {
        match &self.subject {
            Subject::WhatsNew(versions) => SettingsScreen::WhatsNew(versions.clone()),
            Subject::AllChanges => SettingsScreen::AllChanges,
            Subject::RollbackLog => SettingsScreen::RollbackLog,
        }
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(PageId::Updates.into())
    }

    fn sections(&self) -> Vec<Section> {
        Vec::new()
    }

    fn fill(&self) -> Option<Fill> {
        Some(Fill::BelowTitle)
    }

    fn place_fill(&mut self, _screen: Rect, area: Rect, t: &Theme) {
        let top = t.mm(TOP_MM);
        self.text.place(Rect { y: area.y + top, h: area.h - top, ..area }.inset_xy(t.sizes.margin_page, 0), t);
    }

    fn lay_out_fill(&mut self, text: &mut TextRenderer) {
        self.text.lay_out(text);
    }

    fn parts(&self) -> (usize, usize) {
        (self.text.pager.page, self.text.pager.pages)
    }

    fn show_part(&mut self, part: usize, _cx: &mut EventCx) {
        self.text.pager.set(part, self.text.pager.pages);
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        self.text.draw(cx);
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }
}
