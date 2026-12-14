//! A hairline of a picture: a narrow part of an automatic area, narrower than the design's narrowest satin
//! stroke everywhere (`narrow`, `REQ-AUTO-013`), or a run among a part's columns too narrow for satin
//! (`columns`), sews as a narrow satin column about as wide as it is drawn (`REQ-AUTO-224`).
//!
//! Design: `docs/src/design/image-to-embroidery.md` › Hairlines. A running line along such a part's centre
//! line lays about 0.4 mm of thread, and a part 0.5 to 1 mm wide is left half bare: text that a drawing
//! program turned into outlines arrives so, its strokes 0.5 to 0.7 mm wide, as do the hairlines of a badge and
//! thin petals. Measured on 15 held-out pictures, a column of the part's own width, never narrower than
//! [`FLOOR`], took the bare share of their thin parts from 26 % to 3 %, for 1.1 times the stitches.
//!
//! - **Its centre lines** are the part's (`narrow`), and its width at each of their points is that of the
//!   largest circle centred there inside the part ([`narrow::Edges`]), as `narrow` finds the part's width,
//!   smoothed so that one corner of the outline does not make a bulge.
//! - **Cut at sharp corners.** A column follows a gentle bend, but its rails cross at a sharp turn. So each
//!   centre line is cut where it turns more than [`SHARP`] allows, read [`REACH`] before and after a point, and
//!   each stretch is a column of its own that ends at the corner. A stretch whose column still cannot be drawn
//!   is halved, [`HALVINGS`] times at most, and what still cannot sews as a hairline sewed before, a running
//!   stitch along its middle tripled from the narrowest triple run, and says so (`SC-I0930`).
//! - **Its settings.** A column this narrow has no room for an underlay and none for pull compensation: it
//!   sews straight onto the fabric, as a glyph's bare column does (`REQ-FONT-059`), at the spacing [`SPACING`],
//!   denser than a wider column's, so that its stitches close up across a width of 0.6 mm.
//!
//! A font file's glyph is not touched: its narrow parts go by the lettering rules (`letters`).

use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Mm, Point};
use stitchcraft_params::ParamSet;

use super::letters::Column;
use super::narrow::{self, Narrow};
use super::{AutoParams, running, satin_settings, subpath};
use crate::design::{Cap, Join, Path, Shape};
use crate::normalize::strips::Line;

/// The narrowest a hairline's column sews, in millimetres: a part drawn narrower is sewn this wide, so that
/// its stitches still cross it.
pub(super) const FLOOR: f64 = 0.6;

/// The spacing of a hairline's column, in millimetres.
pub(super) const SPACING: f64 = 0.4;

/// The closest 2 points of a centre line kept for a column's rails, in millimetres.
const STEP: f64 = 0.15;

/// How many times a stretch whose column cannot be drawn is halved before it runs.
const HALVINGS: u8 = 2;

/// How far before and after a point the line's way in and way out are read, in millimetres.
const REACH: f64 = 0.4;

/// The cosine of the sharpest turn a column follows: a line that turns more than 55 degrees at a point is cut
/// there.
const SHARP: f64 = 0.574;

/// Pieces of an element, each a shape with its settings, and what is said of them.
type Sewn = (Vec<(Shape, ParamSet)>, Vec<Diagnostic>);

/// Stretches of a centre line: each one's points and the part's width at each.
type Stretches = Vec<(Vec<Point>, Vec<f64>)>;

