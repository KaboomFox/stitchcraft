//! The letters of a word in a picture joined at their foot (`REQ-AUTO-253`): with `auto_join_letters` on a word that keeps
//! its level rows is told where the thread goes from letter to letter, up to 2.5 mm, and so is one that turned
//! (`REQ-AUTO-249`). The letters of a font file are in `src/auto/glyphs/feet_tests.rs`.

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Point, math};
use stitchcraft_engine::auto::{digitized, expand};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{BLUE, RED, fill, in_place, in_rows, letter, on_the_edge, planned};

const OFF: &[(&str, &str)] = &[("auto_join_letters", "false")];

/// The shape `id` with the outline `points` moved `by`, digitized with its narrow parts as rows, the needle
/// on its drawn edge and `params`, in `thread`.
fn shape(id: &str, points: Vec<(f64, f64)>, by: (f64, f64), thread: &Thread, params: &[(&str, &str)]) -> Element {
    let points: Vec<(f64, f64)> = points.into_iter().map(|(x, y)| (x + by.0, y + by.1)).collect();
    on_the_edge(in_rows(fill(id, &[&points], thread, params)))
}

/// A word of `letters`, each 6 mm tall with strokes 1 mm wide, `gap` mm apart from the origin on.
fn word(letters: &str, gap: f64, params: &[(&str, &str)]) -> Vec<Element> {
    let place = |(at, name): (usize, char)| shape(&format!("{name}{at}"), letter(name, 6.0, 1.0), (at as f64 * (3.6 + gap), 0.0), &BLUE, params);
    letters.chars().enumerate().map(place).collect()
}

/// What digitizing makes of `elements`, the base layer left out.
fn made(elements: Vec<Element>) -> Vec<Element> {
    let design = Design::new(elements, DesignSettings::default()).unwrap();
    let (elements, _) = digitized(&design, &Budget::DEFAULT);
    elements.iter().filter(|element| !element.id.as_str().starts_with("stitchcraft:")).cloned().collect()
}

/// The places by which each 2 of the elements that digitizing makes of `elements` are joined, in the order they sew.
fn joins(elements: Vec<Element>) -> Vec<Option<[Point; 2]>> {
    made(elements).windows(2).map(|pair| pair[0].hints.end.zip(pair[1].hints.start).map(|(from, to)| [from, to])).collect()
}

/// How many of `elements` turned their rows.
fn turned(elements: Vec<Element>) -> usize {
    made(elements).iter().filter(|element| element.params.get("rows_order") == Some("sections")).count()
}

/// How many jumps `elements` sew with.
fn jumps(elements: Vec<Element>) -> usize {
    let plan: StitchPlan = planned(elements).plan.unwrap();
    plan.blocks.iter().flat_map(|block| &block.stitches).filter(|stitch| stitch.kind == StitchKind::Jump).count()
}

#[test]
fn req_auto_253_a_word_that_keeps_its_rows_is_joined_at_its_foot() {
    assert_eq!(turned(word("HHH", 1.6, &[])), 0);
    let found = joins(word("HHH", 1.6, &[]));
    assert_eq!(found.len(), 2);
    for join in found {
        let [from, to] = join.unwrap();
        assert!((from.distance(to) - 1.6).abs() < 0.2 && from.y() > 5.8 && to.y() > 5.8, "{from:?} {to:?}");
    }
    // A T comes near an H only at its bar, at the head.
    for join in joins(word("HTH", 2.2, &[])) {
        let [from, to] = join.unwrap();
        assert!(from.y() < 1.1 && to.y() < 1.1, "{from:?} {to:?}");
    }
    // Sewn on: off, each of the 2 threads is a jump.
    assert_eq!(jumps(word("HHH", 1.6, OFF)) - jumps(word("HHH", 1.6, &[])), 2);
}

#[test]
fn req_auto_253_letters_farther_apart_or_touching_are_not_sewn_on() {
    // How many jumps fewer than with the setting off.
    let sewn = |gap: f64| jumps(word("HHH", gap, OFF)) - jumps(word("HHH", gap, &[]));
    assert_eq!((sewn(2.45), sewn(2.55)), (2, 0));
    // The slots of a heavy E are narrow and lie, so its word doesn't turn, and its letters' own thread hides a join of half a
    // millimetre.
    let slots = |gap: f64| -> Vec<Element> {
        (0..3).map(|at| shape(&format!("E{at}"), letter('E', 6.0, 1.4), (f64::from(at) * (3.6 + gap), 0.0), &BLUE, &[])).collect()
    };
    assert_eq!((turned(slots(0.65)), turned(slots(0.55))), (0, 0));
    let found = |gap: f64| joins(slots(gap)).iter().filter(|join| join.is_some()).count();
    assert_eq!((found(0.65), found(0.55)), (2, 0));
}

