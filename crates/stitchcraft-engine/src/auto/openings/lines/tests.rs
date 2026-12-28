//! Unit tests of the lines that sew the smallest letters, on their bounds; the conformance cases are in
//! `tests/suite/auto_small_lines.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use stitchcraft_core::Budget;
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

/// How near the line through `points` comes to `to`.
fn near(points: &[Point], to: Point) -> f64 {
    let at = |pair: &[Point]| (0..=50).map(|k| pair[0].lerp(pair[1], f64::from(k) / 50.0).distance(to)).fold(f64::INFINITY, f64::min);
    points.windows(2).map(at).fold(f64::INFINITY, f64::min)
}

#[test]
fn req_auto_276_the_tall_letters_of_a_word_are_85_in_100_no_higher() {
    let word = |heights: &[f64]| {
        let parts: Vec<Part> = heights.iter().enumerate().map(|(at, &h)| rect(at, (at as f64, 5.0), (0.5, h))).collect();
        tall(&parts.iter().collect::<Vec<_>>())
    };
    assert_eq!(word(&[2.0, 3.0, 1.0]), 3.0);
    // Of 6 letters the highest, and of 7 the one below it.
    assert_eq!(word(&[6.0, 5.0, 4.0, 3.0, 2.0, 1.0]), 6.0);
    assert_eq!(word(&[7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0]), 6.0);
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
fn req_auto_276_an_arm_that_the_middles_leave_out_gets_a_line() {
    // A t: a stem 0.5 mm wide and 3 high, its bar 0.4 mm out on both sides.
    let t = part(
        0,
        &[
            (1.0, 0.0),
            (1.5, 0.0),
            (1.5, 0.8),
            (1.9, 0.8),
            (1.9, 1.2),
            (1.5, 1.2),
            (1.5, 3.0),
            (1.0, 3.0),
            (1.0, 1.2),
            (0.6, 1.2),
            (0.6, 0.8),
            (1.0, 0.8),
        ],
    );
    let line = sewn(&t, Ends::default()).unwrap();
    for tip in [p(0.8, 1.0), p(1.7, 1.0)] {
        assert!(near(&line, tip) < 0.15, "{tip:?}: {line:?}");
    }
    // Every line stays inside the letter.
    assert!(line.iter().all(|at| at.x() > 0.6 && at.x() < 1.9 && at.y() > 0.0 && at.y() < 3.0), "{line:?}");
}

#[test]
fn req_auto_276_what_a_thread_doesn_t_cover_and_what_is_compact_has_no_line() {
    // A thread of 0.4 mm covers 0.6 of the one stroke, and not of the other.
    assert!(sewn(&rect(0, (0.0, 0.0), (0.55, 4.0)), Ends::default()).is_some());
    assert!(sewn(&rect(0, (0.0, 0.0), (1.1, 4.0)), Ends::default()).is_none());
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
    assert_eq!((lines.split(between, on), lines.joined.clone()), (2, vec![[0, 2], [1, 2]]));
    // At an end nothing is cut.
    let end = lines.beside(p(-1.0, 0.0)).unwrap();
    assert_eq!((lines.split(end.between, end.on), lines.joined.len()), (0, 2));
}
