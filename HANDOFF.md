# HANDOFF: x/point (EXPERIMENT lane, never merged)

Cut from x/fixes (f0914c1f). The x/narrow hand-off below is kept as it was. "Base" here is this branch with the
lead's retest switches: `SC_X_BEVEL=1 SC_X_CORNERS=mitre|square` for outlines, `SC_X_THIN=column` for thin
strokes, `SC_X_STEM_WIDER=MM` for letters. Scripts and pictures: `/home/claude/work/notes/x-point-work/`.

## Switches added (read in `crates/stitchcraft-engine/src/auto/x_corners.rs`)

- `SC_X_POINT=1` (part 1, with `SC_X_CORNERS`): a corner sharper than its miter limit sews a short point
  (`x_corners::pointed`). Work in progress: see "Part 1" below.

## Status

- Part 1: built; heart 2.4 mm measured (point 2.50 mm past the limit-4 stroke, as C; thread 16.1 -> 14.3 mm/mm2,
  holes 11, longest 3.35, shortest 0.30). Next: all six samples at 1.5, 2.4, 4 (`python3 -I point.py run pics`).
- Part 2 (`SC_X_THIN` + `SC_X_CORNERS`, sides for thin strokes) and part 3 (`SC_X_STEM_WIDER` before the room):
  code in, not measured yet.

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
