//! A satin column's round ends lie on a half circle (`REQ-SAT-038`).

use stitchcraft_core::Budget;

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn rail(points: &[(f64, f64)]) -> Vec<Point> {
    points.iter().map(|&(x, y)| p(x, y)).collect()
}

/// A column along x, `long` mm long and `wide` mm wide about y = 0.
fn band(long: f64, wide: f64) -> [Vec<Point>; 2] {
    [rail(&[(0.0, wide / 2.0), (long, wide / 2.0)]), rail(&[(0.0, -wide / 2.0), (long, -wide / 2.0)])]
}

fn closed(rails: [Vec<Point>; 2], round_ends: &str) -> ([Vec<Point>; 2], [bool; 2]) {
    let (rails, ends) = rounded(rails, which(round_ends), &mut Budget::DEFAULT.meter()).unwrap();
    (rails, ends.map(|end| end.is_some()))
}

#[test]
fn req_sat_038_both_rails_close_in_along_the_half_circle_to_the_shortest_stitch() {
    let (rails, ends) = closed(band(20.0, 4.0), "both");
    assert_eq!(ends, [true, true]);
    for (rail, side) in rails.iter().zip([1.0, -1.0]) {
        // 12 places, the foot, and the same at the other end.
        assert_eq!(rail.len(), 26);
        let (start, end) = rail.split_at(13);
        for (part, middle) in [(start, p(2.0, 0.0)), (end, p(18.0, 0.0))] {
            assert!(part.iter().all(|point| (point.distance(middle) - 2.0).abs() < 1e-9 && point.y() * side > 0.0), "{part:?}");
        }
        assert!((rail[0].y() - 0.4 * side).abs() < 1e-9 && (rail[25].y() - 0.4 * side).abs() < 1e-9, "0.8 mm across");
        assert!(rail[0].x() < 0.05 && rail[25].x() > 19.95);
        assert!(rail.windows(2).all(|pair| pair[1].x() > pair[0].x()), "on along the column: {rail:?}");
        // What is left of the rail stays where it was, to the last bit.
        assert_eq!((rail[12], rail[13]), (p(2.0, 2.0 * side), p(18.0, 2.0 * side)));
    }
    // A column 1 mm wide ends 0.7 mm across, not 0.8.
    let (rails, _) = closed(band(20.0, 1.0), "start");
    assert!((rails[0][0].distance(rails[1][0]) - 0.7).abs() < 1e-9);
}

#[test]
fn req_sat_038_a_rail_with_a_point_on_the_way_in_closes_in_at_the_same_place() {
    // The rail has points 1 and 3 mm in, and closes in between them, 2 mm in.
    let side = |y: f64| rail(&[(0.0, y), (1.0, y), (3.0, y), (20.0, y)]);
    let (rails, ends) = closed([side(2.0), side(-2.0)], "start");
    assert_eq!(ends, [true, false]);
    for (rail, y) in rails.iter().zip([2.0, -2.0]) {
        assert!(rail[12].distance(p(2.0, y)) < 1e-9, "{rail:?}");
        assert_eq!(rail[13..], [p(3.0, y), p(20.0, y)]);
    }
    // A point that comes twice is no bend.
    for at in [0.0, 1.0] {
        let twice = |y: f64| rail(&[(0.0, y), (at, y), (at, y), (20.0, y)]);
        assert_eq!(closed([twice(2.0), twice(-2.0)], "start").1, [true, false], "{at}");
        assert_eq!(closed([twice(-2.0), twice(2.0)], "start").1, [true, false], "{at}, the rails the other way round");
    }
}

#[test]
fn req_sat_038_only_the_ends_asked_for_are_round() {
    for (round_ends, round) in [("none", [false, false]), ("start", [true, false]), ("end", [false, true]), ("both", [true, true])] {
        let (rails, ends) = closed(band(20.0, 4.0), round_ends);
        assert_eq!(ends, round, "{round_ends}");
        assert_eq!([rails[0][0] != p(0.0, 2.0), *rails[0].last().unwrap() != p(20.0, 2.0)], round, "{round_ends}");
        assert_eq!((which(round_ends), named(round)), (round, round_ends));
    }
}

