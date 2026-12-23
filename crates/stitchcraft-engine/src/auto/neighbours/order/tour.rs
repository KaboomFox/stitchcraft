//! Rule 6 over a whole turn (experiment M13.108, `auto_tour`): the shapes of a batch in the order, and with the
//! starts and ends, that leave the fewest loose threads.
//!
//! The nearest box next is a guess made one shape at a time, and the last shapes of a turn are then those left
//! over, far apart. Here a turn is looked at whole. What it costs to sew one shape after another is found first,
//! for each 2 shapes of the turn ([`Legs`]):
//!
//! - **the gap between the shapes themselves**, from the points one can end at to those the other can start at: a
//!   fill anywhere on its rings, an open satin column at either end, a line at its last and its first point;
//! - **or a run under what sews later**, as `crate::moves` sews one in place of a jump: a way over cells that later
//!   turns cover, from a point of one shape's edge to a point of the other's.
//!
//! A gap of [`LOOSE`] or more that shows costs far more than any other move, so the fewest of those come first,
//! then the shortest. The turn starts in the order it had, and in greedy orders from several of its shapes. Each is
//! improved by moving up to 3 shapes elsewhere and by turning a stretch round, as long as what must sew first
//! does, and the best is shaken and improved again a set number of times. The same design gives the same order.
//!
//! Where the best way between 2 shapes is a run, a fill is told to end or start there, since on its own it ends at
//! its point nearest the next shape.

use std::collections::VecDeque;

use stitchcraft_core::{Budget, Exhausted, Meter, Point, SplitMix64};

use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::{Facts, Kind, Order, Shapes, gap};
use crate::auto::thick::again;
use crate::design::Shape;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// The side of a cell of the grid of what later turns cover, in mm: as far as a run keeps from the edge of what
/// covers it.
const CELL: f64 = 0.4;
/// How far from a shape's edge a run may be before it lies under what covers it, in mm (`crate::moves`).
const STUB: f64 = 0.8;
/// How far apart the points of an edge are looked at, in mm.
const STEP: f64 = 0.5;
/// A move sewn on wherever it lies, in mm (`crate::moves`).
const ON: f64 = 1.0;
/// The visible length from which a thread is one to cut by hand, in mm.
const LOOSE: f64 = 4.5;
/// What a loose thread costs beyond its length, in mm of travel.
const HAND: f64 = 100.0;
/// The colour difference (CIEDE2000) from which a thread stands out wholly from what it lies on, and what a mm of one
/// that doesn't at all counts.
const FAR: f64 = 40.0;
const LEAST: f64 = 0.2;
/// What a jump costs beyond its length: its 2 locks.
const JUMP: f64 = 3.0;
/// What a run costs, and each mm of it: thread more under the later shapes.
const RUN: [f64; 2] = [1.0, 0.2];
/// What each mm between turns costs: the machine cuts there.
const BETWEEN: f64 = 0.02;
/// Whether the switch `key` of the experiment is off.
fn off(key: &str) -> bool {
    std::env::var(key).is_ok_and(|v| v == "0")
}

/// How often the best order is shaken and improved again.
const KICKS: usize = 40;

/// The points a run starts and ends at.
pub(super) type Ends = [Option<Point>; 2];

