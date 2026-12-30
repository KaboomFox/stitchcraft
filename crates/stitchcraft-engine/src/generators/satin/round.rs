//! A satin column's round ends (experiment, M13.128): over the last half width both rails close in along a half
//! circle, up to where a stitch would be too short.

use stitchcraft_core::math::{acos, sin_cos};
use stitchcraft_core::{Exhausted, Meter, Point};

/// The shortest stitch of a round end, in millimetres.
const TIP: f64 = 0.8;
/// The most of the column's width that its shortest stitch is.
const TIP_SHARE: f64 = 0.7;
/// How many places along each rail draw a quarter circle.
const PLACES: u32 = 12;
/// The least of half the width that a rail runs straight at a round end.
const LEAST_STRAIGHT: f64 = 0.6;
/// How far, in millimetres, a rail may stray from straight over a round end.
const STRAIGHT: f64 = 0.01;

/// An end of a column: its middle, the way into the column and half its width.
#[derive(Clone, Copy, Debug)]
pub(super) struct End {
    tip: Point,
    way: (f64, f64),
    half: f64,
}

impl End {
    /// Where the 2 `rails` start, when they start square to it and run straight for half its width.
    pub(super) fn of(rails: [&[Point]; 2]) -> Option<End> {
        let [first, second] = rails;
        let (a, b) = (*first.first()?, *second.first()?);
        let width = a.distance(b);
        if width < TIP {
            return None;
        }
        let (dx, dy) = ((b.x() - a.x()) / width, (b.y() - a.y()) / width);
        let mut end = End { tip: a.lerp(b, 0.5), way: (dy, -dx), half: width / 2.0 };
        let next = first.iter().find(|p| p.distance(a) > STRAIGHT)?;
        if end.along(*next) < 0.0 {
            end.way = (-dy, dx);
        }
        rails.iter().all(|rail| end.foot(rail).is_some()).then_some(end)
    }

    fn along(&self, p: Point) -> f64 {
        (p.x() - self.tip.x()) * self.way.0 + (p.y() - self.tip.y()) * self.way.1
    }

    fn across(&self, p: Point) -> f64 {
        (p.y() - self.tip.y()) * self.way.0 - (p.x() - self.tip.x()) * self.way.1
    }

    /// How far in `rail` runs straight, half a width at the most, and its first point from there on.
    fn straight(&self, rail: &[Point]) -> Option<(f64, usize)> {
        let on = |p: Point| (self.across(p).abs() - self.half).abs() < STRAIGHT;
        let mut reach = 0.0;
        for (k, p) in rail.iter().enumerate() {
            let along = self.along(*p);
            if along >= self.half - 1e-6 {
                // Straight as far as here only if the rail is still where a straight one lies half a width in.
                let (a, t) = (rail.get(k.checked_sub(1)?)?, (self.half - reach) / (along - reach));
                return Some(if on(a.lerp(*p, t.min(1.0))) { (self.half, k) } else { (reach, k - 1) });
            }
            if !on(*p) || along < reach - STRAIGHT {
                return Some((reach, k.checked_sub(1)?));
            }
            reach = along;
        }
        None
    }

    /// Where `rail` stops running straight, or is half a width in.
    fn foot(&self, rail: &[Point]) -> Option<(f64, Point, usize)> {
        let (reach, next) = self.straight(rail)?;
        if reach < LEAST_STRAIGHT * self.half {
            return None;
        }
        let at = *rail.get(next)?;
        if self.along(at) <= reach + 1e-6 {
            return Some((reach, at, next));
        }
        let before = *rail.get(next.checked_sub(1)?)?;
        let t = (reach - self.along(before)) / (self.along(at) - self.along(before));
        Some((reach, before.lerp(at, t), next))
    }

    /// `rail` closed in along the half circle.
    pub(super) fn closed_in(&self, rail: &[Point], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
        meter.charge(rail.len() as u64 + u64::from(PLACES))?;
        let Some((reach, foot, next)) = self.foot(rail) else { return Ok(rail.to_vec()) };
        let side = rail.first().map_or(1.0, |p| self.across(*p).signum());
        let most = acos((TIP / 2.0 / self.half).min(TIP_SHARE));
        let place = |k: u32| {
            let (sin, cos) = sin_cos(most * f64::from(k) / f64::from(PLACES));
            let (s, c) = (self.half * (1.0 - sin), side * self.half * cos);
            Point::new(self.tip.x() + self.way.0 * s - self.way.1 * c, self.tip.y() + self.way.1 * s + self.way.0 * c).ok()
        };
        // The foot lies on the rail itself, so that the rest of the rail stays where it was.
        let mut made: Vec<Point> = (1..=PLACES).rev().filter_map(place).filter(|p| self.along(*p) < reach - 1e-6).collect();
        made.push(foot);
        made.extend(rail.iter().skip(next));
        made.dedup();
        Ok(made)
    }

    /// Whether a rung between `points` lies in the round end.
    pub(super) fn holds(&self, points: [Point; 2]) -> bool {
        points.iter().all(|p| self.along(*p) < self.half && p.distance(self.tip) < 2.0 * self.half)
    }
}

/// The round ends of `rails`, at their start and at their end, as `round_ends` asks for them.
pub(super) fn ends(rails: &[Vec<Point>; 2], round_ends: &str) -> [Option<End>; 2] {
    let [first, second] = rails;
    let ring = |rail: &[Point]| rail.first() == rail.last();
    if ring(first) || ring(second) {
        return [None, None];
    }
    let back = |rail: &[Point]| rail.iter().rev().copied().collect::<Vec<_>>();
    let start = matches!(round_ends, "start" | "both").then(|| End::of([first, second])).flatten();
    let end = matches!(round_ends, "end" | "both").then(|| End::of([&back(first), &back(second)])).flatten();
    [start, end]
}

/// `rails` with the round `ends` closed in.
pub(super) fn rounded(rails: [Vec<Point>; 2], ends: [Option<End>; 2], meter: &mut Meter) -> Result<[Vec<Point>; 2], Exhausted> {
    let mut rails = rails;
    let [start, end] = ends;
    for rail in &mut rails {
        if let Some(start) = start {
            *rail = start.closed_in(rail, meter)?;
        }
        if let Some(end) = end {
            rail.reverse();
            *rail = end.closed_in(rail, meter)?;
            rail.reverse();
        }
    }
    Ok(rails)
}
