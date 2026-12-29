//! Unit tests of the lines that sew the smallest letters, on their bounds; the conformance cases are in
//! `tests/suite/auto_small_lines.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_core::{Budget, math};
use stitchcraft_plan::Rgb;

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The part of element `at` with the outline through `points`.
fn part(at: usize, points: &[(f64, f64)]) -> Part {
    let outline: Vec<Point> = points.iter().chain(points.first()).map(|&(x, y)| p(x, y)).collect();
    Part { at, colour: Rgb::new(0, 0, 200), bounds: Envelope::of(&outline), area: Polygon { outline, holes: Vec::new() } }
}

fn rect(at: usize, (x, y): (f64, f64), (w, h): (f64, f64)) -> Part {
    part(at, &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)])
}

/// The points of the line that sews `part`.
fn sewn(part: &Part, ends: Ends) -> Option<Vec<Point>> {
    let line = line(&part.area, ends, &mut meter()).unwrap()?;
    let on = line.segments.iter().map(|segment| if let Segment::Line(to) = segment { *to } else { panic!("{segment:?}") });
    Some(std::iter::once(line.start).chain(on).collect())
}

/// A t with a stem 0.5 mm wide and 3 high, and a bar `out` mm out on both sides.
fn t(out: f64) -> Part {
    let (left, right) = (1.0 - out, 1.5 + out);
    part(
        0,
        &[
            (1.0, 0.0),
            (1.5, 0.0),
            (1.5, 0.8),
            (right, 0.8),
            (right, 1.2),
            (1.5, 1.2),
            (1.5, 3.0),
            (1.0, 3.0),
            (1.0, 1.2),
            (left, 1.2),
            (left, 0.8),
            (1.0, 0.8),
        ],
    )
}

/// How near the line through `points` comes to `to`.
fn near(points: &[Point], to: Point) -> f64 {
    let at = |pair: &[Point]| (0..=50).map(|k| pair[0].lerp(pair[1], f64::from(k) / 50.0).distance(to)).fold(f64::INFINITY, f64::min);
    points.windows(2).map(at).fold(f64::INFINITY, f64::min)
}

#[test]
fn req_auto_276_the_tall_letters_of_a_word_are_85_in_100_no_higher() {
    let word = |heights: &[f64]| {
        let parts: Vec<Part> = heights.iter().enumerate().map(|(at, &h)| rect(at, (at as f64, 5.0), (0.5, h))).collect();
        tall(high(&parts.iter().collect::<Vec<_>>()))
    };
    assert_eq!(word(&[2.0, 3.0, 1.0]), 3.0);
    // Of 6 letters the highest, and of 7 the one below it.
    assert_eq!(word(&[6.0, 5.0, 4.0, 3.0, 2.0, 1.0]), 6.0);
    assert_eq!(word(&[7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]), 6.0);
    // 17 of 20 are 85 in 100, and the 18th is the first above them.
    assert_eq!(word(&(1..=20).map(f64::from).collect::<Vec<_>>()), 18.0);
}

#[test]
fn req_auto_276_a_stroke_sews_there_and_back_along_its_middle() {
    let stick = rect(0, (1.0, 2.0), (0.4, 3.0));
    let line = sewn(&stick, Ends::default()).unwrap();
    assert!(line.iter().all(|at| (at.x() - 1.2).abs() < 0.05), "{line:?}");
    // From the foot up to the head, and back to the foot, where it leaves.
    let (first, last) = (line[0], line[line.len() - 1]);
    assert!(first.y() > 4.5 && first.distance(last) < 0.1, "{line:?}");
    assert!(near(&line, p(1.2, 2.3)) < 0.1);
    // Where the next letter is reached from its head it goes there, and passes the stroke once more or not at all.
    let line = sewn(&stick, [Some(p(1.0, 5.0)), Some(p(1.4, 2.0))]).unwrap();
    assert!(line[0].y() > 4.5 && line[line.len() - 1].y() < 2.5, "{line:?}");
}

