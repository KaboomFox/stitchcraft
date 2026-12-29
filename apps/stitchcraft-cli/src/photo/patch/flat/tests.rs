//! Cases of a patch laid in its threads, on small sheets.

use stitchcraft_core::Budget;

use super::*;

const NAVY: Rgb = Rgb::new(30, 44, 110);
const GOLD: Rgb = Rgb::new(222, 170, 40);
const SHADED: Rgb = Rgb::new(172, 128, 26);
const RED: Rgb = Rgb::new(190, 30, 40);
const WHITE: Rgb = Rgb::new(240, 240, 240);

fn meters() -> [Meter; 2] {
    [Budget::DEFAULT.meter(), Budget::DEFAULT.meter()]
}

/// `rgb` in rows of `width`, 4 pixels to the millimetre.
fn sheet(width: usize, rgb: Vec<Option<Rgb>>) -> Sheet {
    Sheet::new(width, 4.0, rgb)
}

/// The colour of `laid` at `x`, `y`, nothing for a clear pixel.
fn at(laid: &Laid, x: usize, y: usize) -> Option<Rgb> {
    let [r, g, b, a] = laid.rgba.as_chunks::<4>().0[y * laid.width + x];
    (a == 255).then_some(Rgb::new(r, g, b))
}

#[test]
fn req_cli_059_an_edge_stays_and_a_speck_and_a_blend_go() {
    // Navy left of gold, a pixel of a blend between, and in the navy a red speck of 3 by 3 (0.56 mm²), a red square of 4 by 4 (1 mm²)
    // and one of 6 by 6.
    let rgb = |at: usize| {
        let (x, y) = (at % 48, at / 48);
        Some(match () {
            () if (6..9).contains(&x) && (6..9).contains(&y) => RED,
            () if (6..12).contains(&x) && (24..30).contains(&y) => RED,
            () if (14..18).contains(&x) && (8..12).contains(&y) => RED,
            () if x < 24 => NAVY,
            () if x == 24 => Rgb::new(126, 107, 75),
            () => GOLD,
        })
    };
    let own = sheet(48, (0..48 * 40).map(rgb).collect());
    let laid = laid(&own, &[NAVY, GOLD, RED], &mut meters()).unwrap();
    assert_eq!((laid.width, laid.height, laid.per_mm, laid.colours.clone()), (48, 40, 4.0, vec![GOLD, NAVY, RED]));
    let there = [(7, 7), (9, 27), (16, 10), (22, 20), (26, 20), (0, 0), (47, 39)].map(|(x, y)| at(&laid, x, y));
    assert_eq!(there, [NAVY, RED, RED, NAVY, GOLD, NAVY, GOLD].map(Some));
    let few = |first: u64, second: u64| {
        let meter = |max_work: u64| Budget { max_work, ..Budget::DEFAULT }.meter();
        super::laid(&own, &[NAVY, GOLD, RED], &mut [meter(first), meter(second)]).is_ok()
    };
    assert_eq!([few(1920 * 120, 1 << 30), few(1920 * 120 - 1, 1 << 30), few(1 << 30, 100)], [true, false, false]);
}

#[test]
fn req_cli_059_clear_pixels_stay_clear() {
    let own = sheet(20, (0..400).map(|at| (at % 20 > 9).then_some(if at / 20 < 10 { NAVY } else { WHITE })).collect());
    let laid = laid(&own, &[WHITE, NAVY], &mut meters()).unwrap();
    assert_eq!([(9, 5), (10, 5), (19, 0), (10, 19), (0, 19)].map(|(x, y)| at(&laid, x, y)), [None, Some(NAVY), Some(NAVY), Some(WHITE), None]);
}

/// `lay` in rows of 40, joined where it is another thread in other light, and the colours after.
fn lit(lay: impl Fn(usize, usize) -> u16, colours: &[Rgb]) -> (Vec<Option<u16>>, Vec<Rgb>) {
    let mut laid: Vec<Option<u16>> = (0..1600).map(|at| Some(lay(at % 40, at / 40))).collect();
    let mut colours = colours.to_vec();
    relit(&mut laid, &sheet(40, vec![Some(NAVY); 1600]), &mut colours, &mut Budget::DEFAULT.meter()).unwrap();
    (laid, colours)
}

