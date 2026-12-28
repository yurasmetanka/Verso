//! Details and Synopsis of a book, from its panel: a page like the one a book
//! has in a catalog (`about_book`), over Home, Library or Search, whose button
//! in the bottom bar stays white. Under the line are the rest of what is known
//! about the book with its reading stats, or its synopsis. Reset, beside Back,
//! deletes those stats and leaves the page open.
use std::cell::RefCell;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use super::text::reading_stats;
use super::*;
use crate::library::covers::CoverImage;
use crate::platform::{KeyAction, Waker};
use crate::screens::about_book::{Fact, Facts, Layout, draw_cover, prose};
use crate::screens::catalog::frame::{Frame, FrameEvent, tapped};
use crate::screens::format;
use crate::screens::nav::Place;
use crate::screens::paged_text::PagedText;
use crate::screens::stats::{ask_reset, reset_ended, start_reset};
use crate::ui::widgets::page_header::PageHeader;
use crate::ui::widgets::tile::Tile;

/// The most lines of a value beside the cover. A longer one is under the line.
const VALUE_LINES: usize = 2;

/// The stats of a book being reset, off this thread. Books has it too, and
/// takes in what comes after its page has closed.
pub(super) type Resetting = Rc<RefCell<Option<Receiver<anyhow::Result<()>>>>>;

/// What stands under the line.
enum Body {
    Details {
        known: Known,
        /// Those beside the cover, once laid out, and the rest.
        beside: Vec<Fact>,
        rest: Option<Facts>,
    },
    Synopsis(Box<PagedText>),
}

pub(super) struct About {
    screen: Rect,
    store: Store,
    waker: Waker,
    frame: Frame,
    book: Book,
    author: String,
    cover: Option<CoverImage>,
    layout: Layout,
    body: Body,
    /// The page buttons under it, which know the page.
    turns: PageHeader,
    /// Only with time recorded.
    reset: Option<Tile>,
    question: Option<Question<String>>,
    resetting: Resetting,
}

impl About {
    /// `from`: the page it opens over.
    fn new(books: &mut Books, book: Book, body: Body, t: &Theme) -> Self {
        let (store, screen) = (books.store.clone(), books.screen);
        let place = books.nav.open.map_or(Place::Library, |i| Place::ALL[i]);
        let layout = Layout::new(screen, true, t);
        let (w, h) = (layout.cover.w, layout.cover.h);
        let fit = super::home::lead_cover_fit(layout.cover);
        let cover = books.thumbnails.load(&store, &book, w, h, fit).and_then(|cover| cover.whole().cloned());
        let author = match book.metadata.authors.as_str() {
            "" => store.l10n().t("book-author-unknown").into_owned(),
            authors => authors.to_owned(),
        };
        let mut this = Self {
            screen,
            waker: books.worker.waker(),
            frame: Frame::new(&store, String::new()).at(place),
            store,
            book,
            author,
            cover,
            layout,
            body,
            turns: PageHeader::new("").without_jump(),
            reset: None,
            question: None,
            resetting: books.stats_reset.clone(),
        };
        this.place(t);
        this
    }

    /// The bar's buttons, for what there is to reset.
    fn place(&mut self, t: &Theme) {
        let resets = matches!(&self.body, Body::Details { known, .. } if known.has_time);
        let row = self.frame.place(self.screen, resets, t);
        self.reset = resets.then(|| {
            let mut tile = Tile::wide(Icon::Trash, self.store.l10n().t("home-reset-stats"));
            tile.place(row);
            tile
        });
    }

    /// The stats have changed.
    fn reload(&mut self, t: &Theme) {
        if let Body::Details { known, rest, .. } = &mut self.body {
            (*known, *rest) = (Known::of(&self.book, &state_of(&self.store, &self.book), self.store.l10n()), None);
        }
        self.place(t);
    }

