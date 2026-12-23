//! What each turn covers (`REQ-AUTO-241`), on small grids whose cells are counted by hand: 0.4 mm on a side, the
//! first 2 cells before the least point of the design.

use stitchcraft_core::Budget;

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

fn work(run: impl Fn(&mut Meter)) -> u64 {
    let mut meter = meter();
    run(&mut meter);
    Budget::DEFAULT.max_work - meter.work_left()
}

/// The box from `(x0, y0)` to `(x1, y1)`.
fn boxed(x0: f64, y0: f64, x1: f64, y1: f64) -> Envelope {
    Envelope { min_x: x0, min_y: y0, max_x: x1, max_y: y1 }
}

fn ring(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Point> {
    vec![p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)]
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Polygon {
    Polygon { outline: ring(x0, y0, x1, y1), holes: Vec::new() }
}

/// The grid of a design from (0, 0) to (`width`, `height`) in which each turn, from the first, covers `turns`.
fn covered(width: f64, height: f64, turns: &[&[Polygon]]) -> Cover {
    let mut cover = Cover::new(&[boxed(0.0, 0.0, width, height)], &mut meter()).unwrap();
    for (turn, parts) in (1..).zip(turns) {
        cover.paint(parts, turn, &mut meter()).unwrap();
    }
    cover.painted()
}

/// The cells of `grid` a row each, as digits.
fn drawn(cover: &Cover, grid: &[u32]) -> Vec<String> {
    grid.chunks(cover.columns).map(|row| row.iter().map(u32::to_string).collect()).collect()
}

#[test]
fn req_auto_241_the_grid_reaches_2_cells_past_the_design_on_every_side() {
    // From -0.8 to 2.8 mm and from -1.8 to 2 mm: 9 columns and 9.5 rows, rounded up.
    let cover = Cover::new(&[boxed(0.0, -1.0, 1.0, 0.0), boxed(0.5, -0.5, 2.0, 1.2)], &mut meter()).unwrap();
    assert_eq!((cover.min, cover.columns, cover.rows), ((-0.8, -1.8), 9, 10));
    assert_eq!((cover.last.len(), cover.hidden.len()), (90, 90));
    let made = |meter: &mut Meter| Cover::new(&[boxed(0.0, 0.0, 1.0, 1.0)], meter).map(drop);
    // 2.6 mm: 7 cells either way.
    assert_eq!(work(|meter| made(meter).unwrap()), 7 * 7 * 10);
    assert!(made(&mut Budget { max_work: 489, ..Budget::DEFAULT }.meter()).is_err());
    // A design without a shape has no cell, and one too large for the budget costs no memory.
    assert_eq!(Cover::new(&[], &mut meter()).unwrap().last.len(), 0);
    assert!(Cover::new(&[boxed(0.0, 0.0, 1e9, 1e9)], &mut meter()).is_err());
}

#[test]
fn req_auto_241_a_turn_covers_the_cells_whose_centres_lie_in_its_shapes_and_the_last_turn_counts() {
    // A square from 0 to 2.4 mm, 6 cells, with a hole of 2 cells, and a triangle of the second turn over its
    // corner.
    let square = Polygon { outline: ring(0.0, 0.0, 2.4, 2.4), holes: vec![ring(0.8, 0.8, 1.6, 1.6)] };
    let triangle = Polygon { outline: vec![p(1.2, 0.0), p(2.4, 0.0), p(2.4, 1.2)], holes: Vec::new() };
    let cover = covered(2.4, 2.4, &[&[square], &[triangle]]);
    #[rustfmt::skip]
    assert_eq!(drawn(&cover, &cover.last), [
        "0000000000",
        "0000000000",
        "0011122200",
        "0011112200",
        "0011001200",
        "0011001100",
        "0011111100",
        "0011111100",
        "0000000000",
        "0000000000",
    ]);
    #[rustfmt::skip]
    assert_eq!(drawn(&cover, &cover.hidden), [
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
        "0000000000",
    ]);
    // Hidden, a cell and the 8 round it are covered: by the least of their turns.
    let two = covered(2.4, 1.6, &[&[rect(0.0, 0.0, 2.4, 1.6)], &[rect(0.8, 0.0, 2.4, 1.6)]]);
    #[rustfmt::skip]
    assert_eq!(drawn(&two, &two.hidden), [
        "0000000000",
        "0000000000",
        "0000000000",
        "0001122000",
        "0001122000",
        "0000000000",
        "0000000000",
        "0000000000",
    ]);
    // Slanted edges that start below the first row and left of the first column.
    let lower = Polygon { outline: vec![p(0.4, 0.8), p(2.2, 0.8), p(0.4, 2.6)], holes: Vec::new() };
    let slanted = covered(2.4, 2.4, &[&[], &[lower]]);
    assert_eq!(drawn(&slanted, &slanted.last)[4..8], ["0002222000", "0002220000", "0002200000", "0002000000"].map(String::from));
    // 4 rows of each of the 2 upright edges, and none of the level ones.
    let paint = |meter: &mut Meter| {
        Cover::new(&[boxed(0.0, 0.0, 2.4, 1.6)], &mut Budget::DEFAULT.meter()).unwrap().paint(&[rect(0.0, 0.0, 2.4, 1.6)], 1, meter)
    };
    assert_eq!(work(|meter| paint(meter).unwrap()), 8);
    assert!(paint(&mut Budget { max_work: 7, ..Budget::DEFAULT }.meter()).is_err());
}

#[test]
fn req_auto_241_a_thread_shows_where_no_later_turn_covers_it() {
    // Turn 1 from 0 to 4 mm, turn 2 from 1 mm to 2 mm over it.
    let cover = covered(4.0, 0.8, &[&[rect(0.0, 0.0, 4.0, 0.8)], &[rect(1.2, 0.0, 2.0, 0.8)]]);
    let showing = |turn: u32| cover.showing(p(0.0, 0.5), p(4.0, 0.5), turn);
    assert!((showing(1) - 3.2).abs() < 1e-9, "{}", showing(1));
    // All of a thread of the second turn, and none of one sewn before the first.
    assert_eq!((showing(2), showing(0)), (4.0, 0.0));
    // Looked at every 0.2 mm, in the middle of each stretch: from 0.8 mm on the cells are covered, the last stretch of 5.
    let end = covered(4.0, 0.8, &[&[], &[rect(0.8, 0.0, 4.0, 0.8)]]);
    assert!((end.showing(p(0.0, 0.5), p(1.0, 0.5), 1) - 0.8).abs() < 1e-9);
    // Off the grid on any side nothing covers it, and a thread of no length shows none.
    for (from, to) in [((-9.0, 0.5), (-8.0, 0.5)), ((9.0, 0.5), (10.0, 0.5)), ((1.0, -9.0), (1.0, -8.0)), ((1.0, 9.0), (1.0, 10.0))] {
        assert_eq!(cover.showing(p(from.0, from.1), p(to.0, to.1), 0), 1.0, "{from:?}");
    }
    assert_eq!(cover.showing(p(1.0, 0.5), p(1.0, 0.5), 9), 0.0);
}

/// A block of 2 rows of hidden cells, 10 long: 12 by 4 cells of turn 2 from (0, 0), its cells from column 3 and row 3
/// hidden.
fn block() -> Cover {
    covered(4.8, 1.6, &[&[], &[rect(0.0, 0.0, 4.8, 1.6)]])
}

#[test]
fn req_auto_241_a_run_starts_in_the_hidden_cells_within_0_8_mm_of_a_shape() {
    let cover = block();
    let cells = |found: Vec<Beside>| found.into_iter().map(|beside| (beside.cell % 16, beside.cell / 16, beside.far)).collect::<Vec<_>>();
    // From (0, 0.6), 0.6 mm left of the first hidden cell's centre: that one, and the one under it 0.4 mm further
    // down. The next columns lie past 0.8 mm.
    let from = |points: &[Point], turn: u32| cells(cover.beside(points, turn, &mut meter()).unwrap());
    assert_eq!(from(&[p(0.0, 0.6)], 1), [(3, 3, 15), (3, 4, 18)]);
    // Sewn in turn 2 or later nothing hides it.
    assert_eq!(from(&[p(0.0, 0.6)], 2), []);
    // Each cell has the nearest of the points, the first of 2 as near.
    let near = cover.beside(&[p(0.0, 0.6), p(0.4, 0.6), p(0.8, 0.6)], 1, &mut meter()).unwrap();
    assert_eq!((near[0].cell, near[0].far, near[0].from), (3 * 16 + 3, 5, p(0.4, 0.6)));
    // A cell exactly 0.8 mm away is within it.
    let (x, y) = (centre(3, -0.8), centre(3, -0.8));
    let at = p(x + STUB, y);
    assert_eq!(at.x() - x, STUB);
    assert!(from(&[at], 1).contains(&(3, 3, 20)));
    // 4 rows and 4 columns are looked at.
    assert_eq!(work(|meter| drop(cover.beside(&[p(0.0, 0.6)], 1, meter).unwrap())), 16);
    assert!(cover.beside(&[p(0.0, 0.6)], 1, &mut Budget { max_work: 15, ..Budget::DEFAULT }.meter()).is_err());
}

#[test]
fn req_auto_241_the_shortest_hidden_way_leads_from_one_shape_to_another() {
    let cover = block();
    let beside = |x: f64, y: f64| cover.beside(&[p(x, y)], 1, &mut meter()).unwrap();
    let ways = cover.ways(&beside(0.0, 0.6), 1, &mut meter()).unwrap();
    // From 0.6 mm left of the first hidden cell to 0.6 mm right of the last: 9 cells on, and 1.5 at each end.
    let (length, ends) = ways.shortest(&beside(4.8, 0.6)).unwrap();
    assert!((length - 4.8).abs() < 1e-9 && ends == [p(0.0, 0.6), p(4.8, 0.6)], "{length} {ends:?}");
    // One row down on the way costs a step across a corner, 1.4 cells in place of 1.
    let lower = beside(4.8, 1.0).into_iter().filter(|end| end.cell / 16 == 4).collect::<Vec<_>>();
    let upper = beside(0.0, 0.6).into_iter().filter(|start| start.cell / 16 == 3).collect::<Vec<_>>();
    let (length, _) = cover.ways(&upper, 1, &mut meter()).unwrap().shortest(&lower).unwrap();
    assert!((length - 4.96).abs() < 1e-9, "{length}");
    // Each of the 20 hidden cells is reached once.
    assert_eq!(work(|meter| drop(cover.ways(&beside(0.0, 0.6), 1, meter).unwrap())), 20);
    assert!(cover.ways(&beside(0.0, 0.6), 1, &mut Budget { max_work: 19, ..Budget::DEFAULT }.meter()).is_err());
    // No way leads over bare cloth between 2 blocks, nor from a shape with none beside it.
    let apart = covered(6.4, 1.6, &[&[], &[rect(0.0, 0.0, 2.8, 1.6), rect(3.6, 0.0, 6.4, 1.6)]]);
    let ends = |x: f64| apart.beside(&[p(x, 0.6)], 1, &mut meter()).unwrap();
    assert!(!ends(0.0).is_empty() && !ends(6.4).is_empty());
    assert_eq!(apart.ways(&ends(0.0), 1, &mut meter()).unwrap().shortest(&ends(6.4)), None);
    assert_eq!(apart.ways(&[], 1, &mut meter()).unwrap().shortest(&ends(6.4)), None);
}

#[test]
fn req_auto_241_a_way_leaves_from_the_point_that_makes_it_shortest() {
    let cover = block();
    let starts = cover.beside(&[p(0.0, 0.6), p(2.0, 0.0)], 1, &mut meter()).unwrap();
    let ends = cover.beside(&[p(4.8, 0.6)], 1, &mut meter()).unwrap();
    assert_eq!(cover.ways(&starts, 1, &mut meter()).unwrap().shortest(&ends).unwrap().1, [p(2.0, 0.0), p(4.8, 0.6)]);
}

#[test]
fn req_auto_241_a_way_steps_to_each_of_the_8_cells_round_a_cell() {
    // 5 by 5 cells of turn 1, of which the 3 by 3 in the middle are hidden: columns and rows 3 to 5 of 9.
    let cover = covered(2.0, 2.0, &[&[], &[rect(0.0, 0.0, 2.0, 2.0)]]);
    let from = p(1.0, 1.0);
    let ways = cover.ways(&[Beside { cell: 4 * 9 + 4, far: 0, from }], 0, &mut meter()).unwrap();
    let far = |column: usize, row: usize| ways.0[row * 9 + column].map(|(far, _)| far);
    let rows = [3, 4, 5].map(|row| [3, 4, 5].map(|column| far(column, row)));
    assert_eq!(rows, [[Some(14), Some(10), Some(14)], [Some(10), Some(0), Some(10)], [Some(14), Some(10), Some(14)]]);
    assert_eq!(ways.0.iter().flatten().count(), 9);
}
