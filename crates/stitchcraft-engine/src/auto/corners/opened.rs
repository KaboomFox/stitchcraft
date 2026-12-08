//! A glyph's refused part with a hole, opened by cuts from its inside corners to the hole (M15.6,
//! `REQ-FONT-066`).
//!
//! Design: `docs/src/design/fonts.md` › Ends and serifs. A part with a hole that the column rule refuses, as
//! the bowl and bar of an e or the bowl and stem of an a can be, has no corner cut ([`super::cut`]) that leaves
//! it in pieces without a hole: a cut across a ring leaves a ring. So it was filled. Here 2 cuts run from the
//! part's inside corners, on its outline or on its hole's, straight across the stroke to the other ring: each
//! no longer than [`CUT_REACH`] widths and inside the part. They leave it in 2 pieces without a hole, and each
//! is then cut at its own corners. The cuts are tried shortest first, and a set is kept only when every piece
//! sews as a column (`auto::narrow`): otherwise the part sews as it did.
//!
//! A part with more than one hole, an 8 or a B, is opened at its first hole only, and keeps its others: such a
//! piece has a hole and isn't cut further, so no piece of such a part is all columns unless the rest of it is
//! rings.

use stitchcraft_core::{Exhausted, Meter, Point};

use super::{
    CORNER_TURN, CUT_REACH, FINEST_STEP, MOST_SAMPLES, Piece, STEP_SHARE, Sample, contains, crosses, cut, lengths_closed, sampled, sharpest,
    signed_area, steps, thousandths, turn,
};
use crate::normalize::region::Polygon;

/// A piece's outline and its cuts.
type Half = (Vec<Point>, Vec<[Point; 2]>);

/// How many pairs of cuts are tried, shortest first.
const PAIRS: usize = 12;

/// How many cuts from corners are looked at, shortest first.
const CUTS: usize = 16;

/// A cut from a point of the outline to one of the hole: the place of each among its ring's samples.
#[derive(Clone, Copy, Debug)]
struct Across {
    outer: usize,
    hole: usize,
    length: f64,
}

/// A ring looked at: its points, oriented with the part on their left, its samples, and how far it turns
/// inward at each.
struct Looked {
    ring: Vec<Point>,
    samples: Vec<Sample>,
    turns: Vec<f64>,
}

/// `ring` turned so that it runs anticlockwise when `anticlockwise`, as y goes up, and clockwise otherwise.
fn oriented(ring: &[Point], anticlockwise: bool) -> Vec<Point> {
    let mut ring = ring.to_vec();
    if (signed_area(&ring) > 0.0) != anticlockwise {
        ring.reverse();
    }
    ring
}

/// `ring`, the part on its left, sampled `step` apart, with how far it turns inward over `window` samples.
fn looked(ring: Vec<Point>, step: f64, window: usize, meter: &mut Meter) -> Result<Looked, Exhausted> {
    let samples = sampled(&ring, step, meter)?;
    let n = samples.len();
    meter.charge(u64::try_from(n).unwrap_or(u64::MAX))?;
    let at = |k: usize| samples.get(k).map(|s| s.at);
    // With the part on the left, a turn to the right is a turn inward.
    let turns = (0..n)
        .map(|i| {
            let (before, after) = ((i + n - window.min(n)) % n, (i + window) % n);
            at(before).zip(at(i)).zip(at(after)).map_or(0.0, |((a, b), c)| -turn(a, b, c))
        })
        .collect();
    Ok(Looked { ring, samples, turns })
}

