//! Small places of a photo that look alike and lie near each other: the 2 eyes of a face, the windows of a house.
//!
//! **Why.** A place too small for its price joins what is round it, and its look-alike beside it may just have been
//! large enough to stay. A person sees one eye. This module only finds such places, in the photo alone. What is done
//! about them is [`super::alike`]'s.
//!
//! **No eye is looked for.** A place is any that is closed (`places`): its colour differs from what lies round it on
//! every side, so that an edge or a stripe is none. 2 places are a pair ([`pairs`]) when the photo round one, mirrored or
//! moved, turned a little and a little larger or smaller, is the photo round the other (`Photo::fit`), and no third
//! place near is as much like either (`ALONE`). In fur, grass and brick every place has many like it, and none is one of a pair.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter, math};

use super::sheet::Sheet;
use super::{Colour, apart, number, units};

/// The sizes of places looked for: about how far from their middle they reach, in millimetres.
const SIZES_MM: [f64; 6] = [0.7, 1.0, 1.4, 2.0, 2.8, 4.0];
/// How far out, in sizes, a place's colour is compared with what is round it, and in how many directions.
const ROUND: (f64, usize) = (1.8, 12);
/// The standard deviation a place's colour is averaged over, in sizes.
const PLACE: f64 = 0.45;
/// How far a place's colour lies from what is round it at the least.
const CLOSED: f64 = 5.0;
/// How many places of each size are kept, those most different from what is round them.
const KEPT: usize = 150;
/// How far apart the middles of a pair lie: this many sizes at the least, and this many millimetres at the most.
const APART: (f64, f64) = (2.5, 30.0);
/// The most a pair's sizes differ, as a ratio.
const RATIO: f64 = 1.5;
/// The standard deviations of the averages that describe a place quickly, in sizes: its middle, and 3 rings round it.
const RINGS: [f64; 4] = [0.2, 0.45, 0.8, 1.3];
/// How many pairs are compared in full, those whose rings are most alike.
const COMPARED: usize = 3_500;
/// How much of the photo's own contrast 2 places of a pair differ by at the most.
const ALIKE: f64 = 0.75;
/// How much more a pair's places are alike than either is to a third, as a share of that.
const ALONE: f64 = 0.7;
/// The least contrast a place has.
const CONTRAST: f64 = 4.0;
/// The standard deviation the photo is averaged over to compare places, in millimetres.
const COMPARED_MM: f64 = 0.25;

/// A closed place: its middle in the sheet's pixels, its size, and how far it is from what is round it.
#[derive(Clone, Copy, Debug)]
struct Place {
    at: [f64; 2],
    size: f64,
    out: f64,
}

/// 2 places that look alike, and how the first's surroundings lie on the second's.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    /// The middle of the first, in the sheet's pixels.
    pub from: [f64; 2],
    /// The middle of the second.
    pub to: [f64; 2],
    /// How far from their middles they reach, in pixels.
    pub size: f64,
    /// Where a step from the first's middle goes from the second's: a turn, with the 2 rows of its matrix.
    pub turn: Turn,
}

/// A turn of the plane, mirrored or not, times a size: the 2 rows of its matrix.
pub type Turn = [[f64; 2]; 2];

/// Where `turn` takes the step `[x, y]`.
pub fn turned([[a, b], [c, d]]: Turn, [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + b * y, c * x + d * y]
}

/// `turn` turned by `angle` more, in radians, and made `size` as large.
pub fn turned_by([[a, b], [c, d]]: Turn, angle: f64, size: f64) -> Turn {
    let (sin, cos) = math::sin_cos(angle);
    [[(cos * a - sin * c) * size, (cos * b - sin * d) * size], [(sin * a + cos * c) * size, (sin * b + cos * d) * size]]
}

/// The plane as it is.
pub const SAME: Turn = [[1.0, 0.0], [0.0, 1.0]];

