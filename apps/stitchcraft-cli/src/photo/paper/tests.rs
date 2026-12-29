//! The cases of the plain white paper round a thing, on small sheets drawn here.

use stitchcraft_core::Budget;
use stitchcraft_plan::Rgb;

use super::*;

/// Greys, by the lightness each has: 255 is 100, 236 is 93.4, 200 is 80.6 and 40 is 15.8.
const WHITE: [u8; 3] = [255; 3];
const DARK: [u8; 3] = [40; 3];

/// A sheet `width` × `height`, each pixel what `at` gives its place.
fn sheet((width, height): (usize, usize), at: impl Fn(usize, usize) -> [u8; 3]) -> Sheet {
    let pixel = |place: usize| at(place % width, place / width);
    Sheet::new(width, 4.0, (0..width * height).map(pixel).map(|[r, g, b]| Some(Rgb::new(r, g, b))).collect())
}

/// `sheet` without its paper; `subject` says how much each place is the subject.
fn cut(sheet: &Sheet, subject: Option<&dyn Fn(usize, usize) -> f64>) -> Option<Sheet> {
    let shares = subject.map(|share| (0..sheet.width * sheet.height).map(|at| share(at % sheet.width, at / sheet.width)).collect::<Vec<f64>>());
    without(sheet, shares.as_deref(), &mut Budget::DEFAULT.meter()).unwrap()
}

/// How many pixels are left.
fn left(sheet: Option<Sheet>) -> Option<usize> {
    sheet.map(|sheet| sheet.opaque().filter(|opaque| *opaque).count())
}

/// Whether a place lies in the square of `side` whose corner is `from` across and down.
fn square((x, y): (usize, usize), from: usize, side: usize) -> bool {
    (from..from + side).contains(&x) && (from..from + side).contains(&y)
}

#[test]
fn req_cli_047_paper_is_light_and_nearly_grey_and_goes_round_most_of_the_edge() {
    // The first `other` of the 100 pixels of the edge are dark, and a square in the middle.
    let of = |other: usize, paper: [u8; 3]| {
        let is_edge = |x: usize, y: usize| x == 0 || y == 0 || x == 25 || y == 25;
        let before = move |x: usize, y: usize| (0..y * 26 + x).filter(|at| is_edge(at % 26, at / 26)).count();
        sheet((26, 26), move |x, y| if (is_edge(x, y) && before(x, y) < other) || square((x, y), 10, 8) { DARK } else { paper })
    };
    assert_eq!(left(cut(&of(0, WHITE), None)), Some(64));
    // 80 of 100 are enough. The dark ones stay.
    assert_eq!([left(cut(&of(20, WHITE), None)), left(cut(&of(21, WHITE), None))], [Some(84), None]);
    assert!(cut(&of(0, [220; 3]), None).is_some());
    assert!(cut(&of(0, [200; 3]), None).is_none());
    assert!(cut(&of(0, [255, 235, 190]), None).is_none());
    // A clear edge is no paper, nor is one that is clear by a quarter.
    let clear = |rows: usize| {
        let pixel =
            |at: usize| (at / 26 >= rows).then(|| if square((at % 26, at / 26), 10, 8) { Rgb::new(40, 40, 40) } else { Rgb::new(255, 255, 255) });
        Sheet::new(26, 4.0, (0..676).map(pixel).collect())
    };
    assert_eq!([left(cut(&clear(0), None)), left(cut(&clear(6), None)), left(cut(&clear(26), None))], [Some(64), None, None]);
}

#[test]
fn req_cli_047_round_a_thing_that_fills_the_picture_the_paper_lies_in_all_4_corners() {
    // A dark cross whose 4 arms end at the middle of the sides, each `wide` of the 156 pixels of the edge, and a dark spot.
    let cross = |wide: usize, spot: Option<(usize, usize)>| {
        let arm = 12..12 + wide;
        sheet((40, 40), move |x, y| if arm.contains(&x) || arm.contains(&y) || spot == Some((x, y)) { DARK } else { WHITE })
    };
    // 96 of 156 are enough, and 92 aren't.
    assert_eq!([left(cut(&cross(15, None), None)).is_some(), left(cut(&cross(16, None), None)).is_some()], [true, false]);
    // The paper reaches 8 pixels along both sides of every corner.
    for (near, far) in [((7, 0), (8, 0)), ((32, 0), (31, 0)), ((7, 39), (8, 39)), ((32, 39), (31, 39))] {
        for [near, far] in [[near, far], [(near.1, near.0), (far.1, far.0)]] {
            assert!(cut(&cross(15, Some(near)), None).is_none(), "{near:?}");
            assert!(cut(&cross(15, Some(far)), None).is_some(), "{far:?}");
        }
    }
    // A white sky over dark land has 2 corners, however much of the edge it takes.
    assert!(cut(&sheet((40, 40), |_, y| if y < 28 { WHITE } else { DARK }), None).is_none());
}

