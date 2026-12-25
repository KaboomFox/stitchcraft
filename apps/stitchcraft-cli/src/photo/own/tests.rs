//! Cases of a flat drawing's own colours (`REQ-CLI-039`, `REQ-CLI-040`), on pictures drawn here with soft edges, and as
//! JPEG files.

use stitchcraft_core::Budget;

use super::*;

/// `number` as a level.
fn level(number: impl TryInto<u8>) -> u8 {
    number.try_into().ok().unwrap()
}

const WHITE: [u8; 3] = [255; 3];
const BROWN: [u8; 3] = [59, 34, 24];
const TEAL: [u8; 3] = [20, 79, 75];
/// 11 levels a channel from brown at the most, 6 apart (HyAB).
const NEAR_BROWN: [u8; 3] = [70, 44, 33];

/// A picture `side` pixels square, each pixel the mean of 4 × 4 places that `at` colours, so that its edges are soft.
fn drawn(side: usize, at: impl Fn(f64, f64) -> [u8; 3]) -> Vec<u8> {
    let mean = |x: usize, y: usize| {
        let places = (0..16).map(|place| channels(at(number(x) + number(place % 4) / 4.0, number(y) + number(place / 4) / 4.0)));
        let sum = places.fold([0.0; 3], |[r, g, b], [red, green, blue]| [r + red, g + green, b + blue]);
        let Rgb { r, g, b } = rounded(sum.map(|sum| sum / 16.0));
        [r, g, b, 255]
    };
    (0..side * side).flat_map(|at| mean(at % side, at / side)).collect()
}

/// `rgba`, `side` pixels square, saved as a JPEG file of the quality `quality` and read again.
fn as_jpeg(side: usize, rgba: &[u8], quality: u8) -> Vec<u8> {
    let side = u32::try_from(side).unwrap();
    let rgb = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(side, side, rgba.to_vec()).unwrap()).into_rgb8();
    let mut file = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, quality).encode_image(&rgb).unwrap();
    image::load_from_memory(&file).unwrap().into_rgba8().into_raw()
}

/// The colours found in `rgba`, `side` pixels square.
fn found(side: usize, rgba: &[u8]) -> Vec<[u8; 3]> {
    let found = own(Pixels { width: side, height: side, rgba }, &mut Budget::DEFAULT.meter()).unwrap();
    found.into_iter().map(|Found { rgb: Rgb { r, g, b }, .. }| [r, g, b]).collect()
}

/// Whether `found` are `drawn`, in order, each within `off` levels a channel.
fn are(found: &[[u8; 3]], drawn: &[[u8; 3]], off: u8) -> bool {
    found.len() == drawn.len() && found.iter().zip(drawn).all(|(one, other)| step(*one, *other) <= off)
}

fn disc(x: f64, y: f64, radius: f64) -> bool {
    (x - 60.0).hypot(y - 60.0) < radius
}

#[test]
fn req_cli_039_a_drawing_has_its_colours_and_no_blend_of_its_soft_edges() {
    let badge = |x: f64, y: f64| {
        if disc(x, y, 20.0) {
            TEAL
        } else if disc(x, y, 48.0) {
            BROWN
        } else {
            WHITE
        }
    };
    assert_eq!(found(120, &drawn(120, badge)), [WHITE, BROWN, TEAL]);
    // Nothing of a picture without a flat pixel, and a transparent pixel is no colour.
    assert!(found(2, &[9; 16]).is_empty());
    let mut half = drawn(120, badge);
    half.chunks_mut(480).take(60).for_each(|row| row.fill(0));
    assert_eq!(found(120, &half), [WHITE, BROWN, TEAL]);
}

#[test]
fn req_cli_039_two_close_colours_stay_2_and_a_jpeg_file_s_drift_is_none() {
    let close = |x: f64, y: f64| {
        if y < 40.0 {
            WHITE
        } else if x < 50.0 {
            NEAR_BROWN
        } else {
            BROWN
        }
    };
    assert_eq!(found(120, &drawn(120, close)), [BROWN, WHITE, NEAR_BROWN]);
    let jpeg = found(120, &as_jpeg(120, &drawn(120, close), 70));
    assert!(are(&jpeg, &[BROWN, WHITE, NEAR_BROWN], 4), "{jpeg:?}");
    // Many edges, and each colour once.
    let stripes = |x: f64, y: f64| {
        if y > 90.0 {
            WHITE
        } else if (x / 15.0) % 2.0 < 1.0 {
            [202, 60, 40]
        } else {
            TEAL
        }
    };
    let jpeg = found(120, &as_jpeg(120, &drawn(120, stripes), 70));
    assert_eq!(jpeg.len(), 3, "{jpeg:?}");
}

