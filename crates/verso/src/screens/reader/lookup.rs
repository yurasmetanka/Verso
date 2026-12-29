//! Selection and lookup glue: `selection_context`, `selected_lines`,
//! `handle_covers`, `page_lift`, `page_lines`, `selection_released`,
//! `open_passage_actions` and `select_more` for the selection; `lookup` opens the block and `fit_selection` resizes the
//! selection to its match, with `dictionary_service`,
//! `dictionary_selection`, `online_languages` and `save_choice`.
use super::*;

impl Reader {
    pub(super) fn dictionary_service(&mut self) -> &Rc<crate::dictionary::worker::Worker> {
        self.dictionary.get_or_insert_with(|| {
            Rc::new(crate::dictionary::worker::Worker::new(self.store.clone(), self.worker.waker()))
        })
    }
    /// The book's dictionary set choice and language, for lookups and the
    /// warm-up.
    pub(super) fn dictionary_selection(&self, state: &crate::store::BookState) -> crate::dictionary::sets::Selection {
        crate::dictionary::sets::Selection { book_set: state.dictionary_set.clone(), language: self.book_language() }
    }
    /// Saves something chosen in the lookup with the book, through the
    /// position FIFO like every write about it, and waits so a failure can
    /// be shown and the next lookup reads it back.
    pub(super) fn save_choice(&mut self, choice: crate::store::position::Choice) -> anyhow::Result<()> {
        self.persistence.save_choice(choice)
    }
    /// What is drawn over the selection, which hides the handles of lines
    /// under it: where it is on the page, which may be moved up.
    pub(super) fn handle_covers(&self, t: &Theme) -> Vec<Rect> {
        match &self.overlay {
            Overlay::Lookup(lookup) => {
                let lift = lookup.lift(t);
                lookup.covers().into_iter().map(|cover| cover.moved(0, lift)).collect()
            }
            Overlay::SelectionActions(panel) => vec![panel.rect()],
            _ => Vec::new(),
        }
    }
    /// How far up the page is drawn: over a lookup that would hide the word,
    /// while a handle taken there is dragged, and over the bar while the
    /// selection is extended.
    pub(super) fn page_lift(&self, t: &Theme) -> i32 {
        match &self.overlay {
            Overlay::Lookup(lookup) => lookup.lift(t),
            Overlay::None if self.selection.active() => self.held_lift,
            _ => 0,
        }
    }
    /// The selection's lines on the page.
    pub(super) fn selected_lines(&self) -> Vec<Rect> {
        self.selection.selected.as_ref().map_or_else(Vec::new, |s| s.rects.clone())
    }
    /// The lookup keeps clear of all that is selected now: a match may have
    /// taken in more than the word.
    pub(super) fn follow_selection(&mut self) {
        let lines = self.selected_lines();
        if let Overlay::Lookup(lookup) = &mut self.overlay
            && !lines.is_empty()
        {
            lookup.set_word(lines);
        }
    }
    /// A downloaded dictionary explains words in the book's language, or the
    /// book doesn't say which that is.
    pub(super) fn has_dictionary_for_book(&self) -> bool {
        use crate::dictionary::{
            downloads::{Folder, Installed},
            languages::normalize_language,
        };
        let language = normalize_language(&self.book_language());
        let installed = Installed::read(&Folder::new(self.store.dictionary_downloads_dir()));
        language.is_empty() || installed.packs.iter().any(|pack| normalize_language(&pack.languages.from) == language)
    }
    /// The lines of the page shown, for what starts between two. They are read
    /// once for a page.
    pub(super) fn page_lines(&mut self) -> Rc<PageLines> {
        let Some(page) = self.shown.as_ref().filter(|page| page.dark == self.dark) else { return Rc::default() };
        if !std::ptr::eq(self.lines.0.as_ptr(), Arc::as_ptr(page)) {
            let bytes = if page.color == crate::gfx::ColorMode::Color32 { 4 } else { 1 };
            let lines = PageLines::read(&page.pixels, self.screen.w as usize, bytes, 0..self.screen.w);
            self.lines = (Arc::downgrade(page), Rc::new(lines));
        }
        self.lines.1.clone()
    }

