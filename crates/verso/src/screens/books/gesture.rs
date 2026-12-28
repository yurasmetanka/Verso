//! Touches: `handle_gesture` (the body of `Screen::on_gesture`) routes them
//! to the open book, an overlay or the search keyboard; `normal_gesture`
//! handles Home, Library and Search and opens the settings screens.
use super::*;
use crate::ui::gesture::Direction;
use crate::ui::widgets::page_header::HeaderEvent;
use crate::ui::widgets::tile::Tile;

impl Books {
    /// What `normal_gesture` can change on Home, Library or Search without
    /// calling `cx.refresh` or returning a stack action. Each part's owner
    /// lists its own presses, next to the widgets it adds.
    fn normal_visual_state(&self) -> NormalVisual {
        let header = [
            &self.settings_action,
            &self.transfer_action,
            &self.catalogs_action,
            &self.search_action,
            &self.exit,
            &self.rescan_action,
            &self.sort_button,
        ];
        NormalVisual {
            header: header.map(IconButton::is_pressed),
            frame: self.frame.visual_state(),
            home: self.home_view.visual_state(),
            nav: self.nav.pressed(),
            scanning: self.scanning,
            overlay: self.overlay_open(),
            selection: self.selection.as_ref().map(Selection::visual_state),
            search: self.search.as_ref().map(SearchSession::visual_state),
            pager: self.pager.visual_state(),
            grid: self.grid.pressed(),
        }
    }

    /// Catalogs tapped, at `from`: one catalogue opens directly, several open
    /// the chooser naming each (its address where it has no name).
    fn open_catalogs(&mut self, from: Rect, cx: &mut EventCx) -> Action {
        self.sync_catalogs_action(cx);
        if !self.has_catalogs {
            return Action::None;
        }
        let catalogs = self.store.catalogs();
        match catalogs.len() {
            0 => Action::None,
            1 => {
                let only = catalogs.into_iter().next().unwrap();
                self.open_catalog(cx, only)
            }
            _ => {
                let t = cx.theme;
                let items = catalogs
                    .iter()
                    .map(|c| {
                        let label = if c.name.trim().is_empty() { c.url.clone() } else { c.name.clone() };
                        (None, label)
                    })
                    .collect();
                let area = Rect { y: self.screen.y + t.top_bar, h: self.screen.h - t.top_bar, ..self.screen };
                let anchor = Point::new(from.center().x, from.bottom());
                // 50 catalogues at touch-target rows: the chooser pages
                // rather than shrinking its rows below target.
                let per_page = ((area.h - 2 * t.margin - 2 * t.mm(1.0) - t.target) / t.row).max(1) as usize;
                let menu = PopupMenu::open(items, anchor, area, t).paged(per_page, t, t.row);
                self.overlay = Some(Overlay::Catalogs(catalogs, menu));
                Action::None
            }
        }
    }

    /// Pushes one catalogue's page, flushing pending navigation first as
    /// the other screens pushed from here do.
    fn open_catalog(&mut self, cx: &mut EventCx, catalog: crate::store::Catalog) -> Action {
        self.flush_navigation();
        Action::Push(Box::new(crate::screens::catalog::Catalog::new(
            cx.theme,
            self.screen,
            self.store.clone(),
            self.worker.waker(),
            catalog,
        )))
    }

    fn open_transfer(&mut self, cx: &mut EventCx) -> Action {
        self.flush_navigation();
        Action::Push(Box::new(crate::screens::transfer::TransferScreen::new(
            cx.theme,
            self.screen,
            self.store.clone(),
            self.worker.waker(),
        )))
    }

    fn open_library_folders(&mut self) -> Action {
        self.flush_navigation();
        Action::OpenSettings(Some(crate::screens::settings::PageId::Library))
    }

    /// The rows that get books, on Home and in an empty Library.
    fn way_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Action> {
        let mut tapped = None;
        for row in &mut self.home_view.ways {
            let on = row.way != Way::Folders || !Store::library_folders_overridden();
            if on && matches!(row.press.on_gesture(g, row.rect), Some(PressEvent::Tap | PressEvent::LongPressEnd)) {
                tapped = Some((row.way, row.rect));
            }
        }
        Some(match tapped? {
            (Way::Transfer, _) => self.open_transfer(cx),
            (Way::Folders, _) => self.open_library_folders(),
            (Way::Catalogs, rect) => self.open_catalogs(rect, cx),
        })
    }

