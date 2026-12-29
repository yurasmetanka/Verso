//! The end of a book: a panel at the side of the hand. A forward tap on the
//! last page opens it over the page; the book is already marked finished.
//! Over its tiles it has the book's title and how long it took to read
//! (`read_line`), counting the sitting not yet written. The next book in the
//! folder is a tile of its own with its cover, which comes after the panel
//! (`Covers`). *Home* closes the book and *Not finished* unmarks it. A tap
//! outside closes the panel, and the book stays finished.
use crate::geom::Rect;
use crate::gfx::{Icon, TextRenderer};
use crate::i18n::L10n;
use crate::library::{Book, Cover};
use crate::screens::format::duration;
use crate::screens::question::{Head, Title, WIDTHS_MM, page_area};
use crate::screens::stats::{Covers, draw_picture};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::Tile;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};

/// Room for the book's title and its time on a line each: 92 px at 300 dpi.
const ROOM_MM: f32 = 7.8;
/// The most lines of the book's title.
const TITLE_LINES: usize = 2;
/// The next book's tile: 176 px, its cover 92 × 138 px.
const NEXT_MM: f32 = 14.9;
const COVER_MM: (f32, f32) = (7.8, 11.7);
/// From its cover to its words, and from line to line of its title.
const COVER_GAP_MM: f32 = 2.37;
const NEXT_LINE_MM: f32 = 3.73;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum EndEvent {
    Close,
    Undo,
    Next,
    Home,
}

/// The next book in the folder, as its tile shows it.
struct Next {
    title: String,
    authors: String,
    cover: Option<String>,
    covers: Covers,
    /// Without a label: `draw_next` fills it.
    tile: Tile,
}

pub(super) struct EndPanel {
    head: Head,
    next: Option<Next>,
    home: Tile,
    undo: Tile,
    /// None until the first draw.
    panel: Option<SidePanel>,
    outside: bool,
}

/// `6 h 12 min, over 8 days` or `45 min`; nothing under a minute.
pub(super) fn read_line(stats: &crate::stats::BookStats, l10n: L10n) -> Option<String> {
    if stats.read_secs < 60 {
        return None;
    }
    let time = duration(stats.read_secs as f32, l10n);
    Some(match stats.days_read {
        0 | 1 => time,
        days => l10n.fmt("end-read-over-days", &[("time", time.into()), ("days", days.into())]),
    })
}

impl EndPanel {
    /// `title` is the finished book's; `read` its `read_line`; `next` the
    /// next book, when the folder has one, and what loads its cover.
    pub fn new(title: &str, read: Option<String>, next: Option<(&Book, Covers)>, l10n: L10n) -> Self {
        let mut head = Head::new(Title::plain(l10n.t("end-finished")), title).cut_after(TITLE_LINES);
        head.soft = read.unwrap_or_default();
        let next = next.map(|(book, covers)| Next {
            title: super::book_title(book),
            authors: book.metadata.authors.clone(),
            cover: match &book.cover {
                Cover::Ready(key) => Some(key.clone()),
                _ => None,
            },
            covers,
            tile: Tile::choice(""),
        });
        let home = Tile::new(Icon::Home, l10n.t("end-home"));
        let undo = Tile::new(Icon::Close, l10n.t("library-not-finished"));
        Self { head, next, home, undo, panel: None, outside: false }
    }

