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
//! with no start or end set on it, may sew from either end, and with either rail first. Rings are left as
//! they are, and so are the columns of a run of underlays first. Columns sewn one after the other are
//! weighed as a run ([`Run`]), over every way of every column ([`planned`]): the join from the needle before
//! the run, the joins between its columns, and the join from its last column to the nearest place the
//! element after it may start, in every way that one may be sewn. A column that starts near the needle
//! starts near it every way, so its join is measured to its rails; one that starts where it is drawn to,
//! from its start. Fewer joins longer than the jump length come first, then less length; of ways as cheap,
//! the way its settings sew it. Each column of the run plans the rest of the run again from where the
//! needle really is, which the ways read from the rails only approach.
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
use crate::generate::{approach, jump_of, stitch_type_of};
use crate::generators::Approach;
use crate::generators::satin::{self, SatinParams, Turn};
use crate::normalize::near::{length, nearest_to_point};
use crate::normalize::satin::Satin;

/// What an open column's ends are weighed against.
#[derive(Clone, Debug, Default)]
pub(super) struct Around {
    /// Where the needle is before the column.
    pub(super) needle: Option<Point>,
    /// What the next element offers to start at, in every way it may be sewn: any of them.
    pub(super) next: Vec<Approach>,
    /// A glyph's lines across its frame, at these places along its x: the pen point's, which the column's
    /// start is weighed against when no needle is before it, and the advance's, which its end is weighed
    /// against when no element comes after it.
    pub(super) lines: [Option<f64>; 2],
}

/// An open satin column whose ends the order may choose: its settings, as written and as read, and its rails.
struct Open {
    set: ParamSet,
    params: SatinParams,
    satin: Satin,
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
        let Ok(read) = SatinParams::from_set_as(&element.params, stitch_type) else { return Ok(None) };
        let Some(satin) = satin::rails(path, *width, *join, &mut Vec::new(), meter)? else { return Ok(None) };
        let ring = |rail: &[Point]| matches!((rail.first(), rail.last()), (Some(a), Some(b)) if length(*a, *b) < RING);
        if satin.rails.iter().any(|rail| ring(rail)) {
            return Ok(None);
        }
        Ok(Some(Open { set: element.params.clone(), params: read.params, satin }))
    }

    /// Whether the column starts near the needle, where there is one: then it starts there every way.
    const fn near_the_needle(&self) -> bool {
        self.params.start_at_nearest_point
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
        let ways = ends.iter().map(|&[start, end]| Way { start, end }).collect();
        let near = open.near_the_needle();
        Ok(Some(Column { open, ways, near, rails: rails.to_vec(), jump: jump_of(element, settings) }))
    }

    /// The settings that sew the column the way at `way` of [`Turn::ALL`]: empty as its settings sew it.
    fn changes(&self, way: usize, meter: &mut Meter) -> Result<Vec<(&'static str, String)>, Exhausted> {
        let turn = Turn::ALL.get(way).copied().unwrap_or_default();
        satin::turned(&self.open.set, &self.open.satin, &self.open.params, turn, meter)
    }

    /// The cost of coming to this column, sewn `way`, from `from`, or from the frame's line at `line` when there
    /// is nothing before it. A column that starts near the needle is entered on its line, the same every way.
    /// It then runs under itself to its start; weighing that run as a join was measured and made the texts and
    /// the sun worse, so it isn't weighed.
    fn entered(&self, way: &Way, from: Option<Point>, line: Option<f64>, meter: &mut Meter) -> Result<Cost, Exhausted> {
        let Some(from) = from else { return Ok((0, line.map_or(0.0, |x| (way.start.x() - x).abs()))) };
        let d = if self.near {
            let rails: Vec<&[Point]> = self.rails.iter().map(Vec::as_slice).collect();
            nearest_to_point(&rails, from, meter)?.map_or(f64::INFINITY, |(_, d)| d)
        } else {
            meter.charge(1)?;
            length(from, way.start)
        };
        Ok((usize::from(d > self.jump), d))
    }
}

