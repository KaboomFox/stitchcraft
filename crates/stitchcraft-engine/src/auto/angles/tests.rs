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
fn three_cells_side_by_side_touch_and_two_dont() {
    // 0.7 mm of an upright edge crosses 3 rows of the grid, and 0.4 mm crosses 2.
    let upright = |long: f64| beside(&[rect((0.0, 0.1), (2.0, long)), rect((2.0, 0.1), (2.0, long))]).0;
    assert_eq!((upright(0.7), upright(0.4)), (vec![vec![1], vec![0]], vec![vec![], vec![]]));
    // And 0.75 and 0.5 mm of a level one 3 and 2 columns.
    let level = |long: f64| beside(&[rect((0.0, 0.1), (long, 2.0)), rect((0.0, 2.1), (long, 2.0))]).0;
    assert_eq!((level(0.75), level(0.5)), (vec![vec![1], vec![0]], vec![vec![], vec![]]));
}

#[test]
fn the_lowest_row_of_the_grid_counts() {
    // Rows at 0.25 to 1 mm, 4 cells each.
    assert_eq!(beside(&[rect((0.0, 0.1), (1.0, 1.0))]).1, [16]);
}

#[test]
fn areas_of_one_colour_share_an_angle_on_one_larger_ground() {
    // 2 red areas on a blue ground, one of them round a smaller blue one, and 2 grey areas as large as each other that touch.
    let grey = |shade: u8| Rgb::new(shade, shade, shade);
    let sizes = [(1, 100), (2, 10), (2, 10), (1, 5), (3, 7), (3, 7)];
    let mut areas = areas(&sizes.map(|_| rect((0.0, 0.0), (1.0, 1.0))));
    for (area, (shade, cells)) in areas.values_mut().zip(sizes) {
        (area.colour, area.cells) = (grey(shade), cells);
    }
    let beside = [(0, vec![1, 2]), (1, vec![0, 3]), (2, vec![0]), (3, vec![1]), (4, vec![5]), (5, vec![4])].into_iter().collect();
    assert_eq!(groups(&areas, &beside), [vec![0], vec![1, 2], vec![4, 5], vec![3]]);
}

#[test]
fn a_part_is_broad_above_3_mm() {
    // A square's mean width is half its side.
    assert_eq!([6.0, 6.1].map(|side| broad(&rect((0.0, 0.0), (side, side)))), [false, true]);
}

#[test]
fn the_reach_goes_by_the_angle_turned_to_or_else_the_areas_own() {
    let own = AutoParams::from_set(&[("auto_fill_angle", "20")].into_iter().collect()).unwrap().params;
    assert_eq!([0.0, 45.0].map(|angle| turned(&own, angle).auto_fill_angle), [20.0, 45.0]);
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
    assert_eq!(broken(&holed, 0.0, &mut meter), Ok(10.0));
    assert_eq!(broken(&holed, 90.0, &mut meter), Ok(8.0));
    // Of 2 rows along a hole's edges one breaks: at 2 to 6.5 mm, and not at 7.
    let on = Polygon { holes: vec![rect((3.0, 2.0), (4.0, 5.0)).outline], ..rect((0.0, 0.0), (10.0, 10.0)) };
    assert_eq!(broken(&on, 0.0, &mut meter), Ok(10.0));
    assert_eq!(broken(&rect((0.0, 0.0), (10.0, 10.0)), 45.0, &mut meter), Ok(0.0));
    // A slot 6 mm along the way of rows at 45° and 1 mm across it: those cross it twice, and those square to them 12 times.
    let (_, (x, y)) = axes(45.0);
    let at = |along: f64, across: f64| Point::new(5.0 + along * y - across * x, 5.0 - along * x - across * y).unwrap();
    let slot =
        Polygon { holes: vec![vec![at(-3.0, -0.5), at(3.0, -0.5), at(3.0, 0.5), at(-3.0, 0.5), at(-3.0, -0.5)]], ..rect((0.0, 0.0), (10.0, 10.0)) };
    assert_eq!([45.0, 135.0].map(|angle| broken(&slot, angle, &mut meter)), [Ok(2.0), Ok(12.0)]);
    // A comb whose 2 gaps are 3.25 mm deep: 6 level rows cross both, and upright ones break nowhere.
    let p = |(x, y): (f64, f64)| Point::new(x, y).unwrap();
    let comb = [
        (0.1, 0.1),
        (5.1, 0.1),
        (5.1, 5.35),
        (4.1, 5.35),
        (4.1, 2.1),
        (3.1, 2.1),
        (3.1, 5.35),
        (2.1, 5.35),
        (2.1, 2.1),
        (1.1, 2.1),
        (1.1, 5.35),
        (0.1, 5.35),
        (0.1, 0.1),
    ];
    let comb = Polygon { outline: comb.map(p).to_vec(), holes: Vec::new() };
    assert_eq!([0.0, 90.0].map(|angle| broken(&comb, angle, &mut meter)), [Ok(12.0), Ok(0.0)]);
}
