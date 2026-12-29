//! A side panel about one thing (a chapter, a note) or for one page: a
//! heading, text in full on a white tile, and rows of tiles, each with what a
//! tap on it means. The caller gives the rows; the panel sizes itself to them,
//! places them and says which tile was tapped.
//!
//! It grows out of the bottom bar, or stands beside highlighted text on a page
//! being read, where it must not cover that text (`beside_text`).
//!
//! Text wraps in the first draw, so that is when the panel takes its place.

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, Wrapped, WrappedLine};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, PAPER, Theme};
use crate::ui::widget::{DrawCx, PressEvent};
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::{Tile, first_fitting};

/// The most lines a text tile shows at once, however much room there is.
const MAX_TEXT_LINES: usize = 10;

pub enum PanelRow<E> {
    /// What the panel is about, and a second line with its shorter forms.
    Heading { title: String, detail: Vec<String> },
    /// A name over the choices below it.
    Label(String),
    /// Text in full, each part in its own style with an empty line between
    /// them. In pages when it's long.
    Text(Vec<(String, LineStyle)>),
    /// Tiles that share a row of this height.
    Tiles(i32, Vec<(E, Tile)>),
}

impl<E> PanelRow<E> {
    /// Tiles with the icon above the label.
    pub fn actions(tiles: Vec<(E, Tile)>, t: &Theme) -> Self {
        Self::Tiles(t.sizes.tile_h_quick, tiles)
    }
    /// A tile alone in its row (`Tile::wide`).
    pub fn wide(event: E, tile: Tile, t: &Theme) -> Self {
        Self::Tiles(t.sizes.nav_h, vec![(event, tile)])
    }
    /// Choices without icons, or colours.
    pub fn choices(tiles: Vec<(E, Tile)>, t: &Theme) -> Self {
        Self::Tiles(t.target, tiles)
    }
}

/// Where a panel goes.
enum Place {
    /// Up from the bottom bar.
    Bar,
    /// Beside these rectangles of highlighted text.
    Beside(Vec<Rect>),
}

/// The text row, wrapped.
struct TextTile {
    lines: Vec<(WrappedLine, LineStyle)>,
    /// Lines on one page of it.
    per: usize,
    page: usize,
    rect: Rect,
    /// ‹ and ›, when it has pages, with "1 of 3" between them.
    arrows: Option<[Tile; 2]>,
}

impl TextTile {
    fn pages(&self) -> usize {
        self.lines.len().div_ceil(self.per.max(1)).max(1)
    }
    fn arrows(&mut self) -> impl Iterator<Item = &mut Tile> {
        self.arrows.iter_mut().flatten()
    }
    /// An arrow with nowhere to go is gray.
    fn mark_arrows(&mut self) {
        let ends = [self.page == 0, self.page + 1 >= self.pages()];
        for (arrow, end) in self.arrows().zip(ends) {
            arrow.dimmed = end;
        }
    }
}

pub struct ActionPanel<E> {
    side: Side,
    place: Place,
    width: i32,
    /// The screen without its bars.
    page: Rect,
    rows: Vec<PanelRow<E>>,
    /// The heading's title in lines.
    title: Wrapped,
    text: Option<TextTile>,
    /// None until the first draw.
    panel: Option<SidePanel>,
    /// Each row's place, the text's without its arrows.
    rects: Vec<Rect>,
}

impl<E: Copy + PartialEq> ActionPanel<E> {
    /// A panel up from the bottom bar; `page` is the screen between the bars.
    pub fn new(side: Side, width: i32, page: Rect, rows: Vec<PanelRow<E>>) -> Self {
        let (title, text, panel) = (Wrapped::default(), None, None);
        Self { side, place: Place::Bar, width, page, rows, title, text, panel, rects: Vec::new() }
    }

    /// A panel beside the highlighted `text` on the page.
    pub fn beside(side: Side, width: i32, page: Rect, text: Vec<Rect>, rows: Vec<PanelRow<E>>) -> Self {
        Self { place: Place::Beside(text), ..Self::new(side, width, page, rows) }
    }

    /// The tile that sends `event`, for its state.
    pub fn tile_mut(&mut self, event: E) -> Option<&mut Tile> {
        self.tiles_mut().find(|(e, _)| *e == event).map(|(_, tile)| tile)
    }

