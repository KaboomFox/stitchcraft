# stitchcraft-outlines

Layer **L1**. Glyph outlines from font files. The crate reads a TrueType or OpenType font, or a font of a
collection, from its bytes and at an instance of a variable font. It shapes a line of text in it and gives
each glyph's outline as closed contours in font units. M15's lettering in ordinary fonts digitizes what it gives.

Design: `docs/src/design/fonts.md` (Glyph outlines), and ADR-0021 for the choice of crates.

| Module | Purpose |
|---|---|
| `font` | `Font::open` from bytes, a face and an `Instance` (Regular, the default, a named instance, axis values); `faces`; the units per em, capitals' height and x-height, and the capitals' height measured on H, I, E and X (`Font::measured_cap_height`); the characters it maps (`Font::characters`); `Failed` |
| `line` | `Font::line`: the text shaped by harfrust into `Placed` glyphs with their positions, advances, clusters and outlines, and the warnings of the line |
| `outline` | `Outline`, `Contour`, `Segment`, `FontPoint`, and the pen that records what skrifa draws, up to `MAX_GLYPH_COMMANDS` |

## Invariants

- Never crashes on a font: no bytes make it panic (`REQ-FONT-032`, the fuzz target `read_font`). A font
  that can't be used is refused with `SC-E1121` or `SC-E1122`, and a glyph that can't be drawn is left out
  and named by `SC-W1123`. A character the font lacks is named by `SC-W1107`, and a line in 2 directions by
  `SC-W1124`.
- Every loop over input charges the budget: each instance of `fvar` and each axis looked at, and each
  character, glyph and outline command. The font file's size, a line's length and a glyph's commands have caps
  (`REQ-FONT-033`).
- Deterministic: ordered collections only, and no clock or randomness. A line's digest is pinned
  (`REQ-FONT-035`).
- Outlines are unhinted, in font units with y up, with components placed and curves kept as the font draws
  them, quadratic or cubic (`REQ-FONT-031`).
- No font file is committed: the cases build their fonts in code (`stitchcraft_testkit::fonts`), and the
  corpus's fonts are fetched (`cargo xtask corpus --font-files`, `REQ-FONT-037`).

## Dependencies

`stitchcraft-core` (budget, diagnostics), skrifa 0.50 and harfrust 0.16, which read the font through one
read-fonts. Only this crate may depend on skrifa and harfrust (`cargo xtask layers`). It builds for
`wasm32-unknown-unknown`.
