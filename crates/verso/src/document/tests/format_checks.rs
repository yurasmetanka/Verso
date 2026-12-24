//! Format checks for the book test: EPUBs without a mimetype, MOBI, KFX, FB2
//! and TXT, and Markdown.

use super::*;

/// Some repackaged EPUBs have no `mimetype` entry. They must still open as
/// the book, not as the first file in the ZIP (here a stray text file).
pub(super) fn missing_mimetype_checks(engine: &CreEngine, layout: &Layout, book: &std::path::Path, pages: usize) {
    use std::io::{Read, Write};
    let path = std::env::temp_dir().join(format!("verso-no-mimetype-{}.epub", std::process::id()));
    let mut source = zip::ZipArchive::new(std::fs::File::open(book).unwrap()).unwrap();
    let mut out = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    out.start_file("META-INF/calibre_bookmarks.txt", options).unwrap();
    out.write_all(b"calibre_current_page_bookmark^5#body|0.000000").unwrap();
    for i in 0..source.len() {
        let mut entry = source.by_index(i).unwrap();
        let name = entry.name().unwrap().into_owned();
        if name == "mimetype" || entry.is_dir() {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        out.start_file(&name, options).unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap();
    let mut doc = engine.open(&path, layout, None).unwrap();
    assert_eq!(doc.page_count(), pages, "opens as the EPUB, not the stray text file");
    assert!(!doc.toc().unwrap().is_empty());
    drop(doc);
    let _ = std::fs::remove_file(&path);
}

/// MOBI through crengine: contents from its index, links by byte offset,
/// pictures (also a JPEG starting with Exif), text in the header's codepage,
/// search, highlights, positions and the cache; a kind it can't read never
/// gets to it.
pub(super) fn mobi_checks(engine: &CreEngine, layout: &Layout, cache_dir: &std::path::Path) -> Result<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let second = std::time::Duration::from_secs(1);
    let path = fixtures.join("harbour.mobi");
    let mut doc = engine.open(&path, layout, None)?;
    assert_eq!(doc.metadata().title, "A Harbour Tale & Other Boats");
    let toc: Vec<_> = doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page)).collect();
    let titles: Vec<_> = toc.iter().map(|(level, title, _)| (*level, title.as_str())).collect();
    assert_eq!(titles, [(1, "The First Boat"), (1, "The Lantern Room"), (2, "A Letter")]);
    let lantern = toc[1].2;
    doc.go_to_page(0);
    let (id, _) = doc.page_links(0)[0];
    let link = doc.link(0, id)?.expect("a filepos link leads somewhere");
    doc.go_to_position(&link.target)?;
    assert_eq!(doc.current_page(), lantern, "the link and the contents agree");
    assert_eq!(doc.page_images(lantern).len(), 1, "the chapter's Exif JPEG");
    let picture = doc.image(lantern, 0, crate::gfx::ColorMode::Gray8)?;
    assert_eq!((picture.width, picture.height), (160, 96));
    // Two bytes per dash, some split between records, none lost to or
    // followed by the bytes trailing a record.
    assert_eq!(search_all(&mut doc, "café opened — quietly", second).0.len(), 120);
    let hits = search_all(&mut doc, "zephyrine", second).0;
    assert_eq!((hits.len(), hits[0].page), (1, lantern));
    doc.annotation_clear();
    assert!(doc.annotation_check(&hits[0].range, "zephyrine")?);
    doc.annotation_keep(0, true)?;
    doc.annotation_finish(1);
    assert_eq!(doc.annotation_page(lantern).len(), 1, "a highlight is painted");
    let last = doc.page_count() - 1;
    doc.go_to_page(last);
    let ending = doc.page_opening(10_000)?.text;
    assert!(ending.ends_with("It ends here."), "{ending:?}");

    doc.go_to_page(5);
    let position = doc.position()?;
    let count = doc.page_count();
    drop(doc);
    let cached = || {
        let names = std::fs::read_dir(cache_dir).unwrap().map(|e| e.unwrap().file_name());
        names.filter(|n| n.to_string_lossy().starts_with("harbour.mobi.")).count()
    };
    assert_eq!(cached(), 1);
    let mut doc = engine.open(&path, layout, None)?;
    assert!(doc.stats.layout_cached);
    doc.go_to_position(&position)?;
    assert_eq!((doc.current_page(), doc.position()?, doc.page_count()), (5, position, count));
    assert_eq!(doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page)).collect::<Vec<_>>(), toc);
    let hits = search_all(&mut doc, "zephyrine", second).0;
    assert_eq!(doc.page_images(hits[0].page).len(), 1, "pictures come back with the cache");
    drop(doc);

    // Plain ASCII for longer than an encoding guess reads, then windows-1252.
    let mut old = engine.open(&fixtures.join("old.prc"), layout, None)?;
    assert_eq!(old.metadata().title, "Le Port endormi à l’aube");
    assert_eq!(search_all(&mut old, "jusqu’à la jetée — et l’œuvre", second).0.len(), 1);
    assert_eq!(old.toc()?.into_iter().map(|e| e.title).collect::<Vec<_>>(), ["Le Port", "La Marée"]);
    drop(old);

    let mut protected = std::fs::read(&path)?;
    let head = u32::from_be_bytes(protected[78..82].try_into()?) as usize;
    protected[head + 13] = 2;
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("protected.mobi");
    std::fs::write(&path, protected)?;
    let refused = engine.open(&path, layout, None).err().expect("DRM is refused");
    assert_eq!(refused.to_string(), crate::library::epub::DRM_MESSAGE);
    Ok(())
}

