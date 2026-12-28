//! calibre, behind Library: Connect, calibre's address (found on the network
//! when empty), the password calibre asks for, and the folder books go to.
//!
//! Connected, Verso is a calibre wireless device: the connection
//! (`calibre::connection`, on `verso-calibre`) runs only while this page shows,
//! and leaving it, Disconnect, sleep and an exit stop it. Its [`Status`] takes
//! the place of the button's note, with what calibre sent below. Books land
//! through the library worker, which the page keeps running meanwhile (covers
//! paused) so the library sees them arrive. The calibre tile opens the page
//! connecting (`SettingsScreen::ConnectCalibre`).

use crate::calibre::connection::{Connection, DEFAULT_PORT, Failure, Phase, Platform, Status, parse_address};
use crate::calibre::library::LibraryDevice;
use crate::calibre::session::End;
use crate::i18n::L10n;
use crate::library::worker::{CoverPause, Worker as LibraryWorker};
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::ui::widgets::ButtonKind;

use super::input_panel::InputPanel;
use super::model::{End as RowEnd, Page, Row, RowEvent, RowId, Section, row_for};
use super::overlay::{Answer, Overlay};
use super::{Env, PageId, catalogs, save};

/// The longest address or password the fields take.
const LIMIT: usize = 256;

/// The Calibre row's value: Automatic, or the typed address.
pub(super) fn summary(s: &Settings, l10n: L10n) -> String {
    match s.calibre.address.trim() {
        "" => l10n.t("calibre-address-automatic").into_owned(),
        typed => typed.to_owned(),
    }
}

/// The message for a typed address that can't be saved. The content server's
/// address (`http://host:8080/opds`) is easy to type here by mistake, so a web
/// address or a path points to Catalogs, unless its port is this connection's.
fn address_problem(typed: &str) -> Option<&'static str> {
    if typed.is_empty() || parse_address(typed).is_some() {
        None
    } else if typed.contains('/') && !typed.contains(&format!(":{DEFAULT_PORT}")) {
        Some("calibre-address-is-catalog")
    } else {
        Some("calibre-address-invalid")
    }
}

/// The field being typed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Address,
    Password,
}

/// Builds the connection's platform for each start.
type MakePlatform = Box<dyn Fn(&Store) -> Platform>;

/// A connection, or how the last one ended.
struct Link {
    /// None once stopped by sleep, or for a forced capture.
    connection: Option<Connection>,
    /// Keeps the library worker running for `LibraryDevice`, which adds
    /// books through it.
    _library: LibraryWorker,
    _cover_pause: CoverPause,
    status: Status,
    /// The connection was stopped by sleep.
    slept: bool,
}

impl Link {
    /// Try again is offered once the connection has stopped.
    fn has_ended(&self) -> bool {
        has_ended(&self.status, self.slept)
    }
}

pub(super) struct CalibrePage {
    env: Env,
    make_platform: MakePlatform,
    /// A status forced for a simulator capture: nothing runs.
    forced: bool,
    link: Option<Link>,
    over: Overlay,
    field: Field,
}

