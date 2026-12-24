//! The look-alike step's parts, one by one, on small cloths and numbers made up here (`REQ-CLI-033`): each result worked
//! out by hand. `photo::tests` has the step whole, on faces.

use stitchcraft_core::Budget;

use super::*;

/// The threads of the cloths here: greys of these lightnesses.
const GREYS: [f64; 4] = [80.0, 20.0, 30.0, 50.0];

fn grey(l: f64) -> Colour {
    [l, 0.0, 0.0]
}

/// A cloth 40 × 40 pixels, 10 to the millimetre, so that a square millimetre is 100 of them: each pixel aims at the
/// lightness and is laid in the thread that `at` gives, or is transparent.
fn cloth(at: impl Fn(usize, usize) -> Option<(f64, u16)>) -> Cloth {
    let pixels: Vec<_> = (0..1600).map(|pixel| at(pixel % 40, pixel / 40).map(|(l, thread)| (grey(l), thread))).collect();
    Cloth::drawn(40, 10.0, &GREYS.map(grey), &pixels)
}

/// The pixels of a cloth 40 wide from `x` on `wide` across, and from `y` on `high` down.
fn block(x: usize, y: usize, wide: usize, high: usize) -> Vec<usize> {
    (y..y + high).flat_map(|y| (x..x + wide).map(move |x| y * 40 + x)).collect()
}

/// A patch in `thread` at `middle`, `mm2` large, that stands out by 9 from pixels of the first thread.
fn part(thread: u16, middle: [f64; 2], mm2: f64) -> Part {
    let outline = (0..25).map(|at| [number(at % 5) / 5.0 - 0.4, number(at / 5) / 5.0 - 0.4]).collect();
    Part { thread, pixels: Vec::new(), mm2, whole: mm2, middle, outline, colour: grey(20.0), stands: 9.0, round: vec![4, 0, 0, 0] }
}

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

#[test]
fn req_cli_033_a_pair_found_on_the_sheet_lies_between_the_pixels_it_is_laid_in_and_a_turn_is_taken_back() {
    let pair = |sides: [(usize, usize); 2], times: f64| {
        let pair = finer(Pair { from: [3.0, 5.0], to: [7.0, 1.0], size: 2.5, turn: SAME }, sides, times);
        (pair.from, pair.to, pair.size)
    };
    assert_eq!(pair([(20, 10), (24, 12)], 2.0), ([6.5, 10.5], [14.5, 2.5], 5.0));
    // 5 times as fine across and 4 down, as sides rounded to whole pixels may be: the third pixel's middle is 17.
    assert_eq!(pair([(50, 10), (48, 12)], 4.5), ([17.0, 21.5], [37.0, 5.5], 11.25));
    assert_eq!(back([[4.0, 3.0], [2.0, 4.0]]), [[0.4, -0.3], [-0.2, 0.4]]);
    assert_eq!((less([5.0, 7.0], [2.0, 3.0]), added([5.0, 7.0], [2.0, 3.0])), ([3.0, 4.0], [7.0, 10.0]));
}

#[test]
fn req_cli_033_a_patch_is_at_a_place_that_it_reaches_and_isnt_much_larger_than() {
    let cloth = cloth(|_, _| Some((80.0, 0)));
    // The pixel at (13, 12), and a place 5 large: 4 from its middle at the most, and 12 times 25 pixels, 3 mm².
    let at = |middle: [f64; 2], whole: f64| Part { pixels: vec![12 * 40 + 13], ..part(1, [0.0; 2], whole) }.is_at(middle, 5.0, &cloth);
    assert_eq!([[9.0, 12.0], [8.9, 12.0], [13.0, 16.0], [13.0, 16.1]].map(|middle| at(middle, 1.0)), [true, false, true, false]);
    // 3 across and 2 down is within 4, and 3 and 3 isn't.
    assert_eq!([[10.0, 10.0], [10.0, 9.0], [16.0, 15.0]].map(|middle| at(middle, 1.0)), [true, false, false]);
    assert_eq!([3.0, 3.1].map(|whole| at([13.0, 12.0], whole)), [true, false]);
}

