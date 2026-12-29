//! The page Sync server and its panels: an old setting behaves as it did, Off
//! keeps everything, the address and the login are typed one after the other
//! with the password saved only as its MD5, and the test and Sync now answer
//! on the page, Sync now checking the book the reader has open.
use super::panels::{checks, set_checks};
use super::*;
use crate::net::tests::{Reply as NetReply, Server};
use crate::platform::TextInput;
use crate::screens::Screen;
use crate::screens::settings::model::Kind;
use crate::screens::settings::testing::Held;
use crate::screens::settings::testing::{draw, env, tap, type_text, with_cx};
use crate::screens::settings::tests::Bench;
use crate::sync::service::tests::{Setup, setup_with};
use crate::sync::service::{Reply, SignInStep};
use crate::sync::{Direction, ReadestLogin, WifiRule};
use crate::ui::theme::Theme;
use std::time::Duration;

/// The page as the old harness holds it, for what goes on under its rows.
fn server_page(store: &Store) -> (Theme, Rect, Held<ServerSettingsPage>) {
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
    let mut page = Held::new(&t, screen, env(store), ServerSettingsPage::new(env(store)));
    draw(&mut *page, &t, screen);
    (t, screen, page)
}

fn row_of<P: Page>(page: &Held<P>, id: RowId) -> Row {
    let sections = page.page().sections();
    sections.into_iter().flat_map(|s| s.rows).find(|r| r.id == id).expect(id)
}

/// A tap on row `id`.
fn press(page: &mut Held<ServerSettingsPage>, id: RowId) {
    assert!(row_of(page, id).enabled, "{id}");
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1272, 1696));
    with_cx(&t, screen, &mut false, |cx| {
        page.page_mut().on_row(id, RowEvent::Tap, cx);
    });
}

/// The line under row `id`.
fn sub<P: Page>(page: &Held<P>, id: RowId) -> Option<String> {
    let Kind::Link { sub, .. } = row_of(page, id).kind else { panic!("{id} is a link") };
    sub
}

/// The row `id` of the page or panel on top.
fn top_row(b: &Bench, id: RowId) -> Row {
    let sections = b.frame.top_page().expect("a page").sections();
    sections.into_iter().flat_map(|s| s.rows).find(|r| r.id == id).expect(id)
}

/// The line under the row `id` of the list.
fn line(b: &Bench, name: &str) -> (String, String) {
    let (_, sub, value) = b.rows().into_iter().find(|(row, ..)| row == name).expect(name);
    (sub, value)
}

fn config(preset: Preset) -> Config {
    Config {
        on: true,
        preset,
        address: "https://sync.example".into(),
        username: "reader".into(),
        key: "5f4d".into(),
        ..Config::default()
    }
}

#[test]
fn the_address_and_the_login_are_typed_over_the_keys() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    store.update_settings(|s| s.progress_sync.on = true).unwrap();
    let mut b = Bench::new(&store, PageId::ServerSettings);
    assert_eq!(line(&b, "Address").1, "Not set");

    // One without a scheme gets https://; another scheme is refused.
    b.press("address");
    b.type_and_save("sync.example.lan:3000");
    assert_eq!(store.settings().progress_sync.address, "https://sync.example.lan:3000");
    b.press("address");
    assert!(!b.frame.can_auto_turn() && !b.frame.allows_top_drawer(), "typed text would be lost");
    let toast = b.type_and_save("ftp://sync.example.lan");
    assert_eq!(toast.as_deref(), Some("Start the address with https:// or http://"));
    assert!(b.frame.top_page().unwrap().typing().is_some(), "kept for fixing");
    b.type_and_save(" http://sync.example.lan:3000 ");
    assert_eq!(store.settings().progress_sync.address, "http://sync.example.lan:3000");
    assert!(b.frame.top_page().unwrap().typing().is_none());

    // The password comes after the name.
    b.press("login");
    b.type_and_save(" reader ");
    assert_eq!(store.settings().progress_sync.username, "reader");
    let typed = |b: &Bench| b.frame.top_page().unwrap().typing().map(|typing| typing.value().to_owned());
    assert_eq!(typed(&b).as_deref(), Some(""));
    assert_eq!(b.type_and_save("").as_deref(), Some("Enter a password"));
    b.type_and_save("hunter2");
    assert_eq!(typed(&b), None);
    let key = "2ab96390c7dbe3439de74d0c9b0b1767";
    assert_eq!(store.settings().progress_sync.key, key);
    let saved = std::fs::read_to_string(dir.path().join("data/settings.json")).unwrap();
    assert!(!saved.contains("hunter2"), "{saved}");

    // It is never shown again, and a name alone can be changed.
    b.press("login");
    b.type_and_save("another");
    assert_eq!(typed(&b).as_deref(), Some(""));
    b.type_and_save("");
    let sync = store.settings().progress_sync;
    assert_eq!((sync.username.as_str(), sync.key.as_str(), typed(&b)), ("another", key, None));
    // A tap beside the field saves nothing.
    b.press("address");
    let (t, screen) = (b.t.clone(), b.screen);
    type_text(&mut b.frame, &t, screen, TextInput::Insert("/more".into()));
    let row = b.frame.control("server");
    b.tap(row);
    assert_eq!((typed(&b), store.settings().progress_sync.address), (None, "http://sync.example.lan:3000".into()));
    assert!(b.frame.panel().is_none(), "the tap only put the field away");
    assert!(b.frame.can_auto_turn() && b.frame.allows_top_drawer());
}