#[test]
fn req_cli_047_a_pixel_has_4_beside_it_and_fewer_at_a_side() {
    let beside = |at: usize| Grid { width: 3, height: 3 }.beside(at).collect::<Vec<usize>>();
    assert_eq!([0, 2, 4, 6, 8].map(beside), [vec![1, 3], vec![1, 5], vec![3, 5, 1, 7], vec![7, 3], vec![7, 5]]);
}

#[test]
fn req_cli_047_the_bounds_of_the_paper_hold_what_lies_on_them() {
    assert_eq!([is_share(80, 100, SHARE), is_share(79, 100, SHARE), is_share(1, 2, REACHED), is_share(0, 1, REACHED)], [true, false, true, false]);
    assert_eq!([is_white([85.0, 6.0, 8.0]), is_white([84.9, 0.0, 0.0]), is_white([90.0, -8.0, 6.1])], [true, false, false]);
    let paper = [90.0, 1.0, 2.0];
    assert_eq!([is_near([84.0, 1.0, -2.0], paper), is_near([84.0, 1.0, -2.1], paper), is_near([96.0, 5.0, 2.0], paper)], [true, false, true]);
    assert_eq!([is_shade([55.0, 1.0, 2.0], paper), is_shade([54.9, 1.0, 2.0], paper)], [true, false]);
    assert_eq!([is_shade([98.0, 1.0, 2.0], paper), is_shade([98.1, 1.0, 2.0], paper)], [true, false]);
    assert_eq!([is_shade([70.0, 1.0, 8.0], paper), is_shade([70.0, 1.0, -4.1], paper), is_shade([70.0, 6.0, 6.0], paper)], [true, false, false]);
    // A paper a little green: 6 off along each axis is the most, and it is the difference that counts.
    let paper = [90.0, -3.0, 0.5];
    assert_eq!([is_shade([70.0, 3.0, 0.5], paper), is_shade([70.0, 3.1, 0.5], paper)], [true, false]);
    assert_eq!([is_shade([70.0, -3.0, 6.5], paper), is_shade([70.0, -3.0, 6.6], paper)], [true, false]);
    // 40 apart, a detour of 50 is a blend.
    let (from, to) = ([90.0, 0.0, 0.0], [50.0, 0.0, 0.0]);
    assert_eq!(
        [is_blend(from, [70.0, 5.0, 0.0], to), is_blend(from, [70.0, 5.1, 0.0], to), is_blend(from, [45.0, 0.0, 0.0], to)],
        [true, false, true]
    );
}

#[test]
fn req_cli_047_a_soft_shadow_goes_with_the_paper_and_a_thing_as_light_as_it_stays() {
    // Beside a dark square a shadow that gets lighter by 4 levels a pixel, less than 2.5 in lightness, down to 175.
    let shadow = sheet((60, 40), |x, y| match x {
        _ if square((x, y), 12, 16) => DARK,
        28..48 if (12..28).contains(&y) => [u8::try_from(175 + 4 * (x - 28)).unwrap(); 3],
        _ => WHITE,
    });
    // The sides of the shadow are a step, which isn't crossed, but they lie beside paper of nearly their colour. A pixel stays
    // at each of the 2 corners between the step and the square.
    assert_eq!(left(cut(&shadow, None)), Some(256 + 2));
    // A pale coat, 1.6 off the paper, behind a dark outline: it isn't reached.
    let coat = sheet((40, 40), |x, y| {
        if square((x, y), 12, 14) {
            [251, 250, 248]
        } else if square((x, y), 10, 18) {
            DARK
        } else {
            WHITE
        }
    });
    assert_eq!(left(cut(&coat, None)), Some(18 * 18));
}