#[test]
fn req_cli_033_a_thread_stands_out_by_the_mean_of_what_lies_round() {
    let cloth = cloth(|_, _| Some((80.0, 0)));
    let part = Part { round: vec![1, 0, 0, 3], ..part(1, [0.0; 2], 1.0) };
    // One pixel 60 lighter than thread 1 and 3 that are 30 lighter; and from thread 2, 50 and 20.
    assert_eq!([1, 2].map(|thread| part.against(thread, &cloth)), [37.5, 27.5]);
    assert_eq!(Part { round: vec![0; 4], ..part }.against(1, &cloth), 0.0);
}

#[test]
fn req_cli_033_a_small_patch_is_told_with_its_holes_and_what_lies_round_it() {
    // 7 × 6 pixels in thread 1 with a hole of 2 in thread 2. The photo is lighter close round it than further out.
    let own = block(12, 15, 7, 6);
    let hole = block(15, 17, 2, 1);
    let close = |x: usize, y: usize| (11..20).contains(&x) && (14..22).contains(&y);
    let cloth = cloth(|x, y| {
        let at = y * 40 + x;
        Some(if hole.contains(&at) {
            (95.0, 2)
        } else if own.contains(&at) {
            (if x == 12 { 27.0 } else { 20.0 }, 1)
        } else if close(x, y) {
            (90.0, 0)
        } else {
            (60.0, 0)
        })
    });
    let colours: Vec<Colour> = (0..400)
        .map(|at| {
            // The sheet has a pixel for 2 × 2 of the cloth's: the patch and what is next to it, or further out.
            let (x, y) = (at % 20, at / 20);
            grey(if (6..9).contains(&x) && (8..10).contains(&y) {
                20.0
            } else if (4..11).contains(&x) && (6..12).contains(&y) {
                90.0
            } else {
                60.0
            })
        })
        .collect();
    let patches = cloth.patches(&mut meter()).unwrap();
    let parts = small(&cloth, &patches, &colours, &mut meter()).unwrap();
    let [part] = parts.as_slice() else { panic!("{parts:?}") };
    assert_eq!((part.thread, part.pixels.len(), part.mm2, part.whole, part.middle), (1, 40, 0.4, 0.42, [15.0, 17.5]));
    // Of 2 rings of pixels, 26 and 30, none in the hole.
    assert_eq!(part.round, [56, 0, 0, 0]);
    assert_eq!(part.outline.len(), 42);
    assert!((part.outline[0][0] + 3.0 / 42.0_f64.sqrt()).abs() < 1e-12 && (part.outline[0][1] + 2.5 / 42.0_f64.sqrt()).abs() < 1e-12);
}

/// The mean of `colours` over the pixels of `cloth` that `keep` keeps.
fn mean_of(cloth: &Cloth, colours: &[Colour], keep: impl Fn(usize) -> bool) -> f64 {
    let kept: Vec<f64> = (0..cloth.laid.len()).filter(|at| keep(*at)).map(|at| colours[cloth.on_sheet(at)][0]).collect();
    kept.iter().sum::<f64>() / number(kept.len())
}

#[test]
fn req_cli_033_a_small_patch_stands_out_from_what_lies_2_to_8_pixels_from_it() {
    let own = block(18, 18, 6, 6);
    let cloth = cloth(|x, y| Some(if own.contains(&(y * 40 + x)) { (20.0, 1) } else { (80.0, 0) }));
    // Another colour in each pixel of the sheet.
    let colours: Vec<Colour> = (0..400).map(|at| grey(number(at * at % 97))).collect();
    let steps = |at: usize| {
        let past = |along: usize| 18usize.saturating_sub(along) + along.saturating_sub(23);
        past(at % 40) + past(at / 40)
    };
    let parts = small(&cloth, &cloth.patches(&mut meter()).unwrap(), &colours, &mut meter()).unwrap();
    let (inside, round) = (mean_of(&cloth, &colours, |at| steps(at) == 0), mean_of(&cloth, &colours, |at| (2..=8).contains(&steps(at))));
    assert!((parts[0].colour[0] - inside).abs() < 1e-9 && (parts[0].stands - (inside - round).abs()).abs() < 1e-9);
}

