//! Sync → Phone and other e-readers: one page for everything about the server
//! books sync with. The server, its address and the login, with a test; then
//! when places go both ways, what goes with them and how books are found, each
//! in a panel (`panels`); and *Sync now* with the last result beside it. Off,
//! in the Server panel, grays the rest and keeps it.
//!
//! The address, the name and the password are typed right above the keys, the
//! password after the name. Verso saves only the MD5 hash that kosync uses as
//! the key. Readest has no address and signs in with a code: its rows are the
//! account, signing in (`sign_in_panel`, a panel with a QR code) and out, and
//! *Sign out anyway* after a failed sign-out.
//!
//! The test and *Sync now* run on `verso-sync`; the page sends the job and
//! picks up the answer in `on_background`. A test's result shows only while the
//! server and the login are the ones it tested. Reading the last result never
//! starts the service.
use std::cell::Cell;
use std::time::Instant;

#[cfg(test)]
use crate::geom::Rect;
use crate::i18n::L10n;
use crate::screens::format;
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::sync::service::{Ask, Asker, SignInStep, Status};
use crate::sync::{Config, Login, Preset, SyncError, parse_address, password_key};
use crate::ui::gesture::Gesture;
use crate::ui::widget::DrawCx;
use crate::ui::widgets::SearchField;

use super::model::{End, Page, Row, RowEvent, RowId, Section};
use super::typing::Typing;
use super::{Env, PageId, ago, relabel_due, save};

mod panels;
mod sign_in_panel;
pub(super) use panels::{
    MatchPage, SendPage, ServerPage, WhenPage, match_summary, send_summary, server_value, when_summary,
};
use sign_in_panel::{PanelEvent as SignInEvent, SignInPanel};

/// The most an address, and a name or a password, can be long.
const ADDRESS_MOST: usize = 512;
const LOGIN_MOST: usize = 256;
/// For a password that is saved: there is nothing else to show.
const DOTS: &str = "••••••••";

fn index<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|v| v == value).unwrap_or(0)
}

/// When a sync ended, and how.
type Synced = (u64, Result<(), SyncError>);

/// The outcome of the last sync (`last`), beside *Sync now*.
/// Another login's or server's result isn't shown: it says nothing about this one.
fn status_note(status: Option<&Status>, last: Option<&Synced>, sync: &Config, now: u64, l10n: L10n) -> String {
    if status.is_some_and(|s| waits_for_login(s, sync)) {
        return match sync.preset {
            Preset::Readest => {
                l10n.fmt("sync-readest-note-signed-out", &[("device", crate::platform::device_name().into())])
            }
            _ => l10n.t("sync-note-wrong-login").into_owned(),
        };
    }
    match last {
        Some((at, Ok(()))) => l10n.fmt("sync-note-synced", &[("when", ago(*at, now, l10n).into())]),
        Some((at, Err(crate::sync::SyncError::Network(_)))) => {
            l10n.fmt("sync-note-unreachable", &[("when", ago(*at, now, l10n).into())])
        }
        Some((at, Err(e))) => l10n.fmt(
            "sync-note-error",
            &[("error", format::sync_error_for(e, sync.preset, l10n).into()), ("when", ago(*at, now, l10n).into())],
        ),
        None => l10n.t("sync-note-idle").into_owned(),
    }
}

/// Automatic sync stopped at a 401 for this login: the note says so
/// instead of when it last tried.
fn waits_for_login(status: &Status, sync: &Config) -> bool {
    (sync.checks_automatically() || sync.sends_automatically()) && status.stopped_for(sync)
}

/// What a page asked `verso-sync` and is waiting for: one for each
/// kind of question, so a page rebuilt for a turn takes back only its own.
struct Asking {
    kind: Ask,
    /// The question's id, until its answer comes.
    id: Option<u64>,
}

impl Asking {
    fn new(env: &Env, kind: Ask) -> Self {
        let waiting = env.store.sync_started().and_then(|sync| sync.waiting(Asker::Settings));
        Self { kind, id: waiting.filter(|&(_, ask)| ask == kind).map(|(id, _)| id) }
    }

    /// Sends the question; the answer comes back through the waker.
    fn ask(&mut self, env: &Env, cx: &mut EventCx) {
        let sync = env.store.sync();
        sync.set_waker(env.waker.clone());
        self.id = Some(sync.ask(Asker::Settings, self.kind));
        cx.redraw();
    }

