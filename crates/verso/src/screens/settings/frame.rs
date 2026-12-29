//! The frame of Settings: the bottom bar with the five tabs and Close, the
//! page's title with 🔍 beside it, the page's rows, and the panel a row
//! opened. The pages behind rows show in it one or more steps deeper, and
//! Search in place of a page; there Back takes the place of Close, and the tab
//! stays white. Close is at the edge where the hand is: last, or first for the
//! left hand. The pages a deeper one was opened from stay under it (`under`),
//! as they were, and so does Search under what it found: a tab found there has
//! Back too. One opened from elsewhere (a quick settings tile, a lookup) has
//! none, and Back returns there (`alone`).
//!
//! A sideways swipe turns the pages of the list. On one of the five pages it
//! goes on to the tab beside it: past the last page to the start of the next,
//! and before the first to the end of the one before (`swipe_tab`).
//!
//! A page can fill the space between the bars itself (`Page::fill`), and can
//! hold the reader who leaves it, to ask or to end something (`Page::holds`).
//! While a value of the page is typed (`Page::typing`), its field and the
//! keyboard take the place of the bottom bar, and a panel it was opened from
//! is out of sight until it is done. A page can also have a field to
//! find something among its rows (`Page::finder`), which works as Search's
//! does; Back, and its × once it is empty, close it.
//!
//! The rows and the panel are built again when a page may have changed: after
//! every call into it, a save, or a new font. A panel's page and the page under
//! it are two pages with their own state, and both hear of workers' news.
//! Leaving a page or a panel saves what it still holds.

use std::time::Instant;

use crate::geom::Rect;
use crate::gfx::{HAlign, Icon, TextRenderer};
use crate::platform::{KeyAction, TextInput};
use crate::screens::{Action, EventCx, RelayoutState, Screen, nav};
use crate::store::Hand;
use crate::ui::gesture::{Direction, Gesture};
use crate::ui::layout::list_columns;
use crate::ui::theme::{INK, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::page_header::{HeaderEvent, draw_page_button};
use crate::ui::widgets::side_panel::Side;
use crate::ui::widgets::{BottomBar, NavButton, PageHeader, StatusBar};

use super::finder::{Finder, FinderEvent};
use super::model::{Fill, Next, Page, RowEvent, RowId};
use super::panel::{PanelEvent, PanelView};
use super::rows::{Columns, ListEvent, RowItem, RowList, TopRow, items};
use super::search::Search;
use super::typing::{Typing, TypingEvent};
use super::{Env, PageId, SettingsScreen, Shape};

/// Above what says that nothing matches.
const NOTHING_TOP_MM: f32 = 2.7;

/// What the rows show besides their page's own state.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    settings: u64,
    catalogs: u64,
    updates: u64,
    font: u32,
}

enum View {
    Page(Box<dyn Page>),
    Search(Box<Search>),
}

impl View {
    fn page(&self) -> Option<&dyn Page> {
        match self {
            View::Page(page) => Some(page.as_ref()),
            View::Search(_) => None,
        }
    }

    fn page_mut(&mut self) -> Option<&mut Box<dyn Page>> {
        match self {
            View::Page(page) => Some(page),
            View::Search(_) => None,
        }
    }

    /// Saves what its pages still hold: they go.
    fn leave(&mut self, cx: &mut EventCx) {
        match self {
            View::Page(page) => leave(page, cx),
            View::Search(search) => search.live.drain(..).for_each(|mut page| leave(&mut page, cx)),
        }
    }
}

/// What the page shown was opened from.
struct Under {
    view: View,
    /// The tab that was white.
    tab: PageId,
    /// The part of its list that showed.
    shown: usize,
    /// Search's row on top there: its list has other parts once the keyboard
    /// is away.
    top: Option<TopRow>,
}

impl Under {
    /// It for the turned screen, for `SettingsScreen::Found`.
    fn relayout_screen(&self) -> SettingsScreen {
        let at = match &self.view {
            View::Page(page) => page.relayout_screen(),
            View::Search(search) => {
                SettingsScreen::Search { query: search.finder.value().to_owned(), tab: self.tab, panel: None }
            }
        };
        match self.top {
            Some(row) => SettingsScreen::From { at: Box::new(at), row },
            None => at,
        }
    }
}

/// A row of the list to show.
#[derive(Clone, Copy)]
pub(super) enum Reveal {
    /// The one that opens this page.
    Opens(PageId),
    Row(RowId),
    /// The one that was on top before the screen turned.
    Top(TopRow),
}

/// Where the reader is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Goal {
    Back,
    Tab(PageId),
}

pub(super) struct SettingsFrame {
    env: Env,
    screen: Rect,
    status: StatusBar,
    clock_due: Option<Instant>,
    header: PageHeader,
    /// 🔍.
    find: Press,
    nav: BottomBar,
    /// Close comes before the tabs in `nav`: the left hand holds the device.
    close_first: bool,
    /// The tab that is white.
    tab: PageId,
    view: View,
    /// The pages the one shown was opened from, and Search if it found one.
    under: Vec<Under>,
    /// Opened from elsewhere on a page behind a row: Back returns there.
    alone: bool,
    /// The panel is what was opened from elsewhere; its page only stands under
    /// it, and Settings go with it.
    for_panel: bool,
    /// Only Back in the bar: there are no other settings to go to yet.
    only_back: bool,
    /// Where the reader goes now that the page is done.
    goal: Option<Goal>,
    /// Where they go once the page that holds them lets them.
    waiting: Option<Goal>,
    list: RowList,
    /// The page's own button at the end of its title.
    page_button: Press,
    /// The field over the keyboard had its place when all was placed last.
    typed: bool,
    /// So had the finder: whether it was typed in.
    finding: Option<bool>,
    panel: Option<PanelView>,
    key: Option<Key>,
    /// A page was called, so its rows may have changed.
    stale: bool,
    /// The list goes to this row once it is laid out.
    reveal: Option<Reveal>,
    /// The row that was on top before the screen turned, and the part of the
    /// list it is on now. As long as that part shows, the next turn starts from
    /// this row too, so that turning there and back ends where it began.
    kept_top: Option<(usize, TopRow)>,
    /// Another page shows, or another part of a list, since the app last
    /// asked (`Screen::take_page_change`).
    page_changed: bool,
}

impl SettingsFrame {
    /// Settings with `at` showing: a page, a panel over the page its row is
    /// on, or Search.
    pub(super) fn new(t: &Theme, screen: Rect, env: Env, at: &SettingsScreen) -> Self {
        match at {
            SettingsScreen::Alone(at) => return Self::new(t, screen, env, at).alone(),
            SettingsScreen::From { at, row } => {
                let mut this = Self::new(t, screen, env, at);
                this.reveal = this.reveal.or(Some(Reveal::Top(*row)));
                return this;
            }
            SettingsScreen::Found { under, at } => {
                let mut this = Self::new(t, screen, env.clone(), at);
                for at in under {
                    let from = Self::new(t, screen, env.clone(), at);
                    let top = if let Some(Reveal::Top(top)) = from.reveal { Some(top) } else { None };
                    this.under.push(Under { view: from.view, tab: from.tab, shown: 0, top });
                }
                // A tab has Back now.
                this.place(t);
                return this;
            }
            SettingsScreen::Search { query, tab, panel } => {
                return Self::searching(t, screen, env, *tab, query, *panel);
            }
            _ => {}
        }
        let expect = "only Search has no page";
        let page = at.frame_page(t, screen, &env, true).expect(expect);
        if !at.is_panel() {
            return Self::with_view(t, screen, env, page.id().tab(), View::Page(page));
        }
        let under = page.up().unwrap_or(SettingsScreen::Page(PageId::Reading));
        let below = under.frame_page(t, screen, &env, true).expect(expect);
        let mut this = Self::with_view(t, screen, env, below.id().tab(), View::Page(below));
        this.put_panel(at, page);
        this
    }

