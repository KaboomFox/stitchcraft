//! A patch's border: a satin border round a whole design (`REQ-PATCH-001`).
//!
//! **Why.** A patch is a design with an edge that doesn't fray. Drawing that edge by hand takes an outline a fixed way outside whatever the design
//! sews, which a person has no tool for, and which changes with every change to the design.
//!
//! **How.** The border goes by what the design *sews*: the elements digitizing made ([`crate::auto`]), so paper that a picture leaves bare isn't inside it.
//! Their areas and lines are joined into one area, and the border's middle runs round it, `gap_mm` and half the border's width outside. Bays narrower than
//! the border can turn in are closed first, and parts apart are joined by closing wider and wider bays, so that a patch is one piece. The border is
//! then a satin column as any other, sewn last. With `fabric`, it is an appliqué's border too (`applique.rs`).

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, ElementId, Exhausted, Meter, Mm, Point};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, StitchKind, StitchPlan, Thread};

use crate::applique;
use crate::auto;
use crate::design::{Cap, Design, Element, Hints, Join, Path, Segment, Shape, Subpath};
use crate::generators::satin::{SATIN_COLUMN, UNDERLAY_BY_WIDTH};
use crate::normalize::region::{self, Polygon, ops};
use crate::normalize::{simplify::simplify, stroke::flattened};

/// The id of the border.
const ID: &str = "patch-border";
/// The narrowest a line counts as, in millimetres: a thread.
const THREAD: f64 = 0.4;
/// The side of the squares that a finished design's ground is measured in, in millimetres: a thread's width.
const CELL: f64 = THREAD;
/// How far the border's middle line may lie from the exact outline, in millimetres.
const TOLERANCE: f64 = 0.05;

/// The bays of an outline are closed as far as this part of the design's longer side: a patch is cut out by hand along its edge, which follows the
/// design's form and not each of its letters. Chosen by eye on 6 designs, from half of it to twice as much.
const SMOOTH: f64 = 0.25;
/// The least radius the border turns in, in its widths: its inner edge then has room for the stitches.
const CORNER: f64 = 1.5;

/// The shape of a patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchShape {
    /// It follows the design's own outline.
    Outline,
    /// A circle.
    Circle,
    /// A rectangle with round corners.
    Rectangle,
}

/// The border of a patch.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    /// Its shape.
    pub shape: PatchShape,
    /// How wide it is.
    pub width: Mm,
    /// How far its inner edge lies outside the design.
    pub gap: Mm,
    /// Its thread; without one, the darkest that the design sews.
    pub thread: Option<Thread>,
    /// Whether the machine first sews where the patch's fabric goes and holds it, with a stop after each, as for an appliqué.
    pub fabric: bool,
    /// The least a circle or a rectangle is, across and down with its border, so that the patches of a list are of one size. A circle goes by the larger.
    pub least: Option<[Mm; 2]>,
}

impl Patch {
    /// How large what its border goes round counts as at the least, across and down in millimetres.
    fn inside(&self) -> [f64; 2] {
        let taken = 2.0 * (self.gap.get() + self.width.get());
        self.least.map_or([0.0; 2], |least| least.map(|side| (side.get() - taken).max(0.0)))
    }
}

impl PatchShape {
    /// The shapes by their names, as a person gives them.
    pub const NAMED: [(&str, PatchShape); 3] =
        [("outline", PatchShape::Outline), ("circle", PatchShape::Circle), ("rectangle", PatchShape::Rectangle)];
}

/// How wide a border is by default, in millimetres.
pub const WIDTH: f64 = 4.0;
/// The widths a border may have, in millimetres: a satin stitch longer than the most lies loose.
pub const WIDTHS: [f64; 2] = [1.5, 7.0];
/// How far outside the design a border starts by default, in millimetres: the cloth shows between them, so neither covers the other's edge.
pub const GAP: f64 = 1.5;
/// How far outside it may start, in millimetres.
pub const GAPS: [f64; 2] = [0.0, 50.0];

/// The border `patch` asks for round `elements`; none round nothing.
pub fn border(elements: &[Element], patch: &Patch, meter: &mut Meter) -> Result<Option<Element>, Exhausted> {
    let sewn = joined(elements, meter)?;
    round_all(&sewn, elements.iter().map(|element| &element.thread), patch, meter)
}

