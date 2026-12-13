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
//! - `SC_X_POINT=1` (x/point, with `SC_X_CORNERS`): a corner sharper than its miter limit, which base leaves as
//!   it comes, sews a short point: both sides end on its bisector and their outer edges meet in a tip
//!   [`POINT_CAP`] widths past the bevel ([`pointed`]).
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
    /// EXPERIMENT (x/point, `SC_X_CORNERS=angle`): square where the sides meet at [`SQUARE_FROM`] degrees or
    /// more, near a right angle; mitre where they meet more sharply.
    ByAngle,
}

/// The angle between a corner's sides from which `SC_X_CORNERS=angle` joins them square, a right angle less 15°
/// (75°), as the sine of its half (sin 37.5°).
pub(super) const SQUARE_FROM: f64 = 0.608_761_429_008_720_7;

/// Whether `SC_X_BEVEL` asks a miter past its limit to bevel.
pub(crate) fn bevel() -> bool {
    std::env::var("SC_X_BEVEL").is_ok()
}

/// EXPERIMENT (x/fixes, 2026-12-13): whether `SC_X_PULL_SHARE=1` gives a picture's satin column the pull
/// compensation a glyph's column has, the smaller of the rules' and a share of its width (`letters::own_pull`), in
/// place of the rules' on every column whatever its width.
pub(crate) fn pull_share() -> bool {
    std::env::var("SC_X_PULL_SHARE").is_ok_and(|v| v == "1")
}

/// EXPERIMENT (x/narrow, M15.26): how much wider `SC_X_STEM_WIDER=MM` sews every glyph column in all, half on
/// each side on top of its own pull compensation; 0 for base.
pub(crate) fn stem_wider() -> f64 {
    std::env::var("SC_X_STEM_WIDER").ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0).unwrap_or(0.0)
}

/// EXPERIMENT (x/narrow, M15.26): whether `SC_X_STEM_UNDERLAY=1` asks a centre walk under every glyph column that
/// has none, down to the narrowest that can hold one (`letters::x_underlaid`).
pub(crate) fn stem_underlay() -> bool {
    std::env::var("SC_X_STEM_UNDERLAY").is_ok_and(|v| v == "1")
}

/// How `SC_X_THIN` asks an automatic stroke about 1 mm wide to sew (x/narrow, M13.91); `None` for base.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Thin {
    /// `column`: a satin column with a glyph's pull compensation (a share of its width), no underlay and a
    /// narrow glyph column's spacing.
    Column,
}

/// The narrowest and widest automatic stroke, in millimetres, that `SC_X_THIN` reaches.
pub(crate) const THIN_FROM: f64 = 0.6;
/// See [`THIN_FROM`].
pub(crate) const THIN_TO: f64 = 1.5;

/// The way `SC_X_THIN` asks for.
pub(crate) fn thin() -> Option<Thin> {
    match std::env::var("SC_X_THIN").as_deref() {
        Ok("column") => Some(Thin::Column),
        _ => None,
    }
}

/// EXPERIMENT (x/point): whether `SC_X_POINT=1` asks a corner sharper than its miter limit to sew a short point
/// instead of the flat bevel (see [`pointed`]).
pub(super) fn point() -> bool {
    point_way().is_some()
}

/// The way `SC_X_POINT` asks a point to be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PointWay {
    /// `1`: the tip [`POINT_CAP`] widths past where the bevel lies, the satin to a square end.
    Bevel,
    /// `corner`: the tip [`POINT_CAP`] widths from the corner of the centre line (as far as C's reaches), the
    /// satin to a square end.
    Corner,
    /// `run`: as `1`, but the satin stops where the 2 sides together are [`RUN_BELOW`] wide, and a running
    /// stitch goes on to the tip and back.
    Run,
}

/// The way `SC_X_POINT` asks for, `None` for base.
pub(super) fn point_way() -> Option<PointWay> {
    match std::env::var("SC_X_POINT").as_deref() {
        Ok("1") => Some(PointWay::Bevel),
        Ok("corner") => Some(PointWay::Corner),
        Ok("run") => Some(PointWay::Run),
        _ => None,
    }
}

/// How wide, both sides together, a point's satin ends when `SC_X_POINT=run`, in millimetres.
pub(super) const RUN_BELOW: f64 = 1.0;