#[test]
fn req_cli_039_in_a_noisy_picture_2_colours_hard_to_tell_apart_are_1() {
    // Below 80 every other pixel is 3 levels off, as noise. Above are 2 greys side by side.
    let greys = |light: u8| {
        let level = |x: usize, y: usize| {
            if y >= 80 {
                160 + 3 * u8::from(x.is_multiple_of(2))
            } else if x < 70 {
                60
            } else {
                light
            }
        };
        let rgba: Vec<u8> = (0..14_400).flat_map(|at| [[level(at % 120, at / 120); 3].as_slice(), &[255]].concat()).collect();
        found(120, &rgba).len()
    };
    assert_eq!((greys(66), greys(76)), (2, 3));
}

#[test]
fn req_cli_039_a_thin_line_has_its_colour_and_one_in_a_known_colour_adds_none() {
    // 1.6 pixels wide, sloping, so that no pixel of it is flat.
    let line = |x: f64, y: f64, from: f64| (y - from - 0.3 * x).abs() < 0.8;
    let red = [190, 40, 60];
    let lines = |x: f64, y: f64| {
        if line(x, y, 20.0) {
            red
        } else if line(x, y, 40.0) || y > 100.0 {
            TEAL
        } else {
            WHITE
        }
    };
    for (rgba, off) in [(drawn(120, lines), 24), (as_jpeg(120, &drawn(120, lines), 85), 60)] {
        let two = found(120, &rgba);
        let [white, teal, line] = two.as_slice() else { panic!("{two:?}") };
        assert!(step(*white, WHITE) <= 2 && step(*teal, TEAL) <= 4 && step(*line, red) <= off, "{two:?}");
    }
    // One too like a known colour is that colour.
    let alike = |x: f64, y: f64| {
        if line(x, y, 20.0) {
            [24, 96, 88]
        } else if y > 100.0 {
            TEAL
        } else {
            WHITE
        }
    };
    assert_eq!(found(120, &drawn(120, alike)), [WHITE, TEAL]);
}