/// The mirror in the line half way between 2 points apart from each other, for steps from them.
pub fn mirror(from: [f64; 2], to: [f64; 2]) -> Turn {
    let gap = far(from, to);
    let [u, v] = [(to[0] - from[0]) / gap, (to[1] - from[1]) / gap];
    [[1.0 - 2.0 * u * u, -2.0 * u * v], [-2.0 * u * v, 1.0 - 2.0 * v * v]]
}

/// How far apart 2 points are.
pub fn far([x, y]: [f64; 2], [p, q]: [f64; 2]) -> f64 {
    ((x - p) * (x - p) + (y - q) * (y - q)).sqrt()
}

/// The pairs of `sheet`, the clearest and largest first, each place in one of them.
pub fn pairs(sheet: &Sheet, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
    let places = places(sheet, meter)?;
    let near = near(sheet, &places, meter)?;
    let photo = Photo { colours: sheet.soft(COMPARED_MM, meter)?, width: sheet.width, height: sheet.height };
    let grid = Grid::new();
    let mut fits: BTreeMap<(usize, usize), Fit> = BTreeMap::new();
    let mut beside: BTreeMap<usize, Vec<(usize, f64)>> = BTreeMap::new();
    for (i, k) in near {
        let Some((x, y)) = places.get(i).zip(places.get(k)) else { continue };
        let fit = photo.fit(&grid, x, y, meter)?;
        beside.entry(i).or_default().push((k, fit.apart));
        beside.entry(k).or_default().push((i, fit.apart));
        fits.insert((i, k), fit);
    }
    let next = |of: usize, but: &Place, size: f64| next(beside.get(&of).map_or(&[], Vec::as_slice), &places, but.at, size);
    let mut found: Vec<(f64, Pair)> = Vec::new();
    for ((i, k), fit) in &fits {
        let Some((x, y)) = places.get(*i).zip(places.get(*k)) else { continue };
        let size = (x.size * y.size).sqrt();
        if clear(fit, next(*i, y, size).min(next(*k, x, size))) {
            found.push((score(x.out.min(y.out), size, fit.apart), Pair { from: x.at, to: fit.at, size, turn: fit.turn }));
        }
    }
    found.sort_by(|x, y| y.0.total_cmp(&x.0));
    let mut pairs: Vec<Pair> = Vec::new();
    for (_, pair) in found {
        if !pairs.iter().any(|other| touch(&pair, other)) {
            pairs.push(pair);
        }
    }
    Ok(pairs)
}

/// How much a place is apart from the most like it of the others `beside`, each among `places` with how far apart they
/// are; but not the one at `but`, nor what lies there too, within 1.5 times `size`.
fn next(beside: &[(usize, f64)], places: &[Place], but: [f64; 2], size: f64) -> f64 {
    let others = beside.iter().filter(|(at, _)| places.get(*at).is_some_and(|place| far(place.at, but) > 1.5 * size));
    others.map(|(_, apart)| *apart).fold(MOST_APART, f64::min)
}

/// Whether 2 places that lie on each other as `fit` says are a pair, where the third most like either is `next` apart.
fn clear(fit: &Fit, next: f64) -> bool {
    fit.apart <= ALIKE && fit.contrast >= CONTRAST && fit.apart.max(LEAST_APART) <= ALONE * next.max(LEAST_APART)
}

/// How clear a pair is: 2 places `out` from what is round them, `size` large and `apart` from each other.
fn score(out: f64, size: f64, apart: f64) -> f64 {
    out * size * (1.0 - apart * 0.8 / 1.1)
}

/// Whether an end of one pair lies on an end of the other.
fn touch(x: &Pair, y: &Pair) -> bool {
    let ends = [(x.from, y.from), (x.from, y.to), (x.to, y.from), (x.to, y.to)];
    ends.iter().any(|(from, to)| far(*from, *to) < x.size.max(y.size))
}

