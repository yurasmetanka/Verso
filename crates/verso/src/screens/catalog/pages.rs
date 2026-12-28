//! Where a list is in a catalog's one row of pages: the server sends it in
//! pages of its own, and each fills one or more of the screen's.

use crate::opds::feed::{ENTRY_LIMIT, Feed};

/// A page of the list, counted from 0, and how many there are, if known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Spot {
    pub(super) page: usize,
    pub(super) pages: Option<usize>,
}

/// How many screens `entries` fill, `rows` on each. An empty list is one too.
pub(super) fn screens(entries: usize, rows: usize) -> usize {
    entries.div_ceil(rows.max(1)).max(1)
}

/// Where screen `at` of `feed` is. The server's own numbers decide, else
/// `before`: the screens turned to get to this page of the server's. None
/// when neither tells.
pub(super) fn spot(feed: &Feed, before: Option<usize>, at: usize, rows: usize) -> Option<Spot> {
    let here = screens(feed.entries.len(), rows);
    let (page, pages) = match numbered(feed, rows) {
        Some((first, pages)) => (first + at, Some(pages)),
        None => (before? + at, None),
    };
    // Its last page is the list's last, whatever the server counts.
    let pages = if feed.next.is_none() { Some(page - at + here) } else { pages.map(|n| n.max(page + 1)) };
    Some(Spot { page, pages })
}

/// The screens before `feed`'s first and those of the whole list, from the
/// OpenSearch numbers. None where they are missing or don't hold.
fn numbered(feed: &Feed, rows: usize) -> Option<(usize, usize)> {
    let number = |n: Option<u64>| usize::try_from(n?).ok();
    let (total, per, start) = (number(feed.total)?, number(feed.per_page)?, number(feed.start_index)?);
    if per == 0 || total == 0 || feed.entries.len() > per {
        return None;
    }
    // What is past the limit isn't shown.
    let each = screens(per.min(ENTRY_LIMIT), rows);
    let rest = (total % per).min(ENTRY_LIMIT).div_ceil(rows.max(1));
    let all = (total / per).checked_mul(each)?.checked_add(rest)?;
    let first = (start.saturating_sub(1) / per).checked_mul(each)?;
    Some((first, all.max(1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_servers_pages_and_the_screens_are_one_row() {
        let entry = crate::opds::feed::Entry {
            id: String::new(),
            title: String::new(),
            authors: Vec::new(),
            summary: None,
            series: None,
            language: None,
            subjects: Vec::new(),
            cover: None,
            thumbnail: None,
            kind: crate::opds::feed::EntryKind::Publication { acquisitions: Vec::new() },
        };
        let feed = |entries: usize, next: bool, numbers: Option<(u64, u64, u64)>| Feed {
            entries: vec![entry.clone(); entries],
            next: next.then(|| "http://x/next".into()),
            total: numbers.map(|n| n.0),
            per_page: numbers.map(|n| n.1),
            start_index: numbers.map(|n| n.2),
            ..Feed::default()
        };
        let at = |feed: &Feed, before, at| spot(feed, before, at, 8).map(|s| (s.page + 1, s.pages));
        // 60 books, 25 to a page of the server's: 4 + 4 + 2 screens.
        assert_eq!(at(&feed(25, true, Some((60, 25, 1))), None, 0), Some((1, Some(10))));
        assert_eq!(at(&feed(25, true, Some((60, 25, 26))), None, 3), Some((8, Some(10))));
        assert_eq!(at(&feed(10, false, Some((60, 25, 51))), None, 1), Some((10, Some(10))));
        // No numbers: counted while turning, and the last page tells the end.
        assert_eq!(at(&feed(25, true, None), Some(4), 1), Some((6, None)));
        assert_eq!(at(&feed(10, false, None), Some(8), 0), Some((9, Some(10))));
        // Opened in the middle of a list, or with no start index.
        assert_eq!(at(&feed(25, true, None), None, 0), None);
        let mut lost = feed(25, true, Some((60, 25, 1)));
        lost.start_index = None;
        assert_eq!(at(&lost, None, 0), None, "never a made-up page 1");
        // Numbers that can't be right, or would overflow, don't count.
        assert_eq!(at(&feed(25, true, Some((60, 10, 1))), Some(0), 0), Some((1, None)));
        assert_eq!(at(&feed(1, true, Some((u64::MAX, 1, u64::MAX))), Some(0), 0), Some((usize::MAX, Some(usize::MAX))));
        assert_eq!(at(&feed(0, false, None), Some(0), 0), Some((1, Some(1))));
    }
}
