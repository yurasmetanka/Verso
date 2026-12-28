use super::super::model::RowEvent;
use super::super::testing::{env, with_cx};
use super::super::tests::Bench;
use super::*;
use crate::transfer::fake::{Net, device as fake_device, free_port};
use crate::ui::fit::SCREENS;
use crate::ui::gesture::Gesture;
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

const CODE: &str = "482715";
const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };

/// A page over its own data, with the port it serves on.
struct Bed {
    dir: tempfile::TempDir,
    store: Store,
    t: Theme,
    page: TransferPage,
    port: u16,
    toast: Option<String>,
}

fn fake(markers: &Path) -> Device {
    let net = Net { wifi: true, address: Some(Ipv4Addr::LOCALHOST), ..Net::default() };
    fake_device(&Arc::new(Mutex::new(net)), markers.to_path_buf())
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

impl Bed {
    fn new(change: impl FnOnce(&mut Device)) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().join("data"));
        Self::over(dir, store, change)
    }

    fn over(dir: tempfile::TempDir, store: Store, change: impl FnOnce(&mut Device)) -> Self {
        let port = free_port();
        let mut device = fake(&dir.path().join("markers"));
        device.listen = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        device.code = Some(CODE.into());
        // The fake's 400 ms would end a slow test.
        device.idle = Duration::from_secs(60);
        change(&mut device);
        let page = TransferPage::with_device(env(&store), device);
        Self { dir, store, t: Theme::for_dpi(300), page, port, toast: None }
    }

    /// A session that shows a phase without serving.
    fn idle(edited: bool, can_restart: bool) -> Self {
        let mut this = Self::new(|device| {
            device.forced = Some(Phase::Stopped(Stop::Idle));
            device.edited = edited;
        });
        this.live().can_restart = can_restart;
        this
    }

    fn live(&mut self) -> &mut Live {
        self.page.live.as_mut().unwrap()
    }

    fn with<T>(&mut self, f: impl FnOnce(&mut TransferPage, &mut EventCx) -> T) -> T {
        let mut out = None;
        let toast = with_cx(&self.t, SCREEN, &mut false, |cx| out = Some(f(&mut self.page, cx)));
        self.toast = toast.or(self.toast.take());
        out.unwrap()
    }

    /// The reader leaves; whether something is asked first.
    fn leave(&mut self) -> bool {
        assert!(self.with(|page, cx| page.holds(cx)), "it waits for the server");
        self.page.over.is_open()
    }

    fn tap(&mut self, rect: Rect) {
        self.with(|page, cx| {
            page.overlay_gesture(&Gesture::Down(rect.center()), cx);
            page.overlay_gesture(&Gesture::Tap(rect.center()), cx);
        });
    }

    fn yes(&mut self) {
        self.page.over.stand(SCREEN, &self.t);
        self.tap(self.page.over.yes());
    }

    fn no(&mut self) {
        self.page.over.stand(SCREEN, &self.t);
        self.tap(self.page.over.cancel());
    }

    fn work(&mut self) -> Action {
        assert!(self.page.has_pending_work());
        self.with(|page, cx| page.run_pending_work(cx))
    }

    /// The server stops and the page lets the reader go.
    fn stops_and_leaves(&mut self) {
        assert!(matches!(self.work(), Action::None));
        assert!(matches!(self.page.next(), Some(Next::Leave)));
        assert!(!self.with(|page, cx| page.holds(cx)), "nothing holds the reader now");
    }

    fn ready(&mut self) {
        wait("the server starts", || {
            self.live().refresh();
            self.live().snapshot.phase == Phase::Ready
        });
    }

    fn send(&self, head: &str, body: &[u8]) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let head = format!(
            "{head}\r\nHost: 127.0.0.1:{}\r\nX-Verso-Request: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            self.port,
            body.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(body).unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    fn cookie(&self) -> String {
        let login = self.send("POST /api/login HTTP/1.1", format!("{{\"code\":\"{CODE}\"}}").as_bytes());
        let cookie = login.lines().find_map(|l| l.strip_prefix("Set-Cookie: ")).expect("signed in");
        cookie.split(';').next().unwrap().to_owned()
    }

    /// An upload that stalls after its first bytes, and the part of the book.
    fn stalled_upload(&mut self, books: &Path) -> (TcpStream, std::path::PathBuf) {
        let folder: String = books.to_str().unwrap().bytes().map(|b| format!("%{b:02X}")).collect();
        let head = format!(
            "PUT /api/books?folder={folder}&name=Stalled.epub HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nCookie: {}\r\nX-Verso-Request: 1\r\nContent-Length: 500000\r\n\r\n",
            self.port,
            self.cookie()
        );
        let mut upload = TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        upload.write_all(head.as_bytes()).unwrap();
        let mut chunk = Vec::from(*b"PK\x03\x04");
        chunk.extend(vec![0u8; 70_000]);
        upload.write_all(&chunk).unwrap();
        let part = books.join(".verso-upload.part");
        wait("the upload is received", || part.exists() && self.live().session.receiving());
        (upload, part)
    }
}

