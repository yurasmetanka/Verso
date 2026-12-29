//! The panels of the page Sync server: which server and whether it is used at
//! all, when places go both ways, what goes with them, and how a book is found
//! there. What a row of the page says about each is here too.
use std::borrow::Cow;

use crate::i18n::L10n;
use crate::screens::{Action, EventCx};
use crate::store::{Settings, Store};
use crate::sync::kosync::is_plain_http;
use crate::sync::service::Job;
use crate::sync::{Config, Direction, Matching, Preset, SEND_EVERY, WifiRule};

use super::super::model::{Page, Row, RowEvent, RowId, Section};
use super::super::{PageId, listed, save};
use super::{cancel_sign_in, highlights_unsupported, index};

/// The servers, in the panel's order.
const PRESETS: [Preset; 5] = [Preset::BookOrbit, Preset::Koreader, Preset::CrossPoint, Preset::Readest, Preset::Other];

/// The server's name: "BookOrbit", "KOReader", "CrossPoint", "Readest" or
/// "Another".
pub(in crate::screens::settings) fn server_name(preset: Preset, l10n: L10n) -> Cow<'static, str> {
    match preset {
        Preset::BookOrbit => "BookOrbit".into(),
        Preset::Koreader => "KOReader".into(),
        Preset::CrossPoint => "CrossPoint".into(),
        Preset::Readest => "Readest".into(),
        Preset::Other => l10n.t("sync-preset-another"),
    }
}

/// The server's name, or Off.
pub(in crate::screens::settings) fn server_value(s: &Settings, l10n: L10n) -> String {
    let sync = &s.progress_sync;
    if sync.on { server_name(sync.preset, l10n) } else { l10n.t("switch-off") }.into_owned()
}

/// What the panel says about the chosen server. Another one is the reader's
/// own: they know.
fn server_note(preset: Preset) -> Option<&'static str> {
    match preset {
        Preset::BookOrbit => Some("sync-bookorbit-note"),
        Preset::Koreader => Some("sync-koreader-note"),
        Preset::CrossPoint => Some("sync-crosspoint-library-note"),
        Preset::Readest => Some("sync-readest-note"),
        Preset::Other => None,
    }
}

/// Which server books sync with. Off keeps all that is set for it.
pub(in crate::screens::settings) struct ServerPage {
    store: Store,
}

