//! A glyph's refused parts cut at their corners (M15.3, `REQ-FONT-041`), and where along a column the rules
//! refuse it.
//!
//! Design: `docs/src/design/fonts.md` › Glyphs digitized. A letter's stroke that turns a corner, as a v's
//! does at its foot or a 7's under its bar, or bends tighter than its width, as an s does, can't sew as one
//! satin column: its stitches crowd on the inside of the turn, or one stitch across the corner is longer
//! than a satin column may sew. The rules then fill the part, and a tatami fill sews unlike the strokes
//! beside it. A person digitizing the letter sews each stroke as a column of its own, the columns meeting at
//! the corner. So a glyph's part that the column rule refuses is cut there:
//!
//! - **A corner** is a point of the part's outline where the outline turns inward by [`CORNER_TURN`] or more,
//!   between its directions over the part's width before and after the point. The width is the part's area
//!   over half its perimeter, a stroke's width where the stroke is even, so the measure scales with the
//!   stroke and not with the height. Of 2 corners closer than that width, only the sharper counts.
//! - **The cut** runs straight from the corner to the nearest point of the outline more than [`CUT_REACH`]
//!   widths from it along the outline, inside the part, and no longer than that many widths: across the
//!   stroke, not along it. A corner without such a point isn't cut.
//! - **The pieces** end along their cuts, as a part cut from a broad part does (`REQ-AUTO-019`), and are
//!   sorted again ([`super::narrow`]) as stretches of a stroke.
//!
//! The 45° and the 1.5 widths come from the corpus of real fonts, at 3 heights, not from one letter: over
//! the width before and after, 45° turned 32 % of the refused parts into columns, 30° turned 35 % by cutting
//! gentle bends too, and 60° turned 25 %. A part with a hole isn't cut: a ring's column runs round it.
//!
//! [`place`] says where a column sews what refuses it, for the counts that the later steps of M15 are
//! measured against: at a stroke's own end, at a turn sharper than [`SHARP`], or along a gentler bend.

use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Meter, Point, math};

use super::rules::{MOST_CROWDING, thousandths};
use crate::generators::mm;
use crate::normalize::region::Polygon;

/// How far a part's outline turns inward at a corner, in degrees, at least.
pub const CORNER_TURN: f64 = 45.0;

/// How long a cut is at most, in widths of the part, and how far along the outline its other end lies at
/// least.
pub const CUT_REACH: f64 = 1.5;

/// How sharp a turn of a column's centre line is, in degrees over the column's width each way, at which a
/// refusal there is at a corner and not along a bend.
pub const SHARP: f64 = 60.0;

/// How near a column's end a refusal is at the end, in widths of the column.
pub const END_REACH: f64 = 1.5;

/// The outline is looked at in steps of this share of the part's width, and no finer than [`FINEST_STEP`].
const STEP_SHARE: f64 = 0.1;

/// The finest step along the outline, in millimetres.
const FINEST_STEP: f64 = 0.02;

/// The most points the outline is looked at in: a longer outline's steps are longer.
const MOST_SAMPLES: usize = 4_000;

/// How many of the nearest points across a corner are tried for its cut.
const TRIED: usize = 40;

/// Where along a column the rules refuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Within [`END_REACH`] widths of an end of its centre line: a stroke's end, cut on the slant.
    End,
    /// Where its centre line turns by less than [`SHARP`] over the column's width each way.
    Bend,
    /// Where its centre line turns by [`SHARP`] or more.
    Corner,
}

/// Why the column rule refused a part, as [`Refused`] counts it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    /// Its column crowds, or sews a stitch too long, at a stroke's own end.
    End,
    /// Its column crowds, or sews a stitch too long, along a bend.
    Bend,
    /// Its column crowds, or sews a stitch too long, at a corner.
    Corner,
    /// Its column's rails can't be drawn.
    Rails,
}

impl From<Place> for Cause {
    fn from(place: Place) -> Cause {
        match place {
            Place::End => Cause::End,
            Place::Bend => Cause::Bend,
            Place::Corner => Cause::Corner,
        }
    }
}

/// A part, or a piece of a glyph's part cut at its corners, that the column rule refused
/// ([`super::Digitized::refused`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refused {
    /// Why.
    pub cause: Cause,
    /// Whether the part has a hole, which isn't cut.
    pub hole: bool,
    /// Whether it is a piece of a part cut at its corners, which sews as a satin column or a triple run all
    /// the same, and isn't filled.
    pub piece: bool,
    /// Whether it was cut at its corners into pieces, which sew in its place: a part refused and not cut
    /// stays in the fill.
    pub cut: bool,
}

