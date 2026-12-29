//! Cases of what lies behind a patch, on small sheets.

use stitchcraft_core::Budget;
use stitchcraft_plan::palette::color::Lab;

use super::*;

const TABLE: [f64; 3] = [85.0, 1.0, 5.0];
const NAVY: [f64; 3] = [22.0, 14.0, -38.0];

/// The pixel of `colour`.
fn rgb([l, a, b]: Colour) -> Option<Rgb> {
    Some(Lab { l, a, b }.to_rgb())
}

/// A sheet `width` × `height`, each pixel what `at` gives its place.
fn sheet((width, height): (usize, usize), at: impl Fn(usize, usize) -> Colour) -> Sheet {
    Sheet::new(width, 8.0, (0..width * height).map(|place| rgb(at(place % width, place / width))).collect())
}

/// What is round the patch on `sheet`.
fn cut(sheet: &Sheet) -> Option<Vec<bool>> {
    round(sheet, &mut Budget::DEFAULT.meter()).unwrap()
}

/// How many pixels of the patch on `sheet` are left; nothing when nothing is round it.
fn left(sheet: &Sheet) -> Option<usize> {
    cut(sheet).map(|out| out.iter().filter(|out| !**out).count())
}

/// Whether a place is within `reach` of the middle of a square 100 along.
fn disc(x: usize, y: usize, reach: f64) -> bool {
    let (dx, dy) = (number(x) - 49.5, number(y) - 49.5);
    dx * dx + dy * dy < reach * reach
}

#[test]
fn req_cli_060_a_light_nearly_grey_table_goes_and_another_ground_stays() {
    let on = |table: Colour| left(&sheet((100, 100), |x, y| if disc(x, y, 30.0) { NAVY } else { table }));
    // The disc has 2,827 pixels, and its rim goes.
    let area = on(TABLE).unwrap();
    assert!((2500..2700).contains(&area), "{area}");
    // Too dark, too strong a colour, and at the bounds of both.
    assert_eq!([[48.0, 0.0, 0.0], [85.0, 15.0, 15.0]].map(on), [None, None]);
    assert!(on([52.0, 0.0, 0.0]).is_some() && on([85.0, 13.0, 13.0]).is_some());
    // A picture that is all table has no patch, and a clear pixel says that it was cut out already.
    assert_eq!(left(&sheet((100, 100), |_, _| TABLE)), None);
    let mut clear: Vec<Option<Rgb>> = (0..10_000).map(|at| rgb(if disc(at % 100, at / 100, 30.0) { NAVY } else { TABLE })).collect();
    clear[0] = None;
    assert_eq!((left(&Sheet::new(100, 8.0, clear)), left(&Sheet::new(0, 8.0, Vec::new()))), (None, None));
}

#[test]
fn req_cli_060_the_table_has_half_of_the_picture_s_edge() {
    // A band of navy over the top `rows` of 100.
    let of = |rows: usize| left(&sheet((100, 100), |x, y| if y < rows || disc(x, y, 30.0) { NAVY } else { TABLE })).is_some();
    assert_eq!([of(20), of(45), of(55)], [true, true, false]);
    // Darker over 30 rows and lighter over 30 others, the table is still the middle colour, but too little of the edge has it.
    let banded = sheet((100, 100), |x, y| match y {
        0..30 => NAVY,
        70.. => [98.0, 0.0, 0.0],
        _ if disc(x, y, 18.0) => NAVY,
        _ => [70.0, 0.0, 0.0],
    });
    assert_eq!(left(&banded), None);
}

#[test]
fn req_cli_060_a_table_lit_from_one_side_goes_whole() {
    // 30 in lightness from one side to the other, along a bend, far more than a place may be off.
    let lit = |x: usize, y: usize| {
        let across = number(x) / 99.0;
        [95.0 - 30.0 * across * across - 6.0 * number(y) / 99.0, 1.0, 3.0 + 4.0 * across]
    };
    let out = cut(&sheet((100, 100), |x, y| if disc(x, y, 30.0) { NAVY } else { lit(x, y) })).unwrap();
    assert!((0..10_000).all(|at| out[at] || disc(at % 100, at / 100, 30.0)));
    // Lit along its middle, no plane comes near it everywhere.
    let bent = |x: usize| [96.0 - 30.0 * (number(x) / 49.5 - 1.0).powi(2), 1.0, 5.0];
    let out = cut(&sheet((100, 100), |x, y| if disc(x, y, 30.0) { NAVY } else { bent(x) })).unwrap();
    assert!((0..10_000).all(|at| out[at] || disc(at % 100, at / 100, 30.0)));
}