    /// The answer, once, when it has come.
    fn answer(&mut self, env: &Env) -> Option<Result<(), crate::sync::SyncError>> {
        let result = env.store.sync().answer(self.id?)?;
        self.id = None;
        Some(result)
    }
}

/// The server doesn't take highlights, as far as the last send showed.
fn highlights_unsupported(store: &Store) -> bool {
    store
        .sync_started()
        .is_some_and(|service| service.status().clippings_unsupported_for(&store.settings().progress_sync))
}

/// How far signing in to Readest is, or Idle before `verso-sync` runs.
fn sign_in_step(store: &Store) -> SignInStep {
    store.sync_started().map_or(SignInStep::Idle, |service| service.sign_in_step())
}

/// A code is asked for, shown or refused, whether or not an older login is
/// still saved.
fn is_signing_in(step: &SignInStep) -> bool {
    matches!(step, SignInStep::Waiting | SignInStep::Code { .. } | SignInStep::Failed(_))
}

/// Cancels a Readest sign-in under way (or a failed attempt's question), when
/// there is one: leaving the page, sleeping, choosing another server and Cancel
/// all come here. A rebuild never does.
fn cancel_sign_in(store: &Store) {
    let Some(service) = store.sync_started() else { return };
    if is_signing_in(&service.sign_in_step()) {
        service.cancel_sign_in();
    }
}

/// What is typed over the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Address,
    Username,
    Password,
}

pub(super) struct ServerSettingsPage {
    env: Env,
    typing: Option<(Field, Typing)>,
    /// The test, until its answer comes, and the login it tests.
    testing: Asking,
    tests: Login,
    /// The last test's answer, and what it tested.
    tested: Option<(Login, Result<(), SyncError>)>,
    /// The login *Sync now* was asked with.
    syncs: Login,
    /// Its answer. The service's own `last` has none for a sync that never
    /// went out: no Wi-Fi, or nothing to send and no book open.
    synced: Option<(Login, Synced)>,
    /// *Sync now*, until its answer comes.
    syncing: Asking,
    /// When the request whose "… ago" the page last showed was made.
    shown_at: Cell<Option<u64>>,
    /// When that "… ago" next changes. Stored, not worked out from now in
    /// `deadline`: a deadline recomputed on every call never comes due.
    relabel_at: Cell<Option<Instant>>,
    sign_in: SignInPanel,
    /// The sign-in step last seen, so the page redraws only when it changes.
    shown_step: SignInStep,
}

impl ServerSettingsPage {
    pub(super) fn new(env: Env) -> Self {
        Self {
            typing: None,
            testing: Asking::new(&env, Ask::Check),
            tests: env.store.settings().progress_sync.login(),
            tested: None,
            syncs: env.store.settings().progress_sync.login(),
            synced: None,
            syncing: Asking::new(&env, Ask::SyncNow),
            shown_at: Cell::new(None),
            relabel_at: Cell::new(None),
            sign_in: SignInPanel::new(env.store.l10n()),
            shown_step: sign_in_step(&env.store),
            env,
        }
    }

    fn sync(&self) -> Config {
        self.env.store.settings().progress_sync
    }

    /// Sets the next relabel from the time the page shows.
    fn schedule_relabel(&self) {
        self.relabel_at.set(self.shown_at.get().map(|at| relabel_due(at, crate::update::unix_now())));
    }

    /// The test's answer for this server and login, while the page is open.
    fn result(&self, sync: &Config) -> Option<&Result<(), SyncError>> {
        self.tested.as_ref().filter(|(login, _)| *login == sync.login()).map(|(_, result)| result)
    }

    /// The server refused the login, as far as the last test or sync shows.
    fn is_refused(&self, sync: &Config) -> bool {
        self.result(sync) == Some(&Err(SyncError::Unauthorized))
            || self.env.store.sync_started().is_some_and(|service| service.status().stopped_for(sync))
    }

    /// The Readest panel shows.
    fn signs_in(&self) -> bool {
        self.sync().preset == Preset::Readest && is_signing_in(&sign_in_step(&self.env.store))
    }

    fn begin_sign_in(&self, cx: &mut EventCx) {
        let service = self.env.store.sync();
        service.set_waker(self.env.waker.clone());
        service.sign_in();
        cx.redraw();
    }

    /// Signs out of Readest by revoking the saved key.
    fn begin_sign_out(&self, cx: &mut EventCx) {
        let key_id = self.sync().readest.key_id;
        if key_id.is_empty() {
            return;
        }
        let service = self.env.store.sync();
        service.set_waker(self.env.waker.clone());
        service.sign_out(key_id);
        cx.redraw();
    }

