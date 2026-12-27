//! The guided fill's cases: its copies, their order and stagger, its fallbacks and what it says. The guide's
//! preparation and the cutting of its rows are tested in their modules (`line`, `cut`); whole designs in
//! `tests/suite/fill_guided.rs`.

use stitchcraft_core::Budget;

use super::*;
use crate::design::{Segment as Drawn, Subpath};
use crate::generators::tatami::fixture::{p, rectangle};
use crate::generators::tatami::stitches::Stitching as Rows;

const TRAVEL: Travel = Travel { length: 2.5, tolerance: 0.2, min_stitch: 0.3, underpath: true, jump: 3.0 };

/// The open polyline through `points`, as a path.
fn path(points: &[(f64, f64)]) -> Path {
    let start = p(points[0].0, points[0].1);
    Path { subpaths: vec![Subpath { start, segments: points[1..].iter().map(|&(x, y)| Drawn::Line(p(x, y))).collect(), closed: false }] }
}

/// A guided fill along the polyline `guide`, its copies `spacing` apart, in stitches of 3 mm staggered over 4
/// rows, with no underlay and no tatami fill to fall back to.
pub(super) fn guided(guide: &[(f64, f64)], spacing: f64) -> Guided {
    Guided {
        guide: Some(path(guide)),
        anchor: None,
        strategy: Strategy::Copy,
        spacing,
        angle: None,
        smoothness: 0.0,
        stitching: RowStitching { length: 3.0, tolerance: 0.2, jitter: None, staggers: 4.0, position: Position::Flexible },
        skip_last: false,
        beans: vec![0],
        underlay: Vec::new(),
        inset: 0.0,
        expand: 0.0,
        force_locks: false,
        turns: false,
        travel: TRAVEL,
        plain: Plain { fill: None, said: Vec::new() },
    }
}

/// The tatami fill a guided fill falls back to without a guide in these cases: rows 1 mm apart at 0°.
fn plain() -> Fill {
    let stitching = Rows {
        grid: Grid { angle: 0.0, spacing: 1.0, end_spacing: None },
        length: 3.0,
        staggers: 4.0,
        skip_last: false,
        jitter: None,
        clear_ends: false,
        sections: false,
    };
    Fill {
        top: Layer { stitching, travel: TRAVEL, pull: Pull::default(), gap_rows: 0 },
        expand: 0.0,
        underlay: Vec::new(),
        inset: 0.0,
        force_locks: false,
        turns: false,
        edge_run: false,
    }
}

/// The rows `guided`'s guide gives over `piece`.
fn rows(piece: &Polygon, guided: &Guided) -> Vec<Vec<Point>> {
    let meter = &mut Budget::DEFAULT.meter();
    let rings = Rings::new(piece, meter).unwrap();
    let guide = guide_of(guided, meter).unwrap().unwrap();
    copies::rows(piece, &rings, &guide.lines[0], guided, meter).unwrap()
}

/// The y of each of `rows`, which must be level.
fn levels(rows: &[Vec<Point>]) -> Vec<f64> {
    rows.iter()
        .map(|row| {
            let y = row[0].y();
            assert!(row.iter().all(|q| (q.y() - y).abs() < 1e-9), "{row:?}");
            (y * 1e9).round() / 1e9
        })
        .collect()
}

/// The needle points of `copy`, the `i`-th row taken: smoothed, then stitched with its stagger counted from
/// its number, as a copy's are.
fn stitched_row(copy: &[Point], i: usize, guided: &Guided, rng: &SplitMix64, meter: &mut Meter) -> Result<Vec<Point>, Exhausted> {
    #[allow(clippy::cast_precision_loss)]
    stitched::stitched(&stitched::smoothed(copy, guided, meter)?, i as f64, i, guided, rng, meter)
}

fn sew(piece: &Polygon, guided: &Guided) -> Stitched {
    let region = Region { parts: vec![piece.clone()] };
    guided_fill(&region, guided, Some(p(0.0, 0.0)), None, &mut SplitMix64::new(7), &mut Budget::DEFAULT.meter()).unwrap()
}

fn codes(stitched: &Stitched) -> Vec<Code> {
    stitched.warnings.iter().map(|w| w.code).collect()
}

#[test]
fn req_fill_gdd_003_copies_move_square_to_the_line_between_the_guide_s_ends_clockwise_as_drawn() {
    // A guide above a 10 × 4 piece, drawn to the right: its copies move down the page, 1 mm at a time, from
    // the copy 3 mm down, the whole number of spacings the centroid lies from the guide, and those that meet
    // the piece, its edges included, are its rows.
    let piece = rectangle(4.0);
    let right = rows(&piece, &guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0));
    assert_eq!(levels(&right), [0.0, 1.0, 2.0, 3.0, 4.0]);
    // Each is lengthened at both ends by the distance from the guide's end to the piece's farthest corner.
    let reach = 125.0_f64.sqrt();
    let xs: Vec<f64> = right[2].iter().map(|q| q.x()).collect();
    assert_eq!(xs, [-reach, 0.0, 10.0, 10.0 + reach]);
    // Drawn to the left, they move up the page: the piece is behind the guide, and they start 3 copies back.
    let left = rows(&piece, &guided(&[(10.0, -1.0), (0.0, -1.0)], 1.0));
    assert_eq!(levels(&left), [0.0, 1.0, 2.0, 3.0, 4.0]);
    assert_eq!(left[2].first().map(|q| q.x()), Some(10.0 + reach));
    // At guided_fill_angle, 45° clockwise from the x axis: each copy moves 0.71 mm down and 0.71 mm right.
    let turned = rows(&piece, &Guided { angle: Some(45.0), ..guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0) });
    let expected: Vec<f64> = (2..8).map(|k| ((-1.0 + f64::from(k) * std::f64::consts::FRAC_1_SQRT_2) * 1e9).round() / 1e9).collect();
    assert_eq!(levels(&turned), expected);
    assert!((turned[0][0].x() - (-reach + 2.0 * std::f64::consts::FRAC_1_SQRT_2)).abs() < 1e-9, "{:?}", turned[0]);
}