/// The pieces that sew `narrow`, a narrow part of the area `id` whose settings are `rest`, by `rules`: each of
/// its centre lines as columns, or a running stitch where a column cannot be drawn, and what is said of such
/// a stretch.
pub(super) fn sewn(
    id: &ElementId,
    rest: &ParamSet,
    narrow: &Narrow,
    rules: &AutoParams,
    meter: &mut Meter,
) -> Result<Sewn, Exhausted> {
    let edges = narrow::Edges::of(&narrow.part, narrow::piece(&narrow.part), meter)?;
    let (mut pieces, mut said) = (Vec::new(), Vec::new());
    for line in &narrow.lines {
        let (points, widths) = measured(line, &edges, meter)?;
        let mut left: Vec<(Vec<Point>, Vec<f64>, u8)> = stretches(&points, &widths, meter)?.into_iter().rev().map(|(p, w)| (p, w, 0)).collect();
        while let Some((p, w, depth)) = left.pop() {
            meter.charge(1)?;
            if let Some((path, width)) = column(&p, &w, meter)? {
                pieces.push((Shape::Stroke { path, width, join: Join::Round, cap: Cap::Round }, params(rest, width, rules)));
                continue;
            }
            let half = p.len() / 2;
            if depth < HALVINGS && p.len() >= 6 {
                left.push((p.get(half..).unwrap_or_default().to_vec(), w.get(half..).unwrap_or_default().to_vec(), depth + 1));
                left.push((p.get(..=half).unwrap_or_default().to_vec(), w.get(..=half).unwrap_or_default().to_vec(), depth + 1));
                continue;
            }
            said.push(runs(id));
            let line = Line { points: p, closed: false };
            pieces.push(running(rest, Path { subpaths: subpath(&line).into_iter().collect() }, narrow.width, rules));
        }
    }
    Ok((pieces, said))
}

/// `points` with their `widths` cut at each sharp corner: where the way in and the way out, each read [`REACH`]
/// from the point, turn more than [`SHARP`] allows, at the sharpest point of each such run of points. Each
/// stretch keeps the corner's point.
fn stretches(points: &[Point], widths: &[f64], meter: &mut Meter) -> Result<Stretches, Exhausted> {
    let n = points.len();
    let mut cos = vec![1.0_f64; n];
    for i in 1..n.saturating_sub(1) {
        meter.charge(1)?;
        let Some(&p) = points.get(i) else { continue };
        let before = (0..i).rev().filter_map(|j| points.get(j)).find(|q| q.distance(p) >= REACH).or_else(|| points.first());
        let after = (i + 1..n).filter_map(|j| points.get(j)).find(|q| q.distance(p) >= REACH).or_else(|| points.last());
        let (Some(a), Some(b)) = (before, after) else { continue };
        let (ux, uy, vx, vy) = (p.x() - a.x(), p.y() - a.y(), b.x() - p.x(), b.y() - p.y());
        let (lu, lv) = (stitchcraft_core::math::hypot(ux, uy), stitchcraft_core::math::hypot(vx, vy));
        if let Some(slot) = cos.get_mut(i)
            && lu > 0.0
            && lv > 0.0
        {
            *slot = (ux * vx + uy * vy) / (lu * lv);
        }
    }
    let mut cuts = Vec::new();
    let mut i = 1;
    while i + 1 < n {
        if cos.get(i).is_some_and(|c| *c < SHARP) {
            let mut sharpest = i;
            while i + 1 < n && cos.get(i).is_some_and(|c| *c < SHARP) {
                if cos.get(i) < cos.get(sharpest) {
                    sharpest = i;
                }
                i += 1;
            }
            cuts.push(sharpest);
        }
        i += 1;
    }
    let mut out = Vec::with_capacity(cuts.len() + 1);
    let mut from = 0;
    for cut in cuts.into_iter().chain(std::iter::once(n.saturating_sub(1))) {
        if cut > from {
            out.push((points.get(from..=cut).unwrap_or_default().to_vec(), widths.get(from..=cut).unwrap_or_default().to_vec()));
        }
        from = cut;
    }
    Ok(out)
}

/// The settings of a hairline's column `width` wide whose shape's settings are `rest`: a bare column's, with no
/// underlay and no pull compensation, at the spacing [`SPACING`].
fn params(rest: &ParamSet, width: Mm, rules: &AutoParams) -> ParamSet {
    let bare = Column { pull: [0.0, 0.0], spacing: Some(SPACING), bare: true };
    satin_settings::column(rest, width, rules, (false, [false; 2]), Some(&bare), false)
}

