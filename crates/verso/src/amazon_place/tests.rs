//! Amazon's files of reading places, made here, and the places in the
//! generated books.
use super::*;
use std::time::{Duration, UNIX_EPOCH};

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
fn found(path: &Path) -> Result<Option<Saved>> {
    check(path, &BookState::default(), &|| false)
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
        assert_eq!(check(&path, &state, &|| false)?.is_some(), offered, "{what}");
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