    /// Puts panel `at` over the page its row is on: the one that page shares
    /// its state with, or else `page`.
    fn put_panel(&mut self, at: &SettingsScreen, page: Box<dyn Page>) {
        let shared = match &mut self.view {
            View::Page(below) => below.panel_at(at),
            View::Search(_) => None,
        };
        self.panel = Some(PanelView::new(shared.unwrap_or(page)));
        self.reveal = at.row();
        self.stale = true;
    }

    /// Opened from outside Settings: Back on a page behind a row returns there.
    pub(super) fn alone(mut self) -> Self {
        self.alone = true;
        let panel = self.panel.as_ref().map(|panel| panel.page.relayout_screen());
        self.for_panel = panel == Some(SettingsScreen::CatalogKind(None));
        self
    }

    /// For first-time setup: only the page and Back.
    pub(super) fn only_back(mut self, t: &Theme) -> Self {
        (self.alone, self.only_back) = (true, true);
        self.place(t);
        self
    }

    /// Search for `query`, opened on `tab`.
    pub(super) fn searching(
        t: &Theme,
        screen: Rect,
        env: Env,
        tab: PageId,
        query: &str,
        panel: Option<PageId>,
    ) -> Self {
        let search = Search::new(t, screen, &env, query);
        let mut this = Self::with_view(t, screen, env, tab, View::Search(Box::new(search)));
        if let Some(panel) = panel {
            this.show_panel(panel, t);
        }
        this
    }

    fn with_view(t: &Theme, screen: Rect, env: Env, tab: PageId, view: View) -> Self {
        let mut this = Self {
            env,
            screen,
            status: StatusBar::default(),
            clock_due: None,
            header: PageHeader::new("").without_jump(),
            find: Press::default(),
            nav: BottomBar::new(Vec::new(), None),
            close_first: false,
            tab,
            view,
            under: Vec::new(),
            alone: false,
            for_panel: false,
            only_back: false,
            goal: None,
            waiting: None,
            list: RowList::default(),
            page_button: Press::default(),
            typed: false,
            finding: None,
            panel: None,
            key: None,
            stale: true,
            reveal: None,
            kept_top: None,
            page_changed: false,
        };
        this.place(t);
        this
    }

    /// The page shown; None in Search.
    fn page_id(&self) -> Option<PageId> {
        match &self.view {
            View::Page(page) => Some(page.id()),
            View::Search(_) => None,
        }
    }

    fn fills(&self) -> Option<Fill> {
        match &self.view {
            View::Page(page) => page.fill(),
            View::Search(_) => None,
        }
    }

    /// One of the five pages shows, with nothing deeper, and not as something
    /// Search found.
    fn at_tab(&self) -> bool {
        self.page_id() == Some(self.tab) && !self.was_found()
    }

    /// The page shown was opened from the results of Search.
    fn was_found(&self) -> bool {
        matches!(self.under.last(), Some(Under { view: View::Search(_), .. }))
    }

    /// The field that finds something: Search's, or the page's.
    fn finder(&self) -> Option<&Finder> {
        match &self.view {
            View::Page(page) => page.finder(),
            View::Search(search) => Some(&search.finder),
        }
    }

    fn finder_mut(&mut self) -> Option<&mut Finder> {
        match &mut self.view {
            View::Page(page) => page.finder_mut(),
            View::Search(search) => Some(&mut search.finder),
        }
    }

    fn typing(&self) -> bool {
        self.finder().is_some_and(Finder::is_typing)
    }

    /// The field a value of a page is typed in: of the panel's, of the page
    /// shown, or of one whose row a search found.
    fn field(&self) -> Option<&Typing> {
        self.each_page().find_map(|page| page.typing())
    }

    fn field_mut(&mut self) -> Option<&mut Typing> {
        self.pages().find_map(|page| page.typing_mut())
    }

    /// The page's own button, where 🔍 is on the five pages.
    fn page_icon(&self) -> Option<Icon> {
        match &self.view {
            View::Page(page) => page.page_button(),
            View::Search(_) => None,
        }
    }

    /// Where 🔍 takes touches.
    fn find_rect(&self, t: &Theme) -> Rect {
        let right = self.screen.right() - t.sizes.margin_page;
        Rect::new(right - t.target, self.screen.y + t.sizes.title_y, t.target, t.target)
    }

    /// Places everything for what shows now.
    fn place(&mut self, t: &Theme) {
        let l10n = self.env.store.l10n();
        self.status.place(self.screen, t);
        self.header.title = self.title();
        self.header.place(self.screen, t);
        if self.at_tab() || self.page_icon().is_some() {
            self.header.leave_right(t.target + t.sizes.gap);
        }
        let button = |icon, label: &str| NavButton::new(icon, vec![label.to_owned()]);
        let mut buttons: Vec<_> = PageId::TABS.iter().map(|tab| button(tab.tab_icon(), &tab.title(l10n))).collect();
        let close = if self.at_tab() {
            button(Icon::Close, &l10n.t("common-close"))
        } else {
            button(Icon::ArrowLeft, &l10n.t("book-page-back"))
        };
        self.close_first = self.left_handed();
        if self.only_back {
            buttons.clear();
        }
        buttons.insert(if self.close_first { 0 } else { buttons.len() }, close);
        let at = PageId::TABS.iter().position(|&tab| tab == self.tab).filter(|_| !self.only_back);
        self.nav = BottomBar::new(buttons, at.map(|i| i + usize::from(self.close_first)));
        self.finding = self.finder().map(Finder::is_typing);
        self.nav.place(self.screen, self.finding == Some(false), t);
        let mut bottom = self.nav.rect().y;
        let (screen, strip) = (self.screen, self.nav.strip().unwrap_or_default());
        if let Some(keys) = self.finder_mut().and_then(|finder| finder.place(screen, strip, t)) {
            bottom = keys;
        }
        self.typed = false;
        if let Some(typing) = self.field_mut() {
            typing.place(screen, t);
            bottom = typing.rect().y;
            self.typed = true;
        }
        let top = self.screen.y + t.sizes.content_y;
        let row = self.screen.inset_xy(t.sizes.margin_page, 0);
        let columns = match (list_columns(self.screen, row.w, t), &self.view) {
            (1, _) => Columns::One,
            (_, View::Page(_)) => Columns::AsNeeded,
            (_, View::Search(_)) => Columns::Two,
        };
        self.list.place(Rect::new(row.x, top, row.w, bottom - top), columns);
        let (between, below) = (self.panel_area(), self.fill_area(t));
        if let View::Page(page) = &mut self.view
            && let Some(fill) = page.fill()
        {
            page.place_fill(self.screen, if fill == Fill::All { between } else { below }, t);
        }
        self.stale = true;
    }

    fn title(&self) -> String {
        let l10n = self.env.store.l10n();
        match &self.view {
            View::Page(page) => page.heading(l10n),
            View::Search(_) => l10n.t("settings-search-placeholder"),
        }
        .into_owned()
    }

