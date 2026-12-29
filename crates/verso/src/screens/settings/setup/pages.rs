//! What setup's pages hold: rows as on any page of Settings, and between them
//! blocks of words, choices with a picture and gray buttons. A page is one
//! column, or two beside each other on a screen on its side, with the choices
//! in the second.

use std::borrow::Cow;

use crate::geom::Rect;
use crate::gfx::{HAlign, TextRenderer};
use crate::i18n::L10n;
use crate::koreader::bulk::Origin;
use crate::store::{Hand, Settings, Store};
use crate::ui::press::Look;
use crate::ui::theme::{INK, INK_SOFT, LineStyle, Theme};
use crate::ui::widget::DrawCx;

use super::super::PageId;
use super::super::general::language_name;
use super::super::gestures::{self, Touch};
use super::super::library_folders::folder_row;
use super::super::model::{End, Row, RowId, Section};
use super::super::rows::{END_BUTTON_MM, END_BUTTON_PAD_MM, draw_gray_button};
use super::pictures::{self, BETWEEN_MM, Field, Turn};
use super::{Page, SetupScreen};

/// The lines of a text that says more than one thing.
const PROSE_MM: f32 = 4.23;
const HANDS_MM: f32 = 40.64;
const TURNS_MM: f32 = 31.33;
const FIELD_MM: f32 = 40.64;
/// Below the field's name.
const FIELD_TOP_MM: f32 = 1.7;

/// Something of a block that a touch is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    Hand(Hand),
    Turn(Turn),
    /// The field that shows what a tap does.
    Try,
    AddFolder,
    BringOver(Origin),
}

pub(super) struct Words {
    text: String,
    style: LineStyle,
    gray: u8,
    /// The space above it, below other words.
    above: f32,
}

pub(super) enum Part {
    Words(Vec<Words>),
    Hands(Hand),
    Turns(Turn, Hand),
    Try(Field),
    Button { target: Target, label: String, on: bool },
    Gesture { touch: Touch, first: bool },
}

/// A part with the space around it, in mm.
pub(super) struct Block {
    id: RowId,
    above: f32,
    below: f32,
    part: Part,
}

#[derive(Default)]
pub(super) struct Column {
    pub(super) sections: Vec<Section>,
    blocks: Vec<Block>,
}

impl Column {
    fn row(&mut self, row: Row) {
        match self.sections.last_mut() {
            Some(section) => section.rows.push(row),
            None => self.sections.push(Section::new(vec![row])),
        }
    }

    fn heading(&mut self, label: Cow<'static, str>) {
        self.sections.push(Section::labelled(label, Vec::new()));
    }

    /// Nothing is above the first part of a column but the page's top.
    fn block(&mut self, id: RowId, (above, below): (f32, f32), part: Part) {
        let above = if self.sections.is_empty() { 0.0 } else { above };
        self.row(Row::custom(id, ""));
        self.blocks.push(Block { id, above, below, part });
    }

    pub(super) fn named(&self, id: RowId) -> Option<&Block> {
        self.blocks.iter().find(|block| block.id == id)
    }
}

/// How the blocks show: `scale` is how much of their full height they get.
#[derive(Clone, Copy)]
pub(super) struct Shown<'a> {
    pub(super) store: &'a Store,
    pub(super) scale: f32,
    pub(super) tried: Option<crate::reader::Zone>,
}

fn prose(t: &Theme) -> LineStyle {
    LineStyle { line: t.mm(PROSE_MM), ..t.text.author }
}

impl Words {
    fn soft(text: impl Into<String>, above: f32, t: &Theme) -> Self {
        Self { text: text.into(), style: prose(t), gray: INK_SOFT, above }
    }

    fn title(text: impl Into<String>, style: LineStyle) -> Self {
        Self { text: text.into(), style, gray: INK, above: 0.0 }
    }
}

impl Block {
    fn space(&self, mm: f32, shown: Shown, t: &Theme) -> i32 {
        t.mm(mm * shown.scale)
    }

    pub(super) fn height(&self, shown: Shown, w: i32, text: &mut TextRenderer, t: &Theme) -> i32 {
        let part = match &self.part {
            Part::Words(words) => words
                .iter()
                .map(|words| {
                    let lines = text.wrap(&words.text, words.style.style, w, usize::MAX).lines.len() as i32;
                    self.space(words.above, shown, t) + lines * words.style.line
                })
                .sum(),
            Part::Hands(_) => self.space(HANDS_MM, shown, t),
            Part::Turns(..) => self.space(TURNS_MM, shown, t),
            Part::Try(_) => t.text.bar_title.line + self.space(FIELD_TOP_MM + FIELD_MM, shown, t),
            Part::Button { .. } => t.target,
            Part::Gesture { touch, .. } => {
                gestures::height(gestures::Rows { store: shown.store, scale: shown.scale }, *touch, w, text, t)
            }
        };
        self.space(self.above, shown, t) + part + self.space(self.below, shown, t)
    }

