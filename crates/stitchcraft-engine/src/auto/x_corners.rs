//! EXPERIMENT (branch x/corners, never merged): how the corners of a stroked outline sew. Every switch of the
//! experiment is read here, so that with none set the engine sews as base does.
//!
//! - `SC_X_DUMP`: each automatic stroke's column writes its centre line, rails and rungs to stderr as one line
//!   of JSON, prefixed `XDUMP `, so that a case can be read from the numbers instead of the picture.
//! - `SC_X_BEVEL`: a miter join past its limit is a plain bevel, as an SVG renderer paints the stroke (and as
//!   `auto::area` paints it), instead of a miter cut square at the limit, as GEOS and so Ink/Stitch offset it.
//!   It reaches every offset of a centre line, the columns drawn by hand too.
//! - `SC_X_CORNERS=mitre|square`: a closed outline whose line turns sharply sews a column per side between
//!   its sharp corners, as an open line already does, joined at each corner by a mitre (both sides cut along
//!   the corner's bisector) or square (one side runs on to the outline, the next ends against it).
#![allow(clippy::disallowed_methods)]

use std::fmt::Write as _;

use stitchcraft_core::Point;

/// How the sides of a closed outline meet at a sharp corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Corners {
    /// Both sides end on the corner's bisector.
    Mitre,
    /// The side coming in runs on to the corner's outer point; the side going out starts against it.
    Square,
}

/// Whether `SC_X_BEVEL` asks a miter past its limit to bevel.
pub(crate) fn bevel() -> bool {
    std::env::var("SC_X_BEVEL").is_ok()
}

/// The join `SC_X_CORNERS` asks for, `None` for base.
pub(super) fn corners() -> Option<Corners> {
    match std::env::var("SC_X_CORNERS").as_deref() {
        Ok("mitre") => Some(Corners::Mitre),
        Ok("square") => Some(Corners::Square),
        _ => None,
    }
}

fn points(out: &mut String, points: &[Point]) {
    out.push('[');
    for (k, p) in points.iter().enumerate() {
        let _ = write!(out, "{}[{:.4},{:.4}]", if k > 0 { "," } else { "" }, p.x(), p.y());
    }
    out.push(']');
}

/// Writes the column `id` along `line` with `rails` and `rungs` to stderr when `SC_X_DUMP` is set.
pub(super) fn dump(id: &str, line: &[Point], rails: &[Vec<Point>; 2], rungs: &[[Point; 2]]) {
    if std::env::var("SC_X_DUMP").is_err() {
        return;
    }
    let mut out = format!("XDUMP {{\"id\":\"{id}\",\"line\":");
    points(&mut out, line);
    out.push_str(",\"rails\":[");
    points(&mut out, &rails[0]);
    out.push(',');
    points(&mut out, &rails[1]);
    out.push_str("],\"rungs\":[");
    for (k, rung) in rungs.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        points(&mut out, rung);
    }
    out.push_str("]}");
    eprintln!("{out}");
}

use stitchcraft_core::math::hypot;
use stitchcraft_core::{ElementId, Exhausted, Meter};
use stitchcraft_params::ParamSet;

use super::ends::{Way, dot, squared, unit};
use super::{Style, part, suffixed, underlay, walks_once};
use crate::design::{Element, Join, Path, Segment, Shape, Subpath};
use crate::generators::satin::drawn::from_rails;
use crate::normalize::centre_line::rails_and_rungs;
use crate::normalize::strips::CORNER;

/// A line through `at` along `way`.
#[derive(Clone, Copy, Debug)]
struct Cut {
    at: Point,
    way: Way,
}

impl Cut {
    /// Which side of the line `p` lies, and how far.
    fn side(self, p: Point) -> f64 {
        (p.x() - self.at.x()) * -self.way.1 + (p.y() - self.at.y()) * self.way.0
    }
}

fn shifted(p: Point, (dx, dy): Way, by: f64) -> Option<Point> {
    Point::new(p.x() + dx * by, p.y() + dy * by).ok()
}

