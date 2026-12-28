//! The smallest letters sewn as lines of thread (`REQ-AUTO-276`, `docs/src/design/image-to-embroidery.md` › The smallest letters
//! sew as lines).
//!
//! **Why.** The strokes of a letter 3 mm high are about as wide as a thread. Filled with rows, each a needle point past the
//! drawn edge, they come out twice as wide and the letter's openings close. A person digitizing such a letter runs along the
//! middle of its strokes, there and back.
//!
//! **The rule.** The letters of a word whose tall ones are up to `auto_line_letters_mm` high ([`tall`]) each sew as one running
//! line, when a thread covers their strokes ([`FULL`]). A letter that it doesn't cover, or a compact shape as a dot or a
//! diamond ([`COMPACT`]), keeps its rows, and when more than [`LOST`] of the letters do, all of the word does: it is no word but the
//! scraps between other shapes, and lines would leave them bare.
//!
//! **The line** ([`Lines`]). It starts from the centre lines of the strokes (`REQ-AUTO-014`). They leave out arms as short as a
//! stroke is wide, and so read a `t` as an `l`. So each place of the edge that sticks out farther than half a stroke gets a line of
//! its own, the farthest first ([`Lines::reach_out`]). Then the needle goes over every line and back, and on to where the thread
//! leaves for the next letter ([`Lines::walked`]). So every stroke has 2 threads, and those on the way to the next letter 3.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Exhausted, Meter, Point};
use stitchcraft_plan::thickness::THREAD;

use super::super::edge::HALF_THREAD;
use super::super::feet::places;
use super::{Part, SAME, mean_width, size};
use crate::design::{Path, Segment, Subpath};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;
use crate::normalize::strips::centre_lines;

/// The stitch of a letter's line, in millimetres: 3 or more to the bowl of a letter 2.5 mm high.
pub(super) const STITCH: &str = "0.9";

/// How far a letter's line may stray from the middle of its strokes, in millimetres.
pub(super) const STRAY: &str = "0.04";

/// The least share of a letter that its line's thread covers.
const FULL: f64 = 0.6;

/// A shape of less area than this many squares as wide as its strokes is compact: a dot, a diamond, a bar 3 times as long as wide.
const COMPACT: f64 = 6.0;

/// The largest share of a word's letters that may keep their rows.
const LOST: f64 = 0.25;

/// A piece smaller than this share of a word's tall letters is a mark, which says nothing of the word.
const MARK: f64 = 0.5;

/// The share of a word's letters that are no higher than its tall ones.
const TALL: f64 = 0.85;

/// How much farther from the lines than half a stroke a place of the edge may lie, in millimetres.
const OUT: f64 = 0.05;

/// The most arms that a letter's centre lines are given.
const ARMS: usize = 12;

/// How far apart the places of the edge are looked at, in millimetres.
const LOOKED: f64 = 0.1;

/// The longest edge of the triangles that the centre lines are found with, at the least, in millimetres.
const FINEST: f64 = 0.15;

/// The places by which the thread enters a letter and leaves it, where they are known.
pub(super) type Ends = [Option<Point>; 2];

/// How high the tall letters of `word` are, in millimetres.
pub(super) fn tall(word: &[&Part]) -> f64 {
    let mut high: Vec<f64> = word.iter().map(|part| part.bounds.max_y - part.bounds.min_y).collect();
    high.sort_by(f64::total_cmp);
    let all = u32::try_from(high.len()).map_or(f64::INFINITY, f64::from);
    let above = |at: &usize| u32::try_from(*at).is_ok_and(|at| f64::from(at + 1) > TALL * all);
    (0..high.len()).find(above).and_then(|at| high.get(at)).copied().unwrap_or(f64::INFINITY)
}

