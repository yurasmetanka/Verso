//! Settings search: the index, and the search under way in the frame.
//!
//! The index is a walk over the pages as they would show now
//! (`PageId::sections`): each tab, its named rows, and the deeper
//! pages and panels its rows open (in the row's place, then their rows). So a
//! new setting is found as soon as it exists, and a row its page hides
//! (Developer without developer mode, the DeepL key with Google) isn't.
//! A row's name (its label, or a longer `Row::search` name) and keywords
//! are folded as in the library's search; every word typed must start a
//! word of them. Matches by name come first, then keyword-only ones, each
//! in page order; a panel's choices found only by keyword are left out when
//! the panel, or a name in it, is found too. The names settings had before are
//! keywords. Under another language the walk runs again in English, and each
//! entry takes its English name (ranked as a name) and keywords, so the English
//! words of the user guide still find it.
//!
//! The results are rows that work where they are: a switch switches, on a
//! page kept for it (`live`), and what is in a panel opens that panel over
//! the results. Under each name is its place. Results follow
//! `SEARCH_DEBOUNCE` after the last key, so a key redraws only the field.
use std::time::Instant;

use crate::geom::Rect;
use crate::i18n::L10n;
use crate::library::search::fold;
use crate::platform::TextInput;
use crate::screens::{EventCx, SEARCH_DEBOUNCE};
use crate::store::Store;
use crate::ui::theme::Theme;
use crate::ui::widgets::{Keyboard, SearchField};

use super::model::{End, Kind, Page, Row, RowId};
use super::rows::{Form, Item, RowItem};
use super::{Env, PageId, Shape};

/// One thing search finds: a page, or a row on one.
pub(super) struct Entry {
    /// The page it opens.
    pub(super) page: PageId,
    /// The row there; None for the page itself.
    pub(super) row: Option<RowId>,
    pub(super) name: String,
    /// Its value now: a page's summary, a row's option or link value.
    value: Option<String>,
    /// It switches here, among the results.
    switches: bool,
    /// The name's words, folded.
    words: Vec<String>,
    /// Its English name's words, under another language (`index`).
    english: Vec<String>,
    keywords: Vec<String>,
}

impl Entry {
    fn page(id: PageId, store: &Store) -> Self {
        let l10n = store.l10n();
        let name = id.found_name(l10n).into_owned();
        // A page or panel is found by its row and its title too.
        let names = [id.row_name(l10n), id.title(l10n)];
        let words = words(&name).into_iter().chain(names.iter().flat_map(|name| words(name))).collect();
        Self {
            page: id,
            row: None,
            name,
            value: Some(id.summary(store)).filter(|v| !v.is_empty()),
            switches: false,
            words,
            english: Vec::new(),
            keywords: id.keywords(l10n).iter().flat_map(|k| self::words(k)).collect(),
        }
    }

    fn row(page: PageId, row: &Row, name: &str, l10n: L10n) -> Self {
        let switches = matches!(row.kind, Kind::Switch { .. }) && !row.here && page.in_frame();
        Self {
            page,
            row: Some(row.id),
            name: name.to_owned(),
            value: if switches { None } else { row.current(l10n) },
            switches,
            words: words(name),
            english: Vec::new(),
            keywords: row.keywords.iter().flat_map(|k| words(k)).collect(),
        }
    }

    /// Where it is: "Screen, Dark mode". A tab is nowhere but in Settings.
    pub(super) fn place(&self, l10n: L10n) -> Option<String> {
        let mut path = self.page.path();
        if self.row.is_none() {
            path.pop();
        }
        let place = path.iter().map(|id| id.row_name(l10n)).collect::<Vec<_>>().join(", ");
        Some(place).filter(|place| !place.is_empty())
    }

    /// 0 when every word of `query` starts a word of the name (or of the
    /// English name), 1 when it takes the keywords too, None when it doesn't
    /// match.
    fn rank(&self, query: &[&str]) -> Option<u8> {
        let starts = |words: &[String], q: &str| words.iter().any(|w| w.starts_with(q));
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

/// `text`'s words, folded, split at anything but letters and digits; a
/// word with a hyphen is also there whole, so "wifi" finds "Wi-Fi".
fn words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in fold(text).split_whitespace() {
        let pieces: Vec<&str> = part.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).collect();
        if pieces.len() > 1 {
            out.push(pieces.concat());
        }
        out.extend(pieces.into_iter().map(str::to_owned));
    }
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
        entries.push(Entry::page(id, &env.store));
        add_rows(id, t, screen, env, &mut entries);
    }
    entries
}

