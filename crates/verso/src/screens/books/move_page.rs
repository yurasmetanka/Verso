//! The page "Move to": every folder of the library in the order of the folder
//! page, each folder's own under it and further right, one of which is chosen
//! with a tap. It covers Library or Search while something is moved, and
//! `moving` does the moving.
use super::action_bar::ActionBar;
use super::home::draw_divider;
use super::moving::Moving;
use super::text::cut_name;
use super::*;
use crate::gfx::TextRenderer;
use crate::ui::gesture::Direction;
use crate::ui::theme::{INK_OFF, INK_SOFT};
use crate::ui::widgets::page_header::HeaderEvent;
use crate::ui::widgets::search_field::quiet_words;
use std::path::Path;

/// How much further right a folder in a folder starts, down to
/// `DEEPEST`: 64 px at 300 dpi.
const LEVEL_MM: f32 = 5.42;
const DEEPEST: usize = 4;
/// How far a black row goes outside the margins.
const ROW_OUT_MM: f32 = 2.03;
/// Between a row's icon and its name, and between that and what is at its end.
const ICON_GAP_MM: f32 = 2.37;
const END_GAP_MM: f32 = 2.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MoveAction {
    NewFolder,
    Here,
    Cancel,
}

/// What a row says at its end. One that is moved itself takes no touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Note {
    Books(usize),
    /// All that is moved is in this folder already: it can only get a new
    /// folder.
    Here,
    /// It is moved itself, or is in a folder that is.
    Moving,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct MoveRow {
    pub path: PathBuf,
    /// Its name, or its whole path where another top folder has the same name.
    pub name: String,
    whole_path: bool,
    pub level: usize,
    pub note: Note,
}
impl MoveRow {
    pub(super) fn is_off(&self) -> bool {
        self.note == Note::Moving
    }
}

/// The page's bar.
pub(super) fn move_bar(side: crate::ui::widgets::side_panel::Side, l10n: L10n) -> ActionBar<MoveAction> {
    let action = |action, icon, key: &str| (action, icon, l10n.t(key).into_owned());
    let actions = vec![
        action(MoveAction::NewFolder, Icon::FolderPlus, "library-new-folder-title"),
        action(MoveAction::Here, Icon::Check, "library-move-here"),
    ];
    ActionBar::new(side, actions, action(MoveAction::Cancel, Icon::Close, "common-cancel"))
}

impl Moving {
    fn chosen_row(&self) -> Option<&MoveRow> {
        self.rows.iter().find(|row| Some(&row.path) == self.chosen.as_ref())
    }
    /// Move here has a folder to move something to.
    pub(super) fn can_move(&self) -> bool {
        self.chosen_row().is_some_and(|row| matches!(row.note, Note::Books(_)))
    }
    /// Shows `page` of the folders.
    pub(super) fn show(&mut self, page: usize) {
        self.head.pages = self.grid.pages();
        self.head.page = page.min(self.head.pages.saturating_sub(1));
        self.grid.page = self.head.page;
    }
    /// What a touch can change, for `NormalVisual`. A row that is off shows
    /// no press.
    pub(super) fn visual_state(&self) -> MoveVisual {
        MoveVisual {
            head: self.head.pressed(),
            bar: self.bar.pressed(),
            row: self.pressed_row(),
            chosen: self.chosen.clone(),
            page: self.head.page,
        }
    }
    fn pressed_row(&self) -> Option<usize> {
        self.grid.pressed().filter(|&i| self.rows.get(i).is_some_and(|row| !row.is_off()))
    }
    /// What the bar says is being done, at the left, and more about it at the
    /// right. A single item's name is cut before the rest.
    pub(super) fn wording(&self, text: &mut TextRenderer, w: i32, t: &Theme, l10n: L10n) -> (String, String) {
        let style = t.text.bar_title.style;
        let choose = l10n.t("library-move-choose").into_owned();
        let Some(row) = self.chosen_row() else {
            let Some(name) = &self.name else { return (choose, self.counts(l10n)) };
            // Room for both.
            let hint = text.width(&choose, t.text.detail.style).ceil() as i32 + t.mm(END_GAP_MM) + 2;
            let said = |name: &str| l10n.fmt("library-move-one", &[("name", name.into())]);
            return (cut_name(text, style, w - hint, name, said), choose);
        };
        if row.note == Note::Here {
            let said = |folder: &str| l10n.fmt("library-move-new-folder-in", &[("folder", folder.into())]);
            return (cut_name(text, style, w, &collections::name(&row.path), said), String::new());
        }
        let folder = cut_name(text, style, w * 2 / 5, &collections::name(&row.path), str::to_owned);
        match &self.name {
            Some(name) => {
                let said = |name: &str| {
                    l10n.fmt("library-move-one-to", &[("name", name.into()), ("folder", folder.as_str().into())])
                };
                (cut_name(text, style, w, name, said), String::new())
            }
            None => {
                let args = [("count", self.leaving().count().into()), ("folder", folder.as_str().into())];
                (l10n.fmt("library-move-several-to", &args), self.counts(l10n))
            }
        }
    }
    /// How many folders and books there are to move.
    fn counts(&self, l10n: L10n) -> String {
        let folders = self.leaving().filter(|item| matches!(item, files::MoveItem::Folder(_))).count();
        smart_counts(folders, self.leaving().count() - folders, l10n)
    }
    /// `above` is where the keyboard starts, if it is open: rows it would cut
    /// aren't drawn.
    fn draw(&mut self, cx: &mut DrawCx, above: i32) {
        let t = cx.theme;
        self.head.title = cx.l10n.t("library-move-to").into_owned();
        self.head.draw(cx);
        let (top, pressed) = (self.grid.rect().y, self.pressed_row());
        for (i, cell) in self.grid.cells().into_iter().filter(|(_, cell)| cell.bottom() <= above) {
            let Some(row) = self.rows.get(i) else { continue };
            let dark = pressed == Some(i) || self.chosen.as_ref() == Some(&row.path);
            if dark {
                let fill = cell.inset_xy(-t.mm(ROW_OUT_MM), 0);
                cx.canvas.fill_rounded_rect(fill, t.sizes.radius_tile as f32, INK_FILL);
                if pressed == Some(i) {
                    cx.hint(fill, RefreshMode::Fast);
                }
            } else if cell.y > top {
                draw_divider(cx, cell);
            }
            draw_row(cx, row, cell, dark, self.items.len() == 1);
        }
        let line = self.bar.line(t);
        let (title, hint) = self.wording(cx.text, line.w, t, cx.l10n);
        self.bar.draw(cx, &title, &hint);
    }
}