/// The border that `patch` asks for round the stitches of `plan`, a finished design, after the lines that place its fabric if it has one; none round
/// nothing.
///
/// A machine file has no shapes, so the border goes by the ground its stitches cover, in squares of 0.4 mm. That is coarser than a drawing's edge, by less
/// than a stitch, and an outline is smoothed far more.
pub fn round_stitches(plan: &StitchPlan, patch: &Patch, budget: &Budget) -> Result<Vec<Element>, Exhausted> {
    let meter = &mut budget.meter();
    let sewn = covered(plan, meter)?;
    let Some(border) = round_all(&sewn, plan.blocks.iter().map(|block| &block.thread), patch, meter)? else { return Ok(Vec::new()) };
    let lines = if patch.fabric { applique::fabric(&border, &[], meter)?.map(|fabric| fabric.lines) } else { None };
    Ok(lines.into_iter().flatten().chain([border]).collect())
}

/// The border that `patch` asks for round `sewn`, in its own thread or the darkest of `threads`.
fn round_all<'t>(
    sewn: &[Polygon],
    threads: impl Iterator<Item = &'t Thread>,
    patch: &Patch,
    meter: &mut Meter,
) -> Result<Option<Element>, Exhausted> {
    let away = patch.gap.get() + patch.width.get() / 2.0;
    let Some(ring) = (match patch.shape {
        PatchShape::Outline => outline(sewn, away, patch.width.get(), meter)?,
        PatchShape::Rectangle => rectangle(sewn, away, patch.width.get(), patch.inside(), meter)?,
        PatchShape::Circle => circle(sewn, away, patch.inside()),
    }) else {
        return Ok(None);
    };
    let darkest = || threads.min_by_key(|thread| light(thread.color)).cloned();
    let Some((thread, id)) = patch.thread.clone().or_else(darkest).zip(ElementId::new(ID).ok()) else { return Ok(None) };
    let mut params = ParamSet::new();
    params.set(SATIN_COLUMN, "true");
    params.set(UNDERLAY_BY_WIDTH, "true");
    Ok(Some(Element {
        id,
        name: None,
        shape: Shape::Stroke { path: Path { subpaths: vec![ring] }, width: patch.width, join: Join::Round, cap: Cap::Butt },
        thread,
        params,
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }))
}

/// How light `color` is.
pub fn light(color: Rgb) -> u32 {
    let [r, g, b] = [color.r, color.g, color.b].map(u32::from);
    299 * r + 587 * g + 114 * b
}

/// The ground that the stitches of `plan` cover, in squares, without its holes.
// A cell's place is a whole number well within an i64 and an f64: a design is no larger than 10 m.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn covered(plan: &StitchPlan, meter: &mut Meter) -> Result<Vec<Polygon>, Exhausted> {
    let mut rows: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    let mut from: Option<Point> = None;
    for stitch in plan.stitches() {
        if stitch.kind == StitchKind::Normal {
            let start = from.unwrap_or(stitch.at);
            let steps = stitch_steps(start.distance(stitch.at)).max(1);
            meter.charge(steps)?;
            for step in 0..=steps {
                let along = step as f64 / steps as f64;
                let at = |a: f64, b: f64| ((a + (b - a) * along) / CELL).round() as i64;
                rows.entry(at(start.y(), stitch.at.y())).or_default().insert(at(start.x(), stitch.at.x()));
            }
        }
        // A jump sews nothing, and the needle goes on from its end. A trim and a stop leave it where it is.
        from = Some(stitch.at);
    }
    let mut rings = Vec::new();
    for (row, cells) in &rows {
        let edge = |cell: i64, side: f64| (cell as f64 + side) * CELL;
        rings.extend(runs(cells).into_iter().filter_map(|[first, last]| {
            let (x0, y0, x1, y1) = (edge(first, -0.5), edge(*row, -0.5), edge(last, 0.5), edge(*row, 0.5));
            [(x0, y0), (x0, y1), (x1, y1), (x1, y0)].into_iter().map(|(x, y)| Point::new(x, y).ok()).collect::<Option<Vec<Point>>>()
        }));
    }
    Ok(whole(region::area(&rings, |w| w != 0, meter)?.parts.unwrap_or_default()))
}

/// The first and the last of each run of `cells` side by side.
fn runs(cells: &BTreeSet<i64>) -> Vec<[i64; 2]> {
    let mut runs: Vec<[i64; 2]> = Vec::new();
    for &cell in cells {
        match runs.last_mut() {
            Some([_, last]) if *last + 1 == cell => *last = cell,
            _ => runs.push([cell, cell]),
        }
    }
    runs
}

/// How many steps of a cell a stitch `length` millimetres long takes. A stitch is no longer than a design, 10 m.
// A length is finite and not below 0.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn stitch_steps(length: f64) -> u64 {
    (length / CELL).ceil() as u64
}

