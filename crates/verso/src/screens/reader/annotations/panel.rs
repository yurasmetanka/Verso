//! The side panels of Notes: one about an entry, up from the bottom bar or
//! beside the highlight on the page being read, and one with what to show,
//! Export and Import. Which rows they have is worked out here; `View` opens
//! them and acts on their tiles.

use super::*;
use crate::{
    clock::LocalDateTime,
    screens::format::{date_month, style_name},
    ui::{
        theme::LineStyle,
        widgets::{ActionPanel, PanelRow, Tile, side_panel::Side},
    },
};

/// A tile of one of the panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::screens::reader) enum Tap {
    Remove,
    Adjust,
    EditNote,
    Style(Style),
    /// The entry's colour, or the only one to list.
    Color(Color),
    Open,
    Show(Show),
    Export,
    Import,
}

/// What the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::screens::reader) enum Show {
    #[default]
    All,
    Highlights,
    Bookmarks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum About {
    Entry(usize),
    List,
}

/// The open panel. It is built in a draw, which knows what the list cut, and
/// again when what it says changes; its tiles' state is set in every draw.
pub(super) struct Open {
    pub about: About,
    pub panel: Option<ActionPanel<Tap>>,
    text: Option<EntryText>,
}

impl Open {
    pub fn new(about: About) -> Self {
        Self { about, panel: None, text: None }
    }
}

/// What a panel says about an entry.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct EntryText {
    pub kind: Kind,
    pub noted: bool,
    /// None over the page, where the chapter and the page show anyway.
    pub heading: Option<(String, Vec<String>)>,
    /// The white tile's: whether it is the book's, and the text.
    pub full: Vec<(bool, String)>,
    /// "Open page 10", longest form first; empty over the page.
    pub open: Vec<String>,
}

/// Where a panel goes and what the screen can show.
pub(super) struct Frame<'a> {
    pub side: Side,
    /// The screen between the bars, or all of it over the page.
    pub page: Rect,
    /// The highlight on the page being read.
    pub beside: Option<&'a [Rect]>,
    pub color: bool,
    pub l10n: L10n,
}

impl Open {
    pub fn sync_entry(&mut self, text: EntryText, frame: &Frame, t: &Theme) {
        if self.panel.is_none() || self.text.as_ref() != Some(&text) {
            self.panel = Some(entry_panel(&text, frame, t));
            self.text = Some(text);
        }
    }
    pub fn sync_list(&mut self, subset: bool, frame: &Frame, t: &Theme) {
        if self.panel.is_none() {
            self.panel = Some(list_panel(subset, frame, t));
        }
    }
    /// Sets a tile's state, when the panel has it.
    pub fn mark(&mut self, tap: Tap, on: bool, dimmed: bool) {
        if let Some(tile) = self.panel.as_mut().and_then(|panel| panel.tile_mut(tap)) {
            (tile.on, tile.dimmed) = (on, dimmed);
        }
    }
    /// Whether a tap on a gray tile says why it is.
    pub fn says_why(&mut self, tap: Tap, says: bool) {
        if let Some(tile) = self.panel.as_mut().and_then(|panel| panel.tile_mut(tap)) {
            tile.says_why = says;
        }
    }
}

fn entry_panel(text: &EntryText, frame: &Frame, t: &Theme) -> ActionPanel<Tap> {
    let l10n = frame.l10n;
    let tile = |tap, icon, key: &str| (tap, Tile::new(icon, l10n.t(key)));
    let mut rows = Vec::new();
    if let Some((title, detail)) = &text.heading {
        rows.push(PanelRow::Heading { title: title.clone(), detail: detail.clone() });
    }
    if !text.full.is_empty() {
        let author = t.text.author;
        let quote =
            LineStyle { style: crate::gfx::TextStyle { size: author.style.size, ..t.text.quote.style }, ..author };
        let parts = text.full.iter().map(|(book, part)| (part.clone(), if *book { quote } else { author }));
        rows.push(PanelRow::Text(parts.collect()));
    }
    let note = if text.noted { "notes-edit-note" } else { "notes-add-note" };
    let mut actions = vec![tile(Tap::Remove, Icon::Trash, "notes-remove")];
    if text.kind == Kind::Highlight {
        actions.push(tile(Tap::Adjust, Icon::Extend, "notes-adjust"));
    }
    let (tap, note) = tile(Tap::EditNote, Icon::Pencil, note);
    // The pencil says the rest where "Edit note" is long.
    actions.push((tap, note.or_short(l10n.t("notes-note-title"))));
    rows.push(PanelRow::actions(actions, t));
    if text.kind == Kind::Highlight {
        if frame.color {
            let colors = Color::ALL.iter().map(|&c| (Tap::Color(c), Tile::swatch(c.tint())));
            rows.push(PanelRow::choices(colors.collect(), t));
        }
        let style = |&s: &Style| {
            let tile = Tile::new(style_icon(s), style_name(s, l10n));
            // "Strikethrough" is too long for a third of the panel.
            let short = (s == Style::Strikethrough).then(|| l10n.t("notes-strike-short"));
            (Tap::Style(s), if let Some(short) = short { tile.or_short(short) } else { tile })
        };
        rows.push(PanelRow::actions(Style::ALL.iter().map(style).collect(), t));
    }
    if let [first, shorter @ ..] = &text.open[..] {
        let open = shorter.iter().fold(Tile::wide(Icon::BookOpenLarge, first), |tile, short| tile.or_short(short));
        rows.push(PanelRow::wide(Tap::Open, open, t));
    }
    let width = t.mm(49.1);
    match frame.beside {
        Some(rects) => ActionPanel::beside(frame.side, width, frame.page, rects.to_vec(), rows),
        None => ActionPanel::new(frame.side, width, frame.page, rows),
    }
}

