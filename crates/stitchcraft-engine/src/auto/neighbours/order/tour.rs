//! EXPERIMENT (x/jump-threads, `SC_X_JUMPS=order`), never merged: the tour of a batch of one thread, by where
//! the needle can enter and leave each shape.
//!
//! Main takes the nearest next by the gap between BOXES, which is nothing for whatever lies inside a ring's or
//! a frame's box, and never looks back at the tour it made. On a machine that cuts only at thread changes each
//! move left as a jump is a thread on the cloth, so the tour is worth more care:
//!
//! - **Where the needle enters and leaves.** An area starts at its point nearest the needle and ends near the
//!   next shape, so the move between 2 areas is the gap between their outlines (0 where one lies inside the
//!   other). A line or column that is open runs from one end to the other, either way round. A ring, whose
//!   every subpath closes, starts and ends at its path's start, as a satin ring is sewn. With a line
//!   or column in the batch, its moves are summed with the best way round for each, shape by shape.
//! - **The tour** starts from main's, which keeps every rule of what must sew before what, and is shortened
//!   while it can be: a stretch reversed (2-opt) or one shape moved elsewhere (or-opt), only where no 2 shapes
//!   that must keep their order swap. Its first move is from the shape sewn last, unless a thread change comes
//!   before the batch: the thread is cut there, and the first move costs nothing.
//! - Shapes whose boxes lie more than [`NEAR`] apart are told apart by their boxes alone.
//! - **Work**: a unit for each pair of outline pieces compared and each step of the search, from a meter of the
//!   budget's work for the batch. When it runs out the batch keeps main's tour, which the caller says.

use std::collections::BTreeMap;

use stitchcraft_core::{Exhausted, Meter, Point};

use super::super::Shapes;
use super::{Graph, gap};
use crate::design::Shape;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// Shapes whose boxes lie farther apart than this, in millimetres, are told apart by their boxes alone.
const NEAR: f64 = 10.0;
/// The most outline pieces kept of one shape: a longer outline is sampled, every so many points.
const PIECES: usize = 240;
/// The longest batch of areas alone toured: a longer one keeps main's tour.
const LONGEST: usize = 600;
/// The longest batch with a line or a column toured: its tour is weighed whole at each step.
const LINED: usize = 80;
/// The most passes of the search.
const PASSES: usize = 40;

/// How the needle goes through a shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Through {
    /// In anywhere, out anywhere: an area.
    #[default]
    Free,
    /// In at one end, out at the other: an open line or column.
    Open([Point; 2]),
    /// In and out at its path's start: a ring.
    Ring(Point),
}

/// What the tour needs to know of a shape's outline.
#[derive(Debug, Default)]
pub(in crate::auto::neighbours) struct Outline {
    pieces: Vec<[Point; 2]>,
    areas: Vec<Polygon>,
    half: f64,
    reach: Option<Envelope>,
    through: Through,
}

impl Outline {
    /// The outline of element `index` of `shapes`, whose box is `reach`.
    pub(in crate::auto::neighbours) fn of(shapes: &Shapes, index: usize, reach: Option<Envelope>) -> Outline {
        let mut rings: Vec<Vec<Point>> = Vec::new();
        let (mut half, mut areas, mut through) = (0.0, Vec::new(), Through::Free);
        if let Some(parts) = shapes.known(index) {
            areas = parts.to_vec();
            rings.extend(parts.iter().flat_map(|part| part.rings().map(<[Point]>::to_vec)));
        } else if let Some(element) = shapes.elements.get(index) {
            let path = element.shape.path();
            for subpath in &path.subpaths {
                let mut ring: Vec<Point> = std::iter::once(subpath.start).chain(subpath.segments.iter().flat_map(|segment| segment.points())).collect();
                if subpath.closed {
                    ring.push(subpath.start);
                }
                rings.push(ring);
            }
            if let Shape::Stroke { width, .. } = &element.shape {
                half = width.get() / 2.0;
                let closed = !path.subpaths.is_empty() && path.subpaths.iter().all(|subpath| subpath.closed);
                let ends = rings.first().and_then(|ring| ring.first()).copied().zip(rings.last().and_then(|ring| ring.last()).copied());
                through = match ends {
                    Some((start, _)) if closed => Through::Ring(start),
                    Some((start, end)) => Through::Open([start, end]),
                    None => Through::Free,
                };
            }
        }
        let count: usize = rings.iter().map(|ring| ring.len().saturating_sub(1)).sum();
        let every = count / PIECES + 1;
        let mut pieces = Vec::new();
        for ring in &rings {
            let mut kept: Vec<Point> = ring.iter().copied().step_by(every).collect();
            if let Some(&end) = ring.last()
                && kept.last() != Some(&end)
            {
                kept.push(end);
            }
            if kept.len() == 1 {
                kept.extend(kept.first().copied());
            }
            pieces.extend(kept.windows(2).filter_map(|pair| Some([*pair.first()?, *pair.last()?])));
        }
        Outline { pieces, areas, half, reach, through }
    }