/// Each turn of `turns` in a better order, and for each element that is told where to start or end, where.
pub(super) fn toured(order: &Order<'_>, turns: &[Vec<usize>], shapes: &mut Shapes, budget: &Budget) -> Result<(Vec<usize>, Vec<(usize, Ends)>), Exhausted> {
    let meter = &mut budget.meter();
    let cover = Cover::of(turns, shapes, order.facts, meter)?;
    let (mut sewn, mut ends): (Vec<usize>, Vec<(usize, Ends)>) = (Vec::new(), Vec::new());
    for (at, turn) in turns.iter().enumerate() {
        let one = |index: &usize| order.facts.get(*index).is_some_and(|facts| facts.changes() == 0 && facts.reach.is_some());
        let thread = |index: usize| order.facts.get(index).and_then(Facts::first);
        let same = turn.iter().all(|&index| thread(index) == turn.first().and_then(|&first| thread(first)));
        let keep = again::ALL.get() || turn.iter().any(|&index| shapes.id(index).is_some_and(|id| again::KEEP.with_borrow(|keep| keep.contains(&id))));
        if turn.len() < 2 || keep || !same || !turn.iter().all(one) {
            sewn.extend(turn);
            continue;
        }
        let legs = Legs::of(order, shapes, turn, at, &cover, meter)?;
        let reach = |index: usize| order.facts.get(index).and_then(|facts| facts.reach);
        let far = |a: usize, b: usize| reach(a).zip(reach(b)).map_or(0.0, |(a, b)| gap(&a, &b).sqrt());
        let before = sewn.last().copied();
        let from: Vec<f64> = turn
            .iter()
            .map(|&index| match before {
                Some(last) if thread(last) == thread(index) => jump(far(last, index), far(last, index)),
                Some(last) => BETWEEN * far(last, index),
                None => 0.0,
            })
            .collect();
        let next = turns.get(at + 1).filter(|next| !next.is_empty());
        let to: Vec<f64> = turn
            .iter()
            .map(|&index| next.map_or(0.0, |next| BETWEEN * next.iter().map(|&other| far(index, other)).fold(f64::INFINITY, f64::min)))
            .collect();
        let held = |a: usize, b: usize| order.graph.after.get(a).is_some_and(|after| after.contains(&b));
        let first: Vec<bool> = turn.iter().flat_map(|&a| turn.iter().map(move |&b| (a, b))).map(|(a, b)| held(a, b)).collect();
        let search = Search { n: turn.len(), cost: legs.cost.clone(), from, to, first };
        let mut best = search.best(meter)?;
        // Every thread that shows is cut by hand, a short one too: an order that leaves more of them is no better.
        let given: Vec<usize> = (0..turn.len()).collect();
        let shown = |order: &[usize]| order.windows(2).filter(|w| legs.shown[w[0] * turn.len() + w[1]]).count();
        if shown(&best) > shown(&given) {
            best = given;
        }
        again::MOVED.set(true);
        if std::env::var_os("SO_DEBUG").is_some() {
            let was: Vec<usize> = (0..turn.len()).collect();
            let kinds = |i: usize| if legs.fill[i] { 'a' } else if shapes.satin(turn[i]) { 'c' } else { 'l' };
            let count = |o: &[usize]| o.windows(2).filter(|w| legs.cost[w[0] * turn.len() + w[1]] >= HAND).count();
            eprintln!("TURN {at} n {} loose {} -> {} cost {:.0} -> {:.0}", turn.len(), count(&was), count(&best), search.total(&was), search.total(&best));
            for w in best.windows(2) {
                eprintln!(
                    "LEG {} {}{} cost {:.1} gap {:.1} run {}",
                    shapes.id(turn[w[0]]).map(|id| id.as_str().to_string()).unwrap_or_default(),
                    kinds(w[0]),
                    kinds(w[1]),
                    legs.cost[w[0] * turn.len() + w[1]],
                    legs.gap[w[0] * turn.len() + w[1]],
                    legs.run[w[0] * turn.len() + w[1]].is_some()
                );
            }
        }
        let mut told: Vec<Ends> = vec![[None; 2]; turn.len()];
        for pair in best.windows(2) {
            if let Some([out, into]) = legs.run[pair[0] * turn.len() + pair[1]] {
                if legs.fill[pair[0]] {
                    told[pair[0]][1] = Some(out);
                }
                if legs.fill[pair[1]] {
                    told[pair[1]][0] = Some(into);
                }
            }
        }
        if off("SO_ENDS") {
            told.clear();
        }
        ends.extend(told.into_iter().enumerate().filter(|(_, ends)| *ends != [None; 2]).map(|(place, ends)| (turn[place], ends)));
        sewn.extend(best.into_iter().map(|place| turn[place]));
    }
    Ok((sewn, ends))
}

/// What a thread shorter than a loose one costs where it shows: it is cut by hand too, and several of them in place of a
/// loose one, to and fro between 2 lines of letters, look worse than that one.
fn short() -> f64 {
    std::env::var("SO_SHORT").ok().and_then(|v| v.parse().ok()).unwrap_or(15.0)
}