    /// The part's own place in the block's.
    fn inside(&self, shown: Shown, rect: Rect, t: &Theme) -> Rect {
        let (above, below) = (self.space(self.above, shown, t), self.space(self.below, shown, t));
        Rect { y: rect.y + above, h: rect.h - above - below, ..rect }
    }

    /// The field, in its place.
    pub(super) fn field(&self, shown: Shown, rect: Rect, t: &Theme) -> Option<Field> {
        let Part::Try(field) = &self.part else { return None };
        let top = t.text.bar_title.line + self.space(FIELD_TOP_MM, shown, t);
        Some(Field { rect: self.inside(shown, rect, t).split_top(top).1, ..*field })
    }

    /// What of it takes touches, and where.
    pub(super) fn targets(&self, shown: Shown, rect: Rect, text: &mut TextRenderer, t: &Theme) -> Vec<(Target, Rect)> {
        let inside = self.inside(shown, rect, t);
        let beside = |n| inside.columns(n, t.mm(BETWEEN_MM)).into_iter();
        match &self.part {
            Part::Hands(_) => [Hand::Left, Hand::Right].map(Target::Hand).into_iter().zip(beside(2)).collect(),
            Part::Turns(..) => Turn::ALL.map(Target::Turn).into_iter().zip(beside(3)).collect(),
            Part::Try(_) => self.field(shown, rect, t).map(|field| (Target::Try, field.rect)).into_iter().collect(),
            Part::Button { target, label, on: true } => {
                let words = text.width(label, t.text.tile_wide.style).ceil() as i32;
                let w = (words + 2 * t.mm(END_BUTTON_PAD_MM)).min(inside.w);
                vec![(*target, Rect { w, ..inside })]
            }
            Part::Button { .. } | Part::Words(_) | Part::Gesture { .. } => Vec::new(),
        }
    }

    pub(super) fn draw(&self, shown: Shown, rect: Rect, cx: &mut DrawCx) {
        let t = cx.theme;
        let inside = self.inside(shown, rect, t);
        let targets = self.targets(shown, rect, cx.text, t);
        let radius = t.sizes.radius_tile;
        if let Part::Hands(_) | Part::Turns(..) = &self.part {
            targets.iter().for_each(|(_, rect)| cx.tap(*rect, Look::Inverted, *rect, radius));
        }
        match &self.part {
            Part::Words(words) => {
                let mut y = inside.y;
                for words in words {
                    y += self.space(words.above, shown, t);
                    for line in cx.text.wrap(&words.text, words.style.style, inside.w, usize::MAX).lines {
                        let at = Rect { y, h: words.style.line, ..inside };
                        cx.label(&line.text, words.style, words.gray, at, line.align());
                        y += words.style.line;
                    }
                }
            }
            Part::Hands(chosen) => {
                for (target, rect) in targets {
                    let Target::Hand(hand) = target else { continue };
                    pictures::draw_hand(cx, rect, hand, hand == *chosen);
                }
            }
            Part::Turns(chosen, hand) => {
                for (target, rect) in targets {
                    let Target::Turn(turn) = target else { continue };
                    pictures::draw_turn(cx, rect, turn, *hand, turn == *chosen);
                }
            }
            Part::Try(_) => {
                let title = t.text.bar_title;
                cx.label(&cx.l10n.t("setup-try"), title, INK, inside.split_top(title.line).0, HAlign::Left);
                if let Some(field) = self.field(shown, rect, t) {
                    field.draw(shown.tried, cx);
                }
            }
            Part::Button { label, on, .. } => {
                let rect =
                    targets.first().map_or_else(|| Rect { w: self.off_width(label, cx.text, t), ..inside }, |at| at.1);
                let h = t.mm(END_BUTTON_MM);
                let button = Rect { y: rect.y + (rect.h - h) / 2, h, ..rect };
                draw_gray_button(cx, label, button, *on);
                if *on {
                    cx.tap(rect, Look::Inverted, button, radius);
                }
            }
            Part::Gesture { touch, first } => {
                gestures::draw(gestures::Rows { store: shown.store, scale: shown.scale }, *touch, *first, inside, cx);
            }
        }
    }

    /// How wide a gray button is that takes no touches.
    fn off_width(&self, label: &str, text: &mut TextRenderer, t: &Theme) -> i32 {
        text.width(label, t.text.tile_wide.style).ceil() as i32 + 2 * t.mm(END_BUTTON_PAD_MM)
    }