#[test]
fn req_cli_060_a_soft_shadow_goes_and_a_grey_border_stays() {
    // From the right of the disc the table darkens towards it, 20 pixels wide.
    let far = |x: usize, y: usize| ((number(x) - 49.5).powi(2) + (number(y) - 49.5).powi(2)).sqrt();
    let on = |shade: &dyn Fn(f64) -> f64| {
        let own = sheet((100, 100), |x, y| if far(x, y) < 25.0 { NAVY } else { [85.0 - shade(far(x, y) - 25.0), 1.0, 5.0] });
        left(&own).unwrap()
    };
    let (none, soft) = (on(&|_| 0.0), on(&|far| 30.0 * (1.0 - far / 20.0).max(0.0)));
    assert!(soft.abs_diff(none) < 120, "{none} {soft}");
    // A ring as dark as that with an edge of its own, a lighter gap before the patch, is a border.
    let border = on(&|far| if (6.0..12.0).contains(&far) { 40.0 } else { 0.0 });
    assert!(border > none + 1500, "{none} {border}");
}

#[test]
fn req_cli_060_a_strip_like_the_table_beside_it_goes_and_a_wide_white_border_stays() {
    let far = |x: usize, y: usize| ((number(x) - 49.5).powi(2) + (number(y) - 49.5).powi(2)).sqrt();
    // A rim of a white 12 lighter than the table, `wide` pixels round the disc.
    let on = |wide: f64| {
        let own = sheet((100, 100), |x, y| match far(x, y) {
            far if far < 25.0 => NAVY,
            far if far < 25.0 + wide => [97.0, 0.0, 0.0],
            _ => TABLE,
        });
        left(&own).unwrap()
    };
    let (none, strip, border) = (on(0.0), on(5.0), on(14.0));
    assert!(strip.abs_diff(none) < 150 && border > none + 2000, "{none} {strip} {border}");
    // A strip as grey as the table but far darker is a border, and a place like the table inside the patch is no table.
    let ringed = sheet((100, 100), |x, y| match far(x, y) {
        far if far < 12.0 => TABLE,
        far if far < 25.0 => NAVY,
        far if far < 31.0 => [45.0, 1.0, 5.0],
        _ => TABLE,
    });
    let out = cut(&ringed).unwrap();
    assert!(left(&ringed).unwrap() > none + 700 && !out[49 * 100 + 49], "{none} {:?}", left(&ringed));
}

#[test]
fn req_cli_060_the_outline_is_smooth_and_small_pieces_go() {
    // A thread 5 pixels wide hangs from the disc, and a scrap of 6 by 6 and one of 24 by 24 lie beside it.
    let of = |scrap: usize| {
        let own = sheet((160, 100), |x, y| {
            let hangs = (48..51).contains(&x) && (70..95).contains(&y);
            let lies = (115..115 + scrap).contains(&x) && (40..40 + scrap).contains(&y);
            if disc(x, y, 30.0) || hangs || lies { NAVY } else { TABLE }
        });
        let out = cut(&own).unwrap();
        [(49, 90), (49, 50), (115 + scrap / 2, 40 + scrap / 2)].map(|(x, y)| !out[y * 160 + x])
    };
    assert_eq!([of(6), of(24)], [[false, true, false], [false, true, true]]);
}

/// A grid of a square `side` along.
fn square(side: usize) -> Grid {
    Grid { width: side, height: side }
}

#[test]
fn req_cli_060_the_edge_is_4_pixels_wide_or_a_share_of_the_longer_side() {
    let count = |width: usize, height: usize| edge(Grid { width, height }).iter().filter(|edge| **edge).count();
    assert_eq!([count(10, 10), count(20, 9), count(1000, 20)], [96, 168, 20_000 - 988 * 8]);
    let own = edge(square(10));
    assert_eq!([own[44], own[45], own[43], own[34], own[46], own[64], own[55]], [false, false, true, true, true, true, false]);
}

#[test]
fn req_cli_060_a_backdrop_is_light_nearly_grey_and_round_half_of_the_edge() {
    let edge = [true, true, true, true, false];
    let is = |middle: Colour, near: usize| is_backdrop(middle, &edge, &[0, 1, 2, 3, 4].map(|at| at < near));
    assert_eq!([is([50.0, 12.0, 16.0], 2), is([49.9, 0.0, 0.0], 4), is([50.0, 12.0, 16.1], 4), is([90.0, 0.0, 0.0], 1)], [true, false, false, false]);
    assert!(!is([90.0, -14.2, -14.2], 4) && is([90.0, -14.1, -14.1], 4));
}