    /// Home between its bars: a book, the notice, or a way to get books.
    fn home_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let view = &mut self.home_view;
        if let Some(rect) = view.notice
            && matches!(view.notice_press.on_gesture(g, rect), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        {
            if let Some(crash) = self.crash_notice.clone() {
                self.overlay = Some(Overlay::Crash(CrashSheet::new(cx.theme, self.screen, crash, cx.l10n)));
            } else if let Some((offer, file)) = &self.notice {
                let sheet = OfferSheet::new(cx.theme, self.screen, offer.clone(), file.clone(), cx.l10n);
                self.overlay = Some(Overlay::Offer(sheet));
            }
            return Action::None;
        }
        if let Some(action) = self.way_gesture(g, cx) {
            return action;
        }
        let view = &mut self.home_view;
        let lead = match view.lead_press.on_gesture(g, view.lead) {
            Some(PressEvent::Tap) => Some(false),
            Some(PressEvent::LongPress) => Some(true),
            _ => None,
        };
        let selected = if let Some(long) = lead {
            view.lead_id.clone().map(|id| (id, long))
        } else {
            let (i, long) = match self.grid.on_gesture(g) {
                Some(GridEvent::Tapped(i)) => (i, false),
                Some(GridEvent::LongPressed(i)) => (i, true),
                // Home has no parts.
                Some(GridEvent::HeadingHeld(_)) | None => return Action::None,
            };
            self.grid_book(i).map(|b| (b.id.clone(), long))
        };
        match selected {
            Some((id, true)) => self.open_menu(id, g.pos(), cx.theme),
            Some((id, false)) => self.open(id, cx),
            None => {}
        }
        Action::None
    }

    /// Asks the library worker for a scan; its end is told in a toast.
    fn rescan(&mut self) {
        // The completion toast waits for this rescan's pass, not one
        // that ends meanwhile.
        self.errors.clear();
        self.manual_rescan = Some(self.library.rescan());
        self.scanning = true;
        self.working = true;
        self.library_counts_scanning = true;
    }

    fn open_jump(&mut self, cx: &EventCx) {
        let place = (self.pager.page, self.pager.pages);
        // Search has no bottom bar for the panel to stand on.
        let area = if self.search.is_some() { self.screen } else { self.page_area(cx.theme) };
        let panel = JumpPanel::new(self.hand(), area, self.listing_letters(), place, cx.theme);
        self.overlay = Some(Overlay::Jump(panel));
    }

