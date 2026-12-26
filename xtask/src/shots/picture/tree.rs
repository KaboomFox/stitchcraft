//! A tree before a white sky, drawn in code: a photo that has a drawing's flat pixels, and what `stitch` makes of it.
//!
//! **Why.** Half of such a photo is one white and the rest is too ragged to be flat, so by its flat pixels it is a drawing. Its
//! leaves fall into thousands of pieces, by which `stitch` tells it for the photo it is
//! (`docs/src/design/image-to-embroidery.md` › A photo that passes for a drawing).

use stitchcraft_cli::photo::{self, own};
use stitchcraft_core::Mm;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_plan::Rgb;
use tiny_skia::{Color, Pixmap};

use super::{SEWN_MM, SPACE, paste};

/// The side of the photo, in pixels, and of each part of the sheet.
const SIDE: usize = 1080;
const SHOWN: usize = 360;
/// The corner and the side of the part of the photo shown larger, in its pixels.
const PART: ([usize; 2], usize) = ([330, 500], 240);
/// How many leaves the tree has.
const LEAVES: usize = 26_000;
/// Where the grain and the leaves start.
const SEED: u64 = 20_261_226;

/// The photo, and a part of it larger: in the drawing's colours it would be traced in, and laid flat as a photo.
pub(super) fn told() -> Result<Vec<u8>, String> {
    let rgba = taken();
    let picture = photo::Pixels { width: SIDE, height: SIDE, rgba: &rgba };
    let own = photo::own_colours(picture).ok_or("its colours need more work than the budget has")?;
    if !photo::is_drawing(picture).map_err(|d| d.to_string())? || !photo::is_in_pieces(picture, &own).map_err(|d| d.to_string())? {
        return Err("the tree doesn't pass for a drawing in too many pieces".to_string());
    }
    let own = own::fewer(own, own::MOST, &[]);
    let longer = Mm::new(SEWN_MM).map_err(|e| e.to_string())?;
    let laid =
        photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut photo::Before::default())).map_err(|d| d.to_string())?;
    let laid = laid.ok_or("the tree has no opaque pixel")?;
    let shown = u32::try_from(SHOWN).map_err(|e| e.to_string())?;
    let mut sheet = Pixmap::new(3 * (shown + SPACE) + SPACE, shown + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &smaller(&rgba), shown, (SPACE, SPACE));
    let drawn: Vec<u8> = part(&rgba, SIDE).into_iter().flat_map(|pixel| nearest(pixel, &own)).collect();
    paste(&mut sheet, &drawn, shown, (shown + 2 * SPACE, SPACE));
    paste(&mut sheet, &part(&laid.rgba, laid.width).concat(), shown, (2 * shown + 3 * SPACE, SPACE));
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// The one of the colours `own` nearest to `pixel`.
fn nearest([r, g, b, _]: [u8; 4], own: &[own::Found]) -> [u8; 4] {
    let far = |rgb: Rgb| photo::apart(photo::colour(Rgb { r, g, b }), photo::colour(rgb));
    let nearest = own.iter().map(|one| one.rgb).min_by(|x, y| far(*x).total_cmp(&far(*y)));
    nearest.map_or([0; 4], |Rgb { r, g, b }| [r, g, b, u8::MAX])
}

/// The part of the photo shown larger, of the photo as `rgba`, `width` pixels wide: each pixel the one at its place.
fn part(rgba: &[u8], width: usize) -> Vec<[u8; 4]> {
    let ([left, top], side) = PART;
    let at = |from: usize, step: usize| (from * SHOWN + step * side) * width / (SHOWN * SIDE);
    let pixel = |x: usize, y: usize| rgba.get((y * width + x) * 4..).and_then(|rest| rest.first_chunk::<4>()).copied().unwrap_or_default();
    (0..SHOWN * SHOWN).map(|place| pixel(at(left, place % SHOWN), at(top, place / SHOWN))).collect()
}

/// The photo in [`SHOWN`] pixels a side: each the mean of a square.
fn smaller(rgba: &[u8]) -> Vec<u8> {
    let by = SIDE / SHOWN;
    let mean = |place: usize, channel: usize| {
        let (x, y) = (place % SHOWN * by, place / SHOWN * by);
        let sum: usize =
            (0..by * by).filter_map(|at| rgba.get(((y + at / by) * SIDE + x + at % by) * 4 + channel)).map(|level| usize::from(*level)).sum();
        u8::try_from(sum / (by * by)).unwrap_or(u8::MAX)
    };
    (0..SHOWN * SHOWN).flat_map(|place| [0, 1, 2, 3].map(|channel| mean(place, channel))).collect()
}

/// The photo's pixels: a trunk that forks into limbs, and leaves in the light and in the shade round them.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Each level is held in 0 to 255.
fn taken() -> Vec<u8> {
    let mut random = SplitMix64::new(SEED);
    let mut scene = vec![[250.0; 3]; SIDE * SIDE];
    // From where to where a limb goes, and how wide it is there.
    for ([x0, y0, wide0], [x1, y1, wide1]) in [
        ([540.0, 1080.0, 46.0], [545.0, 640.0, 26.0]),
        ([545.0, 700.0, 22.0], [330.0, 380.0, 6.0]),
        ([545.0, 660.0, 24.0], [560.0, 260.0, 5.0]),
        ([545.0, 720.0, 20.0], [780.0, 430.0, 6.0]),
        ([440.0, 540.0, 11.0], [250.0, 520.0, 4.0]),
        ([660.0, 580.0, 12.0], [850.0, 590.0, 4.0]),
    ] {
        for step in 0..=600 {
            let way = f64::from(step) / 600.0;
            let at = |from: f64, to: f64| from + (to - from) * way;
            dot(&mut scene, [at(x0, x1), at(y0, y1)], at(wide0, wide1), [74.0, 60.0, 48.0]);
        }
    }
    for _ in 0..LEAVES {
        // 3 numbers added lie near their middle more often than far off, as the leaves of a crown do.
        let mut near = |middle: f64, reach: f64| middle + (random.next_f64() + random.next_f64() + random.next_f64() - 1.5) * reach;
        let place = [near(545.0, 330.0), near(410.0, 270.0)];
        let lit = near(0.75, 0.35) - (place[0] - 545.0) / 1600.0;
        dot(&mut scene, place, near(2.9, 0.9), [112.0, 124.0, 58.0].map(|level| level * lit));
    }
    let mut pixels = Vec::with_capacity(SIDE * SIDE * 4);
    for colour in scene {
        // The sky is too bright for grain to show.
        let grain = if colour == [250.0; 3] { 0.0 } else { (random.next_f64() - 0.5) * 26.0 };
        pixels.extend(colour.map(|level| (level + grain).clamp(0.0, 255.0) as u8));
        pixels.push(u8::MAX);
    }
    pixels
}

/// Fills the disc of `radius` round `middle` in `scene` with `colour`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)] // A place in the scene, or none.
fn dot(scene: &mut [[f64; 3]], [x, y]: [f64; 2], radius: f64, colour: [f64; 3]) {
    let span = |middle: f64| (middle - radius).max(0.0) as usize..((middle + radius).max(0.0) as usize + 1).min(SIDE);
    for row in span(y) {
        for column in span(x) {
            let (across, down) = (column as f64 + 0.5 - x, row as f64 + 0.5 - y);
            if across * across + down * down < radius * radius
                && let Some(place) = scene.get_mut(row * SIDE + column)
            {
                *place = colour;
            }
        }
    }
}