/// The sets of pieces `part`, with a hole, may be opened into, the shortest cuts first, each piece cut at its
/// own corners too and carrying its cuts: none when it has no hole, no width or no 2 cuts.
pub(in crate::auto) fn opened(part: &Polygon, meter: &mut Meter) -> Result<Vec<Vec<Piece>>, Exhausted> {
    let Some((first, rest)) = part.holes.split_first() else { return Ok(Vec::new()) };
    let rings = std::iter::once(&part.outline).chain(&part.holes);
    let area = signed_area(&part.outline).abs() - part.holes.iter().map(|hole| signed_area(hole).abs()).sum::<f64>();
    let perimeter: f64 = rings.map(|ring| lengths_closed(ring)).sum();
    let width = 2.0 * area / perimeter;
    if !width.is_normal() {
        return Ok(Vec::new());
    }
    let step = (width * STEP_SHARE).max(FINEST_STEP).max(perimeter / MOST_SAMPLES as f64);
    let window = steps(width / step).max(1);
    let outer = looked(oriented(&part.outline, true), step, window, meter)?;
    let hole = looked(oriented(first, false), step, window, meter)?;
    let reach = CUT_REACH * width;
    let mut cuts: Vec<Across> = Vec::new();
    for (from, to, from_outer) in [(&outer, &hole, true), (&hole, &outer, false)] {
        for i in 0..from.samples.len() {
            meter.charge(u64::try_from(window + to.samples.len()).unwrap_or(u64::MAX))?;
            let Some(&here) = from.turns.get(i) else { continue };
            if thousandths(here) < thousandths(CORNER_TURN) || !sharpest(&from.turns, i, window) {
                continue;
            }
            let Some(a) = from.samples.get(i).map(|s| s.at) else { continue };
            let nearest = to
                .samples
                .iter()
                .enumerate()
                .map(|(j, s)| (a.distance(s.at), j))
                .filter(|(d, _)| *d <= reach)
                .min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let Some((length, j)) = nearest else { continue };
            let Some(b) = to.samples.get(j).map(|s| s.at) else { continue };
            if !within(part, a, b) {
                continue;
            }
            let (o, h) = if from_outer { (i, j) } else { (j, i) };
            cuts.push(Across { outer: o, hole: h, length });
        }
    }
    cuts.sort_by(|x, y| x.length.total_cmp(&y.length).then(x.outer.cmp(&y.outer)).then(x.hole.cmp(&y.hole)));
    cuts.truncate(CUTS);
    let mut pairs: Vec<(Across, Across)> = Vec::new();
    for (k, a) in cuts.iter().enumerate() {
        for b in cuts.iter().skip(k + 1) {
            let apart = a.outer != b.outer && a.hole != b.hole;
            let (pa, pb) = (point(&outer, a.outer), point(&outer, b.outer));
            let (ha, hb) = (point(&hole, a.hole), point(&hole, b.hole));
            let crossing = pa.zip(ha).zip(pb.zip(hb)).is_none_or(|((p, q), (r, s))| crosses(p, q, r, s));
            if apart && !crossing {
                pairs.push((*a, *b));
            }
        }
    }
    pairs.sort_by(|x, y| (x.0.length + x.1.length).total_cmp(&(y.0.length + y.1.length)));
    pairs.truncate(PAIRS);
    let mut sets = Vec::new();
    for (a, b) in pairs {
        meter.charge(u64::try_from(outer.samples.len() + hole.samples.len()).unwrap_or(u64::MAX))?;
        let Some(halves) = halves(&outer, &hole, (a, b), step) else { continue };
        let mut set = Vec::new();
        for (piece, piece_cuts) in halves {
            let holes: Vec<Vec<Point>> = rest.iter().filter(|h| h.first().is_some_and(|p| contains(&piece, *p))).cloned().collect();
            let polygon = Polygon { outline: piece, holes };
            match cut(&polygon, meter)? {
                Some(pieces) => {
                    for mut small in pieces {
                        let on = |q: Point| on_ring(&small.part.outline, q);
                        small.cuts.extend(piece_cuts.iter().filter(|[p, q]| on(*p) && on(*q)));
                        set.push(small);
                    }
                }
                None => set.push(Piece { part: polygon, cuts: piece_cuts }),
            }
        }
        sets.push(set);
    }
    Ok(sets)
}

/// The point of `looked` at sample `k`.
fn point(looked: &Looked, k: usize) -> Option<Point> {
    looked.samples.get(k).map(|s| s.at)
}