/// Off grays the rest and keeps it; a server turns it on, with its own login.
#[test]
fn the_server_panel_turns_it_off_and_keeps_the_rest() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let login = Config { check: Direction::Manual, on: false, ..config(Preset::BookOrbit) };
    store.update_settings(|s| s.progress_sync = login.clone()).unwrap();
    let mut b = Bench::new(&store, PageId::ServerSettings);
    let used = |b: &Bench| {
        // These two wait for a login too, which each server has of its own.
        let ids = b.ids().into_iter().filter(|&id| !["server", "test", "sync_now"].contains(&id));
        let on: Vec<_> = ids.map(|id| top_row(b, id).enabled).collect();
        assert!(on.windows(2).all(|w| w[0] == w[1]), "all alike");
        on[0]
    };
    assert_eq!(line(&b, "Server").1, "Off");
    assert_eq!(line(&b, "Address").1, "https://sync.example", "grayed, not gone");
    assert!(!used(&b));

    b.press("server");
    assert_eq!((b.chosen("off"), b.chosen("preset")), (Some(0), None));
    // Koreader has its own address; Another takes one.
    for (i, preset, address) in [(1, Preset::Koreader, false), (4, Preset::Other, true), (0, Preset::BookOrbit, true)] {
        b.choose("preset", i);
        assert_eq!((b.chosen("off"), b.chosen("preset")), (None, Some(i)));
        let sync = store.settings().progress_sync;
        let name = if preset == login.preset { login.username.as_str() } else { "" };
        assert_eq!((sync.on, sync.preset, sync.username.as_str()), (true, preset, name));
        let page = Bench::new(&store, PageId::ServerSettings);
        assert_eq!(page.ids().contains(&"address"), address, "{preset:?}");
        assert!(used(&page), "{preset:?}");
    }
    b.choose("off", 0);
    assert_eq!(store.settings().progress_sync, login);
}

