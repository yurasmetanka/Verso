//! One catalog: its kind, name, address and login, *Test the connection* and
//! *Remove*. The page reads the catalog from the store each time, so the kind
//! chosen in the panel over it, and an edit from the web app, show at once.

use std::borrow::Cow;
use std::sync::Arc;

use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::opds::client::is_plain_http;
use crate::opds::presets::{PRESETS, complete_address, new_catalog_id, preset_index, preset_name};
use crate::screens::format::sync_address_error;
use crate::screens::settings::input_panel::InputPanel;
use crate::screens::settings::model::{End, Next, Page, Row, RowEvent, RowId, Section};
use crate::screens::settings::overlay::{Answer, Overlay};
use crate::screens::settings::{Env, PageId, SettingsScreen};
use crate::screens::{Action, EventCx};
use crate::store::{Catalog, MAX_CATALOG_FIELD_BYTES, MAX_CATALOG_URL_BYTES, Store};
use crate::sync::parse_address;

use super::connection::{TestError, TestService, TestWorker};
use super::{find, host, name, save, saved_or_say};

/// A scheme alone (`http://`) is where the reader's own address begins, and
/// no address yet.
fn is_scheme_only(url: &str) -> bool {
    url.trim().ends_with("://")
}

/// The field being typed. The password's follows the username's: they are one
/// row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Name,
    Address,
    Username,
    Password,
}

enum Test {
    Asked(u64),
    Answered(Result<(), TestError>),
}

pub(in crate::screens::settings) struct CatalogPage {
    env: Env,
    id: String,
    worker: TestWorker,
    /// The last test, with `Store::catalog_saves` as it was asked: a save
    /// since makes it a test of another catalog.
    test: Option<(u64, Test)>,
    over: Overlay,
    field: Field,
    next: Option<Next>,
}

impl CatalogPage {
    pub(in crate::screens::settings) fn new(env: Env, id: &str) -> Self {
        let service = TestService::new(env.store.wifi());
        Self::with_service(env, id, service)
    }

    pub(super) fn with_service(env: Env, id: &str, service: TestService) -> Self {
        // The simulator's `settings/catalog` has no id: its first catalog.
        let id = match id {
            "" => env.store.catalogs().first().map(|c| c.id.clone()).unwrap_or_default(),
            id => id.to_owned(),
        };
        let worker = TestWorker::new(Arc::new(service), env.waker.clone());
        Self { env, id, worker, test: None, over: Overlay::default(), field: Field::Name, next: None }
    }

    fn catalog(&self) -> Catalog {
        find(&self.env.store, &self.id).unwrap_or_else(|| Catalog { id: self.id.clone(), ..Catalog::default() })
    }

    /// The last test, while it is of the catalog as it is now.
    fn test(&self) -> Option<&Test> {
        let saves = self.env.store.catalog_saves();
        self.test.as_ref().filter(|(asked, _)| *asked == saves).map(|(_, test)| test)
    }

    fn is_testing(&self) -> bool {
        matches!(self.test(), Some(Test::Asked(_)))
    }

    fn save(&self, change: impl FnOnce(&mut Catalog), cx: &mut EventCx) -> bool {
        let mut catalog = self.catalog();
        change(&mut catalog);
        save(&self.env.store, catalog, cx)
    }

    /// Opens `field` with its saved value; a password's opens empty.
    fn edit(&mut self, field: Field, cx: &EventCx) {
        let catalog = self.catalog();
        let preset = &PRESETS[preset_index(&catalog.preset)];
        let t = |key: &str| cx.l10n.t(key);
        let (heading, placeholder, value, limit): (_, Cow<'static, str>, _, _) = match field {
            Field::Name => (t("catalog-name"), t("catalog-name"), catalog.name, MAX_CATALOG_FIELD_BYTES),
            Field::Address => {
                let typed = if catalog.url.is_empty() { preset.pattern.to_owned() } else { catalog.url };
                (t("catalog-address"), preset.placeholder.into(), typed, MAX_CATALOG_URL_BYTES)
            }
            Field::Username => {
                (t("catalog-username"), t("catalog-username"), catalog.username, MAX_CATALOG_FIELD_BYTES)
            }
            Field::Password => {
                let hint = if catalog.password.is_empty() { "catalog-password" } else { "catalog-password-keep" };
                (t("catalog-password"), t(hint), String::new(), MAX_CATALOG_FIELD_BYTES)
            }
        };
        let mut panel = InputPanel::new(cx.theme, cx.screen, &self.env.store, heading, placeholder, cx.l10n);
        if field == Field::Password {
            panel = panel.masked();
        }
        self.field = field;
        self.over.type_in(panel, &value, limit, cx);
    }