    /// *Sign out anyway*: the saved login goes, and Readest isn't told.
    fn forget_readest(&self, cx: &mut EventCx) {
        let service = self.env.store.sync();
        service.set_waker(self.env.waker.clone());
        service.forget_readest();
        cx.redraw();
    }

    /// Opens the field for `field`, with what is saved; the password's is
    /// empty, and has dots for a saved one.
    fn edit(&mut self, field: Field) {
        let store = &self.env.store;
        let (l10n, sync) = (store.l10n(), self.sync());
        let (field_, value) = match field {
            Field::Address => (SearchField::named(l10n.t("sync-address")).limited(ADDRESS_MOST), sync.address),
            Field::Username => (SearchField::named(l10n.t("sync-username")).limited(LOGIN_MOST), sync.username),
            Field::Password => {
                let dots = if sync.key.is_empty() { "" } else { DOTS };
                let field = SearchField::named(l10n.t("sync-password")).limited(LOGIN_MOST);
                (field.masked().hint(dots), String::new())
            }
        };
        self.typing = Some((field, Typing::new(store, field_, &value)));
    }

    /// The rows for the server's address and the login.
    fn login_rows(&self, sync: &Config, l10n: L10n) -> Vec<Row> {
        let not_set = || l10n.t("sync-not-set").into_owned();
        let or_not_set =
            |value: &str| if value.is_empty() { not_set() } else { crate::gfx::isolate_bidi(value).into() };
        let mut rows = Vec::new();
        if !sync.preset.fixed_address() {
            rows.push(
                Row::link("address", l10n.t("sync-address"))
                    .value(or_not_set(&sync.address))
                    .search(l10n.t("sync-address-search"))
                    .keywords(l10n.keywords("sync-server-kw-address")),
            );
        }
        let mut login = Row::link("login", l10n.t("sync-name-and-password"))
            .value(or_not_set(&sync.username))
            .search(l10n.t("sync-login"))
            .keywords(l10n.keywords("sync-server-kw-login"));
        if sync.on && self.is_refused(sync) {
            // BookOrbit's sync login is its own, not the web sign-in people
            // try first.
            let bookorbit = sync.preset == Preset::BookOrbit;
            login = login.sub(l10n.t(if bookorbit { "sync-test-bookorbit-login" } else { "sync-err-unauthorized" }));
        } else if sync.key.is_empty() && !sync.username.is_empty() {
            login = login.sub(l10n.t("sync-password-missing"));
        }
        rows.push(login);
        rows
    }

    /// The rows for the Readest account.
    fn account_rows(&self, sync: &Config, l10n: L10n) -> Vec<Row> {
        let keywords = || l10n.keywords("sync-server-kw-login");
        if !sync.readest_signed_in() {
            return vec![Row::link("sign_in", l10n.t("sync-readest-sign-in")).keywords(keywords())];
        }
        let step = sign_in_step(&self.env.store);
        let failed = match &step {
            SignInStep::SignOutFailed(error) => Some(format::sign_in_error(error, l10n)),
            _ => None,
        };
        let account = crate::gfx::isolate_bidi(&sync.readest.username).into_owned();
        let mut rows = vec![
            Row::link("account", l10n.fmt("sync-readest-account", &[("username", account.as_str().into())]))
                .end(End::Nothing)
                .still()
                .keywords(keywords()),
        ];
        let sign_out = Row::link(
            "sign_out",
            l10n.t(if step == SignInStep::SigningOut { "sync-readest-signing-out" } else { "sync-readest-sign-out" }),
        )
        .end(End::Nothing)
        .enabled(step != SignInStep::SigningOut)
        .keywords(keywords());
        match failed {
            Some(why) => {
                rows.push(sign_out.sub(why));
                rows.push(
                    Row::link("sign_out_anyway", l10n.t("sync-readest-sign-out-anyway"))
                        .end(End::Nothing)
                        .keywords(keywords()),
                );
            }
            None => {
                // A key that works needs no other.
                if self.is_refused(sync) {
                    rows.push(
                        Row::link("sign_in", l10n.t("sync-readest-sign-in-again"))
                            .enabled(step != SignInStep::SigningOut)
                            .keywords(keywords()),
                    );
                }
                rows.push(sign_out);
            }
        }
        rows
    }

