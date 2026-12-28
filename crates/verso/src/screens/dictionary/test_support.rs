//! Test-only: the lookup in each of its states, with the most in it (`states`),
//! as samples for `screens/fit_tests.rs`, and the Russian word-forms pack.

use super::*;
use crate::{
    dictionary::{Entry, Hits, Preference},
    online::{Answer, translate::Translation, wikipedia as wiki},
    platform::Waker,
    ui::fit::{Fills, Parts},
};

/// Where a word is on a page without any lines to keep to.
pub(super) fn place_at(screen: Rect, hand: Side, word: Option<Rect>) -> Place {
    Place { screen, hand, word: word.into_iter().collect(), lines: PageLines::default() }
}

/// Lays the lookup out as its next frame has it.
pub(super) fn settle(lookup: &mut Lookup, t: &Theme, text: &mut TextRenderer) {
    let mut canvas = crate::gfx::Canvas::new(1, 1);
    let (mut icons, mut hints) = (crate::gfx::IconRenderer::default(), Vec::new());
    lookup.prepare(&mut DrawCx::english(&mut canvas, text, &mut icons, t, &mut hints));
}

fn states(t: &Theme, screen: Rect, hand: Side, text: &mut TextRenderer, l10n: L10n) -> Vec<(&'static str, Lookup)> {
    let root = std::env::temp_dir().join(format!("verso-lookup-fit-{}", std::process::id()));
    let worker = Rc::new(Worker::new(Store::at(root), Waker::new(|| {})));
    let word = Rect::new(screen.w / 4, screen.h * 3 / 4, t.mm(15.0), t.mm(4.0));
    let mut all: Vec<(&'static str, Lookup)> = Vec::new();
    let mut add = |name, query: &str, tab, change: &mut dyn FnMut(&mut Lookup)| {
        let place = place_at(screen, hand, Some(word));
        let mut lookup =
            Lookup::new(query, None, worker.clone(), t, place, Default::default(), Tabs::offline(tab), l10n);
        // What it has is given here, not by the worker.
        worker.cancel();
        (lookup.asked, lookup.pending, lookup.complete, lookup.has_language) = (false, false, true, true);
        change(&mut lookup);
        settle(&mut lookup, t, text);
        all.push((name, lookup));
    };
    let dictionary = |(i, name): (usize, &str)| Dictionary {
        id: i.to_string(),
        name: name.into(),
        path: Default::default(),
        relative: Default::default(),
        source: 0,
        word_count: None,
        error: None,
        disabled: false,
    };
    let names = ["The Shorter Dictionary of English, Third Edition, Revised", "Wiktionary", "WordNet"];
    let sentence = "A long definition that goes on and on. ";
    let known = |lookup: &mut Lookup, sentences: usize| {
        lookup.catalog = names.into_iter().enumerate().map(dictionary).collect();
        let hits = || Hits { records: vec![("word".into(), 0, 0)], forms: None, parts: false };
        let found = |id: &str| Match { dictionary: id.into(), hits: hits(), query: "word".into(), units: None };
        lookup.matches = vec![found("0"), found("1")];
        lookup.selected = Some("0".into());
        let entry = Entry { headword: "word".into(), blocks: vec![Block::plain(sentence.repeat(sentences))] };
        lookup.state = State::Definition { entries: vec![entry], base_forms: None };
    };
    add("Lookup", "word", Tab::Dictionary, &mut |l| known(l, 60));
    add("Lookup pulled up", "word", Tab::Dictionary, &mut |l| {
        known(l, 60);
        l.tall = true;
    });
    add("Lookup deeper", "word", Tab::Dictionary, &mut |l| {
        l.look_up_word("internationalization".into(), None);
        l.asked = false;
        (l.pending, l.complete) = (false, true);
        known(l, 1);
    });
    add("Lookup dictionaries", "word", Tab::Dictionary, &mut |l| {
        known(l, 60);
        let dictionaries = vec![Preference { id: "0".into(), disabled: false }];
        let set =
            |id: &str| Set { id: id.into(), name: id.into(), languages: vec![], dictionaries: dictionaries.clone() };
        l.sets = ["default", "English", "German"].map(set).to_vec();
        l.choose_dictionary();
    });
    // The highlight styles are the block's until the passages' panel is new.
    add("Lookup miss", "читала", Tab::Dictionary, &mut |l| {
        known(l, 1);
        l.matches.clear();
        l.selected = None;
        l.state = State::NoResult;
        l.forms_offer = Some(forms_pack());
    });
    add("Lookup without dictionaries", "word", Tab::Dictionary, &mut |l| l.state = State::Missing);
    add("Lookup typing", "word", Tab::Dictionary, &mut |l| {
        known(l, 1);
        l.start_editing();
    });
    let hit = |i| wiki::Hit { title: format!("Mercury ({i})"), redirect: None, snippet: "A line of it.".repeat(3) };
    let article = || {
        Answer::Found(wiki::Found::Article {
            article: wiki::Article {
                edition: Edition::ENGLISH,
                title: "The history of something with a very long name".into(),
                redirected_from: Some("word".into()),
                url: "https://en.wikipedia.org/wiki/Word".into(),
                disambiguation: false,
                blocks: vec![wiki::Block::Paragraph(sentence.repeat(90))],
            },
            others: (0..9).map(hit).collect(),
        })
    };
    add("Lookup article", "word", Tab::Wikipedia, &mut |l| l.tabs.answer(Ok(article())));
    add("Lookup article pulled down", "word", Tab::Wikipedia, &mut |l| {
        l.tabs.answer(Ok(article()));
        l.wikipedia_tall = Some(false);
    });
    add("Lookup other matches", "word", Tab::Wikipedia, &mut |l| {
        l.tabs.answer(Ok(article()));
        l.choose_match();
    });
    add("Lookup languages", "word", Tab::Wikipedia, &mut |l| {
        l.tabs.answer(Ok(article()));
        l.choose_edition();
    });
    let hits = || Ok(Answer::Found(wiki::Found::Hits((0..10).map(hit).collect())));
    add("Lookup matches", "word", Tab::Wikipedia, &mut |l| l.tabs.answer(hits()));
    add("Lookup nothing found", "word", Tab::Wikipedia, &mut |l| {
        l.tabs.answer(Ok(Answer::Found(wiki::Found::Hits(Vec::new()))));
    });
    add("Lookup without Wi-Fi", "word", Tab::Wikipedia, &mut |l| l.tabs.answer(Err(Error::WifiOff)));
    add("Lookup first language", "word", Tab::Translate, &mut |_| {});
    let deepl = |target| Languages {
        deepl_api_key: Some("k:fx".into()),
        provider: Provider::DeepL,
        ..Languages::for_test(Some("pt"), Some(target))
    };
    let translation = |detected: &str, sentences: usize| {
        let text = sentence.repeat(sentences);
        Ok(Answer::Translation(Translation { text, detected: Some(detected.into()), provider: Provider::DeepL }))
    };
    add("Lookup translation", "word", Tab::Translate, &mut |l| {
        l.tabs.set_languages(deepl("pt-BR"));
        l.tabs.answer(translation("en", 60));
    });
    add("Lookup same language", "word", Tab::Translate, &mut |l| {
        l.tabs.set_languages(deepl("en"));
        l.tabs.answer(translation("en", 1));
    });
    add("Lookup translation failed", "word", Tab::Translate, &mut |l| {
        l.tabs.set_languages(Languages::for_test(Some("en"), Some("de")));
        l.tabs.answer(Err(Error::NoConnection));
    });
    all
}

/// The room each state has for its text, and its tiles for their names.
pub(in crate::screens) fn fit_samples(t: &Theme, screen: Rect, text: &mut TextRenderer, l10n: L10n) -> Vec<Parts> {
    let line = t.dictionary_body.line_height().ceil() as i32;
    let mut samples = Vec::new();
    for (name, lookup) in states(t, screen, Side::Right, text, l10n) {
        if lookup.keyboard.visible {
            continue;
        }
        let place = Rect { h: lookup.bar.rect().bottom() - lookup.block.y, ..lookup.block };
        let lines = if lookup.brief() { 2 } else { 3 };
        samples.push(Parts::new(name, place, []).body(lookup.body, lines * line));
        if !lookup.on_wikipedia() && lookup.history.is_empty() {
            for tile in &lookup.tools {
                let (needed, room) = tile.label_fit(t, text);
                samples.push(Parts::new(name, place, []).title(Rect { w: room, ..tile.rect() }, needed));
            }
        }
        for button in &lookup.bar.buttons {
            let needed = button.labels.iter().map(|l| text.width(l, t.text.nav_label.style).ceil() as i32).min();
            let room = Rect { w: button.label_width(t), ..button.rect() };
            samples.push(Parts::new(name, lookup.bar.rect(), []).title(room, needed.unwrap_or(0)));
        }
        if let Some(error) = &lookup.layout_error {
            panic!("{name} at {screen:?}: {error}");
        }
    }
    samples
}

/// All that takes a tap in each state.
pub(in crate::screens) fn fills(
    t: &Theme,
    screen: Rect,
    hand: Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<Fills> {
    let states = states(t, screen, hand, text, l10n);
    states.iter().map(|(name, l)| Fills { name: (*name).into(), buttons: buttons(l, t), texts: texts(l) }).collect()
}

fn buttons(l: &Lookup, t: &Theme) -> Vec<Rect> {
    if l.keyboard.visible {
        return vec![l.typed.rect()];
    }
    let open = l.bar.open.map(|i| l.bar.button_rect(i));
    if let Some((_, choices)) = &l.choices {
        return choices.buttons().into_iter().chain(open).collect();
    }
    let mut all = l.foot.buttons(t);
    if !l.on_wikipedia() {
        all.extend(l.tools.iter().map(Tile::rect));
    }
    all.extend(open);
    all
}

fn texts(l: &Lookup) -> Vec<Rect> {
    if l.keyboard.visible || l.choices.is_some() {
        return Vec::new();
    }
    [l.heading, l.body].into_iter().chain(l.foot.texts()).collect()
}

/// The Russian word-forms pack as `Updates::offer` returns it.
pub(crate) fn forms_pack() -> Module {
    Module {
        id: "wordforms-ru".into(),
        name: "Russian word forms".into(),
        description: String::new(),
        download: 2_800_000,
        unpacked: 9_000_000,
        min_app: None,
        hash: String::new(),
        install: "verso/wordforms".into(),
    }
}

/// Where the reader's tests touch it.
impl Lookup {
    pub fn block(&self) -> Rect {
        self.block
    }
    pub fn tab(&self) -> Tab {
        self.tabs.current()
    }
    pub fn tab_point(&self, tab: Tab) -> Point {
        let button = (0..4).find(|&i| self.bar_tab(i) == Some(tab)).expect("a tab");
        self.bar.button_rect(button).center()
    }
    pub fn close_point(&self) -> Point {
        let button = (0..4).find(|&i| self.bar_tab(i).is_none()).expect("Close");
        self.bar.button_rect(button).center()
    }
    pub fn tile_point(&self, i: usize) -> Point {
        self.tools[i].rect().center()
    }
    pub fn pull_point(&self, t: &Theme) -> Point {
        self.pull_reach(t).expect("two heights").center()
    }
    /// The dictionaries have answered.
    pub fn searched(&self) -> bool {
        self.complete && !self.pending
    }
    /// Shows another dictionary with the word.
    pub fn show_match(&mut self, index: usize) {
        self.choose(index);
    }
    pub fn text_size_pt(&self) -> i32 {
        self.text_size.pt()
    }
    pub fn edition_point(&mut self, t: &Theme) -> Point {
        settle(self, t, &mut TextRenderer::new());
        self.foot.rect(foot::Act::Edition).expect("a language").center()
    }
    pub fn dictionaries_point(&mut self, t: &Theme) -> Point {
        settle(self, t, &mut TextRenderer::new());
        let button = self.foot.rect(foot::Act::Dictionary).or_else(|| self.foot.rect(foot::Act::Manage));
        button.expect("their button").center()
    }
    /// A row of the open list.
    pub fn choice_point(&mut self, row: usize, t: &Theme) -> Point {
        self.place(t);
        self.choices.as_ref().and_then(|(_, choices)| choices.row_rect(row)).expect("a row on this page").center()
    }
    /// A row of the list in the field.
    pub fn list_point(&mut self, row: usize, t: &Theme) -> Point {
        self.place(t);
        self.list.as_ref().expect("a list").row_rect(row).center()
    }
}
