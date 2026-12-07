//! Unit tests of the running stitch's steps; the conformance cases are in `tests/suite/running.rs`.

use stitchcraft_core::Budget;

use super::*;
use crate::normalize::stroke::Piece;

/// Evenly spaced lengths from `pattern`, without random length.
fn even(pattern: &[f64]) -> Lengths {
    Lengths { pattern: pattern.to_vec(), next: 0, random: None }
}

fn fitted(length: f64, pattern: &[f64], min: f64) -> Vec<f64> {
    fit(length, &mut even(pattern), min, None, &mut Budget::DEFAULT.meter()).unwrap()
}

fn close(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
}

#[test]
fn spans_are_divided_evenly() {
    // A whole number of stitches long: no extra stitch for rounding.
    assert!(close(&fitted(10.0, &[2.5], 0.3), &[2.5; 4]));
    assert!(close(&fitted(0.1 + 0.2 + 0.7, &[0.5], 0.0), &[0.5; 2]), "0.1 + 0.2 + 0.7 is not exactly 1");
    // A little more: one more stitch, all of them shorter.
    assert!(close(&fitted(10.1, &[2.5], 0.3), &[2.02; 5]));
    // Shorter than one stitch: one stitch. No pattern at all: one stitch too.
    assert!(close(&fitted(1.0, &[2.5], 0.3), &[1.0]));
    assert!(close(&fitted(4.0, &[], 0.3), &[4.0]));
}

#[test]
fn patterns_carry_on_from_span_to_span() {
    let mut lengths = even(&[3.0, 1.0]);
    let mut meter = Budget::DEFAULT.meter();
    let first = fit(8.0, &mut lengths, 0.3, None, &mut meter).unwrap();
    assert!(close(&first, &[3.0, 1.0, 3.0, 1.0]));
    // The next span starts where the pattern left off, and shrinks the stitches to end on its corner.
    let second = fit(3.6, &mut lengths, 0.3, None, &mut meter).unwrap();
    assert!(close(&second, &[2.7, 0.9]));
    assert_eq!(lengths.next, 6);
}

#[test]
fn stitches_shrunk_below_the_shortest_stitch_join_a_neighbour() {
    // 0.7 mm of a (0.6, 5) pattern: 5.6 mm of pattern shrunk to an eighth, 0.075 and 0.625; the first is
    // too short and joins the second.
    assert!(close(&fitted(0.7, &[0.6, 5.0], 0.3), &[0.7]));
    // Three stitches, 10/7, 5/7 and 20/7, where the middle one is too short: it joins the shorter of its
    // neighbours, the first.
    assert!(close(&fitted(5.0, &[2.0, 1.0, 4.0], 0.8), &[15.0 / 7.0, 20.0 / 7.0]));
    // Neighbours of the same length: the earlier one.
    assert!(close(&fitted(4.0, &[2.0, 1.0, 2.0], 0.9), &[2.4, 1.6]));
}

#[test]
fn short_lengths_are_raised_to_twice_the_shortest_stitch() {
    let mm = |v: f64| Mm::new(v).unwrap();
    let mut warnings = Vec::new();
    assert_eq!(pattern("running_stitch_length_mm", &[mm(2.5)], 0.3, &mut warnings), [2.5]);
    assert_eq!(pattern("running_stitch_length_mm", &[mm(0.6)], 0.3, &mut warnings), [0.6], "exactly twice is enough");
    assert!(warnings.is_empty());
    assert_eq!(pattern("running_stitch_length_mm", &[mm(0.5)], 0.3, &mut warnings), [0.6]);
    assert_eq!(pattern("running_stitch_length_mm", &[mm(0.2), mm(3.0), mm(0.4)], 0.3, &mut warnings), [0.6, 3.0, 0.6]);
    assert_eq!(pattern("running_stitch_length_mm", &[], 0.3, &mut warnings), [0.6]);
    let messages: Vec<String> = warnings.iter().map(ToString::to_string).collect();
    assert_eq!(
        messages,
        [
            "warning SC-W0402: The stitch length 0.5 mm (`running_stitch_length_mm`) is shorter than twice the shortest stitch (0.3 mm), so 0.6 mm is used.",
            "warning SC-W0402: The stitch lengths 0.2, 0.4 mm (`running_stitch_length_mm`) are shorter than twice the shortest stitch (0.3 mm), so 0.6 mm is used for each.",
            "warning SC-W0402: No stitch length is given (`running_stitch_length_mm`), so 0.6 mm, twice the shortest stitch, is used.",
        ]
    );
}

