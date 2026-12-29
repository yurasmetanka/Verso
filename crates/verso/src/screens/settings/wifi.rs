//! The Wi-Fi panel, and what it shares with the SSH switch on Advanced: `Net`
//! reads both from the app's `DrawerWorker` (`NetOps`) with the `SshRecheck`
//! state machine of the quick settings, so SSH switches off the UI thread and
//! all of them stay in step.
use std::time::Instant;

use crate::i18n::L10n;
use crate::platform::ssh;
use crate::screens::format;
use crate::screens::top_drawer::{NetState, SshRecheck};
use crate::screens::{Action, EventCx};
use crate::store::Store;

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, save};

/// The row's value: Automatic, On or Off; nothing while it isn't known.
pub(super) fn summary(store: &Store) -> String {
    let wifi = store.wifi().status();
    Mode::of(wifi.auto, wifi.enabled()).map(|mode| store.l10n().t(mode.name()).into_owned()).unwrap_or_default()
}

/// What the reader chooses for Wi-Fi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Off,
    On,
    /// On only while something needs it.
    Automatic,
}

/// In the panel's order.
const MODES: [Mode; 3] = [Mode::Off, Mode::On, Mode::Automatic];

impl Mode {
    /// The one there is now; None while Wi-Fi isn't known.
    fn of(auto: bool, wifi: Option<bool>) -> Option<Self> {
        if auto { Some(Self::Automatic) } else { wifi.map(|on| if on { Self::On } else { Self::Off }) }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Off => "switch-off",
            Self::On => "switch-on",
            Self::Automatic => "wifi-automatic",
        }
    }

    /// The line that explains it.
    fn about(self) -> &'static str {
        match self {
            Self::Off => "wifi-off-about",
            Self::On => "wifi-on-about",
            Self::Automatic => "wifi-automatic-about",
        }
    }
}

/// Wi-Fi and SSH as a page shows them.
pub(super) struct Net {
    env: Env,
    /// The latest state from the shared `DrawerWorker`.
    state: NetState,
    /// Re-reads an incomplete SSH status while Wi-Fi connects, and on wake.
    ssh_recheck: SshRecheck,
}

impl Net {
    /// `opened`: reads Wi-Fi (a fresh reading comes in the background) and SSH.
    /// Otherwise what the worker knows, for search.
    pub(super) fn new(env: Env, opened: bool) -> Self {
        if opened {
            env.store.wifi().refresh();
            env.net.read_ssh();
        }
        let state = env.net.state();
        if opened {
            env.store.remember_hostname(state.ssh.hostname.as_deref());
        }
        Self { env, state, ssh_recheck: SshRecheck::new(Instant::now()) }
    }

    /// Takes the worker's latest state. True if it changed.
    pub(super) fn sync(&mut self, now: Instant) -> bool {
        let state = self.env.net.state();
        let changed = state != self.state;
        let wifi_changed = state.wifi != self.state.wifi;
        let finished = state.finished != self.state.finished;
        self.state = state;
        if wifi_changed {
            let ssh = self.env.net.read_ssh();
            if self.state.ssh_pending.is_none() && self.state.wifi_pending.is_none() {
                self.state.ssh = ssh;
            }
        }
        if wifi_changed || finished {
            self.env.store.remember_hostname(self.state.ssh.hostname.as_deref());
            self.ssh_recheck.reset(now);
        }
        changed || wifi_changed
    }

    /// Wi-Fi or SSH is switching: the switches wait.
    pub(super) fn switching(&self) -> bool {
        self.state.wifi_pending.is_some() || self.state.ssh_pending.is_some()
    }

    pub(super) fn ssh_on(&self) -> bool {
        self.state.ssh_pending.unwrap_or(self.state.ssh.running)
    }

    /// The SSH switch works.
    pub(super) fn ssh_available(&self) -> bool {
        self.state.ssh.running || self.state.ssh.unavailable.is_none()
    }

    pub(super) fn ssh_note(&self, l10n: L10n) -> String {
        let state = &self.state;
        ssh_note(state.ssh_pending, &state.ssh, state.wifi, self.ssh_recheck.active(state), l10n)
    }

