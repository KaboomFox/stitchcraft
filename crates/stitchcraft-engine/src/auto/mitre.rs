//! A satin line's sharp corners sewn mitred in its one column (`REQ-AUTO-233`), and the end of a closed one
//! (`REQ-AUTO-234`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › A line's corners. Round a sharp corner a satin column's
//! stitches fan: its outer edge is far longer than its inner one, so they lean and lie open outside and crowd
//! inside. Here the column stays one column, with no more starts, ties or jumps than it had, and only its rails
//! change. At each point where the line turns by 29° or more ([`LEAST_TURN_COS`]), the inner rail runs out along
//! the corner's **divider**, from the inner corner to [`SHORT`] of the outer edge, and back. Rungs square to each
//! side, from the outer edge to the divider, keep the stitches square to their side as they shorten into the
//! corner. The outer rail is the painted edge as the stroke's join draws it, but for a miter past its limit,
//! which runs from its bevel to a point one width past it.
//!
//! The line is cut into pieces, one round each corner ([`pieces`]), each piece's rails are made as the satin
//! column makes a whole line's, its corner is cut into them ([`cornered`]), and the pieces are joined again. A
//! line one of whose corners can't be made is tried once more, [`Try::Tight`], for sides hardly long enough: each
//! rail is cut where its own corner needs it, the divider's 2 rails lie closer together, and rungs that would
//! cross are left out. When that fails too the line sews as without the rule, and `SC-W0219` says why.
//!
//! Every step costs a unit of work, the column's being part of the work of digitizing its shape.

use std::cmp::Ordering;

use stitchcraft_core::math::hypot;
use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Meter, Point};
use stitchcraft_params::ParamSet;

use super::ends::{Rails, Way, dot, unit};
use super::params::AutoParams;
use super::{Style, letters};
use crate::design::{Join, Path};
use crate::generators::satin::drawn::{REACH, from_rails};
use crate::generators::satin::{BEND_OPEN, CLOSED_BENDS, EVEN_ZIGZAG, MITRED_CORNERS, PUSH_COMPENSATION, ROUND_OUTSIDE, SHARP_OUTSIDE};
use crate::normalize::along::Along;
use crate::normalize::centre_line::rails_and_rungs;
use crate::normalize::satin::shared;
use crate::normalize::stroke;

/// The cosine of 29°, the least turn that is a corner: below it a column's fan leans and opens too little to see.
const LEAST_TURN_COS: f64 = 0.874_619_707_139_395_7;

/// How far short of the outer edge a divider ends, and of its start a closed column ends, in millimetres: the
/// machine's shortest stitch. Nearer, the last stitches of both sides would meet in one hole.
const SHORT: f64 = 0.3;

/// How far past the divider the stitches of each side reach, in millimetres, so that no cloth shows along it.
const OVERLAP: f64 = 0.2;

/// How near each other, in millimetres, the divider's 2 rails may lie on either side of it. A rung reaches a
/// hundredth of its length past the points it pairs ([`REACH`]), and must not meet the other side's rail.
const LEAST_APART: f64 = 0.05;

/// How far past its bevel a miter past its limit comes to a point, in stroke widths.
const POINT_PAST: f64 = 1.0;

/// Over how much of a side, in stroke widths, its way at a corner is taken: a drawn curve can turn sharply in
/// its last hair.
const WAY_OVER: f64 = 0.25;

/// How far apart the rungs of a corner lie along its sides, in millimetres.
const SPACING: f64 = 0.5;

/// The shortest rung of a corner, in millimetres: half the shortest stitch.
const LEAST_RUNG: f64 = 0.15;

/// How far a rung of the line itself stays from a corner's own, in millimetres along a rail.
const CLEAR: f64 = 0.4;

/// The least cosine of half a corner's turn, 179.9°: a line that turns more folds back on itself, and its 2 sides
/// have no divider.
const LEAST_COS: f64 = 1e-3;

/// Why a line whose sides leave no room for a corner isn't mitred.
const NO_ROOM: &str = "its sides are too short";

/// Why a line with a point that reaches past every number isn't mitred.
const NO_NUMBER: &str = "a point of it lies too far out";

