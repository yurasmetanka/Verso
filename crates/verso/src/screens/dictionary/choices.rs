//! The list a button at the foot of the lookup's field opens: a panel up from
//! the bottom bar, on the side away from the hand, with the one in use black.
//! Its owner builds the rows; this lays them out, in pages when they are too
//! many, and says which was tapped.
use crate::ui::press::Look;
use crate::{
    geom::Rect,
    gfx::{HAlign, Icon, Weight},
    ui::{
        gesture::Gesture,
        theme::{INK, INK_FILL, INK_OFF, INK_SOFT, LineStyle, PAPER, Theme},
        widget::{DrawCx, Press, PressEvent},
        widgets::{
            Tile,
            side_panel::{From, Side, SidePanel},
        },
    },
};
use std::ops::Range;

/// The panel's width: 580 px at 300 dpi.
const WIDTH_MM: f32 = 49.1;
/// Beside a row's text.
const PAD_MM: f32 = 2.37;

pub enum Choice {
    /// A name over the rows after it.
    Label(String),
    Row {
        title: String,
        /// A second line, or empty.
        sub: String,
        /// The one in use.
        on: bool,
        /// Gray, and takes no touches.
        off: bool,
    },
}

impl Choice {
    pub fn new(title: impl Into<String>, sub: impl Into<String>, on: bool) -> Self {
        Self::Row { title: title.into(), sub: sub.into(), on, off: false }
    }
    fn title(&self) -> &str {
        match self {
            Self::Label(title) | Self::Row { title, .. } => title,
        }
    }
    fn height(&self, t: &Theme) -> i32 {
        match self {
            Self::Label(_) => t.text.status.line,
            Self::Row { sub, .. } if sub.is_empty() => t.target,
            Self::Row { .. } => t.sizes.nav_h,
        }
    }
    fn on(&self) -> bool {
        matches!(self, Self::Row { on: true, .. })
    }
}

pub enum Chosen {
    /// Nothing: a touch outside.
    Close,
    Row(usize),
    /// The tile under the rows.
    More,
}

pub struct Choices {
    rows: Vec<Choice>,
    /// Under the rows, for what isn't one of them.
    more: Option<Tile>,
    /// ‹ and ›, while there are pages.
    arrows: [Tile; 2],
    pages: Vec<Range<usize>>,
    page: usize,
    /// The page was chosen, or turned to.
    settled: bool,
    panel: Option<SidePanel>,
    rects: Vec<Rect>,
    presses: Vec<Press>,
    count: Rect,
    /// The touch started outside the panel.
    outside: bool,
}

impl Choices {
    pub fn new(rows: Vec<Choice>, more: Option<Tile>) -> Self {
        let presses = vec![Press::default(); rows.len()];
        Self {
            rows,
            more,
            arrows: [Tile::icon(Icon::ChevronLeft), Tile::icon(Icon::ChevronRight)],
            pages: Vec::new(),
            page: 0,
            settled: false,
            panel: None,
            rects: Vec::new(),
            presses,
            count: Rect::default(),
            outside: false,
        }
    }

    /// Other rows, on the page shown while there still is one. A finger on
    /// one that went elsewhere no longer counts: another is under it.
    pub fn set_rows(&mut self, rows: Vec<Choice>) {
        if rows.len() != self.rows.len() || rows.iter().zip(&self.rows).any(|(new, old)| new.title() != old.title()) {
            self.presses = vec![Press::default(); rows.len()];
        }
        self.rows = rows;
    }

