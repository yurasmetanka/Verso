//! Catalogs, behind Library: the user's OPDS catalogs with their hosts, Add a
//! catalog (it starts with its kind), and where downloaded books go. A tap
//! opens one (`one::CatalogPage`), its kind is a panel (`one::KindPanel`), the
//! test of its address is `connection`, and the folder list is `folder`.
//!
//! Everything saves through `Store::update_catalogs` / `update_settings`, so
//! the web app's edits and these share one file, and the pages read what they
//! show from it.

mod connection;
mod folder;
mod one;
#[cfg(test)]
mod tests;

pub(super) use folder::{CatalogFolderScreen, calibre_folder_summary, catalog_folder_summary};
pub(super) use one::{CatalogPage, KindPanel};

use crate::i18n::L10n;
use crate::opds::presets::preset_name;
use crate::screens::{Action, EventCx};
use crate::store::{Catalog, MAX_CATALOGS, Store};
use crate::ui::widgets::ButtonKind;

use super::model::{Next, Page, Row, RowEvent, RowId, Section, row_for, row_key};
use super::{Env, PageId};

const CATALOG: &str = "catalog";

/// The Catalogs row's value on the Library page.
pub(super) fn catalogs_summary(store: &Store) -> String {
    let l10n = store.l10n();
    match store.catalogs().len() {
        0 => l10n.t("catalog-none").into_owned(),
        1 => l10n.t("catalog-count-one").into_owned(),
        count => l10n.count("catalog-count", count),
    }
}

/// The server in an address, as the rows show it: "standardebooks.org",
/// "192.168.1.20:8083". Never the rest, where a Kavita address has its key, or
/// a login typed into it. None where no server is named yet.
fn host(url: &str) -> Option<&str> {
    let url = url.trim();
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let server = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let server = server.rsplit('@').next().unwrap_or_default();
    Some(server.strip_prefix("www.").unwrap_or(server)).filter(|host| !host.is_empty())
}

/// A catalog's name; one without a name is called after its kind, or its
/// server.
fn name(catalog: &Catalog, l10n: L10n) -> String {
    match (catalog.name.trim(), host(&catalog.url)) {
        ("", Some(host)) if catalog.preset.is_empty() => host.to_owned(),
        ("", _) => preset_name(&catalog.preset, l10n),
        (name, _) => name.to_owned(),
    }
}

fn find(store: &Store, id: &str) -> Option<Catalog> {
    store.catalogs().into_iter().find(|c| c.id == id)
}

/// Adds or replaces a catalog in one write. A failure is logged (never quoting
/// a field, which can be a password) and shown.
fn save(store: &Store, catalog: Catalog, cx: &mut EventCx) -> bool {
    let saved = store.update_catalogs(|catalogs| match catalogs.iter_mut().find(|c| c.id == catalog.id) {
        Some(existing) => *existing = catalog,
        None => catalogs.push(catalog),
    });
    saved_or_say(saved.map(|_| ()), cx)
}

fn saved_or_say(saved: anyhow::Result<()>, cx: &mut EventCx) -> bool {
    if let Err(e) = &saved {
        log::error!("saving the catalogs: {e:#}");
        cx.toast_error(cx.l10n.t("catalog-save-failed"));
    }
    saved.is_ok()
}

pub(super) struct CatalogsPage {
    env: Env,
    next: Option<Next>,
}

impl CatalogsPage {
    pub(super) fn new(env: Env) -> Self {
        Self { env, next: None }
    }
}

impl Page for CatalogsPage {
    fn id(&self) -> PageId {
        PageId::Catalogs
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        let catalogs = store.catalogs();
        let mut rows: Vec<Row> = catalogs
            .iter()
            .map(|catalog| {
                let host = host(&catalog.url).map_or_else(|| l10n.t("catalog-no-address"), Into::into);
                Row::link(row_for(CATALOG, &catalog.id), name(catalog, l10n))
                    .sub(host)
                    .keywords(l10n.keywords("catalog-kw-open"))
            })
            .collect();
        rows.push(
            Row::button("add", l10n.t("catalog-add"), ButtonKind::Secondary)
                .enabled(catalogs.len() < MAX_CATALOGS)
                .keywords(l10n.keywords("catalog-kw-add")),
        );
        if catalogs.is_empty() {
            rows.push(Row::text("empty", l10n.t("catalog-empty-note")));
        }
        let save_to = Row::link("save_to", l10n.t("catalog-save-to"))
            .value(catalog_folder_summary(store))
            .keywords(l10n.keywords("catalog-kw-save-to"))
            .opens(PageId::CatalogFolder);
        vec![Section::new(rows), Section::new(vec![save_to])]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        if let Some(catalog) = row_key(id, CATALOG) {
            self.next = Some(Next::Page(Box::new(CatalogPage::new(self.env.clone(), catalog))));
        } else if id == "add" {
            self.next = Some(Next::Panel(Box::new(KindPanel::new(self.env.clone(), None))));
        }
        Action::None
    }
}
