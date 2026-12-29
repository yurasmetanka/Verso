//! Tests for the reader's annotation state; `notes_page` has the Notes page's.

use super::*;
use crate::document::GeneratedPages;

pub(super) mod notes_page;

#[test]
fn obsolete_resolutions_and_cancelled_imports_never_change_saved_entries() {
    let mut state = State { revision: 7, resolving: true, import_id: 9, importing: true, ..Default::default() };
    let reply = |revision, preview| Reply::Resolved {
        generation: 1,
        revision,
        entries: vec![Resolved { index: 0, page: Some(3), last: 3, offset: None }],
        openings: vec![],
        preview,
        painted: 0,
    };
    assert!(!state.receive(reply(6, false)));
    assert!(state.resolved.is_empty());
    assert!(!state.receive(reply(8, true)));
    assert!(state.preview_resolved.is_empty());
    state.cancel_import();
    assert!(!state.receive(reply(9, true)));
    assert!(state.collection.records.is_empty());
    assert!(state.receive(reply(7, false)));
    assert!(!state.resolving);
    assert_eq!(state.resolved[0].page, Some(3));
}
#[test]
fn committed_resolution_invalidates_queued_running_and_completed_import_previews() {
    for stage in 0..3 {
        let mut state = ready(&["saved"]);
        let mut sent = Vec::new();
        state.start_import("/metadata.epub.lua".into());
        let old = state.import_id;
        let preview = Preview { records: vec![entry("imported", None)], ..Default::default() };
        let resolved = |revision, preview| Reply::Resolved {
            generation: 1,
            revision,
            entries: vec![Resolved { index: 0, page: Some(3), last: 3, offset: None }],
            openings: vec![],
            preview,
            painted: 0,
        };
        if stage >= 1 {
            state.apply(worker::Reply::Preview(old, Ok(Some(preview.clone()))), 1, &mut |c| sent.push(c));
            assert!(matches!(sent.pop(), Some(Command::Resolve { preview: true, .. })));
        }
        if stage == 2 {
            assert!(state.receive(resolved(old, true)));
            assert!(!state.importing && state.preview.is_some());
        }

        state.resolve_with(1, &mut |c| sent.push(c));
        assert!(matches!(sent.pop(), Some(Command::Resolve { preview: false, .. })));
        assert!(!state.importing && state.preview.is_none());
        assert!(state.preview_resolved.is_empty());
        assert!(state.import_error.as_deref().unwrap().contains("Preview the import again"));
        assert_ne!(state.import_id, old);
        // Either worker may finish obsolete work after cancellation.
        state.apply(worker::Reply::Preview(old, Ok(Some(preview.clone()))), 1, &mut |c| sent.push(c));
        assert!(sent.is_empty(), "stale I/O cannot restart preview resolution");
        assert!(!state.receive(resolved(old, true)));
        assert!(state.preview.is_none(), "an invalidated preview cannot be confirmed");
        assert_eq!(state.collection.records.len(), 1, "saved highlights stay untouched");

        assert!(state.receive(resolved(state.revision, false)));
        state.start_import("/metadata.epub.lua".into());
        let retried = state.import_id;
        assert!(state.importing && state.import_error.is_none());
        state.apply(worker::Reply::Preview(retried, Ok(Some(preview))), 1, &mut |c| sent.push(c));
        assert!(matches!(sent.pop(), Some(Command::Resolve { preview: true, .. })));
        assert!(state.receive(resolved(retried, true)));
        assert!(!state.importing && state.preview.is_some(), "retry reaches a confirmable preview");
    }
}

