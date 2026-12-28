//! Which fonts the menus list: every font Verso and the user installed, but
//! only the Kindle's own fonts named in `KINDLE_FONTS` and the Scripts
//! download's named in `SCRIPTS_FONTS` (`menu_fonts`): script fonts only over
//! a book in that script, and the chosen font always. Every font still
//! registers with crengine; this only shortens the list.

use std::path::Path;

use unicode_script::Script;
use verso_update::check::Module;

use crate::document::FontFace;

/// The row before the installed fonts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstFont {
    /// "Publisher font": the book's own fonts.
    Publisher,
    /// "Inter (default)", for the interface font; chosen as [`INTER`].
    Inter,
}

/// The name of `FirstFont::Inter`'s row.
pub const INTER: &str = "Inter";

/// Which books list a Kindle or Scripts download font.
#[derive(Clone, Copy)]
enum Listed {
    Always,
    /// Books written in this script.
    Script(Script),
    /// Chinese books in simplified or in traditional characters.
    Simplified,
    Traditional,
}

/// Whether Downloads offers more fonts to read in.
pub(crate) fn more_fonts(offers: &[Module]) -> bool {
    offers.iter().any(|module| module.has_fonts() && module.id != "fonts-scripts")
}

/// The fonts a list offers, after its first row: those for a book in
/// `language`, and `current` always.
pub(crate) fn listed_fonts(
    fonts: &[FontFace],
    first: Option<FirstFont>,
    language: &str,
    current: &str,
) -> Vec<FontFace> {
    let mut fonts = menu_fonts(fonts, &listing_folders(), language, current);
    // An installed Inter is the default row already.
    fonts.retain(|f| !(first == Some(FirstFont::Inter) && f.name.eq_ignore_ascii_case(INTER)));
    let name = match first {
        None => return fonts,
        Some(FirstFont::Publisher) => crate::document::PUBLISHER_FONT,
        Some(FirstFont::Inter) => INTER,
    };
    fonts.insert(0, FontFace { name: name.into(), file: None });
    fonts
}

/// Kindle reading families and script-specific fonts. The same directory
/// also contains interface, symbol and novelty fonts, so unknown families
/// stay out of the menus.
const KINDLE_FONTS: &[(&str, Listed)] = &[
    ("Amazon Ember", Listed::Always),
    ("Baskerville", Listed::Always),
    ("Bookerly", Listed::Always),
    ("Futura", Listed::Always),
    ("OpenDyslexic", Listed::Always),
    ("PMN Caecilia LT", Listed::Always),
    ("Palatino", Listed::Always),
    ("Diwan Muna", Listed::Script(Script::Arabic)),
    ("Noto Naskh Arabic", Listed::Script(Script::Arabic)),
    ("Sakkal Kitab", Listed::Script(Script::Arabic)),
    ("Noto Sans Hebrew", Listed::Script(Script::Hebrew)),
    ("Noto Sans Bengali", Listed::Script(Script::Bengali)),
    ("Noto Sans Devanagari", Listed::Script(Script::Devanagari)),
    ("Noto Sans Gujarati", Listed::Script(Script::Gujarati)),
    ("Noto Sans Kannada", Listed::Script(Script::Kannada)),
    ("Noto Sans Malayalam", Listed::Script(Script::Malayalam)),
    ("Noto Sans Tamil", Listed::Script(Script::Tamil)),
    ("Noto Sans Telugu", Listed::Script(Script::Telugu)),
    ("TBGothic", Listed::Script(Script::Hiragana)),
    ("TBMincho", Listed::Script(Script::Hiragana)),
    ("NotoSansKR", Listed::Script(Script::Hangul)),
    ("NotoSerifKR", Listed::Script(Script::Hangul)),
    ("STBShusong", Listed::Simplified),
    ("STHeiti", Listed::Simplified),
    ("STHeitiTC", Listed::Traditional),
    ("STSongTC", Listed::Traditional),
];