    /// The gap between this outline and `other`, in millimetres, with `meter`'s work.
    fn gap(&self, other: &Outline, meter: &mut Meter) -> Result<f64, Exhausted> {
        let (Some(a), Some(b)) = (self.reach, other.reach) else { return Ok(0.0) };
        let boxes = gap(&a, &b).sqrt();
        if boxes > NEAR || self.pieces.is_empty() || other.pieces.is_empty() {
            return Ok(boxes);
        }
        let inside = |area: &[Polygon], pieces: &[[Point; 2]]| pieces.first().is_some_and(|[p, _]| area.iter().any(|part| part.covers(*p)));
        meter.charge(self.rings().saturating_add(other.rings()))?;
        if inside(&self.areas, &other.pieces) || inside(&other.areas, &self.pieces) {
            return Ok(0.0);
        }
        meter.charge(u64::try_from(self.pieces.len().saturating_mul(other.pieces.len())).unwrap_or(u64::MAX))?;
        let mut least = f64::INFINITY;
        for &one in &self.pieces {
            for &two in &other.pieces {
                least = least.min(apart(one, two));
            }
        }
        Ok((least - self.half - other.half).max(0.0))
    }

    /// How many points its areas' rings have: the work of asking whether a point lies in them.
    fn rings(&self) -> u64 {
        self.areas.iter().flat_map(Polygon::rings).map(|ring| u64::try_from(ring.len()).unwrap_or(u64::MAX)).sum()
    }

    /// How far `p` lies from it, in millimetres: 0 inside an area of it. With `meter`'s work.
    fn to_point(&self, p: Point, meter: &mut Meter) -> Result<f64, Exhausted> {
        meter.charge(self.rings().saturating_add(u64::try_from(self.pieces.len()).unwrap_or(u64::MAX)))?;
        if self.areas.iter().any(|part| part.covers(p)) {
            return Ok(0.0);
        }
        let least = self.pieces.iter().map(|&piece| to_piece(p, piece)).fold(f64::INFINITY, f64::min);
        Ok(if least.is_finite() { (least - self.half).max(0.0) } else { 0.0 })
    }
}

/// The cross product of `b - a` and `c - a`.
fn cross(a: Point, b: Point, c: Point) -> f64 {
    (b.x() - a.x()) * (c.y() - a.y()) - (b.y() - a.y()) * (c.x() - a.x())
}

/// The distance from `p` to the piece `[a, b]`.
fn to_piece(p: Point, [a, b]: [Point; 2]) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    let along = if length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a.x() + along * dx - p.x(), a.y() + along * dy - p.y());
    (x * x + y * y).sqrt()
}

/// The distance between pieces `one` and `two`: 0 where they cross.
fn apart(one: [Point; 2], two: [Point; 2]) -> f64 {
    let [a, b] = one;
    let [c, d] = two;
    let (d1, d2, d3, d4) = (cross(a, b, c), cross(a, b, d), cross(c, d, a), cross(c, d, b));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    to_piece(a, two).min(to_piece(b, two)).min(to_piece(c, one)).min(to_piece(d, one))
}