impl ServerPage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for ServerPage {
    fn id(&self) -> PageId {
        PageId::SyncServer
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let sync = self.store.settings().progress_sync;
        let off = l10n.t("sync-off-note");
        let texts = PRESETS.into_iter().filter_map(server_note).map(|key| l10n.t(key)).chain([off.clone()]);
        let note = if sync.on { server_note(sync.preset).map_or("".into(), |key| l10n.t(key)) } else { off };
        vec![Section::new(vec![
            Row::choice("off", "", [l10n.t("switch-off")], (!sync.on).then_some(0))
                .search(l10n.t("sync-server-label"))
                .keywords(l10n.keywords("sync-kw-sync")),
            Row::choice(
                "preset",
                "",
                PRESETS.map(|preset| server_name(preset, l10n)),
                sync.on.then(|| index(&PRESETS, &sync.preset)),
            )
            .columns(2)
            .search(l10n.t("sync-server-search"))
            .keywords(l10n.keywords("sync-server-kw-preset")),
            // Room for the longest, so the tiles stay where they are.
            Row::text("note", note).variants(texts),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let RowEvent::Choose(i) = event else { return Action::None };
        let before = self.store.settings().progress_sync;
        let saved = save(&self.store, cx, "settings-what-sync-server", |s| match id {
            "off" => s.progress_sync.on = false,
            // Each server keeps its own login.
            _ => {
                s.progress_sync.on = true;
                s.progress_sync.use_server(PRESETS[i]);
            }
        });
        let sync = self.store.settings().progress_sync;
        if saved && (sync.on, sync.preset) != (before.on, before.preset) {
            cancel_sign_in(&self.store);
        }
        Action::None
    }
}

/// Whether Verso looks for a newer place when a book opens, and when the
/// device wakes. A check on Manual, as a setting from before these two were all
/// there is, does neither.
pub(super) fn checks(sync: &Config) -> (bool, bool) {
    let auto = sync.check == Direction::Automatic;
    (auto && sync.check_on_open, auto && sync.check_on_wake)
}

pub(super) fn set_checks(sync: &mut Config, (open, wake): (bool, bool)) {
    sync.check = if open || wake { Direction::Automatic } else { Direction::Manual };
    (sync.check_on_open, sync.check_on_wake) = (open, wake);
}

/// "Automatic", "Manual", or what happens by itself: "Opening, closing".
pub(in crate::screens::settings) fn when_summary(s: &Settings, l10n: L10n) -> String {
    let sync = &s.progress_sync;
    let (open, wake) = checks(sync);
    let send = sync.send == Direction::Automatic;
    match (open, wake, send) {
        (true, true, true) => l10n.t("sync-dir-auto").into_owned(),
        (false, false, false) => l10n.t("sync-dir-manual").into_owned(),
        _ => listed(
            [(open, "sync-when-opening"), (wake, "sync-when-waking"), (send, "sync-when-closing")]
                .map(|(on, key)| on.then(|| l10n.t(key).into_owned())),
        ),
    }
}

const WIFI_RULES: [WifiRule; 5] =
    [WifiRule::Never, WifiRule::Battery10, WifiRule::Battery20, WifiRule::Battery30, WifiRule::Always];

/// When places go both ways without being asked: what is off waits for Sync
/// now.
pub(in crate::screens::settings) struct WhenPage {
    store: Store,
}

impl WhenPage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for WhenPage {
    fn id(&self) -> PageId {
        PageId::SyncWhen
    }

    fn panel_mm(&self) -> f32 {
        super::super::panel::WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let s = self.store.settings();
        let sync = &s.progress_sync;
        let (open, wake) = checks(sync);
        let send = sync.send == Direction::Automatic;
        let wake_name = l10n.fmt("sync-opt-check-wake", &[("device", crate::platform::device_name().into())]);
        let often = SEND_EVERY.map(|minutes| match minutes {
            0 => l10n.t("switch-off"),
            minutes => l10n.count("sync-every-minutes", minutes as usize).into(),
        });
        let wifi_names =
            [l10n.t("sync-opt-never"), "10%".into(), "20%".into(), "30%".into(), l10n.t("sync-opt-always")];
        let wifi_auto = s.wifi_auto && self.store.wifi().auto_available();
        let mut wifi = Row::choice("wifi", "", wifi_names, Some(index(&WIFI_RULES, &sync.wifi)))
            .enabled(wifi_auto)
            .search(l10n.t("sync-opt-turn-wifi"))
            .keywords(l10n.keywords("sync-opt-kw-wifi"));
        if !wifi_auto {
            wifi = wifi.note(l10n.t("sync-opt-wifi-manual-note-place"));
        }
        vec![
            Section::labelled(
                l10n.t("sync-get-label"),
                vec![
                    Row::switch("check_on_open", l10n.t("sync-get-open"), open)
                        .half()
                        .search(l10n.t("sync-opt-check-open"))
                        .keywords(l10n.keywords("sync-opt-kw-check-open")),
                    Row::switch("check_on_wake", l10n.t("sync-get-wake"), wake)
                        .half()
                        .search(wake_name)
                        .keywords(l10n.keywords("sync-opt-kw-check-wake")),
                ],
            ),
            Section::labelled(
                l10n.t("sync-send-label"),
                vec![
                    Row::switch("send", l10n.t("sync-send-closing"), send)
                        .search(l10n.t("sync-send-label"))
                        .keywords(l10n.keywords("sync-kw-send")),
                ],
            ),
            Section::labelled(
                l10n.t("sync-send-reading-label"),
                vec![
                    Row::choice("send_every", "", often, Some(index(&SEND_EVERY, &sync.send_every)))
                        .columns(2)
                        .enabled(send)
                        .search(l10n.t("sync-opt-send-reading"))
                        .keywords(l10n.keywords("sync-opt-kw-send-every")),
                ],
            ),
            Section::labelled(l10n.t("sync-wifi-label"), vec![wifi]),
        ]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        save(&self.store, cx, "settings-what-sync-options", |s| {
            let sync = &mut s.progress_sync;
            let (open, wake) = checks(sync);
            match (id, event) {
                ("check_on_open", RowEvent::Switch(on)) => set_checks(sync, (on, wake)),
                ("check_on_wake", RowEvent::Switch(on)) => set_checks(sync, (open, on)),
                ("send", RowEvent::Switch(on)) => {
                    sync.send = if on { Direction::Automatic } else { Direction::Manual };
                }
                ("send_every", RowEvent::Choose(i)) => sync.send_every = SEND_EVERY[i],
                ("wifi", RowEvent::Choose(i)) => sync.wifi = WIFI_RULES[i],
                _ => {}
            }
        });
        Action::None
    }
}

/// The server takes more than places.
fn takes_more(preset: Preset) -> bool {
    matches!(preset, Preset::CrossPoint | Preset::Readest | Preset::Other)
}

/// "Place, highlights".
pub(in crate::screens::settings) fn send_summary(s: &Settings, l10n: L10n) -> String {
    let sync = &s.progress_sync;
    let more = takes_more(sync.preset);
    listed([
        Some(l10n.t("sync-send-place").into_owned()),
        (more && sync.send_highlights()).then(|| l10n.t("sync-send-value-highlights").into_owned()),
        (more && sync.send_details()).then(|| l10n.t("sync-send-value-details").into_owned()),
    ])
}

/// What goes to the server with a place.
pub(in crate::screens::settings) struct SendPage {
    store: Store,
    /// `highlights_unsupported` when last looked at.
    unsupported: bool,
}

impl SendPage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { unsupported: highlights_unsupported(&store), store }
    }
}

impl Page for SendPage {
    fn id(&self) -> PageId {
        PageId::SyncSend
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let sync = self.store.settings().progress_sync;
        let mut rows = Vec::new();
        let more = takes_more(sync.preset);
        if more {
            rows.push(
                Row::switch("send_highlights", l10n.t("sync-send-highlights-tile"), sync.send_highlights())
                    .search(l10n.t("sync-send-highlights"))
                    .keywords(l10n.keywords("sync-server-kw-highlights")),
            );
            rows.push(
                Row::switch("send_details", l10n.t("sync-send-details-tile"), sync.send_details())
                    .search(l10n.t("sync-send-details"))
                    .keywords(l10n.keywords("sync-server-kw-details")),
            );
        }
        let first = match sync.preset {
            _ if !more => "sync-send-only-place",
            _ if self.unsupported => "sync-send-highlights-unsupported",
            _ => "sync-send-with-place",
        };
        let open = !sync.preset.fixed_address() && is_plain_http(sync.address.trim());
        let notes = [
            Some(first),
            (sync.preset == Preset::Readest).then_some("sync-send-highlights-readest-note"),
            open.then_some("sync-send-not-encrypted"),
        ];
        let note = notes.into_iter().flatten().map(|key| l10n.t(key)).collect::<Vec<_>>().join(" ");
        rows.push(Row::text("note", note));
        vec![Section::new(rows)]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let store = &self.store;
        match (id, event) {
            ("send_details", RowEvent::Switch(on)) => {
                save(store, cx, "settings-what-sync-server", |s| s.progress_sync.set_send_details(on));
            }
            // After the setting is saved, and only off-to-on: highlights from
            // before go with the next sends.
            ("send_highlights", RowEvent::Switch(on)) => {
                let was_on = store.settings().progress_sync.send_highlights();
                if save(store, cx, "settings-what-sync-server", |s| s.progress_sync.set_send_highlights(on))
                    && on
                    && !was_on
                {
                    store.sync().send(Job::HighlightsOn);
                }
            }
            _ => {}
        }
        Action::None
    }

