//! EXPERIMENT (branch x/border-corners, never merged): a stroke's sharp corners sewn mitred in one column.
//!
//! A satin column round a sharp corner fans: the outer edge is far longer than the inner one, so its stitches lean
//! and open on the outside and crowd on the inside. Here the column stays one column, with no more starts, ties or
//! jumps than it had, and only its inner rail changes: at the corner it runs out along the line that divides the 2
//! sides, almost to the outer edge, and back. Rungs square to each side, from the outer edge to that divider, keep
//! every stitch square to its side as it shortens into the corner. The last [`fan`] millimetres turn round the
//! divider's end, so the corner's edge is covered without needle points in one hole.
//!
//! The outer rail is the painted edge as the stroke's join draws it. A miter past its limit, which the offset
//! squares off 4 half widths out, runs from its bevel to a point one stroke width past it instead.
//!
//! `SC_X_BORDER_CORNERS=mitre` turns it on; without it nothing here runs.
#![allow(clippy::disallowed_methods)]

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Meter, Point};

use super::Style;
use super::ends::{Way, dot, unit};
use crate::design::{Join, Path};
use crate::generators::satin::drawn::from_rails;
use crate::normalize::along::Along;
use crate::normalize::centre_line::rails_and_rungs;
use crate::normalize::satin::Satin;
use crate::normalize::stroke;

/// Whether the switch is on.
pub(super) fn on() -> bool {
    std::env::var("SC_X_BORDER_CORNERS").is_ok_and(|v| v.split(',').any(|w| w == "mitre"))
}

/// Whether the switch's word `end` is on: a closed column stops a spacing short of its start, where it otherwise sews its
/// last pair of needle points on its first.
pub(super) fn ends() -> bool {
    std::env::var("SC_X_BORDER_CORNERS").is_ok_and(|v| v.split(',').any(|w| w == "end"))
}

/// The push compensation of a closed column that stops short: its spacing off its end.
pub(super) const SHORT_OF_START: &str = "0 0.4";

/// A number of the experiment, `or` unless the environment sets it.
fn number(key: &str, or: f64) -> f64 {
    std::env::var(key).ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(or)
}

/// The least turn, in degrees, at one point of the line that is a corner.
fn least_turn() -> f64 {
    number("SC_X_BC_FROM", 29.0)
}

/// How far from the outer edge the divider ends, in millimetres: the radius of the fan left round its end.
fn fan() -> f64 {
    number("SC_X_BC_FAN", 0.6)
}

/// How far each side's rail lies from the divider, in millimetres, so that its stitches, lengthened by `pull`, reach
/// `SC_X_BC_OVER` past it; `half_sin` is the sine of the angle between them and it. Never less than 0.05: a rung
/// reaches a hundredth of its length past the points it pairs, and must not meet the other side's rail.
fn apart(pull: f64, half_sin: f64) -> f64 {
    (pull * half_sin - number("SC_X_BC_OVER", 0.2)).max(0.05)
}

/// The most the divider ends short of the outer edge, along the corner's bisector, in millimetres.
fn short() -> f64 {
    number("SC_X_BC_SHORT", 0.3)
}

/// How far apart the rungs of a corner lie along the side, in millimetres.
const SPACING: f64 = 0.5;

/// Writes `points` to stderr when `SC_X_BC_DUMP` is set.
fn dump(what: &str, points: &[Point]) {
    if std::env::var("SC_X_BC_DUMP").is_ok() {
        let list: Vec<String> = points.iter().map(|p| format!("[{:.4},{:.4}]", p.x(), p.y())).collect();
        eprintln!("BC {{\"what\":\"{what}\",\"points\":[{}]}}", list.join(","));
    }
}

/// Over how much of a side, in stroke widths, its way at a corner is taken.
const WAY_OVER: f64 = 0.25;

/// How far past the bevel a point past the miter's limit reaches, in stroke widths.
const POINT: f64 = 1.0;

/// The shortest rung of a corner, in millimetres, twice over: the shortest stitch.
const FLAT: f64 = 0.3;

/// How a line is drawn: its width, its join, and its column's pull compensation on each side.
type Drawing = (f64, Join, f64);

/// A sharp corner of the line.
#[derive(Clone, Copy)]
struct Corner {
    at: Point,
    /// How far along the line it lies.
    along: f64,
    into: Way,
    out: Way,
    /// The way to its outside, along its bisector.
    outward: Way,
    /// The cosine of half its turn.
    half_cos: f64,
    /// Whether a miter there is past its limit, which the offset squares off.
    past: bool,
}