/// A piece of a part cut at its corners: its outline, and the cuts along which it ends.
pub(super) struct Piece {
    /// The piece.
    pub(super) part: Polygon,
    /// Its cuts, each from one end to the other.
    pub(super) cuts: Vec<[Point; 2]>,
}

/// `SC-I1127` for the glyph `id`, a part of which was cut at its corners into `pieces` pieces.
pub(super) fn cut_said(id: &ElementId, pieces: usize) -> Diagnostic {
    let message = format!(
        "A part of this letter that one satin column can't follow, as it turns a corner or bends tightly for its width, was cut at its \
         corners into {pieces} pieces, each sewn as a satin column of its own."
    );
    Diagnostic::new(Code::GlyphPartCut, message).with_element(id.clone())
}

/// `SC-W1129` for a part of the glyph `id` left uncut, though it was cut into `pieces` pieces: the columns or
/// the centre line of one of them can't be found, a fault of the engine's, which would refuse the text.
pub(super) fn left_uncut(id: &ElementId, pieces: usize) -> Diagnostic {
    let message = format!(
        "A part of this letter that one satin column can't follow was cut at its corners into {pieces} pieces, but the columns or the \
         centre line of one of them can't be found, a fault in StitchCraft, so the part sews as it would uncut."
    );
    Diagnostic::new(Code::GlyphPartLeftUncut, message).with_element(id.clone())
}

/// `SC-W1128` for a piece of the glyph `id` whose column would sew `most` millimetres of one edge to a
/// millimetre of the other, and sews as a satin column all the same.
pub(super) fn crowded_piece(id: &ElementId, most: f64) -> Diagnostic {
    let message = format!(
        "A piece of this letter, cut at its corners, would sew {} mm of one edge to 1 mm of the other, more than {} mm, and sews as a \
         satin column all the same: the cap at the end of planning takes thread where it sews thick.",
        mm(most),
        mm(MOST_CROWDING)
    );
    Diagnostic::new(Code::GlyphPieceNotColumn, message).with_element(id.clone())
}

/// `SC-W1128` for a part of the glyph `id` whose column would sew `most` millimetres of one edge to 1 mm of the
/// other, and whose cut at its corners would leave a piece that crowds as well, so it sews as one satin column all
/// the same.
pub(super) fn crowded_whole(id: &ElementId, most: f64) -> Diagnostic {
    let message = format!(
        "A part of this letter would sew {} mm of one edge to 1 mm of the other, more than {} mm, and cut at its corners it would \
         still crowd, so it sews as one satin column all the same: the cap at the end of planning takes thread where it sews thick.",
        mm(most),
        mm(MOST_CROWDING)
    );
    Diagnostic::new(Code::GlyphPieceNotColumn, message).with_element(id.clone())
}

/// `SC-W1128` for a piece of the glyph `id` whose column would sew a stitch `stitch` millimetres long, and
/// runs along its middle as a triple run.
pub(super) fn long_piece(id: &ElementId, stitch: f64) -> Diagnostic {
    let message = format!(
        "A piece of this letter, cut at its corners, would sew a satin stitch {} mm long, which lies loose, so it runs along its middle as \
         a triple run.",
        mm(stitch)
    );
    Diagnostic::new(Code::GlyphPieceNotColumn, message).with_element(id.clone())
}

/// `SC-W1128` for a piece of the glyph `id` whose column can't be drawn, which runs along its middle as a
/// triple run.
pub(super) fn unmade_piece(id: &ElementId) -> Diagnostic {
    let message = "A piece of this letter, cut at its corners, has edges a satin column can't be drawn between, so it runs along its \
                   middle as a triple run.";
    Diagnostic::new(Code::GlyphPieceNotColumn, message).with_element(id.clone())
}

