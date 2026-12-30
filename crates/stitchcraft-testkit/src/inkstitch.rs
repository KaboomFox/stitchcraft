//! A design's elements written as an SVG file that Ink/Stitch reads, with their parameters, for the Ink/Stitch
//! differential's cases of test sheets (`docs/src/design/conformance.md` › L3).
//!
//! **Why.** Automatic digitizing ends in ordinary elements whose settings are Ink/Stitch's parameters.
//! Written with them, the elements are a design Ink/Stitch sews with the same stitch types, so the stitches
//! StitchCraft makes of its own choices can be checked against another program's (`REQ-AUTO-021`), and both
//! programs sew the same file. The writer is `stitch expand`'s ([`stitchcraft_svg::written`], whose docs
//! describe the file), with Ink/Stitch's settings alone ([`Params::InkStitch`]): an element that sets one
//! of StitchCraft's own that a stitch type reads, such as `underlays_first` (`REQ-ASM-009`), is refused, and
//! the differential writes a sheet's file of the elements both programs sew alike, [`sewn_alike`]. It digitizes
//! a sheet's automatic shapes with `auto_short_stitches` `crowded`, `auto_point_taper_mm` 0,
//! `auto_even_zigzag_below_mm` 0 and `auto_mitred_corners` off ([`digitized`]):
//! by default an automatic satin column opens its bends (`bend_open_percent`, `REQ-SAT-030`) and tapers its
//! pull compensation into its points (`point_taper_mm`, `REQ-SAT-032`), both StitchCraft's own. With
//! `crowded` it sets Ink/Stitch's short-stitch settings instead (`REQ-AUTO-173`), at 0 it tapers
//! nothing (`REQ-AUTO-183`), and at 0 no narrow column sews an even zigzag (`even_zigzag`, `REQ-AUTO-219`). Off, a line's
//! corners aren't mitred nor its bends closed (`mitred_corners`, `closed_bends`, `REQ-AUTO-233`, `REQ-AUTO-235`). Each
//! automatic shape has `round_ends` `none`, so that a line ends square (`REQ-SAT-038`). The tests
//! read the file back with StitchCraft's SVG reader, which reads each element's shape, colour and parameters
//! as they were written (`REQ-PRM-003`, `REQ-SVG-009`).

use stitchcraft_core::{Budget, Diagnostic};
use stitchcraft_engine::auto::{CORNERS_MITRED, EVEN_BELOW, JOIN_LETTERS, OPEN_LETTERS, ROW_ENDS, SATIN_FRAMES, SHORT_STITCHES, TAPER};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_engine::generators::satin::ROUND_ENDS;
use stitchcraft_engine::generators::tatami::EDGE_RUN;
use stitchcraft_engine::testsheets::Cloned;
use stitchcraft_svg::written::{self, Options, Params};
pub use stitchcraft_svg::written::{MARGIN, data, sewn_alike};

/// The ordinary elements `design` sews as, as `stitchcraft_engine::auto::digitized` makes them with `budget`,
/// its automatic shapes digitized with `auto_short_stitches` `crowded`, `auto_point_taper_mm` 0, `auto_even_zigzag_below_mm` 0 and `auto_mitred_corners` off, so that
/// Ink/Stitch sews their satin columns alike, and `auto_clear_row_ends`, `auto_open_letters` and `auto_join_letters` off, so that it sews their fills' rows alike, and `auto_satin_frames` off, since a frame's column is made of mitred corners, the settings themselves left out of them; with what digitizing said. A design that can't be made again is digitized as it is.
pub fn digitized(design: &Design, budget: &Budget) -> (Vec<Element>, Vec<Diagnostic>) {
    let mut elements = design.elements().to_vec();
    for element in elements.iter_mut().filter(|element| element.automatic) {
        element.params.set(SHORT_STITCHES, "crowded");
        element.params.set(TAPER, "0");
        element.params.set(EVEN_BELOW, "0");
        element.params.set(ROW_ENDS, "false");
        element.params.set(CORNERS_MITRED, "false");
        element.params.set(OPEN_LETTERS, "false");
        element.params.set(SATIN_FRAMES, "false");
        element.params.set(JOIN_LETTERS, "false");
        element.params.set(ROUND_ENDS, "none");
    }
    let (made, said) = match Design::new(elements, design.settings) {
        Ok(crowded) => {
            let (made, said) = stitchcraft_engine::auto::digitized(&crowded, budget);
            (made.into_owned(), said)
        }
        Err(_) => {
            let (made, said) = stitchcraft_engine::auto::digitized(design, budget);
            (made.into_owned(), said)
        }
    };
    // The settings are automatic digitizing's: the elements it made sew as any other. A run round the edge is StitchCraft's own,
    // and the file leaves it out.
    let made = made
        .into_iter()
        .map(|mut element| {
            element.params.remove(SHORT_STITCHES);
            element.params.remove(TAPER);
            element.params.remove(EVEN_BELOW);
            element.params.remove(ROW_ENDS);
            element.params.remove(CORNERS_MITRED);
            element.params.remove(EDGE_RUN);
            // One that asks for round ends keeps them, and is refused: the 2 programs sew it otherwise.
            if element.params.get(ROUND_ENDS) == Some("none") {
                element.params.remove(ROUND_ENDS);
            }
            element
        })
        .collect();
    (made, said)
}

/// `elements`, in order, as an SVG file that Ink/Stitch reads, with the design's `settings`; or why they
/// can't be: no element has a point, or an element has a parameter of StitchCraft's own that a stitch type
/// reads.
pub fn svg(elements: &[Element], settings: &DesignSettings) -> Result<String, String> {
    svg_with(elements, settings, &[])
}

/// [`svg`], with the elements `clones` names drawn as clones of others; or why they can't be, as for `svg`,
/// or a clone of an element that isn't there.
pub fn svg_with(elements: &[Element], settings: &DesignSettings, clones: &[Cloned]) -> Result<String, String> {
    written::svg(elements, settings, &Options { params: Params::InkStitch, clones, styled: false })
}

/// [`svg`], each element painted by a `style` attribute, as Inkscape paints a path, rather than by
/// attributes of their own. Ink/Stitch's Auto-Route Running Stitch gives the elements it makes the style of
/// the stroke each comes from, and nothing else of its paint, so the strokes it routes are written so.
pub fn svg_styled(elements: &[Element], settings: &DesignSettings) -> Result<String, String> {
    written::svg(elements, settings, &Options { params: Params::InkStitch, clones: &[], styled: true })
}