/// `rail`, its end the end that matters, ended on `cut`: cut back where it last crosses the line within `reach`
/// of its end, or run straight on from its last segment to it. `None` when neither meets the line.
fn ended(rail: &[Point], cut: Cut, reach: f64, meter: &mut Meter) -> Result<Option<Vec<Point>>, Exhausted> {
    let (Some(&last), Some(&before)) = (rail.last(), rail.len().checked_sub(2).and_then(|k| rail.get(k))) else { return Ok(None) };
    let mut gone = 0.0;
    for k in (1..rail.len()).rev() {
        meter.charge(1)?;
        let (Some(&near), Some(&far)) = (rail.get(k), rail.get(k - 1)) else { break };
        let (sn, sf) = (cut.side(near), cut.side(far));
        if (sn > 0.0) != (sf > 0.0) && sn != sf {
            let t = sn / (sn - sf);
            let mut kept = rail.get(..k).map(<[Point]>::to_vec).unwrap_or_default();
            kept.push(near.lerp(far, t));
            return Ok(Some(kept));
        }
        gone += near.distance(far);
        if gone > reach {
            break;
        }
    }
    // Run on: where the last segment's line meets the cut.
    let Some(way) = unit(before, last) else { return Ok(None) };
    let (s0, s1) = (cut.side(last), cut.side(shifted(last, way, 1.0).unwrap_or(last)));
    if (s1 - s0).abs() < 1e-9 {
        return Ok(None);
    }
    let t = -s0 / (s1 - s0);
    if !(0.0..=reach).contains(&t) {
        return Ok(None);
    }
    let mut kept = rail.to_vec();
    if let Some(p) = shifted(last, way, t) {
        kept.push(p);
    }
    Ok(Some(kept))
}

/// Both rails of a side ended on `cut`, at its end (`at_end`) or its start.
fn both_ended(rails: &[Vec<Point>; 2], cut: Cut, at_end: bool, reach: f64, meter: &mut Meter) -> Result<Option<[Vec<Point>; 2]>, Exhausted> {
    let mut out: [Vec<Point>; 2] = [Vec::new(), Vec::new()];
    for (slot, rail) in out.iter_mut().zip(rails) {
        let mut walked = rail.clone();
        if !at_end {
            walked.reverse();
        }
        let Some(mut made) = ended(&walked, cut, reach, meter)? else { return Ok(None) };
        if !at_end {
            made.reverse();
        }
        *slot = made;
    }
    Ok(Some(out))
}

/// A sharp corner of the ring: its point and the ways in and out.
#[derive(Clone, Copy)]
struct Corner {
    at: Point,
    into: Way,
    out: Way,
}

impl Corner {
    /// The way from the corner to its outside, along its bisector.
    fn outward(self) -> Option<Way> {
        let (Ok(o), Ok(t)) = (Point::new(0.0, 0.0), Point::new(self.into.0 - self.out.0, self.into.1 - self.out.1)) else { return None };
        unit(o, t)
    }

    /// The unit normal of `way` toward the corner's outside.
    fn normal_out(self, way: Way) -> Option<Way> {
        let o = self.outward()?;
        let n = (-way.1, way.0);
        Some(if dot(n, o) >= 0.0 { n } else { (-n.0, -n.1) })
    }

    /// Whether a miter of `limit` half widths reaches the corner's point: within the limit, as SVG paints it.
    fn within(self, limit: f64) -> bool {
        // The miter reaches 1 / sin(angle / 2) half widths, the angle between the sides being 180° less the turn.
        let sin_half = hypot(self.out.0 + self.into.0, self.out.1 + self.into.1) / 2.0;
        sin_half > 0.0 && 1.0 / sin_half <= limit
    }
}

