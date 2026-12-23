//! A fill that lays too much of its own thread on one spot starts or ends elsewhere (experiment M13.108).
//!
//! Where 2 broad parts of a traced area meet in a neck, the needle goes through the neck each time it changes
//! sides, and the neck's own rows lie there too. How often it goes through depends on where the fill starts and
//! ends. The cap at the end of planning can't take such a way: it goes from one side to the other, so taking it would
//! cut the run. So a fill that digitizing made is measured alone as soon as it is sewn, and one with more than
//! [`MOST`] fills on a spot is sewn again from other starts and to other ends, as near its neighbours as makes no
//! loose thread more, and the least thick of them is kept.

use stitchcraft_core::{Budget, Point};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{MachineProfile, Role, SewnStitch};

use super::ends::nearest;
use crate::design::{DesignSettings, Element};
use crate::generate::{Generated, Generation, approach, generate_with};
use crate::generators::{Approach, Neighbours};

/// The most of its own thread a fill lays on a spot before it is sewn again, in fills: the cap of the whole design's.
const ALONE: f64 = 3.25;
/// What a fill sewn again may lay on a spot for the search to stop, in fills.
const MOST: f64 = 2.0;
/// Both, for a fill on a spot where the whole design sews over the limit.
const ASKED: f64 = 1.2;
/// How much less a way has to lay to be worth a longer move, in fills.
const LESS: f64 = 0.1;
/// The longest move a start or an end may be put at, in millimetres: a shorter one leaves no loose thread.
const REACH: f64 = 4.4;
/// How far from a point it is told to start or end at another is as good, in millimetres.
const TOLD: f64 = 3.0;
/// The most a fill may lay after that before it may start and end anywhere, a loose thread more or not, in fills.
const STUBBORN: f64 = 3.0;
/// How far apart the starts and the ends that are tried lie, in millimetres.
const APART: f64 = 1.5;
/// How many starts, and how many ends, are tried.
const EACH: usize = 5;

/// `first`, or the same fill `element` sewn from another start to another end where that lays less on its thickest
/// spot.
pub(super) fn calmed(
    first: Generation,
    element: &Element,
    (settings, profile, budget): (&DesignSettings, &MachineProfile, &Budget),
    neighbours: &Neighbours,
    left: u32,
) -> Generation {
    let asked = crate::auto::thick::again::CALM.with_borrow(|calm| calm.contains(&element.id));
    let (over, limit) = if asked { (ASKED, ASKED) } else { (std::env::var("SO_CALM").ok().and_then(|v| v.parse().ok()).unwrap_or(ALONE), MOST) };
    let Some(own) = first.generated.as_ref().and_then(|sewn| own(sewn, budget)) else { return first };
    if std::env::var_os("SO_DEBUG").is_some() {
        eprintln!("OWN {} {own:.2}", element.id.as_str());
    }
    if own <= over {
        return first;
    }
    let mut free = element.clone();
    (free.hints.start, free.hints.end) = (None, None);
    let Some(Approach::Area(parts)) = approach(&free, settings, budget) else { return first };
    let (Some(start), Some(end)) = (first.generated.as_ref().and_then(head), first.generated.as_ref().and_then(tail)) else { return first };
    let mut edge = Vec::new();
    for ring in parts.iter().flat_map(crate::normalize::region::Polygon::rings) {
        let mut length = f64::INFINITY;
        for pair in ring.windows(2) {
            length += pair[0].distance(pair[1]);
            if length >= APART / 2.0 {
                (length, _) = (0.0, edge.push(pair[0]));
            }
        }
    }
    let mut meter = budget.meter();
    let mut away = |p: Point| neighbours.next.as_ref().and_then(|next| nearest(p, std::slice::from_ref(next), &mut meter).ok().flatten()).unwrap_or(0.0);
    let hints = &element.hints;
    let (mut best, mut least) = (first, own);
    for wide in [false, true] {
        if wide && least <= STUBBORN {
            break;
        }
        // A told point stands for a run under later shapes: another near it is as good a place for the run.
        let starts = near(start, &edge, wide, |p| match (hints.start, neighbours.needle) {
            (Some(told), _) => told.distance(p) * REACH / TOLD,
            (_, needle) => needle.map_or(0.0, |needle| needle.distance(p)),
        });
        let ends = near(end, &edge, wide, |p| hints.end.map_or_else(|| away(p), |told| told.distance(p) * REACH / TOLD));
        let mut ways: Vec<(f64, Option<Point>, Option<Point>)> = Vec::new();
        for &(a, start) in &starts {
            ways.extend(ends.iter().map(|&(b, end)| (a + b, start, end)));
        }
        ways.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, start, end) in ways.into_iter().skip(1) {
            let mut other = element.clone();
            other.hints.start = start.or(other.hints.start);
            other.hints.end = end.or(other.hints.end);
            let mut meter = Budget { max_stitches: left, ..*budget }.meter();
            let Ok(way) = generate_with(&other, settings, profile, neighbours, budget, &mut meter) else { continue };
            let Some(lays) = way.generated.as_ref().and_then(|sewn| self::own(sewn, budget)) else { continue };
            if lays < least - LESS {
                (best, least) = (way, lays);
                if least <= limit {
                    break;
                }
            }
        }
    }
    if std::env::var_os("SO_DEBUG").is_some() {
        eprintln!("CALMED {} {own:.2} -> {least:.2}", element.id.as_str());
    }
    best
}

/// The points `edge` offers in place of `now`, itself first as `None`, each with how much longer the move to it is: the
/// nearest, [`APART`] from each other; with `wide`, points all round the edge, however far.
fn near(now: Point, edge: &[Point], wide: bool, mut away: impl FnMut(Point) -> f64) -> Vec<(f64, Option<Point>)> {
    let mut found = vec![(0.0, None)];
    let mut kept = vec![now];
    let is = away(now);
    if wide {
        while found.len() <= EACH {
            let far = |p: Point| kept.iter().map(|other| other.distance(p)).fold(f64::INFINITY, f64::min);
            let Some(p) = edge.iter().copied().max_by(|a, b| far(*a).total_cmp(&far(*b))).filter(|p| far(*p) >= APART) else { break };
            kept.push(p);
            found.push(((away(p) - is).max(0.0), Some(p)));
        }
        return found;
    }
    let most = if is < REACH { REACH } else { is + REACH / 2.0 };
    let mut others: Vec<(f64, Point)> = edge.iter().map(|&p| (away(p), p)).filter(|(far, _)| *far <= most).collect();
    others.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (far, p) in others {
        if found.len() > EACH {
            break;
        }
        if kept.iter().all(|other| other.distance(p) >= APART) {
            kept.push(p);
            found.push(((far - is).max(0.0), Some(p)));
        }
    }
    found
}

fn head(sewn: &Generated) -> Option<Point> {
    sewn.groups.iter().find_map(|group| group.first().copied())
}

fn tail(sewn: &Generated) -> Option<Point> {
    sewn.groups.iter().rev().find_map(|group| group.last().copied())
}

/// The most thread `sewn` lays on a spot by itself, in fills.
fn own(sewn: &Generated, budget: &Budget) -> Option<f64> {
    let pairs = sewn.groups.iter().flat_map(|group| group.windows(2));
    let stitches: Vec<SewnStitch> = pairs
        .enumerate()
        .map(|(index, pair)| SewnStitch { block: 0, index, from: pair[0], to: pair[1], role: Role::Top, from_role: Role::Top })
        .collect();
    Some(Thickness::of_stitches(&stitches, &mut budget.meter()).ok()??.most(Measure::Fills).value)
}
