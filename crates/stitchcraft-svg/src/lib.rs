//! SVG adapter (layer L3): SVG documents to the engine's design model.
//!
//! Hosts translate their documents into a [`Design`](stitchcraft_engine::design::Design), so the engine
//! never sees SVG (`docs/src/design/architecture.md` › Hosts, ports and adapters). This crate is the
//! translation for SVG files: [`read`] turns a file into a design and the warnings about what it left out
//! or simplified.
//!
//! What it reads (roadmap step M3.3): paths and the basic shapes, groups and `<switch>`, transforms, the
//! root's size and viewBox (so lengths come out in millimetres), fill and stroke colours with
//! `currentColor`, each shape's fill before its stroke, and everything that hides an element. Since M4.8
//! it reads each stroke's width and join, and Ink/Stitch's design settings in the file's metadata. Of
//! Ink/Stitch's own objects it knows enough not to stitch them: command symbols and their connectors,
//! connector-tool lines and helper paths are left out; trim and stop commands, and the ignore commands and
//! setting, are applied. It reads style sheets as editors write them, with element, class and id
//! selectors (`REQ-SVG-006`), and a file an older Ink/Stitch saved as Ink/Stitch updates it ([`version`],
//! `REQ-SVG-007`). Since M8 it reads every `inkstitch:*` setting of a shape, Ink/Stitch's commands, clip
//! paths, and clones (`<use>`), which sew what they show where they show it. Since M14.1 [`font`] reads an
//! embroidery font in Ink/Stitch's format, a folder of a `font.json` and glyph files, each glyph a design of
//! its own. Since M14.7 it reads a `<text>` element under automatic digitizing, for [`lettering::objects`]
//! to sew in an embroidery font.
//!
//! Its invariants:
//!
//! - **It never fails on content.** Any path data, degenerate arcs included, is read the way SVG viewers
//!   draw it (`REQ-SVG-002`, fuzzed); only a file that is not SVG at all, or whose size cannot be read, is
//!   refused (`SC-E0801`).
//! - **Nothing is dropped silently.** What it leaves out or simplifies is a warning (`SC-W0802`,
//!   `SC-W0804`), unless a viewer would not show it either.
//! - **Positions are exact** to well within a micrometre (`REQ-SVG-001`), and the same on every platform:
//!   transforms are built with `stitchcraft_core::math`, not the platform's trigonometry.
//! - **Work is bounded** by the file size limit, the XML node limit and the budget.
#![forbid(unsafe_code)]

/// Records that the planning rule `$id` was applied, for the list of what the conformance suite has to run
/// (`stitchcraft_core::reach`, with the test-only feature `reach`). It is nothing in any other build.
macro_rules! reach {
    ($id:literal) => {
        #[cfg(all(feature = "reach", not(target_arch = "wasm32")))]
        stitchcraft_core::reach::rule($id);
    };
}

mod document;
pub mod font;
pub mod inkstitch;
pub mod lettering;
mod path;
mod settings;
mod sheet;
mod style;
mod text;
mod transform;
pub mod version;
pub mod written;

pub use document::{Svg, read, read_with};
pub use text::MAX_BYTES;

/// Reading text costs a work unit per this many bytes, about one per number pair: a transform, a point list,
/// a style sheet and a `style` attribute, each time it is read.
const BYTES_PER_UNIT: usize = 8;
