//! The keyboard at the foot of the screen: white keys on one gray block. Its
//! owner hands it every touch while it is open.
//!
//! It types in the layouts that are on (`Settings::keyboard_layouts`) and
//! opens in the one used last (`Store::typed`). A tap on the globe goes to
//! the next; a hold, or a tap while only one is on, opens the list of all of
//! them (`LanguageList`), which turns them on and off in the same setting.
//! The list stands above the keyboard, outside `rect`, and takes every touch
//! while it is open.
//!
//! An owner can ask for room above the keys, inside the block, and draw its
//! field there (`set_head`).
use std::borrow::Cow;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::geom::{Point, Rect};
use crate::gfx::{HAlign, Icon, TextRenderer, TextStyle};
use crate::i18n::L10n;
use crate::platform::TextInput;
use crate::store::Store;
use crate::ui::gesture::Gesture;
use crate::ui::press::{Held, Look, Target};
use crate::ui::theme::{BAR, INK, INK_FILL, INK_SOFT, PAPER, Theme};
use crate::ui::widget::{DrawCx, Press, PressEvent};
use crate::ui::widgets::button::shrink_to_fit;
use crate::ui::widgets::side_panel::{From, Side, SidePanel};
use crate::ui::widgets::tile::Tile;

/// A layout the keyboard can type in, saved by its language code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyboardLayout {
    En,
    De,
    Es,
    Da,
    No,
    Sv,
    Ru,
    Uk,
    Ar,
    He,
}

impl KeyboardLayout {
    /// Every layout, in the order the Globe key cycles them.
    #[cfg(test)]
    pub const ALL: [KeyboardLayout; 10] =
        [Self::En, Self::De, Self::Es, Self::Da, Self::No, Self::Sv, Self::Ru, Self::Uk, Self::Ar, Self::He];

    /// Every layout, as the globe's list has them, two in a row.
    pub const LISTED: [KeyboardLayout; 10] =
        [Self::En, Self::Uk, Self::Ru, Self::De, Self::Es, Self::Da, Self::No, Self::Sv, Self::Ar, Self::He];

    /// The layout for interface language `code` (a tag like `ru` or
    /// `nb-NO`), None when Verso has none or it is English's.
    pub fn for_language(code: &str) -> Option<Self> {
        let base = code.split(['-', '_']).next().unwrap_or(code).to_ascii_lowercase();
        Some(match base.as_str() {
            "de" => Self::De,
            "es" => Self::Es,
            "da" => Self::Da,
            "nb" | "nn" | "no" => Self::No,
            // The Swedish keys are the Finnish ones.
            "sv" | "fi" => Self::Sv,
            "ru" => Self::Ru,
            "uk" => Self::Uk,
            _ => return None,
        })
    }

    /// The languages written with it.
    pub fn languages(self) -> &'static [&'static str] {
        match self {
            Self::En => &["en"],
            Self::De => &["de"],
            Self::Es => &["es"],
            Self::Da => &["da"],
            Self::No => &["no"],
            Self::Sv => &["sv", "fi"],
            Self::Ru => &["ru"],
            Self::Uk => &["uk"],
            Self::Ar => &["ar"],
            Self::He => &["he"],
        }
    }

    /// Its name on the Space key and in Settings.
    pub fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Da => "Dansk",
            Self::No => "Norsk",
            Self::Sv => "Svenska / Suomi",
            Self::Ru => "Русский",
            Self::Uk => "Українська",
            Self::Ar => "العربية",
            Self::He => "עברית",
        }
    }

    /// Half-units across, the three letter rows, the second row's offset
    /// and the width of Shift and Backspace beside the third.
    fn rows(self) -> (i32, &'static str, &'static str, i32, &'static str, i32) {
        match self {
            Self::Ru => (24, "йцукенгшщзхъ", "фывапролджэё", 0, "ячсмитьбю", 3),
            // Ґ sits right of Є, where ISO keyboards have it.
            Self::Uk => (24, "йцукенгшщзхї", "фівапролджєґ", 0, "ячсмитьбю", 3),
            Self::Ar => (24, "ضصثقفغعهخحجد", "شسيبلاتنمكطذ", 0, "ئءؤرىةوزظ", 3),
            Self::He => (24, "קראטוןםפ", "שדגכעיחלךף", 2, "זסבהנמצתץ", 3),
            Self::De => (22, "qwertzuiopü", "asdfghjklöä", 0, "yxcvbnmß", 3),
            // No dead keys here, so each accented letter has its own key, in
            // alphabetical order down the right side.
            Self::Es => (24, "qwertyuiopáé", "asdfghjklñíó", 0, "zxcvbnmúü", 3),
            Self::Da => (22, "qwertyuiopå", "asdfghjklæø", 0, "zxcvbnm", 4),
            Self::No => (22, "qwertyuiopå", "asdfghjkløæ", 0, "zxcvbnm", 4),
            Self::Sv => (22, "qwertyuiopå", "asdfghjklöä", 0, "zxcvbnm", 4),
            Self::En => (20, "qwertyuiop", "asdfghjkl", 1, "zxcvbnm", 3),
        }
    }
}

/// `layouts` without repeats, in the order `KeyboardLayout` has them; English
/// when none is left.
pub fn fix_keyboard_layouts(layouts: impl IntoIterator<Item = KeyboardLayout>) -> Vec<KeyboardLayout> {
    let mut fixed: Vec<_> = layouts.into_iter().collect();
    fixed.sort();
    fixed.dedup();
    if fixed.is_empty() {
        fixed.push(KeyboardLayout::En);
    }
    fixed
}

/// `layouts` with `layout` on or off; the last one stays on.
pub fn with_layout(layouts: &[KeyboardLayout], layout: KeyboardLayout, on: bool) -> Vec<KeyboardLayout> {
    let others = layouts.iter().copied().filter(|&l| l != layout);
    let chosen: Vec<_> = others.chain(on.then_some(layout)).collect();
    if chosen.is_empty() { layouts.to_vec() } else { fix_keyboard_layouts(chosen) }
}

