use stitchcraft_core::Budget;

use super::*;

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

/// The work that `run` charges.
fn work<T>(run: impl FnOnce(&mut Meter) -> Result<T, Exhausted>) -> u64 {
    let mut meter = meter();
    run(&mut meter).unwrap();
    Budget::DEFAULT.max_work - meter.work_left()
}

fn grey(code: u8) -> Rgb {
    Rgb::new(code, code, code)
}

/// A sheet `width` × `height` pixels, 4 to the millimetre, each pixel the grey `at` gives its place; nothing where it gives none.
fn sheet([width, height]: [usize; 2], mut at: impl FnMut(usize, usize) -> Option<u8>) -> Sheet {
    let greys = (0..width * height).map(|place| at(place % width, place / width).map(grey)).collect();
    Sheet::new(width, 4.0, greys)
}

/// Whether the pixel `x`, `y` lies within `reach` pixels of `middle`.
fn within([x, y]: [usize; 2], middle: [usize; 2], reach: f64) -> bool {
    let [across, down] = [x.abs_diff(middle[0]), y.abs_diff(middle[1])].map(number);
    (across * across + down * down).sqrt() <= reach
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-9, "{got} for {want}");
}

/// The spots of `sheet`, each its middle and radius.
fn spots(sheet: &Sheet) -> Vec<([usize; 2], f64)> {
    Spots::of(sheet, &mut meter()).unwrap().0.iter().map(|(spot, _)| (spot.middle, spot.mm())).collect()
}

#[test]
fn req_cli_043_a_map_of_the_subject_lies_on_the_photo_s_pixels() {
    // 2 places across a photo of 4 pixels: straight lines between their middles.
    let mask = Mask { width: 2, height: 1, alpha: vec![0, 255] };
    let on = mask.on(&sheet([4, 1], |_, _| Some(9)), &mut meter()).unwrap();
    for (got, want) in on.iter().zip([0.0, 64.0, 191.0, 255.0]) {
        close(*got, want / 255.0);
    }
    assert_eq!(on.len(), 4);
    // More places than pixels are averaged, and a transparent pixel of the photo has its share too.
    let mask = Mask { width: 4, height: 2, alpha: vec![255, 255, 0, 0, 255, 255, 0, 0] };
    let on = mask.on(&sheet([2, 1], |x, _| (x > 0).then_some(9)), &mut meter()).unwrap();
    assert!(on.len() == 2 && on[0] > 0.8 && on[1] < 0.2, "{on:?}");
}

#[test]
fn req_cli_043_a_place_beside_another_is_held_to_the_picture() {
    let at = [(5, 0.4), (5, 0.5), (5, -0.5), (5, -0.6), (0, -7.0), (9, 0.5), (9, 40.0)].map(|(at, away)| beside(at, away, 10));
    assert_eq!(at, [5, 6, 5, 4, 0, 9, 9]);
    assert_eq!(beside(3, 1.0, 0), 0);
}

#[test]
fn req_cli_043_a_spot_differs_from_what_is_round_it_on_every_side_and_an_edge_or_a_line_doesn_t() {
    let ground = |x: usize, y: usize| 120 + u8::try_from((x * 7 + y * 13) % 3).unwrap();
    // A dark disc 1.5 mm to each side.
    let dots = sheet([80, 60], |x, y| Some(if within([x, y], [30, 24], 6.0) { 20 } else { ground(x, y) }));
    let [(middle, mm), ..] = spots(&dots)[..] else { panic!("no spot") };
    assert!(within(middle, [30, 24], 1.0) && (1.0..=1.5).contains(&mm), "{middle:?} {mm}");
    // Nothing else is one, and neither is a line as wide or an edge as strong.
    assert!(spots(&dots).iter().all(|(at, _)| within(*at, [30, 24], 14.0)), "{:?}", spots(&dots));
    assert_eq!(spots(&sheet([80, 60], |x, y| Some(if x.abs_diff(40) <= 6 { 20 } else { ground(x, y) }))), []);
    assert_eq!(spots(&sheet([80, 60], |x, y| Some(if x + y < 60 { 20 } else { ground(x, y) }))), []);
    assert_eq!(spots(&sheet([80, 60], |x, y| Some(ground(x, y)))), []);
    // Under a transparent pixel there is none.
    assert_eq!(spots(&sheet([80, 60], |x, y| (!within([x, y], [30, 24], 9.0)).then(|| ground(x, y)))), []);
}