/// The lines that sew the letters of `word`, by the place of each one's element in the order they sew, from and to the places `ends`
/// says; `None` when it is no word that sews so. Letters that keep their rows are left out.
pub(super) fn lined(word: &[&Part], ends: &BTreeMap<usize, Ends>, meter: &mut Meter) -> Result<Option<Vec<(usize, Path)>>, Exhausted> {
    let mark = MARK * tall(word);
    let mut letters: BTreeMap<usize, Vec<&Part>> = BTreeMap::new();
    for part in word {
        letters.entry(part.at).or_default().push(part);
    }
    let (mut found, mut lost) = (Vec::new(), 0_u32);
    for (at, parts) in &letters {
        let ends = ends.get(at).copied().unwrap_or_default();
        let mut subpaths = Vec::new();
        for part in parts {
            subpaths.extend(line(&part.area, ends, meter)?);
        }
        if subpaths.len() == parts.len() {
            found.push((*at, Path { subpaths }));
        } else if parts.iter().any(|part| size(&part.bounds) >= mark) {
            lost += 1;
        }
    }
    let all = u32::try_from(letters.len()).map_or(f64::INFINITY, f64::from);
    Ok((f64::from(lost) <= LOST * all).then_some(found))
}

/// The line that sews `area`, from the first of `ends` to the second, or from its foot on the left to its foot on the right;
/// `None` where a thread doesn't cover it.
fn line(area: &Polygon, ends: Ends, meter: &mut Meter) -> Result<Option<Subpath>, Exhausted> {
    let wide = mean_width(area);
    if area.area() < COMPACT * wide * wide {
        return Ok(None);
    }
    let Ok(middles) = centre_lines(area, wide.max(FINEST), meter)? else { return Ok(None) };
    let mut lines = Lines::default();
    for middle in &middles {
        let closing = middle.closed.then(|| middle.points.first()).flatten();
        let at: Vec<usize> = middle.points.iter().chain(closing).map(|&p| lines.point(p)).collect();
        for pair in at.windows(2) {
            if let [a, b] = pair {
                lines.join(*a, *b);
            }
        }
    }
    lines.reach_out(area, across(area.area(), wide) / 2.0 + OUT, meter)?;
    if !covers(lines.length(), area.area()) {
        return Ok(None);
    }
    let bounds = Envelope::of(&area.outline);
    let [from, to] = [(ends[0], bounds.min_x), (ends[1], bounds.max_x)].map(|(told, x)| told.or(Point::new(x, bounds.max_y).ok()));
    let (Some(from), Some(to)) = (from.and_then(|p| lines.nearest(p)), to.and_then(|p| lines.nearest(p))) else { return Ok(None) };
    let mut points = lines.walked(from, to, meter)?.into_iter().filter_map(|at| lines.points.get(at).copied());
    Ok(points.next().map(|start| Subpath { start, segments: points.map(Segment::Line).collect(), closed: false }))
}

/// How wide a stroke of `area` is that is `wide` on average over the length of all its edges, its ends among them: the narrow side of the
/// rectangle with the same area and edges. The sides of a short stroke lie farther from its middle than half the average.
fn across(area: f64, wide: f64) -> f64 {
    let half = area / wide;
    (half - (half * half - 4.0 * area).max(0.0).sqrt()) / 2.0
}

/// Whether a thread along lines `long` in all covers enough of `area`, in square millimetres.
fn covers(long: f64, area: f64) -> bool {
    (long + THREAD) * THREAD >= FULL * area
}

/// The lines of a letter: their points, and which are joined.
#[derive(Default)]
struct Lines {
    points: Vec<Point>,
    joined: Vec<[usize; 2]>,
}

/// The place on the lines nearest a place of the edge.
#[derive(Clone, Copy)]
struct Nearest {
    /// How far it lies.
    far: f64,
    /// The place of the edge.
    edge: Point,
    /// The place on the lines.
    on: Point,
    /// Which 2 joined points it lies between, among [`Lines::joined`].
    between: usize,
}

impl Lines {
    /// The point at `p`, a new one when there is none.
    fn point(&mut self, p: Point) -> usize {
        self.points.iter().position(|q| q.distance(p) < SAME).unwrap_or_else(|| {
            self.points.push(p);
            self.points.len() - 1
        })
    }

    /// Joins the points `a` and `b`, once.
    fn join(&mut self, a: usize, b: usize) {
        let pair = [a.min(b), a.max(b)];
        if a != b && !self.joined.contains(&pair) {
            self.joined.push(pair);
        }
    }

