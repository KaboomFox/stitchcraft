//! The settings automatic digitizing gives each fill it makes, beyond the rules' choice of stitch: they are
//! set on the fill as a person could set them on a fill drawn by hand, so that a design written out with
//! `stitch expand` sews as the automatic one did.
//!
//! - Its turns between rows are kept as stitches (`turn_stitches`, `REQ-FILL-TAT-014`): its rows lie closer
//!   together than a machine's shortest stitch, and a row that starts inside the outline leaves a notch of
//!   bare fabric in the fill's edge (`REQ-AUTO-027`).
//!
//! The pieces sewn as rows also keep their rows' needle points clear of their ends: their own settings say so
//! (`super::rows::settings`, `REQ-AUTO-230`).

use crate::design::{Element, Shape};
use crate::generators::tatami::TURN_STITCHES;

/// `element` as automatic digitizing made it: a fill with its turns kept as stitches. Any other element is as
/// it was.
pub(super) fn turning(mut element: Element) -> Element {
    if matches!(element.shape, Shape::Fill { .. }) {
        element.params.set(TURN_STITCHES, "true");
    }
    element
}
