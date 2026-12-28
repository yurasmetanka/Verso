//! What a sleeping Kindle shows, set on the Screen tab under "When it sleeps":
//! the rows Show, Cover, Line under the cover (`line`) and Pictures, each with
//! its panel. Show picks the
//! book's cover, the pictures of the sleep folder, or the cover while a book is
//! open; Cover and Pictures say how each looks. A row is gray while nothing it
//! sets can show; Pictures opens even then, as its panel says how many
//! pictures there are and where to put more. "Always the same one" opens the
//! pictures to choose from (`grid`).
use std::borrow::Cow;
use std::sync::Arc;

use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::library::sleep;
use crate::screens::{Action, EventCx};
use crate::store::{Settings, SleepBackground, SleepFit, SleepOrder, SleepShow, Store};

use super::model::{Next, Page, Row, RowEvent, RowId, Section};
use super::panel::SLEEP_MM;
use super::{Env, PageId, listed, save};

mod grid;
mod line;
pub(super) use grid::SleepPicturePage;
pub(super) use line::{SleepLinePage, line_summary};

const SHOWS: [(SleepShow, &str); 3] = [
    (SleepShow::BookCover, "sleep-show-book-cover"),
    (SleepShow::Pictures, "sleep-show-pictures"),
    (SleepShow::CoverWhileReading, "sleep-show-cover-else-pictures"),
];
const COVER_FITS: [(SleepFit, &str); 2] = [(SleepFit::Fit, "sleep-size-whole"), (SleepFit::Fill, "sleep-fit-fill")];
const COVER_SIDES: [(SleepBackground, &str); 2] =
    [(SleepBackground::Black, "sleep-sides-black"), (SleepBackground::White, "sleep-sides-white")];
/// Without the one picture, which has a tile of its own.
const ORDERS: [(SleepOrder, &str); 2] =
    [(SleepOrder::Shuffle, "sleep-order-shuffled"), (SleepOrder::InOrder, "sleep-order-in-order")];
const FITS: [(SleepFit, &str); 2] = [(SleepFit::Fill, "sleep-fit-fill"), (SleepFit::Fit, "sleep-size-whole")];
const BACKGROUNDS: [(SleepBackground, &str); 3] = [
    (SleepBackground::White, "sleep-bg-white"),
    (SleepBackground::Black, "sleep-bg-black"),
    (SleepBackground::Transparent, "sleep-bg-page"),
];

