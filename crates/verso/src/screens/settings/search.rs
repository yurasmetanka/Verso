//! Settings search: the index, and the search under way in the frame.
//!
//! The index is a walk over the pages as they would show now
//! (`PageId::sections`): each tab, its named rows, and the deeper
//! pages and panels its rows open (in the row's place, then their rows). So a
//! new setting is found as soon as it exists, and a row its page hides
//! (Developer without developer mode, the DeepL key with Google) isn't.
//!
//! Each thing is there once, by the name it has on its page: its label, or the
//! heading of a choice without one. A panel's row that has neither, or only
//! says "On" or the panel's own name, is the panel: what finds the row finds
//! the panel (`is_whole_panel`).
//!
//! The words of that name, of a longer one that says it all (`Row::search`,
//! `PageId::found_name`) and the keywords are folded as in the library's
//! search; every word typed must start a word of them, and both can be plural
//! (`singular`). Matches by name come first, then keyword-only ones, each
//! in page order; a panel's choices found only by keyword are left out when
//! the panel, or a name in it, is found too. The names settings had before are
//! keywords. Under another language the walk runs again in English, and each
//! entry takes its English name (ranked as a name) and keywords, so the English
//! words of the user guide still find it.
//!
//! The results are rows that work where they are: a switch switches, on a
//! page kept for it (`live`), and what is in a panel opens that panel over
//! the results. Under each name is its place, down to the heading it is under. The field and its keyboard are
//! a `Finder`.
use crate::geom::Rect;
use crate::i18n::L10n;
use crate::library::search::fold;
use crate::store::Store;
use crate::ui::theme::Theme;
use crate::ui::widgets::SearchField;

use super::finder::Finder;
use super::model::{End, Kind, Page, Row, RowId, Section};
use super::rows::{Form, Item, RowItem};
use super::{Env, PageId, Shape};

/// One thing search finds: a page, or a row on one.
pub(super) struct Entry {
    /// The page it opens.
    pub(super) page: PageId,
    /// The row there; None for the page itself.
    pub(super) row: Option<RowId>,
    pub(super) name: String,
    /// The heading it is under on its page.
    heading: Option<String>,
    /// Its value now: a page's summary, a row's option or link value.
    value: Option<String>,
    /// It switches here, among the results.
    switches: bool,
    /// A tap does it at once, here, and opens nothing.
    acts: bool,
    /// The name's words, folded.
    words: Vec<String>,
    /// Its English name's words, under another language (`index`).
    english: Vec<String>,
    keywords: Vec<String>,
}

impl Entry {
    /// The page `id`, whose link is under `heading`.
    fn page(id: PageId, heading: Option<&str>, store: &Store) -> Self {
        let l10n = store.l10n();
        let name = id.row_name(l10n).into_owned();
        // A page or panel is found by its row, its title and what it is in full.
        let names = [&name, id.title(l10n).as_ref(), id.found_name(l10n).as_ref()].map(words).concat();
        Self {
            page: id,
            row: None,
            name,
            heading: heading.map(str::to_owned),
            value: Some(id.summary(store)).filter(|v| !v.is_empty()),
            switches: false,
            acts: false,
            words: names,
            english: Vec::new(),
            keywords: id.keywords(l10n).iter().flat_map(|k| words(k)).collect(),
        }
    }

    /// A row of `page` that is found, under `heading`.
    fn row(page: PageId, row: &Row, heading: Option<&str>, l10n: L10n) -> Option<Self> {
        let full = row.search_name()?;
        let switches = matches!(row.kind, Kind::Switch { .. }) && !row.here;
        // On a deeper page it is done there, in sight (`SettingsFrame::on_row`).
        let acts = page.shape() == Shape::Tab && row.look.end == End::Nothing;
        let label = Some(row.label.as_str()).filter(|label| !label.is_empty());
        let name = label.or(heading).unwrap_or(full);
        Some(Self {
            page,
            row: Some(row.id),
            name: name.to_owned(),
            heading: label.and(heading).map(str::to_owned),
            value: if switches { None } else { row.current(l10n) },
            switches,
            acts,
            words: [name, full].map(words).concat(),
            english: Vec::new(),
            keywords: row.keywords.iter().flat_map(|k| words(k)).collect(),
        })
    }

    /// Where it is: "Screen, Dark mode, Pictures". A tab is nowhere but in
    /// Settings.
    pub(super) fn place(&self, l10n: L10n) -> Option<String> {
        let mut path = self.page.path();
        if self.row.is_none() {
            path.pop();
        }
        let mut names: Vec<_> = path.iter().map(|id| id.row_name(l10n)).collect();
        names.extend(self.heading.as_deref().map(Into::into));
        let place = crate::screens::format::comma_list(names.into_iter().map(Into::into), l10n);
        Some(place).filter(|place| !place.is_empty())
    }

