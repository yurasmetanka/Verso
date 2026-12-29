//! Searching the book: hits, their highlights and the way back.

use super::*;
use crate::screens::book_page::Place;
use crate::screens::reader::search::{BarEvent, SearchEvent};

#[test]
fn search_hits_highlight_navigate_and_return_to_where_search_began() {
    use crate::document::{SearchBatch, SearchHit, SearchStatus, Selection, TextRange, thread::SearchRequest};
    use crate::geom::Point;
    let (worker, commands) = Worker::recording_stub();
    let screen = Rect::new(0, 0, 600, 800);
    let theme = Theme::for_dpi(150);
    let mut r = Reader::new(
        screen,
        150,
        Rc::new(worker),
        Store::at(std::env::temp_dir().join("verso-search-reader-unused")),
        "book".into(),
        1,
        Settings::default(),
        Vec::new(),
        Position::default(),
    );
    let page = |number: usize| {
        Arc::new(Page {
            generation: 1,
            number,
            part: 0,
            parts: 1,
            color: crate::gfx::ColorMode::Gray8,
            pixels: vec![255; 600 * 800].into(),
            position: Position(format!("page-{number}")),
            progress: 0,
            offset: None,
            images: false,
            panels: false,
            on_panel: false,
            grid: false,
            zoomed: false,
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
    };
    r.pages = 10;
    r.layout = LayoutState::Idle { trying: false };
    r.shown = Some(page(2));
    r.target = 2;
    r.cache.insert(page(2), (2, 0));
    r.cache.insert(page(3), (2, 0));
    let mut cx = EventCx {
        theme: &theme,
        screen,
        now: Instant::now(),
        toast: &mut None,
        forced: &mut Vec::new(),
        needs_redraw: &mut false,
        swipe: &mut None,
        battery: None,
        dark: false,
        l10n: L10n::default(),
    };
    // Neighbour prefetches are covered elsewhere.
    let drain = || commands.try_iter().filter(|c| !matches!(c, Command::Page { .. })).collect::<Vec<_>>();
    r.open_search(Some("  Ada "), &mut cx);
    let request = match drain().as_slice() {
        [Command::Search { request, query }] if query == "Ada" => *request,
        _ => panic!("expected one search"),
    };
    let hit = |page: usize| SearchHit {
        range: TextRange { start: Position(format!("hit-{page}")), end: Position(format!("end-{page}")) },
        page,
        before: "Paragraph. ".into(),
        matched: "Ada".into(),
        after: " watched.".into(),
        boxes: vec![],
        offset: None,
    };
    let batch =
        SearchBatch { hits: vec![hit(3), hit(7)], searched_pages: 10, pages: 10, status: SearchStatus::Finished };
    let stale = SearchRequest { id: request.id + 1, ..request };
    r.receive(Reply::Search { request: stale, result: Ok(batch.clone()) }, &mut cx);
    assert!(r.search.hits.is_empty(), "replies for other requests are ignored");
    r.receive(Reply::Search { request, result: Ok(batch) }, &mut cx);
    assert_eq!(r.search.hits.len(), 2);

    // A cached hit page shows at once, then its range is highlighted.
    r.on_search(SearchEvent::Open(0), &mut cx);
    assert!(matches!(r.overlay, Overlay::None));
    assert_eq!(r.shown.as_ref().unwrap().number, 3);
    assert_eq!(r.search.origin.as_ref().unwrap().position, Position("page-2".into()));
    let highlight = match drain().as_slice() {
        [Command::Select { request, query: SelectionQuery::Range(range) }] => {
            assert_eq!(range.start, Position("hit-3".into()));
            *request
        }
        _ => panic!("expected a highlight request"),
    };
    assert_eq!((highlight.page, highlight.id & HIGHLIGHT_ID), (3, HIGHLIGHT_ID));
    let folded = |r: &Reader| r.search_bar.as_ref().unwrap().folded();
    assert!(!folded(&r));
    // The bar would stand over this hit: it goes small.
    let rects = vec![Rect::new(10, 780, 50, 15)];
    let found = Selection {
        start_page: 0,
        start_visible: true,
        end_visible: true,
        start_rtl: false,
        end_rtl: false,
        context: None,
        offset: None,
        range: TextRange { start: Position("hit-3".into()), end: Position("end-3".into()) },
        text: "Ada".into(),
        rects: rects.clone(),
    };
    r.receive(Reply::Selection { request: highlight, result: Ok(Some(found.clone())) }, &mut cx);
    assert_eq!(r.highlight.as_ref().map(|(_, r)| r.clone()), Some(rects));
    assert!(folded(&r));
    // Opening the hit already shown settles at once: no turn stays pending.
    // Opening a hit from the results shows the bar large.
    r.open_hit(0, true, &mut cx);
    assert!(!r.turn_pending);
    assert!(!folded(&r));
    drain();

    // Touches on the bar never turn pages or follow a link under it;
    // touches above it still do.
    let bar = r.search_bar.as_ref().unwrap().rect();
    let on_bar = Point::new(bar.x + 4, bar.center().y);
    let mut linked = (**r.shown.as_ref().unwrap()).clone();
    linked.links = vec![(0, Rect::new(on_bar.x - 20, on_bar.y - 10, 40, 20))];
    r.shown = Some(Arc::new(linked));
    r.on_gesture(Gesture::Down(on_bar), &mut cx);
    r.on_gesture(Gesture::Tap(on_bar), &mut cx);
    assert_eq!(r.shown.as_ref().unwrap().number, 3);
    assert!(r.link_pending.is_none());

    // The line at the top makes the bar small, and so does a swipe down on
    // it. Small, it takes the page's bottom bar's place: a tap on its middle
    // opens it, and so does a swipe up from anywhere on the bottom edge,
    // which opens no menu meanwhile.
    assert!(r.settings.page_layout.bottom.on);
    let swipe = |r: &mut Reader, cx: &mut EventCx, dir: Direction, from: Point, to_y: i32| {
        r.on_gesture(Gesture::Down(from), cx);
        r.on_gesture(Gesture::Swipe { dir, from, to: Point::new(from.x, to_y) }, cx);
    };
    let tap = |r: &mut Reader, cx: &mut EventCx, p: Point| {
        r.on_gesture(Gesture::Down(p), cx);
        r.on_gesture(Gesture::Tap(p), cx);
    };
    let fold = r.search_bar.as_ref().unwrap().line_touch().center();
    tap(&mut r, &mut cx, fold);
    assert!(folded(&r));
    draw_reader(&mut r, &theme);
    let [previous, middle, next] = r.search_bar.as_ref().unwrap().folded_touch()[..] else {
        panic!("expected ‹, the middle and ›")
    };
    let beside = Point::new(bar.x + 2, bar.bottom() - 2);
    tap(&mut r, &mut cx, previous.center());
    assert_eq!((r.search.current, r.shown.as_ref().unwrap().number), (Some(0), 3), "nothing before the first");
    tap(&mut r, &mut cx, middle.center());
    assert!(!folded(&r));
    swipe(&mut r, &mut cx, Direction::Down, bar.center(), 799);
    assert!(folded(&r));
    // From the page above that edge, it opens the menu.
    swipe(&mut r, &mut cx, Direction::Up, Point::new(300, 600), 300);
    assert!(matches!(r.overlay, Overlay::Menu(_)) && folded(&r));
    r.overlay = Overlay::None;
    swipe(&mut r, &mut cx, Direction::Up, beside, 500);
    assert!(!folded(&r));
    assert!(matches!(r.overlay, Overlay::None));
    assert_eq!(r.shown.as_ref().unwrap().number, 3);

    // An uncached hit asks the book thread to locate it; only that jump's
    // reply decides the page, not an earlier prefetch. Stepping with the
    // small bar's › keeps it small.
    tap(&mut r, &mut cx, fold);
    tap(&mut r, &mut cx, next.center());
    let (jump, highlight) = match drain().as_slice() {
        [Command::Position { position, jump, .. }, Command::Select { request, .. }] => {
            assert_eq!(*position, Position("hit-7".into()));
            assert_eq!(request.page, 7);
            (*jump, *request)
        }
        _ => panic!("expected a jump and a highlight"),
    };
    r.receive(Reply::Page(page(4)), &mut cx);
    assert_eq!(r.shown.as_ref().unwrap().number, 3);
    // The highlight found before its page arrives waits for it; the bar
    // stays folded.
    let rects = vec![Rect::new(10, 400, 50, 15)];
    let found = Selection { rects: rects.clone(), ..found };
    r.receive(Reply::Selection { request: highlight, result: Ok(Some(found)) }, &mut cx);
    assert!(r.highlight.is_none(), "a different page drops the old highlight");
    r.receive(Reply::Jumped { jump, page: page(7) }, &mut cx);
    assert_eq!(r.shown.as_ref().unwrap().number, 7);
    assert_eq!(r.highlight.as_ref().map(|(_, r)| r.clone()), Some(rects));
    assert!(folded(&r));
    assert_eq!(r.search.current, Some(1));

    // A new query from Results drops the old hit's mark but keeps the bar
    // and the way back; until one of its hits opens, › opens the first.
    r.on_search(SearchEvent::Submit("Lovelace".into()), &mut cx);
    let request = match drain().as_slice() {
        [Command::Search { request, query }] if query == "Lovelace" => *request,
        _ => panic!("expected the new search"),
    };
    let batch =
        SearchBatch { hits: vec![hit(3), hit(7)], searched_pages: 10, pages: 10, status: SearchStatus::Finished };
    r.receive(Reply::Search { request, result: Ok(batch) }, &mut cx);
    assert!(r.highlight.is_none() && r.highlight_pending.is_none() && r.highlight_found.is_none());
    assert!(r.search_bar.is_some() && r.search.origin.is_some());
    r.on_bar(BarEvent::Next, &mut cx);
    assert_eq!(r.search.current, Some(0));
    assert!(drain().iter().any(|c| matches!(c, Command::Select { request, .. } if request.page == 3)));
    r.on_bar(BarEvent::Next, &mut cx);
    assert_eq!(r.search.current, Some(1));
    drain();

    r.on_bar(BarEvent::Return, &mut cx);
    let jump = match drain().as_slice() {
        [Command::Position { position, jump, .. }] if *position == Position("page-2".into()) => *jump,
        _ => panic!("expected a jump back to the origin"),
    };
    r.receive(Reply::Jumped { jump, page: page(2) }, &mut cx);
    assert_eq!(r.shown.as_ref().unwrap().number, 2);
    r.cache.insert(page(3), (2, 0));
    assert!(r.search.origin.is_none() && r.search_bar.is_none());
    let forward = Point::new(590, 700);
    r.on_gesture(Gesture::Down(forward), &mut cx);
    r.on_gesture(Gesture::Tap(forward), &mut cx);
    assert_eq!(r.shown.as_ref().unwrap().number, 3, "normal reading resumes");

    // The session survives; a relayout re-runs the query for its pages.
    r.open_search(None, &mut cx);
    assert_eq!(r.search.hits.len(), 2);
    assert!(drain().is_empty());
    r.overlay = Overlay::None;
    r.relayout();
    // A hit stepped to during the debounce keeps the old hits and goes by
    // its text position; the search waits for the Layout.
    r.on_bar(BarEvent::Previous, &mut cx);
    assert!(drain().is_empty());
    assert_eq!((r.search.hits.len(), r.pending_position.clone()), (2, Some(Position("hit-3".into()))));
    cx.now = Instant::now() + Duration::from_secs(1);
    r.on_tick(&mut cx);
    match drain().as_slice() {
        [Command::Layout { generation: 2, .. }, Command::Search { request, query }] => {
            assert_eq!((request.generation, query.as_str()), (2, "Lovelace"));
        }
        _ => panic!("expected a relayout and a fresh search"),
    }
    // Ending the search after a sleep interrupted the search doesn't restart it.
    r.search.cancel(&r.worker);
    drain();
    r.on_bar(BarEvent::Stay, &mut cx);
    assert!(drain().is_empty());
    assert!(r.search_bar.is_none() && r.search.origin.is_none() && r.highlight.is_none());
}

#[test]
fn a_pdf_hit_opens_the_part_holding_it_and_is_marked_there_only() {
    use crate::document::{SearchHit, Selection, TextRange};
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = test_reader("pdf-hit");
    let mut cx = EventCx {
        theme: &theme,
        screen: Rect::new(0, 0, 600, 800),
        now: Instant::now(),
        toast: &mut None,
        forced: &mut vec![],
        needs_redraw: &mut false,
        swipe: &mut None,
        battery: None,
        dark: false,
        l10n: L10n::default(),
    };
    let opened = Reply::Opened {
        columns: 1,
        contents_pending: false,
        generation: 1,
        metadata: Default::default(),
        toc: Default::default(),
        page_map: Default::default(),
        pages: 4,
        current: 0,
        part: 0,
        lost: false,
        pdf: Some(PdfView { view: pdf::View::Width, ..PdfView::default() }),
        flows: vec![],
        starts: vec![],
    };
    r.receive(opened, &mut cx);
    r.receive(Reply::Page(Arc::new(Page { parts: 2, ..(*test_page(1, 0)).clone() })), &mut cx);
    commands.try_iter().for_each(drop);
    // A hit at the foot of page 3, in its bottom part.
    let boxes = vec![[300.0, 740.0, 306.0, 752.0]];
    let at = pdf::position(2, 1);
    let hit = SearchHit {
        range: TextRange { start: at.clone(), end: at.clone() },
        page: 2,
        before: String::new(),
        matched: "3".into(),
        after: String::new(),
        boxes: boxes.clone(),
        offset: None,
    };
    r.search.hits = vec![hit];
    r.on_search(SearchEvent::Open(0), &mut cx);
    let sent: Vec<_> = commands.try_iter().filter(|c| !matches!(c, Command::Page { .. })).collect();
    let (jump, request) = match sent.as_slice() {
        [
            Command::Position { position, jump, .. },
            Command::Select { request, query: SelectionQuery::Boxes { at: a, boxes: b } },
        ] if *position == at && *a == at && *b == boxes => (*jump, *request),
        _ => panic!("expected a jump to the bottom part and its hit rects"),
    };
    let shown =
        |part| Arc::new(Page { part, parts: 2, position: pdf::position(2, part), ..(*test_page(1, 2)).clone() });
    let rects = vec![Rect::new(280, 700, 12, 22)];
    let found = Selection {
        range: TextRange { start: at.clone(), end: at.clone() },
        text: String::new(),
        rects: rects.clone(),
        start_page: 2,
        start_visible: true,
        end_visible: true,
        start_rtl: false,
        end_rtl: false,
        context: None,
        offset: None,
    };
    r.receive(Reply::Jumped { jump, page: shown(1) }, &mut cx);
    r.receive(Reply::Selection { request, result: Ok(Some(found)) }, &mut cx);
    assert_eq!(
        (r.shown.as_ref().map(|p| (p.number, p.part)), r.highlight.clone().map(|(_, r)| r)),
        (Some((2, 1)), Some(rects.clone()))
    );
    // Rects for another part of the page aren't drawn over this one.
    assert!(r.hit_shown(request, &at) && !r.hit_shown(request, &pdf::position(2, 0)));
    // Rects that arrive before their page is on screen wait for it.
    r.highlight = None;
    r.shown = Some(shown(0));
    r.highlight_pending = Some(request);
    let found = Selection {
        range: TextRange { start: at.clone(), end: at.clone() },
        text: String::new(),
        rects: rects.clone(),
        start_page: 2,
        start_visible: true,
        end_visible: true,
        start_rtl: false,
        end_rtl: false,
        context: None,
        offset: None,
    };
    r.receive(Reply::Selection { request, result: Ok(Some(found)) }, &mut cx);
    assert!(r.highlight.is_none() && r.highlight_found.is_some());
    r.display(shown(1), &mut cx);
    assert_eq!(r.highlight.clone().map(|(_, r)| r), Some(rects));
    assert!(r.highlight_found.is_none());
    remove_store("pdf-hit");
}

fn hits(count: usize) -> Vec<crate::document::SearchHit> {
    use crate::document::{SearchHit, TextRange};
    let hit = |i: usize| SearchHit {
        range: TextRange { start: Position(format!("hit-{i}")), end: Position(format!("end-{i}")) },
        page: i,
        before: "Paragraph. ".into(),
        matched: "Ada".into(),
        after: " watched the tide come in over the flats. ".repeat(1 + i % 3),
        boxes: vec![],
        offset: None,
    };
    (0..count).map(hit).collect()
}

pub(super) fn searching(name: &str, count: usize) -> (Reader, std::sync::mpsc::Receiver<Command>) {
    use crate::document::SearchStatus;
    let (mut r, commands) = test_reader(name);
    (r.pages, r.layout) = (200, LayoutState::Idle { trying: false });
    place(&mut r, 94);
    r.search.query = "Ada".into();
    (r.search.hits, r.search.pages) = (hits(count), 200);
    (r.search.searched_pages, r.search.status) = (50, Some(SearchStatus::Searching));
    (r, commands)
}

fn view(r: &Reader) -> &super::super::search::SearchView {
    let Overlay::Search(view) = &r.overlay else { panic!("the search page is open") };
    view
}

/// The first button of the page and of the bar go to the page where the
/// search began, and both name it.
#[test]
fn the_way_back_names_the_page_where_the_search_began() {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = searching("search-back", 3);
    test_cx(&theme, |cx| {
        r.open_hit(1, true, cx);
        assert_eq!(r.search_began().as_deref(), Some("95"));
        // From one result to the next it stays.
        r.shown = Some(test_page(1, 1));
        r.on_bar(BarEvent::Next, cx);
        assert_eq!(r.search_began().as_deref(), Some("95"));
        r.open_search(None, cx);
    });
    draw_reader(&mut r, &theme);
    let button = view(&r).shell().button(Place::Page).expect("the way back");
    commands.try_iter().for_each(drop);
    tap_at(&mut r, &theme, button.center());
    let back = |c: Command| matches!(c, Command::Position { position, .. } if position.0 == "page-94");
    assert!(commands.try_iter().any(back), "to where it began, not to the last result");
    assert!(r.search.origin.is_none() && r.search_bar.is_none());
    // It is at the edge where the hand is, wherever a panel last opened.
    assert!(button.right() > 580, "{button:?}");
    r.menu_side = Some(Side::Right);
    test_cx(&theme, |cx| {
        r.open_hit(1, true, cx);
        r.search_bar.as_mut().unwrap().set_folded(true);
        r.open_search(None, cx);
    });
    // The other hand, chosen in Settings over this page.
    r.store.update_settings(|s| s.set_hand(crate::store::Hand::Left)).unwrap();
    test_cx(&theme, |cx| r.on_background(cx));
    let left = view(&r).shell().button(Place::Page).expect("the way back");
    assert!(left.x < 20, "{left:?}");
    let bar = r.search_bar.as_ref().unwrap();
    assert!(bar.hand() == Side::Left && bar.folded());
    // Page numbers of an earlier layout say nothing.
    test_cx(&theme, |cx| r.open_hit(1, true, cx));
    r.cache.generation += 1;
    assert_eq!(r.search_began(), None);
    remove_store("search-back");
}

/// A swipe down on the bar makes it small and one on the small bar does
/// nothing: neither opens Quick settings. A result opened over the bar starts
/// small, and ‹ and › keep the size there is.
#[test]
fn swipes_on_the_bar_change_its_size_and_never_open_quick_settings() {
    use crate::geom::Point;
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = searching("search-swipes", 3);
    test_cx(&theme, |cx| r.open_hit(1, true, cx));
    let folded = |r: &Reader| r.search_bar.as_ref().unwrap().folded();
    let swipe = |r: &mut Reader, dir, from: Point, y| {
        let mut action = Action::None;
        test_cx(&theme, |cx| {
            r.on_gesture(Gesture::Down(from), cx);
            action = r.on_gesture(Gesture::Swipe { dir, from, to: Point::new(from.x, y) }, cx);
        });
        action
    };
    // Both with the page's bottom bar and with only the line on the edge.
    for bottom_bar in [true, false] {
        r.settings.page_layout.bottom.on = bottom_bar;
        r.search_bar.as_mut().unwrap().set_folded(false);
        draw_reader(&mut r, &theme);
        let bar = r.search_bar.as_ref().unwrap().rect();
        assert!(!matches!(swipe(&mut r, Direction::Down, bar.center(), 799), Action::OpenTopDrawer));
        assert!(folded(&r));
        draw_reader(&mut r, &theme);
        let middle =
            r.search_bar.as_ref().unwrap().folded_touch().iter().find(|m| m.contains(Point::new(300, 795))).copied();
        let middle = middle.expect("the line takes a touch");
        assert!(!matches!(swipe(&mut r, Direction::Down, middle.center(), 799), Action::OpenTopDrawer));
        assert!(folded(&r) && matches!(r.overlay, Overlay::None));
        tap_at(&mut r, &theme, middle.center());
        assert!(!folded(&r));
        swipe(&mut r, Direction::Down, bar.center(), 799);
        draw_reader(&mut r, &theme);
        swipe(&mut r, Direction::Up, middle.center(), 500);
        assert!(!folded(&r));
    }

    let (under, above) = (vec![Rect::new(10, 760, 50, 15)], vec![Rect::new(10, 300, 50, 15)]);
    let request = SelectionRequest { generation: 1, page: 1, id: 1 };
    let shows = |r: &mut Reader, word: &[Rect]| {
        r.show_hit(request, word.to_vec());
        folded(r)
    };
    test_cx(&theme, |cx| r.open_hit(1, true, cx));
    assert!(!shows(&mut r, &above));
    test_cx(&theme, |cx| r.on_bar(BarEvent::Next, cx));
    assert!(!shows(&mut r, &under), "it keeps its size");
    test_cx(&theme, |cx| r.open_hit(1, true, cx));
    assert!(shows(&mut r, &under));
    test_cx(&theme, |cx| r.on_bar(BarEvent::Next, cx));
    assert!(shows(&mut r, &above), "it keeps its size");
    // One whose place never came doesn't make a later one small.
    test_cx(&theme, |cx| {
        r.open_hit(1, true, cx);
        r.on_bar(BarEvent::Next, cx);
    });
    assert!(!shows(&mut r, &under));

    // Small, it leaves holds to the text under its areas.
    r.search_bar.as_mut().unwrap().set_folded(true);
    draw_reader(&mut r, &theme);
    let bar = r.search_bar.as_mut().unwrap();
    for area in bar.folded_touch() {
        let p = area.center();
        assert!(bar.on_gesture(&Gesture::Down(p)).0);
        assert!(!bar.on_gesture(&Gesture::LongPress(p)).0 && !bar.on_gesture(&Gesture::End(p)).0);
        assert!(bar.folded());
    }
    // Large, it does so where the line's touch area is over the text. There
    // both sizes leave the page its swipes too.
    bar.set_folded(false);
    let (over, on) = (bar.line_touch(), bar.rect());
    let above = Point::new(over.center().x, over.y + 2);
    assert!(!on.contains(above));
    let over_small = Point::new(300, bar.folded_touch()[0].y + 2);
    for (p, folded, owned) in [(above, false, false), (on.center(), false, true), (over_small, true, false)] {
        bar.set_folded(folded);
        let previous = owned.then_some(BarEvent::Previous);
        let swipe = Gesture::Swipe { dir: Direction::Right, from: p, to: Point::new(580, p.y) };
        for (g, event) in [(Gesture::LongPress(p), None), (swipe, previous)] {
            assert!(bar.on_gesture(&Gesture::Down(p)).0);
            assert_eq!(bar.on_gesture(&g), (owned, event), "{g:?}, small: {folded}");
            bar.on_gesture(&Gesture::End(p));
        }
        assert_eq!(bar.folded(), folded);
    }
    // The page takes what the bar let go.
    r.search_bar.as_mut().unwrap().set_folded(false);
    commands.try_iter().for_each(drop);
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(above), cx);
        r.on_gesture(Gesture::LongPress(above), cx);
    });
    assert!(commands.try_iter().any(|c| matches!(c, Command::Select { .. })), "a hold selects the word there");
    remove_store("search-swipes");
}

