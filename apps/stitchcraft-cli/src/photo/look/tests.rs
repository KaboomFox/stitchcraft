//! The look-alikes of a photo, step by step, on numbers and small pictures made up here (`REQ-CLI-033`): each step's
//! result worked out by hand.

use stitchcraft_core::{Budget, Mm};

use super::super::Pixels;
use super::*;

fn grey(l: f64) -> Colour {
    [l, 0.0, 0.0]
}

/// Whether the numbers of `x` are those of `y`, to a millionth.
fn close(x: &[f64], y: &[f64]) -> bool {
    x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() < 1e-6)
}

fn turn(got: Turn, want: Turn) {
    assert!(close(got.as_flattened(), want.as_flattened()), "{got:?} for {want:?}");
}

fn place(at: [f64; 2], size: f64, out: f64) -> Place {
    Place { at, size, out }
}

/// The work that `run` charges.
fn work<T>(run: impl FnOnce(&mut Meter) -> Result<T, Exhausted>) -> (T, u64) {
    let mut meter = Budget::DEFAULT.meter();
    let done = run(&mut meter).unwrap();
    (done, Budget::DEFAULT.max_work - meter.work_left())
}

#[test]
fn req_cli_033_a_turn_moves_a_step_and_a_mirror_lies_half_way_between_2_points() {
    assert_eq!(turned([[1.0, 2.0], [3.0, 4.0]], [5.0, 6.0]), [17.0, 39.0]);
    assert_eq!(far([1.0, 1.0], [4.0, 5.0]), 5.0);
    // By the angle whose cosine is 0.8 and whose sine is 0.6, and twice as large.
    turn(turned_by([[2.0, 5.0], [3.0, 4.0]], 0.643_501_108_793_284_4, 2.0), [[-0.4, 3.2], [7.2, 12.4]]);
    // From (1, 1) to (4, 5) the way is (0.6, 0.8), which the mirror turns about, and the way across it stays.
    let mirror = mirror([1.0, 1.0], [4.0, 5.0]);
    turn(mirror, [[0.28, -0.96], [-0.96, -0.28]]);
    assert!(close(&turned(mirror, [0.6, 0.8]), &[-0.6, -0.8]) && close(&turned(mirror, [-0.8, 0.6]), &[-0.8, 0.6]));
}

#[test]
fn req_cli_033_a_ring_has_12_points_and_a_place_reaches_3_fifths_of_its_size() {
    let (ring, half) = (ring(2.0), 3.0_f64.sqrt());
    assert_eq!(ring.len(), 12);
    for (at, want) in [(0, [2.0, 0.0]), (1, [half, 1.0]), (2, [1.0, half]), (3, [0.0, 2.0]), (6, [-2.0, 0.0]), (11, [half, -1.0])] {
        assert!(close(&ring[at], &want), "{at}: {:?}", ring[at]);
    }
    assert_eq!([2.8, 5.0, 16.0].map(reach), [1, 3, 9]);
    assert_eq!(window_at([3.0, 2.0], 10), 23);
}

#[test]
fn req_cli_033_a_place_is_the_highest_within_reach_across_and_down() {
    // 5 across and 4 down, all different.
    #[rustfmt::skip]
    let values = [
        9.0, 1.0, 2.0, 3.0, 8.0,
        4.0, 5.0, 6.0, 7.0, 0.5,
        1.5, 2.5, 6.5, 3.5, 4.5,
        8.5, 0.0, 1.2, 2.2, 7.5,
    ];
    let at = |reach: usize| (0..20).filter(|at| highest(&values, 5, *at, reach)).collect::<Vec<_>>();
    assert_eq!(at(0), (0..20).collect::<Vec<_>>());
    assert_eq!(at(1), [0, 4, 15, 19]);
    assert_eq!((at(2), at(3)), (vec![0, 4, 15, 19], vec![0, 4]));
    assert_eq!(at(4), [0]);
    // As high as another is no lower.
    assert!(highest(&[3.0, 3.0], 2, 0, 1) && highest(&[3.0, 3.0], 2, 1, 1));
}

