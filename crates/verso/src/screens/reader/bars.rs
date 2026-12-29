//! Draws the reader's top and bottom bars over the rendered page, and the
//! same bars in miniature for the Page layout sketch.
use super::progress_line;
use crate::geom::Rect;
use crate::gfx::{HAlign, TextStyle};
use crate::page_layout::{Bar, PageGeometry, PageLayout, ProgressLine};
use crate::reader::bars::{BarData, ItemText, Need, fit};
use crate::ui::theme::{INK2, PAPER, Theme};
use crate::ui::widget::DrawCx;

/// Space kept between items in a bar.
const GAP_MM: f32 = 3.0;

/// Sizes for drawing a bar: the page's own, or the sketch's smaller ones.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BarStyle {
    pub text: TextStyle,
    pub gap: i32,
}
impl BarStyle {
    pub fn page(t: &Theme) -> Self {
        Self { text: t.caption.gray(INK2), gap: t.mm(GAP_MM) }
    }
    /// The page's sizes scaled by `scale`, with text kept readable.
    pub fn scaled(t: &Theme, scale: f32, text: TextStyle) -> Self {
        Self { text, gap: ((t.mm(GAP_MM) as f32 * scale).round() as i32).max(2) }
    }
}

/// What is at the screen's bottom edge keeps clear of `tab`, which stands in
/// one of its corners, by the space there is between items.
pub fn beside(geometry: PageGeometry, tab: Rect, t: &Theme) -> PageGeometry {
    let clear = |rect: Rect| {
        if rect.intersect(&tab).is_none() {
            return rect;
        }
        let gap = t.mm(GAP_MM);
        let (x, right) = if tab.x <= rect.x { (tab.right() + gap, rect.right()) } else { (rect.x, tab.x - gap) };
        Rect { x, w: (right - x).max(0), ..rect }
    };
    PageGeometry {
        bottom_bar: geometry.bottom_bar.map(clear),
        progress_line: geometry.progress_line.map(clear),
        ..geometry
    }
}

/// Draws every bar that is on, and the progress line. Bars are part of the
/// page frame, so they cost no extra screen update.
pub fn draw(cx: &mut DrawCx, layout: &PageLayout, geometry: &PageGeometry, data: &BarData, rtl: bool) {
    let style = BarStyle::page(cx.theme);
    for rect in [geometry.top_bar, geometry.bottom_bar, geometry.progress_line].into_iter().flatten() {
        cx.fill(rect, PAPER);
    }
    for (bar, rect) in [(&layout.top, geometry.top_bar), (&layout.bottom, geometry.bottom_bar)] {
        let Some(rect) = rect else { continue };
        slots(cx, &texts(bar, data, style.text.gray), rect, &style);
    }
    if let Some(rect) = geometry.progress_line {
        // In its strip, between the text and its bar.
        progress_line::draw(cx, rect, layout.progress == ProgressLine::Bottom, layout.chapter_marks, rtl, data);
    }
}

/// Each slot's text and gray: what the bar shows for its items.
fn texts(bar: &Bar, data: &BarData, gray: u8) -> [Option<(ItemText, u8)>; 3] {
    bar.slots.map(|slot| slot.and_then(|item| data.on_page(item)).map(|text| (text, gray)))
}

/// Draws three slot texts across `rect`, fitted as on the page. Text is
/// centred on `rect` vertically and clipped to it.
pub(crate) fn slots(cx: &mut DrawCx, texts: &[Option<(ItemText, u8)>; 3], rect: Rect, style: &BarStyle) {
    let mut widths = [(0, 0); 3];
    let icon = battery_icon_size(style);
    let lead = |text: &ItemText| if text.battery.is_some() { icon + style.text.size.round() as i32 / 4 } else { 0 };
    let needs: [Option<Need>; 3] = std::array::from_fn(|i| {
        let (text, _) = texts[i].as_ref()?;
        let mut width = |s: &str| if s.is_empty() { 0 } else { cx.text.width(s, style.text).ceil() as i32 };
        let (head, tail) = (width(&text.head), width(&text.tail) + lead(text));
        widths[i] = (head, tail);
        Some(Need { min: tail, full: head + tail })
    });
    let given = fit(needs, rect.w, style.gap);
    for (i, slot) in texts.iter().enumerate() {
        let Some((text, gray)) = slot else { continue };
        let text_style = style.text.gray(*gray);
        let w = given[i];
        let x = match i {
            0 => rect.x,
            1 => rect.x + (rect.w - w) / 2,
            _ => rect.right() - w,
        };
        let (head_w, tail_w) = widths[i];
        // Glyphs are clipped to the bar, not to their measured width.
        let from = |x: i32| Rect::new(x, rect.y, rect.right() - x, rect.h);
        let tail_x = if head_w + tail_w <= w {
            cx.line_measured(&text.head, text_style, from(x));
            x + head_w
        } else {
            cx.line(&text.head, text_style, Rect::new(x, rect.y, w - tail_w, rect.h), HAlign::Left);
            x + w - tail_w
        };
        if let Some(battery) = text.battery {
            cx.battery_icon(Rect::new(tail_x, rect.y + (rect.h - icon) / 2, icon, icon), battery, *gray);
        }
        cx.line_measured(&text.tail, text_style, from(tail_x + lead(text)));
    }
}