/// A chapter's own styles all count however long they are, also in a new
/// layout of the saved book. KFX chapters carry theirs this way.
pub(super) fn long_style_checks(engine: &CreEngine, layout: &Layout) -> Result<()> {
    use std::io::Write;
    let dir = tempfile::tempdir()?;
    let bigger = Layout { font_size: layout.font_size * 3 / 2, ..layout.clone() };
    let book = |name: &str, filler: usize| -> Result<_> {
        let path = dir.path().join(name);
        let mut out = zip::ZipWriter::new(std::fs::File::create(&path)?);
        // Stored, and long enough: small files get no saved layout.
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let rules: String =
            (0..filler).map(|n| format!(".unused{n:05} {{ margin-left: 1em; text-indent: 0 }}\n")).collect();
        let text = "<p class=\"large\">The keeper climbed to the gallery.</p>".repeat(1500);
        for (name, data) in [
            ("mimetype", "application/epub+zip".to_owned()),
            ("META-INF/container.xml", "<container xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"b.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>".to_owned()),
            ("b.opf", "<package xmlns=\"http://www.idpf.org/2007/opf\"><metadata/><manifest><item id=\"c\" href=\"c.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"c\"/></spine></package>".to_owned()),
            ("c.xhtml", format!("<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><style>{rules}.large {{ font-size: 3em }}</style></head><body>{text}</body></html>")),
        ] {
            out.start_file(name, options)?;
            out.write_all(data.as_bytes())?;
        }
        out.finish()?;
        let first = engine.open(&path, layout, None)?.page_count();
        assert!(engine.open(&path, layout, None)?.stats.layout_cached);
        Ok((first, engine.open(&path, &bigger, None)?.page_count()))
    };
    let short = book("short.epub", 0)?;
    assert!(short.0 > 3, "{short:?}");
    assert_eq!(book("long.epub", 2000)?, short, "100,000 bytes of other styles change nothing");
    Ok(())
}

/// KFX through crengine, translated in memory: contents, links, notes,
/// pictures, search, highlights and positions. The saved layout is found
/// again without a translation, and still takes new text settings.
pub(super) fn kfx_checks(engine: &CreEngine, layout: &Layout, cache_dir: &std::path::Path) -> Result<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let second = std::time::Duration::from_secs(1);
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("lantern.kfx");
    std::fs::copy(fixtures.join("lantern.kfx"), &path)?;
    let mut doc = engine.open(&path, layout, None)?;
    assert_eq!(doc.metadata().title, "The Lantern Keeper & Other Lights");
    let toc: Vec<_> = doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page)).collect();
    let titles: Vec<_> = toc.iter().map(|(level, title, _)| (*level, title.as_str())).collect();
    assert_eq!(titles, [(1, "The First Evening"), (1, "The Lamp Room"), (2, "A Letter")]);
    let (first, lamp_room) = (toc[0].2, toc[1].2);
    assert_eq!(doc.page_images(0).len(), 1, "the cover");
    let links: Vec<_> = doc.page_links(first).iter().map(|(id, _)| *id).collect();
    let note = doc.link(first, links[0])?.expect("a note link leads somewhere");
    assert!(note.note.is_some_and(|n| n.html.contains("zephyrine")), "it opens as a note");
    let ending = doc.link(first, links[1])?.expect("a link to a later chapter leads somewhere");
    doc.go_to_position(&ending.target)?;
    assert!(doc.page_opening(10_000)?.text.contains("It ends here."));
    let image = doc.image(lamp_room, 0, crate::gfx::ColorMode::Gray8)?;
    assert_eq!((image.width, image.height), (160, 96), "a picture read from the KFX itself");
    assert_eq!(search_all(&mut doc, "café opened — quietly", second).0.len(), 150);
    let hits = search_all(&mut doc, "no place in any story", second).0;
    assert_eq!((hits.len(), hits[0].page), (1, doc.page_count() - 1), "text no story shows comes last");
    doc.annotation_clear();
    assert!(doc.annotation_check(&hits[0].range, "no place in any story")?);

    doc.go_to_page(5);
    let position = doc.position()?;
    let count = doc.page_count();
    drop(doc);
    let cached = || {
        let names = std::fs::read_dir(cache_dir).unwrap().map(|e| e.unwrap().file_name());
        names.filter(|n| n.to_string_lossy().starts_with("lantern.kfx.")).count()
    };
    assert_eq!(cached(), 1);
    assert_eq!(std::fs::read_dir(dir.path())?.count(), 1, "nothing is written beside the book");
    let mut doc = engine.open(&path, layout, None)?;
    assert!(doc.stats.layout_cached);
    doc.go_to_position(&position)?;
    assert_eq!((doc.current_page(), doc.position()?, doc.page_count()), (5, position.clone(), count));
    assert_eq!(doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page)).collect::<Vec<_>>(), toc);
    assert_eq!(doc.page_images(lamp_room).len(), 2, "pictures come back with the saved layout");
    drop(doc);
    let bigger = Layout { font_size: layout.font_size * 3 / 2, ..layout.clone() };
    let mut doc = engine.open(&path, &bigger, None)?;
    assert!(doc.page_count() > count, "the saved text takes a new size");
    assert_eq!(search_all(&mut doc, "café opened — quietly", second).0.len(), 150);
    doc.go_to_position(&position)?;
    assert!(doc.page_opening(10_000)?.text.contains("The keeper climbed"));
    // Laid out again without a translation, it looks as if just translated:
    // italics, centring and spacing come from the saved layout as well.
    let other = dir.path().join("fresh.kfx");
    std::fs::copy(&path, &other)?;
    let mut fresh = engine.open(&other, &bigger, None)?;
    assert!(!fresh.stats.layout_cached);
    assert_eq!(doc.page_count(), fresh.page_count());
    let stride = bigger.width as usize;
    let (mut again, mut new) = (vec![0; stride * bigger.height as usize], vec![0; stride * bigger.height as usize]);
    for page in 0..doc.page_count() {
        doc.go_to_page(page);
        fresh.go_to_page(page);
        doc.draw(&mut again, stride, false)?;
        fresh.draw(&mut new, stride, false)?;
        assert!(again == new, "page {page} lost its styles in a new layout");
    }
    drop((doc, fresh));

    let refused = engine.open(&fixtures.join("fixed.kfx"), layout, None).err().expect("fixed pages are refused");
    assert_eq!(refused.to_string(), crate::library::kfx::FIXED_MESSAGE);
    Ok(())
}