/// Why a line stops being mitred: its work is spent, or a corner of it can't be made.
enum Halt {
    Spent(Exhausted),
    Cant(&'static str),
}

impl From<Exhausted> for Halt {
    fn from(spent: Exhausted) -> Halt {
        Halt::Spent(spent)
    }
}

/// How a line is tried: as its corners are best sewn, then for sides hardly long enough.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Try {
    Measured,
    Tight,
}

/// The line of a stroke, and how it is drawn.
struct Line<'a> {
    /// Its points. A closed line's are held twice, so that a piece may run past its start.
    along: Along<'a>,
    /// Its length, once round when it is closed.
    total: f64,
    /// Where along it a closed line's column starts.
    start: Option<f64>,
    width: f64,
    join: Join,
    /// Its column's pull compensation on each side, in millimetres.
    pull: f64,
}

/// A sharp corner of a line.
#[derive(Clone, Copy)]
struct Corner {
    at: Point,
    /// How far along the line it lies.
    along: f64,
    /// The way into it and the way out of it.
    ways: [Way; 2],
    /// The way to its outside, along its bisector.
    outward: Way,
    /// The cosine and the sine of half its turn.
    cos: f64,
    sin: f64,
    /// Whether a miter there is past its limit.
    past: bool,
}

impl Corner {
    /// This corner, `by` farther along the line.
    fn moved(self, by: f64) -> Corner {
        Corner { along: self.along + by, ..self }
    }

    /// The rail inside it: the second, on the left of the line in y-up axes, when it turns left.
    fn inner(self) -> usize {
        let [into, out] = self.ways;
        usize::from(into.0 * out.1 - into.1 * out.0 >= 0.0)
    }

    /// The way square to `way` toward its outside.
    fn normal(self, way: Way) -> Way {
        if dot((-way.1, way.0), self.outward) >= 0.0 { (-way.1, way.0) } else { (way.1, -way.0) }
    }
}

/// Where a piece of the line starts or ends along it, on each rail.
type Ends = [f64; 2];

/// A piece of the line: where it starts and ends, and its corner. A ring with one corner has a piece without one.
type Piece = (Ends, Ends, Option<Corner>);

/// What becomes of a line's corners.
struct Mitred {
    /// Its column, drawn with rails and rungs; `None` when it has no sharp corner or one can't be made, and the
    /// line sews as without the rule.
    path: Option<Path>,
    /// Whether its column, when closed, stops [`SHORT`] of its start. One made at the second try, or whose corner
    /// can't be made, may start leaning, its rails close to a divider: it keeps its last stitches on its first.
    stops_short: bool,
    /// `SC-W0219`, when a corner can't be made.
    said: Option<Diagnostic>,
}

/// The column of the stroke `id` drawn with `style` along the first subpath of `line`, whose column without the rule has
/// the rails `rails`: its path with its corners mitred ([`mitred`]), and why not when one can't be. Sets the settings
/// of the column in `params`, but those the stroke sets, `own`, and none with `auto_mitred_corners` off: its bends closed outside (`REQ-AUTO-235`), its end short of
/// its start (`REQ-AUTO-234`), and what lies outside its corners.
pub(super) fn sewn(
    (id, line): (&ElementId, &Path),
    rails: &[Vec<Point>; 2],
    style: Style,
    (rules, own): (&AutoParams, &ParamSet),
    params: &mut ParamSet,
    meter: &mut Meter,
) -> Result<(Option<Path>, Option<Diagnostic>), Exhausted> {
    if !rules.auto_mitred_corners {
        return Ok((None, None));
    }
    if params.get(CLOSED_BENDS).is_none() {
        params.set(CLOSED_BENDS, "true");
    }
    // Closed, they don't open as the rules' other columns do, but over a fill, which `ground` finds (`REQ-AUTO-236`).
    if own.get(BEND_OPEN).is_none() && params.get(CLOSED_BENDS) == Some("true") {
        params.remove(BEND_OPEN);
    }
    let Mitred { path, stops_short, said } = mitred(id, line, rails, (style, letters::own_pull(style.width.get(), rules)), meter)?;
    // A closed column's last stitches keep off its first. An even zigzag has none there.
    let closed = line.subpaths.first().is_some_and(|subpath| subpath.closed);
    if closed && stops_short && params.get(EVEN_ZIGZAG) != Some("true") && params.get(PUSH_COMPENSATION).is_none() {
        params.set(PUSH_COMPENSATION, format!("0 {SHORT}").as_str());
    }
    if path.is_some() {
        params.set(MITRED_CORNERS, if matches!(style.join, Join::Miter { .. }) { SHARP_OUTSIDE } else { ROUND_OUTSIDE });
    }
    Ok((path, said))
}

