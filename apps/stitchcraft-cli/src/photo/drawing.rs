//! Whether a picture is a flat drawing, such as a logo, whose few colours are its own already.
//!
//! **The test.** A pixel is flat when the 4 beside it are its colour, but for the noise of a JPEG file ([`NOISE`]).
//! A picture is a flat drawing when enough of its pixels are flat ([`FLAT`]) and nearly all of those are of a few
//! colours ([`FEW`], [`SHARE`]). A soft edge's blends aren't flat, so they count for nothing, however the drawing
//! was smoothed. A photo's sky may be smooth, but its colour drifts through more than a few.
//!
//! **The bounds** lie between what was measured on 300 pictures of 30 drawings, in 3 sizes, with soft edges and as
//! JPEG files, and on 250 photos (`docs/src/design/image-to-embroidery.md` › A photo in its own colours).

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter};

use super::{Pixels, number, units};

/// How many levels of a channel a flat pixel's neighbours may lie from it.
pub const NOISE: u8 = 3;
/// The least share of a drawing's opaque pixels that are flat.
pub const FLAT: f64 = 0.25;
/// How many colours a drawing's flat pixels are of.
pub const FEW: usize = 8;
/// The least share of a drawing's flat pixels that are of those colours.
pub const SHARE: f64 = 0.9875;
/// How many levels of a channel wide the steps are that colours are counted in. A colour is its step and the
/// steps beside it.
const STEP: u8 = 4;
/// How many pixels are looked at, at the most, evenly over the picture.
const LOOKED_AT: usize = 1_000_000;

/// The colours of a picture's flat pixels, by their steps, and how many opaque pixels were looked at.
#[derive(Debug, Default, PartialEq, Eq)]
struct Flat {
    seen: usize,
    counts: BTreeMap<[u8; 3], usize>,
}

/// What a picture whose grain was taken off ([`super::grain`]) must show to be a flat drawing. Without its grain a photo is flatter
/// too, and by [`SHARE`] alone a bird in the sky is a drawing: the sky holds nearly every flat pixel.
#[derive(Clone, Copy, Debug)]
struct Cleaned {
    /// The least share of its flat pixels that are of [`FEW`] colours.
    share: f64,
    /// The least share of the flat pixels that a step of the ground holds.
    step: f64,
    /// The most steps that a drawing's ground has. A sky fades through more.
    fade: usize,
    /// How many steps from the ground's a pixel is still of it.
    near: u8,
    /// The most of the opaque pixels that lie beside the ground in a drawing of one colour.
    alone: f64,
    /// The least share of what lies beside the ground that is flat.
    flat: f64,
    /// The least share of those flat pixels that are of as many colours, the ground's left out.
    few: f64,
}

/// The bounds lie between 405 drawings with grain, of which 375 pass, and 40,805 photos, of which none does. A drawing's ground had up to
/// 10 steps, and that of the photos nearest to one 16 and more. In the others nothing beside the ground was flat.
const CLEANED: Cleaned = Cleaned { share: 0.9975, step: 0.005, fade: 12, near: 2, alone: 0.01, flat: 0.25, few: 0.995 };

/// Whether `picture` is a flat drawing.
pub fn is_drawing(picture: Pixels<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    let Flat { seen, counts } = flat(picture, LOOKED_AT, meter)?;
    let flat: usize = counts.values().sum();
    if flat == 0 || number(flat) < FLAT * number(seen) {
        return Ok(false);
    }
    Ok(number(of_few(counts, FEW, meter)?) >= SHARE * number(flat))
}