    fn gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        if let Some(question) = &mut self.question {
            let Some(reply) = question.on_gesture(g) else { return Action::None };
            let id = self.question.take().map(|question| question.request);
            let mut resetting = self.resetting.borrow_mut();
            if reply.accepts() && resetting.is_none() {
                *resetting = start_reset(&self.store, id, &self.waker);
            }
            return Action::None;
        }
        match self.frame.on_gesture(g) {
            Some(FrameEvent::Back) => return Action::Pop,
            Some(FrameEvent::Leave(action)) => return action,
            None => {}
        }
        if self.reset.as_mut().is_some_and(|tile| tapped(tile.on_gesture(g))) {
            self.question = Some(ask_reset(self.book.id.clone(), &self.book.metadata.title, cx.l10n));
            return Action::None;
        }
        // It keeps the page it turned to.
        self.turns.on_gesture(g, cx.theme);
        if let Gesture::Swipe { dir, .. } = g {
            self.turns.on_swipe(*dir);
        }
        Action::None
    }

    fn pressed(&self) -> impl PartialEq + use<> {
        (
            self.frame.pressed(),
            self.reset.as_ref().is_some_and(Tile::is_pressed),
            (self.turns.pressed(), self.turns.page),
            self.question.as_ref().map(Question::pressed),
        )
    }

    /// What is under the line, or beside the rest on a low screen.
    fn draw_body(&mut self, cx: &mut DrawCx, area: Rect) {
        let t = cx.theme;
        let (row, pages) = match &mut self.body {
            Body::Details { rest, .. } => match rest {
                Some(facts) => facts.lay_out(cx.text, area, t),
                None => return,
            },
            Body::Synopsis(text) => {
                text.place(area, t);
                text.lay_out(cx.text);
                (text.pager.rect(), text.pager.pages)
            }
        };
        self.turns.place_row(row);
        self.turns.pages = pages;
        self.turns.page = self.turns.page.min(pages.saturating_sub(1));
        match &mut self.body {
            Body::Details { rest, .. } => rest.iter().for_each(|facts| facts.draw(cx, self.turns.page)),
            Body::Synopsis(text) => {
                text.pager.set(self.turns.page, pages);
                text.draw(cx);
            }
        }
        self.turns.draw(cx);
    }

    /// Parts what is known between the places for it, once.
    fn part(&mut self, text: &mut crate::gfx::TextRenderer, t: &Theme) {
        let Body::Details { known, beside, rest } = &mut self.body else { return };
        if rest.is_some() {
            return;
        }
        let title = self.book.metadata.title.as_str();
        // A name that is cut beside the cover is under the line too.
        let whole = self.layout.has_room(text, title, &self.author, t);
        let names = [("book-fact-title", title), ("book-fact-author", self.author.as_str())];
        let cut = names.into_iter().zip(whole).filter(|(_, whole)| !whole);
        let l10n = self.store.l10n();
        let mut below: Vec<Fact> = cut.map(|((key, name), _)| (l10n.t(key).into_owned(), name.to_owned())).collect();
        let [short, long] = self.layout.part_about(text, known.about.clone(), VALUE_LINES, t);
        *beside = short;
        below.extend(long);
        below.extend(known.file.iter().cloned());
        let mut groups = vec![(String::new(), below)];
        if !known.stats.is_empty() {
            groups.push((l10n.t("book-stats-heading").into_owned(), known.stats.clone()));
        }
        *rest = Some(Facts::new(groups));
    }
}

impl Screen for About {
    fn fills_canvas(&self) -> bool {
        true
    }

    fn allows_top_drawer(&self) -> bool {
        self.question.is_none()
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.part(cx.text, t);
        self.frame.draw_top(cx);
        let title = &self.book.metadata.title;
        draw_cover(cx, self.cover.as_ref(), title, &self.book.metadata.authors, self.layout.cover);
        let mut end = self.layout.draw_names(cx, title, &self.author);
        if let Body::Details { beside, .. } = &self.body {
            end = self.layout.draw_about(cx, beside, end, VALUE_LINES as i32);
        }
        let area = self.layout.text(cx, end, self.frame.area(self.screen, t).bottom());
        self.draw_body(cx, area);
        self.frame.draw_bar(cx);
        if let Some(reset) = &self.reset {
            reset.draw(cx);
        }
        if let Some(question) = &mut self.question {
            question.draw(cx);
        }
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.pressed();
        let action = self.gesture(&g, cx);
        if self.pressed() != before {
            cx.redraw();
        }
        action
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if self.question.is_none() && self.turns.on_key(key).is_some() {
            cx.redraw();
        }
        Action::None
    }

    /// The reset has ended.
    fn on_background(&mut self, cx: &mut EventCx) {
        if reset_ended(&mut self.resetting.borrow_mut(), cx) {
            self.frame.reload();
            self.reload(cx.theme);
            cx.redraw();
        }
    }

    fn busy(&self) -> bool {
        self.resetting.borrow().is_some()
    }

    /// Back from Settings, where the hand may have changed.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.frame.reload();
        self.place(cx.theme);
        self.on_background(cx);
        cx.redraw();
    }

    fn deadline(&self) -> Option<Instant> {
        self.frame.deadline()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.frame.on_tick(cx.now) {
            cx.redraw();
        }
        Action::None
    }

    fn on_wake(&mut self, _now: Instant) {
        self.frame.reload();
    }
}

/// What Details says about a book besides its title and author.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Known {
    /// Series, language, format and status.
    pub about: Vec<Fact>,
    /// Its file, and what went wrong reading its metadata.
    pub file: Vec<Fact>,
    pub stats: Vec<Fact>,
    /// There is time to reset.
    has_time: bool,
}