/// The first subpath of `line` as one column with its sharp corners mitred, for the stroke `id` drawn with
/// `style` and `pull` compensation, whose column without the rule has the rails `rails`.
fn mitred(id: &ElementId, line: &Path, rails: &[Vec<Point>; 2], (style, pull): (Style, f64), meter: &mut Meter) -> Result<Mitred, Exhausted> {
    let none = Mitred { path: None, stops_short: true, said: None };
    let Some(subpath) = line.subpaths.first() else { return Ok(none) };
    let mut points = stroke::flattened(subpath, meter)?;
    points.dedup_by(|a, b| same(*a, *b));
    if subpath.closed {
        // Its points end where they start: round twice, and back at its start.
        points.extend(points.iter().skip(1).copied().collect::<Vec<_>>());
    }
    let along = Along::new(&points, meter)?;
    let (total, start) = match (subpath.closed, rails[0].first(), rails[1].first()) {
        (true, Some(a), Some(b)) => (along.length() / 2.0, Some(along.project(a.lerp(*b, 0.5), meter)?)),
        _ => (along.length(), None),
    };
    let line = Line { along, total, start, width: style.width.get(), join: style.join, pull };
    let found = corners(&line, meter)?;
    if found.is_empty() {
        return Ok(none);
    }
    let folded = found.iter().any(|corner| corner.cos <= LEAST_COS);
    let mut why = "it turns back on itself";
    for tried in if folded { &[][..] } else { &[Try::Measured, Try::Tight] } {
        match column(&line, &found, *tried, meter) {
            Ok(path) => return Ok(Mitred { path: Some(path), stops_short: *tried == Try::Measured, said: None }),
            Err(Halt::Spent(spent)) => return Err(spent),
            Err(Halt::Cant(reason)) => why = reason,
        }
    }
    let message =
        format!("The sharp corners of this satin line can't be sewn mitred in one column: {why}. They sew as with `auto_mitred_corners` off.");
    Ok(Mitred { stops_short: false, said: Some(Diagnostic::new(Code::SatinCornerNotMitred, message).with_element(id.clone())), ..none })
}

/// Whether `a` and `b` are one point but for rounding.
fn same(a: Point, b: Point) -> bool {
    a.distance(b) <= 1e-6
}

/// Whether a line that comes in the way `into` and goes out the way `out` turns sharply there.
fn turns(into: Way, out: Way) -> bool {
    dot(into, out) <= LEAST_TURN_COS
}

/// The sharp corners of `line`, in order along it.
fn corners(line: &Line, meter: &mut Meter) -> Result<Vec<Corner>, Exhausted> {
    let (along, closed) = (&line.along, line.start.is_some());
    // A closed line's corners are those of its first time round, its start's at its end.
    let own = if closed { along.points.len() / 2 } else { along.points.len() };
    let mut found = Vec::new();
    for (three, &at) in along.points.windows(3).zip(along.at.iter().skip(1)).take(own) {
        meter.charge(1)?;
        let &[a, b, c] = three else { continue };
        let Some((into, out)) = unit(a, b).zip(unit(b, c)).filter(|(into, out)| turns(*into, *out)) else { continue };
        let half_cos = |into: Way, out: Way| hypot(into.0 + out.0, into.1 + out.1) / 2.0;
        let past = matches!(line.join, Join::Miter { limit } if half_cos(into, out) * limit < 1.0);
        let stretch = WAY_OVER * line.width;
        // A closed line goes on before its start.
        let before = at - stretch;
        let before = if closed && before.is_sign_negative() { before + line.total } else { before };
        let (into, out) = (unit(along.point(before), b).unwrap_or(into), unit(b, along.point(at + stretch)).unwrap_or(out));
        let (cos, outward) = (half_cos(into, out), unit(Point::ORIGIN, Point::new(into.0 - out.0, into.1 - out.1).unwrap_or(Point::ORIGIN)));
        if let Some(outward) = outward.filter(|_| turns(into, out)) {
            found.push(Corner { at: b, along: at, ways: [into, out], outward, cos, sin: (1.0 - cos * cos).max(0.0).sqrt(), past });
        }
    }
    Ok(found)
}