/// The battery icon's square: a little taller than the text.
fn battery_icon_size(style: &BarStyle) -> i32 {
    (style.text.size * 1.25).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Position, TocEntry};
    use crate::gfx::{Canvas, IconRenderer, TextRenderer};
    use crate::page_layout::BarItem;
    use crate::ui::theme::Theme;

    /// Renders the bars on a blank 600 × 800 page at 150 dpi.
    fn render(layout: &PageLayout, title: &str) -> (Vec<u8>, PageGeometry) {
        let t = Theme::for_dpi(150);
        let mut canvas = Canvas::new(600, 800);
        canvas.fill(PAPER);
        let toc: Vec<_> = [(title, 2), ("Two", 10)]
            .into_iter()
            .map(|(title, page)| TocEntry {
                title: title.into(),
                level: 1,
                page,
                position: Position::default(),
                y: None,
            })
            .collect();
        let data = BarData {
            toc: &toc,
            title: "Dune",
            author: "Frank Herbert",
            page: 4,
            pages: 20,
            progress: 2500,
            battery: Some(crate::platform::Battery { percent: 50, charging: false }),
            ..BarData::default()
        };
        let geometry = layout.geometry(600, 800, t.dpi);
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        draw(
            &mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]),
            layout,
            &geometry,
            &data,
            false,
        );
        (canvas.gray_data().to_vec(), geometry)
    }
    fn ink(pixels: &[u8], r: Rect) -> usize {
        (r.y..r.bottom())
            .flat_map(|y| (r.x..r.right()).map(move |x| pixels[y as usize * 600 + x as usize]))
            .filter(|&p| p < PAPER)
            .count()
    }

    #[test]
    fn bars_draw_only_inside_their_rects() {
        let mut layout = PageLayout::default();
        layout.top.on = true;
        layout.top.slots = [Some(BarItem::BookTitle), Some(BarItem::PageTotal), Some(BarItem::Author)];
        layout.progress = ProgressLine::Bottom;
        let (pixels, g) = render(&layout, "One");
        let (top, bottom, strip) = (g.top_bar.unwrap(), g.bottom_bar.unwrap(), g.progress_line.unwrap());
        let all = ink(&pixels, Rect::new(0, 0, 600, 800));
        assert!(ink(&pixels, top) > 0 && ink(&pixels, bottom) > 0);
        assert_eq!(all, ink(&pixels, top) + ink(&pixels, bottom) + ink(&pixels, strip), "nothing outside the bars");
        assert_eq!(strip.bottom(), bottom.y);
        // Without chapter marks the line is plain and its strip only the line.
        layout.chapter_marks = false;
        let (plain, g) = render(&layout, "One");
        let strip = g.progress_line.unwrap();
        assert_eq!(strip.bottom(), g.bottom_bar.unwrap().y);
        assert!((strip.y..strip.bottom()).all(|y| plain[y as usize * 600 + (strip.x + strip.w / 8) as usize] == INK2));
        assert_eq!(ink(&plain, strip), strip.w as usize * strip.h as usize, "just the line");
    }

    /// Draws only a battery item in the bottom bar's right slot at 300 dpi.
    fn battery_bar(battery: Option<crate::platform::Battery>) -> (Vec<u8>, Rect) {
        let t = Theme::for_dpi(300);
        let (w, h) = (1272, 1696);
        let mut canvas = Canvas::new(w, h);
        canvas.fill(PAPER);
        let mut layout = PageLayout::default();
        layout.bottom.slots = [None, None, Some(BarItem::Battery)];
        layout.progress = ProgressLine::Off;
        let data = BarData { pages: 20, battery, ..BarData::default() };
        let geometry = layout.geometry(w as i32, h as i32, t.dpi);
        let (mut text, mut icons) = (TextRenderer::new(), IconRenderer::default());
        draw(
            &mut DrawCx::english(&mut canvas, &mut text, &mut icons, &t, &mut vec![]),
            &layout,
            &geometry,
            &data,
            false,
        );
        (canvas.gray_data().to_vec(), geometry.bottom_bar.unwrap())
    }

    #[test]
    fn the_battery_shows_an_icon_filled_to_its_level_or_a_bolt() {
        use crate::platform::Battery;
        let ink = |pixels: &[u8], r: Rect| {
            (r.y..r.bottom())
                .flat_map(|y| (r.x..r.right()).map(move |x| pixels[y as usize * 1272 + x as usize]))
                .filter(|&p| p < PAPER)
                .count()
        };
        let (empty, bar) = battery_bar(None);
        assert_eq!(ink(&empty, bar), 0, "no battery reading, nothing drawn");
        let (low, _) = battery_bar(Some(Battery { percent: 10, charging: false }));
        let (full, _) = battery_bar(Some(Battery { percent: 100, charging: false }));
        let (charging, _) = battery_bar(Some(Battery { percent: 100, charging: true }));
        assert!(ink(&full, bar) > ink(&low, bar), "the fill follows the level");
        assert_ne!(full, charging, "charging shows the bolt instead");
        // The icon sits before the text, inside the bar, right-aligned with it.
        let text_w = TextRenderer::new().width("100%", Theme::for_dpi(300).caption).ceil() as i32;
        let icon_area = Rect::new(bar.x, bar.y, bar.w - text_w, bar.h);
        assert!(ink(&full, icon_area) > 0);
        assert_eq!(ink(&full, bar), ink(&full, Rect::new(0, 0, 1272, 1696)), "nothing outside the bar");
    }

    #[test]
    fn a_long_chapter_title_keeps_its_pages_left_and_the_percent() {
        let mut layout = PageLayout::default();
        layout.bottom.slots = [Some(BarItem::ChapterPagesLeft), None, Some(BarItem::Percent)];
        layout.progress = ProgressLine::Off;
        let short = render(&layout, "One").0;
        let long = render(&layout, &"A very long chapter title ".repeat(8)).0;
        let g = layout.geometry(600, 800, 150.0);
        let bar = g.bottom_bar.unwrap();
        // The percent is untouched; the title is cut short rather than overflowing it.
        let percent = TextRenderer::new().width("25%", Theme::for_dpi(150).caption).ceil() as i32;
        let right = Rect::new(bar.right() - percent, bar.y, percent, bar.h);
        let column = |p: &[u8]| {
            (right.y..right.bottom())
                .flat_map(|y| (right.x..right.right()).map(move |x| p[(y * 600 + x) as usize]))
                .collect::<Vec<_>>()
        };
        assert_eq!(column(&short), column(&long));
        // The pages left stay whole, just before the percent.
        let gap = Theme::for_dpi(150).mm(GAP_MM);
        let before = Rect::new(bar.right() - percent - gap - 10, bar.y, 10, bar.h);
        assert!(ink(&long, before) > 0, "the tail ends one gap before the percent");
        // The middle of the bar is used by the long title only.
        let middle = Rect::new(bar.x + bar.w / 2, bar.y, bar.w / 8, bar.h);
        assert_eq!(ink(&short, middle), 0);
        assert!(ink(&long, middle) > 0);
        let off = PageLayout { bottom: Bar::default(), progress: ProgressLine::Off, ..PageLayout::default() };
        assert!(render(&off, "One").0.iter().all(|&p| p == PAPER), "no bars, no ink");
    }

    /// Beside a time left in the centre, Chapter and pages left keeps some of
    /// the chapter's title on a 6" screen in every language.
    #[test]
    fn chapter_and_pages_left_keeps_some_title_beside_a_centre_item() {
        let t = Theme::for_dpi(167);
        let style = BarStyle::page(&t);
        let bar = PageLayout::default().geometry(600, 800, t.dpi).bottom_bar.unwrap();
        let toc: Vec<_> = [("The Lighthouse Keeper", 0), ("Low Tide", 14)]
            .into_iter()
            .map(|(title, page)| TocEntry {
                title: title.into(),
                level: 1,
                page,
                position: Position::default(),
                y: None,
            })
            .collect();
        let mut text = TextRenderer::new();
        for &l10n in crate::i18n::locales() {
            let data = BarData { toc: &toc, title: "Dune", page: 0, pages: 340, l10n, ..BarData::default() };
            let item = data.text(BarItem::ChapterPagesLeft).unwrap();
            assert!(item.tail.contains("13"), "{}", item.tail);
            let time = crate::screens::format::duration(8.0 * 60.0, l10n);
            let centre = l10n.fmt("reader-bar-time-left-chapter", &[("time", time.into())]);
            let mut width = |s: &str| text.width(s, style.text).ceil() as i32;
            let (head, tail, centre, right) = (width(&item.head), width(&item.tail), width(&centre), width("12 / 340"));
            let needs = [
                Some(Need { min: tail, full: head + tail }),
                Some(Need { min: centre, full: centre }),
                Some(Need { min: right, full: right }),
            ];
            let title_w = fit(needs, bar.w, style.gap)[0] - tail;
            assert!(title_w >= t.mm(8.0), "[{}] {} px for the title beside {:?}", l10n.code(), title_w, item.tail);
        }
    }

    #[test]
    fn a_line_without_its_bar_draws_only_in_its_strip() {
        let layout = PageLayout { bottom: Bar::default(), ..PageLayout::default() };
        let (pixels, g) = render(&layout, "One");
        let strip = g.progress_line.unwrap();
        assert_eq!(ink(&pixels, strip), ink(&pixels, Rect::new(0, 0, 600, 800)), "nothing outside the strip");
        assert!(ink(&pixels, strip) > 0);
    }
}