/// What a jump `length` long costs, `seen` of it showing.
fn jump(length: f64, seen: f64) -> f64 {
    if length <= ON {
        length
    } else if seen >= LOOSE {
        HAND + JUMP + length
    } else if seen > ON {
        short() + JUMP + length
    } else {
        JUMP + length
    }
}

/// Which turn covers each cell of the design last, counted from 1; 0 where none does.
struct Cover {
    min: (f64, f64),
    columns: usize,
    rows: usize,
    last: Vec<u32>,
    /// The least of `last` over a cell and the 8 round it: a run may lie there before that turn sews.
    inside: Vec<u32>,
    /// The colour of each turn's thread, counted from 0.
    colours: Vec<Option<Lab>>,
}

impl Cover {
    fn of(turns: &[Vec<usize>], shapes: &mut Shapes, facts: &[Facts], meter: &mut Meter) -> Result<Cover, Exhausted> {
        let boxes: Vec<Envelope> = turns.iter().flatten().filter_map(|&index| facts.get(index)?.reach).collect();
        let low = |of: fn(&Envelope) -> f64| boxes.iter().map(of).fold(f64::INFINITY, f64::min) - 2.0 * CELL;
        let high = |of: fn(&Envelope) -> f64| boxes.iter().map(of).fold(f64::NEG_INFINITY, f64::max) + 2.0 * CELL;
        let min = (low(|b| b.min_x), low(|b| b.min_y));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let cells = |length: f64| if length.is_finite() { (length / CELL).ceil().clamp(0.0, 20_000.0) as usize } else { 0 };
        let (columns, rows) = (cells(high(|b| b.max_x) - min.0), cells(high(|b| b.max_y) - min.1));
        meter.charge(u64::try_from(columns * rows).unwrap_or(u64::MAX).saturating_mul(10))?;
        let colour = |turn: &Vec<usize>| turn.first().and_then(|&index| facts.get(index)?.first()).map(Lab::from_rgb);
        let colours = turns.iter().map(colour).collect();
        let mut cover = Cover { min, columns, rows, last: vec![0; columns * rows], inside: vec![0; columns * rows], colours };
        for (at, turn) in turns.iter().enumerate() {
            for &index in turn {
                shapes.find(index);
                let dense = shapes.kind(index) == Some(Kind::Area) || shapes.satin(index);
                if let (true, Some((_, parts))) = (dense, shapes.paint(index)) {
                    let parts = parts.to_vec();
                    cover.paint(&parts, u32::try_from(at + 1).unwrap_or(u32::MAX), meter)?;
                }
            }
        }
        for row in 1..rows.saturating_sub(1) {
            for column in 1..columns.saturating_sub(1) {
                let around = (row - 1..=row + 1).flat_map(|r| (column - 1..=column + 1).map(move |c| (r, c)));
                cover.inside[row * columns + column] = around.map(|(r, c)| cover.last[r * columns + c]).min().unwrap_or(0);
            }
        }
        Ok(cover)
    }