/// Where the needle leaves a shape: anywhere on the element (an area), at a point, or nowhere yet (a thread
/// change before: the next move costs nothing).
#[derive(Clone, Copy, Debug)]
enum Exit {
    Cut,
    Free(usize),
    At(Point),
}

/// The moves of a tour, weighed longest first, then by their sum.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Cost {
    longest: f64,
    sum: f64,
}

impl Cost {
    /// This cost and one more move of `step` mm.
    fn then(self, step: f64) -> Cost {
        Cost { longest: self.longest.max(step), sum: self.sum + step }
    }

    /// Whether it is less than `other`: a shorter longest move, or as long and a smaller sum.
    fn less(self, other: Cost) -> bool {
        self.longest < other.longest - 1e-6 || (self.longest <= other.longest + 1e-6 && self.sum < other.sum - 1e-6)
    }
}

/// The outlines of a batch with lines or columns, and the gaps found between them.
struct Tour<'t> {
    outlines: &'t [Outline],
    gaps: BTreeMap<(usize, usize), f64>,
}

impl Tour<'_> {
    fn outline(&self, index: usize) -> Option<&Outline> {
        self.outlines.get(index)
    }

    /// The gap between elements `a` and `b`, found once.
    fn gap(&mut self, a: usize, b: usize, meter: &mut Meter) -> Result<f64, Exhausted> {
        let key = (a.min(b), a.max(b));
        if let Some(&known) = self.gaps.get(&key) {
            return Ok(known);
        }
        let found = match (self.outline(a), self.outline(b)) {
            (Some(one), Some(two)) => one.gap(two, meter)?,
            _ => 0.0,
        };
        self.gaps.insert(key, found);
        Ok(found)
    }

    /// The move from `exit` into element `index` anywhere.
    fn into_free(&mut self, exit: Exit, index: usize, meter: &mut Meter) -> Result<f64, Exhausted> {
        match exit {
            Exit::Cut => Ok(0.0),
            Exit::Free(from) => self.gap(from, index, meter),
            Exit::At(p) => self.outline(index).map_or(Ok(0.0), |outline| outline.to_point(p, meter)),
        }
    }

    /// The move from `exit` to the point `q`.
    fn into_point(&self, exit: Exit, q: Point, meter: &mut Meter) -> Result<f64, Exhausted> {
        match exit {
            Exit::Cut => Ok(0.0),
            Exit::Free(from) => self.outline(from).map_or(Ok(0.0), |outline| outline.to_point(q, meter)),
            Exit::At(p) => Ok(p.distance(q)),
        }
    }

    /// The moves of sewing `tour` after `from` (`Exit::Cut` when a thread change comes before), with the best
    /// way round for each open line: shape by shape, the cheapest way to leave it each way it can be left.
    fn moves(&mut self, from: Exit, tour: &[usize], meter: &mut Meter) -> Result<Cost, Exhausted> {
        let mut states: Vec<(Exit, Cost)> = vec![(from, Cost::default())];
        for &index in tour {
            meter.charge(1)?;
            let through = self.outline(index).map_or(Through::Free, |outline| outline.through);
            let mut next: Vec<(Exit, Cost)> = Vec::new();
            let entries: Vec<(Option<Point>, Exit)> = match through {
                Through::Free => vec![(None, Exit::Free(index))],
                Through::Open([a, b]) => vec![(Some(a), Exit::At(b)), (Some(b), Exit::At(a))],
                // A satin ring is sewn from its path's start whatever the needle: in and out there.
                Through::Ring(at) => vec![(Some(at), Exit::At(at))],
            };
            for (into, out) in entries {
                let mut best: Option<Cost> = None;
                for &(exit, cost) in &states {
                    let step = match into {
                        None => self.into_free(exit, index, meter)?,
                        Some(point) => self.into_point(exit, point, meter)?,
                    };
                    let reached = cost.then(step);
                    if best.is_none_or(|known| reached.less(known)) {
                        best = Some(reached);
                    }
                }
                next.extend(best.map(|best| (out, best)));
            }
            states = next;
        }
        Ok(states.iter().map(|&(_, cost)| cost).reduce(|a, b| if b.less(a) { b } else { a }).unwrap_or_default())
    }

}