/// The name `value` has among `choices`.
fn name_of<T: PartialEq>(choices: &[(T, &'static str)], value: T, l10n: L10n) -> Option<Cow<'static, str>> {
    choices.iter().find(|(choice, _)| *choice == value).map(|(_, key)| l10n.t(key))
}

/// A choice between `choices`.
fn choice<T: PartialEq + Copy>(id: RowId, choices: &[(T, &'static str)], value: T, l10n: L10n) -> Row {
    let selected = choices.iter().position(|(choice, _)| *choice == value);
    Row::choice(id, "", choices.iter().map(|(_, key)| l10n.t(key)), selected)
}

/// The library worker's latest pass over the sleep folder. Nothing before the
/// first one.
fn ready_pictures(store: &Store) -> Arc<sleep::Pictures> {
    store.running_library_worker().map(|worker| worker.sleep_pictures()).unwrap_or_default()
}

/// The value of the row Show.
pub(super) fn show_summary(s: &Settings, l10n: L10n) -> String {
    name_of(&SHOWS, s.sleep_show, l10n).unwrap_or_default().into_owned()
}

/// "Whole, black sides"; a cover that fills the screen has none.
pub(super) fn cover_summary(s: &Settings, l10n: L10n) -> String {
    let whole = s.sleep_cover_fit == SleepFit::Fit;
    let sides = match s.sleep_cover_background {
        SleepBackground::White => "sleep-summary-sides-white",
        _ => "sleep-summary-sides-black",
    };
    listed([
        name_of(&COVER_FITS, s.sleep_cover_fit, l10n).map(Cow::into_owned),
        whole.then(|| l10n.t(sides).into_owned()),
    ])
}

/// The order, or the name of the one picture. A name no picture has now stays
/// as it is, as a hint of what to fix.
pub(super) fn pictures_summary(s: &Settings, l10n: L10n) -> String {
    match (&s.sleep_picture, name_of(&ORDERS, s.sleep_order, l10n)) {
        (_, Some(order)) => order.into_owned(),
        (Some(name), None) => crate::gfx::isolate_bidi(name).into_owned(),
        (None, None) => l10n.t("sleep-always-one").into_owned(),
    }
}

/// A cover can show: always, in a book, or in place of a picture there isn't,
/// as with the one chosen gone.
fn shows_cover(s: &Settings, pictures: &sleep::Pictures) -> bool {
    let chosen = |ready: &sleep::Ready| Some(&ready.name) == s.sleep_picture.as_ref();
    s.sleep_show != SleepShow::Pictures
        || pictures.ready.is_empty()
        || (s.sleep_order == SleepOrder::Selected && !pictures.ready.iter().any(chosen))
}

fn shows_pictures(s: &Settings) -> bool {
    s.sleep_show != SleepShow::BookCover
}

/// The section of the Screen tab.
pub(super) fn section(store: &Store) -> Section {
    let s = store.settings();
    Section::labelled(
        store.l10n().t("sleep-heading"),
        vec![
            PageId::SleepShow.link("sleep_show", store),
            PageId::SleepCover.link("sleep_cover", store).enabled(shows_cover(&s, &ready_pictures(store))),
            PageId::SleepLine.link("sleep_line", store).enabled(shows_cover(&s, &ready_pictures(store))),
            PageId::SleepPictures.link("sleep_pictures", store).dim(!shows_pictures(&s)),
        ],
    )
}

/// How many pictures are ready and skipped, where they go, and that those in
/// subfolders aren't used when there are any. While they aren't `used` nobody
/// looks in the folder, so none ready doesn't mean there are none.
fn pictures_note(pictures: &sleep::Pictures, used: bool, l10n: L10n) -> String {
    let (ready, skipped) = (pictures.ready.len(), pictures.skipped);
    if !used && ready == 0 {
        return l10n.t("sleep-pictures-where").into_owned();
    }
    let note = if skipped == 0 {
        l10n.fmt("sleep-pictures-count", &[("ready", ready.into())])
    } else {
        l10n.fmt("sleep-pictures-count-skipped", &[("ready", ready.into()), ("skipped", skipped.into())])
    };
    if pictures.subfolders == 0 { note } else { format!("{note} {}", l10n.t("sleep-subfolders-note")) }
}

/// Saves `change` and has the library worker prepare what shows now: the cover,
/// or the pictures.
fn save_sleep(store: &Store, cx: &mut EventCx, cover: bool, change: impl FnOnce(&mut Settings)) {
    if save(store, cx, "settings-what-sleep-screen", change)
        && let Some(worker) = store.running_library_worker()
    {
        if cover {
            worker.prepare_last_sleep_cover();
        } else {
            worker.prepare_sleep_pictures();
        }
    }
}

pub(super) struct SleepShowPage {
    store: Store,
}

impl SleepShowPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for SleepShowPage {
    fn id(&self) -> PageId {
        PageId::SleepShow
    }

    fn panel_mm(&self) -> f32 {
        SLEEP_MM
    }

    fn sections(&self) -> Vec<Section> {
        let (s, l10n) = (self.store.settings(), self.store.l10n());
        vec![Section::new(vec![
            choice("show", &SHOWS, s.sleep_show, l10n)
                .columns(1)
                .search(l10n.t("sleep-show-search"))
                .keywords(l10n.keywords("sleep-kw-show")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("show", RowEvent::Choose(i)) = (id, event) {
            save_sleep(&self.store, cx, false, |s| s.sleep_show = SHOWS[i].0);
        }
        Action::None
    }
}

pub(super) struct SleepCoverPage {
    store: Store,
}

impl SleepCoverPage {
    pub(super) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for SleepCoverPage {
    fn id(&self) -> PageId {
        PageId::SleepCover
    }

    fn panel_mm(&self) -> f32 {
        SLEEP_MM
    }

    fn sections(&self) -> Vec<Section> {
        let (s, l10n) = (self.store.settings(), self.store.l10n());
        vec![Section::new(vec![
            choice("cover_fit", &COVER_FITS, s.sleep_cover_fit, l10n)
                .search(l10n.t("sleep-cover-fill-search"))
                .keywords(l10n.keywords("sleep-kw-cover-fill")),
            choice("cover_sides", &COVER_SIDES, s.sleep_cover_background, l10n)
                .search(l10n.t("sleep-cover-background-search"))
                .keywords(l10n.keywords("sleep-kw-cover-background")),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("cover_fit", RowEvent::Choose(i)) => {
                save_sleep(&self.store, cx, true, |s| s.sleep_cover_fit = COVER_FITS[i].0);
            }
            ("cover_sides", RowEvent::Choose(i)) => {
                save_sleep(&self.store, cx, true, |s| s.sleep_cover_background = COVER_SIDES[i].0);
            }
            _ => {}
        }
        Action::None
    }
}

pub(super) struct SleepPicturesPage {
    env: Env,
    /// The library worker's latest pass, for the note's counts.
    pictures: Arc<sleep::Pictures>,
    next: Option<Next>,
}

impl SleepPicturesPage {
    pub(super) fn new(env: Env) -> Self {
        let pictures = ready_pictures(&env.store);
        Self { env, pictures, next: None }
    }
}

impl Page for SleepPicturesPage {
    fn id(&self) -> PageId {
        PageId::SleepPictures
    }

    fn panel_mm(&self) -> f32 {
        SLEEP_MM
    }

    fn sections(&self) -> Vec<Section> {
        let (s, l10n) = (self.env.store.settings(), self.env.store.l10n());
        let used = shows_pictures(&s);
        vec![
            Section::labelled(
                l10n.t("sleep-order-label"),
                vec![
                    choice("order", &ORDERS, s.sleep_order, l10n)
                        .search(l10n.t("sleep-order-search"))
                        .keywords(l10n.keywords("sleep-kw-order"))
                        .enabled(used),
                    Row::link("picture", l10n.t("sleep-always-one"))
                        .icon(Icon::Pin)
                        .chosen(s.sleep_order == SleepOrder::Selected)
                        .keywords(l10n.keywords("settings-kw-sleep-picture"))
                        .enabled(used),
                ],
            ),
            Section::labelled(
                l10n.t("sleep-size-label"),
                vec![
                    choice("fit", &FITS, s.sleep_fit, l10n)
                        .search(l10n.t("sleep-fit-search"))
                        .keywords(l10n.keywords("sleep-kw-fit"))
                        .enabled(used),
                ],
            ),
            Section::labelled(
                l10n.t("sleep-behind-label"),
                vec![
                    choice("background", &BACKGROUNDS, s.sleep_background, l10n)
                        .search(l10n.t("sleep-background-search"))
                        .keywords(l10n.keywords("sleep-kw-background"))
                        .enabled(used),
                    Row::text("count", pictures_note(&self.pictures, used, l10n)),
                ],
            ),
        ]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            ("order", RowEvent::Choose(i)) => save_sleep(store, cx, false, |s| s.sleep_order = ORDERS[i].0),
            ("fit", RowEvent::Choose(i)) => save_sleep(store, cx, false, |s| s.sleep_fit = FITS[i].0),
            ("background", RowEvent::Choose(i)) => {
                save_sleep(store, cx, false, |s| s.sleep_background = BACKGROUNDS[i].0);
            }
            // The one chosen before is it again at once; with none, it is the
            // one the reader chooses now.
            ("picture", RowEvent::Tap) => {
                let s = store.settings();
                if s.sleep_picture.is_some() && s.sleep_order != SleepOrder::Selected {
                    save_sleep(store, cx, false, |s| s.sleep_order = SleepOrder::Selected);
                }
                self.next = Some(Next::Page(Box::new(SleepPicturePage::new(self.env.clone()))));
            }
            _ => {}
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let pictures = ready_pictures(&self.env.store);
        if !Arc::ptr_eq(&pictures, &self.pictures) {
            self.pictures = pictures;
            cx.redraw();
        }
    }
}

#[cfg(test)]
mod tests;