/// How far a point reaches past where the bevel would lie, in stroke widths (`SC_X_POINT`). The stroke's own
/// width is the scale a person reads a corner by; the measures of x/point justify the 1 (HANDOFF.md).
pub(super) const POINT_CAP: f64 = 1.0;

/// EXPERIMENT (x/point): the narrowest thin stroke (`SC_X_THIN`), in millimetres, that sews a column per side
/// between its corners when `SC_X_CORNERS` is on; a narrower one keeps its one column round its corners. x/narrow
/// left every thin stroke so; `SC_X_THIN_SIDES_FROM=MM` sets it for the measures, 0 by default (all of them).
pub(super) fn thin_sides_from() -> f64 {
    std::env::var("SC_X_THIN_SIDES_FROM").ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0)
}

/// Whether a stroke drawn with `style` sews a column per side when `SC_X_CORNERS` asks: every stroke but a thin
/// one narrower than [`thin_sides_from`].
pub(super) fn takes_sides(style: Style) -> bool {
    !style.thin || style.width.get() >= thin_sides_from()
}

/// The join `SC_X_CORNERS` asks for, `None` for base.
pub(super) fn corners() -> Option<Corners> {
    match std::env::var("SC_X_CORNERS").as_deref() {
        Ok("mitre") => Some(Corners::Mitre),
        Ok("square") => Some(Corners::Square),
        Ok("angle") => Some(Corners::ByAngle),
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

/// Nothing, with why `sides` gave up said on stderr when `SC_X_DUMP` is set: the outline then sews as base.
fn gave_up(why: &str) -> Vec<Element> {
    if std::env::var("SC_X_DUMP").is_ok() {
        eprintln!("XSIDES gave up: {why}");
    }
    Vec::new()
}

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

    /// The sine of half the angle between the sides, the angle being 180° less the turn.
    fn sin_half(self) -> f64 {
        hypot(self.out.0 + self.into.0, self.out.1 + self.into.1) / 2.0
    }

    /// Whether a miter of `limit` half widths reaches the corner's point: within the limit, as SVG paints it.
    fn within(self, limit: f64) -> bool {
        // The miter reaches 1 / sin(angle / 2) half widths.
        let sin_half = self.sin_half();
        sin_half > 0.0 && 1.0 / sin_half <= limit
    }

    /// Whether this is an open line's end, which has no ways and cuts nothing.
    fn is_end(self) -> bool {
        hypot(self.into.0, self.into.1) < 0.5
    }
}

/// EXPERIMENT (x/point, `SC_X_POINT`): `rails`, a side's 2 rails `width` wide, both from its start, ended at
/// `corner` (at their end, `at_end`, or their start), a corner sharper than its miter limit, in a short point
/// instead of the flat bevel. Both sides of the corner end on its bisector, as a mitre does: the inner rail is
/// cut back where it crosses the bisector, and the outer rail runs from its end, where the bevel lies, straight
/// to the point's tip on the bisector; the inner rail then runs along the bisector to the tip, where the rails
/// meet. The tip lies [`POINT_CAP`] widths past the bevel, but never past the miter's own tip. `rungs`, the
/// side's, end on the bisector where they cross it (those wholly past it go), and gain rungs square to the side's
/// way into the corner every [`POINT_SPACING`] to the tip: every stitch runs across the side, no longer than it
/// is wide, and they shorten into the tip. `other` is the inner rail of the side across the corner, walked to it.
/// `None` when the inner rails never cross.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn pointed(
    rails: &[Vec<Point>; 2],
    rungs: &mut Vec<[Point; 2]>,
    other: &[Point],
    (corner, way_made): (Corner, PointWay),
    at_end: bool,
    width: f64,
    meter: &mut Meter,
) -> Result<Option<([Vec<Point>; 2], Option<[Point; 2]>)>, Exhausted> {
    let half = width / 2.0;
    let Some(o) = corner.outward() else { return Ok(None) };
    let s = corner.sin_half();
    // The bevel lies half a width times sin(angle / 2) past the corner along its bisector, the miter's tip half a
    // width over it.
    let miter = if s > 0.0 { half / s } else { f64::INFINITY };
    let length = if way_made == PointWay::Corner { miter.min(POINT_CAP * width) } else { miter.min(half * s + POINT_CAP * width) };
    let Some(tip) = shifted(corner.at, o, length) else { return Ok(None) };
    let (mut first, mut second) = (walked(&rails[0], at_end), walked(&rails[1], at_end));
    let first_outer = outward_of(&first, corner) >= outward_of(&second, corner);
    let (outer, inner) = if first_outer { (&mut first, &mut second) } else { (&mut second, &mut first) };
    // The sides divide where their inner rails cross, which is on the bisector when they run straight, and from
    // there to the tip: a side that curves into the corner meets the other where they overlap, not on a line it
    // may never cross.
    let Some((k, met)) = crossed(inner, other, meter)? else {
        gave_up("point: the inner rails never cross");
        return Ok(None);
    };
    inner.truncate(k + 1);
    inner.push(met);
    let Some(d) = unit(met, tip) else { return Ok(None) };
    let divider = Cut { at: met, way: d };
    let station = |p: Point| (p.x() - met.x()) * d.0 + (p.y() - met.y()) * d.1;
    let body = 0.0;
    let Some(&bevel) = outer.last() else { return Ok(None) };
    // The tip ends square, as wide on each side of the bisector as the shortest stitch, so that no stitch of it
    // is shorter: the outer rail runs from the bevel to the end of that edge.
    let Some(foot) = shifted(met, d, station(bevel)) else { return Ok(None) };
    let Some(lateral) = unit(foot, bevel) else { return Ok(None) };
    if foot.distance(bevel) <= POINT_FLAT {
        gave_up("point: the bevel lies within the square end");
        return Ok(None);
    }
    // `SC_X_POINT=run`: the satin ends where the side is half of RUN_BELOW wide, on the straight line from the
    // bevel to the tip, and a running stitch goes from there along the divider to the tip and back.
    let (edge, end_in, run) = if way_made == PointWay::Run && foot.distance(bevel) > RUN_BELOW / 2.0 {
        let q = bevel.lerp(tip, 1.0 - RUN_BELOW / 2.0 / foot.distance(bevel));
        let Some(q_in) = shifted(met, d, station(q)) else { return Ok(None) };
        (q, q_in, Some([q_in, tip]))
    } else {
        let Some(edge) = shifted(tip, lateral, POINT_FLAT) else { return Ok(None) };
        (edge, tip, None)
    };
    outer.push(edge);
    inner.push(end_in);
    let bisector = divider;
    // The side's own side of the divider, where its outer rail's end, at the bevel, lies.
    let own = |p: Point| bisector.side(p) * bisector.side(bevel) >= 0.0;
    // The side's own rungs, from the corner's end of the side back: one wholly past the bisector goes, one across
    // it ends on it, and the first wholly on the side's own side stays, with all before it.
    let mut kept = rungs.clone();
    if !at_end {
        kept.reverse();
    }
    let mut clipped = Vec::new();
    while let Some(rung) = kept.pop() {
        meter.charge(1)?;
        let [a, b] = rung;
        match (own(a), own(b)) {
            // A rung on the side's own side whose inner point lay on the inner rail past where it was cut goes too.
            (true, true) if on_rail(a, if first_outer { outer } else { inner }, meter)? && on_rail(b, if first_outer { inner } else { outer }, meter)? => {
                kept.push(rung);
                break;
            }
            (true, true) => {}
            (false, false) => {}
            (true, false) | (false, true) => {
                let (sa, sb) = (bisector.side(a), bisector.side(b));
                let on = a.lerp(b, sa / (sa - sb));
                if station(on) >= body {
                    clipped.push(if own(a) { [a, on] } else { [on, b] });
                }
            }
        }
    }
    clipped.reverse();
    kept.extend(clipped);
    // Rungs square to the side's way into the corner, every POINT_SPACING from the last rung kept to the tip, each
    // from the outer rail to the inner one, which runs along the bisector there.
    let way = if at_end { corner.into } else { (-corner.out.0, -corner.out.1) };
    let at_way = |p: Point| station_abs(p, way);
    let mut at = kept.last().map_or(at_way(met), |r| at_way(r[0]).max(at_way(r[1]))) + POINT_SPACING;
    let end = at_way(end_in).max(at_way(edge)) - POINT_SPACING / 2.0;
    while at < end {
        meter.charge(1)?;
        let across = (super::ends::crossing(outer, way, at, meter)?, super::ends::crossing(inner, way, at, meter)?);
        if let (Some(c), Some(b)) = across
            && b.distance(c) > 1e-3
        {
            kept.push(if first_outer { [c, b] } else { [b, c] });
        }
        at += POINT_SPACING;
    }
    if !at_end {
        kept.reverse();
    }
    *rungs = kept;
    if !at_end {
        first.reverse();
        second.reverse();
    }
    Ok(Some(([first, second], run)))
}

