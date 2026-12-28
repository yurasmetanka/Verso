//! The page of a book under the Text and Layout panels in Settings: of the
//! book open under Settings, or the one read last, laid out by the book thread
//! as each change is made. Without one (none was read, it is a PDF or a comic,
//! or it can't be opened), sample text in the interface's own drawing.
//!
//! The book thread has one book open, so this borrows it (`Worker::borrow`):
//! its replies are told from the reader's by their generation, those that are
//! not its own stay for the reader, and a reader under Settings lays its book
//! out again when it comes back (`Worker::take_borrowed`). A book opened for
//! the page alone is closed with it. Nothing here writes a place, a status or
//! reading time.

use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::document::thread::{Command, OpenBook, Paint, Reply, Worker};
use crate::document::{
    Alignment, FontFace, GeneratedPages, PUBLISHER_FONT, Paragraphs, Position, StablePages, TocEntry, Typography,
};
use crate::geom::Rect;
use crate::gfx::{ColorMode, Family, HAlign, TextRenderer, TextStyle, Weight};
use crate::library::Book;
use crate::library::format::BookFormat;
use crate::page_layout::{PageGeometry, PageLayout};
use crate::reader::bars::BarData;
use crate::screens::books::book_layout;
use crate::screens::reader::sample::{sample_data, sample_toc};
use crate::store::{Settings, Store};
use crate::ui::theme::{INK, INK_SOFT, PAPER, Theme};
use crate::ui::widget::DrawCx;

use super::Env;

/// Changes this close together make one layout, as in the reader.
const DEBOUNCE: Duration = Duration::from_millis(180);

/// What the engine is asked for.
#[derive(Clone, PartialEq)]
struct Look {
    typography: Typography,
    /// With what covers the page in `PageLayout::covered`.
    layout: PageLayout,
}

struct BookPage {
    engine: Rc<Worker>,
    generation: u64,
    /// To open; None with the reader's book open already.
    to_open: Option<Book>,
    /// The last look asked for.
    sent: Option<Look>,
    /// The next one goes out then.
    due: Option<Instant>,
    /// What is known of the book, and the page shown.
    open: OpenBook,
    /// The page came from a full layout, so that it can be drawn again
    /// without another.
    full: bool,
    /// A page is on its way.
    waiting: bool,
    dark: bool,
}

pub(super) struct Preview {
    store: Store,
    screen: Rect,
    /// What the bars leave of it.
    area: Rect,
    /// The page keeps clear of the lower bar too.
    whole: bool,
    /// None: the sample text.
    book: Option<BookPage>,
    sample_toc: Vec<TocEntry>,
}

/// The one read last, if it has text to lay out.
fn read_last(store: &Store) -> Option<Book> {
    let last = store.selected_home_book().or_else(|| Some(store.home_summary()?.books.into_iter().next()?.book))?;
    let text = !matches!(BookFormat::from_path(&last.path), Some(BookFormat::Pdf | BookFormat::Comic) | None);
    (text && last.path.exists()).then_some(last)
}

impl Preview {
    /// Asks for nothing until the first `show`.
    pub(super) fn new(env: &Env, screen: Rect, whole: bool) -> Self {
        let book = env.book.as_ref().and_then(|under| {
            let (to_open, open) = match &under.open {
                Some(open) if open.fixed => return None,
                Some(open) => (None, open.clone()),
                None => {
                    let last = read_last(&env.store)?;
                    let language = last.metadata.language.clone();
                    (Some(last), OpenBook { language, ..OpenBook::default() })
                }
            };
            Some(BookPage {
                engine: under.engine.clone(),
                generation: under.engine.borrow(to_open.is_none()),
                to_open,
                sent: None,
                due: None,
                open,
                full: false,
                waiting: true,
                dark: false,
            })
        });
        Self { store: env.store.clone(), screen, area: screen, whole, book, sample_toc: sample_toc() }
    }

    pub(super) fn place(&mut self, area: Rect) {
        self.area = area;
    }