#[test]
fn import_errors_stay_separate_and_a_flushed_retry_clears_only_the_save_error() {
    let mut state = State { ready: true, ..Default::default() };
    let mut sent = vec![];
    let mut send = |c: Command| sent.push(c);
    state.pending = true;
    assert!(state.apply(worker::Reply::Saved(Err("disk full".into())), 1, &mut send).is_some());
    assert_eq!(state.save_error.as_deref(), Some("disk full"));
    assert!(!state.pending);
    state.start_import("/missing/metadata.epub.lua".into());
    let id = state.import_id;
    assert!(state.apply(worker::Reply::Preview(id, Err("not found".into())), 1, &mut send).is_none());
    assert_eq!(state.import_error.as_deref(), Some("not found"));
    assert_eq!(state.save_error.as_deref(), Some("disk full"), "import errors never replace save errors");
    // A stale preview reply after a newer request changes nothing.
    state.start_import("/other.lua".into());
    assert!(state.import_error.is_none());
    state.apply(worker::Reply::Preview(id, Err("old".into())), 1, &mut send);
    assert!(state.import_error.is_none() && state.importing);
    // The ordered worker reports a retry that a flush completed.
    let message = state.apply(worker::Reply::Saved(Ok(())), 1, &mut send);
    assert_eq!(message.as_deref(), Some("Saved after retry"));
    assert!(state.save_error.is_none());
    assert!(state.importing, "queued import state survives the save acknowledgement");
    assert!(sent.is_empty());
}
#[test]
fn a_failed_save_does_not_mark_sync_but_a_saved_one_does() {
    let mut state = State { ready: true, ..Default::default() };
    let mut sent = vec![];
    let mut send = |c: Command| sent.push(c);
    state.save();
    state.apply(worker::Reply::Saved(Err("disk full".into())), 1, &mut send);
    assert!(!state.saved && state.changed, "a failed save tells sync nothing until a flush saves it");
    // Two saves in a row: the second's reply counts too.
    state.save();
    state.save();
    for unread in [true, false] {
        state.apply(worker::Reply::Saved(Ok(())), 1, &mut send);
        assert!(std::mem::take(&mut state.saved), "a saved edit tells sync");
        assert_eq!(state.changed, unread, "close tells it again only for an unread reply");
    }
}
/// A loaded, resolved state: highlights "h0", "h1" on pages 2 and 6, and
/// bookmarks "b0" (p. 4) and "b1", "b2" (both p. 6 after a size change).
fn with_bookmarks() -> State {
    let mut state = ready(&["h0", "b0", "h1", "b1", "b2"]);
    for i in [1, 3, 4] {
        state.collection.records[i].kind = Kind::Bookmark;
    }
    state.resolved = [(0, 2), (1, 4), (3, 6), (4, 6), (2, 6)]
        .into_iter()
        .map(|(index, page)| Resolved { index, page: Some(page), last: page, offset: None })
        .collect();
    state
}
fn opening(start: &str) -> Opening {
    Opening {
        range: crate::document::TextRange {
            start: crate::document::Position(start.into()),
            end: crate::document::Position(format!("{start}/text().20")),
        },
        text: "It was a bright cold".into(),
        offset: None,
    }
}
#[test]
fn a_new_bookmark_keeps_its_opening_offset_in_its_resolved_entry() {
    let mut state = with_bookmarks();
    let mut sent = vec![];
    // Page 3 has no bookmark: toggling asks for its opening words, whose
    // reply carries the start's text offset.
    assert_eq!(state.toggle_with(1, 3, false, &mut |c| sent.push(c)), Ok(Toggle::Requested));
    let Some(Command::Opening(request)) = sent.pop() else { panic!("asks for the opening words") };
    let mut opening = opening("/p[3]");
    opening.offset = Some(7_200);
    assert!(state.receive_opening(request, Ok(opening), 1, "Chapter".into()).is_none());
    let entry = state.resolved.iter().find(|e| e.page == Some(3)).expect("the bookmark resolved");
    assert_eq!(entry.offset, Some(7_200), "the new bookmark keeps its start offset");
}
#[test]
fn toggling_adds_one_bookmark_and_removes_every_bookmark_on_the_page() {
    let mut state = with_bookmarks();
    let mut sent = vec![];
    assert_eq!(state.bookmarks_on(6), vec![3, 4]);
    assert!(state.bookmarked(4) && !state.bookmarked(2), "a highlight is not a bookmark");
    assert_eq!((state.highlight(0), state.highlight(1), state.highlight(2)), (Some(0), Some(2), None));

    // One bookmark: removed at once; the highlight numbers cached pages
    // hold still name the same highlights.
    assert_eq!(state.toggle_with(1, 4, false, &mut |c| sent.push(c)), Ok(Toggle::Removed));
    assert!(sent.is_empty() && state.pending, "removing needs no engine call, just a save");
    assert_eq!(state.collection.manifest.records, ["h0", "h1", "b1", "b2"]);
    assert!(!state.bookmarked(4));
    assert_eq!(state.ordered(), vec![0, 2, 3, 1], "reading order kept, indices shifted");
    assert_eq!((state.highlight(0), state.highlight(1)), (Some(0), Some(1)));
    assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut |c| sent.push(c)), None);

    // Several bookmarks on one page: all go, after asking when one has a note.
    state.collection.records[3].note = Some("typed".into());
    assert_eq!(state.toggle_with(1, 6, false, &mut |c| sent.push(c)), Ok(Toggle::Confirm));
    assert_eq!(state.collection.records.len(), 4, "nothing removed before confirming");
    assert_eq!(state.toggle_with(1, 6, true, &mut |c| sent.push(c)), Ok(Toggle::Removed));
    assert_eq!(state.collection.manifest.records, ["h0", "h1"]);
    assert_eq!(state.ordered(), vec![0, 1]);

    // No bookmark: the page's opening words are asked for, then added, also
    // while the removal is saved.
    assert_eq!(state.toggle_with(1, 6, false, &mut |c| sent.push(c)), Ok(Toggle::Requested));
    let Some(Command::Opening(request)) = sent.pop() else { panic!("asks for the opening words") };
    assert_eq!((request.generation, request.page), (1, 6));
    assert!(state.receive_opening(request, Ok(opening("/p[9]")), 1, "Chapter 2".into()).is_none());
    let added = state.collection.records.last().unwrap();
    assert_eq!(added.kind, Kind::Bookmark);
    assert_eq!((added.quotation.as_str(), added.chapter.as_str()), ("It was a bright cold", "Chapter 2"));
    assert_eq!(added.range.start.0, "/p[9]");
    assert!(state.pending && state.bookmarked(6));
    assert_eq!(state.ordered(), vec![0, 2, 1], "the page start comes before a highlight on that page");
    // Bookmark saves are quiet: the mark is the confirmation. A failure
    // still says so, and a highlight's save still says "Saved".
    for running in [true, false] {
        assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut |c| sent.push(c)), None);
        assert_eq!(state.pending, running, "two saves were under way");
    }
    assert_eq!(state.toggle_with(1, 6, false, &mut |c| sent.push(c)), Ok(Toggle::Removed));
    let failed = state.apply(worker::Reply::Saved(Err("disk full".into())), 1, &mut |c| sent.push(c));
    assert!(failed.unwrap().contains("disk full"));
    state.save();
    assert_eq!(
        state.apply(worker::Reply::Saved(Ok(())), 1, &mut |c| sent.push(c)).as_deref(),
        Some("Saved after retry")
    );
    state.save();
    assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut |c| sent.push(c)).as_deref(), Some("Saved"));
    assert_eq!(state.highlight(1), Some(1));
}
#[test]
fn a_second_quick_tap_takes_the_bookmark_away_again() {
    let mut state = with_bookmarks();
    let mut sent = vec![];
    let mut tap = |state: &mut State, page| state.toggle_with(1, page, false, &mut |c| sent.push(c));
    // Before the page's opening words are there: nothing is added or saved.
    assert_eq!(tap(&mut state, 3), Ok(Toggle::Requested));
    let (request, _) = state.bookmark_request.unwrap();
    let other = tap(&mut state, 5);
    assert_eq!(other, Err("Bookmarks aren’t ready yet. Try again in a moment.".into()), "one request at a time");
    assert_eq!(tap(&mut state, 3), Ok(Toggle::Removed));
    assert!(state.receive_opening(request, Ok(opening("/p[3]")), 1, String::new()).is_none());
    assert!(!state.bookmarked(3) && !state.pending);
    // While the bookmark is being saved: the save of the removal follows.
    assert_eq!(tap(&mut state, 3), Ok(Toggle::Requested));
    let (request, _) = state.bookmark_request.unwrap();
    assert!(state.receive_opening(request, Ok(opening("/p[3]")), 1, String::new()).is_none());
    assert!(state.bookmarked(3) && state.pending);
    assert_eq!(tap(&mut state, 3), Ok(Toggle::Removed));
    assert!(!state.bookmarked(3) && state.unread_saves.len() == 2);
    for _ in 0..2 {
        assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut |_| ()), None);
    }
    assert!(!state.pending && state.collection.records.len() == 5);
}
#[test]
fn removing_an_entry_says_so_and_not_that_it_is_saved() {
    let mut state = with_bookmarks();
    // A highlight, then a bookmark, with a note saved after them.
    for index in [2, 1] {
        assert!(state.remove_with(index, 1, &mut |_| ()));
    }
    state.save();
    for said in ["Removed", "Removed", "Saved"] {
        assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut |_| ()).as_deref(), Some(said));
    }
}
#[test]
fn an_import_of_nothing_says_that_there_are_no_notes() {
    let mut state = State { ready: true, ..Default::default() };
    state.start_import("/book.sdr/metadata.epub.lua".into());
    state.apply(worker::Reply::Preview(state.import_id, Ok(None)), 1, &mut |_| ());
    assert!(!state.importing && state.nothing_to_import && state.import_error.is_none());
    state.start_import("/other.lua".into());
    assert!(!state.nothing_to_import, "another file is looked at");
}
#[test]
fn stale_or_failed_opening_replies_add_nothing() {
    let mut state = with_bookmarks();
    let mut sent = vec![];
    let ask = |state: &mut State, page| {
        let mut sent = vec![];
        assert_eq!(state.toggle_with(1, page, false, &mut |c| sent.push(c)), Ok(Toggle::Requested));
        match sent.pop() {
            Some(Command::Opening(r)) => r,
            _ => panic!("asks for the opening words"),
        }
    };
    let count = state.collection.records.len();
    // A newer layout.
    let request = ask(&mut state, 3);
    assert!(state.receive_opening(request, Ok(opening("/p")), 2, String::new()).is_none());
    // A different request.
    let request = ask(&mut state, 3);
    let other = OpeningRequest { id: request.id + 1, ..request };
    assert!(state.receive_opening(other, Ok(opening("/p")), 1, String::new()).is_none());
    assert!(state.bookmark_request.is_some(), "still waiting for its own reply");
    // A resolution started meanwhile (a relayout or another change).
    state.resolve_with(1, &mut |c| sent.push(c));
    assert!(matches!(sent.pop(), Some(Command::Resolve { fingerprint, .. }) if fingerprint.is_empty()));
    assert!(state.bookmark_request.is_none() && state.bookmarks_on(6).is_empty());
    assert!(state.receive_opening(request, Ok(opening("/p")), 1, String::new()).is_none());
    state.receive(Reply::Resolved {
        generation: 1,
        revision: state.revision,
        entries: (0..count).map(|index| Resolved { index, page: Some(1), last: 1, offset: None }).collect(),
        openings: vec![],
        preview: false,
        painted: 0,
    });
    // The engine couldn't read the page.
    let request = ask(&mut state, 3);
    let message = state.receive_opening(request, Err("no page".into()), 1, String::new());
    assert!(message.unwrap().contains("no page"));
    assert_eq!(state.collection.records.len(), count);
    assert!(!state.pending && state.can_toggle());
    // Not ready: before loading, and while resolving.
    let nr = L10n::default().t("bookmark-not-ready");
    assert_eq!(State::default().toggle_with(1, 3, false, &mut |c| sent.push(c)), Err(nr.clone()));
    state.resolving = true;
    assert_eq!(state.toggle_with(1, 3, false, &mut |c| sent.push(c)), Err(nr));
    assert!(sent.is_empty());
}
fn entry(id: &str, note: Option<&str>) -> Annotation {
    Annotation {
        version: 1,
        kind: crate::annotations::Kind::Highlight,
        style: Default::default(),
        color: Default::default(),
        id: id.into(),
        book: "book".into(),
        fingerprint: "content".into(),
        range: crate::document::TextRange {
            start: crate::document::Position("/a".into()),
            end: crate::document::Position("/b".into()),
        },
        quotation: format!("Quote {id}"),
        created: "2026-11-15".into(),
        chapter: "Chapter".into(),
        note: note.map(Into::into),
        provenance: Some(crate::annotations::Provenance { source: "s".into(), entry: id.into() }),
    }
}
fn ready(ids: &[&str]) -> State {
    let mut state = State { ready: true, ..Default::default() };
    for id in ids {
        state.collection.add(entry(id, None));
    }
    state
}
#[test]
fn imported_bookmarks_take_their_opening_words_and_unresolved_ones_are_left_out() {
    let mut state = ready(&["saved"]);
    let mut sent = vec![];
    state.start_import("/metadata.epub.lua".into());
    let id = state.import_id;
    let mut records = vec![entry("highlight", None), entry("bookmark", None), entry("lost", None)];
    for a in &mut records[1..] {
        a.kind = Kind::Bookmark;
        a.range.end = crate::document::Position(String::new());
        a.quotation.clear();
    }
    let preview = Preview { records, duplicates: 4, unsupported: 1, ..Default::default() };
    state.apply(worker::Reply::Preview(id, Ok(Some(preview))), 1, &mut |c| sent.push(c));
    assert!(matches!(sent.pop(), Some(Command::Resolve { preview: true, .. })));
    let found = [(0, None), (1, Some(7)), (2, None)];
    assert!(
        state.receive(Reply::Resolved {
            generation: 1,
            revision: id,
            entries: found
                .into_iter()
                .map(|(index, page)| Resolved { index, page, last: page.unwrap_or(0), offset: None })
                .collect(),
            openings: vec![(1, opening("/body/p[3]"))],
            preview: true,
            painted: 0,
        })
    );
    let counts = state.preview_counts();
    let expected = ImportCounts {
        highlights: 1,
        unresolved_highlights: 1,
        bookmarks: 1,
        unresolved_bookmarks: 1,
        duplicates: 4,
        unsupported: 1,
    };
    assert_eq!(counts, expected);
    let l10n = L10n::default();
    let summary = import_summary(&counts, l10n);
    assert!(summary.starts_with("New: 1 highlight, 1 bookmark · Already imported: 4 · Unresolved: 2 · Unsupported: 1"));
    assert!(summary.contains("imported without a page") && summary.contains("are left out"));
    assert!(!import_summary(&ImportCounts { bookmarks: 1, ..Default::default() }, l10n).contains("left out"));
    state.confirm_with(1, &mut |c| sent.push(c));
    let ids: Vec<_> = state.collection.records.iter().map(|a| a.id.as_str()).collect();
    assert_eq!(ids, ["saved", "highlight", "bookmark"], "the unresolved highlight stays; the bookmark doesn't");
    let b = &state.collection.records[2];
    assert_eq!(b.quotation, "It was a bright cold");
    assert_eq!(b.range, opening("/body/p[3]").range);
    assert!(!state.collection.manifest.sources.contains("lost"), "a later import can try it again");
    assert!(state.pending);
    assert!(matches!(sent.pop(), Some(Command::Resolve { preview: false, .. })));
}
#[test]
fn bulk_imported_bookmarks_are_placed_on_open_and_lost_ones_removed() {
    let mut state = ready(&["h", "placed", "lost", "own"]);
    for (i, a) in state.collection.records.iter_mut().enumerate().skip(1) {
        a.kind = Kind::Bookmark;
        a.range.end = crate::document::Position(String::new());
        a.quotation.clear();
        if i < 3 {
            a.fingerprint.clear();
        }
    }
    let mut sent = vec![];
    state.resolve_with(1, &mut |c| sent.push(c));
    let found = [(0, Some(2)), (1, Some(5)), (2, None), (3, None)];
    assert!(
        state.receive(Reply::Resolved {
            generation: 1,
            revision: state.revision,
            entries: found
                .into_iter()
                .map(|(index, page)| Resolved { index, page, last: page.unwrap_or(0), offset: None })
                .collect(),
            openings: vec![(1, opening("/body/p[3]"))],
            preview: false,
            painted: 0,
        })
    );
    let records = &state.collection.records;
    assert_eq!(records.len(), 3, "the lost import is removed; Verso's own unresolved bookmark stays");
    let placed = &records[1];
    assert_ne!(placed.id, "placed", "a new record");
    assert_eq!(
        (placed.range.clone(), placed.quotation.as_str()),
        (opening("/body/p[3]").range, "It was a bright cold")
    );
    assert_eq!(records[2].id, "own");
    assert!(state.collection.manifest.sources.contains("lost"), "not imported again");
    assert_eq!(state.pages(), [Some(2), Some(5), None]);
    assert!(state.pending && state.unread_saves.back() == Some(&None), "saved without a message");
    assert_eq!(state.removed, [2], "for the open Notes view to remap");
}
#[test]
fn a_new_note_saves_with_its_highlight_and_waits_while_a_save_runs() {
    let mut state = ready(&[]);
    let mut a = entry("new", None);
    a.note = crate::annotations::clean_note("  a thought ");
    assert!(state.add(a.clone()).is_ok());
    assert!(state.pending, "one save carries the highlight and its note");
    assert_eq!(state.collection.records[0].note.as_deref(), Some("a thought"));
    let nr = not_ready(L10n::default());
    assert_eq!(state.add(entry("other", None)), Err(nr.clone()), "nothing is added while saving");
    assert_eq!(state.set_note(0, Some("x".into())), Err(nr.clone()));
    assert_eq!(state.collection.records.len(), 1);
    let mut send = |_: Command| {};
    assert_eq!(state.apply(worker::Reply::Saved(Ok(())), 1, &mut send).as_deref(), Some("Saved"));
    let mut loading = State::default();
    assert_eq!(loading.add(entry("early", None)), Err(nr));
    assert!(loading.collection.records.is_empty());
}
#[test]
fn editing_a_note_replaces_the_record_in_place_and_deleting_keeps_the_highlight() {
    let mut state = ready(&["first", "second", "third"]);
    assert_eq!(state.set_note(1, Some("Fresh".into())), Ok(true));
    assert!(state.pending);
    let edited = state.collection.records[1].clone();
    assert_ne!(edited.id, "second", "record files are immutable: an edit is a new record");
    assert_eq!(edited.note.as_deref(), Some("Fresh"));
    assert_eq!((edited.quotation.as_str(), edited.created.as_str()), ("Quote second", "2026-11-15"));
    assert_eq!(state.collection.manifest.records, ["first", edited.id.as_str(), "third"]);
    assert!(state.collection.manifest.sources.contains("second"), "imports stay suppressed");
    state.pending = false;
    assert_eq!(state.set_note(1, Some("Fresh".into())), Ok(false), "unchanged text saves nothing");
    assert!(!state.pending);
    assert_eq!(state.set_note(1, None), Ok(true));
    assert!(state.collection.records[1].note.is_none());
    assert_eq!(state.collection.records.len(), 3, "deleting a note keeps the highlight");
    state.pending = false;
    assert!(state.set_note(9, None).is_err());
}
#[test]
fn a_failed_save_keeps_the_note_in_memory_and_exports_never_touch_save_errors() {
    let mut state = ready(&["first"]);
    let mut send = |_: Command| {};
    state.set_note(0, Some("Kept".into())).unwrap();
    let message = state.apply(worker::Reply::Saved(Err("disk full".into())), 1, &mut send);
    assert!(message.unwrap().starts_with("Couldn’t save"));
    assert_eq!(state.collection.records[0].note.as_deref(), Some("Kept"), "visible until a retry");
    assert!(
        state.export("Title".into(), "Author".into(), 412, &PageMap::default()),
        "the in-memory collection exports"
    );
    assert!(state.exporting && !state.can_export());
    assert!(!state.export("Title".into(), "Author".into(), 412, &PageMap::default()), "one export at a time");
    let message = state.apply(worker::Reply::Exported(Err("read-only".into())), 1, &mut send);
    assert!(message.is_none(), "the status line reports exports");
    assert!(matches!(&state.export_result, Some(Err(e)) if e == "read-only"));
    assert!(!state.exporting);
    assert_eq!(state.save_error.as_deref(), Some("disk full"), "an export never clears a save error");
    state.export("Title".into(), "Author".into(), 412, &PageMap::default());
    let path = PathBuf::from("/mnt/us/verso/data/exports/Title (book).md");
    let message = state.apply(worker::Reply::Exported(Ok(path.clone())), 1, &mut send);
    assert!(message.is_none());
    assert!(matches!(&state.export_result, Some(Ok(p)) if *p == path));
    assert_eq!(state.save_error.as_deref(), Some("disk full"));
    assert!(!ready(&[]).can_export(), "nothing to export");
    assert!(!State::default().can_export(), "not loaded yet");
}
#[test]
fn restyling_a_highlight_swaps_its_record_quietly_and_resolves_again() {
    let mut state = ready(&["first", "second"]);
    let mut sent = vec![];
    assert_eq!(state.set_style_with(1, Style::Underline, Color::Blue, 1, &mut |c| sent.push(c)), Ok(true));
    let restyled = state.collection.records[1].clone();
    assert_ne!(restyled.id, "second", "record files are immutable");
    assert_eq!(
        (restyled.style, restyled.color, restyled.quotation.as_str()),
        (Style::Underline, Color::Blue, "Quote second")
    );
    assert_eq!(state.collection.manifest.records, ["first", restyled.id.as_str()]);
    assert!(state.pending && state.unread_saves.back() == Some(&None), "saved without a message");
    assert!(matches!(sent.pop(), Some(Command::Resolve { preview: false, .. })), "pages paint it again");
    assert_eq!(
        state.set_style_with(0, Style::Strikethrough, Color::Yellow, 1, &mut |c| sent.push(c)),
        Err(not_ready(L10n::default()))
    );
    state.pending = false;
    assert_eq!(state.set_style_with(1, Style::Underline, Color::Blue, 1, &mut |c| sent.push(c)), Ok(false));
    state.collection.records[0].kind = Kind::Bookmark;
    assert!(state.set_style_with(0, Style::Underline, Color::Blue, 1, &mut |c| sent.push(c)).is_err());
    assert!(sent.is_empty() && !state.pending);
}
#[test]
fn editing_a_highlight_range_keeps_metadata_and_skips_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let store = crate::store::Store::at(dir.path().to_path_buf());
    let mut book = crate::library::selection_tests::book(1);
    book.fingerprint = "book-fp".into();
    let mut state = ready(&["first", "second"]);
    state.service = Some(worker::Worker::new(store, book, crate::platform::Waker::new(|| {}), Default::default()));
    let before = Annotation {
        style: Style::Underline,
        color: Color::Blue,
        note: Some("keep me".into()),
        created: "2026-11-15 10:00:00 UTC".into(),
        ..state.collection.records[1].clone()
    };
    state.collection.records[1] = before.clone();

    let mut sent = vec![];
    let unchanged = before.range.clone();
    assert_eq!(
        state.set_range_with(1, unchanged, "ignored".into(), "Ch 2".into(), 1, &mut |c| sent.push(c)),
        Ok(false)
    );
    assert!(sent.is_empty() && !state.pending);
    assert_eq!(state.collection.records[1].id, before.id);

    let grown = crate::document::TextRange {
        start: crate::document::Position("/a".into()),
        end: crate::document::Position("/c".into()),
    };
    assert_eq!(
        state.set_range_with(1, grown.clone(), "Longer quote".into(), "Chapter 2".into(), 1, &mut |c| sent.push(c)),
        Ok(true)
    );
    let edited = &state.collection.records[1];
    assert_ne!(edited.id, before.id, "record files are immutable");
    assert_eq!(edited.range, grown);
    assert_eq!(edited.quotation, "Longer quote");
    assert_eq!(edited.chapter, "Chapter 2");
    assert_eq!(edited.fingerprint, "book-fp");
    assert_eq!(edited.note, before.note);
    assert_eq!((edited.style, edited.color), (before.style, before.color));
    assert_eq!(edited.created, before.created);
    assert_eq!(
        edited.provenance.as_ref().map(|p| (&p.source, &p.entry)),
        before.provenance.as_ref().map(|p| (&p.source, &p.entry))
    );
    assert_eq!(state.collection.manifest.records, ["first", edited.id.as_str()]);
    assert!(state.pending && state.unread_saves.back() == Some(&Some("notes-saved")));
    assert!(matches!(sent.pop(), Some(Command::Resolve { preview: false, .. })));
    assert_eq!(
        state.set_range_with(1, grown.clone(), "q".into(), "c".into(), 1, &mut |c| sent.push(c)),
        Ok(false),
        "an unchanged range ends quietly while a save is in flight"
    );
    assert_eq!(
        state.set_range_with(0, grown.clone(), "q".into(), "c".into(), 1, &mut |c| sent.push(c)),
        Err(not_ready(L10n::default()))
    );
    state.pending = false;
    state.collection.records[0].kind = Kind::Bookmark;
    assert!(state.set_range_with(0, grown, "q".into(), "c".into(), 1, &mut |c| sent.push(c)).is_err());
    assert!(sent.is_empty() && !state.pending);
}
#[test]
fn removing_a_bookmark_from_the_list_keeps_the_resolution_and_a_highlight_starts_one() {
    let mut state = with_bookmarks();
    let mut sent = vec![];
    let revision = state.revision;
    assert!(state.remove_with(1, 1, &mut |c| sent.push(c)));
    assert!(sent.is_empty() && state.pending && state.revision == revision, "no new resolution");
    assert_eq!(state.collection.manifest.records, ["h0", "h1", "b1", "b2"]);
    assert_eq!(state.ordered(), vec![0, 2, 3, 1]);
    assert_eq!(state.pages(), vec![Some(2), Some(6), Some(6), Some(6)]);
    state.pending = false;
    assert!(state.remove_with(0, 1, &mut |c| sent.push(c)));
    assert!(matches!(sent.pop(), Some(Command::Resolve { .. })), "a highlight is painted: resolve again");
    assert!(state.pages().iter().all(Option::is_none), "pages are unknown while locating");
    assert!(!state.can_export(), "an export would lose them");
    // While locating, a bookmark's removal resolves again too: the
    // running batch's indices no longer match.
    state.pending = false;
    assert!(state.remove_with(1, 1, &mut |c| sent.push(c)));
    assert!(matches!(sent.pop(), Some(Command::Resolve { .. })));
    assert!(!state.remove_with(9, 1, &mut |c| sent.push(c)));
}
