//! The round ends of a column made from a line drawn with round caps (experiment, M13.128): over the last half
//! width both rails close in along the half circle that the cap draws, up to where a stitch would be too short.

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Exhausted, Meter, Mm, Point};

use crate::design::{Cap, Path, Segment};
use crate::normalize::satin::{Pairing, Rung, Satin};

/// The shortest stitch of a round end, in millimetres.
const TIP: f64 = 0.8;
/// How many places along each rail draw a quarter circle.
const PLACES: u32 = 12;

/// `satin`, made from the centre line `path`, with each end that reaches a round cap's half width closed in.
pub(crate) fn rounded(mut satin: Satin, path: &Path, width: Mm, cap: Cap, meter: &mut Meter) -> Result<Satin, Exhausted> {
    let [line] = path.subpaths.as_slice() else { return Ok(satin) };
    if cap != Cap::Round || line.closed {
        return Ok(satin);
    }
    let half = width.get() / 2.0;
    let whole: f64 = satin.rails.iter().map(|rail| rail.iter().zip(rail.iter().skip(1)).map(|(a, b)| a.distance(*b)).sum()).fold(f64::MAX, f64::min);
    // An end is a straight piece half a width long.
    let reach = |tip: Point, foot: Point| ((tip.distance(foot) - half).abs() < 1e-3).then_some((tip, foot));
    let first = line.segments.first().and_then(|s| if let Segment::Line(to) = s { reach(line.start, *to) } else { None });
    let last = match line.segments.as_slice() {
        [.., before, Segment::Line(to)] => reach(*to, before.end()),
        _ => None,
    };
    if whole < 2.0 * half {
        return Ok(satin);
    }
    for (at_start, end) in [(true, first), (false, last)] {
        if let Some((tip, foot)) = end {
            close_in(&mut satin, (tip, foot), half, at_start, meter)?;
        }
    }
    Ok(satin)
}

fn close_in(satin: &mut Satin, (tip, foot): (Point, Point), half: f64, at_start: bool, meter: &mut Meter) -> Result<(), Exhausted> {
    let length = hypot(foot.x() - tip.x(), foot.y() - tip.y());
    let (ux, uy) = ((foot.x() - tip.x()) / length, (foot.y() - tip.y()) / length);
    let along = |p: Point| (p.x() - tip.x()) * ux + (p.y() - tip.y()) * uy;
    let across = |p: Point| -(p.x() - tip.x()) * uy + (p.y() - tip.y()) * ux;
    let place = |s: f64, c: f64| Point::new(tip.x() + ux * s - uy * c, tip.y() + uy * s + ux * c).ok();
    let least = (TIP / 2.0).min(half * 0.7);
    // From the foot of the round end to its tip, by the angle.
    let most = stitchcraft_core::math::acos(least / half);
    for rail in &mut satin.rails {
        meter.charge(rail.len() as u64 + u64::from(PLACES))?;
        if !at_start {
            rail.reverse();
        }
        let side = rail.first().map_or(1.0, |p| across(*p).signum());
        let kept = rail.iter().position(|p| along(*p) >= half - 1e-6).unwrap_or(0);
        // The foot lies on the rail itself, so that what is left of the rail stays where it was.
        let on = |a: Point, b: Point| {
            let t = (half - along(a)) / (along(b) - along(a));
            Point::new(a.x() + (b.x() - a.x()) * t, a.y() + (b.y() - a.y()) * t).ok()
        };
        let foot = kept.checked_sub(1).and_then(|before| on(*rail.get(before)?, *rail.get(kept)?));
        let mut made: Vec<Point> = (1..=PLACES)
            .rev()
            .filter_map(|k| {
                let angle = most * f64::from(k) / f64::from(PLACES);
                place(half - half * stitchcraft_core::math::sin(angle), side * half * stitchcraft_core::math::cos(angle))
            })
            .collect();
        made.extend(foot);
        made.extend(rail.iter().skip(kept).copied().skip_while(|p| (along(*p) - half).abs() < 1e-6));
        *rail = made;
        if !at_start {
            rail.reverse();
        }
    }
    if let Pairing::Rungs(rungs) = &mut satin.pairing {
        let near = |rung: &Rung| rung.points.iter().all(|p| along(*p) < half + 1e-6 && along(*p) > -1e-6 && across(*p).abs() < half * 1.01);
        rungs.retain(|rung| !near(rung));
        let side = satin.rails.first().and_then(|rail| if at_start { rail.first() } else { rail.last() }).map_or(1.0, |p| across(*p).signum());
        if let (Some(a), Some(b)) = (place(half, side * half), place(half, -side * half)) {
            let at = if at_start { 0 } else { rungs.len() };
            rungs.insert(at, Rung::crossing([a, b]));
        }
    }
    Ok(())
}