    /// Stands at the bottom of `area`, on `side` of it, `most` high at most.
    pub fn place(&mut self, area: Rect, side: Side, most: i32, t: &Theme) {
        let gap = t.sizes.gap;
        let more = self.more.as_ref().map_or(0, |_| t.sizes.nav_h + gap);
        let pad = t.sizes.pad_panel;
        let pads = 2 * pad;
        let room = most.min(area.h) - pads - more;
        self.pages = pages(&self.rows, room, gap, t);
        if self.pages.len() > 1 {
            self.pages = pages(&self.rows, room - t.target - gap, gap, t);
        }
        if !std::mem::replace(&mut self.settled, true) {
            let on = self.rows.iter().position(Choice::on).unwrap_or(0);
            self.page = self.pages.iter().position(|page| page.contains(&on)).unwrap_or(0);
        }
        self.page = self.page.min(self.pages.len().saturating_sub(1));
        let shown = self.shown();
        let paged = self.pages.len() > 1;
        let mut heights: Vec<i32> = self.rows[shown.clone()].iter().map(|row| row.height(t)).collect();
        // The arrows stay where they are on a page with fewer rows.
        if paged {
            let filled: i32 = heights.iter().map(|h| h + gap).sum();
            let spare = (room - t.target - gap) - (filled - gap);
            let fullest = self.pages.iter().map(|page| page_height(&self.rows[page.clone()], gap, t)).max();
            let spare = spare.min(fullest.unwrap_or(0) - (filled - gap));
            if spare > gap {
                heights.push(spare - gap);
            }
            heights.push(t.target);
        }
        if self.more.is_some() {
            heights.push(t.sizes.nav_h);
        }
        let height = pads + heights.iter().map(|h| h + gap).sum::<i32>() - gap;
        let panel = SidePanel::new(side, From::Bottom, t.mm(WIDTH_MM), height, area, t).with_pad_below(pad);
        let mut rects = panel.rows(&heights, t);
        if let Some(more) = &mut self.more {
            more.place(rects.pop().unwrap_or_default());
        }
        if paged {
            let row = rects.pop().unwrap_or_default();
            let columns = row.columns(3, gap);
            self.arrows[0].place(columns[0]);
            self.arrows[1].place(columns[2]);
            self.count = columns[1];
        }
        rects.truncate(shown.len());
        self.rects = rects;
        self.arrows[0].dimmed = self.page == 0;
        self.arrows[1].dimmed = self.page + 1 >= self.pages.len();
        self.panel = Some(panel);
    }

    /// The rows on this page.
    fn shown(&self) -> Range<usize> {
        self.pages.get(self.page).cloned().unwrap_or(0..0)
    }

    fn turn(&mut self, way: isize) -> bool {
        let page = self.page.checked_add_signed(way).filter(|page| *page < self.pages.len());
        page.inspect(|page| self.page = *page).is_some()
    }

    /// A page button; true when it turned.
    pub fn on_key(&mut self, key: crate::platform::KeyAction) -> bool {
        self.turn(key.step())
    }

    /// Every gesture is the list's while it shows.
    pub fn on_gesture(&mut self, g: &Gesture) -> Option<Chosen> {
        if let Gesture::Down(p) = *g {
            self.outside = !self.panel.as_ref().is_some_and(|panel| panel.contains(p));
        }
        if self.outside {
            return g.ends_touch().then_some(Chosen::Close);
        }
        let tapped = |event| matches!(event, Some(PressEvent::Tap | PressEvent::LongPressEnd));
        if self.more.as_mut().is_some_and(|more| tapped(more.on_gesture(g))) {
            return Some(Chosen::More);
        }
        if self.pages.len() > 1 {
            let turned = self.arrows.each_mut().map(|arrow| tapped(arrow.on_gesture(g)));
            if let Some(i) = turned.iter().position(|turned| *turned) {
                self.turn([-1, 1][i]);
                return None;
            }
        }
        if let Gesture::Swipe { dir, .. } = g {
            match dir {
                crate::ui::gesture::Direction::Left => self.turn(1),
                crate::ui::gesture::Direction::Right => self.turn(-1),
                _ => false,
            };
        }
        let mut chosen = None;
        for (i, rect) in self.shown().zip(&self.rects) {
            let open = matches!(self.rows[i], Choice::Row { off: false, .. });
            let area = if open { *rect } else { Rect::default() };
            if tapped(self.presses[i].on_gesture(g, area)) {
                chosen = Some(Chosen::Row(i));
            }
        }
        chosen
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        let t = cx.theme;
        let Some(panel) = &self.panel else { return };
        // A tap beside it closes it.
        cx.take_touches();
        panel.draw(cx);
        for (i, rect) in self.shown().zip(&self.rects) {
            self.draw_row(cx, i, *rect);
        }
        if self.pages.len() > 1 {
            self.arrows.iter().for_each(|arrow| arrow.draw(cx));
            let (page, pages) = ((self.page + 1).to_string(), self.pages.len().to_string());
            let label = cx.l10n.fmt("pager-counter", &[("current", page.into()), ("total", pages.into())]);
            cx.label(&label, t.text.detail, INK, self.count, HAlign::Center);
        }
        if let Some(more) = &self.more {
            more.draw(cx);
        }
    }

