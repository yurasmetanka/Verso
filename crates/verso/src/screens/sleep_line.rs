//! The line under a sleep cover: how far the book is, in up to two texts and a
//! progress line (`SleepLine::of`), in the rows its cover leaves free at the
//! bottom of the screen (`library::covers::sleep_strip`).
//!
//! Sleep only decodes the prepared cover, so the line isn't baked into its file
//! but drawn as a picture of those rows (`strip`), which turns and inverts as
//! the cover does. It isn't drawn into the cover: Deeper blacks would darken it.
//! A book without a cover has the line on the page with its title (`draw`). The
//! settings panel draws the same line in its small picture, at a `scale`.
//!
//! What isn't known gives way: no time, the pages; no chapters, the same for
//! the book; nothing at all, no line.

use image::GrayImage;

use crate::geom::Rect;
use crate::gfx::{Canvas, ColorMode, HAlign, IconRenderer, TextRenderer, TextStyle, Weight};
use crate::i18n::L10n;
use crate::library::Book;
use crate::library::covers::strip_px;
use crate::library::format::BookFormat;
use crate::library::home::Status;
use crate::reader::reading_info::ReadingInfo;
use crate::screens::format;
use crate::screens::stats::grouped;
use crate::store::{Settings, SleepProgress, SleepText};
use crate::ui::theme::{INK, LineStyle, PAPER, TRACK, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::progress::{BarLook, ChapterBar, Mark};

/// From the cover down to the progress line, and to the texts under it or
/// without one: 20, 38 and 18 px at 300 dpi.
const BAR_TOP_MM: f32 = 1.7;
const TEXT_TOP_MM: f32 = 3.2;
const TEXT_ALONE_TOP_MM: f32 = 1.5;
const TEXT_LINE_MM: f32 = 4.4;
/// Between two texts, at least.
const APART_MM: f32 = 3.0;
/// A cover nearer the edges of the screen than this has the line at the page's
/// margins, like one that fills the screen: at the very edge it would read as
/// cut off.
const EDGE_MM: f32 = 2.0;
/// The line under a very narrow cover, in percent of the screen's width.
const LEAST_WIDTH: i32 = 60;
/// The empty part of the progress line on black. On white it is `TRACK`.
const TRACK_ON_BLACK: u8 = 0x55;

#[derive(Clone, Debug, PartialEq)]
pub struct SleepLine {
    texts: Vec<Text>,
    bar: Option<Bar>,
}

#[derive(Clone, Debug, PartialEq)]
enum Text {
    /// What is left of something, and the same without what it is of, for
    /// where both texts don't fit. Never cut.
    Number { full: String, short: String },
    /// A name as the bars split it: where it is cut the head gives way first.
    Title { head: String, tail: String },
}

#[derive(Clone, Debug, PartialEq)]
struct Bar {
    marks: Vec<Mark>,
    at: f32,
}

/// Where the line goes in the strip under a cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Under {
    /// The strip's height.
    pub strip: u32,
    /// How wide the cover itself is.
    pub cover_width: u32,
    /// The sides of the cover, and the strip, are white, not black.
    pub white: bool,
}

/// What a line is drawn with.
pub struct Pens<'a> {
    pub text: &'a mut TextRenderer,
    pub icons: &'a mut IconRenderer,
    pub theme: &'a Theme,
    pub l10n: L10n,
}

/// What is known of the page the book is at.
struct Facts<'a> {
    book: &'a Book,
    progress: u32,
    info: Option<&'a ReadingInfo>,
    has_chapters: bool,
    l10n: L10n,
}

impl<'a> Facts<'a> {
    fn of(book: &'a Book, status: &'a Status, l10n: L10n) -> Self {
        let info = status.reading_info.as_deref();
        // Not by the chapter's name: without Contents that is the book's title
        // as its file has it, which needn't be the Library's. Only a save from
        // before the marks, which has no main pages either, goes by it.
        let named = |info: &ReadingInfo| info.main_pages == 0 && info.chapter(&book.metadata.title).is_some();
        let has_chapters = info.is_some_and(|info| !info.marks.is_empty() || named(info));
        Self { book, progress: status.progress.min(10_000), info, has_chapters, l10n }
    }

