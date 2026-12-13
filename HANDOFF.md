# HANDOFF: M15.23 (PROOF lane), a glyph sewn as lines keeps every stroke

Brief: `/home/claude/work/notes/m15.23-prompt.md`. Deleted in the last commit before the pull request.

## How to run

- Probe (removed before the pull request): `apps/stitchcraft-cli/tests/probe_lost.rs`, tests `pieces` (glyphs
  that lose a piece: 2 % or more of the outline farther than its thickest half-width + 0.5 mm from its stitches)
  and `sample` (the sample text's stitches, jumps, thickest median and max of 4 placements, 25 grids).
  `RUNS=1` sets `auto_min_lettering_column_mm=3` so every text sews as lines, as the experiment's
  `SC_X_COLUMNS_FROM=100` did. Runner: `/home/claude/work/notes/m15.23-work/run.sh pieces LABEL=x RUNS=1`.
- Faces (craft-fonts corpus): Liberation Serif and Playfair Display at 4, 5, 6 mm; Poppins at 4; Noto Sans
  Condensed SemiBold at 5 and 8.

## Done

- Reproduced on main efd48146, `RUNS=1`: 16 glyphs lose a piece (serif 4/5 i j; Playfair 4 i j; Playfair 5
  V 79.3 %, v 49.5 %, i, j; Playfair 6 V 81.0 %, W 10.8 %, v 51.6 %; Poppins 4 i j; Condensed 8 f 26.9 %),
  exactly the experiment's 16. Without `RUNS` (the faces' own choice) 15: Condensed sews satin there.
- Failing case: `req_font_066_a_glyph_sewn_as_lines_keeps_every_stroke_its_route_passes_twice`
  (`crates/stitchcraft-engine/src/auto/glyphs/tests.rs`), a code-built V of hairlines with serifs past its advance.

## Next

Fix 1 in `auto/glyphs/inside.rs` `part_routed`; fix 2 in `auto/mod.rs` `sewn` (a glyph's narrow part whose
centre lines are shorter than 2 shortest stitches runs round its outline); requirements REQ-FONT-066/067,
docs (fonts.md routing and thin strokes), goldens, machine-testing, roadmap, prepush, draft PR.
