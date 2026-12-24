//! Amazon's files of reading places, made here, and the places in the
//! generated books.
use super::*;
use std::time::UNIX_EPOCH;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}
fn text(s: &str) -> Vec<u8> {
    [&[0][..], &(s.len() as u16).to_be_bytes(), s.as_bytes()].concat()
}
fn object(name: &str, values: &[Vec<u8>]) -> Vec<u8> {
    [vec![0xFE], text(name), values.concat(), vec![0xFF]].concat()
}
/// One of Amazon's files with `raw` as its last place, and another as its
/// furthest.
pub fn file(raw: &str) -> Vec<u8> {
    let tagged = |s: &str| [vec![3], text(s)].concat();
    let long = |n: i64| [vec![2], n.to_be_bytes().to_vec()].concat();
    let objects = [
        object("timer.model", &[long(0), [vec![4], 0.25f64.to_be_bytes().to_vec()].concat(), vec![0, 1]]),
        object("fpr", &[tagged("999999"), long(-1), vec![3, 1]]),
        object("page.history.store", &[vec![1, 0, 0, 0, 1], object("record", &[tagged("7"), long(5)])]),
        object("lpr", &[vec![7, 2], tagged(raw), long(1_766_000_000_000)]),
    ];
    [SIGNATURE.to_vec(), long(1), vec![1, 0, 0, 0, 4], objects.concat()].concat()
}
fn save(path: &Path, bytes: &[u8], modified: u64) -> Result<()> {
    std::fs::write(path, bytes)?;
    let file = std::fs::File::options().write(true).open(path)?;
    Ok(file.set_modified(UNIX_EPOCH + Duration::from_secs(modified))?)
}
/// `book` from the fixtures in a folder of its own, with a file of Amazon's
/// saved at `modified`.
pub fn read_there(book: &str, ending: &str, raw: &str, modified: u64) -> Result<(tempfile::TempDir, PathBuf)> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join(book);
    std::fs::copy(fixture(book), &path)?;
    let sidecar = path.with_extension("sdr");
    std::fs::create_dir(&sidecar)?;
    save(&sidecar.join(format!("Book1234{ending}")), &file(raw), modified)?;
    Ok((dir, path))
}
fn look(path: &Path, state: &BookState) -> Result<Option<Saved>> {
    check(path, state, &|_| Ok(()), &|| false)
}
fn found(path: &Path) -> Result<Option<Saved>> {
    look(path, &BookState::default())
}

#[test]
fn the_last_place_is_read_and_a_damaged_file_is_refused() -> Result<()> {
    let whole = file("AQAAAA:12");
    assert_eq!(last_place(&whole)?.as_deref(), Some("AQAAAA:12"));
    let empty = [SIGNATURE, &[2, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0]].concat();
    assert_eq!(last_place(&empty)?, None);
    for end in 0..whole.len() {
        assert!(!matches!(last_place(&whole[..end]), Ok(Some(_))), "cut at {end}");
    }
    let mut deep = SIGNATURE.to_vec();
    deep.extend([2, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 1]);
    deep.extend([0xFE, 0, 0, 0].repeat(10_000));
    assert!(last_place(&deep).is_err(), "endless nesting");
    Ok(())
}

