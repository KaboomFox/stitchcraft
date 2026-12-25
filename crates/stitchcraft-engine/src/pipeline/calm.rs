//! A fill that lays too much of its own thread on one spot is sewn from another start to another end
//! (`REQ-AUTO-242`), in a design whose turns are ordered whole (`auto_tour`).
//!
//! Where 2 broad parts of a traced area meet in a neck, the needle goes through the neck each time it changes
//! sides, and the neck's own rows lie there too. How often it goes through depends on where the fill starts and
//! ends, which the order chooses for its neighbours. The cap at the end of planning can't take such a way: it goes
//! from one side to the other, so taking it would cut the run. So each fill that digitizing made is measured alone
//! as soon as it is sewn. One with more than [`ALONE`] fills on a spot is sewn again from other starts and to
//! other ends, no more ways than [`TRIES`], and the way that lays least is kept.
//!
//! The ways come in 2 lists. The first keep near its neighbours, so that none makes a loose thread more: a start
//! within [`REACH`] of the needle and an end as near the next shape, or near the points the order told, where a run
//! under later shapes starts or ends. Those that move least come first. Where the least thick of them still lays more
//! than [`STUBBORN`], the second list starts and ends anywhere round the edge, until one lays no more than that: a
//! loose thread is cut, and a stack of thread breaks needles.

use std::collections::BTreeSet;

use stitchcraft_core::{Budget, ElementId, Point};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{MachineProfile, Role, SewnStitch};

use super::ends::nearest;
use crate::design::{DesignSettings, Element, Shape};
use crate::generate::{Generation, approach, generate_with};
use crate::generators::{Approach, Neighbours};
use crate::normalize::region::Polygon;

/// The most of its own thread a fill lays on a spot before it is sewn again, in fills: the cap of a whole design.
const ALONE: f64 = 3.25;
/// What a fill sewn again may lay on a spot for no other way near its neighbours to be tried, in fills.
const CALM: f64 = 2.0;
/// Both, for a fill on a spot where the whole design sews too thick.
const ASKED: f64 = 1.2;
/// How much less a way must lay than the least before it to be kept, in fills.
const LESS: f64 = 0.1;
/// The longest move a start or an end may lie at, in mm: a shorter one leaves no loose thread.
const REACH: f64 = 4.4;
/// How far from the point it is told to start or end at another is as good, in mm.
const TOLD: f64 = 3.0;
/// The most a fill may lay for the ways anywhere round its edge not to be tried, in fills.
const STUBBORN: f64 = 3.0;
/// How far apart the starts that are tried lie, and the ends, in mm.
const APART: f64 = 1.5;
/// How many starts, and how many ends, are tried besides its own.
const EACH: usize = 5;
/// How many ways are tried at the most near the fill's neighbours, and then anywhere round its edge. Each generates
/// the fill again. Measured on 73 photos with every way tried: of 24 fills that found one near their
/// neighbours, 23 had one that lays little more among the first 8.
const TRIES: [usize; 2] = [8, 12];

/// Where a fill starts and ends: `None` where it does by itself.
type Way = [Option<Point>; 2];

/// What a fill is sewn with again: the design's settings, the machine and the budget.
pub(super) type Sewn<'s> = (&'s DesignSettings, &'s MachineProfile, &'s Budget);

/// Whether `element` is a fill whose start and end planning may choose: none is drawn, those it has are among the
/// ones that the order `told`.
pub(super) fn free(element: &Element, told: &BTreeSet<ElementId>) -> bool {
    let drawn = (element.hints.start.is_some() || element.hints.end.is_some()) && !told.contains(&element.id);
    matches!(element.shape, Shape::Fill { .. }) && !drawn
}

