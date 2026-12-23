//! Ordered dithering of pictures down to the panel's 16 grays.
//!
//! A monochrome panel shows 16 grays (multiples of `0x11`) and rounds every
//! other value to one of them, so the faint noise of a scanned or JPEG page
//! near white turns into blotches and the smooth shading of a picture into
//! bands. Mixing the two nearest grays in an 8×8 Bayer pattern keeps the
//! picture's average brightness instead. Values already on the scale, pure
//! black and pure white stay as they are, so line art and text are untouched.
//!
//! Near-black is the exception: a JPEG's black is rarely 0, and mixing in
//! the next gray turned dark areas into speckled gray. `black_point` sends it
//! to pure black. Library and Home covers also get `cover_tone`, which
//! deepens their dark half. Only covers: they are always scaled, while a
//! comic prepared for the panel's 16 grays is shown as it is, and a curve
//! would move those grays off the scale and dither them a second time.
//!
//! The pattern is fixed to screen coordinates, so drawing the same picture
//! again gives the same pixels and `FrameDiff` sees no change. crengine
//! dithers book images with the same map (`setDitherImages`, its
//! `dither_o8x8`, ImageMagick's `o8x8`), so pages and pictures match.

/// ImageMagick's `o8x8` threshold map (thresholds.xml), row by row.
const MAP: [u8; 64] = [
    1, 49, 13, 61, 4, 52, 16, 64, 33, 17, 45, 29, 36, 20, 48, 32, //
    9, 57, 5, 53, 12, 60, 8, 56, 41, 25, 37, 21, 44, 28, 40, 24, //
    3, 51, 15, 63, 2, 50, 14, 62, 35, 19, 47, 31, 34, 18, 46, 30, //
    11, 59, 7, 55, 10, 58, 6, 54, 43, 27, 39, 23, 42, 26, 38, 22,
];

/// Every value's dithered gray at every cell of the map, so a pixel costs
/// one lookup (16 KiB).
static TABLE: Table = table(false);
/// `TABLE` for covers, with `cover_tone`.
static COVER_TABLE: Table = table(true);

type Table = [[u8; 256]; 64];

/// Values up to this are shown as pure black.
const BLACK: u32 = 10;
/// `cover_tone` leaves values from here up as they are.
const COVER_KNEE: u32 = 160;

/// Near-black to black. The rest of the first step is stretched to meet the
/// panel's first gray, so the grays on the scale don't move. `CRENGINE_FIXES`
/// gives crengine's `dither_o8x8` the same rule.
const fn black_point(v: u32) -> u32 {
    if v <= BLACK {
        0
    } else if v < 17 {
        (v - BLACK) * 17 / (17 - BLACK)
    } else {
        v
    }
}

/// The curve for covers: black up to `BLACK`, then a gentle bend that is
/// deepest (14 levels) around 50 and gone at `COVER_KNEE`.
const fn cover_tone(v: u32) -> u32 {
    if v <= BLACK {
        return 0;
    }
    if v >= COVER_KNEE {
        return v;
    }
    // KNEE * (0.8 t + 0.2 t²), where t runs from 0 at BLACK to 1 at the knee.
    let (n, span) = (v - BLACK, COVER_KNEE - BLACK);
    COVER_KNEE * n * (4 * span + n) / (5 * span * span)
}

const fn table(cover: bool) -> Table {
    let mut out = [[0u8; 256]; 64];
    let mut cell = 0;
    while cell < 64 {
        let mut v = 0;
        while v < 256 {
            let tone = if cover { cover_tone(v as u32) } else { black_point(v as u32) };
            out[cell][v] = quantize(tone, MAP[cell] as u32);
            v += 1;
        }
        cell += 1;
    }
    out
}