/// The area `elements` sew, without its holes.
fn joined(elements: &[Element], meter: &mut Meter) -> Result<Vec<Polygon>, Exhausted> {
    let mut rings: Vec<Vec<Point>> = Vec::new();
    for element in elements {
        match &element.shape {
            Shape::Fill { path, rule, .. } => {
                let parts = region::build_clipped(path, *rule, &element.clips, meter)?.region.parts;
                rings.extend(parts.into_iter().map(|part| part.outline));
            }
            Shape::Stroke { path, width, .. } => {
                for subpath in &path.subpaths {
                    let points = flattened(subpath, meter)?;
                    rings.extend(
                        points.windows(2).filter_map(|side| <[Point; 2]>::try_from(side).ok()).filter_map(|side| band(side, width.get().max(THREAD))),
                    );
                }
            }
        }
    }
    // Every ring runs the same way, so what several cover winds more often and never to 0.
    let parts = region::area(&rings, |w| w != 0, meter)?.parts.unwrap_or_default();
    Ok(whole(parts))
}

/// `parts` without their holes.
fn whole(parts: Vec<Polygon>) -> Vec<Polygon> {
    parts.into_iter().map(|part| Polygon { holes: Vec::new(), ..part }).collect()
}

/// The rectangle `wide` round the side from `a` to `b`, clockwise in y-up axes; none for a side without a length.
fn band([a, b]: [Point; 2], wide: f64) -> Option<Vec<Point>> {
    let length = a.distance(b);
    if length <= 0.0 {
        return None;
    }
    let (x, y) = ((b.x() - a.x()) / length * wide / 2.0, (b.y() - a.y()) / length * wide / 2.0);
    let at = |p: Point, dx: f64, dy: f64| Point::new(p.x() + dx, p.y() + dy).ok();
    [at(a, -x + y, -y - x), at(a, -x - y, -y + x), at(b, x - y, y + x), at(b, x + y, y - x)].into_iter().collect()
}

/// The middle line of a border that follows the outline of `sewn`, `away` outside it: with every bay it can't turn in closed, and the parts apart
/// joined by closing the bays between them.
fn outline(sewn: &[Polygon], away: f64, width: f64, meter: &mut Meter) -> Result<Option<Subpath>, Exhausted> {
    let Some(around) = box_of(sewn) else { return Ok(None) };
    let mut close = bays(sides(around), width);
    loop {
        let Ok(grown) = ops::buffered(sewn, away + close, meter)? else { return Ok(None) };
        let Ok(back) = ops::buffered(&whole(grown), -close, meter)? else { return Ok(None) };
        if back.len() < 2 {
            let Some(one) = back.first() else { return Ok(None) };
            return Ok(line(&simplify(&one.outline, TOLERANCE, meter)?));
        }
        close *= 2.0;
    }
}

/// How far the bays of the outline of a design with these `sides` are closed at first, for a border `width` wide.
fn bays([across, down]: [f64; 2], width: f64) -> f64 {
    (SMOOTH * across.max(down)).max(CORNER * width)
}

/// The least and the greatest corner of `sewn`.
fn box_of(sewn: &[Polygon]) -> Option<[f64; 4]> {
    let points = || sewn.iter().flat_map(|part| &part.outline);
    points().next()?;
    let least = |of: fn(Point) -> f64| points().map(|p| of(*p)).fold(f64::INFINITY, f64::min);
    let most = |of: fn(Point) -> f64| points().map(|p| of(*p)).fold(f64::NEG_INFINITY, f64::max);
    Some([least(Point::x), least(Point::y), most(Point::x), most(Point::y)])
}

/// How wide and how high a box is.
fn sides([x0, y0, x1, y1]: [f64; 4]) -> [f64; 2] {
    [x1 - x0, y1 - y0]
}

/// The span from `from` to `to`, made as long as `least` round its middle where it is shorter.
fn at_least([from, to]: [f64; 2], least: f64) -> [f64; 2] {
    let more = ((least - (to - from)) / 2.0).max(0.0);
    [from - more, to + more]
}

