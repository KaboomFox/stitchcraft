//! Unit tests of the angles of areas that touch, on their measures; the conformance cases are in
//! `tests/suite/auto_angles.rs`.

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::Point;

use super::*;

/// The rectangle from (`x`, `y`), `w` wide and `h` high.
fn rect((x, y): (f64, f64), (w, h): (f64, f64)) -> Polygon {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    Polygon { outline: vec![p(x, y), p(x, y + h), p(x + w, y + h), p(x + w, y), p(x, y)], holes: Vec::new() }
}

/// The areas of `parts`, one each, by their place, each in a grey of its place.
fn areas(parts: &[Polygon]) -> BTreeMap<usize, Area> {
    let area = |(at, part): (usize, &Polygon)| {
        let shade = u8::try_from(at).unwrap();
        (at, Area { parts: vec![part.clone()], colour: Rgb::new(shade, shade, shade), kept: None, cells: 0 })
    };
    parts.iter().enumerate().map(area).collect()
}

/// What each of `parts` touches, and the cells each shows.
fn beside(parts: &[Polygon]) -> (Vec<Vec<usize>>, Vec<usize>) {
    let mut areas = areas(parts);
    let found = touching(&mut areas, &mut Budget::DEFAULT.meter()).unwrap();
    ((0..parts.len()).map(|at| found.get(&at).cloned().unwrap_or_default()).collect(), areas.values().map(|area| area.cells).collect())
}

#[test]
fn rows_turned_half_a_turn_lie_as_before() {
    let found = [(0.0, 45.0), (45.0, 0.0), (0.0, 135.0), (165.0, 15.0), (-90.0, 90.0), (30.0, 30.0), (10.0, 250.0)].map(|(a, b)| between(a, b));
    assert_eq!(found, [45.0, 45.0, 45.0, 30.0, 0.0, 0.0, 60.0]);
}

#[test]
fn broad_parts_are_few_under_2_fifths_of_a_design() {
    assert_eq!([few(39.9, 100.0), few(40.0, 100.0), few(100.0, 100.0)], [true, false, false]);
}

#[test]
fn areas_touch_along_a_millimetre_and_over_a_hairline() {
    // 2 squares side by side, and one 5 mm on.
    let near = |gap: f64| beside(&[rect((0.0, 0.0), (10.0, 10.0)), rect((10.0 + gap, 0.0), (10.0, 10.0)), rect((30.0, 0.0), (10.0, 10.0))]).0;
    assert_eq!(near(0.0), [vec![1], vec![0], vec![]]);
    assert_eq!(near(0.25), [vec![1], vec![0], vec![]]);
    assert_eq!(near(0.5), [vec![], vec![], vec![]] as [Vec<usize>; 3]);
    // One below another, along 1 mm of its edge and along 0.5 mm.
    let below = |along: f64| beside(&[rect((0.0, 0.0), (10.0, 10.0)), rect((10.0 - along, 10.0), (10.0, 10.0))]).0;
    assert_eq!(below(1.0), [vec![1], vec![0]]);
    assert_eq!(below(0.5), [vec![], vec![]] as [Vec<usize>; 2]);
}

#[test]
fn an_area_shows_where_no_later_one_lies_on_it() {
    // 10 mm squares, 40 cells a side: the second lies on the right half of the first, away from the origin too.
    for at in [0.0, -7.1, 33.3] {
        let (_, cells) = beside(&[rect((at, at), (10.0, 10.0)), rect((at + 5.0, at), (10.0, 10.0))]);
        assert!(cells[0].abs_diff(800) <= 40 && cells[1].abs_diff(1600) <= 40, "{at}: {cells:?}");
    }
    assert_eq!(beside(&[rect((0.0, 0.0), (10.0, 10.0)), rect((5.0, 0.0), (10.0, 10.0))]).1, [800, 1600]);
}

#[test]
fn the_grid_is_paid_for_before_it_is_made() {
    // 2 specks a kilometre apart: the grid between them would have 16 million million cells.
    let mut far = areas(&[rect((0.0, 0.0), (4.0, 4.0)), rect((1e6, 1e6), (4.0, 4.0))]);
    assert_eq!(touching(&mut far, &mut Budget::DEFAULT.meter()), Err(Exhausted::Work));
    assert_eq!(touching(&mut BTreeMap::new(), &mut Budget { max_work: 0, ..Budget::DEFAULT }.meter()), Ok(BTreeMap::new()));
}

#[test]
fn a_row_breaks_at_each_gap() {
    // A square 10 mm a side with a hole 5 mm high, 10 level rows, and 4 mm wide, 8 upright ones.
    let holed = Polygon { holes: vec![rect((3.25, 2.25), (4.0, 5.0)).outline], ..rect((0.0, 0.0), (10.0, 10.0)) };
    let mut meter = Budget::DEFAULT.meter();
    assert_eq!(broken(&holed, 0.0, &mut meter), Ok(10));
    assert_eq!(broken(&holed, 90.0, &mut meter), Ok(8));
    // A row along the hole's edge is cut at its corners, and doesn't break there.
    let on = Polygon { holes: vec![rect((3.0, 2.0), (4.0, 5.0)).outline], ..rect((0.0, 0.0), (10.0, 10.0)) };
    assert_eq!(broken(&on, 0.0, &mut meter), Ok(9));
    assert_eq!(broken(&rect((0.0, 0.0), (10.0, 10.0)), 45.0, &mut meter), Ok(0));
}
