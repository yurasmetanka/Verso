//! Word forms: what finds a word's base form when a dictionary has no entry
//! for it, language by language. A tap tells where the forms are from, or
//! offers the pack that isn't installed.

use crate::dictionary::sets::DEFAULT;
use crate::dictionary::{WordFormsSource, WordFormsStatus};
use crate::i18n::L10n;
use crate::screens::downloads::ModuleSheet;
use crate::screens::format::{file_size, language_label, language_name};
use crate::screens::settings::model::{Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use crate::screens::settings::{Env, PageId};
use crate::screens::update::UpdateScreen;
use crate::screens::{Action, EventCx};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;

use super::details::{About, DetailsPage};
use super::shelf::{Shared, Shelf};
use super::{PROBLEMS, problem_row, problems_page};

const FORMS: &str = "forms";

/// The row of a language.
pub(super) fn row_of(language: &str) -> RowId {
    row_for(FORMS, language)
}

/// The languages with word forms, and what waits for the reader, if anything.
pub(super) fn summary(shelf: &Shelf, l10n: L10n) -> (String, Option<String>) {
    let mut active = Vec::new();
    let mut problems = 0;
    for forms in &shelf.word_forms {
        match forms.source {
            WordFormsSource::BuiltIn | WordFormsSource::Pack(_) | WordFormsSource::Hunspell { .. } => {
                let name = if active.is_empty() { language_label } else { language_name };
                active.push(name(&forms.language, l10n));
            }
            WordFormsSource::Unsupported { .. } | WordFormsSource::Error(_) => problems += 1,
            WordFormsSource::NotInstalled => {}
        }
    }
    let offered = shelf.offer.is_some().then(|| l10n.t("dicts-wordforms-russian-available").into_owned());
    let broken = (problems > 0).then(|| l10n.count("dicts-wordforms-need-attention", problems));
    let more: Vec<_> = offered.into_iter().chain(broken).collect();
    let none = active.is_empty() && shelf.loaded;
    let active = if none {
        l10n.t("dicts-wordforms-none").into_owned()
    } else {
        crate::screens::format::comma_list(active.into_iter().map(Into::into), l10n)
    };
    (active, (!more.is_empty()).then(|| more.join(" · ")))
}

pub(in crate::screens::settings) struct FormsPage {
    env: Env,
    shelf: Shared,
    next: Option<Next>,
    /// Asks before installing the offered pack.
    install: Option<ModuleSheet>,
}

impl FormsPage {
    pub(in crate::screens::settings) fn new(env: Env, opened: bool) -> Self {
        Self { shelf: Shelf::new(env.clone(), DEFAULT, opened), env, next: None, install: None }
    }

    #[cfg(test)]
    pub(super) fn wait(&self) {
        self.shelf.borrow_mut().wait();
    }

    #[cfg(test)]
    pub(super) fn offer(&self, module: verso_update::check::Module) {
        self.shelf.borrow_mut().offer = Some(module);
    }

    #[cfg(test)]
    pub(super) fn summary(&self, l10n: L10n) -> (String, Option<String>) {
        summary(&self.shelf.borrow(), l10n)
    }

    /// Whether a language's row is the pack that Downloads can install.
    fn is_offered(shelf: &Shelf, forms: &WordFormsStatus) -> bool {
        shelf.offer.is_some() && forms.language == "ru" && forms.source == WordFormsSource::NotInstalled
    }
}

impl Page for FormsPage {
    fn id(&self) -> PageId {
        PageId::WordForms
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let shelf = self.shelf.borrow();
        let mut rows: Vec<Row> = problem_row(&shelf, l10n).into_iter().collect();
        rows.extend(shelf.word_forms.iter().map(|forms| {
            let row = Row::link(row_of(&forms.language), language_label(&forms.language, l10n));
            if let Some(module) = shelf.offer.as_ref().filter(|_| Self::is_offered(&shelf, forms)) {
                let size = file_size(module.download, l10n);
                return row.sub(l10n.fmt("dicts-wordforms-offer-sub", &[("size", size.into())]));
            }
            row.sub(match &forms.source {
                WordFormsSource::NotInstalled => l10n.t("dicts-not-installed").into_owned(),
                WordFormsSource::BuiltIn => l10n.t("dicts-built-in").into_owned(),
                WordFormsSource::Pack(source) => source.clone(),
                WordFormsSource::Hunspell { name, .. } => format!("Hunspell {name}"),
                WordFormsSource::Unsupported { encoding, .. } => {
                    l10n.fmt("dicts-wordforms-unsupported-sub", &[("encoding", encoding.as_str().into())])
                }
                WordFormsSource::Error(_) => l10n.t("dicts-unreadable-tap").into_owned(),
            })
        }));
        let note = if shelf.loaded { "dicts-wordforms-note" } else { "dicts-note-checking" };
        rows.push(Row::text("note", l10n.t(note)));
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        let shelf = self.shelf.borrow();
        if id == PROBLEMS {
            self.next = Some(problems_page(&self.env, &self.shelf, PageId::WordForms));
        }
        let Some(language) = row_key(id, FORMS) else { return Action::None };
        let Some(forms) = shelf.word_forms.iter().find(|forms| forms.language == language) else {
            return Action::None;
        };
        if let Some(module) = shelf.offer.clone().filter(|_| Self::is_offered(&shelf, forms)) {
            self.install = Some(ModuleSheet::new(module, false, None, cx.l10n));
            return Action::None;
        }
        let about = About::WordForms(language.to_owned());
        let page = DetailsPage::new(self.env.clone(), self.shelf.clone(), about);
        self.next = Some(Next::Page(Box::new(page)));
        Action::None
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn has_overlay(&self) -> bool {
        self.install.is_some()
    }

    fn asks(&self) -> bool {
        self.install.is_some()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        if let Some(sheet) = &mut self.install {
            sheet.draw(cx);
        }
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let Some(sheet) = &mut self.install else { return Action::None };
        match sheet.on_gesture(g) {
            Some(true) => {
                let job = sheet.job();
                self.install = None;
                let (updates, waker) = (self.env.store.updates(), self.env.waker.clone());
                Action::Push(Box::new(UpdateScreen::new(updates, waker, job, cx)))
            }
            Some(false) => {
                self.install = None;
                Action::None
            }
            None => Action::None,
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.shelf.borrow_mut().on_background(cx);
    }

    fn on_return(&mut self, _cx: &mut EventCx) {
        self.shelf.borrow_mut().catalog(false);
    }

    fn busy(&self) -> bool {
        self.shelf.borrow().is_pending()
    }
}