    fn left_handed(&self) -> bool {
        self.env.store.settings().hand() == Hand::Left
    }

    /// Where a panel stands: between the bars.
    pub(super) fn panel_area(&self) -> Rect {
        let top = self.status.rect().bottom();
        Rect { y: top, h: self.nav.rect().y - top, ..self.screen }
    }

    /// What a page that fills the frame has below its title.
    pub(super) fn fill_area(&self, t: &Theme) -> Rect {
        let (between, top) = (self.panel_area(), self.screen.y + t.sizes.content_y);
        Rect { y: top, h: between.bottom() - top, ..between }
    }

    /// Builds and places again what may have changed since the last frame.
    fn lay_out(&mut self, text: &mut TextRenderer, t: &Theme) {
        if self.typed != self.field().is_some() || self.finding != self.finder().map(Finder::is_typing) {
            self.place(t);
        }
        let key = self.key(text.ui_font_changes());
        if self.key != Some(key) {
            let font_changed = self.key.is_none_or(|old| old.font != key.font);
            // The first draw has what `new` found.
            if self.key.is_some()
                && let View::Search(search) = &mut self.view
            {
                search.reindex(t, self.screen, &self.env);
            }
            if font_changed {
                self.list = RowList::default();
            }
            if font_changed || self.close_first != self.left_handed() {
                self.place(t);
            }
            self.key = Some(key);
            self.stale = true;
        }
        if std::mem::take(&mut self.stale) {
            let page = self.list.page;
            self.sync_rows(t);
            self.list.page = page;
            // A page can be renamed on itself.
            self.header.title = self.title();
            if let Some(panel) = &mut self.panel {
                panel.stale = true;
            }
        }
        match &self.view {
            View::Page(page) => self.list.lay_out(text, t, &|id, w, text| page.custom_height(id, w, t, text)),
            View::Search(_) => self.list.lay_out(text, t, &|_, _, _| 0),
        }
        let revealed = match self.reveal {
            Some(Reveal::Opens(id)) => self.list.reveal(|row| row.opens == Some(id)),
            Some(Reveal::Row(id)) => self.list.reveal(|row| row.id == Some(id)),
            Some(Reveal::Top(top)) => self.list.reveal(|row| top.is(row)),
            None => true,
        };
        if let Some(Reveal::Top(top)) = self.reveal.filter(|_| revealed) {
            self.kept_top = Some((self.list.page, top));
        }
        // A list that is still being read can have it yet.
        if revealed || !matches!(&self.view, View::Page(page) if page.busy()) {
            self.reveal = None;
        }
        (self.header.page, self.header.pages) = match &mut self.view {
            View::Page(page) if page.fill().is_some() => {
                page.lay_out_fill(text);
                page.parts()
            }
            // The part of the list left over the keys is not for turning.
            _ if self.typed => (0, 1),
            _ => (self.list.page, self.list.pages()),
        };
        let (needs, room) = self.header.title_fit(t, text);
        if needs > room
            && let View::Page(page) = &self.view
            && let Some(short) = page.short_heading(self.env.store.l10n())
        {
            self.header.title = short.into_owned();
        }
        let area = self.panel_area();
        if let Some(panel) = self.panel.as_mut().filter(|panel| panel.stale) {
            let side = Side::of_hand(self.env.store.settings().hand());
            panel.lay_out(side, area, text, t, self.env.store.l10n());
        }
    }

    /// Goes to page `at` of the frame, with its rows from the top and nothing
    /// under it.
    fn show(&mut self, at: &SettingsScreen, cx: &mut EventCx) {
        if let Some(page) = at.frame_page(cx.theme, self.screen, &self.env, true) {
            self.show_page(page, cx);
        }
    }

    fn show_page(&mut self, page: Box<dyn Page>, cx: &mut EventCx) {
        self.leave_page(cx);
        (self.alone, self.for_panel) = (false, false);
        self.under.drain(..).rev().for_each(|mut under| under.view.leave(cx));
        self.tab = page.id().tab();
        self.view = View::Page(page);
        self.start_over(cx.theme);
    }

    /// Goes to `at` for something above Settings (a quick settings tile), or to
    /// the page of the white tab: as its row or its tab would. Back on a page
    /// behind a row still leaves Settings if it did so before. False where
    /// there are no other settings to go to.
    ///
    /// It asks no page whether it holds the reader (`Page::holds`): none that
    /// does lets quick settings open.
    fn go_from_outside(&mut self, at: Option<&SettingsScreen>, cx: &mut EventCx) -> bool {
        if self.only_back {
            return false;
        }
        let tab = SettingsScreen::Page(self.tab);
        let at = at.unwrap_or(&tab);
        let shown = |view: &View| match view {
            View::Page(page) => Some(page.relayout_screen()),
            View::Search(_) => None,
        };
        cx.redraw();
        if self.panel.as_ref().is_some_and(|panel| panel.page.relayout_screen() == *at) {
            return true;
        }
        if shown(&self.view).as_ref() == Some(at) {
            self.close_panel(cx);
            return true;
        }
        let Some(page) = at.frame_page(cx.theme, self.screen, &self.env, true) else { return false };
        (self.goal, self.waiting) = (None, None);
        self.for_panel = false;
        let alone = self.alone && !self.at_tab();
        if at.is_panel() {
            let under = page.up().unwrap_or(SettingsScreen::Page(PageId::Reading));
            self.close_panel(cx);
            if shown(&self.view).as_ref() != Some(&under) {
                self.show(&under, cx);
            }
            self.put_panel(at, page);
        } else {
            self.show_page(page, cx);
        }
        self.alone = alone && !self.at_tab();
        true
    }

    /// Goes one step deeper, to `page`; the one shown stays under it, or
    /// Search with its results.
    fn go_deeper(&mut self, page: Box<dyn Page>, cx: &mut EventCx) {
        self.close_panel(cx);
        let (tab, shown) = (self.tab, self.list.page);
        let top = match &self.view {
            View::Page(_) => None,
            View::Search(_) => {
                let top = self.top_row();
                self.put_keyboard_away(cx.theme);
                self.tab = page.id().tab();
                top
            }
        };
        let mut view = std::mem::replace(&mut self.view, View::Page(page));
        match &mut view {
            // A failed save has said so in a toast.
            View::Page(page) => drop(page.flush(Some(cx))),
            // Back finds the switches again as they are then.
            View::Search(_) => view.leave(cx),
        }
        if !std::mem::take(&mut self.for_panel) {
            self.under.push(Under { view, tab, shown, top });
        }
        self.start_over(cx.theme);
    }

    fn start_over(&mut self, t: &Theme) {
        self.page_changed = true;
        self.list = RowList::default();
        self.kept_top = None;
        (self.header.page, self.header.pages) = (0, 1);
        self.find = Press::default();
        self.place(t);
    }

    /// Saves what the pages still hold, before they go.
    fn leave_page(&mut self, cx: &mut EventCx) {
        self.close_panel(cx);
        self.view.leave(cx);
    }

    fn close_panel(&mut self, cx: &mut EventCx) {
        if let Some(mut panel) = self.panel.take() {
            leave(&mut panel.page, cx);
            self.stale = true;
        }
    }

    fn show_panel(&mut self, id: PageId, t: &Theme) {
        let at = SettingsScreen::Page(id);
        let shared = match &mut self.view {
            View::Page(page) => page.panel_at(&at),
            View::Search(_) => None,
        };
        self.panel = shared.or_else(|| at.frame_page(t, self.screen, &self.env, true)).map(PanelView::new);
    }

