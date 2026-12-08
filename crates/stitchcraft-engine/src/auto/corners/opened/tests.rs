//! A refused part with a hole opened by cuts to its hole (`REQ-FONT-066`).

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;
use stitchcraft_core::Budget;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn points(ring: &[(f64, f64)]) -> Vec<Point> {
    ring.iter().map(|&(x, y)| p(x, y)).collect()
}

/// A square frame 10 mm across round a square hole 6 mm across: its hole's 4 corners are its inside corners.
fn frame() -> Polygon {
    let outline = points(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
    let hole = points(&[(2.0, 2.0), (2.0, 8.0), (8.0, 8.0), (8.0, 2.0)]);
    Polygon { outline, holes: vec![hole] }
}

/// The area of the pieces of `set`.
fn area(set: &[Piece]) -> f64 {
    set.iter().map(|piece| signed_area(&piece.part.outline).abs()).sum()
}

#[test]
fn req_font_066_a_frame_opens_into_pieces_without_its_hole() {
    let sets = opened(&frame(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(!sets.is_empty());
    for set in &sets {
        // The pieces cover the frame, none has a hole, and each ends along a cut 2 mm long, across the frame.
        assert!((area(set) - 64.0).abs() < 1e-6, "{}", area(set));
        assert!(set.len() >= 2);
        for piece in set {
            assert!(piece.part.holes.is_empty());
            assert!(!piece.cuts.is_empty());
            for [a, b] in &piece.cuts {
                assert!(a.distance(*b) <= CUT_REACH * 2.0 + 1e-9, "{a:?} {b:?}");
            }
        }
    }
    // The shortest cuts come first: the first set's 2 cuts to the hole are the frame's width, 2 mm, each on the 2
    // pieces it parts. The cuts at the pieces' own corners come after.
    let first: Vec<f64> = sets[0].iter().flat_map(|piece| piece.cuts.iter().map(|[a, b]| a.distance(*b))).collect();
    assert!(first.iter().filter(|&&long| (long - 2.0).abs() < 1e-9).count() >= 4, "{first:?}");
}

#[test]
fn req_font_066_a_part_without_a_hole_or_a_width_is_not_opened() {
    let mut meter = Budget::DEFAULT.meter();
    let bar = Polygon { outline: points(&[(0.0, 0.0), (10.0, 0.0), (10.0, 2.0), (0.0, 2.0)]), holes: Vec::new() };
    assert!(opened(&bar, &mut meter).unwrap().is_empty());
    // A hole as large as the outline leaves no area, and so no width.
    let empty = Polygon {
        outline: points(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]),
        holes: vec![points(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)])],
    };
    assert!(opened(&empty, &mut meter).unwrap().is_empty());
}

#[test]
fn req_font_066_a_ring_without_inside_corners_is_not_opened() {
    // A round ring has no corner turning 45°, so no cut is drawn.
    let circle = |r: f64, reverse: bool| {
        let mut ring: Vec<Point> = (0..48)
            .map(|k| {
                let (s, c) = stitchcraft_core::math::sin_cos(stitchcraft_core::math::to_radians(f64::from(k) * 7.5));
                p(10.0 + r * c, 10.0 + r * s)
            })
            .collect();
        if reverse {
            ring.reverse();
        }
        ring
    };
    let ring = Polygon { outline: circle(8.0, false), holes: vec![circle(6.0, true)] };
    assert!(opened(&ring, &mut Budget::DEFAULT.meter()).unwrap().is_empty());
}

#[test]
fn req_font_066_opening_charges_the_budget() {
    let mut meter = Budget { max_work: 50, ..Budget::DEFAULT }.meter();
    assert!(opened(&frame(), &mut meter).is_err());
}

#[test]
fn req_font_066_a_cut_must_lie_inside_the_part() {
    let frame = frame();
    // Across the frame's side, inside it.
    assert!(within(&frame, p(1.0, 5.0), p(2.0, 5.0)));
    // Across the hole, and outside the outline.
    assert!(!within(&frame, p(1.0, 5.0), p(9.0, 5.0)));
    assert!(!within(&frame, p(-1.0, 5.0), p(1.0, 5.0)));
    // A middle in the part but a crossing of the hole's edge.
    assert!(!within(&frame, p(1.0, 1.0), p(3.0, 3.5)));
}

#[test]
fn req_font_066_rings_are_turned_and_walked_round() {
    let square = points(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    assert_eq!(oriented(&square, true), square);
    let mut back = square.clone();
    back.reverse();
    assert_eq!(oriented(&square, false), back);
    // From the third point round to the first, past the ring's end.
    assert_eq!(stretch(&square, 2, 0), points(&[(1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]));
    assert!(on_ring(&square, p(0.5, 0.0)));
    assert!(!on_ring(&square, p(0.5, 0.5)));
}

#[test]
fn req_font_066_a_part_with_2_holes_is_opened_at_its_first_and_keeps_the_other() {
    // A bar 26 mm long and 8 mm tall round 2 holes 6 by 4 mm, 10 mm apart, the bar 2 mm wide round each.
    let outline = points(&[(0.0, 0.0), (26.0, 0.0), (26.0, 8.0), (0.0, 8.0)]);
    let first = points(&[(2.0, 2.0), (2.0, 6.0), (8.0, 6.0), (8.0, 2.0)]);
    let second = points(&[(18.0, 2.0), (18.0, 6.0), (24.0, 6.0), (24.0, 2.0)]);
    let part = Polygon { outline, holes: vec![first, second] };
    let sets = opened(&part, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(!sets.is_empty());
    for set in &sets {
        // The first hole is gone from every piece, and one piece keeps the second whole.
        assert_eq!(set.iter().map(|piece| piece.part.holes.len()).sum::<usize>(), 1);
        let kept = set.iter().find(|piece| !piece.part.holes.is_empty()).unwrap();
        assert!(kept.part.holes[0].iter().all(|q| q.x() >= 18.0));
    }
}