#[test]
fn req_cli_033_a_patch_is_small_from_3_tenths_of_a_square_millimetre_to_12_and_off_every_side() {
    let colours = vec![grey(50.0); 400];
    let found = |own: Vec<usize>| {
        let cloth = cloth(|x, y| Some(if own.contains(&(y * 40 + x)) { (20.0, 1) } else { (80.0, 0) }));
        // But for the large one round it.
        small(&cloth, &cloth.patches(&mut meter()).unwrap(), &colours, &mut meter()).unwrap().iter().any(|part| part.thread == 1)
    };
    // 30 pixels, one fewer, 1,200 and one more.
    let one_more = |mut own: Vec<usize>| {
        own.push(own[0] - 40);
        own
    };
    assert_eq!([block(10, 10, 5, 6), block(10, 10, 5, 6)[1..].to_vec()].map(found), [true, false]);
    assert_eq!([block(2, 4, 36, 33), one_more(block(2, 4, 36, 33))].map(|own| own.len()), [1188, 1189]);
    assert_eq!([block(2, 5, 30, 34), block(2, 5, 40 - 5, 34)].map(|own| (own.len(), found(own))), [(1020, true), (1190, true)]);
    let most = [block(1, 1, 38, 31), block(1, 32, 22, 1)].concat();
    assert_eq!((most.len(), found([most.clone(), block(23, 32, 1, 1)].concat()), found(most)), (1200, false, true));
    // One that touches a side isn't.
    assert!(!found(block(0, 10, 6, 6)) && !found(block(10, 34, 6, 6)));
}

#[test]
fn req_cli_033_a_mean_is_of_all_the_colours_and_none_of_none() {
    assert_eq!(mean([[1.0, 2.0, 3.0], [3.0, 6.0, 9.0]].into_iter()), Some([2.0, 4.0, 6.0]));
    assert_eq!(mean(std::iter::empty()), None);
}

#[test]
fn req_cli_033_patches_are_compared_that_lie_apart_as_large_in_one_colour_and_told_from_what_is_round_them() {
    // 4 mm² each: 1.3 times 2 mm is 26 pixels, and 30 mm are 300.
    let at = |gap: f64, colour: f64| comparable(&part(1, [5.0, 5.0], 4.0), &part(1, [5.0 + gap, 5.0], 4.0), colour, 10.0);
    assert_eq!([25.0, 26.0, 27.0, 299.0, 300.0].map(|gap| at(gap, 0.0)), [false, false, true, true, false]);
    assert_eq!([14.0, 14.5].map(|colour| at(100.0, colour)), [true, false]);
    let large = |sizes: [f64; 2]| comparable(&part(1, [0.0; 2], sizes[0]), &part(1, [90.0, 0.0], sizes[1]), 0.0, 10.0);
    assert_eq!([[2.6, 1.0], [1.0, 2.6], [2.7, 1.0], [1.0, 2.7]].map(large), [true, true, false, false]);
    let stands = |out: [f64; 2]| {
        let [x, y] = [0, 1].map(|at| Part { stands: out[at], ..part(1, [number(at) * 90.0, 0.0], 1.0) });
        comparable(&x, &y, 0.0, 10.0)
    };
    assert_eq!([[6.0, 9.0], [9.0, 6.0], [5.9, 9.0], [9.0, 5.9]].map(stands), [true, true, false, false]);
}

#[test]
fn req_cli_033_patches_are_alike_by_shape_less_for_colour_and_for_size() {
    assert_eq!([0.55, 0.54].map(|shape| alike(shape, 0.0, 1.0)), [Some(0.55), None]);
    // A fifth less for a colour 10 off, and 0.15 less for one 2.6 times as large, or half of that for 1.8 times.
    for (larger, want) in [(1.0, 0.6), (1.8, 0.525), (2.6, 0.45)] {
        assert!(alike(0.8, 10.0, larger).is_some_and(|alike| (alike - want).abs() < 1e-12), "{larger}");
    }
}