fn shifted(p: Point, way: Way, by: f64) -> Option<Point> {
    Point::new(p.x() + way.0 * by, p.y() + way.1 * by).ok()
}

fn station(p: Point, from: Point, way: Way) -> f64 {
    (p.x() - from.x()) * way.0 + (p.y() - from.y()) * way.1
}

impl Corner {
    /// The way square to `way` toward the corner's outside.
    fn normal(self, way: Way) -> Way {
        let n = (-way.1, way.0);
        if dot(n, self.outward) >= 0.0 { n } else { (way.1, -way.0) }
    }
}

/// The corners of `line`, a ring when `closed` (its last point then its first).
fn corners(line: &Along, closed: bool, (width, join, _): Drawing, meter: &mut Meter) -> Result<Vec<Corner>, Exhausted> {
    let least = stitchcraft_core::math::cos(stitchcraft_core::math::to_radians(least_turn()));
    let (points, n) = (line.points, line.points.len());
    let mut found = Vec::new();
    for k in 0..n.saturating_sub(1) {
        meter.charge(1)?;
        let before = if k > 0 { k - 1 } else if closed { n.saturating_sub(2) } else { continue };
        let (Some(&a), Some(&b), Some(&c), Some(&along)) = (points.get(before), points.get(k), points.get(k + 1), line.at.get(k)) else { continue };
        let (Some(into), Some(out)) = (unit(a, b), unit(b, c)) else { continue };
        if dot(into, out) > least {
            continue;
        }
        let cosine = |into: Way, out: Way| hypot(into.0 + out.0, into.1 + out.1) / 2.0;
        let past = matches!(join, Join::Miter { limit } if cosine(into, out) * limit < 1.0);
        // The sides' ways over a stretch of each: a drawn curve can turn sharply in its last hair.
        let total = line.length();
        let stretch = WAY_OVER * width;
        let at = |s: f64| line.point(if closed && s < 0.0 { s + total } else { s.min(total) });
        let (into, out) = (unit(at(along - stretch), b).unwrap_or(into), unit(b, at(along + stretch)).unwrap_or(out));
        let (x, y) = (into.0 - out.0, into.1 - out.1);
        let (length, half_cos) = (hypot(x, y), cosine(into, out));
        if length > 0.0 && half_cos > 1e-3 && dot(into, out) <= least {
            found.push(Corner { at: b, along, into, out, outward: (x / length, y / length), half_cos, past });
        }
    }
    Ok(found)
}

/// Where the ray from `from` along `way` first meets `rail`, from a hair behind its start on, no farther than `reach`.
fn hit(rail: &[Point], from: Point, way: Way, reach: f64, meter: &mut Meter) -> Result<Option<Point>, Exhausted> {
    let mut best: Option<f64> = None;
    for pair in rail.windows(2) {
        meter.charge(1)?;
        let &[a, b] = pair else { continue };
        let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
        let across = way.0 * dy - way.1 * dx;
        if across.abs() < 1e-12 {
            continue;
        }
        let (ax, ay) = (a.x() - from.x(), a.y() - from.y());
        let (t, u) = ((ax * dy - ay * dx) / across, (ax * way.1 - ay * way.0) / across);
        if (-1e-6..=1.0 + 1e-6).contains(&u) && (-1e-6..=reach).contains(&t) && best.is_none_or(|b| t < b) {
            best = Some(t);
        }
    }
    Ok(best.and_then(|t| shifted(from, way, t)))
}

/// A corner's work on the 2 rails: which rail is inside, the stretches of each it replaces, what with, and its rungs.
struct Cut {
    inner: usize,
    /// The stretch of the inner rail replaced, and the points that replace it.
    inside: ([f64; 2], Vec<Point>),
    /// The same of the outer rail, when it changes.
    outside: Option<([f64; 2], Vec<Point>)>,
    /// The stretch of the outer rail whose rungs these replace.
    over: [f64; 2],
    rungs: Vec<[Point; 2]>,
}

