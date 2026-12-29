//! What stands over the page and moves it up: the bar of Select more, over as
//! many pages as it takes, and the note written about a passage.

use super::{selecting::adjust_fixture, *};
use crate::{
    document::{Selection, SelectionQuery, TextRange},
    geom::Point,
    platform::TextInput,
    ui::theme::BAR,
};
use annotations::Extend;

/// Lines of short words 16 rows high, one every 32, on each page.
const PITCH: i32 = 32;

fn lined_page(number: usize) -> Arc<Page> {
    let mut page = (*test_page(1, number)).clone();
    let mut pixels = vec![255; 600 * 800];
    for y in (32..750).filter(|y| y % PITCH as usize <= 15) {
        for x in (40..560).step_by(20) {
            pixels[y * 600 + x..y * 600 + x + 10].fill(0);
        }
    }
    page.pixels = pixels.into();
    page.annotation_revision = 1;
    Arc::new(page)
}

fn line(at: i32) -> Rect {
    Rect::new(40, at * PITCH, 520, 16)
}

fn passage(rects: Vec<Rect>, (start, end): (&str, &str), visible: (bool, bool)) -> Selection {
    Selection {
        range: TextRange { start: Position(start.into()), end: Position(end.into()) },
        text: format!("from {start} to {end}"),
        rects,
        start_page: 2,
        start_visible: visible.0,
        end_visible: visible.1,
        start_rtl: false,
        end_rtl: false,
        context: None,
        offset: None,
    }
}

/// A book that saves highlights, at page 2, where `at` is selected and has its
/// panel.
fn with_panel(name: &str, at: i32) -> (Reader, std::sync::mpsc::Receiver<Command>) {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = adjust_fixture(name);
    r.target = 2;
    r.shown = Some(lined_page(2));
    let p = line(at).center();
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(p), cx);
        r.on_gesture(Gesture::LongPress(p), cx);
    });
    let (request, _) = asked(&commands);
    test_cx(&theme, |cx| drop(r.on_gesture(Gesture::End(p), cx)));
    answer(&mut r, &theme, request, passage(vec![line(at)], ("a", "b"), (true, true)));
    assert!(matches!(r.overlay, Overlay::SelectionActions(_)));
    (r, commands)
}

/// What was asked of the book last about the selection.
fn asked(commands: &std::sync::mpsc::Receiver<Command>) -> (SelectionRequest, SelectionQuery) {
    let asked = commands.try_iter().filter_map(|c| match c {
        Command::Select { request, query } => Some((request, query)),
        _ => None,
    });
    asked.last().expect("a question about the selection")
}

fn answer(r: &mut Reader, theme: &Theme, request: SelectionRequest, found: Selection) {
    test_cx(theme, |cx| r.receive(Reply::Selection { request, result: Ok(Some(found)) }, cx));
}

/// Answers what is still asked once a touch ends, as its words.
fn settle(r: &mut Reader, commands: &std::sync::mpsc::Receiver<Command>, theme: &Theme, found: &Selection) {
    while r.selection.busy() {
        let (request, _) = asked(commands);
        answer(r, theme, request, found.clone());
    }
}

fn tap_tile(r: &mut Reader, theme: &Theme, action: SelectionAction) {
    let Overlay::SelectionActions(panel) = &r.overlay else { panic!("no panel") };
    let p = panel.tile(action).center();
    tap_at(r, theme, p);
}

fn tap_bar(r: &mut Reader, theme: &Theme, button: Extend) {
    let p = r.extension.as_ref().expect("the bar").button(button).0.center();
    tap_at(r, theme, p);
}

#[test]
fn a_passage_is_selected_over_three_pages_and_marked() {
    let theme = Theme::for_dpi(150);
    let name = "select-three-pages";
    let (mut r, commands) = with_panel(name, 20);
    let kept = r.annotations.collection.records.len();
    tap_tile(&mut r, &theme, SelectionAction::Extend);
    for page in [3, 4] {
        draw_reader(&mut r, &theme);
        tap_bar(&mut r, &theme, Extend::PageOn);
        assert_eq!(r.target, page);
        test_cx(&theme, |cx| r.receive(Reply::Page(lined_page(page)), cx));
        // On this page there is nothing of it yet.
        let (request, query) = asked(&commands);
        assert!(matches!(query, SelectionQuery::Geometry(_)) && request.page == page);
        answer(&mut r, &theme, request, passage(vec![], ("a", "b"), (false, false)));
    }
    draw_reader(&mut r, &theme);
    assert_eq!(r.held_lift, 0, "no end on this page");
    // A swipe on the bar is Page back or Page on.
    let bar = r.extension.as_mut().unwrap();
    let from = bar.button(Extend::Cancel).0.center();
    for (page, dir, way) in [
        (3, Direction::Right, Some(Extend::PageBack)),
        (3, Direction::Left, Some(Extend::PageOn)),
        (4, Direction::Left, None),
        (0, Direction::Right, None),
    ] {
        bar.follow(page, 5, false);
        bar.gesture(&Gesture::Down(from), false);
        assert_eq!(
            bar.gesture(&Gesture::Swipe { dir, from, to: from }, false),
            (true, way),
            "{dir:?} on page {page} of 0 to 4"
        );
    }
    tap_at(&mut r, &theme, line(2).center());
    let (request, query) = asked(&commands);
    let SelectionQuery::Extend { anchor, .. } = query else { panic!("the last page's words are taken in") };
    assert_eq!(anchor.start, Position("a".into()));
    let found = passage(vec![line(1), line(2)], ("a", "z"), (false, true));
    answer(&mut r, &theme, request, found.clone());
    settle(&mut r, &commands, &theme, &found);
    draw_reader(&mut r, &theme);
    tap_bar(&mut r, &theme, Extend::Done);
    let mark = r.store.settings().highlight;
    tap_tile(&mut r, &theme, SelectionAction::Highlight(mark));
    assert!(matches!(r.overlay, Overlay::None) && r.selection.selected.is_none(), "marked at once");
    let records = &r.annotations.collection.records;
    let added = records.iter().find(|a| a.range.end == Position("z".into())).expect("the highlight");
    assert_eq!((records.len(), &added.range.start), (kept + 1, &Position("a".into())));
    drop(r);
    remove_store(name);
}