/// See `Moving::visual_state`.
#[derive(PartialEq)]
pub(super) struct MoveVisual {
    head: [bool; 4],
    bar: Option<usize>,
    row: Option<usize>,
    chosen: Option<PathBuf>,
    page: usize,
}

fn draw_row(cx: &mut DrawCx, row: &MoveRow, cell: Rect, dark: bool, alone: bool) {
    let t = cx.theme;
    let ink = |soft| match (dark, row.is_off()) {
        (true, _) => PAPER,
        (_, true) => INK_OFF,
        _ => soft,
    };
    let indent = row.level.min(DEEPEST) as i32 * t.mm(LEVEL_MM);
    let (_, cell) = cell.split_left(indent);
    let (icon, rest) = cell.split_left(t.sizes.icon);
    cx.icon(Icon::FolderTile, icon, t.sizes.icon, ink(INK));
    let note = match row.note {
        Note::Books(0) => cx.l10n.t("library-no-books-short").into_owned(),
        Note::Books(n) => counted(n, CountNoun::Book, cx.l10n),
        Note::Here if alone => cx.l10n.t("library-move-it-is-here").into_owned(),
        Note::Here => cx.l10n.t("library-move-they-are-here").into_owned(),
        Note::Moving => cx.l10n.t("library-move-being-moved").into_owned(),
    };
    let style = t.text.author;
    let w = cx.text.width(&note, style.style).ceil() as i32 + 1;
    let (end, rest) = rest.split_right(w);
    cx.label(&note, style, ink(INK_SOFT), end, HAlign::Right);
    let (_, name) = rest.split_left(t.mm(ICON_GAP_MM));
    let name = Rect { w: (name.w - t.mm(END_GAP_MM)).max(0), ..name };
    let words = quiet_words(t);
    let said = if row.whole_path { path_tail(cx.text, &row.name, words.style, name.w) } else { row.name.clone() };
    cx.label(&said, words, ink(INK), name, HAlign::Left);
}

