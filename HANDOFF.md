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
