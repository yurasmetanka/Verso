//! Where everything goes: `place` for the block, its field, tiles and bar,
//! `lift` for how far the page is moved up, `covers` for what is hidden of
//! it, and what shows when: `brief`, `title_shown`, `forms_hint`,
//! `gets_dictionaries`, `foot_chips` and `turns`.
use super::*;
use lookups::target_rows;

/// The block down to its bar, in millimetres as every size here: low, pulled
/// up, beside the text in landscape, and for a message in place of an article.
const LOW_MM: f32 = 65.87;
const TALL_MM: f32 = 109.7;
const LANDSCAPE_MM: f32 = 68.6;
const BRIEF_MM: f32 = 34.5;
/// The block's width in landscape.
const WIDTH_MM: f32 = 69.8;
/// At least this much of the page shows above the block, and two lines.
const PAGE_MM: f32 = 12.0;
const PAGE_LANDSCAPE_MM: f32 = 8.0;
/// The tiles beside the field.
const TILE_MM: f32 = 16.6;
const TILE_LANDSCAPE_MM: f32 = 16.1;
/// Around what is in the field: above, beside and below.
const FIELD_TOP_MM: f32 = 1.86;
const FIELD_SIDE_MM: f32 = 3.05;
const FIELD_SIDE_LANDSCAPE_MM: f32 = 2.2;
const FIELD_BOTTOM_MM: f32 = 0.85;
/// The title's row, and from it to the text.
const HEADING_MM: f32 = 6.1;
const UNDER_HEADING_MM: f32 = 0.5;
/// The short line at the top of the block, and where it is touched.
const PULL_W_MM: f32 = 11.18;
const PULL_H_MM: f32 = 0.85;
const PULL_TOP_MM: f32 = 0.68;
const PULL_REACH_W_MM: f32 = 25.4;
const PULL_ABOVE_MM: f32 = 4.57;

