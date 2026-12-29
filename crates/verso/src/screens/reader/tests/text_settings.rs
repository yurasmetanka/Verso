//! Text settings from the Text and Layout panels: previews, saving and the
//! full layout once they close.

use super::*;
use crate::screens::reader::draw::bar_data;
use crate::screens::reader::panels::{layout, text};
use crate::screens::text_choices::Setting;

#[test]
fn text_settings_errors_survive_rendering_and_retry_without_overwriting_other_settings() -> anyhow::Result<()> {
    let (mut r, _commands) = test_reader("text-settings-retry");
    let root = r.store.dictionary_preferences().parent().unwrap().to_owned();
    let path = root.join("settings.json");
    std::fs::create_dir_all(&path)?; // Atomic file replacement must fail.
    r.layout = LayoutState::Idle { trying: false };
    let before = r.settings.typography.clone();
    r.settings.typography.size_pt += 2.0;
    r.text_changed(&before);
    assert!(r.settings_save_pending);
    test_cx(&Theme::for_dpi(150), |cx| {
        cx.now += Duration::from_secs(2);
        r.on_tick(cx);
        r.receive(
            Reply::Opened {
                columns: 1,
                contents_pending: false,
                generation: 2,
                metadata: Metadata::default(),
                toc: Default::default(),
                page_map: Default::default(),
                pages: 10,
                current: 0,
                part: 0,
                pdf: None,
                lost: false,
                flows: vec![],
                starts: vec![],
            },
            cx,
        );
        r.receive(Reply::Page(test_page(2, 0)), cx);
        assert!(r.settings_save_pending, "page display cannot acknowledge a failed settings save");
    });
    assert!(r.on_quit().is_err(), "lifecycle save retries and reports a continuing failure");
    std::fs::remove_dir(&path)?;
    let settings =
        Settings { orientation: crate::platform::Orientation::Landscape, developer: true, ..Default::default() };
    r.store.save_settings(&settings)?;
    r.on_quit()?;
    assert!(!r.settings_save_pending);
    let saved = r.store.settings();
    assert_eq!(saved.typography.size_pt, r.settings.typography.size_pt);
    assert!(!saved.page_layout.bottom.on);
    assert_eq!(saved.orientation, settings.orientation);
    assert!(saved.developer);
    drop(r);
    std::fs::remove_dir_all(root)?;
    Ok(())
}

/// Opens the Layout panel from the Reader Menu.
fn open_layout(r: &mut Reader, theme: &Theme) {
    test_cx(theme, |cx| {
        r.menu(Side::Right, cx);
        let Overlay::Menu(menu) = &r.overlay else { unreachable!() };
        let layout = menu.tile(MenuEvent::Layout).unwrap().rect().center();
        r.on_gesture(Gesture::Down(layout), cx);
        r.on_gesture(Gesture::Tap(layout), cx);
    });
    assert!(matches!(r.overlay, Overlay::Layout(_)));
}

fn edit_layout(r: &mut Reader, f: impl FnOnce(&mut PageLayout)) {
    let before = r.settings.page_layout.clone();
    f(&mut r.settings.page_layout);
    r.layout_changed(&before);
}
fn tap_layout(r: &mut Reader, theme: &Theme, pick: impl FnOnce(&LayoutPanel) -> Rect) {
    let Overlay::Layout(panel) = &r.overlay else { panic!("the Layout panel is open") };
    let at = pick(panel).center();
    tap_at(r, theme, at);
}
/// Taps the page beside the panel, and lets its save go out.
fn leave_layout(r: &mut Reader, theme: &Theme) {
    tap_at(r, theme, crate::geom::Point::new(40, 200));
    assert!(matches!(r.overlay, Overlay::None), "a tap on the page closes it");
    later(r, theme);
}
fn later(r: &mut Reader, theme: &Theme) {
    at(Instant::now() + Duration::from_secs(2), theme, |cx| {
        r.on_tick(cx);
    });
}