    /// Marks the cells whose centres lie in `parts`.
    fn paint(&mut self, parts: &[Polygon], turn: u32, meter: &mut Meter) -> Result<(), Exhausted> {
        for part in parts {
            let edges: Vec<(Point, Point)> =
                part.rings().flat_map(|ring| ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)).collect::<Vec<_>>()).collect();
            let mut crossed: Vec<Vec<f64>> = vec![Vec::new(); self.rows];
            for (a, b) in edges {
                let (low, high) = if a.y() <= b.y() { (a, b) } else { (b, a) };
                let first = self.row_from(low.y());
                for (row, crossed) in crossed.iter_mut().enumerate().skip(first) {
                    let y = self.centre(0, row).1;
                    if y >= high.y() {
                        break;
                    }
                    meter.charge(1)?;
                    crossed.push(low.x() + (y - low.y()) / (high.y() - low.y()) * (high.x() - low.x()));
                }
            }
            for (row, mut crossed) in crossed.into_iter().enumerate() {
                crossed.sort_by(f64::total_cmp);
                for pair in crossed.chunks_exact(2) {
                    for column in self.column_from(pair[0])..self.column_from(pair[1]) {
                        self.last[row * self.columns + column] = turn;
                    }
                }
            }
        }
        Ok(())
    }

    #[allow(clippy::cast_precision_loss)]
    fn centre(&self, column: usize, row: usize) -> (f64, f64) {
        (self.min.0 + (column as f64 + 0.5) * CELL, self.min.1 + (row as f64 + 0.5) * CELL)
    }

    /// The first row whose centre is at `y` or below it.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    fn row_from(&self, y: f64) -> usize {
        ((y - self.min.1) / CELL - 0.5).ceil().clamp(0.0, self.rows as f64) as usize
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    fn column_from(&self, x: f64) -> usize {
        ((x - self.min.0) / CELL - 0.5).ceil().clamp(0.0, self.columns as f64) as usize
    }

    /// How much the straight way from `a` to `b`, a thread of `turn`, stands out from what it lies on, in mm: each mm
    /// of it that no later turn covers by how far its colour is from the thread there, from [`LEAST`] to 1.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    fn stands(&self, a: Point, b: Point, turn: u32) -> f64 {
        let length = a.distance(b);
        let steps = (length / (CELL / 2.0)).ceil().max(1.0) as usize;
        let colour = |turn: u32| *self.colours.get((turn as usize).checked_sub(1)?)?;
        let own = colour(turn);
        let mut out = 0.0;
        for k in 0..steps {
            let at = a.lerp(b, (k as f64 + 0.5) / steps as f64);
            let (column, row) = (((at.x() - self.min.0) / CELL) as usize, ((at.y() - self.min.1) / CELL) as usize);
            let on = self.last.get(row.min(self.rows - 1) * self.columns + column.min(self.columns - 1)).copied().unwrap_or(0);
            if on <= turn {
                let far = if on == turn { Some(0.0) } else { own.zip(colour(on)).map(|(own, on)| ciede2000(own, on)) };
                out += LEAST + (1.0 - LEAST) * (far.unwrap_or(FAR / 2.0) / FAR).min(1.0);
            }
        }
        length * out / steps as f64
    }

    /// How much of the straight way from `a` to `b` no turn after `turn` covers.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]
    fn seen(&self, a: Point, b: Point, turn: u32) -> f64 {
        let length = a.distance(b);
        let steps = (length / (CELL / 2.0)).ceil().max(1.0) as usize;
        let seen = (0..steps).filter(|&k| {
            let at = a.lerp(b, (k as f64 + 0.5) / steps as f64);
            let (column, row) = (((at.x() - self.min.0) / CELL) as usize, ((at.y() - self.min.1) / CELL) as usize);
            self.last.get(row.min(self.rows - 1) * self.columns + column.min(self.columns - 1)).copied().unwrap_or(0) <= turn
        });
        length * seen.count() as f64 / steps as f64
    }
}

/// The points a shape can start at and those it can end at.
struct Doors {
    into: Vec<Point>,
    out: Vec<Point>,
    /// Whether it is a fill, which starts and ends where it is told.
    fill: bool,
}

/// `ring` with points no further apart than [`STEP`].
pub(in crate::auto::neighbours) fn sampled(ring: &[Point], closed: bool, points: &mut Vec<Point>) {
    let count = if closed { ring.len() } else { ring.len().saturating_sub(1) };
    for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)).take(count) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = (a.distance(b) / STEP).ceil().max(1.0) as u32;
        points.extend((0..steps).map(|k| a.lerp(b, f64::from(k) / f64::from(steps))));
    }
}

/// The points `index` starts and ends at when nothing tells it, and the one point where its drawing says so.
fn doors(shapes: &mut Shapes, index: usize, meter: &mut Meter) -> Result<Doors, Exhausted> {
    let mut doors = found(shapes, index, meter)?;
    if let Some(hints) = shapes.elements.get(index).map(|element| &element.hints) {
        doors.into = hints.start.map_or(doors.into, |start| vec![start]);
        doors.out = hints.end.map_or(doors.out, |end| vec![end]);
        doors.fill &= hints.start.is_none() && hints.end.is_none();
    }
    Ok(doors)
}