/// How many pixels of `laid` each of 3 threads has.
fn count(laid: &[Option<u16>]) -> [usize; 3] {
    [0, 1, 2].map(|own| laid.iter().filter(|thread| **thread == Some(own)).count())
}

#[test]
fn req_cli_061_a_strip_of_shade_is_laid_in_the_thread_it_runs_along() {
    // A gold band with 2 rows of its shade along one side, on navy.
    let band = |y: usize| match y {
        10..20 => 1,
        20..22 => 2,
        _ => 0,
    };
    let (laid, colours) = lit(|_, y| band(y), &[NAVY, GOLD, SHADED]);
    assert_eq!((count(&laid), colours), ([1120, 480, 0], vec![NAVY, GOLD, SHADED]));
    // By itself in the navy it is a thread of its own.
    let (laid, _) = lit(
        |_, y| {
            if (10..20).contains(&y) {
                1
            } else if (30..32).contains(&y) {
                2
            } else {
                0
            }
        },
        &[NAVY, GOLD, SHADED],
    );
    assert_eq!(count(&laid), [1120, 400, 80]);
}

#[test]
fn req_cli_061_the_smaller_of_2_lights_joins_the_larger_and_a_shade_the_one_it_touches_most() {
    // All of the gold's edge is its shade's, and half of the shade's is the gold's.
    let (laid, colours) = lit(|_, y| if y < 20 { 2 } else { u16::from(y < 23) }, &[NAVY, SHADED, GOLD]);
    assert_eq!((count(&laid), colours[2]), ([680, 0, 920], GOLD));
    // A strip with 0.41 of its edge along the gold is its shade, and one with 0.23 of it is a thread: the rest is navy's.
    let along = |gold: usize| {
        let (laid, _) = lit(|x, y| if (20..22).contains(&y) { 2 } else { u16::from(y < 20 && x < gold) }, &[NAVY, GOLD, SHADED]);
        count(&laid)[2]
    };
    assert_eq!([along(33), along(18)], [0, 80]);
    // 3 browns a step of hue apart: the middle one has 47 of the 80 pixels beside it from one side, and 33 from the other.
    let hued = |a: f64, b: f64, l: f64| stitchcraft_plan::palette::color::Lab { l, a, b }.to_rgb();
    let [redder, shade, yellower] = [hued(29.0, 50.0, 60.0), hued(16.0, 43.0, 48.0), hued(10.0, 57.0, 60.0)];
    let lay = |x: usize, y: usize| match y {
        ..19 if x < 33 => 1,
        19..21 => 0,
        _ => 2,
    };
    for colours in [[shade, redder, yellower], [shade, yellower, redder]] {
        let (laid, _) = lit(lay, &colours);
        assert_eq!(count(&laid), [0, 627, 973]);
        let (laid, _) = lit(|x, y| (3 - lay(x, y)) % 3, &[colours[0], colours[2], colours[1]]);
        assert_eq!(count(&laid), [0, 973, 627]);
    }
}

#[test]
fn req_cli_061_a_shade_of_another_hue_is_told_by_how_much_of_it_is_wide() {
    // A brown 15 degrees redder than the gold, along the whole of it: `wide` columns of it 12 rows high, and 2 rows elsewhere.
    let brown = stitchcraft_plan::palette::color::Lab { l: 48.0, a: 18.0, b: 41.0 }.to_rgb();
    let left = |wide: usize| {
        let high = |x: usize| if x < wide { 12 } else { 2 };
        let (laid, _) = lit(|x, y| if y < 20 { 1 } else { u16::from(y < 20 + high(x)) * 2 }, &[NAVY, GOLD, brown]);
        count(&laid)[2]
    };
    // Of 80, 150 and 480 pixels none, about a half and all are wide.
    assert_eq!([left(0), left(7), left(40)], [0, 0, 480]);
}

