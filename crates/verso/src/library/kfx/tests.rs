//! KFX metadata, translation and refusals, on the generated fixtures and
//! files changed from them.
use super::translate::{Translation, translate};
use super::*;
use crate::library::language;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}
fn translated(path: &Path) -> Result<Translation> {
    let mut opened = Opened::new(path)?;
    translate(&mut opened.book, "")
}

/// Changes the index entries of lantern.kfx: 24 bytes each, from byte 18 on,
/// with the piece's name, its kind, and where it is.
fn changed(change: impl Fn(&mut [u8], usize)) -> Vec<u8> {
    let mut bytes = std::fs::read(fixture("lantern.kfx")).unwrap();
    let count = Kfx::open(&fixture("lantern.kfx")).unwrap().pieces();
    for i in 0..count {
        change(&mut bytes[18..18 + 24 * count], 24 * i);
    }
    bytes
}
fn number(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
/// lantern.kfx without its pieces of `kind`.
fn without(kind: KfxSymbol) -> Vec<u8> {
    changed(|index, at| {
        if number(index, at + 4) == kind as u32 {
            index[at + 4..at + 8].copy_from_slice(&1u32.to_le_bytes());
        }
    })
}

#[test]
fn metadata_covers_and_samples_come_from_the_file_and_its_sdr_folder() -> Result<()> {
    let m = read(&fixture("lantern.kfx"))?;
    assert_eq!(m.title, "The Lantern Keeper & Other Lights");
    assert_eq!((m.authors.as_str(), m.creators.len()), ("Mara Lindqvist, Zoë Márquez", 2));
    assert_eq!((m.language.as_str(), m.identifier.as_str()), ("en-GB", "B00VERSO01"));
    assert_eq!((m.synopsis, m.drm_protected), (Some(true), false));
    assert!(m.length > 25_000, "{}", m.length);
    let description = synopsis(&fixture("lantern.kfx"))?;
    assert_eq!(description.as_deref(), Some("<p>A lamp, a ferry and a green notebook.</p>"));
    assert_eq!(language::detect_book(&fixture("lantern.kfx"))?.code, "en");

    // Each file of a split book has names of its own, or the main file's.
    let split = read(&fixture("split.kfx"))?;
    assert_eq!((split.title.as_str(), split.authors.as_str()), ("A Book in Three Files", "Mara Lindqvist"));
    let number = split.cover.expect("the cover is in another file");
    assert!(cover(&fixture("split.kfx"), &number, 1 << 20)?.starts_with(b"\x89PNG"));
    assert!(cover(&fixture("split.kfx"), &number, 10).is_err(), "over the limit");
    // The main file alone still opens, under its file name.
    let dir = tempfile::tempdir()?;
    let alone = dir.path().join("Alone.kfx");
    std::fs::copy(fixture("split.kfx"), &alone)?;
    assert_eq!(read(&alone)?.title, "Alone");
    let page = &translated(&alone)?.chapters[0];
    assert!(page.contains("[Picture]") && page.contains("Its picture comes from another file."), "{page}");
    // A formula shows as itself, its description, or a note that it's there.
    for (text, times) in [("<mn>7</mn>", 1), ("the square root of two", 1), ("[Formula]", 2), ("not MathML", 0)] {
        assert_eq!(page.matches(text).count(), times, "{text}: {page}");
    }
    assert_ne!(Opened::new(&alone)?.identity()?, Opened::new(&fixture("split.kfx"))?.identity()?);
    Ok(())
}

/// A big KFX is told apart by its index and its end, not by reading it whole.
#[test]
fn the_middle_of_a_big_book_is_not_read_to_identify_it() -> Result<()> {
    use std::os::unix::fs::FileExt;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("big.kfx");
    std::fs::copy(fixture("lantern.kfx"), &path)?;
    let file = std::fs::File::options().write(true).open(&path)?;
    const SIZE: u64 = 5 << 20;
    file.set_len(SIZE)?;
    let identity = || Opened::new(&path)?.identity();
    let first = identity()?;
    file.write_all_at(b"x", SIZE / 2)?;
    assert_eq!(identity()?, first);
    file.write_all_at(b"x", SIZE - 1)?;
    assert_ne!(identity()?, first);
    Ok(())
}

#[test]
fn every_way_a_book_holds_text_reaches_the_page() -> Result<()> {
    let book = translated(&fixture("lantern.kfx"))?;
    let [cover, one, two, left_over] = &book.chapters[..] else { panic!("{} chapters", book.chapters.len()) };
    // Markup without the line breaks and indents between tags.
    let flat = |page: &str| page.lines().map(str::trim).collect::<String>();
    let (one, two) = (flat(one), flat(two));
    assert!(cover.contains("src=\"p0\""));
    for (what, text) in [
        (
            "styles and links",
            "Déjà vu: the <span class=\"c4\">lamp</span><a href=\"c1#1003\" epub:type=\"noteref\">1</a>",
        ),
        ("a link to a later chapter", "<a href=\"c2#1004\">ending</a>"),
        ("a web link", "<a href=\"https://example.com/?a=1&amp;b=2\">web</a>"),
        ("a shared piece", "A shared line, kept apart from the story."),
        ("a story in a story", "A story inside the story."),
        ("text in an element", "Written straight <span id=\"1011\">into</span> the element."),
        ("a reading, and text like markup", "<span>灯台</span>(とうだい) stood &lt;alone&gt; &amp; lit."),
        ("a note", "<aside id=\"1003\" epub:type=\"footnote\">"),
    ] {
        assert!(one.contains(text), "{what}: {one}");
    }
    for (what, text) in [
        ("a picture", "<img id=\"1085\" src=\"p1\"/>"),
        ("a JPEG XR's PNG twin", "<img id=\"1086\" src=\"p3\"/>"),
        ("a JPEG XR alone", "[A map of the bay]"),
        ("a wide cell", "colspan=\"2\">Ships"),
        ("a tall cell", "rowspan=\"2\">Monday"),
        ("a list", "<li id=\"1103\">wicks"),
        ("a second page template", "It ends here."),
    ] {
        assert!(two.contains(text), "{what}: {two}");
    }
    assert!(left_over.contains("<p>This string has no place in any story.</p>"));
    assert!(
        book.chapters.iter().all(|page| !page.contains("line-height")),
        "KFX's default would override the reader's"
    );

    let toc: Vec<_> = book.toc.iter().map(|e| (e.label.as_str(), e.target.as_str(), e.children.len())).collect();
    assert_eq!(toc, [("The First Evening", "c1#1007", 0), ("The Lamp Room", "c2#1084", 1)]);
    assert_eq!(book.toc[1].children[0].label, "A Letter");
    Ok(())
}

#[test]
fn books_that_cannot_be_translated_whole_are_refused_with_the_reason() -> Result<()> {
    let whole = std::fs::read(fixture("lantern.kfx"))?;
    // The inner story becomes the story it's in.
    let endless = {
        let book = Kfx::open(&fixture("lantern.kfx"))?;
        let place = |name| book.place(KfxSymbol::Storyline, name);
        let (outer, inner) = (place("story-one"), place("story-inner"));
        changed(|index, at| {
            if at == 24 * inner {
                index.copy_within(24 * outer + 8..24 * outer + 24, at + 8);
            }
        })
    };
    // (what, bytes, message, whether it still lists)
    let cases = [
        ("protected", [&b"\xEADRMION\xEE"[..], &whole].concat(), epub::DRM_MESSAGE, true),
        ("fixed pages", std::fs::read(fixture("fixed.kfx"))?, FIXED_MESSAGE, true),
        ("no text", without(KfxSymbol::Content), INCOMPLETE_MESSAGE, true),
        ("no stories", without(KfxSymbol::Storyline), INCOMPLETE_MESSAGE, true),
        ("no shared pieces", without(KfxSymbol::Structure), INCOMPLETE_MESSAGE, true),
        ("no readings", without(KfxSymbol::RubyContent), INCOMPLETE_MESSAGE, true),
        ("no sections", without(KfxSymbol::Section), INCOMPLETE_MESSAGE, true),
        ("a story in itself", endless, DAMAGED_MESSAGE, true),
        ("no reading order", without(KfxSymbol::DocumentData), DAMAGED_MESSAGE, false),
        ("half a download", whole[..whole.len() / 2].to_vec(), DAMAGED_MESSAGE, false),
        ("a cut index", whole[..100].to_vec(), DAMAGED_MESSAGE, false),
        ("only the magic", b"CONT".to_vec(), DAMAGED_MESSAGE, false),
        ("an empty file", Vec::new(), KIND_MESSAGE, false),
        ("another kind of file", vec![b'x'; 500], KIND_MESSAGE, false),
    ];
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.kfx");
    for (what, bytes, message, listed) in cases {
        std::fs::write(&path, bytes)?;
        assert_eq!(translated(&path).err().context(what)?.to_string(), message, "{what}");
        let metadata = read(&path);
        assert_eq!(metadata.is_ok(), listed, "{what}");
        assert!(metadata.is_err() || metadata?.drm_protected == (message == epub::DRM_MESSAGE), "{what}");
    }
    // A protected part beside a book that isn't.
    std::fs::write(&path, &whole)?;
    std::fs::create_dir(dir.path().join("book.sdr"))?;
    std::fs::write(dir.path().join("book.sdr/part.azw9.res"), b"\xEADRMION\xEE")?;
    assert_eq!(translated(&path).err().context("a protected part")?.to_string(), epub::DRM_MESSAGE);
    Ok(())
}
