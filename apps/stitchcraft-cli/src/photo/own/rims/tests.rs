//! Cases of a drawing's rims painted over (`REQ-CLI-042`), on small pictures drawn a pixel at a time.

use stitchcraft_core::Budget;

use super::*;

/// A pixel, its last number how opaque it is.
type Pixel = [u8; 4];

const SIDE_OF_IT: usize = 24;
const BLACK: Pixel = [0, 0, 0, 255];
const WHITE: Pixel = [255; 4];
const GREY: Pixel = [128, 128, 128, 255];
/// Nearest to grey, 12 off it (HyAB), and then to black.
const DARK: Pixel = [100, 100, 100, 255];
/// Nearest to grey, 16 off it, and then to white.
const PALE: Pixel = [170, 170, 170, 255];
const CLEAR: Pixel = [255, 255, 255, 0];

fn rgb([r, g, b, _]: Pixel) -> Rgb {
    Rgb { r, g, b }
}

/// A picture `SIDE_OF_IT` pixels square, each pixel as `at` says.
fn drawn(at: impl Fn(usize, usize) -> Pixel) -> Vec<u8> {
    (0..SIDE_OF_IT * SIDE_OF_IT).flat_map(|place| at(place % SIDE_OF_IT, place / SIDE_OF_IT)).collect()
}

/// `rgba` with its rims painted over, drawn in `colours`, of which `kept` stay.
fn painted_in(rgba: &[u8], colours: &[Pixel], kept: &[Pixel]) -> Option<Vec<u8>> {
    let [colours, kept] = [colours, kept].map(|all| all.iter().map(|one| rgb(*one)).collect::<Vec<_>>());
    painted(Pixels { width: SIDE_OF_IT, height: SIDE_OF_IT, rgba }, &colours, &kept, &mut Budget::DEFAULT.meter()).unwrap()
}

/// A picture black on the left and white on the right, with `line` between them, `wide` pixels wide from the 10th column.
fn between(wide: usize, line: impl Fn(usize) -> Pixel) -> Vec<u8> {
    drawn(|x, y| {
        if x < 10 {
            BLACK
        } else if x < 10 + wide {
            line(y)
        } else {
            WHITE
        }
    })
}

const DRAWN_IN: [Pixel; 3] = [WHITE, BLACK, GREY];

#[test]
fn req_cli_042_a_soft_edge_s_rim_is_painted_in_the_nearer_of_the_colours_beside_it() {
    let edge = between(1, |y| if y < 12 { DARK } else { PALE });
    let mended = between(1, |y| if y < 12 { BLACK } else { WHITE });
    assert_eq!(painted_in(&edge, &DRAWN_IN, &[]), Some(mended));
    // A picture without a rim comes back as it is, and one whose edge lies nearest a colour beside it has none.
    assert_eq!(painted_in(&between(0, |_| BLACK), &DRAWN_IN, &[]), None);
    assert_eq!(painted_in(&between(1, |_| [40, 40, 40, 255]), &DRAWN_IN, &[]), None);
    // A colour a person keeps has no rim, whatever else is kept.
    assert_eq!(painted_in(&edge, &DRAWN_IN, &[GREY]), None);
    assert!(painted_in(&edge, &DRAWN_IN, &[BLACK]).is_some());
}

#[test]
fn req_cli_042_a_line_with_more_than_a_fifth_of_its_pixels_in_its_own_colour_is_drawn() {
    // Of 24 pixels these are grey, and the others are 12 off it: 4 are 0.17 of them, and 5 are 0.21.
    for (grey, rim) in [(4, true), (5, false), (24, false)] {
        let line = between(1, |y| if y < grey { GREY } else { DARK });
        assert_eq!(painted_in(&line, &DRAWN_IN, &[]).is_some(), rim, "{grey}");
    }
    // Exactly a fifth: 4 of 20.
    let line = drawn(|x, y| {
        if x != 10 || y >= 20 {
            between_sides(x)
        } else if y < 4 {
            GREY
        } else {
            DARK
        }
    });
    assert!(painted_in(&line, &DRAWN_IN, &[]).is_some());
}

const RED: Pixel = [203, 33, 40, 255];
const BLUE: Pixel = [24, 16, 86, 255];
const GOLD: Pixel = [184, 166, 69, 255];

