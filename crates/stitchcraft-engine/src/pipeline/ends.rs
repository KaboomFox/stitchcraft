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
//! so are the columns of a run of underlays first. Each way is weighed by its joins: the join from the needle
//! to where it starts, when it starts there whatever the needle (a column that starts near the needle starts
//! near it every way), and the join from where it ends to the nearest place the next element may start, in
//! every way that one may be sewn. Fewer joins longer than the jump length come first, then less length;
//! the drawn way is kept unless another is better. Without the join after, the choice of the end would
//! follow nothing, and every text measured sewed more jump threads.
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

/// The settings that sew `element`, an element automatic digitizing made, the way whose joins with what is
/// `around` it are shortest, when that isn't the way it is drawn: each a key and its value to set on it.
/// `None` when the drawn way is kept, or `element` isn't an open column, in a design with `settings`, within
/// `budget`'s work.
pub(super) fn chosen(element: &Element, settings: &DesignSettings, budget: &Budget, around: &Around) -> Option<Vec<(&'static str, String)>> {
    let meter = &mut budget.meter();
    let open = Open::of(element, settings, meter)?;
    let jump = jump_of(element, settings);
    let fixed = !open.near_the_needle() || around.needle.is_none();
    let mut best: Option<((usize, f64), Vec<(&'static str, String)>)> = None;
    for turn in Turn::ALL {
        let (changes, [start, end]) = open.turned(turn, meter)?;
        let mut cost = (0, 0.0);
        if fixed {
            match (around.needle, around.lines[0]) {
                (Some(needle), _) => add(&mut cost, length(needle, start), jump),
                (None, Some(x)) => cost.1 += (start.x() - x).abs(),
                (None, None) => {}
            }
        }
        match (nearest(end, &around.next, meter)?, around.lines[1]) {
            (Some(after), _) => add(&mut cost, after, jump),
            (None, Some(x)) => cost.1 += (end.x() - x).abs(),
            (None, None) => {}
        }
        if best.as_ref().is_none_or(|(held, _)| cost.0 < held.0 || (cost.0 == held.0 && cost.1 < held.1)) {
            best = Some((cost, changes));
        }
    }
    best.map(|(_, changes)| changes).filter(|changes| !changes.is_empty())
}

/// `cost` with a join `distance` long, counted as a jump thread when it is longer than `jump`.
fn add(cost: &mut (usize, f64), distance: f64, jump: f64) {
    cost.0 += usize::from(distance > jump);
    cost.1 += distance;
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
