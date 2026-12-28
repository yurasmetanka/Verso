use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

use super::super::testing::{draw, env, with_cx};
use super::super::tests::Bench;
use super::*;
use crate::document::thread::{BookThread, Command, OpenBook, Page as BookPage, Reply, Worker};
use crate::document::{FontFace, PUBLISHER_FONT, Position};
use crate::geom::Point;
use crate::gfx::ColorMode;
use crate::library::Book;
use crate::page_layout::{BarItem, Margins};
use crate::screens::reader::panels::layout::{Control as LayoutControl, Edge, Margin};
use crate::screens::reader::panels::text::Control as TextControl;
use crate::screens::text_choices::Setting;
use crate::store::Store;

const PW5: Rect = Rect::new(0, 0, 1236, 1648);
/// Between the bars of Settings.
const AREA: Rect = Rect::new(0, 78, 1236, 1424);

fn store(dir: &tempfile::TempDir) -> Store {
    Store::at(dir.path().join("data"))
}

fn page(env: Env, id: PageId) -> PanelPage {
    let mut page = PanelPage::new(env, id);
    page.place_fill(PW5, AREA, &Theme::for_dpi(300));
    page
}

impl PanelPage {
    fn placed(&mut self) -> &mut Placed {
        self.placed.as_mut().expect("placed")
    }
    fn text(&mut self) -> &mut TextPanel {
        match &mut self.placed().panel {
            Panel::Text(panel) => panel,
            Panel::Layout(_) => panic!("the Layout page"),
        }
    }
    fn layout(&mut self) -> &mut LayoutPanel {
        match &mut self.placed().panel {
            Panel::Layout(panel) => panel,
            Panel::Text(_) => panic!("the Text page"),
        }
    }
    fn gestures(&mut self, gestures: &[Gesture]) {
        with_cx(&Theme::for_dpi(300), PW5, &mut false, |cx| {
            for g in gestures {
                self.fill_gesture(g, cx);
            }
        });
    }
    fn tap(&mut self, rect: Rect) {
        let at = rect.center();
        self.gestures(&[Gesture::Down(at), Gesture::Tap(at)]);
    }
    /// What was over it is gone.
    fn back(&mut self) {
        with_cx(&Theme::for_dpi(300), PW5, &mut false, |cx| self.on_return(cx));
    }
    /// As the main loop does once `deadline` has passed.
    fn tick(&mut self) {
        let due = self.deadline().expect("something is due");
        with_cx(&Theme::for_dpi(300), PW5, &mut false, |cx| {
            cx.now = due;
            self.on_tick(cx);
        });
    }
    fn background(&mut self) {
        with_cx(&Theme::for_dpi(300), PW5, &mut false, |cx| self.on_background(cx));
    }
}

/// Held for one repeat, `more` changes a number three times and saves once,
/// when the finger lifts.
fn hold(page: &mut PanelPage, store: &Store, more: Point) {
    let saves = store.settings_saves();
    page.gestures(&[Gesture::Down(more), Gesture::LongPress(more)]);
    page.tick();
    assert_eq!(store.settings_saves(), saves, "still held");
    assert!(!page.can_auto_turn());
    page.gestures(&[Gesture::End(more)]);
    assert_eq!(store.settings_saves(), saves + 1);
    assert!(page.can_auto_turn());
}

#[test]
fn text_saves_for_all_books_and_waits_for_the_fonts() {
    let dir = tempfile::tempdir().unwrap();
    let shared = Arc::new(Mutex::new(None));
    let store = store(&dir).with_fonts(shared.clone());
    let mut p = page(env(&store), PageId::Text);
    assert!(p.busy(), "the fonts are on their way");
    let size = store.settings().typography.size_pt;
    let [more, _] = p.text().steps(Setting::SIZE);
    p.tap(more);
    assert_eq!(store.settings().typography.size_pt, size + 1.0);
    hold(&mut p, &store, more.center());
    assert_eq!(store.settings().typography.size_pt, size + 3.0);

    let fonts = p.text().tile(TextControl::Open(Part::Font)).rect();
    p.tap(fonts);
    *shared.lock().unwrap() = Some(["Bookerly", "Literata"].map(|n| FontFace { name: n.into(), file: None }).into());
    p.background();
    assert!(!p.busy());
    let first = p.text().tile(TextControl::Font(0)).rect();
    p.tap(first);
    assert_eq!(store.settings().typography.font, PUBLISHER_FONT);
    let summary = text_summary(&store.settings(), L10n::default());
    assert_eq!(summary, format!("{PUBLISHER_FONT}, {} pt", size as i32 + 3));
    // The part stays open for the next time, and for a book.
    assert_eq!(page(env(&store), PageId::Text).text().part(), Part::Font);
}