/// The column of `line` with its `corners` mitred as `tried` says.
fn column(line: &Line, corners: &[Corner], tried: Try, meter: &mut Meter) -> Result<Path, Halt> {
    let (rails, mut rungs) = joined(line, corners, tried, meter)?;
    if tried == Try::Tight {
        rungs = clear(&rails, rungs, meter)?;
    }
    from_rails(rails, rungs, [0.0, 0.0], meter)?.map(|column| column.path()).map_err(|_| Halt::Cant("its rails would cross"))
}

/// The rails and rungs of the pieces of `line`, one round each of its `corners`, one after the other.
fn joined(line: &Line, corners: &[Corner], tried: Try, meter: &mut Meter) -> Result<Rails, Halt> {
    let (mut rails, mut rungs) = ([Vec::new(), Vec::new()], Vec::new());
    for piece in pieces(line, corners, tried) {
        let (part, part_rungs) = made(line, piece, tried, meter)?;
        // A rung where the piece meets the one before it.
        if let (Some(&a), Some(&b), false) = (part[0].first(), part[1].first(), rails[0].is_empty()) {
            rungs.push([a, b]);
        }
        for (rail, part) in rails.iter_mut().zip(part) {
            // The pieces meet where the line is cut: a hair of rail between them would kink it.
            if rail.last().zip(part.first()).is_some_and(|(a, b): (&Point, &Point)| a.distance(*b) <= LEAST_APART) {
                rail.pop();
            }
            rail.extend(part);
        }
        rungs.extend(part_rungs);
    }
    if line.start.is_some() {
        for rail in &mut rails {
            if let (Some(first), Some(last)) = (rail.first().copied(), rail.last_mut()) {
                *last = first;
            }
        }
    }
    Ok((rails, rungs))
}

/// Where `line` is cut into pieces, one round each of its `corners`, in the order they are sewn: a closed line's
/// from the piece that starts nearest its start.
fn pieces(line: &Line, corners: &[Corner], tried: Try) -> Vec<Piece> {
    let (total, half) = (line.total, line.width / 2.0);
    let (Some(first), Some(last)) = (corners.first(), corners.last()) else { return Vec::new() };
    let mut list: Vec<Piece> = Vec::with_capacity(corners.len() + 1);
    if line.start.is_some() && corners.len() == 1 {
        let [before, after] = [first.along - total / 4.0, first.along + total / 4.0];
        list.extend([([before; 2], [after; 2], Some(*first)), ([after; 2], [before + total; 2], None)]);
    } else {
        let cut = |a: &Corner, b: &Corner| if tried == Try::Tight { cut_apart(a, b, half) } else { [cut_between(a, b); 2] };
        let mut from = if line.start.is_some() { cut(&last.moved(-total), first) } else { [0.0; 2] };
        for (k, corner) in corners.iter().enumerate() {
            let to = match corners.get(k + 1) {
                Some(next) => cut(corner, next),
                None if line.start.is_some() => cut(corner, &first.moved(total)),
                None => [total; 2],
            };
            list.push((from, to, Some(*corner)));
            from = to;
        }
    }
    for (from, to, corner) in &mut list {
        // A closed line is held twice: no piece starts before its first point.
        if from[0].min(from[1]) < 0.0 {
            (*from, *to, *corner) = (from.map(|at| at + total), to.map(|at| at + total), corner.map(|c| c.moved(total)));
        }
        (*from, *to) = (from.map(|at| off_nodes(line, at, tried)), to.map(|at| off_nodes(line, at, tried)));
    }
    if let Some(start) = line.start {
        let far = |piece: &Piece| {
            let d = (piece.0[0] - start).abs() % total;
            d.min(total - d)
        };
        let nearest = list.iter().enumerate().min_by(|(_, p), (_, q)| far(p).total_cmp(&far(q))).map_or(0, |(k, _)| k);
        list.rotate_left(nearest);
    }
    list
}

/// Where the line is cut between the corners `a` and `b`: the side shared by how much of it each one's inner edge
/// takes, the tangent of half its turn.
fn cut_between(a: &Corner, b: &Corner) -> f64 {
    let [one, other] = [a, b].map(|c| c.sin / c.cos);
    a.along + (b.along - a.along) * one / (one + other)
}