/// The layouts sent since, each with whether it is a preview.
fn layouts(commands: &std::sync::mpsc::Receiver<Command>) -> Vec<(PageLayout, bool)> {
    commands
        .try_iter()
        .filter_map(|c| match c {
            Command::Layout { page, preview, .. } => Some((page, preview)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_layout_panel_lays_out_only_what_moves_the_text() {
    use crate::page_layout::BarItem;
    use layout::{Control, Edge, Margin};
    let (mut r, commands) = test_reader("page-layout-panel");
    let _ = std::fs::remove_file(settings_path(&r));
    let theme = Theme::for_dpi(150);
    r.settings = with_bars(false, true);
    r.layout = LayoutState::Idle { trying: false };
    r.pages = 20;
    place(&mut r, 3);
    // No changes: nothing to lay out or save.
    open_layout(&mut r, &theme);
    leave_layout(&mut r, &theme);
    assert!(layouts(&commands).is_empty());
    assert_eq!(r.cache.generation, 1);
    assert!(!settings_path(&r).exists(), "an unchanged layout is not saved");
    // A part of a bar only redraws, but is saved.
    open_layout(&mut r, &theme);
    tap_layout(&mut r, &theme, |p| p.part(Edge::Bottom, 1));
    tap_layout(&mut r, &theme, |p| p.tile(Control::Item(Some(BarItem::Battery))).rect());
    assert_eq!(r.settings.page_layout.bottom.slots[1], Some(BarItem::Battery));
    assert!(!r.layout.busy() && r.cache.generation == 1, "it keeps the layout");
    later(&mut r, &theme);
    assert!(matches!(r.overlay, Overlay::Layout(_)) && !r.settings_save_pending);
    assert_eq!(r.store.settings().page_layout, r.settings.page_layout);
    leave_layout(&mut r, &theme);
    assert!(layouts(&commands).is_empty());
    // Margins show on the page at once, as a preview, and the panel stays.
    open_layout(&mut r, &theme);
    tap_layout(&mut r, &theme, |p| p.steps(Margin::Side)[0]);
    tap_layout(&mut r, &theme, |p| p.steps(Margin::Side)[0]);
    later(&mut r, &theme);
    let sent = layouts(&commands);
    assert_eq!(sent.iter().map(|(page, preview)| (page.margins.sides, *preview)).collect::<Vec<_>>(), [(5, true)]);
    let generation = r.cache.generation;
    test_cx(&theme, |cx| r.receive(Reply::Preview(test_page(generation, 3)), cx));
    assert!(r.bars.pages_stale && matches!(r.overlay, Overlay::Layout(_)));
    // Closing lays the book out in full, quietly.
    leave_layout(&mut r, &theme);
    let sent = layouts(&commands);
    assert_eq!(sent.iter().map(|(page, preview)| (page.margins.sides, *preview)).collect::<Vec<_>>(), [(5, false)]);
    assert!(!r.layout_notice());
    assert_eq!(r.store.settings().page_layout, r.settings.page_layout);
    let _ = std::fs::remove_dir_all(settings_path(&r).parent().unwrap());
}

#[test]
fn flipping_two_pages_relays_out_only_where_the_decision_flips() {
    let (mut r, commands) = test_reader("two-pages-flip");
    let _ = std::fs::remove_file(settings_path(&r));
    let theme = Theme::for_dpi(150);
    r.layout = LayoutState::Idle { trying: false };
    r.pages = 20;
    r.shown = Some(test_page(1, 3));
    // Portrait (the test reader's 600x800): turning two pages on saves
    // the switch but lays out nothing, because the decision stays off.
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.two_pages = true);
    leave_layout(&mut r, &theme);
    assert!(layouts(&commands).is_empty(), "no relayout in portrait");
    assert_eq!(r.cache.generation, 1);
    assert!(r.store.settings().page_layout.two_pages, "the switch is saved");
    // Landscape: both flips change the decision, so each relayouts once.
    r.screen = Rect::new(0, 0, 1200, 800);
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.two_pages = false);
    leave_layout(&mut r, &theme);
    let sent = layouts(&commands);
    assert_eq!(sent.len(), 1, "turning it off in landscape relayouts");
    assert!(!sent[0].0.two_pages);
    r.layout = LayoutState::Idle { trying: false };
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.two_pages = true);
    leave_layout(&mut r, &theme);
    let sent = layouts(&commands);
    assert_eq!(sent.len(), 1, "turning it on in landscape relayouts");
    assert!(sent[0].0.two_pages);
    let _ = std::fs::remove_dir_all(settings_path(&r).parent().unwrap());
}

#[test]
fn page_layout_save_failures_stay_pending_and_retry() -> anyhow::Result<()> {
    let (mut r, commands) = test_reader("page-layout-retry");
    let theme = Theme::for_dpi(150);
    let path = settings_path(&r);
    std::fs::create_dir_all(&path)?; // Atomic file replacement must fail.
    r.layout = LayoutState::Idle { trying: false };
    r.shown = Some(test_page(1, 3));
    r.save_pending = true;
    r.after_present();
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.top.slots = [None, Some(crate::page_layout::BarItem::Author), None]);
    leave_layout(&mut r, &theme);
    assert!(r.settings_save_pending, "a failed save stays pending");
    assert!(layouts(&commands).is_empty());
    assert!(r.on_quit().is_err(), "exit retries and reports a continuing failure");
    assert_eq!(r.store.book(&r.id).page, 3, "the place is saved all the same");
    std::fs::remove_dir(&path)?;
    // Sleep with the panel open keeps its edits and retries the save.
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.margins.bottom = 12);
    r.on_sleep();
    assert!(matches!(r.overlay, Overlay::None));
    assert!(!r.settings_save_pending);
    let saved = r.store.settings().page_layout;
    assert_eq!(saved.top.slots[1], Some(crate::page_layout::BarItem::Author));
    assert_eq!(saved.margins.bottom, 12);
    assert!(matches!(r.layout, LayoutState::Finalizing { .. }), "the margin change is laid out in full");
    // So does closing the book.
    open_layout(&mut r, &theme);
    edit_layout(&mut r, |l| l.margins.bottom = 14);
    r.close()?;
    assert_eq!(r.store.settings().page_layout.margins.bottom, 14);
    std::fs::remove_dir_all(path.parent().unwrap())?;
    Ok(())
}