impl Books {
    /// The folders something can be moved to: all of them, the library folders
    /// without any book too, but not the store's and none that is missing.
    fn move_rows(&self, moving: &Moving) -> Vec<MoveRow> {
        let roots = collections::distinct_roots(&self.roots);
        let known = &self.collections.roots;
        let tops = known.iter().cloned().chain(roots.into_iter().filter(|root| !known.contains(root)));
        let tops = self.collections.sorted(tops.filter(|top| self.folder_creatable(top)).collect());
        let shared = self.collections.shared_names(&tops);
        let mut rows = Vec::new();
        for top in tops {
            let whole_path = shared.contains(&collections::name(&top));
            self.add_move_rows(moving, top, 0, false, whole_path, &mut rows);
        }
        rows
    }
    fn add_move_rows(
        &self,
        moving: &Moving,
        path: PathBuf,
        level: usize,
        inside_moved: bool,
        whole_path: bool,
        rows: &mut Vec<MoveRow>,
    ) {
        let moved = inside_moved || moving.moves_folder(&path);
        let note = match () {
            () if moved => Note::Moving,
            () if moving.all_in(&path) => Note::Here,
            () => Note::Books(self.collections.book_count(Some(&path))),
        };
        let children = self.collections.children(Some(&path));
        let name = if whole_path { path.display().to_string() } else { collections::name(&path) };
        rows.push(MoveRow { path, name, whole_path, level, note });
        for child in children.into_iter().filter(|child| self.folder_creatable(child)) {
            self.add_move_rows(moving, child, level + 1, moved, false, rows);
        }
    }
    /// Lays the page out for the folders there are now. What was chosen stays
    /// chosen if it still can be.
    pub(super) fn place_moving(&mut self, t: &Theme) {
        let Some(moving) = &self.moving else { return };
        let rows = self.move_rows(moving);
        let (screen, side) = (self.screen, self.hand());
        let new_folder = self.move_parent(&rows).is_some();
        let Some(moving) = &mut self.moving else { return };
        moving.rows = rows;
        if moving.chosen_row().is_none_or(MoveRow::is_off) {
            moving.chosen = None;
        }
        let (area, row_h) = (library_area(screen, t), t.sizes.strip_h);
        let fit = (area.h / row_h).max(1);
        moving.grid = Grid::new(moving.rows.len(), 1, fit as usize);
        moving.grid.place(Rect { h: fit * row_h, ..area }, 0, 0);
        moving.show(moving.head.page);
        moving.head.place(screen, t);
        if moving.bar.pressed().is_none() {
            moving.bar = move_bar(side, self.l10n);
        }
        moving.bar.place(screen, t);
        moving.bar.set_off(MoveAction::NewFolder, !new_folder);
        moving.bar.set_off(MoveAction::Here, !moving.can_move());
    }
    /// Where the page's New folder makes one: in the folder chosen, or in the
    /// first library folder.
    fn move_parent(&self, rows: &[MoveRow]) -> Option<PathBuf> {
        let chosen = self.moving.as_ref().and_then(|moving| moving.chosen.clone());
        let first = || self.roots.iter().find(|root| self.folder_creatable(root)).cloned();
        chosen.filter(|path| rows.iter().any(|row| &row.path == path)).or_else(first)
    }
    /// Chooses the folder at `path` and turns to its page.
    pub(super) fn choose_folder(&mut self, path: &Path, t: &Theme) {
        let Some(moving) = &mut self.moving else { return };
        let Some(i) = moving.rows.iter().position(|row| row.path == path && !row.is_off()) else { return };
        moving.chosen = Some(path.to_owned());
        moving.show(moving.grid.page_of(i));
        self.place_moving(t);
    }
    /// A touch on the page.
    pub(super) fn move_gesture(&mut self, g: &Gesture, cx: &mut EventCx) {
        let Some(moving) = &mut self.moving else { return };
        match moving.bar.on_gesture(g) {
            Some(MoveAction::NewFolder) => {
                let parent = self.moving.as_ref().and_then(|moving| self.move_parent(&moving.rows));
                if let Some(parent) = parent {
                    self.start_name(NameOperation::Create(parent), cx.theme);
                }
                return;
            }
            Some(MoveAction::Here) => return self.start_paste(cx),
            Some(MoveAction::Cancel) => return self.cancel_move(cx),
            None => {}
        }
        match moving.head.on_gesture(g, cx.theme) {
            Some(HeaderEvent::Changed(page)) => return self.go_to_page(page, cx),
            Some(HeaderEvent::Jump) => return self.open_jump(cx),
            _ => {}
        }
        if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = *g {
            if let Some(page) = moving.head.on_swipe(dir) {
                self.go_to_page(page, cx);
            }
            return;
        }
        let (Some(GridEvent::Tapped(i)) | Some(GridEvent::LongPressed(i))) = moving.grid.on_gesture(g) else { return };
        if let Some(path) = moving.rows.get(i).map(|row| row.path.clone()) {
            self.choose_folder(&path, cx.theme);
        }
    }
    /// The page, in place of Library or Search.
    pub(super) fn draw_move_page(&mut self, cx: &mut DrawCx) {
        self.draw_status_bar(cx);
        let above = self.keys_top();
        if let Some(moving) = &mut self.moving {
            moving.draw(cx, above);
        }
    }
}

/// The bar's labels, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(super) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: crate::ui::widgets::side_panel::Side,
    text: &mut TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let mut bar = move_bar(side, l10n);
    bar.place(screen, t);
    bar.fit_samples(text, t)
}
