//! Tiny drawings sewn by hand in level rows, and one fault at a time put into them: each moves its own number.

use super::*;
use crate::drawings::{Drawing, Outline, Paint, Shape};

const RED: Rgb = Rgb::new(200, 30, 30);
const BLUE: Rgb = Rgb::new(30, 60, 200);
const WHITE: Rgb = Rgb::new(250, 250, 250);
const GREEN: Rgb = Rgb::new(30, 140, 60);

/// A rectangle by its corner and its size, in a colour.
type Block = ((f64, f64), (f64, f64), Rgb);

fn rect(((x, y), (w, h), colour): Block) -> Shape {
    Shape { outline: Outline::Area(vec![vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]]), paint: Paint::Flat(colour) }
}

/// Level rows 0.25 mm apart that fill a rectangle to its edges, each `ends` longer at both ends.
fn rows_by(((x, y), (w, h), colour): Block, ends: impl Fn(usize) -> f64) -> Vec<Thread> {
    let half = THREAD / 2.0;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // A few rows.
    let last = ((h - THREAD) / 0.25).round() as usize;
    #[allow(clippy::cast_precision_loss)]
    let row = |i: usize| y + half + (h - THREAD) * i as f64 / last as f64;
    let thread = |i: usize| Thread { from: (x + half - ends(i), row(i)), to: (x + w - half + ends(i), row(i)), colour, loose: false };
    (0..=last).map(thread).collect()
}

fn rows(block: Block) -> Vec<Thread> {
    rows_by(block, |_| 0.0)
}

/// A field with a bar across it, 2 dots on it, and a mark beside it.
const FIELD: Block = ((1.0, 1.0), (16.0, 12.0), BLUE);
const BAR: Block = ((3.0, 3.0), (12.0, 2.0), WHITE);
const DOT: Block = ((4.0, 9.0), (1.5, 1.5), WHITE);
const OTHER: Block = ((12.0, 9.0), (1.5, 1.5), RED);
const MARK: Block = ((22.0, 1.0), (4.0, 12.0), GREEN);
const BLOCKS: [Block; 5] = [FIELD, BAR, DOT, OTHER, MARK];

fn truth(blocks: &[Block]) -> Truth {
    Drawing { name: "test", size: (28.0, 14.0), shapes: blocks.iter().map(|block| rect(*block)).collect() }.truth()
}

/// The numbers of `sewn` against the drawing of `drawn` that aren't 0, but for the edges' rounding.
fn found(drawn: &[Block], sewn: &[Thread]) -> Vec<(&'static str, f64)> {
    let numbers = measure(&truth(drawn), sewn).numbers;
    let shows = |(name, value): &(&str, f64)| *value > if *name == "toothed" { 0.04 } else { 0.0 };
    NUMBERS.iter().map(|(name, _, _)| *name).zip(numbers).filter(shows).collect()
}

fn sewn(blocks: &[Block]) -> Vec<Thread> {
    blocks.iter().flat_map(|block| rows(*block)).collect()
}

/// `found` holds one number, `name`, about `value`.
fn only(found: &[(&str, f64)], name: &str, value: f64) {
    assert!(matches!(found, [(is, much)] if *is == name && (much - value).abs() <= 0.1 * value), "{found:?} for {name} {value}");
}

#[test]
fn a_design_sewn_as_drawn_has_no_fault() {
    assert_eq!(found(&BLOCKS, &sewn(&BLOCKS)), []);
}

#[test]
fn thread_beside_the_drawing_is_paper_sewn() {
    let astray = ((6.0, -2.5), (6.0, 2.0), RED);
    // 0.5 mm of it is past an edge no farther than an edge may reach; the rest is thread on paper.
    let with = |block: Block| [sewn(&BLOCKS), rows(block)].concat();
    only(&found(&BLOCKS, &with(astray)), "paper", 12.0);
    // Sewn off the grid it is counted by its thread.
    let far = [sewn(&BLOCKS), vec![Thread { from: (10.0, 40.0), to: (20.0, 40.0), colour: RED, loose: false }]].concat();
    only(&found(&BLOCKS, &far), "paper", 4.0);
}