/// Where each rail is cut between the corners `a` and `b` of a line `2 * half` wide, on a side hardly long enough:
/// in the middle of what they leave free. Where a corner needs more of one rail than the next leaves on the other,
/// the 2 rails are cut apart, the column leaning between them.
fn cut_apart(a: &Corner, b: &Corner, half: f64) -> Ends {
    /// What a corner leaves free past its inner corner and its divider's rail, and what it takes of the other rail.
    const FREE: [f64; 2] = [0.12, 0.1];
    let long = b.along - a.along;
    let needs = |c: &Corner, rail: usize| if c.inner() == rail { (half * c.sin + LEAST_APART) / c.cos + FREE[0] } else { FREE[1] };
    // On each rail, how far from `a` the cut may lie.
    let [p, q] = [0, 1].map(|rail| {
        let (low, high) = (needs(a, rail), long - needs(b, rail));
        if low <= high { [low, high] } else { [long * low / (low + long - high); 2] }
    });
    let (low, high) = (p[0].max(q[0]), p[1].min(q[1]));
    let cuts = if low <= high {
        [f64::midpoint(low, high); 2]
    } else if p[0] >= q[1] {
        [p[0], q[1]]
    } else {
        [p[1], q[0]]
    };
    cuts.map(|cut| a.along + cut)
}

/// The place `at` along `line`, moved inside the segment it lies on when it lies near the segment's end, so that the
/// rails of the piece that ends there and of the next one's end square to the same way. An open line's start and end stay.
fn off_nodes(line: &Line, at: f64, tried: Try) -> f64 {
    if line.start.is_none() && at <= 0.0 {
        return at;
    }
    let k = line.along.at.partition_point(|node| *node <= at);
    match (k.checked_sub(1).and_then(|k| line.along.at.get(k)), line.along.at.get(k)) {
        (Some(&a), Some(&b)) => {
            let off = if tried == Try::Tight { LEAST_APART } else { SHORT }.min((b - a) / 2.0);
            at.max(a + off).min(b - off)
        }
        _ => at,
    }
}

/// The rails and rungs of one piece of `line`, with its corner mitred.
fn made(line: &Line, (from, to, corner): Piece, tried: Try, meter: &mut Meter) -> Result<Rails, Halt> {
    let (first, last) = (from[0].min(from[1]), to[0].max(to[1]));
    meter.charge(u64::try_from(line.along.points.len()).unwrap_or(u64::MAX))?;
    let piece = line.along.part(first, last);
    let whole = rails_and_rungs(&piece, false, line.width, line.join, meter)?.filter(|made| made.left_out == 0);
    let Some(whole) = whole else { return Err(Halt::Cant("it turns too tightly for its width")) };
    let mut drawn = (whole.rails, whole.rungs);
    if [from, to].iter().any(|[first, second]| first != second) {
        drawn = trimmed(drawn, line, [from, to], meter)?;
    }
    let Some(corner) = corner else { return Ok(drawn) };
    cornered(&drawn, &Along::new(&piece, meter)?, corner.moved(-first), line, tried, meter)
}

/// A piece's rails and rungs with each rail cut to where the piece starts and ends on it, `ends` along `line`, and
/// without the rungs that reach past.
fn trimmed((rails, mut rungs): Rails, line: &Line, ends: [Ends; 2], meter: &mut Meter) -> Result<Rails, Halt> {
    let [from, to] = ends;
    let mut out = [Vec::new(), Vec::new()];
    for (k, ((out, rail), (from, to))) in out.iter_mut().zip(&rails).zip(from.into_iter().zip(to)).enumerate() {
        let along = Along::new(rail, meter)?;
        let (a, b) = (along.project(line.along.point(from), meter)?, along.project(line.along.point(to), meter)?);
        if a >= b {
            return Err(Halt::Cant(NO_ROOM));
        }
        *out = along.part(a, b);
        let mut kept = Vec::with_capacity(rungs.len());
        for rung in rungs {
            let at = along.project(if k == 0 { rung[0] } else { rung[1] }, meter)?;
            if (a + 0.1..=b - 0.1).contains(&at) {
                kept.push(rung);
            }
        }
        rungs = kept;
    }
    Ok((out, rungs))
}

/// `p` moved `by` along `way`.
fn shifted(p: Point, way: Way, by: f64) -> Result<Point, Halt> {
    Point::new(p.x() + way.0 * by, p.y() + way.1 * by).map_err(|_| Halt::Cant(NO_NUMBER))
}