    /// The 2 points of the `at`th join.
    fn ends(&self, at: usize) -> Option<[Point; 2]> {
        let [a, b] = *self.joined.get(at)?;
        Some([*self.points.get(a)?, *self.points.get(b)?])
    }

    /// How long all of them are.
    fn length(&self) -> f64 {
        (0..self.joined.len()).filter_map(|at| self.ends(at)).map(|[a, b]| a.distance(b)).sum()
    }

    /// The point of a join nearest `p`.
    fn nearest(&self, p: Point) -> Option<usize> {
        let far = |at: &usize| self.points.get(*at).map_or(f64::INFINITY, |q| q.distance(p));
        self.joined.iter().flatten().copied().min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// The place on the lines nearest `edge`.
    fn beside(&self, edge: Point) -> Option<Nearest> {
        let on = |between: usize| {
            let [a, b] = self.ends(between)?;
            let (x, y) = (b.x() - a.x(), b.y() - a.y());
            let along = ((edge.x() - a.x()) * x + (edge.y() - a.y()) * y) / (x * x + y * y);
            let on = a.lerp(b, along.clamp(0.0, 1.0));
            Some(Nearest { far: on.distance(edge), edge, on, between })
        };
        (0..self.joined.len()).filter_map(on).min_by(|a, b| a.far.total_cmp(&b.far))
    }

    /// Gives each place of the edge of `area` farther than `most` from the lines a line of its own, the farthest first, which
    /// ends half a thread inside the edge. A unit of `meter` for each place of the edge and each join looked at.
    fn reach_out(&mut self, area: &Polygon, most: f64, meter: &mut Meter) -> Result<(), Exhausted> {
        let sides = area.rings().flat_map(|ring| ring.windows(2));
        let edge: Vec<Point> = sides
            .filter_map(|side| if let [a, b] = side { Some((*a, *b)) } else { None })
            .flat_map(|(a, b)| places(a.distance(b), LOOKED).map(move |at| a.lerp(b, at)))
            .collect();
        for _ in 0..ARMS {
            meter.charge(u64::try_from(edge.len().saturating_mul(self.joined.len())).unwrap_or(u64::MAX))?;
            let farthest = edge.iter().filter_map(|&p| self.beside(p)).max_by(|a, b| a.far.total_cmp(&b.far));
            let Some(Nearest { far, edge, on, between }) = farthest.filter(|farthest| farthest.far > most) else { break };
            let foot = self.split(between, on);
            let tip = self.point(on.lerp(edge, 1.0 - HALF_THREAD / far));
            self.join(foot, tip);
        }
        Ok(())
    }

    /// The point `on` the join `between`, which it cuts in 2 unless it is one of its ends.
    fn split(&mut self, between: usize, on: Point) -> usize {
        let new = self.point(on);
        if let Some(&[a, b]) = self.joined.get(between)
            && new != a
            && new != b
        {
            self.joined.remove(between);
            self.join(a, new);
            self.join(new, b);
        }
        new
    }

    /// The points that a needle passes that goes from `from` over every join and back to it, and on to `to`. A unit of `meter` for
    /// each join looked at.
    fn walked(&self, from: usize, to: usize, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let mut left = self.joined.clone();
        let mut walk = vec![from];
        let mut way = vec![from];
        let mut before: BTreeMap<usize, usize> = BTreeMap::new();
        let mut seen = BTreeSet::from([from]);
        while let Some(&here) = way.last() {
            meter.charge(u64::try_from(left.len()).unwrap_or(u64::MAX).saturating_add(1))?;
            if let Some(at) = left.iter().position(|pair| pair.contains(&here)) {
                let [a, b] = left.remove(at);
                let next = if a == here { b } else { a };
                walk.push(next);
                if seen.insert(next) {
                    before.insert(next, here);
                    way.push(next);
                } else {
                    walk.push(here); // Round a bowl: back again at once.
                }
            } else {
                way.pop();
                walk.extend(way.last());
            }
        }
        let mut last = vec![to];
        while let Some(&back) = last.last().and_then(|at| before.get(at)) {
            last.push(back);
        }
        walk.extend(last.into_iter().rev().skip(1));
        Ok(walk)
    }
}

#[cfg(test)]
mod tests;