#[test]
fn req_cli_043_a_spot_as_strong_in_the_dark_counts_more() {
    // A pixel 10 lighter than all round it, on black, on a middle grey and on white: 10 over .5, over 1.5 and over 2.5.
    let strong = |light: f64| {
        let one = sheet([31, 31], |_, _| Some(0));
        let at = 15 * 31 + 15;
        let soft: Vec<Colour> = (0..31 * 31).map(|here| [if here == at { light + 10.0 } else { light }, 0.0, 0.0]).collect();
        strength(&one, (&soft, &vec![[light, 0.0, 0.0]; 31 * 31]), 0, at)
    };
    for (light, want) in [(0.0, 20.0), (50.0, 10.0 / 1.5), (100.0, 4.0)] {
        close(strong(light), want);
    }
    // The least of the 8 steps counts, whichever way it lies: 4.48 pixels away, or 3.17 across and down on a slant.
    let one = sheet([31, 31], |_, _| Some(0));
    for [across, down] in [[4, 0], [3, 3], [0, 4], [-3, 3], [-4, 0], [-3, -3], [0, -4], [3, -3]] {
        let there = [across, down].map(|away: isize| 15_usize.checked_add_signed(away).unwrap());
        // 10 lighter than all round it, and 6 lighter than what lies that way.
        let light = |here: [usize; 2]| if here == [15, 15] { 10.0 } else { f64::from(u8::from(within(here, there, 1.0))) * 4.0 };
        let soft: Vec<Colour> = (0..31 * 31).map(|here| [light([here % 31, here / 31]), 0.0, 0.0]).collect();
        close(strength(&one, (&soft, &vec![[50.0, 0.0, 0.0]; 31 * 31]), 0, 15 * 31 + 15), 6.0 / 1.5);
    }
}

#[test]
fn req_cli_043_a_spot_is_the_strongest_place_near_it() {
    let strong = [1.0, 5.0, 2.0, 5.0, 1.0, 1.0, 1.0, 6.0];
    let is = |at: usize, near: usize| is_peak(&strong, 4, [at % 4, at / 4], near, &mut meter()).unwrap();
    // 4 across and 2 down. Of 2 as strong both are, and a stronger one hides those within its reach alone, on a slant too.
    assert_eq!([is(1, 1), is(3, 1), is(1, 2), is(7, 9), is(0, 1), is(2, 1)], [true, false, false, true, false, false]);
    assert!(is_peak(&[5.0, 1.0, 5.0], 3, [0, 0], 2, &mut meter()).unwrap() && is_peak(&[5.0, 1.0, 5.0], 3, [2, 0], 2, &mut meter()).unwrap());
    // One of 4 is none, and costs nothing to pass over.
    assert!(!is_peak(&[4.0], 1, [0, 0], 1, &mut meter()).unwrap() && is_peak(&[4.1], 1, [0, 0], 1, &mut meter()).unwrap());
    assert_eq!((work(|meter| is_peak(&strong, 4, [1, 0], 2, meter)), work(|meter| is_peak(&strong, 4, [0, 0], 2, meter))), (25, 0));
}

#[test]
fn req_cli_043_the_60_clearest_spots_count_none_on_another() {
    // 80 dots in rows, darker one after another, each 1 mm to a side and 5 mm from the next.
    let dot = |x: usize, y: usize| within([x % 20, y % 20], [10, 10], 4.0).then(|| u8::try_from(90 - (y / 20 * 10 + x / 20)).unwrap());
    let sheet = sheet([200, 160], |x, y| Some(dot(x, y).unwrap_or(200)));
    let found = spots(&sheet);
    assert_eq!(found.len(), 60);
    let place = |[x, y]: [usize; 2]| y / 20 * 10 + x / 20;
    // The darkest come first and the 20 lightest are left out. Every dot is one spot.
    let mut places: Vec<usize> = found.iter().map(|(at, _)| place(*at)).collect();
    assert_eq!(places[0], 79, "{places:?}");
    places.sort_unstable();
    places.dedup();
    assert_eq!(places, (20..80).collect::<Vec<_>>());
}

