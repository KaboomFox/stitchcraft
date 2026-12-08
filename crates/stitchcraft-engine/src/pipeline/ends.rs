//! EXPERIMENT (branch `x/column-ends`, never merged): the sewing order chooses where each open automatic
//! satin column starts and ends (roadmap M13.83).
//!
//! Today a column sews from its drawn start to its drawn end, starting on its first rail. Here each open
//! column that automatic digitizing made is generated in its variants, drawn or reversed and with either rail
//! first, and the variant whose joins to the piece before and the piece after are shortest is kept: fewest
//! joins longer than the design's collapse length first, then the least length. A variant is the same column
//! with other settings (`reverse_rails`, `swap_satin_rails`, and each setting given per end or per side
//! swapped), so its underlay and its ties follow it.
//!
//! The run-time switch `SC_X_ENDS` lists what may be chosen, separated by commas: `end` (drawn or reversed),
//! `rail` (which rail sews first), `ahead` (weigh the join to the next piece, as the order's next element
//! offers it), `pen` (a glyph's first and last columns weigh the glyph's pen point and its advance, where its
//! neighbours are unknown), `cross` (a glyph's columns weigh the real pieces before and after the glyph, which
//! a glyph that sews the same wherever it stands must not). Unset or without `end` and `rail`: as on `main`.

use stitchcraft_core::{Budget, Point};
use stitchcraft_params::{Family, ParamSet};
use stitchcraft_plan::MachineProfile;

use crate::design::{DesignSettings, Element, Frame, Shape};
use crate::generate::{Generation, approach, generate_with, stitch_type_of};
use crate::generators::satin::{self, SatinParams};
use crate::generators::{Approach, Neighbours};
use crate::normalize::region::Polygon;

/// What may be chosen.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Choices {
    end: bool,
    rail: bool,
    pub(super) ahead: bool,
    pub(super) pen: bool,
    pub(super) cross: bool,
    /// How much shorter, in millimetres, a variant's joins must be to beat the drawn one with as many jumps
    /// (`margin=0.5`): 0 takes any shorter.
    margin: f64,
}

/// The choices `SC_X_ENDS` asks for: `None` when it asks for none.
pub(super) fn choices() -> Option<Choices> {
    let text = std::env::var("SC_X_ENDS").ok()?;
    let has = |word: &str| text.split(',').any(|t| t.trim() == word);
    let margin = text.split(',').find_map(|t| t.trim().strip_prefix("margin=")).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let choices = Choices { end: has("end"), rail: has("rail"), ahead: has("ahead"), pen: has("pen"), cross: has("cross"), margin };
    (choices.end || choices.rail).then_some(choices)
}

/// Settings given per side of a column, the first rail's then the second's: swapped with the rails.
const SIDES: &[&str] = &[
    "pull_compensation_mm",
    "pull_compensation_percent",
    "contour_underlay_inset_mm",
    "contour_underlay_inset_percent",
    "random_width_decrease_percent",
    "random_width_increase_percent",
];

/// Settings given per end of a column, its start's then its end's: swapped when it is reversed.
const ENDS: &[&str] = &["push_compensation_mm", "point_taper_mm"];

/// Settings in percent of the way from the first rail to the second: mirrored with the rails.
const ACROSS: &[&str] = &["running_stitch_position", "center_walk_underlay_position"];

/// Whether `element` is an open satin column whose ends may be chosen: no start or end set on it, and its
/// rails not rings.
pub(super) fn variable(element: &Element, settings: &DesignSettings, budget: &Budget) -> bool {
    if element.hints.start.is_some() || element.hints.end.is_some() {
        return false;
    }
    let Some(stitch_type) = stitch_type_of(element, settings) else { return false };
    if stitch_type.family() != Family::Satin {
        return false;
    }
    let Shape::Stroke { path, width, join, .. } = &element.shape else { return false };
    let Ok(Some(rails)) = satin::rails(path, *width, *join, &mut Vec::new(), &mut budget.meter()) else { return false };
    let closed = |rail: &[Point]| matches!((rail.first(), rail.last()), (Some(a), Some(b)) if a.distance(*b) < 0.01);
    !rails.rails.iter().any(|rail| closed(rail))
}

/// `element` and the variants `choices` allow, drawn first.
pub(super) fn variants(element: &Element, settings: &DesignSettings, budget: &Budget, choices: Choices) -> Vec<Element> {
    let mut all = vec![element.clone()];
    for (reverse, swap) in [(true, false), (false, true), (true, true)] {
        if (reverse && !choices.end) || (swap && !choices.rail) {
            continue;
        }
        all.extend(variant(element, settings, budget, reverse, swap));
    }
    all
}