/// The gray for `v` at a cell with `threshold` (1..=64): its step below,
/// or the one above when `v`'s remainder reaches the threshold. `v * 64 / 17`
/// leaves panel grays exact (crengine's `v * 961 / 255` lifted one pixel in
/// 64 of a flat `0x88` a step; `CRENGINE_FIXES` gives it this formula).
const fn quantize(v: u32, threshold: u32) -> u8 {
    let t = v * 64 / 17;
    let (level, rest) = (t >> 6, t & 63);
    (level + (rest >= threshold) as u32) as u8 * 17
}

/// Dithers `row`, whose first pixel is at screen column `x` of screen row
/// `y`, in place.
pub fn dither_row(row: &mut [u8], x: usize, y: usize) {
    dither_row_with(&TABLE, row, x, y);
}

fn dither_row_with(table: &'static Table, row: &mut [u8], x: usize, y: usize) {
    let cells = row_cells(table, x, y);
    for chunk in row.chunks_mut(8) {
        for (v, cell) in chunk.iter_mut().zip(cells) {
            *v = cell[*v as usize];
        }
    }
}

/// The map's cells for 8 pixels from screen column `x` of row `y`, so the
/// inner loop needs no index maths.
fn row_cells(table: &'static Table, x: usize, y: usize) -> [&'static [u8; 256]; 8] {
    std::array::from_fn(|k| &table[(y & 7) * 8 + ((x + k) & 7)])
}

/// Dithers a whole cover `width` pixels wide in place, with `cover_tone`,
/// keyed to its own pixel (`x`, `y`) at the top left rather than to the
/// screen: covers are dithered once, then copied as they are on every frame.
pub fn dither_cover(px: &mut [u8], width: usize, x: usize, y: usize) {
    for (i, row) in px.chunks_mut(width).enumerate() {
        dither_row_with(&COVER_TABLE, row, x, y + i);
    }
}

/// `dither_row` from `src` into `dst`, flipping the result when `flip`
/// is `0xff` (a picture pre-flipped for dark mode is dithered first, so the
/// panel shows the same grays as in light mode).
pub fn dither_row_from(dst: &mut [u8], src: &[u8], x: usize, y: usize, flip: u8) {
    let cells = row_cells(&TABLE, x, y);
    for (out, src) in dst.chunks_mut(8).zip(src.chunks(8)) {
        for ((o, &v), cell) in out.iter_mut().zip(src).zip(cells) {
            *o = cell[v as usize] ^ flip;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_panel_grays_and_averages_the_rest() {
        let mut flat = [0u8; 64];
        for v in 0..=255u8 {
            for (y, row) in flat.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                row.fill(v);
                dither_row(row, 3, y + 5);
            }
            if v as u32 <= BLACK {
                assert!(flat.iter().all(|&o| o == 0), "near-black {v} is speckled");
                continue;
            }
            // Only the two nearest panel grays appear.
            let below = v / 17 * 17;
            assert!(flat.iter().all(|&o| o == below || o == below.saturating_add(17)), "{v}: {flat:?}");
            if v % 17 == 0 {
                assert!(flat.iter().all(|&o| o == v), "panel gray {v} changed");
            }
            // An 8×8 tile averages to the value.
            let mean = flat.iter().map(|&o| o as f32).sum::<f32>() / 64.0;
            let want = black_point(v as u32) as f32;
            assert!((mean - want).abs() <= 1.0, "{v}: mean {mean}");
        }
    }

    #[test]
    fn cover_tone_deepens_the_dark_half_smoothly() {
        let tone = |v: u8| cover_tone(v as u32) as i32;
        for v in 1..=255u8 {
            let (drop, step) = (v as i32 - tone(v), tone(v) - tone(v - 1));
            assert!((0..=14).contains(&drop), "{v}: {drop} darker");
            // No reversals or jumps, which would show as bands.
            assert!((0..=2).contains(&step), "{v}: step {step}");
        }
        assert_eq!([0, 10, 51, 102, 160, 255].map(tone), [0, 0, 37, 90, 160, 255]);
    }
}