    fn minutes(&self, chapter: bool) -> Option<String> {
        // A comic has no reading speed (as on Home).
        let info = self.info.filter(|_| BookFormat::from_path(&self.book.path) != Some(BookFormat::Comic))?;
        let minutes = if chapter { info.chapter_minutes } else { info.book_minutes }?;
        Some(format::minutes_left(minutes, info.estimated, self.l10n))
    }

    fn pages_left(&self, chapter: bool) -> Option<usize> {
        if chapter {
            return self.info.map(|info| info.left);
        }
        self.info?.pages().map(|(page, pages)| pages - page)
    }

    /// The chapter's name as the bars split it, or the book's before the first
    /// chapter and in a book without them.
    fn title(&self) -> (String, String) {
        let info = self.info.filter(|_| self.has_chapters);
        let chapter = info.and_then(|info| info.chapter(&self.book.metadata.title));
        let whole = || (crate::screens::reader::book_title(self.book), String::new());
        chapter.map_or_else(whole, |(head, tail)| (head.to_owned(), tail.to_owned()))
    }

    fn percent(&self) -> String {
        format!("{}%", self.progress / 100)
    }

    /// How far the chapter is, by its pages ("4 / 16", or "[4 / 16]" in one
    /// that isn't part of the book's text).
    fn chapter_at(&self) -> Option<f32> {
        let pages = self.info.filter(|_| self.has_chapters)?.chapter_page.trim_matches(['[', ']']);
        let (page, pages) = pages.split_once('/')?;
        let (page, pages) = (page.trim().parse::<f32>().ok()?, pages.trim().parse::<f32>().ok()?);
        (pages > 0.0).then(|| (page / pages).clamp(0.0, 1.0))
    }

    fn time(&self, chapter: bool) -> Option<Text> {
        let time = self.minutes(chapter)?;
        let id = if chapter { "sleep-line-chapter-time" } else { "sleep-line-book-time" };
        let say = |id| self.l10n.fmt(id, &[("time", time.as_str().into())]);
        Some(Text::Number { full: say(id), short: say("home-time-left") })
    }

    fn pages(&self, chapter: bool) -> Option<Text> {
        let left = self.pages_left(chapter)?;
        let id = if chapter { "sleep-line-chapter-pages" } else { "sleep-line-book-pages" };
        let number = grouped(left as u64, self.l10n);
        let say = |id| self.l10n.fmt(id, &[("count", left.into()), ("number", number.as_str().into())]);
        Some(Text::Number { full: say(id), short: say("sleep-line-pages") })
    }

    fn text(&self, choice: SleepText) -> Text {
        let chapter = self.has_chapters;
        match choice {
            SleepText::ChapterTime => self.time(chapter).or_else(|| self.pages(chapter)),
            SleepText::ChapterPages => self.pages(chapter),
            SleepText::BookTime => self.time(false).or_else(|| self.pages(false)),
            SleepText::BookPages => self.pages(false),
            SleepText::BookPercent => None,
            SleepText::ChapterTitle => {
                let (head, tail) = self.title();
                Some(Text::Title { head, tail })
            }
        }
        .unwrap_or_else(|| Text::plain(self.percent()))
    }
}

/// What `choice` says now, in short, for its tile in the settings: "31 min",
/// "12". None while it isn't known.
pub fn value(choice: SleepText, book: &Book, status: &Status, l10n: L10n) -> Option<String> {
    let facts = Facts::of(book, status, l10n);
    facts.info?;
    let chapter = facts.has_chapters;
    let pages = |left: usize| grouped(left as u64, l10n);
    match choice {
        SleepText::ChapterTime => facts.minutes(true).filter(|_| chapter),
        SleepText::ChapterPages => facts.pages_left(true).filter(|_| chapter).map(pages),
        SleepText::ChapterTitle => {
            let (head, tail) = facts.title();
            chapter.then(|| head + &tail)
        }
        SleepText::BookPercent => Some(facts.percent()),
        SleepText::BookTime => facts.minutes(false),
        SleepText::BookPages => facts.pages_left(false).map(pages),
    }
}