/// How far along `way` from `from` the point `p` lies.
fn station(p: Point, from: Point, way: Way) -> f64 {
    (p.x() - from.x()) * way.0 + (p.y() - from.y()) * way.1
}

/// The point of `rail` nearest `from` on the way `way`, no farther than `reach`.
fn hit(rail: &[Point], from: Point, way: Way, reach: f64, meter: &mut Meter) -> Result<Option<Point>, Halt> {
    let to = shifted(from, way, reach)?;
    let mut nearest: Option<Point> = None;
    for side in rail.windows(2) {
        meter.charge(1)?;
        let &[a, b] = side else { continue };
        for on in shared(from, to, a, b) {
            if nearest.is_none_or(|before| from.distance(on) <= from.distance(before)) {
                nearest = Some(on);
            }
        }
    }
    Ok(nearest)
}

/// How far along the inner rail `rail` of a line `2 * half` wide its corner lies inside `corner`, and where: the
/// sharpest turn, the way the line turns, near where 2 straight sides' inner edges meet.
fn inner_corner(rail: &Along, corner: Corner, half: f64, meter: &mut Meter) -> Result<(f64, Point), Halt> {
    /// The cosine of 14°: a gentler turn of the rail is a bend of a side.
    const BEND: f64 = 0.97;
    let deep = half / corner.cos;
    let want = shifted(corner.at, corner.outward, -deep)?;
    meter.charge(u64::try_from(rail.points.len()).unwrap_or(u64::MAX))?;
    let bends = rail.points.windows(3).zip(rail.at.iter().skip(1)).filter_map(|(three, &at)| {
        let &[a, b, c] = three else { return None };
        let (into, out) = (unit(a, b)?, unit(b, c)?);
        let as_line = dot((into.0 - out.0, into.1 - out.1), corner.outward) >= 0.0;
        let near = b.distance(want) <= deep && station(b, corner.at, corner.outward) <= 0.0;
        let straight = dot(into, out);
        (as_line && near && straight <= BEND).then_some((straight, at, b))
    });
    bends.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at, b)| (at, b)).ok_or(Halt::Cant(NO_ROOM))
}

/// How far a corner's parts reach along its bisector and across it, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Depths {
    /// How far out the outer edge reaches.
    tip: f64,
    /// How far out the divider ends.
    end: f64,
    /// How far from the divider each of its 2 rails lies.
    gap: f64,
    /// How much of the inner rail stays before and after the divider's.
    room: f64,
    /// Farther than any rung there is long.
    reach: f64,
}

impl Depths {
    /// Those of `corner` of `line`, tried as `tried` says.
    fn of(corner: Corner, line: &Line, tried: Try) -> Depths {
        let (half, cos, sin) = (line.width / 2.0, corner.cos, corner.sin);
        let bevel = half * cos;
        let miter = matches!(line.join, Join::Miter { .. });
        let tip = match line.join {
            Join::Miter { .. } if corner.past => (half / cos).min(bevel + POINT_PAST * line.width),
            Join::Miter { .. } => half / cos,
            Join::Round => half,
            Join::Bevel => bevel,
        };
        let (gap, room) = if tried == Try::Tight { (LEAST_APART, 0.1) } else { ((line.pull * sin - OVERLAP).max(LEAST_APART), SHORT) };
        let mut end = tip - SHORT;
        if tried == Try::Tight && miter {
            // Where the 2 outer edges close in on the tip, the divider's 2 rails need room between them.
            end = end.min(tip - (gap + 0.1) * (tip - bevel) / (half * sin));
        }
        Depths { tip, end, gap, room, reach: 2.0 * tip + line.width }
    }
}

/// Whether the inner rail, `long` in all, leaves `room` before and after a divider that takes `back` of it to each side
/// of `at`.
fn fits(at: f64, back: f64, long: f64, room: f64) -> bool {
    at - back >= room && long - at - back >= room
}

/// Where a rung of the line lies that meets the corner's outer rail and its inner rail at `places`, the corner's own rungs
/// taking those from `first` to `last`: before them, after them, or `None` nearer than [`CLEAR`].
fn beside(places: Ends, first: Ends, last: Ends) -> Option<Ordering> {
    if places.iter().zip(first).all(|(at, first)| *at <= first - CLEAR) {
        Some(Ordering::Less)
    } else if places.iter().zip(last).all(|(at, last)| *at >= last + CLEAR) {
        Some(Ordering::Greater)
    } else {
        None
    }
}

