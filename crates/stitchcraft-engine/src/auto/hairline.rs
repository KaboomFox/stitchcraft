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
pub(super) fn sewn(id: &ElementId, rest: &ParamSet, narrow: &Narrow, rules: &AutoParams, meter: &mut Meter) -> Result<Sewn, Exhausted> {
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

/// [`drawn`]'s column along `points`, `None` too when it has no section with length on both rails, which the
/// satin column would refuse whole (`SC-E0216`): such a stretch runs, as one that cannot be drawn does.
fn column(points: &[Point], widths: &[f64], meter: &mut Meter) -> Result<Option<(Path, Mm)>, Exhausted> {
    let Some((path, width)) = drawn(points, widths, meter)? else { return Ok(None) };
    Ok(if sews(&path, width, meter)? { Some((path, width)) } else { None })
}

/// Whether the satin column along `path`, `width` wide, with a hairline's settings (no pull and no push), has a
/// section with length on both rails, as the satin column's own reading finds its sections.
fn sews(path: &Path, width: Mm, meter: &mut Meter) -> Result<bool, Exhausted> {
    let mut said = Vec::new();
    let Some(satin) = crate::generators::satin::rails(path, width, Join::Round, &mut said, meter)? else { return Ok(false) };
    let Ok(read) = crate::generators::satin::SatinParams::from_set(&ParamSet::new()) else { return Ok(true) };
    Ok(!crate::generators::satin::ripple_sections(&satin, &read.params, &mut said, meter)?.is_empty())
}

/// A satin column along `points`, as wide as `widths` says at each, never narrower than [`FLOOR`]: its rails, a
/// point on each side of each point square to the line there, a rung across each point between the ends, and
/// its mean width; `None` when the column cannot be drawn so.
fn drawn(points: &[Point], widths: &[f64], meter: &mut Meter) -> Result<Option<(Path, Mm)>, Exhausted> {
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
    Diagnostic::new(
        Code::AutoHairlineRuns,
        "A satin column cannot follow this hairline where it turns, so it sews there as a running stitch along its middle.",
    )
    .with_element(id.clone())
    .with_fix(Fix::Hint("Draw the hairline with gentler turns, or wider than the design's narrowest satin stroke.".to_string()))
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::{Budget, Point};

    use stitchcraft_core::{Code, ElementId, Mm};
    use stitchcraft_params::ParamSet;

    use super::{STEP, column, drawn, measured, sewn, sews, stretches};
    use crate::auto::AutoParams;
    use crate::auto::narrow::Narrow;
    use crate::auto::narrow::{Edges, piece};
    use crate::generators::satin::SATIN_COLUMN;
    use crate::normalize::region::Polygon;
    use crate::normalize::strips::Line;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// The points every 0.1 mm from `from` along each of `legs` in turn, a leg a direction and a count of steps.
    fn walked(from: (f64, f64), legs: &[((f64, f64), usize)]) -> Vec<Point> {
        let (mut x, mut y) = from;
        let mut points = vec![p(x, y)];
        for &((dx, dy), steps) in legs {
            for _ in 0..steps {
                (x, y) = (x + 0.1 * dx, y + 0.1 * dy);
                points.push(p(x, y));
            }
        }
        points
    }

    /// The sizes of `points`' stretches, cut at their sharp corners, each with its first and last point.
    fn cut(points: &[Point]) -> Vec<(usize, Point, Point)> {
        let widths = vec![0.6; points.len()];
        let found = stretches(points, &widths, &mut Budget::DEFAULT.meter()).unwrap();
        found.into_iter().map(|(stretch, _)| (stretch.len(), stretch[0], *stretch.last().unwrap())).collect()
    }

    /// The width of `part`'s middle measured along `line` and smoothed, with the line's points.
    fn along(part: &Polygon, line: &Line) -> (Vec<Point>, Vec<f64>) {
        let mut meter = Budget::DEFAULT.meter();
        let edges = Edges::of(part, piece(part), &mut meter).unwrap();
        measured(line, &edges, &mut meter).unwrap()
    }

    #[test]
    fn req_auto_224_a_line_is_cut_at_each_sharp_corner_and_nowhere_else() {
        // Straight: one stretch. An L: 2, which share the corner. A Z: 3, its 2 corners 2 mm apart.
        let straight = walked((0.0, 0.0), &[((1.0, 0.0), 20)]);
        assert_eq!(cut(&straight), [(21, straight[0], straight[20])]);
        let l = walked((0.0, 0.0), &[((1.0, 0.0), 10), ((0.0, 1.0), 10)]);
        assert_eq!(cut(&l), [(11, l[0], l[10]), (11, l[10], l[20])]);
        let z = walked((0.0, 0.0), &[((1.0, 0.0), 20), ((0.0, 1.0), 20), ((1.0, 0.0), 20)]);
        assert_eq!(cut(&z), [(21, z[0], z[20]), (21, z[20], z[40]), (21, z[40], z[60])]);
        // A U 0.1 mm across, read 0.4 mm before and after each point, is one run of sharp points, and 0.8 mm along
        // either leg it turns back as sharply, to the bit. It is cut once, at the first of them.
        let mut u: Vec<Point> = (0..=10).map(|k| p(f64::from(k) / 10.0, 0.0)).collect();
        u.extend((0..=10).rev().map(|k| p(f64::from(k) / 10.0, 0.1)));
        assert_eq!(cut(&u), [(9, u[0], u[8]), (14, u[8], u[21])]);
    }

    #[test]
    fn req_auto_224_a_line_s_points_closer_than_the_step_are_dropped_at_the_step_kept() {
        // Points exactly the step apart are kept, at 0, 0.15 and 0.3 mm; of 2 points 0.1 mm apart both are kept,
        // the line's ends.
        let bar = Polygon { outline: vec![p(-2.0, 0.0), p(-2.0, 0.6), p(3.0, 0.6), p(3.0, 0.0)], holes: Vec::new() };
        let (points, _) = along(&bar, &Line { points: vec![p(0.0, 0.3), p(0.15, 0.3), p(0.3, 0.3)], closed: false });
        assert_eq!(points.len(), 3, "{points:?}");
        let (points, _) = along(&bar, &Line { points: vec![p(0.0, 0.3), p(0.1, 0.3)], closed: false });
        assert_eq!(points, [p(0.0, 0.3), p(0.1, 0.3)]);
    }

    #[test]
    fn req_auto_224_smoothing_keeps_a_straight_line_and_a_steady_taper() {
        // A part that narrows steadily, from 1.4 mm wide at x -3 to 0.6 mm at x 5, its line every 0.2 mm from 0 to
        // 1 mm: smoothed, the points stay where they are and the widths still change by as much at each.
        let taper = Polygon { outline: vec![p(-3.0, -0.4), p(-3.0, 1.0), p(5.0, 0.6), p(5.0, 0.0)], holes: Vec::new() };
        let line: Vec<Point> = (0..6).map(|k| p(0.2 * f64::from(k), 0.3)).collect();
        let (points, widths) = along(&taper, &Line { points: line.clone(), closed: false });
        assert!(points.iter().zip(&line).all(|(a, b)| a.distance(*b) < 1e-9), "{points:?}");
        assert!(widths.windows(3).all(|w| (w[1] - (w[0] + w[2]) / 2.0).abs() < 1e-6), "{widths:?}");
        assert!(widths[0] > widths[5], "{widths:?}");
    }

    #[test]
    fn req_auto_224_a_closed_line_ends_where_it_starts() {
        // A square ring 0.6 mm wide round a square 2 mm across: its closed line, a point every 0.5 mm, comes back
        // to its first point.
        let ring = Polygon {
            outline: vec![p(-0.3, -0.3), p(-0.3, 2.3), p(2.3, 2.3), p(2.3, -0.3)],
            holes: vec![vec![p(0.3, 0.3), p(1.7, 0.3), p(1.7, 1.7), p(0.3, 1.7)]],
        };
        let square = walked((0.0, 0.0), &[((5.0, 0.0), 4), ((0.0, 5.0), 4), ((-5.0, 0.0), 4), ((0.0, -5.0), 4)]);
        let (points, _) = along(&ring, &Line { points: square[..square.len() - 1].to_vec(), closed: true });
        assert_eq!((points.len(), points.first(), points.last()), (square.len(), Some(&square[0]), Some(&square[0])), "{points:?}");
    }

    #[test]
    fn req_auto_224_a_line_s_points_are_a_step_apart_and_it_keeps_its_last() {
        // A bar 0.6 mm wide and 5 mm long, its line a point every 0.1 mm from 0.1 to 1.0 mm along its middle: no 2 points
        // kept closer than the step, and the last point kept as drawn in place of the one it is too close to.
        let bar = Polygon { outline: vec![p(-2.0, 0.0), p(-2.0, 0.6), p(3.0, 0.6), p(3.0, 0.0)], holes: Vec::new() };
        let mut meter = Budget::DEFAULT.meter();
        let edges = Edges::of(&bar, piece(&bar), &mut meter).unwrap();
        let line = Line { points: (1..=10).map(|k| p(0.1 * f64::from(k), 0.3)).collect(), closed: false };
        let (points, widths) = measured(&line, &edges, &mut meter).unwrap();
        // Kept: 0.1, 0.3, 0.5, 0.7 and 0.9, then 1.0 in place of 0.9; smoothing moves the points between the ends.
        assert_eq!(points.len(), 5, "{points:?}");
        assert!((points[0].x() - 0.1).abs() < 1e-9 && (points[4].x() - 1.0).abs() < 1e-9, "{points:?}");
        assert!(points.windows(2).all(|pair| pair[0].distance(pair[1]) >= STEP - 1e-9), "{points:?}");
        assert!(widths.iter().all(|w| (w - 0.6).abs() < 0.05), "{widths:?}");
    }

    #[test]
    fn diag_sc_i0930_a_stretch_whose_column_has_no_section_runs() {
        // A stretch 0.11 mm long between 2 points, as a script font's s at capitals 5 mm left one: its column
        // is drawn and reads back, but no section of it has length on both rails, so a satin column of it
        // fails whole (`SC-E0216`) and fails its text. It is no column: it runs, with `SC-I0930`.
        let points = [p(1.4395446507551242, -2.9940318302542437), p(1.3649195033913202, -3.0732965848901586)];
        let widths = [0.7116526323896141, 0.6016951867848385];
        let mut meter = Budget::DEFAULT.meter();
        let (path, width) = drawn(&points, &widths, &mut meter).unwrap().unwrap();
        assert!(!sews(&path, width, &mut meter).unwrap());
        assert_eq!(column(&points, &widths, &mut meter).unwrap(), None);
    }

    #[test]
    fn diag_sc_i0930_a_stretch_still_folding_halved_twice_runs_in_quarters() {
        // A half circle 1 mm round, in a part 4 mm wide: it turns gently, so it isn't cut, but its inner rail,
        // 2 mm in, folds over itself at any length. Halved twice, each quarter runs and says so: 4 runs, no column.
        let part = Polygon { outline: vec![p(-3.0, -3.0), p(-3.0, 3.0), p(3.0, 3.0), p(3.0, -3.0)], holes: Vec::new() };
        let arc: Vec<Point> = (0..=20)
            .map(|k| {
                let (sin, cos) = stitchcraft_core::math::sin_cos(std::f64::consts::PI * f64::from(k) / 20.0);
                p(cos, sin)
            })
            .collect();
        let narrow = Narrow { part, lines: vec![Line { points: arc, closed: false }], width: Mm::new(4.0).unwrap() };
        let id = ElementId::new("arc").unwrap();
        let (pieces, said) = sewn(&id, &ParamSet::new(), &narrow, &AutoParams::defaults(), &mut Budget::DEFAULT.meter()).unwrap();
        let columns = pieces.iter().filter(|(_, params)| params.get(SATIN_COLUMN).is_some()).count();
        assert_eq!((pieces.len(), columns), (4, 0), "{pieces:?}");
        assert!(said.len() == 4 && said.iter().all(|d| d.code == Code::AutoHairlineRuns && d.element.as_ref() == Some(&id)), "{said:?}");
    }
}