fn list_panel(subset: bool, frame: &Frame, t: &Theme) -> ActionPanel<Tap> {
    let l10n = frame.l10n;
    let wide = |tap, icon, key: &str| PanelRow::wide(tap, Tile::wide(icon, l10n.t(key)), t);
    let mut rows =
        vec![wide(Tap::Import, Icon::FolderInput, "notes-import"), wide(Tap::Export, Icon::FolderTile, "notes-export")];
    if !subset {
        rows.push(PanelRow::Label(l10n.t("notes-show-label").into_owned()));
        for (show, key) in [
            (Show::Bookmarks, "notes-filter-bookmarks"),
            (Show::Highlights, "notes-filter-highlights"),
            (Show::All, "notes-filter-all"),
        ] {
            rows.push(PanelRow::choices(vec![(Tap::Show(show), Tile::choice(l10n.t(key)))], t));
        }
        if frame.color {
            for colors in Color::ALL.chunks(3) {
                let tiles = colors.iter().map(|&c| (Tap::Color(c), Tile::swatch(c.tint())));
                rows.push(PanelRow::choices(tiles.collect(), t));
            }
        }
    }
    ActionPanel::new(frame.side, t.mm(31.8), frame.page, rows)
}

/// "Page 10, 24 December", with shorter forms: an entry's place, or why it has
/// none, and the day it was made.
pub(super) fn place_and_date(place: &str, created: &str, l10n: L10n) -> Vec<String> {
    let Some((year, month, day)) = day_made(created) else { return joined(place, &[], l10n) };
    let this_year = LocalDateTime::now().map_or(year, |now| now.year);
    let name = date_month(month, l10n);
    let long = if year == this_year {
        l10n.fmt("clock-date-short", &[("day", day.into()), ("month", name.into())])
    } else {
        l10n.fmt("clock-date", &[("day", day.into()), ("month", name.into()), ("year", year.into())])
    };
    let short = crate::screens::format::date_short_or_year(year, month, day, this_year, l10n);
    joined(place, &[long, short], l10n)
}

/// The year, month and day of a record's `created`: Verso's own is in UTC,
/// KOReader's in the time of its device.
fn day_made(created: &str) -> Option<(i32, u8, u8)> {
    if let Some(at) = crate::clock::parse_utc(created).and_then(LocalDateTime::at) {
        return Some((at.year, at.month, at.day));
    }
    let mut parts = created.split_whitespace().next()?.splitn(3, '-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok().filter(|m| (1..=12).contains(m))?;
    let day = parts.next()?.parse().ok().filter(|d| (1..=31).contains(d))?;
    Some((year, month, day))
}

fn joined(place: &str, dates: &[String], l10n: L10n) -> Vec<String> {
    let dates = dates.iter().filter(|d| !d.is_empty());
    if place.is_empty() {
        return dates.cloned().collect();
    }
    let both =
        |date: &String| l10n.fmt("notes-place-and-date", &[("place", place.into()), ("date", date.as_str().into())]);
    dates.map(both).chain([place.to_owned()]).collect()
}

/// The panels' labels in this language, for `screens/fit_tests.rs`.
#[cfg(test)]
pub(in crate::screens::reader) fn fit_samples(
    t: &Theme,
    screen: Rect,
    side: Side,
    text: &mut crate::gfx::TextRenderer,
    l10n: L10n,
) -> Vec<crate::ui::fit::Parts> {
    let (mut canvas, mut icons) = (crate::gfx::Canvas::new(1, 1), crate::gfx::IconRenderer::default());
    let mut hints = Vec::new();
    let mut cx = DrawCx::new(&mut canvas, text, &mut icons, t, l10n, &mut hints);
    let page = screen.inset_xy(0, t.sizes.nav_h);
    let frame = Frame { side, page, beside: None, color: false, l10n };
    let mut samples = list_panel(false, &frame, t).fit_samples("Notes list", &mut cx);
    for (kind, noted) in [(Kind::Highlight, true), (Kind::Highlight, false), (Kind::Bookmark, true)] {
        let open = vec![l10n.fmt("notes-open-page", &[("page", "1888".into())]), l10n.t("library-action-open").into()];
        let entry = EntryText { kind, noted, heading: None, full: Vec::new(), open };
        samples.extend(entry_panel(&entry, &frame, t).fit_samples("Notes entry", &mut cx));
    }
    samples
}