#[test]
fn req_auto_253_a_word_that_turned_is_joined_as_far_and_however_near() {
    // 2 pairs of Hs, `gap` mm between them; within a pair the gap is narrow, so the word turns.
    let pairs = |gap: f64, params: &[(&str, &str)]| -> Vec<Element> {
        let at = [0.0, 4.1, 7.7 + gap, 11.8 + gap];
        at.iter().enumerate().map(|(k, &x)| shape(&format!("H{k}"), letter('H', 6.0, 1.0), (x, 0.0), &BLUE, params)).collect()
    };
    let told = |gap: f64, params: &[(&str, &str)]| {
        assert_eq!(turned(pairs(gap, params)), 4);
        joins(pairs(gap, params)).iter().map(|join| join.is_some_and(|[from, to]| from.distance(to) <= 2.5)).collect::<Vec<_>>()
    };
    assert_eq!((told(2.4, &[]), told(2.6, &[])), (vec![true; 3], vec![true, false, true]));
    assert_eq!((told(1.4, OFF), told(1.6, OFF)), (vec![true; 3], vec![true, false, true]));
    // The stem of a T stands 2 mm from an H 0.7 mm beside its bar: they are joined at the foot, and off, at the head.
    let feet = |params: &[(&str, &str)]| joins(word("HTH", 0.7, params)).iter().map(|join| join.unwrap()[0].y() > 5.0).collect::<Vec<_>>();
    assert_eq!((turned(word("HTH", 0.7, &[])), feet(&[]), feet(OFF)), (3, vec![true; 2], vec![false; 2]));
}

/// [`word`] turned by `turn` degrees round the origin.
fn aslant(letters: &str, gap: f64, turn: f64, params: &[(&str, &str)]) -> Vec<Element> {
    let (sin, cos) = math::sin_cos(turn.to_radians());
    let place = |(at, name): (usize, char)| {
        let points = letter(name, 6.0, 1.0).into_iter().map(|(x, y)| (x + at as f64 * (3.6 + gap), y));
        shape(&format!("{name}{at}"), points.map(|(x, y)| (x * cos - y * sin, x * sin + y * cos)).collect(), (0.0, 0.0), &BLUE, params)
    };
    letters.chars().enumerate().map(place).collect()
}

#[test]
fn req_auto_279_a_word_that_runs_aslant_is_joined_at_its_own_foot() {
    for turn in [-80.0, -50.0, -20.0, 20.0, 50.0, 80.0] {
        let (sin, cos) = math::sin_cos(f64::to_radians(turn));
        let found = joins(aslant("HHHH", 1.6, turn, &[]));
        assert_eq!(found.len(), 3);
        for p in found.into_iter().flat_map(|join| join.unwrap()) {
            // How far below the head of its letter, 6 mm high.
            let low = p.y() * cos - p.x() * sin;
            assert!(low > 5.7, "{turn}: {p:?} lies {low} mm below the head");
        }
    }
}

#[test]
fn req_auto_279_the_thread_jumps_a_word_space_from_foot_to_foot() {
    // 4 mm lie between an H and the bar of a T, and 5.3 between their feet.
    let feet = |params: &[(&str, &str)]| {
        let plan: StitchPlan = planned(word("HTHT", 4.0, params)).plan.unwrap();
        let stitches: Vec<_> = plan.blocks.iter().flat_map(|block| &block.stitches).collect();
        let long = stitches.windows(2).filter(|pair| pair[1].kind == StitchKind::Jump && pair[0].at.distance(pair[1].at) > 3.0);
        long.map(|pair| pair[0].at.y() > 5.0 && pair[1].at.y() > 5.0).collect::<Vec<_>>()
    };
    assert_eq!((feet(&[]), feet(OFF)), (vec![true; 3], vec![false; 3]));
    // The setting off, nothing is told.
    assert!(joins(word("HTHT", 4.0, OFF)).iter().all(Option::is_none));
}

#[test]
fn req_auto_253_only_words_are_joined() {
    let none = |elements: Vec<Element>| joins(elements).iter().all(Option::is_none);
    // 2 letters alone, the setting off, one letter of a word with it off, and a word in 2 threads.
    assert!(none(word("HH", 1.6, &[])) && none(word("HHH", 1.6, OFF)));
    let mut mixed = word("HHH", 1.6, &[]);
    mixed[1].params.set("auto_join_letters", "false");
    assert!(none(mixed));
    let mut threads = word("HHHH", 1.6, &[]);
    threads[2].thread = RED;
    threads[3].thread = RED;
    assert!(none(threads));
    // A word across the edge of 2 grounds, as the pieces of a flat photo lie, and the same word on one ground.
    let ground = |id: &str, x: f64, thread: &Thread| shape(id, vec![(0.0, 0.0), (16.0, 0.0), (16.0, 14.0), (0.0, 14.0)], (x, -4.0), thread, &[]);
    let green = Thread::new(Rgb::new(0, 120, 0));
    let on = |second: &Thread| {
        let elements = [ground("a", -9.0, &RED), ground("b", 7.0, second)].into_iter().chain(word("HHH", 1.6, &[])).collect();
        joins(elements).iter().filter(|join| join.is_some()).count()
    };
    assert_eq!((on(&RED), on(&green)), (2, 0));
}

#[test]
fn req_auto_253_an_expanded_word_sews_the_same() {
    let design = Design::new(word("HTHEH", 1.6, &[]), DesignSettings::default()).unwrap();
    let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(in_place(&expanded).plan, in_place(&design).plan);
}
