//! A pear and a berry on white paper, drawn in code, laid with the paper and without it.
//!
//! **Why.** Without a style `stitch` leaves the plain paper round a thing out (`REQ-CLI-047`). The design page and the user's
//! page show what that spares, with a photo that anyone can draw again.

use stitchcraft_cli::photo;
use stitchcraft_core::Mm;
use tiny_skia::{Color, Pixmap};

use super::{LIGHT, Light, PEAR_SIDE, SPACE, berry, paste, scene, taken};

/// How large the photo sews, in millimetres.
const SEWN_MM: f64 = 60.0;
/// The fabric the 2 designs lie on.
const FABRIC: [u8; 3] = [196, 206, 222];

/// The photo, the same laid whole, and laid without its paper, both on [`FABRIC`].
pub(super) fn left_out() -> Result<Vec<u8>, String> {
    let light = Light::from(LIGHT);
    let taken = taken(|x, y| berry(x, y, &light).unwrap_or_else(|| scene(x, y, &light)));
    let side = PEAR_SIDE as usize;
    let picture = photo::Pixels { width: side, height: side, rgba: &taken };
    let longer = Mm::new(SEWN_MM).map_err(|e| e.to_string())?;
    let laid = |paper_out: bool| {
        let mut before = photo::Before::default();
        before.paper_out = paper_out;
        let laid = photo::laid(picture, longer, photo::COLOURS, None, (photo::Laying::FIRST, &mut before)).map_err(|d| d.to_string())?;
        let laid = laid.ok_or("the pear's photo has no pixel")?;
        if laid.on_paper == paper_out { Ok(laid) } else { Err("the pear's paper wasn't found, or was where nobody looked".to_string()) }
    };
    let (whole, thing) = (laid(false)?, laid(true)?);
    let laid_side = u32::try_from(whole.width).map_err(|e| e.to_string())?;
    let mut sheet = Pixmap::new(PEAR_SIDE + 2 * laid_side + 4 * SPACE, laid_side + 2 * SPACE).ok_or("a picture with no pixels")?;
    sheet.fill(Color::WHITE);
    paste(&mut sheet, &taken, PEAR_SIDE, (SPACE, SPACE + (laid_side - PEAR_SIDE) / 2));
    for (at, laid) in (0..).zip([&whole, &thing]) {
        paste(&mut sheet, &on_fabric(&laid.rgba), laid_side, (PEAR_SIDE + 2 * SPACE + at * (laid_side + SPACE), SPACE));
    }
    sheet.encode_png().map_err(|e| format!("the PNG encoder failed: {e}"))
}

/// `rgba`, each pixel opaque or transparent, with the fabric where it is transparent.
fn on_fabric(rgba: &[u8]) -> Vec<u8> {
    let [r, g, b] = FABRIC;
    rgba.as_chunks::<4>().0.iter().flat_map(|pixel| if pixel[3] == u8::MAX { *pixel } else { [r, g, b, u8::MAX] }).collect()
}
