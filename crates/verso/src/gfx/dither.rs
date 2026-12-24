//! Ordered dithering of pictures down to the panel's 16 grays.
//!
//! A monochrome panel shows 16 grays (multiples of `0x11`) and rounds every
//! other value to one of them, so the faint noise of a scanned or JPEG page
//! near white turns into blotches and the smooth shading of a picture into
//! bands. Mixing the two nearest grays in an 8×8 Bayer pattern keeps the
//! picture's average brightness instead. Values already on the scale, pure
//! black and pure white stay as they are, so line art and text are untouched.
//!
//! With Deeper blacks on (`Settings::deep_blacks`), dark tones first go
//! through `deepen`: e-ink's black is already a dark gray, and a JPEG's black
//! is rarely 0, so mixing in the next gray turned dark areas into speckled
//! gray. The curve also moves the dark panel grays off the scale, so a comic
//! prepared for the 16 grays is dithered again.
//!
//! The pattern is fixed to screen coordinates, so drawing the same picture
//! again gives the same pixels and `FrameDiff` sees no change. crengine
//! dithers book images with the same map (`setDitherImages`, its
//! `dither_o8x8`, ImageMagick's `o8x8`) and is handed the same curve
//! (`tone`), so pages and pictures match.

/// ImageMagick's `o8x8` threshold map (thresholds.xml), row by row.
const MAP: [u8; 64] = [
    1, 49, 13, 61, 4, 52, 16, 64, 33, 17, 45, 29, 36, 20, 48, 32, //
    9, 57, 5, 53, 12, 60, 8, 56, 41, 25, 37, 21, 44, 28, 40, 24, //
    3, 51, 15, 63, 2, 50, 14, 62, 35, 19, 47, 31, 34, 18, 46, 30, //
    11, 59, 7, 55, 10, 58, 6, 54, 43, 27, 39, 23, 42, 26, 38, 22,
];

/// Every value's dithered gray at every cell of the map, so a pixel costs
/// one lookup (16 KiB).
static PLAIN: Table = table(false);
/// `PLAIN` with the dark tones deepened.
static DEEP: Table = table(true);
/// `deepen` for every value, for crengine.
static DEEP_TONE: [u8; 256] = deep_tone();

type Table = [[u8; 256]; 64];

/// `deepen` makes values up to this pure black.
const BLACK: u32 = 10;
/// `deepen` leaves values from here up as they are.
const KNEE: u32 = 160;

/// Deeper blacks: black up to `BLACK`, then a gentle bend that is deepest
/// (14 levels) around 50 and gone at `KNEE`.
const fn deepen(v: u32) -> u32 {
    if v <= BLACK {
        return 0;
    }
    if v >= KNEE {
        return v;
    }
    // KNEE * (0.8 t + 0.2 t²), where t runs from 0 at BLACK to 1 at the knee.
    let (n, span) = (v - BLACK, KNEE - BLACK);
    KNEE * n * (4 * span + n) / (5 * span * span)
}

const fn deep_tone() -> [u8; 256] {
    let mut out = [0u8; 256];
    let mut v = 0;
    while v < 256 {
        out[v] = deepen(v as u32) as u8;
        v += 1;
    }
    out
}

/// The curve crengine applies to a book's images before dithering them.
pub fn tone(deep: bool) -> Option<&'static [u8; 256]> {
    deep.then_some(&DEEP_TONE)
}

const fn table(deep: bool) -> Table {
    let mut out = [[0u8; 256]; 64];
    let mut cell = 0;
    while cell < 64 {
        let mut v = 0;
        while v < 256 {
            let tone = if deep { deepen(v as u32) } else { v as u32 };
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
/// `y`, in place, with dark tones deepened when `deep`.
pub fn dither_row(row: &mut [u8], x: usize, y: usize, deep: bool) {
    let cells = row_cells(x, y, deep);
    for chunk in row.chunks_mut(8) {
        for (v, cell) in chunk.iter_mut().zip(cells) {
            *v = cell[*v as usize];
        }
    }
}

/// The map's cells for 8 pixels from screen column `x` of row `y`, so the
/// inner loop needs no index maths.
fn row_cells(x: usize, y: usize, deep: bool) -> [&'static [u8; 256]; 8] {
    let table = if deep { &DEEP } else { &PLAIN };
    std::array::from_fn(|k| &table[(y & 7) * 8 + ((x + k) & 7)])
}

/// Dithers a whole picture `width` pixels wide in place, keyed to its own
/// pixel (`x`, `y`) at the top left rather than to the screen: for pictures
/// dithered once, then copied as they are on every frame.
pub fn dither_picture(px: &mut [u8], width: usize, x: usize, y: usize, deep: bool) {
    for (i, row) in px.chunks_mut(width).enumerate() {
        dither_row(row, x, y + i, deep);
    }
}

/// `dither_row` from `src` into `dst`, flipping the result when `flip`
/// is `0xff` (a picture pre-flipped for dark mode is dithered first, so the
/// panel shows the same grays as in light mode).
pub fn dither_row_from(dst: &mut [u8], src: &[u8], x: usize, y: usize, flip: u8, deep: bool) {
    let cells = row_cells(x, y, deep);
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
        for (deep, v) in [false, true].into_iter().flat_map(|deep| (0..=255u8).map(move |v| (deep, v))) {
            for (y, row) in flat.as_chunks_mut::<8>().0.iter_mut().enumerate() {
                row.fill(v);
                dither_row(row, 3, y + 5, deep);
            }
            let want = tone(deep).map_or(v, |t| t[v as usize]);
            // Only the two nearest panel grays appear.
            let below = want / 17 * 17;
            assert!(flat.iter().all(|&o| o == below || o == below.saturating_add(17)), "{v}: {flat:?}");
            if want.is_multiple_of(17) {
                assert!(flat.iter().all(|&o| o == want), "{v}: panel gray {want} is speckled");
            }
            // An 8×8 tile averages to the value.
            let mean = flat.iter().map(|&o| o as f32).sum::<f32>() / 64.0;
            assert!((mean - want as f32).abs() <= 1.0, "{v}: mean {mean}");
        }
    }

    #[test]
    fn deeper_blacks_darken_the_dark_half_smoothly() {
        let tone = |v: u8| DEEP_TONE[v as usize] as i32;
        for v in 1..=255u8 {
            let (drop, step) = (v as i32 - tone(v), tone(v) - tone(v - 1));
            assert!((0..=14).contains(&drop), "{v}: {drop} darker");
            // No reversals or jumps, which would show as bands.
            assert!((0..=2).contains(&step), "{v}: step {step}");
        }
        assert_eq!([0, 10, 51, 102, 160, 255].map(tone), [0, 0, 37, 90, 160, 255]);
    }
}