/// `element` reversed when `reverse`, its rails swapped when `swap`.
fn variant(element: &Element, settings: &DesignSettings, budget: &Budget, reverse: bool, swap: bool) -> Option<Element> {
    let mut made = element.clone();
    if swap {
        let on = made.params.get("swap_satin_rails") == Some("true");
        made.params.set("swap_satin_rails", if on { "false" } else { "true" });
        for key in SIDES {
            swap_pair(&mut made.params, key);
        }
        for key in ACROSS {
            let mirrored = made.params.get(key).and_then(|v| v.trim().parse::<f64>().ok()).map(|v| 100.0 - v);
            if let Some(mirrored) = mirrored {
                made.params.set(*key, mirrored.to_string());
            }
        }
    }
    if reverse {
        let stitch_type = stitch_type_of(&made, settings)?;
        let params = SatinParams::from_set_as(&made.params, stitch_type).ok()?.params;
        let Shape::Stroke { path, width, join, .. } = &made.shape else { return None };
        let rails = satin::rails(path, *width, *join, &mut Vec::new(), &mut budget.meter()).ok()??;
        let [first, second] = satin::turned(&rails, &params, &mut budget.meter()).ok()?;
        let choice = match [!first, !second] {
            [true, true] => "both",
            [true, false] => "first",
            [false, true] => "second",
            [false, false] => "none",
        };
        made.params.set("reverse_rails", choice);
        for key in ENDS {
            swap_pair(&mut made.params, key);
        }
    }
    Some(made)
}

/// `params` with the 2 values of `key` swapped, when it has 2.
fn swap_pair(params: &mut ParamSet, key: &str) {
    let Some(value) = params.get(key) else { return };
    let parts: Vec<String> = value.split_whitespace().map(str::to_string).collect();
    if let [a, b] = parts.as_slice() {
        let swapped = format!("{b} {a}");
        params.set(key, swapped);
    }
}

/// What a variant's joins are weighed against.
#[derive(Clone, Debug, Default)]
pub(super) struct Joins {
    /// Where the needle is before the column.
    pub(super) before: Option<Point>,
    /// What the next piece offers to start at: any of them.
    pub(super) after: Vec<Approach>,
    /// A line the column's start is drawn towards, weighed by length alone.
    pub(super) soft_before: Option<[Point; 2]>,
    /// A line the column's end is drawn towards, weighed by length alone.
    pub(super) soft_after: Option<[Point; 2]>,
}

/// What `next` offers to start at, in each of its variants when its ends may be chosen.
pub(super) fn targets(next: &Element, settings: &DesignSettings, budget: &Budget, choices: Choices) -> Vec<Approach> {
    let all = if variable(next, settings, budget) { variants(next, settings, budget, choices) } else { vec![next.clone()] };
    all.iter().filter_map(|element| approach(element, settings, budget)).collect()
}

/// `element` generated in the variant whose joins are shortest, as [`generate_with`] generates each.
#[allow(clippy::too_many_arguments)] // An experiment.
pub(super) fn chosen(
    element: &Element,
    settings: &DesignSettings,
    profile: &MachineProfile,
    neighbours: &Neighbours,
    budget: &Budget,
    left: u32,
    choices: Choices,
    joins: &Joins,
) -> Result<Generation, Vec<stitchcraft_core::Diagnostic>> {
    let jump = settings.collapse_len.get();
    let mut best: Option<((usize, f64), Generation)> = None;
    for (k, variant) in variants(element, settings, budget, choices).iter().enumerate() {
        let mut meter = Budget { max_stitches: left, ..*budget }.meter();
        let generation = match generate_with(variant, settings, profile, neighbours, budget, &mut meter) {
            Ok(generation) => generation,
            Err(said) if k == 0 => return Err(said),
            Err(_) => continue,
        };
        let points = generation.generated.as_ref().map(|g| g.groups.iter().flatten().copied().collect::<Vec<Point>>()).unwrap_or_default();
        let (Some(first), Some(last)) = (points.first().copied(), points.last().copied()) else {
            if k == 0 {
                return Ok(generation);
            }
            continue;
        };
        let cost = weighed(first, last, joins, jump);
        // The drawn variant comes first, and another beats what is held by fewer jumps, or as many and shorter
        // by the margin.
        let margin = if k == 0 { 0.0 } else { choices.margin.max(1e-9) };
        let better = best.as_ref().is_none_or(|(held, _)| cost.0 < held.0 || (cost.0 == held.0 && cost.1 < held.1 - margin));
        if better {
            best = Some((cost, generation));
        }
    }
    match best {
        Some((_, generation)) => Ok(generation),
        None => generate_with(element, settings, profile, neighbours, budget, &mut Budget { max_stitches: left, ..*budget }.meter()),
    }
}