/// A big book reopens with its saved layout without being read whole: the
/// pictures in the middle of an EPUB aren't looked at, while a chapter changed
/// to one of the same length is noticed. Plain text has no index that would
/// tell, so a change anywhere in it is.
pub(super) fn big_file_checks(engine: &CreEngine, layout: &Layout) -> Result<()> {
    use std::io::Write;
    use std::os::unix::fs::FileExt;
    const PADDING: usize = 5 << 20;
    let dir = tempfile::tempdir()?;
    let cached = |path: &std::path::Path| -> Result<bool> {
        let mut doc = engine.open(path, layout, None)?;
        doc.save_cache()?;
        Ok(doc.stats.layout_cached)
    };

    let book = dir.path().join("big.epub");
    // The second chapter starts past the part read at the start of the file.
    let write = |second: String| -> Result<u64> {
        write_sections_epub(&book, &[format!("<p>One.</p><!--{}-->", "x".repeat(300_000)), second]);
        let mut out = zip::ZipWriter::new_append(std::fs::File::options().read(true).write(true).open(&book)?)?;
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        out.start_file("pictures.bin", options)?;
        out.write_all(&vec![0; PADDING])?;
        out.finish()?;
        Ok(std::fs::metadata(&book)?.len())
    };
    let size = write(chapter(1, 40))?;
    assert!(!cached(&book)?);
    std::fs::File::options().write(true).open(&book)?.write_all_at(b"y", size / 2)?;
    assert!(cached(&book)?, "the middle of a big EPUB isn't read");
    assert_eq!(write(chapter(1, 40).replacen("river", "rover", 1))?, size);
    assert!(!cached(&book)?, "a chapter of the same length is a change");

    let text = dir.path().join("big.fb2");
    let body = chapter(1, 40).replace("<h1>", "<p>").replace("</h1>", "</p>");
    let padding = "x".repeat(PADDING);
    std::fs::write(
        &text,
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><body><section>{body}</section><!--{padding}--></body></FictionBook>"#
        ),
    )?;
    assert!(!cached(&text)?);
    assert!(cached(&text)?);
    std::fs::File::options().write(true).open(&text)?.write_all_at(b"y", PADDING as u64 / 2)?;
    assert!(!cached(&text)?, "plain text is compared whole");
    Ok(())
}

/// KF8 (AZW3) text through crengine: contents, links to places with no ID of
/// their own, an SVG cover, pictures, search and positions. The saved layout
/// opens without the text, and keeps the look of the book's linked styles.
pub(super) fn kf8_checks(engine: &CreEngine, layout: &Layout, cache_dir: &std::path::Path) -> Result<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let second = std::time::Duration::from_secs(1);
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("lamplight.azw3");
    std::fs::copy(fixtures.join("lamplight.azw3"), &path)?;
    let mut doc = engine.open(&path, layout, None)?;
    assert_eq!(doc.metadata().title, "Lamplight & Other Evenings");
    let toc: Vec<_> = doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page)).collect();
    let titles: Vec<_> = toc.iter().map(|(level, title, _)| (*level, title.as_str())).collect();
    assert_eq!(titles, [(1, "The First Evening"), (2, "The Pier"), (1, "The Lamp Room"), (2, "A Letter")]);
    let (first, lamp_room, letter) = (toc[0].2, toc[2].2, toc[3].2);
    assert!(first < toc[1].2 && toc[1].2 < lamp_room && lamp_room <= letter, "{toc:?}");
    assert_eq!(doc.page_images(0).len(), 1, "the cover, from a drawing that names a picture");
    let links: Vec<_> = doc.page_links(first).iter().map(|(id, _)| *id).collect();
    assert_eq!(links.len(), 4, "those inside the book");
    let mut led = Vec::new();
    for id in &links {
        let link = doc.link(first, *id)?.expect("every link inside the book leads somewhere");
        doc.go_to_position(&link.target)?;
        led.push(doc.current_page());
        doc.go_to_page(first);
    }
    assert_eq!(led, [lamp_room, letter, lamp_room, 0]);
    assert_eq!(doc.page_images(lamp_room).len(), 2);
    let image = doc.image(lamp_room, 0, crate::gfx::ColorMode::Gray8)?;
    assert_eq!((image.width, image.height), (80, 40), "a picture read from the book itself");
    for (text, times) in [
        ("café opened — quietly", 100),
        ("zephyrine", 1),
        ("kindle:embed:0001 is plain text", 1),
        ("ספינה קטנה", 1),
        ("القارب الصغير", 1),
        ("小さな船は夜明け前に", 1),
        ("Маленький човен", 1),
    ] {
        assert_eq!(search_all(&mut doc, text, second).0.len(), times, "{text}");
    }

    doc.go_to_page(5);
    let position = doc.position()?;
    let count = doc.page_count();
    drop(doc);
    assert_eq!(std::fs::read_dir(dir.path())?.count(), 1, "nothing is written beside the book");
    let mut names = std::fs::read_dir(cache_dir)?.map(|e| e.unwrap().file_name());
    assert!(names.any(|n| n.to_string_lossy().starts_with("lamplight.azw3.")));
    let mut doc = engine.open(&path, layout, None)?;
    assert!(doc.stats.layout_cached);
    doc.go_to_position(&position)?;
    assert_eq!((doc.current_page(), doc.position()?, doc.page_count()), (5, position, count));
    assert_eq!(doc.page_images(lamp_room).len(), 2, "pictures come back with the saved layout");
    drop(doc);

    let bigger = Layout { font_size: layout.font_size * 3 / 2, ..layout.clone() };
    let mut doc = engine.open(&path, &bigger, None)?;
    let other = dir.path().join("fresh.azw3");
    std::fs::copy(&path, &other)?;
    let mut fresh = engine.open(&other, &bigger, None)?;
    assert!(!fresh.stats.layout_cached);
    assert_eq!(doc.page_count(), fresh.page_count());
    let stride = bigger.width as usize;
    let (mut again, mut new) = (vec![0; stride * bigger.height as usize], vec![0; stride * bigger.height as usize]);
    for page in 0..doc.page_count() {
        doc.go_to_page(page);
        fresh.go_to_page(page);
        doc.draw(&mut again, stride, false)?;
        fresh.draw(&mut new, stride, false)?;
        assert!(again == new, "page {page} lost its styles in a new layout");
    }
    drop((doc, fresh));

    // Of two editions in one file the older opens, as it always has; if
    // crengine can't unpack that one, the KF8 does.
    for (name, found) in [("lamplight-both.mobi", 0), ("lamplight-huff.mobi", 1)] {
        let mut doc = engine.open(&fixtures.join(name), layout, None)?;
        assert_eq!(doc.metadata().title, "Lamplight & Other Evenings");
        assert_eq!(search_all(&mut doc, "zephyrine", second).0.len(), found, "{name}");
        assert_eq!(doc.page_images(0).len(), found, "{name}: its pictures are in the older part");
    }

    let mut protected = std::fs::read(&path)?;
    let head = u32::from_be_bytes(protected[78..82].try_into()?) as usize;
    protected[head + 13] = 2;
    std::fs::write(&path, protected)?;
    let refused = engine.open(&path, layout, None).err().expect("DRM is refused");
    assert_eq!(refused.to_string(), crate::library::epub::DRM_MESSAGE);
    Ok(())
}