    fn test_row(&self, sync: &Config, l10n: L10n) -> Row {
        let row = Row::link("test", l10n.t("sync-test-the-connection"))
            .end(End::Nothing)
            .enabled(sync.has_login())
            .keywords(l10n.keywords("sync-server-kw-test"));
        if self.testing.id.is_some() {
            return row.value(l10n.t("sync-test-running")).still();
        }
        match self.result(sync) {
            Some(Ok(())) => row.value(l10n.t("sync-test-works")),
            Some(Err(SyncError::Network(_))) => row.sub(l10n.t("sync-test-unreachable")),
            Some(Err(e)) => {
                row.sub(l10n.fmt("sync-test-error", &[("error", format::sync_error_for(e, sync.preset, l10n).into())]))
            }
            None => row,
        }
    }

    /// *Sync now*, with when it last worked or what went wrong.
    fn sync_row(&self, sync: &Config, l10n: L10n) -> Row {
        let running = self.syncing.id.is_some();
        let status = self.env.store.sync_started().filter(|_| !running).map(|service| service.status());
        let shown = status.as_ref().filter(|s| sync.on && !waits_for_login(s, sync));
        let answered =
            self.synced.as_ref().filter(|(login, _)| sync.on && *login == sync.login()).map(|(_, last)| last);
        let last = [shown.and_then(|s| s.last_for(sync)), answered].into_iter().flatten().max_by_key(|(at, _)| *at);
        self.shown_at.set(last.filter(|_| shown.is_some()).map(|(at, _)| *at));
        self.schedule_relabel();
        let note = if running {
            l10n.t("toast-syncing").into_owned()
        } else {
            status_note(status.as_ref(), last, sync, crate::update::unix_now(), l10n)
        };
        let row = Row::action("sync_now", l10n.t("sync-now"))
            .keywords(l10n.keywords("sync-kw-actions"))
            .enabled(sync.on && sync.has_login() && !running);
        if sync.on { row.note(note) } else { row }
    }
}

#[cfg(test)]
impl ServerSettingsPage {
    /// The answer of a test of the login that is saved now.
    fn set_tested(&mut self, result: Result<(), SyncError>) {
        self.tested = Some((self.sync().login(), result));
    }

    fn panel_cancel_rect(&self) -> Option<Rect> {
        self.signs_in().then(|| self.sign_in.cancel_rect())
    }

    fn panel_retry_rect(&self) -> Option<Rect> {
        self.signs_in().then(|| self.sign_in.retry_rect()).flatten()
    }
}

