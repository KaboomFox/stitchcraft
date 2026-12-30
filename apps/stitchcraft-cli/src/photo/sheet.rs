//! A picture resampled to the size it sews at, its colours smoothed and ready to measure.
//!
//! **Resampled** with a tent filter as wide as a pixel of the larger grid: a large photo's pixels are averaged, and
//! a small one's are joined by straight lines. Colours are weighted by their alpha, so a transparent pixel's colour
//! counts for nothing. One pass over the picture's rows adds each to the rows it lies in.
//!
//! **Smoothed** ([`Sheet::smooth`]) in light rather than in code values and among opaque pixels alone, which takes
//! out the grain and the blocks of a JPEG file that would trace as specks.
//!
//! **Averaged** ([`Sheet::soft`]) over wider and wider circles, a photo says what a place shows and what lies round
//! it: a place's fine light and dark ([`Sheet::fine`]) is the lightness a narrow average keeps and a wide one loses.

use stitchcraft_core::{Exhausted, Meter, Mm, math};
use stitchcraft_plan::Rgb;

use super::{Colour, Pixels, apart, colour, number, units};

/// How many pixels to the millimetre: a pixel is as wide as a row of thread, near enough.
pub const PER_MM: f64 = 4.0;
/// The most pixels a photo is laid from: 250 cm² at [`PER_MM`]. One sewn larger has fewer to the millimetre.
pub const MOST: usize = 400_000;
/// The most pixels a photo's colours are picked from and its look-alikes looked for in: 90 × 90 mm at [`PER_MM`]. Both go
/// over the photo many times, and neither sees more in a finer picture.
pub const FEW: usize = 130_000;
/// The standard deviation a place's fine light and dark is judged against, in millimetres.
const WIDE_MM: f64 = 1.2;
/// The standard deviation of what a person sees as one place, in millimetres.
const STRENGTH_MM: f64 = 0.4;
/// The standard deviation of the circle the strength of the fine light and dark is taken over, in millimetres.
const ROUND_MM: f64 = 2.0;
/// The standard deviation of what counts as round a place, in millimetres.
const FIELD_MM: f64 = 3.0;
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
    /// Each pixel; nothing for a transparent one.
    rgb: Vec<Option<Rgb>>,
    /// Each pixel's colour, black for a transparent one, and 1, or 0 for a transparent one.
    colours: Vec<Sum>,
}

impl Sheet {
    /// `picture` as it sews with its longer side `longer`, in about `most` pixels or fewer.
    pub fn of(picture: Pixels<'_>, longer: Mm, most: usize, meter: &mut Meter) -> Result<Sheet, Exhausted> {
        let (across, down) = (number(picture.width), number(picture.height));
        let (per_mm, [width, height]) = size([across, down], longer.get(), number(most));
        let rgb = resampled(picture, width, height, meter)?;
        Ok(Sheet::new(width, per_mm, rgb))
    }

    /// `picture` with its longer side in `side` pixels, which sews `longer`.
    pub fn across(picture: Pixels<'_>, side: usize, longer: Mm, meter: &mut Meter) -> Result<Sheet, Exhausted> {
        let by = number(side) / number(picture.width.max(picture.height).max(1));
        let [width, height] = [picture.width, picture.height].map(|side| pixels(number(side) * by));
        let rgb = resampled(picture, width, height, meter)?;
        Ok(Sheet::new(width, number(side) / longer.get(), rgb))
    }

    /// The pixels `rgb`, in rows of `width`, `per_mm` to the millimetre.
    pub(super) fn new(width: usize, per_mm: f64, rgb: Vec<Option<Rgb>>) -> Sheet {
        let height = rgb.len().checked_div(width).unwrap_or_default();
        let colours = rgb.iter().map(|rgb| rgb.map_or([0.0; 4], |rgb| with(colour(rgb), 1.0))).collect();
        Sheet { width, height, per_mm, rgb, colours }
    }