#[test]
fn req_cli_061_looking_for_shades_charges_the_work_it_does() {
    let mut laid: Vec<Option<u16>> = (0..1600).map(|at| Some(u16::from(at < 800) + u16::from(at < 80))).collect();
    let mut meter = Budget::DEFAULT.meter();
    relit(&mut laid, &sheet(40, vec![Some(NAVY); 1600]), &mut [NAVY, GOLD, SHADED], &mut meter).unwrap();
    // 2 rounds of 5 for each pixel, and one look at how wide a thread is, of 4 for each of 3 pixels out and 6.
    assert_eq!(
        (count(&laid), meter),
        ([800, 800, 0], Budget { max_work: Budget::DEFAULT.max_work - 1600 * (2 * 5 + 18), ..Budget::DEFAULT }.meter())
    );
}

#[test]
fn req_cli_059_a_speck_in_a_speck_goes_with_it() {
    // One pixel in a ring of 8, both small: the pixel takes the ring's thread, and then the 9 are still small.
    let around = |at: usize| (8..11).contains(&(at % 20)) && (8..11).contains(&(at / 20));
    let own = |at: usize| if at == 189 { 2 } else { usize::from(around(at)) };
    let mut laid: Vec<Option<u16>> = (0..400).map(|at| u16::try_from(own(at)).ok()).collect();
    let mut meter = Budget::DEFAULT.meter();
    settle(&mut laid, 20, (12.0, 3), |thread, at| if thread == own(at) { 0.0 } else { 10.0 }, &mut meter).unwrap();
    assert_eq!(count(&laid), [400, 0, 0]);
    // 3 looks at all 400, and 7 for each pixel laid: 1 and 8, and then 9.
    assert_eq!(meter, Budget { max_work: Budget::DEFAULT.max_work - 3 * 400 - 18 * 7, ..Budget::DEFAULT }.meter());
}

#[test]
fn req_cli_061_the_richer_colour_stays_when_a_third_has_it() {
    // The shade has more, and takes the gold's colour, unless there is little gold.
    let with = |gold: usize| {
        let (laid, colours) = lit(
            |_, y| {
                if y < gold {
                    2
                } else if y < 30 {
                    1
                } else {
                    0
                }
            },
            &[NAVY, SHADED, GOLD],
        );
        (count(&laid)[2], colours[1])
    };
    assert_eq!([with(10), with(7), with(8)], [(0, GOLD), (0, SHADED), (0, GOLD)]);
    // Of 2 as large the later joins the first.
    let (laid, colours) = lit(|_, y| u16::from(y >= 20) + 1, &[NAVY, GOLD, SHADED]);
    assert_eq!((count(&laid), colours[1]), ([0, 1600, 0], GOLD));
}

#[test]
fn req_cli_059_a_small_patch_takes_the_thread_it_touches_most_or_is_like() {
    // A speck of 2 by 2 on the line between 2 threads, 3 of its sides in the first.
    let lay = |at: usize| Some(if [44, 45, 54, 55].contains(&at) { 2 } else { u16::from(at % 10 > 5) });
    let joined = |off: &dyn Fn(usize, usize) -> f64, smallest: f64| {
        let mut laid: Vec<Option<u16>> = (0..100).map(lay).collect();
        let any = join(&mut laid, 10, (smallest, 3), off, &mut Budget::DEFAULT.meter()).unwrap();
        (any, laid[44])
    };
    assert_eq!(joined(&|_, _| 0.0, 5.0), (true, Some(0)));
    assert_eq!([joined(&|_, _| 0.0, 4.0), joined(&|_, _| 0.0, 4.1)], [(false, Some(2)), (true, Some(0))]);
    // 6 of its 8 neighbours are the first's: that counts for 4.5, and the other's 2 for 1.5.
    assert_eq!([2.9, 3.1].map(|more| joined(&|thread, _| if thread == 0 { more } else { 0.0 }, 5.0).1), [Some(0), Some(1)]);
    // One that touches nothing stays.
    let mut alone = vec![None; 100];
    alone[44] = Some(2);
    assert_eq!((join(&mut alone, 10, (5.0, 3), |_, _| 0.0, &mut Budget::DEFAULT.meter()), alone[44]), (Ok(false), Some(2)));
}