/// The inner corner of `rails` at `corner`: the rail, and how far along it. The sharpest turn of either rail inside
/// the corner, near where 2 straight sides' inner edges meet.
fn inner_corner(rails: &[Along; 2], corner: Corner, half: f64, meter: &mut Meter) -> Result<Option<(usize, f64, Point)>, Exhausted> {
    let deep = half / corner.half_cos;
    let Some(want) = shifted(corner.at, corner.outward, -deep) else { return Ok(None) };
    let mut best: Option<(f64, usize, f64, Point)> = None;
    for (r, rail) in rails.iter().enumerate() {
        for (three, &at) in rail.points.windows(3).zip(rail.at.iter().skip(1)) {
            meter.charge(1)?;
            let &[a, b, c] = three else { continue };
            if b.distance(want) > deep.max(half) || station(b, corner.at, corner.outward) >= 0.0 {
                continue;
            }
            let (Some(into), Some(out)) = (unit(a, b), unit(b, c)) else { continue };
            // The inner rail turns as the line does, sharply.
            let turn = into.0 * out.1 - into.1 * out.0;
            let line_turn = corner.into.0 * corner.out.1 - corner.into.1 * corner.out.0;
            let straight = dot(into, out);
            if turn * line_turn > 0.0 && straight < 0.97 && best.is_none_or(|(s, ..)| straight < s) {
                best = Some((straight, r, at, b));
            }
        }
    }
    Ok(best.map(|(_, r, at, p)| (r, at, p)))
}