/// A swipe to the side on the bar, large or small, is a tap on ‹ or ›. With
/// only the line left on the edge there is no bar, and it turns the page.
#[test]
fn a_swipe_on_the_bar_goes_from_result_to_result() {
    let theme = Theme::for_dpi(150);
    let (mut r, _commands) = searching("search-swipe-results", 3);
    r.settings.page_layout.bottom.on = true;
    test_cx(&theme, |cx| r.open_hit(0, true, cx));
    let swipe = |r: &mut Reader, dir| {
        draw_reader(r, &theme);
        let bar = r.search_bar.as_ref().unwrap();
        let from = bar.small().filter(|_| bar.folded()).unwrap_or(bar.rect()).center();
        test_cx(&theme, |cx| {
            r.on_gesture(Gesture::Down(from), cx);
            r.on_gesture(Gesture::Swipe { dir, from, to: from }, cx);
        });
        r.search.current
    };
    for folded in [false, true] {
        r.search_bar.as_mut().unwrap().set_folded(folded);
        let on = [Direction::Left; 3].map(|dir| swipe(&mut r, dir));
        assert_eq!(on, [Some(1), Some(2), Some(2)], "up to the last, small: {folded}");
        let back = [Direction::Right; 3].map(|dir| swipe(&mut r, dir));
        assert_eq!(back, [Some(1), Some(0), Some(0)], "small: {folded}");
        assert_eq!(r.search_bar.as_ref().unwrap().folded(), folded, "it keeps its size");
    }
    r.settings.page_layout.bottom.on = false;
    draw_reader(&mut r, &theme);
    let bar = r.search_bar.as_mut().unwrap();
    let line = bar.folded_touch()[0].center();
    assert!(bar.on_gesture(&Gesture::Down(line)).0);
    assert_eq!(bar.on_gesture(&Gesture::Swipe { dir: Direction::Left, from: line, to: line }), (false, None));
    remove_store("search-swipe-results");
}

