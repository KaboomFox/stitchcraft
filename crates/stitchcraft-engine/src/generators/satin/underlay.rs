//! Underlays (`docs/src/design/algorithms/satin.md` › Underlays): stitches sewn before a satin column's
//! top stitches, which hold the fabric still and lift the top stitches off it, as Ink/Stitch sews them.
//!
//! Each underlay places pairs of points across the column as the top stitches are placed, along the same
//! sections (the `pairs` module), moved in by its insets as negative pull compensation moves a pair, and
//! with nothing drawn at random (the `compensation` module).
//!
//! - The **centre walk** places pairs every `center_walk_underlay_stitch_tolerance_mm`, each moved in until
//!   its ends meet `center_walk_underlay_position` percent of the way from the first rail to the second. A
//!   running stitch of `center_walk_underlay_stitch_length_mm` follows the line through them, there and
//!   back, `center_walk_underlay_repeats` times. Ink/Stitch uses the satin's running stitch tolerance here
//!   in place of the centre walk's own (`DEV-SAT-004`).
//! - The **contour** places pairs every `contour_underlay_stitch_tolerance_mm`, inset by
//!   `contour_underlay_inset_mm` plus `contour_underlay_inset_percent` of the width, and runs a running
//!   stitch along each rail's side. Each side then stops short of the column's start by the first rail's
//!   inset in millimetres and of its end by the second's, as push compensation shortens a rail: a side too
//!   short for that keeps its length (`SC-W0206`). The first rail's side goes towards the end, and the
//!   second's back. Under a zigzag satin, each side first stops where the zigzag's top stitches stop on its
//!   rail ([`Peaks`]): the first at the zigzag's last point on the first rail, and the second at its first
//!   and last points on the second, each where the point meets the side, as Ink/Stitch cuts them. A cut
//!   that would leave less than half a CSS pixel of a side is not made, as for the insets; only a zigzag of
//!   one stitch has one.
//! - The **zigzag** places pairs every half `zigzag_underlay_spacing_mm`, inset by its own insets, which are
//!   half the contour's when left empty. It zigzags to the column's end through one end of each pair, the
//!   rails taking turns, and back through the other ends. Each way, a rail's points lie the spacing apart.
//!   A stitch longer than `zigzag_underlay_max_stitch_length_mm` is split into equal parts.
//!
//! A centre walk with an odd number of repeats ends at the column's end, and the contour, the zigzag and
//! the top stitches then run from the end to the start. The needle goes straight from each part to the
//! next, in equal stitches no longer than the running stitch's length.

use stitchcraft_core::{Code, Diagnostic, Exhausted, Fix, Meter, Mm, Point};

use crate::generators::running::{along_line, raised};
use crate::generators::satin::SatinParams;
use crate::generators::satin::column::Section;
use crate::generators::satin::compensation::{Processor, pushed};
use crate::generators::satin::pairs::{Pair, pairs};
use crate::generators::satin::split::evenly;
use crate::generators::{made, mm, passes};
use crate::normalize::along::Along;

/// Whether the centre walk ends at the column's end: it is on, with an odd number of repeats. The rest of
/// the column is then sewn from its end to its start, as in Ink/Stitch.
pub(crate) fn ends_at_end(params: &SatinParams) -> bool {
    params.center_walk_underlay && params.center_walk_underlay_repeats % 2 == 1
}

/// Where a zigzag satin's top stitches stop on each rail, as inset: its last needle point on the first
/// rail, and its first and last on the second. Its contour underlay stops there too (`REQ-SAT-028`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Peaks {
    /// The last needle point on the first rail.
    first_last: Point,
    /// The first needle point on the second rail.
    second_first: Point,
    /// The last needle point on the second rail.
    second_last: Point,
}

impl Peaks {
    /// The peaks of the zigzag whose pairs, as inset, are `short`, each from the first rail to the second,
    /// in the order the column places them; `None` with no pair. Taken in that order whichever way the run
    /// goes, so an odd centre walk changes nothing (`DEV-SAT-011`).
    pub(crate) fn of(short: &[Pair]) -> Option<Peaks> {
        let ([_, second_first], [first_last, second_last]) = (short.first()?, short.last()?);
        Some(Peaks { first_last: *first_last, second_first: *second_first, second_last: *second_last })
    }
}