    fn has_only_password(&self) -> bool {
        let catalog = self.catalog();
        catalog.username.is_empty() && !catalog.password.is_empty()
    }

    /// Saves what was typed; an address that can't be one stays, with a toast.
    fn save_field(&mut self, typed: String, cx: &mut EventCx) {
        let trimmed = typed.trim().to_owned();
        let saved = match self.field {
            Field::Name => self.save(|c| c.name = trimmed, cx),
            Field::Address if is_scheme_only(&trimmed) => self.save(|c| c.url.clear(), cx),
            Field::Address => match parse_address(&trimmed) {
                Ok(url) => self.save(|c| c.url = complete_address(&c.preset, &url), cx),
                Err(why) => return cx.toast_error(sync_address_error(why, cx.l10n).into_owned()),
            },
            // It never had one: only its password is asked for.
            Field::Username if trimmed.is_empty() && self.has_only_password() => {
                return self.edit(Field::Password, cx);
            }
            // No name: no login.
            Field::Username if trimmed.is_empty() => self.save(
                |c| {
                    c.username.clear();
                    c.password.clear();
                },
                cx,
            ),
            Field::Username => {
                if self.save(|c| c.username = trimmed, cx) {
                    self.edit(Field::Password, cx);
                }
                return;
            }
            // The saved one stays.
            Field::Password if typed.is_empty() => true,
            Field::Password => self.save(|c| c.password = typed, cx),
        };
        if saved {
            self.over.close();
        }
    }

    fn ask_test(&mut self) {
        let saves = self.env.store.catalog_saves();
        self.test = Some((saves, Test::Asked(self.worker.request(self.catalog()))));
    }

    fn ask_remove(&mut self, cx: &EventCx) {
        let name = name(&self.catalog(), cx.l10n);
        let message = cx.l10n.fmt("catalog-remove-message", &[("name", name.into())]);
        self.over.ask_removal(cx.l10n.t("catalog-remove-title"), message, "catalog-remove", cx);
    }

    fn remove(&mut self, cx: &mut EventCx) {
        let removed = self.env.store.update_catalogs(|catalogs| catalogs.retain(|c| c.id != self.id));
        if saved_or_say(removed.map(|_| ()), cx) {
            self.next = Some(Next::Back);
        }
    }
}

impl Page for CatalogPage {
    fn id(&self) -> PageId {
        PageId::Catalogs
    }

    fn screen_name(&self) -> &'static str {
        "Catalog"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::Catalog(self.id.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(PageId::Catalogs.into())
    }