#[test]
fn req_cli_033_each_patch_is_weighed_against_each_that_it_may_be_like() {
    let cloth = cloth(|_, _| Some((80.0, 0)));
    // 2 squares alike 9 mm apart, and a third too near both, right between them.
    let parts = [part(1, [0.0, 0.0], 100.0), part(2, [300.0 / 2.0, 0.0], 100.0), part(2, [75.0, 0.0], 100.0)];
    let mut left = meter();
    let like = Likeness::of(&cloth, &parts, &mut left).unwrap();
    assert_eq!(like, Likeness { like: vec![vec![(1, 1.0)], vec![(0, 1.0)], vec![]], pairs: vec![(0, 1, 1.0)] });
    // 3 × 3 pairs looked at, and one compared: 25 pixels at 5 angles.
    assert_eq!(Budget::DEFAULT.max_work - left.work_left(), 9 + 125);
}

/// The likeness of `count` patches of which each of `pairs` are alike.
fn like(count: usize, pairs: &[(usize, usize, f64)]) -> Likeness {
    let mut like = Likeness { like: vec![Vec::new(); count], pairs: Vec::new() };
    pairs.iter().for_each(|(i, k, alike)| like.add(*i, *k, *alike));
    like
}

#[test]
fn req_cli_033_a_twin_is_the_one_most_like_a_patch_that_the_patch_is_most_like_too() {
    assert_eq!([0.45, 0.44].map(|alike| like(2, &[(0, 1, alike)]).twin(0)), [Some(1), None]);
    let three = like(3, &[(0, 1, 0.6), (1, 2, 0.7)]);
    assert_eq!([0, 1, 2].map(|of| three.twin(of)), [None, Some(2), Some(1)]);
    // Of 2 as like it, the first.
    assert_eq!(like(3, &[(0, 1, 0.5), (0, 2, 0.5)]).twin(0), Some(1));
    assert_eq!((three.next(1, 2), three.next(1, 0), three.next(0, 1)), (0.6, 0.7, 0.0));
}

/// 2 patches of 10 × 10 pixels, laid in threads 1 and 2 on thread 0, whose pixels aim at `aims`.
fn two(aims: [f64; 2]) -> (Cloth, [Part; 2]) {
    let [x, y] = [block(5, 5, 10, 10), block(25, 5, 10, 10)];
    let cloth = cloth(|across, down| {
        let at = down * 40 + across;
        Some(if x.contains(&at) {
            (aims[0], 1)
        } else if y.contains(&at) {
            (aims[1], 2)
        } else {
            (80.0, 0)
        })
    });
    (cloth, [Part { pixels: x, ..part(1, [9.5, 9.5], 1.0) }, Part { pixels: y, ..part(2, [29.5, 9.5], 1.0) }])
}

/// The threads that `same_thread` leaves the 2 patches in, and which it says it changed.
fn after((mut cloth, parts): (Cloth, [Part; 2]), alike: f64) -> ([Option<u16>; 2], Vec<usize>) {
    let done = same_thread(&mut cloth, &parts, &like(2, &[(0, 1, alike)]));
    (parts.map(|part| cloth.at(part.pixels[0])), done)
}

#[test]
fn req_cli_033_2_look_alikes_take_the_thread_that_stands_out_more_unless_that_costs_too_much() {
    let both = ([Some(1); 2], vec![0, 1]);
    let stay = ([Some(1), Some(2)], Vec::new());
    // Thread 1 is 60 from what lies round, and thread 2 is 50. A pixel that aims at 30 loses 10 for it, the most there is.
    assert_eq!(after(two([20.0, 30.0]), 0.45), both);
    // So does one that aims at 40, 20 from the one and 10 from the other.
    assert_eq!(after(two([20.0, 40.0]), 0.9), both);
    assert_eq!(after(two([20.0, 30.0]), 0.44), stay);
    // Whichever comes first.
    let (cloth, [x, y]) = two([20.0, 30.0]);
    assert_eq!(after((cloth, [y, x]), 0.9), ([Some(1); 2], vec![0, 1]));
    // In threads of 19 and 30 it would lose 11, however far off it is itself.
    for aim in [30.0, 45.0] {
        let (mut cloth, parts) = two([19.0, aim]);
        cloth.threads[1].colour = grey(19.0);
        assert_eq!(after((cloth, parts), 0.9), stay, "{aim}");
    }
}

