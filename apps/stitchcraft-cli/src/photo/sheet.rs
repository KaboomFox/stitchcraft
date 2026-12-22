//! A picture resampled to the size it sews at, its colours smoothed and ready to measure.
//!
//! **Resampled** with a tent filter as wide as a pixel of the larger grid: a large photo's pixels are averaged, and
//! a small one's are joined by straight lines. Colours are weighted by their alpha, so a transparent pixel's colour
//! counts for nothing. One pass over the picture's rows adds each to the rows it lies in.
//!
//! **Smoothed** over [`SMOOTH_MM`], in light rather than in code values and among opaque pixels alone, which takes
//! out the grain and the blocks of a JPEG file that would trace as specks.

use stitchcraft_core::{Exhausted, Meter, Mm, math};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::Lab;

use super::{Colour, Pixels, number, units};

/// How many pixels to the millimetre: a pixel is as wide as a row of thread, near enough.
pub const PER_MM: f64 = 4.0;
/// The most pixels: a picture sewn larger than about 35 cm across has fewer to the millimetre.
pub const MOST: f64 = 2_000_000.0;
/// The standard deviation of the smoothing, in millimetres.
pub const SMOOTH_MM: f64 = 0.15;
/// The exponent that turns a code value into light, near enough for an average.
const LIGHT: f64 = 2.2;
/// The least alpha Image Trace keeps a pixel at.
const KEPT: f64 = 128.0;

/// A picture at the size it sews.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// How many pixels to the millimetre it has.
    pub per_mm: f64,
    /// The colour of each pixel, smoothed; nothing for a transparent one.
    pub colours: Vec<Option<Colour>>,
}

impl Sheet {
    /// `picture` as it sews with its longer side `longer`.
    pub fn of(picture: Pixels<'_>, longer: Mm, meter: &mut Meter) -> Result<Sheet, Exhausted> {
        let (across, down) = (number(picture.width), number(picture.height));
        let (per_mm, [width, height]) = size(across, down, longer.get());
        let resampled = resampled(picture, width, height, meter)?;
        let colours = smoothed(&resampled, width, SMOOTH_MM * per_mm, meter)?;
        Ok(Sheet { width, height, per_mm, colours })
    }
}

/// How many pixels to the millimetre a picture of `across` × `down` pixels has at the size it sews, `longer` mm along
/// its longer side, [`PER_MM`] or fewer so that it has [`MOST`] pixels, and how many pixels across and down it has then.
fn size(across: f64, down: f64, longer: f64) -> (f64, [usize; 2]) {
    let mm = longer / across.max(down).max(1.0);
    let sides = [across, down].map(|side| side * mm);
    let area: f64 = sides.iter().product();
    let per_mm = PER_MM.min((MOST / area).sqrt());
    (per_mm, sides.map(|side| pixels(side * per_mm)))
}

/// `length` as whole pixels, 1 at the least.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Between 1 and MOST.
fn pixels(length: f64) -> usize {
    length.round().clamp(1.0, MOST) as usize
}

/// A pixel's colour with its share of light left through: red, green, blue, each times alpha, and alpha.
type Sum = [f64; 4];

/// `picture` as `width` × `height` pixels, each opaque in its colour or nothing.
fn resampled(picture: Pixels<'_>, width: usize, height: usize, meter: &mut Meter) -> Result<Vec<Option<Rgb>>, Exhausted> {
    let (columns, rows) = (tents(picture.width, width), tents(picture.height, height));
    let mut sums: Vec<Sum> = vec![[0.0; 4]; width * height];
    for (line, row) in picture.rgba.chunks_exact((picture.width * 4).max(1)).zip(&rows) {
        meter.charge(units(picture.width))?;
        let mut across: Vec<Sum> = vec![[0.0; 4]; width];
        for (pixel, column) in line.as_chunks::<4>().0.iter().zip(&columns) {
            let [r, g, b, a] = pixel.map(f64::from);
            for &(at, weight) in column {
                if let Some(sum) = across.get_mut(at) {
                    add(sum, [r * a, g * a, b * a, a], weight);
                }
            }
        }
        for &(at, weight) in row {
            for (sum, part) in sums.iter_mut().skip(at * width).zip(&across) {
                add(sum, *part, weight);
            }
        }
    }
    Ok(sums.into_iter().map(|[r, g, b, a]| (a.round() >= KEPT).then(|| Rgb::new(code(r / a), code(g / a), code(b / a)))).collect())
}

/// Adds `part` to `sum`, `weight` times.
fn add(sum: &mut Sum, part: Sum, weight: f64) {
    for (sum, part) in sum.iter_mut().zip(part) {
        *sum += part * weight;
    }
}

/// For each of `from` pixels in a row, the ones of the `to` pixels over the same length that it is part of, and how
/// much of each it is: each of those is a tent's worth of pixels, which add up to 1.
fn tents(from: usize, to: usize) -> Vec<Vec<(usize, f64)>> {
    let scale = number(from) / number(to).max(1.0);
    let half = scale.max(1.0);
    let mut parts: Vec<Vec<(usize, f64)>> = vec![Vec::new(); from];
    for at in 0..to {
        let middle = (number(at) + 0.5) * scale;
        let under = |i: usize| 1.0 - (number(i) + 0.5 - middle).abs() / half;
        let tent = (whole(middle - half)..from).map(|i| (i, under(i))).skip_while(|(_, share)| *share <= 0.0);
        let tent: Vec<(usize, f64)> = tent.take_while(|(_, share)| *share > 0.0).collect();
        let total: f64 = tent.iter().map(|(_, share)| share).sum();
        for (i, share) in tent {
            if let Some(part) = parts.get_mut(i) {
                part.push((at, share / total));
            }
        }
    }
    parts
}

