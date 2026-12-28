//! The block: where it stands for either hand and how far it moves the page
//! up, its two heights, the tiles and the field over the keys, what helps
//! after a miss, and when the arrows show.

use super::*;
use crate::annotations::{Color, Mark};

/// Lines 4 mm high, one every 6 mm, on a page `screen` large.
fn lined_page(t: &Theme, screen: Rect) -> (Vec<Rect>, PageLines) {
    let mut pixels = vec![0xff; (screen.w * screen.h) as usize];
    let lines: Vec<Rect> = (1..screen.h / t.mm(6.0))
        .map(|i| Rect::new(t.mm(8.0), i * t.mm(6.0), screen.w - t.mm(16.0), t.mm(4.0)))
        .collect();
    for y in lines.iter().flat_map(|line| line.y..line.bottom()) {
        let row = (y * screen.w) as usize;
        pixels[row + t.mm(8.0) as usize..row + (screen.w - t.mm(8.0)) as usize].fill(0);
    }
    (lines, PageLines::read(&pixels, screen.w as usize, 1, 0..screen.w))
}

#[test]
fn the_page_moves_up_by_whole_lines_and_only_as_far_as_the_word_needs() {
    let (root, store) = fixture();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    for (w, h, dpi) in [(1236, 1648, 300), (1072, 1448, 300), (600, 800, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let count = lined_page(&t, screen).0.len();
        for (tall, line) in [false, true].into_iter().flat_map(|tall| (0..count).map(move |line| (tall, line))) {
            let case = format!("{w}×{h}, tall {tall}, line {line} of {count}");
            let (lines, page) = lined_page(&t, screen);
            let word = Rect { x: w / 3, w: t.mm(15.0), ..lines[line] };
            let place = Place { screen, hand: Side::Right, word: vec![word], lines: page };
            let (tabs, l10n) = (Tabs::offline(Tab::Dictionary), L10n::default());
            let lookup = Lookup::new("boxes", None, worker.clone(), &t, place, Default::default(), tabs, l10n)
                .pulled_up(tall, &t);
            let (lift, top) = (lookup.lift(&t), lookup.block.y);
            // The block starts between two lines, near its own height.
            assert!(lines.iter().all(|l| top <= l.y || top >= l.bottom()), "{case}: {top}");
            let height = t.mm(if tall { 109.7 } else { 65.87 }).min(lookup.page().h - t.mm(12.0));
            assert!((lookup.block.h - height).abs() <= t.mm(6.0), "{case}: {}", lookup.block.h);
            // The word's line stays, and the one under it.
            let next = lines.get(line + 1).copied().unwrap_or(word.moved(0, word.h));
            assert!(word.y >= lift && next.bottom() - lift <= top, "{case}: up by {lift}");
            // No further than that, so not at all when both show anyway.
            assert!(lift == 0 || top - (next.bottom() - lift) <= t.mm(1.0), "{case}: up by {lift}");
            // What it hides of the page never has the word.
            assert!(lookup.covers().iter().all(|c| c.moved(0, lift).intersect(&word).is_none()), "{case}");
        }
    }
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_block_stands_on_its_bar_with_the_tiles_and_close_at_the_hand() {
    let (root, store) = fixture();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let open = |t: &Theme, screen, hand, word| {
        let (place, tabs) = (place_at(screen, hand, word), Tabs::offline(Tab::Dictionary));
        Lookup::new("word", None, worker.clone(), t, place, Default::default(), tabs, L10n::default())
    };
    for hand in [Side::Left, Side::Right] {
        for (w, h, dpi) in [(1236, 1648, 300), (600, 800, 167), (1648, 1236, 300), (800, 600, 167)] {
            let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
            let lookup = open(&t, screen, hand, None);
            let (block, bar) = (lookup.block, lookup.bar.rect());
            assert_eq!((bar.x, bar.w, bar.bottom()), (0, w, h));
            assert_eq!(block.bottom(), bar.y);
            let at_hand = |r: Rect, area: Rect| (r.center().x < area.center().x) == (hand == Side::Left);
            assert!(lookup.tools.iter().all(|tile| at_hand(tile.rect(), block)) && !at_hand(lookup.field_rect, block));
            let close = if hand == Side::Left { 0 } else { 3 };
            assert_eq!((lookup.bar_tab(close), lookup.bar.open), (None, Some(usize::from(close == 0))));
            assert!(at_hand(lookup.bar.button_rect(close), screen));
            if w < h {
                assert_eq!((block.x, block.w), (0, w));
                continue;
            }
            // In landscape it goes to the other side of a word it would hide,
            // while the bar and the page stay as they are.
            assert!(at_hand(block, screen) && block.w < w);
            let under = Rect::new(block.center().x, h / 2, t.mm(10.0), t.mm(4.0));
            let mut lookup = open(&t, screen, hand, Some(under));
            assert!(!at_hand(lookup.block, screen) && lookup.lift(&t) == 0);
            assert!(at_hand(lookup.tools[0].rect(), lookup.block) && at_hand(lookup.bar.button_rect(close), screen));
            // The bar is on both sides: under it, the page moves after all, and
            // the block keeps clear of where the word goes.
            let at_end = Rect { y: h - t.mm(6.0), ..under };
            let last = open(&t, screen, hand, Some(at_end));
            let shown = at_end.moved(0, -last.lift(&t));
            assert!(shown.y > 0 && shown.bottom() < last.bar.rect().y);
            assert!(last.covers().iter().all(|c| c.intersect(&shown).is_none()));
            // The device changes hands.
            assert!(lookup.follow_hand(hand.across(), &t) && !lookup.follow_hand(hand.across(), &t));
            assert!(!at_hand(lookup.tools[0].rect(), lookup.block));
            assert!(lookup.pull_line(&t).is_none(), "one height");
        }
    }
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_short_line_changes_the_height_which_wikipedia_keeps_to_itself() {
    let (root, store) = fixture();
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut lookup = opened("boxes", &worker, &t, screen, None, Tabs::offline(Tab::Dictionary));
    let drag = |lookup: &mut Lookup, mm: f32| {
        let from = lookup.pull_reach(&t).unwrap().center();
        let to = Point::new(from.x, from.y + t.mm(mm));
        cx(&t, screen, |cx| {
            lookup.on_gesture(&Gesture::Down(from), cx);
            lookup.on_gesture(&Gesture::Move(to), cx);
            lookup.on_gesture(&Gesture::End(to), cx)
        })
    };
    let reach = lookup.pull_reach(&t).unwrap();
    assert!(reach.h >= 106 && reach.w >= 106 && reach.contains(lookup.pull_line(&t).unwrap().center()));
    let low = lookup.block;
    // Up and down by a drag, and either way by a tap; the way it is already
    // does nothing.
    assert!(drag(&mut lookup, 20.0).is_none() && lookup.block == low);
    assert!(matches!(drag(&mut lookup, -20.0), Some(LookupEvent::Resized(true))));
    let tall = lookup.block;
    assert!(tall.y < low.y && tall.bottom() == low.bottom());
    assert!(drag(&mut lookup, -20.0).is_none() && lookup.block == tall);
    assert!(matches!(drag(&mut lookup, 20.0), Some(LookupEvent::Resized(false))));
    for (block, now_tall) in [(tall, true), (low, false)] {
        let p = lookup.pull_reach(&t).unwrap().center();
        let event = tap(&mut lookup, p, &t, screen);
        assert!(matches!(event, Some(LookupEvent::Resized(to)) if to == now_tall) && lookup.block == block);
    }
    // An article opens tall. Pulled down it stays so while Wikipedia shows,
    // and is nothing to save.
    let hits =
        (0..3).map(|i| crate::online::wikipedia::Hit { title: i.to_string(), redirect: None, snippet: "".into() });
    let found = crate::online::Answer::Found(crate::online::wikipedia::Found::Hits(hits.collect()));
    lookup.show_tab(Tab::Wikipedia);
    lookup.tabs.answer(Ok(found));
    lookup.place(&t);
    assert_eq!(lookup.block, tall);
    assert!(drag(&mut lookup, 20.0).is_none() && lookup.block == low);
    lookup.show_tab(Tab::Dictionary);
    lookup.place(&t);
    assert_eq!((lookup.block, lookup.tall), (low, false));
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_tiles_act_on_the_selection_and_holding_highlight_picks_a_style() {
    let (root, store) = fixture();
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut lookup = explained("boxes", &worker, &t, screen, &mut TextRenderer::new());
    let tiles = lookup.tools.each_ref().map(|tile| tile.rect().center());
    let events = tiles.map(|p| tap(&mut lookup, p, &t, screen));
    assert!(matches!(
        &events,
        [Some(LookupEvent::Highlight), Some(LookupEvent::Note), Some(LookupEvent::Search(q)), Some(LookupEvent::Extend)]
            if q == "boxes"
    ));
    let held = cx(&t, screen, |cx| {
        [Gesture::Down(tiles[0]), Gesture::LongPress(tiles[0]), Gesture::End(tiles[0])]
            .map(|g| lookup.on_gesture(&g, cx))
    });
    assert!(matches!(held, [None, Some(LookupEvent::PickStyle), None]));
    // The styles take the foot's place: a tap beside them puts it back.
    lookup.pick_style(&t, Mark::default(), true);
    assert!(lookup.field_rect.contains_rect(&lookup.style_picker.as_ref().unwrap().rect()));
    let away = lookup.heading.center();
    assert!(tap(&mut lookup, away, &t, screen).is_none() && lookup.style_picker.is_none());
    lookup.pick_style(&t, Mark::default(), true);
    let pink = lookup.style_picker.as_ref().unwrap().color_rect(Color::Pink).unwrap().center();
    let saved = tap(&mut lookup, pink, &t, screen);
    assert!(matches!(saved, Some(LookupEvent::HighlightAs(m)) if m.color == Color::Pink));
    assert!(lookup.style_picker.is_none());
    // A tap on the page, or Close, closes the lookup.
    for p in [Point::new(600, 100), lookup.bar.button_rect(3).center()] {
        assert!(matches!(tap(&mut lookup, p, &t, screen), Some(LookupEvent::Close)));
    }
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn the_pencil_opens_a_field_over_the_keys_in_place_of_the_block() {
    let (root, store) = fixture();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    for (w, h, dpi) in [(1236, 1648, 300), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let mut lookup = explained("boxes", &worker, &t, screen, &mut TextRenderer::new());
        // Low on the page, where the keys would hide it too.
        lookup.set_word(vec![Rect::new(w / 3, h - t.mm(10.0), t.mm(15.0), t.mm(4.0))]);
        let block = lookup.block;
        let pencil = |lookup: &mut Lookup| {
            let p = lookup.heading.center();
            assert!(tap(lookup, p, &t, screen).is_none() && lookup.keyboard.visible);
        };
        pencil(&mut lookup);
        assert_eq!(lookup.typed.value(), "boxes");
        let keys = lookup.keyboard.rect();
        assert_eq!((lookup.covers(), lookup.allows_handles()), (vec![keys], false));
        assert!(keys.contains_rect(&lookup.typed.rect()) && lookup.lift(&t) > 0);
        // × empties the field, then closes it; so does a tap on the page.
        let clear = lookup.typed.clear_rect(&t).unwrap().center();
        assert!(tap(&mut lookup, clear, &t, screen).is_none());
        assert!(lookup.keyboard.visible && lookup.typed.value().is_empty());
        cx(&t, screen, |cx| lookup.on_text_input(&TextInput::Submit, cx));
        assert!(lookup.keyboard.visible, "nothing to look up");
        tap(&mut lookup, clear, &t, screen);
        assert!(!lookup.keyboard.visible && lookup.allows_handles());
        pencil(&mut lookup);
        let page = Point::new(w / 2, keys.y / 2);
        assert!(tap(&mut lookup, page, &t, screen).is_none(), "only the keys go");
        assert!(!lookup.keyboard.visible && lookup.block == block && lookup.query == "boxes");
        // Another word is a step from the book's.
        submit(&mut lookup, "nothing", &t, screen);
        wait(&mut lookup, &t, screen);
        assert_eq!((&lookup.state, depth(&lookup), lookup.keyboard.visible), (&State::NoResult, 1, false));
    }
    worker.flush().unwrap();
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_miss_offers_only_what_helps() {
    let (root, store) = fixture();
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut text = TextRenderer::new();
    // The word, whether its language has a dictionary, the forms' offer.
    for (query, installed, offered, want) in [
        ("zzz", true, true, vec![Act::Dictionary]),
        ("zzz", false, true, vec![Act::GetDictionaries, Act::Dictionary]),
        ("читала", true, true, vec![Act::Forms, Act::Dictionary]),
        ("читала", false, true, vec![Act::Forms, Act::Dictionary]),
        ("читала", true, false, vec![Act::Dictionary]),
        ("boxes", false, true, vec![Act::Dictionary]),
    ] {
        let mut lookup = opened(query, &worker, &t, screen, None, Tabs::offline(Tab::Dictionary))
            .with_forms_offer(offered.then(forms_pack))
            .with_language(installed);
        assert!(!lookup.forms_hint(), "{query}: not while pending");
        wait(&mut lookup, &t, screen);
        settle(&mut lookup, &t, &mut text);
        assert_eq!(lookup.foot.acts(), want, "{query}, installed {installed}, offered {offered}");
        if want[0] == Act::Forms {
            assert_eq!(lookup.foot.label(Act::Forms), Some("Download (2.8 MB)"));
            let event = tap_foot(&mut lookup, Act::Forms, &t, screen);
            assert!(matches!(event, Some(LookupEvent::Install(m)) if m.id == "wordforms-ru"));
        }
        if want[0] == Act::GetDictionaries {
            let event = tap_foot(&mut lookup, Act::GetDictionaries, &t, screen);
            assert!(matches!(event, Some(LookupEvent::GetDictionaries)));
        }
    }
    worker.flush().unwrap();
    drop(worker);
    let _ = fs::remove_dir_all(&root);
    // None installed.
    let store = Store::at(root.clone());
    store.save_dictionary_folders(&[]).unwrap();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut lookup = explained("boxes", &worker, &t, screen, &mut text);
    assert_eq!((&lookup.state, lookup.foot.acts()), (&State::Missing, vec![Act::GetDictionaries, Act::Manage]));
    assert!(matches!(tap_foot(&mut lookup, Act::Manage, &t, screen), Some(LookupEvent::Manage(_))));
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_longer_entry_keeps_its_place_when_the_height_or_the_type_changes() {
    let (root, store) = fixture();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut text = TextRenderer::new();
    for (w, h, dpi) in [(1236, 1648, 300), (600, 800, 167), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let mut lookup = explained("boxes", &worker, &t, screen, &mut text);
        assert!(lookup.paged && lookup.body == lookup.body_paged);
        while lookup.paginating() {
            lookup.on_idle(&mut text);
        }
        for _ in 0..3 {
            assert!(lookup.on_key(crate::platform::KeyAction::PageNext, &t));
        }
        settle(&mut lookup, &t, &mut text);
        let start = |l: &Lookup, page| l.pages.as_ref().unwrap().page_start(page);
        // The page then has the text the last one began with.
        let mut at = start(&lookup, 3).unwrap();
        let mut shows_it = |lookup: &Lookup, case: &str| {
            let page = lookup.pager.page;
            assert_eq!(lookup.layout_error, None, "{w}×{h} {case}");
            assert_eq!(lookup.pages.as_ref().unwrap().size(), (lookup.body.w, lookup.body.h), "{w}×{h} {case}");
            assert!(start(lookup, page).unwrap() <= at, "{w}×{h} {case}");
            assert!(start(lookup, page + 1).is_none_or(|next| next > at), "{w}×{h} {case}");
            at = start(lookup, page).unwrap();
        };
        for pt in [32, 9, 14] {
            assert!(lookup.set_text_size(TextSize { fixed: Some(pt), automatic: 9 }));
            settle(&mut lookup, &t, &mut text);
            shows_it(&lookup, &format!("{pt} pt"));
        }
        let low = lookup.body.h;
        lookup.tall = true;
        settle(&mut lookup, &t, &mut text);
        shows_it(&lookup, "pulled up");
        assert_eq!(lookup.body.h > low, w < h, "{w}×{h}");
    }
    worker.flush().unwrap();
    drop(worker);
    let _ = fs::remove_dir_all(root);
}
