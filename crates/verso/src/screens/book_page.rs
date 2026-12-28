//! What Contents, Notes and Search of an open book share: the status bar, the
//! page's title and page buttons, and the book's bottom bar, whose button at the
//! hand's edge is the way back to the page being read. Each page draws its rows
//! between them and has at most one side panel up from the bar (`touch_panel`).
//!
//! `Shell` works out what a touch on any of these means; the reader acts on it
//! and remembers the side panels were last on (`Reader::menu_side`).

use crate::geom::Rect;
use crate::gfx::Icon;
use crate::i18n::L10n;
use crate::platform::KeyAction;
use crate::screens::nav;
use crate::screens::reader_menu::BookKind;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::layout::row_columns;
use crate::ui::theme::{INK, PAPER, Theme};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::page_header::HeaderEvent;
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{ActionPanel, BottomBar, NavButton, PageHeader, StatusBar};
use std::time::{Duration, Instant};

/// How long after a swipe opens a panel new touches don't count: the panel can
/// lose a finger in the middle of the swipe (see `ReaderMenu::opened_by_swipe`).
const SWIPE_SETTLE: Duration = Duration::from_millis(250);

/// A button of the book's bottom bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Back to the page being read.
    Page,
    Contents,
    Notes,
    Search,
}

/// What the page needs to know of the book and the reader's settings.
#[derive(Clone, Debug)]
pub struct Setup {
    pub places: Vec<Place>,
    /// The status bar's time is in 12 hours (`nav::twelve_hours`).
    pub twelve_hours: bool,
    /// The hand's side, where a swipe opens panels unless it starts at the
    /// far side of the screen.
    pub hand: Side,
    /// The side panels were last on, for one a tap or a hold opens.
    pub side: Side,
    pub now: Instant,
}

/// The bar's buttons for a book: only what it has. `contents` is true while
/// the book has a table of contents or may still turn out to. The way back is
/// at the edge where `hand` is.
pub fn places(kind: BookKind, contents: bool, hand: Side) -> Vec<Place> {
    let mut places = Vec::new();
    if contents {
        places.push(Place::Contents);
    }
    places.push(Place::Notes);
    // A PDF is searched from the menu; its bar has no Search.
    if kind == BookKind::Text {
        places.push(Place::Search);
    }
    let edge = if hand == Side::Left { 0 } else { places.len() };
    places.insert(edge, Place::Page);
    places
}

/// The page number that names the way back, from the page's label in the bars
/// ("107 / 565", "[2 / 5]"): without the total.
pub fn page_number(label: &str) -> String {
    let (page, rest) = label.split_once(" / ").unwrap_or((label, ""));
    if page.starts_with('[') && rest.ends_with(']') { format!("{page}]") } else { page.to_owned() }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellEvent {
    Go(Place),
    QuickSettings,
    /// The title was tapped or the page swiped up: open its panel (`side`).
    Panel,
    /// Another page of the list.
    Turned,
}

/// What a touch did to an open panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelTouch<E> {
    Tapped(E),
    /// A tap beside it.
    Close,
    /// On the bars, which stay live under a panel.
    Shell(ShellEvent),
    None,
}

/// The forms of the button that goes back to the page named `label` ("107");
/// None while the page isn't known.
pub fn back_labels(label: Option<&str>, l10n: L10n) -> Vec<String> {
    let named = |label: &str| vec![l10n.fmt("reading-bar-page", &[("page", label.into())]), label.to_owned()];
    label.map_or_else(|| vec![l10n.t("book-page-back").into_owned()], named)
}

fn book_bar(places: &[Place], open: Place, strip: bool, screen: Rect, t: &Theme, l10n: L10n) -> BottomBar {
    let button = |&place: &Place| {
        let (icon, key) = match place {
            Place::Page => (Icon::BookOpen, "book-page-back"),
            Place::Contents => (Icon::List, "contents-title"),
            Place::Notes => (Icon::Highlighter, "notes-title"),
            Place::Search => (Icon::Search, "lookup-bar-search"),
        };
        NavButton::new(icon, vec![l10n.t(key).into_owned()])
    };
    let buttons: Vec<NavButton> = places.iter().map(button).collect();
    let mut bar = BottomBar::new(buttons, places.iter().position(|&p| p == open));
    bar.place(screen, strip, t);
    bar
}

pub struct Shell {
    screen: Rect,
    setup: Setup,
    /// The page this is.
    open: Place,
    l10n: L10n,
    status: StatusBar,
    clock_due: Instant,
    pub header: PageHeader,
    bar: BottomBar,
    /// The bar has room for a search field over its buttons (`with_strip`).
    strip: bool,
    /// The keyboard that stands in the bar's place.
    keyboard: Option<Rect>,
    /// Only a panel shows, over the page being read (`hide_bars`).
    bars_hidden: bool,
    /// The touch started beside the open panel.
    outside: bool,
    settled_at: Option<Instant>,
    ignoring: bool,
}

