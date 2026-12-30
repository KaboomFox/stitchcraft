//! A sewn patch on a table, drawn in code, laid as a photo and in the patch style.
//!
//! **Why.** A photo of a patch has far more colours than the patch has threads. The design page and the user's page show what
//! `--style patch` makes of one (`REQ-CLI-059` to `REQ-CLI-061`), with a photo that anyone can draw again.

use stitchcraft_cli::photo;
use stitchcraft_core::rng::SplitMix64;
use stitchcraft_core::{Mm, math};
use tiny_skia::{Color, Pixmap};

use super::{SPACE, paste};

/// How many pixels the photo is along each side, and how large it sews, in millimetres: 8 pixels each make [`LAID`].
const SIDE: u32 = 300;
const SEWN_MM: f64 = 50.0;
/// How many pixels the photo laid flat is along each side.
const LAID: u32 = 400;
/// The fabric the 2 designs lie on.
const FABRIC: [u8; 3] = [196, 206, 222];
/// The threads of the patch, and the table it lies on.
const NAVY: [f64; 3] = [34.0, 46.0, 104.0];
const GOLD: [f64; 3] = [226.0, 170.0, 44.0];
const WHITE: [f64; 3] = [232.0, 232.0, 226.0];
const GREEN: [f64; 3] = [40.0, 112.0, 62.0];
const TABLE: [f64; 3] = [222.0, 216.0, 202.0];

/// The photo, the same laid as a photo, and the patch laid in its threads, both on [`FABRIC`].
pub(super) fn laid() -> Result<Vec<u8>, String> {
    let taken = taken();
    let side = SIDE as usize;
    let picture = photo::Pixels { width: side, height: side, rgba: &taken };
    let longer = Mm::new(SEWN_MM).map_err(|e| e.to_string())?;
    let whole = photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut photo::Before::default()));
    let whole = whole.map_err(|d| d.to_string())?.ok_or("the patch's photo has no pixel")?;
    let asked = photo::patch::Asked { longer, most: photo::COLOURS, named: None, laying: photo::Laying::FIRST };
    let patch = photo::patch::laid(picture, asked).map_err(|d| d.to_string())?.ok_or("the patch has no pixel")?;
    if !patch.cut || whole.width != LAID as usize {
        return Err("the patch's table wasn't left out, or its photo is laid at another size".to_string());
    }
    let mut sheet = Pixmap::new(SIDE + 2 * LAID + 4 * SPACE, LAID + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &taken, SIDE, (SPACE, SPACE + (LAID - SIDE) / 2));
    paste(&mut sheet, &whole.rgba, LAID, (SIDE + 2 * SPACE, SPACE));
    paste(&mut sheet, &on_fabric(&patch.laid), LAID, (SIDE + LAID + 3 * SPACE, SPACE));
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// The photo: a round patch of a white peak on green ground, before a navy sky with a gold sun, in a gold border. Each thread
/// is lighter and darker by turns, as its stitches lie, and the light and the table are brighter to the left.
fn taken() -> Vec<u8> {
    let mut grain = SplitMix64::new(11);
    let middle = f64::from(SIDE) / 2.0;
    let pixel = |x: u32, y: u32| {
        let (x, y) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        let (across, down) = (x - middle, y - middle);
        let far = (across * across + down * down).sqrt();
        let lamp = 1.12 - 0.24 * x / f64::from(SIDE);
        if far > 120.0 {
            let shadow = 0.2 * (1.0 - (far - 120.0) / 9.0).clamp(0.0, 1.0);
            return (TABLE, (1.03 - 0.1 * x / f64::from(SIDE)) * (1.0 - shadow));
        }
        let sun = (across + 48.0) * (across + 48.0) + (down + 42.0) * (down + 42.0);
        let (thread, way) = match () {
            () if far > 106.0 => (GOLD, 0.9 * far + 40.0 * across.abs() / far),
            () if down > 44.0 => (GREEN, 1.3 * x + 0.6 * y),
            () if across.abs() < 0.72 * (down + 62.0) => (WHITE, 0.5 * x + 1.5 * y),
            () if sun < 26.0 * 26.0 => (GOLD, 1.7 * x),
            () => (NAVY, 0.7 * x + 1.5 * y),
        };
        (thread, lamp * (1.0 + 0.1 * math::sin(way)))
    };
    let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for (x, y) in (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y))) {
        let ((colour, light), noise) = (pixel(x, y), grain.next_in(-4.0, 4.0));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to 0 to 255.
        rgba.extend(colour.map(|part| (part * light + noise).round().clamp(0.0, 255.0) as u8));
        rgba.push(u8::MAX);
    }
    rgba
}

/// The patch `laid`, each 2 by 2 pixels averaged into one, in the middle of a square of fabric [`LAID`] pixels along.
fn on_fabric(laid: &photo::Laid) -> Vec<u8> {
    let side = LAID as usize;
    let before = [laid.width, laid.height].map(|own| (2 * side).saturating_sub(own) / 2);
    let of = |x: usize, y: usize| {
        let (x, y) = (x.checked_sub(before[0])?, y.checked_sub(before[1])?);
        let pixel = laid.rgba.as_chunks::<4>().0.iter().skip(y * laid.width + x).take(usize::from(x < laid.width)).next()?;
        (pixel[3] == u8::MAX).then_some([pixel[0], pixel[1], pixel[2]])
    };
    let mut rgba = Vec::with_capacity(side * side * 4);
    for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(right, below)| of(2 * x + right, 2 * y + below).unwrap_or(FABRIC));
        for part in 0..3 {
            let sum: u32 = four.iter().filter_map(|pixel| pixel.get(part)).map(|part| u32::from(*part)).sum();
            rgba.push(u8::try_from(sum / 4).unwrap_or(u8::MAX));
        }
        rgba.push(u8::MAX);
    }
    rgba
}
