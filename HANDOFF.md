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
- Pictures: `stitch preview FILE.pes --style realistic --scale 30` (20 for the (d) sheets), stacked with a small
  PIL script; the jump threads show as straight lines in these previews.

## Findings

**(a) Why a small letter's run is faceted.** Not the centre lines: they are dense (points 0.1 to 0.25 mm
apart). A glyph's run takes the running stitch's default tolerance, 0.2 mm (the generator keeps 0.18 mm of it),
and 2.5 mm stitches, so on a curve of radius r a stitch may be 2*sqrt(2*r*0.18) long: about 1.5 mm round a C at
capitals 5 mm (measured: 9 stitches of 1.47 to 1.51 mm), each needle point turning 35 to 40 degrees. The
generator already puts points where the curve needs them; its tolerance is too loose for letters this small.
Tried: tolerance 0.1 mm (the value automatic outlines round a fill already take, `OUTLINE_TOLERANCE`) and
0.05 mm. 0.1 cuts the run stitches straying more than 0.1 mm from their line from 35-53 % to 5-14 % for 12-18 %
more stitches; 0.05 looks the same at twice life size and costs 31-44 % more stitches. Kept: 0.1.

**(b) Weight.** Base already mixes weights inside one text: a run is tripled (bean) from 0.5 mm wide, so at
Liberation Serif 5 mm some strokes sew once and others three times (thickest 2.11 against 1.13 for one pass),
and at 6 mm all are tripled. On top of (a)+(c): one pass 1.1-1.9 fills thickest, bean 2.3-2.7 for about twice
the stitches, two passes (there and back) 1.7-1.9 for about 1.3 times, and two passes changes the route:
some letters lose wrong joins, others gain them (Playfair 5 mm: 3 joins off the lines to 14). The realistic
preview draws a thread the same however often it is sewn, so weight shows in the numbers, not the pictures: a
sew-out decides. Nothing kept.

**(c) The wrong letters (Poppins 4 mm: E, a, l, k; also m, r, d and Playfair's C, B, o).** Not the centre
lines and not the run along them. The cause is the joins: a glyph's run is several pieces (one per centre
line), and the needle goes from the end of one to the start of the next, and from glyph to glyph, with a
straight stitch whenever the gap is no longer than the collapse length (3 mm). Under satin those joins hide;
in a run they are strokes the letter does not have: the E's lower arms joined into a box (reads as a Cyrillic
be), the l's top to the k's (reads as a pi), a diagonal across the m. Case: `SHOWX=1` on the probe lists them
(Poppins 4 mm: glyph 2, the m, 13.53,-0.30 to 11.31,-2.29, 3.0 mm straight, 1.12 mm off every line; glyph 4,
the E, 21.99,-0.22 to 21.84,-2.02, 0.88 mm off). General fix tried: a glyph's run jumps any move longer than
0.5 mm (`min_jump_stitch_length_mm`), so the glyph has jumps and the existing routing inside a glyph (M15.8)
routes its pieces along its lines. Joins off the lines fall from 8-23 to 2-10 per sample text, farthest stray
from 0.76-1.23 mm to 0.19-0.36, sewn joins between glyphs from 4-14 to 0-1; jumps rise by 3 to
12 a sample (serif 4 mm 16 to 25), and those jump threads now show between letters (Poppins 4 mm "lk": a jump
from the l's top to the k reads as an N where trimming is off). Kept, with that cost.

**(d) Where to change from satin to runs.** Pictures only, the rule unchanged: `d-<face>.png`, each size 4 to
8 mm sewn as satin (every text as columns) above runs ((a)+(c)). Satin at 4-5 mm is crowded in every face
(thickest 2.4-3.7 fills, letters run together); runs read at every size but are thin beside satin and carry 23-30
jumps a sample against 8-24. Odd: Noto Sans Condensed's "fj" sews as "rj" as runs at every size (the f's top
lost); not looked into.

## Table (a) to (c): the sample text ("Camp Elk fjord" / "Lakeside 1984" / "café"), 4 placements

Columns: stitches; jump threads / their travel; thickest spot median (max) of 4 placements, fills; longest
stitch; share of run stitches (0.5 mm or longer) straying over 0.1 mm from the one centre line they follow;
farthest any run stitch strays from the glyph's centre lines; run stitches joining 2 lines off both (over
0.1 mm); stitches sewn straight from one glyph to another (0.5 mm or longer).