/// The most a third place is taken to differ by, and the least any 2 are.
const MOST_APART: f64 = 0.9;
const LEAST_APART: f64 = 0.05;

/// The closed places of `sheet`, size by size.
fn places(sheet: &Sheet, meter: &mut Meter) -> Result<Vec<Place>, Exhausted> {
    let mut places = Vec::new();
    for mm in SIZES_MM {
        let size = mm * sheet.per_mm;
        let photo = Photo { colours: sheet.soft(PLACE * mm, meter)?, width: sheet.width, height: sheet.height };
        meter.charge(units(photo.colours.len() * ROUND.1))?;
        let steps = ring(ROUND.0 * size);
        let out: Vec<f64> = sheet.opaque().enumerate().map(|(at, opaque)| if opaque { photo.closed(at, &steps) } else { 0.0 }).collect();
        // Only a closed place has a number over 0.
        let of_size = out.iter().enumerate().filter(|(at, own)| **own > 0.0 && highest(&out, sheet.width, *at, reach(size)));
        let mut of_size: Vec<Place> = of_size.map(|(at, own)| Place { at: photo.middle(at), size, out: *own }).collect();
        of_size.sort_by(|x, y| y.out.total_cmp(&x.out));
        of_size.truncate(KEPT);
        places.extend(of_size);
    }
    Ok(places)
}

/// The steps to [`ROUND`]'s points on the circle `far` out.
fn ring(far: f64) -> Vec<[f64; 2]> {
    let angles = (0..ROUND.1).map(|at| math::sin_cos(std::f64::consts::TAU * number(at) / number(ROUND.1)));
    angles.map(|(sin, cos)| [far * cos, far * sin]).collect()
}

/// Whether none of `values`, in rows of `width`, is larger than the one at `at`, `reach` to each side.
fn highest(values: &[f64], width: usize, at: usize, reach: usize) -> bool {
    // The first place within reach of the one at `along`, and how many there are from there on.
    let near = |along: usize| (along.saturating_sub(reach), along.min(reach) + reach + 1);
    let ((left, wide), (top, high)) = (near(at % width), near(at / width));
    let window = values.chunks(width).skip(top).take(high).flat_map(|row| row.iter().skip(left).take(wide));
    values.get(at).is_some_and(|own| window.copied().fold(0.0, f64::max) <= *own)
}

/// How many pixels to each side a place `size` large is the highest of.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // At most the largest size.
fn reach(size: f64) -> usize {
    (0.6 * size) as usize
}

/// The [`COMPARED`] pairs of `places` near enough, as large and most like each other by their rings, each once.
fn near(sheet: &Sheet, places: &[Place], meter: &mut Meter) -> Result<Vec<(usize, usize)>, Exhausted> {
    let rings = rings(sheet, places, meter)?;
    meter.charge(units(places.len() * places.len() / 2))?;
    let mut near: Vec<(f64, usize, usize)> = Vec::new();
    for (i, (x, rings_x)) in places.iter().zip(&rings).enumerate() {
        // The place itself is too near to be a pair with.
        for (k, (y, rings_y)) in places.iter().zip(&rings).enumerate().skip(i) {
            if beside(x, y, sheet.per_mm)
                && let Some(apart) = unlike(rings_x, rings_y, x.out.min(y.out))
            {
                near.push((apart, i, k));
            }
        }
    }
    near.sort_by(|x, y| x.0.total_cmp(&y.0));
    near.truncate(COMPARED);
    Ok(near.into_iter().map(|(_, i, k)| (i, k)).collect())
}