/// Results that arrive go after those on the page; the list opens on the page
/// with the one opened last.
#[test]
fn more_results_leave_the_ones_on_the_page_where_they_are() {
    let theme = Theme::for_dpi(150);
    let (mut r, _commands) = searching("search-more", 12);
    let shown = |r: &Reader| (0..500).filter_map(|i| Some((i, view(r).result(&r.search, i)?))).collect::<Vec<_>>();
    test_cx(&theme, |cx| r.open_search(None, cx));
    draw_reader(&mut r, &theme);
    let (first, pages) = (shown(&r), view(&r).shell().header.pages);
    assert!(pages > 1 && first.len() > 2, "{first:?}");
    for count in [13, 40, 500] {
        r.search.hits = hits(count);
        draw_reader(&mut r, &theme);
        assert_eq!(shown(&r), first, "{count} results");
    }
    assert!(view(&r).shell().header.pages > pages);
    assert!(!r.take_page_change(), "results that arrive turn nothing");
    for key in [KeyAction::PageNext, KeyAction::PagePrev] {
        test_cx(&theme, |cx| {
            r.on_key(key, cx);
        });
        assert!(r.take_page_change() && !r.take_page_change(), "a page of results counts, once");
    }
    test_cx(&theme, |cx| {
        r.open_hit(300, true, cx);
        r.open_search(None, cx);
    });
    draw_reader(&mut r, &theme);
    let again = shown(&r);
    assert!(again.iter().any(|&(i, _)| i == 300), "{again:?}");
    // Searched again after a new layout, the list waits for them.
    let all = std::mem::take(&mut r.search.hits);
    for count in [0, 100, 300] {
        r.search.hits = all[..count].to_vec();
        draw_reader(&mut r, &theme);
        assert_eq!((shown(&r).len(), view(&r).shell().header.pages), (0, 1), "{count} of them");
        tap_at(&mut r, &theme, again[1].1.center());
        assert!(matches!(r.overlay, Overlay::Search(_)), "nothing to open");
    }
    r.search.hits = all;
    draw_reader(&mut r, &theme);
    assert_eq!(shown(&r), again);
    // A tap opens the one under it.
    let (index, at) = again[1];
    tap_at(&mut r, &theme, at.center());
    assert_eq!(r.search.current, Some(index));
    assert!(matches!(r.overlay, Overlay::None) && r.search_bar.is_some());
    remove_store("search-more");
}

