//! Wi-Fi transfer, behind Library: where to open the web app, its code, and
//! what has arrived. The server runs only while this page shows: leaving it,
//! sleep, an exit (for USB too) or 10 minutes without a request stop it. The
//! ways it can fail or stop take the place of the address (`ready.rs` draws
//! both).
//!
//! Leaving holds the reader (`Page::holds`) until the server has stopped: it
//! asks first while a file is being received, or after Verso's live data was
//! edited (developer mode). Switching "Ask for a code" starts the server again
//! with or without one. What the page does when it closes (`Live::finish`)
//! runs once, on whichever way out comes first.

mod ready;

use std::borrow::Cow;
use std::sync::Arc;
use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer};
use crate::i18n::L10n;
use crate::library::worker::{CoverPause, Worker as LibraryWorker};
use crate::screens::format::{file_size, translate_service};
use crate::screens::question::{Question, Title, WIDTHS_MM};
use crate::screens::{Action, EventCx};
use crate::store::Store;
use crate::transfer::{Activity, Device, Failure, Phase, Session, SettingChange, Snapshot, Stop};
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;
use verso_update::launcher::{self, EXIT_RESTART};

use super::model::{End, Next, Page, Row, RowEvent, RowId, Section, row_for};
use super::overlay::{Answer, Overlay};
use super::{Env, PageId, save};

/// What the server is being stopped for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Serving,
    /// It starts again, asking for a code or not.
    Switching(bool),
    /// The reader leaves. The Restart question wasn't asked on this way out.
    Leaving,
    /// The reader leaves, and put the restart off.
    LeavingUnrestarted,
    /// The reader leaves, and Verso with it, without saving.
    Restarting,
}

impl Stage {
    fn label_key(self) -> Option<&'static str> {
        match self {
            Self::Serving => None,
            Self::Switching(_) => Some("transfer-starting-again"),
            Self::Leaving | Self::LeavingUnrestarted => Some("transfer-stopping"),
            Self::Restarting => Some("transfer-restarting"),
        }
    }
}

/// What the open question is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asking {
    /// Leaving while a file is being received.
    Stop,
    /// Switching the code while one is.
    Switch(bool),
    /// Verso's live data was edited: it holds it in memory and saves over it.
    Restart,
}

impl Asking {
    /// An older launcher can't start Verso again, so there it only leaves.
    fn question(self, can_restart: bool, l10n: L10n) -> Question<()> {
        let [title, message, yes, no] = match self {
            Self::Stop => {
                ["transfer-stop-title", "transfer-stop-message", "transfer-stop-button", "transfer-keep-waiting"]
            }
            Self::Switch(_) => {
                ["transfer-again-title", "transfer-again-message", "transfer-start-again", "transfer-keep-waiting"]
            }
            Self::Restart if can_restart => {
                ["transfer-restart-question", "transfer-restart-own-files", "transfer-restart-button", "update-later"]
            }
            Self::Restart => ["exit-title", "transfer-exit-message", "transfer-exit-button", "update-later"],
        };
        let [does, leaves] = match self {
            Self::Stop => [Icon::Close, Icon::ArrowLeft],
            Self::Switch(_) => [Icon::Refresh, Icon::ArrowLeft],
            Self::Restart => [if can_restart { Icon::Sync } else { Icon::Exit }, Icon::Close],
        };
        let answers = [(does, yes), (leaves, no)].map(|(icon, key)| (icon, l10n.t(key).into_owned()));
        let question = Question::new((), Title::plain(l10n.t(title)), l10n.t(message), answers.into());
        if self == Self::Restart { question.sized(&WIDTHS_MM[2..], 0.0) } else { question }
    }
}

/// The server and what the page knows of it.
struct Live {
    store: Store,
    session: Session,
    /// Pauses the library's cover work while the page shows.
    cover_pause: Option<CoverPause>,
    library: LibraryWorker,
    snapshot: Snapshot,
    revision: u64,
    /// A phase forced for a simulator capture: nothing runs.
    forced: bool,
    /// The launcher can start Verso again (protocol 2).
    can_restart: bool,
    stage: Stage,
    finished: bool,
    /// The name this session advertises, from `Settings::hostname`.
    asked_hostname: String,
    /// The QR code and the link it holds.
    qr: Option<(String, qrcode::QrCode)>,
}

