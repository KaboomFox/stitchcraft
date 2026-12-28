//! Unit tests of the way letters lean, on their bounds; the conformance cases are in `tests/suite/auto_small_lines.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::Budget;
use stitchcraft_plan::Rgb;

use super::*;

/// A part with its foot from `x` to `x + w` at `y`, `h` high, its left side leaning at `left` degrees and its right one at `right`.
fn leaning((x, y): (f64, f64), (w, h): (f64, f64), left: f64, right: f64) -> Part {
    let over = |angle: f64| h * math::cos(math::to_radians(angle)) / math::sin(math::to_radians(angle));
    let points = [(x, y), (x + w, y), (x + w + over(right), y - h), (x + over(left), y - h), (x, y)];
    let outline: Vec<Point> = points.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect();
    Part { at: 0, colour: Rgb::new(0, 0, 200), bounds: Envelope::of(&outline), area: Polygon { outline, holes: Vec::new() } }
}

/// The stem of a part.
fn stem_of(part: &Part) -> Option<f64> {
    stem(&part.area, &mut Budget::DEFAULT.meter()).unwrap()
}

/// The angles of the rows of `word`.
fn leans_of(word: &[Part]) -> Vec<f64> {
    leans(&word.iter().collect::<Vec<_>>(), &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn req_auto_275_a_stem_is_the_angle_that_most_upright_edges_run_at() {
    for angle in [90.0, 78.0, 102.0, 51.0, 129.0] {
        let found = stem_of(&leaning((3.0, 9.0), (0.8, 5.0), angle, angle)).unwrap();
        assert!((found - angle).abs() < 1e-9, "{angle}: {found}");
    }
    // Sides 6 degrees apart are one stroke that widens, and its angle lies between theirs by their lengths.
    let found = stem_of(&leaning((3.0, 9.0), (0.8, 5.0), 75.0, 81.0)).unwrap();
    assert!((found - 78.0).abs() < 0.1, "{found}");
    // So are sides 10 degrees apart, the most there is.
    let found = stem_of(&leaning((3.0, 9.0), (0.8, 5.0), 73.0, 83.0)).unwrap();
    assert!((found - 78.0).abs() < 0.2, "{found}");
    // A bar that lies has none, and neither has a stroke that leans over by more than 45 degrees.
    assert_eq!(stem_of(&leaning((3.0, 9.0), (5.0, 0.5), 90.0, 90.0)), None);
    assert_eq!(stem_of(&leaning((3.0, 9.0), (0.8, 5.0), 40.0, 40.0)), None);
}

#[test]
fn req_auto_275_a_letter_whose_sides_lean_both_ways_has_no_stem() {
    assert_eq!(stem_of(&leaning((3.0, 9.0), (4.0, 5.0), 75.0, 105.0)), None);
    // Nearly upright both ways it stands.
    let found = stem_of(&leaning((3.0, 9.0), (4.0, 5.0), 88.0, 92.0)).unwrap();
    assert!((found - 90.0).abs() < 1e-9, "{found}");
}

#[test]
fn req_auto_275_a_letter_takes_the_median_of_the_5_stems_nearest_it() {
    let row =
        |angles: &[f64]| angles.iter().enumerate().map(|(k, &angle)| leaning((2.0 * k as f64, 9.0), (0.8, 4.0), angle, angle)).collect::<Vec<_>>();
    assert_eq!(leans_of(&row(&[78.0; 4])), [78.0; 4]);
    // One letter alone that leans another way says nothing.
    assert_eq!(leans_of(&row(&[78.0, 78.0, 110.0, 78.0, 78.0])), [78.0; 5]);
    // Along a curve the angle changes.
    let curved = leans_of(&row(&[70.0, 74.0, 78.0, 82.0, 86.0, 90.0, 94.0, 98.0, 102.0]));
    assert_eq!((curved[0], curved[4], curved[8]), (78.0, 86.0, 94.0));
    // 2 stems say nothing, and a lean under 4 degrees is none.
    assert_eq!(leans_of(&row(&[78.0; 2])), [90.0; 2]);
    assert_eq!((leans_of(&row(&[87.0; 3])), leans_of(&row(&[86.0; 3]))), (vec![90.0; 3], vec![86.0; 3]));
}

#[test]
fn req_auto_275_a_line_of_text_below_says_less_than_the_letters_beside() {
    // 3 upright letters 2 mm apart, over 5 that lean 5 mm below them.
    let above = (0..5).map(|k| leaning((2.0 * k as f64, 4.0), (0.8, 3.0), 90.0, 90.0));
    let below = (0..5).map(|k| leaning((2.0 * k as f64, 9.0), (0.8, 3.0), 75.0, 75.0));
    let word: Vec<Part> = above.chain(below).collect();
    assert_eq!(leans_of(&word), [vec![90.0; 5], vec![75.0; 5]].concat());
}

#[test]
fn req_auto_275_the_work_is_charged() {
    let word: Vec<Part> = (0..3).map(|k| leaning((2.0 * k as f64, 4.0), (0.8, 3.0), 90.0, 90.0)).collect();
    let word: Vec<&Part> = word.iter().collect();
    // 4 sides each, and 9 pairs.
    let within = |work: u64| leans(&word, &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).is_ok();
    assert!(within(21) && !within(20));
}

/// `part` with the outline of `hole` as its hole.
fn with(part: Part, hole: &Part) -> Part {
    Part { area: Polygon { outline: part.area.outline, holes: vec![hole.area.outline.clone()] }, ..part }
}

#[test]
fn req_auto_275_a_stem_takes_a_quarter_of_the_edges_and_leans_one_way() {
    // 2 sides 1 mm high of a bar 3 mm wide are a quarter, and of one 3.1 mm wide less.
    let bar = |w: f64| stem_of(&leaning((3.0, 9.0), (w, 1.0), 90.0, 90.0));
    assert_eq!((bar(3.0), bar(3.1)), (Some(90.0), None));
    // Edges that lean over by 15 degrees, 1.55 times and 1.45 times as long as those that lean back.
    let both = |h: f64| stem_of(&with(leaning((3.0, 9.0), (0.8, h), 75.0, 75.0), &leaning((3.0, 9.0), (0.1, 2.0), 105.0, 105.0)));
    assert!((both(3.1).unwrap() - 75.0).abs() < 1e-9);
    assert_eq!(both(2.9), None);
    // Of 2 angles with edges as long, the one nearest upright.
    let slanted = 3.0 / math::sin(math::to_radians(70.0));
    let same = stem_of(&with(leaning((3.0, 9.0), (0.8, 3.0), 70.0, 70.0), &leaning((3.0, 9.0), (0.1, slanted), 90.0, 90.0)));
    assert!((same.unwrap() - 90.0).abs() < 1e-9, "{same:?}");
}

#[test]
fn req_auto_275_an_angle_counts_at_the_nearest_whole_degree() {
    assert_eq!([0.0, 10.4, 10.5, 179.4, 179.9].map(degree), [0, 10, 11, 179, 180]);
}
