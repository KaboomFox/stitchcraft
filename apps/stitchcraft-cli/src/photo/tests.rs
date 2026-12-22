//! Cases of the photo laid flat (`REQ-CLI-028` to `REQ-CLI-031`), on pictures drawn here: gradients with grain, which
//! no flat drawing has, and small patches of other colours on them.

use stitchcraft_core::rng::{SplitMix64, fnv1a64};

use super::drawing::is_drawing;
use super::pick::Crowd;
use super::sheet::Sheet;
use super::*;

/// A picture drawn for a case.
struct Drawn {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Drawn {
    /// `width` × `height` pixels, each the colour `at` gives its place.
    fn new(width: usize, height: usize, mut at: impl FnMut(usize, usize) -> [u8; 4]) -> Drawn {
        let rgba = (0..height).flat_map(|y| (0..width).map(move |x| (x, y))).flat_map(|(x, y)| at(x, y)).collect();
        Drawn { width, height, rgba }
    }

    fn pixels(&self) -> Pixels<'_> {
        Pixels { width: self.width, height: self.height, rgba: &self.rgba }
    }

    /// Laid in at most `count` colours, sewn `longer` mm along its longer side.
    fn laid(&self, longer: f64, count: u32, named: Option<&Named>) -> Laid {
        laid(self.pixels(), Mm::new(longer).unwrap(), count, named).unwrap().expect("a photo")
    }
}

/// A pixel a share `t` of the way from `from` to `to`, with `grain`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to 0 to 255.
fn mix(from: [f64; 3], to: [f64; 3], t: f64, grain: f64) -> [u8; 4] {
    let [r, g, b] = [0, 1, 2].map(|i| (from[i] + (to[i] - from[i]) * t + grain).round().clamp(0.0, 255.0) as u8);
    [r, g, b, 255]
}

/// Grain of up to `most` levels either way.
fn grain(most: f64) -> impl FnMut() -> f64 {
    let mut draws = SplitMix64::new(7);
    move || draws.next_in(-most, most)
}

/// A dusky landscape, 240 × 160 px: a sky from blue-grey to cream over hills of grey-green, with a red spot
/// `spot` px across on the hills.
fn landscape(spot: usize) -> Drawn {
    let mut grain = grain(8.0);
    Drawn::new(240, 160, |x, y| {
        let (t, g) = (y as f64 / 160.0, grain());
        if (150..150 + spot).contains(&x) && (120..120 + spot).contains(&y) {
            mix([200.0, 30.0, 35.0], [200.0, 30.0, 35.0], 0.0, g)
        } else if y < 90 + x / 12 {
            mix([96.0, 118.0, 150.0], [228.0, 214.0, 190.0], t * 1.6, g)
        } else {
            mix([70.0, 86.0, 60.0], [112.0, 122.0, 92.0], x as f64 / 240.0, g)
        }
    })
}

/// A face's skin beside a grey-green wall as light as it is, 200 × 200 px.
fn portrait() -> Drawn {
    let mut grain = grain(8.0);
    Drawn::new(200, 200, |x, y| {
        let (dx, dy) = (x as f64 - 90.0, y as f64 - 100.0);
        let (t, g) = (x as f64 / 200.0, grain());
        if dx * dx + dy * dy < 60.0 * 60.0 {
            mix([222.0, 172.0, 148.0], [168.0, 116.0, 96.0], t, g)
        } else {
            mix([150.0, 164.0, 148.0], [98.0, 112.0, 100.0], t, g)
        }
    })
}

/// A logo in 3 colours, 300 × 200 px: a navy disc and an orange bar on white, with edges blended over `soft` px, and
/// `noise` levels of a JPEG file's noise.
fn logo(soft: f64, noise: f64) -> Drawn {
    let mut grain = grain(noise);
    Drawn::new(300, 200, |x, y| {
        let (dx, dy) = (x as f64 - 110.0, y as f64 - 100.0);
        let inside = 70.0 - (dx * dx + dy * dy).sqrt();
        let [white, navy, orange] = [[255.0; 3], [20.0, 40.0, 90.0], [230.0, 120.0, 20.0]];
        if (210..280).contains(&x) && (90..115).contains(&y) {
            return mix(orange, orange, 0.0, grain());
        }
        mix(white, navy, if soft > 0.0 { (inside / soft + 0.5).clamp(0.0, 1.0) } else { f64::from(u8::from(inside > 0.0)) }, grain())
    })
}