    /// The same picture with each pixel in the colour of the one that `from` gives for it, transparent for none.
    pub(super) fn taking(&self, from: &[Option<usize>]) -> Sheet {
        let rgb = from.iter().map(|from| self.rgb.get((*from)?).copied().flatten()).collect();
        Sheet::new(self.width, self.per_mm, rgb)
    }

    /// The same pixels, sewn so small that [`PER_MM`] of them are a millimetre.
    pub fn smaller(self) -> Sheet {
        Sheet { per_mm: PER_MM, ..self }
    }

    /// The pixel at `place`, counted row by row; nothing for a transparent one.
    pub(super) fn rgb(&self, place: usize) -> Option<Rgb> {
        self.rgb.get(place).copied().flatten()
    }

    /// The colour of the pixel at `place`, counted row by row; nothing for a transparent one.
    pub fn at(&self, place: usize) -> Option<Colour> {
        self.rgb.get(place).copied().flatten().map(colour)
    }

    /// The grey picture `levels`, `across` × `down` pixels of the photo this sheet is of, on the sheet's own pixels, from 0 for
    /// black to 1.
    pub fn greys(&self, levels: &[u8], [across, down]: [usize; 2], meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let rgba: Vec<u8> = levels.iter().flat_map(|level| [*level, *level, *level, u8::MAX]).collect();
        let greys = resampled(Pixels { width: across, height: down, rgba: &rgba }, self.width, self.height, meter)?;
        Ok(greys.into_iter().map(|grey| grey.map_or(0.0, |grey| f64::from(grey.r) / 255.0)).collect())
    }

    /// Whether each pixel is opaque.
    pub fn opaque(&self) -> impl Iterator<Item = bool> + '_ {
        self.rgb.iter().map(Option::is_some)
    }

    /// Each pixel's colour smoothed over `mm`, the standard deviation of a bell curve; nothing for a transparent one.
    pub fn smooth(&self, mm: f64, meter: &mut Meter) -> Result<Vec<Option<Colour>>, Exhausted> {
        let light: Vec<f64> = (0..=255u8).map(|code| math::pow(f64::from(code) / 255.0, LIGHT)).collect();
        let lit = |code: u8| light.get(usize::from(code)).copied().unwrap_or_default();
        let start: Vec<Sum> = self.rgb.iter().map(|rgb| rgb.map_or([0.0; 4], |c| [lit(c.r), lit(c.g), lit(c.b), 1.0])).collect();
        let dark = |light: f64| code(255.0 * math::pow(light, 1.0 / LIGHT));
        let smooth = averaged(&start, self.width, mm * self.per_mm, meter)?;
        let of = |(rgb, [r, g, b]): (&Option<Rgb>, Colour)| rgb.map(|_| colour(Rgb::new(dark(r), dark(g), dark(b))));
        Ok(self.rgb.iter().zip(smooth).map(of).collect())
    }

    /// The mean colour round each pixel, transparent ones too, over `mm`, the standard deviation of a bell curve.
    pub fn soft(&self, mm: f64, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
        averaged(&self.colours, self.width, mm * self.per_mm, meter)
    }

    /// The share of the pixels round each pixel that are opaque, over `mm`, the standard deviation of a bell curve.
    pub fn covered(&self, mm: f64, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let opaque: Vec<Sum> = self.opaque().map(|opaque| [f64::from(u8::from(opaque)), 0.0, 0.0, 1.0]).collect();
        Ok(averaged(&opaque, self.width, mm * self.per_mm, meter)?.into_iter().map(|[share, ..]| share).collect())
    }

    /// The fine light and dark of each pixel: the mean lightness round it over `near` mm less that over `WIDE_MM`.
    pub fn fine(&self, near: f64, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let (near, wide) = (self.soft(near, meter)?, self.soft(WIDE_MM, meter)?);
        Ok(near.iter().zip(&wide).map(|([l, ..], [m, ..])| l - m).collect())
    }

    /// The median over the photo of its fine light and dark's strength: the root of the mean square within `ROUND_MM`.
    /// It tells a photo of fur or grass from one of a clear sky.
    pub fn contrast(&self, meter: &mut Meter) -> Result<f64, Exhausted> {
        let fine = self.fine(STRENGTH_MM, meter)?;
        let square: Vec<Sum> = fine.iter().zip(&self.colours).map(|(fine, [.., one])| [fine * fine * one, 0.0, 0.0, *one]).collect();
        let round = averaged(&square, self.width, ROUND_MM * self.per_mm, meter)?;
        let mut strengths: Vec<f64> =
            round.iter().zip(self.opaque()).filter(|(_, opaque)| *opaque).map(|([square, ..], _)| square.max(0.0).sqrt()).collect();
        strengths.sort_by(f64::total_cmp);
        Ok(strengths.get(strengths.len() / 2).copied().unwrap_or_default())
    }

    /// How far each pixel stands out from what is round it: its colour's mean over `STRENGTH_MM` against that over
    /// `FIELD_MM`.
    pub fn stands_out(&self, meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
        let (near, field) = (self.soft(STRENGTH_MM, meter)?, self.soft(FIELD_MM, meter)?);
        Ok(near.iter().zip(&field).map(|(near, field)| apart(*near, *field)).collect())
    }
}