/// The joins of a column that starts at `first` and ends at `last`: how many are longer than `jump`, and
/// their length with the soft lines' distances.
fn weighed(first: Point, last: Point, joins: &Joins, jump: f64) -> (usize, f64) {
    let mut count = 0;
    let mut length = 0.0;
    if let Some(before) = joins.before {
        let d = before.distance(first);
        count += usize::from(d > jump);
        length += d;
    }
    let after = joins.after.iter().map(|a| distance(last, a)).fold(f64::INFINITY, f64::min);
    if after.is_finite() {
        count += usize::from(after > jump);
        length += after;
    }
    if let Some([a, b]) = joins.soft_before
        && joins.before.is_none()
    {
        length += to_segment(first, a, b);
    }
    if let Some([a, b]) = joins.soft_after
        && joins.after.is_empty()
    {
        length += to_segment(last, a, b);
    }
    (count, length)
}

/// How far `p` lies from what `approach` offers.
fn distance(p: Point, approach: &Approach) -> f64 {
    match approach {
        Approach::Point(q) => p.distance(*q),
        Approach::Shape(lines) => lines.iter().map(|line| to_line(p, line)).fold(f64::INFINITY, f64::min),
        Approach::Area(parts) => {
            if parts.iter().any(|part| inside(p, part)) {
                0.0
            } else {
                parts.iter().flat_map(|part| std::iter::once(&part.outline).chain(&part.holes)).map(|ring| to_line(p, ring)).fold(f64::INFINITY, f64::min)
            }
        }
    }
}

/// How far `p` lies from the polyline `line`.
fn to_line(p: Point, line: &[Point]) -> f64 {
    match line {
        [] => f64::INFINITY,
        [only] => p.distance(*only),
        _ => line.windows(2).map(|w| match w {
            [a, b] => to_segment(p, *a, *b),
            _ => f64::INFINITY,
        })
        .fold(f64::INFINITY, f64::min),
    }
}

/// How far `p` lies from the segment from `a` to `b`.
fn to_segment(p: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
    let length = dx * dx + dy * dy;
    if length <= 0.0 {
        return p.distance(a);
    }
    let t = (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / length).clamp(0.0, 1.0);
    let (x, y) = (a.x() + t * dx, a.y() + t * dy);
    ((p.x() - x).powi(2) + (p.y() - y).powi(2)).sqrt()
}

/// Whether `p` lies inside `part`, by the even-odd rule over its rings.
fn inside(p: Point, part: &Polygon) -> bool {
    let mut odd = false;
    for ring in std::iter::once(&part.outline).chain(&part.holes) {
        for w in ring.windows(2) {
            let [a, b] = w else { continue };
            if (a.y() > p.y()) != (b.y() > p.y()) {
                let x = a.x() + (p.y() - a.y()) * (b.x() - a.x()) / (b.y() - a.y());
                if p.x() < x {
                    odd = !odd;
                }
            }
        }
    }
    odd
}

/// The point `p` of the design in `frame`.
pub(super) fn local(frame: &Frame, p: Point) -> Point {
    let ([ax, ay], o) = (frame.along(), frame.origin());
    let (dx, dy) = (p.x() - o.x(), p.y() - o.y());
    Point::new(dx * ax + dy * ay, -dx * ay + dy * ax).unwrap_or(p)
}

/// `approach` with each point moved by `f`.
pub(super) fn mapped(approach: &Approach, f: &dyn Fn(Point) -> Point) -> Approach {
    let line = |line: &Vec<Point>| line.iter().map(|p| f(*p)).collect::<Vec<Point>>();
    match approach {
        Approach::Point(p) => Approach::Point(f(*p)),
        Approach::Shape(lines) => Approach::Shape(lines.iter().map(line).collect()),
        Approach::Area(parts) => {
            Approach::Area(parts.iter().map(|part| Polygon { outline: line(&part.outline), holes: part.holes.iter().map(line).collect() }).collect())
        }
    }
}

/// A glyph's pen line at `x` across its frame, a line its first or last column is drawn towards.
pub(super) fn pen_line(x: f64) -> Option<[Point; 2]> {
    Some([Point::new(x, -100.0).ok()?, Point::new(x, 100.0).ok()?])
}