#[test]
fn req_fill_gdd_003_the_copies_start_from_the_guide_where_it_meets_the_piece_and_from_the_centroid_elsewhere() {
    let piece = rectangle(4.0);
    // Across the piece: from the guide itself, a spacing of 1.5 mm each way.
    assert_eq!(levels(&rows(&piece, &guided(&[(0.0, 2.2), (10.0, 2.2)], 1.5))), [0.7, 2.2, 3.7]);
    // Below it, drawn to the right: the copies move down the page, and the centroid, 4 mm up, lies behind
    // the guide, 2 whole spacings: they start 2 copies back, 3 mm up.
    assert_eq!(levels(&rows(&piece, &guided(&[(0.0, 6.0), (10.0, 6.0)], 1.5))), [0.0, 1.5, 3.0]);
    // 3.2 mm away the count is rounded down, to 2 spacings.
    assert_eq!(levels(&rows(&piece, &guided(&[(0.0, -1.2), (10.0, -1.2)], 1.5))), [0.3, 1.8, 3.3]);
}

#[test]
fn req_fill_gdd_004_rows_are_taken_by_their_first_points_along_the_diagonal_of_the_box_round_them() {
    let meter = &mut Budget::DEFAULT.meter();
    let row = |x: f64, y: f64| vec![p(x, y), p(x + 1.0, y)];
    // 3 rows: by how far along the diagonal from (0, 0) to (2, 5) each first point lies, not by x.
    let mut three = vec![row(2.0, 0.0), row(0.0, 5.0), row(1.0, 1.0)];
    copies::sorted(&mut three, meter).unwrap();
    assert_eq!(three, [row(2.0, 0.0), row(1.0, 1.0), row(0.0, 5.0)]);
    // As far along, they keep the order they were found in.
    let mut even = vec![row(1.0, 0.0), row(0.0, 1.0), row(0.0, 0.0)];
    copies::sorted(&mut even, meter).unwrap();
    assert_eq!(even, [row(0.0, 0.0), row(1.0, 0.0), row(0.0, 1.0)]);
    // 2 rows: by x, then by y.
    let mut two = vec![row(1.0, 0.0), row(0.0, 5.0)];
    copies::sorted(&mut two, meter).unwrap();
    assert_eq!(two, [row(0.0, 5.0), row(1.0, 0.0)]);
    let mut level = vec![row(0.0, 5.0), row(0.0, 1.0)];
    copies::sorted(&mut level, meter).unwrap();
    assert_eq!(level, [row(0.0, 1.0), row(0.0, 5.0)]);
    // Off the origin, the diagonal weighs x and y by the box's own width and height: 1 and 2 mm here, so the
    // row 2 mm down comes after the row 1 mm across, and with the box turned the other way, before it.
    let mut tall = vec![row(10.0, 12.0), row(11.0, 10.0), row(10.0, 10.0)];
    copies::sorted(&mut tall, meter).unwrap();
    assert_eq!(tall, [row(10.0, 10.0), row(11.0, 10.0), row(10.0, 12.0)]);
    let mut wide = vec![row(12.0, 10.0), row(10.0, 11.0), row(10.0, 10.0)];
    copies::sorted(&mut wide, meter).unwrap();
    assert_eq!(wide, [row(10.0, 10.0), row(10.0, 11.0), row(12.0, 10.0)]);
    // In a box 4 mm wide and 2 mm tall, 1 mm across counts for more than 1 mm down.
    let mut flat = vec![row(11.0, 10.0), row(10.0, 11.0), row(14.0, 12.0)];
    copies::sorted(&mut flat, meter).unwrap();
    assert_eq!(flat, [row(10.0, 11.0), row(11.0, 10.0), row(14.0, 12.0)]);
}

/// The x of each needle point of the `i`-th row taken along the line from (0, 0) to (20, 0), stitched as
/// `stitching` says.
fn needles(i: usize, stitching: RowStitching) -> Vec<f64> {
    let meter = &mut Budget::DEFAULT.meter();
    let guided = Guided { stitching, ..guided(&[(0.0, 0.0), (1.0, 0.0)], 1.0) };
    let row = stitched_row(&[p(0.0, 0.0), p(20.0, 0.0)], i, &guided, &SplitMix64::new(7), meter).unwrap();
    assert!(row.iter().all(|q| q.y() == 0.0), "{row:?}");
    row.iter().map(|q| (q.x() * 1e9).round() / 1e9).collect()
}

#[test]
fn req_fill_gdd_005_each_row_s_needle_points_start_a_staggers_th_of_a_stitch_further_along() {
    let even = RowStitching { length: 3.0, tolerance: 0.2, jitter: None, staggers: 4.0, position: Position::Flexible };
    // Flexible: the row's first point, then stitches spread evenly from the stagger to its end, here from
    // the first point again.
    let first: Vec<f64> = std::iter::once(0.0).chain((0..=7).map(|k| (f64::from(k) * 20.0 / 7.0 * 1e9).round() / 1e9)).collect();
    assert_eq!(needles(0, even), first);
    let second = needles(1, even);
    assert_eq!(second[..2], [0.0, 0.75]);
    assert_eq!(second.len(), 9, "{second:?}");
    assert_eq!(needles(2, even)[1], 1.5);
    assert_eq!(needles(3, even)[1], 2.25);
    // The fifth row is back where the first started.
    assert_eq!(needles(4, even), needles(0, even));
    // Flexible (stagger): whole stitches from the stagger, the last whatever is left.
    let stagger = RowStitching { position: Position::Stagger, ..even };
    assert_eq!(needles(1, stagger), [0.0, 0.75, 3.75, 6.75, 9.75, 12.75, 15.75, 18.75, 20.0]);
    // Staggers that don't divide a whole turn, and none: every row from its first point (DEV-FILL-033).
    assert_eq!(needles(3, RowStitching { staggers: 2.5, ..stagger })[1], 0.6);
    assert_eq!(needles(3, RowStitching { staggers: 0.0, ..stagger }), needles(0, stagger));
}