/// One underlay, as it is before an end point cuts it in 2 (the `ends` module).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Layer {
    /// The centre walk: one way along its line, sewn `repeats` times there and back.
    Walk { way: Vec<Point>, repeats: u32 },
    /// The contour's 2 sides, in the order they are sewn.
    Contour([Vec<Point>; 2]),
    /// The zigzag's 2 ways, in the order they are sewn, with the longest stitch, when it sets one: longer
    /// stitches are split into equal parts.
    Zigzag { ways: [Vec<Point>; 2], longest: Option<f64> },
}

impl Layer {
    /// Its needle points, each once, whatever its repeats: where it sews.
    pub(crate) fn points(&self) -> impl Iterator<Item = Point> + '_ {
        let ways: Vec<&[Point]> = match self {
            Layer::Walk { way, .. } => vec![way],
            Layer::Contour([a, b]) | Layer::Zigzag { ways: [a, b], .. } => vec![a, b],
        };
        ways.into_iter().flatten().copied()
    }

    /// The layer sewn from the column's other end (`REQ-SAT-034`): each of its ways turned round, in the same
    /// order, so that it lays the same needle points.
    pub(crate) fn mirrored(self) -> Layer {
        let back = |mut way: Vec<Point>| {
            way.reverse();
            way
        };
        match self {
            Layer::Walk { way, repeats } => Layer::Walk { way: back(way), repeats },
            Layer::Contour([a, b]) => Layer::Contour([back(a), back(b)]),
            Layer::Zigzag { ways: [a, b], longest } => Layer::Zigzag { ways: [back(a), back(b)], longest },
        }
    }

    /// Its parts, each a run of needle points, as they are sewn when nothing cuts the column.
    pub(crate) fn parts(self, meter: &mut Meter) -> Result<Vec<Vec<Point>>, Exhausted> {
        Ok(match self {
            Layer::Walk { way, repeats } => vec![passes::sew(&way, repeats, &[], passes::Turn::Listed, meter)?],
            Layer::Contour(sides) => sides.into(),
            Layer::Zigzag { ways: [there, back], longest } => vec![split_long(there, longest, meter)?, split_long(back, longest, meter)?],
        })
    }
}