/// How far the colour of `laid` nearest `rgb` lies from it.
fn off(laid: &Laid, rgb: Rgb) -> f64 {
    laid.colours.iter().map(|colour| apart(pick::colour(*colour), pick::colour(rgb))).fold(f64::INFINITY, f64::min)
}

/// The colour of `laid` at `x`, `y`, in its own pixels.
fn at(laid: &Laid, x: usize, y: usize) -> [u8; 4] {
    let at = (y * laid.width + x) * 4;
    laid.rgba[at..at + 4].try_into().unwrap()
}

#[test]
fn req_cli_029_a_flat_drawing_is_told_from_a_photo_whatever_its_edges_and_its_noise() {
    for (soft, noise) in [(0.0, 0.0), (3.0, 0.0), (3.0, 1.4)] {
        let drawing = logo(soft, noise);
        assert!(is_drawing(drawing.pixels(), &mut Budget::DEFAULT.meter()).unwrap(), "{soft} {noise}");
        assert_eq!(laid(drawing.pixels(), Mm::new(90.0).unwrap(), 8, None), Ok(None));
    }
    for photo in [landscape(12), portrait()] {
        assert!(!is_drawing(photo.pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    }
}

#[test]
fn req_cli_029_a_smooth_sky_is_no_drawing_and_neither_is_grain_of_one_colour() {
    // Every pixel but those at the sides is flat, and their colours drift through more than 8.
    let sky = Drawn::new(200, 200, |x, y| mix([40.0, 90.0, 160.0], [220.0, 230.0, 240.0], (x + y) as f64 / 400.0, 0.0));
    assert!(!is_drawing(sky.pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    // Bars of 8 colours are a drawing, and bars of 9, each a ninth of it, aren't.
    let bars = |count: usize| Drawn::new(count * 20, 60, move |x, _| [u8::try_from(x / 20 * 25).unwrap(), 90, 40, 255]);
    assert!(is_drawing(bars(8).pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    assert!(!is_drawing(bars(9).pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    // One colour in grain has few colours, and no flat pixels to speak of.
    let mut grain = grain(12.0);
    let grey = Drawn::new(100, 100, |_, _| mix([128.0; 3], [128.0; 3], 0.0, grain()));
    assert!(!is_drawing(grey.pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    // A picture without an opaque pixel is none either, and gives nothing to lay.
    let clear = Drawn::new(20, 20, |_, _| [200, 10, 10, 0]);
    assert!(!is_drawing(clear.pixels(), &mut Budget::DEFAULT.meter()).unwrap());
    assert_eq!(laid(clear.pixels(), Mm::new(90.0).unwrap(), 8, None), Ok(None));
}

#[test]
fn req_cli_028_a_photo_is_laid_flat_in_at_most_the_colours_asked_all_near_its_own() {
    let photo = landscape(12);
    for count in [2, 5, 8, 30] {
        let laid = photo.laid(90.0, count, None);
        assert!((2..=count as usize).contains(&laid.colours.len()), "{count}: {:?}", laid.colours);
        // Every pixel is one of them, whole, and each covers some.
        for pixel in laid.rgba.chunks(4) {
            assert!(pixel[3] == 255 && laid.colours.contains(&Rgb::new(pixel[0], pixel[1], pixel[2])));
        }
    }
    // 90 mm at 4 pixels to the millimetre.
    let laid = photo.laid(90.0, 8, None);
    assert_eq!((laid.width, laid.height), (360, 240));
    // The one that covers most comes first.
    let area = |rgb: &Rgb| laid.rgba.chunks(4).filter(|pixel| pixel[..3] == [rgb.r, rgb.g, rgb.b]).count();
    assert!(laid.colours.windows(2).all(|pair| area(&pair[0]) >= area(&pair[1]) && area(&pair[1]) > 0));
    // On average a pixel lies nearer the photo's than a step a person would call another colour.
    let sheet = Sheet::of(photo.pixels(), Mm::new(90.0).unwrap(), &mut Budget::DEFAULT.meter()).unwrap();
    let far = |(pixel, colour): (&[u8], &Option<Colour>)| apart(pick::colour(Rgb::new(pixel[0], pixel[1], pixel[2])), colour.unwrap());
    let mean = laid.rgba.chunks(4).zip(&sheet.colours).map(far).sum::<f64>() / number(sheet.colours.len());
    assert!(mean < 6.0, "{mean}");
}

#[test]
fn req_cli_031_a_small_bright_spot_gets_a_thread_and_stays_where_it_is_large_enough_to_sew() {
    let red = Rgb::new(200, 30, 35);
    // 4.5 mm across on a photo 90 mm wide, and 0.8 mm, under the least that stays.
    let (large, small) = (landscape(12).laid(90.0, 8, None), landscape(2).laid(90.0, 8, None));
    assert!(off(&large, red) < 8.0, "{:?}", large.colours);
    let [r, g, _, _] = at(&large, 234, 189);
    assert!(r > 150 && g < 80, "{r} {g}");
    assert!(off(&small, red) > 30.0, "{:?}", small.colours);
    // 1.5 mm across it is a patch that would join its neighbours, but it stands out from them.
    assert!(off(&landscape(4).laid(90.0, 8, None), red) < 25.0);
    // The same spot on a photo sewn a third as large is a speck.
    assert!(off(&landscape(4).laid(30.0, 8, None), red) > 30.0);
}

#[test]
fn req_cli_031_skin_beside_a_grey_green_as_light_keeps_threads_of_its_own_hue() {
    let laid = portrait().laid(90.0, 4, None);
    // Across the face every pixel is laid in a thread redder than it is green, and none on the wall is.
    for x in [90, 120, 160, 200, 240] {
        let [r, g, _, _] = at(&laid, x, 180);
        assert!(i32::from(r) - i32::from(g) > 25, "{x}: {r} {g}");
    }
    for (x, y) in [(20, 20), (340, 30), (330, 330)] {
        let [r, g, _, _] = at(&laid, x, y);
        assert!(g > r, "{x} {y}: {r} {g}");
    }
}

#[test]
fn req_cli_030_threads_a_person_names_are_the_only_ones_picked_and_the_kept_ones_always() {
    let photo = landscape(12);
    let [blue, green, cream, red, pink] = [0x60_76_96, 0x5a_68_4c, 0xe4_d6_be, 0xc8_1e_23, 0xff_20_c0].map(Rgb::from_hex);
    let named = Named { kept: vec![blue], others: vec![pink, red, green, cream] };
    let crowd = |count: usize| {
        let mut meter = Budget::DEFAULT.meter();
        let sheet = Sheet::of(photo.pixels(), Mm::new(90.0).unwrap(), &mut meter).unwrap();
        Crowd::of(&sheet, &mut meter).unwrap().unwrap().from_list(&named, count, &mut meter).unwrap()
    };
    // The kept one first, then those that bring the photo nearest: pink, which nothing in it is near, comes last.
    assert_eq!(crowd(1), [blue]);
    let mut three = crowd(3);
    three.sort_unstable();
    assert_eq!(three, {
        let mut want = [blue, green, cream];
        want.sort_unstable();
        want
    });
    assert_eq!((crowd(4).contains(&red), crowd(4).contains(&pink)), (true, false));
    assert_eq!(crowd(9).len(), 5);
    let laid = photo.laid(90.0, 4, Some(&named));
    assert!(laid.colours.iter().all(|colour| [blue, green, cream, red].contains(colour)), "{:?}", laid.colours);
}

#[test]
fn req_cli_031_a_transparent_pixel_stays_so_and_its_colour_counts_for_nothing() {
    let photo = landscape(12);
    // The same photo, its left third transparent, and magenta under it.
    let cut = Drawn::new(240, 160, |x, y| if x < 80 { [255, 0, 255, 0] } else { photo.rgba[(y * 240 + x) * 4..][..4].try_into().unwrap() });
    let laid = cut.laid(90.0, 8, None);
    assert!(off(&laid, Rgb::new(255, 0, 255)) > 60.0, "{:?}", laid.colours);
    assert_eq!((at(&laid, 10, 100), at(&laid, 117, 230)), ([0; 4], [0; 4]));
    assert_eq!((at(&laid, 122, 10)[3], at(&laid, 359, 239)[3]), (255, 255));
}

#[test]
fn req_cli_031_a_photo_is_laid_the_same_on_every_platform() {
    let kept = |laid: &Laid| (laid.colours.iter().map(ToString::to_string).collect::<Vec<_>>().join(" "), format!("{:016x}", fnv1a64(&laid.rgba)));
    let photo = landscape(12);
    // A photo smaller than it sews, on a slant, its corners transparent, and one much larger than it sews.
    let mut grain = grain(6.0);
    let small = Drawn::new(61, 47, |x, y| {
        let clear = x + y < 12 || x + y > 94;
        let [r, g, b, _] = mix([60.0, 90.0, 130.0], [230.0, 170.0, 90.0], (x + 2 * y) as f64 / 155.0, grain());
        [r, g, b, if clear { 40 } else { 200 }]
    });
    let large = Drawn::new(960, 640, |x, y| photo.rgba[(y / 4 * 240 + x / 4) * 4..][..4].try_into().unwrap());
    let threads = [0x60_76_96, 0x5a_68_4c, 0xe4_d6_be, 0xc8_1e_23, 0xff_20_c0, 0x90_98_a0, 0x30_40_28].map(Rgb::from_hex);
    let named = Named { kept: threads[..1].to_vec(), others: threads[1..].to_vec() };
    let got = [
        kept(&photo.laid(90.0, 8, None)),
        kept(&portrait().laid(60.0, 5, None)),
        kept(&small.laid(50.0, 6, None)),
        kept(&large.laid(40.0, 30, None)),
        kept(&photo.laid(70.0, 4, Some(&named))),
    ];
    let known = [
        ("#4d5c41 #6e795c #c1bcb2 #9aa0a8 #8b95a3 #d0c7b6 #657a98 #c81e23", "a52d1460d4188ba9"),
        ("#677569 #8d9b8b #7d8b7d #ca9882 #bf8c76", "92971dc12f679932"),
        ("#94836d #897e70 #b49266 #6a6f77 #c09863 #5d6979", "453c0d8676db547a"),
        (
            "#4b5a40 #5a674b #6b7659 #526045 #636f52 #9ea3a9 #a4a7aa #7e8c9f #77879d #8b95a3 #d3c9b8 #b1b1ae #919aa5 #6b7e99 #657a98 #b7b5b0 #c3beb4 #c8c2b6 #d9ceba #e4d6bd #c71d23 #b33730",
            "4568ba6cdf1f125c",
        ),
        ("#5a684c #9098a0 #e4d6be #607696", "a6f5f4b980cd3267"),
    ];
    assert_eq!(got, known.map(|(colours, sum)| (colours.to_string(), sum.to_string())));
}

#[test]
fn req_cli_031_every_loop_over_a_photo_charges_the_budget() {
    let work = |drawn: &Drawn, longer: f64, count: u32, named: Option<&Named>| {
        let mut meter = Budget::DEFAULT.meter();
        laid_within(drawn.pixels(), Mm::new(longer).unwrap(), count, named, &mut meter).unwrap().expect("a photo");
        Budget::DEFAULT.max_work - meter.work_left()
    };
    let photo = landscape(12);
    // 3 colours in turn, so that no pixel is flat and there are fewer colours than asked.
    let three = Drawn::new(60, 40, |x, y| [[200, 40, 40, 255], [40, 160, 60, 255], [50, 60, 190, 255]][(x / 2 + y / 2) % 3]);
    let threads = [0x60_76_96, 0x5a_68_4c, 0xe4_d6_be, 0xc8_1e_23, 0xff_20_c0, 0x90_98_a0, 0x30_40_28].map(Rgb::from_hex);
    let named = Named { kept: threads[..1].to_vec(), others: threads[1..].to_vec() };
    let got = [work(&photo, 40.0, 8, None), work(&photo, 40.0, 30, None), work(&three, 40.0, 30, None), work(&photo, 40.0, 4, Some(&named))];
    // The same on every platform. They change only with the rule, and a loop that charges less than it does shows here.
    assert_eq!(got, [16_923_370, 112_747_046, 10_823_795, 2_199_823]);
}

#[test]
fn diag_sc_e0004_a_photo_past_the_budget_is_said() {
    let photo = landscape(12);
    let mut meter = Budget { max_work: 1_000_000, ..Budget::DEFAULT }.meter();
    assert!(laid_within(photo.pixels(), Mm::new(90.0).unwrap(), 8, None, &mut meter).is_err());
    let said = too_much();
    assert_eq!(said.code, Code::BudgetExhausted);
    assert_eq!(said.message, "Picking the photo's colours needed more than the work budget of 500000000 units.");
}