/// `order`, a batch of one thread placed by main's tour, shortened (see the module's docs), with `meter`'s
/// work: `from` is the element sewn before it, `None` when a thread change comes first. `graph` holds what
/// must sew before what; `outlines` each element's outline. Returns whether the order changed.
pub(in crate::auto::neighbours) fn shortened(
    order: &mut [usize],
    from: Option<usize>,
    graph: &Graph,
    outlines: &[Outline],
    meter: &mut Meter,
) -> Result<bool, Exhausted> {
    let m = order.len();
    let lined = order.iter().any(|&index| outlines.get(index).is_some_and(|outline| outline.through != Through::Free));
    if m < 2 || m > if lined { LINED } else { LONGEST } {
        return Ok(false);
    }
    let local: BTreeMap<usize, usize> = order.iter().enumerate().map(|(at, &index)| (index, at)).collect();
    // What must sew before what among them, through any element of the design.
    let mut before = vec![false; m * m];
    for (x, &index) in order.iter().enumerate() {
        let (mut seen, mut stack) = (std::collections::BTreeSet::from([index]), vec![index]);
        while let Some(at) = stack.pop() {
            for &next in graph.after.get(at).into_iter().flatten() {
                meter.charge(1)?;
                if seen.insert(next) {
                    stack.push(next);
                    if let Some(&y) = local.get(&next)
                        && let Some(cell) = before.get_mut(x * m + y)
                    {
                        *cell = true;
                    }
                }
            }
        }
    }
    if lined { along_lines(order, from, &before, outlines, meter) } else { among_areas(order, from, &before, outlines, meter) }
}

/// [`shortened`] for a batch with a line or a column: each tour tried is weighed whole ([`Tour::moves`]).
fn along_lines(order: &mut [usize], from: Option<usize>, before: &[bool], outlines: &[Outline], meter: &mut Meter) -> Result<bool, Exhausted> {
    let m = order.len();
    let must = |x: usize, y: usize| before.get(x * m + y).copied().unwrap_or(false);
    let mut tour = Tour { outlines, gaps: BTreeMap::new() };
    let start = from.map_or(Exit::Cut, Exit::Free);
    let global = |locals: &[usize]| -> Vec<usize> { locals.iter().filter_map(|&x| order.get(x).copied()).collect() };
    let mut best_tour: Vec<usize> = (0..m).collect();
    let mut best = tour.moves(start, &global(&best_tour), meter)?;
    let mut changed = false;
    for _ in 0..PASSES {
        let mut better = false;
        // 2-opt: a stretch [i, k] reversed, where no 2 of it must keep their order.
        for i in 0..m {
            for k in i + 1..m {
                let mut next = best_tour.clone();
                if let Some(stretch) = next.get_mut(i..=k) {
                    stretch.reverse();
                }
                let kept = (i..=k).all(|a| (a + 1..=k).all(|b| !next.get(b).zip(next.get(a)).is_some_and(|(&y, &x)| must(y, x))));
                if !kept {
                    continue;
                }
                let cost = tour.moves(start, &global(&next), meter)?;
                if cost.less(best) {
                    (best_tour, best, better) = (next, cost, true);
                }
            }
        }
        // Or-opt: one element moved elsewhere, after those it must follow and before those it must lead.
        for i in 0..m {
            let mut rest = best_tour.clone();
            if i >= rest.len() {
                continue;
            }
            let x = rest.remove(i);
            let lowest = rest.iter().rposition(|&y| must(y, x)).map_or(0, |p| p + 1);
            let highest = rest.iter().position(|&y| must(x, y)).unwrap_or(rest.len());
            for j in lowest..=highest {
                if j == i {
                    continue;
                }
                let mut next = rest.clone();
                next.insert(j.min(next.len()), x);
                let cost = tour.moves(start, &global(&next), meter)?;
                if cost.less(best) {
                    (best_tour, best, better) = (next, cost, true);
                    break;
                }
            }
        }
        changed |= better;
        if !better {
            break;
        }
    }
    if changed {
        let placed = global(&best_tour);
        for (slot, index) in order.iter_mut().zip(placed) {
            *slot = index;
        }
    }
    Ok(changed)
}