    /// The heading's second line, when it is known only later.
    pub fn set_detail(&mut self, forms: Vec<String>) {
        for row in &mut self.rows {
            if let PanelRow::Heading { detail, .. } = row {
                *detail = forms;
                return;
            }
        }
    }

    fn tiles(&self) -> impl Iterator<Item = &(E, Tile)> {
        self.rows.iter().flat_map(|row| match row {
            PanelRow::Tiles(_, tiles) => tiles.as_slice(),
            _ => &[],
        })
    }
    fn tiles_mut(&mut self) -> impl Iterator<Item = &mut (E, Tile)> {
        self.rows.iter_mut().flat_map(|row| match row {
            PanelRow::Tiles(_, tiles) => tiles.as_mut_slice(),
            _ => &mut [],
        })
    }

    /// Before the first draw it is nowhere.
    pub fn contains(&self, p: Point) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.contains(p))
    }

    /// What shows pressed, and the page of the text.
    pub fn visual_state(&self) -> (Option<usize>, usize) {
        let text = self.text.as_ref();
        let arrows = text.and_then(|text| text.arrows.as_ref()).into_iter().flatten();
        let tiles = self.tiles().map(|(_, tile)| tile);
        (arrows.chain(tiles).position(Tile::is_pressed), text.map_or(0, |text| text.page))
    }

    /// The event of the tile tapped. A swipe to the side on the panel turns the
    /// text's pages as its arrows do.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<E> {
        // Touches on the bars around it come here too.
        let swiped = g.sideways().filter(|&(_, from)| self.contains(from)).map(|(by, _)| by);
        let tapped = |tile: &mut Tile| matches!(tile.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd));
        if let Some(text) = &mut self.text {
            let arrows = text.arrows().zip([-1, 1]);
            let turned = arrows.map(|(arrow, by)| tapped(arrow) || swiped == Some(by)).collect::<Vec<_>>();
            match turned[..] {
                [true, _] => text.page = text.page.saturating_sub(1),
                [_, true] => text.page = (text.page + 1).min(text.pages() - 1),
                _ => {}
            }
            text.mark_arrows();
        }
        let mut event = None;
        for (e, tile) in self.tiles_mut() {
            if tapped(tile) {
                event = Some(*e);
            }
        }
        event
    }

    /// Sizes the panel to its rows and places it.
    fn lay_out(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        let s = &t.sizes;
        let inner = self.width.min(self.page.w) - 2 * s.pad_panel;
        let from = if matches!(self.place, Place::Bar) { From::Bottom } else { From::Edge };
        let (pad_x, pad_y) = text_pads(t);
        let mut heights = Vec::new();
        for row in &self.rows {
            heights.push(match row {
                PanelRow::Heading { title, .. } => {
                    let style = t.text.row_title;
                    self.title = cx.text.wrap(title, style.style, inner - 2 * t.mm(0.7), 2);
                    let lines = self.title.lines.len().max(1) as i32;
                    lines * style.line + t.text.detail.line + 2 * heading_pad(t)
                }
                PanelRow::Label(_) => t.text.status.line,
                PanelRow::Tiles(h, _) => *h,
                PanelRow::Text(parts) => {
                    let mut lines: Vec<(WrappedLine, LineStyle)> = Vec::new();
                    for (part, style) in parts {
                        if !lines.is_empty() {
                            lines.push((WrappedLine { text: String::new(), rtl: false }, *style));
                        }
                        let wrapped = cx.text.wrap(part, style.style, inner - 2 * pad_x, usize::MAX);
                        lines.extend(wrapped.lines.into_iter().map(|line| (line, *style)));
                    }
                    self.text = Some(TextTile { lines, per: 1, page: 0, rect: Rect::default(), arrows: None });
                    0
                }
            });
        }
        let text_row = self.rows.iter().position(|row| matches!(row, PanelRow::Text(_)));
        let total = self.text.as_ref().map_or(0, |text| text.lines.len());
        // A text of `per` lines, and its arrows when that isn't all of it.
        let with_text = |per: usize| {
            let mut heights = heights.clone();
            if let Some(row) = text_row {
                heights[row] = 2 * pad_y + per as i32 * t.text.author.line;
                if per < total {
                    heights.insert(row + 1, t.target);
                }
            }
            let height = SidePanel::height(from, &heights, t);
            (heights, height)
        };
        let most = total.clamp(1, MAX_TEXT_LINES);
        // Fewer lines only down to two: one would be more arrows than text.
        let sizes = || (total.clamp(1, 2)..=most).rev();
        let x = SidePanel::new(self.side, from, self.width, 0, self.page, t).rect();
        let (per, y) = match &self.place {
            Place::Bar => {
                let fits = (1..=most).rev().find(|&per| with_text(per).1 <= self.page.h);
                (fits.unwrap_or(1), 0)
            }
            Place::Beside(text) => {
                // Clear of all of the highlight, or else of what is over or
                // under the panel (a highlight in two columns).
                let near: Vec<Rect> =
                    text.iter().copied().filter(|r| r.x < x.right() + s.gap && r.right() > x.x - s.gap).collect();
                let place = |text: &[Rect]| {
                    sizes().find_map(|per| beside_text(text, with_text(per).1, self.page, s.gap).map(|y| (per, y)))
                };
                place(text).or_else(|| place(&near)).unwrap_or((most, self.page.bottom()))
            }
        };
        let (heights, height) = with_text(per);
        let panel = match self.place {
            Place::Bar => SidePanel::new(self.side, from, self.width, height, self.page, t),
            Place::Beside(_) => SidePanel::beside(self.side, y, self.width, height, self.page, t),
        };
        self.rects = panel.rows(&heights, t);
        if let (Some(row), Some(text)) = (text_row, &mut self.text) {
            (text.per, text.rect) = (per, self.rects[row]);
            if per < total {
                let (arrow, columns) = (self.rects.remove(row + 1), 3);
                let mut arrows = [Tile::icon(Icon::ChevronLeft), Tile::icon(Icon::ChevronRight)];
                arrows[0].place(arrow.column(columns, s.gap, 0));
                arrows[1].place(arrow.column(columns, s.gap, 2));
                text.arrows = Some(arrows);
                text.mark_arrows();
            }
        }
        for (row, rect) in self.rows.iter_mut().zip(&self.rects) {
            if let PanelRow::Tiles(_, tiles) = row {
                let columns = rect.columns(tiles.len(), s.gap);
                tiles.iter_mut().zip(columns).for_each(|((_, tile), rect)| tile.place(rect));
            }
        }
        self.panel = Some(panel);
    }

    pub fn draw(&mut self, cx: &mut DrawCx) {
        if self.panel.is_none() {
            self.lay_out(cx);
        }
        let t = cx.theme;
        // A tap beside it only closes it.
        cx.cover_touches(self.page);
        if let Some(panel) = &self.panel {
            panel.draw(cx);
        }
        for (row, rect) in self.rows.iter().zip(&self.rects) {
            match row {
                PanelRow::Heading { detail, .. } => {
                    let style = t.text.row_title;
                    let mut line = Rect { h: style.line, ..rect.inset_xy(t.mm(0.7), heading_pad(t)) };
                    for text in &self.title.lines {
                        cx.label(&text.text, style, INK, line, text.align());
                        line.y += line.h;
                    }
                    let style = t.text.detail;
                    let shown = first_fitting(cx.text, detail, style.style, line.w);
                    let align = self.title.lines.first().map_or(HAlign::Left, WrappedLine::align);
                    cx.label(shown, style, INK_SOFT, Rect { h: style.line, ..line }, align);
                }
                PanelRow::Label(label) => {
                    let line = rect.inset_xy(t.mm(0.5), 0);
                    cx.label(label, t.text.status, INK_SOFT, line, HAlign::Left);
                }
                PanelRow::Text(_) => {
                    if let Some(text) = &self.text {
                        draw_text(cx, text);
                    }
                }
                PanelRow::Tiles(_, tiles) => tiles.iter().for_each(|(_, tile)| tile.draw(cx)),
            }
        }
    }

    #[cfg(test)]
    pub fn rect(&self) -> Rect {
        self.panel.as_ref().map(SidePanel::rect).unwrap_or_default()
    }
    /// The tile that sends `event`.
    #[cfg(test)]
    pub fn tile(&self, event: E) -> Option<&Tile> {
        self.tiles().find(|(e, _)| *e == event).map(|(_, tile)| tile)
    }
    /// Whether each tile's label fits it, for `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn fit_samples(&mut self, name: &'static str, cx: &mut DrawCx) -> Vec<crate::ui::fit::Parts> {
        self.lay_out(cx);
        let panel = self.rect();
        let sample = |(_, tile): &(E, Tile)| {
            let (needed, room) = tile.label_fit(cx.theme, cx.text);
            crate::ui::fit::Parts::new(name, panel, []).title(Rect { w: room, ..tile.rect() }, needed)
        };
        self.tiles().map(sample).collect()
    }
    /// Each tile's label and place.
    #[cfg(test)]
    pub fn labels(&self) -> Vec<(&str, Rect)> {
        self.tiles().map(|(_, tile)| (tile.label(), tile.rect())).collect()
    }
    #[cfg(test)]
    pub fn events(&self) -> Vec<E> {
        self.tiles().map(|(e, _)| *e).collect()
    }
    /// The heading's title and second line.
    #[cfg(test)]
    pub fn heading(&self) -> Option<(&str, &str)> {
        self.rows.iter().find_map(|row| match row {
            PanelRow::Heading { title, detail } => Some((title.as_str(), detail.first().map_or("", String::as_str))),
            _ => None,
        })
    }
    /// The text tile's lines on this page of it, and how many pages it has.
    #[cfg(test)]
    pub fn text(&self) -> Option<(Vec<&str>, usize)> {
        let text = self.text.as_ref()?;
        let lines = text.lines.iter().skip(text.page * text.per).take(text.per);
        Some((lines.map(|(line, _)| line.text.as_str()).collect(), text.pages()))
    }
}