/// Every setting from before the new rows does what it did: a check on Manual
/// with its two switches on shows both off, and turning one on turns only that
/// one on.
#[test]
fn old_sync_settings_behave_as_before() {
    use Direction::{Automatic as A, Manual as M};
    for (check, open, wake, shown) in [
        (A, true, true, (true, true)),
        (A, true, false, (true, false)),
        (A, false, true, (false, true)),
        (A, false, false, (false, false)),
        (M, true, true, (false, false)),
        (M, false, true, (false, false)),
    ] {
        let old = Config { check, check_on_open: open, check_on_wake: wake, ..config(Preset::Other) };
        // What the service asks.
        let does =
            |c: &Config| (c.checks_automatically() && c.check_on_open, c.checks_automatically() && c.check_on_wake);
        assert_eq!((checks(&old), does(&old)), (shown, shown), "{check:?} {open} {wake}");
        for want in [(true, false), (false, true), (true, true), (false, false)] {
            let mut new = old.clone();
            set_checks(&mut new, want);
            assert_eq!((checks(&new), does(&new)), (want, want), "{check:?} {open} {wake} to {want:?}");
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let value = |change: &dyn Fn(&mut Config)| {
        store.update_settings(|s| change(&mut s.progress_sync)).unwrap();
        PageId::SyncWhen.summary(&store)
    };
    assert_eq!(value(&|_| {}), "Automatic");
    assert_eq!(value(&|c| c.check = M), "Closing");
    assert_eq!(value(&|c| c.send = M), "Manual");
    assert_eq!(value(&|c| (c.check, c.check_on_wake) = (A, false)), "Opening");

    let mut b = Bench::new(&store, PageId::SyncWhen);
    b.press("check_on_open");
    b.press("check_on_wake");
    let sync = store.settings().progress_sync;
    assert_eq!((sync.check, sync.check_on_open, sync.check_on_wake), (A, false, true));
    // Sending on closing is what the minutes go with.
    assert!(!top_row(&b, "send_every").enabled);
    b.choose("send_every", 3);
    assert_eq!(store.settings().progress_sync.send_every, 5, "gray: a tap does nothing");
    b.press("send");
    b.choose("send_every", 3);
    b.choose("wifi", 0);
    let sync = store.settings().progress_sync;
    assert_eq!((sync.send, sync.send_every, sync.wifi), (A, 15, WifiRule::Never));
    // The Wi-Fi rule is Automatic Wi-Fi's.
    store.update_settings(|s| s.wifi_auto = false).unwrap();
    let wifi = top_row(&b, "wifi");
    assert!(!wifi.enabled && wifi.note.is_some_and(|n| n.contains("Automatic Wi-Fi")));

    let mut b = Bench::new(&store, PageId::SyncMatch);
    b.choose("matching", 1);
    assert_eq!(PageId::SyncMatch.summary(&store), "By the file name");
}

#[test]
fn a_test_and_sync_now_answer_on_the_page() {
    let sync = setup_with(Some(Direction::Manual), Box::new(|_, _, _| Ok(None)));
    let store = Store::at(sync.data.clone()).with_sync(sync.service.clone());
    // The service's login, so its result shows as this login's.
    let login = Config { check: Direction::Manual, send: Direction::Manual, ..config(Preset::Other) };
    store.update_settings(|s| s.progress_sync = Config { address: String::new(), ..login.clone() }).unwrap();
    let mut b = Bench::new(&store, PageId::ServerSettings);
    assert!(!top_row(&b, "test").enabled && !top_row(&b, "sync_now").enabled, "no address yet");
    store.update_settings(|s| s.progress_sync = login).unwrap();
    b.draw();
    b.press("test");
    assert_eq!(b.settle(), None, "the page says it");
    assert_eq!(sync.fake.requests(), ["check"]);
    assert_eq!(line(&b, "Test the connection").1, "Works");

    // Nothing to send and no book open: the service keeps no result of it.
    let said = |b: &Bench| top_row(b, "sync_now").note;
    b.press("sync_now");
    b.settle();
    assert_eq!(sync.fake.requests(), ["check"]);
    assert_eq!(said(&b).as_deref(), Some("Synced: just now"));

    // The reader's open book is checked too.
    sync.service.set_open(sync.book.clone(), 3);
    b.press("sync_now");
    b.settle();
    assert_eq!(sync.fake.requests(), ["check", "GET a.epub"]);
    assert!(matches!(&sync.service.take_pulls()[..], [Reply::Pulled { generation: 3, .. }]));
    assert_eq!(said(&b).as_deref(), Some("Synced: just now"));
    // "just now" moves on with the clock: the page ticks within a minute.
    let due = |b: &Bench| b.frame.top_page().unwrap().deadline();
    let first = due(&b).expect("the page ticks while it shows when it synced");
    assert!(first <= Instant::now() + Duration::from_secs(60));
    // It stays put, so it comes due: one worked out afresh on every call
    // would stay ahead of the clock and never tick.
    std::thread::sleep(Duration::from_millis(2));
    assert_eq!(due(&b), Some(first), "the deadline is stored, not recomputed");
    store.update_settings(|s| s.progress_sync.username = "other".into()).unwrap();
    let idle = "Sends places not sent yet and checks the open book.";
    assert_eq!(said(&b).as_deref(), Some(idle), "another login's result isn't shown");
    assert_eq!(due(&b), None, "no time shown, no tick");
    assert_eq!(line(&b, "Test the connection").1, "Works");
    b.draw();
    assert_eq!(line(&b, "Test the connection").1, "", "another login's test neither");
}

/// Sync now without Wi-Fi says so, though nothing was sent that could fail.
#[test]
fn sync_now_without_wifi_says_so() {
    let sync = setup_with(Some(Direction::Manual), Box::new(|_, _, _| Err(crate::sync::service::Offline)));
    let store = Store::at(sync.data.clone()).with_sync(sync.service.clone());
    store.update_settings(|s| s.progress_sync = config(Preset::Other)).unwrap();
    let mut b = Bench::new(&store, PageId::ServerSettings);
    b.press("sync_now");
    b.settle();
    assert_eq!(sync.fake.requests(), Vec::<String>::new());
    assert_eq!(top_row(&b, "sync_now").note.as_deref(), Some("Couldn’t reach the server. Last try: just now."));
}

/// A wrong login shows under Name and password, whether the test or a sync
/// found it; BookOrbit's points at its own sync login.
#[test]
fn a_wrong_login_shows_under_the_login() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let set = |preset| store.update_settings(|s| s.progress_sync = config(preset)).unwrap();
    set(Preset::Other);
    let (_, _, mut page) = server_page(&store);
    assert_eq!(sub(&page, "login"), None);
    page.page_mut().set_tested(Err(SyncError::Unauthorized));
    assert_eq!(sub(&page, "login").as_deref(), Some("Wrong username or password"));
    assert_eq!(sub(&page, "test").as_deref(), Some("Wrong username or password."));
    set(Preset::BookOrbit);
    page.page_mut().set_tested(Err(SyncError::Unauthorized));
    assert!(sub(&page, "login").is_some_and(|n| n.contains("Settings → KOReader in BookOrbit")));
    // An address with nothing behind it says so under the test alone.
    page.page_mut().set_tested(Err(SyncError::Network("dns error: very long transport detail".into())));
    assert_eq!((sub(&page, "login"), sub(&page, "test").as_deref()), (None, Some("Couldn’t reach the server.")));
    // Automatic sync stopped there.
    store.sync().set_status(Status { stopped: Some(config(Preset::BookOrbit).login()), ..Status::default() });
    assert!(sub(&page, "login").is_some());
    let note = row_of(&page, "sync_now").note;
    assert!(note.is_some_and(|n| n.starts_with("Wrong username or password.")));
}

/// A test in flight when the password is saved never lands: its answer, for the
/// old login, doesn't show as the new login's result. A fresh test after it
/// still does.
#[test]
fn a_test_in_flight_when_the_password_is_saved_never_lands() {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    let gate = Arc::new(AtomicBool::new(false));
    let sync = setup_with(
        Some(Direction::Manual),
        Box::new({
            let gate = gate.clone();
            move |_, _, _| {
                while !gate.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Ok(None)
            }
        }),
    );
    let store = Store::at(sync.data.clone()).with_sync(sync.service.clone());
    let login = Config { check: Direction::Manual, send: Direction::Manual, ..config(Preset::Other) };
    store.update_settings(|s| s.progress_sync = login).unwrap();
    let mut b = Bench::new(&store, PageId::ServerSettings);
    let tested = |b: &Bench| line(b, "Test the connection").1;
    b.press("test");
    assert_eq!(tested(&b), "Testing…");
    assert!(!b.frame.can_auto_turn());

    b.press("login");
    b.type_and_save("reader");
    b.type_and_save("new-password");
    assert_ne!(store.settings().progress_sync.key, "5f4d", "the new password was saved");
    gate.store(true, Ordering::SeqCst);
    b.settle();
    assert_eq!(tested(&b), "", "no result for the new login");
    b.press("test");
    b.settle();
    assert_eq!(tested(&b), "Works");
}

/// A 401's note shows while either direction is Automatic: that one waits
/// for a new login. With both Manual, nothing waits.
#[test]
fn the_stopped_note_shows_while_either_direction_is_automatic() {
    use Direction::{Automatic as A, Manual as M};
    let login = Config { address: "https://sync.example".into(), username: "reader".into(), ..Config::default() };
    let status = Status { stopped: Some(login.login()), ..Status::default() };
    for (check, send, stopped) in [(A, M, true), (M, A, true), (M, M, false)] {
        let sync = Config { on: true, check, send, ..login.clone() };
        let note = status_note(Some(&status), status.last_for(&sync), &sync, 0, L10n::default());
        assert_eq!(note.starts_with("Wrong username"), stopped, "{check:?} checking, {send:?} sending: {note}");
    }
    // Network errors stay concise rather than embedding raw transport text.
    let net_status = Status {
        last: Some((100, Err(SyncError::Network("dns error: very long transport detail".into())))),
        last_login: Some(login.login()),
        stopped: None,
        ..Default::default()
    };
    let sync = Config { on: true, ..login };
    assert_eq!(
        status_note(Some(&net_status), net_status.last_for(&sync), &sync, 110, L10n::default()),
        "Couldn’t reach the server. Last try: just now."
    );
}

/// What goes with a place is chosen for each kind of server that takes it, and
/// highlights turned on ask for those from before.
#[test]
fn what_to_send_is_kept_per_server() {
    use crate::sync::clippings::ClippingsState;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let first = config(Preset::CrossPoint);
    let state = ClippingsState::path(&dir.path().join("data"));
    // A backfill already ran for this server, before the service starts.
    ClippingsState { login: first.login().account(), backfilled: true, ..Default::default() }.save(&state).unwrap();
    store.update_settings(|s| s.progress_sync = first).unwrap();
    let set = |preset| store.update_settings(|s| s.progress_sync.preset = preset).unwrap();
    let mut b = Bench::new(&store, PageId::SyncSend);
    assert_eq!(b.ids(), ["send_highlights", "send_details", "note"]);
    b.press("send_highlights");
    let service = store.sync_started().expect("turning highlights on starts sync");
    assert!(service.wait_idle_for(Duration::from_secs(5)));
    assert!(!ClippingsState::load(&state).unwrap().backfilled, "switching on asks for a backfill again");

    let sent = |store: &Store| {
        let sync = store.settings().progress_sync;
        (sync.send_highlights(), sync.send_details())
    };
    assert_eq!((sent(&store), PageId::SyncSend.summary(&store)), ((true, true), "Place, highlights, title".into()));
    set(Preset::Other);
    assert_eq!((sent(&store), PageId::SyncSend.summary(&store)), ((false, false), "Place".into()), "not carried over");
    b.draw();
    b.press("send_details");
    set(Preset::Readest);
    assert_eq!(sent(&store), (false, true), "Readest's own");
    set(Preset::Other);
    assert_eq!(sent(&store), (false, true));
    set(Preset::CrossPoint);
    assert_eq!(sent(&store), (true, true), "CrossPoint kept its own");
    // The others take places alone, whatever was chosen before.
    for preset in [Preset::BookOrbit, Preset::Koreader] {
        set(preset);
        assert_eq!((b.ids(), PageId::SyncSend.summary(&store)), (vec!["note"], "Place".into()), "{preset:?}");
    }
}

/// The note says what the server doesn't take, and when others can read along.
#[test]
fn what_to_send_says_what_the_server_takes_and_who_can_read_it() {
    use crate::sync::clippings::ClippingsState;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let refused = Config { address: "http://sync.example".into(), ..config(Preset::Other) };
    ClippingsState { login: refused.login().account(), unsupported: true, ..Default::default() }
        .save(&ClippingsState::path(&dir.path().join("data")))
        .unwrap();
    store.update_settings(|s| s.progress_sync = refused.clone()).unwrap();
    let mut b = Bench::new(&store, PageId::SyncSend);
    let note = |b: &Bench| top_row(b, "note").note.unwrap();
    let open = "This server isn’t encrypted: others on the network can read it.";
    assert_eq!(note(&b), format!("They go with your place. {open}"));
    store.sync();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !store.sync().status().clippings_unsupported_for(&refused) {
        assert!(Instant::now() < deadline, "the service publishes what it loaded");
        std::thread::sleep(Duration::from_millis(2));
    }
    b.settle();
    assert_eq!(note(&b), format!("The server doesn’t take highlights. {open}"), "the note changes in the open panel");
    let said = |preset, address: &str| {
        store.update_settings(|s| s.progress_sync = Config { address: address.into(), ..config(preset) }).unwrap();
        note(&Bench::new(&store, PageId::SyncSend))
    };
    assert_eq!(said(Preset::Other, "https://sync.example"), "They go with your place.", "nor another's refusal");
    // Their own address is encrypted, whatever is left of another's.
    assert_eq!(said(Preset::CrossPoint, "http://sync.example"), "They go with your place.");
    assert_eq!(said(Preset::BookOrbit, "http://sync.example"), format!("This server takes only your place. {open}"));
    assert!(said(Preset::Readest, "").contains("Notes, colours and edits don’t carry over"));
}

const KEY_ID: &str = "12345678-1234-5678-9abc-def012345678";

fn json_reply(status: u16, body: &str) -> NetReply {
    NetReply::Answer(status, "Content-Type: application/json\r\n".into(), body.as_bytes().to_vec())
}

fn start_body(device_code: &str, user_code: &str, expires_in: u64, interval: u64) -> String {
    serde_json::json!({
        "device_code": device_code,
        "user_code": user_code,
        "verification_uri": "https://web.readest.com/link",
        "expires_in": expires_in,
        "interval": interval,
    })
    .to_string()
}

/// A Readest setup whose Service reads and writes the returned Store's
/// settings through the hooks \`setup_with\` builds (its own config copy),
/// so tests copy the config back after a sign-out clears it.
fn readest_setup(server: &Server, login: Option<ReadestLogin>) -> (Setup, Store) {
    let t = setup_with(None, Box::new(|_, _, _| Ok(None)));
    *t.readest_base.lock().unwrap() = server.base.clone();
    *t.clock.lock().unwrap() = Some(Instant::now());
    let config = {
        let mut config = t.config.lock().unwrap();
        (config.on, config.preset) = (true, Preset::Readest);
        config.readest = login.unwrap_or_default();
        config.clone()
    };
    let store = Store::at(t.data.clone()).with_sync(t.service.clone());
    store.update_settings(|s| s.progress_sync = config).unwrap();
    (t, store)
}

fn copy_config(store: &Store, t: &Setup) {
    let config = t.config.lock().unwrap().clone();
    store.update_settings(|s| s.progress_sync = config).unwrap();
}

#[test]
fn readest_has_an_account_in_place_of_an_address_and_a_login() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    store.update_settings(|s| s.progress_sync = Config { address: String::new(), ..config(Preset::Readest) }).unwrap();
    let after = ["when", "send", "match", "sync_now"];
    let (_, _, page) = server_page(&store);
    assert_eq!(page.row_ids(), [&["server", "sign_in"], &after[..]].concat());
    let login = ReadestLogin { username: "reader@example.com".into(), key: "5f4d".into(), key_id: KEY_ID.into() };
    store.update_settings(|s| s.progress_sync.readest = login).unwrap();
    let (_, _, page) = server_page(&store);
    // Nothing to sign in to again while the key works.
    assert_eq!(page.row_ids(), [&["server", "account", "sign_out", "test"], &after[..]].concat());
}