#[test]
fn millimetres_read_well() {
    assert_eq!((mm(2.5), mm(0.3), mm(10.0), mm(0.0), mm(0.126)), ("2.5".into(), "0.3".into(), "10".into(), "0".into(), "0.13".into()));
}

#[test]
fn the_budget_bounds_the_work_and_the_stitches() {
    let mut meter = Budget { max_stitches: u32::MAX, max_work: 3 }.meter();
    assert_eq!(fit(100.0, &mut even(&[1.0]), 0.3, None, &mut meter), Err(Exhausted::Work));
    // A span's stitches must fit in the stitches left, though they spend none.
    let mut meter = Budget { max_stitches: 100, max_work: u64::MAX }.meter();
    assert_eq!(fit(100.0, &mut even(&[1.0]), 0.3, None, &mut meter).map(|lengths| lengths.len()), Ok(100));
    assert_eq!(meter.stitches_left(), 100);
    assert_eq!(fit(100.0, &mut even(&[1.0]), 0.3, None, &mut Budget { max_stitches: 99, max_work: u64::MAX }.meter()), Err(Exhausted::Stitches));
}

fn point(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A piece through `points`, with no corners (the needles given to [`space`] say which are corners).
fn piece(points: &[(f64, f64)]) -> Piece {
    Piece { points: points.iter().map(|(x, y)| point(*x, *y)).collect(), corners: Vec::new() }
}

#[test]
fn sides_leave_circles_where_they_cross_them() {
    let near = |t: Option<f64>, expected: f64| t.is_some_and(|t| (t - expected).abs() < 1e-12);
    let leaves = |p: (f64, f64), q: (f64, f64)| leaves(Point::ORIGIN, 1.0, point(p.0, p.1), point(q.0, q.1));
    assert!(near(leaves((0.0, 0.0), (2.0, 0.0)), 0.5));
    assert!(near(leaves((0.5, 0.0), (2.0, 0.0)), 1.0 / 3.0), "moving away from the centre");
    assert!(near(leaves((0.5, 0.0), (-2.0, 0.0)), 0.6), "passing the centre first");
    assert!(near(leaves((0.0, 0.0), (1.0, 0.0)), 1.0), "ending on the circle");
    assert!(near(leaves((1.0, 0.0), (1.0, 0.0)), 0.0), "a side that does not move, on the circle");
    assert_eq!(leaves((0.0, 0.0), (0.5, 0.0)), None, "still inside");
    // Off the axes, round a centre away from the origin, outwards and past the centre: the point is on
    // the circle, and the side is inside it until there.
    let centre = point(1.0, 1.0);
    for (p, q) in [((1.3, 1.4), (2.8, 3.4)), ((1.5, 1.2), (1.5, 4.0)), ((0.2, 1.5), (3.0, -0.5))] {
        let (p, q) = (point(p.0, p.1), point(q.0, q.1));
        let t = super::leaves(centre, 1.5, p, q).unwrap();
        assert!((p.lerp(q, t).distance(centre) - 1.5).abs() < 1e-12, "{p:?} {q:?} {t}");
        assert!(p.lerp(q, t - 1e-6).distance(centre) < 1.5, "the first crossing");
    }
}

#[test]
fn the_farthest_point_from_both_ends() {
    let mut meter = Budget::DEFAULT.meter();
    // A closed square: the far corner.
    let square = piece(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]);
    let along = Along::new(&square.points, &mut meter).unwrap();
    let (distance, far) = along.farthest(point(0.0, 0.0), point(0.0, 0.0), &mut meter).unwrap().unwrap();
    assert_eq!((distance, far.point, far.at), (2.0_f64.sqrt(), point(1.0, 1.0), 2.0));
    // A U whose ends are 0.5 apart: halfway along the bottom, not at either corner.
    let u = piece(&[(0.0, 0.0), (0.0, 1.0), (0.5, 1.0), (0.5, 0.0)]);
    let along = Along::new(&u.points, &mut meter).unwrap();
    let (distance, far) = along.farthest(point(0.0, 0.0), point(0.5, 0.0), &mut meter).unwrap().unwrap();
    assert_eq!((distance, far.point, far.at), (1.0625_f64.sqrt(), point(0.25, 1.0), 1.25));
    // The same U turned and moved away from the origin: every coordinate matters.
    let (s, e) = ((1.0, 2.0), (1.3, 2.4));
    let turned = piece(&[s, (0.2, 2.6), (0.5, 3.0), e]);
    let along = Along::new(&turned.points, &mut meter).unwrap();
    let (distance, far) = along.farthest(point(s.0, s.1), point(e.0, e.1), &mut meter).unwrap().unwrap();
    assert!((distance - 1.0625_f64.sqrt()).abs() < 1e-12 && far.point.distance(point(0.35, 2.8)) < 1e-12 && (far.at - 1.25).abs() < 1e-12);
    // Nothing is that far: no crossing.
    let line = piece(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]);
    let along = Along::new(&line.points, &mut meter).unwrap();
    assert!(along.crossing(&along.vertex(0), 5.0, &along.vertex(2), &mut meter).unwrap().is_none());
    // Two points equally far: the first.
    let triangle = piece(&[(0.0, 0.0), (1.0, 1.0), (1.0, -1.0), (0.0, 0.0)]);
    let along = Along::new(&triangle.points, &mut meter).unwrap();
    let (_, far) = along.farthest(point(0.0, 0.0), point(0.0, 0.0), &mut meter).unwrap().unwrap();
    assert_eq!(far.point, point(1.0, 1.0));
}