#[test]
fn only_a_newer_and_different_place_is_looked_up() -> Result<()> {
    const RAW: &str = "5000:5000:83:RA==";
    let (_dir, path) = read_there("harbour.mobi", ".mbs", RAW, 100)?;
    let saved = found(&path)?.expect("never opened in Verso");
    assert_eq!((saved.modified, saved.raw.0.as_str()), (100, RAW));
    let state = |last_opened, seen: Option<(u64, &str)>| BookState {
        last_opened,
        amazon_seen: seen.map(|(modified, raw)| Seen { modified, position: Position(raw.into()) }),
        ..Default::default()
    };
    for (what, state, offered) in [
        ("read in Verso since", state(100, None), false),
        ("before", state(99, None), true),
        ("dealt with", state(50, Some((100, "x"))), false),
        ("opened there again on the same page", state(50, Some((60, RAW))), false),
        ("read on there", state(50, Some((60, "4000:4000:83:RA=="))), true),
    ] {
        assert_eq!(look(&path, &state)?.is_some(), offered, "{what}");
    }
    // Nothing of Amazon's, a form that isn't known, and a book of another kind.
    assert_eq!(found(&fixture("harbour.mobi"))?, None);
    let (_dir, odd) = read_there("harbour.mobi", ".mbs", "somewhere", 100)?;
    assert_eq!(found(&odd)?, None);
    assert!(!applies(Path::new("Book.epub")) && applies(Path::new("Book.KFX")));
    // The newest of several files counts; another kind's isn't looked at.
    let sidecar = path.with_extension("sdr");
    save(&sidecar.join("Book9.mbs"), &file("6000"), 200)?;
    save(&sidecar.join("Book9.yjf"), &file("1:1"), 300)?;
    assert_eq!(found(&path)?.map(|saved| saved.raw.0).as_deref(), Some("6000"));
    std::fs::write(sidecar.join("Book9.mbs"), b"damaged")?;
    assert!(found(&path).is_err());
    Ok(())
}

#[test]
fn a_picture_book_opens_at_the_page() -> Result<()> {
    for (name, ending) in [("manga.mobi", ".mbs"), ("manga-kf8.mobi", ".azw3f")] {
        let place = |raw: usize| -> Result<Found> {
            let (_dir, path) = read_there(name, ending, &raw.to_string(), 100)?;
            Ok(found(&path)?.expect("a newer place").found)
        };
        let marks = mobi::picture_places(&fixture(name))?;
        let pages = mobi::album(&fixture(name))?.unwrap().pages.len();
        assert_eq!(marks.len(), pages, "{name}");
        for (page, &mark) in marks.iter().enumerate() {
            assert_eq!(place(mark)?.place, Place::Page(page), "{name}");
        }
        assert_eq!(place(0)?.place, Place::Page(0), "{name}: the start");
        assert_eq!(place(99_999_999)?, Found { place: Place::Page(pages - 1), percent: 1.0 }, "{name}: past the end");
    }
    Ok(())
}

#[test]
fn kfx_places_are_an_element_and_a_character() -> Result<()> {
    let place = |element, offset| -> Result<_> {
        let (_dir, path) = read_there("lantern.kfx", ".yjf", &kfx::raw_place(element, offset, 10), 100)?;
        match found(&path)?.expect("a newer place").found.place {
            Place::Text(place) => Ok(Some(place)),
            _ => Ok(None),
        }
    };
    let (start, later) = (place(1007, 0)?.unwrap(), place(1007, 5)?.unwrap());
    assert!(later.before > start.before && later.before <= start.before + 5, "{start:?} {later:?}");
    let skipped = (later.before - start.before) as usize;
    assert!(later.text.starts_with(&start.text.chars().skip(skipped).collect::<String>()), "{start:?} {later:?}");
    assert_eq!(place(77_777, 0)?, None, "no such element: the percentage");
    Ok(())
}

/// A file with both formats: `old`, then `new` marked as KF8. The older one's
/// header names where the newer starts, in place of its cover.
fn both(old: &str, new: &str) -> Result<Vec<u8>> {
    let records = |name| -> Result<Vec<Vec<u8>>> {
        let bytes = std::fs::read(fixture(name))?;
        let count = usize::from(u16::from_be_bytes([bytes[76], bytes[77]]));
        let start = |i: usize| u32::from_be_bytes(bytes[78 + 8 * i..][..4].try_into().unwrap()) as usize;
        let end = |i| if i + 1 < count { start(i + 1) } else { bytes.len() };
        Ok((0..count).map(|i| bytes[start(i)..end(i)].to_vec()).collect())
    };
    let (mut first, mut second) = (records(old)?, records(new)?);
    let cover = [201u32.to_be_bytes(), 12u32.to_be_bytes()].concat();
    let at = first[0].windows(8).position(|w| w == cover).context("no cover entry")?;
    first.push(b"BOUNDARY".to_vec());
    let start = first.len() as u32;
    first[0][at..at + 4].copy_from_slice(&121u32.to_be_bytes());
    first[0][at + 8..at + 12].copy_from_slice(&start.to_be_bytes());
    second[0][36..40].copy_from_slice(&8u32.to_be_bytes());
    first.append(&mut second);
    let mut file = std::fs::read(fixture(old))?[..76].to_vec();
    file.extend((first.len() as u16).to_be_bytes());
    let mut offset = 78 + 8 * first.len();
    for record in &first {
        file.extend((offset as u32).to_be_bytes());
        file.extend([0; 4]);
        offset += record.len();
    }
    file.extend(first.concat());
    Ok(file)
}