#[test]
fn readest_sign_in_panel_redraws_only_when_the_step_changes() {
    let server = Server::answering(|r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/device/code") => json_reply(200, &start_body("device-secret", "ABCD-EFGH", 600, 5)),
        _ => NetReply::Status(404),
    });
    let (t, store) = readest_setup(&server, None);
    let (theme, screen, mut page) = server_page(&store);
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    assert!(!redraw, "nothing changed");
    assert!(!page.page().has_overlay() && !page.page().busy() && page.page().can_auto_turn());

    assert!(t.service.sign_in());
    t.service.wait_idle();
    assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }));
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    assert!(redraw, "the new code changes the panel");
    let mut same = false;
    with_cx(&theme, screen, &mut same, |cx| page.on_background(cx));
    assert!(!same, "the same step redraws nothing");

    draw(&mut *page, &theme, screen);
    assert!(page.page().has_overlay(), "the sign-in panel is shown");
    assert!(page.page().busy() && !page.can_auto_turn(), "a turn waits while signing in");
    assert!(page.page().panel_cancel_rect().is_some());

    // Cancel sends CancelSignIn; with no saved login the panel closes to Idle.
    let cancel = page.page().panel_cancel_rect().unwrap();
    tap(&mut *page, &theme, screen, cancel);
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle);
    draw(&mut *page, &theme, screen);
    assert!(!page.page().has_overlay() && page.page().can_auto_turn());
}