/// Font, Size and Lines are one panel: going between them neither ends a
/// preview nor lays the book out, and the next book opens on the last one.
#[test]
fn the_parts_of_text_keep_the_preview_and_the_font_list_stays_open() {
    use text::{Control, Part};
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = text_reader("font-list-routing", &theme);
    let fonts = ["Bookerly", "Literata"].map(|name| FontFace { name: name.into(), file: None });
    assert_eq!(part(&r), Part::Size, "until another is chosen");
    test_cx(&theme, |cx| r.fonts_arrived(fonts.to_vec(), cx));
    tap_panel(&mut r, &theme, |p| p.tile(Control::Open(Part::Font)).rect());
    for (i, name) in ["Bookerly", "Literata"].into_iter().enumerate() {
        tap_panel(&mut r, &theme, |p| p.tile(Control::Font(i)).rect());
        assert_eq!((r.settings.typography.font.as_str(), part(&r)), (name, Part::Font), "it stays open");
        later(&mut r, &theme);
        let generation = r.cache.generation;
        test_cx(&theme, |cx| r.receive(Reply::Preview(test_page(generation, 5)), cx));
    }
    assert!(layouts(&commands).iter().all(|(_, preview)| *preview));
    for to in [Part::Size, Part::Font, Part::Lines, Part::Lines] {
        tap_panel(&mut r, &theme, |p| p.tile(Control::Open(to)).rect());
        assert_eq!(part(&r), to);
        later(&mut r, &theme);
        assert!(r.layout.trying() && r.bars.pages_stale, "the preview stands");
    }
    assert!(layouts(&commands).is_empty());
    close_panel(&mut r, &theme);
    r.text(&theme, Instant::now());
    assert_eq!(part(&r), Part::Lines);
    assert_eq!(Part::at(r.store.clone().text_part()), Part::Lines, "the store keeps it for the next book");
    remove_store("font-list-routing");
}

/// A reader on page 5 of 20 with the Text panel open.
fn text_reader(name: &str, theme: &Theme) -> (Reader, std::sync::mpsc::Receiver<Command>) {
    remove_store(name);
    let (mut r, commands) = test_reader(name);
    r.pages = 20;
    r.layout = LayoutState::Idle { trying: false };
    r.opening_notice_at = None;
    place(&mut r, 5);
    r.anchor = Position("page-5".into());
    r.text(theme, Instant::now());
    (r, commands)
}