#[test]
fn req_cli_039_a_large_drawing_is_averaged_down_first() {
    // 4 × 4 pixels in at most 4: each the mean of 2 × 2, of its opaque ones when at least half are.
    let mut rgba = [10, 20, 30, 255].repeat(16);
    rgba[..4].copy_from_slice(&[30, 40, 50, 255]);
    for clear in [2, 6, 8, 9, 12] {
        rgba[4 * clear + 3] = 127;
    }
    let small = Small::of(Pixels { width: 4, height: 4, rgba: &rgba }, 4, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((small.width, small.height), (2, 2));
    assert_eq!(small.rgb, [Some([15, 25, 35]), Some([10, 20, 30]), None, Some([10, 20, 30])]);
}

#[test]
fn req_cli_040_fewer_colours_join_the_nearest_and_a_kept_one_stays() {
    let one = |[r, g, b]: [u8; 3], pixels: f64| Found { rgb: Rgb { r, g, b }, pixels };
    let all = vec![one(WHITE, 900.0), one(BROWN, 400.0), one(NEAR_BROWN, 50.0), one(TEAL, 60.0)];
    let left = |found: Vec<Found>| found.into_iter().map(|one| (one.rgb.r, one.pixels)).collect::<Vec<_>>();
    assert_eq!(left(fewer(all.clone(), 4, &[])), [(255, 900.0), (59, 400.0), (70, 50.0), (20, 60.0)]);
    assert_eq!(left(fewer(all.clone(), 3, &[])), [(255, 900.0), (59, 450.0), (20, 60.0)]);
    let kept = [BROWN, NEAR_BROWN].map(|[r, g, b]| Rgb { r, g, b });
    let two = left(fewer(all.clone(), 3, &kept));
    assert_eq!(two.iter().map(|(red, _)| *red).collect::<Vec<_>>(), [255, 59, 70]);
    // The cost is the pixels times the distance: 2 far off cost less than 20 near.
    let few = vec![one(WHITE, 900.0), one(BROWN, 400.0), one(NEAR_BROWN, 20.0), one(TEAL, 2.0)];
    assert_eq!(left(fewer(few, 3, &[])), [(255, 900.0), (59, 400.0), (70, 22.0)]);
    // More kept than asked for all stay.
    assert_eq!(fewer(all, 1, &kept).len(), 2);
}

#[test]
fn req_cli_039_finding_the_colours_stops_when_the_work_runs_out() {
    let rgba = drawn(120, |x, y| if disc(x, y, 40.0) { TEAL } else { WHITE });
    let of = |max_work: u64| own(Pixels { width: 120, height: 120, rgba: &rgba }, &mut Budget { max_work, ..Budget::DEFAULT }.meter());
    assert!(of(1_000).is_err() && of(20_000).is_err() && of(10_000_000).is_ok());
}

// The steps one by one, on numbers worked out by hand or by a program of its own.

/// A picture `width` across, each pixel the grey `at` gives its place, or transparent.
fn greys(width: usize, count: usize, at: impl Fn(usize) -> Option<u8>) -> Small {
    Small { width, height: count / width, rgb: (0..count).map(|place| at(place).map(|level| [level; 3])).collect() }
}

/// The modes of `counts`, each with its pixels, and of which mode each colour is.
fn modes_of(counts: &[([u8; 3], usize)]) -> (Vec<([u8; 3], usize)>, Counts) {
    let (modes, of) = modes(&counts.iter().copied().collect(), &mut Budget::DEFAULT.meter()).unwrap();
    (modes.iter().map(|mode| (mode.at, mode.pixels)).collect(), of)
}

fn known(colours: &[[u8; 3]]) -> Vec<Known> {
    colours.iter().map(|rgb| Known::of(channels(*rgb))).collect()
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() < 1e-6
}

#[test]
fn req_cli_039_a_square_of_pixels_is_opaque_when_half_of_it_is() {
    // 3 × 3 pixels in 1. The levels' mean is rounded to the nearest.
    let mean = |opaque: usize| {
        let rgba: Vec<u8> = (0..9).flat_map(|at| [10 + u8::from(at == 0) * 3, 20, 30, if at < opaque { 128 } else { 127 }]).collect();
        Small::of(Pixels { width: 3, height: 3, rgba: &rgba }, 1, &mut Budget::DEFAULT.meter()).unwrap().rgb
    };
    assert_eq!((mean(4), mean(5), mean(6)), (vec![None], vec![Some([11, 20, 30])], vec![Some([11, 20, 30])]));
    assert_eq!(mean(9), [Some([10, 20, 30])]);
}

#[test]
fn req_cli_039_a_pixel_inside_has_4_beside_it() {
    let small = greys(4, 12, |_| None);
    let inside: Vec<(usize, [usize; 4])> = (0..13).filter_map(|at| Some((at, small.beside(at)?))).collect();
    assert_eq!(inside, [(5, [4, 6, 1, 9]), (6, [5, 7, 2, 10])]);
}

#[test]
fn req_cli_039_a_colour_is_a_part_of_a_commoner_one_when_those_between_are_half_as_common() {
    // A colour takes those within 3 levels in every channel, and fewer than 4 pixels are none.
    let (found, of) = modes_of(&[([10, 10, 10], 20), ([10, 200, 0], 9), ([13, 7, 10], 5), ([90, 90, 90], 4), ([200, 0, 0], 3)]);
    assert_eq!(found, [([10, 10, 10], 25), ([10, 200, 0], 9), ([90, 90, 90], 4)]);
    assert_eq!((of.len(), of.get(&[13, 7, 10])), (4, Some(&0)));
    // From red 50 to 60 and green 50 to 45, with each colour on the way but the first and the last.
    let chain = |count: usize| {
        let way = [[52, 49, 50], [53, 49, 50], [54, 48, 50], [55, 48, 50], [56, 47, 50], [57, 47, 50], [58, 46, 50]];
        let counts: Vec<_> = way.into_iter().map(|rgb| (rgb, count)).chain([([50, 50, 50], 1_000), ([60, 45, 50], 40)]).collect();
        modes_of(&counts).0
    };
    assert_eq!(chain(10), [([50, 50, 50], 1_020)]);
    assert_eq!(chain(9), [([50, 50, 50], 1_018), ([60, 45, 50], 58)]);
    // 11 levels apart is another colour whatever lies between. Here each colour between is rarer by itself, and they are
    // half as common together.
    let apart = |red: u8| {
        let between = [52, 54, 56, 58].into_iter().flat_map(|red| [([red, 49, 50], 10), ([red, 51, 50], 10)]);
        modes_of(&between.chain([([50; 3], 1_000), ([red, 50, 50], 40)]).collect::<Vec<_>>()).0.len()
    };
    assert_eq!((apart(60), apart(61)), (1, 2));
    // No more than 400 are looked at.
    let many: Vec<([u8; 3], usize)> = (0..420).map(|at| ([level(4 * (at / 21)), level(4 * (at % 21)), 0], 4)).collect();
    assert_eq!(modes_of(&many).0.len(), 400);
}

#[test]
fn req_cli_039_a_picture_is_noisy_when_its_flat_pixels_scatter() {
    let found = |of: &dyn Fn(usize) -> u8| {
        let small = greys(50, 1_000, |at| Some(of(at)));
        let (found, noisy) = flats(&small, &[true; 1_000], &mut Budget::DEFAULT.meter()).unwrap();
        (found.iter().map(|one| (one.rgb.r, one.pixels)).collect::<Vec<_>>(), noisy)
    };
    // 2 pixels of 1,000 lie 2 levels off, then 3. 1 level off is no noise.
    assert_eq!(found(&|at| if at < 2 { 102 } else { 100 }), (vec![(100, 1_000.0)], false));
    assert_eq!(found(&|at| if at < 3 { 102 } else { 100 }), (vec![(100, 1_000.0)], true));
    assert_eq!(found(&|at| if at < 400 { 101 } else { 100 }), (vec![(100, 1_000.0)], false));
    // A noisy picture's colour is the mean of its pixels, a clean one's the commonest.
    assert_eq!(found(&|at| if at < 400 { 103 } else { 100 }), (vec![(101, 1_000.0)], true));
}

#[test]
fn req_cli_039_a_noisy_picture_s_colour_needs_a_piece_and_near_another_a_deep_one() {
    // On a grey of 100 a block of another, 4 pixels wide, and noise in the first rows.
    let found = |level: u8, count: usize, wide: usize| {
        let block = |at: usize| (10..10 + wide).contains(&(at % 40)) && at / 40 >= 10 && (at / 40 - 10) * wide + at % 40 - 10 < count;
        let small = greys(40, 1_600, |at| {
            Some(if at < 60 {
                103
            } else if block(at) {
                level
            } else {
                100
            })
        });
        flats(&small, &[true; 1_600], &mut Budget::DEFAULT.meter()).unwrap().0.len()
    };
    assert_eq!((found(118, 12, 4), found(118, 11, 4), found(117, 12, 4)), (2, 1, 1));
    // 17 by 17 pixels are deep enough, and 16 by 17 aren't.
    assert_eq!((found(117, 289, 17), found(117, 272, 16)), (2, 1));
}

#[test]
fn req_cli_039_a_colour_is_deep_where_a_square_of_pixels_lies_nearest_it() {
    let mode = |level: u8, pixels: usize| Mode { at: [level; 3], pixels, sum: [0.0; 3] };
    // 20 × 20 pixels of 50, a border of 90 round `across` by `down` of them, and a pixel in the middle.
    let deep = |across: usize, down: usize, middle: u8, pixels: usize, rival: u8| {
        let small = greys(20, 400, |at| {
            Some(if at == 170 {
                middle
            } else if at % 20 < across && at / 20 < down {
                50
            } else {
                90
            })
        });
        super::deep(&small, &mode(50, pixels), &[mode(50, pixels), mode(rival, 9)], &mut Budget::DEFAULT.meter()).unwrap()
    };
    assert!(deep(17, 17, 50, 144, 200));
    assert!(!deep(16, 17, 50, 144, 200) && !deep(17, 16, 50, 144, 200) && !deep(17, 17, 50, 143, 200));
    // The middle one 10 levels off is still its, one 11 off isn't, nor one nearer another colour up to 20 off.
    assert!(deep(17, 17, 60, 144, 200) && !deep(17, 17, 61, 144, 200));
    assert!(deep(17, 17, 60, 144, 70) && !deep(17, 17, 60, 144, 69));
    // Each pixel is a unit for each 4 modes near, and 2.
    let small = greys(20, 400, |_| Some(90));
    let near: Vec<Mode> = (50..58).map(|level| mode(level, 9)).collect();
    let mut meter = Budget::DEFAULT.meter();
    super::deep(&small, &mode(50, 144), &near, &mut meter).unwrap();
    assert_eq!(Budget::DEFAULT.max_work - meter.work_left(), 1_600);
    // A transparent pixel is nobody's.
    let clear = greys(20, 400, |at| (at != 170).then_some(50));
    assert!(!super::deep(&clear, &mode(50, 144), &[], &mut Budget::DEFAULT.meter()).unwrap());
}

#[test]
fn req_cli_039_a_piece_is_pixels_side_by_side() {
    // Of label 0 a piece of 5 and one of 2 aslant from it, and of label 1 one of 3.
    let map = b".......\
                .000.1.\
                .00..1.\
                ...0.1.\
                ...0...\
                .......";
    let label = |at: usize| map.get(at).filter(|place| place.is_ascii_digit()).map(|digit| usize::from(digit - b'0'));
    let small = greys(7, 42, |_| Some(0));
    assert_eq!(pieces(&small, &label, 3, &mut Budget::DEFAULT.meter()).unwrap(), [5, 3, 0]);
}

#[test]
fn req_cli_039_a_pixel_is_explained_by_a_blend_of_2_colours_one_of_them_beside_it() {
    let [light, blue, red] = split([200.0, 30.0, 40.0]);
    assert!(near(light, 81.97) && near(blue, -23.685_101_580) && near(red, 84.186_875_892));
    assert_eq!(less([5.0, 7.0, 11.0], [3.0, 2.0, 4.0]), [2.0, 5.0, 7.0]);
    assert!(near(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0));
    let known = known(&[[240, 230, 200], [30, 60, 140], [180, 40, 30]]);
    for (rgb, beside, far, off) in [
        ([120, 140, 170], 1, 0.0, 4.409_826_359),
        ([10, 20, 90], 3, 0.0, 8.819_652_718),
        ([10, 20, 90], 1, 0.0, 36.249_301_704),
        ([10, 20, 90], 1, 0.15, 13.144_971_779),
        ([255, 255, 215], 3, 0.0, 7.349_710_598),
        ([100, 200, 60], 1, 0.0, 83.053_308_209),
        ([100, 200, 60], 7, 0.0, 70.241_686_717),
        ([200, 120, 90], 1, 0.0, 7.254_224_589),
        ([90, 45, 110], 2, 0.0, 11.881_476_628),
        ([235, 30, 10], 5, 0.0, 30.782_203_357),
        ([60, 10, 10], 4, 0.15, 36.866_461_975),
        ([0, 0, 250], 2, 0.15, 100.448_313_472),
        ([36, 66, 150], 1, 0.15, 0.783_969_130),
        ([215, 38, 5], 6, 0.0, 2.092_425_860),
        ([215, 38, 5], 4, 0.0, 38.203_837_367),
    ] {
        let rest = rest(split(channels(rgb)), beside, &known, far);
        assert!(near(rest, off), "{rgb:?} {beside}: {rest}");
    }
    // Of one colour alone, how far from it.
    assert!(near(rest(split([240.0, 230.0, 200.0]), 1, &known[..1], 0.0), 0.0));
}

#[test]
fn req_cli_039_a_colour_reaches_as_far_across_as_down_and_not_round_a_side() {
    let one = |at: usize, reach: usize| {
        let bits: Vec<u32> = (0..35).map(|place| u32::from(place == at) * 2 + 4 * u32::from(place == 34)).collect();
        spread(&bits, 7, reach).iter().enumerate().filter(|(_, bits)| *bits & 2 != 0).map(|(at, _)| at).collect::<Vec<_>>()
    };
    assert_eq!(one(16, 1), [8, 9, 10, 15, 16, 17, 22, 23, 24]);
    assert_eq!(one(6, 1), [5, 6, 12, 13]);
    assert_eq!(one(28, 2), [14, 15, 16, 21, 22, 23, 28, 29, 30]);
    // 2 colours in reach are both there.
    let bits: Vec<u32> = (0..3).map(|bit| 1 << bit).collect();
    assert_eq!(spread(&bits, 3, 1), [3, 7, 6]);
}

#[test]
fn req_cli_039_a_pixel_that_is_not_flat_knows_the_colours_beside_it() {
    // One row of interest in 13 × 5 pixels. The flat ones, at 0, 3, 5 and 7 across, are of 3 colours. Each other is a grey
    // of its own.
    let flat = |at: usize| matches!(at, 26 | 29 | 31 | 33);
    let small = Small {
        width: 13,
        height: 5,
        rgb: (0..65)
            .map(|at| match at {
                26 | 29 => Some([200, 12, 12]),
                31 => Some([12; 3]),
                33 => Some([0, 0, 200]),
                38 => None,
                _ => Some([100 + level(at); 3]),
            })
            .collect(),
    };
    let known = known(&[[255, 0, 0], [10, 10, 10], [0, 0, 200]]);
    let flat: Vec<bool> = (0..65).map(flat).collect();
    let edges = edges(&small, &flat, &known, &mut Budget::DEFAULT.meter()).unwrap();
    let row = |row: u8| {
        let place = |edge: &Edge| rounded(edge.is.rgb).r - 100;
        let of = |edge: &&Edge| place(edge) / 13 == row;
        edges.iter().filter(of).map(|edge| (place(edge) % 13, edge.beside, edge.asks)).collect::<Vec<_>>()
    };
    // None at a side, nor within 2 of the transparent one at 12. Where 3 meet none asks.
    let across = [(1, 3, true), (2, 3, true), (4, 7, false), (6, 7, false), (8, 6, true), (9, 6, true)];
    assert_eq!(row(2), across);
    assert_eq!((row(0).len(), row(1).len(), row(4).len()), (0, 9, 0));
    // With none beside it, any may be.
    let alone = super::edges(&small, &[false; 65], &known, &mut Budget::DEFAULT.meter()).unwrap();
    assert!(alone.len() == 27 && alone.iter().all(|edge| edge.beside == 7 && edge.asks));
}

/// Pixels, each on one of 2 grounds, and what they ask.
fn asking(pixels: &[([u8; 3], u32)]) -> (Vec<Edge>, Vec<Known>) {
    let edge = |(rgb, beside): &([u8; 3], u32)| Edge { is: Known::of(channels(*rgb)), beside: *beside, asks: true };
    (pixels.iter().map(edge).collect(), known(&[[200, 200, 200], [20, 30, 40]]))
}

#[test]
fn req_cli_039_the_colour_that_explains_most_is_given_by_the_pixels_nearest_it() {
    let (mut edges, flats) = asking(&[
        ([180, 164, 200], 1),
        ([150, 102, 199], 1),
        ([110, 20, 201], 1),
        ([104, 8, 196], 1),
        ([102, 3, 205], 1),
        ([52, 24, 104], 2),
        ([90, 4, 180], 2),
        ([200, 120, 60], 1),
        ([190, 140, 90], 1),
        ([99, 1, 198], 1),
        ([131, 70, 193], 1),
    ]);
    let asks = super::asks(&edges, &flats);
    // The furthest from its ground first: the ground is the nearer of those beside it.
    assert_eq!(asks.iter().map(|ask| ask.edge).collect::<Vec<_>>(), [9, 4, 3, 2, 7, 6, 10, 8, 1, 5, 0]);
    let mut meter = Budget::DEFAULT.meter();
    let before = meter.work_left();
    let (rgb, covered, on) = best(&edges, &asks, 14.0, &mut meter).unwrap().unwrap();
    assert_eq!((rgb, on), ([102.0, 3.0, 205.0], vec![9, 4, 3, 2, 6, 10, 1, 5, 0]));
    assert!(near(covered, 6.479_802_499), "{covered}");
    // 10 cells of colours, each tried on 11 pixels.
    assert_eq!(before - meter.work_left(), 110);
    // One that lies on either takes the nearer, and one that doesn't ask isn't there.
    edges[5].beside = 3;
    edges[0].asks = false;
    let asks = super::asks(&edges, &flats);
    assert_eq!((asks.len(), asks.iter().find(|ask| ask.edge == 5).unwrap().ground), (10, [20.0, 30.0, 40.0]));
    assert!(best(&edges, &[], 14.0, &mut meter).unwrap().is_none());
    // Of 2 that explain as much, the first by its red, green and blue.
    let (edges, flats) = asking(&[([255, 0, 0], 1), ([0, 0, 255], 1)]);
    assert_eq!(best(&edges, &super::asks(&edges, &flats), 14.0, &mut meter).unwrap(), Some(([0.0, 0.0, 255.0], 1.0, vec![1])));
}

#[test]
fn req_cli_039_a_thin_line_s_colour_covers_enough_and_explains_what_swings_past_it() {
    // On a flat black pixels of other greys that aren't flat, 4 rows apart.
    let lines = |side: usize, greys: &[(u8, usize)]| {
        let mut levels = vec![0; side * side];
        let mut places = (4..side - 4).step_by(4).flat_map(|row| (4..side - 4).map(move |column| row * side + column));
        for (level, count) in greys {
            for at in places.by_ref().take(*count) {
                levels[at] = *level;
            }
        }
        let small = Small { width: side, height: side, rgb: levels.iter().map(|level| Some([*level; 3])).collect() };
        let flat: Vec<bool> = levels.iter().map(|level| *level == 0).collect();
        let found = [Found { rgb: Rgb { r: 0, g: 0, b: 0 }, pixels: 1.0 }];
        let lines = thin(&small, &flat, &found, false, &mut Budget::DEFAULT.meter()).unwrap();
        lines.iter().map(|one| (one.rgb.r, one.pixels)).collect::<Vec<_>>()
    };
    // 12 pixels in a small picture, and 0.02 % of a large one: 32 of 160,000.
    assert_eq!((lines(60, &[(180, 11)]), lines(60, &[(180, 12)])), (vec![], vec![(180, 12.0)]));
    assert_eq!((lines(400, &[(180, 31)]), lines(400, &[(180, 32)])), (vec![], vec![(180, 32.0)]));
    // An edge that swings past the line's colour by a quarter of the step is the line's.
    assert_eq!(lines(60, &[(180, 100), (224, 15)]), [(180, 100.0)]);
    assert_eq!(lines(60, &[(180, 100), (250, 15)]), [(180, 100.0), (250, 15.0)]);
}

#[test]
fn req_cli_039_of_many_colours_wider_cells_are_tried() {
    let work = |more: usize| {
        let pixels: Vec<([u8; 3], u32)> =
            (0..400 + more).map(|at| ([level(12 * (at % 20)), level(12 * (at / 20 % 20)), 250 * u8::from(at == 400)], 1)).collect();
        let (edges, flats) = asking(&pixels);
        let mut meter = Budget::DEFAULT.meter();
        let before = meter.work_left();
        best(&edges, &super::asks(&edges, &flats), 14.0, &mut meter).unwrap();
        before - meter.work_left()
    };
    assert_eq!((work(0), work(1)), (400 * 400, 101 * 401));
}

#[test]
fn req_cli_039_the_work_is_charged_for_every_step() {
    let work = |rgba: &[u8]| {
        let mut meter = Budget::DEFAULT.meter();
        own(Pixels { width: 120, height: 120, rgba }, &mut meter).unwrap();
        Budget::DEFAULT.max_work - meter.work_left()
    };
    let line = |x: f64, y: f64| (y - 20.0 - 0.3 * x).abs() < 0.8;
    let clean = drawn(120, |x, y| {
        if line(x, y) {
            [190, 40, 60]
        } else if y > 100.0 {
            TEAL
        } else {
            WHITE
        }
    });
    assert_eq!(work(&clean), 171_542);
    // Beside a grey 15 levels off, which lies deep, one that doesn't, and noise.
    let level = |at: usize| match (at % 120, at / 120) {
        (x, 90..) => 160 + 3 * u8::from(x.is_multiple_of(2)),
        (30..60, 20..60) => 75,
        (80..86, 20..60) => 48,
        _ => 60,
    };
    let noisy: Vec<u8> = (0..14_400).flat_map(|at| [[level(at); 3].as_slice(), &[255]].concat()).collect();
    assert_eq!(work(&noisy), 269_183);
    assert_eq!(found(120, &noisy), [[60; 3], [162; 3], [75; 3]]);
}
