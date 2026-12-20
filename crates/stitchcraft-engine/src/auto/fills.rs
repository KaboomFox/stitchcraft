//! The settings automatic digitizing gives each fill it makes, beyond the rules' choice of stitch: they are
//! set on the fill as a person could set them on a fill drawn by hand, so that a design written out with
//! `stitch expand` sews as the automatic one did.
//!
//! - Its turns between rows are kept as stitches (`turn_stitches`, `REQ-FILL-TAT-014`): its rows lie closer
//!   together than a machine's shortest stitch, and a row that starts inside the outline leaves a notch of
//!   bare fabric in the fill's edge (`REQ-AUTO-027`).
//! - Its needle points keep clear of its rows' ends (`clear_row_ends`, `REQ-FILL-TAT-024`) when the shape's
//!   `auto_clear_row_ends` is on, its default (`REQ-AUTO-230`). The short stitches at a row's ends were where
//!   the needle holes of automatic fills crowded most: 104 of the 166 needle points at the most crowded spots
//!   of 10 drawn pictures ended a stitch under 0.5 mm long. Off, the fill takes every needle point of its
//!   rows, as before.

use super::AutoParams;
use crate::design::{Element, Shape};
use crate::generators::tatami::{CLEAR_ROW_ENDS, TURN_STITCHES};

/// `element` as automatic digitizing made it, by the shape's `rules`: a fill with its turns kept as stitches,
/// and its needle points clear of its rows' ends where the rules say so. Any other element is as it was.
pub(super) fn turning(mut element: Element, rules: &AutoParams) -> Element {
    if matches!(element.shape, Shape::Fill { .. }) {
        element.params.set(TURN_STITCHES, "true");
        if rules.auto_clear_row_ends {
            element.params.set(CLEAR_ROW_ENDS, "true");
        }
    }
    element
}