#[test]
fn an_end_under_the_bar_of_select_more_moves_the_page_up_by_whole_lines() {
    let theme = Theme::for_dpi(150);
    let name = "select-more-lift";
    let (mut r, commands) = with_panel(name, 23);
    tap_tile(&mut r, &theme, SelectionAction::Extend);
    draw_reader(&mut r, &theme);
    let (lift, bar) = (r.held_lift, r.extension.as_ref().unwrap().rect());
    let last = line(23);
    assert!(lift > 0 && last.bottom() - lift < bar.y && bar.y < last.bottom(), "{lift}");
    // Over the short message on the bar too, which its words would be under.
    assert!(last.bottom() - (lift - 2 * PITCH) > bar.y - theme.mm(10.0), "no more than it takes: {lift}");
    // The short message is no part of the page.
    tap_at(&mut r, &theme, Point::new(10, bar.y - 10));
    assert!(commands.try_iter().all(|c| !matches!(c, Command::Select { .. })));
    // Its handle is taken where it shows, and the page stays for the touch.
    let handle = Point::new(last.right(), last.bottom() + theme.mm(1.2) - lift);
    let to = Point::new(300, 200);
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(handle), cx);
        r.on_gesture(Gesture::Move(to), cx);
    });
    let (request, query) = asked(&commands);
    let SelectionQuery::Extend { focus, .. } = query else { panic!("the handle is held") };
    assert_eq!(focus.y, to.y + lift - theme.mm(1.2) - last.h / 2);
    answer(&mut r, &theme, request, passage(vec![line(10)], ("a", "c"), (true, true)));
    draw_reader(&mut r, &theme);
    assert_eq!(r.held_lift, lift, "under the finger");
    test_cx(&theme, |cx| drop(r.on_gesture(Gesture::End(to), cx)));
    settle(&mut r, &commands, &theme, &passage(vec![line(10)], ("a", "c"), (true, true)));
    draw_reader(&mut r, &theme);
    assert_eq!(r.held_lift, 0, "nothing is under the bar now");
    drop(r);
    remove_store(name);
}

#[test]
fn a_note_is_written_under_its_passage_and_closes_to_the_page_as_it_was() {
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    let theme = Theme::for_dpi(150);
    let name = "note-over-page";
    let frame = |r: &mut Reader| {
        let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
        r.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, &theme, &mut vec![]));
        canvas.gray_data().to_vec()
    };
    // Near the top the page stays; at the bottom it moves up.
    for (at, moves) in [(3, false), (23, true)] {
        let (mut r, _commands) = with_panel(name, at);
        r.selection.clear();
        r.overlay = Overlay::None;
        let before = frame(&mut r);
        drop(r);
        let (mut r, _commands) = with_panel(name, at);
        let kept = r.annotations.collection.records.len();
        tap_tile(&mut r, &theme, SelectionAction::Note);
        let open = frame(&mut r);
        let Overlay::Highlights(view) = &mut r.overlay else { panic!("no note") };
        let top = view.editor().expect("the editor").top().expect("its top");
        // Only the passage has a gray ground, whole over the keys.
        let gray: Vec<i32> = (0..800).filter(|y| open[(y * 600 + 55) as usize] == BAR).take(16).collect();
        let lift = line(at).y - gray[0];
        assert_eq!(gray[15], gray[0] + 15, "line {at}");
        assert!(gray[15] < top && (lift > 0) == moves, "line {at}, moved {lift}");
        // What is typed stays while the device sleeps.
        test_cx(&theme, |cx| assert!(r.on_text_input(&TextInput::Insert("so".into()), cx)));
        r.on_sleep();
        let Overlay::Highlights(view) = &mut r.overlay else { panic!("closed by sleep") };
        assert_eq!(view.editor().unwrap().text(), "so");
        test_cx(&theme, |cx| assert!(r.on_text_input(&TextInput::Backspace, cx)));
        test_cx(&theme, |cx| assert!(r.on_text_input(&TextInput::Backspace, cx)));
        tap_at(&mut r, &theme, Point::new(300, 60));
        assert!(matches!(r.overlay, Overlay::None) && r.selection.selected.is_none());
        assert!(frame(&mut r) == before, "line {at}: the page is as it was");
        assert_eq!(r.annotations.collection.records.len(), kept, "nothing is saved");
    }
    remove_store(name);
}