/// `first`, the fill `element` as it sews between `neighbours`, or the same fill from another start to another end
/// where that lays less on its thickest spot, each with `left` stitches at the most. `asked` when a spot it lies on
/// sews too thick. `before` is what it was sewn as when the design was planned before and it was asked the same: where the
/// way it went then still does as well, no other is looked for ([`as_before`]).
pub(super) fn calmed(
    first: Generation,
    element: &Element,
    sewn: Sewn<'_>,
    neighbours: &Neighbours,
    (left, asked, before): (u32, bool, Option<&Generation>),
) -> Generation {
    let (settings, profile, budget) = sewn;
    let Some((own, enough)) = alone(&first, budget).and_then(|own| Some((own, tried_to(own, asked)?))) else { return first };
    let mut sew = |[start, end]: Way| {
        let mut other = element.clone();
        (other.hints.start, other.hints.end) = (start.or(element.hints.start), end.or(element.hints.end));
        let mut meter = Budget { max_stitches: left, ..*budget }.meter();
        let way = generate_with(&other, settings, profile, neighbours, budget, &mut meter).ok()?;
        let lays = alone(&way, budget)?;
        Some((way, lays))
    };
    if let Some(as_then) = before.and_then(|before| as_before(own, (ends(before)?, alone(before, budget)?), &mut sew)) {
        return as_then.unwrap_or(first);
    }
    let Some(lists) = ways(&first, element, settings, neighbours, budget) else { return first };
    least(own, lists, enough, sew).unwrap_or(first)
}

/// What a fill that lays `own` fills by itself sews as from the start to the end that it had before, when it laid `then`,
/// by `sew`: `Some(None)` where by itself it lays no more than then, and `None` where neither does as well, within
/// [`LESS`]. A fill that has only changed near a thick spot is mostly as well off the way it went.
fn as_before<T>(own: f64, ([start, end], then): ([Point; 2], f64), sew: &mut impl FnMut(Way) -> Option<(T, f64)>) -> Option<Option<T>> {
    let enough = then + LESS;
    if own <= enough {
        return Some(None);
    }
    sew([Some(start), Some(end)]).filter(|(_, lays)| *lays <= enough).map(|(made, _)| Some(made))
}

/// The needle points that `generation` starts and ends at; `None` when it sews nothing.
fn ends(generation: &Generation) -> Option<[Point; 2]> {
    let points = || generation.generated.iter().flat_map(|sewn| &sewn.groups).flatten().copied();
    Some([points().next()?, points().last()?])
}

/// What a way of each list may lay for no more of it to be tried, for a fill that lays `own` fills by itself and is or
/// isn't `asked` to sew thin; `None` when it lays little enough.
fn tried_to(own: f64, asked: bool) -> Option<[f64; 2]> {
    let (over, enough) = if asked { (ASKED, ASKED) } else { (ALONE, CALM) };
    (own > over).then_some([enough, STUBBORN])
}

/// How far `p` lies from the point `told`, in the measure of a move to a neighbour: [`TOLD`] is as far as [`REACH`].
fn from_told(told: Point, p: Point) -> f64 {
    told.distance(p) * REACH / TOLD
}

/// What the way of `lists` that lays least makes, by `sew`, which gives what a way makes and how much it lays: each list
/// is tried in turn while the least so far, `own` at first, is more than the list's `enough`. `None` when no way lays
/// less than `own` by more than [`LESS`].
fn least<T>(own: f64, lists: [Vec<Way>; 2], enough: [f64; 2], mut sew: impl FnMut(Way) -> Option<(T, f64)>) -> Option<T> {
    let (mut best, mut least) = (None, own);
    for (ways, enough) in lists.into_iter().zip(enough) {
        for way in ways {
            if least <= enough {
                break;
            }
            if let Some((made, lays)) = sew(way).filter(|(_, lays)| *lays < least - LESS) {
                (best, least) = (Some(made), lays);
            }
        }
    }
    best
}

/// The 2 lists of ways to sew `element`, a fill that sews as `first` does: near its `neighbours`, and anywhere round
/// its edge. `None` when it sews nothing, or its area can't be read.
fn ways(first: &Generation, element: &Element, settings: &DesignSettings, neighbours: &Neighbours, budget: &Budget) -> Option<[Vec<Way>; 2]> {
    let [start, end] = ends(first)?;
    let mut free = element.clone();
    (free.hints.start, free.hints.end) = (None, None);
    let Some(Approach::Area(parts)) = approach(&free, settings, budget) else { return None };
    let edge = edge(&parts);
    // How far a start lies from the needle, and an end from the next shape: from the point told, where one is,
    // in the same measure.
    let before = |p: Point| match (element.hints.start, neighbours.needle) {
        (Some(at), _) => from_told(at, p),
        (None, needle) => needle.map_or(0.0, |needle| needle.distance(p)),
    };
    let next = neighbours.next.as_slice();
    let after = |p: Point| match element.hints.end {
        Some(at) => from_told(at, p),
        None => nearest(p, next, &mut budget.meter()).ok().flatten().unwrap_or(0.0),
    };
    let near = paired(&within(start, &edge, before), &within(end, &edge, after), TRIES[0]);
    let anywhere = paired(&round(start, &edge, before), &round(end, &edge, after), TRIES[1]);
    Some([near, anywhere])
}