/// Maximum interval between two Shift taps to engage Caps Lock.
const SHIFT_DOUBLE_TAP: Duration = Duration::from_millis(400);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Shift {
    #[default]
    Off,
    /// Capitalises the next letter, then turns off.
    Once,
    /// Stays on until Shift is tapped again (or layout changes).
    Locked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum KeyAction {
    /// Types the letter, or its capital while Shift is on.
    Letter(char),
    /// Types the character as it is: digits, punctuation, Space.
    Char(char),
    Input(TextInput),
    Backspace,
    Language,
    Shift,
    Symbols,
}

#[derive(Clone, Copy, Debug)]
enum KeyFace {
    Text(&'static str),
    /// A character key's character (`Key::char`); a letter shows its
    /// capital while Shift is on.
    Char,
    Icon(Icon),
    /// Space: the language.
    Space(&'static str),
    Submit,
}

/// The character Shift gives `ch`: a one-character capital (so ß stays ß
/// rather than turning into "SS"), or an Arabic hamza/tashkeel alternate.
fn shifted(ch: char) -> char {
    match ch {
        'ا' => 'أ',
        'غ' => 'إ',
        'ى' => 'آ',
        'ض' => '\u{064E}', // fatha
        'ص' => '\u{064B}', // fathatan
        'ث' => '\u{064F}', // damma
        'ق' => '\u{064C}', // dammatan
        'ش' => '\u{0650}', // kasra
        'س' => '\u{064D}', // kasratan
        'ذ' => '\u{0651}', // shadda
        'ء' => '\u{0652}', // sukun
        _ => {
            let mut upper = ch.to_uppercase();
            match (upper.next(), upper.next()) {
                (Some(capital), None) => capital,
                _ => ch,
            }
        }
    }
}

struct Key {
    face: KeyFace,
    rect: Rect,
    hit: Rect,
    press: Press,
    action: KeyAction,
}

impl Key {
    /// The character a character key shows and types.
    fn char(&self, shift: Shift) -> Option<char> {
        match self.action {
            KeyAction::Letter(ch) if shift != Shift::Off => Some(shifted(ch)),
            KeyAction::Letter(ch) | KeyAction::Char(ch) => Some(ch),
            _ => None,
        }
    }

    /// Draws the key: white, or black for Shift while on. The
    /// submit key shows `submit` (`Keyboard::submit_label`).
    fn draw(&self, cx: &mut DrawCx, shift: Shift, submit: &str) {
        let t = cx.theme;
        let r = self.rect;
        // Shift shows its state; letters show their case at draw time, so
        // Shift taps don't lay the keys out again.
        let shift_key = self.action == KeyAction::Shift;
        cx.targets.push(Target::new(self.hit, Look::Inverted, r, t.mm(KEY_RADIUS_MM)).held(Held::Repeats));
        let dark = shift_key && shift != Shift::Off;
        let (fill, ink) = if dark { (INK_FILL, PAPER) } else { (PAPER, INK) };
        cx.canvas.fill_rounded_rect(r, t.mm(KEY_RADIUS_MM) as f32, fill);
        let mut buf = [0; 4];
        let (label, style): (&str, TextStyle) = match self.face {
            KeyFace::Icon(icon) => {
                let size = t.sizes.icon_small;
                let locked = shift_key && shift == Shift::Locked;
                let up = if locked { t.mm(0.5) } else { 0 };
                cx.icon(icon, r.moved(0, -up), size, ink);
                if locked {
                    // Caps Lock: a line under the arrow.
                    let (w, h) = (size * 3 / 5, t.border + 1);
                    let y = r.center().y - up + size / 2 + t.mm(0.2);
                    cx.fill(Rect::new(r.center().x - w / 2, y, w, h), ink);
                }
                return;
            }
            KeyFace::Char => (self.char(shift).unwrap_or_default().encode_utf8(&mut buf), letter_style(t)),
            KeyFace::Text(label) => (label, t.text.author.style),
            KeyFace::Space(language) => (language, t.text.detail.style),
            KeyFace::Submit => (submit, shrink_to_fit(cx.text, submit, submit_style(t), label_room(r, t))),
        };
        let ink = if matches!(self.face, KeyFace::Space(_)) && !dark { INK_SOFT } else { ink };
        cx.line(label, style.gray(ink), r.inset_xy(t.mm(LABEL_PAD_MM), 0), HAlign::Center);
    }
}

/// A key's corners (16 px at 300 dpi).
const KEY_RADIUS_MM: f32 = 1.35;
/// From the top of the block to its first row (14), and under its last (22).
const PAD_TOP_MM: f32 = 1.2;
const PAD_BOTTOM_MM: f32 = 1.85;
/// Beside a key's label.
const LABEL_PAD_MM: f32 = 0.8;
/// A language's tile in the globe's list (278), and the heading's inset (6).
const LANGUAGE_W_MM: f32 = 23.54;
const LIST_HEADING_X_MM: f32 = 0.5;

/// 9.6 pt.
fn letter_style(t: &Theme) -> TextStyle {
    t.text.tile_wide.style.size(t.pt(9.6))
}

fn submit_style(t: &Theme) -> TextStyle {
    t.text.tile_wide.style
}

/// The width a label has on key `r`.
fn label_room(r: Rect, t: &Theme) -> i32 {
    r.w - 2 * t.mm(LABEL_PAD_MM)
}

/// One row of keys being laid out: its place and how many units it is wide.
#[derive(Clone, Copy)]
struct RowOfKeys {
    x: i32,
    y: i32,
    /// The row and one gap more, so each unit carries its own gap.
    span: i32,
    h: i32,
    gap: i32,
    units: i32,
}

impl RowOfKeys {
    fn key(&self, from: i32, to: i32, face: KeyFace, action: KeyAction) -> Key {
        let at = |unit: i32| self.x + (unit * self.span + self.units / 2) / self.units;
        let rect = Rect::new(at(from), self.y, at(to) - self.gap - at(from), self.h);
        Key { face, rect, hit: rect.inset(-self.gap / 2), press: Press::default(), action }
    }

    /// Character keys of two units each, from unit `from`.
    fn chars(self, chars: &'static str, from: i32, action: fn(char) -> KeyAction) -> impl Iterator<Item = Key> {
        (from..).step_by(2).zip(chars.chars()).map(move |(at, ch)| self.key(at, at + 2, KeyFace::Char, action(ch)))
    }
}

/// All the languages, on the left above the keyboard: black ones are on, and
/// a tap turns one on or off. The last one stays on.
struct LanguageList {
    /// What it was laid out for: the languages on, the keyboard, the screen.
    of: (Vec<KeyboardLayout>, Rect, Rect),
    panel: SidePanel,
    heading: Rect,
    tiles: Vec<(KeyboardLayout, Tile)>,
    /// The touch under way started beside it: its tap closes the list.
    outside: bool,
}

impl LanguageList {
    /// Stands on the keyboard, in as many columns as it needs to fit above.
    fn new(on: &[KeyboardLayout], keyboard: Rect, screen: Rect, t: &Theme) -> Self {
        let s = &t.sizes;
        let page = Rect::new(screen.x, screen.y, screen.w, keyboard.y - screen.y);
        let (tile_w, heading_h) = (t.mm(LANGUAGE_W_MM), t.text.status.line);
        let count = KeyboardLayout::LISTED.len() as i32;
        let size = |columns: i32| {
            let rows = (count + columns - 1) / columns;
            let w = 2 * s.pad_panel + columns * tile_w + (columns - 1) * s.gap;
            (w, 2 * s.pad_panel + heading_h + rows * (t.target + s.gap))
        };
        let columns = (2..count).find(|&n| size(n).1 <= page.h || size(n + 1).0 > page.w).unwrap_or(2);
        let (w, h) = size(columns);
        // On a 6" screen in landscape it needs some of the status bar: then all
        // of it, so the clock isn't cut.
        let h = if h > page.h - s.status_h { page.h } else { h };
        let panel = SidePanel::new(Side::Left, From::Bottom, w, h, page, t).with_pad_below(s.pad_panel);
        let c = panel.content();
        let heading = Rect::new(c.x + t.mm(LIST_HEADING_X_MM), c.y, c.w - t.mm(LIST_HEADING_X_MM), heading_h);
        let tiles = (0..)
            .zip(KeyboardLayout::LISTED)
            .map(|(i, layout)| {
                let mut tile = Tile::choice(layout.name()).switched(on.contains(&layout));
                let x = c.x + i % columns * (tile_w + s.gap);
                let y = heading.bottom() + s.gap + i / columns * (t.target + s.gap);
                tile.place(Rect::new(x, y, tile_w, t.target));
                (layout, tile)
            })
            .collect();
        Self { of: (on.to_vec(), keyboard, screen), panel, heading, tiles, outside: false }
    }

    fn draw(&self, cx: &mut DrawCx) {
        self.panel.draw(cx);
        let heading = cx.l10n.t("keyboard-languages-heading");
        cx.label(&heading, cx.theme.text.status, INK_SOFT, self.heading, HAlign::Left);
        for (_, tile) in &self.tiles {
            tile.draw(cx);
        }
    }
}

/// What a touch can change on the keyboard, to compare before and after one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyboardState {
    visible: bool,
    layout: KeyboardLayout,
    symbols: bool,
    shift: Shift,
    pub pressed: Option<usize>,
    /// The globe's list: what is on, and what is pressed.
    list: Option<(Vec<KeyboardLayout>, Option<usize>)>,
}

#[derive(Default)]
pub struct Keyboard {
    pub visible: bool,
    /// Where the languages are saved; None in tests that need no saving.
    store: Option<Store>,
    /// The enabled layouts; empty types in English.
    layouts: Vec<KeyboardLayout>,
    /// The current layout's index in `layouts`.
    language: usize,
    shift: Shift,
    shift_at: Option<Instant>,
    symbols: bool,
    /// Room above the keys for the owner's field.
    head: i32,
    rect: Rect,
    screen: Rect,
    keys: Vec<Key>,
    list: Option<LanguageList>,
    outside: bool,
    /// The submit key's label; empty uses localized "Search".
    submit: Cow<'static, str>,
}

impl Keyboard {
    /// A keyboard typing in the languages that are on, starting with the one
    /// used last, or the first when that one is off now.
    pub fn new(store: &Store) -> Self {
        let layouts = store.settings().keyboard_layouts;
        let last = store.typed().keyboard();
        let language = layouts.iter().position(|&l| Some(l) == last).unwrap_or(0);
        Self { store: Some(store.clone()), layouts, language, ..Self::default() }
    }

    /// The layouts it types in.
    #[cfg(test)]
    pub fn layouts(&self) -> &[KeyboardLayout] {
        &self.layouts
    }

    fn layout(&self) -> KeyboardLayout {
        self.layouts.get(self.language).copied().unwrap_or(KeyboardLayout::En)
    }

    /// Starts on the symbols layer, whose first row is the digits, or on
    /// letters.
    fn set_symbols(&mut self, on: bool) {
        self.symbols = on;
        self.shift = Shift::Off;
        self.shift_at = None;
    }

    /// Names the submit key (for example "Save"); call before `place`.
    pub fn set_submit(&mut self, label: impl Into<Cow<'static, str>>) {
        self.submit = label.into();
    }

    /// Leaves `h` above the keys, inside the block (`head`); call before
    /// `place`.
    pub fn set_head(&mut self, h: i32) {
        self.head = h;
    }

    /// The owner's room above the keys, as wide as they are.
    pub fn head(&self, t: &Theme) -> Rect {
        let pad = t.sizes.pad_panel;
        Rect::new(self.rect.x + pad, self.rect.y + t.mm(PAD_TOP_MM), self.rect.w - 2 * pad, self.head)
    }

    pub fn place(&mut self, screen: Rect, t: &Theme) {
        self.screen = screen;
        let before = std::mem::take(&mut self.keys);
        let (h, gap, pad, top) = (t.target, t.sizes.gap, t.sizes.pad_panel, t.mm(PAD_TOP_MM));
        let head = if self.head > 0 { self.head + top } else { 0 };
        let height = top + head + 4 * h + 3 * gap + t.mm(PAD_BOTTOM_MM);
        self.rect = Rect::new(screen.x, screen.bottom() - height, screen.w, height);
        let first = self.rect.y + top + head;
        let row = |i: i32, units: i32| RowOfKeys {
            x: screen.x + pad,
            y: first + i * (h + gap),
            span: screen.w - 2 * pad + gap,
            h,
            gap,
            units,
        };
        let backspace = (KeyFace::Icon(Icon::Backspace), KeyAction::Backspace);
        if self.symbols {
            self.keys.extend(row(0, 20).chars("1234567890", 0, KeyAction::Char));
            self.keys.extend(row(1, 20).chars("-_'\".,:;!?", 0, KeyAction::Char));
            // Eleven keys, so this row is 22 half-units, as German's letters are.
            self.keys.extend(row(2, 22).chars("()/&+@#$%=", 0, KeyAction::Char));
            self.keys.push(row(2, 22).key(20, 22, backspace.0, backspace.1));
        } else {
            let (units, row1, row2, row2_offset, row3, side) = self.layout().rows();
            let row1_offset = (units - row1.chars().count() as i32 * 2) / 2;
            self.keys.extend(row(0, units).chars(row1, row1_offset, KeyAction::Letter));
            self.keys.extend(row(1, units).chars(row2, row2_offset, KeyAction::Letter));
            let third = row(2, units);
            self.keys.push(third.key(0, side, KeyFace::Icon(Icon::Shift), KeyAction::Shift));
            self.keys.extend(third.chars(row3, side, KeyAction::Letter));
            self.keys.push(third.key(units - side, units, backspace.0, backspace.1));
        }
        // The bottom row is the same everywhere:
        // 123/ABC (8) · Globe (6) · Space (24) · ← (6) · → (6) · Search/Save (10)
        let symbols = if self.symbols { "ABC" } else { "123" };
        let bottom = row(3, 60);
        self.keys.extend([
            bottom.key(0, 8, KeyFace::Text(symbols), KeyAction::Symbols),
            bottom.key(8, 14, KeyFace::Icon(Icon::Globe), KeyAction::Language),
            bottom.key(14, 38, KeyFace::Space(self.layout().name()), KeyAction::Char(' ')),
            bottom.key(38, 44, KeyFace::Icon(Icon::ArrowLeft), KeyAction::Input(TextInput::Left)),
            bottom.key(44, 50, KeyFace::Icon(Icon::ArrowRight), KeyAction::Input(TextInput::Right)),
            bottom.key(50, 60, KeyFace::Submit, KeyAction::Input(TextInput::Submit)),
        ]);
        // The owner can lay it out again under a finger, as Search does when
        // it has found books: that touch goes on.
        for (key, was) in self.keys.iter_mut().zip(before) {
            if (key.rect, &key.action) == (was.rect, &was.action) {
                key.press = was.press;
            }
        }
        if self.list.as_ref().is_some_and(|list| list.of != (self.layouts.clone(), self.rect, screen)) {
            self.list = Some(LanguageList::new(&self.layouts, self.rect, screen, t));
        }
    }

    /// The languages that are on and the one used last, again: another
    /// keyboard may have changed them while this one was away.
    pub fn catch_up(&mut self, t: &Theme) {
        if let Some(store) = &self.store {
            let Self { layouts, language, .. } = Self::new(store);
            (self.layouts, self.language) = (layouts, language);
        }
        self.place(self.screen, t);
    }

    /// Whether the globe's list is open: then every touch is the keyboard's.
    pub fn is_listing(&self) -> bool {
        self.list.is_some()
    }

    /// The area the keyboard covers (when visible).
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// Snapshot of visible state that gestures can change without returning text input.
    pub fn visual_state(&self) -> KeyboardState {
        KeyboardState {
            visible: self.visible,
            layout: self.layout(),
            symbols: self.symbols,
            shift: self.shift,
            pressed: self.keys.iter().position(|k| k.press.is_down()),
            list: self
                .list
                .as_ref()
                .map(|list| (self.layouts.clone(), list.tiles.iter().position(|(_, tile)| tile.is_pressed()))),
        }
    }

    pub fn on_gesture(&mut self, g: &Gesture, t: &Theme) -> Option<TextInput> {
        self.on_gesture_at(g, t, Instant::now())
    }

    /// Handles a gesture only when the touch started inside the keyboard,
    /// leaving outside touches for the owner's own buttons (e.g. Cancel/Save).
    /// The globe's list is part of it, and so is all around the list.
    /// Returns `Some(input)` when the keyboard consumed the gesture, or `None`
    /// when the owner should route it to its own controls. A `Cancel` clears
    /// any pressed key and still returns `None` so the owner can cancel its
    /// controls too.
    pub fn on_gesture_inside(&mut self, g: &Gesture, t: &Theme) -> Option<Option<TextInput>> {
        if let Gesture::Down(p) = g {
            self.outside = self.is_outside(*p);
        }
        if self.outside {
            return None;
        }
        let input = self.on_gesture(g, t);
        if matches!(g, Gesture::Cancel(_)) {
            return None;
        }
        Some(input)
    }

    fn is_outside(&self, p: Point) -> bool {
        self.list.is_none() && !self.rect.contains(p)
    }

    /// Like `on_gesture`, with an explicit timestamp so Shift double-taps can be tested.
    pub fn on_gesture_at(&mut self, g: &Gesture, t: &Theme, now: Instant) -> Option<TextInput> {
        if let Gesture::Down(p) = g {
            self.outside = self.is_outside(*p);
        }
        if self.outside {
            return matches!(g, Gesture::Tap(_)).then_some(TextInput::Dismiss);
        }
        if self.list.is_some() {
            self.touch_list(g, t);
            return None;
        }
        let mut fired = None;
        for key in &mut self.keys {
            if let Some(ev) = key.press.on_gesture(g, key.hit) {
                fired = Some((ev, key.action.clone(), key.char(self.shift)));
            }
        }
        let (ev, action, ch) = fired?;
        match action {
            KeyAction::Backspace => match ev {
                PressEvent::Tap => {
                    self.shift_at = None;
                    Some(TextInput::Backspace)
                }
                PressEvent::LongPress => {
                    self.shift_at = None;
                    Some(TextInput::Clear)
                }
                PressEvent::LongPressEnd => None,
            },
            // A tap with only one language on has none to go to.
            KeyAction::Language if ev == PressEvent::LongPress || self.layouts.len() < 2 => {
                self.keys.iter_mut().for_each(|key| key.press = Press::default());
                self.list = Some(LanguageList::new(&self.layouts, self.rect, self.screen, t));
                None
            }
            _ if matches!(ev, PressEvent::LongPress) => None,
            KeyAction::Letter(_) | KeyAction::Char(_) => {
                self.shift_at = None;
                if self.shift == Shift::Once && matches!(action, KeyAction::Letter(_)) {
                    self.shift = Shift::Off;
                }
                ch.map(|ch| TextInput::Insert(ch.into()))
            }
            KeyAction::Input(input) => {
                self.shift_at = None;
                Some(input)
            }
            KeyAction::Language => {
                self.switch_to((self.language + 1) % self.layouts.len(), t);
                None
            }
            KeyAction::Shift => {
                match self.shift {
                    Shift::Off => {
                        self.shift = Shift::Once;
                        self.shift_at = Some(now);
                    }
                    Shift::Once => {
                        if self.shift_at.is_some_and(|at| now.saturating_duration_since(at) <= SHIFT_DOUBLE_TAP) {
                            self.shift = Shift::Locked;
                        } else {
                            self.shift = Shift::Off;
                        }
                        self.shift_at = None;
                    }
                    Shift::Locked => {
                        self.shift = Shift::Off;
                        self.shift_at = None;
                    }
                }
                None
            }
            KeyAction::Symbols => {
                self.set_symbols(!self.symbols);
                self.place(self.screen, t);
                None
            }
        }
    }

    /// Types letters in the layout at `language` from now on.
    fn switch_to(&mut self, language: usize, t: &Theme) {
        self.language = language;
        self.set_symbols(false);
        self.place(self.screen, t);
        if let Some(store) = &self.store {
            store.typed().set_keyboard(self.layout());
        }
    }

    fn touch_list(&mut self, g: &Gesture, t: &Theme) {
        let Some(list) = &mut self.list else { return };
        if let Gesture::Down(p) = g {
            list.outside = !list.panel.contains(*p);
        }
        let tapped = list
            .tiles
            .iter_mut()
            .filter_map(|(layout, tile)| (tile.on_gesture(g) == Some(PressEvent::Tap)).then_some(*layout))
            .last();
        if matches!(g, Gesture::Cancel(_)) || (list.outside && matches!(g, Gesture::Tap(_))) {
            self.list = None;
        } else if let Some(layout) = tapped {
            self.toggle(layout, t);
        }
    }

    /// Turns `layout` on, and types in it, or off; the last one stays on.
    fn toggle(&mut self, layout: KeyboardLayout, t: &Theme) {
        let on = !self.layouts.contains(&layout);
        if !on && self.layouts.len() < 2 {
            return;
        }
        let Some(store) = &self.store else { return };
        let saved = store.update_settings(|s| s.keyboard_layouts = with_layout(&s.keyboard_layouts, layout, on));
        if let Err(e) = saved {
            log::error!("saving keyboard layouts: {e:#}");
            return;
        }
        let current = if on { layout } else { self.layout() };
        self.layouts = store.settings().keyboard_layouts;
        let at = self.layouts.iter().position(|&l| l == current);
        if on || at.is_none() {
            self.switch_to(at.unwrap_or(0), t);
        } else {
            self.language = at.unwrap_or(0);
            self.place(self.screen, t);
        }
    }

    pub fn draw(&self, cx: &mut DrawCx) {
        // Without its keys the page is whole again under a question over it.
        if !self.visible || cx.bare {
            return;
        }
        cx.fill(self.rect, BAR);
        cx.cover_touches(self.rect);
        cx.panels.push(self.rect);
        cx.page_ends(self.rect.y);
        let submit = self.submit_label(cx.text, cx.l10n, cx.theme);
        for key in &self.keys {
            key.draw(cx, self.shift, &submit);
        }
        if let Some(list) = &self.list {
            list.draw(cx);
        }
    }

    /// The submit key's label: its own (or "Search"), shrunk as button labels
    /// are; one that doesn't fit even then, as a long translation of "Save"
    /// on a 6" screen, says "Done" instead.
    fn submit_label(&self, text: &mut TextRenderer, l10n: L10n, t: &Theme) -> Cow<'_, str> {
        let own = if self.submit.is_empty() { l10n.t("keyboard-search") } else { Cow::Borrowed(self.submit.as_ref()) };
        let Some(room) = self.keys.iter().find(|k| matches!(k.face, KeyFace::Submit)).map(|k| label_room(k.rect, t))
        else {
            return own;
        };
        let fits = |text: &mut TextRenderer, s: &str| {
            let style = shrink_to_fit(text, s, submit_style(t), room);
            text.width(s, style) <= room as f32
        };
        if fits(text, &own) { own } else { l10n.t("action-done") }
    }

    /// The submit key's label area and the width its label takes there, for
    /// `screens/fit_tests.rs`.
    #[cfg(test)]
    pub fn submit_fit(&self, text: &mut TextRenderer, l10n: L10n, t: &Theme) -> (Rect, i32) {
        let key = self.keys.iter().find(|k| matches!(k.face, KeyFace::Submit)).expect("placed with a submit key");
        let room = label_room(key.rect, t);
        let label = self.submit_label(text, l10n, t);
        let style = shrink_to_fit(text, &label, submit_style(t), room);
        let needed = text.width(&label, style).ceil() as i32;
        (Rect { w: room, ..key.rect.inset_xy(t.mm(LABEL_PAD_MM), 0) }, needed)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::geom::Point;

    fn key_center(k: &Keyboard, pred: impl Fn(&Key) -> bool) -> Point {
        k.keys.iter().find(|key| pred(key)).expect("key present").rect.center()
    }

    fn tap_at(k: &mut Keyboard, p: Point, t: &Theme, now: Instant) -> Option<TextInput> {
        assert!(k.on_gesture_at(&Gesture::Down(p), t, now).is_none());
        k.on_gesture_at(&Gesture::Tap(p), t, now)
    }

    /// The label a key shows now.
    fn shown(k: &Keyboard, key: &Key) -> Option<String> {
        match key.face {
            KeyFace::Text(s) => Some(s.into()),
            KeyFace::Char => key.char(k.shift).map(String::from),
            KeyFace::Space(language) => Some(language.into()),
            KeyFace::Icon(Icon::Shift) => Some("⇧".into()),
            KeyFace::Icon(Icon::Backspace) => Some("⌫".into()),
            KeyFace::Icon(_) => None,
            KeyFace::Submit => Some(if k.submit.is_empty() {
                crate::i18n::L10n::default().t("keyboard-search").into_owned()
            } else {
                k.submit.to_string()
            }),
        }
    }

    fn tap_label(k: &mut Keyboard, label: &str, t: &Theme, now: Instant) -> Option<TextInput> {
        let p = key_center(k, |key| shown(k, key).as_deref() == Some(label));
        tap_at(k, p, t, now)
    }

    /// A keyboard typing in `layouts`, that saves nothing.
    fn typing_in(layouts: &[KeyboardLayout]) -> Keyboard {
        Keyboard { layouts: fix_keyboard_layouts(layouts.iter().copied()), ..Keyboard::default() }
    }

    fn tap_globe(k: &mut Keyboard, t: &Theme, now: Instant) -> Option<TextInput> {
        let p = key_center(k, |key| matches!(key.face, KeyFace::Icon(Icon::Globe)));
        tap_at(k, p, t, now)
    }

    #[test]
    fn touch_entry_switches_layout_edits_and_submits() {
        let t = Theme::for_dpi(300);
        let t0 = Instant::now();
        use KeyboardLayout::{Da, En, Ru};
        let mut k = typing_in(&[Ru, En, Da]);
        k.place(Rect::new(0, 0, 1272, 1696), &t);

        assert_eq!(tap_label(&mut k, "q", &t, t0), Some(TextInput::Insert("q".into())));
        // Globe goes in `ALL`'s order, whatever order they were given in: Danish.
        assert_eq!(tap_globe(&mut k, &t, t0), None);
        assert_eq!(tap_label(&mut k, "ø", &t, t0), Some(TextInput::Insert("ø".into())));
        assert_eq!(tap_label(&mut k, "Dansk", &t, t0), Some(TextInput::Insert(" ".into())));

        // Then Russian.
        assert_eq!(tap_globe(&mut k, &t, t0), None);
        assert_eq!(tap_label(&mut k, "ё", &t, t0), Some(TextInput::Insert("ё".into())));
        assert_eq!(tap_label(&mut k, "ъ", &t, t0), Some(TextInput::Insert("ъ".into())));
        // Space shows current language and inserts a space.
        assert_eq!(tap_label(&mut k, "Русский", &t, t0), Some(TextInput::Insert(" ".into())));

        // Shift once: capitalises one letter, then returns to lowercase.
        assert_eq!(tap_label(&mut k, "⇧", &t, t0), None);
        assert_eq!(k.shift, Shift::Once);
        assert_eq!(tap_label(&mut k, "Г", &t, t0), Some(TextInput::Insert("Г".into())));
        assert_eq!(k.shift, Shift::Off);
        assert_eq!(tap_label(&mut k, "г", &t, t0), Some(TextInput::Insert("г".into())));

        // Backspace tap vs long-press clear.
        assert_eq!(tap_label(&mut k, "⌫", &t, t0), Some(TextInput::Backspace));
        let bs = key_center(&k, |key| matches!(key.action, KeyAction::Backspace));
        assert!(k.on_gesture_at(&Gesture::Down(bs), &t, t0).is_none());
        assert_eq!(k.on_gesture_at(&Gesture::LongPress(bs), &t, t0), Some(TextInput::Clear));
        assert_eq!(k.on_gesture_at(&Gesture::End(bs), &t, t0), None);

        // Submit label and custom submit label.
        assert_eq!(tap_label(&mut k, "Search", &t, t0), Some(TextInput::Submit));
        k.set_submit("Save");
        k.place(k.screen, &t);
        assert_eq!(tap_label(&mut k, "Save", &t, t0), Some(TextInput::Submit));

        // Tap outside dismisses.
        let p = Point::new(500, 100);
        k.on_gesture_at(&Gesture::Down(p), &t, t0);
        assert_eq!(k.on_gesture_at(&Gesture::Tap(p), &t, t0), Some(TextInput::Dismiss));
    }

    #[test]
    fn shift_once_caps_lock_and_resets() {
        let t = Theme::for_dpi(300);
        let t0 = Instant::now();
        let mut k = typing_in(&KeyboardLayout::ALL);
        k.place(Rect::new(0, 0, 1272, 1696), &t);

        // Slow second tap (> 400 ms) turns Shift off instead of locking.
        tap_label(&mut k, "⇧", &t, t0);
        assert_eq!(k.shift, Shift::Once);
        tap_label(&mut k, "⇧", &t, t0 + Duration::from_millis(500));
        assert_eq!(k.shift, Shift::Off);

        // Double tap within 400 ms engages Caps Lock and stays on across letters.
        tap_label(&mut k, "⇧", &t, t0);
        tap_label(&mut k, "⇧", &t, t0 + Duration::from_millis(200));
        assert_eq!(k.shift, Shift::Locked);
        assert_eq!(tap_label(&mut k, "A", &t, t0 + Duration::from_millis(300)), Some(TextInput::Insert("A".into())));
        assert_eq!(k.shift, Shift::Locked);
        assert_eq!(tap_label(&mut k, "B", &t, t0 + Duration::from_millis(400)), Some(TextInput::Insert("B".into())));
        assert_eq!(k.shift, Shift::Locked);

        // Tapping Shift while locked turns it off.
        tap_label(&mut k, "⇧", &t, t0 + Duration::from_millis(500));
        assert_eq!(k.shift, Shift::Off);

        // Switching language or symbols turns Shift off.
        tap_label(&mut k, "⇧", &t, t0);
        assert_eq!(k.shift, Shift::Once);
        tap_globe(&mut k, &t, t0);
        assert_eq!(k.shift, Shift::Off);

        tap_label(&mut k, "⇧", &t, t0);
        tap_label(&mut k, "⇧", &t, t0 + Duration::from_millis(100));
        assert_eq!(k.shift, Shift::Locked);
        tap_label(&mut k, "123", &t, t0 + Duration::from_millis(200));
        assert_eq!(k.shift, Shift::Off);
        assert!(k.symbols);
        assert_eq!(tap_label(&mut k, "⌫", &t, t0 + Duration::from_millis(300)), Some(TextInput::Backspace));
    }

    #[test]
    fn shift_gives_one_character_capitals_only() {
        let t = Theme::for_dpi(300);
        let t0 = Instant::now();
        let mut k = typing_in(&[KeyboardLayout::De]);
        k.place(Rect::new(0, 0, 1272, 1696), &t);
        tap_label(&mut k, "⇧", &t, t0);
        let labels = |k: &Keyboard| k.keys.iter().filter_map(|key| shown(k, key)).collect::<Vec<_>>();
        assert!(labels(&k).contains(&"Ü".to_owned()));
        // ß has no one-character capital ("SS"), so it stays ß, and still
        // uses up the one shifted letter.
        assert_eq!(tap_label(&mut k, "ß", &t, t0), Some(TextInput::Insert("ß".into())));
        assert_eq!(k.shift, Shift::Off);
        assert_eq!(tap_label(&mut k, "ü", &t, t0), Some(TextInput::Insert("ü".into())));
        tap_label(&mut k, "⇧", &t, t0);
        assert_eq!(tap_label(&mut k, "Ü", &t, t0), Some(TextInput::Insert("Ü".into())));
        assert!(labels(&k).contains(&"ü".to_owned()), "lowercase again after one letter");
    }

    /// The tile of `layout` in the open list.
    fn tile(k: &Keyboard, layout: KeyboardLayout) -> (Point, bool) {
        let list = k.list.as_ref().expect("the list is open");
        let tile = &list.tiles.iter().find(|(l, _)| *l == layout).unwrap().1;
        (tile.rect().center(), tile.on)
    }

    #[test]
    fn the_globe_goes_through_the_languages_that_are_on_and_lists_them_all() {
        use KeyboardLayout::{Da, En, Uk};
        let t = Theme::for_dpi(300);
        let t0 = Instant::now();
        let screen = Rect::new(0, 0, 1236, 1648);
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().into());
        let mut k = Keyboard::new(&store);
        k.place(screen, &t);
        assert_eq!((k.layouts(), k.layout()), (&[En][..], En), "English alone by default");

        // With one on, a tap has nowhere to go: it lists them.
        tap_globe(&mut k, &t, t0);
        assert_eq!(k.list.as_ref().unwrap().tiles.len(), 10);
        let (english, on) = tile(&k, En);
        assert!(on && !tile(&k, Uk).1);
        tap_at(&mut k, english, &t, t0);
        assert_eq!(k.layouts(), [En], "the last one stays on");
        // One turned on is typed in at once, and saved where Settings has it.
        let ukrainian = tile(&k, Uk).0;
        tap_at(&mut k, ukrainian, &t, t0);
        assert!(k.layout() == Uk && tile(&k, Uk).1);
        assert_eq!(store.settings().keyboard_layouts, [En, Uk]);
        // A tap beside the list, on a key too, only closes it.
        let q = key_center(&k, |key| matches!(key.face, KeyFace::Submit));
        assert_eq!(tap_at(&mut k, q, &t, t0), None);
        assert!(k.list.is_none());

        // With two on, a tap goes to the next and a hold lists them. Lifting
        // the finger that held leaves the list open.
        store.update_settings(|s| s.keyboard_layouts = vec![En, Da, Uk]).unwrap();
        let mut k = Keyboard::new(&store);
        k.place(screen, &t);
        let mut seen = vec![k.layout()];
        for _ in 0..3 {
            tap_globe(&mut k, &t, t0);
            seen.push(k.layout());
        }
        assert_eq!(seen, [Uk, En, Da, Uk], "from the one typed in last");
        let globe = key_center(&k, |key| key.action == KeyAction::Language);
        for g in [Gesture::Down(globe), Gesture::LongPress(globe), Gesture::End(globe)] {
            assert_eq!(k.on_gesture_inside(&g, &t), Some(None));
        }
        // Turning off the one typed in goes to the first.
        let ukrainian = tile(&k, Uk).0;
        for g in [Gesture::Down(ukrainian), Gesture::Tap(ukrainian)] {
            assert_eq!(k.on_gesture_inside(&g, &t), Some(None), "above the keyboard, but its own");
        }
        assert_eq!((k.layouts(), k.layout()), (&[En, Da][..], En));
    }

    #[test]
    fn it_opens_in_the_language_used_last_after_a_restart() {
        use KeyboardLayout::{De, En, Ru};
        let t = Theme::for_dpi(300);
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path().into());
        store.update_settings(|s| s.keyboard_layouts = vec![En, De, Ru]).unwrap();
        let mut k = Keyboard::new(&store);
        k.place(Rect::new(0, 0, 1236, 1648), &t);
        tap_globe(&mut k, &t, Instant::now());
        store.typed().flush();
        // Another keyboard changes it: one that was put away follows.
        let mut other = Keyboard::new(&store);
        other.place(Rect::new(0, 0, 1236, 1648), &t);
        tap_globe(&mut other, &t, Instant::now());
        k.catch_up(&t);
        assert_eq!(k.layout(), Ru);
        for _ in 0..2 {
            tap_globe(&mut k, &t, Instant::now());
        }
        store.typed().flush();

        let store = Store::at(dir.path().into());
        assert_eq!(Keyboard::new(&store).layout(), De);
        store.update_settings(|s| s.keyboard_layouts = vec![En, Ru]).unwrap();
        assert_eq!(Keyboard::new(&store).layout(), En, "German is off now");
    }

    /// The list stands on the keyboard, whole, on every screen, also over
    /// Search's taller one.
    #[test]
    fn the_list_of_languages_fits_above_the_keyboard() {
        for (w, h, dpi) in SCREENS {
            let t = Theme::for_dpi(dpi);
            let screen = Rect::new(0, 0, w, h);
            let mut k = typing_in(&[]);
            k.set_head(t.sizes.strip_h);
            k.place(screen, &t);
            let list = LanguageList::new(k.layouts(), k.rect(), screen, &t);
            assert_eq!(list.panel.rect().bottom(), k.rect().y);
            let tiles: Vec<Rect> = list.tiles.iter().map(|(_, tile)| tile.rect()).collect();
            for (i, tile) in tiles.iter().enumerate() {
                assert!(list.panel.content().contains_rect(tile), "{w}x{h}: {tile:?}");
                assert_eq!(tile.h, t.target);
                assert!(!(1..t.sizes.status_h).contains(&list.panel.rect().y), "{w}x{h}: cuts the clock");
                assert!(tiles[..i].iter().all(|other| other.inset(-t.sizes.gap + 1).intersect(tile).is_none()));
            }
        }
        let t = Theme::for_dpi(300);
        let k = Rect::new(0, 1032, 1236, 616);
        let list = LanguageList::new(&[], k, Rect::new(0, 0, 1236, 1648), &t);
        assert_eq!(list.panel.rect(), Rect::new(0, 356, 620, 676), "as designed");
        assert_eq!(list.tiles[1].1.rect(), Rect::new(316, 428, 278, 106));
    }

    const SCREENS: [(i32, i32, u32); 6] =
        [(1236, 1648, 300), (1272, 1696, 300), (600, 800, 167), (1648, 1236, 300), (1696, 1272, 300), (800, 600, 167)];

    #[test]
    fn layouts_have_usable_nonoverlapping_keys_and_their_whole_alphabet() {
        let latin = || ('a'..='z').collect::<String>();
        let alphabet = |layout| match layout {
            KeyboardLayout::En => latin(),
            KeyboardLayout::De => latin() + "äöüß",
            KeyboardLayout::Es => latin() + "ñáéíóúü",
            KeyboardLayout::Da | KeyboardLayout::No => latin() + "æøå",
            KeyboardLayout::Sv => latin() + "åäö",
            KeyboardLayout::Ru => ('а'..='я').chain(['ё']).collect(),
            KeyboardLayout::Uk => "абвгґдеєжзиіїйклмнопрстуфхцчшщьюя".into(),
            KeyboardLayout::Ar => "ابتثجحخدذرزسشصضطظعغفقكلمنهويءئؤىة".into(),
            KeyboardLayout::He => ('א'..='ת').collect(),
        };
        let alone = KeyboardLayout::ALL.map(|l| [l]);
        let sets: Vec<&[KeyboardLayout]> =
            std::iter::once(&KeyboardLayout::ALL[..]).chain(alone.iter().map(|l| &l[..])).collect();
        for (w, h, dpi) in SCREENS {
            let t = Theme::for_dpi(dpi);
            for (layouts, language, symbols) in
                sets.iter().flat_map(|&set| (0..set.len()).map(move |i| (set, i, false)).chain([(set, 0, true)]))
            {
                let mut k = typing_in(layouts);
                k.language = language;
                k.symbols = symbols;
                k.place(Rect::new(0, 0, w, h), &t);
                let language = k.layout();
                assert!(k.keys.iter().any(|key| key.action == KeyAction::Language), "{layouts:?}");
                let bottom: Vec<_> = k.keys.iter().filter(|key| key.rect.y == k.keys.last().unwrap().rect.y).collect();
                let span = bottom.last().unwrap().rect.right() - bottom[0].rect.x;
                let gaps = t.sizes.gap * (bottom.len() as i32 - 1);
                let widths: i32 = bottom.iter().map(|key| key.rect.w).sum();
                assert!((span - gaps - widths).abs() <= 1, "{w}x{h} {layouts:?}: bottom row has a hole");
                assert!(k.rect.y > t.top_bar + 2 * t.target + t.mm(10.0), "{w}x{h} {language:?} sym={symbols}");
                let rows: BTreeSet<i32> = k.keys.iter().map(|key| key.rect.y).collect();
                assert_eq!(rows.len(), 4, "{w}x{h} {language:?} sym={symbols} should have 4 rows");
                for (i, key) in k.keys.iter().enumerate() {
                    assert_eq!(key.rect.h, t.target, "{w}x{h}: 9 mm key height");
                    assert!(key.rect.w >= t.mm(6.2), "{w}x{h} {language:?}: width {} < 6.2 mm", key.rect.w);
                    assert!(!matches!(key.face, KeyFace::Text("Clear" | "Hide")), "Clear and Hide are removed");
                    for other in &k.keys[i + 1..] {
                        // At least a gap apart, but for a pixel of rounding.
                        assert!(key.rect.inset(1 - t.sizes.gap).intersect(&other.rect.inset(1)).is_none());
                        assert!(key.hit.intersect(&other.hit).is_none());
                    }
                }
                if !symbols {
                    for ch in alphabet(language).chars() {
                        let has = |key: &Key| key.action == KeyAction::Letter(ch);
                        assert!(k.keys.iter().any(has), "{language:?} lacks {ch}");
                    }
                } else {
                    for ch in "1234567890-_'\".,:;!?()/&+@#$%=".chars() {
                        assert!(k.keys.iter().any(|key| key.action == KeyAction::Char(ch)), "symbols lack {ch}");
                    }
                }
            }
        }
    }

    #[test]
    fn on_gesture_inside_clears_press_on_drag_and_cancel() {
        let t = Theme::for_dpi(300);
        let mut k = Keyboard::default();
        k.place(Rect::new(0, 0, 1272, 1696), &t);

        let q = key_center(&k, |key| key.action == KeyAction::Letter('q'));
        let outside = Point::new(500, 100);

        // Press a key, then drag outside the keyboard rect: the press clears and is consumed.
        assert_eq!(k.on_gesture_inside(&Gesture::Down(q), &t), Some(None));
        assert!(k.keys.iter().any(|key| key.press.is_down()));
        assert_eq!(k.on_gesture_inside(&Gesture::Move(outside), &t), Some(None));
        assert!(!k.keys.iter().any(|key| key.press.is_down()));
        assert_eq!(k.on_gesture_inside(&Gesture::End(outside), &t), Some(None));

        // Cancel (e.g. sleep or USB) clears any held key and returns None so the owner cancels too.
        assert_eq!(k.on_gesture_inside(&Gesture::Down(q), &t), Some(None));
        assert!(k.keys.iter().any(|key| key.press.is_down()));
        assert_eq!(k.on_gesture_inside(&Gesture::Cancel(Point::default()), &t), None);
        assert!(!k.keys.iter().any(|key| key.press.is_down()));

        // A touch starting outside is left to the owner even if dragged onto the keyboard.
        assert_eq!(k.on_gesture_inside(&Gesture::Down(outside), &t), None);
        assert_eq!(k.on_gesture_inside(&Gesture::Move(q), &t), None);
        assert_eq!(k.on_gesture_inside(&Gesture::End(q), &t), None);
        assert!(!k.keys.iter().any(|key| key.press.is_down()));
    }

    #[test]
    fn arabic_and_hebrew_typing_shifted_alternates_and_globe_cycling() {
        let t = Theme::for_dpi(300);
        let t0 = Instant::now();
        use KeyboardLayout::{Ar, En, He};

        assert_eq!(fix_keyboard_layouts([He, Ar, En, Ar]), [En, Ar, He]);

        let mut k = typing_in(&[He, En, Ar]);
        k.place(Rect::new(0, 0, 1272, 1696), &t);

        // Starts in English, then Globe cycles En -> Ar -> He -> En.
        assert_eq!(k.layout(), En);
        tap_globe(&mut k, &t, t0);
        assert_eq!(k.layout(), Ar);
        assert_eq!(tap_label(&mut k, "العربية", &t, t0), Some(TextInput::Insert(" ".into())));
        assert_eq!(tap_label(&mut k, "ش", &t, t0), Some(TextInput::Insert("ش".into())));
        assert_eq!(tap_label(&mut k, "ا", &t, t0), Some(TextInput::Insert("ا".into())));

        // Shift once gives Arabic hamza/tashkeel alternates, then resets.
        tap_label(&mut k, "⇧", &t, t0);
        assert_eq!(k.shift, Shift::Once);
        assert_eq!(tap_label(&mut k, "أ", &t, t0), Some(TextInput::Insert("أ".into())));
        assert_eq!(k.shift, Shift::Off);
        assert_eq!(tap_label(&mut k, "ا", &t, t0), Some(TextInput::Insert("ا".into())));

        // Shift locked lets multiple tashkeel/hamza alternates be typed.
        tap_label(&mut k, "⇧", &t, t0);
        tap_label(&mut k, "⇧", &t, t0 + Duration::from_millis(100));
        assert_eq!(k.shift, Shift::Locked);
        assert_eq!(
            tap_label(&mut k, "\u{064E}", &t, t0 + Duration::from_millis(200)),
            Some(TextInput::Insert("\u{064E}".into()))
        );
        assert_eq!(tap_label(&mut k, "إ", &t, t0 + Duration::from_millis(300)), Some(TextInput::Insert("إ".into())));
        assert_eq!(tap_label(&mut k, "آ", &t, t0 + Duration::from_millis(400)), Some(TextInput::Insert("آ".into())));
        assert_eq!(k.shift, Shift::Locked);

        // Globe cycles to Hebrew and resets Shift.
        tap_globe(&mut k, &t, t0 + Duration::from_millis(500));
        assert_eq!(k.layout(), He);
        assert_eq!(k.shift, Shift::Off);
        assert_eq!(tap_label(&mut k, "עברית", &t, t0), Some(TextInput::Insert(" ".into())));
        assert_eq!(tap_label(&mut k, "ש", &t, t0), Some(TextInput::Insert("ש".into())));
        assert_eq!(tap_label(&mut k, "ם", &t, t0), Some(TextInput::Insert("ם".into())));

        // Globe wraps back to English.
        tap_globe(&mut k, &t, t0);
        assert_eq!(k.layout(), En);
    }
}