/// A store whose library is `documents`, in the fake device's Files root.
fn with_library() -> (tempfile::TempDir, Store, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let books = dir.path().join("markers/documents");
    std::fs::create_dir_all(&books).unwrap();
    let store = Store::at(dir.path().join("data"));
    store.save_library_folders(vec![books.clone()]).unwrap();
    (dir, store, books)
}

#[test]
fn leaving_during_an_upload_asks_then_cancels_it() {
    let (dir, store, books) = with_library();
    let mut bed = Bed::over(dir, store, |_| {});
    bed.ready();
    let (_upload, part) = bed.stalled_upload(&books);

    assert!(bed.leave(), "it asks first");
    bed.no();
    assert!(!bed.page.over.is_open() && !bed.page.has_pending_work());
    assert!(part.exists() && bed.live().session.receiving(), "the upload goes on");

    // So does switching the code, which starts the server again.
    bed.with(|page, cx| page.on_row("transfer_code", RowEvent::Switch(false), cx));
    assert!(bed.page.over.is_open());
    bed.no();
    assert!(bed.store.settings().transfer_code && bed.live().asks_for_code(), "nothing was switched");

    assert!(bed.leave());
    bed.yes();
    bed.stops_and_leaves();
    assert!(!part.exists(), "a confirmed stop deletes the part file");
    assert!(!books.join("Stalled.epub").exists());
}

/// The switch decides whether the page asks for the code, at once and next
/// time; the web app follows it.
#[test]
fn switching_the_code_starts_again_with_or_without_one() {
    let mut bed = Bed::new(|_| {});
    bed.ready();
    assert_eq!(bed.live().snapshot.code.as_deref(), Some(CODE));
    let asked = |bed: &Bed| bed.send("GET /api/books HTTP/1.1", b"").starts_with("HTTP/1.1 401");
    assert!(asked(&bed));

    bed.with(|page, cx| page.on_row("transfer_code", RowEvent::Switch(false), cx));
    assert!(!bed.store.settings().transfer_code && !bed.live().asks_for_code());
    assert!(matches!(bed.work(), Action::None));
    bed.ready();
    assert_eq!(bed.live().snapshot.code, None);
    assert!(bed.live().snapshot.qr_url().is_some_and(|url| !url.contains("code")));
    assert!(!asked(&bed));

    // While it is stopped, the switch counts for the next start.
    bed.live().session.stop(Stop::Idle);
    bed.live().refresh();
    bed.with(|page, cx| page.on_row("transfer_code", RowEvent::Switch(true), cx));
    assert!(!bed.page.has_pending_work());
    bed.with(|page, cx| page.on_row("again", RowEvent::Tap, cx));
    bed.ready();
    assert!(bed.live().snapshot.code.is_some() && asked(&bed));

    // The next page starts as the setting says.
    bed.store.update_settings(|s| s.transfer_code = false).unwrap();
    let device = fake(&bed.dir.path().join("markers"));
    let next = TransferPage::with_device(env(&bed.store), device);
    assert!(!next.live.as_ref().unwrap().session.requires_code());
}

#[test]
fn leaving_prepares_sleep_pictures_without_a_library_change() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data")).with_panel((30, 40));
    store.update_settings(|s| s.sleep_show = crate::store::SleepShow::Pictures).unwrap();
    std::fs::create_dir_all(store.sleep_dir()).unwrap();
    let pictures = store.sleep_dir();
    let add = |name| image::GrayImage::new(10, 10).save(pictures.join(name)).unwrap();
    add("a.png");
    let mut bed = Bed::over(dir, store, |device| device.forced = Some(Phase::Stopped(Stop::Idle)));
    // Let the first pass finish, so only leaving can find the next picture.
    bed.live().cover_pause = None;
    wait("the first picture", || bed.live().library.sleep_pictures().ready.len() == 1);
    add("b.png");
    assert!(!bed.leave());
    bed.stops_and_leaves();
    assert!(!bed.live().session.library_changed());
    wait("the second picture", || bed.live().library.sleep_pictures().ready.len() == 2);
}

