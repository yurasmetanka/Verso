//! KF8 put together and translated, on the generated fixtures and files
//! changed from them.
use super::*;
use crate::library::mobi::{self, HUFF_CDIC, NO_RECORD, be16, epub};

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}
fn opened(name: &str) -> Mobi {
    Opened::new(&fixture(name)).unwrap().mobi
}
/// What a reader sees of `html`: its text without the tags.
fn visible(html: &str) -> String {
    let body = &html[html.find("<body").unwrap()..];
    body.split('<').skip(1).map(|piece| piece.split_once('>').unwrap().1).collect()
}
/// All of an EPUB in memory.
fn bytes(package: &Package) -> Vec<u8> {
    let mut out = vec![0; package.size() as usize];
    assert_eq!(package.read(0, &mut out).unwrap(), out.len());
    out
}
fn entry(epub: &[u8], name: &str) -> Vec<u8> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let file = zip.by_name(name).unwrap();
    // Read in place: crengine doesn't look at the CRC, which is left out.
    let (at, length) = (file.data_start().unwrap() as usize, file.size() as usize);
    epub[at..at + length].to_vec()
}

#[test]
fn every_link_leads_to_the_element_at_its_place() -> Result<()> {
    let (book, others) = translate(&mut opened("lamplight.azw3"))?;
    let [cover, one, two] = &book.chapters[..] else { panic!("{} chapters", book.chapters.len()) };
    assert!(cover.contains("<svg ") && cover.contains("xlink:href=\"p4\""), "the drawing is in the page: {cover}");
    assert!(!cover.contains("<img") && !cover.contains("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg"));
    let address = |name: &str| {
        let end = one.find(&format!("\">{name}</a>")).unwrap();
        one[..end].rsplit('"').next().unwrap().to_owned()
    };
    assert_eq!(address("lamp"), "c2#lamp-1", "an ID of its own");
    assert_eq!(address("web"), "https://example.com/?a=1&amp;b=2");
    for (name, page, element) in [
        ("letter", two, "<h2 id=\"ID\">A Letter</h2>"),
        // In the middle of a paragraph.
        ("word", two, "<p id=\"ID\" style=\"color:black\">A plain line. The word"),
        ("cover", cover, "<div id=\"ID\" class=\"cover\">"),
    ] {
        let address = address(name);
        let (file, id) = address.split_once('#').unwrap();
        assert!(book.chapters[file[1..].parse::<usize>()?] == *page, "{address}");
        assert!(page.contains(&element.replace("ID", id)), "{name}: {address}");
    }
    let toc: Vec<_> = book.toc.iter().map(|e| (e.label.as_str(), e.children.len())).collect();
    assert_eq!(toc, [("The First Evening", 1), ("The Lamp Room", 1)]);
    let letter = &book.toc[1].children[0];
    assert_eq!((letter.label.as_str(), &letter.target), ("A Letter", &address("letter")));

    assert!(two.contains("<img class=\"wide\" src=\"p2\" alt=\"a chart\"/><img src=\"p3\"/>"), "{two}");
    assert!(one.contains("<link href=\"s1\" rel=\"stylesheet\" type=\"text/css\"/>"));
    assert!(!one.contains("aid=") && !two.contains("data-Amzn"));
    let styles = String::from_utf8(markup::styles(&others[0]))?;
    assert!(styles.contains("@import url(s2);") && styles.contains("src: url(p1) }"), "{styles}");
    Ok(())
}