/// What `corner` does to `rails`, a column `width` wide along `line` with `join`; why nothing when it can't.
#[allow(clippy::too_many_lines)]
fn cut(rails: &[Along; 2], line: &Along, corner: Corner, (width, join, pull): Drawing, meter: &mut Meter) -> Result<Result<Cut, &'static str>, Exhausted> {
    let (half, c) = (width / 2.0, corner.half_cos);
    let gap = apart(pull, (1.0 - c * c).max(0.0).sqrt());
    let Some((inner, at, foot)) = inner_corner(rails, corner, half, meter)? else { return Ok(Err("its inner edges don't meet")) };
    let [first, second] = rails;
    let (inside, outside) = if inner == 0 { (first, second) } else { (second, first) };
    // The outer edge's farthest point along the bisector, and where the divider ends.
    let (miter, sharp) = match join {
        Join::Miter { .. } => (true, corner.past),
        _ => (false, false),
    };
    let tip = if sharp { (half / c).min(half * c + POINT * width) } else if miter { half / c } else { half };
    let end = if sharp { tip - short() } else { {
        let turned = fan().min(half);
        tip - if miter { (turned / c).min(short()) } else { turned.max(half - (half - turned) / c) }
    } };
    let (Some(end_at), Some(tip_at)) = (shifted(corner.at, corner.outward, end), shifted(corner.at, corner.outward, tip)) else {
        return Ok(Err("a point of it is no number"));
    };
    let Some(way) = unit(foot, end_at).filter(|&w| dot(w, corner.outward) > 0.0) else { return Ok(Err("its divider has no length")) };
    // The outer rail past the miter's limit.
    let (n_in, n_out) = (corner.normal(corner.into), corner.normal(corner.out));
    let mut changed = None;
    let mut edge = outside.points.to_vec();
    if sharp {
        let (Some(a), Some(b)) = (shifted(corner.at, n_in, half), shifted(corner.at, n_out, half)) else { return Ok(Err("a point of it is no number")) };
        let (from, to) = (outside.project(a, meter)?, outside.project(b, meter)?);
        if from >= to {
            return Ok(Err("its sides are too short"));
        }
        let points = vec![a, tip_at, b];
        edge = outside.part(0.0, from);
        edge.extend(points.iter().copied());
        edge.extend(outside.part(to, outside.length()));
        changed = Some(([from, to], points));
    }
    // Each side's rail along the divider.
    let across = (-way.1, way.0);
    let toward = |n: Way| if dot(across, corner.into) < 0.0 { n } else { (-n.0, -n.1) };
    let (in_side, out_side) = (toward(across), toward((-across.0, -across.1)));
    let lean = (1.0 - dot(way, corner.into).powi(2)).max(0.01).sqrt();
    let back = gap / lean;
    if at - back < 0.3 || at + back > inside.length() - 0.3 {
        return Ok(Err("its sides are too short"));
    }
    let (start_in, start_out) = (inside.point(at - back), inside.point(at + back));
    let (Some(end_in), Some(end_out)) = (shifted(end_at, in_side, gap), shifted(end_at, out_side, gap)) else {
        return Ok(Err("a point of it is no number"));
    };
    // The rungs of the 2 sides, each walked from its body to the corner.
    let reach = tip * 2.0 + width;
    let mut sides: [Vec<[Point; 2]>; 2] = [Vec::new(), Vec::new()];
    for (rungs, (going_out, side_way, normal, from, to)) in
        sides.iter_mut().zip([(false, corner.into, n_in, start_in, end_in), (true, corner.out, n_out, start_out, end_out)])
    {
        // Along the side, 0 at the corner and rising past it, whichever way the line runs.
        let ahead = if going_out { (-side_way.0, -side_way.1) } else { side_way };
        let begin = {
            // The foot of the inner corner on the side's own line.
            let mut nearest = station(from, corner.at, ahead);
            let mut distance = f64::INFINITY;
            let mut d = 0.0;
            while d < 4.0 * reach {
                meter.charge(1)?;
                let Some(q) = on_side(line, corner, going_out, d) else { break };
                if q.distance(from) < distance {
                    distance = q.distance(from);
                    nearest = -d;
                }
                d += 0.05;
            }
            nearest.min(0.0)
        };
        let finish = station(to, corner.at, ahead);
        if finish <= begin {
            return Ok(Err("its divider runs back"));
        }
        let steps = ((finish - begin) / SPACING).ceil().max(1.0);
        let spur = [from, to];
        let mut k = 0.0;
        while k <= steps {
            meter.charge(1)?;
            let d = begin + (finish - begin) * k / steps;
            k += 1.0;
            let (q, n) = if d >= 0.0 {
                (shifted(corner.at, ahead, d), normal)
            } else {
                // Square to the line there.
                let (p, r) = (on_side(line, corner, going_out, -d), on_side(line, corner, going_out, -d + WAY_OVER * width));
                let n = p.zip(r).and_then(|(p, r)| unit(r, p)).map_or(normal, |w| if w.1 * normal.0 - w.0 * normal.1 >= 0.0 { (w.1, -w.0) } else { (-w.1, w.0) });
                (on_side(line, corner, going_out, -d), n)
            };
            let Some(q) = q else { continue };
            let inside_at = if k <= 1.0 { Some(from.lerp(to, 0.02)) } else if k > steps { Some(to.lerp(from, 0.02)) } else { hit(&spur, shifted(q, n, half).unwrap_or(q), (-n.0, -n.1), reach, meter)? };
            let Some(i) = inside_at else { continue };
            let Some(o) = hit(&edge, i, n, reach, meter)? else { continue };
            if o.distance(i) > FLAT / 2.0 {
                rungs.push([o, i]);
            }
        }
    }
    let [mut rungs, mut leaving] = sides;
    if rungs.len() < 2 || leaving.len() < 2 {
        return Ok(Err("its sides are too short"));
    }
    leaving.reverse();
    let over = {
        let (a, b) = (rungs.first().map(|r| r[0]), leaving.last().map(|r| r[0]));
        let (Some(a), Some(b)) = (a, b) else { return Ok(Err("its sides are too short")) };
        [outside.project(a, meter)?, outside.project(b, meter)?]
    };
    if over[0] >= over[1] {
        return Ok(Err("its sides are too short"));
    }
    rungs.extend(leaving);
    let rungs = rungs.into_iter().map(|[o, i]| if inner == 0 { [i, o] } else { [o, i] }).collect();
    Ok(Ok(Cut { inner, inside: ([at - back, at + back], vec![start_in, end_in, end_out, start_out]), outside: changed, over, rungs }))
}

/// The point `d` from `corner` back along the side that comes into it, or, `going_out`, on along the side that leaves
/// it. `None` past the line's end.
fn on_side(line: &Along, corner: Corner, going_out: bool, d: f64) -> Option<Point> {
    let at = if going_out { corner.along + d } else { corner.along - d };
    (0.0..=line.length()).contains(&at).then(|| line.point(at))
}