    /// What the lookup's online tabs look things up in.
    pub(super) fn online_languages(&self, state: &crate::store::BookState, settings: &Settings) -> Languages {
        use crate::online::{translate, wikipedia::Edition};
        let chosen = state.wikipedia_language.as_deref();
        let language = self.book_language();
        let book = Edition::for_language(&language);
        let wikipedia = chosen.and_then(Edition::for_language).or(book);
        Languages {
            wikipedia: wikipedia.unwrap_or(Edition::ENGLISH),
            book,
            source: None,
            target: settings.translate_language.as_deref().and_then(translate::language),
            written: translate::language(&language),
            own: std::iter::once(settings.language.as_str())
                .chain(settings.keyboard_layouts.iter().flat_map(|layout| layout.languages()).copied())
                .filter_map(translate::language)
                .collect(),
            provider: settings.translate_provider,
            deepl_api_key: settings.deepl_api_key.clone(),
        }
    }
    /// The lookup's text size, for `settings` as saved.
    pub(super) fn lookup_text_size(&self, settings: &Settings) -> TextSize {
        TextSize { fixed: settings.dictionary_size_pt, automatic: self.settings.typography.companion_pt() }
    }
    /// Applies a text size and translation service saved in Dictionaries,
    /// opened over the lookup.
    pub(super) fn sync_lookup(&mut self, saved: &Settings, cx: &mut EventCx) {
        let size = self.lookup_text_size(saved);
        if let Overlay::Lookup(lookup) = &mut self.overlay
            && (lookup.set_text_size(size) | lookup.set_service(saved.translate_provider, saved.deepl_api_key.clone()))
        {
            cx.redraw();
        }
    }
    pub(in crate::screens) fn lookup(&mut self, query: &str, tab: Tab, cx: &mut EventCx) {
        self.dictionary_prepare_at = None;
        let service = self.dictionary_service().clone();
        let settings = self.store.settings();
        self.held_lift = 0;
        let lines = self.page_lines();
        let place = Place { screen: self.screen, hand: self.hand(), word: self.selected_lines(), lines };
        let state = self.store.book(&self.id);
        let selection = self.dictionary_selection(&state);
        let languages = self.online_languages(&state, &settings);
        let tabs = Tabs::new(tab, self.store.online(), self.worker.waker(), languages);
        let offer = self.store.updates().offer("wordforms-ru");
        // A long-pressed word (not a drag) comes with the units around it.
        let context = self.selection.selected.as_ref().and_then(|s| s.context.as_ref()).map(Into::into);
        let lookup = Lookup::new(query, context, service, cx.theme, place, selection, tabs, cx.l10n)
            .with_keyboard(&self.store, cx.theme)
            .with_forms_offer(offer)
            .with_language(self.has_dictionary_for_book())
            .with_text_size(self.lookup_text_size(&settings))
            .pulled_up(settings.lookup_tall, cx.theme);
        self.overlay = Overlay::Lookup(Box::new(lookup));
        cx.redraw();
    }
    /// Resizes the book's selection to the span the lookup's shown dictionary
    /// matched, which may be longer or shorter than the long-pressed word.
    pub(super) fn fit_selection(&mut self) {
        let Overlay::Lookup(lookup) = &self.overlay else { return };
        if let Some(units) = lookup.book_units()
            && let Some(context) = self.selection_context()
        {
            self.selection.fit(units, context, &self.worker);
        }
    }
    pub(super) fn selection_released(&mut self, cx: &mut EventCx) {
        if let Some(text) = self.selection.take_released() {
            if self.selection.extending {
                return;
            }
            self.held_lift = 0;
            if text.split_whitespace().count() == 1 && text.trim().chars().count() <= LONGEST_WORD {
                self.lookup(&text, Tab::Dictionary, cx);
            } else {
                self.open_passage_actions(cx);
            }
        }
    }
    /// The panel for the selected passage.
    pub(super) fn open_passage_actions(&mut self, cx: &mut EventCx) {
        let (rects, lines) = (self.selected_lines(), self.page_lines());
        let passage = Passage {
            screen: self.screen,
            hand: self.hand(),
            rects: &rects,
            lines: &lines,
            text: self.selection.selected.as_ref().map_or("", |s| s.text.as_str()),
            mark: self.store.settings().highlight,
            color: self.store.color_mode() == crate::gfx::ColorMode::Color32,
        };
        self.overlay = Overlay::SelectionActions(Box::new(SelectionActions::new(cx.theme, &passage, cx.l10n)));
        cx.redraw();
    }
    /// Selects more of the book than one page shows.
    pub(super) fn select_more(&mut self, cx: &mut EventCx) {
        self.selection.extend();
        self.extension = Some(annotations::ExtendBar::new(cx.theme, self.screen, self.hand(), cx.l10n, false));
        self.overlay = Overlay::None;
        cx.redraw();
    }
    /// The page text can be selected on; PDFs have no selection (or lookup).
    pub(super) fn selection_context(&self) -> Option<SelectionRequest> {
        if self.layout.busy() || self.pdf.is_some() {
            return None;
        }
        self.shown.as_ref().filter(|p| p.generation == self.cache.generation).map(|p| SelectionRequest {
            generation: p.generation,
            page: p.number,
            id: 0,
        })
    }
}