    /// Settings opened over this page, from the Top Drawer, showed a page too:
    /// what this one knew of the book thread is gone.
    pub(super) fn on_return(&mut self, settings: &Settings, now: Instant, t: &Theme) {
        let Some(book) = self.book.as_mut().filter(|book| book.engine.borrower() != book.generation) else { return };
        book.generation = book.engine.borrow(book.to_open.is_none());
        (book.sent, book.due, book.full, book.waiting) = (None, None, false, true);
        self.show(settings, now, t);
    }

    /// The language of the book shown, for the fonts that are listed.
    pub(super) fn language(&self) -> String {
        self.book.as_ref().map(|book| book.open.language.clone()).unwrap_or_default()
    }

    /// `layout` for a page that keeps clear of the bars.
    fn clear_of_bars(&self, layout: &PageLayout) -> PageLayout {
        let above = (self.area.y - self.screen.y).max(0) as u32;
        let below = if self.whole { (self.screen.bottom() - self.area.bottom()).max(0) as u32 } else { 0 };
        PageLayout { covered: (above, below), ..layout.clone() }
    }

    pub(super) fn geometry(&self, layout: &PageLayout, t: &Theme) -> PageGeometry {
        self.clear_of_bars(layout).geometry(self.screen.w, self.screen.h, t.dpi)
    }

    /// Shows the page in these settings: asks for it at once the first time,
    /// then a moment after the last change.
    pub(super) fn show(&mut self, settings: &Settings, now: Instant, t: &Theme) {
        let look = self.look(settings);
        let screen = self.screen;
        let Some(book) = &mut self.book else { return };
        let Some(sent) = &book.sent else {
            return book.start(look, settings, &self.store, screen, t);
        };
        let font_px = look.typography.font_px(t.dpi);
        let changed = look.typography != sent.typography
            || look.layout.covered != sent.layout.covered
            || look.layout.moves_text(&sent.layout, screen.w, screen.h, font_px, book.rtl());
        book.due = changed.then_some(now + DEBOUNCE);
    }

    fn look(&self, settings: &Settings) -> Look {
        Look { typography: settings.typography.clone(), layout: self.clear_of_bars(&settings.page_layout) }
    }

