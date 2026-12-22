//! The order of automatic digitizing chooses where an open column that digitizing made starts and ends
//! (M13.83, `REQ-AUTO-223`, `docs/src/design/image-to-embroidery.md` › A column's ends).
//!
//! **Why.** A column sews from its drawn start to its drawn end, and digitizing draws a column the way its
//! shape's outline runs, not the way the order goes. A short join between 2 letters became a jump thread
//! where the next letter's column started at its far end, and the rays of a sun moved 24.5 mm from each
//! ray's outer end to the next ray's middle. A column sewn from its other end lays the same needle points,
//! its underlay and its ties turned with it ([`satin::Turn`], `REQ-SAT-034`), so the order may choose.
//!
//! **The choice.** Each open satin column that digitizing made, sewn whole by the satin column method and
//! with no start or end set on it, may sew from either end. A column made from a centre line may also sew
//! with either rail first: its pairs lie square across its line, so its other rail first sews its mirror
//! image. A column drawn as rails may have pairs skewed to its line, as a letter's diagonal cut flat by the
//! cap line has, and its other rail first would lean its stitches the other way (M13.83, the 6 mm M of
//! TS-13B leaned 37.8°). Rings are left as they are, and so are the columns of a run of underlays first.
//! Columns sewn one after the other are weighed as a run ([`Run`]): the join from the needle before the run,
//! the joins between its columns, and the join from its last column to the nearest place the element after
//! it may start, in every way that one may be sewn. A column that starts near the needle starts near it
//! every way, so its join is measured to its rails; one that starts where it is drawn to, from its start.
//! It then runs under itself to its start, and is sewn only the ways that run no farther than the way its
//! settings sew it ([`Column::entered`]). Fewer joins longer than the jump length come first, then less
//! length; of ways as cheap, the way its settings sew it. The cost of the rest of the run after each column,
//! each way, is weighed once ([`after`]), and each column is chosen from where the needle really is, which
//! the ways read from the rails only approach.
//!
//! **A glyph.** A glyph is generated alone in its frame and sews the same wherever it stands
//! (`REQ-FONT-047`), so its first column has no needle before it and its last no element after it. Those
//! weigh a line across the frame in place of the missing join, by its length alone: the pen point's line
//! before the glyph, the advance's after it.
//!
//! **Cost.** Every way is read from the column's rails ([`satin::ends`]), and only the chosen one is
//! generated. Reading and weighing the ways has the work budget once for the whole design, as the runs under
//! later shapes have theirs (`moves`). When it runs out, the column it ran out at and every column after it
//! sew the way their settings say, and `SC-I0929` names that column.

use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::{ParamSet, StitchType};

use crate::design::{DesignSettings, Element, Shape};
use crate::generate::{jump_of, stitch_type_of};
use crate::generators::Approach;
use crate::generators::satin::{self, SatinParams, Turn};
use crate::normalize::near::{length, nearest_to_point, to_side};
use crate::normalize::satin::Satin;

/// What the last column of a run is weighed against.
#[derive(Clone, Debug, Default)]
struct After {
    /// What the next element offers to start at, in every way it may be sewn: any of them.
    next: Vec<Approach>,
    /// A glyph's lines across its frame, at these places along its x: the pen point's, which the column's
    /// start is weighed against when no needle is before it, and the advance's, which its end is weighed
    /// against when no element comes after it.
    lines: [Option<f64>; 2],
}

/// An open satin column whose ends the order may choose: its settings, as written and as read, and its rails.
struct Open {
    set: ParamSet,
    params: SatinParams,
    satin: Satin,
    /// Whether its rails are made from a centre line, square across it: then its other rail first sews its
    /// mirror image, and the order may swap them.
    centred: bool,
}