    /// Opens `id`, from a row: a panel over it, or a page.
    fn go(&mut self, id: PageId, cx: &mut EventCx) {
        match id.shape() {
            Shape::Panel => {
                self.put_keyboard_away(cx.theme);
                self.show_panel(id, cx.theme);
                self.stale = true;
            }
            Shape::Tab if self.page_id().is_some() => self.show(&SettingsScreen::Page(id), cx),
            Shape::Tab | Shape::Deeper => {
                self.go_deeper(id.frame_page(cx.theme, self.screen, &self.env, true), cx);
            }
        }
    }

    fn put_keyboard_away(&mut self, t: &Theme) {
        let Some(finder) = self.finder_mut() else { return };
        if finder.put_away() {
            self.find();
        }
        self.close_empty_finder();
        self.place(t);
    }

    /// Finds what was typed.
    fn find(&mut self) {
        match &mut self.view {
            View::Page(page) => page.on_find(),
            View::Search(search) => search.find(),
        }
    }

    /// A page's finder with nothing in it and no keyboard is of no use.
    fn close_empty_finder(&mut self) {
        if let View::Page(page) = &mut self.view
            && page.finder().is_some_and(|finder| !finder.is_typing() && finder.value().is_empty())
        {
            page.stop_finding();
        }
    }

    /// Goes back to page `at`, or a step deeper to it.
    fn go_to_page(&mut self, at: &SettingsScreen, row: Option<RowId>, cx: &mut EventCx) {
        self.close_panel(cx);
        let before = match (self.under.last().and_then(|under| under.view.page()), &self.view) {
            (Some(page), _) => Some(page.relayout_screen()),
            (None, View::Page(page)) if !self.alone => page.up(),
            _ => None,
        };
        if before.as_ref() == Some(at) && self.was_found() {
            // In its place, so that Back still returns to the results.
            if let Some(page) = at.frame_page(cx.theme, self.screen, &self.env, true) {
                self.leave_page(cx);
                self.view = View::Page(page);
                self.start_over(cx.theme);
            }
        } else if before.as_ref() == Some(at) {
            self.back(cx);
        } else if let Some(page) = at.frame_page(cx.theme, self.screen, &self.env, true) {
            self.go_deeper(page, cx);
        }
        self.reveal = row.map(Reveal::Row);
    }

    /// Does what the pages asked for in the last call into them.
    fn follow(&mut self, cx: &mut EventCx) {
        let asked = self.panel.as_mut().and_then(|panel| panel.page.next());
        match asked {
            Some(Next::Back | Next::Leave) => {
                self.close_panel(cx);
                // What it asked a worker for shows before the worker's news.
                if let View::Page(page) = &mut self.view {
                    page.on_background(cx);
                }
            }
            Some(Next::Page(page)) => self.go_deeper(page, cx),
            Some(Next::To(page, row)) => self.go_to_page(&page, row, cx),
            Some(Next::Show(row)) => self.reveal = Some(Reveal::Row(row)),
            Some(Next::Panel(page)) => {
                self.close_panel(cx);
                self.panel = Some(PanelView::new(page));
            }
            None => {
                let asked = match &mut self.view {
                    View::Page(page) => page.next(),
                    View::Search(search) => search.live.iter_mut().find_map(|page| page.next()),
                };
                match asked {
                    None => return,
                    Some(Next::Page(page)) => self.go_deeper(page, cx),
                    Some(Next::To(page, row)) => self.go_to_page(&page, row, cx),
                    Some(Next::Show(row)) => self.reveal = Some(Reveal::Row(row)),
                    Some(Next::Panel(page)) => {
                        self.put_keyboard_away(cx.theme);
                        self.panel = Some(PanelView::new(page));
                    }
                    Some(Next::Back) => self.goal = Some(Goal::Back),
                    Some(Next::Leave) => self.goal = Some(self.goal.unwrap_or(Goal::Back)),
                }
            }
        }
        self.stale = true;
        cx.redraw();
    }

    /// The reader goes to `goal`, unless the page holds them.
    fn leave_for(&mut self, goal: Goal, cx: &mut EventCx) -> Action {
        cx.redraw();
        self.goal = None;
        if let View::Page(page) = &mut self.view
            && page.holds(cx)
        {
            self.stale = true;
            // Kept until the page says `Next::Leave`.
            self.waiting = Some(goal);
            return Action::None;
        }
        self.go_to(goal, cx)
    }

    /// Settings opens on `tab` again: only for one the reader tapped, or
    /// swiped to.
    fn remember_tab(&self, tab: PageId) {
        if let Some(i) = PageId::TABS.iter().position(|&id| id == tab) {
            self.env.store.set_settings_tab(i);
        }
    }

    fn go_to(&mut self, goal: Goal, cx: &mut EventCx) -> Action {
        self.goal = None;
        self.waiting = None;
        match goal {
            Goal::Back => self.back(cx),
            Goal::Tab(tab) => {
                self.show(&SettingsScreen::Page(tab), cx);
                self.remember_tab(tab);
                Action::None
            }
        }
    }

    /// Ends a call into the pages: what they asked for, and where they let
    /// the reader go now.
    fn settle(&mut self, action: Action, cx: &mut EventCx) -> Action {
        self.follow(cx);
        match self.goal.take() {
            Some(goal) if matches!(action, Action::None) => self.go_to(self.waiting.unwrap_or(goal), cx),
            _ => action,
        }
    }

    /// A row was tapped, switched or moved.
    fn on_row(&mut self, event: ListEvent, cx: &mut EventCx) -> Action {
        let (row, event): (RowItem, _) = match event {
            ListEvent::Tap(row) => (row, RowEvent::Tap),
            ListEvent::Switch(row) => {
                let on = row.switch == Some(true);
                (row, RowEvent::Switch(!on))
            }
            ListEvent::Move(row, to) => (row, RowEvent::Move(to)),
        };
        self.stale = true;
        cx.redraw();
        if let Some(id) = row.opens {
            self.go(id, cx);
            return Action::None;
        }
        let Some(id) = row.id else { return Action::None };
        // What a search finds behind a row is done there, in sight.
        if matches!(self.view, View::Search(_)) && event == RowEvent::Tap && row.page.shape() == Shape::Deeper {
            self.go(row.page, cx);
            self.reveal = Some(Reveal::Row(id));
            return Action::None;
        }
        match &mut self.view {
            View::Page(page) => page.on_row(id, event, cx),
            View::Search(search) => search.live_page(row.page, cx.theme, self.screen, &self.env).on_row(id, event, cx),
        }
    }

    /// The pages with a say now: the panel's, and those under it.
    fn pages(&mut self) -> impl Iterator<Item = &mut Box<dyn Page>> {
        let (page, live) = match &mut self.view {
            View::Page(page) => (Some(page), None),
            View::Search(search) => (None, Some(search.live.iter_mut())),
        };
        self.panel.as_mut().map(|panel| &mut panel.page).into_iter().chain(page).chain(live.into_iter().flatten())
    }

    /// Those, and the pages under the one shown.
    fn all_pages(&mut self) -> impl Iterator<Item = &mut Box<dyn Page>> {
        let (page, live) = match &mut self.view {
            View::Page(page) => (Some(page), None),
            View::Search(search) => (None, Some(search.live.iter_mut())),
        };
        let panel = self.panel.as_mut().map(|panel| &mut panel.page).into_iter();
        let under = self.under.iter_mut().rev().filter_map(|under| under.view.page_mut());
        panel.chain(page).chain(live.into_iter().flatten()).chain(under)
    }