#[test]
fn layout_saves_for_all_books() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let summary = || layout_summary(&store.settings(), L10n::default());
    let mut p = page(env(&store), PageId::PageLayout);
    assert_eq!(summary(), "Bottom bar");
    let top = p.layout().tile(LayoutControl::Bar(Edge::Top)).rect();
    p.tap(top);
    assert_eq!(summary(), "Top & bottom bars");
    // A part of a bar, and what it shows.
    let part = p.layout().part(Edge::Top, 1);
    p.tap(part);
    assert!(!p.can_auto_turn(), "its list is open");
    let battery = p.layout().tile(LayoutControl::Item(Some(BarItem::Battery))).rect();
    p.tap(battery);
    p.tap(part);
    assert_eq!(store.settings().page_layout.top.slots[1], Some(BarItem::Battery));
    let sides = Margins::default().sides;
    let [more, _] = p.layout().steps(Margin::Side);
    hold(&mut p, &store, more.center());
    assert_eq!(store.settings().page_layout.margins.sides, sides + 2);
    let reset = p.layout().tile(LayoutControl::ResetMargins).rect();
    p.tap(reset);
    assert_eq!(store.settings().page_layout.margins, Margins::default());
}

/// Back is on the bar of Settings, so the panels have none, and give its room
/// to the others.
#[test]
fn a_tap_beside_the_panel_goes_back_and_a_hold_shows_the_page_alone() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let mut p = page(env(&store), PageId::Text);
    let panel = p.text().rect();
    let row = [Part::Font, Part::Size, Part::Lines].map(|part| p.text().tile(TextControl::Open(part)).rect());
    assert_eq!((row[0].x - panel.x, panel.right() - row[2].right()), (26, 26), "the whole row");
    let mut p = page(env(&store), PageId::PageLayout);
    let (panel, reset) = (p.layout().rect(), p.layout().tile(LayoutControl::ResetMargins).rect());
    assert_eq!((reset.x - panel.x, panel.right() - reset.right()), (26, 26));

    for id in [PageId::Text, PageId::PageLayout] {
        let mut p = page(env(&store), id);
        let beside = Point::new(100, 700);
        p.gestures(&[Gesture::Down(beside), Gesture::LongPress(beside)]);
        assert!(p.peek, "{id:?}");
        p.gestures(&[Gesture::End(beside)]);
        assert!(!p.peek && p.next().is_none(), "{id:?}");
        let mut b = Bench::new(&store, id);
        b.tap(Rect::new(beside.x, beside.y, 1, 1));
        assert_eq!(b.frame.top_page().map(|page| page.id()), Some(PageId::Reading), "{id:?}");
    }
}

/// Settings over the book thread, with `open` in a reader under it.
fn over_a_book(store: &Store, open: Option<OpenBook>) -> (Env, Rc<Worker>, Receiver<Command>) {
    let (worker, commands) = Worker::recording_stub();
    let engine = Rc::new(worker);
    (Env { book: Some(BookThread { engine: engine.clone(), open }), ..env(store) }, engine, commands)
}

fn laid_out(generation: u64, number: usize) -> Arc<BookPage> {
    Arc::new(BookPage {
        generation,
        number,
        part: 0,
        parts: 1,
        color: ColorMode::Gray8,
        pixels: vec![99; (PW5.w * PW5.h) as usize].into(),
        position: Position(format!("page-{number}")),
        progress: 0,
        offset: None,
        images: false,
        panels: false,
        on_panel: false,
        zoomed: false,
        grid: false,
        part_at: None,
        annotation_revision: 0,
        contrast: 0,
        hinting: Default::default(),
        deep_blacks: true,
        dark: false,
        annotations: vec![],
        painted: vec![],
        links: vec![],
        image_rects: vec![],
        mark: None,
    })
}