/// The Scripts download's fonts (`fonts-scripts`, `DevicePaths::script_fonts`)
/// the menus list. Verso ships the pack, so this names every family in it;
/// an unknown one is a stray file and stays out like an unknown Kindle font.
const SCRIPTS_FONTS: &[(&str, Listed)] = &[
    ("Noto Serif Armenian", Listed::Script(Script::Armenian)),
    ("Noto Serif Ethiopic", Listed::Script(Script::Ethiopic)),
    ("Noto Serif Georgian", Listed::Script(Script::Georgian)),
    ("Noto Serif Gurmukhi", Listed::Script(Script::Gurmukhi)),
    ("Noto Serif Khmer", Listed::Script(Script::Khmer)),
    ("Noto Serif Oriya", Listed::Script(Script::Oriya)),
    ("Noto Serif Sinhala", Listed::Script(Script::Sinhala)),
    ("Noto Serif Thai", Listed::Script(Script::Thai)),
    ("Padauk", Listed::Script(Script::Myanmar)),
];

/// The folders whose fonts the menus list only by a table: the Kindle's own
/// and the Scripts download's, where the device has them.
fn listing_folders() -> Vec<(&'static Path, &'static [(&'static str, Listed)])> {
    let paths = crate::platform::storage::paths();
    [(paths.system_fonts.as_deref(), KINDLE_FONTS), (paths.script_fonts.as_deref(), SCRIPTS_FONTS)]
        .into_iter()
        .filter_map(|(dir, table)| Some((dir?, table)))
        .collect()
}

/// crengine can register variants as separate families. Accept only complete
/// style words after a reading family, so a shared prefix cannot admit a
/// different font. Script entries stay exact (notably STBShusong-Bold).
fn reading_family(name: &str, family: &str) -> bool {
    const STYLES: &[&str] = &[
        "Display",
        "Text",
        "Italic",
        "Oblique",
        "Thin",
        "ExtraLight",
        "Light",
        "Regular",
        "Book",
        "Medium",
        "SemiBold",
        "DemiBold",
        "Bold",
        "ExtraBold",
        "Black",
        "Heavy",
        "Narrow",
        "Condensed",
        "Expanded",
        "SemiCondensed",
        "ExtraCondensed",
        "UltraCondensed",
        "SemiExpanded",
        "ExtraExpanded",
        "UltraExpanded",
    ];
    name == family
        || name
            .strip_prefix(family)
            .and_then(|rest| rest.strip_prefix([' ', '-']))
            .is_some_and(|style| style.split([' ', '-']).all(|word| STYLES.contains(&word)))
}

/// The fonts a menu lists, sorted by name, one row per family: every font
/// outside the `folders` (bundled, other font packs, the user's own), the
/// fonts in a folder its table lists for a book in `language` (empty: no
/// book), and `current` whatever the rules say, so a chosen font stays visible.
fn menu_fonts(
    fonts: &[FontFace],
    folders: &[(&Path, &[(&str, Listed)])],
    language: &str,
    current: &str,
) -> Vec<FontFace> {
    use crate::gfx::{is_traditional_chinese, script_for_language};
    let script = script_for_language(language);
    let chinese = |traditional| script == Some(Script::Han) && is_traditional_chinese(language) == traditional;
    let listed = |table: &[(&str, Listed)], name: &str| {
        table.iter().any(|&(family, listed)| match listed {
            Listed::Always => reading_family(name, family),
            _ if name != family => false,
            Listed::Script(s) => script == Some(s),
            Listed::Simplified => chinese(false),
            Listed::Traditional => chinese(true),
        })
    };
    let mut fonts: Vec<_> = fonts
        .iter()
        .filter(|f| {
            let file = f.file.as_deref();
            match folders.iter().find(|(dir, _)| file.is_some_and(|file| file.starts_with(dir))) {
                Some((_, table)) => f.name == current || listed(table, &f.name),
                None => true,
            }
        })
        .cloned()
        .collect();
    fonts.sort_by(|a, b| a.name.cmp(&b.name));
    fonts.dedup_by(|a, b| a.name == b.name);
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_fonts_are_offered_only_by_font_packs_to_read_in() {
        let module = |id: &str, folder: &str| Module {
            id: id.into(),
            name: String::new(),
            description: String::new(),
            download: 1,
            unpacked: 0,
            min_app: None,
            hash: String::new(),
            install: format!("verso/{folder}/{id}"),
        };
        let [words, scripts, serif] =
            [module("wordforms-ru", "wordforms"), module("fonts-scripts", "fonts"), module("fonts-serif", "fonts")];
        assert!(!more_fonts(&[words.clone(), scripts]));
        assert!(more_fonts(&[words, serif]));
    }

    #[test]
    fn kindle_reading_families_include_only_recognized_variants() {
        let dir = Path::new("/usr/java/lib/fonts");
        let names = [
            "Amazon Ember",
            "Amazon Ember Bold",
            "Amazon Ember Light",
            "Bookerly Display",
            "Futura Medium",
            "Palatino Condensed Italic",
            "Amazon Emberish",
            "Bookerly Display Symbols",
        ];
        let fonts = names.map(|name| FontFace { name: name.into(), file: Some(dir.join("f.ttf")) });
        let listed = menu_fonts(&fonts, &[(dir, KINDLE_FONTS)], "", "");
        assert_eq!(listed.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), &names[..6]);
    }

    #[test]
    fn menus_list_known_kindle_fonts_by_book_script_and_the_chosen_font() {
        let folders = [
            (Path::new("/usr/java/lib/fonts"), KINDLE_FONTS),
            (Path::new("/mnt/us/verso/fonts/scripts"), SCRIPTS_FONTS),
        ];
        let face = |name: &str, dir: &str| FontFace { name: name.into(), file: Some(Path::new(dir).join("f.ttf")) };
        let kindle = |name: &str| face(name, "/usr/java/lib/fonts");
        let fonts = [
            kindle("Bookerly"),
            kindle("Amazon Ember"),
            kindle("Ankle Biter"),
            kindle("STBShusong-Bold"),
            kindle("Noto Naskh Arabic"),
            kindle("STBShusong"),
            kindle("STSongTC"),
            kindle("TBMincho"),
            face("Literata", "/mnt/us/verso/fonts"),
            face("Literata", "/mnt/us/fonts"),
            face("Charis", "/mnt/us/verso/fonts/serif"),
            face("Noto Serif Thai", "/mnt/us/verso/fonts/scripts"),
            face("Padauk", "/mnt/us/verso/fonts/scripts"),
        ];
        let names = |language: &str, current: &str| {
            let listed = menu_fonts(&fonts, &folders, language, current);
            listed.iter().map(|f| f.name.clone()).collect::<Vec<_>>().join(", ")
        };
        let common = "Amazon Ember, Bookerly, Charis, Literata";
        for (language, current, expected) in [
            ("", "Bookerly", common),
            ("en-US", "Bookerly", common),
            ("fa", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, Noto Naskh Arabic"),
            ("zh", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, STBShusong"),
            ("zh-TW", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, STSongTC"),
            ("ja", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, TBMincho"),
            ("th", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, Noto Serif Thai"),
            ("my", "Bookerly", "Amazon Ember, Bookerly, Charis, Literata, Padauk"),
            ("", "Ankle Biter", "Amazon Ember, Ankle Biter, Bookerly, Charis, Literata"),
            ("hy", "Noto Serif Thai", "Amazon Ember, Bookerly, Charis, Literata, Noto Serif Thai"),
        ] {
            assert_eq!(names(language, current), expected, "{language} {current}");
        }
        // Without the folders (or a file) every font is listed.
        assert_eq!(menu_fonts(&fonts, &[], "", "").len(), 12);
    }
}