impl Lookup {
    /// A message is all Wikipedia has to show.
    pub(super) fn brief(&self) -> bool {
        self.on_wikipedia() && (self.tabs.error().is_some() || self.tabs.wikipedia().found_nothing())
    }
    /// At its full height: as it was left, and for an article.
    pub(super) fn is_tall(&self) -> bool {
        match self.wikipedia_tall {
            _ if self.landscape() => false,
            _ if !self.on_wikipedia() => self.tall,
            Some(tall) => tall,
            None => !self.brief(),
        }
    }
    fn height(&self, t: &Theme) -> i32 {
        t.mm(if self.is_tall() {
            TALL_MM
        } else if self.brief() && !self.grew {
            BRIEF_MM
        } else if self.landscape() {
            LANDSCAPE_MM
        } else {
            LOW_MM
        })
    }
    /// The page above the bar.
    pub(super) fn page(&self) -> Rect {
        Rect { h: self.bar.rect().y - self.screen.y, ..self.screen }
    }
    /// The block at `height` over the bar, on `side` in landscape. It starts
    /// between two lines of the page.
    fn block_at(&self, height: i32, side: Side, t: &Theme) -> Rect {
        let page = self.page();
        let line = self.word.iter().map(|r| r.h).max().unwrap_or(0).min(page.h / 4);
        let least = if self.landscape() { t.mm(PAGE_LANDSCAPE_MM) } else { t.mm(PAGE_MM).max(2 * line) };
        let least = page.y + least;
        // The lines as they stand once the page is moved up for its bar.
        let up = self.bar_lift(t);
        let top = self.lines.nearest((page.bottom() - height).max(least) + up, least + up, t) - up;
        let top = top.min(page.bottom() - t.target);
        let block = Rect { y: top, h: page.bottom() - top, ..page };
        match side {
            _ if !self.landscape() => block,
            Side::Left => block.split_left(t.mm(WIDTH_MM).min(page.w * 2 / 3)).0,
            Side::Right => block.split_right(t.mm(WIDTH_MM).min(page.w * 2 / 3)).0,
        }
    }
    /// The side of the block in landscape: the hand's, unless it would hide
    /// the word there, or the line under it.
    pub(super) fn side(&self, t: &Theme) -> Side {
        let hidden = |side| {
            let block = self.block_at(t.mm(LANDSCAPE_MM), side, t);
            let up = self.bar_lift(t);
            let word = self.word.iter().map(|line| Rect { h: 2 * line.h, ..line.moved(0, -up) });
            word.filter_map(|line| line.intersect(&block)).map(|r| i64::from(r.w) * i64::from(r.h)).sum::<i64>()
        };
        if self.landscape() && hidden(self.hand) > hidden(self.hand.across()) { self.hand.across() } else { self.hand }
    }
    /// How far up the page is drawn: as far as the word's line and the one
    /// under it need, and no further than the selection's first line goes.
    /// The block goes to the other side instead in landscape.
    pub fn lift(&self, t: &Theme) -> i32 {
        if self.keyboard.visible {
            self.lift_over(self.keyboard.rect().y, t)
        } else if self.landscape() {
            self.bar_lift(t)
        } else {
            self.lift_over(self.block.y, t)
        }
    }
    /// In landscape: 0 unless the bar, which is on both sides, hides the word.
    fn bar_lift(&self, t: &Theme) -> i32 {
        let bar = self.page().bottom();
        if self.landscape() && self.word.iter().any(|r| r.bottom() > bar) { self.lift_over(bar, t) } else { 0 }
    }
    /// How far the page goes up for the word to stay above `top`.
    fn lift_over(&self, top: i32, t: &Theme) -> i32 {
        let (Some(first), Some(last)) =
            (self.word.iter().map(|r| r.y).min(), self.word.iter().max_by_key(|r| r.bottom()))
        else {
            return 0;
        };
        let needed = self.lines.below_next(last.y..last.bottom(), t) - top;
        // An accent may stand out of the selection's rectangle.
        needed.min(self.lines.whole_above(first, t) - self.screen.y).max(0)
    }
    /// What is hidden of the page, as it is on the screen.
    pub fn covers(&self) -> Vec<Rect> {
        if self.keyboard.visible { vec![self.keyboard.rect()] } else { vec![self.block, self.bar.rect()] }
    }
    /// The rest of a line cut at the top of the screen once the page is moved
    /// up by `lift`: rows to leave empty there.
    pub(super) fn cut_line(&self, lift: i32, t: &Theme) -> i32 {
        self.lines.cut_line(self.screen.y + lift, t)
    }
    /// Where what shows of the page ends, on the screen: the keyboard's top
    /// goes through a line of it, which is left out.
    pub(super) fn page_end(&self, lift: i32, t: &Theme) -> i32 {
        self.lines.whole_above(self.keyboard.rect().y + lift, t) - lift
    }
    /// The short line at the top of the block. Not in landscape, where the
    /// block has one height.
    pub(super) fn pull_line(&self, t: &Theme) -> Option<Rect> {
        let (w, h) = (t.mm(PULL_W_MM), t.mm(PULL_H_MM));
        let x = self.block.center().x - w / 2;
        (!self.landscape()).then(|| Rect::new(x, self.block.y + t.mm(PULL_TOP_MM), w, h))
    }
    /// Where it is touched, over the page and the field beside it.
    pub(super) fn pull_reach(&self, t: &Theme) -> Option<Rect> {
        let (w, line) = (t.mm(PULL_REACH_W_MM), self.pull_line(t)?);
        Some(Rect::new(line.center().x - w / 2, self.block.y - t.mm(PULL_ABOVE_MM), w, t.target))
    }
    /// The words over the text. A translation has none: they are on the page.
    fn title_shown(&self) -> bool {
        self.tabs.current() != Tab::Translate || self.tabs.needs_target()
    }
    /// The word-forms hint, under a miss for a Cyrillic word (in a set that
    /// may use Russian forms) while the pack is offered. Not for long text,
    /// which forms don't help.
    pub(super) fn forms_hint(&self) -> bool {
        let russian = self
            .sets
            .iter()
            .find(|s| s.id == self.active_set)
            .is_none_or(|s| s.languages.is_empty() || s.languages.iter().any(|l| l == "ru"));
        self.forms_offer.is_some() && self.missed() && word_script(&self.query) == Some(Script::Cyrillic) && russian
    }
    /// The dictionaries don't have the word.
    fn missed(&self) -> bool {
        self.on_dictionary() && !self.pending && self.state == State::NoResult && !too_long(&self.query)
    }
    /// Another dictionary may help with a miss: there is none, or none for
    /// the book's language.
    fn gets_dictionaries(&self) -> bool {
        let language = crate::dictionary::languages::normalize_language(&self.selection.language);
        let has_set = self
            .sets
            .iter()
            .any(|set| set.languages.contains(&language) && set.dictionaries.iter().any(|d| !d.disabled));
        self.on_dictionary()
            && !self.pending
            && (self.state == State::Missing || self.missed() && !self.has_language && !has_set && !self.forms_hint())
    }
    /// The buttons at the foot, for what shows now.
    pub(super) fn foot_chips(&self) -> Vec<Chip> {
        let l10n = self.l10n;
        let languages = self.tabs.languages();
        let mut chips = Vec::new();
        match self.tabs.error() {
            Some(Error::WifiOff) => chips.push(Chip::new(Act::WifiOn, l10n.t("lookup-wifi-on"))),
            Some(error) if error.retryable() => chips.push(Chip::new(Act::Retry, l10n.t("common-try-again"))),
            _ => {}
        }
        match self.tabs.current() {
            Tab::Dictionary => {
                if self.gets_dictionaries() {
                    chips.push(Chip::new(Act::GetDictionaries, l10n.t("lookup-get-dictionaries")));
                }
                if let Some(module) = self.forms_offer.as_ref().filter(|_| self.forms_hint()) {
                    let size = format::file_size(module.download, l10n);
                    let label = l10n.fmt("lookup-download-size", &[("size", size.into())]);
                    chips.push(Chip::new(Act::Forms, label).or_short(l10n.t("lookup-download")));
                }
                let shown = self.catalog.iter().find(|d| Some(&d.id) == self.selected.as_ref());
                match (shown, &self.state) {
                    (Some(dictionary), _) => chips.push(Chip::list(Act::Dictionary, self.title(dictionary))),
                    (None, State::Missing | State::Disabled) if !self.pending => {
                        chips.push(Chip::new(Act::Manage, l10n.t("dicts-title")));
                    }
                    // Beside a way to get one, the list says nothing new,
                    // unless it has other sets to choose from.
                    _ if chips.is_empty() || self.sets.len() > 1 => {
                        chips.push(Chip::list(Act::Dictionary, l10n.t("dicts-title")));
                    }
                    _ => {}
                }
            }
            // One that helps is enough.
            Tab::Wikipedia if !chips.is_empty() => {}
            Tab::Wikipedia => {
                chips.push(Chip::list(Act::Edition, format::language_label(languages.wikipedia.code(), l10n)));
                let found = self.tabs.wikipedia();
                if found.opened().is_some() && found.matches().len() > 1 {
                    chips.push(Chip::list(Act::Matches, l10n.t("lookup-wiki-other-matches")));
                }
            }
            Tab::Translate if self.tabs.needs_target() => {}
            Tab::Translate => {
                if self.tabs.needs_another_language() {
                    chips.push(Chip::new(Act::Language, l10n.t("lookup-choose-language")));
                }
                let mut source = Chip::list(Act::Source, self.tabs.translate().source_label(languages, l10n));
                if languages.source.is_none() {
                    // The detected language is in the list of them too.
                    source = source.or_short(l10n.t("lookup-translate-auto"));
                }
                chips.push(source);
                if let Some(target) = languages.target {
                    chips.push(Chip::list(Act::Target, format::language_label(target, l10n)));
                }
                if self.tabs.can_switch_provider() {
                    chips.push(Chip::list(Act::Service, languages.provider.short_name()));
                }
            }
        }
        chips
    }
    /// Beside the buttons: who translates, when that can't be changed.
    pub(super) fn foot_note(&self) -> String {
        let fixed = self.tabs.current() == Tab::Translate
            && !self.tabs.needs_target()
            && !self.tabs.can_switch_provider()
            && self.tabs.error().is_none();
        if fixed { self.tabs.languages().provider.short_name().to_owned() } else { String::new() }
    }
    /// Where the shown dictionary is among those with the word.
    pub(super) fn match_index(&self) -> Option<usize> {
        self.matches.iter().position(|m| Some(&m.dictionary) == self.selected.as_ref())
    }
    /// More than one dictionary has the word.
    pub(super) fn has_neighbours(&self) -> bool {
        self.on_dictionary() && self.matches.len() > 1
    }
    /// The arrows. They go through the pages, and on into the next dictionary
    /// that has the word; without any of these there are none.
    pub(super) fn turns(&self) -> Option<Turns> {
        if !self.paged && !self.has_neighbours() {
            return None;
        }
        let (page, pages) = (self.pager.page, self.pager.pages);
        let index = self.match_index().filter(|_| self.has_neighbours());
        let total = if self.pager.incomplete { "…".to_owned() } else { pages.to_string() };
        let count = [("current", (page + 1).to_string().into()), ("total", total.into())];
        Some(Turns {
            back: page > 0 || index.is_some_and(|i| i > 0),
            on: page + 1 < pages || self.pager.incomplete || index.is_some_and(|i| i + 1 < self.matches.len()),
            count: self.l10n.fmt("pager-counter", &count),
        })
    }
    pub(super) fn bar_buttons(&self) -> Vec<NavButton> {
        let button = |icon, key| NavButton::new(icon, vec![self.l10n.t(key).into_owned()]);
        let mut buttons = vec![
            button(Icon::Dictionary, "lookup-tab-dictionary"),
            button(Icon::Globe, "lookup-tab-wikipedia"),
            button(Icon::Translate, "lookup-tab-translate"),
        ];
        let close = button(Icon::Close, "common-close");
        buttons.insert(if self.hand == Side::Left { 0 } else { 3 }, close);
        buttons
    }
    /// What a button of the bar shows, None for Close.
    pub(super) fn bar_tab(&self, button: usize) -> Option<Tab> {
        let first = usize::from(self.hand == Side::Left);
        button.checked_sub(first).and_then(|i| Tab::ALL.get(i)).copied()
    }
    /// Places everything for the current mode. Cheap, and called before each
    /// gesture and draw, since replies and the keyboard change what shows.
    /// The foot keeps its last places: laying it out takes the text renderer.
    pub(super) fn place(&mut self, t: &Theme) {
        self.keyboard.set_head(t.sizes.strip_h);
        self.keyboard.place(self.screen, t);
        self.typed.place(self.keyboard.head(t));
        self.bar.place(self.screen, false, t);
        let open = (0..self.bar.buttons.len()).find(|&i| self.bar_tab(i) == Some(self.tabs.current()));
        self.bar.open = open;
        let long = too_long(&self.query);
        for i in 0..self.bar.buttons.len() {
            self.bar.buttons[i].off = long && self.bar_tab(i) == Some(Tab::Wikipedia);
        }
        self.block = self.block_at(self.height(t), self.side(t), t);
        let (gap, pad) = (t.sizes.gap, t.sizes.pad_panel);
        let inner = Rect { h: self.block.h - pad, ..self.block.inset(pad) };
        // The tiles stand on the bar, on the hand's side.
        self.field_rect = if self.on_wikipedia() {
            self.tools.iter_mut().chain([&mut self.back]).for_each(|tile| tile.place(Rect::default()));
            inner
        } else {
            let w = t.mm(if self.landscape() { TILE_LANDSCAPE_MM } else { TILE_MM });
            let (column, field) = match self.hand {
                Side::Left => inner.split_left(w),
                Side::Right => inner.split_right(w),
            };
            let h = t.sizes.tile_h_quick.min((column.h - 3 * gap) / 4);
            for (i, tile) in self.tools.iter_mut().enumerate() {
                let up = 4 - i as i32;
                tile.place(Rect { y: column.bottom() - up * h - (up - 1) * gap, h, ..column });
            }
            match self.hand {
                Side::Left => Rect { x: field.x + gap, w: field.w - gap, ..field },
                Side::Right => Rect { w: field.w - gap, ..field },
            }
        };
        let (landscape, page) = (self.landscape(), self.page());
        let deeper = self.history.last().map(|v| one_line(&v.query.chars().take(QUERY_LIMIT).collect::<String>()));
        if let Some(word) = &deeper {
            let mut back = Tile::new(Icon::ArrowLeft, word.clone());
            back.keep_press(&self.back);
            back.place(self.tools[HIGHLIGHT].rect());
            self.back = back;
        }
        for tool in [NOTE, EXTEND] {
            self.tools[tool].dimmed = deeper.is_some();
        }
        if deeper.is_some() || self.on_wikipedia() || self.keyboard.visible {
            self.style_picker = None;
        }
        let side = t.mm(if self.landscape() { FIELD_SIDE_LANDSCAPE_MM } else { FIELD_SIDE_MM });
        let c = self.field_rect.inset_xy(side, 0);
        self.heading = Rect::new(c.x, c.y + t.mm(FIELD_TOP_MM), c.w, t.mm(HEADING_MM));
        let title = if self.title_shown() { self.heading.h } else { 0 };
        let top = self.heading.y + title + t.mm(UNDER_HEADING_MM);
        let foot = self.foot_area(t);
        let body = |foot: i32| Rect::new(c.x, top, c.w, (foot - gap - top).max(1));
        // Before the first draw, a foot of one row.
        let tops = self.foot_heights.map(|h| foot.bottom() - h.unwrap_or(t.target));
        (self.body_full, self.body_paged) = (body(tops[0]), body(tops[1]));
        self.place_list(t);
        self.body = if self.paged { self.body_paged } else { self.body_full };
        if let Some(picker) = &mut self.style_picker {
            let two = foot.w < t.mm(60.0);
            let h = if two { 2 * t.target } else { t.target } - t.mm(2.0);
            picker.place(t, Rect { y: foot.bottom() - t.mm(1.0) - h, h, ..foot });
        }
        if let Some((_, choices)) = &mut self.choices {
            let most = if landscape { self.block.h - pad } else { t.mm(TALL_MM) };
            choices.place(Rect { x: self.block.x, w: self.block.w, ..page }, self.hand.across(), most, t);
        }
    }
    /// The room for the foot, up to where the text begins.
    pub(super) fn foot_area(&self, t: &Theme) -> Rect {
        let top = self.heading.bottom();
        Rect { y: top, h: self.field_rect.bottom() - t.mm(FIELD_BOTTOM_MM) - top, ..self.heading }
    }
    /// Wikipedia's matches, or the first choice of a language to translate
    /// into, as a list in the field, in pages when they need them.
    fn place_list(&mut self, t: &Theme) {
        let matches = self.tabs.wikipedia().listing().filter(|_| self.on_wikipedia());
        if matches.is_none() && !self.tabs.needs_target() {
            self.list = None;
            return;
        }
        let languages = self.tabs.languages();
        let list = self.list.get_or_insert_with(|| {
            List::new(match matches {
                Some(matches) => matches.iter().map(Wikipedia::row).collect(),
                None => target_rows(languages, self.l10n),
            })
        });
        // Languages are dense, so they take fewer pages.
        let row = match matches {
            Some(_) if self.body_paged.h >= 2 * t.row2 => t.row2,
            Some(_) => t.row,
            None => t.target,
        };
        list.place(self.body_full, row, 0);
        self.paged = list.paging().pages() > 1;
        if self.paged {
            list.place(self.body_paged, row, 0);
        }
        self.pager.set(self.restore_page.take().unwrap_or(self.pager.page), list.paging().pages());
        self.pager.incomplete = false;
        list.page = self.pager.page;
    }
}
