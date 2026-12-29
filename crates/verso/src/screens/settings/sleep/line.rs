//! The panel of the line under a sleep cover: whether it shows, up to two
//! texts, and its progress line. On top is the lower part of the sleep screen
//! as it will be, drawn by the line's own code (`screens::sleep_line`) under the
//! last-read book's cover. The library worker makes that cover small once; until
//! it has, the line shows on the sides' colour, and every tap after that only
//! scales it again.
use std::sync::Arc;

use image::GrayImage;

use super::*;
use crate::geom::Rect;
use crate::library::covers::{self, CoverImage};
use crate::library::home::{Entry, Status};
use crate::library::worker::SleepPreview;
use crate::screens::settings::model::Face;
use crate::screens::settings::panel::WIDE_MM;
use crate::screens::sleep_line::{self, Pens, SleepLine, Under};
use crate::store::{SleepProgress, SleepText};
use crate::ui::theme::Theme;
use crate::ui::widget::DrawCx;

const CHAPTER: [(SleepText, &str); 3] = [
    (SleepText::ChapterTime, "sleep-line-time-left"),
    (SleepText::ChapterPages, "sleep-line-pages-left"),
    (SleepText::ChapterTitle, "sleep-line-title"),
];
const BOOK: [(SleepText, &str); 3] = [
    (SleepText::BookPercent, "sleep-line-percent"),
    (SleepText::BookTime, "sleep-line-time-left"),
    (SleepText::BookPages, "sleep-line-pages-left"),
];
const PROGRESS: [(SleepProgress, &str); 3] = [
    (SleepProgress::None, "sleep-line-progress-none"),
    (SleepProgress::Chapter, "sleep-line-progress-chapter"),
    (SleepProgress::Book, "sleep-line-progress-book"),
];
/// The picture, 236 px at 300 dpi.
const PICTURE_MM: f32 = 20.0;

/// "Time left, progress"; Off also with nothing chosen.
pub(in super::super) fn line_summary(s: &Settings, l10n: L10n) -> String {
    let word = |text: &SleepText| match text {
        SleepText::ChapterTime | SleepText::BookTime => "sleep-line-summary-time",
        SleepText::ChapterPages | SleepText::BookPages => "sleep-line-summary-pages",
        SleepText::ChapterTitle => "sleep-line-summary-title",
        SleepText::BookPercent => "sleep-line-summary-percent",
    };
    let mut words: Vec<_> = s.sleep_line_texts.iter().map(word).collect();
    words.dedup();
    words.extend((s.sleep_line_progress != SleepProgress::None).then_some("sleep-line-summary-progress"));
    if !s.sleep_line || words.is_empty() {
        return l10n.t("sleep-line-off").into_owned();
    }
    listed(words.into_iter().map(|word| Some(l10n.t(word).into_owned())), l10n)
}

pub(in super::super) struct SleepLinePage {
    store: Store,
    /// The panel held in portrait, as sleep covers are.
    screen: (u32, u32),
    /// The book read last, at the page it was left on.
    book: Option<Entry>,
    cover: Option<Arc<SleepPreview>>,
    /// The picture drawn last, and what it was drawn from.
    picture: Option<(Drawn, Picture)>,
}

/// The cover's part, and the line's rows under it.
type Picture = (CoverImage, Option<GrayImage>);

/// All a picture depends on.
#[derive(Clone, PartialEq)]
struct Drawn {
    size: (u32, u32),
    fill: bool,
    white: bool,
    strip: u32,
    line: Option<SleepLine>,
    /// The cover has come, or there is none.
    ready: bool,
}

