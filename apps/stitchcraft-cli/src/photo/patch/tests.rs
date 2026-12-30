//! Cases of a photo of a patch laid flat (`REQ-CLI-059` to `REQ-CLI-061`), on patches drawn here: thread that is lighter and darker
//! every few pixels, lit from one side, on a table that is lighter there too, with the patch's shadow on it.

use stitchcraft_core::math;
use stitchcraft_core::rng::fnv1a64;

use super::*;
use crate::photo::{apart, colour};
use stitchcraft_plan::Rgb;

/// The threads of the patch drawn here.
const NAVY: [f64; 3] = [30.0, 44.0, 110.0];
const GOLD: [f64; 3] = [222.0, 170.0, 40.0];
const RED: [f64; 3] = [190.0, 30.0, 40.0];
/// The table it lies on.
const CREAM: [f64; 3] = [226.0, 222.0, 208.0];

/// `rgb` in `light`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to 0 to 255.
fn lit(rgb: [f64; 3], light: f64) -> [u8; 4] {
    let [r, g, b] = rgb.map(|part| (part * light).round().clamp(0.0, 255.0) as u8);
    [r, g, b, 255]
}

/// A photo `width` × `height` of a disc of navy thread `reach` pixels round, with a gold border, a gold bar and a red square, on a
/// `table`, or nothing round it.
fn photo(size: (usize, usize), reach: f64, table: Option<[f64; 3]>) -> Vec<u8> {
    bordered(size, (reach, GOLD), table)
}

/// [`photo`] with a border in the thread `border`.
fn bordered((width, height): (usize, usize), (reach, border): (f64, [f64; 3]), table: Option<[f64; 3]>) -> Vec<u8> {
    let (across, down) = (number(width) / 2.0, number(height) / 2.0);
    let pixel = |x: usize, y: usize| {
        let (dx, dy) = (number(x) + 0.5 - across, number(y) + 0.5 - down);
        let far = (dx * dx + dy * dy).sqrt();
        let lamp = 1.12 - 0.24 * number(x) / number(width);
        if far > reach {
            // The shadow is darkest beside the patch, and 8 pixels wide.
            let shade = 1.0 - 0.18 * (1.0 - (far - reach) / 8.0).clamp(0.0, 1.0);
            return table.map_or([0; 4], |table| lit(table, (1.02 - 0.08 * number(x) / number(width)) * shade));
        }
        let thread = match () {
            () if far > reach * 0.88 => border,
            () if dx.abs() < reach * 0.6 && (dy + reach * 0.3).abs() < reach * 0.12 => GOLD,
            () if dx.abs() < reach * 0.2 && (dy - reach * 0.35).abs() < reach * 0.2 => RED,
            () => NAVY,
        };
        lit(thread, lamp * (1.0 + 0.1 * math::sin(number(x + 2 * y) * 1.9)))
    };
    (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| pixel(x, y)).collect()
}

/// How a patch is asked for, `longer` mm along its longer side.
fn asked(longer: f64) -> Asked<'static> {
    Asked { longer: Mm::new(longer).unwrap(), most: 8, named: None, laying: Laying::FIRST }
}

/// `rgba`, `width` × `height` pixels, laid as `asked`.
fn patch((width, height): (usize, usize), rgba: &[u8], asked: Asked<'_>) -> Patch {
    laid(Pixels { width, height, rgba }, asked).unwrap().expect("a patch")
}

/// How far the nearest of `colours` lies from `rgb`.
fn off(colours: &[Rgb], rgb: [f64; 3]) -> f64 {
    let [r, g, b, _] = lit(rgb, 1.0);
    colours.iter().map(|own| apart(colour(*own), colour(Rgb::new(r, g, b)))).fold(f64::INFINITY, f64::min)
}

/// The colour of `laid` a share `x` across and `y` down.
fn at(laid: &Laid, x: f64, y: f64) -> [u8; 4] {
    let place = |share: f64, side: usize| super::super::sheet::whole(share * number(side)).min(side - 1);
    laid.rgba.as_chunks::<4>().0[place(y, laid.height) * laid.width + place(x, laid.width)]
}