#[test]
fn req_cli_033_look_alikes_stay_that_are_too_small_beside_the_thread_or_like_a_third() {
    let stay = ([Some(1), Some(2)], Vec::new());
    for at in [0, 1] {
        let (cloth, mut parts) = two([20.0, 30.0]);
        parts[at].mm2 = 0.99;
        assert_eq!(after((cloth, parts), 0.9), stay, "{at}");
    }
    // The other's thread lies beside it already.
    let (cloth, mut parts) = two([20.0, 30.0]);
    parts[1].round = vec![4, 1, 0, 0];
    assert_eq!(after((cloth, parts), 0.9), stay);
    // A third is as like either, but for 0.08.
    for (third, changed) in [(0.8, true), (0.85, false)] {
        for of in [0, 1] {
            let (mut cloth, parts) = two([20.0, 30.0]);
            let done = same_thread(&mut cloth, &parts, &like(3, &[(0, 1, 0.9), (of, 2, third)]));
            assert_eq!(done.len(), if changed { 2 } else { 0 }, "{third} {of}");
        }
    }
    // Laid alike already, nothing is done.
    let (cloth, mut parts) = two([20.0, 30.0]);
    parts[1].thread = 1;
    assert_eq!(after((cloth, parts), 0.9), stay);
}

#[test]
fn req_cli_033_a_place_has_lost_its_patch_when_little_of_it_is_laid_in_the_thread() {
    assert_eq!(
        [(30.0, 0.0), (29.0, 0.0), (100.0, 15.0), (100.0, 16.0)].map(|(count, standing)| missing(count, standing, 100.0)),
        [true, false, true, false]
    );
    // Half a square millimetre at the least, and a third of the place and a little.
    assert_eq!(
        [(50.0, 100.0), (49.0, 100.0), (70.0, 200.0), (69.0, 200.0)].map(|(size, count)| as_large(size, count, 100.0)),
        [true, false, true, false]
    );
    assert_eq!([200.0, 201.0].map(|size| as_large(size, 100.0, 100.0)), [true, false]);
    // 20 in both of 2 of 50 are a quarter of the 80 there are.
    assert_eq!([20.0, 19.0].map(|common| lies_on(common, 50.0, 50.0)), [true, false]);
    assert!(lies_on(24.0, 90.0, 30.0) && !lies_on(23.0, 90.0, 30.0));
}

/// Where the lost patch lies: 12 × 10 pixels, just as large as the engine sews.
fn lost() -> Vec<usize> {
    block(14, 15, 12, 10)
}

/// The pixels that come back in thread 1 at [`lost`] on `cloth`, where `before` was laid.
fn again(cloth: &Cloth, before: &Cloth, twins: &[&Part]) -> Option<Vec<usize>> {
    twin(cloth, &before.laid, 1, &lost(), twins, &mut meter()).unwrap()
}

/// All in thread 0, dark as `l` in the pixels `dark` and light elsewhere.
fn dark(dark: Vec<usize>, l: f64) -> Cloth {
    cloth(move |x, y| Some((if dark.contains(&(y * 40 + x)) { l } else { 80.0 }, 0)))
}

#[test]
fn req_cli_033_a_lost_patch_comes_back_in_the_pixels_nearest_its_thread() {
    let cloth = dark(lost(), 20.0);
    assert_eq!(again(&cloth, &cloth, &[]), Some(lost()));
    // A pixel at 44 is 36 from the thread there and 24 from the patch's, nearer by just enough; one at 45 isn't.
    let of_2_threads = [44.0, 45.0].map(|l| {
        let mut cloth = dark(lost(), l);
        cloth.threads.truncate(2);
        again(&cloth, &cloth, &[]).is_some()
    });
    assert_eq!(of_2_threads, [true, false]);
    // A thin tail stays behind but for its first 2 pixels, and so does a dark place apart from it.
    let tail = dark([lost(), block(26, 18, 4, 1), block(14, 11, 3, 1)].concat(), 20.0);
    let mut most = [lost(), block(26, 18, 2, 1)].concat();
    most.sort_unstable();
    assert_eq!(again(&tail, &tail, &[]), Some(most));
    // Where the photo is dark all round, it reaches 4 pixels past its place, and is too large.
    let all = dark((0..1600).collect(), 20.0);
    assert_eq!(again(&all, &all, &[]), None);
    let wide = twin(&all, &all.laid, 1, &block(10, 10, 20, 20), &[], &mut meter()).unwrap().unwrap();
    assert_eq!(wide.len(), 400 + 80 + 84 + 88 + 92);
}