    /// When `on_tick` has a page to ask for.
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.book.as_ref()?.due
    }

    pub(super) fn on_tick(&mut self, settings: &Settings, now: Instant) {
        let look = self.look(settings);
        if let Some(book) = self.book.as_mut().filter(|book| book.due.is_some_and(|due| now >= due)) {
            book.ask(look);
        }
    }

    /// The book thread's news. Whether they change what is drawn.
    pub(super) fn receive(&mut self) -> bool {
        let Some(book) = &mut self.book else { return false };
        let mut changed = false;
        for reply in book.engine.drain_for(book.generation) {
            match book.receive(reply) {
                Ok(news) => changed |= news,
                Err(why) => {
                    log::info!("Settings shows sample text: {why}");
                    self.book = None;
                    return true;
                }
            }
        }
        changed
    }

    /// A page is on its way, for scripted screenshots.
    pub(super) fn busy(&self) -> bool {
        self.book.as_ref().is_some_and(|book| book.waiting || book.due.is_some())
    }

    /// The page without its bars, over the whole screen.
    pub(super) fn draw(&mut self, cx: &mut DrawCx, settings: &Settings) {
        cx.fill(self.screen, PAPER);
        let g = self.geometry(&settings.page_layout, cx.theme);
        let Some(book) = &mut self.book else {
            let text = self.screen.split_top(g.top).1.split_bottom(g.bottom).1.inset_xy(g.side, 0);
            return draw_sample(cx, &settings.typography, &self.store.fonts(), text);
        };
        let dark = cx.canvas.is_dark();
        match &book.open.page {
            Some(page) if page.dark == dark => {
                match page.color {
                    ColorMode::Gray8 => cx.canvas.set_gray(&page.pixels),
                    ColorMode::Color32 => cx.canvas.set_rgba_opaque(&page.pixels),
                }
                // As thick as the reader draws it (`Reader::draw_page`).
                let line = cx.theme.mm(0.2).max(1);
                let line = if cx.canvas.mode() == ColorMode::Color32 { line * 3 / 2 } else { line };
                Paint::draw(&page.painted, cx.canvas, line);
            }
            // Dark mode was switched in the Top Drawer.
            Some(_) if book.dark != dark => {
                book.dark = dark;
                book.engine.set_dark(dark);
                if let Some(look) = book.sent.clone() {
                    book.ask(look);
                }
            }
            Some(_) => {}
            None => {
                let (words, style) = (cx.l10n.t("reader-opening-book"), cx.theme.text.detail);
                cx.label(&words, style, INK_SOFT, self.area, HAlign::Center);
            }
        }
    }

    /// Whether the page's bars run right to left.
    pub(super) fn rtl(&self) -> bool {
        self.book.as_ref().is_some_and(BookPage::rtl)
    }

    /// What the page's own bars show.
    pub(super) fn bar_data<'a>(&'a self, settings: &Settings, cx: &DrawCx) -> BarData<'a> {
        let Some(book) = &self.book else { return sample_data(&self.sample_toc, cx.l10n) };
        let live =
            BarData { clock: crate::clock::LocalTime::now(), battery: cx.battery, l10n: cx.l10n, ..BarData::default() };
        let open = &book.open;
        if open.pages == 0 {
            return live;
        }
        let (page, text) = (open.page.as_deref(), open.text.as_deref());
        let offset = page.and_then(|p| p.offset.or_else(|| text?.opened.get(&p.position.0).copied()));
        BarData {
            toc: &open.toc,
            title: &open.metadata.title,
            author: &open.metadata.authors,
            page: open.current,
            pages: open.pages,
            progress: page.map_or(0, |p| p.progress),
            offset,
            text,
            speed: Some(crate::reader::speed::TYPICAL_CHARS_PER_SEC),
            speed_estimated: true,
            page_map: Some(&open.page_map),
            stable: match text {
                None => GeneratedPages::Waiting,
                Some(text) if text.length == 0 => GeneratedPages::Screen,
                Some(text) => {
                    GeneratedPages::Generated(StablePages { length: text.length, chars: settings.page_chars() })
                }
            },
            ..live
        }
    }
}

impl BookPage {
    fn rtl(&self) -> bool {
        let declared = self.to_open.as_ref().and_then(|book| book.metadata.page_progression);
        crate::document::book_is_rtl(self.open.metadata.page_progression.or(declared), &self.open.language)
    }

    /// Asks for the first page.
    fn start(&mut self, look: Look, settings: &Settings, store: &Store, screen: Rect, t: &Theme) {
        self.dark = settings.dark_mode;
        self.engine.set_dark(self.dark);
        let Some(book) = &self.to_open else { return self.ask(look) };
        let state = store.book(&book.id);
        let language = crate::library::language::resolve(&book.metadata.language, state.language.as_ref());
        let mut layout = book_layout(settings, screen, t);
        layout.shaping = crate::document::effective_shaping(layout.shaping, &language, &book.metadata.title);
        layout.rtl = crate::document::book_is_rtl(book.metadata.page_progression, &language);
        self.open.language.clone_from(&language);
        self.engine.send(Command::Hinting(settings.font_hinting));
        self.engine.send(Command::DeepBlacks(settings.deep_blacks));
        self.engine.send(Command::Open {
            generation: self.generation,
            path: book.path.clone(),
            language,
            layout,
            typography: look.typography.clone(),
            page: look.layout.clone(),
            progress: state.raw_progress(),
            position: state.position,
            pdf: None,
        });
        self.sent = Some(look);
    }