/// Where the line is cut into pieces, one round each corner: on the side between 2 corners, shared by how much of it
/// each corner's inner edge takes. A ring with one corner has a piece without one, its far half. Each piece is its
/// start and end along `line`, which holds a ring twice, and its corner.
fn pieces(corners: &[Corner], total: f64, closed: bool) -> Vec<(f64, f64, Option<Corner>)> {
    let takes = |c: &Corner| (1.0 - c.half_cos * c.half_cos).max(0.0).sqrt() / c.half_cos;
    let (Some(first), Some(last)) = (corners.first(), corners.last()) else { return Vec::new() };
    let moved = |c: &Corner, by: f64| Corner { along: c.along + by, ..*c };
    if closed && corners.len() == 1 {
        let at = first.along + total / 4.0;
        return vec![(at - total / 2.0, at, Some(*first)), (at, at + total / 2.0, None)]
            .into_iter()
            .map(|(a, b, c)| if at < total / 2.0 { (a + total, b + total, c.map(|c| moved(&c, total))) } else { (a, b, c) })
            .collect();
    }
    let between = |a: &Corner, b: &Corner| a.along + (b.along - a.along) * takes(a) / (takes(a) + takes(b));
    let mut list = Vec::new();
    let mut from = if closed { between(&moved(last, -total), first) } else { 0.0 };
    for (k, corner) in corners.iter().enumerate() {
        let to = match corners.get(k + 1) {
            Some(next) => between(corner, next),
            None if closed => between(corner, &moved(first, total)),
            None => total,
        };
        list.push((from, to, Some(*corner)));
        from = to;
    }
    // A ring's line is held twice: no piece starts before its first point.
    if closed { list.into_iter().map(|(a, b, c)| if a < 0.0 { (a + total, b + total, c.map(|c| moved(&c, total))) } else { (a, b, c) }).collect() } else { list }
}

/// A column's 2 rails and its rungs.
type Drawn = ([Vec<Point>; 2], Vec<[Point; 2]>);

/// The column of `line`'s first subpath, whose rails and rungs on main are `found`, drawn with its sharp corners
/// mitred; what is said of the corners left as they were goes to `said`. `None` when it has no such corner or none could be
/// cut.
pub(super) fn mitred(id: &ElementId, line: &Path, found: &Satin, (style, pull): (Style, f64), said: &mut Vec<Diagnostic>, meter: &mut Meter) -> Result<Option<Path>, Exhausted> {
    let Some(subpath) = line.subpaths.first() else { return Ok(None) };
    let drawing = (style.width.get(), style.join, pull);
    let mut points = stroke::flattened(subpath, meter)?;
    points.dedup_by(|a, b| a.distance(*b) < 1e-6);
    if subpath.closed && points.first().zip(points.last()).is_some_and(|(a, b)| a.distance(*b) > 1e-6) {
        points.extend(points.first().copied());
    }
    let (corners, total) = {
        let line = Along::new(&points, meter)?;
        (corners(&line, subpath.closed, drawing, meter)?, line.length())
    };
    if corners.is_empty() {
        return Ok(None);
    }
    if subpath.closed {
        let again: Vec<Point> = points.iter().skip(1).copied().collect();
        points.extend(again);
    }
    let line = Along::new(&points, meter)?;
    dump("line", &points);
    let mut list = pieces(&corners, total, subpath.closed);
    // A piece ends inside one of the line's segments, where its rails and the next one's end square to the same way.
    let inside = |at: f64| {
        let k = line.at.partition_point(|a| *a <= at).clamp(1, line.at.len().saturating_sub(1).max(1));
        match (line.at.get(k - 1), line.at.get(k)) {
            (Some(&a), Some(&b)) if at > 1e-9 && at < line.length() - 1e-9 && (at - a).min(b - at) < 0.3 => at.clamp(a + 0.3_f64.min((b - a) / 2.0), b - 0.3_f64.min((b - a) / 2.0)),
            _ => at,
        }
    };
    for (from, to, _) in &mut list {
        (*from, *to) = (inside(*from), inside(*to));
    }
    // A ring starts on the side main starts it on.
    if let (true, [Some(&a), Some(&b)]) = (subpath.closed, [found.rails[0].first(), found.rails[1].first()]) {
        let at = line.project(a.lerp(b, 0.5), meter)?;
        let far = |x: f64| { let d = (x - at).abs() % total; d.min(total - d) };
        let k = list.iter().enumerate().min_by(|(_, p), (_, q)| far(p.0).total_cmp(&far(q.0))).map_or(0, |(k, _)| k);
        list.rotate_left(k);
    }
    let width = style.width.get();
    let mut left: Vec<&'static str> = Vec::new();
    let mut whole: Drawn = ([Vec::new(), Vec::new()], Vec::new());
    for (k, (from, to, corner)) in list.into_iter().enumerate() {
        let piece = line.part(from, to);
        let made = rails_and_rungs(&piece, false, width, style.join, meter)?.filter(|made| made.left_out == 0);
        let Some(made) = made else {
            left.resize(corners.len(), "its sides are too short");
            break;
        };
        let mut drawn = (made.rails, made.rungs);
        if let Some(corner) = corner {
            let along = Along::new(&piece, meter)?;
            let corner = Corner { along: corner.along - from, ..corner };
            match cornered(&drawn, &along, corner, drawing, meter)? {
                Ok(done) => drawn = done,
                Err(why) => {
                    dump(why, &[corner.at]);
                    left.push(why);
                }
            }
        }
        if k > 0
            && let (Some(&a), Some(&b)) = (drawn.0[0].first(), drawn.0[1].first())
        {
            whole.1.push([a, b]);
        }
        for (rail, part) in whole.0.iter_mut().zip(drawn.0) {
            // The pieces meet where the line is cut: a hair of rail between them would kink it.
            if rail.last().zip(part.first()).is_some_and(|(a, b): (&Point, &Point)| a.distance(*b) < 0.05) {
                rail.pop();
            }
            rail.extend(part);
        }
        whole.1.extend(drawn.1);
    }
    let count = corners.len() - left.len();
    let mut made = None;
    if count > 0 {
        if subpath.closed {
            for rail in &mut whole.0 {
                let first = rail.first().copied();
                if let (Some(first), Some(last)) = (first, rail.last_mut()) {
                    *last = first;
                }
            }
        }
        dump("made0", &whole.0[0]);
        dump("made1", &whole.0[1]);
        dump("rungs", &whole.1.concat());
        if std::env::var("SC_X_BC_DUMP").is_ok()
            && let Some((column, _)) = crate::generators::satin::drawn::drawing(whole.0.clone(), whole.1.clone(), [0.0, 0.0])
        {
            eprintln!("SAID {:?}", crate::normalize::satin::recognize(&column.path(), meter)?.warnings);
        }
        made = from_rails(whole.0, whole.1, [0.0, 0.0], meter)?.ok().map(|column| column.path());
        if made.is_none() {
            left.push("the column would be read back with other rails");
        }
    }
    if let Some(why) = left.last() {
        let kept = if made.is_some() { left.len() } else { corners.len() };
        let message = format!("{kept} of the {} sharp corners of this satin line sew round in a fan, not mitred: {why}.", corners.len());
        said.push(Diagnostic::new(Code::SatinCornerFanned, message).with_element(id.clone()));
    }
    Ok(made)
}