/// Whether `picture`, whose grain was taken off, is a flat drawing: by [`is_drawing`]'s test with a higher bar, by a ground that
/// doesn't fade, and by what lies beside that ground (`CLEANED`).
pub fn is_drawing_cleaned(picture: Pixels<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    let Flat { seen, mut counts } = flat(picture, LOOKED_AT, meter)?;
    let flat: usize = counts.values().sum();
    if flat == 0 || number(flat) < FLAT * number(seen) || number(of_few(counts.clone(), FEW, meter)?) < CLEANED.share * number(flat) {
        return Ok(false);
    }
    let ground = ground(&counts, meter)?;
    if ground.len() > CLEANED.fade {
        return Ok(false);
    }
    let of_ground = |step: &[u8; 3]| ground.iter().any(|of| beside(step, of, CLEANED.near));
    meter.charge(units(seen.saturating_mul(ground.len())))?;
    let mut rest = 0usize;
    looked_at(picture, LOOKED_AT, |_, _, pixel| rest += usize::from(!of_ground(&steps(pixel))));
    if number(rest) < CLEANED.alone * number(seen) {
        return Ok(true);
    }
    counts.retain(|step, _| !of_ground(step));
    let flat: usize = counts.values().sum();
    Ok(number(flat) >= CLEANED.flat * number(rest) && number(of_few(counts, FEW - 1, meter)?) >= CLEANED.few * number(flat))
}

/// The steps of the ground: the one with the most of the flat pixels `counts` counts, and those that lead on from it, each beside
/// the last and with its share of them.
fn ground(counts: &BTreeMap<[u8; 3], usize>, meter: &mut Meter) -> Result<Vec<[u8; 3]>, Exhausted> {
    let least = CLEANED.step * number(counts.values().sum());
    let mut left: Vec<[u8; 3]> = counts.iter().filter(|(_, count)| number(**count) >= least).map(|(step, _)| *step).collect();
    let mut ground: Vec<[u8; 3]> = most(counts).into_iter().collect();
    left.retain(|step| !ground.contains(step));
    let mut at = 0;
    while let Some(&from) = ground.get(at) {
        meter.charge(units(left.len()))?;
        ground.extend(left.extract_if(.., |step| beside(step, &from, 1)));
        at += 1;
    }
    Ok(ground)
}

/// The step with the most pixels.
fn most(counts: &BTreeMap<[u8; 3], usize>) -> Option<[u8; 3]> {
    counts.iter().rev().max_by_key(|(_, count)| **count).map(|(step, _)| *step)
}

/// Whether 2 colours' steps lie within `by` of each other in each channel.
fn beside(one: &[u8; 3], other: &[u8; 3], by: u8) -> bool {
    one.iter().zip(other).all(|(one, other)| one.abs_diff(*other) <= by)
}

/// The steps that the colour of `pixel` is counted in.
fn steps([r, g, b, _]: [u8; 4]) -> [u8; 3] {
    [r / STEP, g / STEP, b / STEP]
}

/// Calls `see` with the column, the row and the levels of each opaque pixel among `most` of `picture`'s or fewer, every so many along both
/// sides.
fn looked_at(picture: Pixels<'_>, most: usize, mut see: impl FnMut(usize, usize, [u8; 4])) {
    let Pixels { width, height, rgba } = picture;
    let apart = apart(width, height, most);
    for row in (0..height).step_by(apart) {
        for column in (0..width).step_by(apart) {
            let pixel = rgba.get((row * width + column) * 4..).and_then(|rest| rest.first_chunk::<4>());
            if let Some(pixel) = pixel.filter(|pixel| opaque(pixel)) {
                see(column, row, *pixel);
            }
        }
    }
}

/// How far apart the pixels are, along both sides, of which there are `most` or fewer.
pub fn apart(width: usize, height: usize, most: usize) -> usize {
    (1usize..).find(|apart| width.div_ceil(*apart).saturating_mul(height.div_ceil(*apart)) <= most).unwrap_or(1)
}

/// The flat pixels among `most` of `picture`'s or fewer, every so many along both sides. Their neighbours are the
/// picture's own.
fn flat(picture: Pixels<'_>, most: usize, meter: &mut Meter) -> Result<Flat, Exhausted> {
    let Pixels { width, height, rgba } = picture;
    let pixel = |at: usize| rgba.get(at.checked_mul(4)?..)?.first_chunk::<4>();
    let apart = apart(width, height, most);
    meter.charge(units(width.div_ceil(apart).saturating_mul(height.div_ceil(apart))))?;
    let mut found = Flat::default();
    looked_at(picture, most, |column, row, of| {
        let [r, g, b, _] = of;
        let at = row * width + column;
        found.seen += 1;
        let left = column.checked_sub(1).and(at.checked_sub(1));
        let right = (column + 1 < width).then_some(at + 1);
        let alike = |other: &[u8; 4]| opaque(other) && [r, g, b].iter().zip(other).all(|(one, other)| one.abs_diff(*other) <= NOISE);
        if [left, right, at.checked_sub(width), at.checked_add(width)].into_iter().all(|at| at.and_then(pixel).is_some_and(alike)) {
            *found.counts.entry(steps(of)).or_default() += 1;
        }
    });
    Ok(found)
}