fn heading_pad(t: &Theme) -> i32 {
    t.mm(0.7)
}
/// Inside the white tile: beside and above its text.
fn text_pads(t: &Theme) -> (i32, i32) {
    (t.mm(2.4), t.mm(1.85))
}

fn draw_text(cx: &mut DrawCx, text: &TextTile) {
    let t = cx.theme;
    cx.canvas.fill_rounded_rect(text.rect, t.sizes.radius_tile as f32, PAPER);
    let (pad_x, pad_y) = text_pads(t);
    let mut line = Rect { h: t.text.author.line, ..text.rect.inset_xy(pad_x, pad_y) };
    for (wrapped, style) in text.lines.iter().skip(text.page * text.per).take(text.per) {
        cx.label(&wrapped.text, *style, INK, line, wrapped.align());
        line.y += line.h;
    }
    let Some(arrows) = &text.arrows else { return };
    arrows.iter().for_each(|arrow| arrow.draw(cx));
    let (left, right) = (arrows[0].rect(), arrows[1].rect());
    let count = Rect::new(left.right(), left.y, right.x - left.right(), left.h);
    let (page, pages) = ((text.page + 1).to_string(), text.pages().to_string());
    let label = cx.l10n.fmt("pager-counter", &[("current", page.into()), ("total", pages.into())]);
    cx.label(&label, t.text.detail, INK, count, HAlign::Center);
}