/// What each of `places`, which come size by size, shows in its middle and in 3 rings round it.
fn rings(sheet: &Sheet, places: &[Place], meter: &mut Meter) -> Result<Vec<[Colour; 4]>, Exhausted> {
    let mut rings: Vec<[Colour; 4]> = Vec::with_capacity(places.len());
    for mm in SIZES_MM {
        let mut soft: Vec<Vec<Colour>> = Vec::with_capacity(RINGS.len());
        for ring in RINGS {
            soft.push(sheet.soft(ring * mm, meter)?);
        }
        let size = mm * sheet.per_mm;
        for place in places.iter().filter(|place| place.size.total_cmp(&size).is_eq()) {
            let pixel = window_at(place.at, sheet.width);
            rings.push([0, 1, 2, 3].map(|ring| soft.get(ring).and_then(|soft| soft.get(pixel)).copied().unwrap_or_default()));
        }
    }
    Ok(rings)
}

/// Whether 2 places are about as large, and neither on each other nor too far apart, on a sheet of `per_mm`.
fn beside(x: &Place, y: &Place, per_mm: f64) -> bool {
    let (size, gap) = ((x.size * y.size).sqrt(), far(x.at, y.at));
    x.size.max(y.size) < RATIO * x.size.min(y.size) && gap >= APART.0 * size && gap <= APART.1 * per_mm
}

/// How unlike 2 places are by their rings, as a share of how far `out` they are from what is round them; nothing when that
/// is too much for a pair.
fn unlike([p, q, r, s]: &[Colour; 4], [t, u, v, w]: &[Colour; 4], out: f64) -> Option<f64> {
    let less = |x: &Colour, y: &Colour| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    let differ = (apart(less(p, s), less(t, w)) + apart(less(q, s), less(u, w)) + apart(less(r, s), less(v, w))) / 3.0;
    (apart(*p, *t) <= 22.0 && differ < (0.4 * out).clamp(5.0, 14.0)).then_some(differ / out)
}

/// The pixel at `at`, whole numbers, in rows of `width`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A place's middle is a pixel of the sheet.
fn window_at([x, y]: [f64; 2], width: usize) -> usize {
    y as usize * width + x as usize
}

/// A photo's colours, to look at anywhere.
struct Photo {
    colours: Vec<Colour>,
    width: usize,
    height: usize,
}

/// How a place lies on another: how far their surroundings are apart as a share of their contrast, that contrast, and
/// where the place's surroundings lie.
#[derive(Clone, Copy, Debug)]
struct Fit {
    apart: f64,
    contrast: f64,
    at: [f64; 2],
    turn: Turn,
}

/// The points round a place that are compared, in sizes, each with its share.
struct Grid {
    all: Vec<Point>,
    few: Vec<Point>,
}

/// A point, or a step to it, and its share.
type Point = ([f64; 2], f64);

/// The steps from a place's middle to the points `grid`, `size` as large and turned by `turn`.
fn steps(grid: &[Point], size: f64, turn: Turn) -> Vec<Point> {
    grid.iter().map(|(point, share)| (turned(turn, *point).map(|along| along * size), *share)).collect()
}

/// How many points the grid has along each side, how far out it reaches, in sizes, and what the square of a point's
/// distance is divided by in its share.
const GRID: (usize, f64, f64) = (13, 1.5, 0.7);

impl Grid {
    fn new() -> Grid {
        let (side, reach, wide) = GRID;
        let of = |apart: usize| {
            let along = (0..side).step_by(apart).map(|at| reach * (2.0 * number(at) / number(side - 1) - 1.0));
            let points: Vec<[f64; 2]> = along.clone().flat_map(|y| along.clone().map(move |x| [x, y])).collect();
            let share = |[x, y]: &[f64; 2]| math::exp(-(x * x + y * y) / wide);
            let sum: f64 = points.iter().map(share).sum();
            points.into_iter().map(|point| (point, share(&point) / sum)).collect()
        };
        Grid { all: of(1), few: of(2) }
    }
}

/// The colours at the points of a grid round a place, and their mean.
struct Seen {
    colours: Vec<Colour>,
    mean: Colour,
}

