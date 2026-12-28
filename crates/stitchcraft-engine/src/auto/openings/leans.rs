//! The way the upright strokes of a word's letters lean (`REQ-AUTO-275`, `docs/src/design/image-to-embroidery.md` › Rows that
//! lean with the letters).
//!
//! **Why.** A turned letter's rows run along its upright strokes. Where the strokes slant, as in italics and in words set on
//! a curve, upright rows end on their sides, which come out as stairs.
//!
//! **The rule.** [`stem`] finds the angle that most of a letter's upright edges run at. A letter that has none, as an O, and
//! one whose sides lean both ways, as an A or a tapered M, says nothing. A letter's rows then take the median of the
//! [`NEAREST`] stems nearest it ([`leans`]): 1 letter alone is often wrong, as a 7 is, and along a curve the angle changes from
//! letter to letter. Lines of text lie one under another, so a stem as far up or down counts as [`DOWN`] times as far.

use stitchcraft_core::{Exhausted, Meter, Point, math};

use super::Part;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// The angle of rows that stand upright, in degrees.
pub(super) const UPRIGHT: f64 = 90.0;

/// The most a stem leans from upright, in degrees. A stroke that leans farther is a bar as likely as a stem.
const MOST: usize = 40;

/// How far from a stem's angle an edge still counts to it, in whole degrees: the sides of a stroke widen a little.
const ROUND: usize = 5;

/// The least share of a letter's edges that its stem's take. The sides of an O, all angles alike, take a 16th.
const SHARE: f64 = 0.25;

/// How many times as long a stem's edges are as those that lean as far the other way, at the least.
const ONE_WAY: f64 = 1.5;

/// A lean less than this, in degrees, is none: rows on the machine's grid of 0.1 mm stand as straight either way.
const LEAST: f64 = 4.0;

/// How many stems a letter goes by, those nearest it.
const NEAREST: usize = 5;

/// The fewest stems that say how a word leans.
const FEWEST: usize = 3;

/// How many times as far a stem above or below a letter counts as one beside it.
const DOWN: f64 = 3.0;

/// The angle of the rows of each part of `word`, in degrees, [`UPRIGHT`] for one that stands upright. A unit of `meter` for each side of
/// the parts and each pair of them.
pub(super) fn leans(word: &[&Part], meter: &mut Meter) -> Result<Vec<f64>, Exhausted> {
    let mut stems: Vec<(Point, f64)> = Vec::new();
    for part in word {
        if let (Some(at), Some(lean)) = (centre(&part.bounds), stem(&part.area, meter)?) {
            stems.push((at, lean));
        }
    }
    let pairs = word.len().saturating_mul(stems.len());
    meter.charge(u64::try_from(pairs).unwrap_or(u64::MAX))?;
    Ok(word.iter().map(|part| centre(&part.bounds).map_or(UPRIGHT, |at| by(&stems, at))).collect())
}

/// The middle of the bounds `of`.
fn centre(of: &Envelope) -> Option<Point> {
    Point::new(f64::midpoint(of.min_x, of.max_x), f64::midpoint(of.min_y, of.max_y)).ok()
}

/// The angle of the rows of a letter `at` a place among `stems`: the median of those nearest it.
fn by(stems: &[(Point, f64)], at: Point) -> f64 {
    let far = |stem: Point| math::hypot(stem.x() - at.x(), DOWN * (stem.y() - at.y()));
    let mut near: Vec<(f64, f64)> = stems.iter().map(|(stem, lean)| (far(*stem), *lean)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(NEAREST);
    if near.len() < FEWEST {
        return UPRIGHT;
    }
    let lean = median(near.into_iter().map(|(_, lean)| lean).collect()).round();
    if (lean - UPRIGHT).abs() < LEAST { UPRIGHT } else { lean }
}

/// The median of `all`, the upper of 2 in the middle; [`UPRIGHT`] of none.
pub(super) fn median(mut all: Vec<f64>) -> f64 {
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied().unwrap_or(UPRIGHT)
}

/// The angle that the upright strokes of `part` run at, in degrees, against y; none when it has no such strokes, or they lean
/// both ways. A unit of `meter` for each side.
fn stem(part: &Polygon, meter: &mut Meter) -> Result<Option<f64>, Exhausted> {
    // The length of the edges at each whole degree, from flat to flat, and that times their angle.
    let mut at = [[0.0; 2]; 181];
    let mut all = 0.0;
    for side in part.rings().flat_map(|ring| ring.windows(2)) {
        let [a, b] = side else { continue };
        meter.charge(1)?;
        let long = a.distance(*b);
        let angle = math::to_degrees(math::atan2(a.y() - b.y(), b.x() - a.x())).rem_euclid(180.0);
        all += long;
        if let Some([length, turned]) = at.get_mut(degree(angle)) {
            *length += long;
            *turned += long * angle;
        }
    }
    let round = |angle: usize| at.iter().skip(angle - ROUND).take(2 * ROUND + 1).fold([0.0; 2], |sum, one| [sum[0] + one[0], sum[1] + one[1]]);
    // Of angles alike the one nearest upright.
    let mut best = (90, round(90));
    for off in 1..=MOST {
        for angle in [90 - off, 90 + off] {
            let sum = round(angle);
            if sum[0] > best.1[0] + super::SAME {
                best = (angle, sum);
            }
        }
    }
    let (angle, [long, turned]) = best;
    if long <= super::SAME || long < SHARE * all {
        return Ok(None);
    }
    let one_way = angle.abs_diff(90) <= ROUND || long >= ONE_WAY * round(180 - angle)[0];
    Ok(one_way.then(|| turned / long))
}

/// `angle`, from 0 to 180, to the nearest whole degree.
fn degree(angle: f64) -> usize {
    (0..=180_u32).find(|whole| angle < f64::from(*whole) + 0.5).map_or(180, |whole| whole as usize)
}

#[cfg(test)]
mod tests;