    fn each_page(&self) -> impl Iterator<Item = &dyn Page> {
        let (page, live) = match &self.view {
            View::Page(page) => (Some(page), None),
            View::Search(search) => (None, Some(search.live.iter())),
        };
        let panel = self.panel.as_ref().map(|panel| &panel.page);
        panel.into_iter().chain(page).chain(live.into_iter().flatten()).map(|page| page.as_ref())
    }

    /// Whether a dialog covers the page; the panel hands its own its touches.
    fn dialog(&mut self) -> Option<&mut Box<dyn Page>> {
        if self.panel.is_some() {
            return None;
        }
        self.pages().find(|page| page.has_overlay())
    }

    /// Builds the rows again. Whether they changed.
    fn sync_rows(&mut self, t: &Theme) -> bool {
        let rows = match &mut self.view {
            View::Page(page) => items(page.id(), &page.sections()),
            View::Search(search) => search.items(t, self.screen, &self.env),
        };
        self.list.set(rows)
    }

    /// The results of another query, from the top. They take the place of the
    /// old ones at once, so that a touch before the next draw reaches neither.
    fn new_results(&mut self, t: &Theme) {
        self.list.page = 0;
        self.kept_top = None;
        self.sync_rows(t);
    }

    /// The row the list shows first, for the turned screen; None for a list
    /// from its first row.
    fn top_row(&self) -> Option<TopRow> {
        match (self.reveal, self.kept_top) {
            _ if self.fills().is_some() => None,
            // It wasn't drawn since the last turn.
            (Some(Reveal::Top(top)), _) => Some(top),
            (_, Some((page, top))) if page == self.list.page => Some(top),
            _ if self.list.page > 0 => self.list.top_row(),
            _ => None,
        }
    }

    fn turn(&mut self, page: Option<usize>, cx: &mut EventCx) {
        if let Some(page) = page {
            self.page_changed |= self.list.page != page;
            self.reveal = None;
            self.list.page = page;
            cx.redraw();
        }
    }

    /// The tab beside the white one, for a swipe with no page left to turn.
    /// None if there is none.
    fn swipe_tab(&mut self, dir: Direction, cx: &mut EventCx) -> Option<Action> {
        // How many pages a tab has is known once it is drawn.
        if !self.list.is_laid_out() {
            return None;
        }
        let back = dir == Direction::Right;
        let at = PageId::TABS.iter().position(|&tab| tab == self.tab);
        let beside = at.and_then(|at| if back { at.checked_sub(1) } else { Some(at + 1) });
        let &tab = PageId::TABS.get(beside?)?;
        let action = self.leave_for(Goal::Tab(tab), cx);
        if back && self.tab == tab {
            // The layout takes the last there is.
            self.list.page = usize::MAX;
        }
        Some(action)
    }

    /// Another part of what fills the frame.
    fn turn_part(&mut self, part: Option<usize>, cx: &mut EventCx) {
        if let (Some(part), View::Page(page)) = (part, &mut self.view) {
            page.show_part(part, cx);
            self.page_changed = true;
            cx.redraw();
        }
    }

    /// Back, or Close on one of the five pages.
    fn back(&mut self, cx: &mut EventCx) -> Action {
        if let Some(Under { view, tab, shown, top }) = self.under.pop() {
            self.leave_page(cx);
            (self.view, self.tab) = (view, tab);
            self.start_over(cx.theme);
            self.list.page = shown;
            self.reveal = top.map(Reveal::Top);
            match &mut self.view {
                View::Page(page) => page.on_return(cx),
                View::Search(search) => search.reindex(cx.theme, self.screen, &self.env),
            }
            return Action::None;
        }
        let up = match &self.view {
            View::Page(page) => page.up().filter(|_| !self.alone),
            View::Search(_) => Some(SettingsScreen::Page(self.tab)),
        };
        match up {
            Some(up) => {
                self.show(&up, cx);
                Action::None
            }
            None => {
                self.leave_page(cx);
                Action::Pop
            }
        }
    }

    fn open_search(&mut self, cx: &mut EventCx) {
        self.leave_page(cx);
        self.alone = false;
        self.view = View::Search(Box::new(Search::new(cx.theme, self.screen, &self.env, "")));
        self.start_over(cx.theme);
    }

    /// The page's finder goes; its rows are all there again, from the top.
    fn stop_finding(&mut self, cx: &mut EventCx) {
        if let View::Page(page) = &mut self.view {
            page.stop_finding();
            self.new_results(cx.theme);
            self.place(cx.theme);
            cx.redraw();
        }
    }

    /// Words typed in the search field.
    fn edit(&mut self, input: &TextInput, cx: &mut EventCx) {
        let Some(finder) = self.finder_mut() else { return };
        if finder.edit(input, cx.now) {
            self.find();
            self.new_results(cx.theme);
        }
        self.close_empty_finder();
        self.stale = true;
        if self.finding != self.finder().map(Finder::is_typing) {
            self.place(cx.theme);
        }
        cx.redraw();
    }

    /// The part of a touch that is the open keyboard's or the field's. None
    /// leaves the touch to the page.
    fn typing_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Action> {
        let t = cx.theme;
        let finder = self.finder_mut()?;
        match finder.on_gesture(g, t)? {
            FinderEvent::Type => {
                finder.type_on();
                self.place(t);
                cx.redraw();
            }
            FinderEvent::Taken { input, moved } => {
                if moved {
                    self.place(t);
                    cx.redraw();
                }
                if let Some(input) = input {
                    self.edit(&input, cx);
                }
            }
            FinderEvent::Cross if finder.value().is_empty() => self.stop_finding(cx),
            FinderEvent::Cross => self.edit(&TextInput::Clear, cx),
        }
        Some(Action::None)
    }

    /// What came of a touch, or a key, while a value of the page is typed.
    fn typed(&mut self, event: TypingEvent, cx: &mut EventCx) {
        let Some(page) = self.pages().find(|page| page.typing().is_some()) else { return };
        match event {
            TypingEvent::None => return,
            TypingEvent::Changed => {}
            TypingEvent::Moved => self.place(cx.theme),
            TypingEvent::Save => {
                page.on_typed(cx);
                // Another field can have taken its place.
                self.place(cx.theme);
            }
            TypingEvent::Away => page.stop_typing(),
        }
        self.stale = true;
        cx.redraw();
    }

