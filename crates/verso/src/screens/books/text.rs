//! Text for the Books screens: `status` and `reading_stats` for a book,
//! `smart_counts`, `counted` and `listed`, `folder_name`, `folder_subtitle`
//! and `folder_delete_message`, `path_tail` and `cut_name` for what is too
//! long, and `missing_message` for missing library folders.
use super::*;
use crate::i18n::L10n;
use crate::screens::format;
use fluent_bundle::FluentValue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CountNoun {
    Folder,
    Book,
    OtherFile,
    Item,
}

/// What Library says in place of books when library folders are missing.
pub(super) fn missing_message(missing: &[PathBuf], l10n: L10n) -> String {
    let paths = missing.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(" • ");
    let line1 = l10n.fmt("library-missing-folders-line1", &[("count", missing.len().into()), ("paths", paths.into())]);
    let line2 = l10n.count("library-missing-folders-hint", missing.len());
    format!("{line1}\n{line2}")
}

/// Folders and books, without a part that is zero: `"23 folders, 7 books"`,
/// `"14 books"`, `"5 folders"`, or nothing.
pub(super) fn smart_counts(folders: usize, books: usize, l10n: L10n) -> String {
    match (folders, books) {
        (0, 0) => String::new(),
        (f, 0) => counted(f, CountNoun::Folder, l10n),
        (0, b) => counted(b, CountNoun::Book, l10n),
        (f, b) => format!("{}, {}", counted(f, CountNoun::Folder, l10n), counted(b, CountNoun::Book, l10n)),
    }
}
/// The status text for Details: `New`, `34%`, `Finished · 23 Nov 2026`,
/// `Finished · 23 Nov 2026 · re-reading 34%`, `Gave up · 23 Nov 2026 · 34%`
/// (no date for books marked before dates were kept).
pub(super) fn status(state: &BookState, l10n: L10n) -> String {
    let percent = state.progress.min(10000) / 100;
    if state.did_not_finish {
        let mut text = l10n.t("library-gave-up").into_owned();
        if let Some(at) = crate::clock::LocalDateTime::at(state.status_at).filter(|_| state.status_at > 0) {
            text += &format!(" · {}", format::date(at, l10n));
        }
        if !state.position.0.is_empty() {
            text += &format!(" · {percent}%");
        }
        return text;
    }
    if !state.finished {
        return if state.position.0.is_empty() {
            l10n.t("book-status-new").into_owned()
        } else {
            format!("{percent}%")
        };
    }
    let mut text = l10n.t("book-status-finished").into_owned();
    if let Some(at) = crate::clock::LocalDateTime::at(state.status_at).filter(|_| state.status_at > 0) {
        text += &format!(" · {}", format::date(at, l10n));
    }
    if state.rereading {
        text += &format!(" · {}", l10n.fmt("book-status-rereading", &[("percent", percent.into())]));
    }
    text
}
/// The Reading stats block of Book details, from the totals cached in the
/// book's state; None until the book has recorded time or a pace. Pace
/// falls back to the time-left estimate's speed before any timed turn.
pub(super) fn reading_stats(state: &BookState, l10n: L10n) -> Option<String> {
    let stats = state.stats.clone().unwrap_or_default();
    let pace = stats.totals().words_per_min().or_else(|| {
        let chars_per_sec = state.reading_speed.as_ref()?.value()?;
        Some((chars_per_sec * 12.0).round() as u32)
    });
    if stats.read_secs == 0 && pace.is_none() {
        return None;
    }
    let mut lines = vec![l10n.t("book-stats-heading").into_owned()];
    if stats.read_secs > 0 {
        let dur = format::duration(stats.read_secs as f32, l10n);
        lines.push(l10n.fmt("book-stats-time-read", &[("duration", dur.into())]));
    }
    if let Some(pace) = pace {
        lines.push(l10n.fmt("book-stats-pace", &[("pace", pace.into())]));
    }
    if stats.read_pages > 0 {
        lines.push(l10n.fmt("book-stats-pages-read", &[("pages", stats.read_pages.into())]));
    }
    if stats.days_read > 0 {
        lines.push(l10n.fmt("book-stats-days-read", &[("days", stats.days_read.into())]));
    }
    // The day it was read on; files from before that was kept have only
    // the time, shown in the zone the Kindle is in now.
    let first = crate::stats::Day::parse(&stats.first_read_day)
        .map(|day| crate::screens::stats::long_date(day, l10n))
        .or_else(|| {
            crate::clock::LocalDateTime::at(stats.first_read)
                .filter(|_| stats.first_read > 0)
                .map(|t| format::date(t, l10n))
        });
    if let Some(first) = first {
        lines.push(l10n.fmt("book-stats-first-read", &[("date", first.into())]));
    }
    Some(lines.join("\n"))
}
/// The name to show for a folder: the store books folder shows its
/// localized name (Collections sorts it by `STORE_BOOKS_NAME`), every other
/// folder its own.
pub(super) fn folder_name(path: &std::path::Path, l10n: L10n) -> String {
    if path == std::path::Path::new(library::amazon::FOLDER) {
        l10n.t("library-amazon-books").into_owned()
    } else if files::is_store_books_folder(path) {
        l10n.t("library-store-books-folder").into_owned()
    } else {
        collections::name(path)
    }
}
/// A folder with only folders in it counts those. One with nothing listed may
/// still hold other files: it says "No books", not that it is empty.
pub(super) fn folder_subtitle(folder: &collections::Folder, l10n: L10n) -> String {
    match (folder.count, folder.children.len()) {
        (0, 0) => l10n.t("library-no-books-short").into_owned(),
        (0, children) => counted(children, CountNoun::Folder, l10n),
        (count, _) => counted(count, CountNoun::Book, l10n),
    }
}
/// What deleting a folder takes with it: its books, and what else is in it.
pub(super) fn folder_delete_message(contents: &files::Contents, l10n: L10n) -> String {
    let on = |key: &str, argument: (&'static str, FluentValue)| {
        l10n.fmt(key, &[("device", crate::platform::device_name().into()), argument])
    };
    let folders = (contents.folders > 0).then(|| counted(contents.folders, CountNoun::Folder, l10n));
    let files = (contents.other_files > 0).then(|| counted(contents.other_files, CountNoun::OtherFile, l10n));
    if contents.books == 0 && files.is_none() {
        return on("library-delete-folder-nothing", ("count", contents.folders.into()));
    }
    let rest = listed(folders.into_iter().chain(files).collect(), l10n);
    if contents.books == 0 {
        return on("library-delete-folder-files", ("items", rest.into()));
    }
    let books = on("library-delete-folder-books", ("count", contents.books.into()));
    if rest.is_empty() {
        return books;
    }
    format!("{books} {}", l10n.fmt("library-delete-folder-rest", &[("items", rest.into())]))
}
/// "1 folder", "1 folder and 4 books", "1 folder, 4 books and 2 other files".
pub(in crate::screens) fn listed(mut parts: Vec<String>, l10n: L10n) -> String {
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() {
        return last;
    }
    l10n.fmt("library-list-and", &[("first", parts.join(", ").into()), ("last", last.into())])
}
/// What `said` makes of `name`, with as much of the name as fits `width`: the
/// words around it stay whole.
pub(in crate::screens) fn cut_name(
    text: &mut crate::gfx::TextRenderer,
    style: TextStyle,
    width: i32,
    name: &str,
    said: impl Fn(&str) -> String,
) -> String {
    cut_where(name, said, |s| text.width(s, style) <= width as f32)
}