/// The whole number at or under `x`, 0 for one under it.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A place in a row of at most 50,000,000 pixels.
fn whole(x: f64) -> usize {
    x.max(0.0) as usize
}

/// `x` as a code value.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to 0 to 255.
fn code(x: f64) -> u8 {
    x.round().clamp(0.0, 255.0) as u8
}

/// The pixels `rgb`, in rows of `width`, each the average of the opaque ones round it, with the weights of a bell
/// curve whose standard deviation is `deviation` pixels, 4 of them out.
fn smoothed(rgb: &[Option<Rgb>], width: usize, deviation: f64, meter: &mut Meter) -> Result<Vec<Option<Colour>>, Exhausted> {
    let reach = whole(4.0 * deviation + 0.5);
    let bell: Vec<f64> = (0..=reach).map(|i| math::exp(-0.5 * (number(i) / deviation) * (number(i) / deviation))).collect();
    let light: Vec<f64> = (0..=255u8).map(|code| math::pow(f64::from(code) / 255.0, LIGHT)).collect();
    let lit = |code: u8| light.get(usize::from(code)).copied().unwrap_or_default();
    let start: Vec<Sum> = rgb.iter().map(|rgb| rgb.map_or([0.0; 4], |c| [lit(c.r), lit(c.g), lit(c.b), 1.0])).collect();
    meter.charge(units(rgb.len()).saturating_mul(units(bell.len())))?;
    let across =
        averaged(&start, &bell, |at, step| (at % width + step < width).then_some(at + step), |at, step| (at % width >= step).then(|| at - step));
    let down = averaged(&across, &bell, |at, step| Some(at + step * width), |at, step| at.checked_sub(step * width));
    let dark = |light: f64| code(255.0 * math::pow(light, 1.0 / LIGHT));
    Ok(rgb
        .iter()
        .zip(down)
        .map(|(rgb, [r, g, b, a])| {
            rgb.map(|_| {
                let Lab { l, a, b } = Lab::from_rgb(Rgb::new(dark(r / a), dark(g / a), dark(b / a)));
                [l, a, b]
            })
        })
        .collect())
}

/// Each of `sums` with those `after` and `before` it by 1 to as many steps as `bell` has weights for, weighted.
fn averaged(sums: &[Sum], bell: &[f64], after: impl Fn(usize, usize) -> Option<usize>, before: impl Fn(usize, usize) -> Option<usize>) -> Vec<Sum> {
    let part = |at: Option<usize>| at.and_then(|at| sums.get(at)).copied().unwrap_or_default();
    (0..sums.len())
        .map(|at| {
            let mut sum = part(Some(at));
            for (step, &weight) in bell.iter().enumerate().skip(1) {
                add(&mut sum, part(after(at, step)), weight);
                add(&mut sum, part(before(at, step)), weight);
            }
            sum
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::cast_possible_truncation)] // At most 7 million.
    fn req_cli_031_each_new_pixel_is_a_tent_of_the_old_ones_that_adds_up_to_1() {
        // 4 pixels into 2: a tent 4 pixels wide round the edge between the first 2, whose shares are 3, 3 and 1.
        let sevenths = |parts: Vec<Vec<(usize, f64)>>| -> Vec<Vec<(usize, i64)>> {
            parts.into_iter().map(|part| part.into_iter().map(|(at, share)| (at, i64::from((share * 7.0 * 1e6).round() as i32))).collect()).collect()
        };
        let whole = 1_000_000;
        assert_eq!(
            sevenths(tents(4, 2)),
            [vec![(0, 3 * whole)], vec![(0, 3 * whole), (1, whole)], vec![(0, whole), (1, 3 * whole)], vec![(1, 3 * whole)]]
        );
        // As many as there are: each is itself. 2 into 4: straight lines between the 2.
        assert_eq!(tents(3, 3), [vec![(0, 1.0)], vec![(1, 1.0)], vec![(2, 1.0)]]);
        assert_eq!(tents(2, 4), [vec![(0, 1.0), (1, 0.75), (2, 0.25)], vec![(1, 0.25), (2, 0.75), (3, 1.0)]]);
        for (from, to) in [(100, 7), (7, 100), (13, 12), (1, 5), (5, 1)] {
            let mut sums = vec![0.0; to];
            for (at, share) in tents(from, to).into_iter().flatten() {
                sums[at] += share;
            }
            assert!(sums.iter().all(|sum: &f64| (sum - 1.0).abs() < 1e-9), "{from} {to}: {sums:?}");
        }
    }

    #[test]
    fn req_cli_028_a_picture_has_4_pixels_to_the_millimetre_and_fewer_past_2_million() {
        assert_eq!(size(300.0, 200.0, 90.0), (4.0, [360, 240]));
        assert_eq!(size(20.0, 40.0, 1000.0), (2.0, [1000, 2000]));
        assert_eq!(size(4000.0, 2000.0, 2000.0), (1.0, [2000, 1000]));
    }
}
