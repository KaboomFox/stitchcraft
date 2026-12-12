# HANDOFF: x/point (EXPERIMENT lane, never merged)

Cut from x/fixes (f0914c1f). The x/narrow hand-off below is kept as it was. "Base" here is this branch with the
lead's retest switches: `SC_X_BEVEL=1 SC_X_CORNERS=mitre|square` for outlines, `SC_X_THIN=column` for thin
strokes, `SC_X_STEM_WIDER=MM` for letters. Scripts and pictures: `/home/claude/work/notes/x-point-work/`.

## Switches added (read in `crates/stitchcraft-engine/src/auto/x_corners.rs`)

- `SC_X_POINT=1` (part 1, with `SC_X_CORNERS=mitre|square`): a corner sharper than its miter limit, which base
  leaves as it comes (each side ended square at the corner, the two overlapping), sews a short point
  (`x_corners::pointed`). Rule, for any open or closed polyline: the inner rails of the 2 sides are cut where
  they cross each other (on the bisector when the sides run straight); from there a divider runs to the tip,
  which lies on the bisector `POINT_CAP` (1) stroke widths past where the bevel lies, never past the miter's own
  tip. Each side's outer rail runs straight from the bevel to the tip; the tip ends square, `POINT_FLAT`
  (0.3 mm, the shortest stitch) on each side of the divider. The side's own rungs are cut where they cross the
  divider (those wholly past it go), and rungs square to the side's way into the corner follow every 0.5 mm to
  the tip. A ring with one such corner (the drop) is cut into 2 sides at the point halfway round. Both joins
  give the same point. Corners within the limit are untouched (diamond 30 deg, star 36 deg at limit 4: same
  stitches).
- `SC_X_THIN_SIDES_FROM=MM` (part 2): with `SC_X_THIN=column` and `SC_X_CORNERS`, a thin stroke at least MM wide
  takes a column per side (`x_corners::takes_sides`); default 0 (all). Sides of a thin stroke walk nothing under
  them.
- Part 3 changes `SC_X_STEM_WIDER` itself (no new switch): the widening is added before the room kept beside a
  side (`letters::column`, `letters::roomy`); with the switch off nothing moves.

## Why the heart sewed flat (found first)

With the drawing's limit (4) `sides` did not give up: it made 2 sides and left each end at the notch and the
point as it came, square to the line at the corner, so the two ends overlap and cover the bevel (331 stitches,
by chance as many as base without `SC_X_BEVEL`; 304 with the bevel and no sides). `SC_X_DUMP=1` shows the sides
(`XDUMP ...~side`) and, now, why a point gives up (`XSIDES gave up: point: ...`).

## Part 1: the point (`SC_X_POINT=1`), measured

Samples (`point.py`, invented): heart (cusps 6 and 8 deg), drop (one cusp, 18 deg; closed.py's drop turns only
115 deg), narrow diamond (30 / 150 deg), 5-point star (36 deg tips), crescent (2 cusps, 24 deg; body 7.5 mm), open
V (20 deg), at 1.5, 2.4, 4 mm, miter limit 4 (the default). Base = `SC_X_BEVEL=1 SC_X_CORNERS=mitre`; point = base
+ `SC_X_POINT=1`; C = the other program. "Past stroke": farthest thread centre beyond the stroke as Chromium
paints it (limit 4 / limit 100), 0.05 mm raster. Thread mm/mm2 and holes: worst of 25 placements of 1 mm cells
(one plan each; the noted spread is 0.16-0.30 fills). Square corners give the same numbers as mitre at every
past-limit corner; full table with square rows: `table-point-full.md`.

| sample | past stroke (limit 4) mm: base / point / C | past stroke (limit 100) mm: point | thread mm/mm2: base / point / C | holes/mm2: base / point / C | longest mm: base / point | shortest mm: base / point | stitches: base / point | jumps (point) |
|---|---|---|---|---|---|---|---|---|
| heart-w1.5 | 0.50 / 1.50 / 1.55 | 0.50 | 14.2 / 11.2 / 27.8 | 10 / 14 / 11 | 2.44 / 2.47 | 0.32 / 0.30 | 280 / 310 | 0 |
| heart-w2.4 | 0.50 / 2.50 / 2.50 | 0.49 | 16.1 / 14.3 / 42.4 | 11 / 11 / 10 | 3.32 / 3.35 | 0.30 / 0.30 | 331 / 368 | 0 |
| heart-w4 | 0.50 / 4.00 / 4.00 | 0.50 | 16.0 / 13.4 / 59.9 | 9 / 20 / 15 | 4.93 / 4.97 | 0.30 / 0.30 | 360 / 419 | 0 |
| drop-w1.5 | 0.51 / 1.50 / 1.40 | 0.50 | 12.7 / 12.3 / 26.6 | 10 / 11 / 12 | 3.32 / 2.51 | 0.32 / 0.30 | 234 / 254 | 0 |
| drop-w2.4 | 0.51 / 2.40 / 2.10 | 0.50 | 12.9 / 12.7 / 39.6 | 13 / 14 / 12 | 4.02 / 3.35 | 0.22 / 0.30 | 256 / 300 | 0 |
| drop-w4 | 0.49 / 4.00 / 3.80 | 0.50 | 14.7 / 14.5 / 59.2 | 14 / 11 / 20 | 6.58 / 4.92 | 0.22 / 0.30 | 266 / 331 | 0 |
| diamond-w1.5 | 0.47 / 0.47 / 0.25 | 0.47 | 12.5 / 12.5 / 28.0 | 12 / 12 / 14 | 2.90 / 2.90 | 0.32 / 0.32 | 264 / 264 | 0 |
| diamond-w2.4 | 0.49 / 0.49 / 0.25 | 0.49 | 13.5 / 13.5 / 40.4 | 19 / 19 / 12 | 3.31 / 3.31 | 0.30 / 0.30 | 326 / 326 | 0 |
| diamond-w4 | 0.50 / 0.50 / 0.25 | 0.50 | 16.1 / 16.1 / 59.4 | 13 / 13 / 19 | 11.49 / 11.49 | 0.22 / 0.22 | 245 / 245 | 0 |
| star-w1.5 | 0.50 / 0.50 / 0.29 | 0.50 | 13.2 / 13.2 / 28.5 | 12 / 12 / 15 | 2.43 / 2.43 | 0.30 / 0.30 | 500 / 500 | 0 |
| star-w2.4 | 0.49 / 0.49 / 0.25 | 0.49 | 14.0 / 14.0 / 40.2 | 17 / 17 / 12 | 3.31 / 3.31 | 0.22 / 0.22 | 674 / 674 | 0 |
| star-w4 | 0.51 / 0.51 / 0.25 | 0.51 | 13.9 / 13.9 / 56.6 | 19 / 19 / 18 | 4.53 / 4.53 | 0.20 / 0.20 | 858 / 858 | 0 |
| crescent-w1.5 | 0.50 / 1.56 / 1.35 | 0.51 | 13.2 / 12.6 / 28.3 | 9 / 11 / 14 | 2.53 / 2.53 | 0.30 / 0.30 | 571 / 605 | 0 |
| crescent-w2.4 | 0.50 / 2.53 / 2.27 | 0.51 | 14.0 / 14.4 / 37.2 | 10 / 15 / 10 | 3.33 / 3.58 | 0.30 / 0.30 | 607 / 634 | 0 |
| crescent-w4 | 0.50 / 4.22 / 3.63 | 0.50 | 14.0 / 13.4 / 58.2 | 11 / 13 / 18 | 4.92 / 5.78 | 0.32 / 0.28 | 585 / 650 | 0 |
| vee-w1.5 | 0.50 / 1.50 / 1.45 | 0.49 | 12.9 / 12.1 / 27.0 | 7 / 8 / 9 | 2.45 / 2.45 | 0.20 / 0.20 | 143 / 159 | 0 |
| vee-w2.4 | 0.50 / 2.45 / 2.20 | 0.50 | 14.0 / 11.8 / 39.2 | 8 / 12 / 9 | 3.26 / 3.26 | 0.30 / 0.30 | 153 / 183 | 0 |
| vee-w4 | 0.49 / 4.00 / 3.45 | 0.50 | 13.7 / 12.8 / 54.5 | 8 / 12 / 12 | 4.88 / 4.87 | 0.22 / 0.22 | 158 / 205 | 0 |