impl Live {
    fn new(env: &Env, device: Device) -> Self {
        let (store, waker) = (env.store.clone(), env.waker.clone());
        let settings = store.settings();
        let forced = device.forced.is_some();
        if device.edited {
            store.note_live_data_edit();
        }
        let library = store.library_worker(waker.clone());
        let cover_pause = Some(library.pause_covers());
        // A simulator capture can turn the code off whatever the setting says.
        let require_code = device.require_code.unwrap_or(settings.transfer_code);
        let session = Session::start(
            Arc::new(device),
            store.clone(),
            library.clone(),
            waker,
            settings.hostname.clone(),
            settings.developer,
            require_code,
        );
        let mut this = Self {
            snapshot: session.snapshot(),
            revision: session.revision(),
            store,
            session,
            cover_pause,
            library,
            forced,
            can_restart: launcher::protocol() >= 2,
            stage: Stage::Serving,
            finished: false,
            asked_hostname: settings.hostname,
            qr: None,
        };
        this.sync();
        this
    }

    /// Stops the session, resumes cover work, and rescans what the web app
    /// changed: the library after Files tab changes in a library folder, the
    /// dictionary catalog after dictionary changes. Without a library rescan,
    /// sleep pictures are still looked at: their folder is outside the
    /// library, and a pass that finds nothing new is cheap. Not when restarting:
    /// the rescans would save, and the next start scans anyway.
    fn finish(&mut self) {
        if std::mem::replace(&mut self.finished, true) {
            return;
        }
        self.session.close();
        self.cover_pause = None;
        if self.stage == Stage::Restarting {
            return;
        }
        if self.session.library_changed() {
            log::info!("Wi-Fi transfer: library files changed, rescanning");
            self.library.rescan();
        } else {
            self.library.prepare_sleep_pictures();
        }
        if self.session.dictionaries_changed()
            && let Some(service) = self.store.dictionary_service.get()
        {
            service.rescan();
        }
    }

    /// Reads the session again; true if anything visible changed.
    fn refresh(&mut self) -> bool {
        let revision = self.session.revision();
        if revision == self.revision {
            return false;
        }
        self.revision = revision;
        self.snapshot = self.session.snapshot();
        self.sync();
        self.remember_hostname();
        true
    }

    fn sync(&mut self) {
        let url = self.snapshot.qr_url();
        if self.qr.as_ref().map(|(u, _)| u) != url.as_ref() {
            self.qr = url.and_then(|url| {
                let code = qrcode::QrCode::with_error_correction_level(url.as_bytes(), qrcode::EcLevel::M).ok()?;
                Some((url, code))
            });
        }
    }

    /// Keeps the name the responder won (`verso-2` after a conflict), as
    /// the SSH row does, so the Kindle keeps its name next time.
    fn remember_hostname(&self) {
        if self.store.live_data_edited() {
            return; // It would save over a hand-edited settings.json.
        }
        // Only over the name this session asked for: asked while
        // settings.json couldn't be read, that was the default, and the
        // saved name is someone's own.
        if self.store.settings().hostname != self.asked_hostname {
            return;
        }
        self.store.remember_hostname(self.snapshot.hostname.as_deref());
    }

    /// It isn't running, and a button starts it.
    fn is_stopped(&self) -> bool {
        matches!(self.snapshot.phase, Phase::Stopped(_) | Phase::Failed(_))
    }

    fn has_again(&self) -> bool {
        self.stage == Stage::Serving && (self.is_stopped() || self.snapshot.phase == Phase::NoNetwork)
    }

    /// Whether it asks for a code, as the switch shows it.
    fn asks_for_code(&self) -> bool {
        match self.stage {
            Stage::Switching(on) => on,
            _ => self.session.requires_code(),
        }
    }

