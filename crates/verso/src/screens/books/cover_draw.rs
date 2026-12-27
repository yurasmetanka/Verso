//! Cover drawing: `grid_cover_rect` and `grid_folder_rect` (the grid itself
//! is `rows::library_grid`), the badges (`draw_finished_badge`,
//! `draw_pinned_badge`, `draw_format_badge`, drawn by `draw_cover` for
//! `format_tag`), `cover_outline`, the title styles, and
//! `draw_cover`/`draw_cover_fit` (a title card when there is no image).
use super::*;

/// Between a cover and the progress bar under it.
const BAR_GAP_MM: f32 = 0.68;
/// A folder's second line, where its name alone wouldn't tell it apart.
const PARENT_LINE_MM: f32 = 2.7;

/// Under a cover: the progress bar's place, then the title's line.
pub(super) fn cover_labels(cover: Rect, t: &Theme) -> (Rect, Rect) {
    let bar = Rect { y: cover.bottom() + t.mm(BAR_GAP_MM), h: progress::height(t), ..cover };
    (bar, Rect { y: bar.bottom(), h: t.text.detail.line, ..cover })
}

/// The height of `cover_labels` in all.
pub(super) fn labels_h(t: &Theme) -> i32 {
    cover_labels(Rect::default(), t).1.bottom()
}

/// The finished badge's width.
const FINISHED_MM: f32 = 4.4;

/// A pin's size on `cover`: smaller on the covers of Home's rows.
fn badge_size(cover: Rect, t: &Theme) -> i32 {
    t.mm(4.0).min(cover.w * 3 / 10)
}

/// A white circle with a tick in the bottom-right corner of a finished book's
/// cover, with a thin ring so it shows on white covers too.
pub(super) fn draw_finished_badge(cx: &mut DrawCx, cover: Rect) {
    let t = cx.theme;
    let size = t.mm(FINISHED_MM).min(cover.w * 3 / 10);
    let inset = size / 5;
    let badge = Rect::new(cover.right() - inset - size, cover.bottom() - inset - size, size, size);
    let r = size as f32 / 2.0;
    let (x, y) = (badge.x as f32 + r, badge.y as f32 + r);
    cx.canvas.fill_circle(x, y, r, PAPER);
    cx.canvas.stroke_circle(x, y, r, cover_outline(t) as f32, INK);
    cx.icon(Icon::Check, badge, size * 3 / 5, INK);
}

/// A solid pin circle in the top-right corner of a pinned book's cover on Home,
/// with a paper ring so it shows on dark covers.
pub(super) fn draw_pinned_badge(cx: &mut DrawCx, cover: Rect) {
    let t = cx.theme;
    let size = badge_size(cover, t);
    let inset = size / 4;
    let badge = Rect::new(cover.right() - inset - size, cover.y + inset, size, size);
    let r = size as f32 / 2.0;
    let (x, y) = (badge.x as f32 + r, badge.y as f32 + r);
    cx.canvas.fill_circle(x, y, r + (2 * t.border) as f32, PAPER);
    cx.canvas.fill_circle(x, y, r, INK_FILL);
    cx.icon(Icon::Pin, badge, size * 3 / 5, PAPER);
}

/// A series number in a rounded ink label at the cover's top-right, clear
/// of the finished badge (bottom-right) and hidden during multi-select.
pub(super) fn draw_number_badge(cx: &mut DrawCx, cover: Rect, number: &str) {
    let t = cx.theme;
    let style = t.caption.weight(Weight::SemiBold).gray(PAPER);
    let h = t.mm(4.0);
    let w = (cx.text.width(number, style).ceil() as i32 + t.mm(2.0)).max(h).min(cover.w - 2 * t.mm(1.0));
    let inset = t.mm(1.0);
    let badge = Rect::new(cover.right() - inset - w, cover.y + inset, w, h);
    let ring = 2 * t.border;
    let r = h as f32 / 2.0;
    cx.canvas.fill_rounded_rect(
        Rect::new(badge.x - ring, badge.y - ring, badge.w + 2 * ring, badge.h + 2 * ring),
        r + ring as f32,
        PAPER,
    );
    cx.canvas.fill_rounded_rect(badge, r, INK_FILL);
    cx.line(number, style, badge, HAlign::Center);
}