#[test]
fn a_dot_left_out_is_a_part_lost() {
    only(&found(&BLOCKS, &sewn(&[FIELD, BAR, OTHER, MARK])), "lost", 1.0);
    // So is one sewn on nothing, on bare fabric.
    let alone = [MARK, ((4.0, 9.0), (1.5, 1.5), RED)];
    only(&found(&alone, &sewn(&[MARK])), "lost", 1.0);
    let parts = measure(&truth(&alone), &sewn(&[MARK])).parts;
    assert_eq!(parts, [(Fault::Lost, (4.0, 9.0), (1.5, 1.5))]);
}

#[test]
fn an_edge_with_teeth_is_toothed_and_not_thick() {
    let tooth = |i: usize| if (i / 2).is_multiple_of(2) { 0.18 } else { -0.18 };
    let toothed = [sewn(&[FIELD, BAR, DOT, OTHER]), rows_by(MARK, tooth)].concat();
    let found = found(&BLOCKS, &toothed);
    assert!(matches!(&found[..], [("toothed", by)] if *by > 0.06), "{found:?}");
}

#[test]
fn an_edge_that_is_too_wide_is_thick_and_not_toothed() {
    let wide = [sewn(&[FIELD, BAR, DOT, OTHER]), rows_by(MARK, |_| 0.4)].concat();
    // 0.2 mm of the 0.4 are past what an edge may be off, along both sides 12 mm high.
    only(&found(&BLOCKS, &wide), "thick", 4.8);
}

#[test]
fn a_part_in_a_wrong_colour_that_shows_is_recoloured() {
    let red = (DOT.0, DOT.1, RED);
    only(&found(&BLOCKS, &sewn(&[FIELD, BAR, red, OTHER, MARK])), "recoloured", 1.0);
    // A patch of a part in a wrong colour is its area.
    let patch = ((8.0, 6.5), (3.0, 3.0), RED);
    only(&found(&BLOCKS, &sewn(&[FIELD, patch, BAR, DOT, OTHER, MARK])), "colour", 9.0);
}

#[test]
fn a_ground_left_out_is_a_ground_and_a_part_of_it_an_area() {
    only(&found(&BLOCKS, &sewn(&[BAR, DOT, OTHER, MARK])), "grounds", 1.0);
    let short = (MARK.0, (4.0, 9.0), GREEN);
    // 3 mm of its height are missing, 0.2 mm in from its edges.
    only(&found(&BLOCKS, &sewn(&[FIELD, BAR, DOT, OTHER, short])), "bare", 3.6 * 2.8);
}

#[test]
fn a_hole_sewn_over_is_shut_and_a_gap_sewn_over_is_closed() {
    let near = ((19.0, 1.0), (4.0, 12.0), GREEN);
    let paper = Shape { paint: Paint::Paper, ..rect(DOT) };
    let mut drawing = Drawing { name: "test", size: (28.0, 14.0), shapes: vec![rect(FIELD), rect(near), paper] };
    let shut = measure(&drawing.truth(), &sewn(&[FIELD, near]));
    assert_eq!((shut.numbers[1], shut.numbers[4], shut.parts.len()), (1.0, 0.0, 1), "{:?}", shut.parts);
    // The field and the mark drawn 2 mm apart are one.
    drawing.shapes.pop();
    let bridge = ((16.8, 4.0), (2.4, 6.0), GREEN);
    let numbers = measure(&drawing.truth(), &sewn(&[FIELD, near, bridge])).numbers;
    assert!((numbers[8] - 12.0).abs() < 0.5 && numbers[4] == 0.0 && numbers[9] == 0.0, "{numbers:?}");
}

