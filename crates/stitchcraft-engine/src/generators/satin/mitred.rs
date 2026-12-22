//! A satin column's mitred corners as it sews them (`docs/src/design/algorithms/satin.md` › Mitred corners).
//!
//! At a mitred corner one rail runs out along the corner's **divider**, the line between its 2 sides, and back
//! (`REQ-SAT-035`). [`dividers`] finds those stretches among the column's pairs, for what goes round them: the
//! underlays, the crowded needle points of a bend (`short`) and the fan of the corner's tip.
//!
//! **The tip** ([`fanned`], `REQ-SAT-036`). Near a sharp corner's tip the stitches square to each side are too short
//! to sew, and those left lean off to one side. As much of each side gives way to a **fan**: stitches from places
//! evenly apart along the edge as it sews, in to the divider, and one along the divider to the tip. The edge is where
//! the needle goes. Each side's pull compensation carries on to the corner of an open angle, where the 2 sides'
//! needle lines meet, and tapers to nothing at a sharp tip, which stays where it is drawn. The stitches end at
//! different depths, so that the fan lies as thick at its foot as at the edge and its stitches share no hole.

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Exhausted, Meter, Point};

use crate::generators::satin::column::Section;
use crate::generators::satin::pairs::Pair;
use crate::normalize::along::Along;

/// A pair of a corner is shorter than this share of the column's width.
const SHORT: f64 = 0.97;

/// How near the tip, in millimetres, the outer point of a pair that gives way to the fan lies.
const NEAR_TIP: f64 = 1.0;

/// A pair no longer than this, in millimetres, gives way too, however far from the tip it lies.
const SHORTEST: f64 = 0.5;

/// How much farther from the tip than the nearer side's whole stitches the other side's may start, in millimetres.
const EVEN: f64 = 0.2;

/// The cosine of 50°, the least turn of the outer rail that is a tip: the pairs of a wider corner close it.
const TIP_COS: f64 = 0.642_787_609_686_539_4;

/// How far from the middle of a corner's pairs, in millimetres, its tip is looked for.
const TIP_WITHIN: f64 = 2.0;

/// The sine of half a corner's angle below which its tip is sharp, and from which it is open: 47° and 106°.
const SHARP_TO_OPEN: [f64; 2] = [0.4, 0.8];

/// The most the fan's stitches lie apart along the edge, in millimetres, at a sharp tip and at an open one.
const APART: [f64; 2] = [0.55, 0.5];

/// How far from the divider's foot to the tip the fan's stitches end, as shares of that way, the first beside the tip and
/// on in turn, each at a sharp tip and at an open one.
const DEPTHS: [[f64; 2]; 3] = [[0.4, 0.6], [0.0, 0.2], [0.4, 0.5]];

/// A corner's stretch of a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Divider {
    /// The pairs that reach the divider.
    pub(crate) pairs: std::ops::Range<usize>,
    /// The rail that runs along it: 0 the first, 1 the second.
    pub(crate) inner: usize,
}

/// The point of `pair` on the rail `side`.
pub(crate) fn on(pair: &Pair, side: usize) -> Point {
    if side == 0 { pair[0] } else { pair[1] }
}

/// The mitred corners of a column whose pairs lie as `drawn`, as its rails are drawn: each run of pairs shorter than the
/// column is wide where one rail comes back near where it left. A column that only narrows has none.
pub(crate) fn dividers(drawn: &[Pair]) -> Vec<Divider> {
    let long: Vec<f64> = drawn.iter().map(|[a, b]| a.distance(*b)).collect();
    let mut sorted = long.clone();
    sorted.sort_by(f64::total_cmp);
    // The column's width: the pairs square to its sides are as long, and those of its corners shorter.
    let width = sorted.get(sorted.len() * 9 / 10).copied().unwrap_or(0.0);
    let mut found = Vec::new();
    let mut k = 0;
    while k < long.len() {
        let run = long.iter().skip(k).take_while(|&&l| l < SHORT * width).count();
        // The short pairs, with the whole ones before and after them.
        let corner = drawn.get(k.saturating_sub(1)..(k + run + 1).min(drawn.len())).unwrap_or_default();
        if let (true, Some(before), Some(after)) = (run > 0, corner.first(), corner.last()) {
            let across = [0, 1].map(|side| on(before, side).distance(on(after, side)));
            let inner = usize::from(across[1] < across[0]);
            let round: f64 = corner.windows(2).map(|two| on(&two[0], inner).distance(on(&two[1], inner))).sum();
            if on(before, inner).distance(on(after, inner)) < 0.5 * round {
                found.push(Divider { pairs: k..k + run, inner });
            }
        }
        k += run + 1;
    }
    found
}