/// A photo 5 across and 5 down, white but for its middle and what lies 2 to each side of that.
fn cross(middle: f64, [right, left, below, above]: [f64; 4]) -> Photo {
    let mut colours = vec![grey(100.0); 25];
    for (at, l) in [(12, middle), (14, right), (10, left), (22, below), (2, above)] {
        colours[at] = grey(l);
    }
    Photo { colours, width: 5, height: 5 }
}

#[test]
fn req_cli_033_a_place_is_closed_where_it_differs_from_all_that_is_round_it() {
    let steps = [[2.0, 0.0], [-2.0, 0.0], [0.0, 2.0], [0.0, -2.0]];
    assert_eq!(cross(50.0, [60.0, 70.0, 80.0, 90.0]).middle(13), [3.0, 2.0]);
    // It is as closed as its nearest side: whichever that is.
    for sides in [[60.0, 70.0, 80.0, 90.0], [70.0, 60.0, 80.0, 90.0], [70.0, 80.0, 60.0, 90.0], [70.0, 80.0, 90.0, 60.0]] {
        assert_eq!(cross(50.0, sides).closed(12, &steps), 10.0, "{sides:?}");
    }
    // Each step is taken its own way.
    let far = cross(50.0, [60.0, 70.0, 80.0, 90.0]);
    assert_eq!(steps.map(|step| far.closed(12, &[step])), [10.0, 20.0, 30.0, 40.0]);
    // Nearer than 5, or just 5, isn't closed.
    assert_eq!([54.0, 55.0, 55.5].map(|l| cross(50.0, [70.0, 70.0, l, 70.0]).closed(12, &steps)), [0.0, 0.0, 5.5]);
}