/// Verso opens the older half and Amazon's reader the newer, each with its
/// own text.
#[test]
fn a_place_in_the_other_half_of_a_file_is_found() -> Result<()> {
    let place = |bytes: &[u8], ending, raw: usize| -> Result<Place> {
        let (_dir, path) = read_there("harbour.mobi", ending, &raw.to_string(), 100)?;
        std::fs::write(&path, bytes)?;
        Ok(found(&path)?.expect("a newer place").found.place)
    };
    let manga = both("manga.mobi", "manga-kf8.mobi")?;
    for (page, &mark) in mobi::picture_places(&fixture("manga-kf8.mobi"))?.iter().enumerate() {
        assert_eq!(place(&manga, ".azw3f", mark)?, Place::Page(page));
    }
    for (page, &mark) in mobi::picture_places(&fixture("manga.mobi"))?.iter().enumerate() {
        assert_eq!(place(&manga, ".mbs", mark)?, Place::Page(page));
    }
    let book = both("harbour.mobi", "old.prc")?;
    let starts = |place, words: &str| matches!(place, Place::Text(TextPlace { text, .. }) if text.starts_with(words));
    assert!(starts(place(&book, ".azw3f", 0)?, "LePort1.Levieux"));
    assert!(starts(place(&book, ".mbs", 0)?, "AHarbourTale"));
    Ok(())
}

#[test]
fn another_last_place_changes_nothing_else() -> Result<()> {
    let old = file("4205");
    for raw in ["7", "71315", &kfx::raw_place(1007, 5, 12_345)] {
        let new = with_place(&old, raw, 1_700_000_000)?;
        assert_eq!(last_place(&new)?.as_deref(), Some(raw));
        // Back again, it's the same file but for the time.
        assert_eq!(with_place(&new, "4205", 1_766_000_000)?, old);
        assert!(new.windows(6).any(|w| w == b"999999"), "the furthest place stays");
    }
    for end in 0..old.len() {
        assert!(with_place(&old[..end], "7", 5).is_err(), "cut at {end}");
    }
    assert!(with_place(&old, "", 5).is_err());
    Ok(())
}

fn leaving(book: &Path, store: &Store, last_opened: u64) -> Leaving {
    Leaving {
        book: book.to_owned(),
        id: "book".into(),
        store: store.clone(),
        last_opened,
        position: Position::default(),
        page: 0,
    }
}
fn store() -> Result<(tempfile::TempDir, Store)> {
    let dir = tempfile::tempdir()?;
    let store = Store::at(dir.path().to_owned());
    store.save_book("book", &BookState::default())?;
    Ok((dir, store))
}
fn sidecar(book: &Path) -> Result<Vec<u8>> {
    let path = std::fs::read_dir(book.with_extension("sdr"))?.next().context("no file")??.path();
    Ok(std::fs::read(path)?)
}