/// [`space`] on needles at `ats` along `piece` (those in `corners` on corners), for a shortest stitch of
/// 0.3 and a longest length of 2.5: the positions of the needles it keeps or adds.
fn spaced(piece: &Piece, ats: &[f64], corners: &[f64]) -> Option<Vec<f64>> {
    let mut meter = Budget::DEFAULT.meter();
    let along = Along::new(&piece.points, &mut meter).unwrap();
    let needles = ats.iter().map(|at| Needle { corner: corners.contains(at), ..along.needle(*at) }).collect();
    let kept = space(needles, &along, 0.3, 2.5, &mut meter).unwrap()?;
    assert!(kept.iter().all(|n| n.point.distance(along.needle(n.at).point) < 1e-12), "points match their distances along");
    Some(kept.iter().map(|n| (n.at * 1e9).round() / 1e9).collect())
}

#[test]
fn needles_closer_than_the_shortest_stitch_are_dropped() {
    let line = piece(&[(0.0, 0.0), (10.0, 0.0)]);
    let even = Some(vec![0.0, 2.5, 5.0, 7.5, 10.0]);
    assert_eq!(spaced(&line, &[0.0, 2.5, 5.0, 7.5, 10.0], &[]), even, "nothing to do");
    assert_eq!(spaced(&line, &[0.0, 2.5, 2.6, 5.0, 7.5, 10.0], &[]), even, "the later of two close needles goes");
    // A corner drops the needle before it instead; the stitch to it is then too long, and is halved.
    assert_eq!(spaced(&line, &[0.0, 2.5, 2.6, 5.0, 7.5, 10.0], &[2.6]), Some(vec![0.0, 1.3, 2.6, 5.0, 7.5, 10.0]));
    // ... but not the start, nor another corner: then it goes itself.
    assert_eq!(spaced(&line, &[0.0, 0.1, 2.5, 5.0, 7.5, 10.0], &[0.1]), even);
    assert_eq!(spaced(&line, &[0.0, 2.5, 2.6, 5.0, 7.5, 10.0], &[2.5, 2.6]), even);
    // The end drops whatever is too close before it, corners too.
    assert_eq!(spaced(&line, &[0.0, 2.5, 5.0, 7.5, 9.9, 10.0], &[9.9]), even);
    // A stitch more than twice the longest length is split a longest length at a time.
    assert_eq!(spaced(&line, &[0.0, 10.0], &[]), even);
}

#[test]
fn a_closed_piece_goes_by_way_of_its_farthest_point() {
    let square = piece(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]);
    assert_eq!(spaced(&square, &[0.0, 4.0], &[]), Some(vec![0.0, 2.0, 4.0]));
    // All of it within the shortest stitch of its ends: nothing to stitch.
    let tiny = piece(&[(0.0, 0.0), (0.15, 0.0), (0.15, 0.15), (0.0, 0.15), (0.0, 0.0)]);
    assert_eq!(spaced(&tiny, &[0.0, 0.6], &[]), None);
}