/// What lets a byte offset from Amazon's reader be found in Verso (see the
/// module's comment): files and chapters pair up, and no text changes.
#[test]
fn a_position_has_the_same_letters_before_it_in_its_chapter() -> Result<()> {
    let mut mobi = opened("lamplight.azw3");
    let text = Text::read(&mut mobi)?;
    let stored = unpack(&mut mobi, 0)?.1;
    let (book, _) = translate(&mut mobi)?;
    assert_eq!(text.files.len(), book.chapters.len());
    for (file, chapter) in text.files.iter().zip(&book.chapters) {
        let html = std::str::from_utf8(&text.html[file.clone()])?;
        assert!(html.starts_with("<?xml") && html.ends_with("</body></html>"), "files are whole: {html}");
        assert_eq!(visible(html), visible(chapter));
    }
    for word in ["halcyon", "The Pier", "Маленький"] {
        let place = |html: &[u8]| memchr::memmem::find(html, word.as_bytes()).unwrap();
        let (whole, raw) = (place(&text.html), place(&stored));
        let file = text.files.iter().position(|file| file.contains(&whole)).context("a file")?;
        assert!(text.files[file].contains(&raw), "{word}: the same file as stored");
        assert_eq!(raw - whole, "</body></html>".len(), "{word}: the skeleton's end comes before it");
        let before = visible(std::str::from_utf8(&text.html[text.files[file].start..whole])?);
        assert!(visible(&book.chapters[file]).starts_with(&(before + word)), "{word}");
    }
    Ok(())
}

#[test]
fn both_compressions_and_a_file_with_two_editions_give_the_same_book() -> Result<()> {
    let (plain, _) = translate(&mut opened("lamplight.azw3"))?;
    let (huff, _) = translate(&mut opened("lamplight-huff.mobi"))?;
    assert_eq!(plain.chapters, huff.chapters);
    // The pictures' numbers count through both parts of the file.
    let package = |name: &str| bytes(&Opened::new(&fixture(name)).unwrap().translate().unwrap());
    let (plain, huff) = (package("lamplight.azw3"), package("lamplight-huff.mobi"));
    for name in ["p1", "p2", "p3", "p4", "s1", "s2", "book.opf", "toc.ncx"] {
        assert_eq!(entry(&plain, name), entry(&huff, name), "{name}");
    }
    assert!(entry(&plain, "p2").starts_with(b"\x89PNG") && entry(&plain, "p3").starts_with(b"\xFF\xD8"));
    let font: Vec<u8> = [0, 1, 0, 0].into_iter().chain((0..3000).map(|i| (i * 7 % 251) as u8)).collect();
    assert_eq!(entry(&plain, "p1"), font, "unmixed and unpacked");

    let mobi::Opened::Old { title } = mobi::open(&fixture("lamplight-both.mobi"))? else { panic!("the KF8") };
    assert_eq!(title, "Lamplight & Other Evenings");
    assert!(matches!(mobi::open(&fixture("lamplight-huff.mobi"))?, mobi::Opened::Kf8(_)));
    Ok(())
}

#[test]
fn a_saved_book_has_its_styles_and_pictures_but_no_text() -> Result<()> {
    for name in ["lamplight.azw3", "lamplight-huff.mobi"] {
        let open = || Opened::new(&fixture(name)).unwrap();
        let (saved, whole) = (bytes(&open().saved()?), bytes(&open().translate()?));
        for file in ["p1", "p2", "s1", "s2", "s3"] {
            assert_eq!(entry(&saved, file), entry(&whole, file), "{name}: {file}");
        }
        let count = |epub| zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap().len();
        assert_eq!(count(saved) + 3, count(whole));
        assert_eq!(open().identity()?, open().identity()?);
    }
    Ok(())
}

#[test]
fn metadata_length_and_language_come_from_the_text() -> Result<()> {
    let m = mobi::read(&fixture("lamplight.azw3"))?;
    assert_eq!((m.title.as_str(), m.authors.as_str()), ("Lamplight & Other Evenings", "Mara Lindqvist"));
    assert_eq!((m.identifier.as_str(), m.synopsis), ("9780000000019", Some(true)));
    assert!((20_000..30_000).contains(&m.length), "{}: without the styles", m.length);
    assert!(mobi::cover(&fixture("lamplight.azw3"), &m.cover.context("cover")?, 1 << 20)?.starts_with(b"\x89PNG"));
    for name in ["lamplight.azw3", "lamplight-huff.mobi"] {
        assert_eq!(crate::library::language::detect_book(&fixture(name))?.code, "en");
        assert!(!mobi::sample(&fixture(name))?.contains("text-indent"), "{name}");
        assert_eq!(mobi::read(&fixture(name))?.length, m.length);
        assert_eq!(mobi::album(&fixture(name))?, None, "{name}");
    }
    Ok(())
}