/// The empty field shows what was searched for in this book before, and a held
/// one can be forgotten.
#[test]
fn each_book_shows_its_own_searches() {
    use crate::store::SearchedIn;
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = test_reader("search-before");
    (r.pages, r.layout) = (200, LayoutState::Idle { trying: false });
    place(&mut r, 4);
    let typed = r.store.typed();
    for (searched, words) in [
        (SearchedIn::Library, "library words"),
        (SearchedIn::Book("another"), "other words"),
        (SearchedIn::Book("book"), "marsh light"),
        (SearchedIn::Book("book"), "Hosmer"),
    ] {
        typed.add_search(searched, words);
    }
    test_cx(&theme, |cx| r.open_search(None, cx));
    draw_reader(&mut r, &theme);
    assert!(view(&r).typing() && !r.allows_top_drawer(), "the keyboard is open");
    let rows = |r: &Reader| view(r).before().rows().cells().iter().map(|(_, row)| row.center()).collect::<Vec<_>>();
    let kept = |r: &Reader| r.store.typed().searches(SearchedIn::Book("book"));
    assert_eq!((kept(&r), rows(&r).len()), (vec!["Hosmer".to_owned(), "marsh light".into()], 2));
    // A tap searches for it again and puts it first.
    let second = rows(&r)[1];
    tap_at(&mut r, &theme, second);
    let asked = |c: Command| matches!(c, Command::Search { query, .. } if query == "marsh light");
    assert!(commands.try_iter().any(asked));
    assert!(!view(&r).typing() && r.allows_top_drawer());
    assert_eq!(kept(&r), ["marsh light", "Hosmer"]);
    // Emptied, the field has them again; a held one has its panel.
    test_cx(&theme, |cx| {
        r.on_search(SearchEvent::Cleared, cx);
        r.open_search(None, cx);
    });
    draw_reader(&mut r, &theme);
    let held = rows(&r)[0];
    test_cx(&theme, |cx| {
        for g in [Gesture::Down(held), Gesture::LongPress(held), Gesture::End(held)] {
            r.on_gesture(g, cx);
        }
    });
    draw_reader(&mut r, &theme);
    let [remove, _] = view(&r).forget_tiles().expect("the panel of a held search");
    tap_at(&mut r, &theme, remove.center());
    assert_eq!(kept(&r), ["Hosmer"]);
    assert_eq!(r.store.typed().searches(SearchedIn::Library), ["library words"]);
    assert_eq!(r.store.typed().searches(SearchedIn::Book("another")), ["other words"]);
    remove_store("search-before");
}