#[test]
fn req_cli_043_a_spot_within_the_larger_radius_of_a_clearer_one_is_none() {
    // At 4 pixels to the millimetre: a radius of 1 mm is 4 pixels, and one of 1.5 mm is 6.
    let spot = |x: usize, y: usize, radius: usize, strong: f64| (Spot { middle: [x, y], radius, strong }, [[0.0; 3]; 8]);
    let left = |found: Vec<(Spot, [Colour; 8])>| -> Vec<f64> {
        Spots::clearest(found, 4.0, &mut meter()).unwrap().0.iter().map(|(spot, _)| spot.strong).collect()
    };
    assert_eq!(left(vec![spot(14, 10, 1, 5.0), spot(10, 10, 1, 6.0), spot(10, 15, 1, 7.0)]), [7.0, 6.0]);
    assert_eq!(left(vec![spot(10, 10, 2, 6.0), spot(15, 10, 0, 5.0), spot(17, 10, 0, 4.5)]), [6.0, 4.5]);
    assert_eq!(left(vec![spot(10, 10, 0, 6.0), spot(15, 10, 2, 5.0), spot(13, 13, 1, 4.5)]), [6.0, 4.5]);
}

#[test]
fn req_cli_043_both_tests_hold_up_to_their_bounds() {
    assert_eq!([[0.01, 0.1], [0.0101, 0.0], [0.0, 0.101], [0.5, 0.5]].map(colours_hold), [true, false, false, false]);
    assert_eq!([0.5, 0.499, -3.0, 9.0].map(spots_hold), [true, false, false, true]);
    assert_eq!([12.0, 12.1, -20.0].map(is_far), [false, true, false]);
}

/// 2 spots, the first of radius 1 mm at `[20, 20]` and the second of 0.7 mm at `[23, 20]`, on 40 × 30 pixels.
fn pair() -> (Spots, Sheet) {
    let spot = |middle, radius| (Spot { middle, radius, strong: 9.0 }, [[10.0, 0.0, 0.0]; 8]);
    (Spots(vec![spot([20, 20], 1), spot([23, 20], 0)]), sheet([40, 30], |_, _| Some(100)))
}

#[test]
fn req_cli_043_a_spot_weighs_whole_to_its_radius_and_no_more_past_1_8_of_it() {
    let (two, sheet) = pair();
    let one = Spots(two.0[..1].to_vec());
    let weights = |spots: &Spots| spots.weights(&sheet, &mut meter()).unwrap();
    let at = |weights: &[f64], x: usize, y: usize| weights[y * 40 + x];
    let alone = weights(&one);
    // 4 pixels are its radius: whole to 4, a quarter less at 4.8 and none from 7.2 on.
    for (x, y, want) in
        [(20, 20, 1.0), (24, 20, 1.0), (20, 16, 1.0), (25, 20, 0.6875), (20, 26, 0.375), (13, 20, 0.0625), (12, 20, 0.0), (20, 28, 0.0)]
    {
        close(at(&alone, x, y), want);
    }
    close(at(&alone, 23, 24), 0.6875);
    // The second weighs a 60th less, and where both lie the more counts.
    let both = weights(&two);
    close(at(&both, 26, 20), (1.8 - 3.0 / 2.8) / 0.8 * 59.0 / 60.0);
    close(at(&both, 24, 20), 1.0);
    // One at a corner is held to the sheet.
    let corner = Spots(vec![(Spot { middle: [0, 29], radius: 1, strong: 9.0 }, [[0.0; 3]; 8])]);
    let there = weights(&corner);
    assert!(at(&there, 0, 29) == 1.0 && at(&there, 7, 29) > 0.0 && at(&there, 39, 28) == 0.0 && there.len() == 1200);
    // The clearest costs a unit for each pixel of the square it reaches.
    assert_eq!(work(|meter| one.weights(&sheet, meter)), 15 * 15);
}

