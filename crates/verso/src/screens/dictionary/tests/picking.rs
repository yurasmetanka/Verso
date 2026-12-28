//! The dictionaries that have the word: the list of them and of the sets, the
//! arrows from one to the next, and late first results.

use super::*;
use crate::screens::dictionary::content::Shown;

#[test]
fn the_list_pages_dictionaries_and_switches_sets() {
    for (w, h, dpi) in crate::ui::fit::SCREENS {
        let (root, store) = fixture();
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let worker = Rc::new(Worker::new(store.clone(), Waker::new(|| {})));
        let mut text = TextRenderer::new();
        let mut lookup = explained("boxes", &worker, &t, screen, &mut text);
        assert_eq!((lookup.matches.len(), lookup.selected.as_deref()), (13, Some("00.ifo")));
        assert!(lookup.matches[0].hits.forms.is_some());
        lookup.choose(1);
        wait(&mut lookup, &t, screen);
        settle(&mut lookup, &t, &mut text);
        while lookup.paginating() {
            lookup.on_idle(&mut text);
        }
        assert!(lookup.pager.pages > 1);
        lookup.pager.page = 1;
        // The rest of the search doesn't change the page read meanwhile.
        let last = reply(&lookup);
        lookup.matches.truncate(2);
        lookup.complete = false;
        tap_foot(&mut lookup, Act::Dictionary, &t, screen);
        assert_eq!(choices(&lookup).iter().filter(|(_, sub, _)| sub == "Nothing here").count(), 0, "not known yet");
        // A finger is on a set, whose row more of them take meanwhile.
        lookup.place(&t);
        let held = (0..4).rev().find_map(|i| lookup.choices.as_ref().unwrap().1.row_rect(i)).unwrap().center();
        cx(&t, screen, |cx| lookup.on_gesture(&Gesture::Down(held), cx));
        worker.result_for_test(last);
        cx(&t, screen, |cx| lookup.receive(cx));
        cx(&t, screen, |cx| assert!(lookup.on_gesture(&Gesture::Tap(held), cx).is_none()));
        assert!(lookup.choices.is_some(), "it chose nothing");
        assert_eq!((lookup.pager.page, lookup.selected.as_deref()), (1, Some("01.ifo")));
        assert!(lookup.pages.is_some());
        // The open list has them now: those with the word, the one without,
        // then the sets.
        let rows = choices(&lookup);
        assert_eq!(rows[0], choice("Dictionary 0", "box (base form) · 1 entry", false));
        assert_eq!(rows[1], choice("Dictionary 1", "boxes · 1 entry", true));
        assert_eq!(rows[13], choice("Dictionary 13", "Nothing here", false));
        assert_eq!((rows[15].0.as_str(), rows[16].0.as_str()), ("Default", "English"));
        assert!(rows[15].2 && !rows[16].2);
        lookup.place(&t);
        let list = &lookup.choices.as_ref().unwrap().1;
        assert!(list.page().1 > 1 && screen.contains_rect(&list.rect()));
        // Turned to its second page, a tap there shows that dictionary.
        lookup.place(&t);
        let next = lookup.choices.as_ref().unwrap().1.arrow_rects().unwrap()[1].center();
        tap(&mut lookup, next, &t, screen);
        let list = &lookup.choices.as_ref().unwrap().1;
        assert_eq!(list.page().0, 1);
        let row = (0..13).find(|&i| list.row_rect(i).is_some()).unwrap();
        assert!(tap_choice(&mut lookup, row, &t, screen).is_none() && lookup.choices.is_none());
        wait(&mut lookup, &t, screen);
        assert_eq!(lookup.selected, Some(format!("{row:02}.ifo")));
        // Back from Dictionaries without a change keeps it.
        lookup.returning = true;
        cx(&t, screen, |cx| lookup.receive(cx));
        assert_eq!(lookup.selected, Some(format!("{row:02}.ifo")));
        // Another set asks its dictionaries, and is saved with the book.
        tap_foot(&mut lookup, Act::Dictionary, &t, screen);
        while lookup.choices.as_ref().unwrap().1.row_rect(16).is_none() {
            assert!(lookup.on_key(crate::platform::KeyAction::PageNext, &t));
        }
        let event = tap_choice(&mut lookup, 16, &t, screen);
        assert!(matches!(event, Some(LookupEvent::Set(id)) if id == "english"));
        wait(&mut lookup, &t, screen);
        assert_eq!((lookup.active_set.as_str(), lookup.matches.len()), ("english", 1));
        assert_eq!(lookup.selection.book_set.as_deref(), Some("english"));
        // An edit in Settings reaches the open lookup.
        let settings = Worker::new(store.clone(), Waker::new(|| {}));
        for disabled in [true, false] {
            let (set, dictionary) = ("english".into(), "01.ifo".into());
            settings.edit(crate::dictionary::sets::Edit::Disabled { set, dictionary, disabled });
            cx(&t, screen, |cx| lookup.receive(cx));
            wait(&mut lookup, &t, screen);
            assert_eq!(lookup.state == State::Disabled && lookup.matches.is_empty(), disabled);
        }
        assert_eq!(lookup.selected.as_deref(), Some("01.ifo"));
        worker.flush().unwrap();
        drop(lookup);
        drop(worker);
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn the_list_opens_dictionaries_and_a_touch_outside_closes_it() {
    let (root, store) = fixture();
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut lookup = explained("boxes", &worker, &t, screen, &mut TextRenderer::new());
    let active = lookup.active_set.clone();
    // Under the rows, or by holding the name; at no set while it isn't known.
    for (known, held) in [(true, false), (true, true), (false, true)] {
        lookup.set_known = known;
        let event = if held {
            let name = lookup.foot.rect(Act::Dictionary).unwrap().center();
            cx(&t, screen, |cx| {
                lookup.on_gesture(&Gesture::Down(name), cx);
                let event = lookup.on_gesture(&Gesture::LongPress(name), cx);
                assert!(lookup.on_gesture(&Gesture::End(name), cx).is_none() && lookup.choices.is_none());
                event
            })
        } else {
            tap_foot(&mut lookup, Act::Dictionary, &t, screen);
            assert!(!lookup.allows_handles());
            lookup.place(&t);
            let more = lookup.choices.as_ref().unwrap().1.more_rect().unwrap().center();
            tap(&mut lookup, more, &t, screen)
        };
        let want = known.then(|| active.clone());
        assert!(matches!(&event, Some(LookupEvent::Manage(set)) if *set == want), "known {known}, held {held}");
        assert!(lookup.choices.is_none());
        lookup.returning = false;
    }
    // Opposite the hand, whichever it is; a touch beside it only closes it.
    for hand in [Side::Left, Side::Right] {
        lookup.follow_hand(hand, &t);
        tap_foot(&mut lookup, Act::Dictionary, &t, screen);
        lookup.place(&t);
        let list = lookup.choices.as_ref().unwrap().1.rect();
        assert_eq!(list.bottom(), lookup.bar.rect().y, "on the bar");
        assert_eq!(list.center().x < screen.center().x, hand == Side::Right);
        let page = Point::new(screen.center().x, t.mm(5.0));
        assert!(tap(&mut lookup, page, &t, screen).is_none() && lookup.choices.is_none());
    }
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

/// The arrows go through the pages of each dictionary that has the word, and
/// pass over the one that doesn't.
#[test]
fn the_arrows_go_on_into_the_next_dictionary_with_the_word() {
    let root = std::env::temp_dir().join(format!("verso-lookup-arrows-{}", std::process::id()));
    let store = Store::at(root.clone());
    store.save_dictionary_folders(&[]).unwrap();
    fs::create_dir_all(store.dictionary_dir()).unwrap();
    let long = "A long definition that takes several pages of the field. ".repeat(40);
    for (i, (word, definition)) in
        [("box", long.as_str()), ("crate", "Not a box."), ("box", "Short.")].iter().enumerate()
    {
        let mut idx = word.as_bytes().to_vec();
        idx.push(0);
        idx.extend_from_slice(&0u32.to_be_bytes());
        idx.extend_from_slice(&(definition.len() as u32).to_be_bytes());
        let path = store.dictionary_dir().join(i.to_string());
        fs::write(path.with_extension("idx"), &idx).unwrap();
        fs::write(path.with_extension("dict"), definition).unwrap();
        fs::write(path.with_extension("ifo"), format!("StarDict's dict ifo file\nversion=2.4.2\nbookname=Number {i}\nwordcount=1\nidxfilesize={}\nsametypesequence=m\n", idx.len())).unwrap();
    }
    let (t, screen) = (Theme::for_dpi(300), Rect::new(0, 0, 1236, 1648));
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut text = TextRenderer::new();
    let mut lookup = explained("box", &worker, &t, screen, &mut text);
    while lookup.paginating() {
        lookup.on_idle(&mut text);
    }
    let pages = lookup.pager.pages;
    assert!(pages > 2);
    let mut at = |lookup: &mut Lookup| {
        wait(lookup, &t, screen);
        settle(lookup, &t, &mut text);
        while lookup.paginating() {
            lookup.on_idle(&mut text);
        }
        settle(lookup, &t, &mut text);
        let turns = lookup.foot.turns().unwrap().clone();
        (lookup.selected.clone().unwrap(), turns.count, turns.back, turns.on)
    };
    let first = |page: usize, back| ("0.ifo".to_owned(), format!("{page} of {pages}"), back, true);
    assert_eq!(at(&mut lookup), first(1, false));
    for page in 2..=pages {
        tap_arrow(&mut lookup, 1, &t, screen);
        assert_eq!(at(&mut lookup), first(page, true));
    }
    // The count is the dictionary's own.
    tap_arrow(&mut lookup, 1, &t, screen);
    let last = ("2.ifo".to_owned(), "1 of 1".to_owned(), true, false);
    assert_eq!(at(&mut lookup), last);
    tap_arrow(&mut lookup, 1, &t, screen);
    assert_eq!(at(&mut lookup), last, "nothing after it");
    // Back to the first page of the one before.
    tap_arrow(&mut lookup, -1, &t, screen);
    assert_eq!(at(&mut lookup), first(1, false));
    // One dictionary with one page needs none.
    lookup.typed.set("crate");
    lookup.submit(false);
    wait(&mut lookup, &t, screen);
    settle(&mut lookup, &t, &mut TextRenderer::new());
    assert!(lookup.foot.arrows().is_none() && lookup.foot.label(Act::Dictionary) == Some("Number 1"));
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn a_gone_choice_falls_back_and_a_late_first_result_cannot_replace_a_new_one_or_show_diagnostics_beside_text() {
    let (root, store) = fixture();
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let mut lookup = opened("boxes", &worker, &t, screen, None, Tabs::offline(Tab::Dictionary));
    wait(&mut lookup, &t, screen);
    let old = reply(&lookup);
    // A chosen dictionary the final reply no longer has (Back after a
    // rescan) gives way to the worker's choice and its definition.
    let first = (lookup.selected.clone(), lookup.state.clone());
    lookup.selected = Some("gone.ifo".into());
    lookup.state = State::NoResult;
    lookup.pending = false;
    worker.result_for_test(old.clone());
    cx(&t, screen, |cx| lookup.receive(cx));
    assert_eq!((lookup.selected.clone(), lookup.state.clone()), first);
    // Model the two publications with an intervening user choice.
    lookup.selected = Some("01.ifo".into());
    lookup.pending = true;
    worker.result_for_test(old);
    cx(&t, screen, |cx| lookup.receive(cx));
    assert_eq!(lookup.selected.as_deref(), Some("01.ifo"));
    assert!(lookup.pending);
    // What couldn't be read is said under a miss, never beside a definition.
    let warnings = [crate::dictionary::worker::Warning::Plain("Broken dictionary".into())];
    for (state, said) in [(&lookup.state, false), (&State::NoResult, true)] {
        let (title, warnings) = (None, &warnings);
        let shown =
            Shown { state, pending: false, long: false, warnings, forms_hint: false, asked: 2, title, said: false };
        let incomplete =
            |b: &StyledBlock| matches!(b, StyledBlock::Paragraph(p) if p.text.starts_with("Search incomplete"));
        assert_eq!(shown.blocks(&t, L10n::default()).iter().any(incomplete), said);
    }
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}
