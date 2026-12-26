//! Whether a picture that has the flat pixels of a drawing is a photo all the same, told by its rough places
//! (`docs/src/design/image-to-embroidery.md` › A photo that passes for a drawing).
//!
//! **Why.** A thing on white paper, or a deer before a dark wood, has the flat pixels of a drawing, and made small it falls
//! into too few pieces to be told by them ([`super::own::pieces`]). But fur, leaves and stone are never flat, and light and
//! dark change to and fro in them. A drawing isn't so anywhere for long: its areas are flat, and a soft edge or a shadow gets
//! darker one way only.
//!
//! **A rough place** is a pixel with no flat pixel within `FLAT_WITHIN` of it, round which the slopes of the lightness are
//! steep and point different ways: added as arrows they come to less than `AGREE` of their lengths. Small letters are
//! rough too, so the rough places must be many as well as a good share of what isn't the picture's plain ground.

use stitchcraft_core::{Exhausted, Meter};

use super::{Pixels, number, units};

/// The fewest rough pixels of a photo.
const LEAST: usize = 11_000;
/// The least share of the picture without its plain ground that is rough in a photo.
const SHARE: f64 = 0.075;
/// How many pixels away from a rough one, across and down, the nearest flat pixel is at the least.
const FLAT_WITHIN: usize = 8;
/// How many pixels round one, across and down, its slopes are looked at.
const ROUND: usize = 4;
/// The largest share of the slopes' lengths that they come to, added as arrows, in a rough place.
const AGREE: f64 = 0.4;
/// The least mean slope of a rough place, in levels of 255 for each pixel.
const STEEP: f64 = 5.0;
/// How many levels of a channel the plain ground may lie from the edge's median colour.
const GROUND: u8 = 10;
/// The least share of the picture's edge that is of its plain ground.
const EDGE: f64 = 0.75;
/// What the lightness of a pixel is of, in tenths: its red, green and blue.
const LIGHTNESS: [i64; 3] = [3, 6, 1];

/// Whether `picture`, whose flat pixels are a drawing's, has the rough places of a photo.
pub fn is_rough(picture: Pixels<'_>, meter: &mut Meter) -> Result<bool, Exhausted> {
    let (rough, rest) = rough(picture, meter)?;
    Ok(is_photo(rough, rest))
}

/// Whether a picture with `rough` pixels, of which `rest` aren't its plain ground, is a photo.
fn is_photo(rough: usize, rest: usize) -> bool {
    rough >= LEAST && number(rough) >= SHARE * number(rest)
}

/// How many pixels of `picture` are rough, and how many opaque ones aren't of its plain ground.
fn rough(picture: Pixels<'_>, meter: &mut Meter) -> Result<(usize, usize), Exhausted> {
    let Pixels { width, height, rgba } = picture;
    // Its ground, its flat pixels and its slopes, each of these 2 twice, as a window comes to them and leaves them.
    meter.charge(units(width * height).saturating_mul(5))?;
    let seen = Seen { width, height, rgba };
    let ground = seen.ground();
    let mut flat = Window::new(FLAT_WITHIN, width, height, |row| (0..width).map(|column| [i64::from(seen.is_flat(column, row))]).collect());
    let mut slopes = Window::new(ROUND, width, height, |row| (0..width).map(|column| seen.slope(column, row)).collect());
    let (mut rough, mut rest) = (0, 0);
    for row in 0..height {
        for (column, ([flat], [across, down, length])) in flat.next(row).into_iter().zip(slopes.next(row)).enumerate() {
            let Some(pixel) = seen.at(column, row) else { continue };
            rest += usize::from(!ground.is_some_and(|ground| within(pixel, ground, GROUND)));
            rough += usize::from(flat == 0 && is_steep_to_and_fro([across, down, length], number(round([column, row], [width, height]))));
        }
    }
    Ok((rough, rest))
}

/// How many pixels are looked at round the one `at` across and down in a picture of `sides`: those up to [`ROUND`] to each
/// side of it, and fewer at an edge.
fn round(at: [usize; 2], sides: [usize; 2]) -> usize {
    at.iter().zip(sides).map(|(at, side)| (at.saturating_sub(ROUND)..side.min(at + ROUND + 1)).len()).product()
}

/// Whether the slopes of `round` pixels, whose sums across and down and of their lengths are `slopes`, are steep and point
/// different ways.
fn is_steep_to_and_fro(slopes: [i64; 3], round: f64) -> bool {
    let [across, down, length] = slopes.map(whole);
    length > STEEP * SLOPE * round && (across * across + down * down).sqrt() < AGREE * length
}

/// What a slope of 1 level for each pixel is as [`Seen::slope`] gives it: lightness in tenths, over 2 pixels.
const SLOPE: f64 = 20.0;

/// `n` as a number to compute with.
#[allow(clippy::cast_precision_loss)] // Sums over 81 pixels of at most 7,212 each.
fn whole(n: i64) -> f64 {
    n as f64
}

/// Whether each channel of `one` lies within `most` levels of `other`'s.
fn within(one: [u8; 3], other: [u8; 3], most: u8) -> bool {
    one.iter().zip(other).all(|(one, other)| one.abs_diff(other) <= most)
}

/// A picture looked at pixel by pixel.
struct Seen<'a> {
    width: usize,
    height: usize,
    rgba: &'a [u8],
}