/// `placed`, the top stitches' pairs of the column along `sections` as they sew, with the tip of each sharp corner sewn as
/// a fan, and the same pairs as the rails are drawn, `drawn`, a fan's as they sew.
pub(crate) fn fanned(placed: Vec<Pair>, drawn: &[Pair], sections: &[Section], meter: &mut Meter) -> Result<(Vec<Pair>, Vec<Pair>), Exhausted> {
    meter.charge(u64::try_from(drawn.len()).unwrap_or(u64::MAX))?;
    let (mut out, mut own) = (Vec::with_capacity(placed.len()), Vec::with_capacity(placed.len()));
    let mut next = 0;
    let mut rails: [Option<Vec<Point>>; 2] = [None, None];
    for Divider { pairs, inner } in dividers(drawn) {
        let outer = 1 - inner;
        let Some(rail) = rails.get_mut(outer) else { continue };
        let rail = rail.get_or_insert_with(|| {
            let mut rail: Vec<Point> = sections.iter().flat_map(|[a, b]| if outer == 0 { a } else { b }).copied().collect();
            rail.dedup_by(|a, b| a.distance(*b) < 1e-6);
            rail
        });
        meter.charge(u64::try_from(rail.len()).unwrap_or(u64::MAX))?;
        let Some((gone, fan)) = fan(&placed, drawn, rail, (pairs, outer), meter)? else { continue };
        if gone.start <= next {
            continue;
        }
        out.extend(placed.get(next..gone.start).unwrap_or_default());
        own.extend(drawn.get(next..gone.start).unwrap_or_default());
        out.extend(fan.iter().copied());
        own.extend(fan);
        next = gone.end;
        meter.room(2 * out.len())?;
    }
    out.extend(placed.get(next..).unwrap_or_default());
    own.extend(drawn.get(next..).unwrap_or_default());
    Ok((out, own))
}

/// The way from `a` to `b` as a unit.
fn way(a: Point, b: Point) -> Option<(f64, f64)> {
    let long = a.distance(b);
    (long > 1e-9).then(|| ((b.x() - a.x()) / long, (b.y() - a.y()) / long))
}