    fn heading(&self, l10n: L10n) -> Cow<'static, str> {
        name(&self.catalog(), l10n).into()
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.env.store.l10n();
        let catalog = self.catalog();
        let or = |value: &str, none: &str| match value.trim() {
            "" => l10n.t(none).into_owned(),
            value => value.to_owned(),
        };
        let host = host(&catalog.url);
        let login = match (catalog.username.as_str(), catalog.password.is_empty()) {
            ("", false) => "••••••••".into(),
            (name, _) => or(name, "catalog-login-none"),
        };
        let test = Row::link("test", l10n.t("catalog-test-connection"))
            .end(End::Nothing)
            .enabled(host.is_some() && !self.is_testing())
            .keywords(l10n.keywords("catalog-kw-test"));
        let test = match self.test() {
            None => test,
            Some(Test::Asked(_)) => test.value(l10n.t("catalog-test-checking")),
            Some(Test::Answered(Ok(()))) => test.value(l10n.t("catalog-test-works")),
            Some(Test::Answered(Err(why))) => test.sub(why.message(l10n)),
        };
        let mut rows = vec![
            Row::link("kind", l10n.t("catalog-kind"))
                .value(preset_name(&catalog.preset, l10n))
                .keywords(l10n.keywords("catalog-kw-preset")),
            Row::link("name", l10n.t("catalog-name"))
                .value(or(&catalog.name, "catalog-not-set"))
                .keywords(l10n.keywords("catalog-kw-name")),
            Row::link("address", l10n.t("catalog-address"))
                .value(or(host.unwrap_or_default(), "catalog-not-set"))
                .keywords(l10n.keywords("catalog-kw-address")),
            Row::link("login", l10n.t("catalog-name-and-password"))
                .value(login)
                .keywords(l10n.keywords("catalog-kw-login")),
            test,
            Row::link("remove", l10n.t("catalog-remove"))
                .end(End::Icon(Icon::Trash))
                .keywords(l10n.keywords("catalog-kw-remove")),
        ];
        if is_plain_http(catalog.url.trim()) && !catalog.password.is_empty() {
            rows.push(Row::text("not_encrypted", l10n.t("catalog-not-encrypted")));
        }
        vec![Section::new(rows)]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, id: RowId, _event: RowEvent, cx: &mut EventCx) -> Action {
        match id {
            "kind" => {
                let panel = KindPanel::new(self.env.clone(), Some(self.id.clone()));
                self.next = Some(Next::Panel(Box::new(panel)));
            }
            "name" => self.edit(Field::Name, cx),
            "address" => self.edit(Field::Address, cx),
            "login" => self.edit(Field::Username, cx),
            "test" => self.ask_test(),
            "remove" => self.ask_remove(cx),
            _ => {}
        }
        Action::None
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        match answer {
            Answer::Typed(typed) => self.save_field(typed, cx),
            Answer::Yes => self.remove(cx),
            Answer::No => {}
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let Some((id, result)) = self.worker.receive() else { return };
        if let Some((_, test @ Test::Asked(_))) = &mut self.test
            && matches!(test, Test::Asked(asked) if *asked == id)
        {
            *test = Test::Answered(result);
            cx.redraw();
        }
    }

    fn busy(&self) -> bool {
        self.is_testing()
    }

    /// One with nothing typed for it goes: a new one, or one emptied again.
    fn on_leave(&mut self) {
        let store = &self.env.store;
        let is_blank = |catalog: &Catalog| catalog.id == self.id && catalog.is_blank();
        if store.catalogs().iter().any(is_blank)
            && let Err(e) = store.update_catalogs(|catalogs| catalogs.retain(|catalog| !is_blank(catalog)))
        {
            log::error!("dropping a catalog nothing was typed for: {e:#}");
        }
    }

    /// A test on its way holds the turn: its answer would have nowhere to go.
    fn can_auto_turn(&self) -> bool {
        !self.over.is_open() && !self.is_testing()
    }
}

/// The kinds of catalog, each with its address or how one looks: of `id`, over
/// its page, or of a new catalog, which opens once its kind is chosen.
pub(in crate::screens::settings) struct KindPanel {
    env: Env,
    id: Option<String>,
    next: Option<Next>,
}

impl KindPanel {
    pub(in crate::screens::settings) fn new(env: Env, id: Option<String>) -> Self {
        Self { env, id, next: None }
    }

    /// Saves the kind, with its address where the reader has typed none.
    fn choose(&mut self, kind: usize, cx: &mut EventCx) {
        let store = &self.env.store;
        let id = self.id.clone().unwrap_or_else(new_catalog_id);
        let mut catalog = find(store, &id).unwrap_or_else(|| Catalog { id: id.clone(), ..Catalog::default() });
        catalog.preset = PRESETS[kind].key.to_owned();
        if catalog.url.is_empty() || PRESETS.iter().any(|preset| preset.pattern == catalog.url) {
            let address = PRESETS[kind].pattern;
            catalog.url = if is_scheme_only(address) { String::new() } else { address.to_owned() };
        }
        catalog.url = complete_address(&catalog.preset, &catalog.url);
        if save(store, catalog, cx) && self.id.is_none() {
            self.next = Some(Next::Page(Box::new(CatalogPage::new(self.env.clone(), &id))));
        }
    }

    fn current(&self, store: &Store) -> Option<usize> {
        find(store, self.id.as_deref()?).map(|catalog| preset_index(&catalog.preset))
    }
}

impl Page for KindPanel {
    fn id(&self) -> PageId {
        PageId::Catalogs
    }

    fn screen_name(&self) -> &'static str {
        "Catalog kind"
    }

    fn relayout_screen(&self) -> SettingsScreen {
        SettingsScreen::CatalogKind(self.id.clone())
    }

    fn up(&self) -> Option<SettingsScreen> {
        Some(self.id.clone().map_or(PageId::Catalogs.into(), SettingsScreen::Catalog))
    }

    fn panel_title(&self, l10n: L10n) -> Option<Cow<'static, str>> {
        Some(l10n.t("catalog-kind"))
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let kinds = PRESETS.iter().map(|preset| preset_name(preset.key, store.l10n()));
        vec![Section::new(vec![Row::choice("kinds", "", kinds, self.current(store)).columns(1)])]
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn on_row(&mut self, _id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let RowEvent::Choose(kind) = event {
            self.choose(kind, cx);
        }
        Action::None
    }
}