    fn place(&mut self, text: &mut TextRenderer, page: Rect, side: Side, t: &Theme, l10n: L10n) {
        let s = &t.sizes;
        let content = |mm: f32| t.mm(mm).min(page.w) - 2 * s.pad_panel;
        let widest = WIDTHS_MM[WIDTHS_MM.len() - 1];
        // The next book has the widest panel; alone, the title says how wide.
        let mm = match self.next {
            Some(_) => widest,
            None => WIDTHS_MM.into_iter().find(|&mm| self.head.reads_well(text, content(mm), t)).unwrap_or(widest),
        };
        let [title_h, text_h] = self.head.heights(text, content(mm), t.mm(ROOM_MM), t, l10n);
        let mut heights = vec![title_h, text_h];
        heights.extend(self.next.iter().map(|_| t.mm(NEXT_MM)));
        heights.push(s.tile_h_quick);
        let h = 2 * s.pad_panel + heights.iter().sum::<i32>() + (heights.len() as i32 - 1) * s.gap;
        let panel = SidePanel::new(side, From::Bottom, t.mm(mm), h, page, t).with_pad_below(s.pad_panel);
        let rows = panel.rows(&heights, t);
        self.head.place(text, [rows[0], rows[1]], t);
        if let Some(next) = &mut self.next {
            next.tile.place(rows[2]);
        }
        let pair = rows[rows.len() - 1].columns(2, s.gap);
        self.home.place(pair[0]);
        self.undo.place(pair[1]);
        self.panel = Some(panel);
    }

    #[cfg(test)]
    pub fn read(&self) -> Option<&str> {
        Some(self.head.soft.as_str()).filter(|s| !s.is_empty())
    }

    /// Not finished, Home and the next book (when there is one), where a draw
    /// on `screen` puts them.
    #[cfg(test)]
    pub fn buttons(&mut self, screen: Rect, t: &Theme) -> (Rect, Rect, Option<Rect>) {
        self.place(&mut TextRenderer::new(), screen, Side::Right, t, L10n::english());
        (self.undo.rect(), self.home.rect(), self.next.as_ref().map(|next| next.tile.rect()))
    }

    pub fn pressed(&self) -> [bool; 3] {
        let next = self.next.as_ref().is_some_and(|next| next.tile.is_pressed());
        [self.undo.is_pressed(), self.home.is_pressed(), next]
    }

