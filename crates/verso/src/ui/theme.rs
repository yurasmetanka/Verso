//! Verso's look: grays, type scale, spacing and sizes. Defined in millimetres
//! and points and converted for the screen's density,
//! so the same design works on any e-reader.

use crate::gfx::{Family, TextStyle, Weight};

// Grays, all exact steps of the panel's 16-level scale (multiples of 0x11),
// so they show without dithering.
/// Text, icons, borders, pressed fills.
pub const INK: u8 = 0x00;
/// Solid dark area fills (selected, pressed, "on"). Never 0: i.MX partial
/// refreshes skip pixels whose value is unchanged, so book text under a pure
/// black fill ghosts through it and erodes when it closes. Text, icons and
/// borders stay `INK`.
pub const INK_FILL: u8 = 0x22;
/// Secondary text: authors, values, labels.
pub const INK2: u8 = 0x55;
/// Disabled text, page counts.
pub const INK3: u8 = 0x99;
/// Dividers, slider tracks.
pub const LINE: u8 = 0xbb;
/// Subtle fills (e.g. keyboard function keys).
pub const FILL: u8 = 0xee;
/// Background.
pub const PAPER: u8 = 0xff;
/// The flat offset behind pop-up menus.
pub const SHADOW: u8 = 0x88;

// The redesign's grays (shared parts in `widgets`: status bar, bottom bar,
// side panels and what sits on them). Pages that haven't moved to it keep the
// ones above. Its black fills are `INK_FILL` too.
/// Status bar, bottom bar, side panels, page buttons. Never a whole page.
pub const BAR: u8 = 0xcc;
/// Second lines on paper and bar: author, chapter, time left, counts.
pub const INK_SOFT: u8 = 0x44;
/// Things that are off or have nowhere to go: "Auto" when off, an arrow on
/// the last page. Never text people need to read.
pub const INK_OFF: u8 = 0x88;
/// The empty part of a progress bar or level line on paper.
pub const TRACK: u8 = 0xbb;
/// The empty part of a progress bar on `BAR`.
pub const TRACK_ON_BAR: u8 = 0x88;

/// Every size in pixels for one screen density.
#[derive(Clone, Debug)]
pub struct Theme {
    pub dpi: f32,

    /// The redesign's text styles and sizes.
    pub text: TextStyles,
    pub sizes: Sizes,

    /// 6.5 pt: footer, status, small values.
    pub caption: TextStyle,
    /// 7.5 pt: titles under covers, second lines in list rows.
    pub small: TextStyle,
    /// 8.5 pt: list rows, labels.
    pub body: TextStyle,
    /// Dictionary prose: 9 pt Literata; headwords: 11 pt SemiBold.
    pub dictionary_body: TextStyle,
    pub dictionary_headword: TextStyle,
    /// Per nesting level, capped at four levels by the lookup screen (2.5 mm).
    pub dictionary_indent: i32,
    /// 8.5 pt SemiBold: buttons.
    pub button: TextStyle,
    /// 10 pt SemiBold: section and sheet titles.
    pub heading: TextStyle,
    /// 13 pt Literata SemiBold: screen titles.
    pub title: TextStyle,
    /// 6.5 pt SemiBold, UPPERCASE, +8% letter spacing: section labels.
    pub section: TextStyle,

    /// Left and right edge of every screen except the reader page (5 mm).
    pub margin: i32,
    /// Minimum touch target (9 mm).
    pub target: i32,
    pub top_bar: i32,
    pub row: i32,
    /// A list row with a second line.
    pub row2: i32,
    pub button_h: i32,
    pub icon: i32,
    pub icon_small: i32,
    /// Dividers (0.25 mm).
    pub hairline: i32,
    /// Buttons, sheets, the top bar edge (0.35 mm).
    pub border: i32,
    pub radius: f32,
    pub radius_sheet: f32,
}

/// A text style and the height of a line in it, for stacking lines.
#[derive(Clone, Copy, Debug)]
pub struct LineStyle {
    pub style: TextStyle,
    pub line: i32,
}

