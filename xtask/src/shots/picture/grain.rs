//! A badge with grain, drawn in code: as it is given, laid flat as the photo it was taken for, and without its grain.
//!
//! **Why.** Grain of a few levels is hard to see, and what it did to a drawing isn't
//! (`docs/src/design/image-to-embroidery.md` › Grain in a drawing).

use stitchcraft_cli::photo;
use stitchcraft_core::Mm;
use stitchcraft_core::rng::SplitMix64;
use tiny_skia::{Color, Pixmap};

use super::{SEWN_MM, SPACE, paste};

/// The side of the badge, in pixels.
const SIDE: usize = 360;
/// How many places along each side of a pixel its colour is the mean of, so that edges are soft.
const FINER: usize = 4;
/// How many levels of 255 the grain lies off a colour at the most.
const GRAIN: f64 = 14.0;
/// Where the grain starts.
const SEED: u64 = 20_261_229;

/// The badge with grain, laid flat as a photo, and as `stitch` traces it.
pub(super) fn taken_off() -> Result<Vec<u8>, String> {
    let rgba = badge();
    let picture = photo::Pixels { width: SIDE, height: SIDE, rgba: &rgba };
    if photo::is_drawing(picture).map_err(|d| d.to_string())? {
        return Err("the badge is told a drawing with its grain".to_string());
    }
    let clean = photo::under_grain(picture).map_err(|d| d.to_string())?.ok_or("no drawing is found under the grain")?;
    let longer = Mm::new(SEWN_MM).map_err(|e| e.to_string())?;
    let laid =
        photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut photo::Before::default())).map_err(|d| d.to_string())?;
    let laid = laid.ok_or("the badge has no opaque pixel")?;
    let shown = u32::try_from(SIDE).map_err(|e| e.to_string())?;
    let mut sheet = Pixmap::new(3 * (shown + SPACE) + SPACE, shown + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &rgba, shown, (SPACE, SPACE));
    paste(&mut sheet, &sized(&laid.rgba, laid.width), shown, (shown + 2 * SPACE, SPACE));
    paste(&mut sheet, &clean, shown, (2 * shown + 3 * SPACE, SPACE));
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// The square picture `rgba`, `width` pixels wide, in [`SIDE`]: each pixel the one at its place.
fn sized(rgba: &[u8], width: usize) -> Vec<u8> {
    let pixel = |x: usize, y: usize| rgba.get((y * width + x) * 4..).and_then(|rest| rest.first_chunk::<4>()).copied().unwrap_or_default();
    (0..SIDE * SIDE).flat_map(|place| pixel(place % SIDE * width / SIDE, place / SIDE * width / SIDE)).collect()
}

/// The badge's pixels, each with grain of its own.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // Each level is held in 0 to 255.
fn badge() -> Vec<u8> {
    let mut random = SplitMix64::new(SEED);
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for place in 0..SIDE * SIDE {
        let mut sum = [0.0; 3];
        for part in 0..FINER * FINER {
            let at = |pixel: usize, part: usize| pixel as f64 + (part as f64 + 0.5) / FINER as f64;
            let own = colour(at(place % SIDE, part % FINER), at(place / SIDE, part / FINER));
            sum.iter_mut().zip(own).for_each(|(sum, own)| *sum += own / (FINER * FINER) as f64);
        }
        pixels.extend(sum.map(|level| (level + (random.next_f64() - 0.5) * 2.0 * GRAIN).round().clamp(0.0, 255.0) as u8));
        pixels.push(u8::MAX);
    }
    pixels
}

/// The badge's colour at a place: a boat on waves and a small word in a ring, all in navy lines on cream.
fn colour(x: f64, y: f64) -> [f64; 3] {
    let [cream, navy] = [[240.0, 228.0, 200.0], [28.0, 44.0, 92.0]];
    let far = ((x - 180.0) * (x - 180.0) + (y - 180.0) * (y - 180.0)).sqrt();
    if (154.0..162.0).contains(&far) || (166.0..169.0).contains(&far) {
        return navy;
    }
    if LINES.iter().any(|(from, to, wide)| off(x, y, *from, *to) < wide / 2.0) || WORD.iter().any(|(from, to)| off(x, y, *from, *to) < 2.0) {
        return navy;
    }
    // Waves, each a line that goes up and down.
    let wave = |along: f64| 1.0 - ((along / 24.0).fract() * 2.0 - 1.0).abs();
    let inside = [(226.0, 0.0), (238.0, 12.0)].iter().any(|(top, along)| {
        let line = top - 8.0 * wave(x + along);
        (62.0..298.0).contains(&x) && y > line && y < line + 3.0
    });
    let hull = (194.0..216.0).contains(&y) && x > 100.0 + (y - 194.0) * 0.9 && x < 260.0 - (y - 194.0) * 0.9;
    if inside || (hull && !(201.0..204.0).contains(&y)) { navy } else { cream }
}

/// The mast, and the seams and the edges of the sails: from where to where each goes, and how wide it is.
const LINES: &[([f64; 2], [f64; 2], f64)] = &[
    ([180.0, 50.0], [180.0, 194.0], 5.0),
    ([188.0, 58.0], [188.0, 184.0], 3.0),
    ([188.0, 58.0], [250.0, 184.0], 3.0),
    ([188.0, 184.0], [250.0, 184.0], 3.0),
    ([188.0, 100.0], [208.0, 100.0], 2.0),
    ([188.0, 128.0], [222.0, 128.0], 2.0),
    ([188.0, 156.0], [236.0, 156.0], 2.0),
    ([172.0, 70.0], [172.0, 184.0], 3.0),
    ([172.0, 70.0], [122.0, 184.0], 3.0),
    ([172.0, 184.0], [122.0, 184.0], 3.0),
    ([172.0, 110.0], [155.0, 110.0], 2.0),
    ([172.0, 134.0], [144.0, 134.0], 2.0),
    ([172.0, 158.0], [134.0, 158.0], 2.0),
];

/// The strokes of the word HAVEN.
const WORD: &[([f64; 2], [f64; 2])] = &[
    ([119.0, 262.0], [119.0, 286.0]),
    ([133.0, 262.0], [133.0, 286.0]),
    ([119.0, 274.0], [133.0, 274.0]),
    ([143.0, 286.0], [152.0, 262.0]),
    ([152.0, 262.0], [161.0, 286.0]),
    ([146.0, 278.0], [158.0, 278.0]),
    ([168.0, 262.0], [177.0, 286.0]),
    ([177.0, 286.0], [186.0, 262.0]),
    ([196.0, 262.0], [196.0, 286.0]),
    ([196.0, 262.0], [209.0, 262.0]),
    ([196.0, 274.0], [207.0, 274.0]),
    ([196.0, 286.0], [209.0, 286.0]),
    ([220.0, 286.0], [220.0, 262.0]),
    ([220.0, 262.0], [236.0, 286.0]),
    ([236.0, 286.0], [236.0, 262.0]),
];

/// How far the place `x`, `y` lies from the line between 2 places.
fn off(x: f64, y: f64, [x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> f64 {
    let (across, down) = (x1 - x0, y1 - y0);
    let along = (((x - x0) * across + (y - y0) * down) / (across * across + down * down)).clamp(0.0, 1.0);
    let (right, below) = (x - x0 - along * across, y - y0 - along * down);
    (right * right + below * below).sqrt()
}
