//! The cases of a picture's rough places, counted beside the rule spelled out pixel by pixel.

use stitchcraft_core::Budget;
use stitchcraft_core::rng::SplitMix64;

use super::*;

/// `x` as a level of a channel.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // From 0 to 255.
fn level(x: f64) -> u8 {
    x as u8
}

/// The pixels of a picture `width` × `height`, each what `at` gives its place.
fn drawn((width, height): (usize, usize), mut at: impl FnMut(usize, usize) -> [u8; 4]) -> Vec<u8> {
    (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect()
}

/// [`rough`], with all the work it needs.
fn counted((width, height): (usize, usize), rgba: &[u8]) -> (usize, usize) {
    rough(Pixels { width, height, rgba }, &mut Budget::DEFAULT.meter()).unwrap()
}

/// How many pixels are rough, and how many opaque ones aren't of a ground the colour `ground`, looked up at each pixel anew.
fn spelled((width, height): (usize, usize), rgba: &[u8], ground: Option<[u8; 3]>) -> (usize, usize) {
    let [wide, high] = [width, height].map(|side| i64::try_from(side).unwrap());
    let raw = |x: i64, y: i64| {
        let at = usize::try_from(y * wide + x).unwrap() * 4;
        [0, 1, 2, 3].map(|channel| i64::from(rgba[at + channel]))
    };
    let inside = |x: i64, y: i64| (0..wide).contains(&x) && (0..high).contains(&y);
    let seen = |x: i64, y: i64| inside(x, y).then(|| raw(x, y)).filter(|pixel| pixel[3] >= 128);
    let apart = |one: [i64; 4], other: [i64; 4]| (0..3).map(|channel| (one[channel] - other[channel]).abs()).max().unwrap();
    let flat = |x: i64, y: i64| {
        let Some(own) = seen(x, y) else { return true };
        [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dy)| seen(x + dx, y + dy).is_some_and(|other| apart(own, other) <= 3))
    };
    let light = |x: i64, y: i64| {
        let [r, g, b, _] = raw(x.clamp(0, wide - 1), y.clamp(0, high - 1));
        3 * r + 6 * g + b
    };
    let round = |x: i64, y: i64, reach: i64| {
        (y - reach..=y + reach).flat_map(move |j| (x - reach..=x + reach).map(move |i| (i, j))).filter(move |(i, j)| inside(*i, *j))
    };
    let mut found = (0, 0);
    for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
        let Some(own) = seen(x, y) else { continue };
        let is_ground = ground.is_some_and(|[r, g, b]| apart(own, [i64::from(r), i64::from(g), i64::from(b), 0]) <= 10);
        found.1 += usize::from(!is_ground);
        let slopes: Vec<[f64; 2]> =
            round(x, y, 4).map(|(i, j)| [light(i + 1, j) - light(i - 1, j), light(i, j + 1) - light(i, j - 1)].map(|slope| slope as f64)).collect();
        // Each slope is over 2 pixels and in tenths, and its length is a whole number of those.
        let lengths: f64 = slopes.iter().map(|[across, down]| across.hypot(*down).floor()).sum();
        let arrow = slopes.iter().fold([0.0, 0.0], |sum, slope| [sum[0] + slope[0], sum[1] + slope[1]]);
        let steep = lengths / slopes.len() as f64 / 20.0 > 5.0;
        found.0 += usize::from(!round(x, y, 8).any(|(i, j)| flat(i, j)) && steep && arrow[0].hypot(arrow[1]) < 0.4 * lengths);
    }
    found
}

/// A picture of `size`: fur in its middle, a slope beside it that gets darker one way, and flat areas, with some of its pixels
/// clear.
fn mixed(size: (usize, usize), seed: u64) -> Vec<u8> {
    let mut draws = SplitMix64::new(seed);
    let mut grain = move |most: f64| level(draws.next_in(0.0, most));
    drawn(size, |x, y| match (x, y) {
        (0..12, _) => [240, 238, 236, 255],
        (_, 0..5) => [30, 60, 90, 255],
        (44.., _) => [200 - 3 * u8::try_from(x - 44).unwrap(), 40 + grain(6.0), 90, 255],
        (_, 28..) if grain(40.0) == 0 => [10, 10, 10, grain(255.0)],
        _ => [60 + grain(90.0), 50 + grain(80.0), 20 + grain(200.0), 255],
    })
}

#[test]
fn req_cli_048_a_pixel_is_rough_far_from_any_flat_one_where_the_light_changes_to_and_fro() {
    let wall = Some([240, 238, 236]);
    for (size, seed, ground) in
        [((60, 40), 1, None), ((60, 57), 2, None), ((37, 43), 3, None), ((9, 30), 4, wall), ((30, 1), 5, None), ((1, 1), 6, wall)]
    {
        let rgba = mixed(size, seed);
        assert_eq!(counted(size, &rgba), spelled(size, &rgba, ground), "{size:?}");
    }
    // Some are and most aren't, so the 2 counts say something.
    let (rough, rest) = counted((60, 40), &mixed((60, 40), 1));
    assert!((200..1200).contains(&rough) && rest > 2 * rough, "{rough} of {rest}");
    // One way alone, however steep, is none: a soft edge, or a shadow.
    let slope = drawn((30, 30), |x, _| {
        let level = u8::try_from(8 * x).unwrap();
        [level, level, level, 255]
    });
    assert_eq!(counted((30, 30), &slope), (0, 900));
    // Grain on a wall changes to and fro, too little to count, and all of it is ground.
    let mut draws = SplitMix64::new(7);
    let wall = drawn((30, 30), |_, _| [100 + level(draws.next_in(0.0, 9.0)), 100, 100, 255]);
    assert_eq!(counted((30, 30), &wall), (0, 0));
}