/// The way each column of `run`, a run of open columns sewn one after the other, is sewn, by its place in
/// [`Turn::ALL`]: the ways whose joins are cheapest over the whole run, from the needle or the frame's line
/// before it, between its columns, and to what comes after it or the frame's line, as `around` says. Fewer
/// jump threads come first, then less length, and of ways as cheap, the way the settings sew it. Measuring
/// the joins costs `meter`.
pub(super) fn planned(run: &[Column], around: &Around, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
    // For each column, the cheapest cost of the run up to it sewn each way, and the way of the column before.
    let mut costs: Vec<Vec<(Cost, usize)>> = Vec::with_capacity(run.len());
    let mut before: Option<&Column> = None;
    for column in run {
        let mut row = Vec::with_capacity(column.ways.len());
        for way in &column.ways {
            let best = match (before, costs.last()) {
                (Some(before), Some(held)) => {
                    let mut best = ((usize::MAX, f64::INFINITY), 0);
                    for (w, (end, (cost, _))) in before.ways.iter().map(|way| way.end).zip(held).enumerate() {
                        let join = column.entered(way, Some(end), None, meter)?;
                        let total = (cost.0.saturating_add(join.0), cost.1 + join.1);
                        if less(total, best.0) {
                            best = (total, w);
                        }
                    }
                    best
                }
                _ => (column.entered(way, around.needle, around.lines[0], meter)?, 0),
            };
            row.push(best);
        }
        costs.push(row);
        before = Some(column);
    }
    // The join after the last column.
    let mut best = ((usize::MAX, f64::INFINITY), 0);
    if let (Some(last), Some(held)) = (run.last(), costs.last()) {
        for (w, (end, (cost, _))) in last.ways.iter().map(|way| way.end).zip(held).enumerate() {
            let after = match (nearest(end, &around.next, meter)?, around.lines[1]) {
                (Some(d), _) => (usize::from(d > last.jump), d),
                (None, Some(x)) => (0, (end.x() - x).abs()),
                (None, None) => (0, 0.0),
            };
            let total = (cost.0.saturating_add(after.0), cost.1 + after.1);
            if less(total, best.0) {
                best = (total, w);
            }
        }
    }
    // Back from the last column's way to the first's.
    let mut way = best.1;
    let mut chosen = vec![0; run.len()];
    for (slot, row) in chosen.iter_mut().zip(&costs).rev() {
        *slot = way;
        way = row.get(way).map_or(0, |(_, before)| *before);
    }
    Ok(chosen)
}

/// A run of open columns sewn one after the other, from the step at `first`, and what is weighed after it.
pub(super) struct Run {
    first: usize,
    columns: Vec<Column>,
    next: Vec<Approach>,
    lines: [Option<f64>; 2],
}

impl Run {
    /// The run of `columns` from the step at `first`, weighed to the `next` element's offers, and in a glyph
    /// against its frame's `lines`.
    pub(super) const fn new(first: usize, columns: Vec<Column>, next: Vec<Approach>, lines: [Option<f64>; 2]) -> Run {
        Run { first, columns, next, lines }
    }

    /// Whether the step at `at` is one of the run's.
    pub(super) fn holds(&self, at: usize) -> bool {
        at.checked_sub(self.first).is_some_and(|k| k < self.columns.len())
    }

    /// The settings that sew the column of the step at `at`, the run planned again from it, with the `needle`
    /// where it is: the rest of the run sewn the cheapest way ([`planned`]). Empty when it sews as its settings
    /// say, and when the step isn't the run's. Planning costs `meter`.
    pub(super) fn way(&self, at: usize, needle: Option<Point>, meter: &mut Meter) -> Result<Vec<(&'static str, String)>, Exhausted> {
        let Some(rest) = at.checked_sub(self.first).and_then(|k| self.columns.get(k..)) else { return Ok(Vec::new()) };
        let around = Around { needle, next: self.next.clone(), lines: self.lines };
        let way = planned(rest, &around, meter)?.first().copied().unwrap_or(0);
        match rest.first() {
            Some(column) => column.changes(way, meter),
            None => Ok(Vec::new()),
        }
    }
}

/// How far `p` lies from the nearest place of `offers`, `None` with no offer. A point inside an area lies 0
/// from it. Measuring costs `meter`.
fn nearest(p: Point, offers: &[Approach], meter: &mut Meter) -> Result<Option<f64>, Exhausted> {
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
/// what it offers as it is ([`approach`], within `budget`'s work for one element). A column that starts near
/// the needle offers its rails every way. Reading the ways costs `meter`.
pub(super) fn offers(
    next: &Element,
    may: bool,
    settings: &DesignSettings,
    budget: &stitchcraft_core::Budget,
    meter: &mut Meter,
) -> Result<Vec<Approach>, Exhausted> {
    let open = if may { Open::of(next, settings, meter)?.filter(|open| !open.near_the_needle()) } else { None };
    if let Some(open) = open
        && let Some((_, ends)) = satin::ends(&open.satin, &open.params, meter)?
    {
        return Ok(ends.iter().map(|&[start, _]| Approach::Point(start)).collect());
    }
    Ok(approach(next, settings, budget).into_iter().collect())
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