/// The passes a fit is found in: how far the other's middle is moved, in sizes, how far it is turned, in radians, and how
/// much larger or smaller it is made, at the most.
const PASSES: [(f64, f64, f64); 3] = [(0.45, 0.3, 0.2), (0.15, 0.15, 0.1), (0.05, 0.07, 0.05)];
/// How many steps it is moved in on either side.
const STEPS: i32 = 2;
/// How many ways a pass lays a place on another: 3 turns, 3 sizes and [`STEPS`] steps either way across and down.
const PLACINGS: u64 = 225;
/// The sizes a fit may have.
const LARGER: std::ops::RangeInclusive<f64> = 0.7..=1.4;
/// How much of the difference between 2 places' mean colours is overlooked: one eye may be in the shade.
const SHADE: f64 = 0.8;

impl Photo {
    /// Where the pixel `at` is, across and down.
    fn middle(&self, at: usize) -> [f64; 2] {
        [number(at % self.width), number(at / self.width)]
    }

    /// How far the pixel `at` is from what lies `steps` from it, where that is nearest; 0 when that isn't over [`CLOSED`].
    fn closed(&self, at: usize, steps: &[[f64; 2]]) -> f64 {
        let ([x, y], own) = (self.middle(at), self.colours.get(at).copied().unwrap_or_default());
        let mut least = f64::INFINITY;
        for [across, down] in steps {
            least = least.min(apart(own, self.at([x + across, y + down])));
            if least <= CLOSED {
                return 0.0;
            }
        }
        least
    }

    /// The colour at `at`, on straight lines between the pixels round it, and past a side that at the side.
    fn at(&self, [x, y]: [f64; 2]) -> Colour {
        let (x, i, k) = split(x, self.width);
        let (y, j, l) = split(y, self.height);
        let pixel = |x: usize, y: usize| self.colours.get(y * self.width + x).copied().unwrap_or_default();
        let line = |[a, b, c]: Colour, [d, e, f]: Colour, t: f64| [a + (d - a) * t, b + (e - b) * t, c + (f - c) * t];
        line(line(pixel(i, j), pixel(k, j), x), line(pixel(i, l), pixel(k, l), x), y)
    }

    /// The photo at the points `grid` round `at`, `size` as large and turned by `turn`.
    fn seen(&self, grid: &[Point], at: [f64; 2], size: f64, turn: Turn) -> Seen {
        let mut seen = Seen { colours: Vec::with_capacity(grid.len()), mean: [0.0; 3] };
        self.look(&steps(grid, size, turn), at, &mut seen);
        seen
    }

    /// Looks at the photo `steps` from `at`, each with its share, into `seen`.
    fn look(&self, steps: &[Point], [x, y]: [f64; 2], seen: &mut Seen) {
        seen.colours.clear();
        let mut mean = [0.0; 3];
        for ([across, down], share) in steps {
            let colour = self.at([x + across, y + down]);
            for (mean, part) in mean.iter_mut().zip(colour) {
                *mean += part * share;
            }
            seen.colours.push(colour);
        }
        seen.mean = mean;
    }