    /// A touch that a page filling the frame, or its parts among the rows,
    /// may take.
    fn page_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let customs = self.list.customs();
        let View::Page(page) = &mut self.view else { return Action::None };
        let mut asked = Action::None;
        if page.fill().is_some() {
            return page.fill_gesture(g, cx);
        }
        let before = page.custom_pressed();
        for (id, rect) in customs {
            match page.custom_gesture(id, rect, g, cx) {
                Action::None => {}
                action => asked = action,
            }
        }
        if page.custom_pressed() != before || !matches!(asked, Action::None) {
            self.stale = true;
            cx.redraw();
        }
        asked
    }

    fn gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        if let Some(typing) = self.field_mut() {
            let event = typing.on_gesture(&g, cx.theme);
            self.typed(event, cx);
            return Action::None;
        }
        if let Some(panel) = &mut self.panel {
            let event = panel.on_gesture(&g, cx);
            return match event {
                PanelEvent::None => Action::None,
                PanelEvent::Pressed => {
                    cx.redraw();
                    Action::None
                }
                PanelEvent::Close => {
                    self.close_panel(cx);
                    cx.redraw();
                    if self.for_panel { self.back(cx) } else { Action::None }
                }
                PanelEvent::Did(action) => {
                    self.stale = true;
                    cx.redraw();
                    action
                }
            };
        }
        let asked = self.dialog().map(|page| page.overlay_gesture(&g, cx));
        if let Some(action) = asked {
            self.stale = true;
            cx.redraw();
            return action;
        }
        if matches!(&self.view, View::Page(page) if page.covers_bar()) {
            return self.page_gesture(&g, cx);
        }
        if self.list.is_dragging() {
            return self.list.on_gesture(&g, cx.theme).map_or(Action::None, |event| self.on_row(event, cx));
        }
        let was_typing = self.typing();
        if let Some(action) = self.typing_gesture(&g, cx) {
            return action;
        }
        if !was_typing && let Some(i) = self.nav.on_gesture(&g) {
            cx.redraw();
            let tab = i.checked_sub(usize::from(self.close_first));
            return match tab.and_then(|i| PageId::TABS.get(i)) {
                // The white tab: its page again, from one step deeper.
                Some(&tab) if tab == self.tab && self.at_tab() => {
                    self.remember_tab(tab);
                    Action::None
                }
                Some(&tab) if !self.only_back => self.leave_for(Goal::Tab(tab), cx),
                _ if self.page_id().is_some() && self.finder().is_some() => {
                    self.stop_finding(cx);
                    Action::None
                }
                _ => self.leave_for(Goal::Back, cx),
            };
        }
        if self.at_tab() {
            let area = self.find_rect(cx.theme);
            if matches!(self.find.on_gesture(&g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                self.open_search(cx);
                cx.redraw();
                return Action::None;
            }
        }
        if self.page_icon().is_some() {
            let area = self.find_rect(cx.theme);
            if matches!(self.page_button.on_gesture(&g, area), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                if let View::Page(page) = &mut self.view {
                    page.on_page_button(cx);
                }
                // It can have opened a field.
                if self.finding.is_some() != self.finder().is_some() {
                    self.list.page = 0;
                    self.place(cx.theme);
                }
                self.stale = true;
                cx.redraw();
                return Action::None;
            }
        }
        if self.fills().is_some() {
            if self.header.pages > 1 {
                if let Some(HeaderEvent::Changed(part)) = self.header.on_gesture(&g, cx.theme) {
                    self.turn_part(Some(part), cx);
                    return Action::None;
                }
                if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = g {
                    let part = self.header.on_swipe(dir);
                    self.turn_part(part, cx);
                }
            }
            return self.page_gesture(&g, cx);
        }
        if let Some(HeaderEvent::Changed(page)) = self.header.on_gesture(&g, cx.theme) {
            self.turn(Some(page), cx);
            return Action::None;
        }
        if let Gesture::Swipe { dir: dir @ (Direction::Left | Direction::Right), .. } = g {
            match self.header.on_swipe(dir) {
                None if self.at_tab() && !self.only_back => {
                    if let Some(action) = self.swipe_tab(dir, cx) {
                        return action;
                    }
                    // At either end the row under the finger still lets go.
                }
                page => self.turn(page, cx),
            }
        }
        match self.page_gesture(&g, cx) {
            Action::None => {}
            asked => return asked,
        }
        match self.list.on_gesture(&g, cx.theme) {
            Some(event) => self.on_row(event, cx),
            // A tap on nothing puts the keyboard away.
            None if was_typing && matches!(g, Gesture::Tap(_)) => {
                self.edit(&TextInput::Dismiss, cx);
                Action::None
            }
            None => Action::None,
        }
    }

    /// What a touch can change without a page noticing.
    fn visual_state(&self) -> impl PartialEq + use<> {
        let search = self.finder().map(Finder::visual_state);
        let buttons = (self.find.is_down(), self.page_button.is_down());
        let typing = self.field().map(Typing::visual_state);
        (self.nav.pressed(), buttons, self.header.pressed(), self.list.pressed(), search, typing)
    }

    fn key(&self, font: u32) -> Key {
        let store = &self.env.store;
        Key {
            settings: store.settings_saves(),
            catalogs: store.catalog_saves(),
            updates: store.updates().revision(),
            font,
        }
    }

    /// The field that finds something, with how much it found, and what stands
    /// in place of the rows when that is nothing.
    fn draw_finder(&self, cx: &mut DrawCx, finder: &Finder) {
        let t = cx.theme;
        let (count, nothing) = match &self.view {
            View::Page(page) => page.found(cx.l10n),
            View::Search(search) => (
                cx.l10n.fmt("lookup-found-count", &[("count", search.results.len().into())]),
                search.finds_nothing().then(|| cx.l10n.t("settings-no-match")),
            ),
        };
        if let Some(nothing) = nothing {
            let row = self.screen.inset_xy(t.sizes.margin_page, 0);
            let top = self.screen.y + t.sizes.content_y + t.mm(NOTHING_TOP_MM);
            let line = Rect::new(row.x, top, row.w, t.text.row_title.line);
            cx.label(&nothing, t.text.row_title, INK, line, HAlign::Left);
        }
        finder.draw(cx, if finder.has_query() { &count } else { "" });
    }
}

/// Saves what `page` still holds: it goes.
fn leave(page: &mut Box<dyn Page>, cx: &mut EventCx) {
    // A failed save has said so in a toast.
    let _ = page.flush(Some(cx));
    page.on_leave();
}

