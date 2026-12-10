//! The sewing order chooses where an open column that automatic digitizing made starts and ends (M13.83,
//! `REQ-AUTO-221`, `docs/src/design/image-to-embroidery.md` › A column's ends).
//!
//! **Why.** A column sews from its drawn start to its drawn end, and digitizing draws a column the way its
//! shape's outline runs, not the way the order goes. A short join between 2 letters became a jump thread
//! where the next letter's column started at its far end, and the rays of a sun moved 24.5 mm from each
//! ray's outer end to the next ray's middle. A column sews the same from either end, its underlay and its
//! ties turned with it ([`satin::Turn`]), so the order may choose.
//!
//! **The choice.** Each open satin column that digitizing made, sewn whole and with no start or end set on
//! it, may sew as drawn or from its other end, and with either rail first. Rings are left as they are, and
//! so are the columns of a run of underlays first. Columns sewn one after the other are weighed as a run
//! ([`Run`]), over every way of every column ([`planned`]): the join from the needle before the run, the
//! joins between its columns, and the join from its last column to the nearest place the element after it
//! may start, in every way that one may be sewn. A column that starts near the needle starts near it every
//! way, so its join is measured to its rails; one that starts where it is drawn to, from its start. Fewer
//! joins longer than the jump length come first, then less length; of ways as cheap, the drawn way. Each
//! column of the run plans the rest of the run again from where the needle really is, which the ways read
//! from the rails only approach.
//!
//! **A glyph.** A glyph is generated alone in its frame and sews the same wherever it stands
//! (`REQ-FONT-047`), so its first column has no needle before it and its last no element after it. Those
//! weigh a line across the frame in place of the missing join, by its length alone: the pen point's line
//! before the glyph, the advance's after it.
//!
//! **Cost.** Every way is read from the column's rails ([`satin::ends`]), and only the chosen one is
//! generated. A column whose rails can't be read, within the work its generation has, sews as drawn: its
//! generation says what went wrong.