/// Taps a control of the Text panel.
fn tap_panel(r: &mut Reader, theme: &Theme, pick: impl FnOnce(&TextPanel) -> Rect) {
    let Overlay::Text(panel) = &r.overlay else { panic!("the Text panel is open") };
    let at = pick(panel).center();
    tap_at(r, theme, at);
}
fn part(r: &Reader) -> text::Part {
    let Overlay::Text(panel) = &r.overlay else { panic!("the Text panel is open") };
    panel.part()
}
/// Taps the page beside the panel, which closes it.
fn close_panel(r: &mut Reader, theme: &Theme) {
    tap_at(r, theme, crate::geom::Point::new(40, 200));
}

/// Steps the size up and lets the debounce pass: the layout it sent.
fn step_size(r: &mut Reader, theme: &Theme, commands: &std::sync::mpsc::Receiver<Command>) -> Command {
    tap_panel(r, theme, |p| p.steps(Setting::SIZE)[0]);
    at(Instant::now() + Duration::from_secs(1), theme, |cx| {
        r.on_tick(cx);
    });
    commands.try_iter().filter(|c| matches!(c, Command::Layout { .. })).last().expect("a layout")
}

#[test]
fn text_previews_keep_the_anchor_refresh_calmly_and_save_nothing() {
    use crate::sync::service::tests::setup_with;
    use crate::sync::{Config, Direction};
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = text_reader("text-previews", &theme);
    let t = setup_with(Some(Direction::Automatic), Box::new(|_, _, _| Ok(None)));
    Arc::make_mut(r.shown.as_mut().unwrap()).offset = Some(7_250);
    test_cx(&theme, |cx| {
        r.receive(Reply::TextMap { generation: 1, map: Arc::new(TextMap { length: 40_000, ..Default::default() }) }, cx)
    });
    // Present the newly available Home details before starting a preview.
    r.after_present();
    let ui = |r: &Reader| vec![crate::platform::Update { rect: r.screen, mode: RefreshMode::Ui }];
    for generation in [2, 3] {
        let layout = step_size(&mut r, &theme, &commands);
        assert!(
            matches!(&layout, Command::Layout { generation: g, preview: true, position, .. }
                if *g == generation && position.0 == "page-5"),
            "each step previews at the pinned anchor"
        );
        // The preview lands earlier in the book than the anchor's page.
        let preview = Page { progress: 1234, offset: Some(6_900), ..(*test_page(generation, 3)).clone() };
        let (forced, _) = refreshes(&theme, |cx| r.receive(Reply::Preview(Arc::new(preview)), cx));
        assert_eq!(forced, ui(&r));
        assert_eq!(r.shown.as_ref().unwrap().number, 3);
        assert_eq!(r.anchor, Position("page-5".into()));
        assert!(r.bars.pages_stale && !r.save_pending);
        assert_eq!((r.pages, r.target), (20, 5));
        // The bars place the chapter by the anchor's page, not the preview's.
        let bars = bar_data(
            &r.toc,
            &r.metadata,
            &r.page_map,
            r.shown.as_deref(),
            r.target,
            r.pages,
            &r.bars,
            r.stable_pages(),
            crate::i18n::L10n::english(),
        );
        assert_eq!((bars.page, bars.progress), (5, 1234));
        assert_eq!(bars.offset, Some(6_900));
        assert_eq!(bars.text(crate::page_layout::BarItem::BookPage).unwrap().tail, "5 / 23");
        assert!(commands.try_recv().is_err(), "nothing is read ahead from a preview");
    }
    // A latch set over a preview (a TextMap with hidden ranges) waits for
    // the full layout: the preview's page number is no place to save.
    r.save_pending = true;
    r.after_present();
    assert!(r.save_pending, "nothing saved from a preview");
    // Nor is a preview page sent as a Reading push, however long since the
    // last one: the full layout's page goes out instead (checked below,
    // where the layout lands).
    {
        let now = Instant::now();
        r.settings.progress_sync = Config { on: true, send_every: 1, ..t.config.lock().unwrap().clone() };
        r.store = r.store.clone().with_sync(t.service.clone());
        let saved = BookState::default();
        r.start_sync(&t.book.path.clone(), &saved);
        // The open's pull goes with the first presented page, preview or
        // not; let it run. A full page then starts the Reading interval,
        // so it has elapsed by the preview below.
        r.sync_presented(now);
        t.service.wait_idle();
        assert_eq!(t.fake.requests(), ["GET a.epub"], "the open pull, no push");
        let preview_page = r.shown.clone().expect("the preview on screen");
        r.bars.pages_stale = false;
        r.shown = Some(test_page(3, 4));
        r.sync_presented(now);
        r.bars.pages_stale = true;
        r.shown = Some(Arc::new(Page { position: Position("page-2".into()), ..(*preview_page).clone() }));
        r.sync_presented(now + Duration::from_secs(60));
        t.service.wait_idle();
        assert_eq!(t.fake.requests(), ["GET a.epub"], "no push from a preview page");
        r.shown = Some(preview_page);
        // Sync off again for the rest of the test, as it was.
        r.settings.progress_sync.on = false;
        r.sync = Default::default();
    }
    // A preview of an older layout is dropped.
    refreshes(&theme, |cx| r.receive(Reply::Preview(test_page(2, 9)), cx));
    assert_eq!(r.shown.as_ref().unwrap().number, 3);
    assert!(r.target != 3 && !r.turning(), "a preview's number is no page to wait for");
    // "Laying out…" waits a second over the panel.
    let sent = Instant::now();
    step_size(&mut r, &theme, &commands);
    let at_tick = |r: &mut Reader, ms: u64| {
        at(sent + Duration::from_millis(1000 + ms), &theme, |cx| {
            r.on_tick(cx);
        })
    };
    at_tick(&mut r, 900);
    assert!(!r.layout_notice());
    at_tick(&mut r, 2100);
    assert!(r.layout_notice());
    // A book that can't preview lays out in full, still calmly, still anchored.
    let opened = Reply::Opened {
        columns: 1,
        contents_pending: false,
        generation: 4,
        metadata: Metadata::default(),
        toc: Default::default(),
        page_map: Default::default(),
        pages: 30,
        current: 4,
        part: 0,
        pdf: None,
        lost: false,
        flows: vec![],
        starts: vec![],
    };
    let (forced, _) = refreshes(&theme, |cx| {
        r.receive(opened, cx);
        let mut page = test_page(4, 4);
        Arc::make_mut(&mut page).offset = Some(6_900);
        r.receive(Reply::Page(page), cx);
    });
    assert_eq!(forced, ui(&r));
    assert!(!r.layout_notice() && !r.bars.pages_stale);
    assert_eq!(r.anchor, Position("page-5".into()));
    r.after_present();
    assert!(!r.save_pending, "the full layout's page saves");
    // And it is sent: the Reading push the preview held back fires now.
    {
        let now = Instant::now();
        r.settings.progress_sync.on = true;
        r.settings.progress_sync.send_every = 1;
        let saved = BookState::default();
        r.start_sync(&t.book.path.clone(), &saved);
        r.sync_presented(now);
        t.service.wait_idle();
        assert_eq!(t.fake.requests(), ["GET a.epub", "GET a.epub"], "the open pull again");
        r.shown = Some(test_page(4, 6));
        r.sync_presented(now + Duration::from_secs(60));
        t.service.wait_idle();
        assert!(
            t.fake.requests().iter().any(|q| q.starts_with("PUT")),
            "the full layout's page is sent: {:?}",
            t.fake.requests()
        );
        r.shown = Some(test_page(4, 4));
        r.sync = Default::default();
        r.settings.progress_sync.on = false;
    }
    // That layout is final: closing sends nothing.
    close_panel(&mut r, &theme);
    assert!(matches!(r.overlay, Overlay::None));
    assert!(commands.try_iter().all(|c| !matches!(c, Command::Layout { .. })));
    assert_eq!(r.shown_offset(), Some(7_250), "the full layout keeps the label");
    let mut next = test_page(4, 5);
    Arc::make_mut(&mut next).offset = Some(9_100);
    r.target = 5;
    test_cx(&theme, |cx| r.display(next, cx));
    assert_eq!(r.shown_offset(), Some(9_100), "navigation releases the label");
    remove_store("text-previews");
}