/// Whether Image Trace keeps `pixel`.
pub fn opaque(pixel: &[u8; 4]) -> bool {
    pixel.last().is_some_and(|alpha| *alpha >= 128)
}

/// How many of the pixels `counts` counts by their colours' steps are of `few` colours: the step with the most
/// pixels left and those beside it, one colour after another.
fn of_few(mut counts: BTreeMap<[u8; 3], usize>, few: usize, meter: &mut Meter) -> Result<usize, Exhausted> {
    let mut held = 0;
    for _ in 0..few {
        meter.charge(units(counts.len()))?;
        let Some(most) = most(&counts) else { break };
        counts.retain(|step, count| {
            let of = beside(step, &most, 1);
            held += if of { *count } else { 0 };
            !of
        });
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    fn found(width: usize, height: usize, most: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> (Flat, u64) {
        let rgba: Vec<u8> = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect();
        let mut meter = Budget::DEFAULT.meter();
        let flat = flat(Pixels { width, height, rgba: &rgba }, most, &mut meter).unwrap();
        (flat, Budget::DEFAULT.max_work - meter.work_left())
    }

    #[test]
    fn req_cli_029_a_pixel_at_a_side_of_the_picture_is_not_flat_and_each_colour_is_counted_by_its_steps() {
        // Of 6 × 4 pixels of one colour, the 4 × 2 inside have 4 neighbours each.
        let plain = found(6, 4, 1_000, |_, _| [43, 90, 201, 255]);
        assert_eq!(plain, (Flat { seen: 24, counts: BTreeMap::from([([10, 22, 50], 8)]) }, 24));
        // 3 levels apart is noise, and 4 is another colour. A transparent pixel is none, nor flat beside.
        let noisy = |step: u8| found(5, 5, 1_000, move |x, _| [40 + step * u8::from(x == 2), 90, 200, 255]).0.counts.values().sum::<usize>();
        assert_eq!((noisy(3), noisy(4)), (9, 0));
        let clear = found(5, 5, 1_000, |x, y| [40, 90, 200, if (x, y) == (2, 2) { 127 } else { 128 }]).0;
        assert_eq!((clear.seen, clear.counts.values().sum::<usize>()), (24, 4));
        // Every other pixel along both sides, when that many are enough.
        let sparse = found(6, 6, 9, |_, _| [40, 90, 200, 255]);
        assert_eq!((sparse.0.seen, sparse.0.counts.values().sum::<usize>(), sparse.1), (9, 4, 9));
    }

    #[test]
    fn req_cli_029_a_quarter_of_the_pixels_flat_is_enough() {
        // 4 × 4 pixels of one colour: the 4 inside are flat, exactly a quarter. Of 4 × 3, 2 of 12.
        for (height, drawing) in [(4, true), (3, false)] {
            let rgba = [40, 90, 200, 255].repeat(4 * height);
            assert_eq!(is_drawing(Pixels { width: 4, height, rgba: &rgba }, &mut Budget::DEFAULT.meter()), Ok(drawing));
        }
    }

    /// Whether `width` × `height` pixels, each the grey, or the colour, `at` gives its place, are told a drawing once their grain is off.
    fn told(width: usize, height: usize, at: impl Fn(usize, usize) -> [u8; 3]) -> bool {
        let rgba: Vec<u8> =
            (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| [at(x, y), [255; 3]].concat().into_iter().take(4)).collect();
        is_drawing_cleaned(Pixels { width, height, rgba: &rgba }, &mut Budget::DEFAULT.meter()).unwrap()
    }

    /// 9 colours far from each other.
    const APART: [[u8; 3]; 9] =
        [[100, 100, 100], [200, 0, 0], [0, 200, 0], [0, 0, 200], [200, 200, 0], [0, 200, 200], [200, 0, 200], [240, 240, 240], [0, 0, 0]];

    #[test]
    fn req_cli_068_the_ground_is_the_commonest_colour_and_what_leads_on_from_it() {
        let grey = |step: u8| [step; 3];
        // Of 1,000 flat pixels a step needs 5. The one at 13 has 4, so the 6 at 14 aren't reached.
        let counts = BTreeMap::from([(grey(10), 970), (grey(11), 5), (grey(12), 5), (grey(13), 4), (grey(14), 6), ([9, 11, 10], 10)]);
        let mut found = ground(&counts, &mut Budget::DEFAULT.meter()).unwrap();
        found.sort_unstable();
        assert_eq!(found, [[9, 11, 10], grey(10), grey(11), grey(12)]);
        assert_eq!(ground(&BTreeMap::new(), &mut Budget::DEFAULT.meter()), Ok(vec![]));
    }

    #[test]
    fn req_cli_068_a_ground_that_fades_through_more_than_12_steps_is_a_sky() {
        // Bars, each one step of 4 levels lighter than the last.
        let fade = |bars: usize| told(bars * 20, 60, |x, _| [u8::try_from(100 + x / 20 * 4).unwrap(); 3]);
        assert_eq!([fade(1), fade(12), fade(13)], [true, true, false]);
        // A quarter of all pixels flat is enough: the 4 inside of 4 × 4, and of 4 × 3 only 2.
        assert_eq!([4, 3].map(|height| told(4, height, |_, _| [100; 3])), [true, false]);
        assert!(!told(2, 2, |_, _| [100; 3]));
    }

    #[test]
    fn req_cli_068_what_lies_beside_the_ground_is_flat_too_unless_it_is_next_to_nothing() {
        // Single pixels on a ground of 100 × 100: up to 2 steps off it they are of it, and under 1 % of the picture they are nothing.
        let specks = |count: usize, level: u8| {
            told(100, 100, move |x, y| if x % 5 == 2 && y % 5 == 2 && y / 5 * 20 + x / 5 < count { [level; 3] } else { [100; 3] })
        };
        assert_eq!([specks(400, 108), specks(400, 112), specks(99, 200), specks(100, 200)], [true, false, true, false]);
        // 16 blocks of 4 × 4 pixels have a quarter of them flat, and of 4 × 3 fewer.
        let inside = |tall: usize| {
            told(100, 100, move |x, y| if (10..14).contains(&(x % 25)) && (10..10 + tall).contains(&(y % 25)) { [200; 3] } else { [100; 3] })
        };
        assert_eq!([inside(4), inside(3)], [true, false]);
    }

    #[test]
    fn req_cli_068_the_colours_are_counted_with_the_ground_and_without_it() {
        // On a ground 7 colours in blocks of 10 × 10, and an eighth in one of `side`: with 9 flat pixels it is 2 % of theirs, and with 1 0.2 %.
        let eighth = |side: usize| {
            told(100, 100, move |x, y| match (x, y) {
                (_, 10..20) if x % 14 < 10 && x < 98 => APART[1 + x / 14],
                _ if (50..50 + side).contains(&x) && (50..50 + side).contains(&y) => APART[8],
                _ => APART[0],
            })
        };
        assert_eq!([eighth(3), eighth(5)], [true, false]);
        // 8 colours in bars of 40 × 60, and in the first a patch of a ninth: 42 flat pixels are 0.24 % of all, and 48 0.27 %.
        let ninth =
            |wide: usize| told(320, 60, move |x, y| if (10..10 + wide).contains(&x) && (10..18).contains(&y) { APART[8] } else { APART[x / 40] });
        assert_eq!([ninth(9), ninth(10)], [true, false]);
        // Bars 3 pixels tall have a flat pixel for each column but their first and last. 399 of 400 in 8 colours are just enough.
        let bars = |wide: usize| told(415 + wide, 3, move |x, _| APART[if x < 415 { x / 52 } else { 8 }]);
        assert_eq!([bars(3), bars(4)], [true, false]);
    }
}