/// Whether the cut from `a` to `b` lies inside `part`: its middle inside the outline and in no hole, and it
/// crosses none of their edges.
fn within(part: &Polygon, a: Point, b: Point) -> bool {
    let middle = a.lerp(b, 0.5);
    if !contains(&part.outline, middle) || part.holes.iter().any(|hole| contains(hole, middle)) {
        return false;
    }
    std::iter::once(&part.outline).chain(&part.holes).all(|ring| {
        let n = ring.len();
        (0..n).all(|e| ring.get(e).zip(ring.get((e + 1) % n)).is_none_or(|(p, q)| !crosses(a, b, *p, *q)))
    })
}

/// Whether `q` lies on an edge of the closed `ring`, to within a micrometre.
fn on_ring(ring: &[Point], q: Point) -> bool {
    let n = ring.len();
    (0..n).any(|e| ring.get(e).zip(ring.get((e + 1) % n)).is_some_and(|(a, b)| crate::normalize::stroke::distance_to_segment(q, *a, *b) <= 1e-6))
}

/// `looked`'s ring with the points of its samples `places` added on their edges, or moved to the edge's end
/// within `step` of it, and the index in the new ring of each.
fn with_points(looked: &Looked, places: [usize; 2], step: f64) -> Option<(Vec<Point>, [usize; 2])> {
    let ring = &looked.ring;
    let n = ring.len();
    let mut made = Vec::with_capacity(n + 2);
    let mut index = [usize::MAX; 2];
    let mut added: Vec<(usize, Sample)> = places.iter().enumerate().filter_map(|(k, &s)| Some((k, *looked.samples.get(s)?))).collect();
    added.sort_by(|x, y| x.1.edge.cmp(&y.1.edge).then(x.1.along.total_cmp(&y.1.along)));
    let mut pending = added.into_iter().peekable();
    for (edge, point) in ring.iter().enumerate() {
        made.push(*point);
        while let Some(&(k, sample)) = pending.peek() {
            if sample.edge != edge {
                break;
            }
            let length = ring.get((edge + 1) % n).map_or(0.0, |to| point.distance(*to));
            let slot = index.get_mut(k)?;
            if sample.along < step {
                *slot = made.len() - 1;
            } else if length - sample.along < step {
                *slot = if edge + 1 == n { 0 } else { made.len() };
            } else {
                *slot = made.len();
                made.push(sample.at);
            }
            pending.next();
        }
    }
    (index.iter().all(|&i| i < made.len()) && index[0] != index[1]).then_some((made, index))
}

/// The ring `ring` from index `from` forward to index `to`, both kept.
fn stretch(ring: &[Point], from: usize, to: usize) -> Vec<Point> {
    let n = ring.len();
    let steps = (to + n - from) % n;
    (0..=steps).filter_map(|k| ring.get((from + k) % n).copied()).collect()
}

/// The 2 pieces of the part between `outer` and `hole` cut along `a` and `b`, each with its 2 cuts: `None`
/// when a piece would have no area.
fn halves(outer: &Looked, hole: &Looked, (a, b): (Across, Across), step: f64) -> Option<Vec<Half>> {
    let (outline, [oa, ob]) = with_points(outer, [a.outer, b.outer], step)?;
    let (inner, [ha, hb]) = with_points(hole, [a.hole, b.hole], step)?;
    let cut_a = [*outline.get(oa)?, *inner.get(ha)?];
    let cut_b = [*outline.get(ob)?, *inner.get(hb)?];
    // With the part on the left of both rings, a piece runs along the outline from one cut, across it to the
    // hole, along the hole and back across the other cut.
    let mut one = stretch(&outline, oa, ob);
    one.extend(stretch(&inner, hb, ha));
    let mut two = stretch(&outline, ob, oa);
    two.extend(stretch(&inner, ha, hb));
    let pieces = vec![(one, vec![cut_b, cut_a]), (two, vec![cut_a, cut_b])];
    pieces.iter().all(|(ring, _)| signed_area(ring) > 0.0 && signed_area(ring).is_normal()).then_some(pieces)
}

#[cfg(test)]
mod tests;