    fn draw_row(&self, cx: &mut DrawCx, index: usize, rect: Rect) {
        let t = cx.theme;
        let (title, sub, on, off) = match &self.rows[index] {
            Choice::Label(label) => {
                return cx.label(label, t.text.status, INK_SOFT, rect.inset_xy(t.mm(0.5), 0), HAlign::Left);
            }
            Choice::Row { title, sub, on, off } => (title, sub, *on, *off),
        };
        cx.canvas.fill_rounded_rect(rect, t.sizes.radius_tile as f32, if on { INK_FILL } else { PAPER });
        if !off {
            cx.tap(rect, Look::Inverted, rect, t.sizes.radius_tile);
        }
        let ink = if on {
            PAPER
        } else if off {
            INK_OFF
        } else {
            INK
        };
        let name = LineStyle { style: t.text.bar_title.style.weight(Weight::Regular), ..t.text.bar_title };
        let inner = rect.inset_xy(t.mm(PAD_MM), 0);
        if sub.is_empty() {
            return cx.label(title, name, ink, inner, HAlign::Left);
        }
        let detail = t.text.detail;
        let top = inner.y + (inner.h - name.line - detail.line) / 2;
        cx.label(title, name, ink, Rect { y: top, h: name.line, ..inner }, HAlign::Left);
        let soft = if on { PAPER } else { INK_SOFT };
        cx.label(sub, detail, soft, Rect { y: top + name.line, h: detail.line, ..inner }, HAlign::Left);
    }
}

fn page_height(rows: &[Choice], gap: i32, t: &Theme) -> i32 {
    rows.iter().map(|row| row.height(t) + gap).sum::<i32>() - gap
}

/// The rows in pages no higher than `room`. A label stays with what it names.
fn pages(rows: &[Choice], room: i32, gap: i32, t: &Theme) -> Vec<Range<usize>> {
    let mut pages = Vec::new();
    let mut start = 0;
    for i in 0..rows.len() {
        if i > start && page_height(&rows[start..=i], gap, t) > room {
            let end = if matches!(rows[i - 1], Choice::Label(_)) && i - 1 > start { i - 1 } else { i };
            pages.push(start..end);
            start = end;
        }
    }
    pages.push(start..rows.len());
    pages
}

#[cfg(test)]
impl Choices {
    pub fn rect(&self) -> Rect {
        self.panel.as_ref().map(SidePanel::rect).unwrap_or_default()
    }
    /// Everything on this page that takes a tap.
    pub fn buttons(&self) -> Vec<Rect> {
        let shown = self.shown().zip(&self.rects);
        let mut all: Vec<Rect> =
            shown.filter(|(i, _)| matches!(self.rows[*i], Choice::Row { .. })).map(|(_, r)| *r).collect();
        if self.pages.len() > 1 {
            all.extend(self.arrows.iter().map(Tile::rect));
        }
        all.extend(self.more.iter().map(Tile::rect));
        all
    }
    /// Where row `index` is, when its page shows.
    pub fn row_rect(&self, index: usize) -> Option<Rect> {
        self.shown().zip(&self.rects).find(|(i, _)| *i == index).map(|(_, rect)| *rect)
    }
    pub fn more_rect(&self) -> Option<Rect> {
        self.more.as_ref().map(Tile::rect)
    }
    pub fn arrow_rects(&self) -> Option<[Rect; 2]> {
        (self.pages.len() > 1).then(|| self.arrows.each_ref().map(Tile::rect))
    }
    /// (page, pages)
    pub fn page(&self) -> (usize, usize) {
        (self.page, self.pages.len())
    }
    /// Each row's title and second line, and whether it's on and off.
    pub fn listed(&self) -> Vec<(&str, &str, bool, bool)> {
        self.rows
            .iter()
            .map(|row| match row {
                Choice::Label(label) => (label.as_str(), "", false, true),
                Choice::Row { title, sub, on, off } => (title.as_str(), sub.as_str(), *on, *off),
            })
            .collect()
    }
}