#[test]
fn a_hole_in_a_letter_is_shut_and_a_dot_of_a_ground_s_colour_is_lost() {
    // A white ring on the field, whose inside is the field's, though white has a ground of its own; and the field's colour again as a dot on a green ground.
    let ring = Shape {
        outline: Outline::Line { through: vec![(5.0, 5.0), (8.0, 5.0), (8.0, 8.0), (5.0, 8.0)], closed: true, width: 1.0, dashes: None },
        paint: Paint::Flat(WHITE),
    };
    let ground = ((21.0, 1.0), (6.5, 12.0), GREEN);
    let white = ((29.0, 1.0), (6.0, 12.0), WHITE);
    let dot = ((23.0, 6.0), (1.5, 1.5), BLUE);
    let truth = Drawing { name: "test", size: (36.0, 14.0), shapes: vec![rect(FIELD), ring, rect(white), rect(ground), rect(dot)] }.truth();
    let shut = ((4.5, 4.5), (4.0, 4.0), WHITE);
    assert_eq!(measure(&truth, &sewn(&[FIELD, shut, white, ground])).numbers[..4], [1.0, 1.0, 0.0, 0.0]);
}

#[test]
fn a_line_sewn_as_one_thread_is_thin_and_not_lost() {
    let line = ((5.0, 5.0), (12.0, 1.0), GREEN);
    let thread = Thread { from: (5.2, 5.5), to: (16.8, 5.5), colour: GREEN, loose: false };
    // 0.6 mm of it lie farther in than an edge may be off, and the thread covers 0.4 of them. The grid's
    // edge takes a pixel of the rest.
    only(&found(&[line], &[thread]), "slivers", 12.0 * 0.15);
}

#[test]
fn near_colours_side_by_side_are_not_taken_for_each_other() {
    let (green, leaf) = (Rgb::new(0x1f, 0x7a, 0x4a), Rgb::new(0x3c, 0x90, 0x58));
    assert!((SAME..WRONG).contains(&apart(green, leaf)));
    let inside = [((1.0, 1.0), (16.0, 12.0), green), ((6.0, 5.0), (4.0, 4.0), leaf)];
    only(&found(&inside, &sewn(&[inside[0]])), "lost", 1.0);
    // Far from each other either thread will do.
    let beside = [((1.0, 1.0), (6.0, 12.0), green), ((14.0, 1.0), (6.0, 12.0), leaf)];
    assert_eq!(found(&beside, &sewn(&[beside[0], ((14.0, 1.0), (6.0, 12.0), green)])), []);
}

#[test]
fn loose_thread_is_reported_and_no_fault() {
    let loose = Thread { from: (5.0, 5.0), to: (8.0, 9.0), colour: GREEN, loose: true };
    let measured = measure(&truth(&BLOCKS), &[sewn(&BLOCKS), vec![loose]].concat());
    assert_eq!(measured.loose, (1, 5.0));
    assert_eq!(found(&BLOCKS, &[sewn(&BLOCKS), vec![loose]].concat()), []);
}

#[test]
fn nothing_sewn_loses_every_part() {
    let measured = measure(&truth(&BLOCKS), &[]);
    assert_eq!(measured.numbers[..4], [4.0, 0.0, 1.0, 0.0], "the bar, the dots and the mark, 4 mm wide, are lost, and the field is a ground");
}

#[test]
fn a_drawing_is_sewn_where_it_is_drawn() {
    let drawing = Drawing { name: "test", size: (28.0, 14.0), shapes: vec![rect(MARK)] };
    let reading = stitchcraft_engine::design::Reading { auto: true, ..Default::default() };
    let design = stitchcraft_svg::read_with(drawing.svg().as_bytes(), &Budget::DEFAULT, reading).unwrap().design;
    let threads = threads(&design).unwrap();
    let measured = measure(&drawing.truth(), &threads);
    assert_eq!(measured.numbers[..8], [0.0; 8], "{:?}", measured.numbers);
    let empty = Design::new(Vec::new(), stitchcraft_engine::design::DesignSettings::default()).unwrap();
    assert!(super::threads(&empty).unwrap_err().starts_with("it has no plan: "));
}