#[test]
fn an_expired_readest_code_offers_try_again() {
    let server = Server::answering(|r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/device/code") => json_reply(200, &start_body("device-secret", "ABCD-EFGH", 15, 5)),
        _ => NetReply::Status(404),
    });
    let (t, store) = readest_setup(&server, None);
    assert!(t.service.sign_in());
    t.service.wait_idle();
    assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }));
    let base = t.clock.lock().unwrap().unwrap();
    *t.clock.lock().unwrap() = Some(base + Duration::from_secs(20));
    t.service.tick_sign_in();
    assert_eq!(t.service.sign_in_step(), SignInStep::Failed(crate::sync::service::SignInError::Expired));

    let (theme, screen, mut page) = server_page(&store);
    draw(&mut *page, &theme, screen);
    assert!(page.page().has_overlay());
    let retry = page.page().panel_retry_rect().expect("Try again on an expired code");
    tap(&mut *page, &theme, screen, retry);
    t.service.wait_idle();
    assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }));
    assert_eq!(server.paths(), ["/device/code", "/device/code"]);
}

#[test]
fn readest_rebuild_keeps_the_code_while_leaving_or_switching_cancels() {
    let server = Server::answering(|r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/device/code") => json_reply(200, &start_body("device-secret", "ABCD-EFGH", 600, 5)),
        _ => NetReply::Status(404),
    });
    let (t, store) = readest_setup(&server, None);
    let start = |t: &Setup| {
        assert!(t.service.sign_in());
        t.service.wait_idle();
        assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }));
    };
    let (theme, screen, mut page) = server_page(&store);

    // A rebuild (rotation, interface font or language) quits old screens
    // through `flush(None)` and must keep the code and the sign-in.
    start(&t);
    page.on_quit().unwrap();
    t.service.wait_idle();
    assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }), "rebuild left the sign-in");
    let (_, _, rebuilt) = server_page(&store);
    assert!(rebuilt.page().has_overlay() && rebuilt.page().panel_cancel_rect().is_some());

    // Leaving the page calls `flush(Some(cx))`.
    start(&t);
    draw(&mut *page, &theme, screen);
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.page_mut().flush(Some(cx)).unwrap());
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle, "leaving the page cancels");

    // A screen dropped by the app calls `on_leave`.
    start(&t);
    page.on_leave();
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle, "on_leave cancels");

    // Sleep ends it.
    start(&t);
    page.on_sleep();
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle, "sleep cancels");

    // A notice or a prompt over the page doesn't.
    start(&t);
    page.set_covered(true);
    t.service.wait_idle();
    assert!(matches!(t.service.sign_in_step(), SignInStep::Code { .. }), "covering the page keeps the sign-in");

    // Choosing another preset cancels too.
    start(&t);
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| {
        ServerPage::new(store.clone()).on_row("preset", RowEvent::Choose(4), cx);
    });
    t.service.wait_idle();
    assert_eq!(store.settings().progress_sync.preset, Preset::Other);
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle, "choosing another preset cancels");
}

