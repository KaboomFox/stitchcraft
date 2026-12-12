# HANDOFF: x/corners (EXPERIMENT lane, never merged)

How the corners of stroked outlines sew, and what a very thin stroke sews as. Cut from x/small-letters
(3a205615), called "base": with no `SC_X_` switch set it sews as base (checked: every sample's stitches equal).

## How to run

- Switches, all read in `crates/stitchcraft-engine/src/auto/x_corners.rs`:
  - `SC_X_DUMP`: each automatic stroke's column writes its centre line, rails and rungs to stderr as
    `XDUMP {json}`, and `XSIDES gave up: why` when a column per side could not be made.
  - `SC_X_BEVEL`: a miter past its limit is a plain bevel (`normalize/offset/generator.rs`, `miter`).
  - `SC_X_CORNERS=mitre|square`: a stroke whose line turns more than 60 degrees sews a column per side
    between those corners (`x_corners::sides`, hooked in `auto::columns`). A closed outline needs 2 such
    corners or more; an open line is cut at its corners too (base already mitres open lines, REQ-AUTO-178).
- Build `cargo build -p stitchcraft-cli --bin stitch` with the machine's settings. Samples (invented drawings:
  star, heart, triangle, square, hexagon, drop, a five-stroke chevron at 1.5, 2.4, 4 mm; rings and bars at
  0.8 to 1.0 mm; the ten shapes of x/letters-stack; V W M N A k 4 of 2 faces at 16 mm) are written, planned,
  measured and drawn by a script kept in the notes folder, not in the repository. The SVGs carry an origin
  command at the drawing's middle so the outline lines up with the stitches.
- Measures: stitches; moves (jumps); how far the thread's centre reaches past what an SVG renderer paints
  (a miter past its limit bevelled); bare stroke (thread drawn 0.4 mm wide); most thread in any 1 mm2 and most
  needle holes in 1 mm2, the worst of 25 placements of the cells; longest stitch.

## (a) The heart's spur and tail: a fault, fixed by `SC_X_BEVEL`

Dumped rails (`SC_X_DUMP`): the heart's line turns 172 degrees at its lower point (and as much at the notch,
where its closed path starts). The miter there would reach 15 half widths, past the limit of 4. The column's
rails are made as GEOS offsets them (as Ink/Stitch reads it): a miter past its limit is cut square at 4 half
widths, so a rail runs 4.8 mm (4 x 1.2) past the corner and back: the tail below the point and the slot of the
inner rail down into the notch. An SVG renderer bevels such a corner, and so does this engine's own stroke area
(`auto::area`), so the column sews up to 4.8 mm past what is drawn. Fault, not style.
Fix (switch): a miter past its limit bevels. Heart past the outline 3.35 / 5.11 / 8.26 mm (base, at 1.5 /
2.4 / 4 mm) to 0.45 (the pull compensation, as every other sample), longest stitch 8.6 to 4.0 at 2.4 mm.
What else it touched: nothing measured. Every other outline, the chevron, the ten shapes and the 14 letters
sew stitch for stitch as base. It reaches every offset of a centre line, the satin columns drawn by hand too,
where it departs from Ink/Stitch: a proof would keep it to automatic strokes.

## (b) Corners: a column per side

