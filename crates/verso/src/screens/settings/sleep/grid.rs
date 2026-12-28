//! The pictures of the sleep folder to choose one of: "Always the same one"
//! shows it, whatever the others are. A page of the frame that fills it with a
//! grid of the ready pictures' thumbnails, their file names under them and a
//! check on the saved one, in the order the library worker published them. It
//! reads only the worker's latest list: no folder listing, statting or worker
//! start on the UI thread. The one exception to no decoding: a page of
//! thumbnails, the small files the pass wrote beside the full pictures, is
//! loaded here in `draw_fill`, as library covers are. The photos themselves are
//! never decoded here.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, Weight};
use crate::library::sleep;
use crate::platform::RefreshMode;
use crate::screens::{Action, EventCx};
use crate::store::{SleepBackground, SleepOrder, Store};
use crate::ui::gesture::Gesture;
use crate::ui::theme::{INK, INK_FILL, INK2, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::{Grid, GridEvent};

use super::super::model::{Fill, Next, Page, RowEvent, RowId, Section};
use super::super::{Env, PageId, save};
use super::{pictures_note, ready_pictures, shows_pictures};

pub(in crate::screens::settings) struct SleepPicturePage {
    env: Env,
    screen: Rect,
    grid: Grid,
    /// Decoded thumbnails for the part on show, by name and cell size; a
    /// failed load is cached as `None`, so redraws don't re-open the file.
    /// Another part or a new published pass clears it.
    thumbs: HashMap<ThumbKey, Option<sleep::Picture>>,
    /// The worker's latest published pass.
    pub(super) pictures: Arc<sleep::Pictures>,
    next: Option<Next>,
}

/// A cached thumbnail's key: its picture's name and the size it was
/// resized to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ThumbKey {
    name: String,
    w: u32,
    h: u32,
}

/// The name band under a cell's picture, and the gap above it.
const NAME_BAND_MM: f32 = 3.4;
const NAME_GAP_MM: f32 = 0.8;

impl SleepPicturePage {
    pub(in crate::screens::settings) fn new(env: Env) -> Self {
        let pictures = ready_pictures(&env.store);
        Self { env, screen: Rect::default(), grid: Grid::new(0, 1, 1), thumbs: HashMap::new(), pictures, next: None }
    }

    fn store(&self) -> &Store {
        &self.env.store
    }

    /// The grid as the latest published pass has it: a cell per ready picture,
    /// keeping the part shown (clamped by `Grid::place`). The thumbnails stay:
    /// a new pass clears them in `on_background`.
    fn place_grid(&mut self, area: Rect, t: &Theme) {
        let (cols, rows) = picker_dims(self.screen, area, self.panel_aspect(), t);
        let page = self.grid.page;
        self.grid = Grid::new(self.pictures.ready.len(), cols, rows);
        self.grid.page = page;
        self.grid.place(area, picker_gap_x(cols, t), t.mm(2.0));
    }

    /// The panel's portrait aspect, for the picture areas: the store's
    /// panel, or the screen stood up when it isn't known.
    fn panel_aspect(&self) -> (i32, i32) {
        let (w, h) = self.store().panel();
        if w > 0 && h > 0 {
            (w as i32, h as i32)
        } else if self.screen.w > self.screen.h {
            (self.screen.h, self.screen.w)
        } else {
            (self.screen.w, self.screen.h)
        }
    }

    /// A cell's picture area and name band: the picture at the panel's
    /// aspect in the cell's top-left, as big as the grid's base cell
    /// allows (as `grid_cover_rect` sizes library covers, so every area
    /// on a page is the same size and thumbs are never stretched), the
    /// name under it in one line.
    fn cell_parts(&self, cell: Rect, t: &Theme) -> (Rect, Rect) {
        let band = t.mm(NAME_BAND_MM);
        let gap = t.mm(NAME_GAP_MM);
        let (aw, ah) = self.panel_aspect();
        let (w, h) = self.grid.base_cell_size();
        let picture_h = (h - band - gap).min(w * ah / aw.max(1)).max(1);
        let picture_w = (picture_h * aw / ah.max(1)).clamp(1, w.max(1));
        let picture = Rect::new(cell.x, cell.y, picture_w, picture_h);
        let name = Rect::new(cell.x, picture.bottom() + gap, cell.w, band);
        (picture, name)
    }

