//! A photo's turns ordered whole (`REQ-AUTO-240`, `auto_tour`): rule 6 of the order over a whole turn of a thread
//! in place of the nearest next.
//!
//! The nearest box next is a guess made one shape at a time. The last shapes of a turn are then those left over,
//! far apart, and each leaves a thread to cut by hand. A traced photo has 50 shapes in a turn and scores of such
//! threads. Here a turn is looked at whole, in 3 steps:
//!
//! 1. **What covers** ([`cover`]): the last turn that covers each place of the design, so that a thread, or a run,
//!    that later shapes hide is known before a stitch is made.
//! 2. **What a move costs** ([`legs`]), between every 2 fills of the turn, by the gap between their outlines and not
//!    their boxes: a loose thread far more than anything else, so the fewest of those come first.
//! 3. **The cheapest order** ([`search`]).
//!
//! A fill that the cheapest way reaches or leaves by a run is told to start or end at the run's end, as a drawn
//! start or end would tell it. One drawn stands. What the order's other rules hold stays held: a turn keeps its
//! shapes, and none sews before one it must sew after.
//!
//! **What keeps the order it has.** A turn with anything but automatic fills of one thread, one whose shapes
//! are to be kept ([`Kept`]: the design sewed too thick), and one where the cheapest order would leave more
//! threads that show than it had. Several short threads can cost less than a loose one, but the letters of 2 rows would
//! then sew to and fro between them, which looks worse. When the work runs out every turn keeps its order.

use std::collections::BTreeSet;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};

use super::{Facts, Kind, Order, Shapes, gap};

mod cover;
mod legs;
mod search;

use cover::Cover;
use legs::{Doors, Legs};
use search::Search;

/// The shapes whose turns keep the order they have.
pub(crate) type Kept = BTreeSet<ElementId>;

/// What each mm between 2 turns costs, in mm of a turn's own moves: the machine cuts the thread there.
const BETWEEN: f64 = 0.02;

/// Where a fill is told to start and to end.
type Ends = [Option<Point>; 2];

/// What ordering the turns whole gives.
#[derive(Default)]
pub(super) struct Toured {
    /// The elements in the order they sew.
    pub(super) order: Vec<usize>,
    /// Each fill told where to start or end.
    pub(super) told: Vec<(usize, Ends)>,
}

/// The `turns` of `order`, each in the cheapest order found, but those of the shapes `kept`, with `meter`'s work.
pub(super) fn toured(order: &Order<'_>, turns: &[Vec<usize>], kept: &Kept, shapes: &mut Shapes, meter: &mut Meter) -> Result<Toured, Exhausted> {
    let cover = covered(order.facts, turns, shapes, meter)?;
    let mut toured = Toured::default();
    for (at, turn) in turns.iter().enumerate() {
        let stays = turn.iter().any(|&index| shapes.id(index).is_some_and(|id| kept.contains(&id)));
        if stays || !fills(order.facts, turn, shapes) {
            toured.order.extend(turn);
            continue;
        }
        let mut doors = Vec::with_capacity(turn.len());
        for &index in turn {
            doors.push(doors_of(shapes, index, meter)?);
        }
        let legs = Legs::of(&doors, &cover, number(at), meter)?;
        let around = [toured.order.last().map(std::slice::from_ref), turns.get(at + 1).map(Vec::as_slice)];
        let best = cheapest(order, turn, around, &legs, meter)?;
        toured.told.extend(told(&best, &legs, &doors).into_iter().filter_map(|(place, ends)| Some((*turn.get(place)?, ends))));
        toured.order.extend(best.into_iter().filter_map(|place| turn.get(place)));
    }
    Ok(toured)
}

/// The number of the turn at place `at`, counted from 0.
fn number(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX)
}

/// What `gap` mm to the turn before or after costs.
fn between(gap: f64) -> f64 {
    BETWEEN * gap
}

/// `best`, or `given` where that leaves fewer threads that show, as `shows` says of each move.
fn no_more_shown(best: Vec<usize>, given: Vec<usize>, shows: impl Fn(usize, usize) -> bool) -> Vec<usize> {
    let shown = |row: &[usize]| row.windows(2).filter(|pair| shows(pair[0], pair[1])).count();
    if shown(&best) > shown(&given) { given } else { best }
}

