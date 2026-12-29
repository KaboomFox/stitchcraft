//! Unit tests of the places letters are joined by, on their bounds; the conformance cases of whole designs are in
//! `tests/suite/auto_joins.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::math;
use stitchcraft_plan::Rgb;

use super::*;
use crate::auto::openings::LEVEL_ROWS;
use crate::normalize::region::geom::Envelope;

/// The middles of letters a step of 1 apart, each at the angle in degrees that `turns` gives from the one before.
fn line(turns: &[f64]) -> Vec<Way> {
    let mut at = [0.0, 0.0];
    let mut middles = vec![at];
    for turn in turns {
        let (sin, cos) = math::sin_cos(turn.to_radians());
        at = [at[0] + cos, at[1] + sin];
        middles.push(at);
    }
    middles
}

/// The angles in degrees, 90 straight down the page, of the ways down between letters at `middles`.
#[allow(clippy::cast_possible_truncation)] // Within 180 either way.
fn angles(middles: &[Way]) -> Vec<i32> {
    downs(middles).iter().map(|([x, y], _)| math::atan2(*y, *x).to_degrees().round() as i32).collect()
}

/// The part of element `at` with the closed outline through the corners of a rectangle `w` by `h` with its middle at `middle`,
/// turned by `turn` degrees.
fn rect(at: usize, middle: Way, (w, h): (f64, f64), turn: f64) -> Part {
    let (sin, cos) = math::sin_cos(turn.to_radians());
    let corner = |(x, y): (f64, f64)| Point::new(middle[0] + x * cos - y * sin, middle[1] + x * sin + y * cos).unwrap();
    let (w, h) = (w / 2.0, h / 2.0);
    let outline: Vec<Point> = [(-w, -h), (w, -h), (w, h), (-w, h), (-w, -h)].into_iter().map(corner).collect();
    Part { at, colour: Rgb::new(0, 0, 0), bounds: Envelope::of(&outline), area: Polygon { outline, holes: Vec::new() } }
}

/// [`joins`] of `word` with the reach of a word that keeps its rows.
fn joined(word: &[Part], lines: bool) -> BTreeMap<usize, [Point; 2]> {
    joins(&word.iter().collect::<Vec<_>>(), LEVEL_ROWS, lines, &Budget::DEFAULT)
}

#[test]
fn req_auto_279_down_is_across_the_way_a_slanted_word_runs() {
    assert_eq!(angles(&line(&[30.0; 4])), [120; 4]);
    assert_eq!(angles(&line(&[-30.0; 4])), [60; 4]);
    // Sewn from its end back to its start it has the same foot.
    assert_eq!(angles(&line(&[150.0; 4])), [60; 4]);
    // Level up to 15 degrees, and for the whole word once a part of it is slanted.
    assert_eq!((angles(&line(&[15.0; 4])), angles(&line(&[15.2; 4]))), (vec![90; 4], vec![105; 4]));
    assert_eq!(angles(&line(&[0.0, 0.0, 0.0, 0.0, 30.0, 30.0, 30.0])), [90, 90, 96, 102, 108, 113, 120]);
    // On the very bound it is level.
    let across = (1.0 - SLANTED * SLANTED).sqrt();
    assert_eq!(angles(&[0.0, 1.0, 2.0, 3.0].map(|k| [k * across, k * SLANTED])), [90; 3]);
    // A word straight down the page has its foot on its left, and one straight up too.
    let straight = |step: f64| angles(&[[0.0, 0.0], [0.0, step], [0.0, 2.0 * step], [0.0, 3.0 * step]]);
    assert_eq!((straight(1.0), straight(-1.0)), (vec![180; 3], vec![0; 3]));
    // 3 steps say which way a word goes, and 2 don't.
    assert_eq!((angles(&line(&[40.0; 3])), angles(&line(&[40.0; 2]))), (vec![130; 3], vec![90; 2]));
}

#[test]
fn req_auto_279_one_side_is_down_for_all_of_a_word_round_an_edge() {
    // Over the top of a badge from its left side to its right: down is to its middle, on the sides too.
    let over = angles(&line(&[-100.0, -70.0, -40.0, -10.0, 20.0, 50.0, 80.0]));
    assert_eq!(over, [20, 35, 50, 80, 110, 125, 140]);
    // Along its foot, from the left to the right: down is away from its middle.
    let under = angles(&line(&[80.0, 50.0, 20.0, -10.0, -40.0]));
    assert_eq!(under, [140, 125, 110, 95, 80]);
}

#[test]
fn req_auto_279_a_new_line_of_a_text_is_a_run_of_its_own() {
    // 4 letters aslant, back to the left, and 4 level ones.
    let turns = [30.0, 30.0, 30.0, 170.0, 0.0, 0.0, 0.0];
    assert_eq!(angles(&line(&turns)), [120, 120, 120, 90, 90, 90, 90]);
    // 36 degrees from step to step go on in line, and 38 don't.
    assert_eq!((angles(&line(&[30.0, 66.0, 30.0])), angles(&line(&[30.0, 68.0, 30.0]))), (vec![132; 3], vec![90; 3]));
    // A turn by the very bound, from (5, 0) to (4, 3), is a corner: neither step is of a line.
    assert_eq!(downs(&[[0.0, 0.0], [5.0, 0.0], [9.0, 3.0]]).iter().map(|(_, line)| *line).collect::<Vec<_>>(), [false; 2]);
    // Letters in one place, as the 2 rings of a target are, go nowhere, and nothing is told of them but straight down.
    assert_eq!(angles(&[[1.0, 1.0]; 5]), [90; 4]);
    assert!(downs(&[]).is_empty() && downs(&[[0.0, 0.0]]).is_empty());
}