    /// The thumbnail for `name` resized to `area`, loaded and resized on
    /// first sight and cached after (a failed load as `None`): a page of
    /// thumbs at most, decoded in `draw_fill`.
    fn thumb(&mut self, name: &str, path: &Path, area: Rect) -> Option<&sleep::Picture> {
        let key = ThumbKey { name: name.to_owned(), w: area.w.max(1) as u32, h: area.h.max(1) as u32 };
        if self.thumbs.contains_key(&key) {
            return self.thumbs.get(&key).and_then(Option::as_ref);
        }
        let loaded = sleep::load_thumb(path, self.env.store.color_mode()).ok();
        let sized = loaded
            .map(|picture| if picture.dimensions() == (key.w, key.h) { picture } else { picture.resize(key.w, key.h) });
        self.thumbs.insert(key.clone(), sized);
        self.thumbs.get(&key).and_then(Option::as_ref)
    }

    /// One cell: the picture area filled with the sleep background, the
    /// thumbnail over it, its name centred under it. A missing or
    /// unloadable thumb leaves the outline and the name. The saved
    /// picture's area is outlined and badged.
    fn draw_cell(
        &mut self,
        cx: &mut DrawCx,
        i: usize,
        cell: Rect,
        pressed: bool,
        background: SleepBackground,
        saved: &str,
    ) {
        let t = cx.theme;
        let name = self.pictures.ready[i].name.clone();
        let thumb = self.pictures.ready[i].thumb.clone();
        let (area, name_rect) = self.cell_parts(cell, t);
        // The background as the panel shows it at sleep: White and Black
        // flipped on a dark canvas, Transparent the theme's page.
        let flip = if cx.canvas.is_dark() { 0xff } else { 0 };
        let fill = match background {
            SleepBackground::Transparent => PAPER,
            SleepBackground::White => PAPER ^ flip,
            SleepBackground::Black => flip,
        };
        cx.fill(area, fill);
        match self.thumb(&name, &thumb, area) {
            Some(picture) => picture.draw(cx.canvas, area),
            None => cx.canvas.stroke_rounded_rect(area, 0.0, picker_outline(t) as f32, INK),
        }
        if saved == name {
            cx.canvas.stroke_rounded_rect(area, 0.0, picker_outline(t) as f32, INK);
            draw_check_badge(cx, area);
        }
        if pressed {
            cx.canvas.stroke_rounded_rect(area, 0.0, (2 * t.border) as f32, INK);
            cx.hint(area, RefreshMode::Fast);
        } else {
            cx.hint(area, RefreshMode::Ui);
        }
        cx.line(&crate::gfx::isolate_bidi(&name), t.small.weight(Weight::SemiBold), name_rect, HAlign::Center);
    }
}

impl Page for SleepPicturePage {
    fn id(&self) -> PageId {
        PageId::SleepPicture
    }

    fn sections(&self) -> Vec<Section> {
        Vec::new()
    }

    fn on_row(&mut self, _id: RowId, _event: RowEvent, _cx: &mut EventCx) -> Action {
        Action::None
    }

    fn next(&mut self) -> Option<Next> {
        self.next.take()
    }

    fn fill(&self) -> Option<Fill> {
        Some(Fill::BelowTitle)
    }

    fn place_fill(&mut self, screen: Rect, area: Rect, t: &Theme) {
        self.screen = screen;
        let area = area.inset_xy(t.sizes.margin_page, 0);
        self.place_grid(Rect { h: area.h - t.sizes.gap, ..area }, t);
    }

    fn parts(&self) -> (usize, usize) {
        (self.grid.page, self.grid.paging().pages())
    }

    /// Its thumbnails load on the next draw.
    fn show_part(&mut self, part: usize, _cx: &mut EventCx) {
        self.grid.page = part;
        self.thumbs.clear();
    }

    fn draw_fill(&mut self, cx: &mut DrawCx) {
        if self.pictures.ready.is_empty() {
            let t = cx.theme;
            let note = pictures_note(&self.pictures, shows_pictures(&self.store().settings()), self.store().l10n());
            let style = t.small.gray(INK2);
            let area = self.grid.rect();
            let (_, h) = cx.text.measure(&note, style, Some(area.w as f32));
            let h = h.ceil() as i32;
            let rect = Rect::new(area.x, area.y + (area.h - h) / 2, area.w, h);
            cx.paragraph(&note, style, rect, HAlign::Center);
            return;
        }
        let pressed = self.grid.pressed();
        let settings = self.store().settings();
        let saved = settings.sleep_picture.as_deref().unwrap_or("");
        for (i, cell) in self.grid.cells() {
            self.draw_cell(cx, i, cell, pressed == Some(i), settings.sleep_background, saved);
        }
    }