#[test]
fn req_cli_033_a_small_one_comes_back_as_large_as_the_engine_sews() {
    // 10 × 10 pixels, and one more to each side: 140, over the 120 there must be. 12 × 10 stay as they are.
    let small = dark(block(15, 15, 10, 10), 20.0);
    let grown = again(&small, &small, &[]).unwrap();
    assert_eq!((grown.len(), grown.contains(&(14 * 40 + 15)), grown.contains(&(14 * 40 + 14))), (140, true, false));
    // 7 × 8 grow by one pixel to each side, and by one more with those at the corners: 11 × 12 but for its own 4.
    let smaller = dark(block(16, 16, 7, 8), 20.0);
    assert_eq!(again(&smaller, &smaller, &[]).unwrap().len(), 11 * 12 - 4);
    let nearly = dark(block(15, 15, 11, 10), 20.0);
    assert_eq!(again(&nearly, &nearly, &[]).unwrap().len(), 110 + 42);
    // With nothing but transparent pixels round it, it can't grow, and doesn't come back.
    for wide in [10, 11] {
        let own = block(15, 15, wide, 10);
        let alone = cloth(|x, y| own.contains(&(y * 40 + x)).then_some((20.0, 0)));
        assert_eq!(again(&alone, &alone, &[]), None, "{wide}");
    }
}

#[test]
fn req_cli_033_a_patch_stays_away_where_one_stands_or_something_changed() {
    let laid = |own: Vec<usize>| {
        let place = lost();
        cloth(move |x, y| {
            let at = y * 40 + x;
            Some((if place.contains(&at) || own.contains(&at) { 20.0 } else { 80.0 }, u16::from(own.contains(&at))))
        })
    };
    // 100 pixels that stand there are one the engine sews; 99 are none.
    let standing = laid(block(14, 15, 10, 10));
    assert_eq!(again(&standing, &standing, &[]), None);
    let fewer = laid(block(14, 15, 10, 10)[1..].to_vec());
    assert_eq!(again(&fewer, &fewer, &[]), Some(lost()));
    // Another patch of the thread 5 pixels off touches one that reaches it.
    let beside = [lost(), block(26, 15, 5, 10)].concat();
    let touching = cloth(|x, y| Some((if beside.contains(&(y * 40 + x)) { 20.0 } else { 80.0 }, u16::from(x == 30 && (15..25).contains(&y)))));
    assert_eq!(again(&touching, &touching, &[]), None);
    // Something in the place, or in what comes back beside it, was changed since.
    let cloth = dark([lost(), block(26, 15, 2, 10)].concat(), 20.0);
    assert_eq!(again(&cloth, &cloth, &[]).unwrap().len(), 140);
    for changed in [18 * 40 + 18, 18 * 40 + 27] {
        let mut before = cloth.clone();
        before.set(&[changed], 3);
        assert_eq!(again(&cloth, &before, &[]), None, "{changed}");
    }
}

#[test]
fn req_cli_033_a_patch_doesnt_come_back_over_one_of_another_pair() {
    let cloth = dark(lost(), 20.0);
    // 3 of its 10 pixels would be taken, or 4.
    for (taken, back) in [(3, true), (4, false)] {
        let pixels = [block(14, 15, taken, 1), block(1, 1, 10 - taken, 1)].concat();
        let other = Part { pixels, ..part(3, [0.0; 2], 0.1) };
        assert_eq!(again(&cloth, &cloth, &[&other]).is_some(), back, "{taken}");
    }
}