impl Screen for SettingsFrame {
    fn name(&self) -> &'static str {
        match (&self.panel, &self.view) {
            (Some(panel), _) => panel.page.screen_name(),
            (None, View::Page(page)) => page.screen_name(),
            (None, View::Search(_)) => "Settings search",
        }
    }

    /// Not from under a row being dragged down, a key or a dialog, nor over a
    /// live connection, also of a page under the one shown. A panel makes room for it.
    fn allows_top_drawer(&self) -> bool {
        !self.list.is_dragging()
            && !self.typing()
            && self.field().is_none()
            && self.each_page().all(|page| !page.has_overlay() && page.allows_drawer())
            && self.under.iter().filter_map(|under| under.view.page()).all(|page| page.allows_drawer())
    }

    fn top_drawer_opened(&mut self, cx: &mut EventCx) {
        // Text and Layout are pages, but show as a panel over a book's page.
        // Nothing opens them from outside Settings, where Back would leave it.
        if self.panel.is_none() && self.fills() == Some(Fill::All) && !self.alone {
            self.back(cx);
            cx.redraw();
        } else if self.panel.is_some() {
            self.close_panel(cx);
            // Its page is all that shows now.
            self.for_panel = false;
            cx.redraw();
        }
    }

    fn relayout_state(&self, state: &mut RelayoutState) {
        // Setup comes back, without what was opened over it.
        if self.only_back {
            return;
        }
        let at = match &self.view {
            View::Page(page) => self.panel.as_ref().map_or(page, |panel| &panel.page).relayout_screen(),
            View::Search(search) => SettingsScreen::Search {
                query: search.finder.value().to_owned(),
                tab: self.tab,
                panel: self.panel.as_ref().map(|panel| panel.page.id()),
            },
        };
        let at = match self.top_row() {
            Some(row) => SettingsScreen::From { at: Box::new(at), row },
            None => at,
        };
        let at = match self.under.iter().rposition(|under| matches!(under.view, View::Search(_))) {
            Some(search) => SettingsScreen::Found {
                under: self.under[search..].iter().map(Under::relayout_screen).collect(),
                at: Box::new(at),
            },
            None => at,
        };
        let returns = self.alone && self.under.is_empty() && matches!(self.view, View::Page(_));
        state.settings.push(if returns { SettingsScreen::Alone(Box::new(at)) } else { at });
    }

    fn go_to_settings(&mut self, at: Option<&SettingsScreen>, cx: &mut EventCx) -> bool {
        self.go_from_outside(at, cx)
    }

    fn take_page_change(&mut self) -> bool {
        std::mem::take(&mut self.page_changed)
    }

    /// Not while typing, and not when a page would lose something, the ones
    /// under it too: a turn makes the pages again.
    fn can_auto_turn(&self) -> bool {
        !self.finder().is_some_and(|finder| finder.is_typing() || finder.deadline().is_some())
            && !self.list.is_dragging()
            && self.field().is_none()
            && self.panel.as_ref().is_none_or(PanelView::is_settled)
            && self.each_page().all(|page| !page.has_overlay() && !page.has_pending_work() && page.can_auto_turn())
            && self.under.iter().filter_map(|under| under.view.page()).all(|page| page.can_auto_turn())
    }

    fn draw(&mut self, cx: &mut DrawCx) {
        let t = cx.theme;
        self.lay_out(cx.text, t);

        self.status.time = nav::clock(&self.env.store);
        self.clock_due = Some(nav::next_minute(Instant::now()));
        let fills = self.fills();
        // It draws the whole screen, and the bars go over it.
        if let View::Page(page) = &mut self.view
            && fills == Some(Fill::All)
            && !page.covers_bar()
        {
            page.draw_fill(cx);
        }
        self.status.draw(cx);
        if fills != Some(Fill::All) {
            self.header.draw(cx);
        }
        if self.at_tab() {
            draw_page_button(cx, self.find_rect(t), Icon::Search, true);
        } else if let Some(icon) = self.page_icon() {
            draw_page_button(cx, self.find_rect(t), icon, true);
        }
        let mut covered = false;
        if fills.is_none() {
            self.list.draw(cx);
        }
        let customs = self.list.customs();
        if let View::Page(page) = &mut self.view {
            covered = page.covers_bar();
            if fills.is_none() {
                customs.into_iter().for_each(|(id, rect)| page.draw_custom(id, rect, cx));
            } else if !covered && fills == Some(Fill::BelowTitle) {
                page.draw_fill(cx);
            }
        }
        if let Some(typing) = self.field() {
            typing.draw(cx);
        } else if !self.typing() && !covered {
            self.nav.draw(cx);
        }
        // Its keyboard is over where the bar was.
        if covered && let View::Page(page) = &mut self.view {
            page.draw_fill(cx);
        }
        if let Some(finder) = self.finder().filter(|_| self.field().is_none()) {
            self.draw_finder(cx, finder);
        }
        if cx.bare {
            return;
        }
        if self.panel.is_some() && self.field().is_some() {
            return;
        }
        if let Some(panel) = &mut self.panel {
            panel.draw(cx);
        } else if let Some(page) = self.dialog() {
            cx.take_touches();
            page.draw_overlay(cx);
        }
    }

    fn on_key(&mut self, key: KeyAction, cx: &mut EventCx) -> Action {
        if self.pages().any(|page| page.has_overlay()) {
            // A question has no pages.
        } else if self.panel.is_none()
            && let View::Page(page) = &mut self.view
            && page.fill().is_some()
        {
            if self.header.pages > 1 {
                let part = self.header.on_key(key);
                self.turn_part(part, cx);
            } else {
                page.fill_key(key, cx);
            }
        } else if self.panel.is_none() && !self.typing() {
            let page = self.header.on_key(key);
            self.turn(page, cx);
        }
        self.settle(Action::None, cx)
    }

    fn on_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        let before = self.visual_state();
        let action = self.gesture(g, cx);
        let action = self.settle(action, cx);
        if self.visual_state() != before {
            cx.redraw();
        }
        action
    }

    fn on_text_input(&mut self, input: &TextInput, cx: &mut EventCx) -> bool {
        if let Some(typing) = self.field_mut() {
            let event = typing.on_text_input(input);
            self.typed(event, cx);
            self.follow(cx);
            return true;
        }
        if !self.typing() || self.panel.is_some() {
            return false;
        }
        self.edit(input, cx);
        true
    }

    /// Settings saved elsewhere (Wi-Fi transfer) and workers' news show at
    /// once.
    fn on_background(&mut self, cx: &mut EventCx) {
        self.all_pages().for_each(|page| page.on_background(cx));
        self.follow(cx);
        let saved = self.key.is_some_and(|old| old != self.key(old.font));
        if self.sync_rows(cx.theme) || saved {
            // The title may have changed with them.
            self.stale = true;
            cx.redraw();
        }
        if let Some(panel) = &mut self.panel {
            panel.stale = true;
        }
    }

    /// Back from a screen: it may have changed anything.
    fn on_return(&mut self, cx: &mut EventCx) {
        self.pages().for_each(|page| page.on_return(cx));
        self.follow(cx);
        if let View::Search(search) = &mut self.view {
            search.reindex(cx.theme, self.screen, &self.env);
        }
        self.stale = true;
        cx.redraw();
    }

    fn on_leave(&mut self) {
        self.all_pages().for_each(|page| page.on_leave());
    }

    fn deadline(&self) -> Option<Instant> {
        let search = self.finder().and_then(Finder::deadline);
        let pages = self.each_page().filter_map(|page| page.deadline());
        let panel = self.panel.as_ref().and_then(PanelView::deadline);
        pages.chain(panel).chain(search).chain(self.clock_due).min()
    }

    fn on_tick(&mut self, cx: &mut EventCx) -> Action {
        if self.clock_due.is_some_and(|at| cx.now >= at) {
            self.clock_due = None;
            cx.redraw();
        }
        if let Some(finder) = self.finder_mut()
            && finder.deadline().is_some_and(|at| cx.now >= at)
        {
            if finder.apply() {
                self.find();
                self.new_results(cx.theme);
            }
            self.stale = true;
            cx.redraw();
        }
        let mut asked = Action::None;
        let mut keep = |action| {
            if !matches!(action, Action::None) {
                asked = action;
            }
        };
        if let Some(panel) = &mut self.panel {
            keep(panel.on_tick(cx));
        }
        let live = match &mut self.view {
            View::Page(page) => std::slice::from_mut(page),
            View::Search(search) => &mut search.live[..],
        };
        for page in live {
            if page.deadline().is_some_and(|at| cx.now >= at) {
                self.stale = true;
                keep(page.on_tick(cx));
            }
        }
        self.settle(asked, cx)
    }

    fn on_sleep(&mut self) {
        self.stale = true;
        self.list.let_go();
        self.all_pages().for_each(|page| page.on_sleep());
        if let Some(panel) = &mut self.panel {
            panel.let_go();
        }
    }

    // Not `on_leave`: quitting answers nothing, so an update that is ready is
    // still told at the next start.
    fn on_quit(&mut self) -> anyhow::Result<()> {
        self.all_pages().try_for_each(|page| page.flush(None))
    }

    fn after_present(&mut self) {
        self.pages().for_each(|page| page.after_present());
    }

    fn on_wake(&mut self, now: Instant) {
        self.clock_due = Some(now);
        self.pages().for_each(|page| page.on_wake(now));
    }

    fn set_covered(&mut self, covered: bool) {
        self.pages().for_each(|page| page.set_covered(covered));
    }

    /// Also a page that goes without a touch (its set was deleted, its transfer
    /// ended): leaving it needs an action, which news and typed text can't give.
    fn has_pending_work(&self) -> bool {
        self.goal.is_some() || self.each_page().any(|page| page.has_pending_work())
    }

    fn run_pending_work(&mut self, cx: &mut EventCx) -> Action {
        self.stale = true;
        let action = match self.pages().find(|page| page.has_pending_work()) {
            Some(page) => page.run_pending_work(cx),
            None => Action::None,
        };
        self.settle(action, cx)
    }

    fn tap_pending(&self) -> bool {
        self.each_page().next().is_some_and(|page| page.tap_pending())
    }

    /// Scripted screenshots wait for the results, too.
    fn busy(&self) -> bool {
        let searching = self.finder().is_some_and(|finder| finder.deadline().is_some());
        searching || self.each_page().any(|page| page.busy())
    }

    fn exit_refused(&mut self) {
        self.stale = true;
        self.pages().for_each(|page| page.exit_refused());
    }
}