impl CalibrePage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let mut this = Self::with_platform(env, Box::new(Platform::current));
        if opened && let Some(status) = simulated() {
            this.forced = true;
            this.link = Some(this.link_with(None, status));
        }
        this
    }

    /// The page, connecting.
    pub(super) fn connecting(env: Env) -> Self {
        let mut this = Self::new(env, true);
        this.connect();
        this
    }

    fn with_platform(env: Env, make_platform: MakePlatform) -> Self {
        Self { env, make_platform, forced: false, link: None, over: Overlay::default(), field: Field::Address }
    }

    fn link_with(&self, connection: Option<Connection>, status: Status) -> Link {
        let library = self.env.store.library_worker(self.env.waker.clone());
        Link { connection, _cover_pause: library.pause_covers(), _library: library, status, slept: false }
    }

    /// Starts a new connection, stopping any before it, with the address as
    /// Settings now holds it.
    fn connect(&mut self) {
        if self.forced {
            return;
        }
        self.disconnect();
        let store = self.env.store.clone();
        let connection = Connection::start(
            (self.make_platform)(&store),
            store.settings().calibre.address,
            move |events| LibraryDevice::new(store.clone(), events),
            self.env.waker.clone(),
        );
        let status = connection.status();
        self.link = Some(self.link_with(Some(connection), status));
    }

    /// Stops the connection and resumes cover work.
    fn disconnect(&mut self) {
        if let Some(connection) = self.link.take().and_then(|link| link.connection) {
            connection.stop();
        }
    }

    /// Reads the connection again; true if anything changed.
    fn refresh(&mut self) -> bool {
        let Some(link) = &mut self.link else { return false };
        let Some(connection) = &link.connection else { return false };
        let status = connection.status();
        let changed = status != link.status;
        link.status = status;
        changed
    }

    /// Opens a field with its saved value.
    fn edit(&mut self, field: Field, cx: &EventCx) {
        let s = self.env.store.settings();
        let (heading, placeholder, value) = match field {
            Field::Address => ("calibre-address", "calibre-address-automatic", s.calibre.address.clone()),
            Field::Password => ("calibre-password", "calibre-password", s.calibre.password.clone()),
        };
        let (heading, placeholder) = (cx.l10n.t(heading), cx.l10n.t(placeholder));
        let mut panel = InputPanel::new(cx.theme, cx.screen, &self.env.store, heading, placeholder, cx.l10n);
        if field == Field::Password {
            panel = panel.masked();
        }
        self.field = field;
        self.over.type_in(panel, &value, LIMIT, cx);
    }

    /// Saves what was typed; an address that can't be one stays, with a
    /// toast. Empty is Automatic, or no password. The password is kept as
    /// typed: calibre hashes its spaces too.
    fn save_field(&mut self, typed: String, cx: &mut EventCx) {
        let store = &self.env.store;
        let saved = match self.field {
            Field::Address => {
                let typed = typed.trim().to_owned();
                if let Some(why) = address_problem(&typed) {
                    return cx.toast_error(cx.l10n.t(why));
                }
                save(store, cx, "settings-what-calibre-address", |s| s.calibre.address = typed)
            }
            Field::Password => save(store, cx, "settings-what-calibre-password", |s| s.calibre.password = typed),
        };
        if saved {
            self.over.close();
        }
    }

    /// The button and what is said with it: how to begin, or how the
    /// connection does.
    fn top(&self, s: &Settings, l10n: L10n) -> Section {
        let Some(link) = &self.link else {
            let connect = Row::button("connect", l10n.t("calibre-connect"), ButtonKind::Primary)
                .keywords(l10n.keywords("calibre-kw-connect"));
            return Section::new(vec![connect, Row::text("connect_note", l10n.t("calibre-connect-first"))]);
        };
        let typed = !s.calibre.address.trim().is_empty();
        let (heading, note) = message(&link.status, link.slept, typed, l10n);
        let button = if link.has_ended() {
            Row::button("connect", l10n.t("common-try-again"), ButtonKind::Primary)
        } else {
            let connected = link.status.phase == Phase::Connected;
            let label = if connected { "calibre-disconnect" } else { "common-cancel" };
            Row::button("disconnect", l10n.t(label), ButtonKind::Primary)
        };
        Section::labelled(heading, vec![Row::text("state", note), button])
    }
}

fn has_ended(status: &Status, slept: bool) -> bool {
    slept || matches!(status.phase, Phase::NotFound | Phase::Failed(_) | Phase::Ended(_))
}