    /// What takes the place of the address while it isn't ready.
    fn message(&self, l10n: L10n) -> Option<(Cow<'static, str>, String)> {
        if let Some(key) = self.stage.label_key() {
            return Some((l10n.t(key), String::new()));
        }
        let device = |key| l10n.fmt(key, &[("device", crate::platform::device_name().into())]);
        let (title, note) = match self.snapshot.phase {
            Phase::Ready => return None,
            Phase::Starting => ("transfer-starting-title", device("transfer-saved-networks")),
            Phase::Waiting => ("transfer-waiting-title", device("transfer-saved-networks")),
            Phase::NoNetwork => ("transfer-no-network-title", device("transfer-no-network-note")),
            Phase::Stopped(Stop::Idle) => ("transfer-stopped-title", l10n.t("transfer-stopped-idle-note").into_owned()),
            Phase::Stopped(Stop::Closed) => ("transfer-stopped-title", String::new()),
            Phase::Stopped(Stop::Slept) => ("transfer-stopped-title", device("transfer-stopped-slept-note")),
            Phase::Failed(Failure::Wifi) => ("transfer-failed-wifi-title", device("transfer-failed-wifi-note")),
            Phase::Failed(Failure::PortInUse) => ("transfer-failed-port-title", device("transfer-failed-port-note")),
            Phase::Failed(Failure::Server) => {
                ("transfer-failed-server-title", l10n.t("transfer-failed-server-note").into_owned())
            }
        };
        Some((l10n.t(title), note))
    }
}

/// A line of the Received list: a name, a line under it, and a value.
fn received(activity: &Activity, i: usize, l10n: L10n) -> Row {
    let named = |key, name: &str| l10n.fmt(key, &[("name", name.into())]);
    let row = |name: String| Row::link(row_for("received", &i.to_string()), name).end(End::Nothing).still();
    match activity {
        Activity::Receiving { name, percent } => {
            let percent = usize::from(*percent);
            row(name.clone()).value(l10n.fmt("transfer-receiving-percent", &[("percent", percent.into())]))
        }
        Activity::Received { name, folder, format, size } => {
            let size = file_size(*size, l10n);
            let value = match format {
                Some(format) => crate::screens::format::comma_list([format.to_string(), size], l10n),
                None => size,
            };
            let row = row(name.clone()).value(value);
            if folder.is_empty() {
                row
            } else {
                row.sub(l10n.fmt("transfer-received-in", &[("folder", folder.as_str().into())]))
            }
        }
        Activity::Deleted { name } => row(named("transfer-activity-deleted", name)),
        Activity::Dictionary { name } => row(named("transfer-activity-dictionary", name)),
        Activity::Setting(change) => row(setting_change(*change, l10n)),
    }
}

fn setting_change(change: SettingChange, l10n: L10n) -> String {
    match change {
        SettingChange::SyncLogin => l10n.t("transfer-setting-sync-saved").into_owned(),
        SettingChange::DeepLKeySaved => l10n.t("translate-key-saved").into_owned(),
        SettingChange::DeepLKeyRemoved => l10n.t("translate-key-removed").into_owned(),
        SettingChange::TranslateProvider(provider) => {
            l10n.fmt("transfer-setting-translate", &[("provider", translate_service(provider, l10n).into())])
        }
        SettingChange::Catalogs => l10n.t("transfer-setting-catalogs-saved").into_owned(),
    }
}

pub(super) struct TransferPage {
    env: Env,
    /// None where the page only lists its rows, for search.
    live: Option<Live>,
    over: Overlay,
    asking: Asking,
    next: Option<Next>,
}

impl TransferPage {
    /// `opened` starts the server.
    pub(super) fn new(env: Env, opened: bool) -> Self {
        let live = opened.then(|| Live::new(&env, Device::current(&env.store)));
        Self::with(env, live)
    }

    fn with(env: Env, live: Option<Live>) -> Self {
        Self { env, live, over: Overlay::default(), asking: Asking::Stop, next: None }
    }

    #[cfg(test)]
    pub(super) fn with_device(env: Env, device: Device) -> Self {
        let live = Live::new(&env, device);
        Self::with(env, Some(live))
    }

    fn ask(&mut self, asking: Asking, cx: &EventCx) {
        let can_restart = self.live.as_ref().is_some_and(|live| live.can_restart);
        self.asking = asking;
        self.over.ask(asking.question(can_restart, cx.l10n));
    }