#[test]
fn closing_text_lays_out_in_full_at_once_and_quietly() {
    let theme = Theme::for_dpi(150);
    // Without changes, closing sends nothing.
    let (mut r, commands) = text_reader("text-close", &theme);
    close_panel(&mut r, &theme);
    assert!(matches!(r.overlay, Overlay::None) && !matches!(r.layout, LayoutState::Finalizing { .. }));
    assert!(commands.try_recv().is_err());
    let images = |mut page: Page| {
        page.images = true;
        page.pixels = vec![0; 600 * 800].into();
        page
    };
    let darker = |mut page: Page| {
        page.pixels = vec![0; 600 * 800].into();
        page
    };
    type Final = fn(Page) -> Page;
    let cases: [(Final, Option<RefreshMode>); 3] =
        [(|p| p, None), (darker, Some(RefreshMode::Ui)), (images, Some(RefreshMode::Clean))];
    for (k, (finish, mode)) in cases.into_iter().enumerate() {
        let generation = 2 * k as u64;
        r.text(&theme, Instant::now());
        step_size(&mut r, &theme, &commands);
        refreshes(&theme, |cx| r.receive(Reply::Preview(test_page(generation + 2, 5)), cx));
        // Closing dismisses the panel now and asks for the full layout.
        close_panel(&mut r, &theme);
        assert!(matches!(r.overlay, Overlay::None));
        assert!(matches!(commands.try_recv(), Ok(Command::Layout { generation: g, preview: false, position, .. })
            if g == generation + 3 && position.0 == "page-5"));
        assert!(
            matches!(r.layout, LayoutState::Finalizing { .. }) && !r.layout_notice(),
            "the full layout runs quietly"
        );
        // A page turn waits for it, with "Laying out…".
        tap_at(&mut r, &theme, crate::geom::Point::new(550, 400));
        assert_eq!(r.layout.pending_step(), Some(1));
        assert!(r.layout_notice());
        assert!(commands.try_recv().is_err());
        let opened = Reply::Opened {
            columns: 1,
            contents_pending: false,
            generation: generation + 3,
            metadata: Metadata::default(),
            toc: Default::default(),
            page_map: Default::default(),
            pages: 30,
            current: 5,
            part: 0,
            pdf: None,
            lost: false,
            flows: vec![],
            starts: vec![],
        };
        let (forced, redraw) = refreshes(&theme, |cx| {
            r.receive(opened, cx);
            r.receive(Reply::Page(Arc::new(finish((*test_page(generation + 3, 5)).clone()))), cx);
        });
        let expected: Vec<_> = mode.map(|mode| crate::platform::Update { rect: r.screen, mode }).into_iter().collect();
        assert_eq!(forced, expected, "case {k}");
        assert!(redraw && !matches!(r.layout, LayoutState::Finalizing { .. }) && !r.bars.pages_stale);
        // The queued turn goes on to the next page of the new layout.
        assert_eq!((r.pages, r.target, r.layout.pending_step()), (30, 6, None));
        assert!(commands.try_iter().any(|c| matches!(c, Command::Page { generation: g, number: 6, .. }
            if g == generation + 3)));
        refreshes(&theme, |cx| r.receive(Reply::Page(test_page(generation + 3, 6)), cx));
        assert_eq!(r.shown.as_ref().unwrap().number, 6);
        place(&mut r, 5);
        r.anchor = Position("page-5".into());
    }
    remove_store("text-close");
}

#[test]
fn sleep_over_text_lays_out_tried_settings_without_waiting() {
    let theme = Theme::for_dpi(150);
    let (mut r, commands) = text_reader("text-sleep", &theme);
    // A step still in its debounce.
    tap_panel(&mut r, &theme, |p| p.steps(Setting::SIZE)[0]);
    assert!(r.layout.due().is_some());
    r.on_sleep();
    assert!(matches!(r.overlay, Overlay::None));
    assert!(r.layout.due().is_none() && matches!(r.layout, LayoutState::Finalizing { .. }));
    assert!(commands.try_iter().any(|c| matches!(c, Command::Layout { preview: false, .. })));
    remove_store("text-sleep");
}