    /// 0 when every word of `query` starts a word of the name (or of the
    /// English name), 1 when it takes the keywords too, None when it doesn't
    /// match.
    fn rank(&self, query: &[Asked]) -> Option<u8> {
        let starts = |words: &[String], q: &Asked| words.iter().any(|w| q.starts(w));
        if query.iter().all(|q| starts(&self.words, q)) || query.iter().all(|q| starts(&self.english, q)) {
            Some(0)
        } else if query.iter().all(|q| starts(&self.words, q) || starts(&self.english, q) || starts(&self.keywords, q))
        {
            Some(1)
        } else {
            None
        }
    }
}

/// A word typed: as it is, and in the singular.
struct Asked<'a> {
    word: &'a str,
    singular: Option<String>,
}

impl Asked<'_> {
    fn starts(&self, word: &str) -> bool {
        word.starts_with(self.word) || self.singular.as_deref().is_some_and(|one| word.starts_with(one))
    }
}

/// An English plural's singular: "dictionaries" is "dictionary". What only
/// looks like a plural gives no word, which does no harm.
fn singular(word: &str) -> Option<String> {
    if word.chars().count() < 4 {
        return None;
    }
    if let Some(stem) = word.strip_suffix("ies") {
        return Some(format!("{stem}y"));
    }
    if ["sses", "xes", "ches", "shes"].iter().any(|end| word.ends_with(end)) {
        return word.strip_suffix("es").map(str::to_owned);
    }
    if ["ss", "us", "is"].iter().any(|end| word.ends_with(end)) {
        return None;
    }
    word.strip_suffix('s').map(str::to_owned)
}

/// `text`'s words, folded, split at anything but letters and digits; a
/// word with a hyphen is also there whole, so "wifi" finds "Wi-Fi", and a
/// plural in the singular too.
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in fold(text).split_whitespace() {
        let pieces: Vec<&str> = part.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
        if pieces.len() > 1 {
            out.push(pieces.concat());
        }
        out.extend(pieces.into_iter().map(str::to_owned));
    }
    let singulars: Vec<_> = out.iter().filter_map(|word| singular(word)).collect();
    out.extend(singulars);
    out
}

/// Every page, panel and named row, in page order.
pub(super) fn index(t: &Theme, screen: Rect, env: &Env) -> Vec<Entry> {
    let mut entries = walk(t, screen, env);
    if env.store.l10n() != L10n::english() {
        let english = Env { store: env.store.with_l10n(L10n::english()), ..env.clone() };
        let mut words: std::collections::HashMap<_, (Vec<String>, Vec<String>)> = Default::default();
        for entry in walk(t, screen, &english) {
            let (name, keywords) = words.entry((entry.page, entry.row)).or_default();
            name.extend(entry.words);
            keywords.extend(entry.keywords);
        }
        for entry in &mut entries {
            if let Some((name, keywords)) = words.get(&(entry.page, entry.row)) {
                entry.english.extend(name.iter().cloned());
                entry.keywords.extend(keywords.iter().cloned());
            }
        }
    }
    entries
}

/// `index` in the store's language only.
fn walk(t: &Theme, screen: Rect, env: &Env) -> Vec<Entry> {
    let mut entries = Vec::new();
    for id in PageId::TABS {
        entries.push(Entry::page(id, None, &env.store));
        add_rows(id, t, screen, env, &mut entries);
    }
    entries
}

/// Whether `row` is all that its panel is about, not one thing of several: it
/// shows no name of its own, only "On" or the panel's.
fn is_whole_panel(id: PageId, row: &Row, section: &Section, l10n: L10n) -> bool {
    let names_nothing = row.label.is_empty() && section.label.is_none();
    let repeats =
        [l10n.t("dicts-dictionary-on"), id.title(l10n), id.row_name(l10n)].iter().any(|name| *name == row.label);
    id.shape() == Shape::Panel && (names_nothing || repeats)
}

/// Page `id`'s rows, after its own entry, and the pages its links open with
/// theirs. A page under `id` whose link is hidden now
/// comes after them, so search still finds it.
fn add_rows(id: PageId, t: &Theme, screen: Rect, env: &Env, out: &mut Vec<Entry>) {
    let l10n = env.store.l10n();
    let own = out.len() - 1;
    let mut linked = Vec::new();
    for section in &id.sections(t, screen, env) {
        let heading = section.label.as_deref();
        for row in &section.rows {
            if let Some(page) = row.opens {
                linked.push(page);
                out.push(Entry::page(page, heading, &env.store));
                add_rows(page, t, screen, env, out);
                continue;
            }
            let Some(entry) = Entry::row(id, row, heading, l10n) else { continue };
            if is_whole_panel(id, row, section, l10n) {
                out[own].words.extend(entry.words);
                out[own].keywords.extend(entry.keywords);
            } else {
                out.push(entry);
            }
        }
    }
    for page in PageId::ALL.into_iter().filter(|p| p.parent() == Some(id) && !linked.contains(p)) {
        out.push(Entry::page(page, None, &env.store));
        add_rows(page, t, screen, env, out);
    }
}