/// A second Settings from the Top Drawer would start a second server over this
/// one, and a turned page would start a stopped one again.
#[test]
fn neither_the_top_drawer_nor_a_turn_reaches_a_transfer_running_or_stopped() {
    let mut bed = Bed::new(|_| {});
    bed.ready();
    assert!(!bed.page.allows_drawer() && !bed.page.can_auto_turn());
    let bed = Bed::idle(false, true);
    assert!(!bed.page.allows_drawer() && !bed.page.can_auto_turn());
}

#[test]
fn leaving_after_live_data_edits_offers_a_restart_that_saves_nothing() {
    // With edits: a question; closing it goes back to the page.
    let mut bed = Bed::idle(true, true);
    assert!(bed.leave());
    bed.page.over.stand(SCREEN, &bed.t);
    bed.tap(Rect::new(SCREEN.w / 2, 40, 1, 1));
    assert!(!bed.page.over.is_open() && !bed.page.has_pending_work(), "dismissed");
    let locked = |page: &TransferPage| {
        page.sections().iter().flat_map(|s| &s.rows).any(|row| row.id == "transfer_code" && !row.enabled)
    };
    assert!(locked(&bed.page), "a save would undo the edit");

    // Restart: nothing more is saved, and the launcher starts Verso again.
    assert!(bed.leave());
    bed.yes();
    assert!(matches!(bed.work(), Action::ExitWith(EXIT_RESTART)));
    let settings = bed.dir.path().join("data/settings.json");
    std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
    std::fs::write(&settings, "{\"developer\":true}").unwrap();
    bed.store.save_settings(&bed.store.settings()).unwrap();
    bed.store.save_book("abc", &crate::store::BookState::default()).unwrap();
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), "{\"developer\":true}", "the edit stays");
    assert!(!bed.dir.path().join("data/books/abc.json").exists());
    bed.page.flush(None).unwrap();
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), "{\"developer\":true}");

    // An edit noted only as the session closes (a Files delete ending)
    // still gets the question, and Restart still leaves without saving.
    let mut late = Bed::idle(false, true);
    assert!(!late.leave());
    late.store.note_live_data_edit();
    assert!(matches!(late.work(), Action::None));
    assert!(late.page.over.is_open() && late.page.next().is_none());
    late.yes();
    assert!(matches!(late.work(), Action::ExitWith(EXIT_RESTART)));

    // Closed, that question leaves a page that says the server has stopped,
    // not an address nothing answers at.
    let mut late = Bed::new(|_| {});
    late.ready();
    assert!(!late.leave());
    late.store.note_live_data_edit();
    assert!(matches!(late.work(), Action::None));
    late.page.over.stand(SCREEN, &late.t);
    late.tap(Rect::new(SCREEN.w / 2, 40, 1, 1));
    assert!(!late.page.over.is_open() && !late.page.has_pending_work(), "dismissed");
    assert!(TcpStream::connect(("127.0.0.1", late.port)).is_err(), "nothing is served");
    let (title, _) = late.live().message(L10n::default()).expect("no address");
    assert_eq!(title, "Wi-Fi transfer stopped");
    late.with(|page, cx| page.on_row("again", RowEvent::Tap, cx));
    late.ready();

    // Under an older launcher: Exit, with code 0.
    let mut old = Bed::idle(true, false);
    assert!(old.leave());
    old.yes();
    assert!(matches!(old.work(), Action::ExitWith(0)));

    // Later: leaves as usual, with a warning, and saves still happen.
    let mut later = Bed::idle(true, true);
    assert!(later.leave());
    later.no();
    later.stops_and_leaves();
    assert!(later.toast.is_some(), "Later warns");
    later.store.save_settings(&later.store.settings()).unwrap();
    assert!(later.dir.path().join("data/settings.json").exists());
}

#[test]
fn a_won_name_is_kept_only_over_the_name_asked_for() {
    let mut bed = Bed::idle(false, true);
    let store = bed.store.clone();
    let live = bed.live();
    assert_eq!(live.asked_hostname, "verso");
    live.snapshot.hostname = Some("verso-2".into());
    // settings.json was unreadable when the page opened, so it asked
    // for the default; the saved name is the reader's own.
    store.update_settings(|s| s.hostname = "reader".into()).unwrap();
    live.remember_hostname();
    assert_eq!(store.settings().hostname, "reader");
    // A conflict rename of the name asked for is kept.
    store.update_settings(|s| s.hostname = "verso".into()).unwrap();
    live.remember_hostname();
    assert_eq!(store.settings().hostname, "verso-2");
}