fn found(shapes: &mut Shapes, index: usize, meter: &mut Meter) -> Result<Doors, Exhausted> {
    let mut into = Vec::new();
    if shapes.kind(index) == Some(Kind::Area) {
        for ring in shapes.paint(index).into_iter().flat_map(|(_, parts)| parts.iter().flat_map(Polygon::rings)) {
            sampled(ring, true, &mut into);
        }
        meter.charge(into.len() as u64)?;
        return Ok(Doors { out: into.clone(), into, fill: true });
    }
    if shapes.satin(index)
        && let Some([one, other]) = shapes.rails(index, meter)?
        && let (Some(&a), Some(&b), Some(&c), Some(&d)) = (one.first(), other.first(), one.last(), other.last())
    {
        if a.distance(c) < 0.05 && b.distance(d) < 0.05 {
            sampled(&one, false, &mut into);
            sampled(&other, false, &mut into);
        } else {
            into = vec![a, b, c, d];
        }
        return Ok(Doors { out: into.clone(), into, fill: false });
    }
    let (mut first, mut last) = (None, None);
    if let Some(Shape::Stroke { path, .. }) = shapes.elements.get(index).map(|element| &element.shape) {
        first = path.subpaths.first().map(|sub| sub.start);
        last = path.subpaths.last().map(|sub| if sub.closed { sub.start } else { sub.segments.last().map_or(sub.start, |segment| segment.end()) });
    }
    Ok(Doors { into: first.into_iter().collect(), out: last.into_iter().collect(), fill: false })
}

/// The nearest 2 points of `out` and `into`.
pub(in crate::auto::neighbours) fn nearest(out: &[Point], into: &[Point], meter: &mut Meter) -> Result<Option<(f64, [Point; 2])>, Exhausted> {
    let (Some(&a), Some(_)) = (out.first(), into.first()) else { return Ok(None) };
    let close = |from: Point, to: &[Point]| to.iter().copied().map(|p| (square(from, p), p)).min_by(|a, b| a.0.total_cmp(&b.0));
    // A near pair first, found by going from one to the other, then only the points that can beat it.
    let mut best = (f64::INFINITY, [a, a]);
    let mut from = a;
    for _ in 0..3 {
        let Some((_, to)) = close(from, into) else { break };
        let Some((d, back)) = close(to, out) else { break };
        meter.charge((into.len() + out.len()) as u64 / 8)?;
        if d < best.0 {
            best = (d, [back, to]);
        }
        from = back;
    }
    let around = Envelope::of(into);
    for &p in out {
        let x = (around.min_x - p.x()).max(p.x() - around.max_x).max(0.0);
        let y = (around.min_y - p.y()).max(p.y() - around.max_y).max(0.0);
        if x * x + y * y >= best.0 {
            continue;
        }
        meter.charge(into.len() as u64 / 8 + 1)?;
        if let Some((d, to)) = close(p, into)
            && d < best.0
        {
            best = (d, [p, to]);
        }
    }
    Ok(Some((best.0.sqrt(), best.1)))
}

fn square(a: Point, b: Point) -> f64 {
    let (x, y) = (a.x() - b.x(), a.y() - b.y());
    x * x + y * y
}

/// What each element of a turn costs after each other one.
struct Legs {
    cost: Vec<f64>,
    gap: Vec<f64>,
    /// Where the run between them starts and ends, where that is the best way.
    run: Vec<Option<[Point; 2]>>,
    fill: Vec<bool>,
    /// Whether a thread longer than one sewn on shows between them.
    shown: Vec<bool>,
}

