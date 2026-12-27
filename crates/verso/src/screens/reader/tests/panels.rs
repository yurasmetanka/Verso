//! The panels over the page (Text, View, Layout) as the reader runs them: the
//! hold that shows the bare page, and the reading bar under Text.
use super::*;
use crate::geom::Point;
use crate::screens::text_sheet::Setting;

/// The page with a gray square under each panel, so what is drawn over it shows.
fn inked_page(generation: u64, number: usize) -> Arc<Page> {
    let mut page = (*test_page(generation, number)).clone();
    let mut pixels = page.pixels.to_vec();
    pixels.iter_mut().enumerate().filter(|(i, _)| i / 600 % 40 < 20).for_each(|(_, v)| *v = 0x77);
    page.pixels = pixels.into();
    Arc::new(page)
}

fn frame(r: &mut Reader, theme: &Theme) -> Vec<u8> {
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    let (mut canvas, mut text, mut icons) = (Canvas::new(600, 800), TextRenderer::new(), IconRenderer::default());
    let mut hints = vec![];
    r.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, theme, &mut hints));
    canvas.gray_data().to_vec()
}

/// A hold on the page hides the panel and its bars until the finger lifts,
/// and does nothing else, whichever panel is open.
#[test]
fn holding_the_page_shows_it_bare_and_lifting_brings_the_panel_back() {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = test_reader("panel-hold");
    r.pages = 20;
    r.layout = LayoutState::Idle { trying: false };
    r.opening_notice_at = None;
    r.settings = with_bars(true, true);
    // The time in the bars must not change between two frames.
    for bar in [&mut r.settings.page_layout.top, &mut r.settings.page_layout.bottom] {
        bar.slots = [Some(crate::page_layout::BarItem::PageTotal), None, None];
    }
    let p = Point::new(100, 380);
    for panel in ["Text", "View", "Layout"] {
        r.pdf = (panel == "View").then(PdfView::default);
        r.book_path = (panel == "View").then(|| "comic.cbz".into());
        r.overlay = Overlay::None;
        r.target = 5;
        r.shown = Some(inked_page(1, 5));
        let bare = frame(&mut r, &theme);
        match panel {
            "Text" => r.text(&theme, Instant::now()),
            "View" => r.page_view(&theme, Instant::now()),
            _ => r.open_layout(&theme, L10n::default()),
        }
        let open = frame(&mut r, &theme);
        assert_ne!(open, bare, "{panel}");
        while commands.try_recv().is_ok() {}
        let touch = |r: &mut Reader, g: Gesture| {
            refreshes(&theme, |cx| {
                r.on_gesture(g, cx);
            })
        };
        touch(&mut r, Gesture::Down(p));
        let (forced, redraw) = touch(&mut r, Gesture::LongPress(p));
        assert!(forced.is_empty() && redraw, "{panel}: no flash");
        assert!(frame(&mut r, &theme) == bare, "{panel}: the page as while reading");
        assert!(!r.allows_top_drawer(), "{panel}");
        assert!(!touch(&mut r, Gesture::Move(Point::new(300, 600))).1, "{panel}: moving changes nothing");
        // Lifted over the bars or the panel, or as a swipe: all the same.
        assert!(touch(&mut r, Gesture::End(Point::new(560, 780))).1, "{panel}");
        assert!(frame(&mut r, &theme) == open, "{panel}: back as it was");
        assert!(commands.try_recv().is_err(), "{panel}: nothing asked of the book");
        assert!(r.selection.selected.is_none() && !r.selection.owns_touch(), "{panel}: no word");
        // A page that comes while it is held shows, and the panel still returns.
        touch(&mut r, Gesture::Down(p));
        touch(&mut r, Gesture::LongPress(p));
        r.target = 6;
        test_cx(&theme, |cx| r.receive(Reply::Page(inked_page(1, 6)), cx));
        assert_eq!(r.shown.as_ref().unwrap().number, 6);
        assert!(r.peek);
        touch(&mut r, Gesture::Cancel(p));
        assert!(!r.peek && !matches!(r.overlay, Overlay::None), "{panel}");
        // A swipe on the page does nothing; a tap closes the panel, and only that.
        touch(&mut r, Gesture::Down(p));
        touch(&mut r, Gesture::Swipe { dir: Direction::Left, from: p, to: Point::new(10, 380) });
        assert!(!matches!(r.overlay, Overlay::None), "{panel}");
        tap_at(&mut r, &theme, p);
        assert!(matches!(r.overlay, Overlay::None) && r.target == 6, "{panel}");
    }
    // Held on the panel, it is a button's own hold.
    r.text(&theme, Instant::now());
    let Overlay::Text(panel) = &r.overlay else { unreachable!() };
    let on_panel = panel.steps(Setting::SIZE)[0].center();
    test_cx(&theme, |cx| {
        r.on_gesture(Gesture::Down(on_panel), cx);
        r.on_gesture(Gesture::LongPress(on_panel), cx);
    });
    assert!(!r.peek && r.layout.due().is_some());
    remove_store("panel-hold");
}

