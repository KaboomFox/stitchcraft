//! A letter's small pieces (`REQ-AUTO-008`): the bounds of [`PIECE_WIDTH`] and [`PIECE_NEAR`], exactly on them
//! and past them, how near 2 parts lie, and a piece whose measures need more work than its budget allows. The
//! cases in `tests/suite/auto_neighbours.rs` sew whole words.

use stitchcraft_core::{Budget, Diagnostic};
use stitchcraft_plan::{Rgb, Thread};

use super::super::tests::{filled, least_work, square};
use super::super::{AutoParams, Sewn, Shapes};
use super::*;
use crate::design::{DesignSettings, Element};

/// An automatic area `id` of `parts`, a part of the design's shape `shape`.
fn part_of(id: &str, parts: &[Polygon], shape: usize) -> Sewn {
    Sewn { element: filled(id, parts), area: Some(AutoParams::defaults()), automatic: true, reach: None, shape, line: 0, part: None, rows: false }
}

/// `sewn`'s specks merged, kept or left out with `budget`, and the messages said of them.
fn placed(sewn: Vec<Sewn>, budget: &Budget) -> (Vec<Element>, Vec<String>) {
    let mut shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
    let said: Vec<Diagnostic> = merged(&mut shapes, &Marks::default(), budget);
    (shapes.into_elements(), said.into_iter().map(|d| d.message).collect())
}

/// The message said of a part of `area` mm² that sews as it is drawn.
fn kept(area: &str) -> String {
    format!(
        "A part of this area, of {area} mm², is too small to sew on its own and shares no edge with an automatic area, but it is at least 0.3 mm \
         wide and lies within 1 mm of a part its shape sews, so it is sewn as it is drawn."
    )
}

/// The message said of a part of `area` mm² that is left out.
fn left_out(area: &str) -> String {
    format!("A part of this area, of {area} mm², is too small to sew and shares no edge with an automatic area, so it is left out.")
}

/// A letter 2 mm wide and 4 mm tall, and `piece` 0.5 mm or more to its right, as one area.
fn word(piece: Polygon) -> Vec<Sewn> {
    vec![part_of("word", &[square((0.0, 0.0), (2.0, 4.0)), piece], 0)]
}

#[test]
fn req_auto_008_a_piece_exactly_0_3_mm_wide_on_average_sews_and_a_narrower_one_is_left_out() {
    assert_eq!(PIECE_WIDTH, 0.3);
    // 0.375 mm by 0.5 mm: its area, 0.1875 mm², over its diagonal, 0.625 mm, is 0.3 mm.
    let (elements, said) = placed(word(square((2.5, 0.0), (2.875, 0.5))), &Budget::DEFAULT);
    assert_eq!(said, [kept("0.19")]);
    assert_eq!(elements.len(), 1);
    // 0.37 mm by 0.5 mm: 0.297 mm.
    let (_, said) = placed(word(square((2.5, 0.0), (2.87, 0.5))), &Budget::DEFAULT);
    assert_eq!(said, [left_out("0.18")]);
}

#[test]
fn req_auto_008_a_piece_exactly_1_mm_from_a_part_of_its_shape_sews_and_one_farther_is_left_out() {
    assert_eq!(PIECE_NEAR, 1.0);
    let (_, said) = placed(word(square((3.0, 0.0), (3.8, 0.8))), &Budget::DEFAULT);
    assert_eq!(said, [kept("0.64")]);
    let (_, said) = placed(word(square((3.01, 0.0), (3.81, 0.8))), &Budget::DEFAULT);
    assert_eq!(said, [left_out("0.64")]);
}

#[test]
fn req_auto_008_a_piece_near_another_area_of_its_shape_sews_and_one_near_another_shape_is_left_out() {
    let dot = || square((0.0, 4.5), (0.8, 5.3));
    // The dot an area of its own, over the stem of the same shape.
    let (_, said) = placed(vec![part_of("stem", &[square((0.0, 0.0), (0.8, 4.0))], 3), part_of("dot", &[dot()], 3)], &Budget::DEFAULT);
    assert_eq!(
        said,
        [
            "This area of 0.64 mm² is too small to sew on its own and shares no edge with an automatic area, but it is at least 0.3 mm wide and lies within 1 mm of a part its shape sews, so it is sewn as it is drawn."
        ]
    );
    // Over another shape's stem.
    let (elements, said) = placed(vec![part_of("stem", &[square((0.0, 0.0), (0.8, 4.0))], 3), part_of("dot", &[dot()], 4)], &Budget::DEFAULT);
    assert_eq!(said, ["This area of 0.64 mm² is too small to sew and shares no edge with an automatic area, so it is left out."]);
    assert_eq!(elements.len(), 1);
}

