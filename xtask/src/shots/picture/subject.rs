//! A dark dog on a lawn, drawn in code, and the 2 pictures `stitch plan` lays of it: one with every part counted alike,
//! and the one that favours the dog.
//!
//! **Why.** The pick shares 8 threads out over the whole photo, and a dog's dark face gets one or 2 of them. The design page
//! and the user's page show what the second picture brings back, with nobody's photo. Where the dog is comes from the drawing
//! itself, and not from the cut-out's models, so that the picture is the same on every platform.

use stitchcraft_cli::photo::{self, second::Mask};
use stitchcraft_core::{Mm, math};
use tiny_skia::{Color, Pixmap};

use super::face::{oval, over};
use super::{PEAR_SIDE, SPACE, paste, taken};

/// How large the photo sews, in millimetres.
const SEWN_MM: f64 = 60.0;

/// The photo, the same laid once, and the picture that sews.
pub(super) fn threads() -> Result<Vec<u8>, String> {
    let taken = taken(|x, y| scene(x, y).0);
    let side = PEAR_SIDE as usize;
    let picture = photo::Pixels { width: side, height: side, rgba: &taken };
    let longer = Mm::new(SEWN_MM).map_err(|e| e.to_string())?;
    let laid = |mask: Option<Mask>| {
        let mut before = photo::Before::default();
        if let Some(mask) = mask {
            before.told_subject(Ok(mask));
        }
        let laid = photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut before)).map_err(|d| d.to_string())?;
        Ok::<_, String>((laid.ok_or("the dog's photo has no pixel")?, before.second_sews()))
    };
    let (once, _) = laid(None)?;
    let alpha = (0..PEAR_SIDE * PEAR_SIDE).map(|at| u8::from(scene(f64::from(at % PEAR_SIDE) + 0.5, f64::from(at / PEAR_SIDE) + 0.5).1) * u8::MAX);
    let (favoured, second) = laid(Some(Mask { width: side, height: side, alpha: alpha.collect() }))?;
    if !second {
        return Err("the dog's first picture sews, so there is no second to show".to_string());
    }
    let laid_side = u32::try_from(once.width).map_err(|e| e.to_string())?;
    let mut sheet = Pixmap::new(PEAR_SIDE + 2 * laid_side + 4 * SPACE, laid_side + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &taken, PEAR_SIDE, (SPACE, SPACE + (laid_side - PEAR_SIDE) / 2));
    paste(&mut sheet, &once.rgba, laid_side, (PEAR_SIDE + 2 * SPACE, SPACE));
    paste(&mut sheet, &favoured.rgba, laid_side, (PEAR_SIDE + laid_side + 3 * SPACE, SPACE));
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// The flowers of the lawn: how far across and down, and which of 4 colours.
const FLOWERS: [(f64, f64, usize); 24] = [
    (30.0, 194.0, 2),
    (44.0, 208.0, 0),
    (20.0, 219.0, 1),
    (97.0, 211.0, 3),
    (33.0, 229.0, 2),
    (70.0, 245.0, 3),
    (68.0, 258.0, 1),
    (14.0, 268.0, 2),
    (60.0, 275.0, 2),
    (69.0, 291.0, 3),
    (28.0, 300.0, 0),
    (276.0, 180.0, 3),
    (269.0, 190.0, 1),
    (291.0, 195.0, 0),
    (275.0, 205.0, 3),
    (221.0, 209.0, 2),
    (216.0, 219.0, 1),
    (268.0, 223.0, 0),
    (239.0, 248.0, 3),
    (254.0, 251.0, 1),
    (283.0, 251.0, 0),
    (263.0, 262.0, 0),
    (305.0, 257.0, 2),
    (302.0, 290.0, 1),
];
/// The colours of the flowers: yellow, pink, white and red.
const PETALS: [[f64; 3]; 4] = [[238.0, 206.0, 60.0], [222.0, 110.0, 140.0], [245.0, 240.0, 232.0], [196.0, 60.0, 52.0]];