/// A book with `change` applied to record `index`, counted from the head at
/// `base`.
fn changed(name: &str, base: usize, index: usize, change: impl Fn(&mut [u8])) -> Vec<u8> {
    let mut book = std::fs::read(fixture(name)).unwrap();
    let offset = |i: usize| be32(&book, 78 + 8 * i).map_or(book.len(), |at| at as usize);
    let count = usize::from(be16(&book, 76).unwrap());
    let end = if base + index + 1 < count { offset(base + index + 1) } else { book.len() };
    let range = offset(base + index)..end;
    change(&mut book[range]);
    book
}

#[test]
fn damaged_and_protected_books_are_refused_and_never_panic() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.azw3");
    let try_open = |bytes: Vec<u8>| -> Result<()> {
        std::fs::write(&path, bytes)?;
        let _ = mobi::read(&path);
        let _ = mobi::sample(&path);
        let mobi::Opened::Kf8(book) = mobi::open(&path)? else { return Ok(()) };
        book.identity()?;
        book.saved()?;
        Opened::new(&path)?.translate()?;
        Ok(())
    };
    let set = |at: usize, value: u32| {
        move |record: &mut [u8]| {
            if let Some(word) = record.get_mut(at..at + 4) {
                word.copy_from_slice(&value.to_be_bytes());
            }
        }
    };
    let mobi = opened("lamplight.azw3");
    let (fragments, skeletons) = (mobi.u32(248) as usize, mobi.u32(252) as usize);
    let whole = std::fs::read(fixture("lamplight.azw3"))?;
    try_open(whole.clone())?;
    // (what, bytes, message)
    for (what, bytes, message) in [
        ("protected", changed("lamplight.azw3", 0, 0, |head| head[13] = 2), epub::DRM_MESSAGE),
        ("half a download", whole[..whole.len() / 2].to_vec(), DAMAGED_MESSAGE),
        ("no list of fragments", changed("lamplight.azw3", 0, 0, set(248, NO_RECORD)), DAMAGED_MESSAGE),
        ("a list of files that isn't one", changed("lamplight.azw3", 0, 0, set(252, 1)), DAMAGED_MESSAGE),
        ("a list with 4 billion records", changed("lamplight.azw3", 0, fragments, set(24, u32::MAX)), DAMAGED_MESSAGE),
    ] {
        assert_eq!(try_open(bytes).expect_err(what).to_string(), message, "{what}");
    }
    let both = |change: &dyn Fn(&mut [u8])| {
        let base = opened("lamplight-huff.mobi").base;
        changed("lamplight-huff.mobi", base, 0, change)
    };
    assert_eq!(try_open(both(&|head| head[13] = 2)).unwrap_err().to_string(), epub::DRM_MESSAGE);
    assert_eq!(try_open(both(&|head| head[39] = 6)).unwrap_err().to_string(), mobi::HUFF_MESSAGE, "no KF8 after all");

    // Whatever the numbers say: the head's, the tables', the dictionary's.
    let values = [0, 1, 0xFFFF, u32::MAX];
    for at in (0..264).step_by(4) {
        for value in values {
            let _ = try_open(changed("lamplight.azw3", 0, 0, set(at, value)));
            let _ = try_open(both(&set(at, value)));
        }
    }
    let huff = opened("lamplight-huff.mobi");
    assert_eq!(huff.compression(), HUFF_CDIC);
    let tables = huff.u32(112) as usize;
    for value in values {
        for at in (4..60).step_by(8) {
            for index in [fragments, fragments + 1, skeletons, skeletons + 1, skeletons + 2, skeletons + 3] {
                let _ = try_open(changed("lamplight.azw3", 0, index, set(at, value)));
            }
            let _ = try_open(changed("lamplight-huff.mobi", huff.base, tables, set(at, value)));
            let _ = try_open(changed("lamplight-huff.mobi", huff.base, tables + 1, set(at, value)));
        }
    }
    Ok(())
}