#[test]
fn req_sat_038_an_end_that_is_narrow_slanted_or_bends_at_once_stays_square() {
    let stays = |rails: [Vec<Point>; 2]| {
        let (after, ends) = closed(rails.clone(), "start");
        ends == [false, false] && after == rails
    };
    assert!(stays(band(20.0, 0.79)) && !stays(band(20.0, 0.8)), "narrower than the shortest stitch");
    assert!(!stays(band(2.0, 4.0)) && stays(band(1.1, 4.0)), "as long as the half circle, and too short for one");
    assert!(stays([rail(&[(0.0, 2.0), (20.0, 2.0)]), rail(&[(3.0, -2.0), (20.0, -2.0)])]), "slanted");
    // One rail bends off 1.1 mm in, and 1.3: less and more than 0.6 of half the width.
    let bent = |at: f64| [rail(&[(0.0, 2.0), (at, 2.0), (at + 3.0, 5.0)]), rail(&[(0.0, -2.0), (20.0, -2.0)])];
    assert!(stays(bent(1.1)) && !stays(bent(1.3)));
    // A ring has no end, whichever rail closes.
    let ring = |y: f64| rail(&[(0.0, y), (10.0, y), (10.0, 3.0 * y), (0.0, 3.0 * y), (0.0, y)]);
    assert!(stays([ring(2.0), rail(&[(0.0, -2.0), (20.0, -2.0)])]) && stays([rail(&[(0.0, 2.0), (20.0, 2.0)]), ring(-2.0)]));
    // Nor has a rail without points, or of one.
    assert!(stays([Vec::new(), Vec::new()]) && stays([rail(&[(0.0, 2.0)]), rail(&[(0.0, -2.0), (9.0, -2.0)])]));
}

#[test]
fn req_sat_038_a_rail_that_bends_beside_the_end_closes_in_up_to_the_bend() {
    let (rails, _) = closed([rail(&[(0.0, 2.0), (1.5, 2.0), (4.5, 5.0)]), rail(&[(0.0, -2.0), (20.0, -2.0)])], "start");
    let [bent, straight] = &rails;
    let bend = bent.iter().position(|point| *point == p(1.5, 2.0)).unwrap();
    assert_eq!(bent[bend..], rail(&[(1.5, 2.0), (4.5, 5.0)]));
    assert!(bent[..bend].iter().all(|point| point.x() < 1.5 && (point.distance(p(2.0, 0.0)) - 2.0).abs() < 1e-9));
    assert_eq!(straight[12], p(2.0, -2.0));
}

#[test]
fn req_sat_038_a_rung_in_a_round_end_is_one_beside_its_middle_and_not_one_elsewhere_on_the_line() {
    let [first, second] = band(20.0, 4.0);
    let end = End::of([&first, &second]).unwrap();
    assert!(end.holds([p(0.0, 2.0), p(0.0, -2.0)]) && end.holds([p(1.9, 2.0), p(1.9, -2.0)]));
    assert!(!end.holds([p(2.0, 2.0), p(2.0, -2.0)]) && !end.holds([p(1.9, 2.0), p(2.1, -2.0)]), "past the foot");
    assert!(!end.holds([p(-4.0, 2.0), p(-4.0, -2.0)]) && !end.holds([p(1.0, 5.0), p(1.0, 1.0)]), "as far in, but elsewhere");
    assert!(!end.holds([p(0.0, 4.0), p(0.0, -4.0)]) && end.holds([p(0.0, 3.9), p(0.0, -3.9)]), "the column's width from its middle");
    let [first, second] = band(20.0, 6.0);
    let end = End::of([&first, &second]).unwrap();
    assert!(end.holds([p(0.0, 5.9), p(0.0, -5.9)]) && !end.holds([p(0.0, 6.0), p(0.0, -6.0)]), "of a wider one too");
}

#[test]
fn req_sat_038_closing_an_end_in_costs_a_unit_for_each_point() {
    // The least work that is enough.
    let cost = |round_ends: &str| {
        let enough = |work: &u64| rounded(band(20.0, 4.0), which(round_ends), &mut Budget { max_stitches: 1, max_work: *work }.meter()).is_ok();
        (0..100).find(enough).unwrap()
    };
    // 4 points, and at the end those that closed the start in as well.
    assert_eq!([cost("none"), cost("start"), cost("end"), cost("both")], [0, 4, 4, 4 + 28]);
}