#[test]
fn req_cli_048_a_slope_is_between_the_2_pixels_beside_one_and_a_side_has_fewer_round_it() {
    assert_eq!([0, 3, 4, 5, 6, 9].map(|at| round([at, 0], [10, 2])), [10, 16, 18, 18, 16, 10]);
    // 3 × 3 greys: a level is 10 as the lightness is summed.
    let greys = [0, 1, 4, 2, 50, 9, 12, 20, 30];
    let rgba: Vec<u8> = greys.iter().flat_map(|grey| [*grey, *grey, *grey, 255]).collect();
    let seen = Seen { width: 3, height: 3, rgba: &rgba };
    assert_eq!([seen.slope(1, 1), seen.slope(0, 0), seen.slope(2, 2)], [[70, 190, 202], [10, 20, 22], [100, 210, 232]]);
    // Past the right side there is no pixel, though the next row's first is stored there.
    assert_eq!([seen.at(2, 0), seen.at(3, 0), seen.at(0, 3)], [Some([4; 3]), None, None]);
    let mut sum = [1, 10];
    add(&mut sum, [2, 3], -2);
    assert_eq!(sum, [-3, 4]);
}

#[test]
fn req_cli_048_the_plain_ground_that_three_quarters_of_the_edge_are_of_does_not_count() {
    let size = (26, 26);
    // Of the 100 pixels of the edge, `other` aren't paper, nor are 20 × 20 in the middle.
    let of = |other: usize, off: u8| {
        let mut left = other;
        let rgba = drawn(size, |x, y| {
            let is_edge = x == 0 || y == 0 || x == 25 || y == 25;
            left -= usize::from(is_edge && left > 0);
            let dark = (is_edge && left > 0) || ((3..23).contains(&x) && (3..23).contains(&y));
            if dark {
                [40, 40, 40, 255]
            } else if (x + y) % 2 == 0 {
                [250, 240, 230, 255]
            } else {
                [250 - off, 240, 230 - off, 255]
            }
        });
        (counted(size, &rgba).1, rgba)
    };
    assert_eq!(of(0, 0).0, 400);
    // The drawing draws one dark pixel fewer than it is asked for.
    assert_eq!([of(26, 0).0, of(27, 0).0], [400 + 25, 676]);
    // Levels up to 10 off the ground's are the ground's.
    let (near, rgba) = of(0, 10);
    assert_eq!((near, spelled(size, &rgba, Some([250, 240, 230])).1), (400, 400));
    assert!(of(0, 11).0 > 400);
    // The clear pixels of an edge are of no ground.
    let clear = drawn(size, |x, _| if x < 9 { [250, 240, 230, 0] } else { [250, 240, 230, 255] });
    assert_eq!(counted(size, &clear), (0, 17 * 26));
}

#[test]
fn req_cli_048_a_photo_has_11000_rough_pixels_and_they_are_7_5_percent_of_the_rest() {
    assert_eq!([is_photo(11_000, 20_000), is_photo(10_999, 20_000)], [true, false]);
    assert_eq!([is_photo(15_000, 200_000), is_photo(15_000, 200_001)], [true, false]);
    // 5 levels a pixel over 4 pixels are 400 as the slopes are summed, and 0.4 of 1,000 is 400.
    assert_eq!([is_steep_to_and_fro([0, 0, 401], 4.0), is_steep_to_and_fro([0, 0, 400], 4.0)], [true, false]);
    assert_eq!([is_steep_to_and_fro([240, 319, 1_000], 4.0), is_steep_to_and_fro([240, -320, 1_000], 4.0)], [true, false]);
    // A whole picture of fur.
    let mut draws = SplitMix64::new(11);
    let mut fur = |side: usize| {
        let rgba = drawn((side, side), |_, _| [level(draws.next_in(20.0, 180.0)), level(draws.next_in(20.0, 180.0)), 30, 255]);
        is_rough(Pixels { width: side, height: side, rgba: &rgba }, &mut Budget::DEFAULT.meter()).unwrap()
    };
    assert_eq!([fur(130), fur(90)], [true, false]);
}

#[test]
fn req_cli_048_looking_for_rough_places_charges_5_for_every_pixel() {
    let rgba = [90, 90, 90, 255].repeat(60);
    let look = |work: u64| {
        let mut meter = Budget { max_work: work, ..Budget::DEFAULT }.meter();
        is_rough(Pixels { width: 10, height: 6, rgba: &rgba }, &mut meter)
    };
    assert_eq!((look(300), look(299).is_err()), (Ok(false), true));
}