#[test]
fn fragments_go_where_they_say() {
    let assembled = |stored: &str, skeletons: &[(usize, (usize, usize))], fragments: &[(usize, usize)]| {
        let mut html = stored.as_bytes().to_vec();
        let files = assemble(&mut html, skeletons, fragments)?.0;
        Some((String::from_utf8(html).unwrap(), files))
    };
    let whole = |text: &str| Some((text.to_owned(), std::iter::once(0..text.len()).collect()));
    // One after the other, one inside another, and one before another.
    assert_eq!(assembled("<b></b>1122", &[(2, (0, 7))], &[(3, 2), (5, 2)]), whole("<b>1122</b>"));
    assert_eq!(assembled("<b></b>1122", &[(2, (0, 7))], &[(3, 2), (4, 2)]), whole("<b>1221</b>"));
    assert_eq!(assembled("<b></b>1122", &[(2, (0, 7))], &[(3, 2), (3, 2)]), whole("<b>2211</b>"));
    // A place inside a tag means after it.
    assert_eq!(assembled("<b></b>11", &[(1, (0, 7))], &[(2, 2)]), whole("<b>11</b>"));
    let two = assembled("<b></b>11<i></i>22", &[(1, (0, 7)), (1, (9, 7))], &[(3, 2), (12, 2)]).unwrap();
    assert_eq!(two, ("<b>11</b><i>22</i>".to_owned(), vec![0..9, 9..18]));
    assert_eq!(assembled("text", &[], &[]), whole("text"));
    // Where the stored fragments went, one of them moved by the next.
    let mut html = b"<b></b>1122<i></i>33".to_vec();
    let placed = assemble(&mut html, &[(2, (0, 7)), (1, (11, 7))], &[(3, 2), (3, 2), (14, 2)]).unwrap().1;
    for (fragment, text) in placed.iter().zip(["11", "22", "33"]) {
        assert_eq!(&html[fragment.place..][..fragment.length], text.as_bytes());
    }
    assert_eq!(placed.iter().map(|fragment| fragment.stored).collect::<Vec<_>>(), [7, 9, 18]);
    for (skeletons, fragments) in [
        (&[(1, (0, 7))][..], &[(8, 2)][..]),
        (&[(1, (0, 7))], &[(3, 9)]),
        (&[(2, (0, 7))], &[(3, 2)]),
        (&[(1, (5, 2))], &[(3, 2)]),
        (&[(0, (0, 7)), (0, (3, 7))], &[]),
        (&[(1, (0, usize::MAX))], &[(3, 2)]),
    ] {
        assert_eq!(assembled("<b></b>11", skeletons, fragments), None, "{skeletons:?} {fragments:?}");
    }
}

#[test]
fn contents_nest_no_deeper_than_the_limit() {
    let headings = (0..5000).map(|i: usize| (i.to_string(), i, i.checked_sub(1))).collect();
    let mut entries = tree(headings, |place| place.to_string());
    let (mut depth, mut count) = (0, 0);
    while !entries.is_empty() {
        depth += 1;
        count += entries.len();
        entries = entries.into_iter().flat_map(|e| e.children).collect();
    }
    assert_eq!((depth, count), (LEVELS, 5000));
    // Under itself, under a later one, under none there is.
    let odd = [Some(0), Some(2), Some(9)].map(|parent| ("x".to_owned(), 0, parent)).to_vec();
    assert_eq!(tree(odd, |_| String::new()).len(), 3);
}

