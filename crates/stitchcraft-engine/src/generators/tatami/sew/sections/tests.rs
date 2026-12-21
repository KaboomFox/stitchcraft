//! A row's points before its turns are kept, in sections (`REQ-FILL-TAT-025`).

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used)]

use stitchcraft_core::Budget;

use super::super::turned;
use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

#[test]
fn req_fill_tat_025_no_grid_point_beside_a_row_s_end_is_taken_for_a_turn() {
    // A row sewn to the left, from 1.35 to its end at -0.01, with a grid point 0.01 inside the end, and the next
    // row starting 0.25 mm up and 0.05 to the right of it: the needle goes back from the end, so the turn rule
    // takes the grid point and the end for a turn and pushes the end out along the row (seen in a letter `s`,
    // where it lay 0.1 mm farther outside the letter than the route's farthest point).
    let row = vec![p(1.35, -1.0), p(0.0, -1.0), p(-0.01, -1.0)];
    let next = [p(0.045, -0.75), p(1.0, -0.75)];
    let end = |row: Vec<Point>| {
        let run: Vec<Point> = row.into_iter().chain(next).collect();
        let turned = turned(vec![run], 0.3, &mut Budget::DEFAULT.meter()).unwrap();
        turned[0].iter().map(|q| q.x()).fold(f64::INFINITY, f64::min)
    };
    assert!(end(row.clone()) < -0.1, "{}", end(row.clone()));
    // Without the grid point the end stays within 0.01 mm of where the row ends.
    let cleared = clear_of_turns(row, 0.3);
    assert_eq!(cleared, [p(1.35, -1.0), p(-0.01, -1.0)]);
    assert!(end(cleared) > -0.02);
}

#[test]
fn req_fill_tat_025_a_row_keeps_its_ends_and_the_points_a_shortest_stitch_from_them() {
    let row = vec![p(0.0, 0.0), p(0.29, 0.0), p(0.3, 0.0), p(1.0, 0.0), p(1.7, 0.0), p(1.71, 0.0), p(2.0, 0.0)];
    // 0.3 from the start stays, 0.29 goes; 0.3 from the end stays, 0.29 goes.
    assert_eq!(clear_of_turns(row, 0.3), [p(0.0, 0.0), p(0.3, 0.0), p(1.0, 0.0), p(1.7, 0.0), p(2.0, 0.0)]);
    // A row of 2 points, or 1, is as it is.
    assert_eq!(clear_of_turns(vec![p(0.0, 0.0), p(0.1, 0.0)], 0.3), [p(0.0, 0.0), p(0.1, 0.0)]);
    assert_eq!(clear_of_turns(vec![p(0.0, 0.0)], 0.3), [p(0.0, 0.0)]);
    assert!(clear_of_turns(Vec::new(), 0.3).is_empty());
}