    /// What shows of its choices and buttons, and the words beside them.
    #[cfg(test)]
    pub(super) fn fills(&self, shown: Shown, rect: Rect, text: &mut TextRenderer, t: &Theme) -> (Vec<Rect>, Vec<Rect>) {
        let targets = self.targets(shown, rect, text, t).into_iter().map(|(_, rect)| rect);
        let inside = self.inside(shown, rect, t);
        match &self.part {
            Part::Button { .. } => {
                let h = t.mm(END_BUTTON_MM);
                (targets.map(|at| Rect { y: at.y + (at.h - h) / 2, h, ..at }).collect(), Vec::new())
            }
            Part::Try(_) => (targets.collect(), vec![inside.split_top(t.text.bar_title.line).0]),
            Part::Words(_) | Part::Gesture { .. } => (Vec::new(), vec![inside]),
            Part::Hands(_) | Part::Turns(..) => (targets.collect(), Vec::new()),
        }
    }

    /// The names of its choices and its button that are cut, and the choices
    /// without room for a picture.
    #[cfg(test)]
    pub(super) fn fit_errors(
        &self,
        shown: Shown,
        rect: Rect,
        l10n: L10n,
        text: &mut TextRenderer,
        t: &Theme,
    ) -> Vec<String> {
        let mut errors = Vec::new();
        for (target, at) in self.targets(shown, rect, text, t) {
            let name = match target {
                Target::Hand(hand) => pictures::hand_name(hand, l10n),
                Target::Turn(turn) => pictures::turn_name(turn, l10n),
                Target::AddFolder | Target::BringOver(_) => {
                    let Part::Button { label, .. } = &self.part else { continue };
                    if text.width(label, t.text.tile_wide.style) > (at.w - 2 * t.mm(END_BUTTON_PAD_MM)) as f32 {
                        errors.push(format!("the button {label:?} is cut"));
                    }
                    continue;
                }
                Target::Try => {
                    let least = 3 * t.target;
                    if at.h < least {
                        errors.push(format!("the field is {} high, not {least}", at.h));
                    }
                    continue;
                }
            };
            let (style, lines) = pictures::name_lines(&name, at.w, text, t);
            if lines.iter().any(|line| text.width(line, style.style) > at.w as f32) {
                errors.push(format!("the choice {name:?} is cut"));
            }
            let left = at.h - lines.len() as i32 * style.line;
            if left < 2 * t.target {
                errors.push(format!("{name:?} leaves its picture {left}"));
            }
        }
        errors
    }
}

impl SetupScreen {
    /// The page shown, in one column or two.
    pub(super) fn content(&self, t: &Theme) -> Vec<Column> {
        let (l10n, settings) = (self.l10n, self.store.settings());
        let mut columns = vec![Column::default()];
        if self.wide() {
            columns.push(Column::default());
        }
        let page = Content { screen: self, l10n, settings, columns, t };
        let columns = match self.current() {
            Page::Welcome => page.welcome(),
            Page::Turning => page.turning(),
            Page::Books => page.books(),
            Page::Readers => page.readers(),
            Page::Ready => page.ready(),
        };
        columns.into_iter().filter(|column| !column.sections.is_empty()).collect()
    }
}

struct Content<'a> {
    screen: &'a SetupScreen,
    l10n: L10n,
    settings: Settings,
    columns: Vec<Column>,
    t: &'a Theme,
}