/// Where along a column whose centre line runs through `line`, closing when `closed`, the point `at` lies,
/// for a column `width` millimetres wide, with `meter`'s work ([`Place`]): along a bend when there is no
/// point or no line to measure.
pub(super) fn place(line: &[Point], closed: bool, at: Option<Point>, width: f64, meter: &mut Meter) -> Result<Place, Exhausted> {
    meter.charge(u64::try_from(line.len()).unwrap_or(u64::MAX))?;
    let Some(at) = at else { return Ok(Place::Bend) };
    let mut points: Vec<Point> = line.to_vec();
    if closed && let Some(&first) = line.first() {
        points.push(first);
    }
    let along = lengths(&points);
    let Some(&total) = along.last().filter(|total| total.is_normal()) else { return Ok(Place::Bend) };
    if !width.is_normal() || width.is_sign_negative() {
        return Ok(Place::Bend);
    }
    let nearest = points.iter().zip(&along).map(|(point, length)| (point.distance(at), *length)).min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, here)) = nearest else { return Ok(Place::Bend) };
    if !closed && here.min(total - here) < END_REACH * width {
        return Ok(Place::End);
    }
    let point = |length: f64| -> Option<Point> {
        let length = if closed { length.rem_euclid(total) } else { length.clamp(0.0, total) };
        let next = along.partition_point(|l| *l < length).clamp(1, points.len().saturating_sub(1));
        let (from, to) = (points.get(next - 1)?, points.get(next)?);
        let (start, end) = (along.get(next - 1)?, along.get(next)?);
        // A step of no length gives no share, which `lerp` takes as its start.
        Some(from.lerp(*to, (length - start) / (end - start)))
    };
    let turned =
        point(here - width).zip(point(here)).zip(point(here + width)).map_or(0.0, |((before, middle), after)| turn(before, middle, after).abs());
    Ok(if turned >= SHARP { Place::Corner } else { Place::Bend })
}

/// `part` cut at its corners into pieces ([`Piece`]), with `meter`'s work: `None` for a part with a hole,
/// and for one without a corner that a cut can be drawn from.
pub(super) fn cut(part: &Polygon, meter: &mut Meter) -> Result<Option<Vec<Piece>>, Exhausted> {
    let ring = &part.outline;
    if !part.holes.is_empty() {
        return Ok(None);
    }
    meter.charge(u64::try_from(ring.len()).unwrap_or(u64::MAX))?;
    let area = signed_area(ring);
    let perimeter = lengths_closed(ring);
    // An outline of no area, or of no length or too long to measure, has no width.
    let width = 2.0 * area.abs() / perimeter;
    if !width.is_normal() {
        return Ok(None);
    }
    // A tenth of the width, no finer than the finest step, and no more points than the most.
    let step = (width * STEP_SHARE).max(FINEST_STEP).max(perimeter / MOST_SAMPLES as f64);
    let samples = sampled(ring, step, meter)?;
    let n = samples.len();
    let points: Vec<Point> = samples.iter().map(|sample| sample.at).collect();
    let window = steps(width / step).max(1);
    let charge = |meter: &mut Meter| meter.charge(u64::try_from(n).unwrap_or(u64::MAX));
    // How far the outline turns inward at each point, in degrees: positive where it turns in.
    charge(meter)?;
    let inward = area.signum();
    let turns: Vec<f64> = (0..n)
        .map(|i| {
            let (before, after) = ((i + n - window.min(n)) % n, (i + window) % n);
            points.get(before).zip(points.get(i)).zip(points.get(after)).map_or(0.0, |((a, b), c)| -turn(*a, *b, *c) * inward)
        })
        .collect();
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        meter.charge(u64::try_from(window).unwrap_or(u64::MAX))?;
        let Some(&here) = turns.get(i) else { continue };
        // To a thousandth of a degree, as the rules compare: 45° drawn is 45° measured.
        if thousandths(here) < thousandths(CORNER_TURN) || !sharpest(&turns, i, window) {
            continue;
        }
        charge(meter)?;
        let reach = CUT_REACH * width;
        let far = steps(reach / step);
        let Some(&from) = points.get(i) else { continue };
        let mut across: Vec<(f64, usize)> = (0..n)
            .filter(|&j| round(i, j, n) > far)
            .filter_map(|j| points.get(j).map(|to| (from.distance(*to), j)))
            .filter(|(distance, _)| *distance <= reach)
            .collect();
        across.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // The nearest of them that a cut inside the part reaches, each tried charged.
        let tried = across.iter().take(TRIED).map(|&(_, j)| charge(meter).map(|()| inside(&points, i, j).then_some(j))).find_map(Result::transpose);
        let Some(j) = tried.transpose()? else { continue };
        let Some(&to) = points.get(j) else { continue };
        let apart = cuts
            .iter()
            .all(|&(a, b)| a != i && a != j && b != i && b != j && points.get(a).zip(points.get(b)).is_none_or(|(p, q)| !crosses(from, to, *p, *q)));
        if apart {
            cuts.push((i, j));
        }
    }
    if cuts.is_empty() {
        return Ok(None);
    }
    pieces(ring, (&samples, step), &cuts, meter)
}

