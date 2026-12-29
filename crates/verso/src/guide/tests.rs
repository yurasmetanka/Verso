//! How the guide is read, on short texts, and that `docs/user-guide.md` keeps
//! to what reading it needs.
use super::*;

const FILE: &str = include_str!("../../../../docs/user-guide.md");

/// Everything a device can have, for the whole text but for `web`.
const ALL: Device = Device { kobo: true, page_buttons: true, auto_rotate: true, color: true, frame_tap: true };

fn read(text: &str) -> Vec<Item> {
    items(text, &|slug| slug != "nowhere")
}

/// Each item's text, in the marks of its kind.
fn plain(text: &str) -> Vec<String> {
    let mark = |item: &Item| match item.kind {
        Kind::Bullet => format!("{}- ", "  ".repeat(item.depth - 1)),
        Kind::Step => format!("{}# ", "  ".repeat(item.depth - 1)),
        Kind::Heading | Kind::Paragraph => "  ".repeat(item.depth),
    };
    read(text).iter().map(|item| mark(item) + &item.text).collect()
}

#[test]
fn marked_text_shows_only_where_it_applies() {
    let kobo = Device { kobo: true, ..Device::default() };
    for (text, on_kindle, on_kobo) in [
        ("a\n<!-- only:kobo -->\nb\n<!-- end -->\nc\n", "a\nc\n", "a\nb\nc\n"),
        ("a<!-- only:kobo --> or b<!-- end -->.\n", "a.\n", "a or b.\n"),
        // Around an item in a list, which stays one list.
        ("- a\n  <!-- only:kobo -->\n- b\n  <!-- end -->\n- c\n", "- a\n- c\n", "- a\n- b\n- c\n"),
        // Over the end of a line, and one inside another.
        ("a<!-- only:kobo --> b\nc<!-- end --> d\n", "a d\n", "a b\nc d\n"),
        ("- a<!-- only:kobo --> b\n  c<!-- end -->\n- d\n", "- a\n- d\n", "- a b\n  c\n- d\n"),
        ("<!-- only:web -->\na\n<!-- only:kobo -->\nb\n<!-- end -->\nc\n<!-- end -->\nd\n", "d\n", "d\n"),
        ("<!-- a remark --> a\n", "<!-- a remark --> a\n", "<!-- a remark --> a\n"),
    ] {
        let shown = [Device::default(), kobo].map(|device| for_device(text, device));
        assert_eq!(shown, [on_kindle, on_kobo], "{text:?}");
    }
}

#[test]
fn a_guide_has_chapters_and_their_parts() {
    let text = "# Guide\nAbout.\n## One\nText.\n## Two\n### A part\nIts text.\n```\n## not one\n```\n\
        ### B's `part`\nMore.\n## Three\n<!-- only:web -->\nNot here.\n<!-- end -->\n";
    let guide = Guide::of(text, Device::default());
    let names = |sections: &[Section]| sections.iter().map(|s| s.slug.clone()).collect::<Vec<_>>();
    assert_eq!(names(&guide.chapters), ["one", "two"], "a chapter without a text here is left out");
    assert_eq!(names(&guide.chapters[1].parts), ["a-part", "bs-part"]);
    let found = |slug| guide.find(slug).map(|(at, chapter)| (at.title.as_str(), chapter.map(|c| c.title.as_str())));
    assert_eq!(found("two"), Some(("Two", None)));
    assert_eq!(found("a-part"), Some(("A part", Some("Two"))));
    assert_eq!((found("three"), found("not-one")), (None, None));
}

#[test]
fn text_becomes_paragraphs_and_list_items() {
    let text = "One\nline.\n\n- a\n  - b\n\n    More of b.\n- c\n\n3. d\n4. e\n\n\
        | Head | What |\n|---|---|\n| x | **y** |\n| z | w |\n\n![A picture](p.png)\n";
    assert_eq!(
        plain(text),
        ["One line.", "- a", "  - b", "    More of b.", "- c", "# 3. d", "# 4. e", "- x: y", "- z: w", "A picture"],
    );
}

#[test]
fn links_inside_the_guide_are_kept_and_others_are_words() {
    let text = "See **[a *part*](#part)**, [gone](#nowhere) and [a site](https://example.org).";
    let [item] = &read(text)[..] else { panic!("one paragraph") };
    assert_eq!(item.text, "See a part, gone and a site.");
    assert_eq!(item.links, [(4..10, "part".to_owned())]);
    let link = SpanStyle::BOLD.union(SpanStyle::UNDERLINE);
    let spans: Vec<_> = item.spans.iter().map(|s| (s.bytes.clone(), s.style)).collect();
    assert_eq!(spans, [(4..6, link), (6..10, link.union(SpanStyle::ITALIC))]);
}