Read:
- The point reaches 1.00-1.06 stroke widths past the limit-4 stroke; C's reaches 0.86-1.04 widths (heart exactly
  1.0: 1.55 / 2.50 / 4.00). The cap of 1 width is C's longest; nothing reaches past the full miter (limit 100:
  0.49-0.51, the pull, as elsewhere).
- Thickness: the point lowers thread in 1 mm2 in 16 of 18 rows (heart 4 mm 16.0 -> 13.4), because base's two
  overlapping square ends go; crescent 2.4 +0.4 (within the spread). C piles 26.6-59.9.
- Cost: needle holes at the tip, where both sides' last stitches, their underlay and their ends meet: heart 4 mm
  9 -> 20 (at the notch's tip), heart 1.5 10 -> 14, vee 8 -> 12, crescent 2.4 10 -> 15. C: 10-20.
- Longest stitch unchanged or shorter (drop 6.58 -> 4.92) but the crescent: 3.33 -> 3.58 (2.4) and 4.92 -> 5.78
  (4 mm), next to where the inner rail turns onto the divider (the sides overlap 8 mm there). A rung at that
  turn was tried and made it worse (heart 4 mm then gave up): reverted.
- Shortest stitch 0.30 (0.28 once, the DST's 0.1 mm grid) once the tip ends square at 0.3 a side; a tip
  tapered to nothing sewed 0.22.
- Pictures: `/home/claude/work/notes/x-point-work/pics/point-<sample>-w<width>.png` (base mitre, point mitre, base
  square, point square, C; thread 0.4 mm with both painted outlines; realistic preview --scale 8 below).

## Part 2: a thin stroke's corners (`SC_X_THIN=column` with `SC_X_CORNERS`), measured

Samples (`thin2.py`): square, triangle, star (8 / 3.6 mm) at 0.8, 1.0, 1.2 mm. Fan = x/narrow's thin column,
one column round the corners (`SC_X_THIN_SIDES_FROM=99`); sides = a column per side, mitre or square join. All
with `SC_X_BEVEL=1`. Measures as part 1 (stroke as Chromium paints it, limit 4).

| sample | way | past stroke mm | bare % | thread mm/mm2 | holes/mm2 | shortest mm | longest mm | stitches | jumps |
|---|---|---|---|---|---|---|---|---|---|
| square-w0.8 | fan | 0.15 | 2.6 | 8.0 | 10 | 0.30 | 1.66 | 230 | 0 |
| square-w0.8 | sides mitre | 0.15 | 1.0 | 7.0 | 16 | 0.28 | 1.12 | 245 | 0 |
| square-w0.8 | sides square | 0.16 | 0.9 | 7.2 | 12 | 0.30 | 1.12 | 243 | 0 |
| square-w1.0 | fan | 0.15 | 3.1 | 8.3 | 10 | 0.30 | 1.94 | 232 | 0 |
| square-w1.0 | sides mitre | 0.15 | 1.3 | 6.1 | 14 | 0.28 | 1.30 | 245 | 0 |
| square-w1.0 | sides square | 0.16 | 1.2 | 7.3 | 12 | 0.30 | 1.30 | 243 | 0 |
| square-w1.2 | fan | 0.21 | 4.0 | 7.4 | 8 | 0.30 | 2.28 | 234 | 0 |
| square-w1.2 | sides mitre | 0.15 | 2.5 | 6.5 | 14 | 0.20 | 1.49 | 245 | 0 |
| square-w1.2 | sides square | 0.16 | 2.4 | 7.1 | 12 | 0.30 | 1.49 | 243 | 0 |
| triangle-w0.8 | fan | 0.21 | 3.7 | 7.1 | 13 | 0.22 | 1.71 | 200 | 0 |
| triangle-w0.8 | sides mitre | 0.21 | 1.7 | 5.4 | 15 | 0.20 | 1.22 | 215 | 0 |
| triangle-w0.8 | sides square | 0.21 | 1.8 | 5.7 | 10 | 0.32 | 1.22 | 206 | 0 |
| triangle-w1.0 | fan | 0.21 | 4.3 | 7.9 | 9 | 0.28 | 2.08 | 202 | 0 |
| triangle-w1.0 | sides mitre | 0.21 | 2.0 | 5.9 | 15 | 0.22 | 1.36 | 220 | 0 |
| triangle-w1.0 | sides square | 0.21 | 2.3 | 5.6 | 9 | 0.32 | 1.36 | 210 | 0 |
| triangle-w1.2 | fan | 0.22 | 4.2 | 10.3 | 9 | 0.28 | 2.61 | 206 | 0 |
| triangle-w1.2 | sides mitre | 0.22 | 2.5 | 6.1 | 16 | 0.28 | 1.63 | 224 | 0 |
| triangle-w1.2 | sides square | 0.21 | 2.6 | 5.8 | 9 | 0.28 | 1.56 | 212 | 0 |
| star8-w0.8 | fan | 0.21 | 6.7 | 8.0 | 10 | 0.22 | 2.34 | 216 | 0 |
| star8-w0.8 | sides mitre | 0.21 | 2.1 | 5.7 | 13 | 0.22 | 1.21 | 258 | 0 |
| star8-w0.8 | sides square | 0.20 | 1.7 | 6.1 | 11 | 0.20 | 1.20 | 253 | 0 |
| star8-w1.0 | fan | 0.20 | 6.9 | 10.1 | 10 | 0.22 | 2.78 | 224 | 0 |
| star8-w1.0 | sides mitre | 0.21 | 2.3 | 5.6 | 12 | 0.20 | 1.41 | 269 | 0 |
| star8-w1.0 | sides square | 0.21 | 2.1 | 6.3 | 10 | 0.22 | 1.40 | 273 | 0 |
| star8-w1.2 | fan | 0.22 | 9.9 | 8.4 | 8 | 0.32 | 4.11 | 186 | 0 |
| star8-w1.2 | sides mitre | 0.22 | 2.1 | 5.8 | 14 | 0.30 | 1.63 | 289 | 0 |
| star8-w1.2 | sides square | 0.21 | 2.3 | 6.1 | 10 | 0.22 | 1.63 | 273 | 0 |

Read:
- Sides cover the corners: bare 2.6-9.9 % -> 0.9-2.6 %, longest stitch 1.66-4.11 -> 1.12-1.63 mm (the fan's
  long spokes at the star's tips go), thread in 1 mm2 7.1-10.3 -> 5.4-7.3. Past the stroke unchanged (0.15-0.22).
- Holes in 1 mm2: mitre sides add 2 to 7 at every width (square 0.8: 10 -> 16); square sides add 0 to 4
  (square 1.2: 8 -> 12) and none on the triangle. No width from 0.8 to 1.2 where the sides come out worse than
  the fan as a whole, so no width keeps the fan (`SC_X_THIN_SIDES_FROM` stays 0); for a thin stroke the square
  join is the one to keep, the mitre's two seams of holes are the cost.
- Shortest stitch: fan 0.22-0.32, square sides 0.20-0.32, mitre sides 0.20-0.30 (square 1.2 mitre 0.20).
- Pictures: `/home/claude/work/notes/x-point-work/pics/thin-<square|triangle|star8>.png` (5 mm round a corner at
  60 px/mm over the realistic preview, --scale 8, of the whole outline).

## Part 3: `SC_X_STEM_WIDER` before the room kept (REQ-FONT-061), measured

`letters3.py`: `Camp Elk fjord` in Poppins (sans) and Liberation Serif at capitals 5, 6, 8 mm. Base = no widening;
"before" = `SC_X_STEM_WIDER=0.2` on the x/fixes build (widening added after the room is kept); "after" = the same
on this branch (widening added first, then cut back to the room). E gaps: bare gap between the E's arms with
the thread drawn 0.4 mm, from 0.6 mm past the stem's drawn edge to 0.3 mm short of the middle arm's end. The
text has no lowercase e, so its counter is not measured.

E gaps: the bare gap between the E's arms (upper / lower), its narrowest and its median along the middle arm, mm, outline -> sewn (thread drawn 0.4 mm). Stems: outline -> sewn width (thread 0.4 mm). Counters: bare area of the hole, outline -> sewn, mm2.

| face | caps mm | way | E gaps up / down (narrowest; median) | E stem | l stem | d stem | counters a / p / d / o / e | stitches | jumps |
|---|---|---|---|---|---|---|---|---|---|
| sans | 5 | base | 1.66 -> 0.98 / 1.70 -> 0.98; 1.66 -> 1.06 / 1.70 -> 1.06 | 0.65 -> 1.22 | 0.65 -> 1.22 | 0.66 -> 1.22 | 6.22 -> 4.86 / 6.23 -> 4.77 / 6.22 -> 4.88 / 6.21 -> 4.79 / - | 673 | 9 |
| sans | 5 | wider 0.2 before | 1.66 -> 0.78 / 1.70 -> 0.78; 1.66 -> 0.86 / 1.70 -> 0.86 | 0.65 -> 1.52 | 0.65 -> 1.42 | 0.66 -> 1.32 | 6.22 -> 4.87 / 6.23 -> 4.77 / 6.22 -> 4.89 / 6.21 -> 4.80 / - | 676 | 9 |
| sans | 5 | wider 0.2 after | 1.66 -> 0.78 / 1.70 -> 0.78; 1.66 -> 0.86 / 1.70 -> 0.86 | 0.65 -> 1.52 | 0.65 -> 1.42 | 0.66 -> 1.32 | 6.22 -> 4.61 / 6.23 -> 4.77 / 6.22 -> 4.89 / 6.21 -> 4.80 / - | 672 | 8 |
| sans | 6 | base | 1.98 -> 1.38 / 2.06 -> 1.44; 1.98 -> 1.48 / 2.06 -> 1.52 | 0.78 -> 1.42 | 0.78 -> 1.32 | 0.79 -> 1.22 | 8.96 -> 7.08 / 8.97 -> 7.09 / 8.96 -> 7.09 / 8.95 -> 7.11 / - | 798 | 10 |
| sans | 6 | wider 0.2 before | 1.98 -> 1.18 / 2.06 -> 1.24; 1.98 -> 1.28 / 2.06 -> 1.32 | 0.78 -> 1.62 | 0.78 -> 1.52 | 0.79 -> 1.32 | 8.96 -> 7.07 / 8.97 -> 7.09 / 8.96 -> 7.09 / 8.95 -> 7.11 / - | 800 | 10 |
| sans | 6 | wider 0.2 after | 1.98 -> 1.18 / 2.06 -> 1.24; 1.98 -> 1.28 / 2.06 -> 1.32 | 0.78 -> 1.62 | 0.78 -> 1.52 | 0.79 -> 1.32 | 8.96 -> 7.07 / 8.97 -> 7.09 / 8.96 -> 7.09 / 8.95 -> 7.11 / - | 800 | 10 |
| sans | 8 | base | 2.64 -> 1.98 / 2.74 -> 2.08; 2.64 -> 2.10 / 2.74 -> 2.20 | 1.04 -> 1.62 | 1.04 -> 1.72 | 1.06 -> 1.52 | 15.93 -> 13.65 / 15.95 -> 13.62 / 15.93 -> 13.64 / 15.90 -> 13.45 / - | 1010 | 10 |
| sans | 8 | wider 0.2 before | 2.64 -> 1.80 / 2.74 -> 1.88; 2.64 -> 1.90 / 2.74 -> 1.96 | 1.04 -> 1.82 | 1.04 -> 1.92 | 1.06 -> 1.62 | 15.93 -> 13.66 / 15.95 -> 13.60 / 15.93 -> 13.62 / 15.90 -> 13.43 / - | 1010 | 10 |
| sans | 8 | wider 0.2 after | 2.64 -> 1.78 / 2.74 -> 1.88; 2.64 -> 1.90 / 2.74 -> 2.00 | 1.04 -> 1.82 | 1.04 -> 1.92 | 1.06 -> 1.62 | 15.93 -> 13.65 / 15.95 -> 13.62 / 15.93 -> 13.64 / 15.90 -> 13.45 / - | 1010 | 10 |
| serif | 5 | base | 1.58 -> 1.32 / 1.68 -> 1.40; 1.94 -> 1.86 / 2.02 -> 2.04 | 0.72 -> 0.40 | 0.62 -> 0.46 | 0.62 -> 0.54 | 1.72 -> 1.40 / 4.46 -> 4.19 / 4.61 -> 4.43 / 4.93 -> 4.56 / - | 275 | 8 |
| serif | 5 | wider 0.2 before | 1.58 -> 1.32 / 1.68 -> 1.40; 1.94 -> 1.86 / 2.02 -> 2.04 | 0.72 -> 0.40 | 0.62 -> 0.46 | 0.62 -> 0.54 | 1.72 -> 1.40 / 4.46 -> 4.19 / 4.61 -> 4.43 / 4.93 -> 4.56 / - | 275 | 8 |
| serif | 5 | wider 0.2 after | 1.58 -> 1.32 / 1.68 -> 1.40; 1.94 -> 1.86 / 2.02 -> 2.04 | 0.72 -> 0.40 | 0.62 -> 0.46 | 0.62 -> 0.54 | 1.72 -> 1.40 / 4.46 -> 4.19 / 4.61 -> 4.43 / 4.93 -> 4.56 / - | 275 | 8 |
| serif | 6 | base | 1.76 -> 1.64 / 1.86 -> 1.72; 2.32 -> 2.28 / 2.42 -> 2.48 | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 2.47 -> 2.33 / 6.43 -> 6.21 / 6.63 -> 6.44 / 7.10 -> 6.82 / - | 571 | 10 |
| serif | 6 | wider 0.2 before | 1.76 -> 1.64 / 1.86 -> 1.72; 2.32 -> 2.28 / 2.42 -> 2.48 | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 2.47 -> 2.33 / 6.43 -> 6.21 / 6.63 -> 6.44 / 7.10 -> 6.82 / - | 571 | 10 |
| serif | 6 | wider 0.2 after | 1.76 -> 1.64 / 1.86 -> 1.72; 2.32 -> 2.28 / 2.42 -> 2.48 | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 2.47 -> 2.33 / 6.43 -> 6.21 / 6.63 -> 6.44 / 7.10 -> 6.82 / - | 571 | 10 |
| serif | 8 | base | 2.14 -> 1.58 / 2.26 -> 1.78; 3.12 -> 2.48 / 3.26 -> 2.60 | 1.15 -> 1.72 | 0.99 -> 1.62 | 0.99 -> 1.52 | 4.39 -> 3.21 / 11.42 -> 9.59 / 11.79 -> 9.68 / 12.62 -> 10.56 / - | 1207 | 9 |
| serif | 8 | wider 0.2 before | 2.14 -> 1.48 / 2.26 -> 1.58; 3.12 -> 2.20 / 3.26 -> 2.40 | 1.15 -> 2.02 | 0.99 -> 1.82 | 0.99 -> 1.60 | 4.39 -> 3.09 / 11.42 -> 9.44 / 11.79 -> 9.91 / 12.62 -> 10.60 / - | 1206 | 8 |
| serif | 8 | wider 0.2 after | 2.14 -> 1.58 / 2.26 -> 1.58; 3.12 -> 2.30 / 3.26 -> 2.40 | 1.15 -> 2.02 | 0.99 -> 1.82 | 0.99 -> 1.60 | 4.39 -> 3.09 / 11.42 -> 9.44 / 11.79 -> 9.91 / 12.62 -> 10.60 / - | 1203 | 8 |

Read:
- After equals before almost everywhere: at the E (sans 5: gap 1.66 drawn, 1.06 sewn in base, 0.86 with the
  widening, before and after alike; sans 6 1.28 / 1.32 both; sans 8 1.90 / 1.96 against 1.90 / 2.00). The room
  rule keeps the narrowest lettering column (0.8 mm) of fabric between the needle points of 2 strokes; the E's
  arms are 1.66 mm apart at 5 mm, so each side may take 0.43 mm, and its pull (0.1) with the widening (0.1) stays
  under that. The order of the 2 was not what closes the E: the widening itself narrows the visible gap by
  0.2 mm, and the realistic preview draws thread wider than 0.4 mm, so the arms look nearly merged there.
- It moves 2 things: serif 8's upper E gap at its narrowest 1.48 -> 1.58 (the room binds there), and sans 5's
  route (jumps 9 -> 8, stitches 676 -> 672), whose travel now runs inside the a: its counter 4.87 -> 4.61 mm2.
- Serif at 5 and 6 mm sews as runs; nothing reaches it (as x/narrow found).
- If the E must stay open with wider stems, the room to keep has to count the thread (0.8 mm of fabric between
  needle points shows 0.4 mm); that is a new rule, not tried.
- Pictures: `/home/claude/work/notes/x-point-work/pics/letters-<5|6|8>mm.png` (realistic preview --scale 8: base |
  before | after); the outline over the thread: `out/letters-<face>-<size>-<way>-diagram.png`.

## The lead's follow-ups to part 1 (switch values, none the default)

- `SC_X_POINT=corner`: the tip one stroke width from the corner of the centre line, as far as C's reaches (C,
  read by the lead: one column, rails on the bisector pushed out 1 / cos(half the turn), capped at 2 half
  widths). `SC_X_POINT=run`: the satin stops where both sides together are `RUN_BELOW` (1 mm) wide, and a
  running stitch (the element's own running settings) goes along the divider to the tip and back, sewn after
  the side that ends there (`~tip<k>`).
- `SC_X_CORNERS=angle`: square where the sides meet at 75 deg or more (`SQUARE_FROM`, as the sine of half),
  mitre where sharper, the point past the limit (with `SC_X_POINT`). Corners of 120 deg and more are no corners
  (`CORNER`), so the diamond's 150 deg corners never take a join.
- "Net of pull" = past the limit-4 stroke less past the limit-100 one (only the sides' pull reaches past the
  full miter): ours 0.50, C 0.25-0.30. "Outside" = thread outside the limit-4 stroke, mm2 (the lead's measure).

`ideas.py`; tables `table-tips.md`, `table-joins.md` in the notes folder:

| sample | way | past stroke (limit 4) mm | net of pull mm | thread outside the stroke mm2 | thread mm/mm2 | holes/mm2 | longest mm | shortest mm | stitches | jumps |
|---|---|---|---|---|---|---|---|---|---|---|
| heart-w1.5 | base | 0.50 | 0.00 | 50.9 | 14.2 | 10 | 2.44 | 0.32 | 280 | 0 |
| heart-w1.5 | point 1 | 1.50 | 1.00 | 55.5 | 11.2 | 14 | 2.47 | 0.30 | 310 | 0 |
| heart-w1.5 | point corner | 1.50 | 0.99 | 56.3 | 11.1 | 14 | 2.44 | 0.30 | 311 | 0 |
| heart-w1.5 | point run | 1.50 | 1.00 | 54.0 | 13.6 | 16 | 2.44 | 0.30 | 295 | 0 |
| heart-w1.5 | C | 1.55 | 1.30 | 34.1 | 27.8 | 11 | 3.10 | 0.40 | 326 | 0 |
| heart-w2.4 | base | 0.50 | 0.00 | 48.6 | 16.1 | 11 | 3.32 | 0.30 | 331 | 0 |
| heart-w2.4 | point 1 | 2.50 | 2.01 | 61.0 | 14.3 | 11 | 3.35 | 0.30 | 368 | 0 |
| heart-w2.4 | point corner | 2.40 | 1.90 | 59.4 | 14.0 | 20 | 3.33 | 0.30 | 368 | 0 |
| heart-w2.4 | point run | 2.50 | 2.00 | 57.1 | 13.9 | 15 | 3.34 | 0.30 | 351 | 0 |
| heart-w2.4 | C | 2.50 | 2.25 | 39.3 | 42.4 | 10 | 5.00 | 0.40 | 395 | 0 |
| heart-w4 | base | 0.50 | 0.00 | 45.1 | 16.0 | 9 | 4.93 | 0.30 | 360 | 0 |
| heart-w4 | point 1 | 4.00 | 3.50 | 71.1 | 13.4 | 20 | 4.97 | 0.30 | 419 | 0 |
| heart-w4 | point corner | 3.90 | 3.41 | 70.5 | 13.4 | 13 | 4.94 | 0.30 | 416 | 0 |
| heart-w4 | point run | 4.00 | 3.50 | 67.7 | 14.2 | 15 | 4.91 | 0.30 | 404 | 0 |
| heart-w4 | C | 4.00 | 3.75 | 48.8 | 59.9 | 15 | 7.20 | 0.40 | 541 | 0 |
| drop-w1.5 | base | 0.51 | 0.00 | 45.6 | 12.7 | 10 | 3.32 | 0.32 | 234 | 0 |
| drop-w1.5 | point 1 | 1.50 | 1.00 | 48.6 | 12.3 | 11 | 2.51 | 0.30 | 254 | 0 |
| drop-w1.5 | point corner | 1.40 | 0.90 | 47.5 | 11.3 | 12 | 2.51 | 0.30 | 254 | 0 |
| drop-w1.5 | point run | 1.50 | 1.00 | 47.1 | 13.1 | 15 | 2.51 | 0.30 | 249 | 0 |
| drop-w1.5 | C | 1.40 | 0.97 | 28.6 | 26.6 | 12 | 3.20 | 0.40 | 258 | 0 |
| drop-w2.4 | base | 0.51 | 0.00 | 44.0 | 12.9 | 13 | 4.02 | 0.22 | 256 | 0 |
| drop-w2.4 | point 1 | 2.40 | 1.90 | 49.2 | 12.7 | 14 | 3.35 | 0.30 | 300 | 0 |
| drop-w2.4 | point corner | 2.20 | 1.70 | 49.7 | 14.7 | 12 | 3.35 | 0.30 | 298 | 0 |
| drop-w2.4 | point run | 2.40 | 1.90 | 48.3 | 13.7 | 12 | 3.35 | 0.30 | 295 | 0 |
| drop-w2.4 | C | 2.10 | 1.81 | 31.3 | 39.6 | 12 | 4.90 | 0.40 | 300 | 0 |
| drop-w4 | base | 0.49 | 0.00 | 41.7 | 14.7 | 14 | 6.58 | 0.22 | 266 | 0 |
| drop-w4 | point 1 | 4.00 | 3.50 | 55.3 | 14.5 | 11 | 4.92 | 0.30 | 331 | 0 |
| drop-w4 | point corner | 3.70 | 3.20 | 54.2 | 14.7 | 11 | 4.92 | 0.30 | 327 | 0 |
| drop-w4 | point run | 4.00 | 3.50 | 52.9 | 13.5 | 12 | 4.92 | 0.30 | 323 | 0 |
| drop-w4 | C | 3.80 | 3.50 | 35.7 | 59.2 | 20 | 7.80 | 0.22 | 387 | 0 |
| crescent-w1.5 | base | 0.50 | 0.00 | 110.9 | 13.2 | 9 | 2.53 | 0.30 | 571 | 0 |
| crescent-w1.5 | point 1 | 1.56 | 1.05 | 117.2 | 12.6 | 11 | 2.53 | 0.30 | 605 | 0 |
| crescent-w1.5 | point corner | 1.40 | 0.90 | 114.3 | 12.4 | 13 | 2.53 | 0.30 | 600 | 0 |
| crescent-w1.5 | point run | 1.55 | 1.05 | 114.5 | 13.2 | 13 | 2.53 | 0.30 | 587 | 0 |
| crescent-w1.5 | C | 1.35 | 1.05 | 66.7 | 28.3 | 14 | 3.22 | 0.40 | 593 | 0 |
| crescent-w2.4 | base | 0.50 | 0.00 | 103.0 | 14.0 | 10 | 3.33 | 0.30 | 607 | 0 |
| crescent-w2.4 | point 1 | 2.53 | 2.02 | 114.0 | 14.4 | 15 | 3.58 | 0.30 | 634 | 0 |
| crescent-w2.4 | point corner | 2.26 | 1.76 | 112.6 | 13.7 | 13 | 3.61 | 0.22 | 627 | 0 |
| crescent-w2.4 | point run | 2.48 | 1.98 | 110.8 | 14.5 | 15 | 3.54 | 0.30 | 620 | 0 |
| crescent-w2.4 | C | 2.27 | 1.97 | 67.7 | 37.2 | 10 | 4.96 | 0.30 | 626 | 0 |
| crescent-w4 | base | 0.50 | 0.00 | 91.3 | 14.0 | 11 | 4.92 | 0.32 | 585 | 0 |
| crescent-w4 | point 1 | 4.22 | 3.72 | 114.7 | 13.4 | 13 | 5.78 | 0.28 | 650 | 0 |
| crescent-w4 | point corner | 3.81 | 3.31 | 112.1 | 14.3 | 13 | 5.72 | 0.22 | 644 | 0 |
| crescent-w4 | point run | 4.03 | 3.53 | 110.9 | 13.3 | 11 | 5.75 | 0.30 | 633 | 0 |
| crescent-w4 | C | 3.63 | 3.38 | 75.9 | 58.2 | 18 | 7.76 | 0.32 | 853 | 0 |
| vee-w1.5 | base | 0.50 | 0.00 | 22.2 | 12.9 | 7 | 2.45 | 0.20 | 143 | 0 |
| vee-w1.5 | point 1 | 1.50 | 1.01 | 25.3 | 12.1 | 8 | 2.45 | 0.20 | 159 | 0 |
| vee-w1.5 | point corner | 1.40 | 0.91 | 24.3 | 11.6 | 8 | 2.45 | 0.30 | 158 | 0 |
| vee-w1.5 | point run | 1.50 | 1.01 | 23.9 | 11.8 | 8 | 2.45 | 0.32 | 154 | 0 |
| vee-w1.5 | C | 1.45 | 1.20 | 14.3 | 27.0 | 9 | 3.20 | 0.20 | 147 | 0 |
| vee-w2.4 | base | 0.50 | 0.00 | 19.8 | 14.0 | 8 | 3.26 | 0.30 | 153 | 0 |
| vee-w2.4 | point 1 | 2.45 | 1.95 | 25.3 | 11.8 | 12 | 3.26 | 0.30 | 183 | 0 |
| vee-w2.4 | point corner | 2.25 | 1.75 | 24.7 | 12.6 | 10 | 3.26 | 0.30 | 179 | 0 |
| vee-w2.4 | point run | 2.45 | 1.95 | 24.3 | 13.2 | 9 | 3.26 | 0.30 | 174 | 0 |
| vee-w2.4 | C | 2.20 | 1.91 | 15.9 | 39.2 | 9 | 5.00 | 0.41 | 169 | 0 |
| vee-w4 | base | 0.49 | 0.00 | 15.7 | 13.7 | 8 | 4.88 | 0.22 | 158 | 0 |
| vee-w4 | point 1 | 4.00 | 3.50 | 29.0 | 12.8 | 12 | 4.87 | 0.22 | 205 | 0 |
| vee-w4 | point corner | 3.70 | 3.21 | 28.4 | 13.9 | 8 | 4.88 | 0.22 | 203 | 0 |
| vee-w4 | point run | 4.00 | 3.51 | 27.5 | 13.4 | 11 | 4.85 | 0.22 | 200 | 0 |
| vee-w4 | C | 3.45 | 3.18 | 18.8 | 54.5 | 12 | 6.95 | 0.41 | 221 | 0 |

| sample | way | past stroke (limit 4) mm | net of pull mm | thread outside the stroke mm2 | thread mm/mm2 | holes/mm2 | longest mm | shortest mm | stitches | jumps |
|---|---|---|---|---|---|---|---|---|---|---|
| square-w1.5 | mitre | 0.45 | 0.00 | 61.0 | 10.8 | 14 | 2.40 | 0.30 | 342 | 0 |
| square-w1.5 | square | 0.46 | 0.00 | 61.8 | 10.8 | 9 | 2.40 | 0.30 | 321 | 0 |
| square-w1.5 | angle | 0.46 | 0.00 | 61.8 | 10.8 | 9 | 2.40 | 0.30 | 321 | 0 |
| square-w2.4 | mitre | 0.45 | 0.00 | 61.3 | 11.6 | 18 | 3.22 | 0.22 | 404 | 0 |
| square-w2.4 | square | 0.45 | 0.00 | 60.9 | 12.9 | 14 | 3.22 | 0.30 | 347 | 0 |
| square-w2.4 | angle | 0.45 | 0.00 | 60.9 | 12.9 | 14 | 3.22 | 0.30 | 347 | 0 |
| square-w4 | mitre | 0.45 | 0.00 | 61.1 | 11.5 | 20 | 4.82 | 0.22 | 448 | 0 |
| square-w4 | square | 0.45 | 0.00 | 58.4 | 13.0 | 14 | 4.82 | 0.30 | 355 | 0 |
| square-w4 | angle | 0.45 | 0.00 | 58.4 | 13.0 | 14 | 4.82 | 0.30 | 355 | 0 |
| triangle-w1.5 | mitre | 0.50 | 0.00 | 52.2 | 11.3 | 11 | 2.34 | 0.30 | 309 | 0 |
| triangle-w1.5 | square | 0.50 | 0.00 | 50.3 | 9.6 | 9 | 2.34 | 0.28 | 286 | 0 |
| triangle-w1.5 | angle | 0.50 | 0.00 | 52.2 | 11.3 | 11 | 2.34 | 0.30 | 309 | 0 |
| triangle-w2.4 | mitre | 0.49 | 0.00 | 51.8 | 11.5 | 18 | 3.28 | 0.22 | 366 | 0 |
| triangle-w2.4 | square | 0.47 | 0.00 | 49.8 | 11.4 | 13 | 3.28 | 0.22 | 321 | 0 |
| triangle-w2.4 | angle | 0.49 | 0.00 | 51.8 | 11.5 | 18 | 3.28 | 0.22 | 366 | 0 |
| triangle-w4 | mitre | 0.49 | 0.00 | 51.3 | 12.2 | 18 | 4.88 | 0.22 | 413 | 0 |
| triangle-w4 | square | 0.50 | 0.00 | 48.0 | 11.3 | 14 | 4.88 | 0.28 | 363 | 2 |
| triangle-w4 | angle | 0.49 | 0.00 | 51.3 | 12.2 | 18 | 4.88 | 0.22 | 413 | 0 |
| diamond-w1.5 | mitre | 0.47 | 0.00 | 38.4 | 12.5 | 12 | 2.90 | 0.32 | 264 | 0 |
| diamond-w1.5 | square | 0.50 | 0.00 | 37.5 | 10.6 | 9 | 3.01 | 0.22 | 237 | 0 |
| diamond-w1.5 | angle | 0.47 | 0.00 | 38.4 | 12.5 | 12 | 2.90 | 0.32 | 264 | 0 |
| diamond-w2.4 | mitre | 0.49 | 0.00 | 37.7 | 13.5 | 19 | 3.31 | 0.30 | 326 | 0 |
| diamond-w2.4 | square | 0.50 | 0.00 | 37.4 | 13.2 | 11 | 3.31 | 0.22 | 287 | 0 |
| diamond-w2.4 | angle | 0.49 | 0.00 | 37.7 | 13.5 | 19 | 3.31 | 0.30 | 326 | 0 |
| diamond-w4 | mitre | 0.50 | 0.00 | 23.0 | 16.1 | 13 | 11.49 | 0.22 | 245 | 0 |
| diamond-w4 | square | 0.49 | 0.00 | 34.9 | 14.0 | 15 | 8.71 | 0.22 | 288 | 0 |
| diamond-w4 | angle | 0.50 | 0.00 | 23.0 | 16.1 | 13 | 11.49 | 0.22 | 245 | 0 |
| star-w1.5 | mitre | 0.50 | 0.00 | 61.9 | 13.2 | 12 | 2.43 | 0.30 | 500 | 0 |
| star-w1.5 | square | 0.50 | 0.00 | 57.6 | 11.4 | 8 | 2.59 | 0.20 | 408 | 0 |
| star-w1.5 | angle | 0.50 | 0.00 | 60.7 | 13.2 | 12 | 2.59 | 0.22 | 475 | 0 |
| star-w2.4 | mitre | 0.49 | 0.00 | 63.1 | 14.0 | 17 | 3.31 | 0.22 | 674 | 0 |
| star-w2.4 | square | 0.50 | 0.00 | 56.8 | 12.7 | 13 | 3.48 | 0.28 | 561 | 0 |
| star-w2.4 | angle | 0.49 | 0.00 | 60.7 | 13.3 | 17 | 3.40 | 0.30 | 638 | 0 |
| star-w4 | mitre | 0.51 | 0.00 | 64.4 | 13.9 | 19 | 4.53 | 0.20 | 858 | 0 |
| star-w4 | square | 0.49 | 0.00 | 59.8 | 14.3 | 14 | 5.06 | 0.22 | 659 | 0 |
| star-w4 | angle | 0.43 | 0.00 | 32.3 | 17.1 | 11 | 11.98 | 0.28 | 299 | 0 |

Read:
- The cap: net of pull, `SC_X_POINT=1` reaches 0.67-0.93 stroke widths (heart 1.00 / 2.01 / 3.50 mm at 1.5 / 2.4 /
  4), C 0.65-0.94 (heart 1.30 / 2.25 / 3.75, vee 1.20 / 1.91 / 3.18), `corner` 0.60-0.85, always the shortest.
  `1` lies within C's range net of pull, sample by sample within -0.30 to +0.34 mm of it; `corner` falls short of
  C on the heart by 0.31-0.35 mm. The cap stays one width past the bevel (`1`).
- The run to the tip: needle holes in 1 mm2 for 1 / run: heart 14 / 16, 11 / 15, 20 / 15; drop 11 / 15, 14 / 12,
  11 / 12; crescent 11 / 13, 15 / 15, 13 / 11; vee 8 / 8, 12 / 9, 12 / 11. No steady gain: the tip's count moves
  by up to 5 between points that differ by fractions of a millimetre (where the 1 mm cells fall), more than
  either way changes it. Shortest stitch 0.30-0.32 (vee 4 mm 0.22, as base). Look: a single thread pokes out
  past the satin at the tip (realistic preview, heart 4 mm). Not worth it on these numbers.
- The join by angle: right angles sew as square (square outline holes 9 / 14 / 14 against mitre 14 / 18 / 20);
  the triangle (60 deg) and diamond (30 deg) as mitre, unchanged; the star mixes mitre tips with square inner
  corners: holes as mitre (12 / 17), and at 4 mm it gives up ("cut": a square cut on the star's short sides
  does not meet both rails) and sews base's ring column (longest stitch 11.98 mm). Square everywhere has the
  fewest holes on every sample (star 8 / 13 / 14).
- Pictures: `/home/claude/work/notes/x-point-work/pics/tips-<heart|drop|crescent|vee>-w<1.5|2.4|4>.png` (base |
  point 1 | point corner | point run | C) and `pics/joins-<square|triangle|diamond|star>-w2.4.png` (mitre |
  square | angle).

## Status

- Parts 1, 2 and 3 and the lead's follow-ups done (tables above). Not done: a coded diagnostic where a point or
  a side gives up (today only `SC_X_DUMP` says it, and the ring sews base); the crescent's stitches by the turn
  onto the divider (5.78 mm at 4 mm); holes at a 4 mm tip; the star's join by angle at 4 mm; no sew-out.

## How to run (x/point)

Build `cargo build -p stitchcraft-cli --bin stitch` with the machine's settings, target
`/home/claude/work/targets/x-point`. In `/home/claude/work/notes/x-point-work/`: `python3 point.py run pics`
(part 1), `python3 thin2.py run pics` (part 2), `python3 letters3.py` (part 3; `bin/stitch-base` is the x/fixes
build, "before").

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

## Measures

Thread drawn 0.4 mm wide over the decoded DST (0.1 mm grid). Sewn width: the thread's band edge to edge, the
cuts within a short window along the stroke laid together, median of the cuts (stems: 5 heights each; thin
strokes: every 1 mm, away from ends and corners). A column sewn exactly to a drawn width W reads about W + 0.4.
Thread mm/mm2 and holes/mm2: worst of 25 placements of 1 mm cells. Thickest: `stitch inspect` (one reading;
the rules file's spread is 0.16 fills at the median, 0.30 at the 90th percentile). Jumps: moves after the first
stitch. Counters (part 1): bare area inside each hole of a, p, d, o, outline against sewn. The outline of the
text is set again from the font file (advances only) and laid on the thread where they overlap most (checked by
eye on `out/*-diagram.png`).

## Part 1: M15.26, small letters' columns (`Camp Elk fjord`)

Stems: outline width -> sewn width (thread 0.4 mm), mm. Counters: bare area of the hole, outline -> sewn, mm2 (a, p, d, o).

| face | caps mm | way | E stem | l stem | d stem | stitches | jumps | thickest (inspect) | thread mm/mm2 | counters a / p / d / o |
|---|---|---|---|---|---|---|---|---|---|---|
| sans | 5 | base | 0.65 -> 1.22 | 0.65 -> 1.22 | 0.66 -> 1.22 | 673 | 9 | 2.33 | 9.8 | 6.22 -> 4.87 / 6.23 -> 4.77 / 6.21 -> 4.80 / 6.22 -> 4.89 |
| sans | 5 | wider 0.1 | 0.65 -> 1.42 | 0.65 -> 1.42 | 0.66 -> 1.22 | 674 | 9 | 2.44 | 11.0 | 6.22 -> 4.88 / 6.23 -> 4.77 / 6.21 -> 4.81 / 6.22 -> 4.89 |
| sans | 5 | wider 0.2 | 0.65 -> 1.52 | 0.65 -> 1.42 | 0.66 -> 1.32 | 676 | 9 | 2.26 | 11.4 | 6.22 -> 4.88 / 6.23 -> 4.77 / 6.21 -> 4.81 / 6.22 -> 4.90 |
| sans | 5 | underlay | 0.65 -> 1.22 | 0.65 -> 1.22 | 0.66 -> 1.22 | 714 | 6 | 2.44 | 10.5 | 6.22 -> 4.73 / 6.23 -> 4.68 / 6.21 -> 4.80 / 6.22 -> 4.76 |
| sans | 5 | wider 0.2 + underlay | 0.65 -> 1.58 | 0.65 -> 1.42 | 0.66 -> 1.32 | 717 | 6 | 2.26 | 10.8 | 6.22 -> 4.75 / 6.23 -> 4.68 / 6.21 -> 4.80 / 6.22 -> 4.76 |
| sans | 6 | base | 0.78 -> 1.44 | 0.78 -> 1.32 | 0.79 -> 1.22 | 798 | 10 | 2.30 | 11.7 | 8.96 -> 7.10 / 8.97 -> 7.10 / 8.95 -> 7.12 / 8.96 -> 7.10 |
| sans | 6 | wider 0.1 | 0.78 -> 1.52 | 0.78 -> 1.52 | 0.79 -> 1.32 | 798 | 10 | 2.64 | 11.7 | 8.96 -> 7.09 / 8.97 -> 7.09 / 8.95 -> 7.12 / 8.96 -> 7.09 |
| sans | 6 | wider 0.2 | 0.78 -> 1.64 | 0.78 -> 1.52 | 0.79 -> 1.32 | 800 | 10 | 2.68 | 11.7 | 8.96 -> 7.08 / 8.97 -> 7.11 / 8.95 -> 7.13 / 8.96 -> 7.11 |
| sans | 6 | underlay | 0.78 -> 1.42 | 0.78 -> 1.32 | 0.79 -> 1.22 | 904 | 10 | 2.73 | 12.3 | 8.96 -> 7.14 / 8.97 -> 7.21 / 8.95 -> 7.12 / 8.96 -> 7.14 |
| sans | 6 | wider 0.2 + underlay | 0.78 -> 1.64 | 0.78 -> 1.52 | 0.79 -> 1.32 | 879 | 9 | 2.72 | 12.0 | 8.96 -> 6.91 / 8.97 -> 7.20 / 8.95 -> 7.12 / 8.96 -> 7.15 |
| sans | 8 | base | 1.04 -> 1.62 | 1.04 -> 1.72 | 1.06 -> 1.54 | 1010 | 10 | 2.50 | 10.6 | 15.93 -> 13.67 / 15.95 -> 13.64 / 15.90 -> 13.46 / 15.93 -> 13.65 |
| sans | 8 | wider 0.1 | 1.04 -> 1.82 | 1.04 -> 1.74 | 1.06 -> 1.62 | 1010 | 10 | 2.58 | 10.6 | 15.93 -> 13.67 / 15.95 -> 13.62 / 15.90 -> 13.45 / 15.93 -> 13.63 |
| sans | 8 | wider 0.2 | 1.04 -> 1.82 | 1.04 -> 1.94 | 1.06 -> 1.62 | 1010 | 10 | 2.55 | 10.8 | 15.93 -> 13.68 / 15.95 -> 13.62 / 15.90 -> 13.45 / 15.93 -> 13.64 |
| sans | 8 | underlay | 1.04 -> 1.62 | 1.04 -> 1.74 | 1.06 -> 1.52 | 1127 | 11 | 2.80 | 12.2 | 15.93 -> 13.65 / 15.95 -> 13.65 / 15.90 -> 13.46 / 15.93 -> 13.53 |
| sans | 8 | wider 0.2 + underlay | 1.04 -> 1.82 | 1.04 -> 1.92 | 1.06 -> 1.64 | 1126 | 11 | 3.02 | 12.6 | 15.93 -> 13.67 / 15.95 -> 13.63 / 15.90 -> 13.46 / 15.93 -> 13.52 |
| serif | 5 | base | 0.72 -> 0.40 | 0.62 -> 0.44 | 0.62 -> 0.52 | 275 | 8 | 1.54 | 7.7 | 1.72 -> 1.40 / 4.46 -> 4.17 / 4.93 -> 4.58 / 4.61 -> 4.40 |
| serif | 5 | wider 0.1 | 0.72 -> 0.40 | 0.62 -> 0.44 | 0.62 -> 0.52 | 275 | 8 | 1.54 | 7.7 | 1.72 -> 1.40 / 4.46 -> 4.17 / 4.93 -> 4.58 / 4.61 -> 4.40 |
| serif | 5 | wider 0.2 | 0.72 -> 0.40 | 0.62 -> 0.44 | 0.62 -> 0.52 | 275 | 8 | 1.54 | 7.7 | 1.72 -> 1.40 / 4.46 -> 4.17 / 4.93 -> 4.58 / 4.61 -> 4.40 |
| serif | 5 | underlay | 0.72 -> 0.40 | 0.62 -> 0.44 | 0.62 -> 0.52 | 275 | 8 | 1.54 | 7.7 | 1.72 -> 1.40 / 4.46 -> 4.17 / 4.93 -> 4.58 / 4.61 -> 4.40 |
| serif | 5 | wider 0.2 + underlay | 0.72 -> 0.40 | 0.62 -> 0.44 | 0.62 -> 0.52 | 275 | 8 | 1.54 | 7.7 | 1.72 -> 1.40 / 4.46 -> 4.17 / 4.93 -> 4.58 / 4.61 -> 4.40 |
| serif | 6 | base | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 571 | 10 | 2.11 | 7.8 | 2.47 -> 2.33 / 6.43 -> 6.28 / 7.10 -> 6.80 / 6.63 -> 6.49 |
| serif | 6 | wider 0.1 | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 571 | 10 | 2.11 | 7.8 | 2.47 -> 2.33 / 6.43 -> 6.28 / 7.10 -> 6.80 / 6.63 -> 6.49 |
| serif | 6 | wider 0.2 | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 571 | 10 | 2.11 | 7.8 | 2.47 -> 2.33 / 6.43 -> 6.28 / 7.10 -> 6.80 / 6.63 -> 6.49 |
| serif | 6 | underlay | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 571 | 10 | 2.11 | 7.8 | 2.47 -> 2.33 / 6.43 -> 6.28 / 7.10 -> 6.80 / 6.63 -> 6.49 |
| serif | 6 | wider 0.2 + underlay | 0.86 -> 0.42 | 0.74 -> 0.42 | 0.74 -> 0.60 | 571 | 10 | 2.11 | 7.8 | 2.47 -> 2.33 / 6.43 -> 6.28 / 7.10 -> 6.80 / 6.63 -> 6.49 |
| serif | 8 | base | 1.15 -> 1.72 | 0.99 -> 1.64 | 0.99 -> 1.52 | 1207 | 9 | 2.56 | 10.9 | 4.39 -> 3.22 / 11.42 -> 9.62 / 12.62 -> 10.57 / 11.79 -> 9.71 |
| serif | 8 | wider 0.1 | 1.15 -> 1.92 | 0.99 -> 1.74 | 0.99 -> 1.52 | 1211 | 9 | 2.89 | 11.4 | 4.39 -> 3.10 / 11.42 -> 9.35 / 12.62 -> 10.59 / 11.79 -> 10.05 |
| serif | 8 | wider 0.2 | 1.15 -> 2.02 | 0.99 -> 1.84 | 0.99 -> 1.60 | 1206 | 8 | 2.85 | 11.5 | 4.39 -> 3.10 / 11.42 -> 9.48 / 12.62 -> 10.62 / 11.79 -> 9.94 |
| serif | 8 | underlay | 1.15 -> 1.72 | 0.99 -> 1.64 | 0.99 -> 1.52 | 1311 | 14 | 3.06 | 13.0 | 4.39 -> 3.22 / 11.42 -> 9.55 / 12.62 -> 10.56 / 11.79 -> 9.68 |
| serif | 8 | wider 0.2 + underlay | 1.15 -> 2.02 | 0.99 -> 1.84 | 0.99 -> 1.60 | 1287 | 18 | 2.53 | 11.6 | 4.39 -> 3.10 / 11.42 -> 9.39 / 12.62 -> 10.60 / 11.79 -> 9.96 |

Read:
- Sans 5 mm base stems read 1.22 (about 0.8 mm of stitch, as the lead measured). Wider 0.2 reads 1.32 to 1.52,
  wider 0.1 1.22 to 1.42 (the 0.1 mm grid makes 0.1 hard to read). Underlay alone does not widen.
- Serif at 5 AND 6 mm sews as runs (the text's median stroke rule), so no switch reaches it there; only serif
  8 mm moves.
- No counter closes: the bare area of a, p, d, o moves by 0.3 mm2 at most (serif 8 a: 3.22 to 3.10, wider).
- Thickest against base, beyond the 0.30 spread: sans 6 wider 0.1 / 0.2 +0.34 / +0.38, underlay +0.43; sans 8
  wider 0.2 + underlay +0.52; serif 8 wider 0.1 +0.33, underlay +0.50. Not cured, as the brief says.
- Underlay costs 6 to 14 % more stitches and changes the route: serif 8 jumps 9 to 14 (18 with wider 0.2);
  sans 5 jumps 9 to 6.
- Pictures (realistic preview, --scale 8, base left of each variant): `/home/claude/work/notes/x-narrow-work/pics/letters-5mm.png`,
  `letters-6mm.png`, `letters-8mm.png`.

## Part 2: M13.91, a stroke about 1 mm wide (`SC_X_THIN=column`)

| sample | way | drawn mm | sewn mm | bare % | past stroke mm | thread mm/mm2 | holes/mm2 | shortest mm | longest mm | stitches | moves |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ring-w0.6 | base | 0.6 | 0.48 | 36.8 | 0.00 | 5.6 | 12 | 0.32 | 2.35 | 57 | 0 |
| ring-w0.6 | column | 0.6 | 1.22 | 1.5 | 0.15 | 6.9 | 14 | 0.30 | 1.04 | 154 | 0 |
| ring-w0.8 | base | 0.8 | 0.48 | 48.5 | 0.00 | 5.6 | 12 | 0.32 | 2.35 | 57 | 0 |
| ring-w0.8 | column | 0.8 | 1.43 | 2.8 | 0.15 | 7.1 | 10 | 0.30 | 1.24 | 154 | 0 |
| ring-w1.0 | base | 1.0 | 0.48 | 58.7 | 0.00 | 5.6 | 12 | 0.32 | 2.35 | 57 | 0 |
| ring-w1.0 | column | 1.0 | 1.64 | 4.1 | 0.14 | 8.4 | 10 | 0.30 | 1.43 | 152 | 0 |
| ring-w1.2 | base | 1.2 | 2.44 | 0.4 | 0.45 | 9.5 | 8 | 0.30 | 2.97 | 196 | 0 |
| ring-w1.2 | column | 1.2 | 1.88 | 5.3 | 0.17 | 5.8 | 7 | 0.30 | 1.64 | 148 | 0 |
| ring-w1.5 | base | 1.5 | 2.76 | 0.9 | 0.45 | 10.1 | 7 | 0.30 | 2.97 | 196 | 0 |
| ring-w1.5 | column | 1.5 | 2.24 | 3.2 | 0.19 | 6.6 | 8 | 0.30 | 1.94 | 166 | 0 |
| bar-w0.6 | base | 0.6 | 0.42 | 32.0 | 0.00 | 4.2 | 6 | 0.30 | 2.50 | 33 | 0 |
| bar-w0.6 | column | 0.6 | 1.20 | 0.2 | 0.10 | 4.7 | 8 | 0.30 | 0.94 | 90 | 0 |
| bar-w0.8 | base | 0.8 | 0.42 | 50.0 | 0.00 | 4.2 | 6 | 0.30 | 2.50 | 33 | 0 |
| bar-w0.8 | column | 0.8 | 1.42 | 1.2 | 0.10 | 5.0 | 6 | 0.30 | 1.12 | 90 | 0 |
| bar-w1.0 | base | 1.0 | 0.42 | 58.5 | 0.00 | 4.2 | 6 | 0.30 | 2.50 | 33 | 0 |
| bar-w1.0 | column | 1.0 | 1.62 | 1.8 | 0.10 | 5.4 | 6 | 0.30 | 1.30 | 90 | 0 |
| bar-w1.2 | base | 1.2 | 2.42 | 0.0 | 0.39 | 8.3 | 7 | 0.30 | 2.90 | 118 | 0 |
| bar-w1.2 | column | 1.2 | 1.82 | 1.2 | 0.10 | 4.9 | 6 | 0.30 | 1.49 | 90 | 0 |
| bar-w1.5 | base | 1.5 | 2.72 | 0.0 | 0.44 | 8.2 | 7 | 0.30 | 2.90 | 118 | 0 |
| bar-w1.5 | column | 1.5 | 2.22 | 0.7 | 0.15 | 5.9 | 7 | 0.30 | 1.87 | 102 | 0 |
| s-w0.6 | base | 0.6 | 0.48 | 41.7 | 0.00 | 4.4 | 6 | 0.32 | 2.34 | 57 | 0 |
| s-w0.6 | column | 0.6 | 1.22 | 2.2 | 0.16 | 5.1 | 9 | 0.30 | 1.04 | 152 | 0 |
| s-w0.8 | base | 0.8 | 0.48 | 51.4 | 0.00 | 4.4 | 6 | 0.32 | 2.34 | 57 | 0 |
| s-w0.8 | column | 0.8 | 1.44 | 4.0 | 0.15 | 6.9 | 8 | 0.30 | 1.25 | 150 | 0 |
| s-w1.0 | base | 1.0 | 0.48 | 60.8 | 0.00 | 4.4 | 6 | 0.32 | 2.34 | 57 | 0 |
| s-w1.0 | column | 1.0 | 1.63 | 5.6 | 0.15 | 5.6 | 7 | 0.30 | 1.44 | 148 | 0 |
| s-w1.2 | base | 1.2 | 2.44 | 0.9 | 0.44 | 8.0 | 8 | 0.30 | 2.50 | 202 | 0 |
| s-w1.2 | column | 1.2 | 1.88 | 6.0 | 0.17 | 6.4 | 7 | 0.30 | 1.64 | 152 | 0 |
| s-w1.5 | base | 1.5 | 2.74 | 1.3 | 0.44 | 9.1 | 8 | 0.30 | 2.50 | 208 | 0 |
| s-w1.5 | column | 1.5 | 2.24 | 3.6 | 0.20 | 7.4 | 8 | 0.30 | 1.94 | 176 | 0 |
| square-w0.6 | base | 0.6 | 0.42 | 29.4 | 0.00 | 8.5 | 12 | 0.30 | 2.40 | 81 | 0 |
| square-w0.6 | column | 0.6 | 1.22 | 1.7 | 0.10 | 6.5 | 14 | 0.30 | 1.30 | 226 | 0 |
| square-w0.8 | base | 0.8 | 0.42 | 47.1 | 0.00 | 8.5 | 12 | 0.30 | 2.40 | 81 | 0 |
| square-w0.8 | column | 0.8 | 1.42 | 2.5 | 0.10 | 6.6 | 9 | 0.30 | 1.58 | 228 | 0 |
| square-w1.0 | base | 1.0 | 0.42 | 57.7 | 0.00 | 8.5 | 12 | 0.30 | 2.40 | 81 | 0 |
| square-w1.0 | column | 1.0 | 1.62 | 3.5 | 0.10 | 8.7 | 10 | 0.30 | 1.77 | 232 | 0 |
| square-w1.2 | base | 1.2 | 2.43 | 0.7 | 0.41 | 10.3 | 9 | 0.30 | 2.80 | 312 | 0 |
| square-w1.2 | column | 1.2 | 1.83 | 2.9 | 0.13 | 7.4 | 8 | 0.30 | 2.13 | 234 | 0 |
| square-w1.5 | base | 1.5 | 2.72 | 0.8 | 0.44 | 12.3 | 11 | 0.30 | 2.91 | 316 | 0 |
| square-w1.5 | column | 1.5 | 2.23 | 1.9 | 0.20 | 8.7 | 9 | 0.30 | 2.62 | 268 | 0 |

Read:
- At 0.6 to 1.0 mm base runs (tripled) and leaves 29 to 62 % bare; the column leaves 0.2 to 5.6 % bare and sews
  1.20 to 1.64 (drawn + 2 x 0.1 pull + the thread), reaching 0.10 to 0.16 mm past the stroke.
- At 1.2 and 1.5 mm base's column (0.4 mm pull, centre walk) reads 2.26 to 2.76 and reaches 0.39 to 0.45 past;
  the switch reads 1.82 to 2.24 and 0.10 to 0.20 past, with less thread (ring 1.2: 9.5 to 5.8 mm/mm2), its
  stitches up to 1.94 mm instead of 2.97 (square 1.5: 2.62 at the corner).
- Thread at 0.6 to 1.0 mm: ring 5.6 to 6.9-8.4, bar 4.2 to 4.7-5.4, S 4.4 to 5.1-6.9, square 8.5 to 6.5-8.7.
  Holes in 1 mm2 up to 14 (ring and square at 0.6) from 12.
- Stitches: 2.6 to 2.9 times the tripled run's. No jumps either way.
- Nothing else moves: the ten shapes of x/letters-stack and `conformance/fixtures/vectorcraft/traced-badge.vectorcraft`
  sew the same stitches (decoded DST digest) with all three switches on (`/home/claude/work/notes/x-narrow-work/others.log`); none of them has
  an automatic stroke from 0.6 to 1.5 mm.
- Pictures: `/home/claude/work/notes/x-narrow-work/pics/thin-zoom-<ring|bar|s|square>.png` (5 mm window, 60 px/mm, outline over the thread),
  `thin-real-<kind>.png` (realistic preview, --scale 8), `thin-<kind>.png` (whole sample, 24 px/mm).

## Found on the way (not fixed)

- `generate::too_narrow` (`REQ-SAT-015`, `SC-W0212`) sews any satin column drawn as one centre line no wider than
  `min_satin_stroke_width_mm` as a run. A column made by digitizing from a centre line at 1 mm or less is
  therefore turned back into a run (first run of part 2: 25 stitches, a single run). The switch draws the column
  by its rails, as a glyph's column already is.
- `SC_X_STEM_WIDER` is added after the room kept between strokes (`REQ-FONT-061`), so it can eat into that room.

## Not done

- Thickness read once per plan, not over pinned placements.
- No second way for part 2 (2 lines side by side): the column already covers the stroke; not tried.
- No sew-out. No requirements, docs, goldens or pull request (EXPERIMENT lane).

## How to rerun

`cd /home/claude/work/notes/x-narrow-work && python3 letters.py && python3 thin.py && python3 thin.py pics &&
python3 others.py`.
