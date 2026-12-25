//! A portrait drawn in code, and the same laid flat at 3 sizes, as `stitch plan` lays it before VectorCraft traces it.
//!
//! **Why.** A face needs room: a patch of thread covers a square millimetre at the least, and the eye of a small face is
//! smaller. The user's page says from what size a face can be read, and this picture shows it with nobody's photo.

use stitchcraft_cli::photo;
use stitchcraft_core::{Mm, math};
use tiny_skia::{Color, Pixmap};

use super::{PEAR_SIDE, SPACE, paste, taken};

/// How tall the face is from the forehead to the chin, in pixels of the portrait.
const TALL: f64 = 216.0;
/// How tall the face is sewn in each picture beside the portrait, in millimetres.
const SEWN_MM: [f64; 3] = [10.0, 15.0, 25.0];

/// The portrait, and to its right the same laid flat with a face of each of [`SEWN_MM`], all as large.
pub(super) fn sizes() -> Result<Vec<u8>, String> {
    let taken = taken(scene);
    let side = PEAR_SIDE as usize;
    let count = u32::try_from(SEWN_MM.len()).map_err(|e| e.to_string())? + 1;
    let mut sheet = Pixmap::new(count * (PEAR_SIDE + SPACE) + SPACE, PEAR_SIDE + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &taken, PEAR_SIDE, (SPACE, SPACE));
    for (at, tall) in (1..).zip(SEWN_MM) {
        let longer = Mm::new(tall / TALL * f64::from(PEAR_SIDE)).map_err(|e| e.to_string())?;
        let picture = photo::Pixels { width: side, height: side, rgba: &taken };
        let laid =
            photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut photo::Before::default())).map_err(|d| d.to_string())?;
        let laid = laid.ok_or("the portrait was taken for a flat drawing")?;
        paste(&mut sheet, &stretched(&laid.rgba, laid.width, side), PEAR_SIDE, (at * (PEAR_SIDE + SPACE) + SPACE, SPACE));
    }
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// The square picture `rgba`, `from` pixels wide, `to` pixels wide: each pixel the one at its place.
fn stretched(rgba: &[u8], from: usize, to: usize) -> Vec<u8> {
    let at = |pixel: usize| (pixel % to * from / to, pixel / to * from / to);
    (0..to * to)
        .map(at)
        .flat_map(|(x, y)| rgba.get((y * from + x) * 4..).and_then(|rest| rest.first_chunk::<4>()).copied().unwrap_or_default())
        .collect()
}