/// The format tag a book shows in Library and Search: every format but
/// EPUB, which most books are, so the tag marks the odd ones out.
pub(super) fn format_tag(book: &Book) -> Option<&'static str> {
    use crate::library::format::BookFormat;
    BookFormat::label(&book.path).filter(|_| BookFormat::from_path(&book.path) != Some(BookFormat::Epub))
}

/// The format tag's height and its inset from the cover's corner.
const TAG_MM: f32 = 3.6;
const TAG_INSET_MM: f32 = 1.0;

/// The top of the format tag on `cover`.
fn tag_top(cover: Rect, t: &Theme) -> i32 {
    cover.bottom() - t.mm(TAG_INSET_MM) - t.mm(TAG_MM)
}

/// A format tag in a paper label with an ink outline at the cover's
/// bottom-left, clear of the finished badge (bottom-right) and the selection
/// tick (top-left).
fn draw_format_badge(cx: &mut DrawCx, cover: Rect, tag: &str) {
    let t = cx.theme;
    let style = t.caption.weight(Weight::SemiBold);
    let h = t.mm(TAG_MM);
    let inset = t.mm(TAG_INSET_MM);
    // Leave the finished badge's corner free.
    let room = cover.w - 3 * inset - t.mm(FINISHED_MM);
    let w = (cx.text.width(tag, style).ceil() as i32 + t.mm(2.0)).min(room);
    if w < h {
        return;
    }
    let badge = Rect::new(cover.x + inset, cover.bottom() - inset - h, w, h);
    let r = h as f32 / 2.0;
    cx.canvas.fill_rounded_rect(badge, r, PAPER);
    cx.canvas.stroke_rounded_rect(badge, r, cover_outline(t) as f32, INK);
    cx.line(tag, style, badge, HAlign::Center);
}

/// Crisp 2 px cover outline at 300 dpi (1 px at 167 dpi).
pub(in crate::screens) fn cover_outline(t: &Theme) -> i32 {
    t.mm(0.17).max(1)
}

/// The 2:3 book cover in a Library or Search grid cell, as wide as the cell.
pub(super) fn grid_cover_rect(grid: &Grid, cell: Rect, t: &Theme) -> Rect {
    let (w, h) = grid.base_cell_size();
    Rect::new(cell.x, cell.y, w, (h - labels_h(t)).max(1))
}

/// A folder tile's picture: a cover's place, or a little lower with a second
/// line under its name.
pub(super) fn grid_folder_rect(grid: &Grid, cell: Rect, parent_line: bool, t: &Theme) -> Rect {
    let cover = grid_cover_rect(grid, cell, t);
    let parent = if parent_line { t.mm(PARENT_LINE_MM) } else { 0 };
    Rect { h: (cover.h - parent).max(1), ..cover }
}

/// Search's title style: Literata SemiBold, scaled on narrow panels.
pub(super) fn top_title_style(t: &Theme, screen: Rect) -> TextStyle {
    if screen.w < t.mm(100.0) { t.title } else { TextStyle::new(t.pt(15.4), Weight::SemiBold, Family::Serif) }
}

/// The title style on a cover drawn without an image: 10 pt Literata, or
/// smaller on small covers (6" grids), so no word of the title breaks
/// mid-word. Never below 5.5 pt.
pub(crate) fn cover_title_style(text: &mut crate::gfx::TextRenderer, title: &str, width: i32, t: &Theme) -> TextStyle {
    let mut style = TextStyle { family: Family::Serif, ..t.heading };
    let longest = text.longest_word(title, style);
    // A little slack for hinting at the smaller size.
    let room = width as f32 * 0.97;
    if longest > room {
        style.size = (style.size * room / longest).floor().max(t.pt(5.5));
    }
    style
}