/// Every place read from the book comes back as the same words when Verso
/// writes it.
#[test]
fn places_written_are_the_places_read() -> Result<()> {
    let (_store_dir, store) = store()?;
    let there_and_back = |book: &str, ending: &str, raw: &str| -> Result<bool> {
        let (_dir, path) = read_there(book, ending, raw, 100)?;
        let Some(saved) = found(&path)? else { return Ok(false) };
        let here = match &saved.found.place {
            Place::Page(page) => Here::Page(*page),
            Place::Text(place) => Here::Text { text: place.text.clone(), percent: saved.found.percent },
            Place::Unknown => return Ok(false),
        };
        // As if it were left there with another place in the file.
        let first = if ending == ".yjf" { kfx::raw_place(1001, 0, 0) } else { "1".into() };
        let (_dir, path) = read_there(book, ending, &first, 100)?;
        let told = leaving(&path, &store, 200).tell(&here)?;
        assert!(matches!(told, Told::Written | Told::Same), "{book} {raw}: {told:?} {here:?}");
        let again = found(&path)?.expect("a place").found;
        match (&saved.found.place, &again.place) {
            (Place::Text(a), Place::Text(b)) => {
                assert_eq!(a.text, b.text, "{book} {raw}");
                assert_eq!(a.before, b.before, "{book} {raw}");
            }
            (a, b) => assert_eq!(a, b, "{book} {raw}"),
        }
        Ok(true)
    };
    let mut checked = [0; 3];
    for at in (0..30_000).step_by(499) {
        checked[0] += usize::from(there_and_back("lamplight.azw3", ".azw3f", &at.to_string())?);
    }
    for element in 1001..1110 {
        for offset in [0, 9] {
            checked[1] += usize::from(there_and_back("lantern.kfx", ".yjf", &kfx::raw_place(element, offset, 0))?);
        }
    }
    for mark in mobi::picture_places(&fixture("manga-kf8.mobi"))? {
        checked[2] += usize::from(there_and_back("manga-kf8.mobi", ".azw3f", &mark.to_string())?);
    }
    assert!(checked[0] > 20 && checked[1] > 50 && checked[2] >= 5, "{checked:?}");
    Ok(())
}

#[test]
fn the_place_is_written_only_over_one_dealt_with() -> Result<()> {
    let (_store_dir, store) = store()?;
    let here = Here::Page(3);
    let page = mobi::picture_places(&fixture("manga-kf8.mobi"))?[3].to_string();
    // Read there since, and not offered: left alone.
    let (_dir, path) = read_there("manga-kf8.mobi", ".azw3f", "1", 100)?;
    let before = sidecar(&path)?;
    assert_eq!(leaving(&path, &store, 50).tell(&here)?, Told::Unanswered);
    assert_eq!(sidecar(&path)?, before);
    // Answered, though Verso was opened before that: written.
    let seen = Seen { modified: 100, position: Position("1".into()) };
    store.save_amazon_seen("book", seen)?;
    assert_eq!(leaving(&path, &store, 50).tell(&here)?, Told::Written);
    assert_eq!(last_place(&sidecar(&path)?)?, Some(page.clone()));
    assert_eq!(leaving(&path, &store, 50).tell(&here)?, Told::Same);
    // Verso's own place isn't offered to it.
    let state = store.book("book");
    assert_eq!(state.amazon_seen.as_ref().map(|seen| seen.position.0.clone()), Some(page));
    assert_eq!(look(&path, &state)?, None);
    // No page of that number.
    assert_eq!(leaving(&path, &store, 50).tell(&Here::Page(999))?, Told::NotFound);
    // The older kind, a form not known, a damaged file, and none.
    let (_dir, old) = read_there("manga.mobi", ".mbs", "1", 100)?;
    assert_eq!(leaving(&old, &store, 200).tell(&here)?, Told::OtherKind);
    let (_dir, odd) = read_there("manga-kf8.mobi", ".azw3f", "1:1:4:AA==", 100)?;
    assert_eq!(leaving(&odd, &store, 200).tell(&here)?, Told::OtherKind);
    std::fs::write(odd.with_extension("sdr").join("Book1234.azw3f"), b"damaged")?;
    assert!(leaving(&odd, &store, 200).tell(&here).is_err());
    assert_eq!(sidecar(&odd)?, b"damaged");
    assert_eq!(leaving(&fixture("manga-kf8.mobi"), &store, 200).tell(&here)?, Told::NoFile);
    Ok(())
}