/// The rails and rungs `drawn` of a piece whose line is `piece`, with its `corner` mitred.
fn cornered((rails, rungs): &Rails, piece: &Along, corner: Corner, line: &Line, tried: Try, meter: &mut Meter) -> Result<Rails, Halt> {
    let half = line.width / 2.0;
    let [first, second] = rails;
    let (inner, outer) = if corner.inner() == 0 { (first, second) } else { (second, first) };
    let (inner, outer) = (Along::new(inner, meter)?, Along::new(outer, meter)?);
    let (at, foot) = inner_corner(&inner, corner, half, meter)?;
    let Depths { tip, end, gap, room, reach } = Depths::of(corner, line, tried);
    let end = shifted(corner.at, corner.outward, end)?;
    let way = unit(foot, end).filter(|&way| dot(way, corner.outward) >= 0.0).ok_or(Halt::Cant(NO_ROOM))?;
    // The outer rail, with the point of a miter past its limit.
    let normals = corner.ways.map(|way| corner.normal(way));
    let mut edge = outer.points.to_vec();
    if corner.past {
        let [a, b] = [shifted(corner.at, normals[0], half)?, shifted(corner.at, normals[1], half)?];
        let (from, to) = (outer.project(a, meter)?, outer.project(b, meter)?);
        if from >= to {
            return Err(Halt::Cant(NO_ROOM));
        }
        edge = [outer.part(0.0, from), vec![a, shifted(corner.at, corner.outward, tip)?, b], outer.part(to, outer.length())].concat();
        edge.dedup_by(|a, b| same(*a, *b));
    }
    // The inner rail, out along the divider on the side it comes from and back on the other.
    let along = dot(way, corner.ways[0]);
    let back = gap / (1.0 - along * along).max(0.01).sqrt();
    if !fits(at, back, inner.length(), room) {
        return Err(Halt::Cant(NO_ROOM));
    }
    let across = if dot((-way.1, way.0), corner.ways[0]) <= 0.0 { (-way.1, way.0) } else { (way.1, -way.0) };
    let out = [inner.point(at - back), shifted(end, across, gap)?];
    let home = [inner.point(at + back), shifted(end, across, -gap)?];
    let spurred = {
        let mut rail = inner.part(0.0, at - back);
        rail.extend([out[1], home[1], home[0]]);
        rail.extend(inner.part(at + back, inner.length()).into_iter().skip(1));
        rail.dedup_by(|a, b| same(*a, *b));
        rail
    };
    // Each side's rungs, from its body to the corner.
    let away = [reversed(&piece.part(0.0, corner.along)), piece.part(corner.along, piece.length())];
    let ahead = [corner.ways[0], (-corner.ways[1].0, -corner.ways[1].1)];
    let mut own = side_rungs(&away[0], (corner.at, ahead[0], normals[0]), out, &edge, (line.width, reach), meter)?;
    let leaving = side_rungs(&away[1], (corner.at, ahead[1], normals[1]), home, &edge, (line.width, reach), meter)?;
    own.extend(leaving.into_iter().rev());
    // The line's own rungs clear of them, before and after.
    let edge = Along::new(&edge, meter)?;
    let (Some(&[start, _]), Some(&[finish, _])) = (own.first(), own.last()) else { return Err(Halt::Cant(NO_ROOM)) };
    let over = [edge.project(start, meter)?, edge.project(finish, meter)?];
    if over[0] >= over[1] {
        return Err(Halt::Cant(NO_ROOM));
    }
    let ordered = |outside: Point, inside: Point| if corner.inner() == 0 { [inside, outside] } else { [outside, inside] };
    let (mut before, mut after) = (Vec::new(), Vec::new());
    for &rung in rungs {
        // How near the corner a rung comes is measured on the rail across from each of its points.
        let [across_edge, across_inner] = ordered(rung[1], rung[0]);
        let places = [edge.project(across_edge, meter)?, inner.project(across_inner, meter)?];
        match beside(places, [over[0], at - back], [over[1], at + back]) {
            Some(Ordering::Less) => before.push(rung),
            Some(_) => after.push(rung),
            None => {}
        }
    }
    before.extend(own.into_iter().map(|[outside, inside]| ordered(outside, inside)));
    before.extend(after);
    let edge = edge.points.to_vec();
    Ok((if corner.inner() == 0 { [spurred, edge] } else { [edge, spurred] }, before))
}