#[test]
fn req_cli_033_what_is_laid_in_the_thread_already_counts_as_the_thread_round_it() {
    // 50 of the pixels are laid in it, too few to sew: they would be sewn in thread 0, which most of the pixels round
    // are laid in, 36 from a pixel at 44. In thread 3, 6 from it, none would come back.
    let own = block(14, 15, 5, 10);
    let round = |thread: u16| {
        let (own, place) = (own.clone(), lost());
        cloth(move |x, y| {
            let at = y * 40 + x;
            let near = (12..28).contains(&x) && (13..27).contains(&y);
            Some(if own.contains(&at) {
                (44.0, 1)
            } else if place.contains(&at) {
                (44.0, 0)
            } else {
                // A few pixels of another thread beside them change nothing.
                (80.0, if near && (y != 14 || x < 16) { thread } else { 2 })
            })
        })
    };
    assert_eq!([0, 3].map(round).map(|cloth| again(&cloth, &cloth, &[]).is_some()), [true, false]);
}

#[test]
fn req_cli_033_the_pixels_round_a_patch_are_counted_by_their_threads() {
    let cloth = cloth(|x, y| (y > 0).then_some((80.0, if x < 12 { 3 } else { 0 })));
    let own = Area::of(&cloth, &block(12, 1, 3, 2), 5);
    // 2 pixels to its left, and to its right and below 5; above it is nothing.
    assert_eq!(threads_round(&cloth, &own.grown(false), &own), [5, 0, 0, 2]);
}

#[test]
fn req_cli_033_an_outline_covers_the_cells_its_points_lie_in_and_those_between() {
    let covered = |points: &[[f64; 2]]| {
        let cells = drawn(points.iter().copied());
        assert_eq!(cells.len(), 33 * 33);
        cells.iter().enumerate().filter(|(_, covered)| **covered).map(|(at, _)| (at % 33, at / 33)).collect::<Vec<_>>()
    };
    // The middle is the cell 16 across and 16 down, and 10 cells are the outline's own side.
    assert_eq!(covered(&[[0.0, 0.0]]), [(16, 16), (17, 16), (16, 17), (17, 17)]);
    assert_eq!(covered(&[[0.3, -0.52]]), [(19, 11), (20, 11), (19, 12), (20, 12)]);
    // One past the picture covers none, on any side.
    for past in [[1.7, 0.0], [-1.7, 0.0], [0.0, 1.7], [0.0, -1.7]] {
        assert_eq!(covered(&[past]), []);
    }
    // A cell is covered with those beside it when they hold over 4 fifths of the most: 5, and not 4 of them.
    let points = |far: usize| [vec![[0.0, 0.0]; 5], vec![[1.0, 1.0]; far]].concat();
    assert_eq!((covered(&points(4)).len(), covered(&points(5)).len()), (4, 8));
    let split = [vec![[0.0, 0.0]; 5], vec![[1.0, 1.0]; 2], vec![[0.9, 1.0]; 1], vec![[1.0, 0.9]; 1], vec![[0.9, 0.9]; 1]].concat();
    assert_eq!(covered(&split).len(), 5);
}