#[test]
fn a_sent_file_is_listed_and_the_library_rescanned_on_leaving() {
    let (dir, store, books) = with_library();
    let mut bed = Bed::over(dir, store, |_| {});
    bed.ready();
    // Let the opening scan of the empty library finish.
    wait("the first scan", || bed.live().library.take_status().is_some_and(|s| !s.working));
    let book = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/library3.epub")).unwrap();
    let put = format!("PUT /api/files?path=documents/New.epub HTTP/1.1\r\nCookie: {}", bed.cookie());
    let put = bed.send(&put, &book);
    assert!(put.starts_with("HTTP/1.1 201"), "{put}");
    assert!(bed.live().session.library_changed());
    assert!(bed.live().library.current().books.is_empty(), "the Files tab doesn't touch the index itself");

    bed.live().refresh();
    let sections = bed.page.sections();
    let row = &sections[1].rows[0];
    let l10n = L10n::default();
    assert_eq!((row.label.as_str(), row.line()), ("New.epub", Some("In documents")));
    assert_eq!(row.current(l10n), Some(format!("EPUB, {}", file_size(book.len() as u64, l10n))));

    assert!(!bed.leave());
    bed.stops_and_leaves();
    wait("leaving rescans the library", || {
        bed.live().library.current().books.iter().any(|b| b.path == books.join("New.epub"))
    });
}

/// In Settings: a tab waits for the server too, and the reader then gets
/// where they were going.
#[test]
fn back_and_the_tabs_stop_the_server_first() {
    for (button, to) in [(None, PageId::Library), (Some(2), PageId::Screen)] {
        let mut bed = Bed::new(|_| {});
        bed.ready();
        let port = bed.port;
        let mut b = Bench::of_page(&bed.store, bed.page);
        let rect = button.map_or_else(|| b.frame.back_button(), |i| b.frame.nav_button(i));
        assert!(matches!(b.tap(rect).0, Action::None));
        assert_eq!(b.frame.top_page().unwrap().id(), PageId::Transfer, "it stops first");
        b.settle();
        assert_eq!(b.frame.top_page().unwrap().id(), to);
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err(), "nothing is served");
    }
}

/// Every state's words fit beside the QR code, or alone, on every screen and
/// in every language.
#[test]
fn every_state_fits_its_block() {
    let mut bed = Bed::idle(false, true);
    let mut text = TextRenderer::new();
    let mut errors = Vec::new();
    let failed = [Failure::Wifi, Failure::PortInUse, Failure::Server].map(Phase::Failed);
    let stopped = [Stop::Idle, Stop::Slept, Stop::Closed].map(Phase::Stopped);
    let phases = [Phase::Starting, Phase::Waiting, Phase::NoNetwork].into_iter().chain(failed).chain(stopped);
    let ready = [(Some(CODE), false), (Some(CODE), true), (None, false)];
    let states: Vec<_> = phases
        .map(|phase| (phase, None, false))
        .chain(ready.map(|(code, locked)| (Phase::Ready, code, locked)))
        .collect();
    for (phase, code, locked) in states {
        let live = bed.live();
        live.snapshot = Snapshot {
            phase,
            address: Some(Ipv4Addr::new(192, 168, 100, 123)),
            hostname: Some("verso-2".into()),
            port: 80,
            code: code.map(str::to_owned),
            locked,
            activity: Vec::new(),
        };
        for &l10n in crate::i18n::locales() {
            for (w, h, dpi) in SCREENS {
                let t = Theme::for_dpi(dpi);
                let w = w - 2 * t.sizes.margin_page;
                let (words, column) = ready::content(live, w, &t, l10n);
                if words.iter().any(|part| text.longest_word(&part.text, part.style.style) > column as f32) {
                    errors.push(format!("[{}] {phase:?} {w}x{h}: a word is wider than its column", l10n.code()));
                }
                let block = ready::height(live, w, &mut text, &t, l10n);
                let room = h - t.sizes.content_y - t.sizes.nav_bar_h;
                if block > room {
                    errors.push(format!("[{}] {phase:?} {w}x{h}: {block} of {room}", l10n.code()));
                }
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}