#[test]
fn readest_failed_sign_out_offers_sign_out_anyway() {
    let server = Server::answering(|r| match (r.method.as_str(), r.path.as_str()) {
        ("DELETE", _) => NetReply::Status(500),
        _ => NetReply::Status(404),
    });
    let login = ReadestLogin { username: "reader@example.com".into(), key: "saved-key".into(), key_id: KEY_ID.into() };
    let (t, store) = readest_setup(&server, Some(login.clone()));
    let (theme, screen, mut page) = server_page(&store);
    assert!(!page.row_ids().contains(&"sign_out_anyway"));

    press(&mut page, "sign_out");
    assert_eq!(t.service.sign_in_step(), SignInStep::SigningOut);
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::SignOutFailed(crate::sync::service::SignInError::Status(500)));
    assert_eq!(t.config.lock().unwrap().readest, login, "a failed sign-out keeps the login");
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    assert!(redraw, "the failed sign-out changes the page");
    draw(&mut *page, &theme, screen);
    assert_eq!(sub(&page, "sign_out").as_deref(), Some("Readest answered 500"));
    assert!(page.row_ids().contains(&"sign_out_anyway"));
    press(&mut page, "sign_out_anyway");
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Idle);
    assert_eq!(t.config.lock().unwrap().readest, ReadestLogin::default());
    assert_eq!(server.paths().len(), 1, "Sign out anyway makes no request");
    copy_config(&store, &t);
    draw(&mut *page, &theme, screen);
    assert!(!page.row_ids().contains(&"sign_out_anyway"));
    assert!(page.row_ids().contains(&"sign_in"));
    assert!(!page.row_ids().contains(&"account"));
}