    /// Asks for the page in `look`.
    fn ask(&mut self, look: Look) {
        let contrast = |look: &Look| Typography::CONTRAST.clamp(look.typography.contrast);
        (self.due, self.waiting) = (None, true);
        let before = self.sent.replace(look.clone());
        if before.as_ref().is_none_or(|before| contrast(before) != contrast(&look)) {
            self.engine.send(Command::Contrast(contrast(&look)));
        }
        // Contrast and dark mode draw the same page again.
        let same_layout = before.is_some_and(|before| {
            let typography = Typography { contrast: look.typography.contrast, ..before.typography };
            Look { typography, ..before } == look
        });
        if let Some(page) = self.open.page.as_ref().filter(|_| same_layout && self.full) {
            return self.engine.send(Command::Page {
                generation: self.generation,
                number: page.number,
                part: page.part,
                dark: self.dark,
                prefetch: false,
            });
        }
        // The page still shown is of the layout before.
        self.full = false;
        self.engine.send(Command::Layout {
            generation: self.generation,
            typography: look.typography,
            page: look.layout,
            position: self.open.page.as_ref().map_or_else(Position::default, |page| page.position.clone()),
            pdf: None,
            // A preview says nothing of the book, so the first layout of one
            // that isn't known yet is a full one.
            preview: self.open.pages > 0,
            shaping: None,
            language: None,
            rtl: None,
        });
    }

    /// Whether it changes what is drawn; Err when there is no page to show.
    fn receive(&mut self, reply: Reply) -> Result<bool, String> {
        match reply {
            Reply::Opened { pdf: Some(_), .. } => return Err("the book has no text to lay out".into()),
            Reply::Opened { metadata, toc, page_map, pages, current, .. } => {
                let open = std::mem::take(&mut self.open);
                self.open = OpenBook { metadata, toc, page_map, pages: pages.max(1), current, ..open };
            }
            Reply::Contents { toc, .. } => self.open.toc = toc,
            Reply::TextMap { map, .. } => {
                self.open.text = Some(map.clone());
                // The reader's too, which takes it under any later generation: it
                // is sent once for each time a book opens.
                if self.to_open.is_none() {
                    self.engine.put_back(Reply::TextMap { map, generation: self.open.opened });
                }
            }
            Reply::Page(page) => (self.open.page, self.full, self.waiting) = (Some(page), true, false),
            Reply::Preview(page) => (self.open.page, self.full, self.waiting) = (Some(page), false, false),
            Reply::PageFailed { message, .. } | Reply::Error { message, .. } => return Err(message),
            _ => return Ok(false),
        }
        Ok(true)
    }
}

impl Drop for BookPage {
    fn drop(&mut self) {
        // A page of Settings built after this one may have the book by now.
        if self.to_open.is_some() && self.sent.is_some() && self.engine.borrower() == self.generation {
            self.engine.send(Command::CloseOwn(self.generation));
        }
    }
}

/// Two paragraphs in the chosen look, as far as the interface can draw it.
fn draw_sample(cx: &mut DrawCx, typography: &Typography, fonts: &[FontFace], rect: Rect) {
    let size = typography.font_px(cx.theme.dpi) as f32;
    let weight = if typography.weight >= 500 { Weight::SemiBold } else { Weight::Regular };
    let style = TextStyle::new(size, weight, sample_family(cx.text, typography, fonts)).gray(INK);
    let line_height = (size * 1.2 * (typography.line_spacing as f32 / 100.0)).round();
    let (indent, gap) = match typography.paragraphs {
        Paragraphs::Book | Paragraphs::Indented => (true, 0.0),
        Paragraphs::Spaced => (typography.spaced_indent, size * typography.paragraph_spacing as f32 / 100.0),
    };
    let justify = typography.alignment != Alignment::Left;
    let sample = [cx.l10n.t("text-sample-1"), cx.l10n.t("text-sample-2")];
    cx.text.draw_sample(cx.canvas, &[&*sample[0], &*sample[1]], style, line_height, indent, gap, justify, rect);
}

/// The sample's font. `PUBLISHER_FONT` and a name that isn't installed fall
/// back to Literata rather than to a font the renderer would pick.
fn sample_family(text: &mut TextRenderer, typography: &Typography, fonts: &[FontFace]) -> Family {
    let name = typography.font.as_str();
    match fonts.iter().find(|font| font.name == name && name != PUBLISHER_FONT) {
        Some(face) => text.book_family(&face.name, face.file.as_deref()),
        None => Family::Serif,
    }
}