#[test]
fn req_auto_008_a_piece_in_a_hole_of_its_shape_is_near_the_holes_edge() {
    // A ring 10 mm wide with a hole 4 mm wide, and a dot 0.5 mm from the hole's edge, 3.5 mm from the outline.
    let ring = Polygon {
        outline: square((0.0, 0.0), (10.0, 10.0)).outline,
        holes: vec![square((3.0, 3.0), (7.0, 7.0)).outline.into_iter().rev().collect()],
    };
    let (_, said) = placed(vec![part_of("o", &[ring, square((3.5, 4.5), (4.3, 5.3))], 0)], &Budget::DEFAULT);
    assert_eq!(said, [kept("0.64")]);
}

#[test]
fn req_auto_008_2_parts_lie_as_near_as_a_corner_of_either_comes_to_a_side_of_the_other() {
    let mut meter = Budget::DEFAULT.meter();
    let block = square((0.0, 0.0), (2.0, 4.0));
    // A diamond whose left corner points at the block's right side, 0.5 mm from it: no corner of the block
    // comes that near the diamond.
    let diamond = Polygon { outline: [(2.5, 2.0), (3.5, 3.0), (4.5, 2.0), (3.5, 1.0), (2.5, 2.0)].map(|(x, y)| p(x, y)).to_vec(), holes: Vec::new() };
    assert_eq!(apart(&diamond, &block, &mut meter).unwrap(), 0.5);
    assert_eq!(apart(&block, &diamond, &mut meter).unwrap(), 0.5);
}

#[test]
fn diag_sc_i0905_a_piece_whose_measures_need_more_work_than_its_budget_allows_is_left_out() {
    let sewn = || word(square((2.5, 0.0), (3.3, 0.8)));
    let least = least_work(|budget| {
        let mut shapes = Shapes::new(sewn(), &DesignSettings::default(), &Budget::DEFAULT);
        merged(&mut shapes, &Marks::default(), budget)
    });
    // With a unit less, where it goes is still found: the unit is the piece's measures'.
    let mut shapes = Shapes::new(sewn(), &DesignSettings::default(), &Budget::DEFAULT);
    shapes.set_region(0, vec![square((0.0, 0.0), (2.0, 4.0))]);
    let speck = Speck { index: 0, speck: square((2.5, 0.0), (3.3, 0.8)), whole: false, smallest: 1.0 };
    assert!(matches!(into(&mut shapes, &speck, &mut Budget { max_work: least - 1, ..Budget::DEFAULT }.meter()), Ok(None)));
    let (elements, said) = placed(sewn(), &Budget { max_work: least - 1, ..Budget::DEFAULT });
    assert_eq!(said, [format!("Finding where to merge this speck needed more than the work budget of {} units, so it is left out.", least - 1)]);
    assert_eq!(elements.len(), 1);
    let (_, said) = placed(sewn(), &Budget { max_work: least, ..Budget::DEFAULT });
    assert_eq!(said, [kept("0.64")]);
}

const WHITE: Rgb = Rgb::new(255, 255, 255);
const ORANGE: Rgb = Rgb::new(196, 108, 57);
const BROWN: Rgb = Rgb::new(111, 73, 48);

/// An automatic area `id` of `parts` in `color`.
fn painted(id: &str, parts: &[Polygon], color: Rgb) -> Sewn {
    let mut sewn = part_of(id, parts, 0);
    sewn.element.thread = Thread::new(color);
    sewn
}

/// What is said of a brown speck `wide` mm wide and 0.5 mm high, whose left side lies along the white letter `i`, on the ground of
/// `ground` that is drawn first.
fn beside_a_letter(ground: &[Polygon], color: Rgb, wide: f64) -> Vec<String> {
    let letter = painted("i", &[square((4.0, 2.0), (5.0, 8.0))], WHITE);
    let speck = painted("speck", &[square((5.0, 4.0), (5.0 + wide, 4.5))], BROWN);
    placed(vec![painted("ground", ground, color), letter, speck], &Budget::DEFAULT).1
}

/// The message said of a speck of `area` mm² that goes into the letter.
fn in_the_letter(area: &str) -> [String; 1] {
    [format!("This area of {area} mm² is too small to sew, so it is merged into `i`, which it shares the longest edge with.")]
}