impl Known {
    pub(super) fn of(book: &Book, state: &BookState, l10n: L10n) -> Self {
        let named = |key: &str, value: String| (l10n.t(key).into_owned(), value);
        let format = crate::library::format::BookFormat::label(&book.path);
        let status = status(state, l10n);
        let status = if state.hidden_from_continue {
            l10n.fmt("book-fact-status-removed", &[("status", status.into())])
        } else if state.pinned() {
            l10n.fmt("book-fact-status-pinned", &[("status", status.into())])
        } else {
            status
        };
        let language = format::language_describe(&book.metadata.language, state.language.as_ref(), l10n);
        let about = [
            format::series_label(&book.metadata, l10n).map(|series| named("book-fact-series", series)),
            Some(named("book-fact-language", language)),
            format.map(|format| named("book-fact-format", format.to_owned())),
            Some(named("book-fact-status", status)),
        ];
        let file = if book.metadata.amazon.is_some() {
            vec![named("book-fact-file", l10n.t("book-details-amazon").into_owned())]
        } else {
            let error = book.error.as_ref().map(|e| named("book-fact-metadata-error", e.clone()));
            [Some(named("book-fact-file", shown_path(&book.path))), error].into_iter().flatten().collect()
        };
        Self {
            about: about.into_iter().flatten().collect(),
            file,
            stats: reading_stats(state, l10n),
            has_time: state.stats.as_ref().is_some_and(|stats| stats.read_secs > 0),
        }
    }
}

/// The store folder's real path (.kobo/kepub) stays hidden; the file name
/// identifies the book.
fn shown_path(path: &Path) -> String {
    if crate::library::format::is_store_book(path) {
        path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
    } else {
        path.display().to_string()
    }
}

fn state_of(store: &Store, book: &Book) -> BookState {
    book.metadata.amazon.as_ref().map_or_else(|| store.book(&book.id), |amazon| amazon.state())
}

impl Books {
    /// The page Details of book `id`.
    pub(super) fn details_page(&mut self, id: &str, t: &Theme) -> Option<About> {
        // Home entries are stripped summaries; show the full record,
        // reading library.json if no index is in memory yet (rare).
        let book = self.full_book(id, true)?;
        let known = Known::of(&book, &state_of(&self.store, &book), self.l10n);
        Some(About::new(self, book, Body::Details { known, beside: Vec::new(), rest: None }, t))
    }

    /// The page Synopsis of book `id`, read from its file. A toast says why
    /// there is none.
    pub(super) fn synopsis_page(&mut self, id: &str, cx: &mut EventCx) -> Option<About> {
        let book = self.book(id)?.clone();
        let started = Instant::now();
        match library::read_synopsis(&book.path) {
            Ok(Some(html)) => {
                let mut text = PagedText::new(prose(&html, cx.theme, cx.l10n), "synopsis").without_pager();
                if text.is_empty() {
                    let empty = cx.l10n.t("library-synopsis-empty-sheet");
                    text = PagedText::new(prose(&empty, cx.theme, cx.l10n), "synopsis").without_pager();
                }
                log::debug!("synopsis read in {:?}", started.elapsed());
                Some(About::new(self, book, Body::Synopsis(Box::new(text)), cx.theme))
            }
            Ok(None) => {
                cx.toast(cx.l10n.t("library-synopsis-empty"), None);
                None
            }
            Err(e) => {
                let err = format!("{e:#}");
                cx.toast_error(cx.l10n.fmt("library-synopsis-error", &[("error", err.as_str().into())]));
                None
            }
        }
    }
}

/// The names of what is known about a book, each in its column, and Reset.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let mut page = Frame::new(&Store::at(std::env::temp_dir().join("verso-no-store")), String::new());
    let mut reset = Tile::wide(Icon::Trash, l10n.t("home-reset-stats"));
    reset.place(page.place(screen, true, t));
    let (needed, room) = reset.label_fit(t, text);
    let mut samples = vec![Parts::new("Details", screen, []).title(Rect { w: room, ..reset.rect() }, needed)];
    let names = ["book-fact-series", "book-fact-language", "book-fact-format", "book-fact-status"];
    let names = names.map(|key| l10n.t(key).into_owned());
    for (rect, needed) in Layout::new(screen, true, t).name_fits(text, &names, t) {
        samples.push(Parts::new("Details' names", screen, []).title(rect, needed));
    }
    samples
}

#[cfg(test)]
impl About {
    /// What Details knows.
    pub(super) fn known(&self) -> &Known {
        let Body::Details { known, .. } = &self.body else { panic!("a synopsis") };
        known
    }

    pub(super) fn text(&self) -> &PagedText {
        let Body::Synopsis(text) = &self.body else { panic!("details") };
        text
    }

    pub(super) fn beside(&self) -> &[Fact] {
        let Body::Details { beside, .. } = &self.body else { panic!("a synopsis") };
        beside
    }

    pub(super) fn rest(&self) -> &Facts {
        let Body::Details { rest: Some(facts), .. } = &self.body else { panic!("not laid out") };
        facts
    }

    pub(super) fn reset(&self) -> Option<Rect> {
        self.reset.as_ref().map(Tile::rect)
    }

    pub(super) fn question(&mut self) -> Option<&mut Question<String>> {
        self.question.as_mut()
    }

    pub(super) fn frame(&self) -> &Frame {
        &self.frame
    }

    pub(super) fn turns(&self) -> &PageHeader {
        &self.turns
    }
}