/// FB2 (plain and zipped) and TXT open through crengine: contents from
/// FB2 sections, notes as footnotes, the text's encoding, hyphenation in
/// the fallback language, positions and the `.cr3` cache.
pub(super) fn fb2_txt_checks(engine: &CreEngine, layout: &Layout, cache_dir: &std::path::Path) -> Result<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = tempfile::tempdir()?;
    let zipped = dir.path().join("Tale.FB2.zip");
    std::fs::copy(fixtures.join("tale.fbz"), &zipped)?;
    for path in [fixtures.join("tale.fb2"), fixtures.join("tale.fbz"), zipped] {
        let mut doc = engine.open(&path, layout, None)?;
        let metadata = doc.metadata();
        assert_eq!((metadata.title.as_str(), metadata.language.as_str()), ("Сказка о мостах", "ru"), "windows-1251");
        let toc: Vec<_> = doc.toc()?.into_iter().map(|e| (e.level, e.title)).collect();
        let expected =
            [(1, "Глава первая"), (1, "Глава вторая"), (2, "Часть первая"), (2, "Часть вторая"), (1, "Примечания")];
        assert_eq!(toc, expected.map(|(l, t)| (l, t.to_owned())), "{}", path.display());
        let mut notes = Vec::new();
        for page in 0..5 {
            doc.go_to_page(page);
            for (id, _) in doc.page_links(page) {
                notes.extend(doc.link(page, id)?.and_then(|l| l.note).map(|n| (n.label, n.html)));
            }
        }
        assert!(
            notes.len() == 1 && notes[0].0 == "1" && notes[0].1.contains("Первое примечание"),
            "the notes body opens the footnote sheet: {notes:?}"
        );
    }

    // FB2 books get crengine's fb2.css, not epub.css: html5.css hides
    // `title` and `style`, which in FB2 are headings and inline text.
    // Its embedded picture's base64 isn't text: it stays out of the length
    // that progress and generated pages are worked out from.
    let styled = dir.path().join("styled.fb2");
    let picture = "A".repeat(20_000);
    std::fs::write(
        &styled,
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><book-title>Styled</book-title></title-info></description><body><section><title><p>Heading</p></title><p>Before <style name="x">inline</style> after.</p></section></body><binary id="p.png" content-type="image/png">{picture}</binary></FictionBook>"#
        ),
    )?;
    let mut doc = engine.open(&styled, layout, None)?;
    for word in ["Heading", "inline"] {
        assert_eq!(search_all(&mut doc, word, std::time::Duration::from_secs(1)).0.len(), 1, "{word} is drawn");
    }
    let (_, length) = doc.text_offsets(&[]).unwrap();
    assert!((20..100).contains(&length), "only the text counts: {length}");
    drop(doc);

    let mut prose = engine.open(&fixtures.join("prose.txt"), layout, None)?;
    assert!(prose.page_count() > 10);
    assert_eq!(prose.toc()?[0].title, "A Lighthouse Letter");
    assert_eq!(search_all(&mut prose, "lighthouse", std::time::Duration::from_secs(1)).0.len(), 240);
    drop(prose);
    let mut russian = engine.open(&fixtures.join("russian.txt"), layout, None)?;
    assert_eq!(russian.toc()?[0].title, "Письмо смотрителя", "read as windows-1251");
    let hits = search_all(&mut russian, "достопримечательностях", std::time::Duration::from_secs(1)).0;
    assert_eq!(hits.len(), 240);
    drop(russian);

    // A position survives reopening, and the reopen reads the `.cr3`
    // written on close without writing it again.
    let cache_files = |name: &str| -> Vec<(std::ffi::OsString, std::time::SystemTime)> {
        let files = std::fs::read_dir(cache_dir).unwrap().map(|e| e.unwrap());
        let files = files.filter(|e| e.file_name().to_string_lossy().starts_with(&format!("{name}.")));
        files.map(|e| (e.file_name(), e.metadata().unwrap().modified().unwrap())).collect()
    };
    for name in ["tale.fb2", "russian.txt"] {
        let mut doc = engine.open(&fixtures.join(name), layout, None)?;
        doc.go_to_page(5);
        let position = doc.position()?;
        drop(doc);
        let cached = cache_files(name);
        assert_eq!(cached.len(), 1, "{name}: {cached:?}");
        let mut doc = engine.open(&fixtures.join(name), layout, None)?;
        doc.go_to_position(&position)?;
        assert_eq!((doc.current_page(), doc.position()?), (5, position), "{name}");
        drop(doc);
        assert_eq!(cache_files(name), cached, "{name}: the cache file is reused");
    }

    // A TXT declares no language: hyphenation follows the one given,
    // also when the book was cached with another.
    let narrow = Layout { width: 240, height: 400, margins: [20; 4], ..layout.clone() };
    let hyphenate = Typography { hyphenate: true, ..Typography::default() };
    let page = |path: &std::path::Path, language: &str| -> Result<Vec<u8>> {
        let mut doc = engine.open_with_language(path, language, &narrow, Some((&hyphenate, &PageLayout::default())))?;
        assert_eq!(doc.metadata().language, "");
        doc.go_to_page(2);
        let mut buf = vec![255u8; 240 * 400];
        doc.draw(&mut buf, 240, false)?;
        Ok(buf)
    };
    let (first, second) = (dir.path().join("first.txt"), dir.path().join("second.txt"));
    std::fs::copy(fixtures.join("russian.txt"), &first)?;
    std::fs::copy(fixtures.join("russian.txt"), &second)?;
    let english = page(&first, "en")?;
    let russian = page(&second, "ru")?;
    assert_ne!(english, russian, "Russian patterns hyphenate the Russian text");
    assert_eq!(page(&first, "ru")?, russian, "a cached layout follows the new language");
    Ok(())
}