#[test]
fn the_page_is_the_open_books_and_the_reader_lays_it_out_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let open = OpenBook { pages: 40, current: 7, page: Some(laid_out(3, 7)), ..OpenBook::default() };
    let (env, engine, commands) = over_a_book(&store, Some(open));
    let mut p = page(env, PageId::Text);
    let asked = |commands: &Receiver<Command>| {
        let layouts = commands.try_iter().filter_map(|command| match command {
            Command::Layout { generation, position, page, preview: true, .. } => Some((generation, position, page)),
            Command::Open { .. } | Command::Close | Command::CloseOwn(_) => panic!("the book is the reader's"),
            _ => None,
        });
        layouts.collect::<Vec<_>>()
    };
    let first = asked(&commands);
    let [(generation, position, layout)] = &first[..] else { panic!("{} layouts", first.len()) };
    assert_eq!((position.0.as_str(), layout.covered), ("page-7", (AREA.y as u32, 0)), "clear of the status bar");
    assert!(p.busy());

    // Its own page comes; the reader's news waits for the reader.
    engine.put_back(Reply::Page(laid_out(3, 8)));
    engine.put_back(Reply::Preview(laid_out(*generation, 9)));
    p.background();
    assert!(!p.busy());
    let left = engine.drain();
    assert!(matches!(&left[..], [Reply::Page(page)] if page.number == 8), "{} left", left.len());

    // Taps close together make one layout, from the page shown.
    let [more, _] = p.text().steps(Setting::SIZE);
    p.tap(more);
    p.tap(more);
    assert!(asked(&commands).is_empty());
    p.tick();
    let next = asked(&commands);
    assert_eq!(next.iter().map(|l| l.1.0.as_str()).collect::<Vec<_>>(), ["page-9"]);
    drop(p);
    assert!(asked(&commands).is_empty() && engine.take_borrowed(), "the reader is told");
}

#[test]
fn without_an_open_book_the_one_read_last_opens_and_closes_with_the_page() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for (file, opens) in [("last.epub", true), ("last.pdf", false), ("gone.epub", false)] {
        let path = dir.path().join(file);
        if !file.starts_with("gone") {
            std::fs::write(&path, "book").unwrap();
        }
        store.select_home_book(&Book { path: path.clone(), ..crate::library::selection_tests::book(1) });
        let (env, engine, commands) = over_a_book(&store, None);
        let mut p = page(env.clone(), PageId::PageLayout);
        let sent: Vec<_> = commands.try_iter().collect();
        let opened = sent.iter().find_map(|command| match command {
            Command::Open { path, page, .. } => Some((path.clone(), page.covered)),
            _ => None,
        });
        assert_eq!(opened.is_some(), opens, "{file}");
        assert!(!sent.iter().any(|command| matches!(command, Command::Layout { .. })), "{file}");
        let Some((asked, covered)) = opened else {
            assert!(!p.busy(), "{file}: sample text");
            continue;
        };
        let below = (PW5.bottom() - AREA.bottom()) as u32;
        assert_eq!((asked, covered), (path, (AREA.y as u32, below)), "clear of both bars");
        // Text, opened next, has the book by the time this page is dropped.
        let next = page(env, PageId::Text);
        assert!(commands.try_iter().any(|command| matches!(command, Command::Open { .. })));
        drop(p);
        assert_eq!(commands.try_iter().count(), 0, "not closed under it");
        drop(next);
        let own = engine.borrower();
        assert!(matches!(commands.try_iter().collect::<Vec<_>>()[..], [Command::CloseOwn(g)] if g == own));
        assert!(!engine.take_borrowed(), "no reader has it open");
        // One that can't be opened gives way to the sample text.
        let (env, engine, _commands) = over_a_book(&store, None);
        p = page(env, PageId::Text);
        engine.put_back(Reply::Error { generation: engine.borrower(), message: "damaged".into() });
        p.background();
        assert!(!p.busy());
    }
}

/// A second Settings, from the Top Drawer, took the book thread: the page under
/// it asks again, under a generation of its own.
#[test]
fn a_page_come_back_to_shows_the_book_again() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    let path = dir.path().join("last.epub");
    std::fs::write(&path, "book").unwrap();
    store.select_home_book(&Book { path, ..crate::library::selection_tests::book(1) });
    let open = OpenBook { pages: 40, page: Some(laid_out(3, 7)), ..OpenBook::default() };
    for open in [None, Some(open)] {
        let (env, engine, commands) = over_a_book(&store, open);
        let mut under = page(env.clone(), PageId::Text);
        let first = engine.borrower();
        under.back();
        assert_eq!(engine.borrower(), first, "nobody took it");
        drop(page(env, PageId::PageLayout));
        commands.try_iter().for_each(drop);
        under.back();
        let now = engine.borrower();
        let asked = commands.try_iter().any(|command| {
            matches!(command, Command::Open { generation, .. } | Command::Layout { generation, .. } if generation == now)
        });
        assert!(asked && under.busy());
        engine.put_back(Reply::Page(laid_out(now, 9)));
        under.background();
        assert!(!under.busy());
    }
}

#[test]
fn both_pages_draw_on_every_screen_without_a_book() {
    let dir = tempfile::tempdir().unwrap();
    let store = store(&dir);
    for (w, h, dpi) in crate::ui::fit::SCREENS {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        for id in [PageId::Text, PageId::PageLayout] {
            let mut s = id.open(&t, screen, &env(&store));
            draw(&mut *s, &t, screen);
        }
    }
}