/// The marks of the file: names that are known, each one closed, and none in
/// the middle of a paragraph that GitHub would end there.
#[test]
fn the_files_marks_are_right() {
    let mut open = 0;
    for (i, line) in FILE.lines().enumerate() {
        let (mut rest, mut marks) = (line, 0);
        while let Some((_, mark, after)) = next_mark(rest) {
            match mark {
                Some(name) => {
                    assert!(ALL.has(name).is_some(), "line {}: only:{name}", i + 1);
                    open += 1;
                }
                None => open -= 1,
            }
            assert!((0..=2).contains(&open), "line {}", i + 1);
            (rest, marks) = (after, marks + 1);
        }
        assert_eq!(line.matches("<!--").count(), marks, "line {}: a comment that isn't a mark", i + 1);
        let alone = marks == 1 && line.trim_start().starts_with("<!--") && rest.is_empty();
        assert!(alone || !line.trim_start().starts_with("<!--"), "line {}: a mark starts it", i + 1);
        assert!(!line.starts_with("#### "), "line {}: smaller than a part", i + 1);
        assert!(!line.contains(|c| c >= '\u{1F000}'), "line {}: Verso has no font with that symbol", i + 1);
    }
    assert_eq!(open, 0, "a mark isn't closed");
}

/// Every link of the file reaches a heading, also those in what only GitHub
/// shows, and what each device shows has the shape the pages need.
#[test]
fn the_files_chapters_and_links_are_right() {
    // Without the marks: as on GitHub.
    let whole: String =
        FILE.lines().filter(|l| next_mark(l).is_none() || !l.starts_with("<!--")).map(|l| format!("{l}\n")).collect();
    let mut slugs: Vec<_> = whole
        .lines()
        .filter_map(|l| l.strip_prefix('#'))
        .map(|l| crate::markdown::heading_slug(l.trim_start_matches('#').trim()))
        .collect();
    for (at, _) in whole.match_indices("](#") {
        let slug = whole[at + 3..].split(')').next().unwrap();
        assert!(slugs.iter().any(|s| s == slug), "no heading for #{slug}");
    }
    let count = slugs.len();
    slugs.sort();
    slugs.dedup();
    assert_eq!(slugs.len(), count, "two headings have one name");

    for device in [ALL, Device::default()] {
        let guide = Guide::of(FILE, device);
        assert!(guide.chapters.len() >= 10);
        for chapter in &guide.chapters {
            assert!(
                chapter.parts.is_empty() || chapter.text.trim().is_empty(),
                "{}: both parts and text",
                chapter.title
            );
            for section in std::iter::once(chapter).chain(&chapter.parts) {
                assert!(!section.title.contains(['*', '`', '[', '<']), "{}: shown as it is written", section.title);
                for item in section.items(&|slug| guide.find(slug).is_some()) {
                    assert!(
                        !item.text.contains("<!--") && !item.text.contains("**"),
                        "{}: {}",
                        section.title,
                        item.text
                    );
                    assert!(!item.text.contains(" - "), "{}: two items in one: {}", section.title, item.text);
                    assert!(item.text.starts_with(|c: char| !c.is_whitespace()), "{}: {:?}", section.title, item.text);
                }
            }
        }
    }
}

/// A Kindle without page buttons, a motion sensor or colours leaves out what is
/// about those, how to install Verso, and Kobo.
#[test]
fn a_device_leaves_out_what_it_doesnt_have() {
    let text = |device| {
        let guide = Guide::of(FILE, device);
        let sections = guide.chapters.iter().flat_map(|c| std::iter::once(c).chain(&c.parts));
        sections.flat_map(|s| s.items(&|_| true)).map(|item| item.text + "\n").collect::<String>().to_lowercase()
    };
    let (kindle, all) = (text(Device::default()), text(ALL));
    for words in [
        "kobo",
        "tolino",
        "page-turn button",
        "swap page buttons",
        "swap keys",
        "auto-rotate",
        "colorsoft or a",
        "colours are kept",
    ] {
        assert!(all.contains(words) && !kindle.contains(words), "{words}");
    }
    assert!(!all.contains("uninstall"));
    assert!(kindle.contains("automatic brightness") && kindle.contains("light sensor"));
}

#[test]
fn what_the_guide_left_as_a_book_is_removed_once() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("data"));
    let cache = dir.path().join("cache");
    std::fs::create_dir(&cache).unwrap();
    let put = |name: &str| std::fs::write(cache.join(name), "x").unwrap();
    let left = || {
        let mut names: Vec<_> =
            std::fs::read_dir(&cache).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    };
    let kept = ["my-user-guide.md.1.2.cr3", "user-guide.md.txt"];
    kept.iter().for_each(|name| put(name));
    put("user-guide.md.3f2a.0001.cr3");
    // Someone who never opened it, with a book of theirs of the same file name.
    forget_book(&store, Some(&cache));
    assert_eq!(left().len(), 3);
    store.save_book(BOOK, &Default::default()).unwrap();
    store.save_book("another", &Default::default()).unwrap();
    forget_book(&store, Some(&cache));
    assert_eq!(left(), kept);
    assert_eq!((store.has_book(BOOK), store.has_book("another")), (false, true));
}