/// The top of a panel `h` high that leaves the highlighted `text` clear: below
/// it, or above it when there's no room. None when there's room for neither.
fn beside_text(text: &[Rect], h: i32, page: Rect, gap: i32) -> Option<i32> {
    let top = text.iter().map(|r| r.y).min()?;
    let bottom = text.iter().map(Rect::bottom).max()?;
    let (below, above) = (bottom + gap, top - gap - h);
    if below + h <= page.bottom() { Some(below) } else { (above >= page.y).then_some(above) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::ui::gesture::Direction;

    const SCREEN: Rect = Rect::new(0, 0, 1236, 1648);

    fn draw<E: Copy + PartialEq>(panel: &mut ActionPanel<E>, t: &Theme) {
        let mut canvas = Canvas::new(1236, 1648);
        let (mut text, mut icons, mut hints) = (TextRenderer::new(), IconRenderer::default(), vec![]);
        panel.draw(&mut DrawCx::english(&mut canvas, &mut text, &mut icons, t, &mut hints));
    }

    fn rows(note: &str, t: &Theme) -> Vec<PanelRow<u8>> {
        let three = |from: u8| (from..from + 3).map(|e| (e, Tile::new(Icon::Trash, "Remove"))).collect();
        let mut rows = vec![PanelRow::actions(three(0), t), PanelRow::actions(three(3), t)];
        if !note.is_empty() {
            rows.insert(0, PanelRow::Text(vec![(note.into(), t.text.author)]));
        }
        rows
    }

    /// Wherever the highlight is and however long its note: the panel stays
    /// off it, unless there is room neither below nor above.
    #[test]
    fn a_panel_beside_text_never_covers_it_while_there_is_room() {
        let t = Theme::for_dpi(300);
        let line = |y: i32| Rect::new(48, y, 1140, 60);
        let long = "A thought that goes on. ".repeat(60);
        // The highlight's lines, the note, and whether there's room.
        let cases: [(Vec<Rect>, &str, bool); 8] = [
            (vec![line(560), line(640)], "Compare with page 8", true),
            (vec![line(20)], "", true),
            (vec![line(1500)], "", true),
            (vec![line(560), line(640)], &long, true),
            (vec![line(760), line(840)], &long, true),
            (vec![line(1500)], &long, true),
            // Two columns: the panel is over the second one only.
            (vec![Rect::new(48, 700, 500, 900), Rect::new(700, 40, 480, 100)], "", true),
            (vec![Rect::new(48, 300, 1140, 1100)], "", false),
        ];
        for (i, (text, note, room)) in cases.into_iter().enumerate() {
            let mut panel = ActionPanel::beside(Side::Right, t.mm(49.1), SCREEN, text.clone(), rows(note, &t));
            draw(&mut panel, &t);
            let rect = panel.rect();
            assert!(SCREEN.contains_rect(&rect), "case {i}: {rect:?}");
            assert_eq!(text.iter().all(|r| r.intersect(&rect).is_none()), room, "case {i}: {rect:?}");
            if !room {
                assert_eq!(rect.bottom(), SCREEN.bottom(), "case {i}: at the bottom");
            }
        }
    }

    #[test]
    fn long_text_turns_its_pages_with_the_arrows() {
        let t = Theme::for_dpi(300);
        let page = Rect::new(0, 47, 1236, 1437);
        let note = (0..200).map(|i| format!("word{i}")).collect::<Vec<_>>().join(" ");
        let mut panel = ActionPanel::new(Side::Left, t.mm(49.1), page, rows(&note, &t));
        draw(&mut panel, &t);
        let (first, pages) = panel.text().unwrap();
        assert!(first[0].starts_with("word0") && pages > 1);
        let mut read = first.join(" ");
        let next = panel.text.as_ref().unwrap().arrows.as_ref().unwrap()[1].rect().center();
        for _ in 1..pages + 1 {
            let before = panel.visual_state().1;
            panel.on_gesture(&Gesture::Down(next));
            assert_eq!(panel.on_gesture(&Gesture::Tap(next)), None);
            if panel.visual_state().1 != before {
                read = format!("{read} {}", panel.text().unwrap().0.join(" "));
            }
        }
        assert_eq!(read, note, "every line once, and it stops at the end");
        // A swipe on the panel does the same; one beside it isn't the text's.
        let (on, beside) = (panel.rect().center(), Point::new(1200, 800));
        let mut swipe = |from, dir| {
            panel.on_gesture(&Gesture::Down(from));
            assert_eq!(panel.on_gesture(&Gesture::Swipe { dir, from, to: from }), None);
            panel.visual_state().1
        };
        assert_eq!(swipe(on, Direction::Left), pages - 1, "the last page");
        assert_eq!(swipe(beside, Direction::Right), pages - 1);
        let back: Vec<_> = (0..pages).map(|_| swipe(on, Direction::Right)).collect();
        assert_eq!(back, (0..pages - 1).rev().chain([0]).collect::<Vec<_>>());
        // The rest is still tappable.
        let tile = panel.tile(4).unwrap().rect().center();
        panel.on_gesture(&Gesture::Down(tile));
        assert_eq!(panel.on_gesture(&Gesture::Tap(tile)), Some(4));
    }
}