| text | way | stitches | jumps / travel mm | thickest median (max) | longest stitch | run stitches off their line >0.1 mm | farthest a run strays mm | joins off the lines (count) | sewn joins between glyphs (count, longest mm) |
|---|---|---|---|---|---|---|---|---|---|
| serif-4 | base | 479 | 16 / 126.5 | 1.32 (1.34) | 2.97 | 35.2% | 0.945 | 17 | 10, 2.97 |
| serif-4 | (a) tol 0.1 | 541 | 16 / 126.5 | 1.30 (1.36) | 2.97 | 5.3% | 0.945 | 17 | 10, 2.97 |
| serif-4 | (c) jump 0.5 | 564 | 25 / 136.6 | 1.32 (1.34) | 2.40 | 33.2% | 0.343 | 12 | 1, 0.53 |
| serif-4 | (a)+(c) | 626 | 25 / 136.6 | 1.32 (1.34) | 2.40 | 3.9% | 0.281 | 10 | 1, 0.53 |
| serif-4 | (a)+(c) one pass | 626 | 25 / 136.6 | 1.32 (1.34) | 2.40 | 3.9% | 0.281 | 10 | 1, 0.53 |
| serif-4 | (a)+(c) bean | 1234 | 25 / 136.6 | 2.33 (2.39) | 2.40 | 3.4% | 0.281 | 10 | 1, 0.53 |
| serif-4 | (a)+(c) two passes | 820 | 25 / 137.5 | 1.69 (1.78) | 2.40 | 2.0% | 0.281 | 5 | 1, 0.53 |
| serif-5 | base | 614 | 20 / 171.4 | 2.11 (2.17) | 2.80 | 35.3% | 1.177 | 20 | 7, 2.54 |
| serif-5 | (a) tol 0.1 | 717 | 20 / 171.4 | 2.13 (2.20) | 2.80 | 7.9% | 1.177 | 14 | 7, 2.54 |
| serif-5 | (c) jump 0.5 | 696 | 28 / 167.8 | 2.11 (2.17) | 2.39 | 32.4% | 0.270 | 17 | 0, 0.00 |
| serif-5 | (a)+(c) | 794 | 28 / 167.8 | 2.13 (2.20) | 2.37 | 6.8% | 0.231 | 6 | 0, 0.00 |
| serif-5 | (a)+(c) one pass | 712 | 28 / 167.8 | 1.13 (1.17) | 2.37 | 6.3% | 0.231 | 6 | 0, 0.00 |
| serif-5 | (a)+(c) bean | 1412 | 28 / 167.8 | 2.41 (2.42) | 2.37 | 5.4% | 0.231 | 6 | 0, 0.00 |
| serif-5 | (a)+(c) two passes | 927 | 28 / 173.4 | 1.86 (1.89) | 2.48 | 5.7% | 0.231 | 8 | 0, 0.00 |
| serif-6 | base | 1246 | 22 / 213.0 | 2.41 (2.44) | 2.99 | 36.4% | 0.764 | 22 | 5, 2.62 |
| serif-6 | (a) tol 0.1 | 1466 | 22 / 213.0 | 2.29 (2.46) | 2.99 | 6.8% | 0.764 | 13 | 5, 2.62 |
| serif-6 | (c) jump 0.5 | 1339 | 30 / 217.0 | 2.80 (2.82) | 2.42 | 38.5% | 0.314 | 12 | 0, 0.00 |
| serif-6 | (a)+(c) | 1582 | 30 / 217.0 | 2.66 (2.66) | 2.42 | 8.1% | 0.251 | 3 | 0, 0.00 |
| serif-6 | (a)+(c) one pass | 806 | 30 / 217.0 | 1.66 (1.67) | 2.42 | 10.5% | 0.251 | 3 | 0, 0.00 |
| serif-6 | (a)+(c) bean | 1588 | 30 / 217.0 | 2.66 (2.66) | 2.42 | 8.1% | 0.251 | 3 | 0, 0.00 |
| serif-6 | (a)+(c) two passes | 1012 | 30 / 213.5 | 1.82 (1.87) | 2.42 | 8.8% | 0.332 | 6 | 0, 0.00 |
| sans-4 | base | 469 | 23 / 169.2 | 1.41 (1.45) | 2.97 | 52.8% | 1.118 | 8 | 4, 2.27 |
| sans-4 | (a) tol 0.1 | 530 | 23 / 169.2 | 1.46 (1.55) | 2.97 | 11.8% | 1.118 | 8 | 4, 2.27 |
| sans-4 | (c) jump 0.5 | 535 | 28 / 167.3 | 1.87 (1.94) | 2.41 | 44.9% | 0.250 | 8 | 0, 0.00 |
| sans-4 | (a)+(c) | 604 | 28 / 167.3 | 1.87 (1.94) | 2.41 | 9.8% | 0.186 | 3 | 0, 0.00 |
| sans-4 | (a)+(c) one pass | 582 | 28 / 167.3 | 1.87 (1.94) | 2.41 | 10.5% | 0.186 | 3 | 0, 0.00 |
| sans-4 | (a)+(c) bean | 1124 | 28 / 167.3 | 2.52 (2.57) | 2.41 | 9.1% | 0.186 | 3 | 0, 0.00 |
| sans-4 | (a)+(c) two passes | 800 | 28 / 166.5 | 1.87 (1.93) | 2.41 | 10.2% | 0.186 | 2 | 0, 0.00 |
| playfair-4 | base | 445 | 11 / 103.8 | 1.29 (1.30) | 2.96 | 41.6% | 0.819 | 19 | 14, 2.96 |
| playfair-4 | (a) tol 0.1 | 513 | 11 / 103.8 | 1.29 (1.30) | 2.96 | 10.2% | 0.819 | 16 | 14, 2.96 |
| playfair-4 | (c) jump 0.5 | 567 | 23 / 124.2 | 1.81 (1.88) | 2.63 | 35.6% | 0.387 | 9 | 1, 0.56 |
| playfair-4 | (a)+(c) | 637 | 23 / 124.2 | 1.60 (1.62) | 2.63 | 7.2% | 0.359 | 2 | 1, 0.56 |
| playfair-4 | (a)+(c) one pass | 637 | 23 / 124.2 | 1.60 (1.62) | 2.63 | 7.2% | 0.359 | 2 | 1, 0.56 |
| playfair-4 | (a)+(c) bean | 1295 | 23 / 124.2 | 2.57 (2.64) | 2.63 | 7.3% | 0.359 | 2 | 1, 0.56 |
| playfair-4 | (a)+(c) two passes | 817 | 23 / 133.2 | 1.85 (1.97) | 2.63 | 8.1% | 0.359 | 5 | 1, 0.56 |
| playfair-5 | base | 625 | 21 / 170.8 | 1.80 (1.92) | 2.71 | 41.3% | 1.029 | 23 | 5, 1.63 |
| playfair-5 | (a) tol 0.1 | 701 | 21 / 170.8 | 1.80 (1.92) | 2.71 | 12.8% | 1.029 | 15 | 5, 1.63 |
| playfair-5 | (c) jump 0.5 | 710 | 24 / 162.3 | 1.87 (1.92) | 2.39 | 43.3% | 0.227 | 7 | 0, 0.00 |
| playfair-5 | (a)+(c) | 790 | 24 / 162.3 | 1.81 (1.92) | 2.28 | 17.2% | 0.228 | 3 | 0, 0.00 |
| playfair-5 | (a)+(c) one pass | 762 | 24 / 162.3 | 1.75 (1.79) | 2.28 | 18.0% | 0.228 | 3 | 0, 0.00 |
| playfair-5 | (a)+(c) bean | 1530 | 24 / 162.3 | 2.70 (2.79) | 2.28 | 14.9% | 0.228 | 3 | 0, 0.00 |
| playfair-5 | (a)+(c) two passes | 1002 | 27 / 178.2 | 1.81 (1.88) | 2.44 | 16.2% | 0.239 | 14 | 0, 0.00 |
| playfair-6 | base | 1043 | 22 / 205.1 | 2.19 (2.23) | 2.84 | 44.0% | 1.232 | 23 | 4, 1.95 |
| playfair-6 | (a) tol 0.1 | 1225 | 22 / 205.1 | 2.16 (2.20) | 2.84 | 13.9% | 1.232 | 19 | 4, 1.95 |
| playfair-6 | (c) jump 0.5 | 1126 | 27 / 199.5 | 2.37 (2.44) | 2.32 | 46.9% | 0.268 | 5 | 1, 0.58 |
| playfair-6 | (a)+(c) | 1349 | 28 / 200.1 | 2.18 (2.20) | 2.32 | 13.6% | 0.273 | 5 | 0, 0.00 |
| playfair-6 | (a)+(c) one pass | 883 | 28 / 200.1 | 1.61 (1.71) | 2.32 | 12.3% | 0.273 | 5 | 0, 0.00 |
| playfair-6 | (a)+(c) bean | 1785 | 28 / 200.1 | 2.56 (2.68) | 2.32 | 12.3% | 0.273 | 7 | 0, 0.00 |
| playfair-6 | (a)+(c) two passes | 1075 | 28 / 204.5 | 1.75 (1.83) | 2.37 | 12.4% | 0.273 | 10 | 0, 0.00 |