    /// Highlights go after places, so what the server says to them can come
    /// later.
    fn on_background(&mut self, cx: &mut EventCx) {
        let unsupported = highlights_unsupported(&self.store);
        if std::mem::replace(&mut self.unsupported, unsupported) != unsupported {
            cx.redraw();
        }
    }
}

const MATCHINGS: [(Matching, &str); 2] =
    [(Matching::Contents, "sync-match-contents"), (Matching::Filename, "sync-match-filename")];

pub(in crate::screens::settings) fn match_summary(s: &Settings, l10n: L10n) -> String {
    let matching = s.progress_sync.matching;
    MATCHINGS.iter().find(|m| m.0 == matching).map(|m| l10n.t(m.1).into_owned()).unwrap_or_default()
}

/// How the server tells which book is which.
pub(in crate::screens::settings) struct MatchPage {
    store: Store,
}

impl MatchPage {
    pub(in crate::screens::settings) fn new(store: Store) -> Self {
        Self { store }
    }
}

impl Page for MatchPage {
    fn id(&self) -> PageId {
        PageId::SyncMatch
    }

    fn sections(&self) -> Vec<Section> {
        let l10n = self.store.l10n();
        let matching = self.store.settings().progress_sync.matching;
        vec![Section::new(vec![
            Row::choice("matching", "", MATCHINGS.map(|m| l10n.t(m.1)), MATCHINGS.iter().position(|m| m.0 == matching))
                .columns(1)
                .note(l10n.t("sync-opt-match-note"))
                // Search finds it by the panel's own name.
                .search(""),
        ])]
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        if let ("matching", RowEvent::Choose(i)) = (id, event) {
            save(&self.store, cx, "settings-what-sync-options", |s| s.progress_sync.matching = MATCHINGS[i].0);
        }
        Action::None
    }
}
