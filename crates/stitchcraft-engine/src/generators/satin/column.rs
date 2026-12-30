//! A satin column's rails, turned the way they are sewn and cut into sections
//! (`docs/src/design/algorithms/satin.md` › Orientation and › Correspondence).
//!
//! **Orientation.** The stitches go across from one rail to the other, and the column is sewn from the
//! rails' starts to their ends, so the rails must run the same way. `swap_satin_rails` first makes the
//! second rail the first, which sews first in each pair. `reverse_rails` then turns rails round: `first`,
//! `second` or `both`, or with `automatic`, the second when that brings the rails closer together, as
//! Ink/Stitch decides it. Points at every tenth of each rail's length, from its start to 90 %, are paired
//! with the second rail forwards and then backwards, and the second rail turns when the backward
//! distances add up to less.
//!
//! **Rings.** Of 2 rails that each end where they start, closed with `Z` or drawn back to the start, the
//! second is started at its node nearest the first's first node before the rails are turned, of the nodes
//! that no drawn rung crosses the line to: its line, and its nodes when they pair up (`DEV-SAT-009`). A ring
//! started past a rung would pair each of its parts between rungs with the other ring's next. Emilio 20
//! tricolore's E starts both rings of its bowl at a step, and the outer ring's node nearest the inner ring's
//! start lies past the rung across the step: started there, its stitches leaned up to 89°. Where a rung
//! crosses the line to every node, the nearest is taken. A drawing program starts a ring where it chooses:
//! VectorCraft's Make Compound Path, from 0.10.0, turns the front of 2 rings round, which starts it at what
//! was its last node. Ink/Stitch takes each ring's own start, and sews 2 rings that start apart with
//! stitches across the column, from the start of one to a place part of the way round the other. A node,
//! not the nearest point, keeps rings that start together as drawn: a rung across their starts stays at
//! their starts. Each ring's nodes have its start once at each end. VectorCraft closes a ring with a
//! segment back to its start and `Z`, which lists the start twice at the end of its nodes. Turned round,
//! such a ring would pair the second as a node. A column made from a centre line keeps its rails as made,
//! which start together.
//!
//! **Sections.** Every rung cuts each rail at the distance along it of the rung's point on it. Each rail
//! is cut at its own distances, in order, and its n-th part goes with the other rail's n-th part: a
//! section, sewn as one stretch. A part of no length, where two rungs meet a rail at one point or a rung
//! meets it at an end, leaves its section out.
//!
//! **Rungs added.** A column whose path draws no rungs gets rungs across its nodes, as Ink/Stitch adds
//! them: the 2nd node of one rail with the 2nd of the other, and on in order, without the rails' ends.
//! Rails with different numbers of nodes pair as many as the one with fewer has (`SC-W0210`). Rails of 2
//! nodes each get one rung near their starts, which sews them as one section: across the points 0.2 CSS
//! pixels along the straight line from each rail's first node to its last. Each rung is a tenth longer
//! than the line between its points, half at each end, and cuts each rail where it comes nearest it,
//! measured as Ink/Stitch's geometry library measures it (`normalize::near`): at a node it is the node,
//! and on a curved rail of 2 nodes it is where the rung crosses the curve, or its point nearest the rung.
//! A rung that meets the compensated rails at more than 2 points doesn't say which points pair, and is left
//! out, as Ink/Stitch leaves it out: one across a node whose other rail turns back across it, say.
//! The nodes are turned before the rails are swapped: `reverse_rails` turns the nodes of the rail drawn
//! in the place it names, first or second, and swapping the rails changes only which one sews first, as
//! in Ink/Stitch. Where the rails have different numbers of nodes, the longer rail's last nodes, in the
//! order the turning leaves them, go without a partner.
//!
//! **Push compensation** shortens or lengthens the rails at the column's start and end after they are
//! turned and before they are cut, as in Ink/Stitch (the `compensation` module). A drawn rung's points come
//! from the rails as drawn, and each cut is where its point lies along the compensated rail: a cut in a
//! part taken off falls on the rail's end, and leaves its section out. A rung that misses a rail, and an
//! added rung, are measured against the compensated rail, as Ink/Stitch measures every rung: one that misses
//! a rail near an end that push compensation lengthens can come nearest the part it adds.

use stitchcraft_core::units::MM_PER_SVG_PX;
use stitchcraft_core::{Code, Diagnostic, Exhausted, Fix, Meter, Point};
use stitchcraft_params::StitchType;