/// The elements that sew `element`'s closed subpath `id` along `subpath`, a polyline drawn with `style`, as a
/// column per side between the corners where it turns by more than 60° ([`CORNER`]), joined at each as
/// `corners` says, its column's settings `column` and its other settings `rest`. Empty when the subpath is
/// curved, has no such corner, its join is not a miter, or a side cannot be made: it then sews as base does.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub(super) fn sides(
    element: &Element,
    id: &ElementId,
    subpath: &Subpath,
    style: Style,
    corners: Corners,
    (column, rest): (&ParamSet, &ParamSet),
    meter: &mut Meter,
) -> Result<Vec<Element>, Exhausted> {
    let Join::Miter { limit } = style.join else { return Ok(Vec::new()) };
    let mut ring = vec![subpath.start];
    for segment in &subpath.segments {
        let Segment::Line(to) = segment else { return Ok(Vec::new()) };
        ring.push(*to);
    }
    if ring.first() == ring.last() {
        ring.pop();
    }
    let n = ring.len();
    if n < 3 {
        return Ok(Vec::new());
    }
    let at = |k: usize| ring.get(k % n).copied();
    let mut found: Vec<(usize, Corner)> = Vec::new();
    for k in 0..n {
        meter.charge(1)?;
        let (Some(a), Some(b), Some(c)) = (at(k + n - 1), at(k), at(k + 1)) else { continue };
        if let (Some(into), Some(out)) = (unit(a, b), unit(b, c))
            && -dot(into, out) > CORNER
        {
            found.push((k, Corner { at: b, into, out }));
        }
    }
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let width = style.width.get();
    let half = width / 2.0;
    let reach = limit * half + width;
    let mut legs: Vec<[Vec<Point>; 2]> = Vec::new();
    let mut leg_rungs: Vec<Vec<[Point; 2]>> = Vec::new();
    let count = found.len();
    for j in 0..count {
        let (Some(&(from, start)), Some(&(to, end))) = (found.get(j), found.get((j + 1) % count)) else { return Ok(Vec::new()) };
        let steps = if to > from { to - from } else { to + n - from };
        let line: Vec<Point> = (0..=steps).filter_map(|s| at(from + s)).collect();
        let Some(made) = rails_and_rungs(&line, false, width, style.join, meter)? else { return Ok(Vec::new()) };
        if made.left_out > 0 {
            return Ok(Vec::new());
        }
        let mut rails = made.rails;
        // The rails of an open line both run from its start; each end is cut as its corner's join says.
        for (corner, at_end) in [(start, false), (end, true)] {
            if !corner.within(limit) {
                continue;
            }
            let (Some(o), Some(n_in), Some(n_out)) = (corner.outward(), corner.normal_out(corner.into), corner.normal_out(corner.out)) else {
                return Ok(Vec::new());
            };
            let cut = match corners {
                Corners::Mitre => Cut { at: corner.at, way: o },
                // The side coming in runs on to the outer edge of the side going out; that one starts against the
                // inner edge of the side coming in.
                Corners::Square if at_end => {
                    let Some(p) = shifted(corner.at, n_out, half) else { return Ok(Vec::new()) };
                    Cut { at: p, way: corner.out }
                }
                Corners::Square => {
                    let Some(p) = shifted(corner.at, n_in, -half) else { return Ok(Vec::new()) };
                    Cut { at: p, way: corner.into }
                }
            };
            let Some(cut_rails) = both_ended(&rails, cut, at_end, reach, meter)? else { return Ok(Vec::new()) };
            rails = cut_rails;
        }
        legs.push(rails);
        leg_rungs.push(made.rungs);
    }
    let once = walks_once(style.width);
    let mut drawn = Vec::new();
    for (rails, rungs) in legs.into_iter().zip(leg_rungs) {
        let (rails, rungs) = squared(rails, rungs, width, [false, false], meter)?;
        let Ok(leg) = from_rails(rails, rungs, [0.0, 0.0], meter)? else { return Ok(Vec::new()) };
        drawn.push(leg.path());
    }
    let mut leg_params = column.clone();
    if once {
        for key in underlay(style.width) {
            leg_params.set(*key, "false");
        }
    }
    let mut made = Vec::with_capacity(drawn.len() + 1);
    if once {
        // The ring's middle walked once, from the first corner round to it, as the legs' underlay.
        let start = found.first().map_or(0, |&(k, _)| k);
        let points: Vec<Point> = (0..=n).filter_map(|s| at(start + s)).collect();
        if let Some((&first, others)) = points.split_first() {
            let walk = Subpath { start: first, segments: others.iter().map(|&p| Segment::Line(p)).collect(), closed: false };
            made.push(part(
                element,
                id.clone(),
                Shape::Stroke { path: Path { subpaths: vec![walk] }, width: style.width, join: style.join, cap: style.cap },
                rest.clone(),
            ));
        }
    }
    for (k, path) in drawn.into_iter().enumerate() {
        let Some(leg_id) = suffixed(id, &format!("~side{}", k + 1)) else { continue };
        made.push(part(element, leg_id, Shape::Stroke { path, width: style.width, join: style.join, cap: style.cap }, leg_params.clone()));
    }
    Ok(made)
}