/// Red up to the 10th column and blue from the 14th, with these 4 columns between them.
fn columns(between: [Pixel; 4]) -> Vec<u8> {
    drawn(|x, _| match x {
        0..10 => RED,
        10..14 => between[x - 10],
        _ => BLUE,
    })
}

/// The gold line of a football club's badge, as a JPEG file has it: 3 pixels aren't of the gold, and one beside them is nearest to
/// white.
const IN_A_FILE: [Pixel; 4] = [[211, 149, 76, 255], [194, 159, 78, 255], [173, 155, 105, 255], [113, 102, 119, 255]];

#[test]
fn req_cli_042_of_two_rims_beside_each_other_the_one_farther_from_its_colour_goes_first() {
    let known: Vec<Colour> = [WHITE, BLUE, RED, GOLD].iter().map(|one| colour(rgb(*one))).collect();
    let is = nearest(&IN_A_FILE.concat(), &known, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(is, [Some((3, false)), Some((3, false)), Some((3, false)), Some((0, false))], "4 pixels of no colour");
    // Gold is a blend of red and white, and of red and blue it isn't: the line stays once the white is gone.
    let [a, b, c, white] = IN_A_FILE;
    let file = columns(IN_A_FILE);
    let mended = painted_in(&file, &[WHITE, BLUE, RED, GOLD], &[]).unwrap();
    assert_eq!(mended, columns([a, b, c, BLUE]));
    // Whichever comes first in the picture.
    let turned = |rgba: &[u8]| rgba.as_chunks::<4>().0.iter().rev().flatten().copied().collect::<Vec<u8>>();
    assert_eq!(painted_in(&turned(&file), &[WHITE, BLUE, RED, GOLD], &[]), Some(turned(&mended)));
    // With white kept, the gold lies between red and white.
    let kept = painted_in(&file, &[WHITE, BLUE, RED, GOLD], &[WHITE]).unwrap();
    assert!((0..4 * 24).step_by(4).all(|at| kept[at..at + 3] != GOLD[..3]) && kept[4 * 13..][..4] == white, "{:?}", &kept[40..56]);
}

/// Black up to the 10th column, and white after it.
fn between_sides(x: usize) -> Pixel {
    if x < 11 { BLACK } else { WHITE }
}

#[test]
fn req_cli_042_a_letter_with_one_colour_round_it_stays() {
    let letter = drawn(|x, _| if x == 10 { DARK } else { BLACK });
    assert_eq!(painted_in(&letter, &DRAWN_IN, &[]), None);
    // Nor has one at the right or the lower side of the picture another colour beyond it.
    let right = drawn(|x, _| match x {
        0..3 => WHITE,
        23 => DARK,
        _ => BLACK,
    });
    let below = drawn(|_, y| if y == 23 { DARK } else { BLACK });
    assert_eq!([right, below].map(|line| painted_in(&line, &DRAWN_IN, &[])), [None, None]);
    // In a corner, 4 pixels have 5 round them in a square and 6 in a line. White is 1 of 5, a fifth, or 1 of 6.
    let in_a_corner = |dark: [(usize, usize); 4]| {
        drawn(move |x, y| {
            if dark.contains(&(x, y)) {
                DARK
            } else if (x, y) == (2, 0) || (x, y) == (1, 4) {
                WHITE
            } else {
                BLACK
            }
        })
    };
    assert!(painted_in(&in_a_corner([(0, 0), (1, 0), (0, 1), (1, 1)]), &DRAWN_IN, &[]).is_some());
    assert_eq!(painted_in(&in_a_corner([(0, 0), (0, 1), (0, 2), (0, 3)]), &DRAWN_IN, &[]), None);
}

#[test]
fn req_cli_042_a_part_that_holds_a_disc_5_pixels_wide_is_no_rim_and_nor_is_one_of_3_pixels() {
    for (wide, rim) in [(4, true), (5, false)] {
        assert_eq!(painted_in(&between(wide, |_| DARK), &DRAWN_IN, &[]).is_some(), rim, "{wide}");
    }
    // The disc covers all of a part of its own shape, and none of one that lacks a place of it.
    let of_disc = |step: (isize, isize)| matches!(step, (-2..=2, -1..=1) | (0, -2 | 2));
    let less_one = |gone: Option<(isize, isize)>| {
        drawn(move |x, y| {
            let step = (x.cast_signed() - 10, y.cast_signed() - 10);
            if Some(step) != gone && of_disc(step) {
                DARK
            } else if x < 10 {
                BLACK
            } else {
                WHITE
            }
        })
    };
    assert_eq!(painted_in(&less_one(None), &DRAWN_IN, &[]), None);
    for gone in (0..25).map(|at| (at % 5 - 2, at / 5 - 2)).filter(|step| of_disc(*step)) {
        assert!(painted_in(&less_one(Some(gone)), &DRAWN_IN, &[]).is_some(), "{gone:?}");
    }
    for (long, rim) in [(3, false), (4, true)] {
        // Aslant, so that its pixels touch at their corners alone.
        let short = drawn(|x, y| {
            if x == y && (8..8 + long).contains(&x) {
                DARK
            } else if x < y {
                BLACK
            } else {
                WHITE
            }
        });
        assert_eq!(painted_in(&short, &DRAWN_IN, &[]).is_some(), rim, "{long}");
    }
}

#[test]
fn req_cli_042_a_pixel_has_the_8_round_it_and_fewer_at_a_side() {
    let area = Area { width: 4, height: 3 };
    let round = |at: usize| area.near(at, &ROUND).collect::<Vec<usize>>();
    assert_eq!(round(5), [0, 1, 2, 4, 6, 8, 9, 10]);
    assert_eq!([round(0), round(7), round(11)], [vec![1, 4, 5], vec![2, 3, 6, 10, 11], vec![6, 7, 10]]);
}

#[test]
fn req_cli_042_a_colour_that_no_blend_of_its_sides_looks_nearest_to_stays() {
    const RED: Pixel = [200, 30, 40, 255];
    const DULL: Pixel = [160, 50, 60, 255];
    assert_eq!(painted_in(&between(1, |_| DULL), &[WHITE, BLACK, RED], &[]), None);
    // A JPEG file's edge blends colour less far than lightness, or further: half as light and three quarters or a quarter
    // as blue. Half as blue is a colour of the drawing too, nearer the plain blend.
    const BLUE: Pixel = [0, 60, 220, 255];
    let part = |light: f64, tint: f64| -> Pixel {
        let Rgb { r, g, b } = rounded(mixed([255.0; 3], [0.0, 60.0, 220.0], light, tint));
        [r, g, b, 255]
    };
    let plain = part(0.5, 0.5);
    for tint in [0.75, 0.25] {
        let own = part(0.5, tint);
        // 9 darker than its colour: of it no more, and nearest it still.
        let off = own.map(|level| level.saturating_sub(28));
        let off = [off[0], off[1], off[2], 255];
        let edge = drawn(|x, _| {
            if x < 10 {
                WHITE
            } else if x == 10 {
                off
            } else {
                BLUE
            }
        });
        assert!(painted_in(&edge, &[WHITE, BLUE, plain, own], &[]).is_some(), "{tint} {own:?} {off:?}");
    }
}

#[test]
fn req_cli_042_a_colour_a_quarter_of_the_way_ahead_of_its_lightness_or_behind_is_a_blend_and_no_further() {
    let (white, blue) = (Rgb { r: 255, g: 255, b: 255 }, Rgb { r: 0, g: 60, b: 220 });
    let part = |light: f64, tint: f64| rounded(mixed([255.0; 3], [0.0, 60.0, 220.0], light, tint));
    // Every tenth of the plain blend is a colour of the drawing too, so that none but one as far off is nearest the last.
    let is_blend = |light: f64, tint: f64| {
        let plain = (1..10).map(|tenth| part(f64::from(tenth) / 10.0, f64::from(tenth) / 10.0));
        let colours: Vec<Rgb> = [white, blue].into_iter().chain(plain).chain([part(light, tint)]).collect();
        let known: Vec<Colour> = colours.iter().map(|rgb| colour(*rgb)).collect();
        blend(colours.len() - 1, [Some(0), Some(1)], &colours, &known)
    };
    assert_eq!([0.25, 0.75].map(|tint| is_blend(0.5, tint)), [true, true]);
    assert_eq!([is_blend(0.5, 0.0), is_blend(0.3, 1.0)], [false, false]);
}

#[test]
fn req_cli_042_a_blend_goes_part_of_the_way_in_lightness_and_part_in_colour() {
    let near = |one: Channels, other: Channels| one.iter().zip(other).all(|(one, other)| (one - other).abs() < 1e-9);
    let (from, to) = ([200.0, 40.0, 80.0], [20.0, 100.0, 220.0]);
    // As far in both it is the plain blend, a channel at a time.
    assert!(near(mixed(from, to, 0.25, 0.25), [155.0, 55.0, 115.0]));
    // Further in one, the other stays: the lightness, then the 2 steps from grey.
    let ([dark, blue, red], [light, to_blue, to_red]) = (split(from), split(to));
    let is = split(mixed(from, to, 0.25, 0.75));
    assert!(near(is, [dark + (light - dark) * 0.25, blue + (to_blue - blue) * 0.75, red + (to_red - red) * 0.75]), "{is:?}");
}

#[test]
fn req_cli_042_a_rim_beside_the_transparent_ground_takes_the_colour_beside_it() {
    let half = |[r, g, b, _]: Pixel| [r, g, b, 128];
    // As where a drawing without a ground was saved over white: the clear side blends as white.
    let edge = drawn(|x, _| {
        if x < 10 {
            BLACK
        } else if x == 10 {
            half(PALE)
        } else {
            CLEAR
        }
    });
    let mended = drawn(|x, _| if x < 11 { BLACK } else { CLEAR });
    assert_eq!(painted_in(&edge, &DRAWN_IN, &[]), Some(mended));
    // Less than half opaque, a pixel is transparent and is left as it is.
    let fainter = drawn(|x, _| {
        if x < 10 {
            BLACK
        } else if x == 10 {
            [170, 170, 170, 127]
        } else {
            CLEAR
        }
    });
    assert_eq!(painted_in(&fainter, &DRAWN_IN, &[]), None);
}

#[test]
fn req_cli_042_two_rims_are_painted_apart_and_more_work_than_the_budget_has_is_said() {
    // Black, white, black: a rim on either side of the white.
    let bar = |edge: [Pixel; 2]| {
        drawn(move |x, _| match x {
            8 => edge[0],
            9..16 => WHITE,
            16 => edge[1],
            _ => BLACK,
        })
    };
    assert_eq!(painted_in(&bar([DARK, PALE]), &DRAWN_IN, &[]), Some(bar([BLACK, WHITE])));
    let picture = Pixels { width: SIDE_OF_IT, height: SIDE_OF_IT, rgba: &bar([DARK, PALE]) };
    let within = |max_work: u64| painted(picture, &DRAWN_IN.map(rgb), &[], &mut Budget { max_work, ..Budget::DEFAULT }.meter());
    // 4 units a pixel, and 3 for each of its 4 different colours.
    let needs = 4 * 24 * 24 + 3 * 4;
    assert!(within(needs).is_ok_and(|painted| painted.is_some()));
    assert!(within(needs - 1).is_err());
}

#[test]
fn req_cli_042_a_line_far_from_every_colour_goes_to_the_colours_beside_it() {
    // The hairline of a patch's border: black, which isn't traced, and nearest to a blue that no blend of white and red looks like.
    const NAVY: Pixel = [0, 70, 127, 255];
    let traced = [WHITE, RED, NAVY];
    let line = |line: &dyn Fn(usize) -> Pixel| {
        drawn(|x, y| match x {
            0..10 => WHITE,
            10 => line(y),
            _ => RED,
        })
    };
    let away = |pixel: Pixel| apart(lab([pixel[0], pixel[1], pixel[2]]), colour(rgb(NAVY)));
    // Greys and blues from the blue to black, on both sides of the bound.
    let (near, far) = ([0, 31, 57, 255], [0, 25, 46, 255]);
    assert!((FAR - 6.0..FAR).contains(&away(near)) && (FAR..FAR + 6.0).contains(&away(far)), "{} {}", away(near), away(far));
    assert_eq!(painted_in(&line(&|_| BLACK), &traced, &[]), Some(line(&|_| WHITE)));
    assert_eq!(painted_in(&line(&|_| far), &traced, &[]), Some(line(&|_| WHITE)));
    assert_eq!(painted_in(&line(&|_| near), &traced, &[]), None);
    // More than half of its pixels have to be that far, and with exactly half it stays.
    for (black, goes) in [(12, false), (13, true)] {
        assert_eq!(painted_in(&line(&|y| if y < black { BLACK } else { near }), &traced, &[]).is_some(), goes, "{black}");
    }
    // A colour a person keeps has none, and neither has a line with one ground all round, whatever its colour.
    assert_eq!(painted_in(&line(&|_| BLACK), &traced, &[NAVY]), None);
    assert_eq!(painted_in(&drawn(|x, _| if x == 10 { BLACK } else { WHITE }), &traced, &[]), None);
}