#[test]
fn req_fill_gdd_005_a_row_is_smoothed_before_it_is_stitched() {
    // A row with a hairpin turn: smoothed by 1 mm, its needle points keep off the turn's point.
    let meter = &mut Budget::DEFAULT.meter();
    let smooth = Guided { smoothness: 1.0, ..guided(&[(0.0, 0.0), (1.0, 0.0)], 1.0) };
    let copy = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 1.0), p(0.0, 1.0)];
    let row = stitched_row(&copy, 0, &smooth, &SplitMix64::new(7), meter).unwrap();
    assert!(row.iter().all(|q| q.distance(p(10.0, 0.0)) > 0.2), "{row:?}");
    let sharp = stitched_row(&copy, 0, &guided(&[(0.0, 0.0), (1.0, 0.0)], 1.0), &SplitMix64::new(7), meter).unwrap();
    assert!(sharp.contains(&p(10.0, 0.0)), "{sharp:?}");
    assert!(stitched_row(&[], 0, &smooth, &SplitMix64::new(7), meter).unwrap().is_empty());
}

#[test]
fn req_fill_gdd_001_a_guided_fill_sews_its_rows_along_copies_of_its_guide() {
    // A guide with a peak over the middle of a 10 × 4 piece: the rows slant with it, up to the peak and down
    // from it.
    let piece = rectangle(4.0);
    let sewn = sew(&piece, &guided(&[(0.0, -1.0), (5.0, -2.0), (10.0, -1.0)], 0.5));
    assert_eq!(codes(&sewn), []);
    let points: Vec<Point> = sewn.runs.concat();
    assert!(points.len() > 40, "{}", points.len());
    let slant = |a: Point, b: Point| (b.y() - a.y()) / (b.x() - a.x());
    // The rows' stitches, more than 1 mm across: none slants more than the guide, and many as much, those
    // that don't reach over its peak.
    let rows: Vec<f64> =
        points.windows(2).filter(|w| (w[1].x() - w[0].x()).abs() > 1.0).map(|w| slant(w[0], w[1]).abs()).filter(|s| *s < 0.5).collect();
    assert!(rows.iter().all(|s| *s <= 0.2 + 1e-9), "{rows:?}");
    assert!(rows.iter().filter(|s| (*s - 0.2).abs() < 1e-9).count() >= 10, "{rows:?}");
}

#[test]
fn diag_sc_w0331_a_guided_fill_without_a_guide_line_sews_as_a_tatami_fill() {
    let piece = rectangle(4.0);
    let region = Region { parts: vec![piece.clone()] };
    let tatami = tatami_fill(&region, &plain(), Some(p(0.0, 0.0)), None, &mut SplitMix64::new(7), &mut Budget::DEFAULT.meter()).unwrap();
    let said = Diagnostic::new(Code::ParamClamped, "A word reading the tatami fill's settings said.");
    let without = Guided { guide: None, plain: Plain { fill: Some(plain()), said: vec![said.clone()] }, ..guided(&[(0.0, 0.0)], 1.0) };
    let sewn = sew(&piece, &without);
    assert_eq!(sewn.runs, tatami.runs);
    assert_eq!(sewn.warnings[0].message, "This guided fill has no guide line, so it is sewn as a tatami fill with its own settings.");
    assert_eq!(sewn.warnings[1], said);
    // A guide of no length: drawn, but its ends at one point (DEV-FILL-034).
    let dot = Guided { guide: Some(path(&[(5.0, 5.0), (5.0, 5.0)])), ..without.clone() };
    let sewn = sew(&piece, &dot);
    assert_eq!((codes(&sewn), sewn.runs), (vec![Code::FillGuidedNoGuide, Code::ParamClamped], tatami.runs));
    assert_eq!(
        sewn.warnings[0].message,
        "This guided fill's guide line starts and ends at one point, so the fill is sewn as a tatami fill with its own settings."
    );
    // Settings that don't read as a tatami fill's sew nothing, and say so.
    let unread = sew(&piece, &Guided { plain: Plain { fill: None, said: vec![said] }, ..without });
    assert_eq!((unread.runs, unread.warnings.len()), (Vec::<Vec<Point>>::new(), 2));
}

#[test]
fn diag_sc_w0332_a_part_no_copy_of_the_guide_meets_sews_as_a_tatami_fill_at_the_angle_of_the_guide_s_ends() {
    // A strip 10 × 0.4 between the copies 1 mm apart of a guide 1 mm above it: none meets it. It falls back to
    // the tatami fill's rows at the angle of the guide's ends, 1 mm apart, which miss it too, and it is sewn
    // round its outline (SC-W0305).
    let strip = Polygon { outline: vec![p(0.0, 0.3), p(0.0, 0.7), p(10.0, 0.7), p(10.0, 0.3), p(0.0, 0.3)], holes: Vec::new() };
    let missed = sew(&strip, &guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0));
    assert_eq!(codes(&missed), [Code::FillGuidedMissed, Code::FillTooThin]);
    assert_eq!(
        missed.warnings[0].message,
        "No copy of this guided fill's guide meets it, so it is sewn as a tatami fill at the angle of the line between the guide's ends."
    );
    // A strip from y = 1.5 to 2.5, between copies 2 mm apart at 0.7 and 2.7: the tatami row at y = 2, at 0°,
    // the angle of the guide's ends, crosses it.
    let strip = Polygon { outline: vec![p(0.0, 1.5), p(0.0, 2.5), p(10.0, 2.5), p(10.0, 1.5), p(0.0, 1.5)], holes: Vec::new() };
    let mut sewn = sew(&strip, &guided(&[(0.0, -1.3), (10.0, -1.3)], 2.0));
    assert_eq!(codes(&sewn), [Code::FillGuidedMissed]);
    let points = sewn.runs.remove(0);
    assert!(points.windows(2).any(|w| w[0].distance(w[1]) > 2.0 && (w[0].y() - 2.0).abs() < 1e-9 && (w[1].y() - 2.0).abs() < 1e-9), "{points:?}");
}

