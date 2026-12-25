//! Cases of a flat drawing's own colours (`REQ-CLI-039`, `REQ-CLI-040`), on pictures drawn here with soft edges, and as
//! JPEG files.

use stitchcraft_core::Budget;

use super::*;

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
    // More kept than asked for all stay.
    assert_eq!(fewer(all, 1, &kept).len(), 2);
}

#[test]
fn req_cli_039_finding_the_colours_stops_when_the_work_runs_out() {
    let rgba = drawn(120, |x, y| if disc(x, y, 40.0) { TEAL } else { WHITE });
    let of = |max_work: u64| own(Pixels { width: 120, height: 120, rgba: &rgba }, &mut Budget { max_work, ..Budget::DEFAULT }.meter());
    assert!(of(1_000).is_err() && of(20_000).is_err() && of(10_000_000).is_ok());
}