    /// How the surroundings of `x` lie best on those of `y`, mirrored in the line half way between them, or as they are.
    fn fit(&self, grid: &Grid, x: &Place, y: &Place, meter: &mut Meter) -> Result<Fit, Exhausted> {
        let size = (x.size * y.size).sqrt();
        let (own, few) = (self.seen(&grid.all, x.at, size, SAME), self.seen(&grid.few, x.at, size, SAME));
        let contrast = own.contrast(&grid.all);
        let mirrored = mirror(x.at, y.at);
        let start = |turn: Turn| Way { apart: f64::INFINITY, at: y.at, turned: 0.0, size: 1.0, turn };
        let mut look = |way: Way, base: Turn, pass: (f64, f64, f64)| -> Result<Way, Exhausted> {
            meter.charge(units(grid.few.len()) * PLACINGS)?;
            Ok(self.nearer(&grid.few, &few, (way, base), pass, size))
        };
        let [first, second, third] = PASSES;
        let ways = [(look(start(mirrored), mirrored, first)?, mirrored), (look(start(SAME), SAME, first)?, SAME)];
        let least = ways.iter().map(|(way, _)| way.apart).fold(f64::INFINITY, f64::min);
        let mut best = Fit { apart: f64::INFINITY, contrast, at: y.at, turn: SAME };
        for (mut way, base) in ways {
            if way.apart > 1.2 * least {
                continue;
            }
            if least < MOST_APART * contrast {
                way = look(way, base, second)?;
                way = look(way, base, third)?;
            }
            let there = self.seen(&grid.all, way.at, size, way.turn);
            let contrast = contrast.min(there.contrast(&grid.all));
            let apart = own.apart(&there, &grid.all, f64::INFINITY) / contrast.max(1e-6);
            if apart < best.apart {
                best = Fit { apart, contrast, at: way.at, turn: way.turn };
            }
        }
        Ok(best)
    }

    /// `way`, or a better one near it: moved, turned and sized by up to `pass`, on both sides.
    fn nearer(&self, grid: &[Point], own: &Seen, (way, base): (Way, Turn), pass: (f64, f64, f64), size: f64) -> Way {
        let (move_by, turn_by, size_by) = pass;
        let mut best = way;
        let mut seen = Seen { colours: Vec::with_capacity(grid.len()), mean: [0.0; 3] };
        for more in [-turn_by, 0.0, turn_by] {
            for larger in [1.0 - size_by, 1.0, 1.0 + size_by] {
                let (angle, of) = (way.turned + more, way.size * larger);
                if !LARGER.contains(&of) {
                    continue;
                }
                let turn = turned_by(base, angle, of);
                let steps = steps(grid, size, turn);
                for i in -STEPS..=STEPS {
                    for k in -STEPS..=STEPS {
                        let by = |step: i32| f64::from(step) / f64::from(STEPS) * move_by * size;
                        let at = [way.at[0] + by(i), way.at[1] + by(k)];
                        self.look(&steps, at, &mut seen);
                        let apart = own.apart(&seen, grid, best.apart);
                        if apart < best.apart {
                            best = Way { apart, at, turned: angle, size: of, turn };
                        }
                    }
                }
            }
        }
        best
    }
}

/// A way to lay a place's surroundings on another's.
#[derive(Clone, Copy, Debug)]
struct Way {
    apart: f64,
    at: [f64; 2],
    turned: f64,
    size: f64,
    turn: Turn,
}

impl Seen {
    /// How far the colours are from their mean.
    fn contrast(&self, grid: &[Point]) -> f64 {
        self.colours.iter().zip(grid).map(|(colour, (_, share))| apart(*colour, self.mean) * share).sum()
    }

    /// How far the colours are from those of `other`, most of the difference between their means overlooked; or a number
    /// no less than `most`, when it is no less.
    fn apart(&self, other: &Seen, grid: &[Point], most: f64) -> f64 {
        let ([l, a, b], [m, c, d]) = (self.mean, other.mean);
        let [p, q, r] = [SHADE * (m - l), SHADE * (c - a), SHADE * (d - b)];
        let mut sum = (1.0 - SHADE) * apart(self.mean, other.mean) * 0.5;
        for ((own, [x, y, z]), (_, share)) in self.colours.iter().zip(&other.colours).zip(grid) {
            if sum >= most {
                break;
            }
            sum += apart(*own, [x - p, y - q, z - r]) * share;
        }
        sum
    }
}

/// `x` along a side of `length` pixels: how far it is past a pixel, that one, and the next.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to the side.
fn split(x: f64, length: usize) -> (f64, usize, usize) {
    let last = length.saturating_sub(1);
    let x = x.clamp(0.0, number(last));
    let at = x as usize;
    (x - number(at), at, (at + 1).min(last))
}

#[cfg(test)]
mod tests;
