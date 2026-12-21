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
    let pushed = end(row.clone());
    assert!(pushed < -0.1, "{pushed}");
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

#[test]
fn req_fill_tat_025_rows_crossed_are_counted_by_band_as_row_by_row() {
    // Rows of 3 sections at angles, crossed by ways of many stitches: the count by band, which looks only at the
    // rows where each stitch lies across, is the count row by row (`grid::crossings`), section by section.
    let mut rng = stitchcraft_core::rng::SplitMix64::new(7);
    for angle in [0.0, 30.0, 90.0, 137.0] {
        let (along, across) = crate::generators::tatami::rows::axes(angle);
        let frame = Frame { along, across };
        let mut sections: Vec<Vec<(Span, [Point; 2])>> = vec![Vec::new(); 3];
        for (k, section) in sections.iter_mut().enumerate() {
            for r in 0..12 {
                let v = 0.25 * r as f64 + 0.1 * k as f64;
                let (a, b) = (rng.next_f64() * 2.0 + 2.5 * k as f64, rng.next_f64() * 2.0 + 2.5 * k as f64 + 1.0);
                let (s, e) = (frame.point(a, v).unwrap(), frame.point(b, v).unwrap());
                section.push((Span { across: v, a, b, start: s, end: e }, [s, e]));
            }
        }
        let bands = Bands::of(sections.iter().map(Vec::as_slice), frame);
        for _ in 0..40 {
            let way: Vec<Point> = (0..6).map(|_| frame.point(rng.next_f64() * 9.0 - 1.0, rng.next_f64() * 3.6 - 0.3).unwrap()).collect();
            let by_band = bands.crossings(&way, 3, frame, &mut Budget::DEFAULT.meter()).unwrap();
            let by_row: Vec<usize> = sections.iter().map(|rows| grid::crossings(&way, rows, frame, &mut Budget::DEFAULT.meter()).unwrap()).collect();
            assert_eq!(by_band, by_row, "{angle}");
            // A stitch ending exactly on a row's line crosses it once, from either side.
            let on = sections[0][3].0.across;
            let stair = [frame.point(0.5, on - 0.1).unwrap(), frame.point(0.5, on).unwrap(), frame.point(0.5, on + 0.1).unwrap()];
            assert_eq!(
                bands.crossings(&stair, 3, frame, &mut Budget::DEFAULT.meter()).unwrap(),
                sections.iter().map(|rows| grid::crossings(&stair, rows, frame, &mut Budget::DEFAULT.meter()).unwrap()).collect::<Vec<_>>()
            );
        }
    }
}