/// The portrait's colour at `(x, y)`: a head in brown hair on a grey-green backdrop, lit from the left.
fn scene(x: f64, y: f64) -> [f64; 3] {
    // How far across and down from the middle of the face, in half its width and height.
    let (across, down) = ((x - 160.0) / 82.0, (y - 170.0) / (TALL / 2.0));
    let far = (across * across + down * down).sqrt();
    let shade = (0.96 - 0.20 * across - 0.10 * far * far).clamp(0.0, 1.1);
    let mut colour = [150.0, 165.0, 150.0].map(|c| c * (1.0 - 0.15 * y / 320.0));
    // The shoulders, the neck and the hair behind the face, and then the face.
    let blouse = (y - 268.0) / 60.0 - (across * 0.55).powi(2);
    colour = over(colour, [70.0, 92.0, 132.0], blouse * 60.0);
    let neck = (0.42 - across.abs()).min(1.75 - down).min(down - 0.5);
    colour = over(colour, [214.0, 160.0, 130.0].map(|c| c * (shade - 0.18)), neck * 60.0);
    let hair = 1.0 - ((across / 1.28).powi(2) + ((down + 0.12) / 1.18).powi(2)).sqrt();
    let strand = 1.0 + 0.16 * math::sin(x * 0.42 + 2.0 * math::sin(y * 0.03));
    if down < 0.75 {
        colour = over(colour, [92.0, 58.0, 38.0].map(|c| c * strand), hair * 90.0);
    }
    // The hair falls from a parting, over the top of the forehead.
    let forehead = 1.0 - ((across / 0.98).powi(2) + ((down + 0.02) / 0.98).powi(2)).sqrt() - 0.28 * (-(down + 0.45)).max(0.0) * (0.4 + across.abs());
    colour = over(colour, [236.0, 184.0, 152.0].map(|c| c * shade), forehead * 90.0);
    for side in [-1.0, 1.0] {
        let from = (across - side * 0.42, down + 0.12);
        // The cheek, the brow, the eye's white with its iris and lid.
        colour = blend(colour, [222.0, 140.0, 120.0], 0.35 * oval((across - side * 0.52, down - 0.28), 0.26, 0.16).clamp(0.0, 1.0));
        colour = over(colour, [84.0, 54.0, 38.0], oval((from.0, from.1 + 0.17 - 0.25 * from.0 * from.0 * 4.0), 0.25, 0.035) * 5.0);
        colour = blend(colour, [150.0, 100.0, 80.0], 0.55 * oval(from, 0.26, 0.12).clamp(0.0, 1.0));
        colour = over(colour, [238.0, 232.0, 226.0], oval(from, 0.19, 0.068) * 6.0);
        colour = over(colour, [62.0, 44.0, 34.0], oval(from, 0.085, 0.064) * 6.0);
        colour = over(colour, [48.0, 32.0, 26.0], oval((from.0, from.1 + 0.062), 0.215, 0.026) * 4.0);
    }
    // The shade beside and under the nose, the nostrils, and the lips with the line between them.
    colour = blend(colour, [176.0, 118.0, 94.0], 0.55 * oval((across - 0.13, down - 0.16), 0.08, 0.26).clamp(0.0, 1.0));
    colour = blend(colour, [150.0, 92.0, 74.0], 0.8 * oval((across, down - 0.34), 0.19, 0.05).clamp(0.0, 1.0));
    let mouth = (across, down - 0.60 + 0.35 * across * across);
    colour = over(colour, [186.0, 74.0, 78.0], oval(mouth, 0.30, 0.085) * 6.0);
    over(colour, [104.0, 34.0, 40.0], oval(mouth, 0.27, 0.018) * 4.0)
}

/// How far inside an oval round the origin, `wide` and `tall` to each side, `(x, y)` lies: 1 at its middle, 0 on its
/// outline and less outside.
pub(super) fn oval((x, y): (f64, f64), wide: f64, tall: f64) -> f64 {
    1.0 - ((x / wide).powi(2) + (y / tall).powi(2)).sqrt()
}

/// `under` with `colour` on it where `inside` is over 0, its edge soft over one step to either side.
pub(super) fn over(under: [f64; 3], colour: [f64; 3], inside: f64) -> [f64; 3] {
    blend(under, colour, (inside + 0.5).clamp(0.0, 1.0))
}

/// The colour a share `t` of the way from `from` to `to`.
fn blend(from: [f64; 3], to: [f64; 3], t: f64) -> [f64; 3] {
    let [r, g, b] = [0, 1, 2].map(|i: usize| from.get(i).zip(to.get(i)).map_or(0.0, |(from, to)| from + (to - from) * t));
    [r, g, b]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_stretched_by_whole_pixels() {
        let pixel = |level: u8| [level, level, level, 255];
        let small: Vec<u8> = [1, 2, 3, 4].into_iter().flat_map(pixel).collect();
        let large: Vec<u8> = [1, 1, 2, 2, 1, 1, 2, 2, 3, 3, 4, 4, 3, 3, 4, 4].into_iter().flat_map(pixel).collect();
        assert_eq!(stretched(&small, 2, 4), large);
    }

    #[test]
    fn an_oval_is_1_in_its_middle_and_0_on_its_outline() {
        assert_eq!([(0.0, 0.0), (2.0, 0.0), (0.0, -3.0), (4.0, 0.0)].map(|at| oval(at, 2.0, 3.0)), [1.0, 0.0, 0.0, -1.0]);
        assert_eq!([-1.0, 0.0, 1.0].map(|inside| over([0.0; 3], [8.0; 3], inside)), [[0.0; 3], [4.0; 3], [8.0; 3]]);
    }
}