use stitchcraft_core::{Budget, Meter, Point};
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
    /// `None` for any other element, or one whose settings or rails can't be read within `budget`'s work.
    fn of(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Option<Open> {
        let stitch_type = stitch_type_of(element, settings)?;
        let Shape::Stroke { path, width, join, .. } = &element.shape else { return None };
        if stitch_type != StitchType::SatinColumn || element.hints.start.is_some() || element.hints.end.is_some() {
            return None;
        }
        let params = SatinParams::from_set_as(&element.params, stitch_type).ok()?.params;
        let satin = satin::rails(path, *width, *join, &mut Vec::new(), meter).ok()??;
        let ring = |rail: &[Point]| matches!((rail.first(), rail.last()), (Some(a), Some(b)) if length(*a, *b) < RING);
        if satin.rails.iter().any(|rail| ring(rail)) {
            return None;
        }
        Some(Open { set: element.params.clone(), params, satin })
    }

    /// The settings that sew the column as `turn` says, and its start and end then: `None` when they can't be
    /// read.
    fn turned(&self, turn: Turn, meter: &mut Meter) -> Option<(Vec<(&'static str, String)>, [Point; 2])> {
        let changes = satin::turned(&self.set, &self.satin, &self.params, turn, meter).ok()?;
        let mut set = self.set.clone();
        for (key, value) in &changes {
            set.set(*key, value.as_str());
        }
        let params = SatinParams::from_set_as(&set, StitchType::SatinColumn).ok()?.params;
        let ends = satin::ends(&self.satin, &params, meter).ok()??;
        Some((changes, ends))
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

/// One way to sew an open column: the settings that sew it so, and where it then starts and ends.
struct Way {
    changes: Vec<(&'static str, String)>,
    start: Point,
    end: Point,
}

/// An open column of a run, in every way it may be sewn.
pub(super) struct Column {
    ways: Vec<Way>,
    /// Whether it starts near the needle, on the line under it, and then runs under itself to its start.
    near: bool,
    /// Its rails as drawn, which a column that starts near the needle is entered on.
    rails: Vec<Vec<Point>>,
    /// Its jump length.
    jump: f64,
}

impl Column {
    /// `element` as an open column in a design with `settings`, every way read within `budget`'s work: `None`
    /// for another element, or when a way can't be read.
    pub(super) fn of(element: &Element, settings: &DesignSettings, budget: &Budget) -> Option<Column> {
        let meter = &mut budget.meter();
        let open = Open::of(element, settings, meter)?;
        let mut ways = Vec::new();
        for turn in Turn::ALL {
            let (changes, [start, end]) = open.turned(turn, meter)?;
            ways.push(Way { changes, start, end });
        }
        let rails = satin::sewn_rails(&open.satin, &open.params, meter).ok()?.to_vec();
        Some(Column { ways, near: open.near_the_needle(), rails, jump: jump_of(element, settings) })
    }

    /// The cost of coming to this column, sewn `way`, from `from`, or from the frame's line at `line` when there
    /// is nothing before it. A column that starts near the needle is entered on its line, the same every way.
    /// It then runs under itself to its start; weighing that run as a join was measured and made the texts and
    /// the sun worse, so it isn't weighed.
    fn into(&self, way: &Way, from: Option<Point>, line: Option<f64>, meter: &mut Meter) -> Option<Cost> {
        let Some(from) = from else { return Some((0, line.map_or(0.0, |x| (way.start.x() - x).abs()))) };
        if !self.near {
            let d = length(from, way.start);
            return Some((usize::from(d > self.jump), d));
        }
        let rails: Vec<&[Point]> = self.rails.iter().map(Vec::as_slice).collect();
        let (_, d) = nearest_to_point(&rails, from, meter).ok()??;
        Some((usize::from(d > self.jump), d))
    }
}


/// The settings that sew each column of `run`, a run of open columns sewn one after the other, in the ways
/// whose joins are cheapest over the whole run: from the needle or the frame's line before it, between its
/// columns, and to what comes after it or the frame's line, as `around` says. Fewer jump threads come first,
/// then less length, and of ways as cheap, the drawn way. Each column's settings are empty when it sews as
/// drawn; `None` when a join can't be measured within `budget`'s work.
pub(super) fn planned(run: &[Column], around: &Around, budget: &Budget) -> Option<Vec<Vec<(&'static str, String)>>> {
    let meter = &mut budget.meter();
    // For each column, the cheapest cost of the run up to it sewn each way, and the way of the column before.
    let mut costs: Vec<Vec<(Cost, usize)>> = Vec::with_capacity(run.len());
    for (k, column) in run.iter().enumerate() {
        let mut row = Vec::with_capacity(column.ways.len());
        for way in &column.ways {
            let best = match k.checked_sub(1).and_then(|before| Some((run.get(before)?, costs.get(before)?))) {
                None => (column.into(way, around.needle, around.lines[0], meter)?, 0),
                Some((before, held)) => {
                    let mut best: Option<(Cost, usize)> = None;
                    for (w, (cost, _)) in held.iter().enumerate() {
                        let end = before.ways.get(w)?.end;
                        let join = column.into(way, Some(end), None, meter)?;
                        let total = (cost.0 + join.0, cost.1 + join.1);
                        if best.is_none_or(|(held, _)| less(total, held)) {
                            best = Some((total, w));
                        }
                    }
                    best?
                }
            };
            row.push(best);
        }
        costs.push(row);
    }
    // The join after the last column.
    let last = run.last()?;
    let mut best: Option<(Cost, usize)> = None;
    for (w, (cost, _)) in costs.last()?.iter().enumerate() {
        let end = last.ways.get(w)?.end;
        let after = match (nearest(end, &around.next, meter)?, around.lines[1]) {
            (Some(d), _) => (usize::from(d > last.jump), d),
            (None, Some(x)) => (0, (end.x() - x).abs()),
            (None, None) => (0, 0.0),
        };
        let total = (cost.0 + after.0, cost.1 + after.1);
        if best.is_none_or(|(held, _)| less(total, held)) {
            best = Some((total, w));
        }
    }
    // Back from the last column's way to the first's.
    let mut way = best?.1;
    let mut chosen = vec![Vec::new(); run.len()];
    for k in (0..run.len()).rev() {
        let (column, row) = (run.get(k)?, costs.get(k)?);
        *chosen.get_mut(k)? = column.ways.get(way)?.changes.clone();
        way = row.get(way)?.1;
    }
    Some(chosen)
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
        at >= self.first && at - self.first < self.columns.len()
    }

    /// The settings that sew the column of the step at `at`, the run planned again from it, with the `needle`
    /// where it is: the rest of the run sewn the cheapest way ([`planned`]). Empty when it sews as drawn;
    /// `None` when the step isn't the run's, or a join can't be measured within `budget`'s work.
    pub(super) fn way(&self, at: usize, needle: Option<Point>, budget: &Budget) -> Option<Vec<(&'static str, String)>> {
        let rest = self.columns.get(at.checked_sub(self.first)?..)?;
        let around = Around { needle, next: self.next.clone(), lines: self.lines };
        planned(rest, &around, budget)?.into_iter().next()
    }
}

/// How far `p` lies from the nearest place of `offers`, `None` with no offer; `None` in the outer option when
/// `meter`'s work runs out. A point inside an area lies 0 from it.
fn nearest(p: Point, offers: &[Approach], meter: &mut Meter) -> Option<Option<f64>> {
    let mut least: Option<f64> = None;
    for offer in offers {
        let distance = match offer {
            Approach::Point(q) => length(p, *q),
            Approach::Shape(lines) => {
                let lines: Vec<&[Point]> = lines.iter().map(Vec::as_slice).collect();
                nearest_to_point(&lines, p, meter).ok()?.map_or(f64::INFINITY, |(_, d)| d)
            }
            Approach::Area(parts) => {
                let rings: Vec<&[Point]> = parts.iter().flat_map(|part| part.rings()).collect();
                meter.charge(rings.iter().map(|ring| u64::try_from(ring.len()).unwrap_or(u64::MAX)).fold(0, u64::saturating_add)).ok()?;
                let inside = parts.iter().any(|part| part.covers(p));
                if inside { 0.0 } else { nearest_to_point(&rings, p, meter).ok()?.map_or(f64::INFINITY, |(_, d)| d) }
            }
        };
        least = Some(least.map_or(distance, |held| held.min(distance)));
    }
    Some(least)
}

/// What `next`, the element sewn after a column, offers to start at, in a design with `settings` within
/// `budget`'s work: when its own ends may be chosen (`may`) and it starts where it is drawn to, the start of
/// each way it may be sewn; else what it offers as it is ([`approach`]). A column that starts near the
/// needle offers its rails every way.
pub(super) fn offers(next: &Element, may: bool, settings: &DesignSettings, budget: &Budget) -> Vec<Approach> {
    let meter = &mut budget.meter();
    let open = Open::of(next, settings, meter).filter(|open| may && !open.near_the_needle());
    match open {
        Some(open) => Turn::ALL.iter().filter_map(|turn| open.turned(*turn, meter)).map(|(_, [start, _])| Approach::Point(start)).collect(),
        None => approach(next, settings, budget).into_iter().collect(),
    }
}

#[cfg(test)]
mod tests;
