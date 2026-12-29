//! Where the panel, its tiles and the light go: the measures of the design,
//! every number of tiles on every screen, the rotation panel, and labels that
//! fit.

use super::*;
use crate::ui::widgets::tile::stacked_style;

const PW5: Rect = Rect { x: 0, y: 0, w: 1236, h: 1648 };
const PW5_WIDE: Rect = Rect { x: 0, y: 0, w: 1648, h: 1236 };

/// The rows from the top, the light's columns last.
fn rows(d: &TopDrawer) -> Vec<Vec<Rect>> {
    let light = d.columns().into_iter().flatten().map(LevelColumn::rect);
    let mut rows: Vec<Vec<Rect>> = Vec::new();
    for r in d.tiles.iter().map(|(_, tile)| tile.rect()).chain(light) {
        match rows.last_mut() {
            Some(row) if row[0].y == r.y => row.push(r),
            _ => rows.push(vec![r]),
        }
    }
    rows
}

/// A drawer with the first `n` tiles of a set that every device has.
fn with_tiles(t: &Theme, screen: Rect, side: Side, n: usize) -> TopDrawer {
    let tiles = Tile::ALL.into_iter().filter(|&k| k != Tile::Settings && TileSupport::default().has(k));
    let tiles = tiles.take(n - 1).chain([Tile::Settings]).collect();
    let mut d = drawer_on(t, screen, side, tiles, net(Some(true), false));
    assert_eq!(d.tile_kinds().len(), n);
    d.set_light(Some(LIGHT), t);
    d
}

#[test]
fn the_panel_has_the_measures_of_the_design() {
    let t = Theme::for_dpi(300);
    // The panel's size, the first tile, the last one and the light's first
    // column, from the panel's left edge and the screen's top: measured in
    // the pictures of 8 tiles, 12 tiles and 9 in landscape.
    let cases = [
        (PW5, 8, (376, 1029), (26, 73, 156, 136), (194, 527, 156, 136), (26, 678, 156, 372)),
        (PW5, 12, (544, 1029), (26, 73, 156, 136), (362, 527, 156, 136), (26, 678, 240, 372)),
        (PW5_WIDE, 9, (600, 882), (26, 73, 174, 136), (400, 378, 174, 136), (26, 531, 268, 372)),
    ];
    for (screen, n, size, first, last, light) in cases {
        for side in [Side::Left, Side::Right] {
            let d = with_tiles(&t, screen, side, n);
            let panel = d.panel();
            let x = if side == Side::Left { 0 } else { screen.w - size.0 };
            let near = |a: Rect, b: (i32, i32, i32, i32)| {
                let off = [a.x - x - b.0, a.y - b.1, a.w - b.2, a.h - b.3];
                assert!(off.iter().all(|d| d.abs() <= 1), "{n} tiles, {side:?}: {a:?} is not {b:?} from {x}");
            };
            near(panel, (0, d.status_rect().bottom(), size.0, size.1));
            let rows = rows(&d);
            near(rows[0][0], first);
            near(*rows[rows.len() - 2].last().unwrap(), last);
            near(rows.last().unwrap()[0], light);
            assert_eq!(d.status_rect(), Rect::new(0, 0, screen.w, t.sizes.status_h), "across the screen");
        }
    }
}