    /// A picture is chosen: it is the one shown from now on, and the page is
    /// done. After a failed save, which a toast tells, the check stays where
    /// it is stored.
    fn fill_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let before = self.grid.pressed();
        let event = self.grid.on_gesture(g);
        if event.is_some() || self.grid.pressed() != before {
            cx.redraw();
        }
        if let Some(GridEvent::Tapped(i)) = event {
            let name = self.pictures.ready[i].name.clone();
            let saved = save(self.store(), cx, "settings-what-sleep-screen", |s| {
                s.sleep_picture = Some(name);
                s.sleep_order = SleepOrder::Selected;
            });
            if saved {
                if let Some(worker) = self.store().running_library_worker() {
                    worker.prepare_sleep_pictures();
                }
                self.next = Some(Next::Back);
            }
        }
        Action::None
    }

    /// A pass published new pictures (a pass finishing, files added over
    /// Wi-Fi while this is open): the cells follow, keeping the part shown,
    /// and its thumbnails go with the old list.
    fn on_background(&mut self, cx: &mut EventCx) {
        let pictures = ready_pictures(self.store());
        if !Arc::ptr_eq(&pictures, &self.pictures) {
            self.pictures = pictures;
            self.thumbs.clear();
            self.place_grid(self.grid.rect(), cx.theme);
            cx.redraw();
        }
    }
}

/// The grid's dimensions over `area` on `screen`, following the
/// library grid's (`library_grid_dims`): cells of about 24.5 mm in
/// portrait at 100 mm or wider, 3 × 3 narrower, about 22 mm in landscape;
/// the rows fill the height at the panel's aspect, with a name band under
/// each picture.
fn picker_dims(screen: Rect, area: Rect, aspect: (i32, i32), t: &Theme) -> (usize, usize) {
    let landscape = screen.w > screen.h;
    let content_w = area.w;
    let (cols, min_rows) = if landscape {
        ((content_w / t.mm(22.0)).clamp(6, 8) as usize, 2)
    } else if screen.w < t.mm(100.0) {
        (3, 3)
    } else {
        ((content_w / t.mm(24.5)).clamp(4, 8) as usize, 3)
    };
    let gap_y = t.mm(2.0);
    let cell_w = (content_w - picker_gap_x(cols, t) * (cols as i32 - 1)) / cols as i32;
    let picture_h = (cell_w * aspect.1 / aspect.0.max(1)).max(1);
    let cell_h = picture_h + t.mm(NAME_GAP_MM) + t.mm(NAME_BAND_MM) + gap_y;
    let rows = (((area.h + cell_h / 2) / cell_h.max(1)) as usize).max(min_rows);
    (cols, rows)
}

/// The gap between the grid's columns, as the library grid's.
fn picker_gap_x(cols: usize, t: &Theme) -> i32 {
    match cols {
        3 => t.mm(2.8),
        4 | 5 => t.mm(3.4),
        _ => t.mm(2.6),
    }
}

/// Crisp 2 px picture outline at 300 dpi (1 px at 167 dpi), as library
/// covers'.
fn picker_outline(t: &Theme) -> i32 {
    t.mm(0.17).max(1)
}

/// A solid check circle in the bottom-right corner of the chosen
/// picture's area, with a paper ring so it shows on dark pictures
/// (modelled on the finished-book badge in `cover_draw.rs`).
fn draw_check_badge(cx: &mut DrawCx, area: Rect) {
    let t = cx.theme;
    let size = t.mm(4.0);
    let inset = t.mm(1.0);
    let badge = Rect::new(area.right() - inset - size, area.bottom() - inset - size, size, size);
    let r = size as f32 / 2.0;
    let (x, y) = (badge.x as f32 + r, badge.y as f32 + r);
    cx.canvas.fill_circle(x, y, r + (2 * t.border) as f32, PAPER);
    cx.canvas.fill_circle(x, y, r, INK_FILL);
    cx.icon(Icon::Check, badge, t.mm(2.4), PAPER);
}

#[cfg(test)]
pub(super) mod tests;