/// The entries `query` finds, best first.
pub(super) fn find(index: &[Entry], query: &str) -> Vec<usize> {
    let folded = fold(query);
    let asked = folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let query: Vec<_> = asked.map(|word| Asked { word, singular: singular(word) }).collect();
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u8, usize)> =
        index.iter().enumerate().filter_map(|(i, entry)| Some((entry.rank(&query)?, i))).collect();
    // What a panel has under a better match in it only repeats that one: its
    // choices share its keywords.
    let better = |rank: u8, i: usize| {
        let same =
            |&(other, j): &(u8, usize)| index[j].page == index[i].page && (other < rank || index[j].row.is_none());
        rank > 0 && index[i].row.is_some() && index[i].page.shape() == Shape::Panel && found.iter().any(same)
    };
    found = found.iter().copied().filter(|&(rank, i)| !better(rank, i)).collect();
    found.sort_unstable();
    found.into_iter().map(|(_, i)| i).collect()
}

/// A search under way.
pub(super) struct Search {
    pub(super) finder: Finder,
    index: Vec<Entry>,
    pub(super) results: Vec<usize>,
    /// The pages of the switches found: they switch there, and say how they
    /// are now.
    pub(super) live: Vec<Box<dyn Page>>,
}

impl Search {
    /// Search for `query`; with none, the keyboard is up to type one.
    pub(super) fn new(t: &Theme, screen: Rect, env: &Env, query: &str) -> Self {
        let field = SearchField::new(env.store.l10n().t("settings-search-placeholder"));
        let index = index(t, screen, env);
        let results = find(&index, query);
        Self { finder: Finder::new(&env.store, field, query), index, results, live: Vec::new() }
    }

    /// Something was asked for that nothing matches.
    pub(super) fn finds_nothing(&self) -> bool {
        self.results.is_empty() && self.finder.has_query()
    }

    /// The index again, for settings changed since, and the results in it;
    /// the keyboard's languages too (Keyboard languages is found from here).
    pub(super) fn reindex(&mut self, t: &Theme, screen: Rect, env: &Env) {
        self.finder.catch_up(t);
        self.index = index(t, screen, env);
        self.find();
    }

    /// The results for what was typed.
    pub(super) fn find(&mut self) {
        self.results = find(&self.index, self.finder.query());
    }

    /// The live page `id`, opened when it isn't yet.
    pub(super) fn live_page(&mut self, id: PageId, t: &Theme, screen: Rect, env: &Env) -> &mut Box<dyn Page> {
        let at = match self.live.iter().position(|page| page.id() == id) {
            Some(at) => at,
            None => {
                // Its server runs only while the page itself shows.
                let opened = id != PageId::Transfer;
                self.live.push(id.frame_page(t, screen, env, opened));
                self.live.len() - 1
            }
        };
        &mut self.live[at]
    }

    /// The results as rows.
    pub(super) fn items(&mut self, t: &Theme, screen: Rect, env: &Env) -> Vec<Item> {
        let l10n = env.store.l10n();
        let mut built: Vec<(PageId, Vec<RowItem>)> = Vec::new();
        let results = std::mem::take(&mut self.results);
        let mut items = Vec::new();
        for &i in &results {
            let (page, row, switches) = (self.index[i].page, self.index[i].row, self.index[i].switches);
            let now = if switches {
                if !built.iter().any(|(id, _)| *id == page) {
                    let sections = self.live_page(page, t, screen, env).sections();
                    built.push((page, sections.iter().flat_map(|s| &s.rows).map(|r| RowItem::new(page, r)).collect()));
                }
                let rows = built.iter().find(|(id, _)| *id == page).map(|(_, rows)| rows);
                rows.and_then(|rows| rows.iter().find(|r| r.id == row)).cloned()
            } else {
                None
            };
            let entry = &self.index[i];
            let sub = entry.place(l10n);
            items.push(Item::Row(match now {
                Some(now) => RowItem {
                    name: entry.name.clone(),
                    sub,
                    dot: false,
                    grip: false,
                    split: false,
                    indent: false,
                    joined: false,
                    ..now
                },
                None => RowItem {
                    page,
                    id: row,
                    form: Form::Row,
                    name: entry.name.clone(),
                    sub,
                    value: entry.value.clone(),
                    switch: None,
                    enabled: true,
                    gray: false,
                    dot: false,
                    grip: false,
                    split: false,
                    indent: false,
                    low: false,
                    joined: false,
                    end: if entry.acts { End::Nothing } else { End::Arrow },
                    opens: (row.is_none() || page.shape() == Shape::Panel).then_some(page),
                },
            }));
        }
        self.results = results;
        items
    }
}