#[test]
fn req_cli_033_2_outlines_have_in_common_what_both_cover_laid_on_each_other() {
    let at = |middle: [f64; 2], outline: Vec<[f64; 2]>| Part { outline, ..part(1, middle, 1.0) };
    let middle = [0.0, 0.0];
    // 4 cells of 8.
    let half = common(&at([0.0; 2], vec![middle]), &at([50.0, 0.0], vec![middle, [1.0, 1.0]]));
    assert_eq!(half, 0.5);
    // A shape like an L, and the same in a mirror between them, whichever way they lie apart, or as it is.
    let corner: Vec<[f64; 2]> =
        (0..400).map(|k| [number(k % 20) / 10.0 - 0.75, number(k / 20) / 10.0 - 0.75]).filter(|[x, y]| *x < -0.2 || *y > 0.4).collect();
    for (to, mirrored) in [([50.0, 0.0], [-1.0, 1.0]), ([0.0, 50.0], [1.0, -1.0]), ([50.0, 20.0], [1.0, 1.0])] {
        let other = corner.iter().map(|[x, y]| [x * mirrored[0], y * mirrored[1]]).collect();
        let shape = common(&at([0.0; 2], corner.clone()), &at(to, other));
        assert!(shape > 0.95, "{to:?}: {shape}");
    }
    // A little askew either way, it is the same still, and much less so 24 degrees further.
    let askew = |degrees: f64| {
        let turn = turned_by(SAME, math::to_radians(degrees), 1.0);
        common(&at([0.0; 2], corner.clone()), &at([50.0, 0.0], corner.iter().map(|point| turned(turn, *point)).collect()))
    };
    for degrees in [-24.0, -12.0, 0.0, 12.0, 24.0] {
        assert!(askew(degrees) > 0.9, "{degrees}: {}", askew(degrees));
    }
    assert!(askew(48.0) < 0.85 && askew(-48.0) < 0.85, "{} {}", askew(48.0), askew(-48.0));
    // Neither: turned by a quarter it is another shape.
    let turned = corner.iter().map(|[x, y]| [-y, *x]).collect();
    assert!(common(&at([0.0; 2], corner.clone()), &at([50.0, 0.0], turned)) < 0.9);
}

#[test]
fn req_cli_033_an_area_knows_the_pixels_of_its_window_and_those_beside_them() {
    let cloth = cloth(|_, _| Some((80.0, 0)));
    // The pixel at (4, 5) in a window of 3 × 3, and one in a corner, whose window stops at the sides.
    let area = Area::of(&cloth, &[5 * 40 + 4], 1);
    assert_eq!((area.left, area.top, area.width, area.height), (3, 4, 3, 3));
    let places = |pixels: &[(usize, usize)]| pixels.iter().map(|(x, y)| area.place(y * 40 + x)).collect::<Vec<_>>();
    assert_eq!(places(&[(3, 4), (4, 5), (5, 6)]), [Some(0), Some(4), Some(8)]);
    assert_eq!(places(&[(6, 5), (4, 7), (2, 5), (4, 3)]), [None; 4]);
    assert_eq!((area.on_cloth(4), area.on_cloth(8), area.pixels().collect::<Vec<_>>()), (5 * 40 + 4, 6 * 40 + 5, vec![5 * 40 + 4]));
    let beside = |at: usize, square: bool| area.beside(at, square).collect::<Vec<_>>();
    assert_eq!((beside(4, false), beside(4, true)), (vec![3, 5, 1, 7], vec![3, 5, 1, 7, 0, 2, 6, 8]));
    assert_eq!([0, 2, 6, 8].map(|at| beside(at, false)), [vec![1, 3], vec![1, 5], vec![7, 3], vec![7, 5]]);
    let corner = Area::of(&cloth, &[39 * 40 + 39], 2);
    assert_eq!((corner.left, corner.top, corner.width, corner.height), (37, 37, 3, 3));
}

#[test]
fn req_cli_033_an_area_is_filled_but_for_what_opens_to_its_window_s_edge() {
    let cloth = cloth(|_, _| Some((80.0, 0)));
    let ring: Vec<usize> = block(10, 10, 4, 4).into_iter().filter(|at| !block(11, 11, 2, 2).contains(at)).collect();
    let filled = |pixels: &[usize]| Area::of(&cloth, pixels, 1).filled().count();
    assert_eq!((ring.len(), filled(&ring)), (12, 16));
    // Without one side it holds nothing.
    let open: Vec<usize> = ring.iter().copied().filter(|at| *at != 11 * 40 + 13).collect();
    assert_eq!(filled(&open), 11);
    // Grown by a pixel to each side, and shrunk again; and the larger of 2 patches.
    let square = Area::of(&cloth, &block(10, 10, 3, 3), 2);
    assert_eq!((square.grown(false).count(), square.grown(true).count(), square.shrunk().count()), (21, 25, 1));
    let two = Area::of(&cloth, &[block(10, 10, 2, 1), block(14, 10, 3, 1)].concat(), 1);
    assert_eq!(two.largest().pixels().collect::<Vec<_>>(), block(14, 10, 3, 1));
}