#[test]
fn req_auto_276_an_o_sews_all_the_way_round_and_back() {
    // An O of 24 sides, 2.4 mm wide and 3 high, in a stroke 0.4 mm wide.
    let ring = |out: f64| -> Vec<Point> {
        let at = |k: usize| std::f64::consts::TAU * (k % 24) as f64 / 24.0;
        (0..=24).map(|k| p(2.0 + (1.2 - out) * math::cos(at(k)), 2.0 + (1.5 - out) * math::sin(at(k)))).collect()
    };
    let area = Polygon { outline: ring(0.0), holes: vec![ring(0.4).into_iter().rev().collect()] };
    // Its middle is one closed line, with no end.
    let middles = centre_lines(&area, mean_width(&area), &mut meter()).unwrap().unwrap();
    assert!(middles.len() == 1 && middles[0].closed, "{middles:?}");
    let o = Part { at: 0, colour: Rgb::new(0, 0, 200), bounds: Envelope::of(&area.outline), area };
    let line = sewn(&o, Ends::default()).unwrap();
    // The thread lies on the whole ring, also between the last point of its middle and the first.
    for middle in ring(0.2) {
        assert!(near(&line, middle) < 0.06, "{middle:?}: {line:?}");
    }
    let length: f64 = line.windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    let round: f64 = ring(0.2).windows(2).map(|pair| pair[0].distance(pair[1])).sum();
    assert!(length > 1.95 * round, "{length} of {round}");
}

#[test]
fn req_auto_276_an_arm_that_the_middles_leave_out_gets_a_line() {
    for out in [0.2, 0.3, 0.4] {
        let line = sewn(&t(out), Ends::default()).unwrap();
        // Its ends lie 0.2 mm, half a thread, inside the bar's.
        for x in [1.2 - out, 1.3 + out] {
            assert!(near(&line, p(x, 1.0)) < 0.12, "{out} {x}: {line:?}");
        }
        // Every line stays inside the letter.
        assert!(line.iter().all(|at| at.x() > 1.0 - out && at.x() < 1.5 + out && at.y() > 0.0 && at.y() < 3.0), "{line:?}");
    }
}

#[test]
fn req_auto_276_only_what_sticks_out_farther_gets_a_line() {
    // A line up the middle of a bar 0.4 mm wide, short of its head by 1 mm.
    let bar = rect(0, (1.0, 0.0), (0.4, 3.0));
    let reached = |most: f64| {
        let mut lines = Lines { points: vec![p(1.2, 1.0), p(1.2, 2.9)], joined: vec![[0, 1]] };
        lines.reach_out(&bar.area, most, &mut meter()).unwrap();
        (lines.joined.len(), lines.points.iter().map(|at| at.y()).fold(f64::INFINITY, f64::min))
    };
    assert_eq!(reached(1.1), (1, 1.0));
    let (joined, top) = reached(0.5);
    assert!(joined == 2 && (0.1..0.25).contains(&top), "{joined} {top}");
}

#[test]
fn req_auto_276_the_sides_of_a_short_stroke_stick_out_nowhere() {
    for (w, h) in [(0.4, 3.0), (0.7, 3.0), (1.1, 6.0)] {
        let bar = rect(0, (0.0, 0.0), (w, h));
        assert!((across(w * h, mean_width(&bar.area)) - w).abs() < 1e-9, "{w} {h}");
    }
    // Of a square, and of what has less edge than one, it is half of half the edges.
    assert_eq!((across(4.0, 1.0), across(4.0, 2.0)), (2.0, 1.0));
    // A bold I is one line up its middle, with nothing across it but at its corners.
    let line = sewn(&rect(0, (0.0, 0.0), (0.7, 3.0)), Ends::default()).unwrap();
    assert!(line.iter().filter(|at| at.y() > 0.5 && at.y() < 2.5).all(|at| (at.x() - 0.35).abs() < 0.05), "{line:?}");
}