impl Seen<'_> {
    /// The colour of a pixel; nothing past a side, or for a transparent one.
    fn at(&self, column: usize, row: usize) -> Option<[u8; 3]> {
        let at = (row * self.width + column).checked_mul(4).filter(|_| column < self.width)?;
        let [r, g, b, alpha] = *self.rgba.get(at..)?.first_chunk::<4>()?;
        (alpha >= 128).then_some([r, g, b])
    }

    /// Whether the 4 pixels beside one are its colour, as [`super::drawing`] tells it, or it is transparent.
    fn is_flat(&self, column: usize, row: usize) -> bool {
        let Some(own) = self.at(column, row) else { return true };
        let beside =
            [(column.checked_sub(1), Some(row)), (Some(column + 1), Some(row)), (Some(column), row.checked_sub(1)), (Some(column), Some(row + 1))];
        let alike = |(column, row): (Option<usize>, Option<usize>)| self.at(column?, row?).map(|other| within(own, other, super::drawing::NOISE));
        beside.into_iter().all(|place| alike(place) == Some(true))
    }

    /// The lightness of a pixel in tenths, by the colour it is stored in.
    fn light(&self, column: usize, row: usize) -> i64 {
        let at = (row * self.width + column) * 4;
        let channels = self.rgba.get(at..at + 3).unwrap_or_default();
        channels.iter().zip(LIGHTNESS).map(|(channel, share)| i64::from(*channel) * share).sum()
    }

    /// How much lighter it gets across and down over the 2 pixels beside one, and the length of that as an arrow.
    fn slope(&self, column: usize, row: usize) -> [i64; 3] {
        let (right, below) = ((column + 1).min(self.width - 1), (row + 1).min(self.height - 1));
        let across = self.light(right, row) - self.light(column.saturating_sub(1), row);
        let down = self.light(column, below) - self.light(column, row.saturating_sub(1));
        [across, down, (across * across + down * down).isqrt()]
    }

    /// The plain ground: the median of each channel along the edge, when enough of the edge is of that colour.
    fn ground(&self) -> Option<[u8; 3]> {
        let ends = |side: usize| [0, side.saturating_sub(1)];
        let across = ends(self.height).into_iter().flat_map(|row| (0..self.width).map(move |column| (column, row)));
        let down = ends(self.width).into_iter().flat_map(|column| (0..self.height).map(move |row| (column, row)));
        let places: Vec<(usize, usize)> = across.chain(down).collect();
        let edge: Vec<[u8; 3]> = places.iter().filter_map(|(column, row)| self.at(*column, *row)).collect();
        let median = |channel: fn(&[u8; 3]) -> u8| {
            let mut all: Vec<u8> = edge.iter().map(channel).collect();
            all.sort_unstable();
            all.get(all.len() / 2).copied()
        };
        let ground = [median(|[r, ..]| *r)?, median(|[_, g, _]| *g)?, median(|[.., b]| *b)?];
        let of = edge.iter().filter(|pixel| within(**pixel, ground, GROUND)).count();
        (number(of) >= EDGE * number(places.len())).then_some(ground)
    }
}

/// The sums of `N` numbers over the pixels up to `reach` across and down from each, row after row.
struct Window<F, const N: usize> {
    reach: usize,
    height: usize,
    /// The numbers of a row's pixels.
    of: F,
    /// Their sums down each column of the rows in reach.
    columns: Vec<[i64; N]>,
}

impl<F: Fn(usize) -> Vec<[i64; N]>, const N: usize> Window<F, N> {
    /// A window over a picture of `width` × `height` pixels whose numbers `of` gives, before its first row.
    fn new(reach: usize, width: usize, height: usize, of: F) -> Window<F, N> {
        let mut window = Window { reach, height, of, columns: vec![[0; N]; width] };
        for row in 0..reach.min(height) {
            window.add(row, 1);
        }
        window
    }

    /// Adds the numbers of `row`, `times` each.
    fn add(&mut self, row: usize, times: i64) {
        for (sum, part) in self.columns.iter_mut().zip((self.of)(row)) {
            add(sum, part, times);
        }
    }

    /// The sums round each pixel of `row`: the rows are asked for one after another.
    fn next(&mut self, row: usize) -> Vec<[i64; N]> {
        if row + self.reach < self.height {
            self.add(row + self.reach, 1);
        }
        if let Some(gone) = row.checked_sub(self.reach + 1) {
            self.add(gone, -1);
        }
        let mut sum = [0; N];
        for part in self.columns.iter().take(self.reach) {
            add(&mut sum, *part, 1);
        }
        let mut round = Vec::with_capacity(self.columns.len());
        for column in 0..self.columns.len() {
            if let Some(part) = self.columns.get(column + self.reach) {
                add(&mut sum, *part, 1);
            }
            if let Some(gone) = column.checked_sub(self.reach + 1).and_then(|gone| self.columns.get(gone)) {
                add(&mut sum, *gone, -1);
            }
            round.push(sum);
        }
        round
    }
}

/// Adds `part` to `sum`, `times` times.
fn add<const N: usize>(sum: &mut [i64; N], part: [i64; N], times: i64) {
    for (sum, part) in sum.iter_mut().zip(part) {
        *sum += times * part;
    }
}

#[cfg(test)]
mod tests;
