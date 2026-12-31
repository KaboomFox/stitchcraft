//! Cases of the photo laid flat (`REQ-CLI-028` to `REQ-CLI-033`), on pictures drawn here: gradients with grain, which
//! no flat drawing has, small patches of other colours on them, stripes of fur, and faces with 2 eyes.

use stitchcraft_core::math;
use stitchcraft_core::rng::{SplitMix64, fnv1a64};

use super::drawing::is_drawing;
use super::lay::Cloth;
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
        laid(self.pixels(), Mm::new(longer).unwrap(), count, named, (Laying::FIRST, &mut Before::default())).unwrap().expect("a photo")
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

/// An animal's face, 240 × 180 px, sewn 30 mm wide: striped fur in grain, and an oval eye at each of `eyes`, given by its
/// middle, how far it reaches across, and its colour.
fn face(fur: [f64; 3], eyes: &[([f64; 2], f64, [f64; 3])]) -> Drawn {
    let mut grain = grain(5.0);
    Drawn::new(240, 180, |x, y| {
        let g = grain();
        for ([across, down], reach, eye) in eyes {
            let (dx, dy) = ((x as f64 - across) / reach, (y as f64 - down) / (reach * 0.7));
            if dx * dx + dy * dy < 1.0 {
                return mix(*eye, *eye, 0.0, g);
            }
        }
        let stripe = 6.0 * math::sin(x as f64 / 9.0 + y as f64 / 23.0);
        mix(fur, fur.map(|part| part * 0.8), y as f64 / 180.0, g + stripe)
    })
}

/// How wide a [`face`] is sewn, in millimetres.
const FACE_MM: f64 = 30.0;

/// How far the colour of `laid` nearest `rgb` lies from it.
fn off(laid: &Laid, rgb: Rgb) -> f64 {
    laid.colours.iter().map(|own| apart(colour(*own), colour(rgb))).fold(f64::INFINITY, f64::min)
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
        // Asked for as a photo it is laid as one all the same (`REQ-CLI-037`).
        assert!(drawing.laid(90.0, 8, None).colours.len() >= 3);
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
    assert_eq!(laid(clear.pixels(), Mm::new(90.0).unwrap(), 8, None, (Laying::FIRST, &mut Before::default())), Ok(None));
}

#[test]
fn req_cli_070_a_drawing_is_found_under_its_grain_and_none_under_a_photo_s() {
    for (soft, noise) in [(0.0, 8.0), (3.0, 8.0), (3.0, 16.0)] {
        let drawing = logo(soft, noise);
        assert!(!is_drawing(drawing.pixels(), &mut Budget::DEFAULT.meter()).unwrap(), "{soft} {noise}");
        let rgba = under_grain(drawing.pixels()).unwrap().expect("a drawing");
        // Each pixel is nearly the drawing's own again, but for those of its soft edge.
        let own = logo(soft, 0.0);
        let far = own.rgba.iter().zip(&rgba).filter(|(own, clean)| own.abs_diff(**clean) > 4).count();
        assert!(far * 40 < rgba.len(), "{soft} {noise}: {far} of {}", rgba.len());
    }
    // A large one is told by tiles of it, and all of it is cleaned.
    let mut grain = grain(8.0);
    let mut large = |sky: f64| {
        Drawn::new(1_300, 900, |x, y| {
            let disc = (x as f64 - 700.0).hypot(y as f64 - 450.0) < 300.0;
            let ground = [235.0 - sky * y as f64 / 9.0, 235.0, 240.0];
            mix(if disc { [20.0, 40.0, 90.0] } else { ground }, [0.0; 3], 0.0, grain())
        })
    };
    assert_eq!(under_grain(large(0.0).pixels()).unwrap().map(|rgba| rgba.len()), Some(1_300 * 900 * 4));
    assert_eq!(under_grain(large(1.0).pixels()), Ok(None));
    // Without grain there is none to take off.
    assert_eq!(under_grain(logo(0.0, 0.0).pixels()), Ok(None));
    // The ground of the hills fades, and so do the skin, the wall and a sky alone.
    let sky = Drawn::new(240, 160, |x, y| {
        let bird = (100..106).contains(&x) && (60..64).contains(&y);
        if bird { mix([40.0; 3], [40.0; 3], 0.0, grain()) } else { mix([90.0, 140.0, 200.0], [130.0, 180.0, 240.0], y as f64 / 160.0, grain()) }
    });
    for photo in [landscape(12), portrait(), sky, face([120.0, 90.0, 60.0], &[([80.0, 90.0], 12.0, [20.0; 3])])] {
        assert_eq!(under_grain(photo.pixels()), Ok(None));
    }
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
    // 90 mm at 8 pixels to the millimetre.
    let laid = photo.laid(90.0, 8, None);
    assert_eq!((laid.width, laid.height), (720, 480));
    // The one that covers most comes first.
    let area = |rgb: &Rgb| laid.rgba.chunks(4).filter(|pixel| pixel[..3] == [rgb.r, rgb.g, rgb.b]).count();
    assert!(laid.colours.windows(2).all(|pair| area(&pair[0]) >= area(&pair[1]) && area(&pair[1]) > 0));
    // On average a pixel lies nearer the photo's than a step a person would call another colour.
    let mut meter = Budget::DEFAULT.meter();
    let smooth = Sheet::of(photo.pixels(), Mm::new(90.0).unwrap(), sheet::FEW, &mut meter).unwrap().smooth(0.15, &mut meter).unwrap();
    let there = |at: usize| smooth[at / laid.width / 2 * (laid.width / 2) + at % laid.width / 2].unwrap();
    let far = |(at, pixel): (usize, &[u8])| apart(colour(Rgb::new(pixel[0], pixel[1], pixel[2])), there(at));
    let mean = laid.rgba.chunks(4).enumerate().map(far).sum::<f64>() / number(laid.width * laid.height);
    assert!(mean < 6.0, "{mean}");
}