impl SleepLinePage {
    /// `opened`: it shows, and needs the book; search only builds its rows.
    pub(in super::super) fn new(t: &Theme, screen: Rect, store: Store, opened: bool) -> Self {
        let screen = match store.panel() {
            (0, _) | (_, 0) => (screen.w.min(screen.h) as u32, screen.w.max(screen.h) as u32),
            panel => panel,
        };
        let book = if opened { store.last_read() } else { None };
        // The book's own record is newer than Home's while it is open.
        let book = book.map(|entry| {
            let state = store.book(&entry.book.id);
            let status = if state.last_opened > 0 { Status::from(&state) } else { entry.status };
            Entry { status, ..entry }
        });
        if book.is_some()
            && let Some(worker) = store.running_library_worker()
        {
            let width = (t.mm(WIDE_MM) - 2 * t.sizes.pad_panel).max(1) as u32;
            worker.prepare_sleep_preview(width, width * screen.1 / screen.0);
        }
        Self { store, screen, book, cover: None, picture: None }
    }

    /// The lower part of the sleep screen, `width` × `height`.
    fn picture(&self, drawn: &Drawn, scale: f32, pens: &mut Pens) -> Picture {
        let (w, h) = drawn.size;
        let ground = if drawn.white { 255 } else { 0 };
        let whole = (self.screen.1 as f32 * scale).round() as u32;
        let strip = (drawn.strip as f32 * scale).round() as u32;
        let room = (w, whole.saturating_sub(strip).max(1));
        let cover = self.cover.as_ref().and_then(|preview| preview.cover.as_ref());
        // Until it comes, most covers are 2:3.
        let (iw, ih) = cover.map_or((2, 3), CoverImage::dimensions);
        let across = room.0 as f32 / iw as f32;
        let down = |high: u32| high as f32 / ih as f32;
        // Fill's part of the whole screen, made lower for the strip.
        let (by, lower) = if drawn.fill {
            (across.max(down(whole)), room.1 as f32 / whole.max(1) as f32)
        } else {
            (across.min(down(room.1)), 1.0)
        };
        let size = |side: u32, by: f32| ((side as f32 * by).round() as u32).max(1);
        let (cw, ch) = (size(iw, by), size(ih, by * lower));
        // From the top of the part that shows.
        let at = |room: u32, side: u32| (i64::from(room) - i64::from(side)) / 2;
        let (x, y) = (at(room.0, cw), at(room.1, ch) - (i64::from(whole) - i64::from(h)));
        let part = h.saturating_sub(strip).max(1);
        let picture = match cover.map(|cover| covers::resize(cover, cw, ch)) {
            Some(CoverImage::Rgb(cover)) => {
                let mut picture = image::RgbImage::from_pixel(w, part, image::Rgb([ground; 3]));
                image::imageops::replace(&mut picture, &cover, x, y);
                CoverImage::Rgb(picture)
            }
            cover => {
                let mut picture = GrayImage::from_pixel(w, part, image::Luma([ground]));
                if let Some(CoverImage::Gray(cover)) = cover {
                    image::imageops::replace(&mut picture, &cover, x, y);
                }
                CoverImage::Gray(picture)
            }
        };
        let line = drawn.line.as_ref().map(|line| {
            let none = self.cover.as_ref().is_some_and(|preview| preview.cover.is_none());
            let cover_width = if none { w } else { cw.min(w) };
            line.strip(w, Under { strip, cover_width, white: drawn.white }, scale, pens)
        });
        (picture, line)
    }
}

impl Drop for SleepLinePage {
    fn drop(&mut self) {
        if self.book.is_some()
            && let Some(worker) = self.store.running_library_worker()
        {
            worker.drop_sleep_preview();
        }
    }
}

impl Page for SleepLinePage {
    fn id(&self) -> PageId {
        PageId::SleepLine
    }

    fn panel_mm(&self) -> f32 {
        WIDE_MM
    }