    /// Search's top bar, field, scope, sort button and pager.
    fn search_controls(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Action> {
        if self.selection.is_none() {
            if self.settings_action.on_gesture(g) {
                self.flush_navigation();
                return Some(Action::OpenSettings(None));
            }
            if self.has_catalogs && self.catalogs_action.on_gesture(g) {
                return Some(self.open_catalogs(self.catalogs_action.rect(), cx));
            }
            if self.transfer_action.on_gesture(g) {
                return Some(self.open_transfer(cx));
            }
            if self.search_action.on_gesture(g) {
                self.toggle_search(cx);
                self.apply_pending(cx);
                return Some(Action::None);
            }
        }
        let search = self.search.as_mut()?;
        if search.field.on_gesture(g) {
            search.keyboard.visible = true;
            search.field.focused = true;
            self.apply_pending(cx);
            return Some(Action::None);
        }
        let scope = if search.all.on_gesture(g) {
            Some(Scope::All)
        } else if search.current.on_gesture(g) {
            search.here.clone()
        } else {
            None
        };
        if let Some(scope) = scope {
            self.selection = None;
            search.scope = scope;
            search.debounce_at = None;
            search.folded = search::fold(search.field.value().trim());
            self.pager.page = 0;
            self.refresh(cx.theme);
            self.apply_pending(cx);
            return Some(Action::None);
        }
        if self.selection.is_none() {
            if self.exit.on_gesture(g) {
                return Some(Action::Pop);
            }
            if self.rescan_action.on_gesture(g) {
                self.rescan();
                return Some(Action::None);
            }
        }
        if self.show_sort() && self.sort_button.on_gesture(g) {
            self.open_sort_menu(cx.theme);
            return Some(Action::None);
        }
        let old_page = self.pager.page;
        if self.pager.on_gesture(g) == Some(PagerEvent::Jump) {
            self.open_jump(cx);
            return Some(Action::None);
        }
        if let Gesture::Swipe { dir, .. } = *g {
            self.pager.on_swipe(dir);
        }
        if old_page != self.pager.page {
            self.go_to_page(self.pager.page, cx);
        }
        None
    }

    /// Library around its grid: the title row, Back, the strip, the rows of
    /// an empty Library, and swipes.
    fn library_controls(&mut self, g: &Gesture, cx: &mut EventCx) -> Option<Action> {
        match self.frame.head.on_gesture(g, cx.theme) {
            Some(HeaderEvent::Title) => {
                self.open_browse_panel(self.hand(), cx.theme);
                return Some(Action::None);
            }
            Some(HeaderEvent::Changed(page)) => {
                self.go_to_page(page, cx);
                return Some(Action::None);
            }
            Some(HeaderEvent::Jump) => {
                self.open_jump(cx);
                return Some(Action::None);
            }
            // Library has a page count, not dates.
            Some(HeaderEvent::Step { .. }) | None => {}
        }
        if let Some(back) = &mut self.frame.back
            && matches!(back.on_gesture(g), Some(PressEvent::Tap | PressEvent::LongPressEnd))
        {
            self.up(cx);
            self.apply_pending(cx);
            return Some(Action::None);
        }
        if self.frame.book.is_some()
            && matches!(
                self.frame.press.on_gesture(g, self.frame.strip),
                Some(PressEvent::Tap | PressEvent::LongPressEnd)
            )
            && let Some(id) = self.frame.book.clone()
        {
            self.open(id, cx);
            return Some(Action::None);
        }
        if !self.finding_books()
            && let Some(action) = self.way_gesture(g, cx)
        {
            return Some(action);
        }
        if let Gesture::Swipe { dir, from, .. } = *g {
            if dir == Direction::Up && self.frame.head.menu {
                self.open_browse_panel(self.swipe_side(from), cx.theme);
                return Some(Action::None);
            }
            if let Some(page) = self.frame.head.on_swipe(dir) {
                self.go_to_page(page, cx);
            }
        }
        None
    }

    /// Back: from a folder to the one around it, from a group to its view.
    fn up(&mut self, cx: &mut EventCx) {
        if self.in_groups() {
            self.open_group(None, cx);
            return;
        }
        let folder = self.navigation.folder.as_ref().and_then(|p| self.collections.folders.get(p));
        self.navigate(folder.and_then(|f| f.parent.clone()), cx);
    }

    /// A tile of the browse panel. What only changes the view leaves the panel
    /// open over it.
    fn browse_chosen(&mut self, choice: BrowseChoice, cx: &mut EventCx) -> Action {
        let Some(Overlay::Browse(panel)) = &self.overlay else { return Action::None };
        let side = panel.side;
        match choice {
            BrowseChoice::By(browse) => self.set_browse(browse, cx),
            BrowseChoice::Sort(sort) => self.set_sort(sort, cx),
            BrowseChoice::View(view) => self.set_view(view, cx),
            BrowseChoice::NewFolder => {
                self.overlay = None;
                if let Some(parent) = self.new_folder_parent() {
                    self.start_name(NameOperation::Create(parent), cx.theme);
                }
                return Action::None;
            }
            BrowseChoice::Rescan => {
                self.overlay = None;
                self.rescan();
                return Action::None;
            }
            BrowseChoice::Catalogs => {
                let from = panel.tile(choice).map_or(panel.rect(), Tile::rect);
                self.overlay = None;
                return self.open_catalogs(from, cx);
            }
        }
        self.open_browse_panel(side, cx.theme);
        Action::None
    }

    fn normal_gesture(&mut self, g: &Gesture, cx: &mut EventCx) -> Action {
        let battery = if self.search.is_some() {
            self.battery_press.on_gesture(g, self.battery_rect) == Some(PressEvent::Tap)
        } else {
            self.status.on_gesture(g)
        };
        if battery && self.allows_top_drawer() {
            return Action::OpenTopDrawer;
        }
        if self.search.is_none()
            && let Some(i) = self.nav.on_gesture(g)
        {
            let place = crate::screens::nav::Place::ALL[i];
            if place == crate::screens::nav::Place::Library && self.nav.open == Some(i) {
                self.go_to_top(cx);
                self.apply_pending(cx);
                return Action::None;
            }
            return self.go_to(place, cx);
        }
        if self.is_home() {
            return self.home_gesture(g, cx);
        }
        if self.selection_controls(g, cx) {
            return Action::None;
        }
        if self.search.is_some() {
            if let Some(action) = self.search_controls(g, cx) {
                return action;
            }
        } else if let Some(action) = self.library_controls(g, cx) {
            return action;
        }
        let mut selected = None;
        if let Some(event) = self.grid.on_gesture(g) {
            let (i, long) = match event {
                GridEvent::Tapped(i) => (i, false),
                GridEvent::LongPressed(i) => (i, true),
                GridEvent::HeadingHeld(part) => {
                    if self.selection.is_none() {
                        self.open_series_menu(part, g.pos(), cx.theme);
                    }
                    self.apply_pending(cx);
                    return Action::None;
                }
            };
            if self.carrying() {
                if !long {
                    if let Some(path) = self.folders.get(i).cloned() {
                        self.navigate(Some(path), cx);
                    } else {
                        cx.toast(cx.l10n.t("library-paste-or-cancel-first"), None);
                    }
                }
                self.apply_pending(cx);
                return Action::None;
            }
            if self.selection.is_some() {
                if !long {
                    self.toggle_selection(i);
                }
                self.apply_pending(cx);
                return Action::None;
            }
            if let Some(path) = self.folders.get(i).cloned() {
                if long {
                    self.open_folder_menu(path, g.pos(), cx.theme);
                } else {
                    self.navigate(Some(path), cx);
                }
                self.apply_pending(cx);
                return Action::None;
            }
            if let Some(tile) = self.tile(i) {
                if long {
                    self.open_group_menu(i, g.pos(), cx.theme);
                } else {
                    let group = tile.group.clone();
                    self.open_group(Some(group), cx);
                }
                self.apply_pending(cx);
                return Action::None;
            }
            selected = self.grid_book(i).map(|b| (b.id.clone(), long));
        }
        if let Some((id, long)) = selected {
            if long {
                self.open_menu(id, g.pos(), cx.theme);
            } else {
                self.open(id, cx);
            }
        }
        Action::None
    }
    /// The body of `Screen::on_gesture`, which calls it: an inherent
    /// `on_gesture` would shadow the trait method at every call site.
    pub(super) fn handle_gesture(&mut self, g: Gesture, cx: &mut EventCx) -> Action {
        self.last_input = cx.now;
        if matches!(g, Gesture::Down(_)) {
            self.touching = true;
        }
        if g.ends_touch() {
            self.touching = false;
        }
        if let Some(reader) = &mut self.reader {
            match reader.on_gesture(g, cx) {
                Action::Pop => self.returned(cx),
                action => return action,
            }
            return Action::None;
        }
        if let Some(Overlay::Crash(sheet)) = &mut self.overlay {
            let before = (sheet.sheet.is_pressed(), sheet.ok.is_pressed());
            let closed = sheet.on_gesture(&g);
            if closed {
                if let Some(Overlay::Crash(done)) = self.overlay.take()
                    && let Err(e) = crate::report::dismiss_crash(&self.store.root(), &done.notice.filename)
                {
                    log::warn!("dismissing crash notice: {e:#}");
                }
                self.crash_notice = None;
                if self.is_home() {
                    self.refresh(cx.theme);
                }
                cx.redraw();
            } else if (sheet.sheet.is_pressed(), sheet.ok.is_pressed()) != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Offer(offer)) = &mut self.overlay {
            let before = offer.visual_state();
            if let Some(event) = offer.on_gesture(&g) {
                let Some(Overlay::Offer(offer)) = self.overlay.take() else { unreachable!() };
                offer.apply(&event, &self.updates);
                cx.redraw();
                if event == OfferEvent::Update {
                    let (updates, waker) = (self.updates.clone(), self.worker.waker());
                    let job = offer.job();
                    return Action::Push(Box::new(UpdateScreen::new(cx.theme, self.screen, updates, waker, job, cx)));
                }
            } else if offer.visual_state() != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Name(sheet)) = &mut self.overlay {
            let before = (
                sheet.keyboard.visual_state(),
                sheet.sheet.is_pressed(),
                sheet.cancel.is_pressed(),
                sheet.submit.is_pressed(),
                sheet.field.focused,
                sheet.field.value().to_owned(),
                sheet.error.clone(),
            );
            let event = sheet.on_gesture(&g, cx.theme);
            let changed = event.is_some()
                || (
                    sheet.keyboard.visual_state(),
                    sheet.sheet.is_pressed(),
                    sheet.cancel.is_pressed(),
                    sheet.submit.is_pressed(),
                    sheet.field.focused,
                    sheet.field.value().to_owned(),
                    sheet.error.clone(),
                ) != before;
            match event {
                Some(NameEvent::Cancel) => self.overlay = None,
                Some(NameEvent::Submit) => self.submit_name(cx),
                None => {}
            }
            if changed {
                cx.redraw();
            }
        } else if let Some(Overlay::Clash(clash)) = &mut self.overlay {
            let before = clash.visual_state();
            if let Some(answer) = clash.on_gesture(&g) {
                self.overlay = None;
                cx.redraw();
                match answer {
                    Some(choice) => self.continue_paste(Some(choice), cx),
                    None => self.finish_paste(PasteEnd::Cancelled, cx),
                }
            } else if clash.visual_state() != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Confirm(confirm)) = &mut self.overlay {
            let before =
                (confirm.sheet.is_pressed(), confirm.cancel.is_pressed(), confirm.delete.is_pressed(), confirm.working);
            let answer = confirm.on_gesture(&g);
            if answer.is_some()
                || (
                    confirm.sheet.is_pressed(),
                    confirm.cancel.is_pressed(),
                    confirm.delete.is_pressed(),
                    confirm.working,
                ) != before
            {
                cx.redraw();
            }
            match answer {
                // A selection or a folder tree can be large: show progress
                // first, then act in `run_pending_work` once that frame is on
                // screen.
                Some(true)
                    if !matches!(
                        confirm.target,
                        ConfirmRequest::Item(Target::Book(_)) | ConfirmRequest::ResetStats(_)
                    ) =>
                {
                    confirm.start_working()
                }
                Some(true) => {
                    let Some(Overlay::Confirm(confirm)) = self.overlay.take() else { unreachable!() };
                    let target = confirm.target;
                    self.delete_target(target, cx);
                }
                Some(false) => self.overlay = None,
                None => {}
            }
        } else if let Some(Overlay::Synopsis(synopsis)) = &mut self.overlay {
            let (before, page) = (synopsis.visual_state(), synopsis.text.pager.page);
            if synopsis.on_gesture(&g).is_some() {
                self.overlay = None;
                cx.redraw();
            } else if synopsis.text.pager.page != page {
                refresh_sheet_page(synopsis.sheet.rect(), cx);
            } else if synopsis.visual_state() != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Details(details)) = &mut self.overlay {
            let before = (details.sheet.is_pressed(), details.pager.visual_state());
            if let Some(id) = details.reset_tapped(&g) {
                self.ask_reset_stats(id, cx);
                cx.redraw();
            } else if details.on_gesture(&g, cx) {
                self.overlay = None;
                cx.redraw();
            } else if (details.sheet.is_pressed(), details.pager.visual_state()) != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Browse(panel)) = &mut self.overlay {
            let before = panel.pressed();
            match panel.on_gesture(&g) {
                Some(PanelEvent::Close) => {
                    self.overlay = None;
                    cx.redraw();
                }
                Some(PanelEvent::Chosen(choice)) => {
                    cx.redraw();
                    let action = self.browse_chosen(choice, cx);
                    if !matches!(action, Action::None) {
                        return action;
                    }
                }
                None if panel.pressed() != before => cx.redraw(),
                None => {}
            }
        } else if let Some(Overlay::Catalogs(_displayed, menu)) = &mut self.overlay {
            let before = menu.is_pressed();
            let event = menu.on_gesture(&g, cx.theme);
            if matches!(event, Some(MenuEvent::Paged)) {
                // The chooser turned a page: it stays open.
                cx.redraw();
            } else if let Some(event) = event {
                let Some(Overlay::Catalogs(saved, _)) = self.overlay.take() else { unreachable!() };
                let chosen = match event {
                    MenuEvent::Chosen(i) => saved.get(i).cloned(),
                    _ => None,
                };
                let action = match chosen {
                    Some(catalog) => self.open_catalog(cx, catalog),
                    None => Action::None,
                };
                cx.redraw();
                if !matches!(action, Action::None) {
                    return action;
                }
            } else if menu.is_pressed() != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Sort(menu)) = &mut self.overlay {
            let before = menu.is_pressed();
            let event = menu.on_gesture(&g, cx.theme);
            if let Some(event) = event {
                self.overlay = None;
                match event {
                    MenuEvent::Chosen(i) => self.set_sort(Sort::ALL[i], cx),
                    MenuEvent::Switched(i) => self.set_view(LibraryView::ALL[i], cx),
                    MenuEvent::Dismissed | MenuEvent::Paged => {}
                }
                cx.redraw();
            } else if menu.is_pressed() != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Menu(target, panel)) = &mut self.overlay {
            let before = panel.pressed();
            let event = panel.on_gesture(&g);
            let pressed = panel.pressed();
            if let Some(event) = event {
                let target = target.clone();
                self.overlay = None;
                if let PanelEvent::Chosen(i) = event {
                    match target {
                        MenuTarget::Book(id, actions) => self.book_menu_chosen(id, actions[i], cx),
                        MenuTarget::Folder(path, actions) => self.folder_menu_chosen(path, actions[i], cx),
                        MenuTarget::Group(group, series, actions) => {
                            self.group_menu_chosen(group, series, actions[i], cx)
                        }
                    }
                }
                cx.redraw();
            } else if pressed != before {
                cx.redraw();
            }
        } else if let Some(Overlay::Jump(jump)) = &mut self.overlay {
            let before = jump.visual_state();
            let event = jump.on_gesture(&g, cx.now);
            let changed = event.is_some() || jump.visual_state() != before;
            match event {
                Some(PanelEvent::Close) => self.overlay = None,
                Some(PanelEvent::Chosen(JumpEvent::Go(page))) => {
                    self.overlay = None;
                    self.go_to_page(page, cx);
                }
                Some(PanelEvent::Chosen(JumpEvent::Turn(page))) => {
                    self.go_to_page(page, cx);
                    if let Some(Overlay::Jump(jump)) = &mut self.overlay {
                        jump.show(self.pager.page, self.pager.pages);
                    }
                }
                None => {}
            }
            if changed {
                cx.redraw();
            }
        } else if let Some(Overlay::Ask(question)) = &mut self.overlay {
            let before = question.pressed();
            let event = question.on_gesture(&g);
            let changed = event.is_some() || question.pressed() != before;
            match event {
                Some(PanelEvent::Close) => self.overlay = None,
                Some(PanelEvent::Chosen(())) => self.accept_question(),
                None => {}
            }
            if changed {
                cx.redraw();
            }
        } else if self.search.as_ref().is_some_and(|s| s.keyboard.visible) {
            let before = self.search.as_ref().map(|s| (s.keyboard.rect(), s.keyboard.visual_state()));
            let input = self.search.as_mut().and_then(|s| s.keyboard.on_gesture(&g, cx.theme));
            let after = self.search.as_ref().map(|s| (s.keyboard.rect(), s.keyboard.visual_state()));
            if after.as_ref().map(|a| a.0) != before.as_ref().map(|b| b.0) {
                // Another language can add a row of keys.
                self.refresh(cx.theme);
            }
            if let Some(input) = input {
                self.edit_search(&input, cx);
                cx.redraw();
            } else if after != before {
                cx.redraw();
            }
        } else {
            let before = self.normal_visual_state();
            let action = self.normal_gesture(&g, cx);
            // Opening a book defers "Opening book…" in `Reader` so cached opens
            // land directly on the first page without an intermediate redraw.
            if self.reader.is_none() && self.normal_visual_state() != before {
                cx.redraw();
            }
            if !matches!(action, Action::None) {
                return action;
            }
        }
        self.apply_pending(cx);
        Action::None
    }
}