use crate::generators::satin::SatinParams;
use crate::generators::satin::compensation::pushed;
use crate::generators::satin::round;
use crate::normalize::along::Along;
use crate::normalize::near::{Look, along_to_segment};
use crate::normalize::region::geom::{Hit, hit};
use crate::normalize::satin::{Pairing, Rung, SAME_POINT, Satin, add_once, nearest, shared};

/// How far along the line between a rail's 2 nodes the rung added across rails of 2 nodes meets it, in
/// millimetres: 0.2 CSS pixels, Ink/Stitch's.
const NEAR_START: f64 = 0.2 * MM_PER_SVG_PX;

/// How many times as long as the line between its points a rung added across the nodes is: a tenth
/// longer, half at each end, as Ink/Stitch makes it so that it reaches the rails.
const ADDED_REACH: f64 = 1.1;

/// A section: the parts of the first and of the second rail between two neighbouring cuts.
pub(crate) type Section = [Vec<Point>; 2];

/// `satin`'s rails, swapped and turned as `params` say, with its push compensation, and cut into
/// sections. What was paired by fewer nodes than drawn, and a push compensation too long for a rail, go to
/// `warnings`. Measuring the rails costs `meter` a unit of work per point, projecting a drawn rung's point
/// onto a rail one per side of it, measuring a rung that misses a rail against it one per pair of their
/// sides, and measuring an added rung against a rail 2 per side.
pub(crate) fn sections(satin: &Satin, params: &SatinParams, warnings: &mut Vec<Diagnostic>, meter: &mut Meter) -> Result<Vec<Section>, Exhausted> {
    let (rails, turned) = square(satin, params, meter)?;
    let [first, second] = &rails;
    let push = params.push_compensation_mm.map(|mm| mm.get());
    let ((first, kept_a), (second, kept_b)) = (pushed(first, push, meter)?, pushed(second, push, meter)?);
    if kept_a || kept_b {
        warnings.push(too_long(push));
    }
    let ([first, second], ends) = round::rounded([first, second], round::which(params.round_ends), meter)?;
    let [rail_a, rail_b] = [Along::new(&first, meter)?, Along::new(&second, meter)?];
    let (mut cuts_a, mut cuts_b) = (Vec::new(), Vec::new());
    match &satin.pairing {
        Pairing::Rungs(rungs) => {
            for rung in outside(rungs, ends) {
                let [a, b] = sides(rung);
                let [a, b] = if params.swap_satin_rails { [b, a] } else { [a, b] };
                cuts_a.push(cut(a, &first, &rail_a, meter)?);
                cuts_b.push(cut(b, &second, &rail_b, meter)?);
            }
        }
        Pairing::Nodes => {
            let nodes = nodes_started_together(satin, params.swap_satin_rails, meter)?;
            for rung in added_rungs(&nodes, turned, warnings) {
                if meets_more_than_twice(rung, [&first, &second], meter)? {
                    continue;
                }
                cuts_a.push(along_to_segment(&first, rung, Look::FromSegment, meter)?);
                cuts_b.push(along_to_segment(&second, rung, Look::FromSegment, meter)?);
            }
        }
    }
    let (parts_a, parts_b) = (parts(&rail_a, &mut cuts_a), parts(&rail_b, &mut cuts_b));
    Ok(parts_a.into_iter().zip(parts_b).filter_map(|(a, b)| Some([a?, b?])).collect())
}

/// Those of `rungs` that lie in neither of the round `ends`, the column's start and its end. Both rails close in
/// alike there, so the points as far along each pair without a rung. One of its rungs would look for its points
/// on rails that have moved, and find another part of a line that passes there.
fn outside(rungs: &[Rung], [start, end]: [Option<round::End>; 2]) -> &[Rung] {
    let within = |end: Option<round::End>, rung: &&Rung| end.is_some_and(|end| end.holds(rung.points));
    let first = rungs.iter().take_while(|rung| within(start, rung)).count();
    let last = rungs.len() - rungs.iter().skip(first).rev().take_while(|rung| within(end, rung)).count();
    rungs.get(first..last).unwrap_or_default()
}

/// A rung's sides, the first rail's and the second's: on each, its point on the rail as drawn, and, where
/// it misses that rail, the rung itself.
fn sides(rung: &Rung) -> [(Point, Option<&[Point]>); 2] {
    let [a, b] = rung.points;
    let missed = |side: usize| rung.missed.as_ref().filter(|missed| missed.rails.get(side) == Some(&true)).map(|missed| missed.line.as_slice());
    [(a, missed(0)), (b, missed(1))]
}

