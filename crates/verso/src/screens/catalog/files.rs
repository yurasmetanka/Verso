//! The files a catalog has for one book: which there are, best first, and the
//! panel "Other files" opens, where a tap downloads one.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, TextStyle, Weight};
use crate::i18n::L10n;
use crate::library::format::BookFormat;
use crate::opds::feed::{Access, Acquisition, Entry};
use crate::platform::RefreshMode;
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press};
use crate::ui::widgets::Tile;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};

use super::frame::tapped;

const WIDTH_MM: f32 = 49.1;
/// Beside the text of a row.
const PAD_MM: f32 = 2.37;

/// A file Verso can download.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct File {
    /// Which of the entry's acquisitions it is.
    pub(super) acquisition: usize,
    pub(super) sample: bool,
    pub(super) name: String,
    /// What it is good for, and its size if the catalog says it.
    pub(super) line: String,
}

/// One file of every format Verso reads, the best first, then one sample of
/// every format. A second file in the same format, which some servers list
/// twice, would only say the same thing again.
pub(super) fn files(entry: &Entry, l10n: L10n) -> Vec<File> {
    let mut found: Vec<(bool, u8, usize)> = Vec::new();
    let mut seen: Vec<(BookFormat, bool)> = Vec::new();
    for (i, file) in entry.acquisitions().iter().enumerate() {
        let Some(format) = file.format.filter(|_| file.downloadable()) else { continue };
        let kind = (format, file.access == Access::Sample);
        if !seen.contains(&kind) {
            seen.push(kind);
            found.push((kind.1, rank(format), i));
        }
    }
    found.sort_unstable();
    let named = |(sample, _, i): (bool, u8, usize)| describe(&entry.acquisitions()[i], i, sample, l10n);
    found.into_iter().filter_map(named).collect()
}

fn describe(file: &Acquisition, acquisition: usize, sample: bool, l10n: L10n) -> Option<File> {
    let format = file.format?;
    let amazon = matches!(format, BookFormat::Mobi | BookFormat::Kfx) && !cfg!(feature = "kobo");
    let (name, good_for) = match (sample, format) {
        (true, _) => {
            let line = l10n.fmt("catalog-file-sample-line", &[("format", format.name().into())]);
            (l10n.t("catalog-file-sample").into_owned(), Some(line))
        }
        (_, BookFormat::Epub) => (format.name().to_owned(), Some(l10n.t("catalog-file-best").into_owned())),
        _ if amazon => (kindle_name(file, format), Some(l10n.t("catalog-file-amazon").into_owned())),
        _ => (kindle_name(file, format), None),
    };
    let size = file.length.filter(|&bytes| bytes > 0).map(|bytes| crate::screens::format::file_size(bytes, l10n));
    let line = crate::screens::format::comma_list(good_for.into_iter().chain(size), l10n);
    Some(File { acquisition, sample, name, line })
}

/// "Kindle, AZW3": Amazon's formats by the file's own name, since a feed says
/// the same type for all of them.
fn kindle_name(file: &Acquisition, format: BookFormat) -> String {
    match format {
        BookFormat::Kfx => "Kindle, KFX".into(),
        BookFormat::Mobi => {
            let path = file.href.split(['?', '#']).next().unwrap_or_default().to_ascii_lowercase();
            let ends = [("azw3", "AZW3"), ("azw", "AZW"), ("mobi", "MOBI"), ("prc", "PRC")];
            let named = ends.iter().find(|(end, _)| path.ends_with(end));
            named.map_or_else(|| "Kindle".into(), |(_, name)| format!("Kindle, {name}"))
        }
        _ => format.name().to_owned(),
    }
}

/// The formats of a book that Verso reads, each once: "EPUB, Kindle".
pub(super) fn format_list(files: &[Acquisition]) -> String {
    let mut formats: Vec<BookFormat> =
        files.iter().filter(|file| file.access != Access::Other).filter_map(|file| file.format).collect();
    formats.sort_by_key(|&format| rank(format));
    let mut names: Vec<&str> = formats
        .into_iter()
        .map(|format| if matches!(format, BookFormat::Mobi | BookFormat::Kfx) { "Kindle" } else { format.name() })
        .collect();
    names.dedup();
    names.join(", ")
}