/// What each of `turns` covers with its fills and satin columns.
fn covered(facts: &[Facts], turns: &[Vec<usize>], shapes: &mut Shapes, meter: &mut Meter) -> Result<Cover, Exhausted> {
    let reaches: Vec<_> = turns.iter().flatten().filter_map(|&index| facts.get(index)?.reach).collect();
    let mut cover = Cover::new(&reaches, meter)?;
    for (at, turn) in turns.iter().enumerate() {
        for &index in turn {
            shapes.find(index);
            let dense = shapes.kind(index) == Some(Kind::Area) || shapes.satin(index);
            if let Some((_, parts)) = shapes.paint(index).filter(|_| dense) {
                cover.paint(parts, number(at), meter)?;
            }
        }
    }
    Ok(cover.painted())
}

/// Whether `turn` has nothing but automatic fills sewn in one thread, the same for all.
fn fills(facts: &[Facts], turn: &[usize], shapes: &Shapes) -> bool {
    let colours = |index: usize| facts.get(index).map(|facts| facts.colours.as_slice());
    let first = turn.first().and_then(|&first| colours(first));
    first.is_some_and(|first| first.len() == 1) && turn.iter().all(|&index| shapes.is_area(index) && colours(index) == first)
}

/// Where the automatic fill `index` may start and end, with `meter`'s work.
fn doors_of(shapes: &Shapes, index: usize, meter: &mut Meter) -> Result<Doors, Exhausted> {
    let drawn = shapes.elements.get(index).map_or([None; 2], |element| [element.hints.start, element.hints.end]);
    let rings = shapes.paint(index).into_iter().flat_map(|(_, parts)| parts).flat_map(|part| part.rings());
    Doors::of(rings, drawn, meter)
}

/// The cheapest order of `turn` by its `legs`, as places in it, sewn between what is `around` it, the shape sewn
/// last and the next turn, with `meter`'s work; the order it has where that leaves fewer threads that show.
fn cheapest(order: &Order<'_>, turn: &[usize], around: [Option<&[usize]>; 2], legs: &Legs, meter: &mut Meter) -> Result<Vec<usize>, Exhausted> {
    let reach = |index: usize| order.facts.get(index).and_then(|facts| facts.reach);
    // From a shape of the turn to the nearest of the shapes beside the turn, by their boxes.
    let away = |place: usize, beside: Option<&[usize]>| {
        let own = turn.get(place).and_then(|&index| reach(index));
        let gaps = beside.into_iter().flatten().filter_map(|&other| own.zip(reach(other))).map(|(a, b)| gap(&a, &b).sqrt());
        between(gaps.min_by(f64::total_cmp).unwrap_or(0.0))
    };
    let cost = |from: Option<usize>, to: Option<usize>| match (from, to) {
        (Some(a), Some(b)) => legs.leg(a, b).map_or(f64::INFINITY, |leg| leg.cost),
        (None, Some(first)) => away(first, around[0]),
        (Some(last), None) => away(last, around[1]),
        (None, None) => 0.0,
    };
    let held = |a: usize, b: usize| match (turn.get(a), turn.get(b)) {
        (Some(&a), Some(b)) => order.graph.after.get(a).is_some_and(|after| after.contains(b)),
        _ => false,
    };
    let best = Search::new(turn.len(), cost, held).best(meter)?;
    Ok(no_more_shown(best, (0..turn.len()).collect(), |a, b| legs.leg(a, b).is_some_and(|leg| leg.shows)))
}

/// Where the fills of a turn sewn in the order `best` are told to start and end, by their places: at the ends of
/// the runs between them, but for one with a start or an end drawn.
fn told(best: &[usize], legs: &Legs, doors: &[Doors]) -> Vec<(usize, Ends)> {
    let run = |pair: &[usize]| legs.leg(pair[0], pair[1]).and_then(|leg| leg.run);
    let into = |at: usize| at.checked_sub(1).and_then(|before| best.get(before..=at)).and_then(run).map(|[_, to]| to);
    let out = |at: usize| best.get(at..at + 2).and_then(run).map(|[from, _]| from);
    let ends = best.iter().enumerate().map(|(at, &place)| (place, [into(at), out(at)]));
    ends.filter(|&(place, ends)| ends != [None; 2] && doors.get(place).is_some_and(|doors| doors.anywhere)).collect()
}

#[cfg(test)]
mod tests;