/// The points of `line`, closed back to its first when it closes, none closer than [`STEP`] to the one before
/// but the last, each with the part's width there, smoothed twice by a quarter of each neighbour.
fn measured(line: &Line, edges: &narrow::Edges, meter: &mut Meter) -> Result<(Vec<Point>, Vec<f64>), Exhausted> {
    let mut all = line.points.clone();
    if line.closed
        && let Some(&first) = all.first()
    {
        all.push(first);
    }
    let last = all.len().saturating_sub(1);
    let mut points: Vec<Point> = Vec::with_capacity(all.len());
    for (i, &p) in all.iter().enumerate() {
        meter.charge(1)?;
        match points.last() {
            Some(&q) if i != last && q.distance(p) < STEP => {}
            Some(&q) if i == last && q.distance(p) < STEP && points.len() > 1 => {
                points.pop();
                points.push(p);
            }
            _ => points.push(p),
        }
    }
    let mut widths = Vec::with_capacity(points.len());
    for &p in &points {
        widths.push(2.0 * edges.nearest(p, meter)?);
    }
    for _ in 0..2 {
        let (p0, w0) = (points.clone(), widths.clone());
        for i in 1..points.len().saturating_sub(1) {
            let (Some(a), Some(b), Some(c)) = (p0.get(i - 1), p0.get(i), p0.get(i + 1)) else { continue };
            let (Some(wa), Some(wb), Some(wc)) = (w0.get(i - 1), w0.get(i), w0.get(i + 1)) else { continue };
            if let (Ok(p), Some(slot)) = (Point::new((a.x() + 2.0 * b.x() + c.x()) / 4.0, (a.y() + 2.0 * b.y() + c.y()) / 4.0), points.get_mut(i)) {
                *slot = p;
            }
            if let Some(slot) = widths.get_mut(i) {
                *slot = (wa + 2.0 * wb + wc) / 4.0;
            }
        }
    }
    Ok((points, widths))
}

/// The width along `points`, weighted by length; 0 for no length.
fn mean(points: &[Point], widths: &[f64]) -> f64 {
    let (mut sum, mut length) = (0.0, 0.0);
    for (i, w) in points.windows(2).zip(widths.windows(2)) {
        let (Some(a), Some(b), Some(wa), Some(wb)) = (i.first(), i.last(), w.first(), w.last()) else { continue };
        let l = a.distance(*b);
        sum += l * (wa + wb) / 2.0;
        length += l;
    }
    if length > 0.0 { sum / length } else { 0.0 }
}

/// A satin column along `points`, as wide as `widths` says at each, never narrower than [`FLOOR`]: its rails, a
/// point on each side of each point square to the line there, a rung across each point between the ends, and
/// its mean width; `None` when the column cannot be drawn so.
fn column(points: &[Point], widths: &[f64], meter: &mut Meter) -> Result<Option<(Path, Mm)>, Exhausted> {
    let last = points.len().saturating_sub(1);
    let (mut left, mut right) = (Vec::with_capacity(points.len()), Vec::with_capacity(points.len()));
    let mut sewn = Vec::with_capacity(points.len());
    for (i, (&p, &w)) in points.iter().zip(widths).enumerate() {
        let (Some(a), Some(b)) = (points.get(i.saturating_sub(1)), points.get((i + 1).min(last))) else { return Ok(None) };
        let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
        let Some(length) = Some(stitchcraft_core::math::hypot(dx, dy)).filter(|length| *length > 0.0) else { return Ok(None) };
        let half = w.max(FLOOR) / 2.0;
        sewn.push(2.0 * half);
        let (nx, ny) = (-dy / length * half, dx / length * half);
        let (Ok(l), Ok(r)) = (Point::new(p.x() + nx, p.y() + ny), Point::new(p.x() - nx, p.y() - ny)) else { return Ok(None) };
        left.push(l);
        right.push(r);
    }
    let Some(width) = Mm::new(mean(points, &sewn)).ok() else { return Ok(None) };
    // A rung across every point between the ends, so that the rails pair as drawn.
    let rungs: Vec<[Point; 2]> = left.iter().zip(&right).skip(1).take(last.saturating_sub(1)).map(|(&l, &r)| [l, r]).collect();
    match crate::generators::satin::drawn::from_rails([left, right], rungs, [0.0, 0.0], meter)? {
        Ok(drawn) => Ok(Some((drawn.path(), width))),
        Err(_) => Ok(None),
    }
}

/// `SC-I0930` for a stretch of a hairline of the area `id` whose column cannot be drawn, which runs.
fn runs(id: &ElementId) -> Diagnostic {
    Diagnostic::new(Code::AutoHairlineRuns, "A satin column cannot follow this hairline where it turns, so it sews there as a running stitch along its middle.")
        .with_element(id.clone())
        .with_fix(Fix::Hint("Draw the hairline with gentler turns, or wider than the design's narrowest satin stroke.".to_string()))
}