/// The pairs that give way to the fan of the corner whose pairs are `pairs`, its outer rail `rail` the column's rail
/// `outer`, and the fan's own. `None` where the corner has no sharp tip, or too little of it to fan.
#[allow(clippy::type_complexity)]
fn fan(
    placed: &[Pair],
    drawn: &[Pair],
    rail: &[Point],
    (pairs, outer): (std::ops::Range<usize>, usize),
    meter: &mut Meter,
) -> Result<Option<(std::ops::Range<usize>, Vec<Pair>)>, Exhausted> {
    let long = |k: usize| drawn.get(k).map_or(f64::MAX, |[a, b]| a.distance(*b));
    // The tip: the outer rail's sharp corner nearest the shortest pair.
    let Some(middle) = pairs.clone().min_by(|a, b| long(*a).total_cmp(&long(*b))).and_then(|k| drawn.get(k)).map(|pair| on(pair, outer)) else {
        return Ok(None);
    };
    let turns = |three: &[Point]| {
        let &[before, at, after] = three else { return false };
        way(before, at).zip(way(at, after)).is_some_and(|(u, v)| u.0 * v.0 + u.1 * v.1 < TIP_COS)
    };
    let sharp = rail.windows(3).enumerate().filter(|(_, three)| turns(three)).map(|(k, three)| (three[1].distance(middle), k + 1));
    let Some((_, at)) = sharp.filter(|(far, _)| *far < TIP_WITHIN).min_by(|a, b| a.0.total_cmp(&b.0)) else { return Ok(None) };
    let Some(&tip) = rail.get(at) else { return Ok(None) };
    // Both sides give way as near the tip as the nearer one, so that the fan is centred on the divider.
    let from = |k: usize| drawn.get(k).map_or(f64::MAX, |pair| on(pair, outer).distance(tip));
    let gives = |k: &usize| long(*k) <= SHORTEST || from(*k) <= NEAR_TIP;
    let (Some(first), Some(last)) = (pairs.clone().find(gives), pairs.rev().find(gives)) else { return Ok(None) };
    let Some(whole) = first.checked_sub(1) else { return Ok(None) };
    let near = from(whole).min(from(last + 1)) + EVEN;
    let inside = |k: &usize| from(*k) < near;
    let (Some(first), Some(last)) = ((first..=last).find(inside), (first..=last).rev().find(inside)) else { return Ok(None) };
    let around = [first - 1, last + 1];
    let [Some(before), Some(after)] = around.map(|k| drawn.get(k).zip(placed.get(k))) else { return Ok(None) };
    let foot = on(before.0, 1 - outer).lerp(on(after.0, 1 - outer), 0.5);
    let [a, b] = [before, after].map(|(pair, _)| on(pair, outer));
    let (Some(out), Some(u), Some(v)) = (way(foot, tip), way(tip, a), way(tip, b)) else { return Ok(None) };
    // How open the corner is: 0 at a sharp tip, 1 at an open one.
    let sine = hypot(u.0 - v.0, u.1 - v.1) / 2.0;
    let [least, most] = SHARP_TO_OPEN;
    let open = ((sine - least) / (most - least)).clamp(0.0, 1.0);
    let at_open = |[sharp, wide]: [f64; 2]| sharp + (wide - sharp) * open;
    let pull = a.distance(on(before.1, outer));
    let corner = moved(tip, out, if open > 0.0 { pull * open / sine } else { 0.0 });
    let ordered = |outside: Point, inside: Point| if outer == 0 { [outside, inside] } else { [inside, outside] };
    let mut sides = [Vec::new(), Vec::new()];
    for (side, (from, (_, sewn), back)) in sides.iter_mut().zip([(a, before, true), (b, after, false)]) {
        // The rail from the tip back to where this side's whole stitches start.
        let line = nearby(rail, at, back);
        let line = Along::new(&line, meter)?;
        let reach = line.project(from, meter)?;
        let mut edge = vec![corner];
        for eighth in 0..8 {
            let share = f64::from(eighth) / 8.0;
            let (here, ahead) = (line.point(share * reach), line.point(share * reach + 0.01));
            let Some((x, y)) = way(here, ahead) else { continue };
            let square = if y * (here.x() - foot.x()) - x * (here.y() - foot.y()) >= 0.0 { (y, -x) } else { (-y, x) };
            edge.push(moved(here, square, pull * (open + (1.0 - open) * share)));
        }
        edge.push(on(sewn, outer));
        let edge = Along::new(&edge, meter)?;
        let steps = (edge.length() / at_open(APART)).ceil();
        let mut step = 1.0;
        for depth in DEPTHS.iter().cycle() {
            if step >= steps {
                break;
            }
            meter.charge(1)?;
            side.push(ordered(edge.point(edge.length() * step / steps), foot.lerp(tip, at_open(*depth))));
            step += 1.0;
        }
    }
    let [mut fan, leaving] = sides;
    fan.reverse();
    fan.push(ordered(corner, foot));
    fan.extend(leaving);
    Ok(Some((first..last + 1, fan)))
}

/// `rail` from its point `at` on, or `back` toward its start, as far as a fan can reach.
fn nearby(rail: &[Point], at: usize, back: bool) -> Vec<Point> {
    /// Farther from a tip than this, in millimetres, no side gives way.
    const REACH: f64 = 5.0;
    let mut line: Vec<Point> = Vec::new();
    let mut gone = 0.0;
    let points: Box<dyn Iterator<Item = &Point>> =
        if back { Box::new(rail.iter().take(at + 1).rev()) } else { Box::new(rail.iter().skip(at)) };
    for &point in points {
        gone += line.last().map_or(0.0, |before| before.distance(point));
        line.push(point);
        if gone > REACH {
            break;
        }
    }
    line
}

/// `p` moved `by` along `way`.
fn moved(p: Point, (x, y): (f64, f64), by: f64) -> Point {
    Point::new(p.x() + x * by, p.y() + y * by).unwrap_or(p)
}