impl Page for ServerSettingsPage {
    fn id(&self) -> PageId {
        PageId::ServerSettings
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let (l10n, sync) = (store.l10n(), self.sync());
        let mut rows = vec![PageId::SyncServer.link("server", store)];
        if sync.preset == Preset::Readest {
            rows.extend(self.account_rows(&sync, l10n));
        } else {
            rows.extend(self.login_rows(&sync, l10n));
        }
        if sync.preset != Preset::Readest || sync.readest_signed_in() {
            rows.push(self.test_row(&sync, l10n));
        }
        let panels = [(PageId::SyncWhen, "when"), (PageId::SyncSend, "send"), (PageId::SyncMatch, "match")];
        let mut syncing: Vec<_> = panels.map(|(page, id)| page.link(id, store)).into();
        syncing.push(self.sync_row(&sync, l10n));
        // Off keeps it all for turning it on again.
        let used = |row: Row| if row.id == "server" || sync.on { row } else { row.enabled(false) };
        vec![
            Section::new(rows.into_iter().map(used).collect()),
            Section::labelled(l10n.t("sync-syncing-heading"), syncing.into_iter().map(used).collect()),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if event != RowEvent::Tap {
            return Action::None;
        }
        match id {
            "address" => self.edit(Field::Address),
            "login" => self.edit(Field::Username),
            "test" => {
                self.tested = None;
                self.tests = self.sync().login();
                self.testing.ask(&self.env, cx);
            }
            "sync_now" => {
                self.syncs = self.sync().login();
                self.syncing.ask(&self.env, cx);
            }
            "sign_in" => self.begin_sign_in(cx),
            "sign_out" => self.begin_sign_out(cx),
            "sign_out_anyway" => self.forget_readest(cx),
            _ => {}
        }
        Action::None
    }

    fn typing(&self) -> Option<&Typing> {
        self.typing.as_ref().map(|(_, typing)| typing)
    }

    fn typing_mut(&mut self) -> Option<&mut Typing> {
        self.typing.as_mut().map(|(_, typing)| typing)
    }

    /// Saves what was typed; a value that can't be one stays, with a toast
    /// saying why. The password comes after the name.
    fn on_typed(&mut self, cx: &mut EventCx) {
        let Some((field, typing)) = &self.typing else { return };
        let (field, typed) = (*field, typing.value().to_owned());
        let store = &self.env.store;
        let saved = match field {
            Field::Address => match parse_address(&typed) {
                Ok(address) => save(store, cx, "settings-what-sync-address", |s| s.progress_sync.address = address),
                Err(why) => return cx.toast_error(format::sync_address_error(why, cx.l10n)),
            },
            Field::Username => {
                let username = typed.trim().to_owned();
                save(store, cx, "settings-what-sync-username", |s| s.progress_sync.username = username)
            }
            // The saved one stays.
            Field::Password if typed.is_empty() && !self.sync().key.is_empty() => true,
            Field::Password if typed.is_empty() => return cx.toast(cx.l10n.t("sync-enter-password"), None),
            Field::Password => {
                let key = password_key(&typed);
                save(store, cx, "settings-what-sync-password", |s| s.progress_sync.key = key)
            }
        };
        if !saved {
            return;
        }
        self.typing = None;
        if field == Field::Username && !self.sync().username.is_empty() {
            self.edit(Field::Password);
        }
    }

    fn stop_typing(&mut self) {
        self.typing = None;
    }

    fn has_overlay(&self) -> bool {
        self.signs_in()
    }

    fn draw_overlay(&mut self, cx: &mut DrawCx) {
        self.sign_in.draw(cx, &sign_in_step(&self.env.store));
    }

    fn overlay_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        match self.sign_in.on_gesture(g) {
            Some(SignInEvent::Cancel) => cancel_sign_in(&self.env.store),
            Some(SignInEvent::Retry) => self.begin_sign_in(cx),
            None => {}
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        cancel_sign_in(&self.env.store);
    }

    fn on_leave(&mut self) {
        cancel_sign_in(&self.env.store);
    }

    fn flush(&mut self, cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        // `Some` is leaving the page; `None` is quitting or a rebuild, which
        // keeps the code and the sign-in under way.
        if cx.is_some() {
            cancel_sign_in(&self.env.store);
        }
        Ok(())
    }

    /// Takes the answers to what the page asked, and no one else's. What they
    /// say is on the page.
    fn on_background(&mut self, cx: &mut EventCx) {
        let step = sign_in_step(&self.env.store);
        if step != self.shown_step {
            // Another key: the last test was of the old one.
            self.tested = None;
            self.shown_step = step;
            cx.redraw();
        }
        if let Some(result) = self.testing.answer(&self.env) {
            self.tested = Some((self.tests.clone(), result));
            cx.redraw();
        }
        if let Some(result) = self.syncing.answer(&self.env) {
            self.synced = Some((self.syncs.clone(), (crate::update::unix_now(), result)));
            cx.redraw();
        }
    }

    /// "Synced 5 minutes ago" moves on with the clock.
    fn deadline(&self) -> Option<Instant> {
        self.relabel_at.get()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        self.schedule_relabel();
        cx.redraw();
        Action::None
    }

    fn busy(&self) -> bool {
        let step = sign_in_step(&self.env.store);
        self.testing.id.is_some()
            || self.syncing.id.is_some()
            || matches!(step, SignInStep::Waiting | SignInStep::Code { .. } | SignInStep::SigningOut)
    }

    /// A rebuilt page waits on for its questions (`Service::waiting`), but an
    /// answer arriving in between would go unshown. The sign-in panel holds a
    /// turn too (`has_overlay`).
    fn can_auto_turn(&self) -> bool {
        self.testing.id.is_none() && self.syncing.id.is_none()
    }
}

/// The Readest sign-in panel in its tallest states, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &crate::ui::theme::Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::sync::service::SignInError;
    let code = SignInStep::Code {
        code: "ABCD-EFGH".into(),
        link: "https://web.readest.com/link?code=ABCD-EFGH".into(),
        expires: std::time::Instant::now(),
    };
    let long = SignInStep::Failed(SignInError::Network(
        "dns error: failed to lookup address information for very-long-hostname.local.example.com: Name or service not known".into(),
    ));
    let expired = SignInStep::Failed(SignInError::Expired);
    let mut parts = SignInPanel::fit_parts(screen, side, &code, text, t, l10n, "Readest sign-in code panel");
    parts.extend(SignInPanel::fit_parts(screen, side, &long, text, t, l10n, "Readest sign-in failed panel"));
    parts.extend(SignInPanel::fit_parts(screen, side, &expired, text, t, l10n, "Readest sign-in expired panel"));
    parts
}

#[cfg(test)]
mod tests;