/// A Library or Search cover with its format tag, if any (`format_tag`).
pub(super) fn draw_cover(
    cx: &mut DrawCx,
    book: &Book,
    rect: Rect,
    store: &Store,
    cache: &mut Thumbnails,
    tag: Option<&str>,
) {
    draw_any_cover(cx, book, rect, Fit::Cover, store, cache, tag.is_some());
    if let Some(tag) = tag {
        draw_format_badge(cx, rect, tag);
    }
}
pub(super) fn draw_cover_fit(
    cx: &mut DrawCx,
    book: &Book,
    rect: Rect,
    fit: Fit,
    store: &Store,
    cache: &mut Thumbnails,
) {
    draw_any_cover(cx, book, rect, fit, store, cache, false);
}

/// The cover image, or a title card: the title, a short rule and the
/// author. With `tagged`, the rule and author move up to sit just above
/// the format tag, and the title's area shrinks to make room.
fn draw_any_cover(
    cx: &mut DrawCx,
    book: &Book,
    rect: Rect,
    fit: Fit,
    store: &Store,
    cache: &mut Thumbnails,
    tagged: bool,
) {
    if let Some(cover) = cache.load(store, book, rect.w, rect.h, fit) {
        cover.blit(cx.canvas, rect);
        cx.canvas.stroke_rounded_rect(rect, 0.0, cover_outline(cx.theme) as f32, INK);
        return;
    }
    let above = tagged.then(|| tag_top(rect, cx.theme));
    draw_title_card(cx, &book.metadata.title, &book.metadata.authors, rect, above, true);
}

/// A book without a cover image: its title, a short rule and the author,
/// on what is already under `rect`, with a rounded `outline`. With
/// `above`, the rule and author move up to end above that y, clear of a
/// format tag or a count badge. Folder and series tiles draw it too, on
/// paper, for a book they can't show the cover of. A small one has only the
/// title.
pub(in crate::screens) fn draw_title_card(
    cx: &mut DrawCx,
    title: &str,
    authors: &str,
    rect: Rect,
    above: Option<i32>,
    outline: bool,
) {
    let t = cx.theme;
    if outline {
        cx.canvas.stroke_rounded_rect(rect, t.radius, t.border as f32, INK);
    }
    let inset = t.mm(2.0).min(rect.w / 12);
    if rect.w < t.mm(12.0) {
        // Home's rows and small previews: room for the title alone.
        let mut area = rect.inset_xy(inset, rect.h / 12);
        if let Some(above) = above {
            area.h = (above - area.y).clamp(0, area.h);
        }
        let style = cover_title_style(cx.text, title, area.w, t);
        cx.paragraph(title, style, area, HAlign::Center);
        return;
    }
    let title_y = rect.y + rect.h / 8;
    let author_h = rect.h / 8;
    let (title_h, rule_y, author_y) = if let Some(above) = above {
        let author_y = above - t.mm(0.5) - author_h;
        let rule_y = author_y - rect.h / 32;
        (rule_y - rect.h / 16 - title_y, rule_y, author_y)
    } else {
        (rect.h * 3 / 5, rect.y + rect.h * 3 / 4, rect.bottom() - rect.h / 6)
    };
    let area = Rect::new(rect.x + inset, title_y, rect.w - 2 * inset, title_h.max(0));
    let style = cover_title_style(cx.text, title, area.w, t);
    cx.paragraph(title, style, area, HAlign::Center);
    cx.hline(rule_y, rect.x + rect.w * 2 / 5, rect.x + rect.w * 3 / 5, t.hairline, INK);
    cx.line(
        authors,
        t.caption.gray(INK2),
        Rect::new(rect.x + inset, author_y, rect.w - 2 * inset, author_h),
        HAlign::Center,
    );
}
