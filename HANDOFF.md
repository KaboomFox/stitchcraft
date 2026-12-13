# HANDOFF: M15.23 (PROOF lane), a glyph sewn as lines keeps every stroke

Brief: `/home/claude/work/notes/m15.23-prompt.md`. Deleted in the last commit before the pull request.

## How to run

- Probe (removed before the pull request): `apps/stitchcraft-cli/tests/probe_lost.rs`, tests `pieces` (glyphs
  that lose a piece: 2 % or more of the outline farther than its thickest half-width + 0.5 mm from its stitches)
  and `sample` (the sample text's stitches, jumps, thickest median and max of 4 placements, 25 grids).
  `RUNS=1` sets `auto_min_lettering_column_mm=3` so every text sews as lines, as the experiment's
  `SC_X_COLUMNS_FROM=100` did; `TEXT=` another text. Runner: `/home/claude/work/notes/m15.23-work/run.sh`.
- Main measured by checking out efd48146's `auto/glyphs/inside.rs`, `auto/mod.rs`, `auto/letters.rs`, running,
  and `git checkout HEAD -- crates/stitchcraft-engine/src/auto/` after.

## Done

- Reproduced on main efd48146 (`RUNS=1`): 16 glyphs lose a piece, the experiment's 16 exactly. Branch: 0
  (also 0 with each face's own choice, where main loses 15).
- Failing case first (commit d1fa3cf6): `req_font_066_a_glyph_sewn_as_lines_keeps_every_stroke_its_route_passes_twice`.
- Fix 1 `auto/glyphs/inside.rs` `part_routed` (no `again`); fix 2 `auto/mod.rs` `sewn` + `auto::letters::round`.
  REQ-FONT-066, REQ-FONT-067 (two rules: independent causes, 6 and 10 of the 16). REQ-FONT-051 and SC-W1131 text.
- Hand mutants on the new lines: all caught.
- Cost (sample text, main to branch): stitches +0.9 to +5.8 %, jumps +0/+1, thickest median up to +0.74 (Playfair
  4 mm 1.27 to 2.01; serif 4 mm 1.32 to 1.80); without i and j the branch reads as main to the hundredth.
  Tables: notes `rows-main-*.tsv`, `rows-fix-*.tsv`, `rows-fix-noij.tsv`. Docs: fonts.md, roadmap, ROADMAP.md,
  machine-testing.
- Pictures: notes `before-after-{playfair-5,serif-4,sans-4,condensed-8}.png` ("fjord Vivid jig").

## Next

Conformance run for goldens that move (bless on purpose), `cargo xtask docs`/`shots --check`, prepush, delete
the probe and this file, draft PR with `--label golden-change` if goldens moved.
