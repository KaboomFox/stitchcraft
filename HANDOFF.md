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
- `SC_X_ROWFIX=one,twice,ends` (with `SC_X_ROWS=all`; steps of the carried-forward try 1):
  - `one`: a shape that sews rows is ONE fill: its rows parts and its wide parts joined (`x_joins::joined`), no
    part reaching under another. No underlay where every part is under 1.5 mm (as the parts' own rows had none).
  - `twice`: a rows fill sews no underlay of its own (`x_joins::rows_settings`). Case and test:
    `x_a_rows_fill_too_narrow_for_an_underlay_sews_none` (in `auto/x_joins.rs`).
  - `ends`: each row 0.2 mm longer at each end (C's pull), `expand_mm` 0, nothing else.
  - `pieces` (A): each connected piece of a rows shape, a letter or a dot, is a fill of its own, ordered with
    the other elements (nearest next, `neighbours::order` rule 6); the pieces of one shape reach under none of
    each other (`neighbours/under.rs`, as fills that guides split).
  - `passes` (B, `generators/tatami/route.rs` `passes`, every tatami fill): rows closer than the shortest stitch
    cut into sections (a branch starts a section of its own) and each section sewn in k passes; sections nearest
    first. `passes1`: only a part of one section.
- `SC_X_SPECKS=keep[:WIDTH[:NEAR]]` (`auto/neighbours/specks.rs`, section 7): a speck that shares no edge with an
  automatic area, which main leaves out (`SC-I0905`), is kept as drawn when it is WIDTH mm wide on average (area
  over length; 0.3) and lies within NEAR mm (1) of a part its own shape keeps. Specks that share an edge merge as
  before. The notes' build `bin/stitch-x14` also took `dump` and printed each such speck's measures.
- `SC_X_MOVES=c` (`assemble.rs`, section 7): a move between groups of one thread sews only when it is no longer
  than 1 mm or every point along it lies within 0.3 mm of a stitch of the group it leaves or reaches; otherwise
  it is a jump. Main sews every move up to the collapse length, 3 mm.
- `SC_X_ROWS=fans` (TRY 2, dropped): only a part whose satin columns would pile or fan sews as rows: 2 columns or more
  (they meet in it), or a column that crowds (`thread.crowded`) or whose rails don't pair within 1.5 to 1
  (`even`). A part of one even, uncrowded column keeps its satin (borders, wide rings, even strokes).

## Status

1. [x] Measure where the thread of the thickest spots comes from (logos and text design sets): below.
2. [x] Pull by width and butt joins measured (satin kept): neither comes near the stop (below).
3. On 2026-12-14 the coordinator redirected both tries to rows, from the lead's runs of main with
   `auto_stitch=fill` and `auto_fill_outline=false` (logos 2.81, text 2.83 against satin's 3.19, 3.00):
   [x] try 1 `SC_X_ROWS=all`; [x] try 2 `SC_X_ROWS=fans`. Merged main d016230c (M15.30) first.
4. Stopped after the 2 tries (the brief's stop): logos meet the stop with either try, text misses it with both
   (2.68 against 2.60 needed).
6. Then A (a word sews letter by letter, `pieces`) and B (C's passes, `passes`): section 6 below. A holds;
   B as built makes letters thicker and is not a small general rule (what it would take is below).
7. Then 2 faults, each behind its own switch on top of rule A: thin letters left out (`SC_X_SPECKS`) and moves
   sewn across bare cloth (`SC_X_MOVES=c`). Section 7 below.
5. The coordinator carried try 1 forward (try 2 dropped) toward parity with C per picture, in 4 steps behind
   `SC_X_ROWFIX` on top of `SC_X_ROWS=all`, one commit each: [x] 1 `one`, [x] 2 `twice`, [x] 3 `ends`,
   [x] 4 locks and the sans corpus rises (no code). Stopped after the 4 steps: parity per picture is not met
   (logos 5 of 15, text 8 of 15). Section 5 below.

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

## 5. Toward parity with C: steps 1 to 4 (2026-12-14, main d016230c)

Wrappers `bin/stitch-s1` (`one`), `stitch-s2` (`one,twice`), `stitch-s3` (`one,twice,ends`); labels lj-s1, lj-s2,
lj-s3; `board.py lj-m2 lj-rows-all lj-s1 lj-s2 lj-s3` (`board-steps.md` in the notes). Medians of the design sets;
parity = thickest within 0.3 of C's and stitches within 5 % of C's, per picture.

| logos (15) | main | try 1 | step 1 | step 2 | step 3 | C |
|---|---:|---:|---:|---:|---:|---:|
| thickest, fills | 3.19 | 2.64 | 2.59 | 2.44 | 2.53 | 2.28 |
| stitches | 1868 | 2550 | 2597 | 2152 | 2261 | 2210 |
| threads to cut | 19 | 7 | 8 | 8 | 8 | 18 |
| jumps left visible | 16 | 4 | 6 | 6 | 6 | 15 |
| needle holes in 1 mm² | 18 | 17 | 17 | 17 | 17 | 16 |
| past the drawn edge, mm | 0.84 | 1.01 | 0.88 | 0.88 | 0.88 | 0.64 |
| bare % | 5.06 | 0.62 | 0.62 | 0.61 | 0.29 | 0.56 |
| small text bare % | 19.80 | 1.04 | 1.21 | 1.30 | 0.68 | 1.55 |
| parity, pictures | | 3 | 4 | 5 | 5 | |

| text (15) | main | try 1 | step 1 | step 2 | step 3 | C |
|---|---:|---:|---:|---:|---:|---:|
| thickest, fills | 3.00 | 2.68 | 2.72 | 1.94 | 2.03 | 2.24 |
| stitches | 1366 | 1662 | 1726 | 1570 | 1638 | 1524 |
| threads to cut | 11 | 8 | 5 | 5 | 5 | 15 |
| jumps left visible | 11 | 8 | 5 | 5 | 5 | 15 |
| needle holes in 1 mm² | 19 | 17 | 17 | 14 | 14 | 14 |
| past the drawn edge, mm | 1.07 | 1.03 | 1.07 | 1.07 | 1.07 | 0.62 |
| bare % | 5.15 | 0.82 | 0.27 | 1.00 | 0.68 | 0.33 |
| small text bare % | 2.93 | 0.57 | 0.43 | 0.67 | 0.69 | 0.19 |
| parity, pictures | | 1 | 2 | 6 | 8 | |

| patches (15) | main | try 1 | step 1 | step 2 | step 3 | C |
|---|---:|---:|---:|---:|---:|---:|
| thickest, fills | 3.70 | 3.29 | 3.23 | 3.23 | 3.28 | 3.67 |
| stitches | 5132 | 5894 | 5818 | 5818 | 5926 | 6641 |
| threads to cut | 18 | 7 | 6 | 6 | 6 | 18 |
| bare % | 0.31 | 0.14 | 0.16 | 0.16 | 0.13 | 0.25 |
| parity, pictures | | 4 | 3 | 3 | 4 | |

No picture fails to sew in any step. Step 1 put ql12 over 3.25 (3.315); steps 2 and 3 put none over 3.25 and none
thicker than main by more than 0.3. Within 0.3 of C, step 3: logos 11, text 14, patches 12 of 15; stitches within
5 %: 7, 8, 5.

**Step 1, one fill per shape.** Fills on other fills at the thickest spot 0.40 to 0.13 fills (causes set, 4 grids);
the most raised sans corpus text (Montserrat 8 mm `sass`) 3.21 to 1.93 (main 1.86). Cost: a word's letters, parts of
one fill, are visited in the fill's own order: visible jumps on dl3 5 to 13, on qt02 6 to 10 (C 22, 23), and the
corpus gains `SC-W0307` (fill in parts that are apart) on 296 texts.

**Step 2, rows sewn twice: not a second pass of rows, an underlay.** The small fill at qt07's thickest spot sewed
the fill's default underlay (rows square to the top rows, 0.75 mm apart) edge to edge, and a run along its edges to
reach it, all tagged top in the plan (main tags every stitch of an element sewn whole as top, on purpose, but for a
lettering column's first group). Smallest case: a lone square fill 1 mm across lays 1.92 times one layer of thread,
1.71 with no underlay (`x-notes/letter-joins/twice/retrace.py`); the test failed before the change and passes with
it. C's recipe (underlay set in 0.4 mm, none under 1.1 mm) was built and measured, and left out: in our generator an
underlay inset that shrinks a part away sews the underlay over all of it (`SC-W0310`), and an underlay layer that
finds no row runs round the part's outline (`SC-I0308`), so letters became slivers each run round, logos 2.78 against
2.51 fills with no underlay at all (causes set). Step 2 sews no underlay on a rows fill. On logos the base layer is
the underlay anyway; text with no base layer sews its rows straight on the fabric, which only a sew-out can judge.

Found on main, for every tatami fill, not fixed here: on a small part the route's walk (Ink/Stitch's Euler circuit,
"the fill first travels from its start to its end") lays travel along a row it then sews, and rows 0.25 mm apart, under
the 0.3 mm shortest stitch, have their turns thinned away: a row can be lost and the next sewn twice. A lone square 2 mm
across with no underlay reads 3.05 fills: its first row sewn, the travel up its side, the rows, the first row again,
and its 7 lock stitches along that row; 1 mm: a row lost, the last row sewn there and back. C sews such rows in 2
passes (every second row out, the rows between back, turns 2 rows long), which keeps every row and ends where it began.
That is a rewrite of how a section's rows are routed. It is the largest cause left with rows: a fill on itself, 57 %
of the thread above one layer at the thickest spots (0.80 fills at the mean).

**Step 3, row ends.** What reaches farthest past the edge with rows is sewn travel between letters, not row ends
(`past.py`, try 1's text: the farthest thread is a stitch 1.6 to 2.8 mm long with both needle points inside letters on 8
of 15 pictures, 0.75 mm at the median; row ends, turns and locks 0.25 to 0.4 mm; qt10 and qt15, typed, read 1.5 to 1.9
on stitches whose own needle points lie outside the drawing, which looks like the typed text not lining up with its
drawing). C cuts between letters (15 to 18 threads to cut against our 5 to 8). Step 3 gives rows C's 0.2 mm at each
end and nothing else: bare cloth falls (logos 0.61 to 0.29, text 1.00 to 0.68 %), thickest rises 0.09 to 0.10, stitches
+5 %, past the edge unchanged.

**Step 4, locks and the sans rises.** No lock is needless: all 264 lock groups of step 1's 30 plans sit beside a jump
or a cut, and automatic locks are already short (`REQ-AUTO-072`). They carry 0.21 fills at the mean thickest spot (15 %
above one layer), most on typed texts (0.4 to 0.5), where a fill's tie-in and tie-off lie on its own first and last
rows. Not a fault. The sans corpus rises of try 1 were a letter's parts as separate fills lying on each other: step 1
brings the worst back (3.21 to 1.93). With step 3: thickest lower on 1,276 of 1,455 texts and higher on 164 (try 1:
263), median change −0.45; over 3.25 serif, sans and mono 0 (main 3 to 16 per row), display 24 (main 108); over 4 1 to 0;
no failure; stitches 0.73 to 0.88 times main's at 4 and 5 mm, 1.34 to 1.45 for sans and mono at 6 to 8 mm; most raised
Pacifico 5 mm `camp` 2.17 to 3.39 and Grand Hotel at 6 and 7 mm (+0.68 to +0.75), both scripts.

**Images design (31 photos, `--style photo` as `run_ql.py` sews them).** All 31 sew the same stitches with step 3 as
with main (same file hash): the photo style sets `auto_stitch=fill` (`REQ-AUTO-222`), so every traced shape is filled
whole and no part reaches the rows code. Medians, main = step 3 | C: thickest 4.06 | 3.93, stitches 24,097 | 27,873,
threads to cut 67 | 247, bare 0.09 | 0.00 %. Without the photo style the switches do change a photo (cat-8).

**Pictures** (realistic, scale 8; main and step 3 above, C below):
`/home/claude/work/notes/letter-joins-work/pics/side-lj-s3-NAME.png` for the same 17 (dl1, dl3, dl4, dl5, ql11, ql14,
qt01, qt02, qt04, qt07, qt08, qt10 to qt14, dp2) and 4 photos (cat-8, temple-8-vt-cutout, k08-town-8-vt-stacked,
dog-on-turf-9). All 21 looked at. Step 3 sews letters as rows edge to edge with no fans, close to C's look, small and
thin lettering covered. Jump threads run back and forth across dl3's arc lettering and qt02's italic line (step 1's one
fill visits a word's letters in its own order). The photos are main's stitches.

## Next

1. The tatami route on small parts, on main for every fill: rows closer than the shortest stitch sewn in 2 passes, as C
   does (every second row out, the rows between back), so no turn is thinned away, no row is lost or sewn twice, and a
   section ends where it began. It is the largest cause left (a fill on itself, 57 %), and the case is in
   `x-notes/letter-joins/twice/retrace.py` (squares 1 to 5 mm).
2. The order of a word's letters inside one rows fill (step 1), which adds jump threads on some pictures.
3. A sew-out of rows with no underlay (step 2) on text with no base layer, before any proof.

## 6. A and B (2026-12-14)

Wrappers `bin/stitch-sA` (`one,pieces,twice,ends`), `bin/stitch-sAB` (+ `passes`); labels lj-sA, lj-sAB;
`board-AB.md`, `board-AB-images.md` in the notes.

| logos (15) | main | step 3 | A | A+B | C |
|---|---:|---:|---:|---:|---:|
| thickest, fills | 3.19 | 2.53 | 2.59 | 3.21 | 2.28 |
| stitches | 1868 | 2261 | 2344 | 2363 | 2210 |
| threads to cut | 19 | 8 | 7 | 7 | 18 |
| jumps left visible | 16 | 6 | 4 | 4 | 15 |
| needle holes in 1 mm² | 18 | 17 | 17 | 17 | 16 |
| past the drawn edge, mm | 0.84 | 0.88 | 1.01 | 1.01 | 0.64 |
| bare % | 5.06 | 0.29 | 0.38 | 0.50 | 0.56 |
| small text bare % | 19.80 | 0.68 | 0.44 | 0.45 | 1.55 |
| parity, pictures | | 5 | 6 | 0 | |

| text (15) | main | step 3 | A | A+B | C |
|---|---:|---:|---:|---:|---:|
| thickest, fills | 3.00 | 2.03 | 2.04 | 2.57 | 2.24 |
| stitches | 1366 | 1638 | 1638 | 1849 | 1524 |
| threads to cut | 11 | 5 | 7 | 7 | 15 |
| jumps left visible | 11 | 5 | 7 | 7 | 15 |
| needle holes in 1 mm² | 19 | 14 | 15 | 16 | 14 |
| past the drawn edge, mm | 1.07 | 1.07 | 0.88 | 0.88 | 0.62 |
| bare % | 5.15 | 0.68 | 0.64 | 0.51 | 0.33 |
| parity, pictures | | 8 | 8 | 4 | |

| patches (15) | main | step 3 | A | A+B | C |
|---|---:|---:|---:|---:|---:|
| thickest, fills | 3.70 | 3.28 | 3.26 | 3.44 | 3.67 |
| stitches | 5132 | 5926 | 5973 | 5985 | 6641 |
| threads to cut | 18 | 6 | 6 | 6 | 18 |
| parity, pictures | | 4 | 4 | 3 | |

**A holds.** Visible jumps at try 1's level (logos 4, text 7 against try 1's 4 and 8); dl3 13 to 5, qt02 10 to 7.
`SC-W0307` on 1 corpus text (step 3: 296). Thickest no worse than step 3 within the spread (logos +0.06, text +0.01);
stitches on logos 3.7 % more than step 3. Corpus as step 3: lower on 1,277, higher on 164, median −0.46, no failure.
First built without the reach rule: pieces then lay on each other (qt08 1.26 fills); with it, as above.

**B as built does not hold.** On the squares it does what C's passes do: no row sewn twice, thread per area 1.85 to
1.33 (1 mm), 1.47 to 1.21 (2 mm), 1.18 to 1.09 (5 mm), against main's walk with turns kept as automatic fills keep
them (`turn_stitches`, on for automatic fills: no row is lost on letters, only on plain fills). On letters a piece
is many sections, and taken nearest first the travel between them lies over rows already sewn (ql08's drawing): A+B
logos 3.21, text 2.57, 4 logos and 5 typed texts thicker than main by more than 0.3; corpus higher on 799 texts,
median +0.05. `passes1` (a part of one section only) changes letters by nothing that matters (2.37 to 2.36).
What it would take: C's section order (`section_order`, design.rs): it tries every order of up to 6 or 7 sections
and weighs each way between them by the rows it crosses, sewn and still to come, preferring a way under rows still
to come or round the edge, with the end point the order must finish near. That is a route planner of its own beside
the walk, a step of its own, measured on the squares and on letters before any proof.

**Stitches across bare cloth** (`crossing.py lj-s3`, 30 logos and text pictures, placement 0). We sew every move up
to the collapse length, 3 mm (`collapse_len_mm`, REQ-ASM-002), across fabric too. C sews a move only up to 1 mm
(`max_jump_no_trim`, 10 of its 0.1 mm units) or where the line stays inside the shape it fills, and cuts the rest.
Ours: 56 moves cross 1 mm of fabric or more (median 1 a picture, longest 1.2 mm at the median); C's: 3, longest
0.6 mm. Jumped, ours would cost threads to cut 7 to 9 at the median (C 17).

**Images design with A+B** (`board-AB-images.md`; A doesn't reach photos, whose style fills every shape whole): main |
A+B | C thickest 4.06 | 4.93 | 3.93, stitches 24,097 | 24,676 | 27,873, bare 0.09 | 0.32 | 0.00 %, threads to cut 67 |
67 | 247. 23 of 31 photos thicker than main by more than 0.3 fills: the passes' sections, taken nearest first, travel
over rows already sewn in a photo's many small parts as in letters.

**Pictures** (realistic, scale 8; main and the try above, C below), all looked at: A, the same 17 design pictures,
`/home/claude/work/notes/letter-joins-work/pics/side-lj-sA-NAME.png`: words sew letter by letter, dl3's and qt02's
criss-cross gone, letters as clean as step 3's. A+B, the 4 photos, `.../pics/side-lj-sAB-NAME.png` (cat-8,
temple-8-vt-cutout, k08-town-8-vt-stacked, dog-on-turf-9): at this scale close to main's; the temple's sky shows its
rows more plainly. The numbers above say thicker.

## Next (after A and B)

1. Proof of the rows rule for letters and a picture's narrow parts: `SC_X_ROWS=all` with `one,pieces,twice,ends`,
   one roadmap step: requirements, cases, docs, and a sew-out of text with no base layer (no underlay of its own).
2. Moves sewn across bare cloth: sew a move only up to 1 mm, or where it stays inside the shape, and jump the rest,
   as C does (threads to cut 7 to 9 at the median, C 17), its own step.
3. The tatami route on small parts, for every fill: C's passes with C's section order (the search over the orders of
   a part's sections, weighing the rows each way crosses), its own step, measured on the squares, letters and photos.

## 7. Thin letters left out, and moves across bare cloth (2026-12-15)

Both on top of rule A (`SC_X_ROWS=all`, `SC_X_ROWFIX=one,pieces,twice,ends`), each its own switch and commit.
Wrappers `bin/stitch-sAk` (`SC_X_SPECKS=keep:0:1000` with `stitch-x13`, which keeps the same 18 pieces as the
defaults, checked with `stitch-x15`: 18 of 18) and `bin/stitch-sAM` (`SC_X_MOVES=c`); labels lj-sAk, lj-sAM;
`board-specks.md`, `board-moves.md`, `perpic-specks.txt`, `perpic-moves.txt` in the notes.

### Thin letters left out (`SC_X_SPECKS`)

**What is left out.** A speck that shares an edge merges into its neighbour; only one that shares no edge with an
automatic area is left out. Every left-out speck found (`specks.py`, `specks_wide.py`, the speck's place printed by
`stitch-x14`) is a letter's piece:

- design sets (76 pictures, the 31 photos with the photo style): 18 on 11 pictures, all logos, text and patches,
  none in a photo. Cropped from the drawings (`specks-crops/sheet.png`): dots of an i (15), thin i stems (dl3's,
  ql10's), and the full stop of dl3's "est.".
- 364 more pictures not in any set (the thin-parts design, the point, corner, ring and narrow pictures, the
  repository's docs and conformance drawings, 57 traced photos with the photo style): 9, all one italic i dot
  in 3 sizes and 3 placements. None in a traced photo: a trace tiles the picture, so its specks share an edge.
- The font corpus: `SC-I0905` is said for none of its 1,455 texts, on main or rule A, so this switch changes none.

So no speck that is not a letter's piece was found to tell apart. **The measure**, from the piece and what lies
beside it: kept when it is at least 0.3 mm wide on average (area over its longest length; most of a thread's
0.4 mm, so a row covers it, and a sliver narrower than that would sew a knot) and lies within 1 mm of a part its
own shape keeps (a dot over its stem, a stop after its letter; a piece standing alone far from its word stays out).
Neither is fitted: the pieces measured 0.32 to 0.82 mm wide and 0.25 to 0.84 mm from their shape. Both are guards
that no picture here tests, so they need a negative case before a proof.

| logos (15) | main | A | A + keep | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.19 | 2.59 | 2.59 | 2.28 |
| stitches | 1868 | 2344 | 2344 | 2210 |
| threads to cut | 19 | 7 | 8 | 18 |
| jumps left visible | 16 | 4 | 5 | 15 |
| bare % | 5.06 | 0.38 | 0.22 | 0.56 |
| small text bare % | 19.80 | 0.44 | 0.42 | 1.55 |
| parity, pictures | | 6 | 5 | |

| text (15) | main | A | A + keep | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.00 | 2.04 | 2.04 | 2.24 |
| threads to cut | 11 | 7 | 7 | 15 |
| bare % | 5.15 | 0.64 | 0.58 | 0.33 |
| small text bare % | 2.93 | 0.69 | 0.38 | 0.19 |

Patches: the medians do not move; qp09's small text bare 0.93 to 0.11 %.

Per picture (`perpic-specks.txt`), the 11 that change: small-text bare drops on every one (ql10 4.93 to 0.77 %,
ql13 3.18 to 0.80, qt01 1.95 to 0.38, qt06 2.44 to 0.41, dl3 1.57 to 0.81); thickest no higher anywhere; 12 to 38
stitches more; most gain one thread to cut and one jump in sight (the dot is a piece of its own, reached by a
move). qt01's past-the-drawn-edge 0.62 to 0.80 mm: the moves to its dots, sewn over cloth (the next fault).
ql14 still has 6.67 % small text bare (C 0.25): its one left-out piece is now kept, so the rest has another
cause, not looked into.

Pictures, all looked at: `pics/side-lj-sA+lj-sAk-NAME.png` (dl3-arc-seal, ql10-multicolour-word,
ql13-badge-outline, ql09-ribbon), close looks `pics/zoom-dl3-arc-seal-lj-sA+lj-sAk.png`,
`pics/zoom-qt01-line-lj-sA+lj-sAk.png`. ql10 reads "fine candles", ql13 "Risliois" with its dots, qt01
"Thinystimo" with both dots as C sews them; dl3's 2 mm text gains its stop and i, too small to read in any of the
four.

### Moves across bare cloth (`SC_X_MOVES=c`)

| logos (15) | main | A | A + moves | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.19 | 2.59 | 2.59 | 2.28 |
| stitches | 1868 | 2344 | 2372 | 2210 |
| threads to cut | 19 | 7 | 11 | 18 |
| jumps left visible | 16 | 4 | 8 | 15 |
| past the drawn edge, mm | 0.84 | 1.01 | 0.62 | 0.64 |
| parity, pictures | | 6 | 4 | |

| text (15) | main | A | A + moves | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.00 | 2.04 | 2.04 | 2.24 |
| stitches | 1366 | 1638 | 1646 | 1524 |
| threads to cut | 11 | 7 | 10 | 15 |
| jumps left visible | 11 | 7 | 8 | 15 |
| past the drawn edge, mm | 1.07 | 0.88 | 0.62 | 0.62 |
| parity, pictures | | 8 | 7 | |

| patches (15) | main | A | A + moves | C |
|---|---:|---:|---:|---:|
| thickest, fills | 3.70 | 3.26 | 3.28 | 3.67 |
| threads to cut | 18 | 6 | 12 | 18 |
| jumps left visible | 16 | 3 | 7 | 12 |
| past the drawn edge, mm | 0.67 | 0.62 | 0.62 | 0.53 |

All 45 design pictures change (`perpic-moves.txt`). Past the drawn edge comes within 0.05 mm of C's, or below it,
on 32 of them: most of what we sewed past the edge was these moves. The cost is C's kind: threads to cut and jumps in sight up
(ql12 4 to 17 moves, C 27; dl5 4 to 12, C 30), about 30 stitches a picture more (likely the locks of each new jump; not
checked), fewer moves than C on 40 pictures (as many or more on dl4, qt04, qt15, dp5, qp10). Thickest: no picture newly
over 3.25; dl6 3.00 to 3.21, qt04 1.83 to 2.02, dl1 2.31 to 2.42, the others within 0.06.

Corpus (`corpus-sAM.json`, against rule A's `corpus-sA.json`): 692 of 1,455 texts change, none fails; moves
median 10 to 11 (more on 665 texts, fewer on none); thickest higher on 169 (7 by more than 0.3, at most 0.32),
lower on 21, median 0; newly over 3.25: 2 (a blackletter at 8 mm 3.20 to 3.39, a script at 4 mm 3.15 to 3.28).

**It reaches the photo style** (assembly sews every design; rule A does not, so main | moves | C;
`board-moves-images.md`, `perpic-moves-images.txt`): 30 of 31 photos change. Thickest median 4.06 | 4.13 | 3.93
(5 photos higher, most 0.12, k09-sails; none by 0.3); stitches 24,097 | 24,277 | 27,873; threads to cut 67 | 79 |
247 (k08-town cutout 48 more); jumps in sight 58 | 69 | 128; past the drawn edge and bare cloth unchanged.
Pictures `pics/side-lj-sAM-k08-town-8-vt-cutout.png`, `pics/side-lj-sAM-k09-sails-8-vt-stacked.png`, looked at:
at this scale no different from main.

Pictures, all looked at: `pics/side-lj-sA+lj-sAM-NAME.png` (ql12-seal, dl5-framed-stack, qt02-two,
dp3-rect-bigword, qt09-typed), close look `pics/zoom-qt02-two-lj-sA+lj-sAM.png`. At this scale a jump the machine
leaves and a sewn move both draw as a line, so the pictures show little; dp3's base line under TOLLIMAR loses its
sewn links, dl5's "and daughters" its line under the word. The numbers above carry it.

### Next (after section 7)

1. The speck rule: in the proof of rule A, or before it, a negative case for the two guards (a sliver beside a
   satin stroke, a lone 0.2 mm spot far from any word): no picture we have holds one.
2. Moves: where the new jumps raise small letters (dl6, qt04, the 2 corpus texts), see whether it is their tie-in
   and tie-off stitches (not yet checked) and how C locks there, before a proof.

## 8. The move rule's locks, and what it buys on photos (2026-12-15)

Switches added (`f5a0e804`): `SC_X_MOVES=c-under` (C's rule, and a move that stitching sewn later covers all
along stays sewn) and `SC_X_LOCK=c` (a jump the rule made is tied off and in as C ties a thread; other locks
as before). Measuring build `bin/stitch-x17` (its print, `x-notes/letter-joins/moves-dump-block.rs.txt`, is
kept out of the engine). `causes.py` now also counts stitches by role and runs of lock stitches.

### 1. The locks

**Counted** (`causes.py`, one sewing of each design picture, labels q1-A, q1-AM, q1-AMc): every stitch the rule
adds is a lock stitch. Over the 45 design pictures: 199 new jumps, 1,383 more lock stitches, no other stitch
more or fewer (ql09 3 fewer); 7 lock stitches and 2.08 mm of thread a jump, its tie-off and tie-in. Where a
picture's thickest spot rises, the rise is lock thread: dl6's thickest spot holds 0.78 fills of locks with A,
1.02 with the rule; dl1 0 to 0.11, qt04 0 to 0.14, qp11 0.16 to 0.20.

**How C ties** (read in its `formats/mod.rs`, written from it here in our words): one lock style, by default
back and forth along the line of sewing, 0.4 mm, 4 stitches (out and back, twice). It ties in at the start
of every run of stitches, after any jump, and ties off before every trim and colour change. A jump it leaves
uncut (a short one) is tied off before it as before a cut, and the run after it ties in as usual: so an uncut
jump gets both locks, as ours does. Ours by default (`half_stitch`) is the same shape, forth and back twice,
but each stitch is half the first stitch, 0.2 to 1 mm: on these letters 0.30 mm on average. So C's lock is
the longer one.

| design (median) | A | A + moves | A + moves + C's lock | C |
|---|---:|---:|---:|---:|
| logos stitches | 2344 | 2372 | 2372 | 2210 |
| logos needle holes in 1 mm² | 17 | 17 | 17 | 16 |
| logos thickest, fills | 2.59 | 2.59 | 2.59 | 2.28 |
| text stitches | 1638 | 1646 | 1646 | 1524 |
| text needle holes in 1 mm² | 15 | 15 | 15 | 14 |
| text thickest, fills | 2.04 | 2.04 | 2.09 | 2.24 |
| patches stitches | 5973 | 6005 | 6005 | 6641 |
| patches needle holes in 1 mm² | 15 | 15 | 15 | 18 |
| patches thickest, fills | 3.26 | 3.28 | 3.33 | 3.67 |
| newly over 3.25 (against A) | | none | dl6 3.30 | |

(`board-locks.md`.) dl6, one sewing: 2.79 | 2.92 | 2.91, lock thread there 0.78 | 1.02 | 0.94 fills.

| corpus (1,455 texts, `corpus_holes.py`, `corpus_cmp.py`) | A | A + moves | A + moves + C's lock |
|---|---:|---:|---:|
| stitches, median | 1060 | 1066 | 1066 |
| needle holes in 1 mm², median (mean) | 16 (16.45) | 16 (16.68) | 16 (16.67) |
| thickest, median | 2.09 | 2.11 | 2.13 |
| over 3.25 | 21 | 23 | 22 |
| newly over 3.25 against A | | 2 | 1 |
| thicker than A | | 169 (7 by > 0.3) | 283 (28 by > 0.3) |

Needle holes rise on 167 texts with the rule, on none fewer; C's lock changes them on 11 (fewer). C's lock is
thicker than ours on 268 texts and lower on 7: it is our lock's shape at a fixed 0.4 mm, more thread than our
0.30 mm. It does not help.

### 2. What the rule buys on photos

**Sorted** (`moves_dump.py` with `bin/stitch-x18`, one sewing of each of the 31 design photos, photo style;
`moves-images2.json`). Of 1,148 moves the rule would jump, the router (REQ-AUTO-053, which looks at the shapes
sewn later) sews 590 straight on anyway, so they don't change. The other 558 become jumps:

| new jumps on photos | count | median length, mm | total, mm |
|---|---:|---:|---:|
| (a) over bare cloth | 0 | | 0 |
| (b) on top of stitching sewn before, so the thread shows | 546 | 1.99 | 1,070 |
| (c) under stitching sewn later all along, so nothing shows | 12 | 2.28 | 27 |

(b)'s moves lie three quarters of their length on stitching already sewn (median), a quarter under what
sews later. On the design sets it is the other way: logos 68 of 77 new jumps over bare cloth (a), 9 (b); text
53 of 55 (a); patches 17 (a) and 52 (b), on the ground; (c) none. A first sort printed before the router
(`moves-images.json`) counted 448 (c); those are mostly among the 590 the router sews anyway.

So (c) is not most of them: 12 of 558. The variant that sews (c) (`SC_X_MOVES=c-under`, label lj-Mu) is
measured all the same and changes next to nothing:

| photos (31, median) | main | rule | rule, (c) sewn | C |
|---|---:|---:|---:|---:|
| thickest, fills | 4.06 | 4.13 | 4.13 | 3.93 |
| threads to cut | 67 | 79 | 79 | 247 |
| jumps left visible | 58 | 69 | 69 | 128 |
| stitches | 24,097 | 24,277 | 24,275 | 27,873 |
| moves (all photos, over main) | | +469 | +459 | |
| sewn moves that show ((a) or (b)) | 546 (1,070 mm) | 0 | 0 | |

(`board-moves-under-images.md`.) What the rule buys on photos is those 546 lines of one colour laid over
another colour's stitching, about 2 mm each, 18 a photo. Thickest per photo: rule 5 higher (most 0.12), 2
lower; the variant 5 higher, 1 lower.

**Is the photo rise the locks?** Mostly not. Split at the thickest spot (`causes.py`, labels q2-main and q2-M,
one sewing): median of the 4-grid readings 4.22 to 4.23; 4 photos higher, 5 lower. Of the 4 that rise, only
cat-8-stacked has more lock thread there (0 to 0.14 fills). In the others the thickest spot moves to another
place in one of the 4 grids, with travel or base-layer thread there (k06 4.11 to 4.31 in grid 1, cat-8 4.16
to 4.39 in grid 2 with 0.86 fills of travel). 1,941 lock stitches more over the 31 photos, at 469 new lock
runs. The +0.07 at the median is within what moving a thickest spot between grids gives. C's lock would add
thread (part 1), so it is not shown here.

### Recommendation (section 8)

The proof should build the move rule with our own lock (half stitch), not C's: every stitch it adds is a lock,
and C's 0.4 mm lock is more thread than ours at every one of them (corpus thicker on 268 texts, dl6 over 3.25).
It needs no under-later case: the router already sews those. On photos it buys only the 546 on-top lines, at
469 new jumps and 12 threads to cut at the median, so the proof should measure that trade on fabric before
choosing it for the photo style; on logos, text and patches it is a clear gain (past-the-edge at C's level).