/// For tests of the pages in it.
#[cfg(test)]
impl SettingsFrame {
    pub(super) fn panel(&self) -> Option<&PanelView> {
        self.panel.as_ref()
    }

    pub(super) fn list(&self) -> &RowList {
        &self.list
    }

    pub(super) fn tab(&self) -> PageId {
        self.tab
    }

    /// The page that takes the touches: the panel's, or the one under it.
    /// None in Search.
    pub(super) fn top_page(&self) -> Option<&dyn Page> {
        match (&self.panel, &self.view) {
            (Some(panel), _) => Some(panel.page.as_ref()),
            (None, View::Page(page)) => Some(page.as_ref()),
            (None, View::Search(_)) => None,
        }
    }

    /// The rows of the page or panel that takes the touches.
    pub(super) fn row_ids(&self) -> Vec<super::model::RowId> {
        let sections = self.top_page().expect("a page").sections();
        sections.iter().flat_map(|s| s.rows.iter().map(|r| r.id)).collect()
    }

    /// The page under any panel, as the type it is.
    pub(super) fn page<P: Page>(&self) -> Option<&P> {
        let View::Page(page) = &self.view else { return None };
        (page.as_ref() as &dyn std::any::Any).downcast_ref()
    }

    pub(super) fn page_mut<P: Page>(&mut self) -> Option<&mut P> {
        self.stale = true;
        let View::Page(page) = &mut self.view else { return None };
        (page.as_mut() as &mut dyn std::any::Any).downcast_mut()
    }

    pub(super) fn shown_title(&self) -> &str {
        &self.header.title
    }

    /// The tab `i`, or Close after the last of them.
    pub(super) fn nav_button(&self, i: usize) -> Rect {
        self.nav.button_rect(if self.close_first { (i + 1) % (PageId::TABS.len() + 1) } else { i })
    }

    /// Back, or Close.
    pub(super) fn back_button(&self) -> Rect {
        self.nav_button(PageId::TABS.len())
    }

    /// The frame with `at` showing.
    pub(super) fn at(t: &Theme, screen: Rect, env: Env, at: impl Into<SettingsScreen>) -> Self {
        Self::new(t, screen, env, &at.into())
    }

    /// The frame with `page`, which a test made.
    pub(super) fn showing(t: &Theme, screen: Rect, env: Env, page: Box<dyn Page>) -> Self {
        let tab = page.id().tab();
        Self::with_view(t, screen, env, tab, View::Page(page))
    }

    /// All that takes a tap and has a fill, as it shows now, and the texts
    /// beside it.
    pub(super) fn tappable_fills(&mut self, name: &str, text: &mut TextRenderer, t: &Theme) -> crate::ui::fit::Fills {
        self.lay_out(text, t);
        let mut buttons = Vec::new();
        let mut texts = Vec::new();
        if let Some(finder) = self.finder().filter(|finder| finder.is_typing()) {
            buttons.push(finder.rect());
        } else {
            let count = if self.only_back { 1 } else { PageId::TABS.len() + 1 };
            buttons.extend((0..count).map(|i| self.nav.button_rect(i)));
            buttons.extend(self.finder().map(Finder::rect));
        }
        match &self.panel {
            Some(panel) => {
                buttons.extend(panel.tiles());
                texts.extend(panel.words());
            }
            None => {
                let arrows = if self.header.pages > 1 { self.header.arrow_rects(t) } else { Vec::new() };
                let beside_title = self.page_icon().map(|_| self.find_rect(t)).into_iter().chain(arrows);
                buttons.extend(beside_title.map(|area| crate::ui::widgets::page_header::page_button_fill(area, t)));
                texts.extend(self.list.rows_shown());
            }
        }
        crate::ui::fit::Fills { name: name.into(), buttons, texts }
    }

    pub(super) fn finder_shown(&self) -> Option<&Finder> {
        self.finder()
    }

    /// The next part of the list, or the first after the last.
    pub(super) fn turn_list(&mut self) {
        self.list.page = (self.list.page + 1) % self.list.pages();
    }

    pub(super) fn find_button(&self, t: &Theme) -> Rect {
        self.find_rect(t)
    }

    /// Where the row, or the panel's tile, `id` is.
    pub(super) fn control(&self, id: &str) -> Rect {
        let tile = self.panel.as_ref().and_then(|panel| panel.tile_named(id));
        let row = || self.list.rect_of(|row| row.id == Some(id));
        tile.or_else(row).unwrap_or_else(|| panic!("{id} isn't shown on {}", self.name()))
    }

    /// What doesn't fit, one line per broken rule.
    pub(super) fn fit_errors(&mut self, text: &mut TextRenderer, t: &Theme) -> Vec<String> {
        self.lay_out(text, t);
        let mut errors = self.list.fit_errors(text, t);
        let (needs, room) = self.header.title_fit(t, text);
        if needs > room {
            errors.push(format!("the title {:?} needs {needs} of {room}", self.header.title));
        }
        if let View::Page(page) = &self.view {
            errors.extend(page.fill_fit_errors(text, t));
        }
        if let Some(panel) = &self.panel {
            errors.extend(panel.fit_errors(text, t));
            let (rect, area) = (panel.rect(), self.panel_area());
            if !area.contains_rect(&rect) {
                errors.push(format!("the panel {rect:?} leaves {area:?}"));
            }
        }
        let room = self.nav.label_width(t);
        let l10n = self.env.store.l10n();
        let last = [l10n.t("common-close"), l10n.t("book-page-back")];
        for label in PageId::TABS.iter().map(|tab| tab.title(l10n)).chain(last) {
            let style = t.text.nav_label.style;
            let style = crate::ui::widgets::tile::stacked_style(text, &label, style, room, t.mm(0.7));
            let needs = text.width(&label, style);
            if needs > room as f32 {
                errors.push(format!("{label:?} needs {needs} of {room} in the bottom bar"));
            }
        }
        let (at, name) = (self.screen, self.name());
        errors.into_iter().map(|what| format!("[{}] {name} at {}x{}: {what}", l10n.code(), at.w, at.h)).collect()
    }
}