#[test]
fn req_cli_059_a_patch_is_laid_in_its_threads_and_its_light_is_no_colour() {
    let size = (300, 300);
    let Patch { laid, cut } = patch(size, &photo(size, 120.0, Some(CREAM)), asked(80.0));
    assert_eq!(laid.colours.len(), 3, "{:?}", laid.colours);
    assert!(cut && [NAVY, GOLD, RED].iter().all(|thread| off(&laid.colours, *thread) < 14.0), "{:?}", laid.colours);
    // The one that covers most comes first, and each part is one of them from its lit side to the other.
    let [navy, gold] = [at(&laid, 0.5, 0.53), at(&laid, 0.5, 0.35)];
    assert!(navy[2] > navy[0] && gold[0] > gold[2]);
    assert_eq!([0.12, 0.3, 0.7, 0.88].map(|x| at(&laid, x, 0.55)), [navy; 4]);
    assert_eq!([0.24, 0.4, 0.6, 0.76].map(|x| at(&laid, x, 0.35)), [gold; 4]);
    assert_eq!([(0.02, 0.5), (0.98, 0.5), (0.5, 0.02), (0.5, 0.98)].map(|(x, y)| at(&laid, x, y)), [gold; 4]);
    assert!(at(&laid, 0.5, 0.67)[0] > 120 && at(&laid, 0.5, 0.67)[1] < 80);
}

#[test]
fn req_cli_060_the_patch_fills_what_is_laid_without_the_table_and_its_shadow() {
    let size = (360, 300);
    let Patch { laid, cut } = patch(size, &photo(size, 100.0, Some(CREAM)), asked(80.0));
    assert!(cut && (laid.width.max(laid.height), laid.per_mm) == (ACROSS, 10.0));
    assert!(laid.width.abs_diff(laid.height) < 12, "{} × {}", laid.width, laid.height);
    // The corners are clear, and a disc covers 0.785 of its square.
    assert_eq!([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(x, y)| at(&laid, x, y)), [[0; 4]; 4]);
    let share = number(laid.rgba.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] == 255).count()) / number(laid.width * laid.height);
    assert!((0.76..0.8).contains(&share), "{share}");
    // Cut out already, it fills what is laid just as well, and nothing lay round it.
    let alone = patch(size, &photo(size, 100.0, None), asked(80.0));
    assert!(!alone.cut && alone.laid.width.max(alone.laid.height) == ACROSS && alone.laid.width.abs_diff(alone.laid.height) < 12);
    assert_eq!(alone.laid.colours.len(), 3);
}

#[test]
fn req_cli_059_a_picture_without_an_opaque_pixel_is_no_patch_and_one_past_the_budget_says_so() {
    let clear = [200, 10, 10, 0].repeat(400);
    let pixels = |rgba| Pixels { width: 20, height: 20, rgba };
    assert_eq!(laid(pixels(&clear), asked(80.0)), Ok(None));
    // Each step has a meter of its own, and stops the patch when it runs out.
    let square = photo((20, 20), 9.0, Some(CREAM));
    let spent = |out: usize| {
        let meter = |at: usize| Budget { max_work: if at == out { 1000 } else { Budget::DEFAULT.max_work }, ..Budget::DEFAULT }.meter();
        laid_within(pixels(&square), asked(80.0), &mut [meter(0), meter(1), meter(2)], &mut [meter(3), meter(4)]).is_err()
    };
    assert_eq!([0, 1, 2, 3, 4, 5].map(spent), [true, true, true, true, true, false]);
}

#[test]
fn req_cli_059_a_patch_is_laid_as_recorded() {
    // What no other case here tells apart: a change in any step moves a pixel somewhere.
    let size = (200, 160);
    let said = |table: Option<[f64; 3]>, asked: Asked<'_>| {
        let laid = patch(size, &photo(size, 70.0, table), asked).laid;
        (laid.colours.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "), format!("{:016x}", fnv1a64(&laid.rgba)))
    };
    let recorded = [said(Some(CREAM), asked(80.0)), said(None, asked(80.0)), said(Some(CREAM), asked(25.0))];
    assert_eq!(
        recorded,
        [
            ("#1e2d71 #e6b029 #bf1e28", "099b5f40285409bf"),
            ("#1e2d71 #e6b029 #bf1e28", "c8f4845487911ccb"),
            ("#1e2d71 #e6b029 #bf1e28", "1d00f2ace75b7466")
        ]
        .map(|(colours, picture)| (colours.to_string(), picture.to_string()))
    );
}

