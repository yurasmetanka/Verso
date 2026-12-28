//! The panel for a selected passage, at the edge by the hand: what to look it
//! up in, what else to do with it, and the three ways to mark it, with the
//! colours over them on a colour screen. It keeps clear of the passage, below
//! it or else above, and starts or ends between two lines of the page.
use super::{PageLines, tabs::too_long};
use crate::{
    annotations::{Color, Mark, Style},
    geom::Rect,
    gfx::Icon,
    i18n::L10n,
    screens::format::style_name,
    ui::{
        gesture::Gesture,
        theme::Theme,
        widget::{DrawCx, PressEvent},
        widgets::{
            Tile,
            side_panel::{From, Side, SidePanel},
        },
    },
};

/// The panel, 620 px at 300 dpi, and its rows of tiles, 147.
const WIDTH_MM: f32 = 52.5;
const ROW_MM: f32 = 12.45;
/// From the passage to the panel at least: a handle's dot and a little more.
const CLEAR_MM: f32 = 3.0;

/// A style's icon, here, in the Notes list and in a highlight's panel.
pub fn style_icon(style: Style) -> Icon {
    match style {
        Style::Highlight => Icon::Highlighter,
        Style::Underline => Icon::Underline,
        Style::Strikethrough => Icon::Strikethrough,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionAction {
    Dismiss,
    Dictionary,
    Wikipedia,
    Translate,
    Note,
    Search,
    Extend,
    /// Save a highlight that looks so.
    Highlight(Mark),
}

/// What the panel is about, and where it is.
pub struct Passage<'a> {
    pub screen: Rect,
    pub hand: Side,
    /// Its lines on the page. Empty when they aren't known.
    pub rects: &'a [Rect],
    pub lines: &'a PageLines,
    pub text: &'a str,
    /// The style and colour chosen last (`Settings::highlight`): a style is
    /// saved in this colour, and a colour in this style.
    pub mark: Mark,
    /// The screen has colours to choose from.
    pub color: bool,
}

pub struct SelectionActions {
    panel: SidePanel,
    tiles: Vec<(SelectionAction, Tile)>,
    /// The touch started outside the panel.
    outside: bool,
}

impl SelectionActions {
    pub fn new(t: &Theme, passage: &Passage, l10n: L10n) -> Self {
        let mark = passage.mark;
        let tile = |action, icon, key: &str| (action, Tile::new(icon, l10n.t(key)));
        let mut wikipedia = tile(SelectionAction::Wikipedia, Icon::Globe, "lookup-tab-wikipedia");
        wikipedia.1.dimmed = too_long(passage.text);
        let styles = Style::ALL.map(|style| {
            let tile = Tile::new(style_icon(style), style_name(style, l10n));
            // "Strikethrough" is too long for a third of the panel.
            let short = (style == Style::Strikethrough).then(|| l10n.t("notes-strike-short"));
            let tile = if let Some(short) = short { tile.or_short(short) } else { tile };
            (SelectionAction::Highlight(Mark { style, ..mark }), tile)
        });
        let colors = Color::ALL.iter().map(|&color| {
            let tile = Tile::swatch(color.tint()).switched(color == mark.color);
            (SelectionAction::Highlight(Mark { color, ..mark }), tile)
        });
        let mut rows = vec![
            vec![
                tile(SelectionAction::Dictionary, Icon::Dictionary, "lookup-tab-dictionary"),
                wikipedia,
                tile(SelectionAction::Translate, Icon::Translate, "lookup-tab-translate"),
            ],
            vec![
                tile(SelectionAction::Note, Icon::Note, "lookup-action-note"),
                tile(SelectionAction::Search, Icon::Search, "lookup-action-search"),
                tile(SelectionAction::Extend, Icon::Extend, "lookup-action-select-more"),
            ],
            styles.into(),
        ];
        let mut heights = vec![t.mm(ROW_MM); rows.len()];
        if passage.color {
            rows.insert(2, colors.collect());
            heights.insert(2, t.target);
        }
        // A little of the page shows over it and under it.
        let page = passage.screen.inset_xy(0, t.sizes.pad_panel);
        let h = SidePanel::height(From::Edge, &heights, t).min(page.h);
        let panel = SidePanel::beside(passage.hand, 0, t.mm(WIDTH_MM), h, page, t);
        let top = place(passage, panel.rect(), page, t);
        let panel = SidePanel::beside(passage.hand, top, t.mm(WIDTH_MM), h, page, t);
        let tiles = panel.rows(&heights, t).into_iter().zip(rows).flat_map(|(row, tiles)| {
            let places = row.columns(tiles.len(), t.sizes.gap);
            tiles.into_iter().zip(places).map(|((action, mut tile), place)| {
                tile.place(place);
                (action, tile)
            })
        });
        Self { tiles: tiles.collect(), panel, outside: false }
    }

    pub fn rect(&self) -> Rect {
        self.panel.rect()
    }

    /// Where an action is.
    #[cfg(test)]
    pub(crate) fn tile(&self, action: SelectionAction) -> Rect {
        self.tiles.iter().find(|(a, _)| *a == action).expect("an action of the panel").1.rect()
    }

    /// Its tiles, for the tests of their labels and of the room between them.
    #[cfg(test)]
    pub(crate) fn tiles(&self) -> impl Iterator<Item = &Tile> {
        self.tiles.iter().map(|(_, tile)| tile)
    }

    /// What shows: the tile held down.
    pub fn visual_state(&self) -> Option<usize> {
        self.tiles.iter().position(|(_, tile)| tile.is_pressed())
    }

    /// A touch that starts outside gives the selection up once it ends.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<SelectionAction> {
        if let Gesture::Down(p) = *g {
            self.outside = !self.panel.contains(p);
        }
        if self.outside {
            return g.ends_touch().then_some(SelectionAction::Dismiss);
        }
        let mut tapped = None;
        for (action, tile) in self.tiles.iter_mut().filter(|(_, tile)| !tile.dimmed) {
            if let Some(PressEvent::Tap | PressEvent::LongPressEnd) = tile.on_gesture(g) {
                tapped = Some(*action);
            }
        }
        tapped
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        for (_, tile) in &self.tiles {
            tile.draw(cx);
        }
    }
}

/// The top of `panel` on `page`: below the passage with one more line of the
/// text between them, or none where that has no room, or the same above it.
/// Where it has no room at all it covers the end of the text.
fn place(passage: &Passage, panel: Rect, page: Rect, t: &Theme) -> i32 {
    // With columns of text side by side only the one it is over counts.
    let wide = passage.screen.w > passage.screen.h;
    let over = |r: &&Rect| r.x < panel.right() && r.right() > panel.x;
    let beside: Vec<_> = passage.rects.iter().filter(|r| !wide || over(r)).collect();
    let rects = if beside.is_empty() { passage.rects.iter().collect() } else { beside };
    let first = rects.iter().min_by_key(|r| r.y);
    let (Some(first), Some(last)) = (first, rects.iter().max_by_key(|r| r.bottom())) else {
        return page.center().y - panel.h / 2;
    };
    let (lines, clear) = (passage.lines, t.mm(CLEAR_MM));
    let nearest = last.bottom() + clear;
    let below = [lines.below_next(last.y..last.bottom(), t), lines.nearest(nearest, nearest, t)];
    let above = [lines.above_previous(first.y..first.bottom(), t), lines.above(first.y - clear, t)];
    let below = below.into_iter().find(|top| top + panel.h <= page.bottom());
    let above = above.into_iter().map(|bottom| bottom - panel.h).find(|top| *top >= page.y);
    below.or(above).unwrap_or(page.bottom() - panel.h)
}
