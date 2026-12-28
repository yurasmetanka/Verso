//! The switch row and the tap-zone picture, also drawn by setup and the
//! Developer screen.
use crate::geom::Rect;
use crate::gfx::{HAlign, Icon};
use crate::reader::Zone;
use crate::store::TapZones;
use crate::ui::theme::{INK, INK_FILL, INK2, INK3, PAPER};
use crate::ui::widget::DrawCx;
use crate::ui::widgets::Toggle;

// The vertical rhythm, in millimetres: a section is a label, a control and
// a gray note, and sections are a gap apart.
/// Choices and buttons.
pub(super) const CONTROL_MM: f32 = 8.0;
/// A section label's strip above its control.
pub(super) const LABEL_MM: f32 = 5.5;
/// Between sections.
pub(super) const SECTION_GAP_MM: f32 = 5.0;
/// A switch row in a column `w` wide from `x`: its label beside the toggle
/// (on two lines when it needs them) and a note below. Places the toggle;
/// returns the next row's top.
pub(in crate::screens) fn switch_row(
    cx: &mut DrawCx,
    toggle: &mut Toggle,
    (label, note): (&str, &str),
    x: i32,
    y: i32,
    w: i32,
) -> i32 {
    let t = cx.theme;
    let label_w = w - Toggle::size(t).0 - t.mm(3.0);
    // The note starts just below the label, as under a one-line label.
    let top = if cx.text.width(label, t.body) <= label_w as f32 {
        cx.line(label, t.body, Rect::new(x, y, label_w, t.mm(6.0)), HAlign::Left);
        y + t.mm(6.0)
    } else {
        let h = cx.text.measure(label, t.body, Some(label_w as f32)).1.ceil() as i32;
        cx.paragraph(label, t.body, Rect::new(x, y + t.mm(1.0), label_w, h), HAlign::Left);
        y + t.mm(1.5) + h
    };
    toggle.place(x + w, y + t.mm(3.0), t);
    toggle.draw(cx);
    let style = t.small.gray(INK2);
    let note_h = cx.text.measure(note, style, Some(w as f32)).1.ceil() as i32;
    cx.paragraph(note, style, Rect::new(x, top, w, note_h), HAlign::Left);
    top + note_h + t.mm(SECTION_GAP_MM)
}

/// A miniature page: the back zone shaded, the menu box outlined, and the
/// bookmark corner (`corner` pixels a side, when on) outlined with a ribbon.
/// `tried`, the zone last tapped on it (setup), is drawn black. With `turns`
/// off (`Settings::tap_turns`) what turns pages is gray.
pub(in crate::screens) fn draw_zones(
    cx: &mut DrawCx,
    page: Rect,
    zones: TapZones,
    turns: bool,
    corner: Option<i32>,
    tried: Option<Zone>,
) {
    let t = cx.theme;
    // Zones inside the outline, so the shading keeps its rounded corners.
    let inner = page.inset(t.border);
    let back = zones.back(inner, false);
    let menu = TapZones::menu(page);
    let ink = |zone: Zone| match zone {
        _ if tried == Some(zone) => PAPER,
        Zone::Back | Zone::Forward if !turns => INK3,
        _ => INK,
    };
    let page_fill = if tried == Some(Zone::Forward) { INK_FILL } else { PAPER };
    let back_fill = if tried == Some(Zone::Back) { INK_FILL } else { FILL_ZONE };
    cx.canvas.fill_rounded_rect(page, t.radius, page_fill);
    cx.canvas.fill_rounded_rect(back, t.radius - t.border as f32, back_fill);
    // Square off the shading's inner edge.
    let half = back.w / 2;
    cx.fill(if back.x == inner.x { back.split_right(half).0 } else { back.split_left(half).0 }, back_fill);
    let menu_fill = if tried == Some(Zone::Menu) { INK_FILL } else { PAPER };
    cx.canvas.fill_rounded_rect(menu, t.radius, menu_fill);
    cx.canvas.stroke_rounded_rect(menu, t.radius, t.hairline as f32, INK2);
    if let Some(size) = corner {
        let square = crate::reader::bookmark_corner(inner, size);
        let fill = if tried == Some(Zone::Bookmark) { INK_FILL } else { PAPER };
        cx.canvas.fill_rounded_rect(square, t.radius, fill);
        cx.canvas.stroke_rounded_rect(square, t.radius, t.hairline as f32, INK2);
        cx.icon(Icon::BookmarkFilled, square, size * 3 / 5, ink(Zone::Bookmark));
    }
    cx.canvas.stroke_rounded_rect(page, t.radius, t.border as f32, INK);
    // Labels sit below the menu box so they never overlap it.
    let band = Rect::new(page.x, menu.bottom(), page.w, page.bottom() - menu.bottom());
    let forward = if back.x == inner.x { inner.split_left(back.w).1 } else { inner.split_right(back.w).1 };
    cx.line(
        &cx.l10n.t("tap-zone-back"),
        t.caption.gray(ink(Zone::Back)),
        Rect { x: back.x, w: back.w, ..band },
        HAlign::Center,
    );
    cx.line(
        &cx.l10n.t("tap-zone-next"),
        t.caption.gray(ink(Zone::Forward)),
        Rect { x: forward.x, w: forward.w, ..band },
        HAlign::Center,
    );
    let menu_ink = if tried == Some(Zone::Menu) { PAPER } else { INK2 };
    cx.line(&cx.l10n.t("tap-zone-menu"), t.caption.gray(menu_ink), menu, HAlign::Center);
}
/// The shaded back zone in the tap-zone preview (an exact panel gray).
const FILL_ZONE: u8 = 0xdd;