#[test]
fn diag_sc_w0332_a_missed_part_s_tatami_rows_run_along_the_line_between_the_guide_s_ends() {
    // A guide up the page to the right, at 45° as Ink/Stitch counts angles, 1 mm across from the origin's
    // diagonal: its copies, 2 mm apart, lie 1 and 3 mm across, either side of a strip 0.6 mm wide along it 2 mm
    // across. The tatami fill's rows at 45°, counted from the origin, lie 2 mm across, along the strip.
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let at = |across: f64, along: f64| p((across + along) * r, (across - along) * r);
    let strip = Polygon { outline: vec![at(1.7, 0.0), at(2.3, 0.0), at(2.3, 10.0), at(1.7, 10.0), at(1.7, 0.0)], holes: Vec::new() };
    let (start, end) = (at(1.0, -5.0), at(1.0, 15.0));
    let missed = sew(&strip, &guided(&[(start.x(), start.y()), (end.x(), end.y())], 2.0));
    assert_eq!(codes(&missed), [Code::FillGuidedMissed]);
    let points: Vec<Point> = missed.runs.concat();
    let along = points.windows(2).filter(|w| w[0].distance(w[1]) > 2.0 && ((w[1].x() - w[0].x()) + (w[1].y() - w[0].y())).abs() < 1e-6).count();
    assert!(along >= 3, "{points:?}");
}

#[test]
fn diag_sc_w0332_says_how_many_parts_no_copy_meets() {
    let tally = |pieces, missed, outlined| {
        Tally { pieces, missed, outlined, apart: false, unjoined: false, strategy: Some(Strategy::Copy) }
            .said()
            .map(|d| (d.code, d.message))
            .collect::<Vec<_>>()
    };
    assert_eq!(tally(3, 0, 0), []);
    let one = "No copy of this guided fill's guide meets 1 of its parts, so that part is sewn as a tatami fill at the angle of the line \
               between the guide's ends.";
    assert_eq!(tally(3, 1, 0), [(Code::FillGuidedMissed, one.to_string())]);
    let two = "No copy of this guided fill's guide meets 2 of its parts, so each is sewn as a tatami fill at the angle of the line between \
               the guide's ends.";
    let said = tally(3, 2, 1);
    assert_eq!(said[0], (Code::FillGuidedMissed, two.to_string()));
    assert_eq!(said.iter().map(|(code, _)| *code).collect::<Vec<_>>(), [Code::FillGuidedMissed, Code::FillTooThin]);
}

#[test]
fn req_fill_gdd_007_bean_stitch_sews_each_stitch_of_the_rows_back_and_forth_but_the_travel() {
    let piece = rectangle(4.0);
    let once = guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0);
    let beaned = sew(&piece, &Guided { beans: vec![1], ..once.clone() });
    let plain = sew(&piece, &once);
    // Each stitch of the 3 rows inside the piece, 4 each, goes back and forth; the travel stitches, along
    // the sides, don't.
    let (sewn, beaned) = (plain.runs.concat(), beaned.runs.concat());
    assert!(beaned.len() > sewn.len() + 20, "{} {}", beaned.len(), sewn.len());
    assert!(beaned.windows(3).filter(|w| w[0] == w[2] && w[0] != w[1]).count() >= 12);
    // Short stitches are left out before the bean stitch, so none of its passes is shorter than the shortest.
    assert!(beaned.windows(2).all(|w| w[0] == w[1] || w[0].distance(w[1]) >= TRAVEL.min_stitch - 1e-9), "{beaned:?}");
}

#[test]
fn a_preview_shows_the_rows_or_the_tatami_fill_s_rows_where_the_guide_is_no_use() {
    let meter = &mut Budget::DEFAULT.meter();
    let rng = SplitMix64::new(7);
    let region = Region { parts: vec![rectangle(4.0)] };
    // The rows inside the piece: the copies at 1, 2 and 3 mm, cut by it.
    let along = guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0);
    let segments = top_path(&region, &along, &rng, meter).unwrap();
    let on = |y: f64| [1.0, 2.0, 3.0].iter().any(|row| (y - row).abs() < 1e-9);
    assert!(segments.len() > 9 && segments.iter().all(|s| on(s.start.y()) && on(s.end.y())), "{segments:?}");
    // Without a guide, the tatami fill's rows, or none without one to fall back to.
    let without = Guided { guide: None, plain: Plain { fill: Some(plain()), said: Vec::new() }, ..along.clone() };
    assert_eq!(top_path(&region, &without, &rng, meter).unwrap(), top_rows(&region, &plain(), meter).unwrap());
    assert_eq!(top_path(&region, &Guided { plain: Plain { fill: None, said: Vec::new() }, ..without }, &rng, meter).unwrap(), []);
    // A part no copy meets shows the tatami rows it falls back to.
    let strip =
        Region { parts: vec![Polygon { outline: vec![p(0.0, 1.5), p(0.0, 2.5), p(10.0, 2.5), p(10.0, 1.5), p(0.0, 1.5)], holes: Vec::new() }] };
    let fallback = top_path(&strip, &guided(&[(0.0, -1.3), (10.0, -1.3)], 2.0), &rng, meter).unwrap();
    assert!(!fallback.is_empty() && fallback.iter().all(|s| (s.start.y() - 2.0).abs() < 1e-9 && (s.end.y() - 2.0).abs() < 1e-9), "{fallback:?}");
}

#[test]
fn a_guided_fill_is_charged_to_the_budget() {
    let region = Region { parts: vec![rectangle(4.0)] };
    let along = guided(&[(0.0, -1.0), (5.0, -2.0), (10.0, -1.0)], 0.5);
    let sewn = |work: u64| {
        let budget = Budget { max_stitches: 10_000, max_work: work };
        guided_fill(&region, &along, None, None, &mut SplitMix64::new(7), &mut budget.meter())
    };
    assert!(sewn(Budget::DEFAULT.max_work).is_ok());
    assert!(sewn(100).is_err());
    // A preview's budget holds any number of needle points.
    let preview = |work: u64| top_path(&region, &along, &SplitMix64::new(7), &mut Budget { max_stitches: u32::MAX, max_work: work }.meter());
    assert!(preview(Budget::DEFAULT.max_work).is_ok());
    assert!(preview(100).is_err());
}