    pub(super) fn set_ssh(&mut self, on: bool, cx: &mut EventCx) {
        if self.switching() {
            return;
        }
        let hostname = self.env.store.settings().hostname;
        self.env.net.set_ssh(on, hostname);
        self.sync(cx.now);
    }

    pub(super) fn on_background(&mut self, cx: &mut EventCx) {
        if self.sync(cx.now) {
            cx.redraw();
        }
        if let Some(error) = self.env.net.take_errors().pop() {
            cx.toast_error(format::net_error(error, cx.l10n));
        }
    }

    /// Re-reads the SSH status while Wi-Fi is still connecting, and once
    /// after a wake. Nothing otherwise.
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.ssh_recheck.due(&self.state)
    }

    pub(super) fn on_tick(&mut self, cx: &mut EventCx) {
        let was_active = self.ssh_recheck.active(&self.state);
        if !self.ssh_recheck.take_due(cx.now, &self.state) {
            return;
        }
        let before = self.state.ssh.clone();
        let ssh = self.env.net.read_ssh();
        if self.state.ssh_pending.is_none() && self.state.wifi_pending.is_none() {
            self.state.ssh = ssh;
        }
        self.env.store.remember_hostname(self.state.ssh.hostname.as_deref());
        if self.state.ssh != before || self.ssh_recheck.active(&self.state) != was_active {
            cx.redraw();
        }
    }

    pub(super) fn on_sleep(&mut self) {
        self.ssh_recheck.on_sleep();
    }
}

/// Wi-Fi off, on, or Automatic, with a line that explains the one chosen, or
/// says what Wi-Fi is doing.
pub(super) struct WifiPage {
    net: Net,
}

impl WifiPage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        Self { net: Net::new(env, opened) }
    }

    /// The mode that is black: the one being switched to, too. In Automatic mode
    /// it stays that one while the quick settings tile keeps Wi-Fi on.
    fn chosen(&self) -> Option<Mode> {
        let state = &self.net.state;
        Mode::of(state.wifi_auto, state.wifi_pending.or(state.wifi))
    }

    /// Saves whether Wi-Fi is Automatic, and switches it where it isn't as
    /// chosen.
    fn choose(&mut self, mode: Mode, cx: &mut EventCx) {
        let auto = mode == Mode::Automatic;
        let store = &self.net.env.store;
        // The setting, not the keeper: a launcher too old for Automatic mode
        // leaves it saved, and it would come back with the next one.
        if store.settings().wifi_auto != auto && !save(store, cx, "settings-what-auto-wifi", |s| s.wifi_auto = auto) {
            return;
        }
        let keeper = store.wifi();
        keeper.set_auto(auto);
        // SSH holds Wi-Fi in Automatic mode only.
        keeper.keep(ssh::SSH_HOLD, self.net.state.ssh.running);
        self.net.sync(cx.now);
        let net = &self.net;
        match mode {
            // It was on until the next sleep: only while it is needed again.
            Mode::Automatic if net.state.wifi_manual => drop(net.env.net.set_wifi(false)),
            Mode::Automatic => {}
            // Off again would only make Bluetooth drop out.
            Mode::Off | Mode::On if net.state.wifi == Some(mode == Mode::On) => {}
            Mode::Off | Mode::On => drop(net.env.net.set_wifi(mode == Mode::On)),
        }
        self.net.sync(cx.now);
    }

    /// What Wi-Fi is doing, where the choice doesn't say it.
    fn status(&self, l10n: L10n) -> Option<String> {
        let state = &self.net.state;
        let device = || [("device", crate::platform::device_name().into())];
        Some(match (state.wifi_pending, state.wifi) {
            (Some(true), _) => l10n.t("wifi-note-turning-on").into_owned(),
            (Some(false), _) => l10n.t("wifi-note-turning-off").into_owned(),
            (None, None) if state.probing => l10n.t("wifi-note-checking").into_owned(),
            (None, None) => l10n.t("wifi-note-unknown").into_owned(),
            (None, Some(true)) if state.wifi_manual => l10n.fmt("wifi-note-until-sleep", &device()),
            (None, Some(true)) if state.ssh.running && !state.wifi_auto => l10n.t("wifi-note-on-ssh").into_owned(),
            (None, Some(_)) => return None,
        })
    }
}