impl Content<'_> {
    fn first(&mut self) -> &mut Column {
        &mut self.columns[0]
    }

    /// The column of the choices: the only one on a screen held upright.
    fn second(&mut self) -> &mut Column {
        self.columns.last_mut().expect("a page has a column")
    }

    fn welcome(mut self) -> Vec<Column> {
        let (t, l10n) = (self.t, self.l10n);
        let mut words = vec![
            Words::title(l10n.t("setup-welcome-title"), t.text.book_title),
            Words::soft(l10n.t("setup-welcome-subtitle"), 1.2, t),
        ];
        if self.screen.untested {
            let model = self.screen.store.model_name().unwrap_or_else(|| crate::platform::device_name().to_owned());
            words.push(Words::soft(l10n.fmt("untested-message-place", &[("model", model.into())]), 1.2, t));
        }
        self.first().block("welcome", (0.0, 2.88), Part::Words(words));
        let language = Row::link("language", l10n.t("settings-page-language")).value(language_name(l10n));
        self.first().row(language);
        let device = crate::platform::device_name();
        let question = vec![
            Words::title(l10n.fmt("setup-hand-question", &[("device", device.into())]), t.text.bar_title),
            Words::soft(l10n.t("setup-hand-note"), 0.5, t),
        ];
        let hand = self.settings.hand();
        self.second().block("question", (4.91, 3.39), Part::Words(question));
        self.second().block("hands", (0.0, 0.0), Part::Hands(hand));
        self.columns
    }

    fn turning(mut self) -> Vec<Column> {
        let (t, l10n) = (self.t, self.l10n);
        let (turn, hand) = (Turn::of(&self.settings), self.settings.hand());
        let intro = vec![Words::soft(l10n.t("setup-turning-intro"), 0.0, t)];
        self.first().block("intro", (0.0, 2.54), Part::Words(intro));
        // On a screen on its side the switch is right below.
        let below = if self.columns.len() > 1 { 2.5 } else { 0.0 };
        self.first().block("turns", (0.0, below), Part::Turns(turn, hand));
        let corner = self.settings.bookmark_corner;
        let zones = self.settings.tap_zones;
        let field = Field { rect: Rect::default(), turn, zones, corner: self.settings.corner_bookmarks() };
        self.second().block("try", (5.08, 3.9), Part::Try(field));
        self.first().row(Row::switch("corner", l10n.t("setup-corner"), corner).enabled(turn != Turn::Swipes).joined());
        self.columns
    }

    fn books(mut self) -> Vec<Column> {
        let (t, l10n) = (self.t, self.l10n);
        let screen = self.screen;
        let intro = vec![Words::soft(l10n.t("setup-books-intro"), 0.0, t)];
        self.first().block("intro", (0.0, 2.54), Part::Words(intro));
        for (i, folder) in screen.folders.rows().iter().enumerate() {
            let row = folder_row(&screen.folders, folder, l10n);
            self.second().row(if i == 0 { row.joined() } else { row });
        }
        let (label, on) = (l10n.t("folders-add").into_owned(), !Store::library_folders_overridden());
        self.first().block("add", (3.4, 3.73), Part::Button { target: Target::AddFolder, label, on });
        let device = crate::platform::device_name();
        self.first().heading(if screen.folders.no_books() {
            l10n.fmt("setup-no-books", &[("device", device.into())]).into()
        } else {
            l10n.t("setup-more-books")
        });
        let link = |id, page: PageId, line| Row::link(id, page.row_name(l10n)).value(l10n.t(line));
        self.first().row(link("transfer", PageId::Transfer, "setup-transfer-line"));
        self.first().row(link("catalogs", PageId::Catalogs, "setup-catalogs-line"));
        // The last, so that nothing moves when the walk ends.
        if let Some(note) = screen.folders.note_text() {
            self.second().row(Row::text("note", note));
        }
        self.columns
    }

    fn readers(mut self) -> Vec<Column> {
        let (t, l10n) = (self.t, self.l10n);
        let readers = &self.screen.readers;
        let bring = || l10n.t("import-bring-over").into_owned();
        if readers.imports.koreader {
            let words = vec![
                Words::title("KOReader", t.text.bar_title),
                Words::soft(readers.says(Origin::Koreader, l10n), 0.1, t),
            ];
            let offers = readers.offers(Origin::Koreader);
            let below = if offers { 0.0 } else { 6.0 };
            self.first().block("koreader", (0.0, below), Part::Words(words));
            if offers {
                let target = Target::BringOver(Origin::Koreader);
                self.first().block("bring", (1.2, 6.0), Part::Button { target, label: bring(), on: true });
            }
        }
        if readers.imports.amazon {
            self.second().heading(l10n.t("setup-amazon"));
            let place = Row::switch("amazon", l10n.t("setup-same-place"), self.settings.amazon_progress);
            self.second().row(place.note(l10n.t("setup-same-place-line")));
            let books = Row::switch("amazon_books", l10n.t("setup-store-books"), self.settings.amazon_books);
            self.second().row(books.note(l10n.t("setup-store-books-line")));
            let row = Row::link("bring-amazon", l10n.t("setup-amazon-bring")).sub(readers.says(Origin::Amazon, l10n));
            self.second().row(if readers.offers(Origin::Amazon) {
                row.value(bring()).end(End::Button)
            } else {
                row.still().end(End::Nothing)
            });
        }
        self.columns
    }

    fn ready(mut self) -> Vec<Column> {
        let l10n = self.l10n;
        let touches: Vec<Touch> = Touch::all(&self.screen.store).collect();
        let half = if self.columns.len() > 1 { touches.len().div_ceil(2) } else { touches.len() };
        for (i, &touch) in touches.iter().enumerate() {
            let first = i == 0 || i == half;
            let column = if i < half { self.first() } else { self.second() };
            let below = if i + 1 == touches.len() { 0.5 } else { 0.0 };
            column.block(touch.id(), (0.0, below), Part::Gesture { touch, first });
        }
        let updates = Row::switch("updates", l10n.t("updates-auto-check-search"), self.settings.check_updates);
        self.second().row(updates.note(l10n.t("setup-updates-line")));
        self.second().row(Row::text("again", l10n.t("setup-ready-again")));
        self.columns
    }
}