#[test]
fn req_auto_276_a_thread_covers_three_fifths_of_a_letter() {
    // 1.4 mm of line and its thread's 2 round ends cover 0.72 square millimetres.
    assert!(covers(1.4, 1.19) && !covers(1.4, 1.21));
}

#[test]
fn req_auto_276_what_a_thread_doesn_t_cover_and_what_is_compact_has_no_line() {
    // A thread of 0.4 mm covers 0.6 of the one stroke, and not of the other.
    assert!(sewn(&rect(0, (0.0, 0.0), (0.55, 4.0)), Ends::default()).is_some());
    assert!(sewn(&rect(0, (0.0, 0.0), (1.1, 6.0)), Ends::default()).is_none());
    // A bar 3.6 times as long as wide is compact, and one 3.9 times is a stroke.
    assert!(sewn(&rect(0, (0.0, 0.0), (0.4, 1.45)), Ends::default()).is_none());
    assert!(sewn(&rect(0, (0.0, 0.0), (0.4, 1.55)), Ends::default()).is_some());
    // A dot, and a diamond.
    assert!(sewn(&rect(0, (0.0, 0.0), (0.4, 0.4)), Ends::default()).is_none());
    assert!(sewn(&part(0, &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]), Ends::default()).is_none());
}

#[test]
fn req_auto_276_a_needle_passes_every_line_there_and_back() {
    // A bowl of 4 points with a tail: 0-1-2-3-0 and 2-4.
    let points = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(2.0, 1.0)];
    let mut lines = Lines { points, joined: Vec::new() };
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (2, 4), (4, 2), (1, 1)] {
        lines.join(a, b);
    }
    assert_eq!((lines.joined.len(), lines.length()), (5, 5.0));
    let passes = |walk: &[usize], pair: [usize; 2]| walk.windows(2).filter(|two| [two[0].min(two[1]), two[0].max(two[1])] == pair).count();
    let walk = lines.walked(0, 0, &mut meter()).unwrap();
    assert_eq!((walk[0], walk[walk.len() - 1]), (0, 0));
    assert!(lines.joined.iter().all(|&pair| passes(&walk, pair) == 2), "{walk:?}");
    // On to the tail's end, once more over what lies on the way.
    let walk = lines.walked(0, 4, &mut meter()).unwrap();
    assert_eq!((walk[0], walk[walk.len() - 1]), (0, 4));
    assert_eq!((passes(&walk, [2, 4]), walk.windows(2).all(|two| lines.joined.contains(&[two[0].min(two[1]), two[0].max(two[1])]))), (3, true));
    // The work is charged: a unit for each step, and for each line left at it.
    assert!(lines.walked(0, 4, &mut Budget { max_work: 5, ..Budget::DEFAULT }.meter()).is_err());
}

#[test]
fn req_auto_276_a_line_is_cut_where_an_arm_leaves_it() {
    let mut lines = Lines { points: vec![p(0.0, 0.0), p(2.0, 0.0)], joined: vec![[0, 1]] };
    let Nearest { far, on, between, .. } = lines.beside(p(0.5, 1.0)).unwrap();
    assert_eq!((far, on, between), (1.0, p(0.5, 0.0), 0));
    // Beside a slanted line that starts elsewhere, too.
    let slanted = Lines { points: vec![p(1.0, 2.0), p(4.0, 6.0)], joined: vec![[0, 1]] };
    let Nearest { far, on, .. } = slanted.beside(p(2.5 - 0.8, 4.0 + 0.6)).unwrap();
    assert!((far - 1.0).abs() < 1e-12 && on.distance(p(2.5, 4.0)) < 1e-12, "{far} {on:?}");
    assert_eq!((lines.split(between, on), lines.joined.clone()), (2, vec![[0, 2], [1, 2]]));
    // At an end nothing is cut.
    let end = lines.beside(p(-1.0, 0.0)).unwrap();
    assert_eq!((lines.split(end.between, end.on), lines.joined.len()), (0, 2));
}