/// Which format to read a book in, when there are several.
fn rank(format: BookFormat) -> u8 {
    match format {
        BookFormat::Epub => 0,
        BookFormat::Pdf => 1,
        BookFormat::Comic => 2,
        BookFormat::Fb2 => 3,
        BookFormat::Mobi => 4,
        BookFormat::Kfx => 5,
        BookFormat::Text => 6,
        BookFormat::Markdown => 7,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FilesEvent {
    /// Download this acquisition.
    Chosen(usize),
    /// A tap outside.
    Close,
}

pub(super) struct FilesPanel {
    files: Vec<File>,
    side: Side,
    page: usize,
    panel: Option<SidePanel>,
    /// The files on this page of it: which, where, and the press on it.
    rows: Vec<(usize, Rect, Press)>,
    /// ‹ and ›, when they don't all fit.
    arrows: Option<[Tile; 2]>,
    /// The touch under way started outside.
    outside: bool,
    turned: bool,
}

impl FilesPanel {
    pub(super) fn new(files: Vec<File>, side: Side) -> Self {
        Self { files, side, page: 0, panel: None, rows: Vec::new(), arrows: None, outside: false, turned: false }
    }

    /// `page` is the screen between its bars.
    pub(super) fn place(&mut self, page: Rect, t: &Theme) {
        let (row_h, from) = (t.sizes.nav_h, From::Bottom);
        let fits = |rows: usize| SidePanel::height(from, &vec![row_h; rows], t) <= page.h;
        let most = (1..=self.files.len()).take_while(|&rows| fits(rows)).last().unwrap_or(1);
        // The arrows take a row of their own.
        let per = if most < self.files.len() { (most - 1).max(1) } else { most };
        let pages = self.files.len().div_ceil(per).max(1);
        self.page = self.page.min(pages - 1);
        let first = self.page * per;
        let shown: Vec<usize> = (first..self.files.len().min(first + per)).collect();
        // Its height stays from page to page.
        let heights = vec![row_h; if pages > 1 { per + 1 } else { per }];
        let panel = SidePanel::new(self.side, from, t.mm(WIDTH_MM), SidePanel::height(from, &heights, t), page, t);
        let places = panel.rows(&heights, t);
        self.rows = shown.into_iter().zip(&places).map(|(file, &rect)| (file, rect, Press::default())).collect();
        self.arrows = (pages > 1).then(|| {
            let columns = places[per].columns(2, t.sizes.gap);
            let mut arrows = [Icon::ChevronLeft, Icon::ChevronRight].map(Tile::icon);
            for (arrow, (rect, end)) in
                arrows.iter_mut().zip(columns.into_iter().zip([self.page == 0, self.page + 1 == pages]))
            {
                arrow.place(rect);
                arrow.dimmed = end;
            }
            arrows
        });
        self.panel = Some(panel);
    }

    fn contains(&self, p: Point) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.contains(p))
    }

    /// `page` as in `place`, which a tap on an arrow does again. A swipe to
    /// the side does the same as the arrow.
    pub(super) fn on_gesture(&mut self, g: &Gesture, page: Rect, t: &Theme) -> Option<FilesEvent> {
        if let Gesture::Down(p) = *g {
            self.outside = !self.contains(p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_) | Gesture::End(_)).then_some(FilesEvent::Close);
        }
        let mut chosen = None;
        for (file, rect, press) in &mut self.rows {
            if tapped(press.on_gesture(g, *rect)) {
                chosen = Some(self.files[*file].acquisition);
            }
        }
        let swiped = g.sideways().map(|(by, _)| by);
        let mut turned = None;
        for (arrow, by) in self.arrows.iter_mut().flatten().zip([-1isize, 1]) {
            if (tapped(arrow.on_gesture(g)) || swiped == Some(by)) && !arrow.dimmed {
                turned = self.page.checked_add_signed(by);
            }
        }
        if let Some(to) = turned {
            (self.page, self.turned) = (to, true);
            self.place(page, t);
        }
        chosen.map(FilesEvent::Chosen)
    }

    /// Whether a page was turned since this was last asked.
    pub(super) fn take_turned(&mut self) -> bool {
        std::mem::take(&mut self.turned)
    }

    pub(super) fn pressed(&self) -> (usize, Option<usize>, Option<usize>) {
        let row = self.rows.iter().position(|(_, _, press)| press.is_down());
        let arrow = self.arrows.iter().flatten().position(Tile::is_pressed);
        (self.page, row, arrow)
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        let Some(panel) = &self.panel else { return };
        panel.draw(cx);
        for (file, rect, press) in &self.rows {
            // The best one is black, and a press inverts it like any button.
            self.draw_row(cx, &self.files[*file], *rect, (*file == 0) != press.is_down(), press.is_down());
        }
        for arrow in self.arrows.iter().flatten() {
            arrow.draw(cx);
        }
    }

    fn draw_row(&self, cx: &mut DrawCx, file: &File, rect: Rect, dark: bool, pressed: bool) {
        let t = cx.theme;
        let (fill, ink, soft) = if dark { (INK_FILL, PAPER, PAPER) } else { (PAPER, INK, INK_SOFT) };
        cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, fill);
        if pressed {
            cx.hint(rect, RefreshMode::Fast);
        }
        let (name, line) = (name_style(t), t.text.detail);
        let line_h = if file.line.is_empty() { 0 } else { line.line };
        let text = rect.inset_xy(t.mm(PAD_MM), 0);
        let first = Rect { y: text.y + (text.h - name.line - line_h) / 2, h: name.line, ..text };
        cx.label(&file.name, name, ink, first, HAlign::Left);
        if line_h > 0 {
            cx.label(&file.line, line, soft, Rect { y: first.bottom(), h: line_h, ..text }, HAlign::Left);
        }
    }

    #[cfg(test)]
    pub(super) fn row_rects(&self) -> Vec<Rect> {
        self.rows.iter().map(|&(_, rect, _)| rect).collect()
    }

    /// All it has to tap.
    #[cfg(test)]
    pub(super) fn buttons(&self) -> Vec<Rect> {
        self.row_rects().into_iter().chain(self.arrows.iter().flatten().map(Tile::rect)).collect()
    }

    #[cfg(test)]
    pub(super) fn rect(&self) -> Rect {
        self.panel.as_ref().map(SidePanel::rect).unwrap_or_default()
    }

    /// The room a row's text has.
    #[cfg(test)]
    pub(super) fn text_room(&self, t: &Theme) -> i32 {
        self.rows.first().map_or(0, |(_, rect, _)| rect.w - 2 * t.mm(PAD_MM))
    }
}

/// `bar_title`'s size in the regular weight.
fn name_style(t: &Theme) -> LineStyle {
    let title = t.text.bar_title;
    LineStyle { style: TextStyle { weight: Weight::Regular, ..title.style }, ..title }
}
