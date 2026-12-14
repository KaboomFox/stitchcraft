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
- Under `SC_X_ROWS`, a shape that sews a part as rows sews all its fills with no outline run, so that it is rows
  edge to edge (`auto::sewn` sets `auto_fill_outline` false on them; `x_joins::unoutlined` and
  `neighbours/outline.rs` read it). Measured first without this: the wide parts' outlines kept try 1 at 2.89
  (4 grids) against 2.76.
- `SC_X_ROWS=fans` (TRY 2): only a part whose satin columns would pile or fan sews as rows: 2 columns or more
  (they meet in it), or a column that crowds (`thread.crowded`) or whose rails don't pair within 1.5 to 1
  (`even`). A part of one even, uncrowded column keeps its satin (borders, wide rings, even strokes).

## Status

1. [x] Measure where the thread of the thickest spots comes from (logos and text design sets): below.
2. [x] Pull by width and butt joins measured (satin kept): neither comes near the stop (below).
3. On 2026-12-14 the coordinator redirected both tries to rows, from the lead's runs of main with
   `auto_stitch=fill` and `auto_fill_outline=false` (logos 2.81, text 2.83 against satin's 3.19, 3.00):
   [x] try 1 `SC_X_ROWS=all`; [x] try 2 `SC_X_ROWS=fans`. Merged main d016230c (M15.30) first.
4. STOPPED after the 2 tries (the brief's stop): logos meet the stop with either try, text misses it with both
   (2.68 against 2.60 needed). Not done: images design (the tries touch only narrow parts' columns and lines of
   areas; images were not run), a sew-out.

## How to run

Notes folder `/home/claude/work/notes/letter-joins-work/` (outside the repository):
- `causes.py BIN LABEL [--set K=V] [--env K=V] [names]`: sews the design pictures of logos and text with the dump,
  replays the engine's thickness measure per element and role, and splits the thread at every spot of 3 fills or
  more by cause. Rows in `out/LABEL/`.

- `causes_table.py LABEL`: the cause table. `spot.py BIN NAME OUT.png [R] [--env K=V]`: the stitches round a
  picture's thickest spot, by element.
- Scoring beside C: wrappers `bin/stitch-rows-all`, `bin/stitch-rows-fans` (the branch binary with the switch),
  then `quality-loop-work/run_ql.py KIND design --bin WRAPPER --label lj-rows-all` (labels lj-m2 main,
  lj-rows-all, lj-rows-fans); `board.py lj-m2 lj-rows-all lj-rows-fans` for the table.
- Corpus: `LJ_BIN=BIN lj_corpus.py LABEL [SC_X_ROWS=all]` (labels m2, rows-all, rows-fans), then
  `corpus_summary.py rows-all rows-fans`. `pics.py lj-rows-all,lj-rows-fans NAME...` for the pictures.
- Copies of these scripts are in `x-notes/letter-joins/` in this branch.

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

### 2. The 2 tries, main d016230c | try 1 `all` | try 2 `fans` | C (design sets, medians, 2026-12-14)

Thickest is the scoring's median of 4 placements read from the file (`stitch inspect`).

| logos (15) | main | all | fans | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.19 | 2.64 | 2.57 | 2.28 |
| stitches | 1868 | 2550 | 1962 | 2210 |
| threads to cut | 19 | 7 | 15 | 18 |
| needle holes in 1 mm² | 18 | 17 | 16 | 16 |
| past the drawn edge, mm | 0.84 | 1.01 | 0.88 | 0.64 |
| bare % | 5.06 | 0.62 | 4.97 | 0.56 |
| small text bare % | 19.80 | 1.04 | 23.46 | 1.55 |
| jumps left visible | 16 | 4 | 13 | 15 |

| text (15) | main | all | fans | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.00 | 2.68 | 2.68 | 2.24 |
| stitches | 1366 | 1662 | 1635 | 1524 |
| threads to cut | 11 | 8 | 9 | 15 |
| needle holes in 1 mm² | 19 | 17 | 18 | 14 |
| past the drawn edge, mm | 1.07 | 1.03 | 1.00 | 0.62 |
| bare % | 5.15 | 0.82 | 1.70 | 0.33 |
| small text bare % | 2.93 | 0.57 | 2.92 | 0.19 |

| patches (15) | main | all | fans | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.70 | 3.29 | 3.44 | 3.67 |
| stitches | 5132 | 5894 | 5235 | 6641 |
| threads to cut | 18 | 7 | 14 | 18 |
| needle holes in 1 mm² | 17 | 17 | 17 | 18 |
| past the drawn edge, mm | 0.67 | 0.62 | 0.64 | 0.53 |
| bare % | 0.31 | 0.14 | 0.31 | 0.25 |

No picture fails to sew. Try 1: qt12 (script, typed) 2.79 to 3.12, qt08 newly over 3.25 (3.265); none else
thicker than main by more than 0.3. Try 2: none. Within 0.3 of C: logos 8 / 9 of 15, text 4 / 4, patches 13 / 11.

Stop check: logos pass with both (all 0.55 under main; fans 0.62 under main and 0.29 over C). Text misses with
both: 0.32 under main, 0.44 over C (the stop needs 0.40 under or 0.30 over). Try 2 also fails "bare cloth no
worse": logos' small text 19.8 to 23.5 % bare, since it leaves thin letters as runs.

Causes left with rows (`causes.py`, 30 pictures, 4 grids; satin on satin 0 to 4 %, crowding 3 to 5 %): a fill's
own top on itself 51 to 52 % (at qt07, a small section's rows sewn over again on the same lines), fills on fills
15 to 23 % (a letter's parts as separate fills, each reaching under the next by the 1 mm overlap), locks 12 to
14 %, base 5 to 6 %, runs 5 %.

### 3. The font corpus, main d016230c beside each try (1,455 texts, capitals 4 to 8 mm)

`corpus-summary.md` in the notes has the rows by group and height. Both: no text fails that main sews; over 4
fills 1 to 0; over 3.25 far fewer (serif 8 mm 16 to 2, display 7 mm 28 to 12 / 13; sans 5 to 7 mm +1 or +2).
Thickest lower on 1,184 (all) / 1,219 (fans) texts, higher on 263 / 226 (a third of sans at 6 to 8 mm), median
change −0.51 / −0.52, most raised Montserrat 8 mm `sass` 1.86 to 3.21. Stitches 0.67 to 0.74 times main's at 4
and 5 mm (main sews rows there already, M15.30, but with an outline), 1.14 to 1.41 times at 7 and 8 mm. Jump
threads: fewer on most texts at 4 and 5 mm and in serif and display, more on most sans and mono at 6 to 8 mm.
Diagnostics: `SC-I0909` gained on 411 texts, `SC-W1134` on 153, `SC-I0904` on 162 to 226; `SC-I0504`,
`SC-W0208`, `SC-W0401`, `SC-W1131`, `SC-W1135` lost on hundreds.

### 4. Pictures (realistic, scale 8; main and try 1 above, try 2 and C below)

`/home/claude/work/notes/letter-joins-work/pics/side-lj-rows-all+lj-rows-fans-NAME.png` for dl1, dl3, dl4, dl5,
ql11, ql14 (logos), qt01, qt02, qt04, qt07, qt08, qt10, qt11, qt12, qt13, qt14 (text: serif, sans, condensed,
italic, script, typed) and dp2 (a patch). All 17 looked at. Both tries take the fans out of main's rings and
arches (o, a, m, the diamond, the triangle) and read like C. Try 1 also fills the thin and small lettering that
main and try 2 sew as runs (small batch soapworks, HALDERRY MILL, and daughters, honey wool, the italic HARBOUR
HAND SOAP). Strokes drawn as lines (seal rings, rules) keep satin in both. Try 2 turns dp2's shield border to rows
(uneven at its corners, where main fans), as try 1 does.

### Next (measured, not tried)

With rows, the thread left is the fills': merge a shape's rows parts into one fill, so its parts don't reach
under each other by the overlap (15 to 23 %), and find why a small section's rows are sewn twice on the same
lines (51 %). Both are general to fills, so images design has to be scored with them.
