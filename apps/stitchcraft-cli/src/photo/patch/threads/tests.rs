//! Cases of the threads of a patch told from the light on them, in colours by their numbers.

use stitchcraft_core::{Budget, Mm};

use super::*;
use crate::photo::{Laying, Named};

/// Navy and gold thread, in good light.
const NAVY: Colour = [22.0, 14.0, -38.0];
const GOLD: Colour = [70.0, 12.0, 62.0];

/// `colour` in `light`.
fn lit([l, a, b]: Colour, light: f64) -> Colour {
    [(l + BLACK) * light - BLACK, a * light, b * light]
}

/// `count` flat places of each of `colours`.
fn places(colours: &[(Colour, usize)]) -> Vec<(Colour, f64)> {
    colours.iter().flat_map(|(colour, count)| vec![(*colour, 1.0); *count]).collect()
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

#[test]
fn req_cli_061_light_counts_little_and_another_colour_in_full() {
    let gold = Tone::of(GOLD);
    let off = |colour: Colour| (gold.off(colour) * 1e4).round() / 1e4;
    // The same thread, in a little less light, half as much, less than half, and more.
    assert_eq!([1.0, 0.85, 0.6, 0.4, 1.3, 1.6].map(|light| off(lit(GOLD, light))), [0.0, 0.9603, 6.8949, 13.6523, 3.7328, 23.5082]);
    // Paler by its shine, redder, and navy.
    assert_eq!([[78.0, 7.0, 40.0], [70.0, 30.0, 58.0], NAVY].map(off), [16.4265, 18.4345, 40.7845]);
    // A grey has no hue to shine along, and one of some strength has a little.
    let pale = |colour: Colour, own: Colour| (Tone::of(colour).miss(own, 0.0, 0.0) * 1e4).round() / 1e4;
    assert_eq!(
        [pale([60.0, 12.0, 9.0], [60.0, 4.0, 3.0]), pale([60.0, 24.0, 18.0], [60.0, 8.0, 6.0]), pale([60.0, 40.0, 30.0], [60.0, 16.0, 12.0])],
        [96.2641, 196.5593, 300.3193]
    );
    // By the weight of a change of light, and what is free of it.
    assert_eq!(
        [(0.8, 0.0), (0.3, 0.2), (0.0, 0.0)].map(|(weight, free)| (gold.miss(lit(GOLD, 0.7), weight, free) * 1e4).round() / 1e4),
        [659.4068, 13.934, 3.6884]
    );
}

#[test]
fn req_cli_061_shade_leaves_a_thread_less_rich_and_so_does_shine() {
    assert!(richness(GOLD) > richness(lit(GOLD, 0.8)) && richness(GOLD) > richness([80.0, 9.0, 48.0]));
    assert!((richness(GOLD) - (12.0 * 12.0 + 62.0 * 62.0) / 86.0).abs() < 1e-9);
    assert!((strength([50.0, 3.0, -4.0]) - 5.0).abs() < 1e-12 && (light(GOLD) - 86.0).abs() < 1e-12);
}

#[test]
fn req_cli_061_the_hues_of_2_strong_colours_tell_how_far_apart_they_are() {
    let turn = |x: Colour, y: Colour, strong: f64| turn(x, y, strong).map(|turn| (turn * 1e6).round() / 1e6);
    assert_eq!(turn([50.0, 40.0, 0.0], [50.0, 0.0, 40.0], 30.0), Some(90.0));
    assert_eq!(turn([50.0, 40.0, 0.0], [50.0, -40.0, 0.0], 30.0), Some(180.0));
    assert_eq!(turn([50.0, 40.0, 30.0], [50.0, 40.0, 30.0], 50.0), Some(0.0));
    // Neither may be weaker, nor far paler for its light: 0.6 of the other.
    assert_eq!(turn([50.0, 40.0, 0.0], [50.0, 29.0, 0.0], 30.0), None);
    assert_eq!([turn([50.0, 40.0, 0.0], [50.0, 24.1, 0.0], 20.0), turn([50.0, 40.0, 0.0], [50.0, 23.9, 0.0], 20.0)], [Some(0.0), None]);
    assert_eq!(turn([84.0, 50.0, 0.0], [84.0, 30.0, 0.0], 20.0), None);
    // In half the light and half as strong, it is as strong for its light.
    assert_eq!(turn([84.0, 60.0, 0.0], [34.0, 30.0, 0.0], 30.0), Some(0.0));
}

#[test]
fn req_cli_061_2_colours_are_one_thread_when_too_alike_or_of_one_strong_hue() {
    // 2 near blacks, which no eye tells apart, and 2 greys that it does.
    assert!(is_same([12.0, 1.0, -2.0], [16.0, 0.0, 0.0]) && !is_same([60.0, 0.0, 0.0], [75.0, 0.0, 0.0]));
    // Gold in 0.7 of its light is gold, in 0.55 of it isn't, and nor is orange.
    assert_eq!([0.7, 0.55].map(|light| is_same(GOLD, lit(GOLD, light))), [true, false]);
    assert_eq!([0.7, 0.55].map(|light| is_same(lit(GOLD, light), GOLD)), [true, false]);
    let turned = |by: f64| {
        let (sin, cos) = (math::sin(math::to_radians(by)), math::cos(math::to_radians(by)));
        lit([GOLD[0], GOLD[1] * cos - GOLD[2] * sin, GOLD[1] * sin + GOLD[2] * cos], 0.75)
    };
    assert_eq!([10.5, 11.5].map(|by| is_same(GOLD, turned(by))), [true, false]);
    // In 0.62 of the light it is another.
    assert_eq!([46.1, 46.0].map(|l| is_same([84.0, 60.0, 0.0], [l, 37.2, 0.0])), [true, false]);
}

#[test]
fn req_cli_061_a_thread_in_other_light_is_told_by_how_it_lies() {
    let turned = |by: f64, light: f64| {
        let (sin, cos) = (math::sin(math::to_radians(by)), math::cos(math::to_radians(by)));
        lit([GOLD[0], GOLD[1] * cos - GOLD[2] * sin, GOLD[1] * sin + GOLD[2] * cos], light)
    };
    // By its hue, side by side, however wide; farther off in strips alone; and by neither when it is far darker or lighter.
    let hued = |by: f64, light: f64, touch: f64, wide: f64| is_lit(turned(by, light), GOLD, touch, wide);
    assert_eq!([hued(11.5, 0.7, 0.4, 1.0), hued(12.5, 0.7, 0.4, 1.0), hued(11.5, 0.7, 0.39, 1.0)], [true, false, false]);
    assert_eq!(
        [hued(19.5, 0.7, 0.4, 0.6), hued(20.5, 0.7, 0.4, 0.6), hued(19.5, 0.7, 0.4, 0.61), hued(19.5, 0.7, 0.39, 0.6)],
        [true, false, false, false]
    );
    assert_eq!([0.63, 0.61, 1.6, 1.62].map(|light| hued(0.0, light, 0.45, 1.0)), [true, false, true, false]);
    // Nearly as light and near enough, in strips: a grey, which has no hue.
    let grey = |l: f64, a: f64, touch: f64, wide: f64| is_lit([l, a, 0.0], [60.0, 0.0, 0.0], touch, wide);
    assert_eq!(
        [grey(60.0, 9.9, 0.25, 0.6), grey(60.0, 10.0, 0.25, 0.6), grey(60.0, 9.9, 0.24, 0.6), grey(60.0, 9.9, 0.25, 0.61)],
        [true, false, false, false]
    );
    let dim = |l: f64| is_lit([l, 0.0, 0.0], [30.0, 0.0, 0.0], 0.25, 0.6);
    assert_eq!([20.9, 20.7, 41.4, 41.6].map(dim), [true, false, true, false]);
    // The shade of white is all strips, and half of its edge or more is the white's.
    let white = |l: f64, a: f64, touch: f64, wide: f64| is_lit([l, a, 0.0], [92.0, 0.0, 0.0], touch, wide);
    assert_eq!([white(60.0, 0.0, 0.5, 0.3), white(60.0, 0.0, 0.5, 0.31), white(60.0, 0.0, 0.49, 0.3)], [true, false, false]);
    assert_eq!(
        [white(38.1, 0.0, 0.5, 0.3), white(37.9, 0.0, 0.5, 0.3), white(60.0, 8.7, 0.5, 0.3), white(60.0, 9.1, 0.5, 0.3)],
        [true, false, true, false]
    );
    assert!(!is_lit([92.0, 0.0, 0.0], [60.0, 0.0, 0.0], 1.0, 0.0));
}

#[test]
fn req_cli_061_a_blend_lies_on_the_line_between_2_others() {
    let blend = |own: Colour| is_blend(&[[0.0; 3], own, [100.0, 0.0, 0.0]], 1);
    assert_eq!([blend([50.0, 0.0, 0.0]), blend([50.0, 8.9, 0.0]), blend([50.0, 0.0, 9.1]), blend([50.0, 6.5, 6.5])], [true, true, false, false]);
    assert_eq!([12.1, 11.9, 87.9, 88.1].map(|l| blend([l, 0.0, 0.0])), [true, false, true, false]);
    // As far off as that is too far, in lightness as in hue.
    let across = |off: f64| is_blend(&[[0.0; 3], [off, 50.0, 0.0], [0.0, 100.0, 0.0]], 1);
    assert_eq!((blend([50.0, 9.0, 0.0]), across(8.9), across(9.1)), (false, true, false));
    // Not at the start of the others, nor by one alone, nor past the end of the list.
    let [from, to] = [[20.0, 30.0, -10.0], [80.0, -10.0, 40.0]];
    let middle = [50.0, 10.0, 15.0];
    assert!(is_blend(&[middle, from, to], 0) && is_blend(&[from, to, middle], 2) && !is_blend(&[from, middle, to], 0));
    assert!(!is_blend(&[from, middle], 1) && !is_blend(&[from, middle, to], 3));
}

#[test]
fn req_cli_059_the_first_colours_are_far_apart_and_in_the_middle_of_their_own() {
    // 3 colours, and one of too few places to be found.
    let sample = places(&[(NAVY, 400), (GOLD, 300), ([50.0, 60.0, 40.0], 200), ([90.0, 0.0, 0.0], 20)]);
    let mut found = first(&sample, &mut meter()).unwrap().unwrap();
    found.sort_by(|x, y| x[0].total_cmp(&y[0]));
    // The places of the one that wasn't go to the nearest.
    assert_eq!(found, [NAVY, [50.0, 60.0, 40.0], [71.25, 11.25, 58.125]]);
    // One of 26 places is found, and one of 25 isn't.
    let white = |count: usize| first(&places(&[(NAVY, 400), ([90.0, 0.0, 0.0], count)]), &mut meter()).unwrap().unwrap().len();
    assert_eq!([white(25), white(26)], [1, 2]);
    // 28 are found at the most.
    let many: Vec<(Colour, usize)> = (0..40).map(|at| ([20.0 + 15.0 * number(at / 8), 20.0 * number(at % 8) - 70.0, 30.0], 100)).collect();
    assert_eq!(first(&places(&many), &mut meter()).unwrap().unwrap().len(), 28);
    // A place that isn't flat counts only where there is nothing flat.
    let steep = |colour: Colour, count: usize, flat: f64| vec![(colour, flat); count];
    let mixed = [steep(NAVY, 600, 0.41), steep(GOLD, 600, 0.4)].concat();
    assert_eq!(first(&mixed, &mut meter()).unwrap().unwrap(), [NAVY]);
    let few = [steep(NAVY, 500, 0.41), steep(GOLD, 600, 0.4)].concat();
    assert_eq!(first(&few, &mut meter()).unwrap().unwrap().len(), 2);
    assert_eq!(first(&[], &mut meter()), Ok(None));
    // A colour of its own for a handful of places, all there are.
    assert_eq!(first(&places(&[(NAVY, 5)]), &mut meter()).unwrap(), Some(vec![NAVY]));
    let work = |max_work: u64| first(&places(&[(NAVY, 100)]), &mut Budget { max_work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([work(100 * 28 * 13), work(100 * 28 * 13 - 1)], [true, false]);
}

#[test]
fn req_cli_059_the_colour_missed_least_goes_until_the_next_would_be_missed() {
    let brown = [40.0, 20.0, 30.0];
    let sample = places(&[(NAVY, 500), (GOLD, 400), (lit(GOLD, 0.68), 60), (brown, 40)]);
    let left = |side: f64, stop: f64, most: usize| {
        let mut colours = vec![NAVY, GOLD, lit(GOLD, 0.68), brown];
        fewer(&mut colours, &sample, (side, stop, most), &mut meter()).unwrap();
        colours
    };
    // The shade goes first. The brown is missed on a large patch, and not on a small one, nor when fewer are asked for.
    assert_eq!(left(100.0, 6.0, 8), [NAVY, GOLD, brown]);
    assert_eq!(left(5.0, 6.0, 8), [NAVY, GOLD]);
    assert_eq!(left(100.0, 6.0, 2), [NAVY, GOLD]);
    // One that nothing is nearest goes even if none may be missed.
    let mut unseen = vec![NAVY, GOLD, brown, [50.0, 60.0, 40.0]];
    fewer(&mut unseen, &sample, (100.0, 0.0, 8), &mut meter()).unwrap();
    assert_eq!(unseen, [NAVY, GOLD, brown]);
    // 2 stay whatever they are.
    assert_eq!(left(0.1, 1e9, 1), [NAVY, GOLD]);
    let work =
        |max_work: u64| fewer(&mut vec![NAVY, GOLD, brown], &sample, (100.0, 6.0, 8), &mut Budget { max_work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([work(3000), work(2999)], [true, false]);
}

#[test]
fn req_cli_059_a_colour_is_missed_by_how_much_farther_off_the_next_is() {
    let round = |missed: Vec<f64>| missed.into_iter().map(|missed| (missed * 1e4).round() / 1e4).collect::<Vec<_>>();
    // Greys tell a distance by their hue alone: 3 and 17 off, 9 and 11, and 0 and 40, which counts for 30.
    let [grey, green, pale] = [[60.0, 0.0, 0.0], [60.0, -20.0, 0.0], [60.0, 0.0, 40.0]];
    let at = |a: f64, b: f64, flat: f64| ([60.0, a, b], flat);
    let near = Tone::of(grey).off([60.0, -3.0, 0.0]);
    let next = Tone::of(green).off([60.0, -3.0, 0.0]);
    let found = round(missed(&[grey, green, pale], &[at(-3.0, 0.0, 1.0), at(-9.0, 0.0, 1.0), at(0.0, 40.0, 0.7)]));
    assert_eq!(found, round(vec![next - near - NOTICED, 0.0, MISSED * 0.7]));
    // An edge counts by half, and for a blend of the 2 others as little as it is flat.
    let edge = |colours: &[Colour], own: Colour| missed(colours, &[(own, 0.1)]).into_iter().fold(0.0, f64::max);
    let [red, blue] = [[60.0, 45.0, 0.0], [60.0, 0.0, -45.0]];
    let (alone, blend) = (edge(&[red, grey, blue], grey), edge(&[red, grey, [60.0, -45.0, 0.0]], grey));
    assert!(alone > 5.0 && (alone - 5.0 * blend).abs() < 1e-9, "{alone} {blend}");
}

#[test]
fn req_cli_059_a_place_is_flat_by_its_steepness_and_a_patch_large_by_its_pixels() {
    assert!((flatness(0.0) - 1.03).abs() < 1e-12 && (flatness(8.0) - (math::exp(-4.0) + 0.03)).abs() < 1e-12);
    assert!((side(3600, 8.0) - 7.5).abs() < 1e-12);
}

#[test]
fn req_cli_061_2_lights_of_one_thread_join_by_how_much_each_has() {
    let shaded = lit(GOLD, 0.8);
    let sample = places(&[(NAVY, 100), (GOLD, 300), (shaded, 100)]);
    let mut colours = vec![NAVY, GOLD, shaded];
    joined(&mut colours, &sample, &mut meter()).unwrap();
    let want = [0, 1, 2].map(|part| GOLD[part] * 0.75 + shaded[part] * 0.25);
    assert!(colours.len() == 2 && colours[0] == NAVY && apart(colours[1], want) < 1e-9, "{colours:?}");
    // 2 are left as they are.
    let mut pair = vec![GOLD, shaded];
    joined(&mut pair, &sample, &mut meter()).unwrap();
    assert_eq!(pair, [GOLD, shaded]);
    let work = |max_work: u64| joined(&mut vec![NAVY, GOLD, shaded], &sample, &mut Budget { max_work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([work(1500), work(1499)], [true, false]);
    // The nearest 2 first: 3 lights of gold end as one.
    let mut three = vec![NAVY, GOLD, lit(GOLD, 0.9), lit(GOLD, 0.7)];
    joined(&mut three, &sample, &mut meter()).unwrap();
    assert_eq!(three.len(), 2);
}

#[test]
fn req_cli_061_a_thread_has_the_colour_of_its_lighter_half() {
    // Half of the gold in shade, and a few steep places that are lighter.
    let mut sample = places(&[(lit(GOLD, 0.7), 40), (GOLD, 60), (NAVY, 50)]);
    sample.extend(vec![(lit(GOLD, 1.2), 0.4); 80]);
    assert_eq!(own(&[GOLD, NAVY], &sample, &mut meter()).unwrap(), [GOLD, NAVY]);
    // From 26 flat places on they alone tell, and with 25 the others do too.
    let of = |flat: usize| own(&[GOLD], &[vec![(GOLD, 1.0); flat], vec![(lit(GOLD, 1.2), 0.4); 80]].concat(), &mut meter()).unwrap();
    assert_eq!([of(26), of(25)], [[GOLD], [lit(GOLD, 1.2)]]);
    // One nobody is nearest keeps its colour.
    let red = [45.0, 60.0, 40.0];
    assert_eq!(own(&[GOLD, NAVY, red], &sample, &mut meter()).unwrap()[2], red);
    let work = |max_work: u64| own(&[GOLD, NAVY], &sample, &mut Budget { max_work, ..Budget::DEFAULT }.meter()).is_ok();
    assert_eq!([work(460), work(459)], [true, false]);
}

#[test]
fn req_cli_059_the_nearest_and_the_middle_are_the_first_and_the_upper_of_2() {
    let tones = [GOLD, NAVY, GOLD].map(Tone::of);
    assert_eq!(nearest(&tones, |tone| tone.off(GOLD)), Some(0));
    assert_eq!((nearest(&tones, |tone| tone.off(NAVY)), nearest(&[], |_| 0.0)), (Some(1), None));
    assert_eq!(middle([[1.0, 5.0, -1.0], [3.0, 4.0, 0.0], [2.0, 9.0, 7.0]].iter()), Some([2.0, 5.0, 0.0]));
    assert_eq!((middle([[1.0; 3], [2.0; 3]].iter()), middle([].iter())), (Some([2.0; 3]), None));
}

/// A sheet 60 × 60 of 3 threads: navy, with a gold and a red square in it.
fn sewn() -> Sheet {
    let square = |at: usize, from: usize| (from..from + 18).contains(&(at % 60)) && (from..from + 18).contains(&(at / 60));
    let rgb = |at: usize| match () {
        () if square(at, 6) => Rgb::new(222, 170, 40),
        () if square(at, 34) => Rgb::new(190, 30, 40),
        () => Rgb::new(30, 44, 110),
    };
    Sheet::new(60, 2.0, (0..3600).map(|at| Some(rgb(at))).collect())
}

#[test]
fn req_cli_059_as_many_threads_as_asked_for_and_those_a_person_names() {
    let picked = |most: u32, laying: Laying, named: Option<&Named>| {
        picked(&sewn(), Asked { longer: Mm::new(30.0).unwrap(), most, named, laying }, &mut meter()).unwrap().unwrap()
    };
    let [navy, gold, red] = [Rgb::new(30, 44, 110), Rgb::new(222, 170, 40), Rgb::new(190, 30, 40)];
    let sorted = |mut colours: Vec<Rgb>| {
        colours.sort_unstable();
        colours
    };
    assert_eq!(sorted(picked(8, Laying::FIRST, None)), [navy, red, gold]);
    assert_eq!([picked(2, Laying::FIRST, None).len(), picked(1, Laying::FIRST, None).len()], [2, 2]);
    assert_eq!(picked(3, Laying { dearer: 1.0, fewer: 1 }, None).len(), 2);
    assert_eq!(picked(8, Laying { dearer: 1e6, fewer: 0 }, None).len(), 2);
    // Sewn 2 mm large, the red is missed little, which is enough where nothing may be missed.
    let tiny = Sheet::new(60, 30.0, (0..3600).map(|at| sewn().rgb(at)).collect());
    let left = |dearer: f64| {
        let asked = Asked { longer: Mm::new(30.0).unwrap(), most: 8, named: None, laying: Laying { dearer, fewer: 0 } };
        super::picked(&tiny, asked, &mut meter()).unwrap().unwrap().len()
    };
    assert_eq!([left(0.0), left(1.0)], [3, 2]);
    // A thread kept takes the place of the nearest, and the others are the nearest of the rest; one named for 2 is there once.
    let [ochre, blue, pink] = [0xd0_a0_30, 0x10_20_80, 0xff_80_c0].map(Rgb::from_hex);
    let named = Named { kept: vec![ochre], others: vec![blue, pink] };
    let threads = picked(8, Laying::FIRST, Some(&named));
    assert_eq!((threads[0], sorted(threads.clone())), (ochre, sorted(vec![ochre, blue, pink])));
    let alone = Named { kept: vec![ochre], others: vec![blue] };
    assert_eq!(picked(8, Laying::FIRST, Some(&alone)), [ochre, blue]);
    let kept = Named { kept: vec![ochre], others: Vec::new() };
    assert_eq!(sorted(picked(8, Laying::FIRST, Some(&kept))), sorted(vec![ochre, navy, red]));
}
