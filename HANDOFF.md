# HANDOFF: x/narrow (EXPERIMENT lane, never merged)

M15.26 (small letters' columns) and M13.91 (a stroke about 1 mm wide). Cut from x/corners (a0aa4990), whose own
hand-off is in that branch. "Base" is this branch with no `SC_X_` switch set: it sews as m13.83-column-ends.

## Switches (all read in `crates/stitchcraft-engine/src/auto/x_corners.rs`)

- `SC_X_STEM_WIDER=MM` (M15.26): every glyph column sews MM wider in all, MM/2 added to each side's pull
  compensation after today's (`letters::column`). A side along a hole kept open gets none.
- `SC_X_STEM_UNDERLAY=1` (M15.26): a glyph column narrower than 1.5 mm (today bare, `letters::bare`) gets a
  centre walk, as a picture's narrow column has (`letters::x_underlaid`, `satin_settings::column`; its order in
  `columns.rs` counts it as walking once). Only where the column sews 0.8 mm wide or more (`WALK_HELD_FROM`:
  its width, its own pull on both sides, widened to the narrowest lettering column but for a hairline, plus any
  `SC_X_STEM_WIDER`): twice the thread's 0.4 mm, so the top stitches reach a thread's width past the walk on
  each side. The room beside a side is not counted.
- `SC_X_THIN=column` (M13.91): an automatic stroke (no glyph, rule Line or Column) from 0.6 to 1.5 mm wide sews
  as a satin column with a glyph's settings (`satin_settings::x_thin`): pull 10 % of the width, at least
  0.1 mm, no underlay, a narrow glyph column's spacing (1.25x below 1.5 mm, 1.1x at 1.5). No mitred legs, no
  `SC_X_CORNERS`. The column is drawn by its rails, as a glyph's is: drawn as a centre line no wider than
  `min_satin_stroke_width_mm` it was turned back into a run by `generate::too_narrow` (`SC-W0212`).

## How to run

Build `cargo build -p stitchcraft-cli --bin stitch` with the machine's settings, target
`/home/claude/work/targets/x-narrow`. Scripts (notes folder, not in the repository): `letters.py` (part 1),
`thin.py` then `thin.py pics` (part 2), `common.py` (measures).

## Status

In progress: tables and pictures being made. See below once filled.
