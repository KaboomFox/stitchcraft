//! Cases of the texture of thread taken out, on small sheets.

use stitchcraft_core::Budget;

use super::*;

/// The sheet of `rgb` in rows of `width`, 4 pixels to the millimetre.
fn sheet(width: usize, rgb: Vec<Option<Rgb>>) -> Sheet {
    Sheet::new(width, 4.0, rgb)
}

/// A grey.
fn grey(of: u8) -> Option<Rgb> {
    Some(Rgb::new(of, of, of))
}

/// Whether each of `own` is within a hundred-thousandth of that of `of`.
fn near(own: &[f64], of: &[f64]) -> bool {
    own.len() == of.len() && own.iter().zip(of).all(|(own, of)| (own - of).abs() < 1e-5)
}

#[test]
fn req_cli_059_the_pixels_round_one_stop_at_the_picture_s_sides_and_leave_out_clear_ones() {
    let mut rgb: Vec<Option<Rgb>> = (0..20).map(grey).collect();
    rgb[6] = None;
    let of = |at: usize, reach: usize| round(&rgb, 5, at, reach).map(|(x, y, one)| (x, y, one.r)).collect::<Vec<_>>();
    assert_eq!(of(0, 1), [(0, 0, 0), (1, 0, 1), (0, 1, 5)]);
    assert_eq!(of(19, 1), [(1, 1, 13), (0, 1, 14), (1, 0, 18), (0, 0, 19)]);
    assert_eq!(of(12, 1), [(0, 1, 7), (1, 1, 8), (1, 0, 11), (0, 0, 12), (1, 0, 13), (1, 1, 16), (0, 1, 17), (1, 1, 18)]);
    assert_eq!(of(10, 9).len(), 19);
}

#[test]
fn req_cli_059_the_middle_value_drops_a_bright_pixel_and_keeps_an_edge() {
    // Dark to the left of light, with a white pixel in the dark, a clear one, and a colour of its own in each channel.
    let mut rgb: Vec<Option<Rgb>> = (0..72).map(|at| Some(if at % 9 < 5 { Rgb::new(20, 30, 40) } else { Rgb::new(200, 190, 180) })).collect();
    rgb[2 * 9 + 2] = grey(255);
    rgb[4 * 9 + 7] = None;
    let evened = middles(&rgb, 9);
    for (at, own) in evened.iter().enumerate() {
        let want = if at % 9 < 5 { Rgb::new(20, 30, 40) } else { Rgb::new(200, 190, 180) };
        assert_eq!(*own, (at != 43).then_some(want), "{at}");
    }
}

#[test]
fn req_cli_059_the_mean_is_of_what_lies_near_and_looks_alike() {
    // 9 pixels in a row: 7 greys near 100 and 2 whites.
    let line = [100, 104, 96, 100, 110, 100, 90, 255, 255].map(grey);
    let mean = |unlike: f64| means(&line, 9, unlike).into_iter().map(|rgb| rgb.map_or(0, |rgb| rgb.r)).collect::<Vec<u8>>();
    assert_eq!([mean(28.0), mean(200.0)], [[101, 102, 100, 100, 103, 100, 95, 255, 255], [101, 101, 101, 101, 103, 103, 102, 242, 246]]);
    let coloured = [Some(Rgb::new(100, 50, 10)), None, Some(Rgb::new(110, 54, 40)), Some(Rgb::new(100, 90, 10))];
    let want = [Some(Rgb::new(102, 59, 15)), None, Some(Rgb::new(108, 54, 33)), Some(Rgb::new(100, 80, 11))];
    assert_eq!(means(&coloured, 2, 28.0), want);
}

