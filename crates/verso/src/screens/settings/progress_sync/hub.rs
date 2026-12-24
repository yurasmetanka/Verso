//! Settings → Reading → Progress sync: every way a book's place comes from
//! somewhere else, each a switch: on a Kindle, sync with Amazon's own reader
//! (`amazon_place`); the check for KOReader's newer position; and sync with a
//! server, with the link to its settings, which opens while it's on.
use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::Settings;

use super::super::model::{Page, Row, RowEvent, RowId, Section};
use super::super::{Env, PageId, join, save};
use super::preset_name;

/// The Progress sync row's value: what is on, as "BookOrbit · Amazon ·
/// KOReader", or "Off".
pub(in crate::screens::settings) fn summary(s: &Settings, l10n: L10n) -> String {
    let amazon = s.amazon_progress && crate::library::amazon::is_store();
    let on = join(&[
        s.progress_sync.on.then(|| preset_name(&s.progress_sync, l10n).into_owned()),
        amazon.then(|| "Amazon".to_owned()),
        s.koreader_progress.then(|| "KOReader".to_owned()),
    ]);
    if on.is_empty() { l10n.t("switch-off").into_owned() } else { on }
}

pub(in crate::screens::settings) struct ProgressSyncPage {
    env: Env,
}

impl ProgressSyncPage {
    pub(in crate::screens::settings) fn new(env: Env) -> Self {
        Self { env }
    }
}

impl Page for ProgressSyncPage {
    fn id(&self) -> PageId {
        PageId::ProgressSync
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let s = store.settings();
        let l10n = store.l10n();
        let on = s.progress_sync.on;
        let sync = Row::switch("sync", l10n.t("sync-server-label"), on)
            .keywords(l10n.keywords("sync-kw-sync"))
            .note(l10n.t("sync-off-note"));
        let mut server =
            Row::link("server_settings", PageId::ServerSettings.title(l10n)).enabled(on).opens(PageId::ServerSettings);
        if on {
            server = server.value(PageId::ServerSettings.summary(store));
        }
        let amazon = crate::library::amazon::is_store().then(|| {
            Row::switch("amazon", l10n.t("sync-amazon"), s.amazon_progress)
                .keywords(l10n.keywords("sync-kw-amazon"))
                .note(l10n.t("sync-amazon-note"))
        });
        let koreader = Row::switch("koreader", l10n.t("reading-koreader"), s.koreader_progress)
            .note(l10n.t("reading-koreader-note"))
            .keywords(l10n.keywords("reading-kw-koreader"));
        // The server last, so its settings don't come between the switches.
        vec![Section::new(amazon.into_iter().chain([koreader]).collect()), Section::new(vec![sync, server])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.env.store;
        match (id, event) {
            // Off keeps the server's settings for turning it on again.
            ("sync", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-progress-sync", |s| s.progress_sync.on = on);
            }
            ("server_settings", RowEvent::Tap) => {
                return Action::Push(PageId::ServerSettings.open(cx.theme, cx.screen, &self.env));
            }
            ("amazon", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-amazon", |s| s.amazon_progress = on);
            }
            ("koreader", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-koreader", |s| s.koreader_progress = on);
            }
            _ => {}
        }
        Action::None
    }
}