impl SleepLine {
    /// None when it is off, empty, or nothing is known of the book.
    pub fn of(settings: &Settings, book: &Book, status: &Status, l10n: L10n) -> Option<Self> {
        let (chosen, progress) = (&settings.sleep_line_texts, settings.sleep_line_progress);
        if !settings.sleep_line || !status.is_started() || (chosen.is_empty() && progress == SleepProgress::None) {
            return None;
        }
        if status.finished && !status.rereading {
            let finished = || Text::plain(l10n.t("sleep-line-finished").into_owned());
            return Some(Self {
                texts: chosen.first().map(|_| finished()).into_iter().collect(),
                bar: (progress != SleepProgress::None).then(|| Bar { marks: Vec::new(), at: 1.0 }),
            });
        }
        let facts = Facts::of(book, status, l10n);
        let mut texts: Vec<Text> = Vec::new();
        for text in chosen.iter().map(|&choice| facts.text(choice)) {
            // Two choices can come to the same where one isn't known.
            if !texts.contains(&text) {
                texts.push(text);
            }
        }
        let whole = |marks| Bar { marks, at: facts.progress as f32 / 10_000.0 };
        let bar = match progress {
            SleepProgress::None => None,
            SleepProgress::Chapter => {
                Some(facts.chapter_at().map_or_else(|| whole(Vec::new()), |at| Bar { marks: Vec::new(), at }))
            }
            SleepProgress::Book => Some(whole(facts.info.map_or_else(Vec::new, |info| {
                let mark = |&(at, level): &(u16, u8)| Mark { at: f32::from(at) / 10_000.0, level: level.into() };
                info.marks.iter().map(mark).collect()
            }))),
        };
        Some(Self { texts, bar })
    }

    /// The rows under a cover with the line in them, `w` wide, for
    /// `Canvas::blit_dithered_gray_picture`. `scale` is the picture's to the
    /// screen's.
    pub fn strip(&self, w: u32, under: Under, scale: f32, pens: &mut Pens) -> GrayImage {
        let h = under.strip.max(1);
        let mut canvas = Canvas::with_mode(w, h, ColorMode::Gray8);
        let (ground, colours) = if under.white { (PAPER, ON_WHITE) } else { (0, ON_BLACK) };
        canvas.fill(ground);
        let mut hints = Vec::new();
        let mut cx = DrawCx::new(&mut canvas, pens.text, pens.icons, pens.theme, pens.l10n, &mut hints);
        let (x, width) = span(w as i32, under.cover_width as i32, scale, pens.theme);
        self.draw_at(&mut cx, Rect::new(x, 0, width, h as i32), colours, scale);
        GrayImage::from_raw(w, h, canvas.gray_data().to_vec()).expect("sized")
    }

    /// Draws it black at the bottom of the page, for a book without a cover.
    pub fn draw(&self, cx: &mut DrawCx) {
        let strip = strip_px(!self.texts.is_empty(), self.bar.is_some(), cx.theme.dpi) as i32;
        let page = cx.bounds();
        let rows = Rect::new(page.x, page.bottom() - strip, page.w, strip);
        self.draw_at(cx, rows.inset_xy(cx.theme.sizes.margin_page, 0), ON_WHITE, 1.0);
    }