/// `colour` with `one` after it.
fn with([l, a, b]: Colour, one: f64) -> Sum {
    [l, a, b, one]
}

/// How many pixels to the millimetre a picture of `across` × `down` pixels has at the size it sews, `longer` mm along
/// its longer side, [`PER_MM`] or fewer so that it has `most` pixels, and how many pixels across and down it has then.
fn size([across, down]: [f64; 2], longer: f64, most: f64) -> (f64, [usize; 2]) {
    let mm = longer / across.max(down).max(1.0);
    let sides = [across, down].map(|side| side * mm);
    let area: f64 = sides.iter().product();
    let per_mm = PER_MM.min((most / area).sqrt());
    (per_mm, sides.map(|side| pixels(side * per_mm)))
}

/// `length` as whole pixels, 1 at the least.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Between 1 and MOST.
fn pixels(length: f64) -> usize {
    length.round().clamp(1.0, number(MOST)) as usize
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
pub(super) fn whole(x: f64) -> usize {
    x.max(0.0) as usize
}

/// `x` as a code value.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to 0 to 255.
pub(super) fn code(x: f64) -> u8 {
    x.round().clamp(0.0, 255.0) as u8
}

/// Each of `sums`, in rows of `width`, averaged with those round it by the last number of each, with the weights of a
/// bell curve whose standard deviation is `deviation` pixels, 4 of them out; 0 where none is in reach.
fn averaged(sums: &[Sum], width: usize, deviation: f64, meter: &mut Meter) -> Result<Vec<Colour>, Exhausted> {
    let reach = whole(4.0 * deviation + 0.5);
    let far = |at: usize| number(at.abs_diff(reach)) / deviation;
    let bell: Vec<f64> = (0..=2 * reach).map(|at| math::exp(-0.5 * far(at) * far(at))).collect();
    meter.charge(units(sums.len()).saturating_mul(units(reach + 1)))?;
    let height = sums.len().checked_div(width).unwrap_or_default();
    // Along the rows, and the rows turned into columns; and again, which turns them back.
    let down = along(&along(sums, width, &bell), height, &bell);
    Ok(down.into_iter().map(|[x, y, z, w]| if w > 0.0 { [x / w, y / w, z / w] } else { [0.0; 3] }).collect())
}

/// Each of `sums`, in rows of `width`, with those beside it in its row weighted by `bell`, whose middle is its own
/// weight; the rows of the result are the columns of `sums`.
fn along(sums: &[Sum], width: usize, bell: &[f64]) -> Vec<Sum> {
    let (reach, height) = (bell.len() / 2, sums.len().checked_div(width).unwrap_or_default());
    let mut turned: Vec<Sum> = vec![[0.0; 4]; sums.len()];
    for (y, row) in sums.chunks_exact(width.max(1)).enumerate() {
        for (x, sum) in turned.iter_mut().skip(y).step_by(height.max(1)).enumerate() {
            let beside = row.iter().skip(x.saturating_sub(reach)).zip(bell.iter().skip(reach.saturating_sub(x)));
            *sum = beside.fold([0.0; 4], |[p, q, r, s], ([x, y, z, w], weight)| [p + x * weight, q + y * weight, r + z * weight, s + w * weight]);
        }
    }
    turned
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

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
    fn req_cli_047_a_place_is_covered_by_the_share_of_the_opaque_pixels_round_it() {
        let mut meter = Budget::DEFAULT.meter();
        let sheet = Sheet::new(21, 4.0, (0..21).map(|x| (x >= 10).then(|| Rgb::new(9, 9, 9))).collect());
        let covered = sheet.covered(0.5, &mut meter).unwrap();
        // Half a pixel into the opaque side it is a little over a half, as much as it is under on the other.
        assert!(covered.windows(2).all(|two| two[0] <= two[1]) && covered[0] == 0.0 && covered[20] == 1.0, "{covered:?}");
        assert!((covered[10] + covered[9] - 1.0).abs() < 1e-9 && (0.55..0.65).contains(&covered[10]), "{covered:?}");
    }

    #[test]
    fn req_cli_032_a_picture_has_4_pixels_to_the_millimetre_and_fewer_past_the_most() {
        let size = |sides: [f64; 2], longer: f64| size(sides, longer, 1e6);
        assert_eq!(size([300.0, 200.0], 90.0), (4.0, [360, 240]));
        assert_eq!(size([20.0, 40.0], 1000.0), (2.0_f64.sqrt(), [707, 1414]));
        assert_eq!(size([4000.0, 1000.0], 2000.0), (1.0, [2000, 500]));
    }

    #[test]
    fn req_cli_031_an_average_weighs_a_row_by_its_bell_and_turns_it_into_a_column() {
        // 3 across and 2 down, with a bell of a half to each side.
        let sums: Vec<Sum> = [1.0, 2.0, 4.0, 10.0, 20.0, 40.0].map(|x| [x, 2.0 * x, 3.0 * x, 1.0]).to_vec();
        let turned = along(&sums, 3, &[0.5, 1.0, 0.5]);
        assert_eq!(turned.iter().map(|sum| sum[0]).collect::<Vec<_>>(), [2.0, 20.0, 4.5, 45.0, 5.0, 50.0]);
        assert_eq!(turned[0], [2.0, 4.0, 6.0, 1.5]);
    }

    #[test]
    fn req_cli_031_a_place_with_no_opaque_pixel_near_it_shows_black() {
        // 40 transparent pixels in a row and a white one, 1 to the millimetre: an average over 1 mm reaches 4 of them.
        let rgb: Vec<Option<Rgb>> = (0..41).map(|x| (x == 40).then_some(Rgb::new(255, 255, 255))).collect();
        let soft = Sheet::new(41, 1.0, rgb).soft(1.0, &mut stitchcraft_core::Budget::DEFAULT.meter()).unwrap();
        assert_eq!((soft[0], soft[35]), ([0.0; 3], [0.0; 3]));
        assert!((soft[36][0] - 100.0).abs() < 0.1 && soft.iter().flatten().all(|part| part.is_finite()));
    }

    fn meter() -> Meter {
        stitchcraft_core::Budget::DEFAULT.meter()
    }

    /// A row of greys, `per_mm` to the millimetre, or transparent pixels.
    fn row(codes: &[Option<u8>], per_mm: f64) -> Sheet {
        Sheet::new(codes.len(), per_mm, codes.iter().map(|code| code.map(|code| Rgb::new(code, code, code))).collect())
    }

    #[test]
    fn req_cli_031_a_photo_is_smoothed_in_light_and_averaged_in_lightness() {
        // Black beside white, half a millimetre apart, averaged over that: a pixel beside weighs exp(−1/2), 0.6065, of its own.
        // So black has 0.3775 of white's light, code 164, and white keeps 0.6225, code 206.
        let sheet = row(&[Some(0), Some(255)], 2.0);
        let grey = |code: u8| Some(colour(Rgb::new(code, code, code)));
        assert_eq!(sheet.smooth(0.5, &mut meter()).unwrap(), [grey(164), grey(206)]);
        let soft = sheet.soft(0.5, &mut meter()).unwrap();
        assert!((soft[0][0] - 37.754).abs() < 0.01 && (soft[1][0] - 62.246).abs() < 0.01, "{soft:?}");
    }

    #[test]
    fn req_cli_032_a_place_s_fine_light_and_dark_and_how_far_it_stands_out_are_2_averages_apart() {
        let sheet = row(&[Some(20), Some(200), Some(90)], 2.0);
        let soft = |mm: f64| sheet.soft(mm, &mut meter()).unwrap();
        let (narrow, wide) = (soft(0.3), soft(1.2));
        let less: Vec<f64> = narrow.iter().zip(&wide).map(|(x, y)| x[0] - y[0]).collect();
        assert!(less[0] < -1.0 && less[1] > 1.0);
        assert_eq!(sheet.fine(0.3, &mut meter()).unwrap(), less);
        let out: Vec<f64> = soft(0.4).iter().zip(&soft(3.0)).map(|(x, y)| apart(*x, *y)).collect();
        assert_eq!(sheet.stands_out(&mut meter()).unwrap(), out);
    }

    #[test]
    fn req_cli_032_a_photo_s_contrast_is_the_median_of_its_fine_light_and_dark_over_2_mm() {
        let clear = row(&[Some(90); 5], 2.0);
        assert!(clear.contrast(&mut meter()).unwrap() < 1e-9);
        // 4 greys and a transparent pixel, which counts for nothing. 2 mm are 6 pixels.
        let sheet = row(&[Some(20), Some(200), Some(90), Some(140), None], 3.0);
        let fine = sheet.fine(0.4, &mut meter()).unwrap();
        let bell = |x: usize, y: usize| math::exp(-0.5 * number(x.abs_diff(y) * x.abs_diff(y)) / 36.0);
        let round = |x: usize| {
            let all: f64 = (0..4).map(|y| bell(x, y)).sum();
            ((0..4).map(|y| bell(x, y) * fine[y] * fine[y]).sum::<f64>() / all).sqrt()
        };
        let mut strengths = [0, 1, 2, 3].map(round);
        strengths.sort_by(f64::total_cmp);
        assert!(strengths[2] > strengths[1] + 0.01);
        assert!((sheet.contrast(&mut meter()).unwrap() - strengths[2]).abs() < 1e-9);
    }

    #[test]
    fn req_cli_031_a_part_is_added_as_many_times_as_it_weighs() {
        let mut sum = [1.0, 2.0, 3.0, 4.0];
        add(&mut sum, [2.0, 4.0, 6.0, 8.0], 0.5);
        assert_eq!(sum, [2.0, 4.0, 6.0, 8.0]);
    }

    #[test]
    fn req_cli_031_a_transparent_pixel_s_colour_counts_by_its_alpha() {
        let two = |alpha: u8| {
            let rgba = [200, 100, 50, 255, 40, 20, 10, alpha];
            resampled(Pixels { width: 2, height: 1, rgba: &rgba }, 1, 1, &mut meter()).unwrap()
        };
        // Three quarters of the light is the first's: 255 of 340.
        assert_eq!(two(85), [Some(Rgb::new(160, 80, 40))]);
        // Half of all the light is just enough for a pixel to be one.
        assert!(two(0)[0].is_some());
        let faint = resampled(Pixels { width: 1, height: 1, rgba: &[9, 9, 9, 127] }, 1, 1, &mut meter()).unwrap();
        assert_eq!(faint, [None]);
    }
}