Base sews a closed outline as one ring column (`satin::rails` from the centre line); `auto/corners.rs` is never
reached by strokes (it cuts an area's refused parts), and base's legs (`ends::mitred`) are for open lines only.
Mitre: both sides end on the corner's bisector and are squared there as a slanted end (`ends::squared`).
Square: the side coming in runs on to the outer edge of the side going out, which starts against the inner
edge of the side coming in. A corner whose miter is past its limit ends both sides square at the corner, as
the bevel paints it (the heart).
Results (tables below; pictures listed at the end):
- Both clean the tips (star, triangle, square): bare stroke 1 to 3 % to 0 %, longest stitch about halved
  (star 2.4 mm: 7.1 to 3.3; 4 mm: 11.9 to 4.7), no stitch past the outline more than base.
- Thickness, the first concern: most thread in 1 mm2 goes down or stays: star 16.7 to 12.8 (mitre) / 13.7
  (square) at 2.4 mm, square 14.5 to 11.6 / 12.9. Hexagon at 4 mm goes up, 14.1 to 16.9 with the mitre.
  C's corners measure 37 to 42; none here passes 17.
- Needle holes in 1 mm2 go up with the mitre: base 8 to 14, mitred 16 to 20 on the star, triangle and square
  at 2.4 and 4 mm (its squared rungs every 0.5 mm crowd into the corner). The square join stays at 9 to 14.
- Stitches: +10 to +160 % (star 4 mm 267 to 703 mitre, 625 square).
- The square join costs moves: 4 jumps on the star at 4 mm, 2 on the triangle, 1 on the chevron at 2.4 and
  4 mm, where the next side starts at the corner's inside after the last ended at its outside, and on the
  chevron at 4 mm sewn travel crosses the hole and the thread reaches 1.18 mm past the outline.
- The chevron mitred is base stitch for stitch (base already mitres open lines).
- One corner only (the drop): one column all round pairs its rails worse than the ring (2.4 mm: thread
  10.8 to 16.6, longest 6.0 to 11.8), so such a ring stays as base. The square join on one side cannot be
  made at all (its end runs over its own start).
- The hexagon turns exactly 60 degrees; rounding puts its corners past the bound, so it is cut too.
Not chosen: the mitre looks cleanest and has no moves, but holds more needle holes per mm2; the square join
has fewer holes and moves it would need a better order for. A sew-out should decide.

## (c) The thin stroke

A stroke sews as a running stitch when it is no wider than the design's narrowest satin stroke,
`min_satin_stroke_width_mm` (Ink/Stitch's design setting, default 1 mm, `DesignSettings::MIN_SATIN_STROKE_WIDTH`;
the rule `line` in `auto/rules.rs`, REQ-AUTO-002 and REQ-SAT-015): "no wider than", to the micrometre, so 1.0
runs and 1.1 is a satin. It is there because a satin column that narrow is too narrow to stitch across: its
stitches would be about 1 mm long between needle holes 0.4 mm apart along each side. The rule is unchanged.
Pictures and numbers: base (run) against a satin (the design setting set to 0.5 mm in the SVG's metadata).
The satin covers the stroke (bare 49 to 59 % to 0 %) but its stitches are as wide as the stroke plus 0.45 mm
pull compensation each side, so it sews about 1.7 to 1.9 mm wide; the run at 1 mm leaves 59 % bare and is a
12-sided polygon on a 12 mm ring (2.4 mm stitches).

## Tables


### outlines w1.5
| sample | way | stitches | moves | past outline mm | bare % | thread mm/mm2 | holes/mm2 | longest mm |
|---|---|---|---|---|---|---|---|---|
| star-w1.5 | base | 266 | 0 | 0.45 | 3.0 | 12.9 | 12 | 5.4 |
| star-w1.5 | bevel | 266 | 0 | 0.45 | 3.0 | 12.9 | 12 | 5.4 |
| star-w1.5 | mitre | 414 | 0 | 0.45 | 0.2 | 12.8 | 11 | 2.4 |
| star-w1.5 | square | 368 | 0 | 0.45 | 0.0 | 9.9 | 9 | 2.4 |
| heart-w1.5 | base | 288 | 0 | 3.35 | 0.9 | 14.1 | 15 | 6.0 |
| heart-w1.5 | bevel | 272 | 0 | 0.45 | 1.0 | 13.8 | 14 | 3.1 |
| heart-w1.5 | mitre | 280 | 0 | 0.45 | 0.8 | 14.2 | 10 | 2.4 |
| heart-w1.5 | square | 280 | 0 | 0.45 | 0.8 | 14.2 | 10 | 2.4 |
| triangle-w1.5 | base | 208 | 0 | 0.43 | 1.7 | 9.6 | 8 | 4.9 |
| triangle-w1.5 | bevel | 208 | 0 | 0.43 | 1.7 | 9.6 | 8 | 4.9 |
| triangle-w1.5 | mitre | 309 | 0 | 0.44 | 0.0 | 11.3 | 11 | 2.3 |
| triangle-w1.5 | square | 286 | 0 | 0.46 | 0.0 | 9.6 | 9 | 2.3 |
| square-w1.5 | base | 316 | 0 | 0.44 | 0.8 | 12.3 | 11 | 2.9 |
| square-w1.5 | bevel | 316 | 0 | 0.44 | 0.8 | 12.3 | 11 | 2.9 |
| square-w1.5 | mitre | 342 | 0 | 0.44 | 0.0 | 10.6 | 14 | 2.4 |
| square-w1.5 | square | 321 | 0 | 0.44 | 0.1 | 11.3 | 9 | 2.4 |
| hexagon-w1.5 | base | 272 | 0 | 0.45 | 0.8 | 10.3 | 9 | 2.7 |
| hexagon-w1.5 | bevel | 272 | 0 | 0.45 | 0.8 | 10.3 | 9 | 2.7 |
| hexagon-w1.5 | mitre | 284 | 0 | 0.44 | 0.4 | 9.9 | 14 | 2.6 |
| hexagon-w1.5 | square | 282 | 0 | 0.44 | 0.4 | 10.6 | 8 | 2.6 |
| drop-w1.5 | base | 224 | 0 | 0.44 | 1.0 | 9.1 | 8 | 4.5 |
| drop-w1.5 | bevel | 224 | 0 | 0.44 | 1.0 | 9.1 | 8 | 4.5 |
| drop-w1.5 | mitre | 224 | 0 | 0.44 | 1.0 | 9.1 | 8 | 4.5 |
| drop-w1.5 | square | 224 | 0 | 0.44 | 1.0 | 9.1 | 8 | 4.5 |

### outlines w2.4
| sample | way | stitches | moves | past outline mm | bare % | thread mm/mm2 | holes/mm2 | longest mm |
|---|---|---|---|---|---|---|---|---|
| star-w2.4 | base | 331 | 0 | 0.44 | 1.3 | 16.7 | 14 | 7.1 |
| star-w2.4 | bevel | 331 | 0 | 0.44 | 1.3 | 16.7 | 14 | 7.1 |
| star-w2.4 | mitre | 566 | 0 | 0.46 | 0.0 | 12.8 | 16 | 3.3 |
| star-w2.4 | square | 524 | 0 | 0.45 | 0.0 | 13.7 | 13 | 3.3 |
| heart-w2.4 | base | 331 | 0 | 5.11 | 1.1 | 14.0 | 12 | 8.6 |
| heart-w2.4 | bevel | 304 | 0 | 0.45 | 1.2 | 13.9 | 11 | 4.0 |
| heart-w2.4 | mitre | 331 | 0 | 0.46 | 1.0 | 16.1 | 11 | 3.3 |
| heart-w2.4 | square | 331 | 0 | 0.46 | 1.0 | 16.1 | 11 | 3.3 |
| triangle-w2.4 | base | 238 | 0 | 0.44 | 1.2 | 11.7 | 10 | 6.8 |
| triangle-w2.4 | bevel | 238 | 0 | 0.44 | 1.2 | 11.7 | 10 | 6.8 |
| triangle-w2.4 | mitre | 366 | 0 | 0.45 | 0.1 | 11.5 | 18 | 3.3 |
| triangle-w2.4 | square | 321 | 0 | 0.44 | 0.1 | 11.4 | 13 | 3.3 |
| square-w2.4 | base | 352 | 0 | 0.39 | 0.4 | 14.5 | 12 | 4.2 |
| square-w2.4 | bevel | 352 | 0 | 0.39 | 0.4 | 14.5 | 12 | 4.2 |
| square-w2.4 | mitre | 404 | 0 | 0.39 | 0.0 | 11.6 | 18 | 3.2 |
| square-w2.4 | square | 347 | 0 | 0.39 | 0.0 | 12.9 | 14 | 3.2 |
| hexagon-w2.4 | base | 304 | 0 | 0.45 | 0.7 | 14.7 | 13 | 3.7 |
| hexagon-w2.4 | bevel | 304 | 0 | 0.45 | 0.7 | 14.7 | 13 | 3.7 |
| hexagon-w2.4 | mitre | 300 | 0 | 0.44 | 0.9 | 14.3 | 10 | 3.8 |
| hexagon-w2.4 | square | 332 | 0 | 0.45 | 0.4 | 14.4 | 12 | 3.7 |
| drop-w2.4 | base | 250 | 0 | 0.45 | 1.2 | 10.8 | 9 | 6.0 |
| drop-w2.4 | bevel | 250 | 0 | 0.45 | 1.2 | 10.8 | 9 | 6.0 |
| drop-w2.4 | mitre | 250 | 0 | 0.45 | 1.2 | 10.8 | 9 | 6.0 |
| drop-w2.4 | square | 250 | 0 | 0.45 | 1.2 | 10.8 | 9 | 6.0 |

### outlines w4
| sample | way | stitches | moves | past outline mm | bare % | thread mm/mm2 | holes/mm2 | longest mm |
|---|---|---|---|---|---|---|---|---|
| star-w4 | base | 267 | 0 | 0.42 | 3.3 | 16.4 | 13 | 11.9 |
| star-w4 | bevel | 267 | 0 | 0.42 | 3.3 | 16.4 | 13 | 11.9 |
| star-w4 | mitre | 703 | 0 | 0.46 | 0.0 | 12.8 | 19 | 4.7 |
| star-w4 | square | 625 | 4 | 0.46 | 0.1 | 12.8 | 14 | 4.9 |
| heart-w4 | base | 380 | 0 | 8.26 | 1.6 | 20.4 | 12 | 11.4 |
| heart-w4 | bevel | 317 | 0 | 0.45 | 1.5 | 13.9 | 12 | 5.5 |
| heart-w4 | mitre | 360 | 0 | 0.45 | 1.2 | 16.0 | 9 | 4.9 |
| heart-w4 | square | 360 | 0 | 0.45 | 1.2 | 16.0 | 9 | 4.9 |
| triangle-w4 | base | 265 | 0 | 0.43 | 1.5 | 14.6 | 9 | 10.1 |
| triangle-w4 | bevel | 265 | 0 | 0.43 | 1.5 | 14.6 | 9 | 10.1 |
| triangle-w4 | mitre | 413 | 0 | 0.45 | 0.1 | 12.2 | 18 | 4.9 |
| triangle-w4 | square | 363 | 2 | 0.45 | 0.1 | 11.3 | 14 | 4.9 |
| square-w4 | base | 307 | 0 | 0.41 | 1.5 | 11.8 | 10 | 7.6 |
| square-w4 | bevel | 307 | 0 | 0.41 | 1.5 | 11.8 | 10 | 7.6 |
| square-w4 | mitre | 448 | 0 | 0.39 | 0.0 | 11.5 | 20 | 4.8 |
| square-w4 | square | 355 | 0 | 0.39 | 0.0 | 13.0 | 14 | 4.8 |
| hexagon-w4 | base | 332 | 0 | 0.46 | 0.7 | 14.1 | 13 | 5.4 |
| hexagon-w4 | bevel | 332 | 0 | 0.46 | 0.7 | 14.1 | 13 | 5.4 |
| hexagon-w4 | mitre | 347 | 0 | 0.44 | 0.5 | 16.9 | 15 | 5.4 |
| hexagon-w4 | square | 357 | 0 | 0.45 | 0.4 | 15.0 | 13 | 5.5 |
| drop-w4 | base | 275 | 0 | 0.45 | 1.4 | 13.4 | 9 | 9.0 |
| drop-w4 | bevel | 275 | 0 | 0.45 | 1.4 | 13.4 | 9 | 9.0 |
| drop-w4 | mitre | 275 | 0 | 0.45 | 1.4 | 13.4 | 9 | 9.0 |
| drop-w4 | square | 275 | 0 | 0.45 | 1.4 | 13.4 | 9 | 9.0 |

### chevron
| sample | way | stitches | moves | past outline mm | bare % | thread mm/mm2 | holes/mm2 | longest mm |
|---|---|---|---|---|---|---|---|---|
| chevron-w1.5 | base | 311 | 0 | 0.45 | 0.0 | 11.0 | 8 | 2.4 |
| chevron-w1.5 | bevel | 311 | 0 | 0.45 | 0.0 | 11.0 | 8 | 2.4 |
| chevron-w1.5 | mitre | 311 | 0 | 0.45 | 0.0 | 11.0 | 8 | 2.4 |
| chevron-w1.5 | square | 277 | 0 | 0.45 | 0.0 | 10.0 | 8 | 2.4 |
| chevron-w2.4 | base | 384 | 0 | 0.44 | 0.0 | 11.7 | 11 | 3.3 |
| chevron-w2.4 | bevel | 384 | 0 | 0.44 | 0.0 | 11.7 | 11 | 3.3 |
| chevron-w2.4 | mitre | 384 | 0 | 0.44 | 0.0 | 11.7 | 11 | 3.3 |
| chevron-w2.4 | square | 335 | 1 | 0.44 | 0.0 | 11.9 | 15 | 3.3 |
| chevron-w4 | base | 463 | 0 | 0.45 | 0.1 | 12.2 | 11 | 4.9 |
| chevron-w4 | bevel | 463 | 0 | 0.45 | 0.1 | 12.2 | 11 | 4.9 |
| chevron-w4 | mitre | 463 | 0 | 0.45 | 0.1 | 12.2 | 11 | 4.9 |
| chevron-w4 | square | 389 | 1 | 1.18 | 0.2 | 11.1 | 11 | 4.9 |



### thin
| sample | way | stitches | moves | past outline mm | bare % | thread mm/mm2 | holes/mm2 | longest mm |
|---|---|---|---|---|---|---|---|---|
| ring-w0.8 | base (run) | 57 | 0 | 0.00 | 48.5 | 5.6 | 12 | 2.4 |
| ring-w0.8 | satin (narrowest 0.5) | 202 | 0 | 0.45 | 0.0 | 9.9 | 12 | 3.0 |
| ring-w0.9 | base (run) | 57 | 0 | 0.00 | 54.1 | 5.6 | 12 | 2.4 |
| ring-w0.9 | satin (narrowest 0.5) | 200 | 0 | 0.45 | 0.0 | 9.2 | 11 | 3.0 |
| ring-w1.0 | base (run) | 57 | 0 | 0.00 | 58.7 | 5.6 | 12 | 2.4 |
| ring-w1.0 | satin (narrowest 0.5) | 200 | 0 | 0.45 | 0.1 | 10.7 | 12 | 2.9 |
| bar-w0.8 | base (run) | 30 | 0 | 0.00 | 50.0 | 4.2 | 6 | 2.3 |
| bar-w0.8 | satin (narrowest 0.5) | 97 | 0 | 0.39 | 0.0 | 8.7 | 12 | 2.7 |
| bar-w0.9 | base (run) | 30 | 0 | 0.00 | 54.1 | 4.2 | 6 | 2.3 |
| bar-w0.9 | satin (narrowest 0.5) | 97 | 0 | 0.44 | 0.0 | 8.6 | 12 | 2.7 |
| bar-w1.0 | base (run) | 30 | 0 | 0.00 | 58.5 | 4.2 | 6 | 2.3 |
| bar-w1.0 | satin (narrowest 0.5) | 97 | 0 | 0.39 | 0.0 | 8.2 | 8 | 2.7 |


Shapes and letters: all 12 (anchor, block-letters, chevrons, dashes, fence, flower, snowflake, stripes, tree,
web, serif-16, sans-16) sew stitch for stitch as base in every way (same digest of the stitches).

## Next

- Choose mitre or square by a sew-out of star, triangle and square at 2.4 mm (holes against thread).
- The square join: sew each next side from the corner's outside to drop its moves.
- For a proof: keep the bevel to automatic strokes, and give the hexagon's 60 degrees a tolerance.
