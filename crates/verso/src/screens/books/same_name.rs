//! What to do with an item whose name is taken in the folder it is moved to:
//! a side panel over the page "Move to". Every way out is a tile, so a tap
//! outside does nothing. `moving` asks, and goes on with the answer.
use super::text::cut_name;
use super::*;
use crate::ui::theme::INK_SOFT;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::tapped_tile;
use crate::ui::widgets::tile::{Tile, first_fitting};
use files::{ClashChoice, MoveItem};
use std::path::Path;

/// 660 px at 300 dpi.
const PANEL_W_MM: f32 = 55.88;
/// The room for the name and the line under it, and what is over and beside
/// them in it.
const TEXT_H_MM: f32 = 9.14;
const TEXT_ABOVE_MM: f32 = 0.34;
const TEXT_SIDE_MM: f32 = 0.68;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SameName {
    /// What to do with this item, and whether the same for the others.
    Answer(ClashChoice, bool),
    /// Leaves the rest where it is.
    Stop,
}

pub(super) struct SameNamePanel {
    panel: SidePanel,
    name: String,
    /// What has the name, where that isn't plain, and how far the move is.
    /// Both can be empty.
    taken: String,
    progress: String,
    title_rect: Rect,
    line_rect: Rect,
    skip: Tile,
    keep: Tile,
    /// The next answer counts for the rest too. None for a single item.
    others: Option<Tile>,
    stop: Tile,
}

/// What of `item`'s has its name in `destination` already.
pub(super) fn taken_by(item: &MoveItem, destination: &Path, l10n: L10n) -> String {
    let place = item.path().file_name().map(|name| destination.join(name)).unwrap_or_default();
    let key = match item {
        // Taken by a book: the title says it all. A book keeps its KOReader
        // data beside it, which alone can be left behind.
        MoveItem::Book(_) if place.symlink_metadata().is_ok() => return String::new(),
        MoveItem::Book(_) => "library-same-name-data",
        // A plain file can take a folder's name too.
        MoveItem::Folder(_) if place.is_dir() => "library-same-name-folder",
        MoveItem::Folder(_) => "library-same-name-file",
    };
    l10n.t(key).into_owned()
}

impl SameNamePanel {
    /// `moved` of `total` items are moved. `page` is the screen between its
    /// bars.
    pub(super) fn new(
        side: Side,
        page: Rect,
        name: String,
        taken: String,
        (moved, total): (usize, usize),
        t: &Theme,
        l10n: L10n,
    ) -> Self {
        let text = |key: &str| l10n.t(key).into_owned();
        let choice = |key: &str| Tile::choice(text(key));
        let several = total > 1;
        // A single book's title says it all: no room for an empty line.
        let title_only = taken.is_empty() && !several;
        let text_h = t.mm(TEXT_H_MM) - if title_only { t.text.detail.line } else { 0 };
        let mut heights = vec![text_h, t.target];
        heights.extend(several.then_some(t.target));
        heights.push(t.target);
        let h = SidePanel::height(From::Bottom, &heights, t);
        let panel = SidePanel::new(side, From::Bottom, t.mm(PANEL_W_MM), h, page, t);
        let rows = panel.rows(&heights, t);
        let words = rows[0].inset_xy(t.mm(TEXT_SIDE_MM), 0);
        let title_rect = Rect { y: words.y + t.mm(TEXT_ABOVE_MM), h: t.text.row_title.line, ..words };
        let line_rect = Rect { y: title_rect.bottom(), h: t.text.detail.line, ..words };
        let (mut skip, mut keep) = (choice("library-same-name-skip"), choice("library-clash-keep-both"));
        skip.place(rows[1].column(2, t.sizes.gap, 0));
        keep.place(rows[1].column(2, t.sizes.gap, 1));
        let mut stop = choice("library-same-name-stop");
        stop.place(rows[rows.len() - 1]);
        let others = several.then(|| {
            let mut tile = choice("library-same-name-others");
            tile.place(rows[2]);
            tile
        });
        let progress = if several {
            l10n.fmt("library-same-name-progress", &[("moved", moved.into()), ("total", total.into())])
        } else {
            String::new()
        };
        Self { panel, name, taken, progress, title_rect, line_rect, skip, keep, others, stop }
    }