#[test]
fn req_cli_043_a_picture_shows_the_part_of_a_step_that_goes_the_photo_s_way() {
    let own = [10.0, 0.0, -5.0];
    let shown =
        [[10.0, 0.0, -5.0], [5.0, 0.0, -2.5], [0.0, 7.0, 0.0], [-10.0, 0.0, 5.0], [90.0, 0.0, -9.0], [0.0; 3]].map(|step| part_shown(own, step));
    for (got, want) in shown.into_iter().zip([1.0, 0.5, 0.0, -0.5, 1.0, 0.0]) {
        close(got, want);
    }
    // Each part of a colour counts, and a step next to nothing counts for next to nothing.
    close(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
    close(part_shown([1e-5, 0.0, 0.0], [1e-5, 0.0, 0.0]), 1.0 / 11.0);
    // A step the photo doesn't have is shown by no picture.
    assert_eq!(part_shown([0.0; 3], [5.0; 3]), 0.0);
}

#[test]
fn req_cli_043_the_spots_shown_count_by_how_much_they_are_the_subject() {
    let photo = sheet([80, 60], |x, y| Some(if within([x, y], [30, 24], 6.0) { 20 } else { 120 }));
    let spots = Spots::of(&photo, &mut meter()).unwrap();
    let first = Spots(spots.0[..1].to_vec());
    let [x, y] = spots.0[0].0.middle;
    let mut subject = vec![0.0; 80 * 60];
    subject[y * 80 + x] = 0.5;
    let shown = |picture: &Sheet| first.shown(picture, &subject, &mut meter()).unwrap();
    // The photo itself shows it whole, one without it not at all, and one with it in reverse less than that.
    assert!((shown(&photo) - 0.5).abs() < 1e-6, "{}", shown(&photo));
    assert!(shown(&sheet([80, 60], |_, _| Some(120))).abs() < 1e-9);
    close(shown(&sheet([80, 60], |x, y| Some(if within([x, y], [30, 24], 6.0) { 240 } else { 120 }))), -0.25);
}

#[test]
fn req_cli_043_few_places_may_be_served_by_a_colour_far_worse_than_before() {
    // 10 pixels in a row, 8 light and 2 dark, far apart; the 5 to the left are the subject, one of them by half.
    let photo = Sheet::new(10, 1.0, (0..10).map(|x| Some(grey(if x == 4 || x == 9 { 0 } else { 200 }))).collect());
    let subject = [1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0];
    let worse = |first: &[Rgb], second: &[Rgb]| far_worse(&photo, &subject, [first, second], &mut meter()).unwrap();
    let both = [grey(0), grey(200)];
    assert_eq!(worse(&both, &both), [0.0; 2]);
    assert_eq!(worse(&[grey(200)], &both), [0.0; 2]);
    let [in_subject, in_background] = worse(&both, &[grey(200)]);
    close(in_subject, 0.5 / 4.5);
    close(in_background, 1.5 / 5.5);
    // Up to 12 further off isn't far. 30 levels at black are 11 of lightness, and 34 are 13.
    let near = |code: u8| colour(grey(code))[0];
    assert!(near(29) < 12.0 && near(33) > 12.0);
    assert_eq!(worse(&both, &[grey(29), grey(200)]), [0.0; 2]);
    assert!(worse(&both, &[grey(33), grey(200)])[0] > 0.1);
    // Of less than a pixel no more than that is worse, and a transparent pixel counts for nothing.
    let part =
        |subject: f64| far_worse(&Sheet::new(2, 4.0, vec![Some(grey(0)), None]), &[subject, 1.0], [&both, &[grey(200)]], &mut meter()).unwrap();
    assert_eq!((part(0.25), part(1.0)), ([0.25, 0.75], [1.0, 0.0]));
}