## Table (d): every size both ways (switch `SC_X_COLUMNS_FROM` 0 or 100)

| text | satin: stitches / jumps / travel / thickest median (max) | runs (a)+(c): same | base sews |
|---|---|---|---|
| serif 4 mm | 1256 / 13 / 118.0 / 3.62 (3.68) | 626 / 25 / 136.6 / 1.32 (1.34) |runs |
| serif 5 mm | 1599 / 16 / 159.1 / 2.41 (2.45) | 794 / 28 / 167.8 / 2.13 (2.20) |runs |
| serif 6 mm | 2035 / 17 / 185.9 / 3.14 (3.20) | 1582 / 30 / 217.0 / 2.66 (2.66) |runs |
| serif 7 mm | 2372 / 16 / 201.8 / 3.10 (3.22) | 1726 / 30 / 253.0 / 2.31 (2.40) |satin |
| serif 8 mm | 2687 / 21 / 246.2 / 3.23 (3.36) | 1891 / 30 / 289.4 / 2.24 (2.33) |satin |
| sans 4 mm | 1363 / 11 / 118.6 / 3.13 (3.25) | 604 / 28 / 167.3 / 1.87 (1.94) |runs |
| sans 5 mm | 1566 / 18 / 181.1 / 2.55 (2.58) | 1241 / 28 / 208.2 / 2.51 (2.56) |satin |
| sans 6 mm | 1868 / 20 / 229.6 / 2.75 (2.83) | 1431 / 29 / 254.1 / 2.44 (2.58) |satin |
| sans 7 mm | 2117 / 22 / 274.1 / 2.82 (3.01) | 1602 / 29 / 299.0 / 2.48 (2.61) |satin |
| sans 8 mm | 2427 / 23 / 310.4 / 2.76 (2.83) | 1746 / 30 / 350.3 / 2.62 (2.62) |satin |
| playfair 4 mm | 1269 / 17 / 134.3 / 3.65 (3.74) | 637 / 23 / 124.2 / 1.60 (1.62) |runs |
| playfair 5 mm | 1559 / 14 / 147.1 / 3.48 (3.53) | 790 / 24 / 162.3 / 1.81 (1.92) |runs |
| playfair 6 mm | 1760 / 16 / 176.6 / 3.79 (3.93) | 1349 / 28 / 200.1 / 2.18 (2.20) |runs |
| playfair 7 mm | 2104 / 18 / 214.5 / 3.84 (4.01) | 1981 / 28 / 245.3 / 2.36 (2.47) |satin |
| playfair 8 mm | 2468 / 21 / 250.2 / 4.02 (4.12) | 2303 / 28 / 277.4 / 2.49 (2.51) |satin |
| condensed 4 mm | 1323 / 8 / 86.5 / 3.03 (3.13) | 1012 / 28 / 139.1 / 2.50 (2.55) |satin |
| condensed 5 mm | 1549 / 16 / 140.0 / 2.93 (3.00) | 1195 / 30 / 182.4 / 2.30 (2.42) |satin |
| condensed 6 mm | 1907 / 20 / 180.4 / 3.01 (3.05) | 1332 / 30 / 218.8 / 2.27 (2.30) |satin |
| condensed 7 mm | 2174 / 24 / 226.9 / 3.08 (3.49) | 1444 / 30 / 255.2 / 2.43 (2.48) |satin |
| condensed 8 mm | 2324 / 23 / 258.5 / 2.88 (2.97) | 1593 / 30 / 292.4 / 2.49 (2.56) |satin |


