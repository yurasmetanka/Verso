//! What Home shows about the page a book was left on without opening the
//! book: saved with each presented position (`BookState::reading_info`) and
//! copied into `home.json`. Counts and durations are kept as numbers and
//! worded when drawn, so a language change needs no reopening.
use serde::{Deserialize, Serialize};

/// Every field defaults: one added later must not make an older
/// `books/<id>.json` unreadable.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReadingInfo {
    /// The chapter's name as the bars split it: the head gives way first.
    pub chapter_head: String,
    pub chapter_tail: String,
    /// Main pages left in the chapter.
    pub left: usize,
    pub chapter_page: String,
    pub page_total: String,
    pub book_page: Option<String>,
    pub chapter_minutes: Option<u64>,
    pub book_minutes: Option<u64>,
    /// The minutes come from a typical reading speed, not yet the reader's.
    pub estimated: bool,
    /// Main pages read, this one too, and how many there are. 0 in saves from
    /// before they were kept: `pages` reads them from `page_total`.
    pub main_page: usize,
    pub main_pages: usize,
    /// The Contents entries on the chapter bar, at most `MAX_MARKS`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<ChapterMark>,
}

/// Where a Contents entry starts, in hundredths of a percent of the book, and
/// its level from 1. Whole numbers and a tuple: a record holds many of them.
pub type ChapterMark = (u16, u8);

impl ReadingInfo {
    /// Longest chapter part kept: `home.json` has a size limit, and some
    /// broken Contents hold whole paragraphs.
    pub const MAX_CHARS: usize = 512;
    /// Most marks kept. A bar has room for far fewer pieces, and shows none
    /// of a level that has this many.
    pub const MAX_MARKS: usize = 128;

    /// `marks` within `MAX_MARKS`: the deepest levels go first, as they do on
    /// the bar.
    pub fn capped_marks(mut marks: Vec<ChapterMark>) -> Vec<ChapterMark> {
        while marks.len() > Self::MAX_MARKS {
            let deepest = marks.iter().map(|m| m.1).max().unwrap_or(0);
            if marks.iter().all(|m| m.1 == deepest) {
                marks.truncate(Self::MAX_MARKS);
            } else {
                marks.retain(|m| m.1 < deepest);
            }
        }
        marks
    }

    /// The page and how many there are, both from 1.
    pub fn pages(&self) -> Option<(usize, usize)> {
        let kept = (self.main_page, self.main_pages);
        let shown = || {
            let (page, pages) = self.page_total.split_once('/')?;
            Some((page.trim().parse().ok()?, pages.trim().parse().ok()?))
        };
        let (page, pages) = if kept.1 > 0 { kept } else { shown()? };
        (page > 0 && pages > 0).then_some((page.min(pages), pages))
    }

    /// The chapter's name, unless it is only the title of the book: that is
    /// what a page outside every chapter has.
    pub fn chapter(&self, title: &str) -> Option<(&str, &str)> {
        let named = !(self.chapter_head.trim().is_empty() && self.chapter_tail.trim().is_empty());
        let book = self.chapter_tail.is_empty() && self.chapter_head.trim() == title.trim();
        (named && !book).then_some((self.chapter_head.as_str(), self.chapter_tail.as_str()))
    }

    /// These details, with what waits for the text map taken from `old`, an
    /// earlier save of the same position: closing a book before the map
    /// arrives must not lose them.
    pub fn or(mut self, old: &Self) -> Self {
        if self.book_minutes.is_none() {
            self.chapter_minutes = old.chapter_minutes;
            self.book_minutes = old.book_minutes;
            self.estimated = old.estimated;
        }
        self.book_page = self.book_page.or_else(|| old.book_page.clone());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_come_from_older_saves_too() {
        let old = |total: &str| ReadingInfo { page_total: total.into(), ..Default::default() }.pages();
        assert_eq!(old("41 / 320"), Some((41, 320)));
        assert_eq!(old("[2 / 5]"), None, "a hidden page has no number of its own");
        assert_eq!(old(""), None);
        let new = ReadingInfo { page_total: "41 / 320".into(), main_page: 40, main_pages: 300, ..Default::default() };
        assert_eq!(new.pages(), Some((40, 300)));
    }

    #[test]
    fn too_many_marks_lose_the_deepest_level_first() {
        let part = |i: u16| (i * 2000, 1);
        let mut marks: Vec<ChapterMark> = (0..5).map(part).collect();
        marks.extend((0..200).map(|i| (i * 50, 2)));
        assert_eq!(ReadingInfo::capped_marks(marks), (0..5).map(part).collect::<Vec<_>>());
        let flat: Vec<ChapterMark> = (0..500).map(|i| (i * 20, 1)).collect();
        assert_eq!(ReadingInfo::capped_marks(flat).len(), ReadingInfo::MAX_MARKS);
    }
}
