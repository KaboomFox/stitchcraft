//! Each traced area's own row angle (experiment M13.108, `auto_area_angles`): of 6 angles, those at least 30° from
//! the angles of the areas it touches, the one whose rows cut the area into the fewest stretches. A stretch of
//! rows after the first is one the needle has to travel or jump to.

use stitchcraft_core::{Budget, Exhausted, Meter, Point, math};

use super::{Shapes, TOUCHING, near, order::tour};
use crate::generators::tatami::ANGLE;
use crate::normalize::region::Polygon;

/// The angles tried, in degrees, the first as good first.
const ANGLES: [f64; 6] = [0.0, 45.0, 135.0, 90.0, 25.0, 155.0];
/// How far apart the rows of 2 areas that touch are turned, in degrees.
const APART: f64 = 30.0;
/// How far apart the rows are that an area is looked at in, in mm.
const ROW: f64 = 0.8;

/// Turns the rows of each automatic area of `shapes`, in paint order, with `budget`'s work; the areas from where it
/// runs out keep theirs.
pub(super) fn turned(shapes: &mut Shapes, budget: &Budget) {
    let meter = &mut budget.meter();
    let mut done: Vec<(usize, f64, Vec<Point>)> = Vec::new();
    for index in 0..shapes.len() {
        let Some(parts) = shapes.region(index).map(<[Polygon]>::to_vec) else { continue };
        let mut edge = Vec::new();
        parts.iter().flat_map(Polygon::rings).for_each(|ring| tour::sampled(ring, true, &mut edge));
        let Ok(angle) = angle(shapes, index, &parts, &edge, &done, meter) else { return };
        if let Some(Some(rules)) = shapes.area.get_mut(index) {
            rules.auto_fill_angle = angle;
        }
        if let Some(element) = shapes.elements.get_mut(index) {
            element.params.set(ANGLE, angle.to_string().as_str());
        }
        done.push((index, angle, edge));
    }
}

fn angle(shapes: &mut Shapes, index: usize, parts: &[Polygon], edge: &[Point], done: &[(usize, f64, Vec<Point>)], meter: &mut Meter) -> Result<f64, Exhausted> {
    let mut beside = Vec::new();
    for (other, angle, points) in done {
        let boxes = shapes.bounds(index).zip(shapes.bounds(*other));
        if boxes.is_some_and(|(a, b)| near(&a, 2.0 * TOUCHING, &b)) && tour::nearest(edge, points, meter)?.is_some_and(|(far, _)| far <= 0.5) {
            beside.push(*angle);
        }
    }
    let apart = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(180.0);
        d.min(180.0 - d)
    };
    let mut free: Vec<f64> = ANGLES.into_iter().filter(|&a| beside.iter().all(|&b| apart(a, b) >= APART)).collect();
    if free.is_empty() {
        free = ANGLES.to_vec();
    }
    let mut best = (usize::MAX, 0.0);
    for angle in free {
        let count = stretches(parts, angle, meter)?;
        if count < best.0 {
            best = (count, angle);
        }
    }
    Ok(best.1)
}

/// How many stretches of rows one after the other the rows at `angle` cut `parts` into.
fn stretches(parts: &[Polygon], angle: f64, meter: &mut Meter) -> Result<usize, Exhausted> {
    let (sin, cos) = math::sin_cos(math::to_radians(angle));
    let turn = |p: Point| (p.x() * cos - p.y() * sin, p.x() * sin + p.y() * cos);
    let mut count = 0;
    for part in parts {
        let rings: Vec<Vec<(f64, f64)>> = part.rings().map(|ring| ring.iter().map(|&p| turn(p)).collect()).collect();
        let (low, high) = rings.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p.1), h.max(p.1)));
        let mut above: Vec<(f64, f64)> = Vec::new();
        let mut y = low + ROW / 2.0;
        while y < high {
            let mut crossed = Vec::new();
            for ring in &rings {
                meter.charge(ring.len() as u64 / 4 + 1)?;
                for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                    if (a.1 <= y) != (b.1 <= y) {
                        crossed.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                    }
                }
            }
            crossed.sort_by(f64::total_cmp);
            let row: Vec<(f64, f64)> = crossed.chunks_exact(2).map(|pair| (pair[0], pair[1])).collect();
            let meet = |a: &(f64, f64), b: &(f64, f64)| a.0 < b.1 && b.0 < a.1;
            count += row
                .iter()
                .filter(|one| {
                    let mut over = above.iter().filter(|other| meet(one, other));
                    !matches!((over.next(), over.next()), (Some(only), None) if row.iter().filter(|other| meet(only, other)).count() == 1)
                })
                .count();
            above = row;
            y += ROW;
        }
    }
    Ok(count)
}