/// Whether `p` lies on `rail`, within a micrometre.
fn on_rail(p: Point, rail: &[Point], meter: &mut Meter) -> Result<bool, Exhausted> {
    for pair in rail.windows(2) {
        meter.charge(1)?;
        let [a, b] = pair else { continue };
        let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
        let squared_length = dx * dx + dy * dy;
        let t = if squared_length > 0.0 { (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / squared_length).clamp(0.0, 1.0) } else { 0.0 };
        if p.distance(a.lerp(*b, t)) < 1e-3 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `rail` walked so that its end at a corner, its end when `at_end`, else its start, is its last point.
fn walked(rail: &[Point], at_end: bool) -> Vec<Point> {
    let mut walked = rail.to_vec();
    if !at_end {
        walked.reverse();
    }
    walked
}

/// How far the last point of `rail`, walked to `corner`, lies past it along its bisector: the outer rail's lies
/// past, the inner one's short of it.
fn outward_of(rail: &[Point], corner: Corner) -> f64 {
    let Some(o) = corner.outward() else { return 0.0 };
    rail.last().map_or(f64::NEG_INFINITY, |p| (p.x() - corner.at.x()) * o.0 + (p.y() - corner.at.y()) * o.1)
}

/// Where `rail` first crosses `other`, both walked to their corner, walking `rail` from its end back: the index of
/// the segment's point farther from the end, and the crossing.
fn crossed(rail: &[Point], other: &[Point], meter: &mut Meter) -> Result<Option<(usize, Point)>, Exhausted> {
    for k in (0..rail.len().saturating_sub(1)).rev() {
        let (Some(&a), Some(&b)) = (rail.get(k), rail.get(k + 1)) else { continue };
        for pair in other.windows(2).rev() {
            meter.charge(1)?;
            let [c, e] = pair else { continue };
            let (r, q) = ((b.x() - a.x(), b.y() - a.y()), (e.x() - c.x(), e.y() - c.y()));
            let denominator = r.0 * q.1 - r.1 * q.0;
            if denominator.abs() < 1e-12 {
                continue;
            }
            let (wx, wy) = (c.x() - a.x(), c.y() - a.y());
            let t = (wx * q.1 - wy * q.0) / denominator;
            let u = (wx * r.1 - wy * r.0) / denominator;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                return Ok(Some((k, a.lerp(b, t))));
            }
        }
    }
    Ok(None)
}

/// How far apart the rungs of a point lie along its bisector, in millimetres: as a squared end's (`ends`).
const POINT_SPACING: f64 = 0.5;

/// How far the square end of a point reaches on each side of its bisector, in millimetres: the shortest stitch
/// the samples sew (0.30 mm in every row of base, the machine profile's). EXPERIMENT: the proof reads it from
/// the design's and machine's shortest stitch instead.
const POINT_FLAT: f64 = 0.3;

/// The station of `p` along `way` from the origin, as `ends::crossing` measures it.
fn station_abs(p: Point, way: Way) -> f64 {
    p.x() * way.0 + p.y() * way.1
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
    let closed = subpath.closed;
    if closed && ring.first() == ring.last() {
        ring.pop();
    }
    let n = ring.len();
    if n < 3 {
        return Ok(Vec::new());
    }
    let at = |k: usize| ring.get(k % n).copied();
    let mut found: Vec<(usize, Corner)> = Vec::new();
    for k in if closed { 0..n } else { 1..n - 1 } {
        meter.charge(1)?;
        let (Some(a), Some(b), Some(c)) = (at(k + n - 1), at(k), at(k + 1)) else { continue };
        if let (Some(into), Some(out)) = (unit(a, b), unit(b, c))
            && -dot(into, out) > CORNER
        {
            found.push((k, Corner { at: b, into, out }));
        }
    }
    // A ring with one corner would be one column all round, which pairs its rails worse than the ring's own
    // column does (the drop: most thread in 1 mm2 up from 10.8 to 16.6 at 2.4 mm, longest stitch 6.0 to 11.8 mm).
    // EXPERIMENT (x/point): a ring whose one corner sews a point is 2 columns, from that corner to the point of
    // the ring halfway round it and on, ending square to the line there, as an open line's end does: one column
    // from the corner round to it would have both pointed ends at one place, which reads back as no column.
    let lone_point = point() && closed && found.len() == 1 && found.first().is_some_and(|&(_, corner)| !corner.within(limit));
    if lone_point && let Some(&(k0, _)) = found.first() {
        let mut gone = 0.0;
        let total: f64 = (0..n).filter_map(|s| at(k0 + s).zip(at(k0 + s + 1))).map(|(a, b)| a.distance(b)).sum();
        let mut middle = None;
        for s in 1..n {
            meter.charge(1)?;
            let (Some(a), Some(b)) = (at(k0 + s - 1), at(k0 + s)) else { break };
            gone += a.distance(b);
            if gone >= total / 2.0 {
                middle = Some(((k0 + s) % n, b));
                break;
            }
        }
        let Some((m, p)) = middle else { return Ok(Vec::new()) };
        found.push((m, Corner { at: p, into: (0.0, 0.0), out: (0.0, 0.0) }));
        found.sort_by_key(|&(k, _)| k);
    }
    if found.is_empty() || (closed && found.len() < 2) {
        return Ok(Vec::new());
    }
    let width = style.width.get();
    let half = width / 2.0;
    let reach = limit * half + width;
    let mut legs: Vec<[Vec<Point>; 2]> = Vec::new();
    let mut leg_rungs: Vec<(Vec<[Point; 2]>, [bool; 2], Option<[Point; 2]>)> = Vec::new();
    // An open line's ends are corners that cut nothing.
    if !closed {
        let none = Corner { at: subpath.start, into: (0.0, 0.0), out: (0.0, 0.0) };
        found.insert(0, (0, none));
        found.push((n - 1, none));
    }
    let count = if closed { found.len() } else { found.len() - 1 };
    // Each side's rails and rungs first: a point needs the side across its corner.
    let mut made_sides = Vec::with_capacity(count);
    for j in 0..count {
        let (Some(&(from, start)), Some(&(to, end))) = (found.get(j), found.get((j + 1) % found.len())) else { return Ok(Vec::new()) };
        let steps = if to > from { to - from } else { to + n - from };
        let mut line: Vec<Point> = (0..=steps).filter_map(|s| at(from + s)).collect();
        // A side that goes all round, from its outline's only corner back to it, would be read as a loop and
        // started in its first segment's middle: it ends a micrometre short of the corner instead.
        if line.len() > 2 && line.first() == line.last() {
            let k = line.len() - 1;
            if let (Some(&a), Some(&b)) = (line.get(k - 1), line.get(k)) {
                let d = a.distance(b);
                if let Some(slot) = line.get_mut(k).filter(|_| d > 0.0) {
                    *slot = b.lerp(a, 1e-3 / d);
                }
            }
        }
        let Some(made) = rails_and_rungs(&line, false, width, style.join, meter)? else { return Ok(gave_up("rails")) };
        if made.left_out > 0 {
            return Ok(gave_up("left out"));
        }
        made_sides.push((start, end, made));
    }
    let made_rails: Vec<[Vec<Point>; 2]> = made_sides.iter().map(|(_, _, made)| made.rails.clone()).collect();
    for (j, (start, end, made)) in made_sides.into_iter().enumerate() {
        let mut rails = made.rails;
        let mut rungs = made.rungs;
        // Ends sewn in a point keep the rungs the point gave them (x/point): its start's, then its finish's.
        let mut pointed_ends = [false, false];
        // `SC_X_POINT=run`: the running stitch to the tip at this side's end, sewn after it.
        let mut tip_run = None;
        // The rails of an open line both run from its start; each end is cut as its corner's join says.
        for (corner, at_end) in [(start, false), (end, true)] {
            if !corner.within(limit) {
                // EXPERIMENT (x/point): past its limit, a corner sews a short point; base leaves the side as it
                // comes, ended square at the corner.
                if point() && !corner.is_end() {
                    // The side across the corner: the next one at this side's end, the one before at its start.
                    let across = if at_end { (j + 1) % count } else { (j + count - 1) % count };
                    let Some(next) = made_rails.get(across) else { return Ok(gave_up("point")) };
                    let (a, b) = (walked(&next[0], !at_end), walked(&next[1], !at_end));
                    let other = if outward_of(&a, corner) >= outward_of(&b, corner) { b } else { a };
                    let Some(way_made) = point_way() else { continue };
                    let Some((made, run)) = pointed(&rails, &mut rungs, &other, (corner, way_made), at_end, width, meter)? else {
                        return Ok(gave_up("point"));
                    };
                    rails = made;
                    // The run at a corner is sewn once, after the side that ends there.
                    if at_end {
                        tip_run = run;
                    }
                    if let Some(slot) = pointed_ends.get_mut(usize::from(at_end)) {
                        *slot = true;
                    }
                }
                continue;
            }
            let (Some(o), Some(n_in), Some(n_out)) = (corner.outward(), corner.normal_out(corner.into), corner.normal_out(corner.out)) else {
                return Ok(Vec::new());
            };
            // `SC_X_CORNERS=angle`: square near a right angle, mitre where sharper.
            let join = match corners {
                Corners::ByAngle if corner.sin_half() >= SQUARE_FROM => Corners::Square,
                Corners::ByAngle => Corners::Mitre,
                other => other,
            };
            let cut = match join {
                Corners::Mitre | Corners::ByAngle => Cut { at: corner.at, way: o },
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
            let Some(cut_rails) = both_ended(&rails, cut, at_end, reach, meter)? else { return Ok(gave_up("cut")) };
            rails = cut_rails;
        }
        legs.push(rails);
        leg_rungs.push((rungs, pointed_ends, tip_run));
    }
    // A thin stroke's column has no underlay, and its sides walk nothing under them (x/point).
    let once = walks_once(style.width) && !style.thin;
    let mut drawn = Vec::new();
    for (rails, (rungs, kept, run)) in legs.into_iter().zip(leg_rungs) {
        let (mut rails, mut rungs) = squared(rails, rungs, width, kept, meter)?;
        dump(&format!("{}~side", id.as_str()), &[], &rails, &rungs);
        // An open line walked once is sewn back from its far end, each side backwards.
        if once && !closed {
            rails.iter_mut().for_each(|rail| rail.reverse());
            rungs.reverse();
        }
        let Ok(leg) = from_rails(rails, rungs, [0.0, 0.0], meter)? else { return Ok(gave_up("from_rails")) };
        drawn.push((leg.path(), run));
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
        let start = if closed { found.first().map_or(0, |&(k, _)| k) } else { 0 };
        let points: Vec<Point> = (0..=n).filter(|&s| closed || s < n).filter_map(|s| at(start + s)).collect();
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
    let mut legs_made = Vec::with_capacity(drawn.len());
    for (k, (path, run)) in drawn.into_iter().enumerate() {
        let Some(leg_id) = suffixed(id, &format!("~side{}", k + 1)) else { continue };
        legs_made.push(part(element, leg_id, Shape::Stroke { path, width: style.width, join: style.join, cap: style.cap }, leg_params.clone()));
        // `SC_X_POINT=run`: from the satin's end along the divider to the tip and back, a running stitch.
        if let (Some([from, tip]), Some(run_id)) = (run, suffixed(id, &format!("~tip{}", k + 1))) {
            let there = Subpath { start: from, segments: vec![Segment::Line(tip), Segment::Line(from)], closed: false };
            let shape = Shape::Stroke { path: Path { subpaths: vec![there] }, width: style.width, join: style.join, cap: style.cap };
            legs_made.push(part(element, run_id, shape, rest.clone()));
        }
    }
    if once && !closed {
        legs_made.reverse();
    }
    made.extend(legs_made);
    Ok(made)
}