/// A rectangle `away` outside `sewn`, which counts as at least so large, its corners round enough for a border `width` wide to turn in.
fn rectangle(sewn: &[Polygon], away: f64, width: f64, [across, down]: [f64; 2], meter: &mut Meter) -> Result<Option<Subpath>, Exhausted> {
    let Some([x0, y0, x1, y1]) = box_of(sewn) else { return Ok(None) };
    let ([x0, x1], [y0, y1]) = (at_least([x0, x1], across), at_least([y0, y1], down));
    // The rectangle of the corners' middles, grown by their radius. A small design has less room between them.
    let radius = away.max(CORNER * width).min(away + (x1 - x0).min(y1 - y0) / 4.0);
    let by = radius - away;
    let (x0, y0, x1, y1) = (x0 + by, y0 + by, x1 - by, y1 - by);
    let corners = [(x0, y0), (x0, y1), (x1, y1), (x1, y0), (x0, y0)].map(|(x, y)| Point::new(x, y).ok());
    let Some(outline) = corners.into_iter().collect::<Option<Vec<Point>>>() else { return Ok(None) };
    let Ok(grown) = ops::buffered(&[Polygon { outline, holes: Vec::new() }], radius, meter)? else { return Ok(None) };
    Ok(grown.first().and_then(|part| line(&part.outline)))
}

/// The middle of the box of `sewn`, and how far the farthest of it lies from there.
fn round(sewn: &[Polygon]) -> Option<(Point, f64)> {
    let [x0, y0, x1, y1] = box_of(sewn)?;
    let middle = Point::new(f64::midpoint(x0, x1), f64::midpoint(y0, y1)).ok()?;
    Some((middle, sewn.iter().flat_map(|part| &part.outline).map(|p| p.distance(middle)).fold(0.0, f64::max)))
}

/// How many times as large `design` has to be drawn for it to fill a room `across` and `down` in millimetres with the border of `patch` round it. None
/// for a design of no size, and for a room that the border alone fills.
pub fn factor(design: &Design, patch: &Patch, [across, down]: [f64; 2], budget: &Budget) -> Result<Option<f64>, Exhausted> {
    let drawn = joined(&auto::without_paper(design, budget), &mut budget.meter())?;
    let taken = 2.0 * (patch.gap.get() + patch.width.get());
    let (across, down) = (across - taken, down - taken);
    let factor = match patch.shape {
        PatchShape::Circle => round(&drawn).map(|(_, reach)| across.min(down) / (2.0 * reach)),
        PatchShape::Outline | PatchShape::Rectangle => box_of(&drawn).map(|[x0, y0, x1, y1]| (across / (x1 - x0)).min(down / (y1 - y0))),
    };
    Ok(factor.filter(|factor| *factor > 0.0 && factor.is_finite()))
}

/// The circle round the middle of the box of `sewn`, `away` outside all of it. What it goes round counts as at least so large.
fn circle(sewn: &[Polygon], away: f64, [across, down]: [f64; 2]) -> Option<Subpath> {
    let (middle, reach) = round(sewn)?;
    let (x, y, r) = (middle.x(), middle.y(), reach.max(across.max(down) / 2.0) + away);
    // 4 cubic curves, whose handles are this part of the radius long, lie within 0.03 % of a circle.
    let h = r * 0.552_284_749_8;
    let at = |dx: f64, dy: f64| Point::new(x + dx, y + dy).ok();
    let quarter = |[a, b, c]: [(f64, f64); 3]| Some(Segment::Cubic(at(a.0, a.1)?, at(b.0, b.1)?, at(c.0, c.1)?));
    let quarters = [[(h, -r), (r, -h), (r, 0.0)], [(r, h), (h, r), (0.0, r)], [(-h, r), (-r, h), (-r, 0.0)], [(-r, -h), (-h, -r), (0.0, -r)]];
    Some(Subpath { start: at(0.0, -r)?, segments: quarters.into_iter().map(quarter).collect::<Option<_>>()?, closed: true })
}

/// A closed ring, its first point repeated at its end, as a closed line.
fn line(ring: &[Point]) -> Option<Subpath> {
    let (start, rest) = ring.split_first()?;
    let (_, rest) = rest.split_last()?;
    Some(Subpath { start: *start, segments: rest.iter().map(|point| Segment::Line(*point)).collect(), closed: true })
}

/// `elements` with the border `patch` asks for sewn last, and with the lines that place its fabric first; nothing where there is nothing to go round.
pub(crate) fn bordered(elements: &[Element], patch: &Patch, meter: &mut Meter) -> Result<Option<Vec<Element>>, Exhausted> {
    let Some(border) = border(elements, patch, meter)? else { return Ok(None) };
    let lines = if patch.fabric { applique::fabric(&border, &[], meter)?.map(|fabric| fabric.lines) } else { None };
    // A shape of the design may have the border's name.
    let mut taken = applique::taken(elements, meter);
    let border = applique::named(border, &mut taken, meter)?;
    let lines = lines.into_iter().flatten().map(|line| applique::named(line, &mut taken, meter)).collect::<Result<Vec<_>, _>>()?;
    Ok(Some(lines.into_iter().chain(elements.iter().cloned()).chain([border]).collect()))
}

#[cfg(test)]
mod tests;
