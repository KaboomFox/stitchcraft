# HANDOFF: x/thin-parts (EXPERIMENT lane, never merged)

Cut from x/fixes (5290724e). Question: a part of a filled shape 0.4 to 1.0 mm wide (text a drawing program turned
into outlines, hairlines of a logo) sews today as one running line along its centre line and leaves up to half of
its painted area bare. Can it sew about as wide as drawn?

## Switches (read in `crates/stitchcraft-engine/src/auto/x_thin.rs`, hooked in `auto/mod.rs` `sewn`)

Only a narrow part (`narrow::Along::Narrow`) of an area that is not a font glyph is touched; off, nothing moves.

- `SC_X_THIN_PARTS=satin`: each centre line, cut at its sharp corners (turns over 55 degrees, read 0.4 mm before
  and after a point; a stretch whose column still cannot be drawn is halved, twice at most), of the part a satin column drawn by its rails, as wide as the part at
  each point (the diameter of the largest circle there, found with `narrow::Edges` as the part's width is), never
  narrower than `SC_X_THIN_FLOOR` (mm, default 0.8); pull compensation `SC_X_THIN_PULL` (mm a side, default 0); no
  underlay, or one centre walk with `SC_X_THIN_UNDER=walk`. A line whose column cannot be drawn runs tripled and
  says `SC-I0902`.
- `SC_X_THIN_PARTS=triple`: the run, each stitch 3 times, whatever its width.
- `SC_X_THIN_PARTS=mixed`: satin for a line whose part is at least `SC_X_THIN_SPLIT` (mm, default 0.6) wide on
  average, tripled below.

## How to run

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/x-thin-parts nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
Scripts and pictures: `/home/claude/work/notes/x-thin-parts-work/` (make_set.py draws the design set,
score_thin.py measures every way beside main and C, sheets.py makes the pictures).

## Measured

Design set (21 drawings drawn in code, `make_set.py`; none from the held-out set): 16 lines of invented words
turned into outlines (an upright sans, an oblique sans, a serif, a chancery script; capitals 4, 5, 6 and 8 mm), a
badge with hairlines, a snowflake, rings 0.4 to 1.0 mm, tapering spikes and tails, a sprig. Ways: main; today
(x/fixes, the retest's switches); s06/s08/s10 = satin with floor 0.6/0.8/1.0 mm (narrow glyph spacing 0.5 mm);
s08d/s06d = the same with spacing 0.4 mm; s08w = s08 with a centre walk; tri = tripled run; mix = satin from 0.6 mm
wide, tripled below; C = the other program. "thin" = painted pixels where the drawing is at most 1 mm wide. Full
table: notes/x-thin-parts-work/design/table.md.

Median over the drawings (stitches as a ratio to main; over-4 count = drawings thicker than 4 fills):

| way | bare % | thin bare % | right % | past mm | thin sewn / drawn | stitches / main | cuts | holes/mm² | thickest | drawings > 4 fills |
|---|---|---|---|---|---|---|---|---|---|---|
| main | 34.2 | 35.0 | 65.8 | 0.64 | 0.89 | 1.00 | 12 | 14 | 1.99 | 0 |
| today | 34.2 | 35.0 | 65.8 | 0.64 | 0.89 | 1.00 | 12 | 14 | 1.99 | 0 |
| s06 | 7.8 | 7.3 | 92.2 | 1.01 | 1.26 | 1.57 | 5 | 16 | 2.33 | 0 |
| s08 | 7.0 | 7.0 | 93.0 | 1.01 | 1.34 | 1.61 | 4 | 16 | 2.78 | 0 |
| s10 | 7.6 | 6.8 | 92.4 | 1.03 | 1.12 | 1.66 | 4 | 15 | 2.98 | 0 |
| tri | 34.2 | 35.0 | 65.8 | 0.64 | 0.89 | 1.05 | 12 | 18 | 2.05 | 0 |
| mix | 20.2 | 21.5 | 79.8 | 0.79 | 0.94 | 1.37 | 9 | 17 | 2.06 | 0 |
| s08d | 4.0 | 4.0 | 96.0 | 1.01 | 1.61 | 1.88 | 4 | 17 | 2.92 | 0 |
| s06d | 4.2 | 4.4 | 95.8 | 1.01 | 1.41 | 1.87 | 5 | 18 | 2.67 | 0 |
| s08w | 6.1 | 6.1 | 93.9 | 1.03 | 1.34 | 1.83 | 4 | 17 | 3.02 | 0 |
| C | 0.3 | 0.6 | 99.7 | 0.62 | 1.79 | 2.04 | 12 | 14 | 2.02 | 0 |

Read:
- `triple` is today: parts from 0.5 mm already run tripled (`auto_min_triple_run_width_mm` 0.5), so it changes the
  thread, not the bare share (34 % median). `mixed` at 0.6 leaves 20 %: most strokes of small text are 0.45 to 0.6.
- Satin covers: bare 34 % -> 7 to 8 % at spacing 0.5, 4 % at spacing 0.4. The floor (0.6 / 0.8 / 1.0) hardly moves
  the bare share (7.8 / 7.0 / 7.6) but raises the thickest spot (median 2.33 / 2.78 / 2.98 fills) and the width
  sewn (1.26 / 1.34 / 1.12 times drawn, noisy). No drawing went over 4 fills in any way (most 3.48, script 8 mm).
- Kept for the held-out run, frozen here: **satin, floor 0.6, spacing 0.4** (`SC_X_THIN_PARTS=satin
  SC_X_THIN_FLOOR=0.6 SC_X_THIN_SPACING=0.4`). Cost: stitches 1.87 x main (C 2.04 x), needle holes 18 / mm2
  (main 14, C 14), threads to cut 5 (main 12, C 12).
- Counters by eye (pics/counters-4mm.png, -5mm.png, realistic at 24 px/mm): at 4 mm the e and a close in all 4 faces
  with s06d, as with C; the o stays open in 3 faces. At 5 mm e and a keep a small opening in the upright and
  oblique faces, close in the script; C closes most of them at both sizes.
- What is left bare is mostly not this rule: travel runs between pieces (sewing order, as today), a dot lost (the
  Q's tail, as today), the snowflake's hub left unfilled (as today), and square ends at cut corners.
- The design set's spikes merged into one broad shape: only the tails tested a taper; weak case.

## The held-out run (once, after the rule was frozen; reported as it came)

`score_thin.py` with THIN_DATA=notes/heldout-work, groups lettering, patches and logos (15 drawings), ways main,
today, the kept rule (`SC_X_THIN_PARTS=satin SC_X_THIN_FLOOR=0.6 SC_X_THIN_SPACING=0.4`) and C. Rows:
notes/x-thin-parts-work/heldout/rows, table heldout/table.md, log heldout/run.log. Median over the 15:

| way | bare % | thin bare % | right % | past mm | thin drawn mm | thin sewn mm | stitches | cuts | longest mm | holes/mm² | thickest fills |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| l1-emblem-word | main | 1.0 | 22.3 | 98.3 | 1.12 | 0.50 | 0.50 | 3099 | 19 | 4.3 | 17 | 3.75 |
| l1-emblem-word | today | 1.1 | 21.2 | 98.1 | 1.19 | 0.50 | 0.50 | 3095 | 16 | 4.3 | 17 | 3.29 |
| l1-emblem-word | s06d | 0.6 | 3.2 | 98.6 | 1.18 | 0.50 | 0.79 | 3535 | 13 | 4.3 | 20 | 3.19 |
| l1-emblem-word | C | 0.0 | 0.9 | 98.7 | 0.62 | 0.50 | 1.00 | 4276 | 14 | 3.1 | 16 | 3.17 |
| l2-monogram-ring | main | 7.0 | 56.1 | 93.0 | 1.12 | 0.90 | 0.35 | 2712 | 5 | 4.3 | 16 | 3.16 |
| l2-monogram-ring | today | 7.4 | 56.3 | 92.6 | 1.12 | 0.90 | 0.35 | 2711 | 5 | 4.3 | 16 | 3.33 |
| l2-monogram-ring | s06d | 7.4 | 56.3 | 92.6 | 1.12 | 0.90 | 0.35 | 2711 | 5 | 4.3 | 16 | 3.33 |
| l2-monogram-ring | C | 5.9 | 56.5 | 94.1 | 0.67 | 0.90 | 0.35 | 3132 | 3 | 3.1 | 11 | 2.34 |
| l3-small-beside-large | main | 2.7 | 10.2 | 97.3 | 1.00 | 0.50 | 0.50 | 3469 | 26 | 4.3 | 18 | 3.25 |
| l3-small-beside-large | today | 3.2 | 10.7 | 96.8 | 1.00 | 0.50 | 0.50 | 3460 | 26 | 4.3 | 20 | 3.14 |
| l3-small-beside-large | s06d | 1.8 | 1.0 | 98.2 | 1.00 | 0.50 | 0.79 | 4009 | 19 | 4.3 | 20 | 3.14 |
| l3-small-beside-large | C | 0.3 | 1.8 | 99.7 | 0.52 | 0.50 | 0.75 | 3231 | 24 | 3.1 | 14 | 1.94 |
| l4-seal | main | 0.0 | – | 95.6 | 0.40 | – | – | 6916 | 21 | 4.3 | 18 | 3.46 |
| l4-seal | today | 0.0 | – | 95.8 | 0.40 | – | – | 6866 | 20 | 4.3 | 18 | 3.27 |
| l4-seal | s06d | 0.0 | – | 97.1 | 0.40 | – | – | 7333 | 15 | 4.3 | 17 | 3.58 |
| l4-seal | C | 0.0 | – | 95.3 | 0.52 | – | – | 8360 | 32 | 3.1 | 17 | 3.53 |
| p1-round | main | 0.2 | – | 94.5 | 0.67 | – | – | 8884 | 19 | 4.9 | 18 | 4.13 |
| p1-round | today | 0.4 | – | 95.9 | 0.45 | – | – | 9056 | 16 | 4.4 | 18 | 3.76 |
| p1-round | s06d | 0.4 | – | 96.1 | 0.45 | – | – | 9224 | 16 | 4.4 | 25 | 3.79 |
| p1-round | C | 0.3 | – | 95.9 | 0.45 | – | – | 10666 | 22 | 4.5 | 20 | 4.72 |
| p2-shield | main | 0.0 | – | 96.7 | 0.35 | – | – | 9325 | 20 | 4.3 | 24 | 4.08 |
| p2-shield | today | 0.0 | – | 96.7 | 0.35 | – | – | 9134 | 19 | 4.3 | 24 | 3.87 |
| p2-shield | s06d | 0.0 | – | 96.8 | 0.38 | – | – | 9102 | 18 | 4.3 | 25 | 3.90 |
| p2-shield | C | 0.0 | – | 96.1 | 0.56 | – | – | 10443 | 16 | 3.1 | 20 | 4.51 |
| p3-rect | main | 0.1 | – | 94.3 | 0.62 | – | – | 8973 | 25 | 4.3 | 17 | 3.98 |
| p3-rect | today | 0.2 | – | 96.3 | 0.40 | – | – | 9500 | 21 | 4.3 | 16 | 3.51 |
| p3-rect | s06d | 0.2 | – | 96.0 | 0.40 | – | – | 9854 | 12 | 4.3 | 16 | 3.52 |
| p3-rect | C | 0.4 | – | 94.9 | 0.35 | – | – | 11409 | 22 | 3.4 | 23 | 3.59 |
| p4-banner | main | 0.2 | – | 89.4 | 0.64 | – | – | 4978 | 20 | 5.9 | 23 | 3.92 |
| p4-banner | today | 0.4 | – | 93.5 | 0.40 | – | – | 5913 | 20 | 5.3 | 18 | 3.85 |
| p4-banner | s06d | 0.4 | – | 93.5 | 0.40 | – | – | 5913 | 20 | 5.3 | 18 | 3.85 |
| p4-banner | C | 0.4 | – | 91.7 | 1.12 | – | – | 6211 | 26 | 5.2 | 22 | 8.29 |
| p5-bare | main | 0.8 | 2.4 | 99.2 | 0.62 | 0.25 | 0.25 | 3011 | 9 | 5.0 | 17 | 3.25 |
| p5-bare | today | 1.0 | 2.4 | 99.0 | 0.52 | 0.25 | 0.25 | 2988 | 7 | 4.5 | 17 | 3.97 |
| p5-bare | s06d | 1.0 | 2.4 | 99.0 | 0.52 | 0.25 | 0.25 | 2988 | 7 | 4.5 | 17 | 3.97 |
| p5-bare | C | 0.0 | 0.0 | 100.0 | 0.53 | 0.25 | 0.25 | 3962 | 5 | 3.1 | 11 | 2.13 |
| t1-script | main | 1.3 | 4.3 | 98.7 | 1.03 | 0.56 | 0.25 | 2450 | 13 | 4.1 | 21 | 3.39 |
| t1-script | today | 2.0 | 6.0 | 98.0 | 1.03 | 0.56 | 0.25 | 2435 | 13 | 4.2 | 24 | 3.16 |
| t1-script | s06d | 0.6 | 0.6 | 99.4 | 0.62 | 0.56 | 0.25 | 2462 | 13 | 4.2 | 25 | 3.46 |
| t1-script | C | 0.3 | 0.7 | 99.7 | 0.52 | 0.56 | 0.25 | 1703 | 18 | 3.0 | 14 | 2.17 |
| t2-italic | main | 51.1 | 52.2 | 48.9 | 1.03 | 0.79 | 0.50 | 598 | 16 | 2.8 | 17 | 2.56 |
| t2-italic | today | 51.1 | 52.2 | 48.9 | 1.03 | 0.79 | 0.50 | 598 | 16 | 2.8 | 17 | 2.56 |
| t2-italic | s06d | 6.6 | 6.6 | 93.4 | 0.80 | 0.79 | 0.75 | 1075 | 4 | 3.0 | 18 | 2.63 |
| t2-italic | C | 0.1 | 0.1 | 99.9 | 0.64 | 0.79 | 1.27 | 1405 | 19 | 2.9 | 14 | 2.17 |
| t3-caps-4mm | main | 30.5 | 30.5 | 69.5 | 0.64 | 0.50 | 0.50 | 239 | 13 | 2.8 | 10 | 1.27 |
| t3-caps-4mm | today | 30.5 | 30.5 | 69.5 | 0.64 | 0.50 | 0.50 | 239 | 13 | 2.8 | 10 | 1.27 |
| t3-caps-4mm | s06d | 2.2 | 2.2 | 97.8 | 0.95 | 0.50 | 0.79 | 814 | 7 | 2.8 | 17 | 2.56 |
| t3-caps-4mm | C | 0.3 | 0.3 | 99.7 | 0.62 | 0.50 | 1.12 | 832 | 6 | 2.9 | 14 | 1.96 |
| t4-long-6mm | main | 50.1 | 50.3 | 49.9 | 0.50 | 0.75 | 0.50 | 772 | 20 | 2.9 | 18 | 2.11 |
| t4-long-6mm | today | 50.1 | 50.3 | 49.9 | 0.50 | 0.75 | 0.50 | 772 | 20 | 2.9 | 18 | 2.11 |
| t4-long-6mm | s06d | 6.0 | 6.2 | 94.0 | 1.40 | 0.75 | 0.79 | 1331 | 9 | 2.8 | 17 | 2.51 |
| t4-long-6mm | C | 0.8 | 0.8 | 99.2 | 0.64 | 0.75 | 1.00 | 1378 | 12 | 3.0 | 14 | 2.16 |
| t5-two-sizes | main | 4.5 | 35.9 | 95.5 | 1.12 | 0.50 | 0.50 | 2096 | 28 | 6.4 | 19 | 3.79 |
| t5-two-sizes | today | 4.6 | 34.1 | 95.4 | 1.12 | 0.50 | 0.50 | 2052 | 24 | 6.2 | 19 | 3.28 |
| t5-two-sizes | s06d | 2.0 | 6.3 | 98.0 | 1.12 | 0.50 | 0.75 | 2480 | 13 | 6.2 | 19 | 3.28 |
| t5-two-sizes | C | 0.1 | 0.6 | 99.9 | 0.62 | 0.50 | 1.25 | 3109 | 24 | 3.0 | 14 | 2.31 |
| t6-accents-nonlatin | main | 3.4 | 20.9 | 96.6 | 0.88 | 0.56 | 0.25 | 3420 | 46 | 4.0 | 18 | 3.95 |
| t6-accents-nonlatin | today | 4.3 | 20.9 | 95.7 | 0.88 | 0.56 | 0.25 | 3310 | 37 | 4.0 | 18 | 3.20 |
| t6-accents-nonlatin | s06d | 2.9 | 3.0 | 97.1 | 1.12 | 0.56 | 0.25 | 3366 | 34 | 4.0 | 18 | 3.41 |
| t6-accents-nonlatin | C | 0.7 | 3.3 | 99.3 | 0.75 | 0.56 | 0.25 | 3365 | 38 | 3.0 | 15 | 2.46 |

Median over the drawings (stitches as a ratio to main; over-4 count = drawings thicker than 4 fills):

| way | bare % | thin bare % | right % | past mm | thin sewn / drawn | stitches / main | cuts | holes/mm² | thickest | drawings > 4 fills |
|---|---|---|---|---|---|---|---|---|---|---|
| main | 1.3 | 26.4 | 95.5 | 0.67 | 0.83 | 1.00 | 20 | 18 | 3.46 | 2 |
| today | 2.0 | 25.8 | 95.8 | 0.64 | 0.83 | 1.00 | 19 | 18 | 3.28 | 0 |
| s06d | 1.0 | 3.1 | 97.1 | 0.80 | 1.03 | 1.10 | 13 | 18 | 3.41 | 0 |
| C | 0.3 | 0.8 | 99.2 | 0.62 | 1.42 | 1.25 | 19 | 14 | 2.34 | 3 |

Per drawing, bare % today -> kept rule (C): italic line 51.1 -> 6.6 (0.1); capitals 4 mm 30.5 -> 2.2 (0.3); long line
6 mm 50.1 -> 6.0 (0.8); two sizes 4.6 -> 2.0 (0.1); emblem word 1.1 -> 0.6 (0.0); small beside large 3.2 -> 1.8 (0.3);
monogram ring 7.4 -> 7.4 (5.9, untouched: its thin part is not a narrow part of an area); patches unchanged or
within 0.1 (their parts are wider). Thin parts' bare share 25.8 -> 3.1 (C 0.8), not worse than the design set
(4.4). Thickest spot: no drawing over 4 fills with the rule (today none, main 2, C 3); highest 3.97 (as today).
Cost: stitches 1.10 x main on these 15 (1.87 on the text-only design set), threads to cut 13 (today 19), needle holes
median 18 as today, worst p1-round 18 -> 25. Sewn width of thin parts 1.03 x drawn (C 1.42 x).