/// `points` from the last to the first.
fn reversed(points: &[Point]) -> Vec<Point> {
    points.iter().rev().copied().collect()
}

/// The rungs of one side of a corner at `at`, from the side's body to the corner, each from the outer rail `edge`
/// to the side's rail along the divider, `spur`, from its foot to its end. `away` is the side's line from the
/// corner on; `ahead` is its way toward the corner, and `normal` the one square to it, to the outside. A rung is
/// square to the side where it lies, on the side's line and, past the corner, straight on.
fn side_rungs(
    away: &[Point],
    (at, ahead, normal): (Point, Way, Way),
    spur: [Point; 2],
    edge: &[Point],
    (width, reach): (f64, f64),
    meter: &mut Meter,
) -> Result<Vec<[Point; 2]>, Halt> {
    let [foot, end] = spur;
    let away = Along::new(away, meter)?;
    // Along the side, 0 at the corner and rising past it.
    let (begin, finish) = (-away.project(foot, meter)?, station(end, at, ahead));
    if finish <= begin {
        return Err(Halt::Cant(NO_ROOM));
    }
    let steps = ((finish - begin) / SPACING).ceil();
    let mut rungs = Vec::new();
    let mut k = 0.0;
    while k <= steps {
        meter.charge(1)?;
        let d = begin + (finish - begin) * k / steps;
        let (on, square) = if d >= 0.0 {
            (shifted(at, ahead, d)?, normal)
        } else {
            let (on, behind) = (away.point(-d), away.point(-d + WAY_OVER * width));
            let square = unit(behind, on).map(|w| if w.1 * normal.0 - w.0 * normal.1 >= 0.0 { (w.1, -w.0) } else { (-w.1, w.0) });
            (on, square.unwrap_or(normal))
        };
        // The first and the last lie a hair inside the divider's ends, whose corners pair no one point.
        let inside = if k == 0.0 {
            Some(foot.lerp(end, 0.02))
        } else if k >= steps {
            Some(end.lerp(foot, 0.02))
        } else {
            // From well outside the edge, in.
            hit(&spur, shifted(on, square, width)?, (-square.0, -square.1), reach, meter)?
        };
        k += 1.0;
        let Some(inside) = inside else { continue };
        if let Some(outside) = hit(edge, inside, square, reach, meter)?.filter(|outside| outside.distance(inside) >= LEAST_RUNG) {
            rungs.push([outside, inside]);
        }
    }
    if rungs.len() <= 1 { Err(Halt::Cant(NO_ROOM)) } else { Ok(rungs) }
}

/// `rungs` without those that can't say which points of `rails` they pair: one that meets a rail again where it
/// bends tightly, and one that crosses the rung kept before it. The rails were cut since the rungs were laid, so each
/// pairs the points where it meets them now, a thousandth of a millimetre from its own at the most.
fn clear(rails: &[Vec<Point>; 2], rungs: Vec<[Point; 2]>, meter: &mut Meter) -> Result<Vec<[Point; 2]>, Halt> {
    let mut kept: Vec<[Point; 2]> = Vec::with_capacity(rungs.len());
    let mut before: Option<[Point; 2]> = None;
    for [a, b] in rungs {
        // As it is drawn, and a hair more.
        let past = |from: Point, to: Point| Point::new(to.x() + 1.2 * REACH * (to.x() - from.x()), to.y() + 1.2 * REACH * (to.y() - from.y()));
        let (Ok(p), Ok(q)) = (past(b, a), past(a, b)) else { continue };
        let mut met = [None, None];
        let mut once = true;
        for ((rail, own), met) in rails.iter().zip([a, b]).zip(&mut met) {
            for side in rail.windows(2) {
                meter.charge(1)?;
                let &[c, d] = side else { continue };
                for on in shared(p, q, c, d) {
                    once &= on.distance(own) <= 1e-3;
                    *met = met.or(Some(on));
                }
            }
        }
        let crosses = before.is_some_and(|[c, d]| !shared(p, q, c, d).is_empty());
        if let ([Some(a), Some(b)], true) = (met, once && !crosses) {
            kept.push([a, b]);
            before = Some([p, q]);
        }
    }
    Ok(kept)
}

#[cfg(test)]
mod tests;