impl Legs {
    fn of(_: &Order<'_>, shapes: &mut Shapes, turn: &[usize], at: usize, cover: &Cover, meter: &mut Meter) -> Result<Legs, Exhausted> {
        let n = turn.len();
        let after = u32::try_from(at + 1).unwrap_or(u32::MAX);
        let mut all = Vec::with_capacity(n);
        for &index in turn {
            all.push(doors(shapes, index, meter)?);
        }
        let mut legs = Legs { cost: vec![HAND * 10.0; n * n], gap: vec![0.0; n * n], run: vec![None; n * n], shown: vec![false; n * n], fill: all.iter().map(|d| d.fill).collect() };
        let stands = std::env::var_os("SO_STANDS").is_some();
        for i in 0..n {
            for j in 0..n {
                let both = all[i].fill && all[j].fill;
                if i == j || (both && j < i) {
                    continue;
                }
                let Some((length, [p, q])) = nearest(&all[i].out, &all[j].into, meter)? else { continue };
                let seen = if length <= ON { 0.0 } else { cover.seen(p, q, after) };
                let mut cost = jump(length, seen);
                legs.shown[i * n + j] = seen > ON;
                if both {
                    legs.shown[j * n + i] = seen > ON;
                }
                if cost > HAND && stands {
                    cost = HAND + JUMP + cover.stands(p, q, after);
                }
                (legs.cost[i * n + j], legs.gap[i * n + j]) = (cost, length);
                if both {
                    (legs.cost[j * n + i], legs.gap[j * n + i]) = (cost, length);
                }
            }
        }
        // The cells beside each shape that a run may lie in, each with the nearest point of its edge.
        if off("SO_RUNS") {
            return Ok(legs);
        }
        let own = u32::from(std::env::var_os("SO_OWN").is_some());
        let after = after - own;
        let beside: Vec<[Vec<(usize, u32, Point)>; 2]> = all.iter().map(|d| [cover.beside(&d.out, after), cover.beside(&d.into, after)]).collect();
        for i in 0..n {
            let ways = cover.ways(&beside[i][0], after, meter)?;
            for j in 0..n {
                if i == j {
                    continue;
                }
                let found = beside[j][1].iter().filter_map(|&(cell, stub, q)| ways.get(&cell).map(|(far, p)| (far + stub, p, q)));
                let Some((far, p, q)) = found.min_by_key(|&(far, ..)| far) else { continue };
                let length = f64::from(far) * CELL / 10.0;
                let cost = RUN[0] + RUN[1] * length;
                if length <= crate::moves::longest(p.distance(q)) && cost < legs.cost[i * n + j] {
                    legs.cost[i * n + j] = cost;
                    legs.run[i * n + j] = Some([p, q]);
                    legs.shown[i * n + j] = false;
                }
            }
        }
        Ok(legs)
    }
}

/// What a run reaches from a shape: for each cell the length of the way there, in tenths of a cell, and the point
/// it leaves the shape at.
struct Ways {
    far: Vec<u32>,
    from: Vec<u32>,
    points: Vec<Point>,
}

impl Ways {
    fn get(&self, cell: &usize) -> Option<(u32, Point)> {
        let far = *self.far.get(*cell)?;
        (far != u32::MAX).then(|| (far, self.points[self.from[*cell] as usize]))
    }
}

impl Cover {
    /// The cells within [`STUB`] of `points` that a run may lie in before the turns after `turn` sew, each once, with
    /// how far the nearest of the points is, in tenths of a cell, and that point.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn beside(&self, points: &[Point], turn: u32) -> Vec<(usize, u32, Point)> {
        let mut found: std::collections::BTreeMap<usize, (u32, Point)> = std::collections::BTreeMap::new();
        for &p in points {
            for row in self.row_from(p.y() - STUB)..self.row_from(p.y() + STUB) {
                for column in self.column_from(p.x() - STUB)..self.column_from(p.x() + STUB) {
                    let cell = row * self.columns + column;
                    let (x, y) = self.centre(column, row);
                    let far = ((x - p.x()) * (x - p.x()) + (y - p.y()) * (y - p.y())).sqrt();
                    if far > STUB || self.inside[cell] <= turn {
                        continue;
                    }
                    let far = (far / CELL * 10.0).round() as u32;
                    let best = found.entry(cell).or_insert((far, p));
                    if far < best.0 {
                        *best = (far, p);
                    }
                }
            }
        }
        found.into_iter().map(|(cell, (far, p))| (cell, far, p)).collect()
    }

    /// The shortest ways from the cells `starts` over the cells a run may lie in.
    fn ways(&self, starts: &[(usize, u32, Point)], turn: u32, meter: &mut Meter) -> Result<Ways, Exhausted> {
        let size = self.last.len();
        let mut ways = Ways { far: vec![u32::MAX; size], from: vec![0; size], points: starts.iter().map(|&(_, _, p)| p).collect() };
        // Cells by how far they are, modulo more than a step or a start's own distance.
        const BUCKETS: usize = 32;
        let mut buckets: Vec<VecDeque<(u32, usize)>> = vec![VecDeque::new(); BUCKETS];
        let mut waiting = 0_usize;
        for (at, &(cell, far, _)) in starts.iter().enumerate() {
            (ways.far[cell], ways.from[cell]) = (far, at as u32);
            buckets[far as usize % BUCKETS].push_back((far, cell));
            waiting += 1;
        }
        let steps: [(isize, u32); 8] = {
            let c = self.columns.cast_signed();
            [(1, 10), (-1, 10), (c, 10), (-c, 10), (c + 1, 14), (c - 1, 14), (-c + 1, 14), (-c - 1, 14)]
        };
        let mut now = 0_u32;
        while waiting > 0 {
            while let Some((far, cell)) = buckets[now as usize % BUCKETS].pop_front() {
                waiting -= 1;
                if ways.far[cell] != far {
                    continue;
                }
                meter.charge(1)?;
                for (step, long) in steps {
                    // A cell at the border is never inside, so no step wraps to another row.
                    let Some(next) = cell.checked_add_signed(step) else { continue };
                    if self.inside.get(next).is_none_or(|&inside| inside <= turn) || ways.far[next] <= far + long {
                        continue;
                    }
                    (ways.far[next], ways.from[next]) = (far + long, ways.from[cell]);
                    buckets[(far + long) as usize % BUCKETS].push_back((far + long, next));
                    waiting += 1;
                }
            }
            now += 1;
        }
        Ok(ways)
    }
}