/// Points of the outlines of `parts`: the first of each, and then where each stretch starts that brings the way since the
/// last to half of [`APART`] or more.
fn edge(parts: &[Polygon]) -> Vec<Point> {
    let mut edge = Vec::new();
    for ring in parts.iter().flat_map(Polygon::rings) {
        let mut length = f64::INFINITY;
        for pair in ring.windows(2) {
            length += pair[0].distance(pair[1]);
            if length >= APART / 2.0 {
                edge.push(pair[0]);
                length = 0.0;
            }
        }
    }
    edge
}

/// A start, or an end, to try: how much longer its move is than the one now, and where it lies; `None` for the one
/// the fill has.
type Place = (f64, Option<Point>);

/// The place `now`, and up to [`EACH`] points of `edge` in its stead whose moves, as `away` measures them, are the
/// shortest and no loose thread, each [`APART`] or more from those before it.
fn within(now: Point, edge: &[Point], away: impl Fn(Point) -> f64) -> Vec<Place> {
    let is = away(now);
    // Where the move is a loose thread already, one a little longer is no thread more.
    let most = if is < REACH { REACH } else { is + REACH / 2.0 };
    let mut others: Vec<(f64, Point)> = edge.iter().map(|&p| (away(p), p)).filter(|(far, _)| *far <= most).collect();
    others.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut kept, mut found) = (vec![now], vec![(0.0, None)]);
    for (far, p) in others {
        if kept.len() <= EACH && apart(p, &kept) >= APART {
            kept.push(p);
            found.push(((far - is).max(0.0), Some(p)));
        }
    }
    found
}

/// The place `now`, and up to [`EACH`] points of `edge` in its stead, each the one farthest from those before it.
fn round(now: Point, edge: &[Point], away: impl Fn(Point) -> f64) -> Vec<Place> {
    let is = away(now);
    let (mut kept, mut found) = (vec![now], vec![(0.0, None)]);
    while kept.len() <= EACH {
        let farthest = edge.iter().copied().max_by(|a, b| apart(*a, &kept).total_cmp(&apart(*b, &kept)));
        let Some(p) = farthest.filter(|&p| apart(p, &kept) >= APART) else { break };
        kept.push(p);
        found.push(((away(p) - is).max(0.0), Some(p)));
    }
    found
}

/// How far `p` lies from the nearest of `kept`.
fn apart(p: Point, kept: &[Point]) -> f64 {
    kept.iter().map(|other| other.distance(p)).fold(f64::INFINITY, f64::min)
}

/// Each start with each end but the 2 the fill has, those that move least first, `most` of them at the most.
fn paired(starts: &[Place], ends: &[Place], most: usize) -> Vec<Way> {
    let mut ways: Vec<(f64, Way)> = starts.iter().flat_map(|&(a, start)| ends.iter().map(move |&(b, end)| (a + b, [start, end]))).collect();
    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
    ways.into_iter().map(|(_, way)| way).filter(|way| *way != [None; 2]).take(most).collect()
}

/// The most thread `generation` lays on a spot by itself, in fills; `None` when it sews nothing or can't be measured.
fn alone(generation: &Generation, budget: &Budget) -> Option<f64> {
    let pairs = generation.generated.iter().flat_map(|sewn| &sewn.groups).flat_map(|group| group.windows(2));
    let stitch = |(index, pair): (usize, &[Point])| SewnStitch { block: 0, index, from: pair[0], to: pair[1], role: Role::Top, from_role: Role::Top };
    let stitches: Vec<SewnStitch> = pairs.enumerate().map(stitch).collect();
    Some(Thickness::of_stitches(&stitches, &mut budget.meter()).ok()??.most(Measure::Fills).value)
}

#[cfg(test)]
mod tests;
