//! EXPERIMENT (branch x/thin-parts, never merged): a narrow part of an automatic area, narrower than the
//! design's narrowest satin stroke everywhere (`narrow`, `REQ-AUTO-013`), sews about as wide as it is drawn.
//!
//! Base sews such a part as one running line along its centre line, tripled from the narrowest triple run, and
//! a line 0.4 mm wide leaves a part 0.5 to 1 mm wide half bare. Text that a drawing program turned into outlines
//! arrives so, and the lettering rules never see it. The switch `SC_X_THIN_PARTS` asks for one of 3 ways:
//!
//! - `satin`: a narrow satin column along the part's centre line, as wide as the part at each point of it, never
//!   narrower than the floor `SC_X_THIN_FLOOR` (mm, default 0.8), with the pull compensation `SC_X_THIN_PULL`
//!   (mm a side, default 0) and no underlay, or a single centre walk with `SC_X_THIN_UNDER=walk`;
//! - `triple`: the running line, each stitch sewn 3 times, whatever its width;
//! - `mixed`: `satin` for a centre line whose part is at least `SC_X_THIN_SPLIT` (mm, default 0.6) wide on
//!   average, `triple` below it.
//!
//! The centre lines and the width at each of their points are found as `narrow` finds them for the part's width
//! (`narrow::Edges`, `narrow::piece`): the diameter of the largest circle centred on the point inside the part.
//! A centre line whose column cannot be drawn keeps the tripled run and says so (`SC-I0902`).

use stitchcraft_core::{Code, Diagnostic, ElementId, Exhausted, Fix, Meter, Mm, Point};
use stitchcraft_params::ParamSet;

use super::narrow::{self, Narrow};
use super::{AutoParams, satin_settings};
use crate::design::{Cap, Join, Path, Shape};
use crate::generators::passes::BEAN_STITCH_REPEATS;
use crate::generators::pull::PULL_COMPENSATION;
use crate::generators::satin::{CENTER_WALK_UNDERLAY, CENTER_WALK_UNDERLAY_REPEATS, ZIGZAG_SPACING};
use crate::normalize::strips::Line;

/// The way `SC_X_THIN_PARTS` asks a narrow part to sew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// A narrow satin column as wide as the part, with a floor.
    Satin,
    /// The running line, tripled.
    Triple,
    /// `Satin` from [`split`] wide, `Triple` below.
    Mixed,
}

/// The way asked for, `None` for base.
pub(super) fn way() -> Option<Way> {
    match std::env::var("SC_X_THIN_PARTS").as_deref() {
        Ok("satin") => Some(Way::Satin),
        Ok("triple") => Some(Way::Triple),
        Ok("mixed") => Some(Way::Mixed),
        _ => None,
    }
}

fn number(key: &str, default: f64) -> f64 {
    std::env::var(key).ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| v.is_finite() && *v >= 0.0).unwrap_or(default)
}

/// The narrowest a column sews, in millimetres.
fn floor() -> f64 {
    number("SC_X_THIN_FLOOR", 0.8)
}

/// The width from which `mixed` sews a column, in millimetres.
fn split() -> f64 {
    number("SC_X_THIN_SPLIT", 0.6)
}

/// The pull compensation on each side of a column, in millimetres.
fn pull() -> f64 {
    number("SC_X_THIN_PULL", 0.0)
}

/// Whether a column has a single centre walk under it.
fn walk() -> bool {
    std::env::var("SC_X_THIN_UNDER").is_ok_and(|v| v == "walk")
}

/// The closest 2 points of a centre line kept for a column's rails, in millimetres.
const STEP: f64 = 0.15;

/// The pieces that sew `narrow`, a narrow part of the area `id` whose settings are `rest`, by `rules` and `way`:
/// each of its centre lines a column or a tripled run, and what is said of a line whose column cannot be drawn.
pub(super) fn sewn(
    id: &ElementId,
    rest: &ParamSet,
    narrow: &Narrow,
    rules: &AutoParams,
    way: Way,
    meter: &mut Meter,
) -> Result<(Vec<(Shape, ParamSet)>, Vec<Diagnostic>), Exhausted> {
    let edges = narrow::Edges::of(&narrow.part, narrow::piece(&narrow.part), meter)?;
    let (mut pieces, mut said) = (Vec::new(), Vec::new());
    for line in &narrow.lines {
        let (points, widths) = measured(line, &edges, meter)?;
        let drawn = mean(&points, &widths);
        let satin = match way {
            Way::Satin => true,
            Way::Triple => false,
            Way::Mixed => drawn >= split(),
        };
        if !satin {
            pieces.push(tripled(rest, line, narrow.width));
            continue;
        }
        // The line is cut at its sharp corners, each stretch a column of its own that ends at the corner, and a
        // stretch whose column cannot be drawn is halved, twice at most; what still cannot runs, tripled.
        let mut left: Vec<(Vec<Point>, Vec<f64>, u8)> = stretches(&points, &widths, meter)?.into_iter().rev().map(|(p, w)| (p, w, 0)).collect();
        while let Some((p, w, depth)) = left.pop() {
            meter.charge(1)?;
            if let Some((path, width)) = column(&p, &w, floor(), meter)? {
                pieces.push((Shape::Stroke { path, width, join: Join::Round, cap: Cap::Round }, params(rest, width, rules)));
                continue;
            }
            let half = p.len() / 2;
            if depth < HALVINGS && p.len() >= 6 {
                left.push((p.get(half..).unwrap_or_default().to_vec(), w.get(half..).unwrap_or_default().to_vec(), depth + 1));
                left.push((p.get(..=half).unwrap_or_default().to_vec(), w.get(..=half).unwrap_or_default().to_vec(), depth + 1));
                continue;
            }
            said.push(refused(id));
            pieces.push(tripled(rest, &Line { points: p, closed: false }, narrow.width));
        }
    }
    Ok((pieces, said))
}