/// The bar under Text stays in use while a change is previewed: the panel
/// closes, and the page picked waits for the full layout.
#[test]
fn a_page_picked_under_text_waits_for_the_full_layout() {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = test_reader("text-bar");
    r.pages = 21;
    r.layout = LayoutState::Idle { trying: false };
    r.opening_notice_at = None;
    place(&mut r, 5);
    r.text(&theme, Instant::now());
    let before = r.settings.typography.clone();
    r.settings.typography.size_pt += 2.0;
    r.text_changed(&before);
    let bar = |r: &mut Reader| match r.overlay.book_bars() {
        Some(bars) => (bars.bar.progress.rect(), bars.contains(Point::new(300, 5))),
        None => panic!("Text has the bars"),
    };
    let (slider, status) = bar(&mut r);
    assert!(status, "and the status bar");
    while commands.try_recv().is_ok() {}
    // Halfway through the book, whatever its pages will be.
    tap_at(&mut r, &theme, slider.center());
    assert!(matches!(r.overlay, Overlay::None));
    assert!(matches!(commands.try_recv(), Ok(Command::Layout { preview: false, .. })));
    assert!(r.layout_notice() && r.target == 5);
    let generation = r.cache.generation;
    let opened = Reply::Opened {
        columns: 1,
        contents_pending: false,
        generation,
        metadata: Metadata::default(),
        toc: Default::default(),
        page_map: Default::default(),
        pages: 41,
        current: 10,
        part: 0,
        pdf: None,
        lost: false,
        flows: vec![],
        starts: vec![],
    };
    test_cx(&theme, |cx| {
        r.receive(opened, cx);
        r.receive(Reply::Page(test_page(generation, 10)), cx);
    });
    assert_eq!((r.target, r.layout_notice()), (20, false));
    assert!(r.back.as_ref().is_some_and(|o| o.page == 5), "with the way back");
    // Picked where it already stands, the page being read is kept: only the
    // layout's own place counts.
    r.layout = LayoutState::Idle { trying: false };
    r.text(&theme, Instant::now());
    let before = r.settings.typography.clone();
    r.settings.typography.size_pt += 2.0;
    r.text_changed(&before);
    let (slider, _) = bar(&mut r);
    assert_eq!((r.target, r.pages), (20, 41));
    tap_at(&mut r, &theme, slider.center());
    assert!(matches!(r.overlay, Overlay::None) && r.layout.busy());
    assert_eq!((r.pending_share, r.layout_notice()), (None, false));
    remove_store("text-bar");
}

/// A page asked for before a panel opened lands under it, and is the place the
/// settings are then tried at.
#[test]
fn a_page_landing_under_a_panel_is_where_settings_are_tried() {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = test_reader("panel-late-page");
    r.pages = 20;
    r.layout = LayoutState::Idle { trying: false };
    r.opening_notice_at = None;
    for layout in [false, true] {
        r.overlay = Overlay::None;
        place(&mut r, 5);
        let far = test_page(r.cache.generation, 15);
        test_cx(&theme, |cx| {
            r.go_to(15, false, cx);
            if layout {
                r.open_layout(&theme, L10n::default())
            } else {
                r.text(&theme, Instant::now())
            }
            r.receive(Reply::Page(far.clone()), cx);
        });
        assert_eq!(r.anchor, far.position, "Layout: {layout}");
    }
    drop(commands);
    remove_store("panel-late-page");
}