    fn sections(&self) -> Vec<Section> {
        let (s, l10n) = (self.store.settings(), self.store.l10n());
        let on = s.sleep_line;
        let texts = |id: RowId, choices: &[(SleepText, &'static str)]| {
            let value = |text| self.book.as_ref().and_then(|e| sleep_line::value(text, &e.book, &e.status, l10n));
            Row::choice(id, "", choices.iter().map(|(_, key)| l10n.t(key)), None)
                .faces(choices.iter().map(|&(text, _)| Face::Value(value(text))))
                .chosen_options(choices.iter().map(|(text, _)| on && s.sleep_line_texts.contains(text)))
                .columns(3)
                .enabled(on)
        };
        let mut progress = choice("line_progress", &PROGRESS, s.sleep_line_progress, l10n).columns(3).enabled(on);
        if !on && let super::super::model::Kind::Choice { selected, .. } = &mut progress.kind {
            // Off, none is marked, though all are kept.
            *selected = None;
        }
        let show = Row::switch("line_show", l10n.t("sleep-line-show"), on)
            .search(l10n.t("sleep-line-show-search"))
            .keywords(l10n.keywords("sleep-kw-line"));
        let mut sections = Vec::new();
        if self.book.is_some() {
            sections.push(Section::new(vec![Row::custom("line_picture", "").high(PICTURE_MM)]));
        }
        sections.extend([
            Section::new(vec![show]),
            Section::labelled(l10n.t("sleep-line-chapter"), vec![texts("line_chapter", &CHAPTER)]),
            Section::labelled(l10n.t("sleep-line-book"), vec![texts("line_book", &BOOK)]),
            Section::labelled(l10n.t("sleep-line-progress"), vec![progress]),
        ]);
        sections
    }

    fn on_row(&mut self, id: RowId, event: RowEvent, cx: &mut EventCx) -> Action {
        let toggle = |s: &mut Settings, text: SleepText| s.sleep_line_texts = text.toggled(&s.sleep_line_texts);
        match (id, event) {
            ("line_show", RowEvent::Switch(on)) => save_sleep(&self.store, cx, true, |s| s.sleep_line = on),
            ("line_chapter", RowEvent::Choose(i)) => save_sleep(&self.store, cx, true, |s| toggle(s, CHAPTER[i].0)),
            ("line_book", RowEvent::Choose(i)) => save_sleep(&self.store, cx, true, |s| toggle(s, BOOK[i].0)),
            ("line_progress", RowEvent::Choose(i)) => {
                save_sleep(&self.store, cx, true, |s| s.sleep_line_progress = PROGRESS[i].0);
            }
            _ => {}
        }
        Action::None
    }

    fn draw_custom(&mut self, _id: RowId, rect: Rect, cx: &mut DrawCx) {
        let Some(entry) = &self.book else { return };
        let s = self.store.settings();
        let line = SleepLine::of(&s, &entry.book, &entry.status, cx.l10n);
        // A book without a cover has the line on the page with its title.
        let bare = self.cover.as_ref().is_some_and(|preview| preview.cover.is_none());
        let drawn = Drawn {
            size: (rect.w as u32, rect.h as u32),
            fill: s.sleep_cover_fit == SleepFit::Fill,
            white: bare || s.sleep_cover_background == SleepBackground::White,
            strip: if line.is_some() { covers::sleep_strip(&s, cx.theme.dpi) } else { 0 },
            line,
            ready: self.cover.is_some(),
        };
        if self.picture.as_ref().is_none_or(|(was, _)| *was != drawn) {
            let mut pens = Pens { text: cx.text, icons: cx.icons, theme: cx.theme, l10n: cx.l10n };
            let picture = self.picture(&drawn, rect.w as f32 / self.screen.0 as f32, &mut pens);
            self.picture = Some((drawn, picture));
        }
        if let Some((_, (cover, line))) = &self.picture {
            let (above, under) = rect.split_top(cover.height() as i32);
            cover.blit(cx.canvas, above);
            if let Some(line) = line {
                cx.canvas.blit_dithered_gray_picture(under, line.as_raw(), line.width() as usize);
            }
        }
    }

    fn on_background(&mut self, cx: &mut EventCx) {
        let Some(entry) = self.book.as_ref().filter(|_| self.cover.is_none()) else { return };
        let ready = self.store.running_library_worker().and_then(|worker| worker.sleep_preview());
        if let Some(ready) = ready.filter(|preview| preview.id == entry.book.id) {
            self.cover = Some(ready);
            cx.redraw();
        }
    }
}
