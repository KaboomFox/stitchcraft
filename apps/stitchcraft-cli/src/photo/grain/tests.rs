//! Cases of grain (`REQ-CLI-070`), worked out by hand.

use stitchcraft_core::Budget;

use super::*;

/// `width` × `height` pixels, each the colour `at` gives its place.
fn drawn(width: usize, height: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> Vec<u8> {
    (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect()
}

fn grey(level: u8) -> [u8; 4] {
    [level, level, level, 255]
}

fn level_of(width: usize, height: usize, at: impl Fn(usize, usize) -> [u8; 4]) -> f64 {
    level(Pixels { width, height, rgba: &drawn(width, height, at) }, &mut Budget::DEFAULT.meter()).unwrap()
}

/// A row, or a column, of greys without grain of 1 level; one of 0 is transparent.
fn cleaned_of(greys: &[u8], down: bool) -> Vec<u8> {
    let rgba: Vec<u8> = greys.iter().flat_map(|level| [*level, *level, *level, if *level == 0 { 0 } else { 255 }]).collect();
    let (width, height) = if down { (1, greys.len()) } else { (greys.len(), 1) };
    let clean = cleaned(Pixels { width, height, rgba: &rgba }, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(clean.as_chunks::<4>().0.iter().zip(greys).all(|([r, g, b, a], was)| r == g && g == b && (*a == 0) == (*was == 0)));
    clean.into_iter().step_by(4).collect()
}

#[test]
fn req_cli_070_grain_is_how_far_the_levels_spread_in_the_calmest_quarter_of_the_places() {
    let near = |found: f64, is: f64| assert!((found - is).abs() < 1e-3, "{found} for {is}");
    // Every other pixel 6 levels up and the others 6 down.
    let board = |x: usize, y: usize| if (x + y).is_multiple_of(2) { 94 } else { 106 };
    near(level_of(11, 11, |x, y| grey(board(x, y))), 6.0);
    near(level_of(40, 30, |x, y| grey(board(x, y))), 6.0);
    // In one of the 3 channels alone.
    near(level_of(40, 30, |x, y| [board(x, y), 100, 100, 255]), 6.0 / 3f64.sqrt());
    // Of 4 places, with 0 to 3 of their 11 rows or columns 40 levels up, the second calmest counts.
    let second = 40.0 * 10f64.sqrt() / 11.0;
    near(level_of(14, 11, |x, _| grey(if x > 10 { 140 } else { 100 })), second);
    near(level_of(11, 14, |_, y| grey(if y > 10 { 140 } else { 100 })), second);
    // What leaves a place is taken out of it again.
    near(level_of(14, 11, |x, _| grey(if x < 3 { 140 } else { 100 })), second);
    near(level_of(11, 14, |_, y| grey(if y < 3 { 140 } else { 100 })), second);
    // A picture smaller than a place has none, and a place with a transparent pixel doesn't count.
    assert_eq!(level_of(10, 40, |x, y| grey(board(x, y))).to_bits(), 0f64.to_bits());
    assert_eq!(level_of(40, 10, |x, y| grey(board(x, y))).to_bits(), 0f64.to_bits());
    assert_eq!(level_of(11, 11, |x, y| [board(x, y), 100, 100, if x + y == 0 { 127 } else { 255 }]).to_bits(), 0f64.to_bits());
    assert_eq!([0.8, 0.81].map(shows), [false, true]);
}

#[test]
fn req_cli_070_a_pixel_becomes_the_mean_of_those_near_it_in_place_and_in_colour() {
    for down in [false, true] {
        // 2 pixels on, up to 3 times the grain off.
        assert_eq!(cleaned_of(&[100, 200, 103], down), [102, 200, 102]);
        assert_eq!(cleaned_of(&[100, 200, 104], down), [100, 200, 104]);
        // 3 on, no pass looks.
        assert_eq!(cleaned_of(&[100, 150, 200, 103], down), [100, 150, 200, 103]);
        // 4 on, the second does, and 8 on the third, up to 2.5 times the grain off.
        assert_eq!(cleaned_of(&[100, 10, 200, 50, 103], down), [102, 10, 200, 50, 102]);
        assert_eq!(cleaned_of(&[100, 10, 200, 50, 104], down), [100, 10, 200, 50, 104]);
        assert_eq!(cleaned_of(&[100, 10, 200, 50, 150, 30, 230, 70, 102], down), [101, 10, 200, 50, 150, 30, 230, 70, 101]);
        assert_eq!(cleaned_of(&[100, 10, 200, 50, 150, 30, 230, 70, 103], down), [100, 10, 200, 50, 150, 30, 230, 70, 103]);
        // A transparent pixel stays and counts for none.
        assert_eq!(cleaned_of(&[1, 0, 3], down), [2, 0, 2]);
    }
}

#[test]
fn req_cli_070_a_row_ends_at_the_pictures_side() {
    // The last pixel of the first row and the first of the second are alike, and 3 columns apart.
    let greys = [10, 50, 200, 100, 103, 150, 230, 30];
    let rgba: Vec<u8> = greys.iter().flat_map(|level| grey(*level)).collect();
    let clean = cleaned(Pixels { width: 4, height: 2, rgba: &rgba }, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(clean, rgba);
}

#[test]
fn req_cli_070_a_pixel_off_in_one_channel_is_across_an_edge() {
    for channel in 0..3 {
        let mut rgba = [100, 100, 100, 255, 101, 101, 101, 255];
        rgba[4 + channel] = 110;
        let clean = cleaned(Pixels { width: 2, height: 1, rgba: &rgba }, 1.0, &mut Budget::DEFAULT.meter()).unwrap();
        assert_eq!(clean, rgba, "{channel}");
    }
}

#[test]
fn req_cli_070_taking_grain_off_charges_for_each_pixel_in_each_pass() {
    let rgba = drawn(20, 10, |_, _| grey(100));
    let picture = Pixels { width: 20, height: 10, rgba: &rgba };
    let work = |of: &dyn Fn(&mut Meter)| {
        let mut meter = Budget::DEFAULT.meter();
        of(&mut meter);
        Budget::DEFAULT.max_work - meter.work_left()
    };
    assert_eq!(work(&|meter| assert!(cleaned(picture, 1.0, meter).is_ok())), 20 * 10 * 3);
    let rgba = drawn(20, 11, |_, _| grey(100));
    assert_eq!(work(&|meter| assert!(level(Pixels { width: 20, height: 11, rgba: &rgba }, meter).is_ok())), 20 * 11 * 4);
    // A picture smaller than a place isn't looked at.
    for (width, height) in [(22, 10), (10, 22)] {
        assert_eq!(work(&|meter| assert!(level(Pixels { width, height, rgba: &rgba }, meter).is_ok())), 0);
    }
}

#[test]
fn req_cli_070_of_a_picture_over_a_million_pixels_tiles_are_looked_at_first() {
    // Each pixel tells its tile and its place in it.
    let told = |x: usize, y: usize| [x / 128, y / 128, x % 128, 200 + y % 50].map(|part| u8::try_from(part).unwrap());
    let part_of = |width: usize, height: usize| {
        let mut meter = Budget::DEFAULT.meter();
        let found = part(Pixels { width, height, rgba: &drawn(width, height, told) }, &mut meter).unwrap();
        (found, Budget::DEFAULT.max_work - meter.work_left())
    };
    assert_eq!(part_of(1_000, 1_000), (None, 0));
    // 10 × 8 tiles, more than the 61 that a million pixels hold, so every other one across and down.
    let (found, work) = part_of(1_250, 1_000);
    let (width, height, rgba) = found.unwrap();
    assert_eq!((width, height, work), (5 * 128, 4 * 128, 5 * 4 * 128 * 128));
    let at = |x: usize, y: usize| rgba[(y * width + x) * 4..][..4].to_vec();
    assert_eq!([at(0, 0), at(130, 0), at(639, 511)], [told(0, 0), told(258, 0), told(1_151, 895)]);
    // What lies past the sides is transparent: of the last tile of 1,100 pixels 76 are the picture's, and of 900 rows 4.
    let (width, height, rgba) = part_of(1_100, 1_000).0.unwrap();
    let at = |x: usize, y: usize| rgba[(y * width + x) * 4..][..4].to_vec();
    assert_eq!([at(512 + 75, 5), at(512 + 76, 5)], [told(1_099, 5).to_vec(), vec![0; 4]]);
    assert_eq!((width, height), (640, 512));
    let (width, _, rgba) = part_of(1_200, 900).0.unwrap();
    let at = |x: usize, y: usize| rgba[(y * width + x) * 4..][..4].to_vec();
    assert_eq!([at(3, 384 + 127), at(3, 0)], [told(3, 895).to_vec(), told(3, 0).to_vec()]);
    // 61 tiles in one row are all taken, and 62 every other one.
    assert_eq!([61, 62].map(|tiles| part_of(tiles * 128, 128).0.map(|(width, ..)| width)), [None, Some(31 * 128)]);
}
