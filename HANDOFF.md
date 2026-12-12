# HANDOFF: x/small-letters (EXPERIMENT lane, never merged)

How letters too small for satin columns sew. Cut from m13.83-column-ends (9437f7de), called "base".
Brief: (a) runs that follow their curves, (b) weight (bean, two passes), (c) the wrong letters at
Poppins 4 mm, (d) pictures of satin and runs at 4 to 8 mm to choose where a text changes.

## How to run

- Engine switches, read at run time (base = none set): `SC_X_RUN_TOL` (tolerance of a glyph's run),
  `SC_X_RUN_LEN` (its stitch length), `SC_X_RUN_WEIGHT=bean|double` (a text that runs), `SC_X_COLUMNS_FROM`
  (stands in for `COLUMNS_FROM`: 0 every text as columns, 100 every text as runs). Code: `x_small` in
  `crates/stitchcraft-engine/src/auto/mod.rs`, `strokes_of` in `auto/letters.rs`.
- Probe: `apps/stitchcraft-cli/tests/probe_small.rs` (`FONTS`, `HEIGHTS`, `LABEL`, `PES`, `DUMP`, `SHOWX`),
  run with the machine's cargo settings: `cargo test -p stitchcraft-cli --test probe_small -- --ignored --nocapture small`.
  Faces: Liberation Serif Regular, Poppins Regular, Playfair Display, Noto Sans Condensed SemiBold (corpus).
- Pictures: `stitch preview FILE.pes --style realistic --scale 30`.

## Findings so far

(a) Why the stitches are long: the centre lines are fine (points 0.1 to 0.25 mm apart). A glyph's run takes
the running stitch's default tolerance, 0.2 mm (the generator keeps 0.18 mm of it), and 2.5 mm stitches. On a
curve of radius r the stitches may be as long as 2*sqrt(2*r*0.18): about 1.5 mm on a C at capitals 5 mm
(measured: 9 stitches of 1.47 to 1.51 mm round the C), so each needle point turns 35 to 40 degrees. The
generator does what it is told; the tolerance is too loose for letters this small.