## Pictures (notes folder, not in the branch)

`/home/claude/work/notes/x-small-letters-work/runs-<face>-<size>.png` (7 sheets: base, (a), (c), (a)+(c),
one pass, bean, two passes; scale 30, the line "Camp Elk fjord") and `d-<face>.png` (4 sheets, scale 20).

## Next

A sew-out of (b) (one pass, bean, two passes at serif 5 mm and Poppins 4 mm) and of the (d) sheet the owner
picks; the jump threads between run letters (trim them, or order a glyph's route to end near the next glyph).

## Task 2: "fj" sews as "rj", and every glyph that loses a piece

Probe test `pieces` (`TEXTS=a|b`, `QUIET`, `DUMPJSON`, `PES`): each glyph's outline against its own stitches;
a glyph "loses a piece" when 2 % or more of its area lies farther than its thickest half-width plus 0.5 mm from
every stitch (below 2 % it is a serif tip short of the line's end: Playfair, 50-60 glyphs, not counted).
`SC_X_DEBUG=1` prints what routing inside a glyph made, added and refused (pipeline/decide.rs).

- Shaping gives 2 glyphs for "fj" in every face (no ligature); "fi", "fl", "ff" are 1 ligature glyph in Playfair
  and Noto Sans Condensed. The f's hook and the j's dot do not touch.
- Cause 1, the f: routing inside a glyph (M15.8, `auto/glyphs/inside.rs` `part_routed`) marks every piece of
  a glyph sewn as runs as "added by the route" (the run under, then the same element "again"), so the refusal
  of pieces near the outline beyond the advance (`overhang`) or too thick (`guard`) removes the glyph's OWN
  strokes. Noto Sans Condensed's f hook overhangs its advance: both passes over it were refused, the f lost the
  part above its crossbar (reads r). The only diagnostic is SC-W1131, which says a jump was kept: a stroke
  left unsewn under a message that says something else. Same cause: Playfair V (79 % lost), v (50 %), W, y, A, Y,
  f. My (c) switch (jumps from 0.5 mm) sends more glyphs to that routing, so the branch lost more than base
  (28 glyphs against 16): the "rj" in d-condensed.png was made worse by (c); base loses the f at 8 mm.
  Fix (`SC_X_RUNS_OWN`): a run's piece sewn on top is the glyph's own stitches even when its element sewed
  before (under it); only the pieces under and the runs joining groups count as added.
- Cause 2, the dots of i and j (serif 4-5, sans 4, Playfair 4-5 mm): the dot's centre line is shorter than the
  shortest stitch, so the run sews nothing (SC-W0401, coded) and the letter loses its dot. Fix (`SC_X_DOTS`): a
  glyph's part whose centre lines are shorter than 2 shortest stitches runs round its outline.
- Counts, glyphs losing a piece (A-Z a-z 0-9 é, as runs: serif 4,5,6; sans 4; Playfair 4,5,6; Condensed 5,8):
  base 16, branch (a)+(c) 28, base + both fixes 0, (a)+(c) + both fixes 0.
- Sample text, (a)+(c) against fixed: stitches +2 to +8 %, jumps +0 to +2, thickest median +0 to +0.7 fills
  (dots sewn round, serif 4 mm 1.32 to 1.99). Rows: notes folder rows-fix.tsv.

## Task 3: one weight per text

- Where the weight is decided today: `running()` in `crates/stitchcraft-engine/src/auto/mod.rs` sets
  `bean_stitch_repeats` 1 when `tripled(width)`: each run's own average width against
  `auto_min_triple_run_width_mm` (0.5 mm), run by run, for a narrow part and for a column's stretch that runs.
- Tried (`SC_X_TEXT_WEIGHT`): `letters::Strokes::Run` now carries the text's median stroke, and every run of a
  text that runs takes the weight its median takes by the same 0.5 mm. `SC_X_RUN_WEIGHT` still forces one.
- Sample text, runs tripled of all runs (31; Playfair 29), base -> one weight: serif 4 2 -> 0, serif 5 5 -> 0,
  serif 6 30 -> 31, sans 4 6 -> 0, Playfair 4 1 -> 0, Playfair 5 3 -> 0, Playfair 6 15 -> 29. Jump threads
  unchanged everywhere. Stitches / thickest median (max), base -> one weight: serif 5 614 / 2.11 (2.17) -> 550 /
  1.24 (1.33); Playfair 5 625 / 1.80 (1.92) -> 597 / 1.69 (1.71); Playfair 6 1043 / 2.19 (2.23) -> 1387 / 2.90
  (3.00); sans 4 469 / 1.41 (1.45) -> 449 / 1.17 (1.18). Rows: notes folder rows-w.tsv.
- Weight pictures (weight.py, from the plan's stitches): weight-serif-5.png, weight-playfair-5.png. They also
  show the other source of uneven weight: routing inside a glyph sews some stretches twice (mid grey).