impl Shell {
    pub fn new(t: &Theme, screen: Rect, title: impl Into<String>, open: Place, setup: Setup, l10n: L10n) -> Self {
        let mut status = StatusBar::default();
        status.place(screen, t);
        let mut header = PageHeader::new(title).without_jump();
        header.place(screen, t);
        let bar = book_bar(&setup.places, open, false, screen, t, l10n);
        let clock_due = setup.now;
        let mut shell = Self {
            screen,
            setup,
            open,
            l10n,
            status,
            clock_due,
            header,
            bar,
            strip: false,
            keyboard: None,
            bars_hidden: false,
            outside: false,
            settled_at: None,
            ignoring: false,
        };
        shell.read_clock(clock_due);
        shell
    }

    /// With room in the bar for a search field.
    pub fn with_strip(mut self, t: &Theme) -> Self {
        self.strip = true;
        self.bar = book_bar(&self.setup.places, self.open, true, self.screen, t, self.l10n);
        self
    }
    /// Where the search field goes in the bar.
    pub fn strip(&self) -> Rect {
        self.bar.strip().unwrap_or_default()
    }
    /// An open keyboard stands in the bar's place.
    pub fn set_keyboard(&mut self, keyboard: Option<Rect>) {
        self.keyboard = keyboard;
    }
    /// What the page ends at: the bar, or the keyboard.
    fn foot(&self) -> Rect {
        self.keyboard.unwrap_or(self.bar.rect())
    }

    /// The screen between the two bars, where panels stand.
    pub fn page(&self) -> Rect {
        let (top, bottom) = (self.status.rect().bottom(), self.foot().y);
        Rect::new(self.screen.x, top, self.screen.w, bottom - top)
    }

    /// Where the page's rows go, the full width of the screen.
    pub fn list(&self, t: &Theme) -> Rect {
        let top = self.screen.y + t.sizes.content_y;
        Rect::new(self.screen.x, top, self.screen.w, self.foot().y - top)
    }

    /// The columns of the page's rows (`row_columns`).
    pub fn columns(&self, rtl: bool, t: &Theme) -> Vec<Rect> {
        row_columns(self.screen, self.list(t), rtl, t)
    }

    /// For a panel over the page being read: the bars don't show, and a touch
    /// where they would be is beside the panel.
    pub fn hide_bars(&mut self) {
        self.bars_hidden = true;
    }

    #[cfg(test)]
    pub fn places(&self) -> &[Place] {
        &self.setup.places
    }

    /// Other buttons in the bar.
    pub fn set_places(&mut self, places: Vec<Place>, t: &Theme) {
        if places != self.setup.places {
            self.bar = book_bar(&places, self.open, self.strip, self.screen, t, self.l10n);
            self.setup.places = places;
        }
    }

    /// Places the bar's buttons for `hand`. Returns whether it was another.
    pub fn follow_hand(&mut self, hand: Side, places: Vec<Place>, t: &Theme) -> bool {
        let moved = hand != self.setup.hand;
        if moved {
            self.setup.hand = hand;
            self.set_places(places, t);
        }
        moved
    }

    pub fn hand(&self) -> Side {
        self.setup.hand
    }

    /// The side panels open on now.
    pub fn side(&self) -> Side {
        self.setup.side
    }

    /// The place named `label` ("107") is the way back; None while the page
    /// isn't known.
    fn name_page(&mut self, label: Option<&str>) {
        let labels = back_labels(label, self.l10n);
        if let Some(button) = self.back_button() {
            button.labels = labels;
        }
    }
    fn back_button(&mut self) -> Option<&mut NavButton> {
        let at = self.setup.places.iter().position(|&place| place == Place::Page)?;
        self.bar.buttons.get_mut(at)
    }

    /// The page's ground and its bars. Its rows go over this, then its panel.
    pub fn draw(&mut self, cx: &mut DrawCx, page_label: Option<&str>) {
        self.name_page(page_label);
        cx.canvas.fill(PAPER);
        self.status.draw(cx);
        self.header.draw(cx);
        if self.keyboard.is_none() {
            self.bar.draw(cx);
        }
    }

    fn read_clock(&mut self, now: Instant) {
        self.status.time = nav::clock_in(self.setup.twelve_hours, self.l10n);
        self.clock_due = nav::next_minute(now);
    }
    /// The next minute.
    pub fn deadline(&self) -> Instant {
        self.clock_due
    }
    /// True when the clock moved on.
    pub fn on_tick(&mut self, now: Instant) -> bool {
        let ticked = now >= self.clock_due;
        if ticked {
            self.read_clock(now);
        }
        ticked
    }

    pub fn visual_state(&self) -> (usize, usize, [bool; 4], Option<usize>) {
        (self.header.page, self.header.pages, self.header.pressed(), self.bar.pressed())
    }

    /// The bottom bar and the battery.
    fn touch_bars(&mut self, g: &Gesture) -> Option<ShellEvent> {
        if self.status.on_gesture(g) {
            return Some(ShellEvent::QuickSettings);
        }
        if self.keyboard.is_some() {
            return None;
        }
        self.bar.on_gesture(g).map(|button| ShellEvent::Go(self.setup.places[button]))
    }