#[test]
fn req_cli_059_the_texture_goes_and_an_edge_stays() {
    // Stripes of thread 12 levels either way, beside a lighter thread with the same.
    let stripe = |at: usize| if (at % 24 + at / 24).is_multiple_of(3) { 12 } else { 0 };
    let rgb = (0..24 * 20).map(|at| if at % 24 < 12 { grey(60 + stripe(at)) } else { grey(200 - stripe(at)) }).collect();
    let mut meter = Budget::DEFAULT.meter();
    let evened = evened(&sheet(24, rgb), &mut meter).unwrap();
    let row: Vec<u8> = (0..24).map(|x| evened.rgb(10 * 24 + x).map_or(0, |rgb| rgb.r)).collect();
    assert!(row[..12].iter().all(|own| (58..68).contains(own)) && row[12..].iter().all(|own| (192..202).contains(own)), "{row:?}");
    assert_eq!((evened.width, evened.height, evened.per_mm), (24, 20, 4.0));
    let few = |work: u64| super::evened(&evened, &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([few(480 * (75 + 2 * 61)), few(480 * (75 + 2 * 61) - 1)], [true, false]);
}

#[test]
fn req_cli_059_steepness_is_how_much_the_colour_changes_from_one_pixel_to_the_next() {
    let steep = |width: usize, rgb: Vec<Option<Rgb>>| steepness(&sheet(width, rgb), &mut Budget::DEFAULT.meter()).unwrap();
    // Flat, but for a clear pixel, which counts as the one it is asked for.
    let mut flat = vec![grey(80); 20];
    flat[7] = None;
    assert!(near(&steep(5, flat), &[0.0; 20]));
    // A step down the middle of 6 by 4, and the same turned on its side.
    let step = |at: usize| grey(if at < 3 { 0 } else { 255 });
    let own = steep(6, (0..24).map(|at| step(at % 6)).collect());
    assert!(near(&own, &[0.0, 0.0, 50.0, 50.0, 0.0, 0.0].repeat(4)), "{own:?}");
    let turned = steep(4, (0..24).map(|at| step(at / 4)).collect());
    assert!(near(&turned, &[[0.0; 4], [0.0; 4], [50.0; 4], [50.0; 4], [0.0; 4], [0.0; 4]].concat()), "{turned:?}");
    // A white pixel by itself: half as steep beside it as 2 rows of it, a quarter at its corners.
    let one = steep(5, (0..25).map(|at| if at == 12 { grey(255) } else { grey(0) }).collect());
    let corner = 12.5 * 2f64.sqrt();
    let want = [[0.0; 5], [0.0, corner, 25.0, corner, 0.0], [0.0, 25.0, 0.0, 25.0, 0.0], [0.0, corner, 25.0, corner, 0.0], [0.0; 5]].concat();
    assert!(near(&one, &want), "{one:?}");
    let few = |work: u64| steepness(&sheet(5, vec![grey(0); 20]), &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([few(360), few(359)], [true, false]);
}

#[test]
fn req_cli_059_the_mean_of_a_square_counts_what_is_weighed() {
    let values: Vec<f64> = (0..12).map(f64::from).collect();
    let mut weights = vec![1.0; 12];
    // By hand: 4 across and 3 down.
    let want = [2.5, 3.0, 4.0, 4.5, 4.5, 5.0, 6.0, 6.5, 6.5, 7.0, 8.0, 8.5];
    assert!(near(&boxed(&values, &weights, 4, 1), &want));
    (weights[0], weights[5]) = (0.0, 0.0);
    let own = boxed(&values, &weights, 4, 1);
    assert!(near(&own[..2], &[(1.0 + 4.0) / 2.0, (1.0 + 2.0 + 4.0 + 6.0) / 4.0]), "{own:?}");
    assert!(near(&boxed(&values, &[0.0; 12], 4, 1), &[0.0; 12]));
    assert!(near(&boxed(&values, &[1.0; 12], 4, 5), &[5.5; 12]));
    assert!(boxed(&[], &[], 0, 2).is_empty());
}

#[test]
fn req_cli_059_millimetres_are_whole_pixels_and_1_at_the_least() {
    let sheet = sheet(1, vec![None]);
    assert_eq!([0.5, 0.6, 0.65, 0.01].map(|mm| steps(&sheet, mm)), [2, 2, 3, 1]);
}