#[test]
fn a_failed_readest_re_sign_in_shows_failed_while_the_old_login_stays() {
    let server = Server::answering(|r| match r.method.as_str() {
        "POST" => NetReply::Status(500),
        _ => NetReply::Status(404),
    });
    let login = ReadestLogin { username: "reader@example.com".into(), key: "saved-key".into(), key_id: KEY_ID.into() };
    let (t, store) = readest_setup(&server, Some(login.clone()));
    let (theme, screen, mut page) = server_page(&store);
    page.page_mut().set_tested(Err(SyncError::Unauthorized));
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    draw(&mut *page, &theme, screen);
    press(&mut page, "sign_in");
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::Failed(crate::sync::service::SignInError::Status(500)));
    assert_eq!(store.settings().progress_sync.readest, login, "the old login is still saved");
    draw(&mut *page, &theme, screen);
    assert!(page.page().has_overlay(), "the failed re-sign-in keeps the panel");
    assert!(page.row_ids().contains(&"account"), "the signed-in rows stay behind it");
    let cancel = page.page().panel_cancel_rect().unwrap();
    tap(&mut *page, &theme, screen, cancel);
    t.service.wait_idle();
    assert_eq!(t.service.sign_in_step(), SignInStep::SignedIn);
    draw(&mut *page, &theme, screen);
    assert!(!page.page().has_overlay());
    assert!(page.row_ids().contains(&"account") && page.row_ids().contains(&"sign_out"));
}