/// The heading and the note under it. `typed` is whether Settings holds
/// calibre's address.
fn message(status: &Status, slept: bool, typed: bool, l10n: L10n) -> (String, String) {
    let device = crate::platform::device_name();
    let t = |key: &str| l10n.t(key).into_owned();
    let host = status.host.as_deref().unwrap_or("calibre");
    if slept {
        return (t("calibre-slept-title"), l10n.fmt("calibre-slept-note", &[("device", device.into())]));
    }
    match &status.phase {
        Phase::Starting => {
            (t("transfer-starting-title"), l10n.fmt("transfer-saved-networks", &[("device", device.into())]))
        }
        Phase::Searching => (t("calibre-searching-title"), t("calibre-start-note")),
        Phase::Connecting => (l10n.fmt("calibre-connecting-title", &[("host", host.into())]), t("calibre-start-note")),
        Phase::Connected => {
            let library = status.library.as_deref().unwrap_or("calibre");
            (
                l10n.fmt("calibre-connected-title", &[("library", library.into())]),
                l10n.fmt("calibre-connected-note", &[("host", host.into())]),
            )
        }
        Phase::NotFound => (t("calibre-not-found-title"), t("calibre-not-found-here")),
        Phase::Failed(Failure::Wifi) => {
            (t("transfer-failed-wifi-title"), l10n.fmt("transfer-failed-wifi-note", &[("device", device.into())]))
        }
        Phase::Failed(Failure::Address) => (t("calibre-failed-address-title"), t("calibre-failed-address-here")),
        Phase::Failed(Failure::Connect) => (
            l10n.fmt("calibre-failed-connect-title", &[("host", host.into())]),
            t(if typed { "calibre-failed-connect-typed-here" } else { "calibre-failed-connect-note" }),
        ),
        Phase::Failed(Failure::Library(why)) => (t("calibre-failed-library-title"), why.clone()),
        Phase::Failed(Failure::Lost) => (t("calibre-failed-lost-title"), t("calibre-failed-lost-note")),
        Phase::Ended(End::Ejected | End::Closed) => (t("calibre-ended-title"), t("calibre-ended-note")),
        Phase::Ended(End::WrongPassword) => (t("calibre-wrong-password-title"), t("calibre-wrong-password-here")),
        Phase::Ended(End::Busy(other)) => {
            let other = if other.trim().is_empty() { t("calibre-busy-another") } else { other.clone() };
            (t("calibre-busy-title"), l10n.fmt("calibre-busy-note", &[("device", other.into())]))
        }
    }
}

/// What calibre sent this time: the book arriving, the counts, calibre's
/// message, and refused books with why (last: the part that can run long).
fn activity(status: &Status, l10n: L10n) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut row = |label: String, value: String, note: Option<&String>| {
        let id = row_for("received", &rows.len().to_string());
        let row = Row::link(id, label).value(value).end(RowEnd::Nothing).still();
        rows.push(match note {
            Some(note) => row.sub(note),
            None => row,
        });
    };
    if let Some((title, this, total)) = &status.receiving {
        let value = l10n.fmt("calibre-receiving-count", &[("this", (*this).into()), ("total", (*total).into())]);
        row(l10n.fmt("calibre-receiving", &[("title", title.as_str().into())]), value, None);
    }
    if status.received > 0 {
        row(l10n.count("calibre-received", status.received), String::new(), None);
    }
    if status.deleted > 0 {
        row(l10n.count("calibre-deleted", status.deleted), String::new(), None);
    }
    if let Some(message) = &status.message {
        row(message.clone(), String::new(), None);
    }
    for (title, why) in &status.failed {
        row(title.clone(), l10n.t("calibre-not-received").into_owned(), Some(why));
    }
    rows
}