    /// The reader leaves, with no upload in the way: the server stops, or the
    /// restart is asked about first.
    fn leave(&mut self, cx: &EventCx) {
        let Some(live) = &mut self.live else { return };
        if live.store.live_data_edited() {
            self.ask(Asking::Restart, cx);
        } else {
            live.stage = Stage::Leaving;
        }
    }

    fn switch_code(&mut self, on: bool, cx: &mut EventCx) {
        // Over a settings.json edited by hand it isn't saved, and holds for
        // this transfer only.
        let edited = self.live.as_ref().is_some_and(|live| live.store.live_data_edited());
        if !edited && !save(&self.env.store, cx, |s| s.transfer_code = on) {
            return;
        }
        let Some(live) = &mut self.live else { return };
        if live.is_stopped() {
            live.session.set_require_code(on);
        } else {
            live.stage = Stage::Switching(on);
        }
    }

    fn close_question(&mut self) {
        self.over.close();
    }
}

impl Page for TransferPage {
    fn id(&self) -> PageId {
        PageId::Transfer
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.env.store;
        let l10n = store.l10n();
        let on = self.live.as_ref().map_or_else(|| store.settings().transfer_code, Live::asks_for_code);
        let code = Row::switch("transfer_code", l10n.t("transfer-ask-code"), on)
            .keywords(l10n.keywords("wifi-kw-code"))
            .note(l10n.t("transfer-ask-code-note"));
        let Some(live) = &self.live else { return vec![Section::new(vec![code])] };
        let mut rows = vec![Row::custom("address", "")];
        if live.has_again() {
            let key = if matches!(live.snapshot.phase, Phase::Stopped(_)) {
                "transfer-start-again"
            } else {
                "common-try-again"
            };
            rows.push(Row::action("again", l10n.t(key)));
        }
        // Saving would undo an edit of settings.json that waits for the restart.
        rows.push(code.enabled(live.stage == Stage::Serving && !store.live_data_edited()));
        let activity = &live.snapshot.activity;
        let list = if activity.is_empty() {
            vec![Row::text("received_none", l10n.t("transfer-received-empty"))]
        } else {
            activity.iter().enumerate().map(|(i, activity)| received(activity, i, l10n)).collect()
        };
        vec![Section::new(rows), Section::labelled(l10n.t("transfer-received-label"), list)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        match (id, event) {
            ("again", RowEvent::Tap) => {
                if let Some(live) = &mut self.live {
                    match live.snapshot.phase {
                        Phase::NoNetwork => live.session.retry(),
                        _ => live.session.restart(),
                    }
                    live.refresh();
                }
            }
            ("transfer_code", RowEvent::Switch(on)) => {
                if self.live.as_ref().is_some_and(|live| live.session.receiving()) {
                    self.ask(Asking::Switch(on), cx);
                } else {
                    self.switch_code(on, cx);
                }
            }
            _ => {}
        }
        Action::None
    }

    fn custom_height(&self, _id: RowId, w: i32, t: &Theme, text: &mut TextRenderer) -> i32 {
        self.live.as_ref().map_or(0, |live| ready::height(live, w, text, t, self.env.store.l10n()))
    }

    fn draw_custom(&mut self, _id: RowId, rect: Rect, cx: &mut DrawCx) {
        if let Some(live) = &self.live {
            ready::draw(live, rect, cx);
        }
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn holds(&mut self, cx: &mut EventCx) -> bool {
        let Some(live) = self.live.as_ref().filter(|live| !live.finished) else { return false };
        if live.stage == Stage::Serving {
            if live.session.receiving() {
                self.ask(Asking::Stop, cx);
            } else {
                self.leave(cx);
            }
        }
        true
    }

    fn over(&self) -> Option<&Overlay> {
        Some(&self.over)
    }

    fn over_mut(&mut self) -> Option<&mut Overlay> {
        Some(&mut self.over)
    }

    fn answer(&mut self, answer: Answer, cx: &mut EventCx) {
        let stage = match (self.asking, answer) {
            (Asking::Stop, Answer::Yes) => return self.leave(cx),
            (Asking::Switch(on), Answer::Yes) => return self.switch_code(on, cx),
            (Asking::Restart, Answer::Yes) => Stage::Restarting,
            (Asking::Restart, Answer::No) => {
                cx.toast(cx.l10n.t("transfer-later-toast"), None);
                Stage::LeavingUnrestarted
            }
            _ => return,
        };
        if let Some(live) = &mut self.live {
            live.stage = stage;
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let Some(live) = &mut self.live else { return };
        live.session.set_battery(cx.battery);
        if live.refresh() {
            cx.redraw();
        }
    }

    /// The idle stop, IDLE after the last request.
    fn deadline(&self) -> Option<Instant> {
        self.live.as_ref().filter(|live| live.stage == Stage::Serving)?.session.idle_deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.deadline().is_some_and(|due| cx.now >= due) {
            self.close_question();
            if let Some(live) = &mut self.live {
                live.session.stop(Stop::Idle);
                live.refresh();
            }
            cx.redraw();
        }
        Action::None
    }

    fn on_sleep(&mut self) {
        self.close_question();
        if let Some(live) = self.live.as_mut().filter(|live| !live.finished) {
            live.session.stop(Stop::Slept);
            live.refresh();
        }
    }

    fn on_wake(&mut self, _now: Instant) {
        if let Some(live) = &mut self.live {
            live.refresh();
        }
    }

    /// Exiting (also to connect USB) stops the server and puts Wi-Fi back.
    fn flush(&mut self, _cx: Option<&mut EventCx>) -> anyhow::Result<()> {
        self.on_leave();
        Ok(())
    }

    fn on_leave(&mut self) {
        if let Some(live) = &mut self.live {
            live.finish();
        }
    }

    /// Scripted screenshots wait for the start.
    fn busy(&self) -> bool {
        self.live.as_ref().is_some_and(|live| live.snapshot.phase == Phase::Starting && !live.forced)
    }

    /// Not once it has stopped either: the page would come back starting it.
    fn can_auto_turn(&self) -> bool {
        self.live.is_none()
    }

    fn allows_drawer(&self) -> bool {
        self.live.is_none()
    }

    fn has_pending_work(&self) -> bool {
        self.live.as_ref().is_some_and(|live| live.stage != Stage::Serving && !live.finished)
    }

    /// The server is already stopped; the page shows that.
    fn exit_refused(&mut self) {
        if let Some(live) = &mut self.live {
            live.stage = Stage::Serving;
            live.finished = false;
            live.refresh();
        }
    }

    /// "Stopping…" is on screen: stop, then leave. Restart stops the server,
    /// closes the port and puts Wi-Fi back as leaving does, then leaves Verso
    /// with nothing more saved (`Store::freeze`), so it reads the edits when
    /// the launcher starts it again.
    fn run_pending_work(&mut self, cx: &mut EventCx) -> Action {
        cx.redraw();
        let Some(live) = &mut self.live else { return Action::None };
        if let Stage::Switching(on) = live.stage {
            live.session.set_require_code(on);
            live.session.restart();
            live.stage = Stage::Serving;
            live.refresh();
            return Action::None;
        }
        // A Files tab delete notes its live-data edit only once it ends,
        // which can be as the session closes, after `leave` looked.
        live.session.close();
        if live.stage == Stage::Leaving && live.store.live_data_edited() {
            live.stage = Stage::Serving;
            live.refresh();
            self.ask(Asking::Restart, cx);
            return Action::None;
        }
        live.finish();
        if live.stage != Stage::Restarting {
            self.next = Some(Next::Leave);
            return Action::None;
        }
        live.store.freeze();
        let code = if live.can_restart { EXIT_RESTART } else { 0 };
        log::info!("Wi-Fi transfer: leaving to apply edits to Verso's data (exit code {code})");
        Action::ExitWith(code)
    }
}

/// The questions it asks, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    [
        ("Stop the transfer", Asking::Stop, true),
        ("Start it again", Asking::Switch(true), true),
        ("Restart", Asking::Restart, true),
        ("Restart by hand", Asking::Restart, false),
    ]
    .into_iter()
    .flat_map(|(name, asking, can_restart)| {
        asking.question(can_restart, l10n).fit_parts(name, t, screen, side, text, l10n)
    })
    .collect()
}

#[cfg(test)]
mod tests;
