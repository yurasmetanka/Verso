//! A catalog against a small server of its own: here the server, the screen
//! and touches on it; the rules are in `tests/`.

mod book;
mod download;
mod lists;
mod room;
mod search;

use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, IconRenderer, TextRenderer};
use crate::net::tests::{Reply as Http, Request, Server};
use crate::opds::downloads::{Device, Downloads};
use crate::platform::wifi::Keeper;
use crate::platform::wifi::Radio as _;
use crate::platform::wifi::tests::FakeRadio;
use crate::store::Hand;
use std::time::Duration;

const SCREEN: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };
const EPUB: &[u8] = include_bytes!("../../../tests/fixtures/library2.epub");
const XML: &str = "application/atom+xml";
const PASSWORD: &str = "test-only-password";

/// A feed called `title` with `inside`: links and entries.
fn feed(title: &str, inside: &str) -> Vec<u8> {
    format!(
        r#"<feed xmlns="http://www.w3.org/2005/Atom" xmlns:o="http://a9.com/-/spec/opensearch/1.1/"><title>{title}</title><id>urn:{title}</id><updated>2026-01-01T00:00:00Z</updated>{inside}</feed>"#
    )
    .into_bytes()
}

fn link(rel: &str, kind: &str, href: &str) -> String {
    format!(r#"<link rel="{rel}" type="{kind}" href="{href}"/>"#)
}

fn entry(id: &str, title: &str, inside: &str) -> String {
    format!(
        "<entry><title>{title}</title><id>{id}</id><updated>2026-01-01T00:00:00Z</updated><author><name>An Author</name></author>{inside}</entry>"
    )
}

fn folder(title: &str, href: &str) -> String {
    entry(href, title, &link("subsection", XML, href))
}

/// A link to a file of a book.
fn file(kind: &str, href: &str) -> String {
    link("http://opds-spec.org/acquisition", kind, href)
}

fn book(id: &str) -> String {
    entry(id, &format!("Book {id}"), &file("application/epub+zip", &format!("/{id}.epub")))
}

fn books(ids: std::ops::Range<usize>) -> String {
    ids.map(|i| book(&format!("b{i}"))).collect()
}

/// A catalog open over a real library folder, on Wi-Fi.
struct Test {
    page: Catalog,
    screen: Rect,
    t: Theme,
    store: Store,
    downloads: Arc<Downloads>,
    /// What the last toast said, if there was one.
    toast: Option<String>,
    /// What a download adds its book through.
    _worker: Box<dyn std::any::Any>,
    _dir: tempfile::TempDir,
}

struct Setup {
    screen: Rect,
    hand: Hand,
    online: bool,
    /// Wi-Fi is Verso's to switch.
    auto: bool,
    downloads: Device,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            screen: SCREEN,
            hand: Hand::Right,
            online: true,
            auto: true,
            downloads: Device { reach: Box::new(|_| Ok(None)) },
        }
    }
}

fn saved(server: &Server) -> SavedCatalog {
    SavedCatalog {
        id: "home".into(),
        name: "Home".into(),
        url: server.url("/feed"),
        username: "reader".into(),
        password: PASSWORD.into(),
        preset: "calibre".into(),
    }
}

/// How a feed or a cover gets on the network.
fn service(store: &Store, catalog: &SavedCatalog, online: bool, auto: bool) -> Arc<Service> {
    let radio = FakeRadio::new(online);
    *radio.wifi.lock().unwrap() = online;
    let keeper = Arc::new(Keeper::new(radio.clone(), auto));
    let auth = store.catalog_auth(catalog);
    Service::for_test(keeper, Box::new(move || radio.link()), Duration::from_millis(50), catalog, auth)
}

/// Runs `f` with an event's context: what it gives, whether it asked for a
/// redraw, and the toast it showed.
fn event<S, R>(
    page: &mut S,
    t: &Theme,
    screen: Rect,
    f: impl FnOnce(&mut S, &mut EventCx) -> R,
) -> (R, bool, Option<String>) {
    let (mut toast, mut redraw) = (None, false);
    let out = f(
        page,
        &mut EventCx {
            theme: t,
            screen,
            l10n: L10n::default(),
            now: Instant::now(),
            toast: &mut toast,
            forced: &mut Vec::new(),
            needs_redraw: &mut redraw,
            swipe: &mut None,
            battery: None,
            dark: false,
        },
    );
    (out, redraw, toast.map(|toast| toast.text))
}