    /// `rect` is as wide as the line, and starts where the cover ends.
    fn draw_at(&self, cx: &mut DrawCx, rect: Rect, colours: Colours, scale: f32) {
        let t = cx.theme;
        let mm = |v: f32| (v * t.dpi / 25.4 * scale).round() as i32;
        if let Some(bar) = &self.bar {
            let look = BarLook::default();
            let sized = |px: i32| ((px as f32 * scale).round() as i32).max(1);
            let pieces = ChapterBar::new(&bar.marks, rect.w, sized(look.gap(t)), sized(BarLook::least(t)));
            let (y, h) = (rect.y + mm(BAR_TOP_MM), sized(t.sizes.bar_line));
            let read = pieces.x_of(bar.at);
            for piece in pieces.pieces() {
                let split = read.clamp(piece.start, piece.end);
                cx.fill(Rect::new(rect.x + piece.start, y, split - piece.start, h), colours.read);
                cx.fill(Rect::new(rect.x + split, y, piece.end - split, h), colours.rest);
            }
        }
        let style = t.text.row_title.style.weight(Weight::Regular);
        let style = LineStyle { style: style.size((style.size * scale).max(1.0)), line: mm(TEXT_LINE_MM) };
        let top = rect.y + mm(if self.bar.is_some() { TEXT_TOP_MM } else { TEXT_ALONE_TOP_MM });
        let fitted = fit(&self.texts, rect.w, mm(APART_MM), style.style, cx.text);
        for (i, (text, w)) in fitted.iter().enumerate() {
            let x = if i == 0 { rect.x } else { rect.right() - w };
            cx.label(text, style, colours.read, Rect::new(x, top, *w, style.line), HAlign::Left);
        }
    }
}

impl Text {
    fn plain(text: String) -> Self {
        Self::Number { full: text.clone(), short: text }
    }

    fn full(&self) -> String {
        match self {
            Self::Number { full, .. } => full.clone(),
            Self::Title { head, tail } => format!("{head}{tail}"),
        }
    }
}

#[derive(Clone, Copy)]
struct Colours {
    /// The texts, and what is read of the progress line.
    read: u8,
    rest: u8,
}
const ON_BLACK: Colours = Colours { read: PAPER, rest: TRACK_ON_BLACK };
const ON_WHITE: Colours = Colours { read: INK, rest: TRACK };

/// Where the line is on a screen `w` wide: as wide as the cover, but not too
/// narrow to read and not at the screen's edges.
fn span(w: i32, cover: i32, scale: f32, t: &Theme) -> (i32, i32) {
    let scaled = |px: i32| (px as f32 * scale).round() as i32;
    let width = if cover > w - 2 * scaled(t.mm(EDGE_MM)) {
        w - 2 * scaled(t.sizes.margin_page)
    } else {
        cover.max(w * LEAST_WIDTH / 100)
    };
    ((w - width) / 2, width)
}

/// The texts as they fit `w`, each with the width it has. First the numbers
/// leave out what they are of, then a title is cut; of two numbers without room
/// even so the second is left out.
fn fit(texts: &[Text], w: i32, apart: i32, style: TextStyle, text: &mut TextRenderer) -> Vec<(String, i32)> {
    let mut measured = |words: String| {
        let w = text.width(&words, style).ceil() as i32;
        (words, w)
    };
    let taken = |texts: &[(String, i32)]| texts.iter().map(|(_, w)| w + apart).sum::<i32>() - apart;
    let mut fitted: Vec<_> = texts.iter().map(|text| measured(text.full())).collect();
    if fitted.is_empty() || taken(&fitted) <= w {
        return fitted;
    }
    for (fitted, text) in fitted.iter_mut().zip(texts) {
        if let Text::Number { short, .. } = text {
            *fitted = measured(short.clone());
        }
    }
    if taken(&fitted) <= w {
        return fitted;
    }
    let title = texts.iter().enumerate().find_map(|(i, text)| match text {
        Text::Title { head, tail } => Some((i, head, tail)),
        Text::Number { .. } => None,
    });
    let Some((i, head, tail)) = title else {
        fitted.truncate(1);
        return fitted;
    };
    let room = w - (taken(&fitted) - fitted[i].1);
    let (_, tail_w) = measured(tail.clone());
    let mut cut = |words: &str, room: i32| {
        let line = text.wrap(words, style, room.max(1), 1).lines.pop();
        line.map_or_else(String::new, |line| line.text)
    };
    // A tail with no room for its head beside it is cut itself.
    let words = if tail_w < room / 2 { cut(head, room - tail_w) + tail } else { cut(&fitted[i].0, room) };
    let w = text.width(&words, style).ceil() as i32;
    fitted[i] = (words, w.min(room));
    fitted
}

#[cfg(test)]
mod tests;