#[test]
fn req_fill_gdd_004_each_copy_is_smoothed_by_smoothness_mm_before_the_rows_are_found() {
    // A guide with a peak: its copies keep the peak's point, and smoothed by 1 mm they round it.
    let piece = rectangle(4.0);
    let peak = [(0.0, -1.0), (5.0, -3.0), (10.0, -1.0)];
    let sharp = rows(&piece, &guided(&peak, 1.0));
    let round = rows(&piece, &Guided { smoothness: 1.0, ..guided(&peak, 1.0) });
    assert!(!sharp.is_empty() && sharp.iter().all(|row| row.len() == 5 && row[2].x() == 5.0), "{sharp:?}");
    assert!(!round.is_empty() && round.iter().all(|row| row.len() > 5), "{round:?}");
}

#[test]
fn a_guide_s_angle_is_that_of_the_line_between_its_ends_counter_clockwise_as_drawn() {
    let angle = |guide: &[(f64, f64)]| guide_of(&guided(guide, 1.0), &mut Budget::DEFAULT.meter()).unwrap().unwrap().angle;
    // Up the page to the right, y down: 45°, whatever the guide does between its ends.
    assert!((angle(&[(2.0, 3.0), (5.0, 0.0)]) - 45.0).abs() < 1e-9);
    assert!((angle(&[(2.0, 3.0), (9.0, 9.0), (5.0, 0.0)]) - 45.0).abs() < 1e-9);
    // Down the page to the right: -45°.
    assert!((angle(&[(2.0, 3.0), (5.0, 6.0)]) + 45.0).abs() < 1e-9);
}

/// A guided fill of rings round the line from (4, 2) to (6, 2), half a millimetre apart, with `anchor`.
fn buffered(anchor: Option<Path>) -> Guided {
    Guided { strategy: Strategy::Buffer, anchor, ..guided(&[(4.0, 2.0), (6.0, 2.0)], 0.5) }
}

/// The length of the line through `points`.
fn length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| w[0].distance(w[1])).sum()
}

#[test]
fn req_fill_gdd_011_rings_inside_a_part_are_joined_into_the_row_round_them() {
    let meter = &mut Budget::DEFAULT.meter();
    let piece = rectangle(4.0);
    let rings = Rings::new(&piece, meter).unwrap();
    let guided = buffered(None);
    let guide = guide_of(&guided, meter).unwrap().unwrap();
    // Rings 0.25, 0.75, 1.25 and 1.75 mm round a level guide along the middle of a part 4 mm high lie inside it,
    // and the 5 from 2.25 to 4.25 mm cross its long sides.
    let rows = buffer::rows(&piece, &rings, &guide.lines, &guided, &mut false, meter).unwrap();
    assert_eq!(rows.len(), 9);
    let inside = |row: &Vec<Point>| row.iter().all(|q| q.y() > 0.0 && q.y() < 4.0);
    assert_eq!(rows.iter().map(inside).collect::<Vec<_>>(), [true, true, true, true, false, false, false, false, false]);
    // Joined, the 4 are part of the first ring that crosses the outline. Each join opens both rings for a row
    // spacing and adds 2 steps of about that length between them, so the whole is about as long as its rings.
    let joined = join::joined(&piece, &rings, rows.clone(), (0.5, 3.0, false), meter).unwrap();
    assert_eq!(joined.len(), 5);
    assert_eq!(joined[1..], rows[5..]);
    let whole: f64 = rows[..5].iter().map(|row| length(row)).sum();
    let spliced = length(&joined[0]);
    assert!((spliced - whole).abs() < 0.5, "{spliced} of {whole}");
    for ring in &rows[..4] {
        // Each ring's points are in the joined row, but those of the row spacing it was opened for.
        let kept = ring.iter().filter(|q| joined[0].contains(q)).count();
        assert!(kept + 6 >= ring.len(), "{kept} of {}", ring.len());
    }
    // So the fill sews in one go, without a word.
    let sewn = sew(&piece, &guided);
    assert_eq!((sewn.runs.len(), codes(&sewn)), (1, vec![]));
    // Without a row that closes inside, the rows stay as they are.
    let crossing = rows[4..].to_vec();
    assert_eq!(join::joined(&piece, &rings, crossing.clone(), (0.5, 3.0, false), meter).unwrap(), crossing);
}

#[test]
fn req_fill_gdd_012_a_closed_row_starts_where_the_anchor_line_crosses_it() {
    let meter = &mut Budget::DEFAULT.meter();
    let piece = rectangle(4.0);
    let rings = Rings::new(&piece, meter).unwrap();
    // The anchor line goes up from the guide's middle, across every ring: where it crosses the 4 rings inside
    // the part, each starts, so each crossing is a needle point.
    // The first ring lies a ten-thousandth of a CSS pixel farther out than a quarter of a millimetre.
    let crossings = [p(5.0, 1.75 - offset::ROW_0), p(5.0, 1.25), p(5.0, 0.75), p(5.0, 0.25)];
    let needles = |guided: &Guided, meter: &mut Meter| {
        let guide = guide_of(guided, meter).unwrap().unwrap();
        let lines = rows_of(&piece, &rings, guided, &guide, &SplitMix64::new(7), &mut false, meter).unwrap().unwrap();
        crossings.map(|at| lines.iter().flatten().any(|q| q.distance(at) < 1e-9))
    };
    assert_eq!(needles(&buffered(Some(path(&[(5.0, 2.0), (5.0, -1.0)]))), meter), [true; 4]);
    // Without it, each ring starts beside the place it was joined at, and its needle points fall where they may.
    assert!(needles(&buffered(None), meter).contains(&false));
    // An anchor line that crosses no ring changes nothing.
    let aside = buffered(Some(path(&[(20.0, 0.0), (21.0, 0.0)])));
    let lines = |guided: &Guided, meter: &mut Meter| {
        let guide = guide_of(guided, meter).unwrap().unwrap();
        rows_of(&piece, &rings, guided, &guide, &SplitMix64::new(7), &mut false, meter).unwrap().unwrap()
    };
    assert_ne!(lines(&aside, meter), lines(&buffered(Some(path(&[(5.0, 2.0), (5.0, -1.0)]))), meter));
}

