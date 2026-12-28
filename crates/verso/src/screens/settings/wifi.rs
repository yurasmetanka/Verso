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
use crate::store::{Settings, Store};

use super::model::{Page, Row, RowEvent, RowId, Section};
use super::{Env, PageId, save};

/// The row's value: Automatic, On or Off; nothing while it isn't known.
pub(super) fn summary(s: &Settings, store: &Store) -> String {
    let key = match store.wifi().status().enabled() {
        _ if s.wifi_auto => "wifi-automatic",
        Some(true) => "switch-on",
        Some(false) => "switch-off",
        None => return String::new(),
    };
    store.l10n().t(key).into_owned()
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

/// Wi-Fi, and the mode where it is only on while something needs it.
pub(super) struct WifiPage {
    net: Net,
}

impl WifiPage {
    pub(super) fn new(env: Env, opened: bool) -> Self {
        Self { net: Net::new(env, opened) }
    }

    /// What Wi-Fi is doing, where the switches don't say it.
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
        let state = &self.net.state;
        let available = store.wifi().auto_available();
        let about = match available {
            true => l10n.fmt("wifi-auto-note", &[("device", crate::platform::device_name().into())]),
            false => l10n.t("wifi-auto-note-later").into_owned(),
        };
        let note = self.status(l10n).unwrap_or_else(|| about.clone());
        vec![Section::new(vec![
            Row::switch("wifi", l10n.t("switch-on"), wifi_switch_on(state))
                .enabled(state.wifi.is_some())
                .waiting(state.wifi_pending.is_some())
                .search("Wi-Fi")
                .keywords(l10n.keywords("wifi-kw-wifi")),
            Row::switch("wifi_auto", l10n.t("wifi-automatic"), state.wifi_auto)
                .enabled(available)
                .search(l10n.t("wifi-auto-label"))
                .keywords(l10n.keywords("wifi-kw-auto")),
            // The panel stays as high while Wi-Fi switches.
            Row::text("note", note).variants([about]),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if self.net.switching() {
            return Action::None;
        }
        match (id, event) {
            ("wifi", RowEvent::Switch(on)) => {
                self.net.env.net.set_wifi(on);
                self.net.sync(cx.now);
            }
            ("wifi_auto", RowEvent::Switch(on)) => {
                let store = &self.net.env.store;
                if save(store, cx, "settings-what-auto-wifi", |s| s.wifi_auto = on) {
                    let keeper = store.wifi();
                    keeper.set_auto(on);
                    // SSH holds Wi-Fi in Automatic mode only.
                    keeper.keep(ssh::SSH_HOLD, self.net.state.ssh.running);
                }
                self.net.sync(cx.now);
            }
            _ => {}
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

/// The Wi-Fi switch: in Automatic mode the reader's own hold (Wi-Fi a
/// feature turned on leaves it off), otherwise whether Wi-Fi is on.
fn wifi_switch_on(net: &NetState) -> bool {
    if net.wifi_auto { net.wifi_manual } else { net.wifi_pending.or(net.wifi).unwrap_or(false) }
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
            None => l10n.fmt("ssh-note-developers", &[("port", ssh::PORT.into())]),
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
    use super::super::testing::Held;
    use super::super::testing::{draw, env, tap};
    use super::*;
    use crate::geom::Rect;
    use crate::screens::Screen;
    use crate::ui::theme::Theme;

    /// Automatic Wi-Fi saves the mode and tells the keeper; a switch
    /// in progress holds a turn of the screen.
    #[test]
    fn automatic_wifi_switch_saves_the_mode_and_tells_the_keeper() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
        let mut page = Held::new(&t, screen, env(&store), WifiPage::new(env(&store), true));
        draw(&mut *page, &t, screen);
        assert!(store.wifi().auto());
        for on in [false, true] {
            let switch = page.control("wifi_auto");
            tap(&mut *page, &t, screen, switch);
            assert_eq!(
                (store.settings().wifi_auto, store.wifi().auto(), page.page().net.state.wifi_auto),
                (on, on, on)
            );
            draw(&mut *page, &t, screen);
        }
        assert!(page.can_auto_turn());
        page.page_mut().net.state.wifi_pending = Some(true);
        assert!(!page.can_auto_turn() && page.busy());
    }

    #[test]
    fn ssh_switch_runs_through_the_shared_worker() {
        use super::super::testing::settle;
        use crate::platform::Waker;
        use crate::screens::top_drawer::DrawerWorker;
        use crate::screens::top_drawer::tests::FakeNet;
        use std::sync::Arc;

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