/// [`stitch_piece`] along `points` with the corners at `corners` (indices), for one stitch length, a
/// shortest stitch of 0.3 and a deviation budget of 0.18: the needle points, rounded to a micrometre.
fn stitched(points: &[(f64, f64)], corners: &[usize], length: f64) -> Vec<(f64, f64)> {
    let mut meter = Budget::DEFAULT.meter();
    let piece = Piece { corners: corners.to_vec(), ..piece(points) };
    let along = Along::new(&piece.points, &mut meter).unwrap();
    let run = stitch_piece(&along, (&piece.corners, 0), &mut even(&[length]), 0.3, 0.18, &mut meter).unwrap().unwrap();
    run.iter().map(|q| ((q.x() * 1e6).round() / 1e6, (q.y() * 1e6).round() / 1e6)).collect()
}

#[test]
fn corners_closer_than_the_shortest_stitch_along_the_path_are_not_cut() {
    // The second of two corners 0.2 apart: its spans are joined, and the 5.2 mm after the first corner
    // take three even stitches.
    let step = stitched(&[(0.0, 0.0), (5.0, 0.0), (5.0, 0.2), (10.0, 0.2)], &[1, 2], 2.5);
    assert_eq!(step, [(0.0, 0.0), (2.5, 0.0), (5.0, 0.0), (6.533333, 0.2), (8.266667, 0.2), (10.0, 0.2)]);
    // A corner 0.2 before the end: the last span runs on to the end.
    let hook = stitched(&[(0.0, 0.0), (10.0, 0.0), (10.0, 0.2)], &[1], 2.5);
    assert_eq!(hook, [(0.0, 0.0), (2.04, 0.0), (4.08, 0.0), (6.12, 0.0), (8.16, 0.0), (10.0, 0.2)]);
}

#[test]
fn a_corner_keeps_its_needle_over_the_points_before_it() {
    // The path folds back before the corner at (2, 0.2), so the even spacing puts a needle at (2.1, 0),
    // 0.22 from the corner in a straight line. The needle goes, not the corner. The stitch to the corner
    // would miss the fold's end, (3, 0), by 1 mm: it goes there first, in 2 stitches of 1.5 mm.
    let fold = stitched(&[(0.0, 0.0), (3.0, 0.0), (3.0, 0.2), (2.0, 0.2), (2.0, 5.0)], &[3], 2.5);
    assert_eq!(fold, [(0.0, 0.0), (1.5, 0.0), (3.0, 0.0), (2.0, 0.2), (2.0, 2.6), (2.0, 5.0)]);
}

/// [`follow`] from the first point of `points` to the last, for a deviation budget, a shortest stitch of
/// 0.3 and the `longest` stitch: the needle points.
fn followed(points: &[(f64, f64)], budget: f64, longest: f64) -> Vec<Point> {
    let mut meter = Budget::DEFAULT.meter();
    let piece = piece(points);
    let along = Along::new(&piece.points, &mut meter).unwrap();
    let needles = vec![along.vertex(0), along.vertex(points.len() - 1)];
    follow(needles, &along, budget, 0.3, longest, &mut meter).unwrap().iter().map(|n| n.point).collect()
}

#[test]
fn curves_are_split_at_their_farthest_point_while_they_stray_too_far() {
    // (1, 1) and (3, 1) both stray 1 from the stitch: the first is taken, and then nothing strays more
    // than 0.7.
    assert_eq!(
        followed(&[(0.0, 0.0), (1.0, 1.0), (2.0, 0.0), (3.0, 1.0), (4.0, 0.0)], 0.7, 100.0),
        [point(0.0, 0.0), point(1.0, 1.0), point(4.0, 0.0)]
    );
    // Straying exactly the budget is not too far.
    assert_eq!(followed(&[(0.0, 0.0), (2.0, 1.0), (4.0, 0.0)], 1.0, 100.0), [point(0.0, 0.0), point(4.0, 0.0)]);
}