/// The colour at `(x, y)`, and whether the dog is there: a black dog with a grey muzzle, brown eyes and a pink tongue, before
/// a house, hills and a lawn with flowers.
fn scene(x: f64, y: f64) -> ([f64; 3], bool) {
    let mut colour = [150.0 + 0.47 * y, 185.0 + 0.23 * y, 225.0 - 0.03 * y];
    colour = over(colour, [118.0, 142.0, 150.0], y - 96.0 - 10.0 * math::sin(x / 38.0));
    colour = over(colour, [96.0, 128.0, 84.0], y - 120.0 - 8.0 * math::sin(x / 27.0 + 1.0));
    let blade = math::sin(0.9 * x + 3.0 * math::sin(0.11 * y));
    colour = over(colour, [112.0 + 22.0 * blade, 150.0 + 20.0 * blade, 66.0 + 12.0 * blade].map(|c| c * (1.05 - 0.0012 * y)), y - 150.0);
    colour = over(colour, [206.0, 196.0, 178.0], (oval((x - 58.0, y - 118.0), 34.0, 26.0) * 28.0).min(146.0 - y));
    colour = over(colour, [150.0, 70.0, 52.0], (y - 74.0).min(104.0 - y).min(0.6 * y - 18.0 - (x - 58.0).abs()));
    for (across, down, petals) in FLOWERS {
        colour = over(colour, PETALS.get(petals).copied().unwrap_or_default(), oval((x - across, y - down), 5.2, 4.6) * 5.0);
    }
    // The dog, from its chest to its tongue: each part's colour, and how far inside it the place lies.
    let strand = math::sin(0.35 * x + 2.0 * math::sin(0.07 * y));
    let fur = |light: f64| [30.0 + 6.0 * strand, 26.0 + 5.0 * strand, 25.0 + 5.0 * strand].map(|c| c * light);
    let aside = (x - 160.0).abs();
    let parts = [
        (fur(0.8), oval((aside, y - 330.0), 92.0, 130.0) * 90.0),
        (fur(0.6), oval((aside - 68.0, y - 150.0), 30.0, 58.0) * 30.0),
        (fur(1.0), oval((aside, y - 150.0), 72.0, 78.0) * 70.0),
        (fur(2.1), oval((aside, y - 192.0), 38.0, 34.0) * 36.0),
        ([82.0, 56.0, 40.0], oval((aside - 31.0, y - 116.0), 12.0, 5.0) * 5.0),
        // The iris, the pupil and the light in it, on the same side of both eyes.
        ([96.0, 60.0, 30.0], oval((aside - 31.0, y - 140.0), 11.5, 10.0) * 10.0),
        ([14.0, 11.0, 11.0], oval((aside - 31.0, y - 140.0), 5.5, 5.5) * 5.0),
        ([225.0, 225.0, 220.0], oval(((x - 126.5).abs().min((x - 188.5).abs()), y - 136.5), 2.2, 2.2) * 2.0),
        ([8.0, 8.0, 10.0], oval((aside, y - 176.0), 14.0, 9.0) * 9.0),
        ([188.0, 84.0, 92.0], oval((aside, y - 216.0), 11.0, 14.0) * 11.0),
    ];
    parts.into_iter().fold((colour, false), |(colour, dog), (part, inside)| (over(colour, part, inside), dog || inside > 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dog_is_the_subject_and_the_lawn_isn_t() {
        assert_eq!([(160.0, 150.0), (160.0, 300.0), (160.0, 176.0), (97.0, 150.0)].map(|(x, y)| scene(x, y).1), [true; 4]);
        assert_eq!([(20.0, 20.0), (58.0, 90.0), (20.0, 300.0), (300.0, 200.0)].map(|(x, y)| scene(x, y).1), [false; 4]);
        // Its left eye has a light in it, on a dark pupil.
        let light = |x: f64, y: f64| scene(x, y).0[0];
        assert!(light(126.5, 136.5) > 200.0 && light(130.0, 141.0) < 30.0 && light(121.0, 140.0) > 80.0);
    }
}
