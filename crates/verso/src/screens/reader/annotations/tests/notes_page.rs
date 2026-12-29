//! The Notes page: what it lists and where it opens, its panels, and the note
//! editor.

use super::*;
use crate::geom::Point;
use crate::gfx::{Canvas, ColorMode, IconRenderer, TextRenderer};
use crate::screens::reader_menu::BookKind;
use crate::ui::widgets::side_panel::Side;

/// A Notes page with what a draw and a touch need.
struct Page {
    view: View,
    t: Theme,
    text: TextRenderer,
    icons: IconRenderer,
    map: PageMap,
    mode: PageNumbers,
    stable: GeneratedPages,
    now: Instant,
}

/// How the page opens; the rest of `ViewSetup` is the same for every test.
#[derive(Default)]
struct Opened {
    ids: Option<Vec<usize>>,
    here: Option<usize>,
    kept: Option<Kept>,
    color: bool,
    fixed: bool,
    no_corner: bool,
}

impl Page {
    fn new(state: &State, (w, h, dpi): (i32, i32, u32), opened: Opened) -> Self {
        let map = PageMap::default();
        Self::numbered(state, (w, h, dpi), opened, map, PageNumbers::Screen, GeneratedPages::Screen)
    }
    fn numbered(
        state: &State,
        (w, h, dpi): (i32, i32, u32),
        opened: Opened,
        map: PageMap,
        mode: PageNumbers,
        stable: GeneratedPages,
    ) -> Self {
        let t = Theme::for_dpi(dpi);
        let now = Instant::now();
        let places = crate::screens::book_page::places(BookKind::Text, true, Side::Right);
        let setup = Setup { places, twelve_hours: false, hand: Side::Right, side: Side::Right, now };
        let store = crate::store::Store::at(std::env::temp_dir().join("verso-no-store"));
        let open = ViewSetup {
            screen: Rect::new(0, 0, w, h),
            ids: opened.ids,
            here: opened.here,
            kept: opened.kept,
            store: &store,
            color: opened.color,
            rtl: false,
            fixed: opened.fixed,
            corner: !opened.no_corner,
        };
        let view = View::new(&t, setup, open, state, numbering(&map, mode, stable));
        let (text, icons) = (TextRenderer::new(), IconRenderer::default());
        let mut page = Self { view, t, text, icons, map, mode, stable, now };
        page.draw(state);
        page
    }
    fn pw5(state: &State) -> Self {
        Self::new(state, PW5, Opened::default())
    }
    fn draw(&mut self, state: &State) -> Vec<u8> {
        let screen = self.view.screen;
        let mode = if self.view.color { ColorMode::Color32 } else { ColorMode::Gray8 };
        let mut canvas = Canvas::with_mode(screen.w as u32, screen.h as u32, mode);
        let mut hints = Vec::new();
        let mut cx = DrawCx::english(&mut canvas, &mut self.text, &mut self.icons, &self.t, &mut hints);
        self.view.draw(&mut cx, state, numbering(&self.map, self.mode, self.stable), false, Some("7"));
        canvas.raw().to_vec()
    }
    fn refresh(&mut self, state: &State) {
        self.view.refresh(state, numbering(&self.map, self.mode, self.stable));
        self.draw(state);
    }
    fn send(&mut self, g: Gesture, state: &State, busy: bool) -> Option<Event> {
        let pages = numbering(&self.map, self.mode, self.stable);
        self.view.gesture(&g, state, pages, &self.t, busy, self.now)
    }
    fn tap(&mut self, p: crate::geom::Point, state: &State) -> Option<Event> {
        self.send(Gesture::Down(p), state, false);
        let event = self.send(Gesture::Tap(p), state, false);
        self.draw(state);
        event
    }
    /// Opens the panel of entry `index` from its row.
    fn open(&mut self, index: usize, state: &State) {
        let p = self.view.row_rect(index).expect("on this page").center();
        assert!(self.tap(p, state).is_none());
    }
    fn open_list_panel(&mut self, state: &State) {
        let title = crate::geom::Point::new(self.t.sizes.margin_page * 2, self.t.mm(8.0));
        assert!(self.tap(title, state).is_none());
    }
    fn tile(&mut self, tap: Tap, state: &State) -> Option<Event> {
        let p = self.view.panel().and_then(|panel| panel.tile(tap)).expect("in the panel").rect().center();
        self.tap(p, state)
    }
}

const PW5: (i32, i32, u32) = (1236, 1648, 300);