/// The redesign's text styles. Two weights: Regular, and SemiBold for the
/// first line of anything. Use them as they are: a text that doesn't fit gets
/// a shorter form (`widgets::first_fitting`), never a smaller size.
#[allow(dead_code)] // some are for pages still to be redesigned
#[derive(Clone, Debug)]
pub struct TextStyles {
    /// 14.4 pt Literata: the current book on Home.
    pub book_title: LineStyle,
    /// 11.5 pt Literata: page titles.
    pub page_title: LineStyle,
    /// 13 pt Literata, in Regular: the sentence that opens a page of Stats,
    /// with what matters in SemiBold.
    pub sentence: LineStyle,
    /// 31.7 and 13.2 pt Literata: a page's one large number, and its unit.
    pub total: LineStyle,
    pub total_unit: LineStyle,
    /// Light and warmth numbers, in Literata: 15.4, 11 and 9.6 pt.
    pub level_large: LineStyle,
    pub level: LineStyle,
    pub level_small: LineStyle,
    /// 8.6 pt SemiBold: a book in a row.
    pub row_title: LineStyle,
    /// 8.2 pt SemiBold: the reading bar's first line.
    pub bar_title: LineStyle,
    /// 7.7 pt SemiBold: the current-book strip.
    pub strip_title: LineStyle,
    /// 9.1 pt Literata: a passage of the book in Notes.
    pub quote: LineStyle,
    /// 7.7 pt.
    pub author: LineStyle,
    /// 7.2 pt: choice buttons.
    pub option: LineStyle,
    /// 7 pt: second lines.
    pub detail: LineStyle,
    /// 7 pt: a tile's label under its icon.
    pub tile_label: LineStyle,
    /// 8 pt: a full-width tile's label beside its icon.
    pub tile_wide: LineStyle,
    /// 6.7 pt: bottom bar buttons.
    pub nav_label: LineStyle,
    /// 6.5 pt: the status bar, headings in panels.
    pub status: LineStyle,
    /// 6.2 pt, SemiBold when on: the word Auto. Nothing is smaller.
    pub auto_on: LineStyle,
    pub auto_off: LineStyle,
}

/// The redesign's sizes, in pixels for the screen's density. The pixels in
/// the comments are the design's, at 300 dpi.
#[allow(dead_code)] // some are for pages still to be redesigned
#[derive(Clone, Debug)]
pub struct Sizes {
    /// Between tiles, columns and bottom bar buttons (12).
    pub gap: i32,
    /// Inside panels and the bottom bar, from the edge to the buttons (26).
    pub pad_panel: i32,
    /// Between a small cover and the text beside it (36).
    pub gap_row: i32,
    /// Left and right margin of every page (48).
    pub margin_page: i32,
    /// Left and right inside the reading bar (60).
    pub pad_reading_bar: i32,
    /// Every button with a fill (22).
    pub radius_tile: i32,
    /// The free corners of a panel (36).
    pub radius_panel: i32,
    /// The inward curve where a panel meets a bar (28).
    pub radius_join: i32,
    /// The status bar, the same on every page (47).
    pub status_h: i32,
    /// The bottom bar with only its four buttons (164).
    pub nav_bar_h: i32,
    /// The reading bar, and the bottom bar with a strip above its buttons (276).
    pub reading_bar_h: i32,
    /// A bottom bar button, a full-width tile, a cell of a light column (124).
    pub nav_h: i32,
    /// A tile in the book menu or a held book's menu (144).
    pub tile_h: i32,
    /// A tile in quick settings (136).
    pub tile_h_quick: i32,
    /// A tile in a two-column panel (156).
    pub tile_w: i32,
    /// A book row on Home (212).
    pub row_h: i32,
    /// A book row in the library list (150).
    pub list_row_h: i32,
    /// The current-book strip (112).
    pub strip_h: i32,
    /// Icons in tiles and the bottom bar (52).
    pub icon: i32,
    /// Icons beside a number or a title (44).
    pub icon_small: i32,
    /// Progress bars and level lines (8).
    pub bar_line: i32,
    /// Lines between rows (2).
    pub divider: i32,
    /// The ring around the book whose menu is open (6).
    pub ring: i32,
    /// From the top of the screen to a page's title (50) and its content (164).
    pub title_y: i32,
    pub content_y: i32,
}