/// How many times a stretch whose column cannot be drawn is halved before it runs.
const HALVINGS: u8 = 2;

/// How far before and after a point the line's way in and way out are read, in millimetres.
const REACH: f64 = 0.4;

/// The cosine of the sharpest turn a column follows: a line that turns more than 55 degrees at a point is cut
/// there.
const SHARP: f64 = 0.574;

/// `points` with their `widths` cut at each sharp corner: where the way in and the way out, each read [`REACH`]
/// from the point, turn more than [`SHARP`] allows, at the sharpest point of each such run of points. Each
/// stretch keeps the corner's point.
fn stretches(points: &[Point], widths: &[f64], meter: &mut Meter) -> Result<Vec<(Vec<Point>, Vec<f64>)>, Exhausted> {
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

/// `line` as a tripled run with the settings `rest`, `width` wide.
fn tripled(rest: &ParamSet, line: &Line, width: Mm) -> (Shape, ParamSet) {
    let mut params = rest.clone();
    params.set(BEAN_STITCH_REPEATS, "1");
    let path = Path { subpaths: super::subpath(line).into_iter().collect() };
    (Shape::Stroke { path, width, join: Join::Round, cap: Cap::Round }, params)
}

/// The settings of a column `width` wide: a thin stroke's (`satin_settings::x_thin`), with this experiment's
/// pull compensation and underlay.
fn params(rest: &ParamSet, width: Mm, rules: &AutoParams) -> ParamSet {
    let mut params = satin_settings::x_thin(rest, width, rules);
    params.set(PULL_COMPENSATION, pull().to_string().as_str());
    if let Ok(spacing) = std::env::var("SC_X_THIN_SPACING") {
        params.set(ZIGZAG_SPACING, spacing.as_str());
    }
    if walk() {
        params.set(CENTER_WALK_UNDERLAY, "true");
        params.set(CENTER_WALK_UNDERLAY_REPEATS, "1");
    }
    params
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

/// A satin column along `points`, as wide as `widths` says at each, never narrower than `floor`: its rails, a
/// point on each side of each point square to the line there, a rung across each point between the ends, and its mean width; `None` when
/// the column cannot be drawn so.
fn column(points: &[Point], widths: &[f64], floor: f64, meter: &mut Meter) -> Result<Option<(Path, Mm)>, Exhausted> {
    if points.len() < 2 {
        return Ok(None);
    }
    let last = points.len() - 1;
    let (mut left, mut right) = (Vec::with_capacity(points.len()), Vec::with_capacity(points.len()));
    let mut sewn = Vec::with_capacity(points.len());
    for (i, (&p, &w)) in points.iter().zip(widths).enumerate() {
        let (Some(a), Some(b)) = (points.get(i.saturating_sub(1)), points.get((i + 1).min(last))) else { return Ok(None) };
        let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
        let length = stitchcraft_core::math::hypot(dx, dy);
        if length <= 0.0 {
            return Ok(None);
        }
        let half = w.max(floor) / 2.0;
        sewn.push(2.0 * half);
        let (nx, ny) = (-dy / length * half, dx / length * half);
        let (Ok(l), Ok(r)) = (Point::new(p.x() + nx, p.y() + ny), Point::new(p.x() - nx, p.y() - ny)) else { return Ok(None) };
        left.push(l);
        right.push(r);
    }
    let width = Mm::new(mean(points, &sewn)).ok();
    let Some(width) = width else { return Ok(None) };
    // A rung across every point between the ends, so the rails pair as drawn, the closer of 2 points apart.
    let rungs: Vec<[Point; 2]> = left.iter().zip(&right).skip(1).take(last.saturating_sub(1)).map(|(&l, &r)| [l, r]).collect();
    match crate::generators::satin::drawn::from_rails([left, right], rungs, [0.0, 0.0], meter)? {
        Ok(drawn) => Ok(Some((drawn.path(), width))),
        Err(_) => Ok(None),
    }
}

/// `SC-I0902` for a centre line of the area `id` whose column cannot be drawn, which keeps its tripled run.
fn refused(id: &ElementId) -> Diagnostic {
    Diagnostic::new(Code::AutoSatinFilled, "A satin column cannot follow this narrow part (x/thin-parts), so it runs, tripled.")
        .with_element(id.clone())
        .with_fix(Fix::Hint("Draw the part with gentler turns.".to_string()))
}