#[test]
fn a_split_farther_than_the_longest_stitch_reaches_its_point_in_stitches_along_the_piece() {
    // A fold 4 mm deep and 0.6 mm wide at its mouth: the stitch across the mouth misses the fold's tip by
    // 4 mm. Split there, both halves are longer than the longest stitch, 2.5, and each is split where the
    // piece is half its length from its start.
    let fold: Vec<(f64, f64)> = followed(&[(0.0, 0.0), (4.0, 0.0), (0.0, 0.6)], 0.18, 2.5)
        .iter()
        .map(|q| ((q.x() * 1e6).round() / 1e6, (q.y() * 1e6).round() / 1e6))
        .collect();
    assert_eq!(fold, [(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (2.0, 0.3), (0.0, 0.6)]);
}

#[test]
fn random_lengths_are_frozen() {
    // Seed 42, lengths 2.5 and 1 in turn, ±40 %: the first is a random fraction of its draw (the span's
    // phase), the others lie within 40 % of their length. Frozen, so a saved design keeps its stitches from
    // one version to the next; the values agree with an independent implementation of SplitMix64 and of
    // the formula.
    let mut lengths = Lengths { pattern: vec![2.5, 1.0], next: 0, random: Some(Random::new(0.4, &SplitMix64::new(42))) };
    let draws: Vec<f64> = (0..5).map(|i| lengths.draw(i == 0, 9.0)).collect();
    assert_eq!(draws, [0.4770334515316359, 0.822880904204111, 2.188381433047275, 0.630424134832197, 3.236456153093065]);
}

#[test]
fn an_underlay_walk_too_small_for_a_stitch_is_sewn_as_its_ends() {
    // 0.1 mm long, with stitches no shorter than 0.3 mm: no stitch fits, and the walk is its 2 ends, as
    // Ink/Stitch sews it.
    let walk: Vec<Point> = [(0.0, 0.0), (0.05, 0.01), (0.1, 0.0)].iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect();
    let sewn = along_line(&walk, 2.5, 0.2, 0.3, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(sewn, [walk[0], walk[2]]);
    assert!(along_line(&[], 2.5, 0.2, 0.3, &mut Budget::DEFAULT.meter()).unwrap().is_empty(), "no walk at all");
}

#[test]
fn a_span_spread_again_draws_its_random_lengths_again_from_where_they_began() {
    // A half circle 5 mm across in stitches of 2.5 mm ± 10 %: the 4 of the first try stray more than
    // 0.18 mm from it, so the span is spread again, in 5. Each try draws from where the span's draws began,
    // so the 5 are the generator's first draws, as a fresh one gives them.
    let points: Vec<(f64, f64)> = (0..=60)
        .map(|i| {
            let (sin, cos) = stitchcraft_core::math::sin_cos(std::f64::consts::PI * f64::from(i) / 60.0);
            (2.5 * cos, 2.5 * sin)
        })
        .collect();
    let mut meter = Budget::DEFAULT.meter();
    let piece = piece(&points);
    let along = Along::new(&piece.points, &mut meter).unwrap();
    let ends = (along.vertex(0), along.vertex(points.len() - 1));
    let length = ends.1.at - ends.0.at;
    let fresh = |count: Option<usize>, meter: &mut Meter| {
        let stitches =
            fit(length, &mut Lengths { pattern: vec![2.5], next: 0, random: Some(Random::new(0.1, &SplitMix64::new(1))) }, 0.3, count, meter)
                .unwrap();
        placed(&along, ends, &stitches).iter().map(|needle| needle.point).collect::<Vec<_>>()
    };
    assert_eq!(fresh(None, &mut meter).len(), 5, "4 stitches at first");
    let mut lengths = Lengths { pattern: vec![2.5], next: 0, random: Some(Random::new(0.1, &SplitMix64::new(1))) };
    let spread = spread(&along, ends, &mut lengths, (0.3, 2.75, 0.18), &mut meter).unwrap();
    assert_eq!(spread.iter().map(|needle| needle.point).collect::<Vec<_>>(), fresh(Some(5), &mut meter));
}

#[test]
fn stitches_that_stray_exactly_the_budget_keep_to_it() {
    // As in `follow`: (2, 1) is 1 from the stitch, which is not too far for a budget of 1.
    let mut meter = Budget::DEFAULT.meter();
    let piece = piece(&[(0.0, 0.0), (2.0, 1.0), (4.0, 0.0)]);
    let along = Along::new(&piece.points, &mut meter).unwrap();
    let needles = [along.vertex(0), along.vertex(2)];
    assert!(keeps_to(&needles, &along, 1.0, &mut meter).unwrap());
    assert!(!keeps_to(&needles, &along, 0.999, &mut meter).unwrap());
}

/// The needle points `along_row` puts along the polyline `xy`, in stitches of `length` within 0.2 mm, the
/// shortest 0.3 mm, at random lengths with `jitter`, and in whole stitches from the start with `in_step`.
fn row(xy: &[(f64, f64)], length: f64, jitter: Option<f64>, in_step: bool) -> Vec<(f64, f64)> {
    let points: Vec<Point> = xy.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect();
    let needles = along_row(&points, (length, 0.2, 0.3), jitter, (&SplitMix64::new(7), 0), in_step, &mut Budget::DEFAULT.meter()).unwrap();
    needles.iter().map(|q| ((q.x() * 1e9).round() / 1e9, (q.y() * 1e9).round() / 1e9)).collect()
}

#[test]
fn a_row_in_step_sews_whole_stitches_from_its_start_round_its_corners() {
    // Round a corner at (10, 0): needle points every 3 mm along the row, the corner one of them, and the
    // last stitch what is left.
    let corner = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
    let stepped = [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (9.0, 0.0), (10.0, 0.0), (10.0, 2.0), (10.0, 5.0), (10.0, 8.0), (10.0, 10.0)];
    assert_eq!(row(&corner, 3.0, None, true), stepped);
    // Spread evenly instead, between the corners: 4 stitches of 2.5 mm on each side.
    let even = [(0.0, 0.0), (2.5, 0.0), (5.0, 0.0), (7.5, 0.0), (10.0, 0.0), (10.0, 2.5), (10.0, 5.0), (10.0, 7.5), (10.0, 10.0)];
    assert_eq!(row(&corner, 3.0, None, false), even);
    // A row a whole number of stitches long ends on its last stitch, sewn once.
    assert_eq!(row(&[(0.0, 0.0), (9.0, 0.0)], 3.0, None, true), [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (9.0, 0.0)]);
    // Stitches shorter than twice the shortest are lengthened to it, 0.6 mm here.
    assert_eq!(row(&[(0.0, 0.0), (1.2, 0.0)], 0.2, None, true), [(0.0, 0.0), (0.6, 0.0), (1.2, 0.0)]);
    // Nothing to sew, nothing sewn.
    assert_eq!(row(&[], 3.0, None, true), Vec::<(f64, f64)>::new());
    // A row shorter than the shortest stitch, 0.3 mm here, is sewn as its ends, spread or in step.
    let short = [(0.0, 0.0), (0.1, 0.0)];
    assert_eq!((row(&short, 3.0, None, false), row(&short, 3.0, None, true)), (short.to_vec(), short.to_vec()));
}

#[test]
fn a_row_at_random_lengths_varies_them_whatever_its_steps() {
    let line = [(0.0, 0.0), (30.0, 0.0)];
    let random = row(&line, 3.0, Some(0.5), true);
    assert_eq!(random, row(&line, 3.0, Some(0.5), false));
    assert_ne!(random, row(&line, 3.0, None, false));
    assert!(random.iter().all(|q| q.1 == 0.0 && (0.0..=30.0).contains(&q.0)), "{random:?}");
    assert_eq!((random.first(), random.last()), (Some(&(0.0, 0.0)), Some(&(30.0, 0.0))));
}

#[test]
fn a_row_s_corners_are_its_wide_joins_at_least_twice_the_tolerance_apart() {
    // 2 right-angle joins 1 mm apart, with a tolerance of 0.2 mm: both are corners, and the stitches are spread
    // between them, one of them 1 mm long.
    let step = [(0.0, 0.0), (10.0, 0.0), (10.0, 1.0), (20.0, 1.0)];
    let even = [(0.0, 0.0), (2.5, 0.0), (5.0, 0.0), (7.5, 0.0), (10.0, 0.0), (10.0, 1.0), (12.5, 1.0), (15.0, 1.0), (17.5, 1.0), (20.0, 1.0)];
    assert_eq!(row(&step, 3.0, None, false), even);
}

#[test]
fn a_row_in_step_keeps_its_corner_over_a_needle_point_too_near_it() {
    // A whole stitch ends 0.15 mm before the corner at (9.15, 0), nearer than the shortest stitch: the corner is
    // kept and that needle point left out, and the stitch to the corner, 3.15 mm now, is halved. So is the last.
    let corner = [(0.0, 0.0), (9.15, 0.0), (9.15, 9.0)];
    let kept = [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (7.575, 0.0), (9.15, 0.0), (9.15, 2.85), (9.15, 5.85), (9.15, 7.425), (9.15, 9.0)];
    assert_eq!(row(&corner, 3.0, None, true), kept);
}