#[test]
fn only_tags_and_styles_are_rewritten() {
    let page = |body: &str| {
        let html = format!("<body>{body}</body>").into_bytes();
        let files = std::iter::once(0..html.len()).collect();
        let others = vec![b"a{}".to_vec(), b"<?xml?><svg><image href=\"kindle:embed:0002\"/></svg>\n".to_vec()];
        let text = Text { html, files, fragments: vec![0], others, placed: Vec::new() };
        let page = Markup::new(&text, std::iter::empty()).file(text.files[0].clone(), &mut 0);
        String::from_utf8(page).unwrap()[6..].trim_end_matches("</body>").to_owned()
    };
    for (kf8, expected) in [
        ("kindle:embed:0001 <i>x</i>", "kindle:embed:0001 <i>x</i>"),
        ("<img src='kindle:embed:001B?mime=image/gif'>", "<img src='p43'>"),
        ("<img SRC=kindle:embed:0001 />", "<img SRC=p1 />"),
        ("<style>p { src: url(kindle:embed:0001) }</style>", "<style>p { src: url(p1) }</style>"),
        ("<style>a<p aid=\"x\"></style><p aid=\"x\">", "<style>a<p aid=\"x\"></style><p>"),
        ("<![CDATA[ don't ]]><p aid=\"1\">", "<![CDATA[ don't ]]><p>"),
        ("<!-- <p aid=\"1\"> kindle:embed:0001 -->", "<!-- <p aid=\"1\"> kindle:embed:0001 -->"),
        ("<p title=\"a > b\" aid=\"1\">1 < 2</p>", "<p title=\"a > b\">1 < 2</p>"),
        ("<p data-AmznPageBreak=\"always\" aid='2'>", "<p style=\"page-break-after:always\">"),
        ("<p data-AmznPageBreak=\"always\" style=\"x:y\">", "<p style=\"page-break-after:always;x:y\">"),
        ("<a href=\"kindle:pos:fid:0009:off:0000000000\">", "<a href=\"#\">"),
        ("<a href=\"kindle:what\">", "<a href=\"#\">"),
        // A link to a drawing: the drawing takes the picture's place, not its ID.
        (
            "<a href=\"kindle:pos:fid:0000:off:000000001O\">x</a><img src=\"kindle:flow:0002\"/>",
            "<a href=\"c0#verso-56\">x</a><span id=\"verso-56\"></span><svg><image href=\"p2\"/></svg>",
        ),
        ("<img src=\"kindle:flow:0001\"/><b unfinished", "<img src=\"s1\"/><b unfinished"),
    ] {
        assert_eq!(page(kf8), expected);
    }
}

/// Files made to exhaust a Kindle: parts, titles and addresses that each name
/// most of the file again.
#[test]
fn a_small_file_cannot_ask_for_endless_work() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.azw3");
    let mobi = opened("lamplight.azw3");
    let (list, contents) = (mobi.u32(192) as usize, mobi.u32(244) as usize);
    let end = mobi.text_length() as u32;

    std::fs::write(
        &path,
        changed("lamplight.azw3", 0, list, |parts| {
            parts[12..]
                .as_chunks_mut::<8>()
                .0
                .iter_mut()
                .for_each(|part| part[4..].copy_from_slice(&end.to_be_bytes()));
        }),
    )?;
    let kept: usize = parts(&mut Mobi::open(&path)?).iter().map(|part| part.len()).sum();
    assert!(kept <= end as usize, "parts that overlap: {kept} bytes of {end}");

    let mut table = Index::read(&mut Mobi::open(&fixture("lamplight.azw3"))?, contents)?;
    let long = [&[0x07, 0xFF][..], &[b'x'; 1023]].concat();
    table.titles = vec![long];
    assert_eq!(table.title(0).map(<[u8]>::len), Some(super::super::index::TITLE_LIMIT));

    assert!(markup::address("kindle:".repeat(1000).as_bytes()).1 <= 128);
    Ok(())
}

#[test]
fn a_changed_font_is_another_book_and_a_changed_picture_is_not() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("book.azw3");
    let first = opened("lamplight.azw3").first_image().context("resources")?;
    let identity = |resource: usize| -> Result<Identity> {
        std::fs::write(&path, changed("lamplight.azw3", 0, first + resource, |record| record[40] ^= 1))?;
        Opened::new(&path)?.identity()
    };
    let whole = Opened::new(&fixture("lamplight.azw3"))?.identity()?;
    assert_ne!(identity(0)?, whole, "the font");
    assert_eq!(identity(1)?, whole, "a picture, not read on every open");
    Ok(())
}