#[test]
fn req_cli_031_a_small_bright_spot_gets_a_thread_and_stays_where_it_is_large_enough_to_sew() {
    let red = Rgb::new(200, 30, 35);
    // 4.5 mm across on a photo 90 mm wide, and 0.8 mm, under the least that stays.
    let (large, small) = (landscape(12).laid(90.0, 8, None), landscape(2).laid(90.0, 8, None));
    assert!(off(&large, red) < 8.0, "{:?}", large.colours);
    let [r, g, _, _] = at(&large, 468, 378);
    assert!(r > 150 && g < 80, "{r} {g}");
    assert!(off(&small, red) > 30.0, "{:?}", small.colours);
    // 2.3 mm across it still stands out enough.
    assert!(off(&landscape(6).laid(90.0, 8, None), red) < 25.0);
    // The same spot on a photo sewn a third as large is too small.
    assert!(off(&landscape(6).laid(30.0, 8, None), red) > 30.0);
}

#[test]
fn req_cli_031_skin_beside_a_grey_green_as_light_keeps_threads_of_its_own_hue() {
    let laid = portrait().laid(90.0, 4, None);
    // Across the face every pixel is laid in a thread redder than it is green, and none on the wall is.
    for x in [180, 240, 320, 400, 480] {
        let [r, g, _, _] = at(&laid, x, 360);
        assert!(i32::from(r) - i32::from(g) > 25, "{x}: {r} {g}");
    }
    for (x, y) in [(40, 40), (680, 60), (660, 660)] {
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
        let sheet = Sheet::of(photo.pixels(), Mm::new(90.0).unwrap(), sheet::FEW, &mut meter).unwrap();
        {
            let out = sheet.stands_out(&mut meter).unwrap();
            Crowd::of(&sheet, (&out, &[]), &mut meter).unwrap()
        }
        .unwrap()
        .named(&named, count, &mut meter)
        .unwrap()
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
    assert_eq!((at(&laid, 20, 200), at(&laid, 234, 460)), ([0; 4], [0; 4]));
    assert_eq!((at(&laid, 244, 20)[3], at(&laid, 719, 479)[3]), (255, 255));
}

/// The threads of a [`face`]: 2 of its fur, black, a dark brown and a mid brown.
const THREADS: [u32; 5] = [0xd2_b0_88, 0xb0_90_6e, 0x18_14_12, 0x40_30_28, 0x7c_60_4a];
/// The places among them of the fur's first, and of the darker ones.
const FUR: u16 = 0;
const BLACK: u16 = 2;
const DARK: u16 = 3;
const MID: u16 = 4;
/// The colours of the fur and of an eye.
const COLOURS: [[f64; 3]; 2] = [[214.0, 180.0, 140.0], [30.0, 25.0, 22.0]];
/// The middles of the eyes.
const EYES: [[f64; 2]; 2] = [[80.0, 80.0], [160.0, 80.0]];

/// A [`face`] with 2 black eyes that reach `reach` pixels, laid in [`THREADS`], and its sheet.
fn eyes(reach: [f64; 2]) -> (Sheet, Cloth) {
    let mut meter = Budget::DEFAULT.meter();
    let photo = face(COLOURS[0], &[(EYES[0], reach[0], COLOURS[1]), (EYES[1], reach[1], COLOURS[1])]);
    let sheet = Sheet::of(photo.pixels(), Mm::new(FACE_MM).unwrap(), sheet::FEW, &mut meter).unwrap();
    let out = sheet.stands_out(&mut meter).unwrap();
    let cloth = lay::lay(&sheet, (&out, &[]), &THREADS.map(Rgb::from_hex), 1.0, &mut meter).unwrap();
    assert_eq!((cloth.width, cloth.height), (240, 180));
    (sheet, cloth)
}

/// The thread `cloth` is laid in at `[x, y]`.
fn thread(cloth: &Cloth, at: [f64; 2]) -> Option<u16> {
    cloth.at(cloth.pixel(at).unwrap())
}

/// Lays the whole patch of `cloth` at `at` in `thread`.
fn dye(cloth: &mut Cloth, at: [f64; 2], thread: u16) {
    let patches = cloth.patches(&mut Budget::DEFAULT.meter()).unwrap();
    let patch = patches.of[cloth.pixel(at).unwrap()].unwrap();
    cloth.set(patches.patch(patch), thread);
}

/// `cloth` with its look-alikes laid alike, and the pixels that changed.
fn settled(sheet: &Sheet, cloth: &Cloth) -> (Cloth, Vec<[f64; 2]>) {
    let mut after = cloth.clone();
    alike::settle(&mut after, sheet, (sheet, &mut None), &mut Budget::DEFAULT.meter()).unwrap();
    let moved = (0..cloth.laid.len()).filter(|at| cloth.at(*at) != after.at(*at)).map(|at| cloth.middle(at)).collect();
    (after, moved)
}

/// Whether `[x, y]` is within `reach` pixels of `eye` across and down.
fn at_eye([x, y]: [f64; 2], [across, down]: [f64; 2], reach: f64) -> bool {
    (x - across).abs() < reach && (y - down).abs() < reach
}

/// Which of [`EYES`] lie in the parts laid alike of `cloth`, once settled, and whether anything else does.
fn paired(sheet: &Sheet, cloth: &Cloth) -> ([bool; 2], bool) {
    let alike = alike::settle(&mut cloth.clone(), sheet, (sheet, &mut None), &mut Budget::DEFAULT.meter()).unwrap();
    let eye = |eye: [f64; 2]| (0..cloth.laid.len()).filter(move |at| at_eye(cloth.middle(*at), eye, 14.0)).map(|at| cloth.on_sheet(at));
    let round: std::collections::BTreeSet<usize> = EYES.into_iter().flat_map(eye).collect();
    (EYES.map(|eye| cloth.pixel(eye).is_some_and(|at| alike.contains(&cloth.on_sheet(at)))), !alike.is_subset(&round))
}

#[test]
fn req_cli_036_the_parts_that_the_look_alike_step_laid_alike_are_told() {
    let (sheet, cloth) = eyes([9.0, 9.0]);
    let dyed = |eye: usize, thread: u16| {
        let mut dyed = cloth.clone();
        dye(&mut dyed, EYES[eye], thread);
        dyed
    };
    // Laid in 2 threads, and one lost, which comes back.
    for cloth in [dyed(0, DARK), dyed(1, DARK), dyed(1, FUR), dyed(0, FUR)] {
        assert_eq!(paired(&sheet, &cloth), ([true, true], false));
    }
    // 2 that were alike already are none of the step's doing: stripes and leaves have many. An eye alone has no other.
    assert_eq!(paired(&sheet, &cloth), ([false, false], false));
    let (alone, one) = eyes([9.0, 0.0]);
    assert_eq!(paired(&alone, &one), ([false, false], false));
    // One laid in a thread that its look-alike can't take isn't laid alike.
    let mut ringed = dyed(0, DARK);
    let ring: Vec<usize> = (0..ringed.laid.len()).filter(|at| ringed.at(*at) != Some(DARK) && at_eye(ringed.middle(*at), EYES[0], 14.0)).collect();
    ringed.set(&ring, BLACK);
    assert_eq!(paired(&sheet, &ringed), ([false, false], false));
}

#[test]
fn req_cli_033_2_eyes_in_2_threads_both_take_the_one_that_stands_out_more() {
    let (sheet, cloth) = eyes([9.0, 9.0]);
    assert_eq!(EYES.map(|eye| thread(&cloth, eye)), [Some(BLACK); 2]);
    for eye in EYES {
        let mut one_brown = cloth.clone();
        dye(&mut one_brown, eye, DARK);
        let (after, moved) = settled(&sheet, &one_brown);
        assert_eq!(after.laid, cloth.laid);
        assert!(moved.len() > 100 && moved.iter().all(|at| at_eye(*at, eye, 12.0)), "{}", moved.len());
    }
}

#[test]
fn req_cli_033_an_eye_lost_beside_its_twin_comes_back_and_large_enough_to_sew() {
    let (sheet, cloth) = eyes([9.0, 8.0]);
    let mut one_eyed = cloth;
    dye(&mut one_eyed, EYES[1], FUR);
    let (after, moved) = settled(&sheet, &one_eyed);
    assert_eq!(EYES.map(|eye| thread(&after, eye)), [Some(BLACK); 2]);
    assert!(moved.len() > 80 && moved.iter().all(|at| at_eye(*at, EYES[1], 12.0)), "{}", moved.len());
    // So does one of which too little stands for the engine to sew, and as large as it sews.
    let (sheet, mut cloth) = eyes([7.5, 5.2]);
    dye(&mut cloth, EYES[1], FUR);
    let little: Vec<usize> = (0..cloth.laid.len()).filter(|at| at_eye(cloth.middle(*at), EYES[1], 4.0)).collect();
    assert_eq!(little.len(), 49);
    cloth.set(&little, BLACK);
    let (after, _) = settled(&sheet, &cloth);
    let patches = after.patches(&mut Budget::DEFAULT.meter()).unwrap();
    let eye = patches.patch(patches.of[after.pixel(EYES[1]).unwrap()].unwrap());
    assert_eq!(after.at(eye[0]), Some(BLACK));
    let least = alike::SEWN_MM2 * after.pixels(1.0);
    assert!(number(eye.len()) >= least && number(eye.len()) < 2.0 * least, "{}", eye.len());
}

#[test]
fn req_cli_033_a_pair_alike_already_and_a_part_without_a_look_alike_stay_as_they_are() {
    let (sheet, cloth) = eyes([9.0, 9.0]);
    assert_eq!(settled(&sheet, &cloth).1, Vec::<[f64; 2]>::new());
    // Alike in the wrong thread, both, they are alike.
    let mut brown = cloth.clone();
    for eye in EYES {
        dye(&mut brown, eye, DARK);
    }
    assert_eq!(settled(&sheet, &brown).1, Vec::<[f64; 2]>::new());
    // One eye alone, and an eye beside a mouth 3 times as large, in 2 threads.
    for reach in [[9.0, 0.0], [6.0, 15.0]] {
        let (sheet, mut cloth) = eyes(reach);
        dye(&mut cloth, EYES[0], DARK);
        assert_eq!(settled(&sheet, &cloth).1, Vec::<[f64; 2]>::new(), "{reach:?}");
    }
    // An eye laid in the thread that its look-alike has round it doesn't make that one vanish.
    let mut ringed = cloth;
    let ring: Vec<usize> = (0..ringed.laid.len()).filter(|at| ringed.at(*at) != Some(BLACK) && at_eye(ringed.middle(*at), EYES[0], 14.0)).collect();
    ringed.set(&ring, MID);
    dye(&mut ringed, EYES[1], MID);
    assert_eq!(thread(&settled(&sheet, &ringed).0, EYES[0]), Some(BLACK));
}

#[test]
fn req_cli_033_nothing_of_a_flat_drawing_changes_however_alike_its_parts() {
    // 2 eyes in 2 near darks on one colour, without grain: a drawing, which is traced as it is given.
    let drawing = Drawn::new(240, 180, |x, y| {
        let dark = |at: f64| (x as f64 - at).abs() < 9.0 && (y as f64 - 80.0).abs() < 9.0;
        if dark(80.0) {
            [30, 25, 22, 255]
        } else if dark(160.0) {
            [54, 48, 44, 255]
        } else {
            [214, 180, 140, 255]
        }
    });
    assert!(is_drawing(drawing.pixels(), &mut Budget::DEFAULT.meter()).unwrap());
}

#[test]
fn req_cli_034_laid_again_a_photo_has_fewer_patches_and_then_a_colour_fewer() {
    let photo = landscape(12);
    let laid =
        |count: u32, laying: Laying| laid(photo.pixels(), Mm::new(30.0).unwrap(), count, None, (laying, &mut Before::default())).unwrap().unwrap();
    let [again, fewer @ ..] = Laying::AGAIN;
    assert_eq!(fewer.map(|laying| laying.fewer), [1, 2, 3]);
    for laying in fewer {
        assert!(laid(8, laying) == laid(8 - laying.fewer, Laying::FIRST), "{laying:?}");
        // Never in fewer than 2.
        assert!(laid(2, laying) == laid(2, Laying::FIRST), "{laying:?}");
    }
    // The dearer a patch, the fewer there are, also in fur so soft that its first price is the lowest there is.
    for strength in [2.0, 24.0] {
        let [first, dearer] = [1.0, again.dearer].map(|dearer| patches_of_fur(strength, dearer));
        assert!(dearer < first, "{strength}: {dearer} {first}");
    }
}

/// How many patches fur of lights and darks `strength` strong is laid in, in 4 greys as far apart as those, each patch at
/// `dearer` times its price.
fn patches_of_fur(strength: f64, dearer: f64) -> usize {
    let mut grain = grain(1.0);
    let fur = Drawn::new(240, 180, |x, y| {
        let stripe = math::sin(x as f64 / 5.0 + 2.0 * math::sin(y as f64 / 16.0)) + 0.5 * math::sin(y as f64 / 7.0);
        mix([128.0; 3], [128.0; 3], 0.0, strength * (stripe + 0.3 * grain()))
    });
    let mut meter = Budget::DEFAULT.meter();
    let sheet = Sheet::of(fur.pixels(), Mm::new(FACE_MM).unwrap(), sheet::FEW, &mut meter).unwrap();
    let out = sheet.stands_out(&mut meter).unwrap();
    let greys = [-1.2, -0.4, 0.4, 1.2].map(|at| mix([128.0 + strength * at; 3], [0.0; 3], 0.0, 0.0)).map(|[r, g, b, _]| Rgb::new(r, g, b));
    lay::lay(&sheet, (&out, &[]), &greys, dearer, &mut meter).unwrap().patches(&mut meter).unwrap().count()
}

#[test]
fn req_cli_032_a_soft_photo_keeps_its_fur_as_a_crisp_one_does() {
    // The same fur, 3 times as strong in one.
    let [soft, crisp] = [8.0, 24.0].map(|strength| patches_of_fur(strength, 1.0));
    assert!(soft > 10 && crisp > 10 && soft.abs_diff(crisp) * 5 < soft + crisp, "{soft} {crisp}");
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
    // A face with one eye smaller than the other, and a wall of windows, some of them in the shade.
    let face = face(COLOURS[0], &[(EYES[0], 8.0, COLOURS[1]), (EYES[1], 4.6, [44.0, 38.0, 34.0])]);
    let mut shade = SplitMix64::new(11);
    let shades: Vec<f64> = (0..40).map(|_| shade.next_in(0.0, 1.0)).collect();
    let wall = Drawn::new(200, 160, |x, y| {
        let window = (x % 40 / 11 == 1) && (y % 32 / 9 == 1);
        let (lit, t) = (shades[y / 32 * 5 + x / 40], x as f64 / 200.0);
        if window {
            mix([30.0, 40.0, 60.0], [150.0, 160.0, 150.0], lit, grain())
        } else {
            mix([226.0, 210.0, 150.0], [190.0, 170.0, 120.0], t, grain())
        }
    });
    let got = [
        kept(&photo.laid(24.0, 8, None)),
        kept(&portrait().laid(18.0, 5, None)),
        kept(&small.laid(15.0, 6, None)),
        kept(&large.laid(12.0, 14, None)),
        kept(&photo.laid(20.0, 4, Some(&named))),
        kept(&face.laid(30.0, 8, None)),
        kept(&wall.laid(26.0, 8, None)),
    ];
    let known = [
        ("#505e44 #919aa5 #6d7f99 #d5cbb9 #677356 #b3b1aa #b1352d", "ce4c2c703d429eb6"),
        ("#6e7c6f #8d9b8b #cd9a84", "6264137e626baf85"),
        ("#6b7077 #92836d #aa8e6a #7e7973 #c29862", "99c46da8432c24c9"),
        ("#4f5e43 #cbc5b8 #687b96 #a5a8ab", "23703b0d65b5c200"),
        ("#5a684c #9098a0 #e4d6be #607696", "48801fac6fc89bf9"),
        ("#c7a883 #b19473 #d2b18a #be9f7c #574837 #362c23 #7f6b54", "970feeed0e943cd1"),
        ("#dfce94 #d1bf88 #c3b07d #74766e #939587 #323b46 #54595a #a49d7e", "2c9e8596675f83a5"),
    ];
    assert_eq!(got, known.map(|(colours, sum)| (colours.to_string(), sum.to_string())));
}

/// `drawn` laid as said from at most `most` pixels, and what each of the steps charges.
fn work_of(drawn: &Drawn, longer: f64, (count, named): (u32, Option<&Named>), most: [usize; 2]) -> (Laid, [u64; 3]) {
    let mut steps = ([(); 3].map(|()| Budget::DEFAULT.meter()), [(); 4].map(|()| Budget::DEFAULT.meter()));
    let laid = laid_within(
        drawn.pixels(),
        (Mm::new(longer).unwrap(), most),
        count,
        named,
        (Laying::FIRST, &mut Before::default()),
        (&mut steps.0, &mut steps.1),
    )
    .unwrap()
    .expect("a photo");
    (laid, steps.0.each_ref().map(|meter| Budget::DEFAULT.max_work - meter.work_left()))
}

#[test]
fn req_cli_035_a_photo_laid_again_is_as_from_new_and_neither_picks_nor_looks_for_pairs_again() {
    let photo = face(COLOURS[0], &[(EYES[0], 8.0, COLOURS[1]), (EYES[1], 4.6, [44.0, 38.0, 34.0])]);
    let size = (Mm::new(FACE_MM).unwrap(), [sheet::MOST, sheet::FEW]);
    let lay = |laying: Laying, before: &mut Before| {
        let mut steps = ([(); 3].map(|()| Budget::DEFAULT.meter()), [(); 4].map(|()| Budget::DEFAULT.meter()));
        let laid = laid_within(photo.pixels(), size, 8, None, (laying, before), (&mut steps.0, &mut steps.1)).unwrap().expect("a photo");
        (laid, steps.0.each_ref().map(|meter| Budget::DEFAULT.max_work - meter.work_left()))
    };
    let mut before = Before::default();
    let (first, _) = lay(Laying::FIRST, &mut before);
    let [dearer, fewer, ..] = Laying::AGAIN;
    for (laying, picks) in [(Laying::FIRST, false), (dearer, false), (fewer, true)] {
        let ((again, less), (new, whole)) = (lay(laying, &mut before), lay(laying, &mut Before::default()));
        assert_eq!(again, new, "{laying:?}");
        // One colour fewer is picked anew. Laid in it, no eye stands alone and no pairs are looked for.
        assert_eq!((less[0] == whole[0], less[1] == whole[1]), (picks, true), "{laying:?}: {less:?} against {whole:?}");
        assert!(less[0] <= whole[0] && (less[2] * 2 < whole[2]) != picks, "{laying:?}: {less:?} against {whole:?}");
    }
    assert_eq!(lay(Laying::FIRST, &mut before).0, first);
}

#[test]
fn req_cli_035_a_photo_costs_no_more_the_larger_it_sews_once_its_sheets_are_full() {
    let photo = landscape(12);
    // With sheets that hold 7,200 and 2,400 pixels: 450 and 150 mm², at 4 to the millimetre. Those of a photo 3 to 2.
    let at = |longer: f64| work_of(&photo, longer, (8, None), [7_200, 2_400]);
    let sizes = [15.0, 25.0, 50.0, 100.0, 400.0].map(at);
    // 60 × 40 pixels and 100 × 67 at 15 and 25 mm, and 104 × 69 from then on; each laid in 4.
    let pixels = sizes.each_ref().map(|(laid, _)| laid.width * laid.height / 4);
    assert_eq!(pixels, [2_400, 6_700, 7_176, 7_176, 7_176]);
    assert_eq!(sizes.each_ref().map(|(laid, _)| (laid.per_mm * 100.0).round() / 100.0), [8.0, 8.0, 4.16, 2.08, 0.52]);
    // Full, no step costs more in a larger photo than in one as large as they hold, but for how its colours fall.
    for step in 0..3 {
        let full = sizes[2].1[step].max(sizes[1].1[step]);
        assert!(sizes[3..].iter().all(|(_, work)| work[step] * 10 < full * 13), "{step}: {:?}", sizes.each_ref().map(|(_, work)| work[step]));
    }
    // A photo that just fits the smaller sheet has one alone.
    let one = |few: usize| sheets(photo.pixels(), Mm::new(15.0).unwrap(), [7_200, few], &mut Budget::DEFAULT.meter()).unwrap().1;
    assert!(one(2_400).is_none() && one(2_399).is_some());
    // The colours of a large one are picked as from the same pixels sewn smaller, at the full 4 to the millimetre.
    let large = Sheet::of(photo.pixels(), Mm::new(100.0).unwrap(), 2_400, &mut Budget::DEFAULT.meter()).unwrap();
    let (pixels, per_mm) = (large.width * large.height, large.per_mm);
    let small = large.smaller();
    assert!(per_mm < 1.0 && small.per_mm == sheet::PER_MM && small.width * small.height == pixels, "{per_mm} {}", small.per_mm);
    // The sheets hold what the reference machine's hoops do, and the pick's a photo of 90 mm. In a larger hoop there are fewer pixels to
    // the millimetre.
    let mm2 = |pixels: usize| number(pixels) / (sheet::PER_MM * sheet::PER_MM);
    let hoops = stitchcraft_plan::profiles::BUILTIN.iter().filter(|profile| profile.id().starts_with("brother-pe800-"));
    let hoops = hoops.map(|profile| profile.hoop.width.get() * profile.hoop.height.get());
    assert!(hoops.fold(0.0, f64::max) <= mm2(sheet::MOST) && 90.0 * 90.0 <= mm2(sheet::FEW));
}

#[test]
fn req_cli_035_a_photo_has_the_same_colours_at_90_mm_and_at_300() {
    for photo in [landscape(12), portrait()] {
        let picked = |longer: f64| {
            let mut meter = Budget::DEFAULT.meter();
            let (sheet, few) = sheets(photo.pixels(), Mm::new(longer).unwrap(), [sheet::MOST, sheet::FEW], &mut meter).unwrap();
            assert_eq!(few.is_some(), longer > 90.0);
            // What stands out in the large sheet isn't gone by.
            let out = if few.is_some() { Vec::new() } else { sheet.stands_out(&mut meter).unwrap() };
            colours((&sheet, few.as_ref()), (&out, &[]), (6, None), &mut meter).unwrap().unwrap()
        };
        let (small, large) = (picked(90.0), picked(300.0));
        for own in &large {
            let nearest = small.iter().map(|other| apart(colour(*own), colour(*other))).fold(f64::INFINITY, f64::min);
            assert!(small.len() == large.len() && nearest < 3.0, "{own}: {nearest}");
        }
    }
}

#[test]
fn req_cli_035_look_alikes_are_found_in_fewer_pixels_and_laid_alike_in_all() {
    // A face laid 90 mm wide, so that an eye is 3 mm, and looked at in a ninth of its pixels.
    let photo = face(COLOURS[0], &[(EYES[0], 4.0, COLOURS[1]), (EYES[1], 4.0, COLOURS[1])]);
    let mut meter = Budget::DEFAULT.meter();
    let (sheet, few) = sheets(photo.pixels(), Mm::new(60.0).unwrap(), [sheet::MOST, 9_600], &mut meter).unwrap();
    let out = sheet.stands_out(&mut meter).unwrap();
    let mut cloth = lay::lay(&sheet, (&out, &[]), &THREADS.map(Rgb::from_hex), 1.0, &mut meter).unwrap();
    // The cloth has 480 pixels across where the photo has 240.
    let [first, second] = EYES.map(|eye| eye.map(|along| along * 2.0));
    assert_eq!([first, second].map(|eye| thread(&cloth, eye)), [Some(BLACK); 2]);
    dye(&mut cloth, second, FUR);
    alike::settle(&mut cloth, &sheet, (few.as_ref().unwrap(), &mut None), &mut meter).unwrap();
    assert_eq!([first, second].map(|eye| thread(&cloth, eye)), [Some(BLACK); 2]);
}

#[test]
fn req_cli_031_every_loop_over_a_photo_charges_the_budget() {
    let work = |drawn: &Drawn, longer: f64, count: u32, named: Option<&Named>| {
        work_of(drawn, longer, (count, named), [sheet::MOST, sheet::FEW]).1.iter().sum::<u64>()
    };
    let photo = landscape(12);
    // 3 colours in turn, so that no pixel is flat and there are fewer colours than asked.
    let three = Drawn::new(60, 40, |x, y| [[200, 40, 40, 255], [40, 160, 60, 255], [50, 60, 190, 255]][(x / 2 + y / 2) % 3]);
    let threads = [0x60_76_96, 0x5a_68_4c, 0xe4_d6_be, 0xc8_1e_23, 0xff_20_c0, 0x90_98_a0, 0x30_40_28].map(Rgb::from_hex);
    let named = Named { kept: threads[..1].to_vec(), others: threads[1..].to_vec() };
    let got = [work(&photo, 20.0, 8, None), work(&photo, 20.0, 14, None), work(&three, 10.0, 20, None), work(&photo, 20.0, 4, Some(&named))];
    // The same on every platform. They change only with the rule, and a loop that charges less than it does shows here.
    assert_eq!(got, [3_752_741, 3_113_801, 3_256_436, 1_643_414]);
}

#[test]
fn diag_sc_e0004_a_photo_past_the_budget_is_said() {
    let photo = landscape(12);
    let mut steps = ([(); 3].map(|()| Budget { max_work: 1_000_000, ..Budget::DEFAULT }.meter()), [(); 4].map(|()| Budget::DEFAULT.meter()));
    let size = (Mm::new(90.0).unwrap(), [sheet::MOST, sheet::FEW]);
    assert!(laid_within(photo.pixels(), size, 8, None, (Laying::FIRST, &mut Before::default()), (&mut steps.0, &mut steps.1)).is_err());
    let said = too_much();
    assert_eq!(said.code, Code::BudgetExhausted);
    assert_eq!(said.message, "Laying the photo flat in its own colours needed more than the work budget of 500000000 units.");
}

/// A dark animal before bands of `bands` colours, 240 × 180 px: a round head with a grey muzzle and 2 brown eyes, each with a
/// pupil and a light in it, or with none of these when `blind`; and the map of it.
fn animal(bands: &[[f64; 3]], blind: bool) -> (Drawn, Mask) {
    let mut grain = grain(5.0);
    let oval = |x: f64, y: f64, wide: f64, tall: f64| x * x / (wide * wide) + y * y / (tall * tall) < 1.0;
    let head = move |x: usize, y: usize| oval(x as f64 - 120.0, y as f64 - 95.0, 62.0, 66.0);
    let drawn = Drawn::new(240, 180, |x, y| {
        let (across, down, g) = ((x as f64 - 120.0).abs(), y as f64 - 95.0, grain());
        let eye = |reach: f64, middle: [f64; 2]| !blind && oval(across - middle[0], down - middle[1], reach, reach);
        let colour = if !head(x, y) {
            bands[y * bands.len() / 180].map(|part| part * (0.92 + 0.16 * x as f64 / 240.0))
        } else if eye(2.4, [25.0, -14.5]) {
            [226.0, 224.0, 218.0]
        } else if eye(4.5, [26.0, -12.0]) {
            [14.0, 11.0, 11.0]
        } else if eye(8.5, [26.0, -12.0]) {
            [96.0, 60.0, 30.0]
        } else if !blind && oval(across, down - 34.0, 30.0, 24.0) {
            [66.0, 58.0, 55.0]
        } else {
            [30.0, 26.0, 25.0]
        };
        mix(colour, colour, 0.0, g)
    });
    let alpha = (0..240 * 180).map(|at| if head(at % 240, at / 240) { 255 } else { 0 }).collect();
    (drawn, Mask { width: 240, height: 180, alpha })
}

/// The colours of a landscape, from its sky to its lawn.
const LAND: [[f64; 3]; 8] = [
    [150.0, 186.0, 226.0],
    [196.0, 208.0, 220.0],
    [120.0, 142.0, 152.0],
    [206.0, 196.0, 176.0],
    [152.0, 72.0, 54.0],
    [96.0, 130.0, 82.0],
    [140.0, 168.0, 84.0],
    [84.0, 104.0, 48.0],
];

/// An [`animal`] laid 45 mm large in 8 colours as `laying` says, after what was found `before`.
fn animal_laid(drawn: &Drawn, laying: Laying, before: &mut Before) -> Laid {
    laid(drawn.pixels(), Mm::new(45.0).unwrap(), 8, None, (laying, before)).unwrap().expect("a photo")
}

/// What is known of a photo before it is laid: where its subject is, or why that isn't known.
fn told(mask: Result<Mask, String>) -> Before {
    let mut before = Before::default();
    before.told_subject(mask);
    before
}

/// How light the light in each eye of an [`animal`] is laid, and the pupil round it, 360 pixels across.
fn eyes_of(laid: &Laid) -> [[u8; 2]; 2] {
    assert_eq!(laid.width, 360);
    [[142, 139], [217, 220]].map(|[light, pupil]| [at(laid, light, 121)[0], at(laid, pupil, 129)[0]])
}

/// Whether both eyes have a light in a dark pupil.
fn both_see(laid: &Laid) -> bool {
    eyes_of(laid).iter().all(|[light, pupil]| *light > 150 && *pupil < 50)
}

#[test]
fn req_cli_043_the_picture_that_favours_the_subject_sews_where_its_spots_show_better() {
    let (drawn, mask) = animal(&LAND[..5], false);
    let first = animal_laid(&drawn, Laying::FIRST, &mut Before::default());
    let mut before = told(Ok(mask));
    assert!(before.is_new() && !before.second_sews());
    let second = animal_laid(&drawn, Laying::FIRST, &mut before);
    assert!(before.second_sews() && !before.is_new() && before.unfavoured.is_none() && before.mask.is_none());
    // The eyes were 2 brown patches, and have their pupils and lights now.
    assert!(!both_see(&first) && both_see(&second), "{:?} {:?}", eyes_of(&first), eyes_of(&second));
    assert!(second.colours.len() <= 8 && (second.width, second.height) == (first.width, first.height));
    // `REQ-CLI-044`: laid again it is the picture chosen, dearer and in a colour fewer, and its eyes stay.
    assert!(animal_laid(&drawn, Laying::FIRST, &mut before) == second);
    for laying in Laying::AGAIN {
        let again = animal_laid(&drawn, laying, &mut before);
        assert!(both_see(&again) && again != second && again.colours.len() <= 8 - laying.fewer as usize, "{laying:?}: {:?}", eyes_of(&again));
        assert!(before.second_sews() && again != animal_laid(&drawn, laying, &mut Before::default()));
    }
}

#[test]
fn req_cli_043_the_first_picture_sews_when_a_test_doesn_t_hold() {
    // Before 8 bands of colour the second picture has too few threads for them. An animal without a spot shows none better.
    let (unknown, first) = (animal(&LAND[..5], false).0, Laying::FIRST);
    let mut before = told(Err("No map.".to_string()));
    assert!(animal_laid(&unknown, first, &mut before) == animal_laid(&unknown, first, &mut Before::default()));
    assert!(!before.second_sews() && before.unfavoured.as_deref() == Some("No map."));
    for (bands, blind) in [(&LAND[..], false), (&LAND[..], true)] {
        let (drawn, mask) = animal(bands, blind);
        let mut before = told(Ok(mask));
        let laid = animal_laid(&drawn, Laying::FIRST, &mut before);
        assert!(!before.second_sews() && before.unfavoured.is_none() && before.mask.is_none(), "{blind}");
        assert!(laid == animal_laid(&drawn, Laying::FIRST, &mut Before::default()), "{blind}");
    }
}

/// An [`animal`] laid as said from sheets of `most` pixels, each step of its second picture given `works` units; and what each
/// of those charged.
fn animal_within(most: [usize; 2], works: [u64; 4]) -> (Laid, Before, [u64; 4]) {
    let (drawn, mask) = animal(&LAND[..5], false);
    let mut before = told(Ok(mask));
    let mut first = [(); 3].map(|()| Budget::DEFAULT.meter());
    let mut second = works.map(|max_work| Budget { max_work, ..Budget::DEFAULT }.meter());
    let size = (Mm::new(45.0).unwrap(), most);
    let laid = laid_within(drawn.pixels(), size, 8, None, (Laying::FIRST, &mut before), (&mut first, &mut second)).unwrap().expect("a photo");
    let mut left = works;
    for (left, meter) in left.iter_mut().zip(second) {
        *left -= meter.work_left();
    }
    (laid, before, left)
}

#[test]
fn req_cli_044_a_second_picture_past_its_budget_leaves_the_first_and_says_so() {
    let whole = [sheet::MOST, sheet::FEW];
    let plenty = [Budget::DEFAULT.max_work; 4];
    let (_, before, spent) = animal_within(whole, plenty);
    assert!(before.second_sews());
    let first = animal_laid(&animal(&LAND[..5], false).0, Laying::FIRST, &mut Before::default());
    for step in 0..4 {
        let mut works = plenty;
        works[step] = spent[step] - 1;
        let (laid, before, _) = animal_within(whole, works);
        assert!(!before.second_sews() && laid == first, "{step}");
        assert_eq!(
            before.unfavoured.as_deref(),
            Some("Laying the photo flat in its own colours needed more than the work budget of 500000000 units.")
        );
    }
    // They change only with the rule, and a loop that charges less than it does shows here.
    assert_eq!(spent, [5_499_925, 7_605_900, 195_597, 13_021_821]);
}

#[test]
fn req_cli_043_in_a_large_photo_the_subject_is_told_on_the_pixels_its_colours_are_picked_from() {
    let (laid, before, _) = animal_within([sheet::MOST, 8_000], [Budget::DEFAULT.max_work; 4]);
    assert!(before.second_sews() && both_see(&laid));
    let counts = &before.favour.as_ref().unwrap().counts;
    assert!(counts.len() <= 8_100 && before.favour.as_ref().unwrap().spots.len() == 180 * 135, "{}", counts.len());
    assert!(counts.iter().all(|times| (0.25..=1.0).contains(times)) && counts[0] == 0.25 && counts.contains(&1.0));
}

#[test]
fn req_cli_043_a_photo_s_second_picture_is_the_same_on_every_platform() {
    let (laid, before, _) = animal_within([sheet::MOST, sheet::FEW], [Budget::DEFAULT.max_work; 4]);
    let colours = laid.colours.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ");
    assert!(before.second_sews());
    assert_eq!(
        (colours.as_str(), format!("{:016x}", fnv1a64(&laid.rgba)).as_str()),
        ("#1e1a19 #98bbe3 #9a4c3a #c4d0dc #cac0ad #738791 #3f3b3a #543723", "07b8ddd867fc385e")
    );
}

/// A dog on white paper, 300 × 240 px, in grain: a dark body and a head as white as the paper, joined to it all round but for
/// the body.
fn on_paper() -> Drawn {
    let mut grain = grain(1.0);
    Drawn::new(300, 240, |x, y| {
        let g = grain();
        match (x, y) {
            (90..170, 80..130) => mix([170.0, 110.0, 60.0], [170.0, 110.0, 60.0], 0.0, 5.0 * g),
            (90..170, 130..180) => mix([70.0, 45.0, 35.0], [70.0, 45.0, 35.0], 0.0, 5.0 * g),
            _ => mix([244.0; 3], [244.0; 3], 0.0, g),
        }
    })
}

/// How large a share of the picture is laid.
fn covered(laid: &Laid) -> f64 {
    number(laid.rgba.as_chunks::<4>().0.iter().filter(|pixel| pixel[3] == 255).count()) / number(laid.width * laid.height)
}

#[test]
fn req_cli_047_a_photo_is_laid_without_its_paper_each_time_and_only_when_it_may_be() {
    let dog = on_paper();
    let lay = |before: &mut Before, laying: Laying| laid(dog.pixels(), Mm::new(60.0).unwrap(), 4, None, (laying, before)).unwrap().unwrap();
    let whole = lay(&mut Before::default(), Laying::FIRST);
    assert!(!whole.on_paper && covered(&whole) == 1.0);
    // The body is 80 × 100 of the 300 × 240 pixels, 0.111 of them, and its rim is up to a pixel wide.
    let mut before = Before { paper_out: true, ..Before::default() };
    let [first, again] = [Laying::FIRST, Laying::AGAIN[0]].map(|laying| lay(&mut before, laying));
    for laid in [&first, &again] {
        assert!(laid.on_paper && (0.105..0.12).contains(&covered(laid)), "{}", covered(laid));
    }
    // The subject's place is known when the photo is laid first, and holds when it is laid again: a head of 80 × 60 beside it,
    // which makes it 0.178.
    let head = |at: usize| u8::from((170..250).contains(&(at % 300)) && (80..140).contains(&(at / 300))) * 255;
    let mask = Mask { width: 300, height: 240, alpha: (0..300 * 240).map(head).collect() };
    let mut before = Before { paper_out: true, ..told(Ok(mask)) };
    let [first, again] = [Laying::FIRST, Laying::AGAIN[0]].map(|laying| lay(&mut before, laying));
    for laid in [&first, &again] {
        assert!(laid.on_paper && (0.17..0.187).contains(&covered(laid)), "{}", covered(laid));
    }
}

#[test]
fn req_cli_047_the_colours_are_picked_without_the_paper_from_fewer_pixels_too() {
    let dog = on_paper();
    let mut before = Before { paper_out: true, ..Before::default() };
    let mut meters = [(); 7].map(|()| Budget::DEFAULT.meter());
    let (to_lay, to_favour) = meters.split_at_mut(3);
    let steps = (to_lay.try_into().unwrap(), to_favour.try_into().unwrap());
    let laid = laid_within(dog.pixels(), (Mm::new(60.0).unwrap(), [30_000, 8_000]), 3, None, (Laying::FIRST, &mut before), steps).unwrap().unwrap();
    // Both browns, and none is the paper's.
    assert!(laid.on_paper && laid.colours.len() >= 2 && laid.colours.iter().all(|rgb| rgb.r < 200), "{:?}", laid.colours);
}