/// The search for the cheapest order of a turn, its elements by their places in it.
struct Search {
    n: usize,
    cost: Vec<f64>,
    from: Vec<f64>,
    to: Vec<f64>,
    /// Whether one must sew before the other.
    first: Vec<bool>,
}

impl Search {
    fn leg(&self, a: Option<usize>, b: Option<usize>) -> f64 {
        match (a, b) {
            (Some(a), Some(b)) => self.cost[a * self.n + b],
            (None, Some(b)) => self.from[b],
            (Some(a), None) => self.to[a],
            (None, None) => 0.0,
        }
    }

    fn total(&self, order: &[usize]) -> f64 {
        order.windows(2).map(|pair| self.cost[pair[0] * self.n + pair[1]]).sum::<f64>()
            + self.leg(None, order.first().copied())
            + self.leg(order.last().copied(), None)
    }

    fn must(&self, a: usize, b: usize) -> bool {
        self.first[a * self.n + b]
    }

    fn best(&self, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
        let given: Vec<usize> = (0..self.n).collect();
        let mut best = given.clone();
        self.improve(&mut best, meter)?;
        let mut cheapest = self.total(&best);
        let seeds = self.n.min(8);
        for seed in 0..seeds {
            let Some(mut order) = self.greedy(seed * self.n / seeds, meter)? else { continue };
            self.improve(&mut order, meter)?;
            let total = self.total(&order);
            if total < cheapest - 1e-6 {
                (best, cheapest) = (order, total);
            }
        }
        let mut rng = SplitMix64::new(self.n as u64);
        let kicks = std::env::var("SO_KICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(KICKS);
        for _ in 0..if self.n < 5 { 0 } else { kicks } {
            let mut cut = [0, 0, 0].map(|_| 1 + usize::try_from(rng.next_u64() % (self.n as u64 - 1)).unwrap_or(0));
            cut.sort_unstable();
            let [a, b, c] = cut;
            // The 2 stretches a..b and b..c swapped.
            if a == b || b == c || best[a..b].iter().any(|&x| best[b..c].iter().any(|&y| self.must(x, y))) {
                continue;
            }
            let mut order = [&best[..a], &best[b..c], &best[a..b], &best[c..]].concat();
            self.improve(&mut order, meter)?;
            let total = self.total(&order);
            if total < cheapest - 1e-6 {
                (best, cheapest) = (order, total);
            }
        }
        Ok(if cheapest < self.total(&given) - 1e-6 { best } else { given })
    }

    /// The cheapest next, from `start`; `None` when something must sew before it.
    fn greedy(&self, start: usize, meter: &mut Meter) -> Result<Option<Vec<usize>>, Exhausted> {
        let mut waits: Vec<usize> = (0..self.n).map(|b| (0..self.n).filter(|&a| self.must(a, b)).count()).collect();
        if waits[start] > 0 {
            return Ok(None);
        }
        let (mut order, mut placed) = (Vec::with_capacity(self.n), vec![false; self.n]);
        let mut next = Some(start);
        while let Some(at) = next {
            order.push(at);
            placed[at] = true;
            for b in (0..self.n).filter(|&b| self.must(at, b)) {
                waits[b] -= 1;
            }
            meter.charge(self.n as u64)?;
            next = (0..self.n)
                .filter(|&b| !placed[b] && waits[b] == 0)
                .min_by(|&a, &b| self.leg(Some(at), Some(a)).total_cmp(&self.leg(Some(at), Some(b))));
        }
        Ok((order.len() == self.n).then_some(order))
    }

    /// `order` improved until no move of up to 3 of its elements and no stretch turned round makes it cheaper.
    fn improve(&self, order: &mut Vec<usize>, meter: &mut Meter) -> Result<(), Exhausted> {
        while self.moved(order, meter)? || self.turned(order, meter)? {}
        Ok(())
    }

    /// Moves the first stretch of up to 3 elements that is cheaper elsewhere, either way round.
    fn moved(&self, order: &mut Vec<usize>, meter: &mut Meter) -> Result<bool, Exhausted> {
        let at = |order: &[usize], place: usize| order.get(place).copied();
        for long in 1..=3_usize.min(self.n - 1) {
            for i in 0..=self.n - long {
                let stretch: Vec<usize> = order[i..i + long].to_vec();
                let turned: Vec<usize> = stretch.iter().rev().copied().collect();
                let inner = |s: &[usize]| s.windows(2).map(|pair| self.leg(Some(pair[0]), Some(pair[1]))).sum::<f64>();
                let turns = long > 1 && !(0..long).any(|a| (a + 1..long).any(|b| self.must(stretch[a], stretch[b])));
                let (left, right) = (i.checked_sub(1).and_then(|l| at(order, l)), at(order, i + long));
                let gone = self.leg(left, Some(stretch[0])) + inner(&stretch) + self.leg(stretch.last().copied(), right) - self.leg(left, right);
                meter.charge(self.n as u64)?;
                // Later, past one element after another, then earlier.
                for later in [true, false] {
                    let mut j = if later { i + long } else { i };
                    loop {
                        let past = if later { at(order, j) } else { j.checked_sub(1).and_then(|p| at(order, p)) };
                        let Some(past) = past else { break };
                        if stretch.iter().any(|&s| if later { self.must(s, past) } else { self.must(past, s) }) {
                            break;
                        }
                        j = if later { j + 1 } else { j - 1 };
                        let (before, after) = (j.checked_sub(1).and_then(|p| at(order, p)), at(order, j));
                        let open = self.leg(before, after);
                        for way in [&stretch, &turned].into_iter().take(1 + usize::from(turns)) {
                            let new = self.leg(before, way.first().copied()) + inner(way) + self.leg(way.last().copied(), after) - open;
                            if new < gone - 1e-6 {
                                let way = way.clone();
                                order.drain(i..i + long);
                                let to = if later { j - long } else { j };
                                order.splice(to..to, way);
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    /// Turns the first stretch round that is cheaper so.
    fn turned(&self, order: &mut [usize], meter: &mut Meter) -> Result<bool, Exhausted> {
        for i in 0..self.n {
            let left = i.checked_sub(1).map(|l| order[l]);
            let (mut on, mut back) = (0.0, 0.0);
            for j in i + 1..self.n {
                meter.charge(1)?;
                if order[i..j].iter().any(|&a| self.must(a, order[j])) {
                    break;
                }
                on += self.leg(Some(order[j - 1]), Some(order[j]));
                back += self.leg(Some(order[j]), Some(order[j - 1]));
                let right = order.get(j + 1).copied();
                let was = self.leg(left, Some(order[i])) + on + self.leg(Some(order[j]), right);
                let new = self.leg(left, Some(order[j])) + back + self.leg(Some(order[i]), right);
                if new < was - 1e-6 {
                    order[i..=j].reverse();
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