    /// A touch with no panel open.
    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme, now: Instant) -> Option<ShellEvent> {
        if let Some(event) = self.touch_bars(g) {
            return Some(event);
        }
        match self.header.on_gesture(g, t) {
            Some(HeaderEvent::Title) => return Some(ShellEvent::Panel),
            Some(HeaderEvent::Changed(_)) => return Some(ShellEvent::Turned),
            Some(HeaderEvent::Jump | HeaderEvent::Step { .. }) | None => {}
        }
        match *g {
            Gesture::Swipe { dir: Direction::Up, from, .. } if self.header.menu => {
                self.setup.side = self.setup.hand.for_swipe(from, self.screen);
                self.settled_at = Some(now + SWIPE_SETTLE);
                Some(ShellEvent::Panel)
            }
            Gesture::Swipe { dir, .. } => self.header.on_swipe(dir).map(|_| ShellEvent::Turned),
            _ => None,
        }
    }

    /// A touch while `panel` is open.
    pub fn touch_panel<E: Copy + PartialEq>(
        &mut self,
        panel: &mut ActionPanel<E>,
        g: &Gesture,
        now: Instant,
    ) -> PanelTouch<E> {
        if let Gesture::Down(p) = g {
            self.ignoring = self.settled_at.is_some_and(|at| now < at);
            let bars = [self.status.rect(), self.foot()];
            let on_bars = !self.bars_hidden && bars.iter().any(|r| r.contains(*p));
            self.outside = !panel.contains(*p) && !on_bars;
        }
        if self.ignoring {
            return PanelTouch::None;
        }
        if self.outside {
            return if matches!(g, Gesture::Tap(_)) { PanelTouch::Close } else { PanelTouch::None };
        }
        if !self.bars_hidden
            && let Some(event) = self.touch_bars(g)
        {
            return PanelTouch::Shell(event);
        }
        panel.on_gesture(g).map_or(PanelTouch::None, PanelTouch::Tapped)
    }

    /// Call when a panel opens: the touch that opened it is no touch on it.
    pub fn panel_opened(&mut self) {
        self.outside = false;
    }

    /// Page buttons turn the list's pages.
    pub fn on_key(&mut self, key: KeyAction) -> bool {
        self.header.on_key(key).is_some()
    }

    /// Whether the bar's labels fit, for `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn fit_samples(&mut self, t: &Theme, text: &mut crate::gfx::TextRenderer) -> Vec<crate::ui::fit::Parts> {
        use crate::ui::widgets::tile::stacked_style;
        let room = self.bar.label_width(t);
        self.name_page(None);
        let back = self.back_button().map(|button| std::mem::take(&mut button.labels)).unwrap_or_default();
        self.name_page(Some("[1888]"));
        let named = self.bar.buttons.iter().map(|b| &b.labels);
        let needed = |labels: &Vec<String>| {
            let label = labels.last().map_or("", String::as_str);
            let style = stacked_style(text, label, t.text.nav_label.style, room, t.mm(0.7));
            text.width(label, style).ceil() as i32
        };
        let bar = self.bar.rect();
        let needed: Vec<i32> = [&back].into_iter().chain(named).map(needed).collect();
        needed
            .into_iter()
            .map(|w| crate::ui::fit::Parts::new("the book's bar", bar, []).title(Rect { w: room, ..bar }, w))
            .collect()
    }
    #[cfg(test)]
    pub fn button(&self, place: Place) -> Option<Rect> {
        self.setup.places.iter().position(|&p| p == place).map(|i| self.bar.button_rect(i))
    }
}

/// The black ring around the row whose panel is open.
pub fn draw_ring(cx: &mut DrawCx, rect: Rect) {
    let s = &cx.theme.sizes;
    let (radius, width) = (s.radius_tile as f32, s.ring as f32);
    cx.canvas.stroke_rounded_rect(rect, radius, width, INK);
}

/// `rect` on the other side of `row`, for a right-to-left one.
pub fn mirrored(rect: Rect, row: Rect, rtl: bool) -> Rect {
    if rtl { Rect { x: row.x + row.right() - rect.right(), ..rect } } else { rect }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_has_only_what_the_book_has() {
        use Place::*;
        for (kind, contents, expected) in [
            (BookKind::Text, true, vec![Contents, Notes, Search]),
            (BookKind::Text, false, vec![Notes, Search]),
            (BookKind::Pdf, true, vec![Contents, Notes]),
            (BookKind::Pdf, false, vec![Notes]),
            (BookKind::Comic, false, vec![Notes]),
        ] {
            // The way back is where the hand is.
            let right = [expected.clone(), vec![Page]].concat();
            assert_eq!(places(kind, contents, Side::Right), right, "{kind:?} {contents}");
            let left = [vec![Page], expected].concat();
            assert_eq!(places(kind, contents, Side::Left), left, "{kind:?} {contents}");
        }
    }
}