#[test]
fn req_cli_060_a_dark_grey_border_isn_t_taken_for_the_patch_s_shadow() {
    let size = (300, 300);
    for table in [CREAM, [250.0; 3], [200.0, 200.0, 198.0]] {
        let rgba = bordered(size, (120.0, [90.0; 3]), Some(table));
        let mut meter = Budget::DEFAULT.meter();
        let sheet = Sheet::across(Pixels { width: 300, height: 300, rgba: &rgba }, ACROSS, Mm::new(80.0).unwrap(), &mut meter).unwrap();
        let out = backdrop::round(&sheet, &mut meter).unwrap().unwrap();
        // Of the disc, 0.503 of the picture, the border is 0.114.
        let left = number(out.iter().filter(|out| !**out).count()) / number(ACROSS * ACROSS);
        assert!((0.49..0.505).contains(&left), "{table:?}: {left}");
    }
}

#[test]
fn req_cli_059_each_step_of_a_patch_charges_the_work_it_does() {
    let size = (200, 160);
    let mut first = [(); 3].map(|()| Budget::DEFAULT.meter());
    let mut last = [(); 2].map(|()| Budget::DEFAULT.meter());
    let rgba = photo(size, 70.0, Some(CREAM));
    laid_within(Pixels { width: 200, height: 160, rgba: &rgba }, asked(80.0), &mut first, &mut last).unwrap().unwrap();
    let after = |work: u64| Budget { max_work: Budget::DEFAULT.max_work - work, ..Budget::DEFAULT }.meter();
    assert_eq!((first, last), ([71_751_200, 126_080_000, 48_791_988].map(after), [76_800_000, 3_840_000].map(after)));
}

#[test]
fn req_cli_060_a_cut_out_patch_keeps_the_pixels_from_its_first_opaque_one_to_its_last() {
    // 20 by 10 pixels, opaque from 5 to 11 across and 2 to 8 down but for a hole, each pixel naming its place.
    let mut rgba: Vec<u8> = (0..10u8).flat_map(|y| (0..20u8).map(move |x| (x, y))).flat_map(|(x, y)| [x, y, 7, 0]).collect();
    let is_in = |x: usize, y: usize| (5..12).contains(&x) && (2..9).contains(&y) && (x, y) != (7, 4);
    for at in (0..200).filter(|at| is_in(at % 20, at / 20)) {
        rgba[at * 4 + 3] = 255;
    }
    let picture = Pixels { width: 20, height: 10, rgba: &rgba };
    let sheet = Sheet::new(20, 1.0, rgba.as_chunks::<4>().0.iter().map(|[r, g, b, a]| (*a > 0).then_some(Rgb::new(*r, *g, *b))).collect());
    let mut meter = Budget::DEFAULT.meter();
    let expected = |right: usize| -> Vec<u8> {
        let pixels = (2..9).flat_map(|y| (5..right).map(move |x| (x, y)));
        pixels.flat_map(|(x, y)| [u8::try_from(x).unwrap(), u8::try_from(y).unwrap(), 7, if is_in(x, y) { 255 } else { 0 }]).collect()
    };
    assert_eq!(cropped(picture, &sheet, None, &mut meter), Ok(Some((7, 7, expected(12)))));
    assert_eq!(meter, Budget { max_work: Budget::DEFAULT.max_work - 249, ..Budget::DEFAULT }.meter());
    // What is out of an opaque picture goes too, and nothing is cropped where all is in or all is out.
    let out = |out: &dyn Fn(usize) -> bool| cropped(picture, &sheet, Some(&(0..200).map(out).collect::<Vec<_>>()), &mut Budget::DEFAULT.meter());
    assert_eq!(out(&|at| at % 20 > 9), Ok(Some((5, 7, expected(10)))));
    assert_eq!(out(&|_| true), Ok(None));
    let whole = Sheet::new(20, 1.0, vec![Some(Rgb::new(1, 2, 3)); 200]);
    assert_eq!(cropped(picture, &whole, None, &mut Budget::DEFAULT.meter()), Ok(None));
}