/// How far `q` lies from the line through `line`.
fn away(q: Point, line: &[(f64, f64)]) -> f64 {
    line.windows(2)
        .map(|side| {
            let (a, b) = (p(side[0].0, side[0].1), p(side[1].0, side[1].1));
            let t = (((q.x() - a.x()) * (b.x() - a.x()) + (q.y() - a.y()) * (b.y() - a.y())) / (a.distance(b) * a.distance(b))).clamp(0.0, 1.0);
            q.distance(a.lerp(b, t))
        })
        .fold(f64::INFINITY, f64::min)
}

/// The rows the parallel offset of `guide` gives over a rectangle 10 mm wide and 4 mm high, `spacing` apart.
fn offsets(guide: &Guided) -> Vec<Vec<Point>> {
    let meter = &mut Budget::DEFAULT.meter();
    let piece = rectangle(4.0);
    let rings = Rings::new(&piece, meter).unwrap();
    let line = guide_of(guide, meter).unwrap().unwrap();
    offset::rows(&piece, &rings, &line.lines[0], guide, meter).unwrap()
}

#[test]
fn req_fill_gdd_009_parallel_offset_s_rows_lie_whole_row_spacings_from_the_guide() {
    // A guide bent above the rectangle's top side, from (-1, -1) over (5, 1) to (11, -1): it is offset as
    // drawn, not opened, and lengthened level at both ends.
    let bent = [(-1.0, -1.0), (5.0, 1.0), (11.0, -1.0)];
    let offset = Guided { strategy: Strategy::Offset, ..guided(&bent, 0.5) };
    let line = guide_of(&offset, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!(line.lines, [bent.map(|(x, y)| p(x, y)).to_vec()]);
    let rows = offsets(&offset);
    // It meets the piece, so the rows start from it: row 0, a ten-thousandth of a CSS pixel off it, and on
    // down as the drawing shows them to row 8, the last that meets the piece, then row -1 above it.
    let lengthened = [(-100.0, -1.0), (-1.0, -1.0), (5.0, 1.0), (11.0, -1.0), (100.0, -1.0)];
    let numbers: Vec<f64> = rows.iter().map(|row| (away(row[1], &lengthened) / 0.5).round() * if row[1].y() < -1.0 { -1.0 } else { 1.0 }).collect();
    assert_eq!(numbers, [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, -1.0]);
    assert!((away(rows[0][1], &lengthened) - offset::ROW_0).abs() < 1e-12, "{}", away(rows[0][1], &lengthened));
    // Every point of every row lies its row's distance from the guide, round the bend too, where a copy
    // moved straight down would lie nearer.
    for (row, number) in rows.iter().zip(&numbers).skip(1) {
        assert!(row.len() > 4, "{row:?}");
        for q in row.iter().filter(|q| q.x().abs() < 20.0) {
            assert!((away(*q, &lengthened) - number.abs() * 0.5).abs() < 1e-9, "{q:?} of row {number}");
        }
    }
    let copied = Guided { strategy: Strategy::Copy, ..offset.clone() };
    let copies = rows_of_guide(&copied);
    assert!(copies.iter().flatten().any(|q| (0.0..10.0).contains(&q.x()) && (away(*q, &lengthened) / 0.5).fract() > 0.02));
    // The copy angle moves copies alone.
    assert_eq!(offsets(&Guided { angle: Some(45.0), ..offset.clone() }), rows);
    // A guide of no length gives no line to offset.
    let dot = Guided { guide: Some(path(&[(5.0, 5.0), (5.0, 5.0)])), ..offset };
    assert!(guide_of(&dot, &mut Budget::DEFAULT.meter()).unwrap().is_none());
}

/// The rows a copied `guide` gives over the rectangle.
fn rows_of_guide(guide: &Guided) -> Vec<Vec<Point>> {
    rows(&rectangle(4.0), guide)
}

#[test]
fn req_fill_gdd_009_a_closed_guide_is_offset_as_a_ring_inward_and_outward() {
    // A square ring 2 mm a side inside the rectangle, drawn closed: rows 0 and 1 inside it, where row 2
    // would be a point, and rows -1 to -4 round it, the last 2 across the rectangle's long sides.
    let ring = [(4.0, 1.0), (6.0, 1.0), (6.0, 3.0), (4.0, 3.0), (4.0, 1.0)];
    let offset = Guided { strategy: Strategy::Offset, ..guided(&ring, 0.5) };
    let rows = offsets(&offset);
    let reach: Vec<f64> = rows.iter().map(|row| row.iter().map(|q| (q.y() - 2.0).abs()).fold(0.0, f64::max)).collect();
    let rounded: Vec<f64> = reach.iter().map(|r| (r * 2.0).round() / 2.0).collect();
    assert_eq!(rounded, [1.0, 0.5, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5, 5.0]);
    // Shrunk, it closes. Grown, it starts and ends at the ring's first point moved off its 2 sides.
    assert_eq!(rows[1], [p(4.5, 1.5), p(5.5, 1.5), p(5.5, 2.5), p(4.5, 2.5), p(4.5, 1.5)]);
    assert_eq!((rows[2][0], rows[2][rows[2].len() - 1]), (p(4.0, 0.5), p(3.5, 1.0)));
    // The rings inside the piece are joined, and the fill sews in one go.
    let sewn = sew(&rectangle(4.0), &offset);
    assert_eq!((sewn.runs.len(), codes(&sewn)), (1, vec![]));
    // A closed guide that crosses itself is no ring. Its ends are one point, so it isn't lengthened, and made
    // one line it keeps one loop, here the triangle left of its crossing at (5, 2), which row 0 follows.
    let eight = [(4.0, 1.0), (6.0, 3.0), (6.0, 1.0), (4.0, 3.0), (4.0, 1.0)];
    let crossed = offsets(&Guided { strategy: Strategy::Offset, ..guided(&eight, 0.5) });
    let corners: Vec<(f64, f64)> = crossed[0].iter().map(|q| ((q.x() * 1e3).round() / 1e3, (q.y() * 1e3).round() / 1e3)).collect();
    assert_eq!(corners, [(4.0, 1.0), (5.0, 2.0), (4.0, 3.0), (4.0, 1.0)]);
}

#[test]
fn req_fill_gdd_010_a_buffered_guide_is_every_subpath_with_some_length() {
    let meter = &mut Budget::DEFAULT.meter();
    let line = |from: (f64, f64), to: (f64, f64)| Subpath { start: p(from.0, from.1), segments: vec![Drawn::Line(p(to.0, to.1))], closed: false };
    let two = Path { subpaths: vec![line((6.0, 1.0), (4.0, 1.0)), line((5.0, 5.0), (5.0, 5.0)), line((4.0, 3.0), (6.0, 3.0))] };
    let buffer = Guided { strategy: Strategy::Buffer, guide: Some(two.clone()), anchor: Some(two), ..guided(&[(0.0, 0.0)], 0.5) };
    // The 2 lines, each from its lesser end and the greater first, without the dot, and the anchor line's
    // subpaths as they are. The angle is the first subpath's, as drawn: right to left.
    let guide = guide_of(&buffer, meter).unwrap().unwrap();
    assert_eq!(guide.lines, [vec![p(4.0, 3.0), p(6.0, 3.0)], vec![p(4.0, 1.0), p(6.0, 1.0)]]);
    assert_eq!(guide.anchor, [vec![p(6.0, 1.0), p(4.0, 1.0)], vec![p(5.0, 5.0)], vec![p(4.0, 3.0), p(6.0, 3.0)]]);
    assert_eq!(guide.angle, 180.0);
    // The other strategies take the first subpath alone.
    let first = guide_of(&Guided { strategy: Strategy::Offset, ..buffer.clone() }, meter).unwrap().unwrap();
    assert_eq!(first.lines, [vec![p(6.0, 1.0), p(4.0, 1.0)]]);
    // Dots alone are no guide, and neither is a path of no subpath.
    let dots = Guided { guide: Some(Path { subpaths: vec![line((5.0, 5.0), (5.0, 5.0))] }), ..buffer.clone() };
    assert!(guide_of(&dots, meter).unwrap().is_none());
    assert!(guide_of(&Guided { guide: Some(Path { subpaths: Vec::new() }), ..buffer.clone() }, meter).unwrap().is_none());
    let sewn = sew(&rectangle(4.0), &Guided { plain: Plain { fill: Some(plain()), said: Vec::new() }, ..dots });
    assert_eq!(codes(&sewn), [Code::FillGuidedNoGuide]);
    assert_eq!(sewn.warnings[0].message, "This guided fill's guide line has no length, so the fill is sewn as a tatami fill with its own settings.");
    // The rings round the 2 lines are apart for the first 2 rows and one from the third: 2, 2, 1, and so on.
    let piece = rectangle(4.0);
    let rings = Rings::new(&piece, meter).unwrap();
    let rows = buffer::rows(&piece, &rings, &guide.lines, &buffer, &mut false, meter).unwrap();
    let starts: Vec<(f64, f64)> = rows.iter().take(5).map(|row| (row[0].x(), (row[0].y() * 1e3).round() / 1e3)).collect();
    assert_eq!(starts, [(6.0, 3.25), (6.0, 1.25), (6.0, 3.75), (6.0, 1.75), (6.0, 4.25)]);
}

#[test]
fn the_strategies_read_by_ink_stitch_s_numbers_and_say_what_their_rows_miss() {
    let read = |id: &str| {
        GuidedParams::from_set_as(&[("guided_fill_strategy", id)].into_iter().collect(), StitchType::GuidedFill).unwrap().params.strategy()
    };
    assert_eq!((read("0"), read("1"), read("2")), (Strategy::Copy, Strategy::Offset, Strategy::Buffer));
    assert_eq!(
        STRATEGIES.iter().map(|option| (option.id, option.label, option.offered)).collect::<Vec<_>>(),
        [("0", "Copy", true), ("1", "Parallel offset", true), ("2", "Buffer", true)]
    );
    let said = |strategy, unjoined| {
        Tally { pieces: 2, missed: 1, outlined: 0, apart: unjoined, unjoined, strategy }.said().map(|d| (d.code, d.message)).collect::<Vec<_>>()
    };
    let rest = "1 of its parts, so that part is sewn as a tatami fill at the angle of the line between the guide's ends.";
    assert_eq!(said(None, false), [(Code::FillGuidedMissed, format!("No copy of this guided fill's guide meets {rest}"))]);
    assert_eq!(said(Some(Strategy::Offset), false), [(Code::FillGuidedMissed, format!("No offset curve of this guided fill's guide meets {rest}"))]);
    let rings = said(Some(Strategy::Buffer), true);
    assert_eq!(rings[0], (Code::FillGuidedMissed, format!("No ring round this guided fill's guide leaves a row in {rest}")));
    // With a jump between rows and a ring whose edges didn't join, each is said after it.
    assert_eq!(rings[1].0, Code::FillGuidedApart);
    assert_eq!(rings[2].0, Code::InternalCheckFailed);
    assert!(rings[2].1.starts_with("The edges of a ring round this guided fill's guide didn't join into rings"), "{}", rings[2].1);
    assert_eq!(rings.len(), 3);
    // A strip between the rows of each strategy falls back to a tatami fill, and each says so in its words:
    // 1.3 to 1.7 mm below the guide, between the offset curves 1 and 2 mm from it, and 1.6 to 1.9 mm below it,
    // between the rings 1.5 and 2.5 mm from it.
    let strip = |from: f64, to: f64| Polygon { outline: vec![p(0.0, from), p(0.0, to), p(10.0, to), p(10.0, from), p(0.0, from)], holes: Vec::new() };
    let cases = [
        (Strategy::Offset, strip(0.3, 0.7), "No offset curve of this guided fill's guide meets it"),
        (Strategy::Buffer, strip(0.6, 0.9), "No ring round this guided fill's guide leaves a row in it"),
    ];
    for (strategy, strip, words) in cases {
        let sewn = sew(&strip, &Guided { strategy, ..guided(&[(0.0, -1.0), (10.0, -1.0)], 1.0) });
        assert_eq!(codes(&sewn), [Code::FillGuidedMissed, Code::FillTooThin], "{strategy:?}");
        assert!(sewn.warnings[0].message.starts_with(words), "{}", sewn.warnings[0].message);
    }
}

/// Whether `ask` runs out of each of the budgets from 0 up to the work it takes, `step` apart, and that work.
fn spends(ask: impl Fn(&mut Meter) -> Result<(), Exhausted>, step: usize) -> u64 {
    let mut meter = Budget::DEFAULT.meter();
    ask(&mut meter).unwrap();
    let work = Budget::DEFAULT.max_work - meter.work_left();
    assert!((0..work).step_by(step).all(|less| ask(&mut Budget { max_stitches: u32::MAX, max_work: less }.meter()).is_err()), "{work}");
    work
}

#[test]
fn each_strategy_runs_out_of_a_budget_of_less_work_than_it_takes() {
    let region = Region { parts: vec![rectangle(4.0)] };
    let anchor = Some(path(&[(5.0, 2.0), (5.0, -1.0)]));
    let buffer = Guided { strategy: Strategy::Buffer, anchor, smoothness: 0.2, ..guided(&[(4.0, 2.0), (6.0, 2.0)], 1.5) };
    let offset = Guided { strategy: Strategy::Offset, ..guided(&[(4.0, 1.0), (6.0, 1.0), (6.0, 3.0), (4.0, 3.0), (4.0, 1.0)], 1.5) };
    let sewn = |guided: &Guided, meter: &mut Meter| guided_fill(&region, guided, None, None, &mut SplitMix64::new(7), meter).map(|_| ());
    let shown = |guided: &Guided, meter: &mut Meter| top_path(&region, guided, &SplitMix64::new(7), meter).map(|_| ());
    let work = [spends(|meter| sewn(&buffer, meter), 53), spends(|meter| shown(&buffer, meter), 211)];
    let offsets = [spends(|meter| sewn(&offset, meter), 2_003), spends(|meter| shown(&offset, meter), 9_001)];
    assert!(work.iter().chain(&offsets).all(|work| *work > 5_000), "{work:?} {offsets:?}");
}

#[test]
fn diag_sc_w0333_rows_that_only_meet_a_hole_are_sewn_after_a_jump() {
    use crate::design::{FillRule, Segment as Seg};
    use crate::normalize::region;
    // A shape that the degenerate corpus drew (`tests/degenerate.rs`), buffered round its own outline, which
    // is its anchor line too. Its second part has a hole 0.008 mm wide. No ring round the guide meets that
    // part's outline, so its own rings take the rows' place, and the anchor line cuts them at every corner.
    // The pieces along the hole are joined to nothing that meets the outline: the needle jumps to them.
    let hook =
        Subpath { start: p(4.0, 0.0), segments: vec![Seg::Line(p(2.0, 0.0)), Seg::Cubic(p(0.0, 2.0), p(4.0, 10.0), p(2.0, 2.0))], closed: false };
    let loops = Subpath {
        start: p(6.0, 0.0),
        segments: vec![Seg::Line(p(2.0, 4.0)), Seg::Cubic(p(0.0, 2.0), p(4.0, 2.0), p(2.0, 8.0)), Seg::Line(p(6.0, 2.0))],
        closed: true,
    };
    let path = Path { subpaths: vec![hook, loops] };
    let shape = region::build_clipped(&path, FillRule::NonZero, &[], &mut Budget::DEFAULT.meter()).unwrap().region;
    assert_eq!(shape.parts.iter().map(|part| part.holes.len()).collect::<Vec<_>>(), [0, 1]);
    let buffer = Guided { strategy: Strategy::Buffer, guide: Some(path.clone()), anchor: Some(path), ..guided(&[(0.0, 0.0)], 1.0) };
    let sewn = guided_fill(&shape, &buffer, None, None, &mut SplitMix64::new(7), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(codes(&sewn), [Code::FillGuidedApart]);
    assert_eq!(sewn.warnings[0].message, "The needle finds no way between some rows of this guided fill, so it jumps between them.");
    assert_eq!(sewn.runs.len(), 3, "one part in one go, the other in 2");
    // Rows that cross a hole and not the outline are no such rows: they are joined into the rings round them.
    // Here the offset curves round a closed guide inside a frame's hole, off its middle, sew in one go.
    let ring = [(4.6, 1.6), (5.6, 1.6), (5.6, 2.6), (4.6, 2.6), (4.6, 1.6)];
    let sewn = sew(&crate::generators::tatami::fixture::frame(), &Guided { strategy: Strategy::Offset, ..guided(&ring, 0.25) });
    assert_eq!((sewn.runs.len(), codes(&sewn)), (1, vec![]));
}

#[test]
fn req_fill_tat_014_a_guided_fill_keeps_its_turns_as_stitches_when_asked() {
    // Rows 0.25 mm apart across a strip 10 mm long, closer than the shortest stitch, 0.3 mm, along a bent
    // guide: each row meets the strip's ends at a slant. Without `turn_stitches`, each turn is a stitch too
    // short to sew, and every second row starts at its second needle point inside the strip. With it, each
    // turn is the shortest stitch, and every row keeps a needle point on the strip's ends.
    let strip = Polygon { outline: vec![p(0.0, 0.0), p(0.0, 2.0), p(10.0, 2.0), p(10.0, 0.0), p(0.0, 0.0)], holes: Vec::new() };
    let guided = guided(&[(-2.0, 1.0), (5.0, 0.6), (12.0, 1.0)], 0.25);
    let on_ends = |sewn: &Stitched| sewn.runs.concat().iter().filter(|q| q.x().abs() < 1e-6 || (q.x() - 10.0).abs() < 1e-6).count();
    let plain = sew(&strip, &guided);
    let turned = sew(&strip, &Guided { turns: true, ..guided });
    assert!(on_ends(&turned) >= on_ends(&plain) + 6, "{} on the ends with the turns kept, {} without", on_ends(&turned), on_ends(&plain));
}