/// Signing in again after a refused key drops the old key's test result:
/// the new key was never tested, and *Sign in again* goes away.
#[test]
fn signing_in_to_readest_again_forgets_the_old_keys_test() {
    let server = Server::answering(|r| match (r.method.as_str(), r.path.as_str()) {
        ("POST", "/device/code") => json_reply(200, &start_body("device-secret", "ABCD-EFGH", 600, 5)),
        ("POST", "/device/token") => {
            let body = serde_json::json!({"access_token": "new-key", "id": KEY_ID, "username": "reader@example.com"});
            json_reply(200, &body.to_string())
        }
        _ => NetReply::Status(404),
    });
    let login = ReadestLogin { username: "reader@example.com".into(), key: "old-key".into(), key_id: KEY_ID.into() };
    let (t, store) = readest_setup(&server, Some(login));
    let (theme, screen, mut page) = server_page(&store);
    page.page_mut().set_tested(Err(SyncError::Unauthorized));
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    draw(&mut *page, &theme, screen);
    press(&mut page, "sign_in");
    t.service.wait_idle();
    let base = t.clock.lock().unwrap().unwrap();
    *t.clock.lock().unwrap() = Some(base + Duration::from_secs(6));
    t.service.tick_sign_in();
    assert_eq!(t.service.sign_in_step(), SignInStep::SignedIn);
    copy_config(&store, &t);
    let mut redraw = false;
    with_cx(&theme, screen, &mut redraw, |cx| page.on_background(cx));
    assert!(redraw && !page.row_ids().contains(&"sign_in"), "the new key isn't refused");
    assert_eq!(sub(&page, "test"), None);
}

#[test]
fn a_401_under_readest_says_readest_signed_this_device_out() {
    let login = ReadestLogin { username: "reader@example.com".into(), key: "saved-key".into(), key_id: KEY_ID.into() };
    let sync = Config { on: true, preset: Preset::Readest, readest: login, ..Config::default() };
    let stopped = Status { stopped: Some(sync.login()), ..Status::default() };
    let l10n = L10n::default();
    let device = crate::platform::device_name();
    let stopped_note = status_note(Some(&stopped), stopped.last_for(&sync), &sync, 0, l10n);
    assert!(stopped_note.starts_with(&format!("Readest signed this {device} out")), "{stopped_note}");
    assert_eq!(
        format::sync_error_for(&SyncError::Unauthorized, Preset::Readest, l10n),
        format!("Readest signed this {device} out")
    );
    assert_eq!(
        format::sync_error_for(&SyncError::Unauthorized, Preset::BookOrbit, l10n),
        "Wrong username or password",
        "the old message stays for the other presets"
    );
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    store.update_settings(|s| s.progress_sync = sync).unwrap();
    let (_, _, mut page) = server_page(&store);
    page.page_mut().set_tested(Err(SyncError::Unauthorized));
    let expected = format!("Readest signed this {device} out.");
    assert_eq!(sub(&page, "test").as_deref(), Some(expected.as_str()));
}

/// The page fits on every screen in every language in its fullest states: the
/// longest reasons under the login and the test, and Readest's rows.
#[test]
fn the_page_fits_after_every_failure() {
    use crate::screens::settings::frame::SettingsFrame;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let long = SyncError::Network(
        "dns error: failed to lookup address information for very-long-hostname.local.example.com: Name or service not known".into(),
    );
    let readest = ReadestLogin {
        username: "a-very-long-readest-account-name@example.com".into(),
        key: "5f4dcc3b5aa765d61d8327deb882cf99".into(),
        key_id: KEY_ID.into(),
    };
    let server = Config {
        address: "http://192.168.100.200:3000/a/longer/path/than/fits".into(),
        username: "a-long-user-name@example.com".into(),
        ..config(Preset::BookOrbit)
    };
    let mut errors = Vec::new();
    let mut text = crate::gfx::TextRenderer::new();
    for &l10n in crate::i18n::locales() {
        store.update_settings(|s| s.language = l10n.code().into()).unwrap();
        for (w, h, dpi) in crate::ui::fit::SCREENS {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            for sync in [
                server.clone(),
                Config { on: false, ..server.clone() },
                config(Preset::Other),
                Config { readest: readest.clone(), ..config(Preset::Readest) },
                config(Preset::Readest),
            ] {
                store.update_settings(|s| s.progress_sync = sync.clone()).unwrap();
                let failed = |e: &SyncError| Status {
                    last: Some((0, Err(e.clone()))),
                    last_login: Some(sync.login()),
                    ..Status::default()
                };
                let stopped = Status { stopped: Some(sync.login()), ..Status::default() };
                for (result, status) in [
                    (Err(SyncError::Unauthorized), stopped),
                    (Err(SyncError::NotSyncServer), failed(&SyncError::NotKept)),
                    (Err(long.clone()), failed(&long)),
                ] {
                    store.sync().set_status(status);
                    let mut page = ServerSettingsPage::new(env(&store));
                    page.set_tested(result);
                    let mut frame = SettingsFrame::showing(&t, screen, env(&store), Box::new(page));
                    let found = frame.fit_errors(&mut text, &t);
                    errors
                        .extend(found.into_iter().map(|e| format!("[{}] {:?} {w}x{h}: {e}", l10n.code(), sync.preset)));
                }
            }
        }
    }
    assert!(errors.is_empty(), "{} errors:\n{}", errors.len(), errors.join("\n"));
}