/// Page `id`'s rows, and the pages its links open with theirs. A page
/// under `id` whose link is hidden now
/// comes after them, so search still finds it.
fn add_rows(id: PageId, t: &Theme, screen: Rect, env: &Env, out: &mut Vec<Entry>) {
    let l10n = env.store.l10n();
    let mut linked = Vec::new();
    for row in id.sections(t, screen, env).iter().flat_map(|s| &s.rows) {
        if let Some(page) = row.opens {
            linked.push(page);
            out.push(Entry::page(page, &env.store));
            add_rows(page, t, screen, env, out);
        } else if let Some(name) = row.search_name() {
            out.push(Entry::row(id, row, name, l10n));
        }
    }
    for page in PageId::ALL.into_iter().filter(|p| p.parent() == Some(id) && !linked.contains(p)) {
        out.push(Entry::page(page, &env.store));
        add_rows(page, t, screen, env, out);
    }
}

/// The entries `query` finds, best first.
pub(super) fn find(index: &[Entry], query: &str) -> Vec<usize> {
    let folded = fold(query);
    let query: Vec<&str> = folded.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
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
    pub(super) field: SearchField,
    pub(super) keyboard: Keyboard,
    index: Vec<Entry>,
    /// What was typed when the results were found.
    query: String,
    pub(super) results: Vec<usize>,
    /// When the results follow what's typed.
    pub(super) debounce_at: Option<Instant>,
    /// The pages of the switches found: they switch there, and say how they
    /// are now.
    pub(super) live: Vec<Box<dyn Page>>,
}

impl Search {
    /// Search for `query`; with none, the keyboard is up to type one.
    pub(super) fn new(t: &Theme, screen: Rect, env: &Env, query: &str) -> Self {
        let mut field = SearchField::new(env.store.l10n().t("settings-search-placeholder"));
        field.set(query);
        let mut keyboard = Keyboard::new(&env.store);
        keyboard.visible = query.is_empty();
        let index = index(t, screen, env);
        let results = find(&index, query);
        Self { field, keyboard, index, query: query.to_owned(), results, debounce_at: None, live: Vec::new() }
    }

    pub(super) fn typing(&self) -> bool {
        self.keyboard.visible
    }

    /// Something was asked for that nothing matches.
    pub(super) fn finds_nothing(&self) -> bool {
        self.results.is_empty() && !self.query.trim().is_empty()
    }

    pub(super) fn has_query(&self) -> bool {
        !self.query.trim().is_empty()
    }

    /// The index again, for settings changed since, and the results in it;
    /// the keyboard's languages too (Keyboard languages is found from here).
    pub(super) fn reindex(&mut self, t: &Theme, screen: Rect, env: &Env) {
        self.keyboard.catch_up(t);
        self.index = index(t, screen, env);
        self.results = find(&self.index, &self.query);
    }

    /// The results for what's typed now. Whether that is something new.
    pub(super) fn apply(&mut self) -> bool {
        self.debounce_at = None;
        if self.field.value() == self.query {
            return false;
        }
        self.query = self.field.value().to_owned();
        self.results = find(&self.index, &self.query);
        true
    }

    /// Types `input`. Whether the results are new.
    pub(super) fn edit(&mut self, input: &TextInput, cx: &EventCx) -> bool {
        match input {
            TextInput::Submit | TextInput::Dismiss => {
                self.keyboard.visible = false;
                self.apply()
            }
            TextInput::Clear if self.field.edit(input) => self.apply(),
            _ => {
                if self.field.edit(input) {
                    self.debounce_at = Some(cx.now + SEARCH_DEBOUNCE);
                }
                false
            }
        }
    }

    /// The live page `id`, opened when it isn't yet.
    pub(super) fn live_page(&mut self, id: PageId, t: &Theme, screen: Rect, env: &Env) -> Option<&mut Box<dyn Page>> {
        let at = match self.live.iter().position(|page| page.id() == id) {
            Some(at) => at,
            None => {
                // Its server runs only while the page itself shows.
                let opened = id != PageId::Transfer;
                self.live.push(id.frame_page(t, screen, env, opened)?);
                self.live.len() - 1
            }
        };
        self.live.get_mut(at)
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
                if !built.iter().any(|(id, _)| *id == page)
                    && let Some(live) = self.live_page(page, t, screen, env)
                {
                    let sections = live.sections();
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
                    end: End::Arrow,
                    opens: (row.is_none() || page.shape() == Shape::Panel).then_some(page),
                },
            }));
        }
        self.results = results;
        items
    }
}