    /// What a touch can change.
    pub(super) fn visual_state(&self) -> ([bool; 4], bool) {
        let others = self.others.as_ref();
        let pressed = |tile: &Tile| tile.is_pressed();
        (
            [pressed(&self.skip), pressed(&self.keep), others.is_some_and(pressed), pressed(&self.stop)],
            others.is_some_and(|tile| tile.on),
        )
    }

    pub(super) fn on_gesture(&mut self, g: &Gesture) -> Option<SameName> {
        if let Some(others) = &mut self.others
            && !others.dimmed
            && others.tapped(g)
        {
            others.on = !others.on;
        }
        let rest = self.others.as_ref().is_some_and(|others| others.on);
        let answers = [
            (SameName::Answer(ClashChoice::Skip, rest), &mut self.skip),
            (SameName::Answer(ClashChoice::KeepBoth, rest), &mut self.keep),
            (SameName::Stop, &mut self.stop),
        ];
        tapped_tile(answers.into_iter(), g)
    }

    pub(super) fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        let (t, l10n) = (cx.theme, cx.l10n);
        let said = |name: &str| l10n.fmt("library-same-name-title", &[("name", name.into())]);
        let title = cut_name(cx.text, t.text.row_title.style, self.title_rect.w, &self.name, said);
        cx.label(&title, t.text.row_title, INK, self.title_rect, HAlign::Left);
        let forms = self.lines();
        let line = first_fitting(cx.text, &forms, t.text.detail.style, self.line_rect.w);
        cx.label(line, t.text.detail, INK_SOFT, self.line_rect, HAlign::Left);
        self.tiles().for_each(|tile| tile.draw(cx));
    }

    /// The line under the title, its longest form first.
    fn lines(&self) -> Vec<String> {
        match (self.taken.as_str(), self.progress.as_str()) {
            ("", progress) => vec![progress.to_owned()],
            (taken, "") => vec![taken.to_owned()],
            (taken, progress) => vec![format!("{taken} · {progress}"), taken.to_owned()],
        }
    }

    fn tiles(&self) -> impl Iterator<Item = &Tile> {
        [&self.skip, &self.keep].into_iter().chain(&self.others).chain([&self.stop])
    }

    #[cfg(test)]
    pub(super) fn line(&self) -> String {
        self.lines().swap_remove(0)
    }

    #[cfg(test)]
    pub(super) fn name(&self) -> &str {
        &self.name
    }

    /// Skip it, Keep both, The same for the others and Stop here.
    #[cfg(test)]
    pub(super) fn places(&self) -> (Rect, Rect, Option<Rect>, Rect) {
        (self.skip.rect(), self.keep.rect(), self.others.as_ref().map(Tile::rect), self.stop.rect())
    }
}

/// The panel in its longest words, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    use crate::ui::fit::Parts;
    let s = &t.sizes;
    let page = Rect { y: screen.y + s.status_h, h: screen.h - s.status_h - s.reading_bar_h, ..screen };
    let mut samples = Vec::new();
    for key in ["library-same-name-data", "library-same-name-folder", "library-same-name-file"] {
        let taken = l10n.t(key).into_owned();
        let panel = SameNamePanel::new(side, page, String::new(), taken, (199, 200), t, l10n);
        let rect = panel.panel.rect();
        let title = l10n.fmt("library-same-name-title", &[("name", "…".into())]);
        let title = text.width(&title, t.text.row_title.style).ceil() as i32;
        samples.push(Parts::new("SameNamePanel", rect, []).title(panel.title_rect, title));
        for line in [&panel.taken, &panel.progress] {
            let needed = text.width(line, t.text.detail.style).ceil() as i32;
            samples.push(Parts::new("SameNamePanel line", rect, []).title(panel.line_rect, needed));
        }
        for tile in panel.tiles() {
            let (needed, room) = tile.label_fit(t, text);
            samples.push(Parts::new("SameNamePanel tile", rect, []).title(Rect { w: room, ..tile.rect() }, needed));
        }
    }
    samples
}
