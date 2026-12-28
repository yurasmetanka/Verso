//! Passages: long text reaching the dictionaries and the online tabs, and
//! the panel for the selected passage.

use super::{block::lined_page, *};
use crate::annotations::{Color, Mark, Style};

#[test]
fn long_text_reaches_the_dictionaries_and_is_never_cut() {
    let (root, store) = fixture();
    // Paclitaxel, with a space: over the length a long press takes for a word.
    let chemical = "(2α,4α,5β,7β,10β,13α)-4,10-Bis(acetyloxy)-13-{[(2R,3S)-3-(benzoylamino)-2-hydroxy-3-phenylpropanoyl]oxy}\
                    -1,7-dihydroxy-9-oxo-5,20-epoxytax-11-en-2-yl benzoate";
    let longest = format!("{chemical} {}", "x".repeat(QUERY_LIMIT - chemical.chars().count() - 1));
    let long = format!("{longest}x");
    let path = store.dictionary_dir().join("02");
    let mut idx = Vec::new();
    for word in [chemical, &long] {
        idx.extend_from_slice(word.as_bytes());
        idx.push(0);
        idx.extend_from_slice(&0u32.to_be_bytes());
        idx.extend_from_slice(&7u32.to_be_bytes());
    }
    fs::write(path.with_extension("idx"), &idx).unwrap();
    fs::write(path.with_extension("dict"), "Meaning").unwrap();
    let ifo = format!(
        "StarDict's dict ifo file\nversion=2.4.2\nbookname=Chemistry\nwordcount=2\nidxfilesize={}\nsametypesequence=m\n",
        idx.len()
    );
    fs::write(path.with_extension("ifo"), ifo).unwrap();
    let worker = Rc::new(Worker::new(store, Waker::new(|| {})));
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let card = |query: &str| {
        let mut lookup = opened(query, &worker, &t, screen, None, Tabs::offline(Tab::Dictionary));
        wait(&mut lookup, &t, screen);
        lookup
    };
    let go = |lookup: &mut Lookup, tab| {
        lookup.place(&t);
        let p = lookup.tab_point(tab);
        tap(lookup, p, &t, screen);
        lookup.tabs.current()
    };
    let found = |lookup: &Lookup| matches!(lookup.state, State::Definition { .. });
    // From the book, and from a definition; only Wikipedia has a limit.
    for (word, wikipedia) in [(chemical, Tab::Wikipedia), (long.as_str(), Tab::Dictionary)] {
        let mut chained = card("boxes");
        chained.look_up_word(word.into(), None);
        wait(&mut chained, &t, screen);
        for mut lookup in [card(word), chained] {
            assert!(found(&lookup) && lookup.on_dictionary(), "{word}");
            assert_eq!(go(&mut lookup, Tab::Wikipedia), wikipedia, "{word}");
            assert_eq!(go(&mut lookup, Tab::Translate), Tab::Translate);
            assert_eq!(go(&mut lookup, Tab::Wikipedia) == Tab::Wikipedia, wikipedia == Tab::Wikipedia, "{word}");
            assert_eq!(go(&mut lookup, Tab::Dictionary), Tab::Dictionary);
            assert!(found(&lookup));
        }
    }
    // Only text that fits the field whole can be changed there.
    let mut lookup = card(&longest);
    assert!(!found(&lookup) && lookup.has_pencil());
    cx(&t, screen, |cx| {
        lookup.start_editing();
        assert_eq!(lookup.typed.value(), longest);
        lookup.on_text_input(&TextInput::Insert("x".into()), cx);
    });
    assert_eq!(lookup.typed.value(), longest, "typing stops at the limit");
    let mut lookup = card(&format!("{long}x"));
    assert!(!found(&lookup) && !lookup.has_pencil());
    let heading = lookup.heading.center();
    tap(&mut lookup, heading, &t, screen);
    assert!(!lookup.keyboard.visible);
    worker.flush().unwrap();
    drop(lookup);
    drop(worker);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn long_text_is_sent_nowhere_unless_its_tab_was_chosen() {
    let t = Theme::for_dpi(300);
    let screen = Rect::new(0, 0, 1272, 1696);
    let long = "字".repeat(QUERY_LIMIT + 1);
    for (tab, sent) in [(Tab::Dictionary, 0), (Tab::Wikipedia, 0), (Tab::Translate, 1)] {
        let server = online();
        let link = Arc::new(AtomicU64::new(2));
        let languages = Languages::for_test(None, Some("de"));
        let mut lookup = online_card(tab, &long, &server, &link, Duration::from_secs(5), languages, &t, screen);
        answered(&mut lookup, &t, screen);
        assert_eq!((lookup.tabs.current(), server.requests.lock().unwrap().len()), (tab, sent));
    }
}

#[test]
fn the_panel_keeps_clear_of_the_passage_between_two_lines() {
    let actions = |mark: Mark| {
        [
            SelectionAction::Dictionary,
            SelectionAction::Wikipedia,
            SelectionAction::Translate,
            SelectionAction::Note,
            SelectionAction::Search,
            SelectionAction::Extend,
            SelectionAction::Highlight(Mark { style: Style::Highlight, ..mark }),
            SelectionAction::Highlight(Mark { style: Style::Underline, ..mark }),
            SelectionAction::Highlight(Mark { style: Style::Strikethrough, ..mark }),
        ]
    };
    let mark = Mark { style: Style::Underline, color: Color::Blue };
    for (w, h, dpi) in [(1236, 1648, 300), (1648, 1236, 300), (600, 800, 167), (800, 600, 167)] {
        let (t, screen) = (Theme::for_dpi(dpi), Rect::new(0, 0, w, h));
        let (page, lines) = lined_page(&t, screen);
        let last = page.len() - 1;
        for (hand, color) in [(Side::Right, false), (Side::Left, false), (Side::Right, true)] {
            let open = |rects: &[Rect], text: &str| {
                let passage = Passage { screen, hand, rects, lines: &lines, text, mark, color };
                SelectionActions::new(&t, &passage, L10n::default())
            };
            for (name, rects) in [
                ("top", &page[..2]),
                ("middle", &page[last / 2..=last / 2 + 1]),
                ("bottom", &page[last - 1..]),
                ("page", &page[..]),
            ] {
                let case = format!("{w}×{h}, {hand:?}, colour {color}, {name}");
                let mut panel = open(rects, "a few words");
                let r = panel.rect();
                assert!(screen.contains_rect(&r), "{case}: {r:?}");
                assert_eq!(if hand == Side::Left { r.x } else { screen.right() - r.right() }, 0, "{case}");
                let (first, end) = (rects[0].y, rects[rects.len() - 1].bottom());
                let needed = r.h + 2 * (page[1].y - page[0].y) + t.sizes.pad_panel;
                let (below, above) = (screen.bottom() - end >= needed, first >= needed);
                let clear = rects.iter().all(|line| line.inset(-t.mm(2.4)).intersect(&r).is_none());
                if clear {
                    // Not over the passage or its handles, and no line is cut.
                    let edge = if r.y > first { r.y } else { r.bottom() };
                    let cut = page.iter().any(|line| line.y + t.mm(0.3) < edge && edge < line.bottom() - t.mm(0.3));
                    assert!(!cut && (r.y > first || !below), "{case}: below, else above");
                } else {
                    // No room anywhere, as in the middle of a low screen: at
                    // the bottom, off the first lines.
                    assert!(!below && !above && r.y > h / 3, "{case}");
                }
                assert!(name == "middle" || clear == (name != "page"), "{case}");
                for action in actions(mark) {
                    let p = panel.tile(action).center();
                    for release in [Gesture::Tap(p), Gesture::End(p)] {
                        panel.on_gesture(&Gesture::Down(p));
                        if matches!(release, Gesture::End(_)) {
                            // A long press is a slow tap.
                            assert_eq!(panel.on_gesture(&Gesture::LongPress(p)), None);
                        }
                        assert_eq!(panel.on_gesture(&release), Some(action), "{case}");
                    }
                }
                // The colours are there on a colour screen, each with the
                // style chosen last.
                let green = SelectionAction::Highlight(Mark { color: Color::Green, ..mark });
                assert_eq!(panel.tiles().count(), if color { 9 + Color::ALL.len() } else { 9 });
                if color {
                    let p = panel.tile(green).center();
                    panel.on_gesture(&Gesture::Down(p));
                    assert_eq!(panel.on_gesture(&Gesture::Tap(p)), Some(green));
                }
                let away = Point::new(if hand == Side::Left { w - 5 } else { 5 }, h / 2);
                assert_eq!(panel.on_gesture(&Gesture::Down(away)), None);
                assert_eq!(panel.on_gesture(&Gesture::Tap(away)), Some(SelectionAction::Dismiss));
            }
            // One character more than Wikipedia takes: only it ignores taps.
            for (length, works) in [(QUERY_LIMIT, true), (QUERY_LIMIT + 1, false)] {
                let mut panel = open(&page[..1], &"x".repeat(length));
                for (action, works) in [(SelectionAction::Wikipedia, works), (SelectionAction::Dictionary, true)] {
                    let p = panel.tile(action).center();
                    panel.on_gesture(&Gesture::Down(p));
                    assert_eq!(panel.on_gesture(&Gesture::Tap(p)), works.then_some(action));
                }
            }
        }
    }
}