impl LineStyle {
    /// How far the middle of the capitals lies below the middle of the line.
    /// The redesign's lines are set by their fonts' ascent and descent:
    /// Inter's capitals are centred in them, Literata's sit lower.
    pub fn drop(&self) -> i32 {
        let share = if self.style.family == Family::Serif { 0.085 } else { 0.0 };
        (self.style.size * share).round() as i32
    }
}

impl Theme {
    pub fn for_dpi(dpi: u32) -> Self {
        let dpi = dpi as f32;
        let mm = |v: f32| (v * dpi / 25.4).round() as i32;
        let pt = |v: f32| (v * dpi / 72.0).round();
        let sans = |size: f32| TextStyle::new(pt(size), Weight::Regular, Family::Sans);
        // The redesign gives a size and a line height, both in points.
        let text = |size: f32, line: f32, weight, family| LineStyle {
            style: TextStyle::new(pt(size), weight, family),
            line: pt(line) as i32,
        };
        let regular = |size, line| text(size, line, Weight::Regular, Family::Sans);
        let semibold = |size, line| text(size, line, Weight::SemiBold, Family::Sans);
        let serif = |size, line| text(size, line, Weight::SemiBold, Family::Serif);
        Self {
            dpi,
            text: TextStyles {
                book_title: serif(14.4, 17.3),
                page_title: serif(11.5, 15.4),
                sentence: text(13.0, 17.3, Weight::Regular, Family::Serif),
                total: serif(31.7, 31.7),
                total_unit: serif(13.2, 13.2),
                level_large: serif(15.4, 16.3),
                level: serif(11.0, 13.4),
                level_small: serif(9.6, 11.5),
                row_title: semibold(8.6, 11.5),
                bar_title: semibold(8.2, 10.6),
                strip_title: semibold(7.7, 10.1),
                quote: text(9.1, 13.9, Weight::Regular, Family::Serif),
                author: regular(7.7, 10.6),
                option: regular(7.2, 9.1),
                detail: regular(7.0, 9.6),
                tile_label: regular(7.0, 8.2),
                tile_wide: regular(8.0, 9.6),
                nav_label: regular(6.7, 8.2),
                status: regular(6.5, 8.2),
                auto_on: semibold(6.2, 7.2),
                auto_off: regular(6.2, 7.2),
            },
            sizes: Sizes {
                gap: mm(1.0),
                pad_panel: mm(2.2),
                gap_row: mm(3.05),
                margin_page: mm(4.1),
                pad_reading_bar: mm(5.1),
                radius_tile: mm(1.9),
                radius_panel: mm(3.05),
                radius_join: mm(2.4),
                status_h: mm(4.0),
                nav_bar_h: mm(13.9),
                reading_bar_h: mm(23.4),
                nav_h: mm(10.5),
                tile_h: mm(12.2),
                tile_h_quick: mm(11.5),
                tile_w: mm(13.2),
                row_h: mm(17.95),
                list_row_h: mm(12.7),
                strip_h: mm(9.5),
                icon: mm(4.4),
                icon_small: mm(3.7),
                bar_line: mm(0.7).max(1),
                divider: mm(0.2).max(1),
                ring: mm(0.5).max(1),
                title_y: mm(4.25),
                content_y: mm(13.9),
            },
            caption: sans(6.5),
            small: sans(7.5),
            body: sans(8.5),
            dictionary_body: TextStyle::new(pt(9.0), Weight::Regular, Family::Serif),
            dictionary_headword: TextStyle::new(pt(11.0), Weight::SemiBold, Family::Serif),
            dictionary_indent: mm(2.5),
            button: sans(8.5).weight(Weight::SemiBold),
            heading: sans(10.0).weight(Weight::SemiBold),
            title: TextStyle::new(pt(13.0), Weight::SemiBold, Family::Serif),
            section: sans(6.5).weight(Weight::SemiBold).gray(INK2).tracking(0.08),
            margin: mm(5.0),
            target: mm(9.0),
            top_bar: mm(13.0),
            row: mm(12.0),
            row2: mm(15.0),
            button_h: mm(10.0),
            icon: mm(5.0),
            icon_small: mm(3.5),
            hairline: mm(0.25).max(1),
            border: mm(0.35).max(1),
            radius: (1.5 * dpi / 25.4).round(),
            radius_sheet: (3.0 * dpi / 25.4).round(),
        }
    }