#[test]
fn every_number_of_tiles_fits_every_screen_with_a_gap_between_all() {
    for (dpi, w, h) in [
        (300, 1236, 1648),
        (300, 1648, 1236),
        (300, 1072, 1448),
        (300, 1448, 1072),
        (300, 1860, 2480),
        (167, 600, 800),
        (167, 800, 600),
    ] {
        let t = Theme::for_dpi(dpi);
        let screen = Rect::new(0, 0, w, h);
        for (n, side) in (1..=MAX_DRAWER_TILES).flat_map(|n| [(n, Side::Left), (n, Side::Right)]) {
            let at = format!("{w}x{h}, {n} tiles, {side:?}");
            let mut d = with_tiles(&t, screen, side, n);
            let columns = if w > h || n > 8 { 3 } else { 2 };
            let placed = rows(&d);
            let counts: Vec<usize> = placed.iter().map(Vec::len).collect();
            let full = n / columns;
            assert_eq!(counts[..full], vec![columns; full], "{at}");
            assert_eq!(counts[full..], if n % columns == 0 { vec![2] } else { vec![n % columns, 2] }, "{at}");
            let content = d.panel.content();
            assert!(screen.contains_rect(&d.panel()) && d.panel().y == d.status_rect().bottom(), "{at}");
            for (i, row) in placed.iter().enumerate() {
                assert!((row[0].x, row.last().unwrap().right()) == (content.x, content.right()), "{at}: full rows");
                assert!(row.windows(2).all(|r| r[1].x - r[0].right() >= t.mm(1.0) - 1), "{at}: beside each other");
                assert!(content.contains_rect(&row[0]) && row[0].h >= t.mm(9.0), "{at}: row {i} is {:?}", row[0]);
                if let Some(next) = placed.get(i + 1) {
                    assert!(next[0].y - row[0].bottom() >= t.mm(1.0) - 1, "{at}: under each other");
                }
            }
            let light = d.columns()[0].unwrap().rect();
            assert!(light.h * 2 >= placed[0][0].h * 5, "{at}: the light keeps its height");

            // The rotation panel in the tiles' place, with and without the
            // motion sensor's modes. The light stays or gives way.
            for sensor in [false, true] {
                d.auto_rotate = sensor.then_some(AutoRotate::All);
                d.rotation = Some(RotationPanel::new(sensor, L10n::default()));
                d.place(&t);
                let (panel, r) = (d.panel(), d.rotation.as_ref().unwrap());
                assert!(screen.contains_rect(&panel), "{at}");
                let sides: Vec<Rect> = r.sides.iter().map(|(_, tile)| tile.rect()).collect();
                assert!(sides.iter().all(|s| panel.contains_rect(s) && s.h >= t.mm(8.0)), "{at}: {sides:?}");
                assert!(sides[3].bottom() <= r.note.y, "{at}");
                // Back in the corner at the hand, under everything else.
                let (back, content) = (r.back.rect(), d.panel.content());
                let corner = if side == Side::Left { back.x == content.x } else { back.right() == content.right() };
                assert!(corner && back.bottom() == content.bottom() && back.h >= t.mm(8.0), "{at}: {back:?}");
                let modes: Vec<Rect> = r.modes.iter().map(|(_, tile)| tile.rect()).collect();
                assert_eq!(modes.len(), if sensor { AutoRotate::ALL.len() } else { 0 });
                assert!(modes.iter().all(|m| m.y > r.note.bottom() && m.bottom() < back.y), "{at}");
                if let Some(light) = d.columns()[0] {
                    let above = modes.last().map_or(r.note, |m| *m).bottom();
                    assert!(light.rect().y > above && light.rect().bottom() < back.y, "{at}");
                }
                if (w, h) == (PW5.w, PW5.h) {
                    assert!(d.columns()[0].is_some(), "{at}: a Paperwhite has room for both");
                }
            }
        }
    }
}

#[test]
fn no_light_leaves_out_its_row() {
    let t = Theme::for_dpi(300);
    let mut d = with_tiles(&t, PW5, Side::Right, 8);
    let (lit, tiles) = (d.panel(), d.tile(Tile::Settings).rect());
    // Without warmth, brightness takes the row.
    d.set_light(Some(LightState { light: Frontlight { brightness: 12, warmth: None }, ..LIGHT }), &t);
    let [Some(light), None] = d.columns() else { panic!("one column") };
    assert_eq!((light.rect().w, d.panel()), (d.panel.content().w, lit));
    d.set_light(None, &t);
    assert!(d.columns().iter().all(Option::is_none));
    assert!(d.panel().h < lit.h - LevelColumn::height(&t));
    let moved = d.tile(Tile::Settings).rect().y - tiles.y;
    assert!(moved.abs() <= 1, "the tiles stay where they were, but for a rounded gap: {moved}");
}

/// Every tile's label fits the narrowest tile, or a little smaller, in every
/// language.
#[test]
fn tile_labels_fit_across_devices() {
    let mut text = TextRenderer::new();
    for dpi in [167, 300] {
        let t = Theme::for_dpi(dpi);
        let (room, style) = (t.sizes.tile_w, t.text.tile_label.style);
        for &l10n in crate::i18n::locales() {
            for tile in Tile::ALL {
                let label = tile.label(l10n);
                let fitted = stacked_style(&mut text, &label, style, room, t.sizes.gap);
                let w = text.width(&label, fitted);
                assert!(w <= room as f32, "{dpi} dpi [{}]: {label:?} is {w} of {room} wide", l10n.code());
            }
            for mode in AutoRotate::ALL {
                let label = format::auto_rotate_label(mode, l10n);
                let fitted = stacked_style(&mut text, &label, t.text.option.style, room, t.sizes.gap);
                let w = text.width(&label, fitted);
                assert!(w <= room as f32, "{dpi} dpi [{}]: {label:?} is {w} of {room} wide", l10n.code());
            }
        }
    }
}