/// How far along the compensated `rail`, which `along` measures, a rung's `side` of it cuts it: where its
/// point on the rail as drawn lies along it, or, where it misses the rail, where the rail comes nearest the
/// rung, as Ink/Stitch measures every rung against the rails as compensated (`flattened_sections`).
fn cut((point, missed): (Point, Option<&[Point]>), rail: &[Point], along: &Along, meter: &mut Meter) -> Result<f64, Exhausted> {
    let point = match missed {
        Some(line) => nearest(rail, line, meter)?.unwrap_or(point),
        None => point,
    };
    along.project(point, meter)
}

/// Whether the rung added between `rung`'s 2 points meets the `rails` at more than 2 points, which doesn't
/// say which points pair: Ink/Stitch leaves such a rung out, measured against the compensated rails
/// (`flattened_sections`), as it leaves out such a drawn rung. A point where segments meet end to end counts
/// once. A unit of `meter`'s work for each segment of the rails.
fn meets_more_than_twice((a, b): (Point, Point), rails: [&[Point]; 2], meter: &mut Meter) -> Result<bool, Exhausted> {
    let mut found = Vec::new();
    for rail in rails {
        for (p, q) in rail.iter().zip(rail.iter().skip(1)) {
            meter.charge(1)?;
            shared(a, b, *p, *q).into_iter().for_each(|point| add_once(&mut found, point));
        }
    }
    Ok(found.len() > 2)
}

/// Where the column's first stitch is as its rails are drawn: the start of its first rail, after the swap
/// and the reversal `params` say (Ink/Stitch's first stitch of a column that does not start at its nearest
/// point). `None` when the rail has no point.
pub(crate) fn first_point(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
    let [first, _] = sewn_rails(satin, params, meter)?;
    // A column sewn from its end starts at that end (`REQ-SAT-034`).
    if params.sewn_from_end && params.satin_method == StitchType::SatinColumn.id() {
        return Ok(first.last().copied());
    }
    Ok(first.first().copied())
}

/// `satin`'s rails as they are sewn, swapped and turned as `params` say: the lines its neighbours measure
/// against, in the order they measure them.
pub(crate) fn sewn_rails(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    Ok(oriented(satin, params, meter)?.0)
}