/// The page was turned, or the book closed, before the card came up.
#[test]
fn a_place_not_answered_waits_for_the_next_open() -> Result<()> {
    let (_store_dir, store) = store()?;
    let here = Here::Page(3);
    let (_dir, path) = read_there("manga-kf8.mobi", ".azw3f", "1", 100)?;
    let open = |id: &str| {
        let wait = |seen| store.save_amazon_waiting(id, seen);
        check(&path, &store.book(id), &wait, &|| false)
    };
    // A book new to Verso, and one it knows.
    for id in ["new", "book"] {
        let leaving = |last_opened| Leaving { id: id.into(), ..leaving(&path, &store, last_opened) };
        let mut saved = None;
        for last_opened in [50, 200, 300] {
            saved = open(id)?;
            assert!(saved.is_some(), "{id} {last_opened}");
            assert_eq!(leaving(last_opened).tell(&here)?, Told::Unanswered, "{id} {last_opened}");
            // Read in Verso since.
            store.save_book(id, &BookState { last_opened: 200, ..store.book(id) })?;
        }
        store.save_amazon_seen(id, saved.unwrap().seen())?;
        assert_eq!(open(id)?, None);
    }
    assert_eq!(leaving(&path, &store, 200).tell(&here)?, Told::Written);
    // A record that is gone isn't brought back, and the file stays.
    let (_dir, path) = read_there("manga-kf8.mobi", ".azw3f", "1", 100)?;
    let before = sidecar(&path)?;
    assert!(Leaving { id: "gone".into(), ..leaving(&path, &store, 200) }.tell(&here).is_err());
    assert_eq!(sidecar(&path)?, before);
    Ok(())
}

/// Amazon's reader gets the character's number in the book as well, from the
/// book's own table.
#[test]
fn a_kfx_place_has_its_count_from_the_book_s_table() -> Result<()> {
    // As scripts/gen-kfx-fixtures.py lays it out: the numbers of the elements
    // in order, each as long as its text.
    let path = fixture("lantern.kfx");
    let raw = kfx::raw(&path, "Thelampwascalledzephyrine.", 0.0, &|| false)?.context("a place")?;
    assert_eq!(raw, kfx::raw_place(1003, 3, 5));
    Ok(())
}

/// Verso opens the older half of a file with both, and Amazon's reader the
/// newer.
#[test]
fn a_place_is_written_for_the_other_half_of_a_file() -> Result<()> {
    let (_store_dir, store) = store()?;
    let (_dir, path) = read_there("harbour.mobi", ".azw3f", "1", 100)?;
    std::fs::write(&path, both("manga.mobi", "manga-kf8.mobi")?)?;
    assert_eq!(leaving(&path, &store, 200).tell(&Here::Page(2))?, Told::Written);
    let page = mobi::picture_places(&fixture("manga-kf8.mobi"))?[2];
    assert_eq!(last_place(&sidecar(&path)?)?, Some(page.to_string()));
    Ok(())
}

/// Amazon's place is the last page's start, so a finished book is never at
/// 100%. The percentages are from finished books on a Kindle.
#[test]
fn a_book_left_on_its_last_page_is_imported_as_finished() {
    let saved = |percent| Saved {
        found: Found { place: Place::Page(180), percent },
        raw: Position("92045".into()),
        modified: 100,
    };
    for (percent, finished) in [(0.9935, true), (0.9983, true), (0.9995, true), (0.914, false)] {
        let state = decide(&BookState::default(), &saved(percent)).expect("a new place");
        assert_eq!((state.finished, state.status_at), (finished, if finished { 100 } else { 0 }), "{percent}");
        // An earlier import took only the place: the next one marks the book.
        let earlier = BookState { finished: false, status_at: 0, ..state };
        assert_eq!(decide(&earlier, &saved(percent)).is_some_and(|s| s.finished), finished, "{percent}");
    }
}
