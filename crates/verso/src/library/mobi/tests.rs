//! MOBI metadata, covers and the refusals, on the generated fixtures and
//! headers changed from them.
use super::*;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

/// `harbour.mobi` with `bytes` written `at` in record 0.
fn changed(changes: &[(usize, &[u8])]) -> Vec<u8> {
    let mut book = std::fs::read(fixture("harbour.mobi")).unwrap();
    let head = be32(&book, PDB_HEADER).unwrap() as usize;
    for (at, bytes) in changes {
        book[head + at..][..bytes.len()].copy_from_slice(bytes);
    }
    book
}

#[test]
fn metadata_from_exth_and_from_the_bare_header() -> Result<()> {
    let m = read(&fixture("harbour.mobi"))?;
    assert_eq!(m.title, "A Harbour Tale & Other Boats", "EXTH's title over the header's, unescaped");
    assert_eq!(m.authors, "Mara Lindqvist, Zoë Márquez");
    assert_eq!(m.creators.len(), 2);
    assert_eq!((m.language.as_str(), m.identifier.as_str()), ("en-gb", "9780000000002"));
    assert_eq!(m.subjects, ["Travel", "Short stories"]);
    assert_eq!((m.synopsis, m.drm_protected, m.version), (Some(true), false, Metadata::VERSION));
    assert_eq!(synopsis(&fixture("harbour.mobi"))?.as_deref(), Some("<p>A harbour, a lamp and a blue notebook.</p>"));
    let cover = cover(&fixture("harbour.mobi"), &m.cover.context("cover")?, epub::IMAGE_LIMIT)?;
    let size = image::load_from_memory(&cover)?;
    assert_eq!((size.width(), size.height()), (60, 90));

    // No EXTH, no pictures, windows-1252.
    let old = read(&fixture("old.prc"))?;
    assert_eq!((old.title.as_str(), old.language.as_str()), ("Le Port endormi à l’aube", "fr"));
    assert_eq!((old.authors.as_str(), old.cover, old.synopsis), ("", None, Some(false)));
    Ok(())
}

/// The text comes out whole: characters cut by a record's end, the bytes
/// trailing each record (one entry over 127 bytes), back references.
#[test]
fn text_length_and_language_sample() -> Result<()> {
    let path = fixture("harbour.mobi");
    let mut mobi = Mobi::open(&path)?;
    let mut html = Vec::new();
    mobi.text(1, |bytes| {
        html.extend_from_slice(bytes);
        true
    })?;
    assert_eq!(html.len(), mobi.text_length());
    let html = String::from_utf8(html)?;
    assert!(html.ends_with("<p>It ends here.</p></body></html>"));
    assert_eq!(html.matches("before the café opened — quietly").count(), 120);

    // A record with nothing in it doesn't end the text.
    let dir = tempfile::tempdir()?;
    let holed = dir.path().join("book.mobi");
    let mut book = std::fs::read(&path)?;
    let third = PDB_HEADER + 2 * PDB_ENTRY;
    book.copy_within(third + PDB_ENTRY..third + PDB_ENTRY + 4, third);
    std::fs::write(&holed, book)?;
    let (whole, holed) = (read(&path)?.length, read(&holed)?.length);
    assert!(holed > whole / 2 && holed <= whole + 5000, "{holed} of {whole}");

    let mut counter = epub::TextCounter::default();
    html.bytes().for_each(|b| counter.feed(b));
    assert_eq!(u64::from(read(&path)?.length), counter.finish());
    for (name, code) in [("harbour.mobi", "en"), ("old.prc", "fr")] {
        assert_eq!(language::detect_book(&fixture(name))?.code, code);
        assert!(!sample(&fixture(name))?.contains(['<', '>']));
    }
    Ok(())
}