#[test]
fn req_cli_047_a_pale_ground_cut_up_by_joints_is_no_paper() {
    // A square `from` pixels in from each side, in tiles between dark joints 10 apart. What lies round it is reached.
    let paved = |from: usize| {
        sheet((60, 60), move |x, y| {
            let inside = |at: usize| (from..60 - from).contains(&at);
            let joint = |at: usize| (at - from).is_multiple_of(10) || at + from + 1 == 60;
            if inside(x) && inside(y) && (joint(x) || joint(y)) { DARK } else { WHITE }
        })
    };
    assert!(cut(&paved(4), None).is_none());
    assert!(cut(&paved(20), None).is_some());
}

#[test]
fn req_cli_047_the_subject_is_no_paper_but_for_strips_along_it() {
    let dog = sheet((50, 50), |x, y| if square((x, y), 20, 5) { DARK } else { WHITE });
    assert_eq!(left(cut(&dog, None)), Some(25));
    let marked = |from: usize, wide: usize, high: usize, share: f64| {
        left(cut(&dog, Some(&move |x, y| if (from..from + wide).contains(&x) && (30..30 + high).contains(&y) { share } else { 0.49 })))
    };
    // A white body round the dark square stays, but for 3 pixels at each corner. Without a dark spot it is a grain of the paper.
    let body = |share: f64| left(cut(&dog, Some(&move |x, y| if square((x, y), 15, 15) { share } else { 0.0 })));
    assert_eq!([body(0.5), body(0.49)], [Some(225 - 12), Some(25)]);
    assert_eq!(marked(20, 10, 12, 1.0), Some(25));
    // Strips 4 pixels wide along the thing go, and 5 stay but for their ends' corners.
    let strip = |wide: usize| left(cut(&dog, Some(&move |x, y| if (15..40).contains(&x) && (25..25 + wide).contains(&y) { 1.0 } else { 0.0 })));
    assert_eq!(strip(4), Some(25));
    assert!(strip(5).is_some_and(|left| (25 + 105..=25 + 125).contains(&left)), "{:?}", strip(5));
}

#[test]
fn req_cli_047_grains_go_with_the_paper_and_nothing_else_is_no_paper() {
    let spot = |side: usize| sheet((40, 40), move |x, y| if square((x, y), 5, side) || square((x, y), 20, 10) { DARK } else { WHITE });
    assert_eq!([left(cut(&spot(3), None)), left(cut(&spot(4), None))], [Some(100), Some(116)]);
    let alone = |side: usize| sheet((40, 40), move |x, y| if square((x, y), 5, side) { DARK } else { WHITE });
    assert_eq!([left(cut(&alone(3), None)), left(cut(&alone(4), None)), left(cut(&alone(0), None))], [None, Some(16), None]);
}

#[test]
fn req_cli_047_the_blends_at_the_rim_take_the_thing_s_colour() {
    // A red square whose rim blends into the paper over 2 pixels; beside it, 3 pixels wide, a blue line that is no blend.
    let (red, blue) = ([150, 20, 30], [20, 40, 160]);
    let ring = |x: usize, y: usize, by: usize| square((x, y), 14 - by, 12 + 2 * by);
    let blend = |share: f64| [0, 1, 2].map(|at| super::super::sheet::code(f64::from(red[at]) * share + 255.0 * (1.0 - share)));
    let soft = sheet((40, 40), |x, y| {
        if ring(x, y, 0) {
            if x == 14 && (18..22).contains(&y) { blue } else { red }
        } else if ring(x, y, 1) {
            blend(0.7)
        } else if ring(x, y, 2) {
            blend(0.3)
        } else {
            WHITE
        }
    });
    let thing = cut(&soft, None).unwrap();
    let at = |x: usize, y: usize| thing.at(y * 40 + x);
    let is = |rgb: [u8; 3]| Some(super::super::colour(Rgb::new(rgb[0], rgb[1], rgb[2])));
    assert_eq!([at(19, 14), at(19, 13), at(19, 12), at(19, 11)], [is(red), is(red), is(red), None]);
    assert_eq!(at(25, 26), is(red));
    // Beside the blue line the rim is a blend of the paper and red, which isn't beside it: it is as it was, or blue.
    assert_eq!(at(14, 20), is(blue));
    assert_eq!(left(Some(thing)), Some(16 * 16));
}