/// The underlays `params` turn on, for the column cut into `sections`, in the order they are sewn: the
/// centre walk, the contour and the zigzag. The walks keep to the element's shortest stitch, `min_stitch`,
/// the contour stops at a zigzag satin's `peaks`, and what was changed goes to `warnings`.
pub(crate) fn underlays(
    sections: &[Section],
    params: &SatinParams,
    min_stitch: f64,
    peaks: Option<Peaks>,
    warnings: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<Vec<Layer>, Exhausted> {
    let mut layers = Vec::new();
    if params.center_walk_underlay {
        layers.push(centre_walk(sections, params, min_stitch, warnings, meter)?);
    }
    if params.contour_underlay {
        layers.push(Layer::Contour(contour(sections, params, min_stitch, peaks, warnings, meter)?));
    }
    if params.zigzag_underlay {
        layers.push(zigzag(sections, params, meter)?);
    }
    Ok(layers)
}

/// A running stitch of `length` along the line `position` of the way from the first rail to the second
/// (0.5 is the middle), through pairs every `tolerance` moved in until their ends meet there, within
/// `tolerance` of the line: the centre walk's way, and the line a column follows to its start and end.
pub(crate) fn walk_line(
    sections: &[Section],
    position: f64,
    tolerance: f64,
    length: f64,
    min_stitch: f64,
    mitred: bool,
    meter: &mut Meter,
) -> Result<Vec<Point>, Exhausted> {
    let placed = pairs(sections, tolerance, &mut Processor::inset([0.0; 2], [position, 1.0 - position]), meter)?;
    let mut line: Vec<Point> = placed.iter().map(|[a, _]| *a).collect();
    if mitred {
        line = round_corners(line, &drawn_pairs(sections, tolerance, meter)?, None);
    }
    along_line(&line, length, tolerance, min_stitch, meter)
}

/// `parts` sewn one after the other, the needle going straight from where each ends to where the next
/// starts, in equal stitches no longer than `travel`.
pub(crate) fn join(parts: Vec<Vec<Point>>, travel: f64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let mut run: Vec<Point> = Vec::new();
    for part in parts {
        if let (Some(&from), Some(&to)) = (run.last(), part.first()) {
            run.extend(evenly(from, to, travel, meter)?);
        }
        run.extend(part);
    }
    Ok(run)
}

/// The centre walk: a running stitch along the line between the rails at its position, there and back.
fn centre_walk(
    sections: &[Section],
    params: &SatinParams,
    min_stitch: f64,
    warnings: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<Layer, Exhausted> {
    let (position, tolerance) = (params.center_walk_underlay_position / 100.0, params.center_walk_underlay_stitch_tolerance_mm.get());
    let length = raised("center_walk_underlay_stitch_length_mm", params.center_walk_underlay_stitch_length_mm, min_stitch, warnings);
    let way = walk_line(sections, position, tolerance, length, min_stitch, params.mitred(), meter)?;
    Ok(Layer::Walk { way, repeats: params.center_walk_underlay_repeats })
}

/// The contour's 2 sides, in the order they are sewn, each stopping at a zigzag satin's `peaks` on its rail,
/// and short of the column's ends.
fn contour(
    sections: &[Section],
    params: &SatinParams,
    min_stitch: f64,
    peaks: Option<Peaks>,
    warnings: &mut Vec<Diagnostic>,
    meter: &mut Meter,
) -> Result<[Vec<Point>; 2], Exhausted> {
    let inset = params.contour_underlay_inset_mm.map(Mm::get);
    let share = params.contour_underlay_inset_percent.map(|percent| percent / 100.0);
    let tolerance = params.contour_underlay_stitch_tolerance_mm.get();
    let placed = pairs(sections, tolerance, &mut Processor::inset(inset, share), meter)?;
    let length = raised("contour_underlay_stitch_length_mm", params.contour_underlay_stitch_length_mm, min_stitch, warnings);
    let drawn = if params.mitred() { drawn_pairs(sections, tolerance, meter)? } else { Vec::new() };
    let mut side = |rail: usize, pick: fn(&Pair) -> Point, peaks: [Option<Point>; 2]| -> Result<(Vec<Point>, bool), Exhausted> {
        let line = round_corners(placed.iter().map(pick).collect(), &drawn, Some((rail, inset[0] + inset[1] + BETWEEN)));
        let run = stopped(along_line(&line, length, tolerance, min_stitch, meter)?, peaks, meter)?;
        pushed(&run, inset, meter)
    };
    let first_peaks = [None, peaks.map(|p| p.first_last)];
    let second_peaks = [peaks.map(|p| p.second_first), peaks.map(|p| p.second_last)];
    let ((mut first, kept_first), (mut second, kept_second)) = (side(0, |[a, _]| *a, first_peaks)?, side(1, |[_, b]| *b, second_peaks)?);
    if kept_first || kept_second {
        warnings.push(too_short(inset));
    }
    if ends_at_end(params) {
        first.reverse();
    } else {
        second.reverse();
    }
    Ok([first, second])
}

/// The least room between a contour's 2 sides at a mitred corner, in millimetres: a thread's width.
const BETWEEN: f64 = 0.4;

/// The pairs `spacing` apart along `sections` as its rails are drawn, one for each pair an underlay places.
fn drawn_pairs(sections: &[Section], spacing: f64, meter: &mut Meter) -> Result<Vec<Pair>, Exhausted> {
    pairs(sections, spacing, &mut Processor::inset([0.0; 2], [0.0; 2]), meter)
}

/// `line`, an underlay's with one point for each of `drawn`, the column's pairs as its rails are drawn, without
/// what runs out along a mitred corner's divider and back (`REQ-SAT-035`). There the pairs are shorter than the
/// column is wide, and one rail comes back near where it left. A contour's line follows a rail, `side`, and needs
/// the pairs to be so long at least to clear its other line: along the outer rail it goes on round the corner, but
/// for the tip. Without `drawn` the line stays.
fn round_corners(line: Vec<Point>, drawn: &[Pair], side: Option<(usize, f64)>) -> Vec<Point> {
    let long: Vec<f64> = drawn.iter().map(|[a, b]| a.distance(*b)).collect();
    let mut sorted = long.clone();
    sorted.sort_by(f64::total_cmp);
    // Along a line drawn square to its width every pair is as long as it is wide, to rounding.
    let short = 0.97 * sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
    let mut keep = vec![true; line.len()];
    let mut k = 0;
    while k < long.len() {
        let run = long.iter().skip(k).take_while(|&&l| l < short).count();
        // The short pairs, with the whole ones before and after them.
        let corner = drawn.get(k.saturating_sub(1)..(k + run + 1).min(drawn.len())).unwrap_or_default();
        if let (true, Some(before), Some(after)) = (run > 0, corner.first(), corner.last()) {
            let across = [before[0].distance(after[0]), before[1].distance(after[1])];
            let inner = usize::from(across[1] < across[0]);
            let on = |pair: &Pair| if inner == 0 { pair[0] } else { pair[1] };
            let round: f64 = corner.windows(2).map(|two| on(&two[0]).distance(on(&two[1]))).sum();
            if on(before).distance(on(after)) < 0.5 * round {
                for (keep, &l) in keep.iter_mut().zip(&long).skip(k).take(run) {
                    *keep = side.is_some_and(|(rail, least)| rail != inner && l >= least);
                }
            }
        }
        k += run + 1;
    }
    line.into_iter().zip(keep).filter_map(|(point, keep)| keep.then_some(point)).collect()
}

/// The side `run` cut where the points `[start, end]` meet it, at its points nearest them: first after the
/// end, then before the start, as Ink/Stitch cuts a zigzag satin's contour. A cut that would leave less
/// than half a CSS pixel of the side is not made ([`pushed`]).
fn stopped(run: Vec<Point>, [start, end]: [Option<Point>; 2], meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let mut run = run;
    if let Some(end) = end {
        let along = Along::new(&run, meter)?;
        let by = along.length() - along.project(end, meter)?;
        run = pushed(&run, [0.0, by], meter)?.0;
    }
    if let Some(start) = start {
        let by = Along::new(&run, meter)?.project(start, meter)?;
        run = pushed(&run, [by, 0.0], meter)?.0;
    }
    Ok(run)
}

/// `SC-W0206`, for a contour underlay too short to stop `start` millimetres short of the column's start
/// and `end` of its end.
fn too_short([start, end]: [f64; 2]) -> Diagnostic {
    let message = format!(
        "This satin column's contour underlay is too short to stop {} mm short of the column's start and {} mm short of its end, so it keeps its length.",
        mm(start),
        mm(end)
    );
    Diagnostic::new(Code::SatinContourTooShort, message).with_fix(Fix::Hint("Lower `contour_underlay_inset_mm`.".to_string()))
}

/// The zigzag's 2 ways: through one end of each pair, the rails taking turns, and back through the others.
/// Each pair's 2 needle points cost a stitch each.
fn zigzag(sections: &[Section], params: &SatinParams, meter: &mut Meter) -> Result<Layer, Exhausted> {
    let inset = params.zigzag_underlay_inset_mm.map_or(params.contour_underlay_inset_mm.map(|mm| mm.get() / 2.0), |pair| pair.map(Mm::get));
    let percent = params.zigzag_underlay_inset_percent.unwrap_or(params.contour_underlay_inset_percent.map(|percent| percent / 2.0));
    let spacing = params.zigzag_underlay_spacing_mm.get() / 2.0;
    let mut placed = pairs(sections, spacing, &mut Processor::inset(inset, percent.map(|percent| percent / 100.0)), meter)?;
    made(meter, 2 * placed.len())?;
    if ends_at_end(params) {
        placed.reverse();
    }
    let there: Vec<Point> = placed.iter().enumerate().map(|(i, &[a, b])| if i % 2 == 0 { a } else { b }).collect();
    let back: Vec<Point> = placed.iter().enumerate().rev().map(|(i, &[a, b])| if i % 2 == 0 { b } else { a }).collect();
    Ok(Layer::Zigzag { ways: [there, back], longest: params.zigzag_underlay_max_stitch_length_mm.map(Mm::get) })
}

/// `points` with each stitch longer than `longest`, when there is one, split into equal parts.
pub(crate) fn split_long(points: Vec<Point>, longest: Option<f64>, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    let Some(longest) = longest else { return Ok(points) };
    join(points.into_iter().map(|point| vec![point]).collect(), longest, meter)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Budget;

    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    #[test]
    fn a_zigzag_underlay_spends_a_stitch_for_each_needle_point() {
        // A column 10 mm long, its zigzag underlay at the default 3 mm spacing, there and back.
        let sections = [[vec![p(0.0, 0.0), p(10.0, 0.0)], vec![p(0.0, 4.0), p(10.0, 4.0)]]];
        let params = SatinParams::from_set(&stitchcraft_params::ParamSet::new()).unwrap().params;
        let mut meter = Budget::DEFAULT.meter();
        let Layer::Zigzag { ways: [there, back], .. } = zigzag(&sections, &params, &mut meter).unwrap() else { panic!("not a zigzag") };
        assert!(there.len() > 2, "{there:?}");
        assert_eq!(usize::try_from(Budget::DEFAULT.max_stitches - meter.stitches_left()).unwrap(), there.len() + back.len());
    }

    #[test]
    fn a_layer_s_points_are_where_it_sews_each_once() {
        // A walk's way once, whatever its repeats, and a contour's sides and a zigzag's ways in the order they
        // are sewn: what `Column::left_out` judges a column on with its top stitches.
        let (a, b) = (vec![p(0.0, 0.0), p(5.0, 0.0)], vec![p(5.0, 1.0), p(0.0, 1.0)]);
        assert_eq!(Layer::Walk { way: a.clone(), repeats: 3 }.points().collect::<Vec<_>>(), a);
        assert_eq!(Layer::Contour([a.clone(), b.clone()]).points().collect::<Vec<_>>(), [a.clone(), b.clone()].concat());
        assert_eq!(Layer::Zigzag { ways: [b.clone(), a.clone()], longest: Some(2.0) }.points().collect::<Vec<_>>(), [b, a].concat());
    }

    #[test]
    fn parts_are_joined_by_equal_stitches_no_longer_than_the_travel() {
        let meter = &mut Budget::DEFAULT.meter();
        let parts = vec![vec![p(0.0, 0.0), p(1.0, 0.0)], vec![], vec![p(1.0, 5.0)], vec![p(1.0, 6.0)]];
        // 5 mm from the first part to the third, in 3 stitches of 1.67 mm, then 1 mm straight on.
        let joined = join(parts, 2.0, meter).unwrap();
        let want = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 5.0 / 3.0), p(1.0, 10.0 / 3.0), p(1.0, 5.0), p(1.0, 6.0)];
        assert!(joined.len() == want.len() && joined.iter().zip(want).all(|(a, b)| a.distance(b) < 1e-12), "{joined:?}");
        assert!(join(vec![], 2.0, meter).unwrap().is_empty());
    }

    /// The pairs of a column 3 mm wide along x to x = 20 and then along y, its corner mitred: its first rail outside
    /// the corner at (20, 0), its second running out from (17, 3) along the divider to (19.5, 0.5), and back.
    fn mitred_pairs() -> Vec<Pair> {
        let into = (0..=17).map(|x| [p(f64::from(x), 0.0), p(f64::from(x), 3.0)]);
        let out = [18.0, 19.0, 19.5].map(|x| [p(x, 0.0), p(x, 20.0 - x)]);
        let back = [0.5, 1.0, 2.0].map(|y| [p(20.0, y), p(20.0 - y, y)]);
        into.chain(out).chain(back).chain((3..=20).map(|y| [p(20.0, f64::from(y)), p(17.0, f64::from(y))])).collect()
    }

    #[test]
    fn req_sat_035_an_underlay_goes_round_a_mitred_corner_and_not_along_its_divider() {
        let pairs = mitred_pairs();
        let line = |rail: usize| pairs.iter().map(|pair| pair[rail]).collect::<Vec<_>>();
        // The inner rail's contour and the walk leave the 6 shortened pairs out and go straight on.
        let inner = round_corners(line(1), &pairs, Some((1, 0.8)));
        assert_eq!(inner.len(), pairs.len() - 6);
        assert!(inner.iter().all(|q| q.x() <= 17.0 && q.y() >= 3.0), "{inner:?}");
        let middle = round_corners(pairs.iter().map(|[a, b]| a.lerp(*b, 0.5)).collect(), &pairs, None);
        assert_eq!(middle.len(), pairs.len() - 6);
        // The outer rail's goes round but for the tip's 2 pairs, 0.5 mm long; pairs just as long as they need be stay.
        let outer = round_corners(line(0), &pairs, Some((0, 0.8)));
        assert_eq!(outer.len(), pairs.len() - 2);
        assert_eq!(round_corners(line(0), &pairs, Some((0, 0.5))).len(), pairs.len());
        // The same corner turned the other way, its first rail inside.
        let turned: Vec<Pair> = pairs.iter().map(|&[a, b]| [b, a]).collect();
        assert_eq!(round_corners(line(1), &turned, Some((0, 0.8))), inner);
        assert_eq!(round_corners(line(0), &turned, Some((1, 0.8))), outer);
    }

    #[test]
    fn req_sat_035_a_column_that_only_narrows_keeps_its_underlay() {
        // Narrower for 6 mm, both rails going on: the short pairs bring no rail back.
        let pairs: Vec<Pair> = (0..30).map(|x| [p(f64::from(x), 0.0), p(f64::from(x), if (10..16).contains(&x) { 2.0 } else { 3.0 })]).collect();
        let line: Vec<Point> = pairs.iter().map(|pair| pair[1]).collect();
        assert_eq!(round_corners(line.clone(), &pairs, Some((1, 0.8))), line);
        assert_eq!(round_corners(line.clone(), &pairs, None), line);
        // Without the setting no pairs are given, and a line without points stays so.
        assert_eq!(round_corners(line.clone(), &[], Some((1, 0.8))), line);
        assert!(round_corners(Vec::new(), &[], None).is_empty());
    }

    #[test]
    fn req_sat_035_the_walk_and_the_contour_leave_a_divider_out() {
        // The same corner's rails, cut at its divider's foot and tip.
        let sections: Vec<Section> = vec![
            [vec![p(0.0, 0.0), p(17.0, 0.0)], vec![p(0.0, 3.0), p(17.0, 3.0)]],
            [vec![p(17.0, 0.0), p(19.7, 0.0)], vec![p(17.0, 3.0), p(19.7, 0.3)]],
            [vec![p(19.7, 0.0), p(20.0, 0.0), p(20.0, 0.3)], vec![p(19.7, 0.3), p(19.7, 0.3)]],
            [vec![p(20.0, 0.3), p(20.0, 3.0)], vec![p(19.7, 0.3), p(17.0, 3.0)]],
            [vec![p(20.0, 3.0), p(20.0, 20.0)], vec![p(17.0, 3.0), p(17.0, 20.0)]],
        ];
        // How near the corner's tip each underlay comes, by the setting.
        let nearest = |mitred: &str| {
            let set = [("center_walk_underlay", "true"), ("contour_underlay", "true"), (crate::generators::satin::MITRED_CORNERS, mitred)];
            let params = SatinParams::from_set(&set.into_iter().collect()).unwrap().params;
            let layers = underlays(&sections, &params, 0.3, None, &mut Vec::new(), &mut Budget::DEFAULT.meter()).unwrap();
            let near = |points: &[Point]| points.iter().map(|q| q.distance(p(20.0, 0.0))).fold(f64::MAX, f64::min);
            let [Layer::Walk { way, .. }, Layer::Contour([outer, inner])] = &layers[..] else { panic!("{layers:?}") };
            [near(way), near(outer), near(inner)]
        };
        let ([walk, outer, inner], [walked, _, inside]) = (nearest("sharp"), nearest("none"));
        assert!(walked < 1.0 && inside < 1.0, "along the divider: {walked} and {inside}");
        assert!(walk > 1.8 && inner > 3.5 && outer < 1.3, "round it: {walk}, {inner} and {outer}");
        assert_eq!(nearest("round"), [walk, outer, inner]);
    }
}
