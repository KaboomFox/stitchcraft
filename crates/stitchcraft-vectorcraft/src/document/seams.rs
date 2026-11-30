//! A trace's seam fills, left out with `SC-I0823` (`REQ-VC-037`).
//!
//! **Why.** From the VectorCraft that follows 0.24.1, a picture traced by Image Trace's Abutting method with
//! fills holds a clip group named `Seam Fills` under its shapes, the first object of the trace's group
//! (VectorCraft's `docs/mcp.md` › `imageTrace.make`, read at `ad642cb3`). For each colour it holds a stroke
//! 1.5 image pixels wide along the edges where a shape of that colour meets one drawn after it, in that
//! colour, clipped to the image's box. A screen anti-aliases each shape on its own, which leaves a light
//! hairline along a shared edge, and the strokes cover it. Stitches show no such hairline. Sewn, each stroke
//! would be a running stitch in the lower colour along every edge, and the lowest of them, not the picture's
//! background, would be the design's lowest shape, so that automatic digitizing would sew the background
//! (`REQ-AUTO-009`). So the group is left out with everything in it, as a group named `stitch:ignore` is.
//!
//! **Which group.** The one VectorCraft documents: a clip group with the name VectorCraft gives it. A group
//! of that name that is not a clip group, and a clip group renamed, are read as any group is, so that a
//! person who wants the strokes sewn renames the group.

use stitchcraft_core::Code;

use super::{Reader, called};
use crate::wire::{Kind, Node};

/// The name VectorCraft gives a trace's seam fills.
pub(super) const NAME: &str = "Seam Fills";

impl Reader<'_> {
    /// Whether `node`, a group whose kind is `kind`, is a trace's seam fills ([the module](self)), which is
    /// left out with everything in it, and `SC-I0823` names with `label`.
    pub(super) fn seam_fills(&mut self, node: &Node, kind: &Kind, label: &str) -> bool {
        let seams = kind.clip && node.name.as_deref() == Some(NAME);
        if seams {
            let message = format!(
                "{} holds the strokes Image Trace draws along the edges its shapes share, which a screen needs and stitches don't, so it \
                 is left out with everything in it.",
                called(node, "The clip group")
            );
            self.warn(Code::VcSeamFillsLeftOut, Some(label), message, Some("Rename the group to sew its strokes."));
        }
        seams
    }
}