#[test]
fn req_cli_060_a_place_is_near_by_hue_and_by_light() {
    let of = [80.0, 2.0, 5.0];
    let near = |l: f64, a: f64, b: f64| is_near([l, a, b], of);
    assert_eq!([near(80.0, 8.9, 5.0), near(80.0, 9.0, 5.0), near(80.0, 2.0, -1.9), near(80.0, 7.0, 10.0)], [true, false, true, false]);
    assert_eq!([near(87.9, 2.0, 5.0), near(88.0, 2.0, 5.0), near(66.1, 2.0, 5.0), near(66.0, 2.0, 5.0)], [true, false, true, false]);
    assert!((distance([10.0, 3.0, 1.0], [6.0, 1.0, -3.0]) - 6.0).abs() < 1e-12 && (hue([10.0, 3.0, 1.0], [6.0, 0.0, -3.0]) - 5.0).abs() < 1e-12);
    assert_eq!(middle(&[[3.0, 0.0, 9.0], [1.0, 5.0, 8.0], [2.0, 6.0, 7.0], [9.0; 3]], &[true, true, true, false]), Some([2.0, 5.0, 8.0]));
    assert_eq!(middle(&[[1.0; 3]], &[false]), None);
}

#[test]
fn req_cli_060_the_surface_through_a_bent_table_is_that_table() {
    let grid = Grid { width: 12, height: 9 };
    let own = |at: usize| {
        let (u, v) = (number(at % 12) / 6.0 - 1.0, 2.0 * number(at / 12) / 9.0 - 1.0);
        [80.0 + 3.0 * u - 4.0 * v + 2.0 * u * u - 5.0 * u * v + 6.0 * v * v, 1.0 - 2.0 * u, 7.0 * v * v]
    };
    let colours: Vec<Colour> = (0..108).map(own).collect();
    // From a third of the places all are found, whatever the others are.
    let used: Vec<bool> = (0..108).map(|at| at % 3 == 0 || at % 7 == 0).collect();
    let spoiled: Vec<Colour> = colours.iter().zip(&used).map(|(own, used)| if *used { *own } else { [0.0; 3] }).collect();
    let found = fitted(grid, &spoiled, &used, 6).unwrap();
    assert!(found.iter().zip(&colours).all(|(own, of)| distance(*own, *of) < 1e-6));
    // A plane by 3 terms, and nothing from places on one line.
    let plane: Vec<Colour> = (0..108).map(|at| [number(at % 12), number(at / 12), 4.0]).collect();
    let found = fitted(grid, &plane, &used, 3).unwrap();
    assert!(found.iter().zip(&plane).all(|(own, of)| distance(*own, *of) < 1e-6));
    let line: Vec<bool> = (0..108).map(|at| at < 12).collect();
    assert!(fitted(grid, &plane, &line, 3).is_none() && fitted(grid, &plane, &[false; 108], 3).is_none());
}

#[test]
fn req_cli_060_equations_are_solved_with_the_largest_number_first() {
    // 0x + 2y = 4, and 3x + y = 5, with 3 right sides each.
    let mut sums = [[0.0; 9]; 6];
    (sums[0][1], sums[0][6], sums[0][7], sums[0][8]) = (2.0, 4.0, 2.0, 0.0);
    (sums[1][0], sums[1][1], sums[1][6], sums[1][7], sums[1][8]) = (3.0, 1.0, 5.0, 1.0, -3.0);
    assert_eq!(solved(sums, 2), Some(vec![[1.0, 0.0, -1.0], [2.0, 1.0, 0.0]]));
    // The same twice says too little.
    sums[0] = sums[1];
    assert_eq!(solved(sums, 2), None);
}