/// Contents and Notes come back as they were left only from one page of the
/// book's bar to the next. After reading on they open afresh, by way of Search
/// as from the menu.
#[test]
fn contents_and_notes_open_afresh_by_way_of_search_after_reading() {
    let theme = Theme::for_dpi(150);
    let (mut r, _commands) = searching("search-lists", 3);
    r.show_long_contents(&theme);
    r.annotations.ready = true;
    for i in 0..60 {
        r.annotations.collection.add(crate::annotations::Annotation {
            version: 1,
            kind: crate::annotations::Kind::Highlight,
            style: Default::default(),
            color: Default::default(),
            id: format!("h{i}"),
            book: "book".into(),
            fingerprint: String::new(),
            range: crate::document::TextRange { start: Position::default(), end: Position::default() },
            quotation: "words".into(),
            created: String::new(),
            chapter: String::new(),
            note: None,
            provenance: None,
        });
    }
    let list_page = |r: &mut Reader| {
        draw_reader(r, &theme);
        match &r.overlay {
            Overlay::Contents(contents) => contents.shell().header.page,
            Overlay::Highlights(view) => view.shell().header.page,
            _ => panic!("a list is open"),
        }
    };
    for list in [Place::Contents, Place::Notes] {
        r.overlay = Overlay::None;
        test_cx(&theme, |cx| r.open_search(None, cx));
        test_cx(&theme, |cx| r.go_to_place(list, cx));
        let fresh = list_page(&mut r);
        test_cx(&theme, |cx| assert!(matches!(r.on_key(KeyAction::PageNext, cx), Action::None)));
        assert_eq!(list_page(&mut r), fresh + 1, "{list:?}");
        test_cx(&theme, |cx| r.go_to_place(Place::Search, cx));
        test_cx(&theme, |cx| r.go_to_place(list, cx));
        assert_eq!(list_page(&mut r), fresh + 1, "{list:?}: as it was left");

        // To the page, and then Search from the menu, or a result and the
        // list of results from the bar.
        type Way = fn(&mut Reader, &mut EventCx);
        let ways: [Way; 2] = [
            |r, cx| {
                r.go_to_place(Place::Page, cx);
                r.open_search(None, cx);
            },
            |r, cx| {
                r.go_to_place(Place::Search, cx);
                r.open_hit(1, true, cx);
                r.on_bar(BarEvent::Results, cx);
            },
        ];
        for way in ways {
            test_cx(&theme, |cx| way(&mut r, cx));
            // The result is on another page.
            place(&mut r, 94);
            test_cx(&theme, |cx| r.go_to_place(list, cx));
            assert_eq!(list_page(&mut r), fresh, "{list:?}: afresh");
            test_cx(&theme, |cx| assert!(matches!(r.on_key(KeyAction::PageNext, cx), Action::None)));
        }
    }
    remove_store("search-lists");
}