/// `cut_name` for any measure of what fits.
pub(in crate::screens) fn cut_where(
    name: &str,
    said: impl Fn(&str) -> String,
    mut fits: impl FnMut(&str) -> bool,
) -> String {
    let said = |name: &str| said(&crate::gfx::isolate_bidi(name));
    let whole = said(name);
    let cuts: Vec<usize> = name.char_indices().map(|(i, _)| i).collect();
    if cuts.is_empty() || fits(&whole) {
        return whole;
    }
    let cut = |i: usize| said(&format!("{}…", name[..cuts[i]].trim_end()));
    let (mut fitting, mut too_long) = (0, cuts.len());
    while fitting + 1 < too_long {
        let middle = (fitting + too_long) / 2;
        if fits(&cut(middle)) { fitting = middle } else { too_long = middle }
    }
    cut(fitting)
}
pub(super) fn counted(count: usize, noun: CountNoun, l10n: L10n) -> String {
    let key = match noun {
        CountNoun::Folder => "browse-count-folders",
        CountNoun::Book => "browse-count-books",
        CountNoun::OtherFile => "library-count-other-files",
        CountNoun::Item => "library-count-items",
    };
    l10n.count(key, count)
}
/// Keep the nearest parents visible; tapping a path shows its complete value.
pub(super) fn path_tail(
    text: &mut crate::gfx::TextRenderer,
    path: &str,
    style: crate::gfx::TextStyle,
    width: i32,
) -> String {
    if text.width(path, style) <= width as f32 {
        return path.into();
    }
    let chars: Vec<_> = path.char_indices().map(|(i, _)| i).chain(std::iter::once(path.len())).collect();
    let mut low = 0;
    let mut high = chars.len() - 1;
    while low < high {
        let mid = (low + high) / 2;
        if text.width(&format!("…{}", &path[chars[mid]..]), style) <= width as f32 {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    format!("…{}", &path[chars[low]..])
}