impl Page for WifiPage {
    fn id(&self) -> PageId {
        PageId::Wifi
    }

    fn sections(&self) -> Vec<Section> {
        let store = &self.net.env.store;
        let l10n = store.l10n();
        let modes = if store.wifi().auto_available() { &MODES[..] } else { &MODES[..2] };
        let chosen = self.chosen();
        let about = |mode: Mode| l10n.t(mode.about()).into_owned();
        let note = self.status(l10n).or_else(|| chosen.map(about)).unwrap_or_default();
        let keywords = ["wifi-kw-wifi", "wifi-kw-auto"].into_iter().flat_map(|key| l10n.keywords(key));
        vec![Section::new(vec![
            Row::choice(
                "wifi",
                "",
                modes.iter().map(|mode| l10n.t(mode.name())),
                modes.iter().position(|&mode| Some(mode) == chosen),
            )
            .columns(1)
            .waiting(self.net.switching())
            .search(l10n.t("wifi-auto-label"))
            .keywords(keywords)
            // The panel stays as high whatever is chosen.
            .note(note)
            .variants(modes.iter().map(|&mode| about(mode))),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        self.net.sync(cx.now);
        if let ("wifi", RowEvent::Choose(i)) = (id, event)
            && let Some(&mode) = MODES.get(i)
            && !self.net.switching()
        {
            self.choose(mode, cx);
        }
        Action::None
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        self.net.on_background(cx);
    }

    fn deadline(&self) -> Option<Instant> {
        self.net.deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        self.net.on_tick(cx);
        Action::None
    }

    fn on_sleep(&mut self) {
        self.net.on_sleep();
    }

    fn busy(&self) -> bool {
        self.net.switching()
    }

    fn can_auto_turn(&self) -> bool {
        !self.net.switching()
    }
}

/// The note under the SSH switch. `rechecking`: Wi-Fi is on but still
/// connecting, and the row is waiting for it (see SSH_RECHECK).
fn ssh_note(pending: Option<bool>, s: &ssh::Status, wifi: Option<bool>, rechecking: bool, l10n: L10n) -> String {
    match pending {
        Some(true) => return l10n.t("ssh-note-starting").into_owned(),
        Some(false) => return l10n.t("ssh-note-stopping").into_owned(),
        None => {}
    }
    if !s.running {
        return match s.unavailable {
            Some(why) => format::ssh_unavailable(why, l10n),
            None => l10n.fmt("ssh-note-off", &[("device", crate::platform::device_name().into())]),
        };
    }
    match (&s.hostname, &s.address) {
        (Some(host), Some(ip)) => l10n.fmt(
            "ssh-note-host-ip",
            &[("port", ssh::PORT.into()), ("host", host.as_str().into()), ("ip", ip.as_str().into())],
        ),
        (None, Some(ip)) => l10n.fmt("ssh-note-ip", &[("port", ssh::PORT.into()), ("ip", ip.as_str().into())]),
        (_, None) if wifi == Some(true) && rechecking => l10n.t("ssh-note-waiting-wifi").into_owned(),
        (_, None) if wifi == Some(true) => {
            l10n.fmt("ssh-note-no-wifi-connection", &[("device", crate::platform::device_name().into())])
        }
        (_, None) => l10n.t("ssh-note-no-network").into_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::advanced::AdvancedPage;
    use super::super::testing::{Held, draw, settle, tap};
    use super::super::tests::Bench;
    use super::*;
    use crate::geom::Rect;
    use crate::platform::Waker;
    use crate::platform::wifi::Keeper;
    use crate::screens::Screen;
    use crate::screens::top_drawer::DrawerWorker;
    use crate::screens::top_drawer::tests::FakeNet;
    use crate::ui::theme::Theme;
    use std::sync::Arc;
    use std::time::Duration;

    /// Settings with the Wi-Fi panel open, switching `ops`.
    fn wifi_bench(ops: &Arc<FakeNet>, keeper: Keeper) -> (Bench, Store, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let keeper = Arc::new(keeper);
        let store = Store::at(dir.path().join("data")).with_wifi(keeper.clone());
        let waker = Waker::new(|| {});
        let net = Arc::new(DrawerWorker::new(ops.clone(), keeper, waker.clone()));
        let env = Env { store: store.clone(), waker, net, open_book: None, library: None, book: None };
        let mut bench = Bench::with_env(env, PageId::Wifi);
        idle(&mut bench, &store);
        (bench, store, dir)
    }

    fn idle(b: &mut Bench, store: &Store) {
        assert!(store.wifi().wait_idle(Duration::from_secs(5)));
        b.settle();
        // What finished after that.
        assert!(store.wifi().wait_idle(Duration::from_secs(5)));
        b.settle();
    }

    /// The line under the choices.
    fn note(b: &Bench) -> String {
        let sections = b.frame.top_page().unwrap().sections();
        sections[0].rows[0].note.clone().unwrap_or_default()
    }

    /// Off, On and Automatic: what each saves and does, and the line that
    /// explains it. Off stops SSH first.
    #[test]
    fn wifi_is_off_on_or_automatic() {
        let ops = Arc::new(FakeNet::new(true, true));
        let (mut b, store, _dir) = wifi_bench(&ops, Keeper::new(ops.clone(), true));
        // As the app does when it starts.
        store.wifi().keep(ssh::SSH_HOLD, true);
        assert_eq!(b.chosen("wifi"), Some(2));
        let (off, on, auto) =
            ("Stays off until you turn it on.", "Stays on.", "Turns on only when something needs it. Saves battery.");
        assert_eq!(note(&b), auto);
        for (mode, says, calls) in [
            // It is on already, and SSH says what Off would end.
            (1, "On. Turning Wi-Fi off also stops SSH.", &[][..]),
            (0, off, &["ssh stop", "wifi false"]),
            // It is off already.
            (0, off, &[]),
            (1, on, &["wifi true"]),
            (2, auto, &[]),
        ] {
            ops.calls.lock().unwrap().clear();
            b.choose("wifi", mode);
            idle(&mut b, &store);
            assert_eq!((b.chosen("wifi"), note(&b).as_str()), (Some(mode), says));
            assert_eq!(ops.calls(), calls, "{mode}");
            assert_eq!((store.settings().wifi_auto, store.wifi().auto()), (mode == 2, mode == 2));
        }
    }

    /// The quick settings tile turns Wi-Fi on until the next sleep: the choice
    /// stays Automatic, and choosing it again ends that.
    #[test]
    fn automatic_again_ends_what_the_tile_turned_on() {
        let ops = Arc::new(FakeNet::new(false, false));
        let (mut b, store, _dir) = wifi_bench(&ops, Keeper::new(ops.clone(), true));
        store.wifi().set_manual(true);
        idle(&mut b, &store);
        assert_eq!(b.chosen("wifi"), Some(2));
        assert!(note(&b).ends_with("sleeps, then Automatic."), "{}", note(&b));
        b.choose("wifi", 2);
        idle(&mut b, &store);
        assert!(!store.wifi().status().manual && store.wifi().auto());
        assert_eq!(note(&b), "Turns on only when something needs it. Saves battery.");
    }

    /// While it switches, the new choice is black and a tap does nothing; a
    /// turn of the screen waits.
    #[test]
    fn a_switch_under_way_holds_the_choice() {
        let ops = Arc::new(FakeNet::new(false, false));
        let (mut b, store, _dir) = wifi_bench(&ops, Keeper::new(ops.clone(), false));
        let gate = ops.gated();
        b.choose("wifi", 1);
        assert_eq!((b.chosen("wifi"), note(&b).as_str()), (Some(1), "Turning on…"));
        assert!(b.frame.busy() && !b.frame.can_auto_turn());
        b.choose("wifi", 2);
        assert!(!store.wifi().auto());
        gate.send(()).unwrap();
        idle(&mut b, &store);
        assert!(b.frame.can_auto_turn());
        assert_eq!((b.chosen("wifi"), ops.calls()), (Some(1), vec!["wifi true".into()]));
    }

    #[test]
    fn a_launcher_without_automatic_offers_off_and_on() {
        let ops = Arc::new(FakeNet::new(true, false));
        let (b, store, _dir) = wifi_bench(&ops, Keeper::new(ops.clone(), true).without_auto());
        assert_eq!(b.frame.panel().unwrap().tiles().count(), 2);
        assert_eq!((b.chosen("wifi"), summary(&store).as_str()), (Some(1), "On"));
    }

    #[test]
    fn ssh_switch_runs_through_the_shared_worker() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let ops = Arc::new(FakeNet::new(true, false));
        let waker = Waker::new(|| {});
        let worker = Arc::new(DrawerWorker::new(ops.clone(), ops.keeper(), waker.clone()));
        let env = Env { store: store.clone(), waker, net: worker.clone(), open_book: None, library: None, book: None };
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        let mut page = Held::new(&t, screen, env.clone(), AdvancedPage::new(env, true));
        draw(&mut *page, &t, screen);

        let hostname = store.settings().hostname;
        let gate = ops.gated();
        let switch = page.control("ssh");
        tap(&mut *page, &t, screen, switch);
        // The tap returns immediately; the worker thread is blocked on the gate.
        assert_eq!(page.page().net().state.ssh_pending, Some(true));
        assert!(page.busy() && !page.can_auto_turn());
        assert!(ops.calls().is_empty(), "SSH start runs off the UI thread");

        gate.send(()).unwrap();
        settle(&mut *page, &t, screen);
        assert!(!page.busy() && page.page().net().state.ssh.running && page.page().net().state.ssh_pending.is_none());
        assert_eq!(ops.calls(), [format!("ssh start {hostname}")]);
        assert_eq!(store.settings().hostname, "verso-2", "claimed hostname is remembered");

        draw(&mut *page, &t, screen);
        let switch = page.control("ssh");
        tap(&mut *page, &t, screen, switch);
        assert_eq!(page.page().net().state.ssh_pending, Some(false));
        gate.send(()).unwrap();
        settle(&mut *page, &t, screen);
        assert!(!page.busy() && !page.page().net().state.ssh.running && page.page().net().state.ssh_pending.is_none());
        assert_eq!(ops.calls(), [format!("ssh start {hostname}"), "ssh stop".into()]);
    }

    fn on(address: Option<&str>, hostname: Option<&str>) -> ssh::Status {
        ssh::Status {
            running: true,
            unavailable: None,
            address: address.map(str::to_owned),
            hostname: hostname.map(str::to_owned),
        }
    }
    #[test]
    fn ssh_note_waits_for_wifi_to_connect() {
        let status = on(None, None);
        let l10n = L10n::default();
        assert_eq!(ssh_note(None, &status, Some(true), true, l10n), "On. Waiting for Wi-Fi to connect…");
        assert!(ssh_note(None, &status, Some(true), false, l10n).contains("Wi-Fi hasn’t connected"));
        assert!(ssh_note(None, &status, Some(false), true, l10n).contains("Turn on Wi-Fi"));
        assert!(ssh_note(None, &status, None, true, l10n).contains("Turn on Wi-Fi"));
    }

    #[test]
    fn ssh_note_shows_how_to_connect() {
        let l10n = L10n::default();
        let named = ssh_note(None, &on(Some("192.168.1.42"), Some("verso")), Some(true), false, l10n);
        assert!(named.starts_with("ssh -p 2222 root@verso.local\nor root@192.168.1.42."));
        let unnamed = ssh_note(None, &on(Some("192.168.1.42"), None), Some(true), true, l10n);
        assert!(unnamed.starts_with("ssh -p 2222 root@192.168.1.42\n"));
        assert_eq!(ssh_note(Some(true), &on(None, None), Some(true), true, l10n), "Starting…");
    }
}