#[test]
fn req_auto_279_letters_up_the_side_of_a_badge_are_joined_at_their_foot() {
    // 4 letters 2 mm wide and 4 mm high, 1 mm apart, in a word turned by `turn` degrees round the first one's middle.
    for turn in [0.0, 30.0, 60.0, 89.0, -30.0, -60.0, -89.0] {
        let (sin, cos) = math::sin_cos(f64::to_radians(turn));
        let word: Vec<Part> = (0..4_u8).map(|k| rect(k.into(), [3.0 * f64::from(k) * cos, 3.0 * f64::from(k) * sin], (2.0, 4.0), turn)).collect();
        let found = joined(&word, true);
        assert_eq!(found.keys().copied().collect::<Vec<_>>(), [0, 1, 2], "{turn}");
        for p in found.values().flatten() {
            let low = p.y() * cos - p.x() * sin;
            assert!(low > 1.8, "{turn}: {p:?} lies {low} below the middle");
        }
        // Without the rule they are joined by how low they lie on the page, on the side of a letter.
        let plain = joined(&word, false).values().flatten().all(|p| p.y() * cos - p.x() * sin > 1.8);
        assert_eq!(plain, turn == 0.0, "{turn}");
    }
}

#[test]
fn req_auto_279_letters_too_far_apart_are_told_places_for_a_jump() {
    // 4 letters 4 mm high, `gap` mm apart, the last one `high` mm high and with its middle `lower` mm lower.
    let word = |gap: f64, high: f64, lower: f64| {
        let at = |k: f64| k * (2.0 + gap);
        [
            rect(0, [at(0.0), 0.0], (2.0, 4.0), 0.0),
            rect(1, [at(1.0), 0.0], (2.0, 4.0), 0.0),
            rect(2, [at(2.0), 0.0], (2.0, 4.0), 0.0),
            rect(3, [at(3.0), lower], (2.0, high), 0.0),
        ]
    };
    let told = |gap: f64, high: f64, lower: f64, jumps: bool| joined(&word(gap, high, lower), jumps).contains_key(&2);
    let even = |gap: f64, jumps: bool| told(gap, 4.0, 0.0, jumps);
    assert_eq!([even(2.0, false), even(3.0, false), even(3.0, true), even(9.8, true), even(10.0, true)], [true, false, true, true, false]);
    let [from, to] = joined(&word(3.0, 4.0, 0.0), true)[&2];
    assert!(from.y() > 1.7 && to.y() > 1.7, "{from:?} {to:?}");
    // Half the higher one's height lower or higher it stands in another line, and is joined only near enough to sew.
    let off = |high: f64, lower: f64| told(3.0, high, lower, true);
    assert_eq!([off(4.0, 1.9), off(4.0, 2.0), off(4.0, -1.9), off(4.0, -2.0), off(6.0, 2.5)], [true, false, true, false, true]);
    assert!(told(2.0, 4.0, 2.0, true));
    // Two and a half times as high as the other it is no letter beside it.
    assert_eq!([off(9.9, 0.0), off(10.0, 0.0), off(1.7, 0.0), off(1.6, 0.0)], [true, false, true, false]);
    // Nearer than letters that touch they are told nothing.
    assert!(!even(0.5, true) && even(0.7, true));
    // 3 letters make a line, and neither 2 do nor 3 that go on round a corner.
    let [a, b, c, _] = word(3.0, 4.0, 0.0);
    let count = |letters: &[Part]| joined(letters, true).len();
    assert_eq!(count(&[a, b, c]), 2);
    let [a, b, _, _] = word(3.0, 4.0, 0.0);
    let corner = rect(2, [5.0, 8.0], (2.0, 4.0), 0.0);
    assert_eq!(count(&[a, b, corner]), 0);
    assert_eq!(count(&word(3.0, 4.0, 0.0)[..2]), 0);
}

#[test]
fn req_auto_279_letters_that_do_not_follow_each_other_are_not_joined() {
    // The third piece sews after something else, and the second letter is 2 pieces.
    let word = [
        rect(0, [0.0, 0.0], (2.0, 4.0), 0.0),
        rect(1, [3.0, -1.5], (2.0, 1.0), 0.0),
        rect(1, [3.0, 1.0], (2.0, 2.0), 0.0),
        rect(3, [6.0, 0.0], (2.0, 4.0), 0.0),
        rect(4, [9.0, 0.0], (2.0, 4.0), 0.0),
    ];
    assert_eq!(joined(&word, false).keys().copied().collect::<Vec<_>>(), [0, 3]);
    let letter = letter(&[&word[1], &word[2]]);
    assert_eq!((letter.middle, letter.high, letter.parts.len()), ([3.0, 0.0], 4.0, 2));
    // A word that needs more work than there is isn't joined.
    let none = joins(&word.iter().collect::<Vec<_>>(), LEVEL_ROWS, false, &Budget { max_work: 10, ..Budget::DEFAULT });
    assert!(none.is_empty());
}