/// `satin`'s rails swapped and turned as `params` say, and which places, first and second, were turned.
pub(super) fn oriented(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<([Vec<Point>; 2], [bool; 2]), Exhausted> {
    let (rails, turned) = square(satin, params, meter)?;
    let (rails, _) = round::rounded(rails, round::which(params.round_ends), meter)?;
    Ok((rails, turned))
}

/// [`oriented`] before its round ends close in: the rails that the column is cut along.
pub(super) fn square(satin: &Satin, params: &SatinParams, meter: &mut Meter) -> Result<([Vec<Point>; 2], [bool; 2]), Exhausted> {
    let mut rails = satin.rails.clone();
    if params.swap_satin_rails {
        rails.swap(0, 1);
    }
    // Rings start together, before they are turned.
    if let Some(at) = together(satin, params.swap_satin_rails, meter)? {
        let [_, second] = &mut rails;
        *second = started_at(second, at, meter)?;
    }
    let turned = match params.reverse_rails {
        "first" => [true, false],
        "second" => [false, true],
        "both" => [true, true],
        "automatic" => [false, backwards(&rails, meter)?],
        _ => [false, false],
    };
    for (rail, turn) in rails.iter_mut().zip(turned) {
        if turn {
            rail.reverse();
        }
    }
    Ok((rails, turned))
}

/// `SC-W0211`, for a push compensation of `start` and `end` millimetres that would leave too little of a
/// rail.
fn too_long([start, end]: [f64; 2]) -> Diagnostic {
    let message = format!(
        "This satin column's push compensation, {start} mm at its start and {end} mm at its end, would leave less than 0.13 mm of a rail, so that rail keeps its length."
    );
    Diagnostic::new(Code::SatinPushTooLong, message).with_fix(Fix::Hint("Lower `push_compensation_mm`.".to_string()))
}

/// Whether the second of `rails` runs against the first, as Ink/Stitch judges it: the distances between
/// points at the same tenth of each rail's length add up to more than with the second rail backwards.
fn backwards(rails: &[Vec<Point>; 2], meter: &mut Meter) -> Result<bool, Exhausted> {
    let [first, second] = rails;
    let (a, b) = (Along::new(first, meter)?, Along::new(second, meter)?);
    let (mut forwards, mut back) = (0.0, 0.0);
    for tenth in 0..10 {
        let t = f64::from(tenth) / 10.0;
        let on_a = a.point(t * a.length());
        forwards += on_a.distance(b.point(t * b.length()));
        back += on_a.distance(b.point((1.0 - t) * b.length()));
    }
    Ok(forwards > back)
}

/// The rungs added across a column whose rails, as the path draws them, have the `nodes`, each turned when
/// `turned` turns the rail sewn in its place: between the nodes inside the rails' ends, in order, with
/// `SC-W0210` when there are more on one rail than on the other, or for rails of 2 nodes each, between the
/// points [`NEAR_START`] along their chords. Each is [`ADDED_REACH`] times as long as the line between its
/// points, about its middle.
pub(super) fn added_rungs(nodes: &[Vec<Point>; 2], turned: [bool; 2], warnings: &mut Vec<Diagnostic>) -> Vec<(Point, Point)> {
    let mut lists = nodes.clone();
    for (list, turn) in lists.iter_mut().zip(turned) {
        if turn {
            list.reverse();
        }
    }
    let [first, second] = &lists;
    let ends: Vec<(Point, Point)> = if first.len() != second.len() {
        let message = format!(
            "This satin column has no rungs, and its rails have {} and {} nodes, so they pair up only as far as the rail with fewer goes.",
            first.len(),
            second.len()
        );
        warnings.push(Diagnostic::new(Code::SatinNodesUnequal, message).with_fix(Fix::Hint("Add rungs across the column.".to_string())));
        inside(first).iter().copied().zip(inside(second).iter().copied()).collect()
    } else if first.len() <= 2 {
        near_start(first).zip(near_start(second)).into_iter().collect()
    } else {
        inside(first).iter().copied().zip(inside(second).iter().copied()).collect()
    };
    ends.into_iter().map(|(a, b)| reaching(a, b)).collect()
}

/// Whether `line` ends where it starts, as a ring does: closed with `Z`, whose polyline returns to its
/// start, or drawn back to it.
fn is_loop(line: &[Point]) -> bool {
    line.len() > 2 && matches!((line.first(), line.last()), (Some(first), Some(last)) if first.distance(*last) < SAME_POINT)
}

/// Where the rail `satin` sews second starts, when both its rails are rings: its node nearest the first
/// node of the rail sewn first, the first of those as near, of the nodes that no drawn rung crosses the line
/// to. Where a rung crosses the line to every node, its node nearest. `None` for other rails, and for rails
/// without nodes, made from a centre line. `swap` is `swap_satin_rails`; looking costs `meter` a unit per
/// node, and a unit per rung for each node looked at.
fn together(satin: &Satin, swap: bool, meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
    let [drawn_first, drawn_second] = &satin.nodes;
    let (first, second) = if swap { (drawn_second, drawn_first) } else { (drawn_first, drawn_second) };
    let Some(&to) = first.first().filter(|_| satin.rails.iter().all(|rail| is_loop(rail))) else { return Ok(None) };
    let rungs: &[Rung] = match &satin.pairing {
        Pairing::Rungs(rungs) => rungs,
        Pairing::Nodes => &[],
    };
    meter.charge(u64::try_from(second.len()).unwrap_or(u64::MAX))?;
    // Nearest first, and of nodes as near, the first: the sort keeps their order.
    let mut nearest = second.clone();
    nearest.sort_by(|a, b| a.distance(to).total_cmp(&b.distance(to)));
    for &node in &nearest {
        meter.charge(u64::try_from(rungs.len()).unwrap_or(u64::MAX))?;
        if !rungs.iter().any(|&Rung { points: [a, b], .. }| matches!(hit(to, node, a, b), Hit::Cross(_))) {
            return Ok(Some(node));
        }
    }
    Ok(nearest.first().copied())
}

/// The ring `ring`, whose last point is its first again, started at its point nearest `at`, the first of
/// those as near, and taken round back to it: as it is when that is its first point. Looking costs `meter`
/// a unit per point.
fn started_at(ring: &[Point], at: Point, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    meter.charge(u64::try_from(ring.len()).unwrap_or(u64::MAX))?;
    let round = ring.split_last().map_or(ring, |(_, round)| round);
    let nearest = round.iter().enumerate().min_by(|(_, a), (_, b)| a.distance(at).total_cmp(&b.distance(at))).map(|(k, _)| k);
    let Some((before, after)) = nearest.and_then(|k| round.split_at_checked(k)).filter(|(before, _)| !before.is_empty()) else {
        return Ok(ring.to_vec());
    };
    Ok(after.iter().chain(before).chain(after.first()).copied().collect())
}

/// The rails' nodes in their drawn order. When both rails are rings, each ring's nodes have its start once
/// at each end ([`ring_nodes`]), and those of the rail sewn second start where its line does
/// ([`together`]). `swap` is `swap_satin_rails`; looking costs `meter` a unit per node.
pub(super) fn nodes_started_together(satin: &Satin, swap: bool, meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    let Some(at) = together(satin, swap, meter)? else { return Ok(satin.nodes.clone()) };
    let [first, second] = satin.nodes.each_ref().map(|nodes| ring_nodes(nodes));
    Ok(if swap { [started_at(&first, at, meter)?, second] } else { [first, started_at(&second, at, meter)?] })
}

/// A ring's `nodes` with its start once at each end, as a ring closed with `Z` after a segment back to its
/// start has it twice at its end. Nodes that do not end where they start are left as they are.
fn ring_nodes(nodes: &[Point]) -> Vec<Point> {
    let mut ring = nodes.to_vec();
    while is_loop(&ring) && ring.split_last().is_some_and(|(_, rest)| is_loop(rest)) {
        ring.pop();
    }
    ring
}

/// A rail's `nodes` without its 2 ends.
fn inside(nodes: &[Point]) -> &[Point] {
    nodes.get(1..nodes.len().saturating_sub(1)).unwrap_or_default()
}

/// The segment from `a` to `b` made [`ADDED_REACH`] times as long about its middle, as shapely scales it.
fn reaching(a: Point, b: Point) -> (Point, Point) {
    let (x, y) = ((a.x() + b.x()) / 2.0, (a.y() + b.y()) / 2.0);
    let scaled = |p: Point| Point::new(x + ADDED_REACH * (p.x() - x), y + ADDED_REACH * (p.y() - y)).unwrap_or(p);
    (scaled(a), scaled(b))
}

/// The point [`NEAR_START`] along the straight line from the first of a rail's `nodes` to its last, held
/// to the last; `None` without nodes.
fn near_start(nodes: &[Point]) -> Option<Point> {
    let (first, last) = (*nodes.first()?, *nodes.last()?);
    Some(first.lerp(last, NEAR_START / first.distance(last)))
}

/// The parts of the rail `along` between its `cuts`, in order along it; a part of no length is `None`.
fn parts(along: &Along, cuts: &mut [f64]) -> Vec<Option<Vec<Point>>> {
    cuts.sort_by(f64::total_cmp);
    let length = along.length();
    let ends: Vec<f64> = std::iter::once(0.0).chain(cuts.iter().map(|cut| cut.clamp(0.0, length))).chain(std::iter::once(length)).collect();
    ends.iter().zip(ends.iter().skip(1)).map(|(from, to)| (from < to).then(|| along.part(*from, *to))).collect()
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;
    use crate::normalize::satin::{Shape, recognize};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    #[test]
    fn a_rail_is_cut_into_its_parts_between_the_cuts_in_order() {
        let points = [p(0.0, 0.0), p(10.0, 0.0)];
        let along = Along::new(&points, &mut Budget::DEFAULT.meter()).unwrap();
        let mut cuts = vec![7.0, 3.0];
        assert_eq!(
            parts(&along, &mut cuts),
            [Some(vec![p(0.0, 0.0), p(3.0, 0.0)]), Some(vec![p(3.0, 0.0), p(7.0, 0.0)]), Some(vec![p(7.0, 0.0), p(10.0, 0.0)])]
        );
        // Cuts at an end, and two at one point, leave parts of no length.
        let mut cuts = vec![0.0, 5.0, 5.0, 10.0];
        assert_eq!(parts(&along, &mut cuts), [None, Some(vec![p(0.0, 0.0), p(5.0, 0.0)]), None, Some(vec![p(5.0, 0.0), p(10.0, 0.0)]), None]);
    }

    #[test]
    fn rails_of_2_nodes_get_a_rung_across_the_points_near_their_starts() {
        let nodes = |a: [(f64, f64); 2], b: [(f64, f64); 2]| [a.map(|(x, y)| p(x, y)).to_vec(), b.map(|(x, y)| p(x, y)).to_vec()];
        // `u` a twentieth of the way from `v` past it: where a rung a tenth longer than from `u` to `v` ends.
        let past = |u: Point, v: Point| p(u.x() + 0.05 * (u.x() - v.x()), u.y() + 0.05 * (u.y() - v.y()));
        let (mut warnings, rails) = (Vec::new(), nodes([(0.0, 0.0), (3.0, 4.0)], [(0.0, 10.0), (-6.0, 18.0)]));
        let [(a, b)] = added_rungs(&rails, [false, false], &mut warnings)[..] else { panic!() };
        let (near_a, near_b) = (p(0.6 * NEAR_START, 0.8 * NEAR_START), p(-0.6 * NEAR_START, 10.0 + 0.8 * NEAR_START));
        assert!(a.distance(past(near_a, near_b)) < 1e-12 && b.distance(past(near_b, near_a)) < 1e-12, "{a:?} {b:?}");
        // The first rail turned: near its last node instead.
        let [(a, b)] = added_rungs(&rails, [true, false], &mut warnings)[..] else { panic!() };
        let near_a = p(3.0 - 0.6 * NEAR_START, 4.0 - 0.8 * NEAR_START);
        assert!(a.distance(past(near_a, near_b)) < 1e-12 && b.distance(past(near_b, near_a)) < 1e-12, "{a:?} {b:?}");
        assert!(warnings.is_empty());
        // Nodes closer together than that: the last one. Nodes at one point: that point, and a rung of no
        // length stays one.
        assert_eq!(near_start(&[p(0.0, 0.0), p(0.01, 0.0)]), Some(p(0.01, 0.0)));
        assert_eq!(near_start(&[p(5.0, 5.0), p(5.0, 5.0)]), Some(p(5.0, 5.0)));
        assert_eq!(near_start(&[]), None);
        assert_eq!(reaching(p(5.0, 5.0), p(5.0, 5.0)), (p(5.0, 5.0), p(5.0, 5.0)));
    }

    #[test]
    fn nodes_inside_the_ends_pair_in_order_as_far_as_the_rail_with_fewer_goes() {
        let rails = [vec![p(0.0, 0.0), p(5.0, 0.0), p(10.0, 0.0), p(20.0, 0.0)], vec![p(20.0, 4.0), p(15.0, 4.0), p(0.0, 4.0)]];
        let mut warnings = Vec::new();
        // The second rail turned: its node at 15 goes with the first's at 5, and the first's at 10 with none.
        let [(a, b)] = added_rungs(&rails, [false, true], &mut warnings)[..] else { panic!() };
        assert!(a.distance(p(4.5, -0.2)) < 1e-12 && b.distance(p(15.5, 4.2)) < 1e-12, "{a:?} {b:?}");
        assert_eq!(warnings.len(), 1);
        // The first rail turned instead: the second's node at 15 goes with the first's at 10.
        let [(a, b)] = added_rungs(&rails, [true, false], &mut warnings)[..] else { panic!() };
        assert!(a.distance(p(9.75, -0.2)) < 1e-12 && b.distance(p(15.25, 4.2)) < 1e-12, "{a:?} {b:?}");
    }

    #[test]
    fn rails_of_2_nodes_are_cut_where_the_rung_across_their_near_start_points_comes_nearest_them() {
        // The first rail's nodes are (0, 0) and (10, 0), and its line leans right as it rises from (0, 0); the
        // second runs straight from (0, -4) to (10, -4). The rung joins the points 0.2 CSS pixels along each
        // rail's chord, at x = NEAR_START, and reaches a tenth further, half at each end: up to y = 0.2. It
        // misses the first rail, and comes nearest it from its top end, at the foot of that end on the rail's
        // first side. It crosses the second rail at its own point there.
        let first = vec![p(0.0, 0.0), p(0.02, 1.0), p(10.0, 1.0), p(10.0, 0.0)];
        let second = vec![p(0.0, -4.0), p(10.0, -4.0)];
        let nodes = [vec![p(0.0, 0.0), p(10.0, 0.0)], second.clone()];
        let satin = Satin { rails: [first, second], nodes, pairing: Pairing::Nodes };
        let params = SatinParams::from_set(&stitchcraft_params::ParamSet::new()).unwrap().params;
        let sewn = sections(&satin, &params, &mut Vec::new(), &mut Budget::DEFAULT.meter()).unwrap();
        let t = (NEAR_START * 0.02 + 0.2) / (0.02 * 0.02 + 1.0);
        let [a, b] = [sewn[0][0].last().copied().unwrap(), sewn[0][1].last().copied().unwrap()];
        assert!(a.distance(p(0.02 * t, t)) < 1e-12 && b.distance(p(NEAR_START, -4.0)) < 1e-12, "{a:?} {b:?}");
    }

    #[test]
    fn a_rung_that_misses_a_rail_cuts_it_where_the_compensated_rail_comes_nearest() {
        // Rails along y = 0 and y = 4 from x = 0 to 10, rungs across them at x = 3, 5 and 8, and one from
        // (-0.5, 1) to (0.5, 5), which crosses the second rail at (0.25, 4) and misses the first. Push
        // compensation lengthens both rails to x = -2 at their start: the rung's lower end lies 1 mm above the
        // first rail's new part, which it cuts at (-0.5, 0), where Ink/Stitch cuts it. Measured against the
        // rail as drawn, the point nearest the rung is the rail's old start, (0, 0).
        let line = |points: &[(f64, f64)]| {
            let [start, rest @ ..] = points else { panic!("no points") };
            let segments = rest.iter().map(|&(x, y)| crate::design::Segment::Line(p(x, y))).collect();
            crate::design::Subpath { start: p(start.0, start.1), segments, closed: false }
        };
        let lines: [&[(f64, f64)]; 6] = [
            &[(0.0, 0.0), (10.0, 0.0)],
            &[(0.0, 4.0), (10.0, 4.0)],
            &[(-0.5, 1.0), (0.5, 5.0)],
            &[(3.0, -1.0), (3.0, 5.0)],
            &[(5.0, -1.0), (5.0, 5.0)],
            &[(8.0, -1.0), (8.0, 5.0)],
        ];
        let path = crate::design::Path { subpaths: lines.iter().map(|points| line(points)).collect() };
        let meter = &mut Budget::DEFAULT.meter();
        let Ok(Shape::Rails(satin)) = recognize(&path, meter).unwrap().shape else { panic!("not rails and rungs") };
        let settings: stitchcraft_params::ParamSet = [("push_compensation_mm", "-2 0")].into_iter().collect();
        let params = SatinParams::from_set(&settings).unwrap().params;
        let sewn = sections(&satin, &params, &mut Vec::new(), meter).unwrap();
        // The first section, from the rails' new starts: on the second rail, through its start as drawn.
        let ends = |part: &[Point]| [part.first().copied().unwrap(), part.last().copied().unwrap()];
        let [first, second] = &sewn[0];
        let ([a0, a1], [b0, b1]) = (ends(first), ends(second));
        assert!(a0.distance(p(-2.0, 0.0)) < 1e-12 && a1.distance(p(-0.5, 0.0)) < 1e-12, "{first:?}");
        assert!(b0.distance(p(-2.0, 4.0)) < 1e-12 && b1.distance(p(0.25, 4.0)) < 1e-12, "{second:?}");
    }

    #[test]
    fn a_ring_starts_at_its_point_nearest_a_place() {
        let square = vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0), p(0.0, 0.0)];
        let meter = &mut Budget::DEFAULT.meter();
        let corner = [p(10.0, 10.0), p(0.0, 10.0), p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0)];
        assert_eq!(started_at(&square, p(11.0, 11.0), meter).unwrap(), corner);
        // As near 2 points: the first of them.
        assert_eq!(started_at(&square, p(5.0, 11.0), meter).unwrap(), corner);
        // Starting there already: as it is, though it comes back a hair from its start.
        let drawn_back = [&square[..4], &[p(0.0, 1e-7)]].concat();
        assert_eq!(started_at(&drawn_back, p(-1.0, -1.0), meter).unwrap(), drawn_back);
        assert!(is_loop(&square) && is_loop(&drawn_back) && !is_loop(&square[..4]) && !is_loop(&[p(0.0, 0.0), p(0.0, 0.0)]));
    }

    #[test]
    fn of_2_rings_the_one_sewn_second_starts_at_its_node_nearest_the_other_s_start() {
        let outer = vec![p(0.0, 0.0), p(40.0, 0.0), p(40.0, 40.0), p(0.0, 40.0), p(0.0, 0.0)];
        let turned = vec![p(4.0, 36.0), p(36.0, 36.0), p(36.0, 4.0), p(4.0, 4.0), p(4.0, 36.0)];
        let satin = |rails: [&[Point]; 2], nodes: [&[Point]; 2]| Satin {
            rails: rails.map(<[Point]>::to_vec),
            nodes: nodes.map(<[Point]>::to_vec),
            pairing: Pairing::Nodes,
        };
        let together = |satin: &Satin, swap: bool| super::together(satin, swap, &mut Budget::DEFAULT.meter()).unwrap();
        let rings = satin([&outer, &turned], [&outer, &turned]);
        assert_eq!(together(&rings, false), Some(p(4.0, 4.0)));
        // Swapped, the first ring drawn sews second.
        assert_eq!(together(&rings, true), Some(p(0.0, 40.0)));
        // Rails made from a centre line, which have no nodes, and a ring beside an open rail keep their starts.
        assert_eq!(together(&satin([&outer, &turned], [&[], &[]]), false), None);
        assert_eq!(together(&satin([&outer, &turned[..4]], [&outer, &turned[..4]]), false), None);
    }

    #[test]
    fn of_2_rings_the_one_sewn_second_starts_at_its_nearest_node_that_no_rung_lies_before() {
        let ring = |nodes: &[(f64, f64)]| nodes.iter().chain(nodes.first()).map(|&(x, y)| p(x, y)).collect::<Vec<_>>();
        let rung = |(ax, ay): (f64, f64), (bx, by): (f64, f64)| Rung { points: [p(ax, ay), p(bx, by)], missed: None };
        let rings = |first: &[Point], second: &[Point], rungs: Vec<Rung>| Satin {
            rails: [first.to_vec(), second.to_vec()],
            nodes: [first.to_vec(), second.to_vec()],
            pairing: Pairing::Rungs(rungs),
        };
        let together = |satin: &Satin| super::together(satin, false, &mut Budget::DEFAULT.meter()).unwrap();
        // Rings stepped at one corner, as Emilio 20 tricolore draws the bowl of its E, both started at the step:
        // the inner at its inside corner, the outer at its outside one. A rung crosses the step's right side
        // below the starts, and one its top. The outer ring's nearest node, the step's corner, lies past that
        // rung, and the next nearest, its start, doesn't.
        let inner = ring(&[(20.75, 10.75), (20.75, 16.75), (3.75, 16.75), (3.75, 3.75), (15.0, 3.75), (15.0, 10.75)]);
        let outer = ring(&[(24.5, 6.75), (24.5, 20.5), (0.0, 20.5), (0.0, 0.0), (18.75, 0.0), (18.75, 6.75)]);
        let step = vec![rung((20.75, 13.0), (24.5, 13.0)), rung((17.0, 10.75), (21.0, 6.75))];
        assert_eq!(together(&rings(&inner, &outer, step.clone())), Some(p(24.5, 6.75)));
        // Without the rung across the top, at its node nearest, as without rungs.
        assert_eq!(together(&rings(&inner, &outer, step[..1].to_vec())), Some(p(18.75, 6.75)));
        // A rung between the first ring's start and every node of the second: its node nearest.
        let (left, right) =
            (ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]), ring(&[(20.0, 0.0), (30.0, 0.0), (30.0, 10.0), (20.0, 10.0)]));
        assert_eq!(together(&rings(&left, &right, vec![rung((15.0, -100.0), (15.0, 100.0))])), Some(p(20.0, 0.0)));
    }

    #[test]
    fn a_ring_s_nodes_have_its_start_once_at_each_end() {
        let nodes = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0), p(0.0, 0.0)];
        assert_eq!(ring_nodes(&nodes), nodes);
        // Closed after a segment back to the start: the start twice at the end.
        assert_eq!(ring_nodes(&[&nodes[..], &nodes[..1]].concat()), nodes);
        // Not a ring: as they are, though the nodes before the last come back to the start.
        let past = [&nodes[..], &[p(5.0, 5.0)]].concat();
        assert_eq!(ring_nodes(&past), past);
    }

    #[test]
    fn a_rail_is_backwards_when_its_tenths_lie_nearer_the_other_rail_turned() {
        let rails = |a: &[(f64, f64)], b: &[(f64, f64)]| [a.iter().map(|&(x, y)| p(x, y)).collect(), b.iter().map(|&(x, y)| p(x, y)).collect()];
        let backwards = |a: &[(f64, f64)], b: &[(f64, f64)]| backwards(&rails(a, b), &mut Budget::DEFAULT.meter()).unwrap();
        // Rails whose verdict turns on where along them the points are taken: each tenth from the start
        // to 9 tenths, of both rails, and the second rail's from its end when it is turned.
        assert!(backwards(&[(9.0, 4.0), (0.0, 8.0), (1.0, 6.0)], &[(0.0, 4.0), (1.0, 1.0)]));
        assert!(!backwards(&[(1.0, 6.0), (9.0, 6.0), (6.0, 1.0)], &[(0.0, 2.0), (6.0, 1.0), (4.0, 5.0)]));
        assert!(backwards(&[(6.0, 6.0), (5.0, 8.0), (9.0, 5.0)], &[(1.0, 7.0), (6.0, 10.0)]));
        // As near one way as the other: not turned, as in Ink/Stitch. The tenths fall on the rails'
        // points, so the distances are exactly equal.
        let across: Vec<(f64, f64)> = (0..=10).map(|i| (10.0 - f64::from(i), 5.0)).collect();
        let down: Vec<(f64, f64)> = (0..=10).map(|i| (20.0, f64::from(i))).collect();
        assert!(!backwards(&across, &down));
    }
}