#[test]
fn books_crengine_cannot_open_are_refused_with_the_reason() -> Result<()> {
    for name in ["harbour.mobi", "old.prc"] {
        assert!(matches!(open(&fixture(name))?, Opened::Old { .. }));
    }
    let whole = changed(&[]);
    let first_text = be32(&whole, PDB_HEADER + PDB_ENTRY).unwrap() as usize;
    let mut scrambled = whole.clone();
    let mut noise = 1u32;
    for b in &mut scrambled[first_text..first_text + 1500] {
        noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12345);
        *b = (noise >> 16) as u8;
    }
    let max = &[0xFF; 4][..];
    // (what, bytes, message, whether it still lists with its title)
    let cases = [
        ("Mobipocket DRM", changed(&[(12, &[0, 2])]), epub::DRM_MESSAGE, true),
        ("KF8 with DRM", changed(&[(12, &[0, 2]), (36, &[0, 0, 0, 8])]), epub::DRM_MESSAGE, true),
        ("HUFF/CDIC", changed(&[(0, &HUFF_CDIC.to_be_bytes())]), HUFF_MESSAGE, true),
        ("a PICS file", changed(&[(24, &513u32.to_be_bytes())]), KIND_MESSAGE, true),
        ("compression 7", changed(&[(0, &[0, 7])]), DAMAGED_MESSAGE, false),
        ("no text", changed(&[(8, &[0, 0])]), DAMAGED_MESSAGE, false),
        ("more text than records", changed(&[(8, &[0xFF, 0xFF])]), DAMAGED_MESSAGE, false),
        ("a 4 GB title", changed(&[(88, max)]), DAMAGED_MESSAGE, false),
        ("4 billion EXTH entries", changed(&[(256, max)]), DAMAGED_MESSAGE, false),
        ("a 4 GB EXTH entry", changed(&[(264, max)]), DAMAGED_MESSAGE, false),
        ("a header longer than its record", changed(&[(20, &[0, 1, 0, 0])]), DAMAGED_MESSAGE, false),
        ("a 4 GB header", changed(&[(20, max)]), DAMAGED_MESSAGE, false),
        ("scrambled text", scrambled, DAMAGED_MESSAGE, false),
        ("half a download", whole[..whole.len() / 2].to_vec(), DAMAGED_MESSAGE, false),
        ("a cut record table", whole[..100].to_vec(), DAMAGED_MESSAGE, false),
        ("an empty file", Vec::new(), DAMAGED_MESSAGE, false),
        ("another kind of file", vec![b'x'; 500], KIND_MESSAGE, false),
    ];
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.mobi");
    for (what, bytes, message, listed) in cases {
        std::fs::write(&path, bytes)?;
        assert_eq!(open(&path).err().context(what)?.to_string(), message, "{what}");
        let metadata = read(&path);
        assert_eq!(metadata.is_ok(), listed, "{what}");
        if let Ok(m) = metadata {
            assert_eq!(m.title, "A Harbour Tale & Other Boats", "{what}");
            assert_eq!(m.drm_protected, message == epub::DRM_MESSAGE, "{what}");
            assert_eq!(m.length, 0, "{what}: its text isn't read");
        }
    }
    Ok(())
}

/// Page n of the picture fixtures is a flat grey of 20 * n.
fn greys(path: &Path, album: &Album) -> Vec<u8> {
    let bytes = std::fs::read(path).unwrap();
    let picture = |&(at, length): &(u64, u32)| image::load_from_memory(&bytes[at as usize..][..length as usize]);
    album.pages.iter().map(|page| picture(page).unwrap().to_luma8().get_pixel(0, 0).0[0]).collect()
}

#[test]
fn a_book_of_pictures_is_an_album_in_reading_order() -> Result<()> {
    let expected: Vec<u8> = (1..=10).map(|n| 20 * n).collect();
    // Pictures stored in another order than shown, and a contents index.
    let path = fixture("manga.mobi");
    let old = album(&path)?.context("an album")?;
    assert_eq!(greys(&path, &old), expected);
    assert_eq!(old.contents, [("Low Tide".to_owned(), 1, 0), ("High Tide".to_owned(), 1, 5)]);
    assert_eq!(old.direction, Some(PageProgression::Rtl));
    // KF8: a page in an SVG, each picture named twice, styles after the text.
    let path = fixture("manga-kf8.mobi");
    let kf8 = album(&path)?.context("an album")?;
    assert_eq!(greys(&path, &kf8), expected);
    assert_eq!(kf8.direction, Some(PageProgression::Rtl), "from its writing mode");

    for name in ["manga.mobi", "manga-kf8.mobi"] {
        let m = read(&fixture(name))?;
        assert_eq!(m.page_progression, Some(PageProgression::Rtl), "{name}");
        assert!(m.title.starts_with("The Paper Boat") && m.cover.is_some(), "{name}: {m:?}");
    }
    // Books to read, one with a picture.
    for name in ["harbour.mobi", "old.prc"] {
        assert_eq!(album(&fixture(name))?, None, "{name}");
        assert_eq!(read(&fixture(name))?.page_progression, None, "{name}");
    }
    Ok(())
}

#[test]
fn a_picture_on_two_pages_running_is_two_pages() -> Result<()> {
    // The third page names the second's picture.
    let mut book = std::fs::read(fixture("manga.mobi"))?;
    let at = book.windows(4).position(|w| w == b"008\x83").context("the third page")?;
    book[at + 2] = b'9';
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.mobi");
    std::fs::write(&path, book)?;
    let album = album(&path)?.context("an album")?;
    assert_eq!(greys(&path, &album), [20, 40, 40, 80, 100, 120, 140, 160, 180, 200]);
    Ok(())
}

#[test]
fn damaged_and_protected_picture_books_are_no_albums() -> Result<()> {
    let whole = std::fs::read(fixture("manga.mobi"))?;
    let head = be32(&whole, PDB_HEADER).unwrap() as usize;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.mobi");
    let with = |at: usize, bytes: &[u8]| {
        let mut book = whole.clone();
        book[head + at..][..bytes.len()].copy_from_slice(bytes);
        book
    };
    std::fs::write(&path, with(12, &[0, 2]))?;
    assert_eq!(album(&path)?, None, "protected");
    // A contents index that isn't there costs the contents, not the book.
    std::fs::write(&path, with(244, &[0, 0, 0xF0, 0]))?;
    let album = super::album(&path)?.context("an album")?;
    assert_eq!((album.pages.len(), album.contents.len()), (10, 0));
    // Never a panic, whatever is in the header.
    for at in (0..248).step_by(4) {
        for value in [0u32, 1, 0xFFFF, 0x7FFF_FFFF, u32::MAX] {
            std::fs::write(&path, with(at, &value.to_be_bytes()))?;
            let _ = super::album(&path);
        }
    }
    Ok(())
}