pub(super) fn markdown_checks(engine: &CreEngine, layout: &Layout, cache_dir: &std::path::Path) -> Result<()> {
    let dir = tempfile::tempdir()?;

    // 1. Open both `.md` and `.markdown` fixtures through `CreEngine::open`.
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut rich = engine.open(&fixtures.join("rich.md"), layout, None)?;
    assert!(rich.page_count() >= 1);
    let rich_meta = rich.metadata();
    assert_eq!(rich_meta.title, "Field Notes on E-Ink Typography");
    assert_eq!(rich_meta.language, "en");
    let mut buf = vec![255u8; 600 * 800];
    rich.draw(&mut buf, 600, false)?;
    assert!(buf.iter().filter(|&&v| v < 128).count() > 500, "rich.md rendered no ink");

    let mut prose = engine.open(&fixtures.join("prose.markdown"), layout, None)?;
    assert_eq!(prose.metadata().title, "Plain Prose Notes");
    assert!(prose.page_count() >= 1);
    drop(prose);

    // Invalid Markdown (NUL byte) is rejected before crengine opens it.
    let bad_md = dir.path().join("bad.md");
    std::fs::write(&bad_md, b"bad\0markdown")?;
    assert!(engine.open(&bad_md, layout, None).is_err());

    // 2. TOC built from h1-h6 and relative image loading on rich.md.
    let rich_toc = rich.toc()?;
    let rich_titles: Vec<&str> = rich_toc.iter().map(|e| e.title.as_str()).collect();
    assert!(rich_titles.contains(&"Field Notes on E-Ink Typography"), "{rich_titles:?}");
    assert!(rich_titles.contains(&"Code and Wrapping"), "{rich_titles:?}");
    assert!(rich_titles.contains(&"Figure"), "{rich_titles:?}");
    let mut rich_notes = std::collections::BTreeMap::new();
    for p in 0..rich.page_count() {
        rich.go_to_page(p);
        let info = rich.page_info()?;
        let mut ids: Vec<usize> = info.links.iter().map(|(id, _)| *id).collect();
        ids.dedup();
        for id in ids {
            if let Some(link) = rich.link(p, id)?
                && let Some(note) = link.note
            {
                rich_notes.insert(note.label, note.html);
            }
        }
    }
    // The image's page depends on the installed fonts. Its 32x48 checkerboard
    // of 180/220 grays renders at 100x150 (15,000 px) at 300 DPI, dithered to
    // the panel grays between 170 and 221; text smoothing rarely lands on them.
    let mut figure = false;
    for p in 0..rich.page_count() {
        rich.go_to_page(p);
        rich.draw(&mut buf, 600, false)?;
        figure |= buf.iter().filter(|&&v| matches!(v, 170 | 187 | 204 | 221)).count() > 10_000;
    }
    assert!(figure, "rich.md relative checkerboard image must render");
    assert!(rich_notes.get("1").is_some_and(|h| h.contains("First footnote explaining")), "{rich_notes:?}");
    assert!(
        rich_notes.get("2").is_some_and(|h| h.contains("Second footnote") && h.contains("<b>formatted</b>")),
        "{rich_notes:?}"
    );

    // 3. Text sheet `paragraphs` override over Markdown defaults.
    rich.go_to_page(0);
    let base_typo = Typography { paragraphs: Paragraphs::Book, ..Typography::default() };
    rich.set_typography(&base_typo, 150, &PageLayout::default())?;
    rich.draw(&mut buf, 600, false)?;
    let md_default_buf = buf.clone();
    rich.set_typography(
        &Typography { paragraphs: Paragraphs::Indented, ..base_typo.clone() },
        150,
        &PageLayout::default(),
    )?;
    rich.draw(&mut buf, 600, false)?;
    let indented_buf = buf.clone();
    assert_ne!(md_default_buf, indented_buf, "Paragraphs::Indented must override markdown.css");
    rich.set_typography(
        &Typography { paragraphs: Paragraphs::Spaced, ..base_typo.clone() },
        150,
        &PageLayout::default(),
    )?;
    rich.draw(&mut buf, 600, false)?;
    assert_ne!(indented_buf, buf, "Paragraphs::Spaced overrides Paragraphs::Indented");
    assert_eq!(md_default_buf, buf, "Markdown default matches spaced paragraphs");
    rich.set_typography(
        &Typography { paragraphs: Paragraphs::Spaced, spaced_indent: true, ..base_typo.clone() },
        150,
        &PageLayout::default(),
    )?;
    rich.draw(&mut buf, 600, false)?;
    assert_ne!(md_default_buf, buf, "spaced paragraphs can be indented too");

    // 4. Search, word selection, and annotation XPointer round-trip across reopen.
    rich.set_typography(&base_typo, 150, &PageLayout::default())?;
    let mut hits = Vec::new();
    rich.search_start("restrained")?;
    loop {
        let batch = rich.search_step(std::time::Duration::from_secs(1))?;
        hits.extend(batch.hits);
        if batch.status != SearchStatus::Searching {
            break;
        }
    }
    assert_eq!(hits.len(), 1);
    let hit = &hits[0];
    let sel = rich.select(hit.page, &SelectionQuery::Range(hit.range.clone()))?.unwrap();
    assert_eq!(sel.text, "restrained");
    let word =
        rich.select(hit.page, &SelectionQuery::Word(sel.rects[0].center()))?.expect("word selection on Markdown page");
    assert_eq!(word.text, "restrained");
    rich.annotation_clear();
    assert!(rich.annotation_check(&word.range, &word.text)?);
    let (ann_page, _, _) = rich.annotation_keep(1, true)?;
    assert_eq!(rich.annotation_finish(1), vec![1]);
    assert_eq!(marked(&mut rich, ann_page), vec![1]);
    drop(rich);

    let mut reopened_rich =
        engine.open(&fixtures.join("rich.md"), layout, Some((&base_typo, &PageLayout::default())))?;
    assert!(reopened_rich.annotation_check(&word.range, &word.text)?);
    reopened_rich.go_to_position(&word.range.start)?;
    assert_eq!(reopened_rich.current_page(), ann_page);
    drop(reopened_rich);

    // 5. All h1-h6 levels, internal #anchor navigation, and actual green PNG decoding from relative path.
    let book_dir = dir.path().join("md-book");
    std::fs::create_dir_all(book_dir.join("sub"))?;
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(120, 80, image::Rgb([20, 180, 40])).write_to(&mut png, image::ImageFormat::Png)?;
    std::fs::write(book_dir.join("green.png"), png.get_ref())?;
    std::fs::write(book_dir.join("sub/green.png"), png.get_ref())?;

    let md_path = book_dir.join("doc.md");
    let mut md_body = String::from(
        "---\ntitle: Anchor & Image Doc\nlang: en\n---\n\n\
         # One\n\nIntro with a note[^a].\n\n\
         ## Two\n### Three\n#### Four\n##### Five\n###### Six\n\n\
         ![Green sample](green.png)\n\n\
         ![Sub green sample](./sub/green.png)\n\n",
    );
    for i in 0..45 {
        md_body.push_str(&format!("Filler paragraph {i} pushing the anchor link onto a later page.\n\n"));
    }
    md_body.push_str("Jump [back to marker](#fnref-1) or [to a heading](#six).\n\n[^a]: Note body.\n");
    std::fs::write(&md_path, &md_body)?;

    let mut doc = engine.open(&md_path, layout, None)?;
    let toc = doc.toc()?;
    let levels: Vec<(usize, &str)> = toc.iter().map(|e| (e.level, e.title.as_str())).collect();
    for expected in [(1, "One"), (2, "Two"), (3, "Three"), (4, "Four"), (5, "Five"), (6, "Six")] {
        assert!(levels.contains(&expected), "missing heading {expected:?} in {levels:?}");
    }
    // Verify green.png was opened via m_doc container and drawn onto its page.
    let mut saw_green = false;
    let mut rgba = vec![0u8; 600 * 800 * 4];
    for p in 0..doc.page_count() {
        doc.go_to_page(p);
        if doc.page_info()?.has_images {
            doc.draw_rgba(&mut rgba, 600 * 4, false)?;
            let greens = rgba.as_chunks::<4>().0.iter().filter(|px| px[1] > 150 && px[0] < 60 && px[2] < 80).count();
            if greens > 2000 {
                saw_green = true;
                break;
            }
        }
    }
    assert!(saw_green, "relative green.png image must decode and draw");

    // Follow the internal `#fnref-1` and `#six` links from the later page to
    // the marker and the heading: a link to a heading's id is a jump, not a
    // footnote.
    let six = toc.iter().find(|e| e.title == "Six").expect("Six in Contents").page;
    let mut landed = Vec::new();
    for p in 1..doc.page_count() {
        doc.go_to_page(p);
        // A link that wraps has a rectangle per line.
        let mut ids: Vec<_> = doc.page_links(p).into_iter().map(|(id, _)| id).collect();
        ids.dedup();
        for id in ids {
            if let Some(link) = doc.link(p, id)?
                && link.note.is_none()
            {
                doc.go_to_position(&link.target)?;
                landed.push(doc.current_page());
            }
        }
    }
    assert_eq!(landed, [0, six], "expected both internal #anchor links to resolve as jumps");
    drop(doc);

    // 6. .cr3 cache hit on reopen and invalidation after editing the .md file.
    let cr3_count = || {
        std::fs::read_dir(cache_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("cr3"))
            .count()
    };
    assert!(cr3_count() >= 1, "expected .cr3 cache file after closing doc");
    let mut cached = engine.open(&md_path, layout, None)?;
    cached.search_start("FreshEditToken")?;
    let mut found_before = 0usize;
    while let Ok(b) = cached.search_step(std::time::Duration::from_secs(1)) {
        found_before += b.hits.len();
        if b.status != SearchStatus::Searching {
            break;
        }
    }
    assert_eq!(found_before, 0);
    drop(cached);

    md_body.push_str("\nFreshEditToken appended after caching.\n");
    std::fs::write(&md_path, &md_body)?;
    let mut invalidated = engine.open(&md_path, layout, None)?;
    invalidated.search_start("FreshEditToken")?;
    let mut found_after = 0usize;
    while let Ok(b) = invalidated.search_step(std::time::Duration::from_secs(1)) {
        found_after += b.hits.len();
        if b.status != SearchStatus::Searching {
            break;
        }
    }
    assert_eq!(found_after, 1, "editing .md must invalidate .cr3 cache");
    drop(invalidated);

    // 7. Frontmatter `lang:` sets hyphenation language.
    let ru_path = book_dir.join("ru.md");
    std::fs::write(&ru_path, "---\nlang: ru\n---\n\nдостопримечательность\n")?;
    let narrow = Layout { width: 240, height: 400, margins: [20; 4], ..layout.clone() };
    let hyph_on = Typography { hyphenate: true, ..Typography::default() };
    let hyph_off = Typography { hyphenate: false, ..Typography::default() };
    let mut ru_doc = engine.open(&ru_path, &narrow, Some((&hyph_on, &PageLayout::default())))?;
    assert_eq!(ru_doc.metadata().language, "ru");
    let mut narrow_buf = vec![255u8; 240 * 400];
    ru_doc.draw(&mut narrow_buf, 240, false)?;
    let ru_with_hyph = narrow_buf.clone();
    ru_doc.set_typography(&hyph_off, 150, &PageLayout::default())?;
    ru_doc.draw(&mut narrow_buf, 240, false)?;
    assert_ne!(ru_with_hyph, narrow_buf, "frontmatter lang: ru must drive Russian hyphenation");
    drop(ru_doc);

    // 8. Monospace preserved under a non-Publisher proportional body font.
    let mono_path = book_dir.join("mono.md");
    std::fs::write(&mono_path, "Proportional prose.\n\n```text\niiiiii\nMMMMMM\n```\n")?;
    let mut mono_doc = engine.open(&mono_path, layout, Some((&base_typo, &PageLayout::default())))?;
    let word_width = |d: &mut CreDocument, q: &str| -> Result<i32> {
        d.search_start(q)?;
        loop {
            let b = d.search_step(std::time::Duration::from_secs(1))?;
            if let Some(hit) = b.hits.first() {
                let s = d.select(hit.page, &SelectionQuery::Range(hit.range.clone()))?.unwrap();
                return Ok(s.rects[0].w);
            }
            if b.status != SearchStatus::Searching {
                anyhow::bail!("missing {q}");
            }
        }
    };
    let i_w = word_width(&mut mono_doc, "iiiiii")?;
    let m_w = word_width(&mut mono_doc, "MMMMMM")?;
    if std::path::Path::new("/usr/share/fonts/liberation-mono-fonts").is_dir() {
        assert_eq!(i_w, m_w, "code block must keep monospace under Literata ({i_w} vs {m_w})");
    }
    Ok(())
}