/// [`shortened`] for a batch of areas alone: the moves are the gaps between them, and each change is weighed by
/// the moves it changes.
fn among_areas(order: &mut [usize], from: Option<usize>, before: &[bool], outlines: &[Outline], meter: &mut Meter) -> Result<bool, Exhausted> {
    let m = order.len();
    let outline = |index: usize| outlines.get(index);
    let empty = Outline::default();
    let mut gaps = vec![0.0; m * m];
    for x in 0..m {
        for y in x + 1..m {
            let (a, b) = (order.get(x).and_then(|&i| outline(i)).unwrap_or(&empty), order.get(y).and_then(|&i| outline(i)).unwrap_or(&empty));
            let g = a.gap(b, meter)?;
            if let Some(cell) = gaps.get_mut(x * m + y) {
                *cell = g;
            }
            if let Some(cell) = gaps.get_mut(y * m + x) {
                *cell = g;
            }
        }
    }
    let mut start = vec![0.0; m];
    if let Some(a) = from.and_then(outline) {
        for (x, cell) in start.iter_mut().enumerate() {
            *cell = a.gap(order.get(x).and_then(|&i| outline(i)).unwrap_or(&empty), meter)?;
        }
    }
    let d = |x: usize, y: usize| gaps.get(x * m + y).copied().unwrap_or(0.0);
    let must = |x: usize, y: usize| before.get(x * m + y).copied().unwrap_or(false);
    // The move cost from `p` (None: where the batch starts) to `q` (None: where it ends).
    let c = |p: Option<usize>, q: Option<usize>| match (p, q) {
        (Some(p), Some(q)) => d(p, q),
        (None, Some(q)) => start.get(q).copied().unwrap_or(0.0),
        _ => 0.0,
    };
    let mut tour: Vec<usize> = (0..m).collect();
    // The moves of the tour as a multiset, so that the longest is known after any change: the tour is shortened
    // longest move first, then the sum, and never traded a longer longest for a smaller sum.
    let key = |cost: f64| cost.max(0.0).to_bits();
    let mut edges: BTreeMap<u64, usize> = BTreeMap::new();
    let add_edge = |edges: &mut BTreeMap<u64, usize>, cost: f64, by: i64| {
        let entry = edges.entry(key(cost)).or_insert(0);
        *entry = usize::try_from(i64::try_from(*entry).unwrap_or(0) + by).unwrap_or(0);
    };
    for t in 0..m {
        let p = if t == 0 { None } else { tour.get(t - 1).copied() };
        add_edge(&mut edges, c(p, tour.get(t).copied()), 1);
    }
    // The longest move once `removed` are taken out and `added` put in.
    let longest = |edges: &BTreeMap<u64, usize>, removed: &[f64], added: &[f64]| {
        let mut skip: BTreeMap<u64, usize> = BTreeMap::new();
        for &r in removed {
            *skip.entry(key(r)).or_insert(0) += 1;
        }
        let kept = edges.iter().rev().find(|&(k, &n)| n > skip.get(k).copied().unwrap_or(0)).map_or(0.0, |(&k, _)| f64::from_bits(k));
        added.iter().copied().fold(kept, f64::max)
    };
    let current = |edges: &BTreeMap<u64, usize>| edges.iter().rev().find(|&(_, &n)| n > 0).map_or(0.0, |(&k, _)| f64::from_bits(k));
    // Whether a change that takes out `removed` and puts in `added` is better: a shorter longest, or the same
    // longest and a smaller sum.
    let better_than = |edges: &BTreeMap<u64, usize>, removed: &[f64], added: &[f64]| {
        let (was, now) = (current(edges), longest(edges, removed, added));
        let delta: f64 = added.iter().sum::<f64>() - removed.iter().sum::<f64>();
        now < was - 1e-6 || (now <= was + 1e-6 && delta < -1e-6)
    };
    let mut changed = false;
    for _ in 0..PASSES {
        let mut better = false;
        // 2-opt: a stretch [i, k] reversed, where no 2 of it must keep their order.
        let mut limit = vec![m - 1; m];
        for i in (0..m).rev() {
            let first = (i + 1..m).find(|&p| tour.get(p).is_some_and(|&y| tour.get(i).is_some_and(|&x| must(x, y)))).unwrap_or(m);
            let next = limit.get(i + 1).copied().unwrap_or(m - 1);
            if let Some(cell) = limit.get_mut(i) {
                *cell = (first - 1).min(next);
            }
        }
        let mut i = 0;
        while i < m {
            let mut k = i + 1;
            while k <= limit.get(i).copied().unwrap_or(0) && k < m {
                meter.charge(1)?;
                let at = |p: usize| tour.get(p).copied();
                let before_i = if i == 0 { None } else { at(i - 1) };
                let after_k = at(k + 1);
                let removed = [c(before_i, at(i)), c(at(k), after_k)];
                let added = [c(before_i, at(k)), c(at(i), after_k)];
                if better_than(&edges, &removed, &added) {
                    for r in removed {
                        add_edge(&mut edges, r, -1);
                    }
                    for a in added {
                        add_edge(&mut edges, a, 1);
                    }
                    if let Some(stretch) = tour.get_mut(i..=k) {
                        stretch.reverse();
                    }
                    better = true;
                    // The limits of the stretch reversed change: look again from its start.
                    for j in (0..=k).rev() {
                        let first = (j + 1..m).find(|&p| tour.get(p).is_some_and(|&y| tour.get(j).is_some_and(|&x| must(x, y)))).unwrap_or(m);
                        let next = limit.get(j + 1).copied().unwrap_or(m - 1);
                        if let Some(cell) = limit.get_mut(j) {
                            *cell = (first - 1).min(next);
                        }
                    }
                }
                k += 1;
            }
            i += 1;
        }
        // Or-opt: one element moved elsewhere, after those it must follow and before those it must lead.
        for i in 0..m {
            let Some(&x) = tour.get(i) else { continue };
            let rest: Vec<usize> = tour.iter().copied().enumerate().filter(|&(p, _)| p != i).map(|(_, y)| y).collect();
            let at = |p: usize| rest.get(p).copied();
            let (p, n) = (if i == 0 { None } else { tour.get(i - 1).copied() }, tour.get(i + 1).copied());
            let lowest = rest.iter().rposition(|&y| must(y, x)).map_or(0, |p| p + 1);
            let highest = rest.iter().position(|&y| must(x, y)).unwrap_or(rest.len());
            let mut found = None;
            for j in lowest..=highest {
                meter.charge(1)?;
                let (p2, n2) = (if j == 0 { None } else { at(j - 1) }, at(j));
                let removed = [c(p, Some(x)), c(Some(x), n), c(p2, n2)];
                let added = [c(p, n), c(p2, Some(x)), c(Some(x), n2)];
                if (p2, n2) != (p, n) && better_than(&edges, &removed, &added) {
                    found = Some((j, removed, added));
                    break;
                }
            }
            if let Some((j, removed, added)) = found {
                for r in removed {
                    add_edge(&mut edges, r, -1);
                }
                for a in added {
                    add_edge(&mut edges, a, 1);
                }
                let mut next = rest;
                next.insert(j.min(next.len()), x);
                tour = next;
                better = true;
            }
        }
        changed |= better;
        if !better {
            break;
        }
    }
    if changed {
        let was = order.to_vec();
        for (slot, &x) in order.iter_mut().zip(&tour) {
            if let Some(&index) = was.get(x) {
                *slot = index;
            }
        }
    }
    Ok(changed)
}