    /// This theme with dictionary prose at `pt` points and its headwords 2 pt
    /// larger, as at the default 9 pt. Everything else stays.
    pub fn with_dictionary_size(&self, pt: i32) -> Self {
        Self {
            dictionary_body: self.dictionary_body.size(self.pt(pt as f32)),
            dictionary_headword: self.dictionary_headword.size(self.pt((pt + 2) as f32)),
            ..self.clone()
        }
    }

    /// Millimetres to pixels.
    pub fn mm(&self, v: f32) -> i32 {
        (v * self.dpi / 25.4).round() as i32
    }

    /// Typographic points to pixels.
    pub fn pt(&self, v: f32) -> f32 {
        (v * self.dpi / 72.0).round()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_at_300_dpi_match_the_design() {
        let t = Theme::for_dpi(300);
        assert_eq!(t.margin, 59);
        assert_eq!(t.target, 106);
        assert_eq!(t.top_bar, 154);
        assert_eq!(t.row, 142);
        assert_eq!(t.button_h, 118);
        assert_eq!(t.icon, 59);
        assert_eq!(t.hairline, 3);
        assert_eq!(t.border, 4);
        assert_eq!(t.caption.size, 27.0);
        assert_eq!(t.body.size, 35.0);
        assert_eq!(t.title.size, 54.0);
    }

    /// Every size and style of the redesign, against the pixels in its handoff.
    #[test]
    fn redesign_sizes_at_300_dpi_match_the_handoff() {
        let t = Theme::for_dpi(300);
        let (s, x) = (&t.sizes, &t.text);
        let sizes = [
            (s.gap, 12),
            (s.pad_panel, 26),
            (s.gap_row, 36),
            (s.margin_page, 48),
            (s.pad_reading_bar, 60),
            (s.radius_tile, 22),
            (s.radius_panel, 36),
            (s.radius_join, 28),
            (s.status_h, 47),
            (s.nav_bar_h, 164),
            (s.reading_bar_h, 276),
            (s.nav_h, 124),
            (s.tile_h, 144),
            (s.tile_h_quick, 136),
            (s.tile_w, 156),
            (t.target, 106),
            (s.row_h, 212),
            (s.list_row_h, 150),
            (s.strip_h, 112),
            (s.icon, 52),
            (s.icon_small, 44),
            (s.bar_line, 8),
            (s.divider, 2),
            (s.ring, 6),
            (s.title_y, 50),
            (s.content_y, 164),
        ];
        for (i, (got, want)) in sizes.into_iter().enumerate() {
            assert_eq!(got, want, "size {i}");
        }
        let styles = [
            (x.book_title, 60, 72),
            (x.page_title, 48, 64),
            (x.level_large, 64, 68),
            (x.level, 46, 56),
            (x.level_small, 40, 48),
            (x.row_title, 36, 48),
            (x.bar_title, 34, 44),
            (x.strip_title, 32, 42),
            (x.author, 32, 44),
            (x.option, 30, 38),
            (x.detail, 29, 40),
            (x.tile_label, 29, 34),
            (x.tile_wide, 33, 40),
            (x.nav_label, 28, 34),
            (x.status, 27, 34),
            (x.auto_on, 26, 30),
            (x.auto_off, 26, 30),
        ];
        for (i, (got, size, line)) in styles.into_iter().enumerate() {
            assert_eq!((got.style.size as i32, got.line), (size, line), "style {i}");
        }
    }

    #[test]
    fn sizes_scale_with_dpi() {
        let t = Theme::for_dpi(167);
        assert_eq!(t.margin, 33);
        assert_eq!(t.target, 59);
        assert_eq!(t.hairline, 2);
        assert_eq!(t.body.size, 20.0);
        assert_eq!(t.mm(25.4), 167);
        // Hairlines never vanish on low-density screens.
        assert_eq!(Theme::for_dpi(60).hairline, 1);
    }

    #[test]
    fn grays_are_on_the_16_level_scale() {
        for g in [INK, INK2, INK3, LINE, FILL, PAPER, SHADOW, BAR, INK_SOFT, INK_OFF, TRACK, TRACK_ON_BAR] {
            assert_eq!(g % 0x11, 0, "{g:#x}");
        }
    }
}