impl Test {
    fn open(server: &Server) -> Self {
        Self::with(server, Setup::default())
    }

    fn with(server: &Server, setup: Setup) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        let library = root.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let store = Store::at(root.join("data"));
        store.save_library_folders(vec![library]).unwrap();
        store.update_settings(|settings| settings.set_hand(setup.hand)).unwrap();
        store.with_space_free(Arc::new(|_| Ok(1 << 40)));
        let catalog = saved(server);
        store.update_catalogs(|catalogs| catalogs.push(catalog.clone())).unwrap();
        let downloads = Arc::new(Downloads::with(store.clone(), setup.downloads));
        store.install_catalog_downloads(downloads.clone());
        let worker = store.library_worker(Waker::new(|| {}));
        let t = Theme::for_dpi(300);
        let service = service(&store, &catalog, setup.online, setup.auto);
        let page =
            Catalog::with(&t, setup.screen, store.clone(), Waker::new(|| {}), service, catalog, downloads.clone());
        let mut this =
            Self { page, screen: setup.screen, t, store, downloads, toast: None, _worker: Box::new(worker), _dir: dir };
        this.settle();
        this
    }

    /// Runs `f` with an event's context. What it gives, and whether it asked
    /// for a redraw.
    fn event<R>(&mut self, f: impl FnOnce(&mut Catalog, &mut EventCx) -> R) -> (R, bool) {
        let (out, redraw, toast) = event(&mut self.page, &self.t, self.screen, f);
        self.toast = toast.or(self.toast.take());
        (out, redraw)
    }

    /// Takes in what is there, once.
    fn background(&mut self) {
        self.event(|page, cx| page.on_background(cx));
        self.draw();
    }

    /// Takes in what comes until nothing is on its way.
    fn settle(&mut self) {
        for _ in 0..2000 {
            self.event(|page, cx| page.on_background(cx));
            if !self.page.busy() {
                self.draw();
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("an answer never came");
    }

    /// Takes in how the downloads go until `there`.
    fn until(&mut self, there: impl Fn(&Test) -> bool) {
        for _ in 0..5000 {
            self.event(|page, cx| page.on_background(cx));
            if there(self) {
                self.draw();
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("it never came to that: {:?}", self.downloads.status());
    }

    fn draw(&mut self) {
        let mut canvas = Canvas::new(self.screen.w as u32, self.screen.h as u32);
        let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), Vec::new());
        self.page.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &self.t, &mut hints));
    }

    fn touch(&mut self, g: Gesture) -> (Action, bool) {
        self.event(|page, cx| page.on_gesture(g, cx))
    }

    fn tap(&mut self, rect: Rect) -> Action {
        assert!(!rect.is_empty(), "nothing there to tap");
        self.touch(Gesture::Down(rect.center()));
        let action = self.touch(Gesture::Tap(rect.center())).0;
        self.draw();
        action
    }

    fn swipe(&mut self, dir: Direction) {
        let at = self.screen.center();
        self.touch(Gesture::Swipe { dir, from: at, to: at });
        self.draw();
    }

    fn back(&mut self) -> Action {
        self.tap(self.page.frame.back_rect())
    }

    /// Taps row `i` of the list and waits for what it opens.
    fn row(&mut self, i: usize) {
        self.tap(self.page.grid.cell_rect(i).expect("the row is on the page"));
        self.settle();
    }

    fn type_words(&mut self, words: &str) {
        for input in [TextInput::Insert(words.into()), TextInput::Submit] {
            assert!(self.event(|page, cx| page.on_text_input(&input, cx)).0, "the keyboard takes {input:?}");
        }
    }

    fn title(&self) -> &str {
        &self.page.frame.head.title
    }

    /// What stands between the page buttons, or in their place.
    fn count(&self) -> &str {
        let head = &self.page.frame.head;
        head.dates.as_ref().map_or(head.note.as_str(), |dates| dates.label.as_str())
    }

    /// The names of the rows on the page.
    fn names(&self) -> Vec<&str> {
        self.page.grid.cells().iter().map(|&(i, _)| self.page.top().rows[i].name.as_str()).collect()
    }

    fn book(&self) -> &BookPage {
        self.page.book.as_ref().expect("a book's page")
    }

    fn state(&self) -> &BookState {
        &self.book().state
    }

    /// Taps the wide button of the book's page, which must do `act`.
    fn act(&mut self, act: Act) -> Action {
        let (does, rect) = self.book().act().expect("a wide button");
        assert_eq!(does, act);
        self.tap(rect)
    }
}