impl Open {
    /// `element` as an open satin column sewn by the satin column method, with no start or end set on it;
    /// `None` for any other element, or one whose settings or rails can't be read. Reading its rails costs
    /// `meter`.
    fn of(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Result<Option<Open>, Exhausted> {
        let Some(stitch_type) = stitch_type_of(element, settings) else { return Ok(None) };
        let Shape::Stroke { path, width, join, .. } = &element.shape else { return Ok(None) };
        if stitch_type != StitchType::SatinColumn || element.hints.start.is_some() || element.hints.end.is_some() {
            return Ok(None);
        }
        // A closed subpath is a ring's, as drawn or as the line its rails are made from: known without reading
        // the rails, which for a ring made from a centre line costs as much as sewing it.
        if path.subpaths.iter().any(|subpath| subpath.closed) {
            return Ok(None);
        }
        let Ok(read) = SatinParams::from_set_as(&element.params, stitch_type) else { return Ok(None) };
        let Some((satin, centred)) = satin::drawn_or_made(path, *width, *join, &mut Vec::new(), meter)? else { return Ok(None) };
        let ring = |rail: &[Point]| matches!((rail.first(), rail.last()), (Some(a), Some(b)) if length(*a, *b) < RING);
        if satin.rails.iter().any(|rail| ring(rail)) {
            return Ok(None);
        }
        Ok(Some(Open { set: element.params.clone(), params: read.params, satin, centred }))
    }

    /// Whether the column starts near the needle, where there is one: then it starts there every way.
    const fn near_the_needle(&self) -> bool {
        self.params.start_at_nearest_point
    }

    /// How many of [`Turn::ALL`]'s ways it may be sewn: the first 2, from either end, or all 4 when its rails
    /// may be swapped too.
    fn ways(&self) -> usize {
        if self.centred { Turn::ALL.len() } else { 2 }
    }
}

/// Rails whose ends are closer than this, in millimetres, are a ring: a hundredth of a CSS pixel.
const RING: f64 = 0.01 * stitchcraft_core::units::MM_PER_SVG_PX;

/// A join's cost: how many jump threads it leaves, and its length.
type Cost = (usize, f64);

/// Whether `a` costs less than `b`: fewer jump threads, then less length.
fn less(a: Cost, b: Cost) -> bool {
    a.0 < b.0 || (a.0 == b.0 && a.1 < b.1)
}

/// Where an open column starts and ends sewn one way, of [`Turn::ALL`].
struct Way {
    start: Point,
    end: Point,
    /// Whether it starts at the rails' ends.
    from_end: bool,
}

/// An open column of a run, in every way it may be sewn.
pub(super) struct Column {
    open: Open,
    ways: Vec<Way>,
    /// Whether it starts near the needle, on the line under it, and then runs under itself to its start.
    near: bool,
    /// Its rails as sewn, which a column that starts near the needle is entered on.
    rails: Vec<Vec<Point>>,
    /// Its jump length.
    jump: f64,
}

impl Column {
    /// `element` as an open column in a design with `settings`, every way read: `None` for another element,
    /// or when its ways can't be read. Reading them costs `meter`.
    pub(super) fn of(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Result<Option<Column>, Exhausted> {
        let Some(open) = Open::of(element, settings, meter)? else { return Ok(None) };
        let Some((rails, ends)) = satin::ends(&open.satin, &open.params, meter)? else { return Ok(None) };
        let drawn = open.params.sewn_from_end;
        let ways =
            ends.iter().zip(Turn::ALL).take(open.ways()).map(|(&[start, end], turn)| Way { start, end, from_end: turn.reversed != drawn }).collect();
        let near = open.near_the_needle();
        Ok(Some(Column { open, ways, near, rails: rails.to_vec(), jump: jump_of(element, settings) }))
    }

    /// The settings that sew the column the way at `way` of [`Turn::ALL`]: empty as its settings sew it.
    fn changes(&self, way: usize, meter: &mut Meter) -> Result<Vec<(&'static str, String)>, Exhausted> {
        let turn = Turn::ALL.get(way).copied().unwrap_or_default();
        satin::turned(&self.open.set, &self.open.satin, &self.open.params, turn, meter)
    }

    /// The cost of coming to this column each way, from `from`, or from the frame's line at `line` when there
    /// is nothing before it; `None` for a way it isn't sewn from there. A column that starts near the needle is
    /// entered on its line, the same every way, and then runs under itself to its start. It is sewn only the
    /// ways whose run is no longer than the run of the way its settings sew it: a column sewn from its far
    /// end ran under its whole length and back through where it was entered (M13.83, the web's hub). Weighing
    /// that run as a join was measured and made the texts and the sun worse. Measuring costs `meter`.
    fn entered(&self, from: Option<Point>, line: Option<f64>, meter: &mut Meter) -> Result<Vec<Option<Cost>>, Exhausted> {
        let Some(from) = from else {
            return Ok(self.ways.iter().map(|way| Some((0, line.map_or(0.0, |x| (way.start.x() - x).abs())))).collect());
        };
        if !self.near {
            meter.charge(u64::try_from(self.ways.len()).unwrap_or(u64::MAX))?;
            return Ok(self.ways.iter().map(|way| Some(self.join(length(from, way.start)))).collect());
        }
        let (d, share) = entry(&self.rails, from, meter)?;
        // How far it runs under itself, as a share of its rail: to its start, or to its end.
        let run = |from_end: bool| if from_end { 1.0 - share } else { share };
        let drawn = run(self.open.params.sewn_from_end);
        Ok(self.ways.iter().map(|way| (run(way.from_end) <= drawn).then(|| self.join(d))).collect())
    }

    /// A join `d` long to the column: a jump thread when it is longer than its jump length.
    fn join(&self, d: f64) -> Cost {
        (usize::from(d > self.jump), d)
    }
}

/// How far `p` lies from the nearest of `rails`, and where along it the nearest point lies, as a share of
/// its length from its start: infinitely far without a rail. A unit of `meter`'s work per side.
fn entry(rails: &[Vec<Point>], p: Point, meter: &mut Meter) -> Result<(f64, f64), Exhausted> {
    // The distance, the length along the rail to the nearest point, and the rail's length.
    let mut best = (f64::INFINITY, 0.0, 0.0);
    for rail in rails {
        let total: f64 = rail.windows(2).map(|w| length(w[0], w[1])).sum();
        let mut gone = 0.0;
        for side in rail.windows(2) {
            let [a, b] = [side[0], side[1]];
            meter.charge(1)?;
            let (d, side_length) = (to_side(p, a, b), length(a, b));
            if d < best.0 {
                let dot = (p.x() - a.x()) * (b.x() - a.x()) + (p.y() - a.y()) * (b.y() - a.y());
                let t = (dot / (side_length * side_length).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
                best = (d, gone + t * side_length, total);
            }
            gone += side_length;
        }
    }
    Ok((best.0, best.1 / best.2.max(f64::MIN_POSITIVE)))
}

/// Adds the costs `a` and `b`.
fn plus(a: Cost, b: Cost) -> Cost {
    (a.0.saturating_add(b.0), a.1 + b.1)
}

/// The cheapest of `ways`, the costs of coming to a column each way and of the rest after it, by its place:
/// the first of those as cheap, so the way its settings sew it on a tie. `None` when no way may be sewn.
fn cheapest(ways: impl Iterator<Item = (Option<Cost>, Cost)>) -> Option<(usize, Cost)> {
    let mut best: Option<(usize, Cost)> = None;
    for (w, (come, rest)) in ways.enumerate() {
        let Some(come) = come else { continue };
        let total = plus(come, rest);
        if best.is_none_or(|(_, held)| less(total, held)) {
            best = Some((w, total));
        }
    }
    best
}

/// For each column of `run`, a run of open columns sewn one after the other, and each way it may be sewn, the
/// cheapest cost of the joins after it: between the columns after it, and to what comes after the run or the
/// frame's line, as `around` says. Measuring the joins costs `meter`.
fn after(run: &[Column], around: &After, meter: &mut Meter) -> Result<Vec<Vec<Cost>>, Exhausted> {
    let mut costs: Vec<Vec<Cost>> = Vec::with_capacity(run.len());
    let mut later: Option<&Column> = None;
    for column in run.iter().rev() {
        let mut row = Vec::with_capacity(column.ways.len());
        for way in &column.ways {
            let cost = match (later, costs.last()) {
                (Some(next), Some(rest)) => {
                    let come = next.entered(Some(way.end), None, meter)?;
                    cheapest(come.into_iter().zip(rest.iter().copied())).map_or((usize::MAX, f64::INFINITY), |(_, cost)| cost)
                }
                _ => match (nearest(way.end, &around.next, meter)?, around.lines[1]) {
                    (Some(d), _) => column.join(d),
                    (None, Some(x)) => (0, (way.end.x() - x).abs()),
                    (None, None) => (0, 0.0),
                },
            };
            row.push(cost);
        }
        costs.push(row);
        later = Some(column);
    }
    costs.reverse();
    Ok(costs)
}

/// The way of `column` to sew it in, coming from `from` or the frame's line `line`, with `rest` the cost of
/// what comes after it each way: the cheapest, the way its settings sew it on a tie and where none may be.
fn chosen(column: &Column, from: Option<Point>, line: Option<f64>, rest: &[Cost], meter: &mut Meter) -> Result<usize, Exhausted> {
    let come = column.entered(from, line, meter)?;
    Ok(cheapest(come.into_iter().zip(rest.iter().copied())).map_or(0, |(way, _)| way))
}

/// A run of open columns sewn one after the other, from the step at `first`, and the cost of the joins after
/// each of its columns each way, weighed once ([`after`]).
pub(super) struct Run {
    first: usize,
    columns: Vec<Column>,
    after: Vec<Vec<Cost>>,
    lines: [Option<f64>; 2],
}

impl Run {
    /// The run of `columns` from the step at `first`, weighed to the `next` element's offers, and in a glyph
    /// against its frame's `lines`. Weighing it costs `meter`.
    pub(super) fn new(first: usize, columns: Vec<Column>, next: Vec<Approach>, lines: [Option<f64>; 2], meter: &mut Meter) -> Result<Run, Exhausted> {
        let after = after(&columns, &After { next, lines }, meter)?;
        Ok(Run { first, columns, after, lines })
    }

    /// Whether the step at `at` is one of the run's.
    pub(super) fn holds(&self, at: usize) -> bool {
        at.checked_sub(self.first).is_some_and(|k| k < self.columns.len())
    }

    /// The settings that sew the column of the step at `at`, with the `needle` where it is: the way that is
    /// cheapest from there with the rest of the run sewn the cheapest way, which is weighed once, since only
    /// the join to this column depends on where the needle really is. Empty when it sews as its settings say,
    /// and when the step isn't the run's. Weighing costs `meter`.
    pub(super) fn way(&self, at: usize, needle: Option<Point>, meter: &mut Meter) -> Result<Vec<(&'static str, String)>, Exhausted> {
        match self.chosen(at, needle, meter)? {
            Some((column, way)) => column.changes(way, meter),
            None => Ok(Vec::new()),
        }
    }

    /// The column of the step at `at` and the way it is sewn, by its place in [`Turn::ALL`], as [`Run::way`]
    /// chooses it; `None` when the step isn't the run's.
    fn chosen(&self, at: usize, needle: Option<Point>, meter: &mut Meter) -> Result<Option<(&Column, usize)>, Exhausted> {
        let Some(k) = at.checked_sub(self.first) else { return Ok(None) };
        let (Some(column), Some(rest)) = (self.columns.get(k), self.after.get(k)) else { return Ok(None) };
        Ok(Some((column, chosen(column, needle, self.lines[0], rest, meter)?)))
    }
}

/// How far `p` lies from the nearest place of `offers`, `None` with no offer. A point inside an area lies 0
/// from it. Measuring costs `meter`.
pub(super) fn nearest(p: Point, offers: &[Approach], meter: &mut Meter) -> Result<Option<f64>, Exhausted> {
    let mut least: Option<f64> = None;
    for offer in offers {
        let distance = match offer {
            Approach::Point(q) => {
                meter.charge(1)?;
                length(p, *q)
            }
            Approach::Shape(lines) => {
                let lines: Vec<&[Point]> = lines.iter().map(Vec::as_slice).collect();
                nearest_to_point(&lines, p, meter)?.map_or(f64::INFINITY, |(_, d)| d)
            }
            Approach::Area(parts) => {
                let rings: Vec<&[Point]> = parts.iter().flat_map(|part| part.rings()).collect();
                meter.charge(rings.iter().map(|ring| u64::try_from(ring.len()).unwrap_or(u64::MAX)).fold(0, u64::saturating_add))?;
                if parts.iter().any(|part| part.covers(p)) { 0.0 } else { nearest_to_point(&rings, p, meter)?.map_or(f64::INFINITY, |(_, d)| d) }
            }
        };
        least = Some(least.map_or(distance, |held| held.min(distance)));
    }
    Ok(least)
}

/// What `next`, the element sewn after a column, offers to start at, in a design with `settings`: when its own
/// ends may be chosen (`may`) and it starts where it is drawn to, the start of each way it may be sewn; else
/// what it offers `as_it_is` ([`crate::generate::approach`]). A column that starts near the needle offers its rails every way.
/// Reading the ways costs `meter`.
pub(super) fn offers(
    next: &Element,
    may: bool,
    settings: &DesignSettings,
    as_it_is: impl FnOnce() -> Option<Approach>,
    meter: &mut Meter,
) -> Result<Vec<Approach>, Exhausted> {
    let open = if may { Open::of(next, settings, meter)?.filter(|open| !open.near_the_needle()) } else { None };
    if let Some(open) = open
        && let Some((_, ends)) = satin::ends(&open.satin, &open.params, meter)?
    {
        return Ok(ends.iter().take(open.ways()).map(|&[start, _]| Approach::Point(start)).collect());
    }
    Ok(as_it_is().into_iter().collect())
}

/// `SC-I0929`: the work budget for choosing columns' ends ran out at the column `id`, which sews, with every
/// column after it, the way its settings say.
pub(super) fn left(id: &ElementId, max_work: u64) -> Diagnostic {
    let message = format!(
        "Choosing where each satin column starts used the work budget of {max_work} units at `{id}`, so it and the columns after it start where their settings say."
    );
    Diagnostic::new(Code::AutoEndsLeft, message).with_element(id.clone())
}

#[cfg(test)]
mod tests;
