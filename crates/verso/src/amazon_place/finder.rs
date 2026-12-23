//! Finds a page's first words in a book's own file, reading it once.
use super::visible;

/// Shorter parts of the text are tried when it isn't there whole: Verso may
/// show a reading or a note in its middle that the file has elsewhere.
const PART: usize = 12;
/// How far from the expected place a part of the text may be.
const NEAR: u64 = 5_000;
/// Text at least this long is taken wherever it is; the nearest one counts.
const LONG: usize = 24;
/// The most matches kept of one text.
const MATCH_LIMIT: usize = 50_000;

/// Gets a book's characters in order, each with where it is (`K`).
pub struct Finder<K> {
    /// The text whole, then its parts.
    searches: Vec<Search<K>>,
    total: u64,
}
struct Search<K> {
    text: Vec<char>,
    /// Visible characters of the page before it.
    skipped: u64,
    /// For each length matched, the longest shorter one it ends with.
    fallback: Vec<usize>,
    matched: usize,
    /// Where the last characters were, as many as the text has.
    last: Vec<K>,
    /// The visible characters before each match, and where it starts.
    found: Vec<(u64, K)>,
}
impl<K: Copy> Search<K> {
    fn new(text: &[char], skipped: usize) -> Self {
        let mut fallback = vec![0; text.len()];
        let mut length = 0;
        for i in 1..text.len() {
            while length > 0 && text[i] != text[length] {
                length = fallback[length - 1];
            }
            length += usize::from(text[i] == text[length]);
            fallback[i] = length;
        }
        let last = Vec::with_capacity(text.len());
        Self { text: text.to_vec(), skipped: skipped as u64, fallback, matched: 0, last, found: Vec::new() }
    }
    /// `index`: the visible characters before `c`.
    fn push(&mut self, c: char, at: K, index: u64) {
        let length = self.text.len();
        if self.last.len() < length {
            self.last.push(at);
        } else {
            self.last[(index % length as u64) as usize] = at;
        }
        while self.matched > 0 && c != self.text[self.matched] {
            self.matched = self.fallback[self.matched - 1];
        }
        self.matched += usize::from(c == self.text[self.matched]);
        if self.matched == length {
            self.matched = self.fallback[length - 1];
            if self.found.len() < MATCH_LIMIT {
                let start = index + 1 - length as u64;
                self.found.push((start, self.last[(start % length as u64) as usize]));
            }
        }
    }
    fn nearest(&self, expected: u64, within: u64) -> Option<K> {
        let expected = expected + self.skipped;
        let distance = |&(at, _): &(u64, K)| at.abs_diff(expected);
        let nearest = self.found.iter().min_by_key(|found| distance(found))?;
        (distance(nearest) <= within).then_some(nearest.1)
    }
}
impl<K: Copy> Finder<K> {
    /// `text`: the page's first words; only what's [`visible`] counts.
    pub fn new(text: &str) -> Self {
        let text: Vec<char> = text.chars().filter(|&c| visible(c)).take(super::TEXT_LENGTH).collect();
        let parts = text.as_chunks::<PART>().0.iter().enumerate().map(|(i, part)| Search::new(part, i * PART));
        let whole = (!text.is_empty()).then(|| Search::new(&text, 0));
        Self { searches: whole.into_iter().chain(parts).collect(), total: 0 }
    }
    pub fn push(&mut self, c: char, at: K) {
        if visible(c) {
            self.searches.iter_mut().for_each(|search| search.push(c, at, self.total));
            self.total += 1;
        }
    }
    /// Where the text is, nearest to `percent` (0–1) of the book.
    pub fn best(&self, percent: f64) -> Option<K> {
        let expected = (percent.clamp(0.0, 1.0) * self.total as f64) as u64;
        self.searches.iter().enumerate().find_map(|(i, search)| {
            let anywhere = i == 0 && search.text.len() >= LONG;
            search.nearest(expected, if anywhere { u64::MAX } else { NEAR })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(book: &str, text: &str, percent: f64) -> Option<usize> {
        let mut finder = Finder::new(text);
        book.char_indices().for_each(|(at, c)| finder.push(c, at));
        finder.best(percent)
    }

    #[test]
    fn a_text_is_found_where_it_starts_spaces_aside() {
        let book = "One two. Три  чотири\u{AD}п'ять, six seven eight nine ten eleven twelve.";
        for start in ["One", "Три", "чотири", "six", "eleven", "twelve."] {
            let at = book.find(start).unwrap();
            assert_eq!(find(book, &book[at..].replace(' ', "\n"), 0.5), Some(at), "{start}");
        }
        assert_eq!(find(book, "thirteen", 0.5), None);
        assert_eq!(find(book, " ", 0.5), None);
        assert_eq!(find("", "One", 0.5), None);
    }

    #[test]
    fn the_nearest_of_repeated_texts_counts() {
        let verse = "Over and over again the very same verse is sung. ";
        let book = verse.repeat(20);
        for repeat in [0, 7, 19] {
            let percent = repeat as f64 / 20.0;
            assert_eq!(find(&book, verse, percent), Some(repeat * verse.len()), "{repeat}");
        }
        // Overlapping itself.
        assert_eq!(find("aabaabaab", "aabaab", 1.0), Some(3));
    }

    #[test]
    fn a_part_is_enough_only_near_the_place() {
        let filler = "abcdefghij ".repeat(2_000);
        let book = format!("{filler}The harbour lights went out one by one. {filler}");
        let page = "The harbour (a note) lights went out one by one.";
        let at = book.find("ights went out").unwrap();
        assert!(find(&book, page, 0.5).is_some_and(|found| found.abs_diff(at) < 24));
        assert_eq!(find(&book, page, 0.0), None, "too far away");
    }
}