fn numbering(map: &PageMap, mode: PageNumbers, stable: GeneratedPages) -> PageNumbering<'_> {
    PageNumbering { stable, map, mode, hidden: crate::reader::hidden::Hidden::none() }
}

/// The list, and the panels of an entry and of the list.
pub(in crate::screens::reader) fn wide_fills(t: &Theme, screen: Rect, hand: Side) -> Vec<crate::ui::fit::Fills> {
    let ids: Vec<String> = (0..30).map(|i| format!("{i}")).collect();
    let state = ready(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    let map = PageMap::default();
    let pages = || numbering(&map, PageNumbers::Screen, GeneratedPages::Screen);
    let places = crate::screens::book_page::places(BookKind::Text, true, hand);
    let setup = Setup { places, twelve_hours: false, hand, side: hand, now: Instant::now() };
    let store = crate::store::Store::at(std::env::temp_dir().join("verso-no-store"));
    let open = ViewSetup {
        screen,
        ids: None,
        here: None,
        kept: None,
        store: &store,
        color: true,
        rtl: false,
        fixed: false,
        corner: true,
    };
    let mut view = View::new(t, setup, open, &state, pages());
    let shown = |view: &mut View| {
        crate::ui::fit::drawn("Notes", t, screen, |cx| view.draw(cx, &state, pages(), false, Some("7")))
    };
    let mut all = vec![shown(&mut view)];
    let title = Point::new(t.sizes.margin_page * 2, t.mm(8.0));
    for at in [view.row_rect(0).unwrap().center(), title] {
        for g in [Gesture::Down(at), Gesture::Tap(at)] {
            view.gesture(&g, &state, pages(), t, false, Instant::now());
        }
        all.push(shown(&mut view));
        assert!(view.panel().is_some());
        view.close_panel();
    }
    all
}

#[test]
fn an_open_entry_follows_its_record_past_a_removal_and_a_removed_one_closes() {
    let state = ready(&["a", "lost", "b", "c"]);
    let mut page = Page::pw5(&state);
    page.open(3, &state);
    page.view.records_removed(&[1]);
    assert_eq!(page.view.open.as_ref().map(|open| open.about), Some(About::Entry(2)), "still \"c\"");
    page.view.records_removed(&[2]);
    assert!(page.view.open.is_none(), "its record is gone");
    let view = &mut page.view;
    view.edit_note(NoteTarget::Existing(2), &state, &page.t);
    view.records_removed(&[1]);
    assert!(matches!(view.editor().unwrap().target, NoteTarget::Existing(1)), "Save writes to \"b\"");
    view.records_removed(&[1]);
    assert!(view.mode.is_list(), "its record is gone");
    let mut subset = Page::new(&state, PW5, Opened { ids: Some(vec![0, 1, 3]), ..Default::default() });
    subset.view.records_removed(&[1]);
    assert_eq!(subset.view.subset, Some(vec![0, 2]));
}

#[test]
fn a_held_tap_on_an_entry_is_dropped_when_the_rows_reorder_under_it() {
    // Still locating: saved order. Resolved: "b" comes first.
    let mut state = State { resolving: true, ..ready(&["a", "b"]) };
    let mut page = Page::pw5(&state);
    let p = page.view.row_rect(0).unwrap().center();
    page.send(Gesture::Down(p), &state, false);
    page.refresh(&state);
    page.send(Gesture::Tap(p), &state, false);
    assert!(page.view.open.take().is_some(), "an unchanged refresh keeps the tap");
    state.resolving = false;
    let at = |(index, page)| Resolved { index, page: Some(page), last: page, offset: None };
    state.resolved = [(1, 2), (0, 5)].into_iter().map(at).collect();
    page.send(Gesture::Down(p), &state, false);
    page.refresh(&state);
    assert_eq!(page.view.entries(), [1, 0]);
    page.send(Gesture::Tap(p), &state, false);
    assert!(page.view.open.is_none(), "no entry opens");
}

#[test]
fn entries_stand_in_reading_order_and_the_list_opens_on_the_one_nearest_the_page() {
    let state = with_bookmarks();
    // 6" screens in both orientations, and 300 dpi ones.
    for size in [(600, 800, 167), (800, 600, 167), PW5, (1648, 1236, 300)] {
        for (here, nearest) in [(6, 2), (5, 1), (0, 0)] {
            let page = Page::new(&state, size, Opened { here: Some(here), ..Default::default() });
            assert_eq!(page.view.entries(), [0, 1, 3, 4, 2], "{size:?}: both kinds");
            assert!(page.view.row_rect(nearest).is_some(), "{size:?}: from page {here}");
        }
    }
    // A long list opens past its first page.
    let ids: Vec<String> = (0..60).map(|i| format!("n{i}")).collect();
    let mut long = ready(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    long.resolved = (0..60).map(|i| Resolved { index: i, page: Some(i), last: i, offset: None }).collect();
    let mut page = Page::new(&long, PW5, Opened { here: Some(41), ..Default::default() });
    assert!(page.view.row_rect(41).is_some() && page.view.shell.header.page > 0);
    // Opened while the book was laid out again: it follows the page then.
    page.view.page_changed(55);
    page.refresh(&long);
    assert!(page.view.row_rect(55).is_some());
}

#[test]
fn page_numbers_fill_in_without_moving_a_row() {
    let mut state = with_bookmarks();
    let placed = std::mem::take(&mut state.resolved);
    // In reading order from the text map already.
    (state.resolving, state.before) = (true, placed.clone());
    (state.placed_in, state.before_in) = (2, 1);
    let mut page = Page::pw5(&state);
    assert_eq!(page.view.page_labels(), [None; 5]);
    assert!(matches!(page.view.message.what, What::Text(ref text) if text.starts_with("Locating")));
    let rows = |page: &Page| [0, 1, 2, 3, 4].map(|i| page.view.row_rect(i));
    let before = rows(&page);
    (state.resolving, state.resolved) = (false, placed);
    page.refresh(&state);
    assert_eq!(page.view.page_labels(), [Some("3"), Some("5"), Some("7"), Some("7"), Some("7")]);
    assert_eq!(page.view.message.what, What::Nothing);
    assert_eq!(rows(&page), before);
}

#[test]
fn an_entrys_page_is_named_as_the_book_is_numbered_and_an_unresolved_one_says_so() {
    let mut state = with_bookmarks();
    state.collection.records[1].quotation.clear();
    state.resolved.retain(|e| e.index != 3);
    state.resolved.push(Resolved { index: 3, page: None, last: 0, offset: None });
    let entry = |label: &str| crate::document::PageMapEntry { label: label.into(), page: 4 };
    let map = || PageMap { entries: vec![entry("12"), entry("13")] };
    // In other years the date ends in its year.
    let detail = |page: &Page| page.view.panel().unwrap().heading().unwrap().1.replace(" 2026", "");
    let mut screen = Page::numbered(&state, PW5, Opened::default(), map(), PageNumbers::Screen, GeneratedPages::Screen);
    assert_eq!(screen.view.page_labels()[..2], [Some("3"), Some("5")]);
    assert_eq!(screen.view.rows[1].quote, "A page without text");
    screen.open(1, &state);
    assert_eq!(screen.view.panel().unwrap().heading().unwrap().0, "Chapter");
    assert_eq!(detail(&screen), "Page 5 (book 12–13), 15 November");
    // Before the first of the publisher's pages there is no number to show.
    let mut book = Page::numbered(&state, PW5, Opened::default(), map(), PageNumbers::Book, GeneratedPages::Screen);
    assert_eq!(book.view.page_labels()[..2], [None, Some("12")]);
    book.open(0, &state);
    assert_eq!(detail(&book), "15 November");
    // The unresolved bookmark is last, and the line above the bar counts it.
    assert_eq!(screen.view.entries().last(), Some(&3));
    assert_eq!(screen.view.message.what, What::Text("1 note isn’t found in the book".into()));
    let mut lost = Page::pw5(&state);
    lost.open(3, &state);
    assert_eq!(detail(&lost), "Unresolved, 15 November");
    let open = lost.view.panel().unwrap().tile(Tap::Open).unwrap();
    assert!(open.dimmed, "nowhere to go");
}

#[test]
fn an_offset_comes_from_the_entrys_own_resolution_or_else_the_text_map() {
    const N: usize = 64;
    let ids: Vec<String> = (0..N).map(|i| format!("a{i}")).collect();
    let mut state = ready(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    // The text map's are deliberately far from the resolved ones: a row that
    // picks the wrong source shows a wildly different number.
    for (i, a) in state.collection.records.iter_mut().enumerate() {
        a.range.start = crate::document::Position(format!("/p{i}"));
        let mapped = if i % 2 == 1 { i as u64 * 1_000 + 500 } else { 9_000_000 };
        state.offsets.insert(format!("/p{i}"), mapped);
    }
    // Reading order is the reverse of saved order. Even entries resolve with
    // an offset; odd ones with none.
    state.resolved = (0..N)
        .rev()
        .map(|i| Resolved { index: i, page: Some(i), last: i, offset: (i % 2 == 0).then_some(i as u64 * 1_000) })
        .collect();
    let stable = GeneratedPages::Generated(crate::document::StablePages { length: 10_000_000, chars: 1_000 });
    let page = Page::numbered(&state, PW5, Opened::default(), PageMap::default(), PageNumbers::Book, stable);
    assert_eq!(page.view.entries(), (0..N).rev().collect::<Vec<_>>());
    let expected: Vec<String> = (0..N).rev().map(|i| (i + 1).to_string()).collect();
    assert_eq!(page.view.page_labels(), expected.iter().map(|n| Some(n.as_str())).collect::<Vec<_>>());
}

#[test]
fn an_entrys_panel_has_what_can_be_done_with_it() {
    let state = with_bookmarks();
    let highlight = |colors: &[Tap]| {
        let mut tiles = vec![Tap::Remove, Tap::Adjust, Tap::EditNote];
        tiles.extend(colors);
        tiles.extend(Style::ALL.map(Tap::Style));
        tiles.push(Tap::Open);
        tiles
    };
    for (size, color) in [
        ((600, 800, 167), false),
        ((800, 600, 167), false),
        (PW5, false),
        ((1264, 1680, 300), true),
        ((1680, 1264, 300), true),
    ] {
        let mut page = Page::new(&state, size, Opened { color, ..Default::default() });
        page.open(0, &state);
        let panel = page.view.panel().unwrap();
        let colors = if color { Color::ALL.map(Tap::Color).to_vec() } else { vec![] };
        assert_eq!(panel.events(), highlight(&colors), "{size:?}");
        let room = page.view.shell.page();
        assert!(room.contains(panel.rect().center()) && panel.rect().y >= room.y, "{size:?}");
        for tap in panel.events() {
            let tile = panel.tile(tap).unwrap().rect();
            assert!(tile.w > 0 && tile.bottom() <= room.bottom() && tile.y >= room.y, "{size:?} {tap:?}");
        }
        page.view.open = None;
        page.open(1, &state);
        assert_eq!(
            page.view.panel().unwrap().events(),
            [Tap::Remove, Tap::EditNote, Tap::Open],
            "{size:?}: a bookmark"
        );
    }

    let mut page = Page::new(&state, (1264, 1680, 300), Opened { color: true, ..Default::default() });
    page.open(0, &state);
    assert!(page.tile(Tap::Style(Style::Highlight), &state).is_none(), "the current style");
    let event = page.tile(Tap::Style(Style::Underline), &state);
    assert!(matches!(event, Some(Event::Style(0, Style::Underline, Color::Yellow))));
    let event = page.tile(Tap::Color(Color::Blue), &state);
    assert!(matches!(event, Some(Event::Style(0, Style::Highlight, Color::Blue))));
    assert!(matches!(page.tile(Tap::Open, &state), Some(Event::Jump(0))));
    assert!(matches!(page.tile(Tap::Remove, &state), Some(Event::Remove(0))));
    let saving = State { pending: true, ..with_bookmarks() };
    for tap in [Tap::Style(Style::Underline), Tap::Color(Color::Blue), Tap::Remove] {
        assert!(matches!(page.tile(tap, &saving), Some(Event::NotReady)), "{tap:?} while saving");
    }
    assert!(page.view.open.is_some(), "it stays open through all of these");
}

#[test]
fn a_highlight_is_adjusted_only_where_it_is_known_to_be() {
    let state = with_bookmarks();
    let mut page = Page::pw5(&state);
    page.open(0, &state);
    assert!(matches!(page.tile(Tap::Adjust, &state), Some(Event::Adjust(0))));
    let checking = State { resolving: true, ..with_bookmarks() };
    assert!(matches!(page.tile(Tap::Adjust, &checking), Some(Event::NotReady)));
    let p = page.view.panel().unwrap().tile(Tap::Adjust).unwrap().rect().center();
    page.send(Gesture::Down(p), &state, true);
    let event = page.send(Gesture::Tap(p), &state, true);
    assert!(!matches!(event, Some(Event::Adjust(_))), "the page is being laid out");
    let mut unresolved = with_bookmarks();
    unresolved.resolved.clear();
    page.draw(&unresolved);
    assert!(page.tile(Tap::Adjust, &unresolved).is_none(), "no page to adjust it on");
}

#[test]
fn removing_what_has_a_note_asks_first() {
    let mut state = with_bookmarks();
    state.collection.records[0].note = Some("Why this".into());
    let mut page = Page::pw5(&state);
    page.open(0, &state);
    assert!(page.tile(Tap::Remove, &state).is_none(), "a highlight");
    assert_eq!(page.view.confirm.as_ref().map(|confirm| confirm.request), Some(0));
    state.collection.records[1].note = Some("Why here".into());
    let mut page = Page::pw5(&state);
    page.open(1, &state);
    assert!(page.tile(Tap::Remove, &state).is_none());
    assert_eq!(page.view.confirm.as_ref().map(|confirm| confirm.request), Some(1));
    // Removing it closes its panel and leaves the rest of the list.
    state.remove_with(1, 1, &mut |_| {});
    page.view.confirm = None;
    let pages = numbering(&page.map, page.mode, page.stable);
    page.view.after_remove(1, &state, pages);
    page.draw(&state);
    assert!(page.view.open.is_none());
    assert_eq!(page.view.entries(), [0, 2, 3, 1]);
}

#[test]
fn text_the_list_cuts_is_whole_in_the_panel() {
    let mut state = with_bookmarks();
    let long = |word: &str| format!("{word} ").repeat(400) + "end";
    state.collection.records[0].quotation = long("passage");
    state.collection.records[0].note = Some(long("thought"));
    let mut page = Page::pw5(&state);
    page.open(0, &state);
    let (first, pages) = page.view.panel().unwrap().text().map(|(l, n)| (l.concat(), n)).unwrap();
    assert!(first.starts_with("passage") && pages > 1);
    page.view.open = None;
    page.open(1, &state);
    assert_eq!(page.view.panel().unwrap().text(), None, "nothing is cut");
}

#[test]
fn the_title_opens_what_to_show_and_colours_list_only_their_highlights() {
    let mut state = with_bookmarks();
    let mut h2 = entry("h2", None);
    (h2.style, h2.color) = (Style::Underline, Color::Blue);
    state.collection.add(h2);
    state.collection.records[2].color = Color::Blue;
    state.resolved.insert(0, Resolved { index: 5, page: Some(1), last: 1, offset: None });
    let colorsoft = (1264, 1680, 300);
    let mut page = Page::new(&state, colorsoft, Opened { color: true, ..Default::default() });
    page.open_list_panel(&state);
    for (tap, listed) in [
        (Tap::Show(Show::Bookmarks), vec![1, 3, 4]),
        (Tap::Show(Show::Highlights), vec![5, 0, 2]),
        (Tap::Color(Color::Blue), vec![5, 2]),
        (Tap::Color(Color::Yellow), vec![0]),
        (Tap::Color(Color::Yellow), vec![5, 0, 2]),
        (Tap::Color(Color::Blue), vec![5, 2]),
        (Tap::Show(Show::Bookmarks), vec![1, 3, 4]),
        (Tap::Show(Show::All), vec![5, 0, 1, 3, 4, 2]),
    ] {
        assert!(page.tile(tap, &state).is_none());
        assert_eq!(page.view.entries(), listed, "{tap:?}");
    }
    assert!(matches!(page.tile(Tap::Export, &state), Some(Event::Export)));
    page.open_list_panel(&state);
    assert!(matches!(page.tile(Tap::Import, &state), Some(Event::Preview(_))));
    // Gray screens have no colours, and a tapped overlap nothing to choose.
    let mut gray = Page::pw5(&state);
    gray.open_list_panel(&state);
    assert!(!gray.view.panel().unwrap().events().iter().any(|tap| matches!(tap, Tap::Color(_))));
    let mut subset = Page::new(&state, colorsoft, Opened { ids: Some(vec![2]), color: true, ..Default::default() });
    subset.open_list_panel(&state);
    assert_eq!(subset.view.panel().unwrap().events(), [Tap::Import, Tap::Export]);
}

#[test]
fn the_list_comes_back_from_contents_as_it_was_left() {
    let ids: Vec<String> = (0..40).map(|i| format!("n{i}")).collect();
    let mut state = ready(&ids.iter().map(String::as_str).collect::<Vec<_>>());
    state.resolved = (0..40).map(|i| Resolved { index: i, page: Some(i), last: i, offset: None }).collect();
    let mut page = Page::new(&state, PW5, Opened { here: Some(0), ..Default::default() });
    page.open_list_panel(&state);
    page.tile(Tap::Show(Show::Highlights), &state);
    page.view.close_panel();
    assert!(!page.view.take_turned());
    assert!(page.view.on_key(crate::platform::KeyAction::PageNext));
    assert!(page.view.take_turned() && !page.view.take_turned(), "counts towards `screen_flash`, once");
    let kept = page.view.kept();
    let back = Page::new(&state, PW5, Opened { here: Some(0), kept, ..Default::default() });
    assert_eq!((back.view.show, back.view.shell.header.page), (Show::Highlights, 1));
    let subset = Page::new(&state, PW5, Opened { ids: Some(vec![0]), ..Default::default() });
    assert!(subset.view.kept().is_none(), "Notes then opens in full");
}

#[test]
fn a_panel_over_the_page_shows_the_note_keeps_off_the_highlight_and_closes_beside_it() {
    let mut state = with_bookmarks();
    state.collection.records[0].note = Some("Compare with page 8".into());
    let screen = Rect::new(0, 0, PW5.0, PW5.1);
    for y in [100, 700, 1500] {
        let line = Rect::new(400, y, 700, 74);
        let mut page = Page::pw5(&state);
        page.view = page.view.over_page(Some(0), vec![line]);
        page.draw(&state);
        assert!(page.view.shows_page() && !page.view.on_list());
        let panel = page.view.panel().unwrap();
        let rect = panel.rect();
        assert!(rect.intersect(&line).is_none() && screen.contains(rect.center()), "{line:?}: {rect:?}");
        assert_eq!(panel.heading(), None);
        assert_eq!(panel.text().unwrap().0.join(" "), "Compare with page 8");
        assert!(!panel.events().contains(&Tap::Open), "it is on this page");
        let event = page.tile(Tap::Style(Style::Underline), &state);
        assert!(matches!(event, Some(Event::Style(0, ..))) && page.view.open.is_some(), "it stays open");
        assert!(matches!(page.tap(line.center(), &state), Some(Event::Close)));
    }
}

#[test]
fn a_panel_over_the_page_goes_when_its_highlight_does_or_moves() {
    let state = with_bookmarks();
    let over = || {
        let mut page = Page::pw5(&state);
        page.view = page.view.over_page(Some(0), vec![Rect::new(400, 700, 700, 74)]);
        page.draw(&state);
        assert!(!page.view.astray());
        page
    };
    let mut page = over();
    page.view.records_removed(&[0]);
    assert!(page.view.astray());
    let mut page = over();
    page.view.page_changed(4);
    assert!(page.view.astray());
    // The note being typed stays; the panel under it isn't gone back to.
    let mut page = over();
    page.view.edit_note(NoteTarget::Existing(0), &state, &page.t);
    page.view.page_changed(4);
    assert!(!page.view.astray());
    assert_eq!(page.view.note_over_page().unwrap().0, [], "nowhere to keep in view");
    let above = Point::new(600, 300);
    assert!(matches!(page.tap(above, &state), Some(Event::Close)));
}

#[test]
fn the_note_editor_saves_with_its_key_and_deletes_a_saved_note() {
    let mut state = ready(&["first", "second"]);
    state.collection.records[0].note = Some("Old\nnote".into());
    let mut page = Page::pw5(&state);
    page.open(0, &state);
    assert!(page.tile(Tap::EditNote, &state).is_none());
    let view = &mut page.view;
    assert!(view.editing_note() && !view.on_list());
    assert_eq!(view.editor().unwrap().text(), "Old\nnote", "existing text (with its break) is editable");
    assert!(matches!(view.input(&TextInput::Insert(" more".into())), (true, None)));
    let delete = view.editor().unwrap().delete_tile().unwrap().rect().center();
    assert!(matches!(page.tap(delete, &state), Some(Event::DeleteNote(0))), "at once");
    match page.view.input(&TextInput::Submit) {
        (true, Some(Event::SaveNote(NoteTarget::Existing(0), text))) => assert_eq!(text, "Old\nnote more"),
        _ => panic!("Submit saves"),
    }
    assert!(page.view.editing_note(), "until it is saved");
    page.view.close_note();
    assert!(!page.view.editing_note());
    assert!(page.view.open.is_some(), "back at the entry's panel");
    // The × empties it; an entry without a note has none to delete.
    page.view.edit_note(NoteTarget::Existing(0), &state, &page.t);
    page.draw(&state);
    let clear = page.view.editor().unwrap().clear_rect(&page.t).unwrap().center();
    assert!(page.tap(clear, &state).is_none());
    assert_eq!(page.view.editor().unwrap().text(), "");
    assert!(page.view.editor().unwrap().clear_rect(&page.t).is_none());
    page.view.edit_note(NoteTarget::Existing(1), &state, &page.t);
    assert!(page.view.editor().unwrap().delete_tile().is_none());
}

#[test]
fn a_changed_note_asks_before_it_closes() {
    let mut state = ready(&["first"]);
    state.collection.records[0].note = Some("Kept".into());
    let above = Point::new(600, 300);
    // What is typed, and whether that is a change.
    for (typed, asks) in [("", false), ("  ", false), (" more", true)] {
        let mut page = Page::pw5(&state);
        let mut edit = || {
            page.view.edit_note(NoteTarget::Existing(0), &state, &page.t);
            page.view.input(&TextInput::Insert(typed.into()));
            page.draw(&state);
            assert!(page.tap(above, &state).is_none());
            assert_eq!(page.view.editor().is_some_and(|editor| editor.asks().is_some()), asks, "{typed:?}");
            assert_eq!(page.view.editing_note(), asks);
        };
        edit();
        if !asks {
            continue;
        }
        let answer = |page: &mut Page, i: usize| {
            let p = page.view.editor().unwrap().asks().unwrap().answers()[i].rect().center();
            page.tap(p, &state)
        };
        // Beside the question: back to the keys, with what was typed.
        assert!(page.tap(Point::new(20, 20), &state).is_none());
        assert_eq!(page.view.editor().unwrap().text(), "Kept more");
        assert!(page.tap(above, &state).is_none());
        assert!(matches!(answer(&mut page, 0), Some(Event::SaveNote(_, text)) if text == "Kept more"));
        assert!(page.view.editor().unwrap().asks().is_none(), "a save that fails leaves it open");
        assert!(page.tap(above, &state).is_none());
        assert!(answer(&mut page, 1).is_none());
        assert!(!page.view.editing_note(), "left as it was");
    }
}

#[test]
fn a_note_takes_4000_characters_and_then_says_so() {
    let mut state = ready(&["first"]);
    state.collection.records[0].note = Some("word ".repeat(NOTE_LIMIT / 5));
    let mut page = Page::pw5(&state);
    page.view.edit_note(NoteTarget::Existing(0), &state, &page.t);
    page.draw(&state);
    assert_eq!(page.view.editor().unwrap().text().len(), 4000);
    assert!(matches!(page.view.input(&TextInput::Insert("x".into())), (true, Some(Event::NoteFull))));
    page.view.input(&TextInput::Backspace);
    assert!(matches!(page.view.input(&TextInput::Insert("x".into())), (true, None)));
    assert!(page.view.editor().unwrap().text().ends_with("wordx"));
}

#[test]
fn the_list_moves_up_for_the_entry_whose_note_is_written() {
    let state = ready(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"]);
    let mut page = Page::pw5(&state);
    let before = page.draw(&state);
    let last = (0..12).rev().find(|&i| page.view.row_rect(i).is_some()).unwrap();
    let rows = [page.view.row_rect(0).unwrap(), page.view.row_rect(last).unwrap()];
    let ink = |pixels: &[u8], y: i32| {
        let w = PW5.0 as usize;
        pixels[y as usize * w..(y as usize + 60) * w].to_vec()
    };
    // Its first line is drawn where the list was, or on the last row above.
    page.view.edit_note(NoteTarget::Existing(0), &state, &page.t);
    let top = page.view.editor().unwrap().top().unwrap();
    assert!(rows[0].bottom() < top && top < rows[1].bottom(), "the last one would be hidden");
    assert!(ink(&page.draw(&state), rows[0].y) == ink(&before, rows[0].y));
    page.view.edit_note(NoteTarget::Existing(last), &state, &page.t);
    let moved = page.draw(&state);
    let start = (0..top - 60).find(|&y| ink(&moved, y) == ink(&before, rows[1].y));
    assert!(start.is_some_and(|y| y + rows[1].h <= top), "{start:?}");
}

/// On its side the page has two columns, whose entries don't end together: what
/// shows above the editor is whole, and nothing of the page's bottom bar.
#[test]
fn the_list_moved_up_for_a_note_shows_no_part_of_an_entry() {
    let mut state = ready(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n"]);
    for (i, record) in state.collection.records.iter_mut().enumerate() {
        record.quotation = "Quoted words of the book ".repeat(1 + i * 5 % 7);
        record.chapter = format!("Chapter {}", (i + 1) / 3);
    }
    let (w, h, dpi) = (PW5.1, PW5.0, PW5.2);
    let mut page = Page::new(&state, (w, h, dpi), Opened::default());
    let before = page.draw(&state);
    let margin = page.t.sizes.margin_page;
    let line = |pixels: &[u8], column: Rect, y: i32| {
        // Without the margins, where the other column's ring may reach.
        let inside = column.inset_xy(margin, 0);
        pixels[(y * w + inside.x) as usize..(y * w + inside.right()) as usize].to_vec()
    };
    let places: Vec<(Rect, Rect)> = page.view.laid.as_ref().unwrap().places(0).collect();
    let foot = page.view.shell.list(&page.t).bottom();
    let (mut cut_above, mut cut_below, mut below_list) = (0, 0, 0);
    let pictures: Vec<_> = (0..places.len())
        .map(|i| {
            page.view.edit_note(NoteTarget::Existing(i), &state, &page.t);
            (page.view.editor().unwrap().top().unwrap(), page.draw(&state))
        })
        .collect();
    for (&(_, entry), (top, moved)) in places.iter().zip(&pictures) {
        let same =
            |lift: i32| (entry.y..entry.bottom()).all(|y| line(&before, entry, y) == line(moved, entry, y - lift));
        let mut lifts = std::iter::once(0).chain(places.iter().map(|(_, row)| row.y).filter(|&y| y <= entry.y));
        let lift = lifts.find(|&lift| entry.bottom() - lift <= *top && same(lift)).expect("it is whole");
        let end = top + lift;
        for &(head, row) in &places {
            for (part, last) in [(head, row.bottom()), (row, row.bottom())] {
                let (above, below) = (part.y < lift, last > end);
                let shown = part.y.max(lift)..part.bottom().min(end);
                cut_above += i32::from(above && !shown.is_empty());
                cut_below += i32::from(below && !shown.is_empty());
                for y in shown {
                    let now = line(moved, part, y - lift);
                    let blank = now.iter().all(|&p| p == PAPER);
                    assert!(if above || below { blank } else { now == line(&before, part, y) }, "{part:?} at {y}");
                }
            }
        }
        below_list += i32::from(foot < end);
        let blank =
            |y: i32| moved[((y - lift) * w) as usize..((y - lift + 1) * w) as usize].iter().all(|&p| p == PAPER);
        assert!((foot..end).all(blank), "the bottom bar");
    }
    assert!(cut_above > 0 && cut_below > 0 && below_list > 0, "{cut_above} {cut_below} {below_list}");
}

#[test]
fn a_list_opened_while_loading_fills_when_loaded_and_a_subset_stays_narrow() {
    let mut state = State::default();
    let mut full = Page::pw5(&state);
    assert!(full.view.entries().is_empty(), "empty while loading");
    let mut loaded = Collection::default();
    loaded.add(entry("first", None));
    loaded.add(entry("second", None));
    state.apply(worker::Reply::Loaded(Ok((loaded, "fp".into()))), 1, &mut |_| {});
    full.refresh(&state);
    assert_eq!(full.view.entries(), [0, 1]);
    let mut subset = Page::new(&state, PW5, Opened { ids: Some(vec![1]), ..Default::default() });
    subset.refresh(&state);
    assert_eq!(subset.view.entries(), [1]);
}

#[test]
fn a_failed_save_shows_over_the_bar_and_its_button_tries_again() {
    let state = State { save_error: Some("No space left on device".into()), ..with_bookmarks() };
    let mut page = Page::pw5(&state);
    assert!(matches!(page.view.message.what, What::Retry(ref text) if text.contains("No space left")));
    let (retry, message) = (page.view.retry.rect(), page.view.message.text);
    assert!(message.right() < retry.x && retry.bottom() <= page.view.shell.list(&page.t).bottom());
    let below = |row: Rect| row.bottom() <= message.y.min(retry.y);
    assert!((0..5).filter_map(|i| page.view.row_rect(i)).all(below), "no entry is under it");
    assert!(matches!(page.tap(retry.center(), &state), Some(Event::Retry)));
}

#[test]
fn an_empty_page_says_only_what_the_book_can_do() {
    let state = ready(&[]);
    for (fixed, no_corner, says) in [
        (false, false, "Hold a word and drag to highlight. Tap the top right corner of a page to bookmark it."),
        (true, false, "Tap the top right corner of a page to bookmark it."),
        (false, true, "Hold a word and drag to highlight. Choose Bookmark in the menu to bookmark a page."),
        (true, true, "Choose Bookmark in the menu to bookmark a page."),
    ] {
        let page = Page::new(&state, PW5, Opened { fixed, no_corner, ..Default::default() });
        assert_eq!(page.view.empty_hint(), says);
        // Quick settings can switch the taps while the page is open.
        let mut switched = Page::new(&state, PW5, Opened { fixed, no_corner: !no_corner, ..Default::default() });
        switched.view.set_corner(!no_corner);
        assert_eq!(switched.view.empty_hint(), says);
    }
}