    pub fn on_gesture(&mut self, g: &Gesture) -> Option<EndEvent> {
        let panel = self.panel.as_ref()?;
        if let Gesture::Down(p) = g {
            self.outside = !panel.contains(*p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(EndEvent::Close);
        }
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        let (undo, home) = (tapped(&mut self.undo), tapped(&mut self.home));
        match () {
            _ if undo => Some(EndEvent::Undo),
            _ if home => Some(EndEvent::Home),
            _ if self.next.as_mut().is_some_and(|next| tapped(&mut next.tile)) => Some(EndEvent::Next),
            _ => None,
        }
    }

    /// Whether the next book's cover came.
    pub fn cover_arrived(&mut self) -> bool {
        self.next.as_mut().is_some_and(|next| next.covers.arrived())
    }

    /// Scripted screenshots wait for it.
    pub fn busy(&self) -> bool {
        self.next.as_ref().is_some_and(|next| next.covers.busy())
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        let page = page_area(cx);
        self.place(cx.text, page, cx.hand, cx.theme, cx.l10n);
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        self.head.draw(cx);
        if let Some(next) = &mut self.next {
            next.draw(cx);
        }
        self.home.draw(cx);
        self.undo.draw(cx);
    }
}

impl Next {
    /// Its words: from the cover to the chevron at the end of the tile.
    fn words(&self, t: &Theme) -> Rect {
        let r = self.tile.rect().inset_xy(t.sizes.pad_panel, 0);
        let left = t.mm(COVER_MM.0) + t.mm(COVER_GAP_MM);
        Rect { x: r.x + left, w: r.w - left - t.mm(COVER_GAP_MM) - t.sizes.icon_small, ..r }
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.tile.draw(cx);
        let ink = self.tile.ink();
        let r = self.tile.rect().inset_xy(t.sizes.pad_panel, 0);
        let (w, h) = (t.mm(COVER_MM.0), t.mm(COVER_MM.1).min(r.h));
        let cover = Rect::new(r.x, r.y + (r.h - h) / 2, w, h);
        self.covers.begin();
        draw_picture(cx, &mut self.covers, self.cover.as_deref(), (&self.title, &self.authors), cover);
        self.covers.finish();
        let icon = t.sizes.icon_small;
        cx.icon(Icon::ChevronRight, Rect::new(r.right() - icon, r.y, icon, r.h), icon, ink);
        let words = self.words(t);
        let style = LineStyle { line: t.mm(NEXT_LINE_MM), ..t.text.row_title };
        let lines = cx.text.line_starts(&self.title, style.style, words.w).len().clamp(1, TITLE_LINES) as i32;
        let label = t.text.detail;
        let y = words.y + (words.h - label.line - lines * style.line) / 2;
        let soft = if ink == INK { INK_SOFT } else { ink };
        cx.lines(&cx.l10n.t("end-next-in-folder"), label, soft, Rect { y, h: label.line, ..words });
        cx.lines(&self.title, style, ink, Rect { y: y + label.line, h: lines * style.line, ..words });
    }
}

/// The panel with and without the next book and the reading time, for
/// `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let dir = tempfile::tempdir().expect("a folder");
    let store = crate::store::Store::at(dir.path().to_path_buf());
    let book = crate::library::selection_tests::book(1);
    let stats = crate::stats::BookStats { read_secs: 45_900, days_read: 18, ..Default::default() };
    let mut samples = Vec::new();
    for (next, read) in [(true, true), (false, true), (false, false)] {
        let read = read_line(&stats, l10n).filter(|_| read);
        let next = next.then(|| (&book, Covers::new(&store, crate::platform::Waker::new(|| {}))));
        let title = "The First Book, with a Subtitle that takes a line of its own";
        let mut end = EndPanel::new(title, read, next, l10n);
        end.place(text, screen, side, t, l10n);
        let panel = end.panel.as_ref().map(SidePanel::rect).unwrap_or_default();
        samples.extend(end.head.fit_parts("EndPanel", panel, text, l10n, t));
        for tile in [&end.home, &end.undo] {
            let (needed, room) = tile.label_fit(t, text);
            samples.push(Parts::new("EndPanel", panel, []).title(Rect { w: room, ..tile.rect() }, needed));
        }
        if let Some(next) = &end.next {
            let label = text.width(&l10n.t("end-next-in-folder"), t.text.detail.style).ceil() as i32;
            samples.push(Parts::new("EndPanel next", panel, []).title(next.words(t), label));
        }
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Point;

    fn tap(end: &mut EndPanel, p: Point) -> Option<EndEvent> {
        end.on_gesture(&Gesture::Down(p));
        end.on_gesture(&Gesture::Tap(p))
    }

    #[test]
    fn its_tiles_answer_and_a_tap_outside_closes_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = crate::store::Store::at(dir.path().to_path_buf());
        let book = crate::library::selection_tests::book(1);
        for (screen, dpi) in [(Rect::new(0, 0, 1236, 1648), 300), (Rect::new(0, 0, 800, 600), 167)] {
            let t = Theme::for_dpi(dpi);
            for has_next in [true, false] {
                let next = has_next.then(|| (&book, Covers::new(&store, crate::platform::Waker::new(|| {}))));
                let mut end = EndPanel::new("The First Book", Some("45 min".into()), next, L10n::default());
                let (undo, home, next) = end.buttons(screen, &t);
                let r = end.panel.as_ref().unwrap().rect();
                if dpi == 300 {
                    assert_eq!((r.w, r.h), if has_next { (660, 548) } else { (500, 360) });
                }
                assert_eq!((r.right(), r.bottom()), (screen.right(), screen.bottom()));
                assert_eq!(next.is_some(), has_next);
                if let Some(next) = next {
                    assert_eq!(tap(&mut end, next.center()), Some(EndEvent::Next));
                }
                assert_eq!(tap(&mut end, undo.center()), Some(EndEvent::Undo));
                assert_eq!(tap(&mut end, home.center()), Some(EndEvent::Home));
                assert_eq!(tap(&mut end, Point::new(r.center().x, r.y + t.mm(3.0))), None);
                assert_eq!(tap(&mut end, Point::new(r.x - 10, r.y + 10)), Some(EndEvent::Close));
            }
        }
    }
}