/// VERSO_SIM_CALIBRE shows a state without connecting, for captures:
/// `phase=searching|connecting|connected|not-found|no-wifi|address|connect|library|lost|ended|password|busy`,
/// and `activity` fills the list.
#[cfg(not(any(feature = "kindle", feature = "kobo")))]
fn simulated() -> Option<Status> {
    let options = std::env::var("VERSO_SIM_CALIBRE").ok()?;
    let has = |name: &str| options.split(',').any(|o| o.trim() == name);
    let phase = options.split(',').find_map(|o| o.trim().strip_prefix("phase="))?;
    let phase = match phase {
        "starting" => Phase::Starting,
        "searching" => Phase::Searching,
        "connecting" => Phase::Connecting,
        "connected" => Phase::Connected,
        "not-found" => Phase::NotFound,
        "no-wifi" => Phase::Failed(Failure::Wifi),
        "address" => Phase::Failed(Failure::Address),
        "connect" => Phase::Failed(Failure::Connect),
        "library" => Phase::Failed(Failure::Library("Add a library folder first.".into())),
        "lost" => Phase::Failed(Failure::Lost),
        "ended" => Phase::Ended(End::Ejected),
        "password" => Phase::Ended(End::WrongPassword),
        "busy" => Phase::Ended(End::Busy("Kobo Libra".into())),
        _ => return None,
    };
    let mut status =
        Status { phase, host: Some("Laptop".into()), library: Some("Calibre Library".into()), ..Default::default() };
    if has("activity") {
        status.receiving = Some(("The Left Hand of Darkness".into(), 4, 5));
        status.received = 3;
        status.deleted = 1;
        status.failed = vec![("Dune".into(), "Verso doesn't open CBZ books.".into())];
        status.message = Some("Some books were not sent: no matching format.".into());
    }
    Some(status)
}

#[cfg(any(feature = "kindle", feature = "kobo"))]
fn simulated() -> Option<Status> {
    None
}

impl Page for CalibrePage {
    fn id(&self) -> PageId {
        PageId::Calibre
    }

    fn sections(&self) -> Vec<Section> {
        let s = self.env.store.settings();
        let l10n = self.env.store.l10n();
        let password = match s.calibre.password.is_empty() {
            true => l10n.t("calibre-password-none").into_owned(),
            false => "••••••••".into(),
        };
        let rows = vec![
            Row::link("address", l10n.t("calibre-row-address"))
                .search(l10n.t("calibre-address"))
                .value(summary(&s, l10n))
                .keywords(l10n.keywords("calibre-kw-address")),
            Row::link("password", l10n.t("calibre-password"))
                .value(password)
                .keywords(l10n.keywords("calibre-kw-password")),
            Row::link("folder", PageId::CalibreFolder.title(l10n))
                .value(catalogs::calibre_folder_summary(&self.env.store))
                .keywords(l10n.keywords("settings-kw-calibre-folder"))
                .opens(PageId::CalibreFolder),
        ];
        let mut sections = vec![self.top(&s, l10n), Section::new(rows)];
        if let Some(link) = &self.link {
            let mut received = activity(&link.status, l10n);
            if received.is_empty() {
                received.push(Row::text("received_none", l10n.t("calibre-received-empty")));
            }
            sections.push(Section::labelled(l10n.t("calibre-received-label"), received));
        }
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("connect", RowEvent::Tap) => self.connect(),
            ("disconnect", RowEvent::Tap) => self.disconnect(),
            ("address", RowEvent::Tap) => self.edit(Field::Address, cx),
            ("password", RowEvent::Tap) => self.edit(Field::Password, cx),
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
        if let Answer::Typed(typed) = answer {
            self.save_field(typed, cx);
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        if self.refresh() {
            cx.redraw();
        }
    }

    fn on_sleep(&mut self) {
        if let Some(link) = &mut self.link
            && let Some(connection) = link.connection.take()
        {
            connection.stop();
            // An attempt that had already stopped keeps saying why.
            link.slept = !link.has_ended();
        }
    }

    /// Exiting (also to connect USB) disconnects.
    fn flush(&mut self, _cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        self.on_leave();
        Ok(())
    }

    fn on_leave(&mut self) {
        self.disconnect();
    }

    /// Scripted screenshots wait for Wi-Fi.
    fn busy(&self) -> bool {
        self.link.as_ref().is_some_and(|link| link.connection.is_some() && link.status.phase == Phase::Starting)
    }

    fn can_auto_turn(&self) -> bool {
        self.link.as_ref().is_none_or(Link::has_ended)
    }

    fn allows_drawer(&self) -> bool {
        self.can_auto_turn()
    }
}

#[cfg(test)]
mod tests;