#[test]
fn req_cli_047_a_rim_is_up_to_3_pixels_of_blends() {
    // From the paper into a red thing, one step at a time, over `wide` pixels.
    let red = [150.0, 20.0, 30.0];
    let edge = |wide: u8| {
        let blend = move |x: usize| (f64::from(u8::try_from(x).unwrap()) - 9.0) / f64::from(wide + 1);
        let soft = sheet((40, 40), move |x, y| {
            if !square((x, y), 10, 20) {
                return WHITE;
            }
            // How many pixels from the thing's edge, the first being 1.
            let depth = [x - 9, y - 9, 30 - x, 30 - y].into_iter().min().unwrap();
            let share = blend(9 + depth).min(1.0);
            red.map(|level| super::super::sheet::code(level * share + 255.0 * (1.0 - share)))
        });
        let thing = cut(&soft, None).unwrap();
        (10..15).map(|x| thing.at(20 * 40 + x)).collect::<Vec<_>>()
    };
    let is_red = |wide: u8| edge(wide).into_iter().map(|at| at == Some(super::super::colour(Rgb::new(150, 20, 30)))).collect::<Vec<bool>>();
    assert_eq!(is_red(3), [true; 5]);
    // Of 4, the fourth is its own colour, which the 3 before it take.
    assert_eq!(is_red(4), [false, false, false, false, true]);
    assert!(edge(4)[..4].iter().all(|at| *at == edge(4)[3]));
}

#[test]
fn req_cli_047_finding_the_paper_charges_16_for_every_pixel() {
    let plain = sheet((10, 6), |_, _| WHITE);
    let look = |work: u64| without(&plain, None, &mut Budget { max_work: work, ..Budget::DEFAULT }.meter()).map(|thing| thing.is_some());
    assert_eq!((look(960), look(959).is_err()), (Ok(false), true));
}

#[test]
fn req_cli_049_a_picture_is_cut_out_of_its_paper_when_a_pixel_of_its_edge_is_see_through() {
    // A picture 5 pixels wide and 4 high, white, the pixel `at` as solid as `alpha`.
    let cut = |at: usize, alpha: u8| {
        let rgba: Vec<u8> = (0..20).flat_map(|pixel| [255, 255, 255, if pixel == at { alpha } else { 255 }]).collect();
        is_cut_out(Pixels { width: 5, height: 4, rgba: &rgba })
    };
    // The tracer keeps a pixel from half solid on.
    assert_eq!([0, 127, 128, 255].map(|alpha| cut(0, alpha)), [true, true, false, false]);
    // Any side, and not inside.
    assert_eq!([2, 5, 9, 17, 6, 13].map(|at| cut(at, 0)), [true, true, true, true, false, false]);
}

#[test]
fn req_cli_060_a_circle_grows_what_it_goes_round_and_drops_what_it_does_not_fit() {
    let grid = Grid { width: 9, height: 7 };
    let drawn =
        |these: &[bool]| these.chunks(9).map(|row| row.iter().map(|one| if *one { '#' } else { '.' }).collect::<String>()).collect::<Vec<_>>();
    let of = |rows: [&str; 7]| rows.concat().chars().map(|one| one == '#').collect::<Vec<bool>>();
    let one = of([".........", ".........", ".........", "....#....", ".........", ".........", "........#"]);
    assert_eq!(drawn(&grid.grown(&one, 0)), drawn(&one));
    assert_eq!(drawn(&grid.grown(&one, 1)), [".........", ".........", "....#....", "...###...", "....#....", "........#", ".......##"]);
    assert_eq!(drawn(&grid.grown(&one, 2)), [".........", "...###...", "..#####..", "..#####..", "..#######", "...######", "......###"]);
    // 2 in a row, whose circles overlap.
    let two = of(["#..#.....", ".........", ".........", ".........", ".........", ".........", "........."]);
    assert_eq!(drawn(&grid.grown(&two, 2))[..3], ["######...", "######...", "#####...."].map(str::to_string));
    // A bar 1 thick goes, but for its root, where a circle still fits, and a block 3 thick stays.
    let both = of(["#########", "#########", "#########", "...#.....", "...#.....", "...#.....", "........."]);
    assert_eq!(drawn(&grid.opened(&both, 1)), ["#########", "#########", "#########", "...#.....", ".........", ".........", "........."]);
}
