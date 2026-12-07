//! Glyph outlines from font files: a font read, a line of text shaped in it, and each glyph's outline in
//! font units ([fonts](../../../docs/src/design/fonts.md#glyph-outlines)).
//!
//! M15 sews text in an ordinary TrueType or OpenType font. This crate is the part that reads the font, so
//! the crates that digitize the glyphs never see a font file: they get positioned glyphs and closed
//! contours. skrifa reads the font and harfrust shapes the text, through one read-fonts (ADR-0021), and
//! only this crate depends on them, so the plug-ins and the other libraries don't carry them.
//!
//! A font is untrusted input. skrifa reads a table only when it is used, so a damaged font usually opens,
//! and the damage shows when a glyph is drawn or a line shaped. This crate refuses a font it can't use
//! with a coded error, and names a glyph it can't draw with a coded warning. It never leaves one out
//! unsaid. Every line charges the budget for its characters, its glyphs and their outline commands, and
//! the file's size, a line's length and a glyph's commands have caps.
//!
//! - [`font`](mod@font): [`Font::open`], at an instance of a variable font, and the font's measures.
//! - [`line`](mod@line): [`Font::line`], the text shaped into placed glyphs with their outlines.
//! - [`outline`](mod@outline): the outline types and the pen that records them.

#![forbid(unsafe_code)]

// The workspace names the font crates `outlines-skrifa` and `outlines-harfrust`, so that they sit beside
// VectorCraft's older versions when this repository joins its workspace. The code names them as they are.
extern crate outlines_harfrust as harfrust;
extern crate outlines_skrifa as skrifa;

pub mod font;
pub mod line;
pub mod outline;

pub use font::{Failed, Font, Instance, MAX_FONT_BYTES, MEASURED_CAPITALS, faces};
pub use line::{Line, MAX_LINE_CHARS, Placed};
pub use outline::{Contour, FontPoint, MAX_GLYPH_COMMANDS, Outline, Segment};
