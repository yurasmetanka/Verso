//! Resolving the saved entries for the current layout, and what that
//! says about a page.

use super::*;

impl State {
    pub fn resolve(&mut self, generation: u64, worker: &Worker) {
        self.resolve_with(generation, &mut |c| worker.send(c));
    }
    pub(super) fn resolve_with(&mut self, generation: u64, send: &mut dyn FnMut(Command)) {
        if !self.ready {
            return;
        }
        let msg = self.l10n.t("notes-import-highlights-changed");
        self.invalidate_import(&msg);
        // The book thread drops a request from an older layout unanswered,
        // and a reply under an older resolution would be dropped here anyway.
        self.bookmark_request = None;
        self.resolving = true;
        self.revision += 1;
        self.keep_places();
        self.placed_in = generation;
        send(Command::Resolve {
            generation,
            revision: self.revision,
            records: self.collection.records.clone(),
            fingerprint: self.fingerprint(),
            preview: false,
        });
    }
    /// The open book's content fingerprint, once loaded.
    pub(super) fn fingerprint(&self) -> String {
        self.service.as_ref().map(|w| w.book.fingerprint.clone()).unwrap_or_default()
    }
    /// The saved index of highlight `number`, counting highlights only in
    /// saved order (what `Page::annotations` holds).
    pub fn highlight(&self, number: usize) -> Option<usize> {
        self.collection
            .records
            .iter()
            .enumerate()
            .filter(|(_, a)| a.kind == Kind::Highlight)
            .nth(number)
            .map(|(i, _)| i)
    }
    /// Whether a page rendered under `revision` paints the current records'
    /// highlights. Never while a resolution runs: their numbers may change.
    pub fn paints_current(&self, revision: u64) -> bool {
        !self.resolving && revision == self.painted
    }
    /// Whether a resolved highlight covers `page` in the current layout.
    pub fn highlighted(&self, page: usize) -> bool {
        self.resolved.iter().any(|e| {
            e.page.is_some_and(|first| (first..=e.last).contains(&page))
                && self.collection.records.get(e.index).is_some_and(|a| a.kind == Kind::Highlight)
        })
    }
    /// The saved entries are still loading or being checked for this layout
    /// (the bookmark button is dimmed meanwhile).
    pub fn checking(&self) -> bool {
        !self.ready || self.resolving
    }
    /// The page of each saved entry in the current layout, by saved index;
    /// None while locating and for unresolved entries.
    pub fn pages(&self) -> Vec<Option<usize>> {
        let mut pages = vec![None; self.collection.records.len()];
        if !self.resolving {
            for e in &self.resolved {
                if let Some(p) = pages.get_mut(e.index) {
                    *p = e.page;
                }
            }
        }
        pages
    }
    /// The page of the entry `index` for `can_jump`'s question: its resolved
    /// page in this layout, when one is known.
    pub(in crate::screens::reader) fn pages_of(&self, index: usize) -> Option<usize> {
        self.resolved.iter().find(|e| e.index == index).and_then(|e| e.page)
    }
    /// When the saved highlight `index` can be adjusted in the reader: it
    /// resolved to a page in this layout, no layout is under way or due, and
    /// no check is running (taking a revision for the hide would make its
    /// reply look stale). `layout_busy` is the reader's live state.
    pub fn can_adjust(&self, index: usize, layout_busy: bool) -> bool {
        !layout_busy
            && !self.checking()
            && self.collection.records.get(index).is_some_and(|a| a.kind == Kind::Highlight)
            && self.pages_of(index).is_some()
    }
    /// The saved index of the record `id`, when it is still here.
    pub(in crate::screens::reader) fn adjust_index(&self, id: &str) -> Option<usize> {
        self.collection.records.iter().position(|a| a.id == id)
    }
    /// The places known until now stay for the list, whose rows keep their
    /// order and, in the same layout, their numbers while entries are checked
    /// again.
    fn keep_places(&mut self) {
        if !self.resolved.is_empty() {
            self.before = std::mem::take(&mut self.resolved);
            self.before_in = self.placed_in;
        }
    }
    /// What is known of each saved entry's place, by saved index.
    pub fn located(&self) -> Vec<Located> {
        let records = &self.collection.records;
        let offset = |a: &Annotation| self.offsets.get(&a.range.start.0).copied();
        let mut located: Vec<Located> =
            records.iter().map(|a| Located { page: None, offset: offset(a), known: false }).collect();
        let (places, known, here) = if self.resolving {
            (&self.before, false, self.before_in == self.placed_in)
        } else {
            (&self.resolved, true, true)
        };
        for e in places {
            let Some(place) = located.get_mut(e.index) else { continue };
            place.offset = e.offset.or(place.offset);
            // A page number is one layout's.
            place.page = e.page.filter(|_| here);
            place.known = known || place.page.is_some();
        }
        located
    }
    /// Entry indices in reading order, with unresolved entries last. While
    /// they are checked: in the order they had, a new one by its place in the
    /// text; and in saved order where nothing is known yet.
    pub fn ordered(&self) -> Vec<usize> {
        let count = self.collection.records.len();
        if self.resolved.len() == count {
            return self.resolved.iter().map(|e| e.index).collect();
        }
        let offsets: Vec<Option<u64>> = self.located().iter().map(|e| e.offset).collect();
        let mut order: Vec<usize> = self.before.iter().map(|e| e.index).filter(|&i| i < count).collect();
        if order.is_empty() {
            let mut order: Vec<usize> = (0..count).collect();
            order.sort_by_key(|&i| offsets[i].unwrap_or(u64::MAX));
            return order;
        }
        let kept: std::collections::HashSet<usize> = order.iter().copied().collect();
        for i in (0..count).filter(|i| !kept.contains(i)) {
            let after = |&k: &usize| offsets[i].is_some_and(|at| offsets[k].is_some_and(|other| other > at));
            let at = order.iter().position(after).unwrap_or(order.len());
            order.insert(at, i);
        }
        order
    }
}
