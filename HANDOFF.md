# HANDOFF: x/letter-joins (EXPERIMENT lane, never merged)

Satin letters of about 6 to 12 mm come out thicker and rougher than C's (C fills letters with flat rows).
Baseline 2026-12-14: thickest spot, median of the design sets, ours 3.19 / C 2.28 (logos), 3.00 / 2.24 (text).
Cut from `origin/main` 65837cf2. With no `SC_X_` variable set this branch sews as `main`.

## Switches

- `SC_X_DUMP_PLAN=FILE` (`apps/stitchcraft-cli/src/commands/plan/xdump.rs`): `stitch plan` and `stitch
  lettering` write the planned stitches as JSON to FILE: each sewn stitch with its element and role, each
  digitized element's stitch type, the grid's origin, and the engine's thickest spot and its layers.
  Measuring only; it changes no stitch. (The stitch types come from a second digitizing and often don't match
  the plan's elements; `causes.py` reads a satin or tatami type from it and else the stitches' shape.)
- `SC_X_PULL=share` (`crates/stitchcraft-engine/src/auto/x_joins.rs`, try 1): an area's satin column takes its
  pull compensation by its width, as glyphs and lines do (`letters::own_pull`: a tenth of the width, 0.1 to
  0.4 mm), on its sides and at an end that reaches under another column.
- `SC_X_JOIN=butt` (same file): a column that ends under another ends at the chord, not pushed past it.
- `SC_X_ROWS=all` (same file, hooked in `auto::sewn`, TRY 1): every part of an automatic area, a glyph's too,
  narrow enough for satin columns or a line, but a dot, sews as rows of a plain tatami fill
  (`x_joins::rows_sewn`): narrower than 1.5 mm (its widest column) with no underlay, no pull compensation and no
  expansion, as M15.30's small rows (`small_rows::sewn`); wider with its area's fill settings.
- `SC_X_ROWS=fans` (TRY 2): only a part whose satin columns would pile or fan sews as rows: 2 columns or more
  (they meet in it), or a column that crowds (`thread.crowded`) or whose rails don't pair within 1.5 to 1
  (`even`). A part of one even, uncrowded column keeps its satin (borders, wide rings, even strokes).

## Status

1. [x] Measure where the thread of the thickest spots comes from (logos and text design sets): below.
2. [x] Pull by width and butt joins measured (satin kept): neither comes near the stop (below).
3. On 2026-12-14 the coordinator redirected both tries to rows, from the lead's runs of main with
   `auto_stitch=fill` and `auto_fill_outline=false` (logos 2.81, text 2.83 against satin's 3.19, 3.00):
   [ ] try 1 `SC_X_ROWS=all`; [ ] try 2 `SC_X_ROWS=fans`. Merged main d016230c (M15.30) first.

## How to run

Notes folder `/home/claude/work/notes/letter-joins-work/` (outside the repository):
- `causes.py BIN LABEL [--set K=V] [--env K=V] [names]`: sews the design pictures of logos and text with the dump,
  replays the engine's thickness measure per element and role, and splits the thread at every spot of 3 fills or
  more by cause. Rows in `out/LABEL/`.

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/letter-joins nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.

## Numbers

### 1. Where the thread of the thickest spots comes from (main 65837cf2, 2026-12-14)

`causes.py` replays the engine's thickness measure on the dumped stitches (it matches the engine's own reading
on 29 of the 30 pictures to 0.01 fills, the 30th 3.27 against 3.24), on 4 grids 0.25 mm apart, and splits the
thread of each window by element and role. "One layer" is the element with the most top thread there, up to
its own one layer (satin 1.25, fill 1.0); the rest is what piles on it. 30 design pictures of logos and text,
15 + 8 drawn, 7 typed (`stitch lettering`).

Thickest spot, medians: engine 3.18, the 4 grids' medians 3.21, the file (`stitch inspect`) 3.14; logos 3.24 /
3.27 / 3.41, drawn text 3.24 / 3.45 / 3.48, typed text 2.69 / 2.70 / 2.63. The file reads 0.2 to 0.3 higher than
the engine on 6 pictures where the engine reads 3.23 to 3.24, just under the cap of 3.25: the cap lowers spots
on the plan's own grid, and the file's grid falls elsewhere.

| cause | at the thickest spot, mean fills | share above one layer | share above one layer, every spot of 3 fills or more |
|---|---:|---:|---:|
| one layer | 1.14 | | |
| other satin columns on it (joins) | 0.64 | 32 % | 30 % |
| a satin column's own stitches crowding (bends, fans) | 0.38 | 19 % | 17 % |
| other fills on it | 0.19 | 10 % | 25 % |
| a fill's own top on itself (its connecting runs across its rows) | 0.36 | 19 % | 14 % |
| runs (edges, outlines) | 0.11 | 6 % | 5 % |
| base layer | 0.09 | 5 % | 5 % |
| travel | 0.01 | 1 % | 0 % |
| locks | 0.18 | 9 % | 4 % |
| a satin column's own underlay | 0.00 | 0 % | 0 % |

The largest cause at the thickest spot, of 120 (30 pictures x 4 grids): satin on satin 53, a fill on itself 27,
a satin column crowding 18, fill on fill 10, locks 6, base 3, runs 3. Underlay is no cause: the cap takes it out
under thick spots already, so no-underlay rules would not lower the thickest spot.

How the joins pile up (`spot.py` drawings): where an arm ends under a stroke that runs on, the arm's column
ends at the junction's chord and is pushed past it by its pull compensation (0.4 mm in a picture), and the
stroke's column lays its own 0.4 mm pull back over the arm: 0.8 mm of double satin at every T, and three columns
where an f's stem, bar and hook meet. At an apex (A, V) both columns run up to the point and lie on each other.

One setting off at a time (`--set`), median thickest, 4 grids (all / logos / text):
main 3.21 / 3.27 / 3.00; `auto_pull_compensation_mm=0` 2.94 / 2.95 / 2.94; `auto_column_reach_mm=0` no picture
changes; `auto_overlap_mm=0` 3.13 / 3.13 / 3.00; `auto_base_layer=false` 3.26 / 3.31 / 3.00. With pull at 0, satin
on satin at the thickest spot falls from 0.64 to 0.29 fills and the spots of 3 fills or more from 859 to 392:
the pull compensation makes about half of the joins' pile. Even at 0 it misses the stop (2.79 logos, 2.60 text).

The 2 satin switches, built and measured (median thickest, 4 grids, all / logos / text): `SC_X_PULL=share`
3.00 / 3.12 / 2.92; `SC_X_JOIN=butt` 3.13 / 3.25 / 3.11; both 3.09 / 3.12 / 3.06; main 3.21 / 3.27 / 3.00.

Already tried, not repeated blindly: M13.92 gave a part's column the line's pull by width on traced badges and
photos (2 buttons above the cap, shared edges 0.960 covered against 0.972), parked for a sew-out; M13.59 (a)
held pull to 20 % of the width and 6 designs rose by up to 0.16. Neither was measured on letters.