/// How many of `n` points round a ring the `i`th and the `j`th lie apart, the shorter way round.
fn round(i: usize, j: usize, n: usize) -> usize {
    let apart = (j + n - i) % n;
    apart.min(n - apart)
}

/// `value` rounded to a whole number of steps: 0 below 0 and for NaN.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a saturating cast of a whole number
fn steps(value: f64) -> usize {
    value.round().max(0.0) as usize
}

/// A point of the outline looked at: where it is, the edge of the outline it lies on, from that edge's
/// first point, and how far along the edge.
#[derive(Clone, Copy, Debug)]
struct Sample {
    at: Point,
    edge: usize,
    along: f64,
}

/// Points along the closed `ring`, `step` millimetres apart, each with its edge, with `meter`'s work.
fn sampled(ring: &[Point], step: f64, meter: &mut Meter) -> Result<Vec<Sample>, Exhausted> {
    let mut samples = Vec::new();
    let mut carry = 0.0;
    for (edge, from) in ring.iter().enumerate() {
        let Some(to) = ring.get((edge + 1) % ring.len()) else { continue };
        let length = from.distance(*to);
        if length <= 0.0 {
            continue;
        }
        let mut along = carry;
        while along < length {
            meter.charge(1)?;
            samples.push(Sample { at: from.lerp(*to, along / length), edge, along });
            along += step;
        }
        carry = along - length;
    }
    Ok(samples)
}

/// Whether the turn at `i` of `turns` is the sharpest within `window` points each way: of 2 alike, the first.
/// An outline is at least 2π widths long, so a window of a width's points is under a sixth of the ring's and
/// never reaches round to `i` itself.
fn sharpest(turns: &[f64], i: usize, window: usize) -> bool {
    let n = turns.len();
    let Some(&here) = turns.get(i) else { return false };
    (1..=window).all(|d| {
        let (after, before) = ((i + d) % n, (i + n - d) % n);
        let beats = |j: usize| turns.get(j).is_some_and(|&there| there > here || (there == here && j < i));
        !beats(after) && !beats(before)
    })
}

/// The pieces of `ring` cut along `cuts`, pairs of `samples`' indices, the samples `step` millimetres apart,
/// each piece with its cuts: the ring's own points kept, and the cuts' ends added on its edges. A cut's end
/// less than a step from one of the ring's points ends there instead: an edge that short beside a cut
/// breaks the columns or the centre line of the piece it bounds. `None` when a piece would have no area.
fn pieces(ring: &[Point], (samples, step): (&[Sample], f64), cuts: &[(usize, usize)], meter: &mut Meter) -> Result<Option<Vec<Piece>>, Exhausted> {
    meter.charge(u64::try_from(ring.len() + samples.len()).unwrap_or(u64::MAX))?;
    // The ring's points, and the ends of the cuts where they lie on its edges, in order round it.
    let ends: std::collections::BTreeSet<usize> = cuts.iter().flat_map(|&(a, b)| [a, b]).collect();
    let mut points: Vec<Point> = Vec::with_capacity(ring.len() + ends.len());
    let mut index_of: Vec<(usize, usize)> = Vec::new();
    let mut added = ends.iter().filter_map(|&s| samples.get(s).map(|sample| (s, *sample))).peekable();
    for (edge, point) in ring.iter().enumerate() {
        points.push(*point);
        while let Some(&(s, sample)) = added.peek() {
            if sample.edge != edge {
                break;
            }
            let length = ring.get((edge + 1) % ring.len()).map_or(0.0, |to| point.distance(*to));
            if sample.along < step {
                index_of.push((s, points.len() - 1));
            } else if length - sample.along < step {
                // The edge's end: the ring's next point, which comes next, or its first.
                index_of.push((s, if edge + 1 == ring.len() { 0 } else { points.len() }));
            } else {
                index_of.push((s, points.len()));
                points.push(sample.at);
            }
            added.next();
        }
    }
    let of = |s: usize| index_of.iter().find(|(sample, _)| *sample == s).map(|(_, index)| *index);
    let mut parts: Vec<Vec<usize>> = vec![(0..points.len()).collect()];
    for &(a, b) in cuts {
        meter.charge(u64::try_from(points.len()).unwrap_or(u64::MAX))?;
        let (Some(a), Some(b)) = (of(a), of(b)) else { return Ok(None) };
        // One part has the cut's ends: the cuts before it end elsewhere and cross it nowhere.
        let Some(k) = parts.iter().position(|part| part.contains(&a)) else { continue };
        let part = parts.remove(k);
        let (Some(at_a), Some(at_b)) = (part.iter().position(|&x| x == a), part.iter().position(|&x| x == b)) else { return Ok(None) };
        let (low, high) = (at_a.min(at_b), at_a.max(at_b));
        let one: Vec<usize> = part.get(low..=high).unwrap_or_default().to_vec();
        let mut two: Vec<usize> = part.get(high..).unwrap_or_default().to_vec();
        two.extend_from_slice(part.get(..=low).unwrap_or_default());
        parts.push(one);
        parts.push(two);
    }
    let chords: Vec<(usize, usize)> = cuts.iter().filter_map(|&(a, b)| Some((of(a)?, of(b)?))).collect();
    let mut made = Vec::with_capacity(parts.len());
    for part in parts {
        let outline: Vec<Point> = part.iter().filter_map(|&i| points.get(i).copied()).collect();
        let Some(outline) = Some(outline).filter(|outline| signed_area(outline).is_normal()) else { return Ok(None) };
        let cuts = chords
            .iter()
            // A piece has both ends of a cut, which are next to each other round it, or neither.
            .filter(|(a, _)| part.contains(a))
            .filter_map(|&(a, b)| Some([*points.get(a)?, *points.get(b)?]))
            .collect();
        made.push(Piece { part: Polygon { outline, holes: Vec::new() }, cuts });
    }
    Ok(Some(made))
}

