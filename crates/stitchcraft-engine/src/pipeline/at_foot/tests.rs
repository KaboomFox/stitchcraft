//! What a letter's piece told its places sews (`REQ-FONT-071`), and when its join is dropped.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::sync::Arc;

use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{FillRule, Hints, Path, Segment, Shape, Subpath};
use crate::generators::tatami::{FILL_UNDERLAY, IN_SECTIONS, ROWS_ORDER};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn id(name: &str) -> ElementId {
    ElementId::new(name).unwrap()
}

/// An `l` 1.2 mm wide and 6 mm high in its frame, sewn as rows.
fn ell() -> Element {
    let ring = Subpath {
        start: p(0.0, 0.0),
        segments: vec![Segment::Line(p(1.2, 0.0)), Segment::Line(p(1.2, -6.0)), Segment::Line(p(0.0, -6.0))],
        closed: true,
    };
    Element {
        id: id("l"),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: vec![ring] }, rule: FillRule::NonZero, gradient: None },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params: [(ROWS_ORDER, IN_SECTIONS), (FILL_UNDERLAY, "false")].into_iter().collect(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// The first and the last needle point of [`ell`], standing at (10, 20), as `feet` tells it, its neighbours beside its head.
fn sewn(feet: &mut Ways) -> [Point; 2] {
    let frame = Frame::at(p(10.0, 20.0), Arc::new(Path { subpaths: Vec::new() }));
    let beside = Neighbours { needle: Some(p(-1.0, -6.0)), next: Some(Approach::Point(p(2.2, -6.0))) };
    let sides = Sides { alone: Neighbours::default(), beside };
    let settings = DesignSettings::default();
    let of = (&settings, REFERENCE, &Budget::DEFAULT);
    let generation = chosen((&ell(), &id("l"), &frame), of, u32::MAX, (&sides, 4.0), &mut Planned::default(), feet).unwrap();
    let groups = generation.generated.unwrap().groups;
    [groups[0][0], *groups.last().unwrap().last().unwrap()]
}

#[test]
fn req_font_071_a_letter_starts_and_ends_by_its_places() {
    let (l, other) = (id("l"), id("other"));
    let near = |at: Point, place: Point| at.distance(place) <= 2.0;
    // Told nothing it sews between its neighbours, from its head and back to it.
    let free = sewn(&mut Ways::default());
    // Told to end at its foot, in the design at (11.2, 20), it does, and the join stays.
    let mut out = Ways::between([&l, &other], [p(11.2, 20.0), p(12.6, 20.0)]);
    assert!(near(sewn(&mut out)[1], p(1.2, 0.0)) && out.sewn([&l, &other]).is_some());
    // Told to start there, it does.
    let mut into = Ways::between([&other, &l], [p(8.6, 20.0), p(10.0, 20.0)]);
    assert!(near(sewn(&mut into)[0], p(0.0, 0.0)) && into.sewn([&other, &l]).is_some());
    // Told a place it can't end or start by, 3 mm beside it, it sews as it would have, and the join is dropped.
    let mut missed = Ways::between([&l, &other], [p(14.2, 20.0), p(15.6, 20.0)]);
    assert_eq!((sewn(&mut missed), missed.sewn([&l, &other])), (free, None));
    assert_eq!(missed.told(&other), [None; 2]);
    let mut unmet = Ways::between([&other, &l], [p(5.6, 20.0), p(7.0, 20.0)]);
    sewn(&mut unmet);
    assert_eq!(unmet.sewn([&other, &l]), None);
}

#[test]
fn req_auto_256_a_letter_of_a_picture_that_doesn_t_end_at_its_place_is_not_joined() {
    let (l, dot) = (id("l"), id("dot"));
    // Told to end at (1.2, 0), and ended beside it, at its head, or nowhere.
    let joined = |needle: Option<Point>| {
        let mut feet = Ways::between([&l, &dot], [p(1.2, 0.0), p(2.6, 0.0)]);
        ended(&ell(), needle, &Budget::DEFAULT, &mut feet);
        feet.sewn([&l, &dot]).is_some()
    };
    assert_eq!([Some(p(0.2, -0.4)), Some(p(0.2, -6.0)), None].map(joined), [true, false, false]);
}