#[test]
fn req_auto_287_a_speck_beside_a_letter_shows_the_ground_nearer_its_colour() {
    let ground = [square((0.0, 0.0), (20.0, 10.0))];
    let shows = "This area of 0.75 mm² is too small to sew, so it is left out, and `ground` under it shows: that is nearer its colour than `i`, \
                 which it shares the longest edge with.";
    assert_eq!(beside_a_letter(&ground, ORANGE, 1.5), [shows]);
    // Over a ground no nearer its colour than the letter, and over none, it goes into the letter.
    assert_eq!(beside_a_letter(&ground, WHITE, 1.5), in_the_letter("0.75"));
    assert_eq!(beside_a_letter(&[square((0.0, 0.0), (4.0, 10.0))], ORANGE, 1.5), in_the_letter("0.75"));
}

#[test]
fn req_auto_287_the_letter_and_the_ground_keep_their_areas() {
    let whole = square((0.0, 0.0), (20.0, 10.0));
    let letter = square((4.0, 2.0), (5.0, 8.0));
    let speck = square((5.0, 4.0), (6.5, 4.5));
    let sewn = vec![
        painted("ground", std::slice::from_ref(&whole), ORANGE),
        painted("i", std::slice::from_ref(&letter), WHITE),
        painted("speck", &[speck], BROWN),
    ];
    let mut shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
    merged(&mut shapes, &Marks::default(), &Budget::DEFAULT);
    let area = |index: usize| ops::area_of(shapes.region(index).unwrap_or_default());
    assert!((area(0) - 200.0).abs() < 1e-9 && (area(1) - 6.0).abs() < 1e-9 && area(2) == 0.0);
}

#[test]
fn req_auto_287_an_area_along_half_of_a_specks_edge_takes_it() {
    assert_eq!(BESIDE, 0.5);
    // The letter goes round the speck on 2 sides: 0.5 mm and `along` of the 4 mm round it.
    let said = |along: f64| {
        let letter = painted("i", &[square((4.0, 2.0), (5.0, 8.0)), square((5.0, 4.5), (5.0 + along, 5.5))], WHITE);
        let speck = painted("speck", &[square((5.0, 4.0), (6.5, 4.5))], BROWN);
        placed(vec![painted("ground", &[square((0.0, 0.0), (20.0, 10.0))], ORANGE), letter, speck], &Budget::DEFAULT).1
    };
    assert_eq!(said(1.5).first(), in_the_letter("0.75").first());
    assert!(said(1.2).first().unwrap().contains("`ground` under it shows"));
}

#[test]
fn req_auto_287_the_last_area_that_covers_a_speck_is_the_one_that_shows() {
    assert_eq!(COVERED, 0.9);
    let under = |second: Polygon| {
        let sewn = vec![
            painted("ground", &[square((0.0, 0.0), (20.0, 10.0))], ORANGE),
            painted("second", &[second, square((15.0, 0.0), (20.0, 5.0))], BROWN),
            painted("speck", &[square((5.0, 4.0), (6.0, 4.5))], BROWN),
            painted("over", &[square((0.0, 0.0), (20.0, 10.0))], WHITE),
        ];
        let shapes = Shapes::new(sewn, &DesignSettings::default(), &Budget::DEFAULT);
        let speck = Speck { index: 2, speck: square((5.0, 4.0), (6.0, 4.5)), whole: true, smallest: 1.0 };
        super::under(&shapes, &speck, &mut Budget::DEFAULT.meter()).unwrap()
    };
    assert_eq!(under(square((3.0, 3.0), (8.0, 6.0))), Some(1));
    // It covers 0.92 of the speck, 0.88 of it, and none.
    assert_eq!(under(square((3.0, 3.0), (5.92, 6.0))), Some(1));
    assert_eq!(under(square((3.0, 3.0), (5.88, 6.0))), Some(0));
    assert_eq!(under(square((3.0, 7.0), (8.0, 9.0))), Some(0));
}

#[test]
fn req_auto_287_a_dot_on_a_ground_that_shares_no_edge_isnt_the_grounds() {
    let sewn = vec![
        painted("ground", &[square((0.0, 0.0), (20.0, 10.0))], ORANGE),
        painted("i", &[square((4.0, 4.0), (5.0, 8.0)), square((4.1, 2.7), (4.9, 3.5))], BROWN),
    ];
    let (_, said) = placed(sewn, &Budget::DEFAULT);
    assert_eq!(said, [kept("0.64")]);
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}