/// How far the way from `a` through `b` to `c` turns at `b`, in degrees: positive to the left as y goes up.
fn turn(a: Point, b: Point, c: Point) -> f64 {
    let (dx1, dy1, dx2, dy2) = (b.x() - a.x(), b.y() - a.y(), c.x() - b.x(), c.y() - b.y());
    if (dx1 == 0.0 && dy1 == 0.0) || (dx2 == 0.0 && dy2 == 0.0) {
        return 0.0;
    }
    math::to_degrees(math::atan2(dx1 * dy2 - dy1 * dx2, dx1 * dx2 + dy1 * dy2))
}

/// Whether the cut from the `i`th to the `j`th of `points`, a closed ring, lies inside it: its middle is
/// inside, and it crosses no edge. The edges at its ends only touch it, which is no crossing.
fn inside(points: &[Point], i: usize, j: usize) -> bool {
    let (Some(&a), Some(&b)) = (points.get(i), points.get(j)) else { return false };
    let n = points.len();
    if !contains(points, a.lerp(b, 0.5)) {
        return false;
    }
    (0..n).all(|e| {
        let f = (e + 1) % n;
        points.get(e).zip(points.get(f)).is_none_or(|(p, q)| !crosses(a, b, *p, *q))
    })
}

/// Whether the closed ring `points` holds `p`, by the even-odd rule.
fn contains(points: &[Point], p: Point) -> bool {
    let n = points.len();
    let mut inside = false;
    for e in 0..n {
        let (Some(a), Some(b)) = (points.get(e), points.get((e + 1) % n)) else { continue };
        if (a.y() > p.y()) != (b.y() > p.y()) && p.x() < (b.x() - a.x()) * (p.y() - a.y()) / (b.y() - a.y()) + a.x() {
            inside = !inside;
        }
    }
    inside
}

/// Whether the segments from `a` to `b` and from `c` to `d` cross each other, not only touch.
pub(super) fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let side = |p: Point, q: Point, r: Point| (q.x() - p.x()) * (r.y() - p.y()) - (q.y() - p.y()) * (r.x() - p.x());
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

/// The area of the closed ring `points`, positive when it runs anticlockwise as y goes up.
fn signed_area(points: &[Point]) -> f64 {
    let n = points.len();
    let twice: f64 = (0..n).filter_map(|i| Some((points.get(i)?, points.get((i + 1) % n)?))).map(|(a, b)| a.x() * b.y() - b.x() * a.y()).sum();
    twice / 2.0
}

/// How long the closed ring `points` is.
fn lengths_closed(points: &[Point]) -> f64 {
    let n = points.len();
    (0..n).filter_map(|i| Some(points.get(i)?.distance(*points.get((i + 1) % n)?))).sum()
}

/// How far along the open line `points` each of its points lies.
fn lengths(points: &[Point]) -> Vec<f64> {
    let mut along = Vec::with_capacity(points.len());
    let mut length = 0.0;
    for (i, point) in points.iter().enumerate() {
        length += i.checked_sub(1).and_then(|before| points.get(before)).map_or(0.0, |before| before.distance(*point));
        along.push(length);
    }
    along
}

#[cfg(test)]
mod tests;
