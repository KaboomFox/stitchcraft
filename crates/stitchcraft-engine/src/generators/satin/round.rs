//! A satin column's round ends (`docs/src/design/algorithms/satin.md` › Round ends, `REQ-SAT-038`).
//!
//! A line drawn with a round cap ends in a half circle, and a column made from it ended square, with 2 corners
//! that nobody drew. Over the last half of the column's width both rails close in along the half circle here, so
//! every stitch there reaches from edge to edge of it and the underlays follow. The rails are closed in after they
//! are turned and pushed, so an end is one as sewn. They stop where a stitch would be too short to sew well.
//!
//! What cuts a column in pieces takes its rails square ([`super::column::square`]) and says of each piece which of
//! its ends are round, so that no end closes in twice.

use stitchcraft_core::math::{acos, sin_cos};
use stitchcraft_core::{Exhausted, Meter, Point};

/// The shortest stitch of a round end, in millimetres. A narrower column keeps its square ends.
const SHORTEST: f64 = 0.8;

/// The most of the column's width that the shortest stitch of a round end is.
const SHORTEST_SHARE: f64 = 0.7;

/// How many places along each rail draw its quarter of the circle.
const PLACES: u32 = 12;

/// The least of half the column's width that each rail runs straight at a round end. A line that bends sooner
/// keeps its square end.
const LEAST_STRAIGHT: f64 = 0.6;

/// How far, in millimetres, a rail that runs straight may lie from its line.
const STRAY: f64 = 0.01;

/// Places along a rail this near each other, in millimetres, are one.
const SAME: f64 = 1e-6;

/// Which ends the value `round_ends` of the setting makes round: the start, the end.
pub(crate) fn which(round_ends: &str) -> [bool; 2] {
    [matches!(round_ends, "start" | "both"), matches!(round_ends, "end" | "both")]
}

/// The value of the setting that makes the ends `round`, the start and the end, round.
pub(crate) fn named(round: [bool; 2]) -> &'static str {
    match round {
        [true, true] => "both",
        [true, false] => "start",
        [false, true] => "end",
        [false, false] => "none",
    }
}

/// An end of a column: the middle between its rails' first points, the way from there into the column, and half
/// its width.
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    middle: Point,
    way: (f64, f64),
    half: f64,
}

impl End {
    /// The end that the rails `first` and `second` start at; `None` for one too narrow to close in, and one a rail
    /// leaves aslant or bends at too soon.
    fn of([first, second]: [&[Point]; 2]) -> Option<End> {
        let (&a, &b) = (first.first()?, second.first()?);
        let width = a.distance(b);
        if width < SHORTEST {
            return None;
        }
        let (x, y) = ((b.y() - a.y()) / width, (a.x() - b.x()) / width);
        let end = End { middle: a.lerp(b, 0.5), way: (x, y), half: width / 2.0 };
        let into = first.iter().map(|point| end.along(*point)).find(|along| along.abs() > SAME)?;
        let end = if into.is_sign_negative() { End { way: (-x, -y), ..end } } else { end };
        (end.foot(first).is_some() && end.foot(second).is_some()).then_some(end)
    }

    /// How far into the column `point` lies.
    fn along(&self, point: Point) -> f64 {
        (point.x() - self.middle.x()) * self.way.0 + (point.y() - self.middle.y()) * self.way.1
    }

    /// How far to one side of the column's middle `point` lies, below 0 on the other side.
    fn across(&self, point: Point) -> f64 {
        (point.y() - self.middle.y()) * self.way.0 - (point.x() - self.middle.x()) * self.way.1
    }

    /// How far into the column `rail` starts to close in, where it no longer runs straight and half the column's
    /// width in at the most, and its first point from there on. `None` where it bends too soon.
    fn foot(&self, rail: &[Point]) -> Option<(f64, usize)> {
        let straight = |(from, to): &(&Point, &Point)| (self.across(**to).abs() - self.half).abs() < STRAY && self.along(**to) >= self.along(**from);
        let last = rail.iter().zip(rail.iter().skip(1)).take_while(straight).count();
        let foot = self.along(*rail.get(last)?).min(self.half);
        let next = rail.iter().position(|point| self.along(*point) >= foot - SAME)?;
        (foot >= LEAST_STRAIGHT * self.half).then_some((foot, next))
    }

    /// `rail` closed in along the half circle.
    fn closed_in(&self, rail: &[Point]) -> Vec<Point> {
        let (Some((foot, next)), Some(&start)) = (self.foot(rail), rail.first()) else { return rail.to_vec() };
        let side = self.across(start).signum();
        let most = acos((SHORTEST / 2.0 / self.half).min(SHORTEST_SHARE));
        let on_circle = |place: u32| {
            let (sin, cos) = sin_cos(most * f64::from(place) / f64::from(PLACES));
            let (along, across) = (self.half * (1.0 - sin), side * self.half * cos);
            let (x, y) = self.way;
            Point::new(self.middle.x() + x * along - y * across, self.middle.y() + y * along + x * across).ok()
        };
        let mut closed: Vec<Point> = (1..=PLACES).rev().filter_map(on_circle).filter(|point| self.along(*point) < foot - SAME).collect();
        // Where it closes in the rail keeps its own point, so that the rest of it stays where it was.
        let around = next.checked_sub(1).and_then(|before| rail.get(before)).zip(rail.get(next));
        closed.extend(around.filter(|(_, after)| self.along(**after) > foot + SAME).map(|(before, after)| {
            let (from, to) = (self.along(*before), self.along(*after));
            before.lerp(*after, (foot - from) / (to - from))
        }));
        closed.extend(rail.iter().skip(next));
        closed
    }

    /// Whether the rung between `points` lies in the round end, where the rails it paired have closed in.
    pub(super) fn holds(&self, points: [Point; 2]) -> bool {
        points.iter().all(|point| self.along(*point) < self.half && point.distance(self.middle) < 2.0 * self.half)
    }
}

/// A column's 2 rails, and its ends that are round, the start and the end.
type Rounded = ([Vec<Point>; 2], [Option<End>; 2]);

/// `rails` with those of their ends closed in that `round` asks for, the start and the end, and the ends that
/// are. A ring has none. A unit of `meter`'s work for each point.
pub(super) fn rounded([mut first, mut second]: [Vec<Point>; 2], round: [bool; 2], meter: &mut Meter) -> Result<Rounded, Exhausted> {
    let mut ends = [None, None];
    if first.first() == first.last() || second.first() == second.last() {
        return Ok(([first, second], ends));
    }
    for (asked, found) in round.into_iter().zip(&mut ends) {
        if asked {
            meter.charge((first.len() + second.len()) as u64)?;
            *found = End::of([&first, &second]);
            if let Some(end) = found {
                (first, second) = (end.closed_in(&first), end.closed_in(&second));
            }
        }
        // The end is the start of the rails turned round, and after it they are back.
        first.reverse();
        second.reverse();
    }
    Ok(([first, second], ends))
}

#[cfg(test)]
mod tests;