#[test]
fn req_cli_060_a_shadow_goes_on_without_an_edge_or_getting_lighter_and_30_pixels_at_the_most() {
    // One long row 9 high: table on the left, and to its right the lightness that `light` gives how far on it is.
    let grid = Grid { width: 60, height: 9 };
    let reached = |light: &dyn Fn(usize) -> f64, a: f64| {
        let colours: Vec<Colour> = (0..540).map(|at| if at % 60 < 10 { [85.0, 0.0, 0.0] } else { [light(at % 60 - 10), a, 0.0] }).collect();
        let mut out: Vec<bool> = (0..540).map(|at| at % 60 < 10).collect();
        shaded(grid, &colours, [85.0, 0.0, 0.0], &mut out);
        (10..60).take_while(|x| out[4 * 60 + x]).count()
    };
    assert_eq!(reached(&|on| 84.0 - number(on) * 0.5, 0.0), 30);
    // Down to 70 over 6 pixels, then as `after` says from the 13th on.
    let then = |after: &dyn Fn(usize) -> f64| reached(&|on| if on < 12 { 85.0 - 2.5 * number((on + 1).min(6)) } else { after(on) }, 0.0);
    assert_eq!([then(&|_| 72.0), then(&|_| 70.9)], [12, 30]);
    // Slowly lighter again, it stops where it is 1 lighter than its darkest, and so it does where it is 45 darker than the table.
    assert_eq!(then(&|on| 70.0 + number(on - 11) * 0.3), 15);
    assert_eq!(reached(&|on| 85.0 - 2.9 * number(on + 1), 0.0), 15);
    // A step of 3 is an edge, and another hue no shadow.
    assert_eq!([then(&|_| 67.1), then(&|_| 66.9)], [30, 12]);
    assert_eq!((reached(&|_| 84.0, 6.9), reached(&|_| 84.0, 7.1)), (30, 0));
    // At each bound it stops: the hue, 3 darker at once, 1 lighter than the darkest, and 45 darker than the table.
    assert_eq!((reached(&|_| 84.0, 7.0), then(&|_| 67.0), then(&|_| 71.0)), (0, 12, 12));
    assert_eq!(reached(&|on| 82.5 - 2.5 * number(on), 0.0), 17);
}

#[test]
fn req_cli_060_a_shadow_is_less_than_8_lighter_than_the_table_s_middle() {
    // The table is far lighter here than its middle colour, as beside a lamp, and what lies to its right is `light`.
    let grid = Grid { width: 60, height: 9 };
    let reached = |light: f64| {
        let colours: Vec<Colour> = (0..540).map(|at| [if at % 60 < 10 { 93.5 } else { light }, 0.0, 0.0]).collect();
        let mut out: Vec<bool> = (0..540).map(|at| at % 60 < 10).collect();
        shaded(grid, &colours, [85.0, 0.0, 0.0], &mut out);
        out[4 * 60 + 10]
    };
    assert_eq!([92.9, 93.0, 93.1].map(reached), [true, false, false]);
}

#[test]
fn req_cli_060_pieces_of_a_twentieth_of_the_largest_that_look_like_no_table_stay() {
    // A row of pieces 1 pixel high: 100 pixels, 6, 5 and 40, with gaps.
    let grid = Grid { width: 160, height: 1 };
    let mut is_in = vec![false; 160];
    for (from, count) in [(0, 100), (101, 6), (108, 5), (114, 40)] {
        is_in[from..from + count].fill(true);
    }
    let kept = |like: &dyn Fn(usize) -> bool| pieces(grid, &is_in, like).map(|kept| [0, 101, 108, 114].map(|at| kept[at]));
    assert_eq!(kept(&|_| false), Some([true, true, false, true]));
    assert_eq!(
        [kept(&|at| (114..142).contains(&at)), kept(&|at| (114..141).contains(&at))],
        [Some([true, true, false, false]), Some([true, true, false, true])]
    );
    assert_eq!((kept(&|_| true), pieces(grid, &[false; 160], |_| false)), (None, None));
}

#[test]
fn req_cli_060_a_corner_is_smoothed_and_a_straight_edge_stays() {
    let of = |at: usize| (10..30).contains(&(at % 40)) && (10..30).contains(&(at / 40));
    let own = smoothed(square(40), &(0..1600).map(of).collect::<Vec<_>>(), &mut Budget::DEFAULT.meter()).unwrap();
    let at = |x: usize, y: usize| own[y * 40 + x];
    assert_eq!([at(10, 20), at(9, 20), at(29, 20), at(30, 20), at(10, 10), at(29, 29), at(13, 13)], [true, false, true, false, false, false, true]);
}

#[test]
fn req_cli_060_a_place_is_fitted_by_how_far_it_is_from_the_middle() {
    let grid = Grid { width: 8, height: 4 };
    // Half across and down is the middle, and the picture reaches 1 to each side of it.
    assert_eq!(terms(grid, 0), [1.0, -1.0, -1.0, 1.0, 1.0, 1.0]);
    assert_eq!(terms(grid, 2 * 8 + 4), [1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(terms(grid, 3 * 8 + 6), [1.0, 0.5, 0.5, 0.25, 0.25, 0.25]);
    assert_eq!(terms(grid, 8 + 6), [1.0, 0.5, -0.5, 0.25, -0.25, 0.25]);
}