/// Contents read the path and page crengine worked out when it laid the book
/// out (and keeps in the `.cr3`): pages are where the positions lead, also
/// after a relayout and when the contents come from the cache; an entry
/// whose target is missing stays listed on the first page with no position.
/// Text offsets count every page, in order. Pages worked out in steps (as
/// the book thread does after the first page) are the same, and `toc()`
/// then reads them.
pub(super) fn toc_checks(engine: &CreEngine, layout: &Layout) -> Result<()> {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let dir = tempfile::tempdir()?;
    let epub = dir.path().join("contents.epub");
    let nav = |label: &str, src: &str, inner: &str| {
        format!(
            r#"<navPoint id="{label}"><navLabel><text>{label}</text></navLabel><content src="{src}"/>{inner}</navPoint>"#
        )
    };
    // "Lost" leads to a file the book doesn't have; its child is fine.
    let ncx = nav("One", "s0.xhtml", "")
        + &nav("Lost", "missing.xhtml", &nav("Inner", "s1.xhtml", ""))
        + &nav("Three", "s2.xhtml#nope", "");
    write_ncx_epub(&epub, &[chapter(1, 30), chapter(2, 30), chapter(3, 30)], &ncx);
    let fb2 = dir.path().join("contents.fb2");
    std::fs::copy(fixtures.join("tale.fb2"), &fb2)?;
    // More entries than one resolve step takes.
    let many = dir.path().join("many.fb2");
    let sections: String = (1..=20)
        .map(|i| {
            format!("<section><title><p>Part {i}</p></title>{}</section>", "<p>Words to fill a page. </p>".repeat(40))
        })
        .collect();
    std::fs::write(
        &many,
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns="http://www.gribuser.ru/xml/fictionbook/2.0"><description><title-info><book-title>Many</book-title></title-info></description><body>{sections}</body></FictionBook>"#
        ),
    )?;
    let entries = |doc: &mut CreDocument| -> Result<Vec<(usize, String, usize, String)>> {
        Ok(doc.toc()?.into_iter().map(|e| (e.level, e.title, e.page, e.position.0)).collect())
    };
    let check_pages = |doc: &mut CreDocument, toc: &[(usize, String, usize, String)]| -> Result<()> {
        for (_, title, page, position) in toc.iter().filter(|e| !e.3.is_empty()) {
            doc.go_to_position(&Position(position.clone()))?;
            assert_eq!(doc.current_page(), *page, "{title}");
        }
        Ok(())
    };
    for path in [epub, fb2, many] {
        let mut doc = engine.open(&path, layout, None)?;
        let toc = entries(&mut doc)?;
        check_pages(&mut doc, &toc)?;
        if path.extension().is_some_and(|e| e == "epub") {
            let listed: Vec<_> = toc.iter().map(|(l, t, _, p)| (*l, t.as_str(), p.is_empty())).collect();
            assert_eq!(listed, [(1, "One", false), (1, "Lost", true), (2, "Inner", false), (1, "Three", false)]);
            assert_eq!(toc[1].2, 0, "an entry with no node is on the first page");
        }
        let positions: Vec<_> = toc.iter().filter(|e| !e.3.is_empty()).map(|e| Position(e.3.clone())).collect();
        let (starts, length) = doc.text_offsets(&positions).unwrap();
        assert!(starts.iter().all(|s| s.is_some_and(|s| s <= length)), "{starts:?}");
        let mut last = 0;
        for page in 0..doc.page_count() {
            doc.go_to_page(page);
            let offset = doc.page_info()?.offset.expect("every page is counted");
            assert!(offset >= last && offset <= length, "page {page}: {offset} after {last}");
            last = offset;
        }
        drop(doc);
        let mut doc = engine.open(&path, layout, None)?;
        assert_eq!(entries(&mut doc)?, toc, "the same from the cache: {}", path.display());
        doc.set_typography(&Typography { size_pt: 16.0, ..Typography::default() }, 150, &PageLayout::default())?;
        let mut steps = 0;
        while !doc.resolve_toc(steps == 0, std::time::Duration::ZERO)? {
            steps += 1;
        }
        if path.ends_with("many.fb2") {
            assert!(steps > 1, "stepped {steps} times");
        }
        let relaid = entries(&mut doc)?;
        assert!(relaid.last().unwrap().2 > toc.last().unwrap().2, "pages of the new layout");
        check_pages(&mut doc, &relaid)?;
    }
    Ok(())
}