/// A picture `width` across in light grey, a dark disc of radius `reach` at each of `discs`, 4 pixels to the millimetre.
fn discs(width: usize, height: usize, discs: &[([f64; 2], f64)]) -> Sheet {
    let shade = |at: usize| {
        let pixel = [number(at % width), number(at / width)];
        let dark = discs.iter().any(|(middle, reach)| far(pixel, *middle) <= *reach);
        if dark { [20, 20, 20, 255] } else { [200, 200, 200, 255] }
    };
    let rgba: Vec<u8> = (0..width * height).flat_map(shade).collect();
    let longer = Mm::new(number(width) / 4.0).unwrap();
    Sheet::of(Pixels { width, height, rgba: &rgba }, longer, super::super::sheet::FEW, &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn req_cli_033_a_dark_disc_is_a_place_at_its_middle_in_each_size_near_its_own() {
    // 1 mm in radius, off the middle of the picture both ways.
    let sheet = discs(80, 60, &[([30.0, 22.0], 4.0)]);
    let (mut places, charged) = work(|meter| places(&sheet, meter));
    assert!(places.iter().all(|place| place.out > 5.0), "{places:?}");
    // Each stands out from the points 1.8 sizes round it, the photo averaged over 0.45 of its size; and each pixel is held
    // against 12 points in each size, beside what the averages charge.
    let mut averages = 0;
    for mm in SIZES_MM {
        let (soft, charged) = work(|meter| sheet.soft(0.45 * mm, meter));
        averages += charged;
        let photo = Photo { colours: soft, width: 80, height: 60 };
        for place in places.iter().filter(|place| place.size == mm * 4.0) {
            assert_eq!(place.out, photo.closed(window_at(place.at, 80), &ring(1.8 * place.size)));
        }
    }
    assert_eq!(charged - averages, 6 * 12 * 80 * 60);
    // The clearest of each size comes first; the smallest also finds the disc's edge.
    places.dedup_by_key(|place| place.size);
    assert!(places.iter().all(|place| place.at == [30.0, 22.0]), "{places:?}");
    assert_eq!(places.iter().map(|place| place.size / 4.0).collect::<Vec<_>>(), [0.7, 1.0, 1.4, 2.0, 2.8, 4.0]);
    // The larger the place, the more of the light round the disc it takes in.
    let out: Vec<f64> = places.iter().skip(1).map(|place| place.out).collect();
    assert!(out.windows(2).all(|pair| pair[0] > pair[1]), "{out:?}");
}

#[test]
fn req_cli_033_a_place_is_told_by_its_middle_and_3_rings_as_large_as_it_is() {
    let sheet = discs(80, 60, &[([30.0, 22.0], 4.0), ([60.0, 40.0], 6.0)]);
    let mut meter = Budget::DEFAULT.meter();
    let two = [place([30.0, 22.0], 1.4 * 4.0, 9.0), place([60.0, 40.0], 2.0 * 4.0, 9.0)];
    let rings = rings(&sheet, &two, &mut meter).unwrap();
    for (rings, (mm, pixel)) in rings.iter().zip([(1.4, 22 * 80 + 30), (2.0, 40 * 80 + 60)]) {
        for (ring, wide) in rings.iter().zip([0.2, 0.45, 0.8, 1.3]) {
            assert_eq!(*ring, sheet.soft(wide * mm, &mut meter).unwrap()[pixel], "{mm} {wide}");
        }
    }
}

#[test]
fn req_cli_033_2_places_are_beside_each_other_as_large_and_neither_too_near_nor_too_far() {
    let beside = |sizes: [f64; 2], gap: f64| beside(&place([7.0, 3.0], sizes[0], 9.0), &place([7.0 + gap, 3.0], sizes[1], 9.0), 4.0);
    // 2.5 sizes of 4 are 10, and 30 mm are 120 pixels.
    assert_eq!([9.9, 10.0, 120.0, 120.1].map(|gap| beside([4.0, 4.0], gap)), [false, true, true, false]);
    // Half as large again is another size, whichever is the larger.
    assert_eq!([[2.0, 2.9], [2.0, 3.0], [2.9, 2.0], [3.0, 2.0]].map(|sizes| beside(sizes, 50.0)), [true, false, true, false]);
}

#[test]
fn req_cli_033_2_places_are_unlike_by_how_their_rings_step_from_the_outermost() {
    // Of the first the steps are −30, −20 and −10, and of the other `off` each less, and all of it `shade` lighter.
    let first = [50.0, 60.0, 70.0, 80.0].map(grey);
    let other = |off: [f64; 3], shade: f64| [50.0 + off[0] + shade, 60.0 + off[1] + shade, 70.0 + off[2] + shade, 80.0 + shade].map(grey);
    let unlike = |off: [f64; 3], shade: f64, out: f64| unlike(&first, &other(off, shade), out);
    // 1, 2 and 6 off are 3 at the mean, as a share of 20.
    assert_eq!(unlike([1.0, 2.0, 6.0], 0.0, 20.0), Some(0.15));
    // Under 2 fifths of how far out they are: 8 of 20, but never under 5 nor over 14.
    assert_eq!([7.5, 8.0].map(|off| unlike([off; 3], 0.0, 20.0)), [Some(0.375), None]);
    assert_eq!([4.5, 5.0].map(|off| unlike([off; 3], 0.0, 10.0)), [Some(0.45), None]);
    assert_eq!([13.0, 14.0].map(|off| unlike([off; 3], 0.0, 40.0)), [Some(0.325), None]);
    // One may lie in the shade, up to 22.
    assert_eq!([22.0, 22.5].map(|shade| unlike([0.0; 3], shade, 20.0)), [Some(0.0), None]);
    // Hue counts as lightness does: all 3 and 4 further, the outermost ring too, is no step more; the middle alone is 5.
    let hue = |rings: usize| [0, 1, 2, 3].map(|ring| if ring < rings { [first[ring][0], 3.0, 4.0] } else { first[ring] });
    for (rings, want) in [(4, 0.0), (1, 5.0 / 3.0 / 20.0)] {
        assert!(super::unlike(&first, &hue(rings), 20.0).is_some_and(|apart| close(&[apart], &[want])), "{rings}");
    }
}

#[test]
fn req_cli_033_the_places_most_alike_are_compared_first() {
    // 2 discs alike, and one twice as large in radius, all taken as places of one size.
    let sheet = discs(160, 60, &[([20.0, 30.0], 5.0), ([70.0, 30.0], 7.0), ([120.0, 30.0], 5.0)]);
    let places = [20.0, 70.0, 120.0, 150.0].map(|across| place([across, 30.0], 2.0 * 4.0, 50.0));
    let (near, charged) = work(|meter| near(&sheet, &places, meter));
    assert_eq!(charged - work(|meter| rings(&sheet, &places, meter)).1, 8);
    assert_eq!(near[0], (0, 2));
    assert!(near.iter().all(|(i, k)| i < k), "{near:?}");
}

#[test]
fn req_cli_033_a_pair_is_clear_when_no_third_place_is_nearly_as_like_either() {
    let places = [[0.0, 0.0], [50.0, 0.0], [90.0, 0.0], [90.0, 6.0]].map(|at| place(at, 4.0, 9.0));
    // The one at the other's own place, or within 1.5 sizes of it, is no third.
    assert_eq!(next(&[(1, 0.3), (2, 0.2)], &places, [90.0, 0.0], 4.0), 0.3);
    assert_eq!(next(&[(1, 0.3), (3, 0.2)], &places, [90.0, 0.0], 4.0), 0.3);
    assert_eq!(next(&[(1, 0.3), (3, 0.2)], &places, [90.0, 0.0], 3.9), 0.2);
    assert_eq!(next(&[], &places, [90.0, 0.0], 4.0), 0.9);
    let clear = |apart: f64, contrast: f64, next: f64| clear(&Fit { apart, contrast, at: [0.0; 2], turn: SAME }, next);
    assert_eq!([(0.75, 4.0), (0.76, 4.0), (0.75, 3.9)].map(|(apart, contrast)| clear(apart, contrast, 9.0)), [true, false, false]);
    // 0.7 of how unlike the third is; and none is taken to be more alike than 0.05.
    assert_eq!(
        [(0.35, 0.5), (0.36, 0.5), (0.01, 0.0715), (0.01, 0.07), (0.0, 0.0)].map(|(apart, next)| clear(apart, 9.0, next)),
        [true, false, true, false, false]
    );
    // 2 fifths off for 0.55 apart.
    assert!(close(&[score(10.0, 2.0, 0.55), score(10.0, 2.0, 0.0)], &[12.0, 20.0]));
}

#[test]
fn req_cli_033_2_pairs_touch_when_an_end_lies_on_an_end() {
    let pair = |from: [f64; 2], to: [f64; 2], size: f64| Pair { from, to, size, turn: SAME };
    let first = pair([0.0, 0.0], [100.0, 0.0], 3.0);
    for (from, to) in [([4.9, 0.0], [50.0, 90.0]), ([50.0, 90.0], [4.9, 0.0]), ([104.9, 0.0], [50.0, 90.0]), ([50.0, 90.0], [95.1, 0.0])] {
        assert!(touch(&first, &pair(from, to, 5.0)) && touch(&pair(from, to, 5.0), &first), "{from:?} {to:?}");
    }
    assert!(!touch(&first, &pair([5.0, 0.0], [105.0, 0.0], 5.0)));
}

#[test]
fn req_cli_033_2_discs_alike_are_a_pair_as_large_as_they_are() {
    // 27 pixels apart and 2 lower, 0.75 mm in radius.
    let sheet = discs(60, 36, &[([16.0, 17.0], 3.0), ([43.0, 19.0], 3.0)]);
    let found = pairs(&sheet, &mut Budget::DEFAULT.meter()).unwrap();
    let [pair] = found.as_slice() else { panic!("{found:?}") };
    assert_eq!((pair.from, pair.to, pair.size, pair.turn), ([16.0, 17.0], [43.0, 19.0], 4.0, SAME));
}

#[test]
fn req_cli_033_a_photo_is_looked_at_between_its_pixels_and_by_shares() {
    // 3 across and 2 down.
    let photo = Photo { colours: [0.0, 10.0, 20.0, 40.0, 50.0, 60.0].map(grey).to_vec(), width: 3, height: 2 };
    assert_eq!([[0.5, 0.0], [1.0, 0.25], [1.5, 0.5], [9.0, -4.0]].map(|at| photo.at(at)[0]), [5.0, 20.0, 35.0, 20.0]);
    // Each of a colour's 3 numbers by itself.
    let hues = Photo { colours: vec![[10.0, 20.0, 40.0], [30.0, 28.0, 32.0]], width: 2, height: 1 };
    assert_eq!(hues.at([0.25, 0.0]), [15.0, 22.0, 38.0]);
    let mut seen = Seen { colours: vec![grey(1.0)], mean: grey(1.0) };
    photo.look(&[([1.0, 0.0], 0.25), ([0.0, 1.0], 0.75)], [1.0, 0.0], &mut seen);
    assert_eq!((seen.colours.clone(), seen.mean), (vec![grey(20.0), grey(50.0)], grey(42.5)));
    // The steps of a grid, turned and made larger.
    assert_eq!(steps(&[([1.0, 2.0], 0.5)], 3.0, [[0.0, 1.0], [1.0, 0.0]]), [([6.0, 3.0], 0.5)]);
}

#[test]
fn req_cli_033_2_places_are_apart_by_their_colours_with_most_of_the_shade_overlooked() {
    let grid = [([0.0; 2], 0.5), ([0.0; 2], 0.5)];
    let seen = |colours: [Colour; 2]| Seen { colours: colours.to_vec(), mean: [0, 1, 2].map(|part| (colours[0][part] + colours[1][part]) / 2.0) };
    // Their means are 50 and 70: 16 of the 20 between them are overlooked, and the other 4 count half. Less 16 the second's
    // colours are 34 and 74, 6 and 14 off.
    let (first, second) = (seen([grey(40.0), grey(60.0)]), seen([grey(50.0), grey(90.0)]));
    assert_eq!(first.contrast(&grid), 10.0);
    assert!(close(&[first.apart(&second, &grid, f64::INFINITY)], &[12.0]));
    // It stops once it is no less than the most asked for: after the first colour, at 5.
    assert!(close(&[first.apart(&second, &grid, 4.0)], &[5.0]));
    // In the plane of hues alike, along either side of it.
    for part in [1, 2] {
        let along = |l: f64| [0, 1, 2].map(|at| if at == part { l } else { 0.0 });
        let (first, second) = (seen([along(40.0), along(60.0)]), seen([along(50.0), along(90.0)]));
        assert!(close(&[first.apart(&second, &grid, f64::INFINITY)], &[12.0]), "{part}");
    }
}

/// A photo 160 across and 80 down of greys: the one that `near` gives each step from (40, 40) on its left half, and on
/// its right half the one that `there` gives each step from `at`.
fn halves(near: impl Fn([f64; 2]) -> f64, at: [f64; 2], there: impl Fn([f64; 2]) -> f64) -> Photo {
    let l = |pixel: usize| {
        let (x, y) = (number(pixel % 160), number(pixel / 160));
        if x < 80.0 { near([x - 40.0, y - 40.0]) } else { there([x - at[0], y - at[1]]) }
    };
    Photo { colours: (0..160 * 80).map(|pixel| grey(l(pixel))).collect(), width: 160, height: 80 }
}

/// A dark blot low on the right of its middle and a lighter one high on its left, `strong` strong.
fn blots(strong: f64) -> impl Fn([f64; 2]) -> f64 {
    move |[x, y]| {
        let blot = |across: f64, down: f64, wide: f64| math::exp(-((x - across) * (x - across) + (y - down) * (y - down)) / wide);
        60.0 - strong * (blot(5.0, 3.0, 30.0) - 0.6 * blot(-4.0, -6.0, 20.0))
    }
}

const SIZE: f64 = 10.0;
/// What one pass of a fit charges: 49 points, at 3 turns, 3 sizes and 5 steps each way.
const PASS: u64 = 49 * 225;

#[test]
fn req_cli_033_a_place_is_found_on_its_look_alike_mirrored_or_as_it_is() {
    let grid = Grid::new();
    let own = blots(30.0);
    // The other's middle is 2 pixels across and 1 down from where it is looked for.
    let (looked, true_at) = ([118.0, 41.0], [120.0, 40.0]);
    let (x, y) = (place([40.0, 40.0], SIZE, 9.0), place(looked, SIZE, 9.0));
    for (base, mirrored) in [(SAME, false), ([[-1.0, 0.0], [0.0, 1.0]], true)] {
        // The other holds at a step what the first holds at the step that `base` makes of it: each is its own inverse.
        let photo = halves(&own, true_at, |step| own(turned(base, step)));
        let (fit, charged) = work(|meter| photo.fit(&grid, &x, &y, meter));
        assert!(far(fit.at, true_at) < 0.6 && fit.apart < 0.1 && fit.contrast > 4.0, "{fit:?}");
        assert_eq!(fit.turn[0][0] < -0.8, mirrored, "{fit:?}");
        // The other way to lay it is much worse, and isn't followed after the first pass.
        assert_eq!(charged, 4 * PASS);
    }
    // In a photo so soft that the 2 ways lie nearer each other than a step a person sees, it isn't either.
    let faint = blots(2.0);
    let photo = halves(&faint, true_at, &faint);
    assert_eq!(work(|meter| photo.fit(&grid, &x, &y, meter)).1, 4 * PASS);
}

#[test]
fn req_cli_033_a_place_unlike_the_other_is_looked_at_once_and_one_just_alike_lies_on_it() {
    let grid = Grid::new();
    let (x, y) = (place([40.0, 40.0], SIZE, 9.0), place([120.0, 40.0], SIZE, 9.0));
    // Nothing is there: each way is as far off as the first's own contrast.
    let (fit, charged) = work(|meter| halves(blots(2.0), [120.0, 40.0], |_| 60.0).fit(&grid, &x, &y, meter));
    assert_eq!(charged, 2 * PASS);
    assert!(fit.contrast < 1e-9);
    // The same pixels at the same steps are no way apart.
    let photo = halves(blots(30.0), [120.0, 40.0], blots(30.0));
    let fit = photo.fit(&grid, &x, &y, &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!((fit.apart, fit.at, fit.turn), (0.0, [120.0, 40.0], SAME));
    // Of 2 ways as good the mirrored one is taken, and nothing is looked at closer where there is no contrast.
    let (fit, charged) = work(|meter| halves(|_| 0.0, [120.0, 40.0], |_| 0.0).fit(&grid, &x, &y, meter));
    assert_eq!((fit.apart, charged), (0.0, 2 * PASS));
    let [[a, b], [c, d]] = fit.turn;
    assert!(a * d - b * c < 0.0, "{fit:?}");
}

#[test]
fn req_cli_033_a_pass_finds_the_turn_the_size_and_the_move_among_its_steps() {
    let grid = Grid::new();
    let own = blots(30.0);
    let pass = (0.4, 0.3, 0.2);
    let from = Way { apart: f64::INFINITY, at: [120.0, 40.0], turned: 0.0, size: 1.0, turn: SAME };
    // The other is the first turned by an angle of the pass, larger or smaller, and moved by whole steps of 2 pixels.
    for (angle, larger, moved) in [(0.3, 0.8, [4.0, -2.0]), (-0.3, 1.2, [-2.0, 4.0]), (0.0, 1.2, [-4.0, -4.0]), (0.3, 1.0, [2.0, 2.0])] {
        let at = [120.0 + moved[0], 40.0 + moved[1]];
        // A step from the other's middle, turned back and made as large as the first's.
        let photo = halves(&own, at, |step| own(turned(turned_by(SAME, -angle, 1.0 / larger), step)));
        let seen = photo.seen(&grid.few, [40.0, 40.0], SIZE, SAME);
        let best = photo.nearer(&grid.few, &seen, (from, SAME), pass, SIZE);
        assert_eq!((best.turned, best.size), (angle, larger));
        assert!(close(&best.at, &at) && best.apart < 1.0, "{best:?}");
        turn(best.turn, turned_by(SAME, angle, larger));
        // From there no way of a pass is better, but for the one it stands on, which isn't.
        let again = photo.nearer(&grid.few, &seen, (best, SAME), (0.0, 0.0, 0.0), SIZE);
        assert_eq!((again.turned, again.size, again.at), (best.turned, best.size, best.at));
    }
    // Of ways as good the first is taken: turned back, smaller, and moved to the left and up.
    let flat = halves(|_| 0.0, [120.0, 40.0], |_| 0.0);
    let seen = flat.seen(&grid.few, [40.0, 40.0], SIZE, SAME);
    let first = flat.nearer(&grid.few, &seen, (Way { turned: 0.1, ..from }, SAME), pass, SIZE);
    assert!(close(&[first.turned, first.size, first.at[0], first.at[1]], &[-0.2, 0.8, 116.0, 36.0]), "{first:?}");
    // No fit is more than 1.4 times as large, nor less than 0.7.
    let photo = halves(&own, [120.0, 40.0], |step| own(step.map(|along| along / 1.5)));
    let seen = photo.seen(&grid.few, [40.0, 40.0], SIZE, SAME);
    let from = Way { size: 1.3, ..from };
    assert_eq!(photo.nearer(&grid.few, &seen, (from, SAME), (0.4, 0.3, 0.15), SIZE).size, 1.3);
}
