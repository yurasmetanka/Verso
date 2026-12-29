use super::super::testing::env;
use super::super::tests::Bench;
use super::*;
use crate::platform::wifi::Keeper;
use crate::platform::wifi::tests::FakeRadio;
use crate::screens::Screen;
use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Wi-Fi that joins a network at once, and no search.
fn platform(markers: PathBuf) -> Platform {
    Platform {
        wifi: Arc::new(Keeper::new(FakeRadio::new(true), false)),
        postpone_sleep: Box::new(|| Ok(())),
        postpone_every: Duration::from_secs(60),
        firewall: Box::new(|_| {}),
        markers,
        discovery_port: 0,
        calibre: Box::new(Vec::new),
        search: Duration::from_secs(1),
        network_wait: Duration::from_secs(1),
        devices: Box::leak(Box::new(std::sync::Mutex::new(()))),
    }
}

fn store(dir: &Path) -> Store {
    let root = dir.join("books");
    std::fs::create_dir_all(&root).unwrap();
    let store = Store::at(dir.join("data"));
    store.update_settings(|s| s.library_folders = Some(vec![root])).unwrap();
    store
}

fn page(store: &Store, dir: &Path) -> CalibrePage {
    let markers = dir.join("markers");
    CalibrePage::with_platform(env(store), Box::new(move |_| platform(markers.clone())))
}

/// A calibre that waits for Verso at the address in Settings.
fn calibre(store: &Store) -> TcpListener {
    let calibre = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = calibre.local_addr().unwrap().to_string();
    store.update_settings(|s| s.calibre.address = address).unwrap();
    calibre.set_nonblocking(true).unwrap();
    calibre
}

fn accept(calibre: &TcpListener) -> TcpStream {
    let started = Instant::now();
    loop {
        if let Ok((verso, _)) = calibre.accept() {
            verso.set_nonblocking(false).unwrap();
            return verso;
        }
        assert!(started.elapsed() < Duration::from_secs(5), "Verso doesn't connect");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn hung_up(mut verso: TcpStream) {
    verso.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    assert_eq!(verso.read(&mut [0; 1]).unwrap(), 0, "Verso hung up");
}

#[test]
fn a_catalogue_address_points_to_catalogs() {
    for (typed, problem) in [
        ("", None),
        ("192.168.1.20:9090", None),
        ("10.0.0.5:8080/opds", Some("calibre-address-is-catalog")),
        ("http://10.0.0.5:8080", Some("calibre-address-is-catalog")),
        ("http://192.168.1.20:9090", Some("calibre-address-invalid")),
        ("desk:port", Some("calibre-address-invalid")),
    ] {
        assert_eq!(address_problem(typed), problem, "{typed}");
    }
}

#[test]
fn each_state_says_what_happened_and_offers_try_again_once_stopped() {
    let l10n = L10n::default();
    let status =
        |phase| Status { phase, host: Some("laptop".into()), library: Some("Books".into()), ..Status::default() };
    let library = || Phase::Failed(Failure::Library("No room.".into()));
    let cases = [
        (status(Phase::Searching), false, "Looking for calibre…", false),
        (status(Phase::Connecting), false, "Connecting to laptop…", false),
        (status(Phase::Connected), false, "Connected to “Books”", false),
        (status(Phase::NotFound), false, "Calibre not found", true),
        (status(library()), false, "Can’t receive books", true),
        (status(Phase::Ended(End::WrongPassword)), false, "Wrong password", true),
        (status(Phase::Ended(End::Busy("Kobo".into()))), false, "Calibre is busy", true),
        // Sleep stopped a connected session.
        (status(Phase::Connected), true, "Disconnected", true),
    ];
    for (status, slept, heading, again) in cases {
        assert_eq!(message(&status, slept, false, l10n).0, heading, "{:?}", status.phase);
        assert_eq!(has_ended(&status, slept), again, "{:?}", status.phase);
    }
    assert_eq!(message(&status(library()), false, false, l10n).1, "No room.");
    let (_, busy) = message(&status(Phase::Ended(End::Busy("Kobo".into()))), false, false, l10n);
    assert!(busy.contains("Kobo"), "{busy}");
}

/// The page opens without a connection. The button makes one; the same button,
/// or leaving, ends it.
#[test]
fn the_button_connects_and_leaving_hangs_up() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let calibre = calibre(&store);
    let mut b = Bench::of_page(&store, page(&store, dir.path()));
    assert!(calibre.accept().is_err(), "nothing connects by itself");
    b.press("connect");
    let verso = accept(&calibre);
    b.press("disconnect");
    hung_up(verso);
    assert!(b.ids().contains(&"connect"), "it can connect again");

    b.press("connect");
    let verso = accept(&calibre);
    let kept = |b: &Bench| {
        assert!(!b.frame.allows_top_drawer() && !b.frame.can_auto_turn(), "either would cut it");
        verso.set_nonblocking(true).unwrap();
        let read = (&verso).read(&mut [0; 1]);
        assert_eq!(read.unwrap_err().kind(), std::io::ErrorKind::WouldBlock, "the line is open");
        verso.set_nonblocking(false).unwrap();
    };
    kept(&b);
    b.press("folder");
    assert_eq!(b.frame.name(), PageId::CalibreFolder.log_name());
    kept(&b);
    b.tap(b.frame.back_button());
    kept(&b);
    assert!(b.ids().contains(&"disconnect"));
    b.tap(b.frame.back_button());
    hung_up(verso);
    assert_eq!(b.frame.top_page().unwrap().id(), PageId::Library);
}

#[test]
fn try_again_uses_the_address_settings_hold_now_and_sleep_keeps_why_it_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().to_string();
    store.update_settings(|s| s.calibre.address = closed).unwrap();
    let mut page = page(&store, dir.path());
    page.connect();
    let started = Instant::now();
    while page.link.as_ref().unwrap().status.phase != Phase::Failed(Failure::Connect) {
        assert!(started.elapsed() < Duration::from_secs(5), "it never fails");
        std::thread::sleep(Duration::from_millis(20));
        page.refresh();
    }
    // Sleeping after the attempt stopped doesn't hide why it did.
    page.on_sleep();
    let link = page.link.as_ref().unwrap();
    assert!(!link.slept && link.has_ended());
    assert!(page.allows_drawer(), "nothing is left to cut");

    let calibre = calibre(&store);
    page.connect();
    accept(&calibre);
}