/// Places of Amazon's reader found through crengine: each is a byte of the
/// MOBI, or a character of an element of the KFX, and must come out as the
/// same character on its page.
pub(super) fn amazon_place_checks(engine: &CreEngine, layout: &Layout) -> Result<()> {
    use crate::amazon_place::{Found, Place};
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let visible = |s: &str| s.chars().filter(|&c| crate::amazon_place::visible(c)).collect::<String>();
    let mut checked = 0;
    let mut found = |doc: &mut CreDocument, place: Place| -> Result<()> {
        let Place::Text(place) = place else { return Ok(()) };
        let Some(position) = doc.find_text(&place)? else { panic!("not found: {place:?}") };
        // The words at that very place.
        doc.go_to_position(&position)?;
        // An imported place opens on the same page.
        let page = doc.current_page();
        doc.go_to_page(0);
        doc.go_to_position(&crate::amazon_place::opening(&Found { place: Place::Text(place.clone()), percent: 0.5 }))?;
        assert_eq!(doc.current_page(), page, "{place:?}");
        let text = visible(&doc.opening_at(&position, 200)?.text);
        // Past something Verso writes in the text (a reading, a missing
        // picture's description), it's the next part.
        let near = [0, 12, 24].iter().any(|&n| {
            let part: String = place.text.chars().skip(n).take(12).collect();
            part.chars().count() == 12 && text.starts_with(&part)
        });
        let same = text.starts_with(&place.text) || place.text.starts_with(&text);
        assert!(same || near, "{place:?}: {text}");
        checked += 1;
        Ok(())
    };
    let books = [("harbour.mobi", false), ("old.prc", false), ("lamplight.azw3", true), ("lamplight-huff.mobi", true)];
    for (name, is_kf8) in books {
        let path = fixtures.join(name);
        let mut doc = engine.open(&path, layout, None)?;
        for at in (0..60_000).step_by(997) {
            let place = crate::library::mobi::place(&path, &format!("{at}:{at}:1:AA=="), is_kf8, &|| false)?.unwrap();
            found(&mut doc, place.place)?;
        }
    }
    let path = fixtures.join("lantern.kfx");
    let mut doc = engine.open(&path, layout, None)?;
    for (element, offset) in (1001..1110).flat_map(|element| [(element, 0), (element, 9)]) {
        let raw = crate::library::kfx::raw_place(element, offset, 0);
        found(&mut doc, crate::library::kfx::place(&path, &raw, &|| false)?.unwrap().place)?;
    }
    assert!(checked > 100, "{checked}");
    Ok(())
}
