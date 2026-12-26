//! The cases of the pieces a drawing falls into.

use stitchcraft_core::{Budget, Meter};
use stitchcraft_plan::Rgb;

use super::*;

const INK: [u8; 4] = [20, 30, 40, 255];
const PAPER: [u8; 4] = [255, 255, 255, 255];

fn own(colours: &[[u8; 4]]) -> Vec<Found> {
    colours.iter().map(|[r, g, b, _]| Found { rgb: Rgb { r: *r, g: *g, b: *b }, pixels: 10.0 }).collect()
}

/// Whether the picture `width` pixels wide with the pixels `at` says falls into more than `most` pieces of `own`.
fn over(most: usize, (width, height): (usize, usize), at: impl Fn(usize, usize) -> [u8; 4], own: &[Found]) -> bool {
    let rgba: Vec<u8> = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect();
    more_than(most, Pixels { width, height, rgba: &rgba }, own, &mut Budget::DEFAULT.meter()).unwrap()
}

/// How many pieces it falls into.
fn pieces(size: (usize, usize), at: impl Fn(usize, usize) -> [u8; 4] + Copy, own: &[Found]) -> usize {
    (0..100).find(|most| !over(*most, size, at, own)).unwrap()
}

#[test]
fn req_cli_045_a_piece_is_4_pixels_of_one_colour_joined_at_their_sides() {
    let two = own(&[INK, PAPER]);
    // Bars 2 by 2 on paper, each a piece, and the paper round them one.
    let dots = |x: usize, y: usize| if x % 4 > 1 && y % 4 > 1 { INK } else { PAPER };
    assert_eq!(pieces((16, 8), dots, &two), 9);
    // 3 pixels are none.
    let bars = |tall: usize| move |x: usize, y: usize| if x % 2 == 1 && y < tall { INK } else { PAPER };
    assert_eq!([pieces((8, 6), bars(4), &two), pieces((8, 6), bars(3), &two)], [5, 1]);
    // Joined at a corner alone they are 2.
    let corner = |x: usize, y: usize| if (x < 2) == (y < 2) { INK } else { PAPER };
    assert_eq!(pieces((4, 4), corner, &two), 4);
    // A piece that turns back is one, whichever way it is reached: the ink here, and the paper in it.
    let hook = |x: usize, y: usize| if y == 0 || y == 4 || (y < 5 && (x == 0 || (x == 4 && y != 1))) || (y == 2 && x > 1) { INK } else { PAPER };
    assert_eq!(pieces((6, 5), hook, &two), 2);
    // So is one whose foot reaches back to the left of where it begins.
    let foot = |x: usize, y: usize| if x == 5 || y == 3 { INK } else { PAPER };
    assert_eq!(pieces((6, 4), foot, &two), 2);
}

#[test]
fn req_cli_045_each_pixel_is_of_the_nearest_colour_and_a_transparent_one_of_none() {
    let shades = |x: usize, _: usize| if x < 4 { [30, 40, 50, 255] } else { [240, 250, 245, 255] };
    assert_eq!(pieces((8, 2), shades, &own(&[INK, PAPER])), 2);
    assert_eq!(pieces((8, 2), shades, &own(&[INK])), 1);
    let gap = |x: usize, _: usize| if x == 4 { [20, 30, 40, 127] } else { INK };
    assert_eq!(pieces((9, 2), gap, &own(&[INK, PAPER])), 2);
}

#[test]
fn req_cli_045_a_picture_is_told_in_the_10_colours_a_drawing_is_traced_in() {
    // 12 stripes, each of a colour of its own: the 2 rarest join the one beside them.
    let stripes: Vec<[u8; 4]> = (0..12u8).map(|at| [at * 20, at * 20, at * 20, 255]).collect();
    let mut own = own(&stripes);
    own[1].pixels = 1.0;
    own[11].pixels = 1.0;
    assert_eq!(pieces((24, 4), |x, _| stripes[x / 2], &own), 10);
}

#[test]
fn req_cli_045_counting_charges_the_meter_for_every_pixel() {
    let rgba = INK.repeat(100);
    let picture = Pixels { width: 10, height: 10, rgba: &rgba };
    let count = |work: u64| {
        let mut meter: Meter = Budget { max_work: work, ..Budget::DEFAULT }.meter();
        more_than(9, picture, &own(&[INK, PAPER]), &mut meter)
    };
    // 4 for each pixel, and one for each of the 2 colours that its one colour is held against.
    assert_eq!((count(402), count(401).is_err(), count(399).is_err()), (Ok(false), true, true));
}