/// A piece's rails and rungs `drawn` with its `corner` cut.
fn cornered((rails, rungs): &Drawn, line: &Along, corner: Corner, style: Drawing, meter: &mut Meter) -> Result<Result<Drawn, &'static str>, Exhausted> {
    /// A rung nearer the corner's own than this goes, in millimetres along a rail.
    const NEAR: f64 = 0.4;
    let [a, b] = rails;
    let rails = [Along::new(a, meter)?, Along::new(b, meter)?];
    let made = match cut(&rails, line, corner, style, meter)? {
        Ok(made) => made,
        Err(why) => return Ok(Err(why)),
    };
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for &rung in rungs {
        let mut place = [0.0; 2];
        for ((at, rail), p) in place.iter_mut().zip(&rails).zip(rung) {
            *at = rail.project(p, meter)?;
        }
        let ends = [0, 1].map(|k| if k == made.inner { made.inside.0 } else { made.over });
        if place.iter().zip(&ends).all(|(at, [from, _])| *at < from - NEAR) {
            before.push(rung);
        } else if place.iter().zip(&ends).all(|(at, [_, to])| *at > to + NEAR) {
            after.push(rung);
        }
    }
    before.extend(made.rungs);
    before.extend(after);
    let mut out = [Vec::new(), Vec::new()];
    for (k, (out, rail)) in out.iter_mut().zip(&rails).enumerate() {
        match if k == made.inner { Some(&made.inside) } else { made.outside.as_ref() } {
            Some(([from, to], points)) => {
                out.extend(rail.part(0.0, *from));
                out.extend(points.iter().copied());
                out.extend(rail.part(*to, rail.length()));
            }
            None => out.extend(rail.points.iter().copied()),
        }
        out.dedup_by(|a, b| a.distance(*b) < 1e-6);
    }
    Ok(Ok((out, before)))
}
