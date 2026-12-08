# HANDOFF: M15.19, an even zigzag for narrow columns (as scoped: rings)

Delete this file in the last commit before the pull request.

## Decision (coordinator, 2026-12-08)

The even zigzag stays off for open glyph columns in this step (they cost jumps until M13.83 lets the order
choose a column's ends). P and S are dropped. Variant R: the rule turns it on only for closed columns (rings)
below `auto_even_zigzag_below_mm`; `auto_even_zigzag_open` asks for it on open columns on purpose, and
`stitch lettering --set KEY=VALUE` sets a rule on a font file's glyphs (for the lettering sheet).

## R measured (main = the rule at 0; median (most) of the thickest spot over 4 placements, fills)

Every one of the 6 texts, kerned-word, the test pictures (stripes, badges, emblems, buttons, marked, pear,
lettered patch, the 4 dogs) and every SVG fixture sews exactly as main: the same stitches, jumps and
thickness. The texts don't change: none of their columns is closed. Only rings change (bound 2.5 in that run):

| Ring | Stitches main → R | Thickest main → R | Jumps |
|---|---|---|---|
| 1.5 mm | 198 → 195 | 3.20 (3.25) → 2.27 (2.40) | 0 → 0 |
| 2 mm | 216 → 215 | 2.48 (2.59) → 2.35 (2.40) | 0 → 0 |

The ring's gain lies where it starts and ends: at 1.5 mm main's thickest spot (2.46 fills on one grid) lies where the ring
starts and ends; with the stitches within 2 mm of it left out, main reads 1.64 and R 1.63. R reads 1.86 there.

## The bound, from a sweep of rings (every ring an even zigzag; `rows-R-bound10.tsv`, `rows-R-wide-rings.tsv`)

| Ring width, mm | 0.7, 1.0 | 1.5 | 2.0 | 2.5 | 3.0 | 4.0 | 4.5 | 5.0 | 6.0 |
|---|---|---|---|---|---|---|---|---|---|
| Main | run, 1.52 | 3.20 | 2.48 | 2.75 | 2.69 | 3.59 | 4.89 | 4.70 | 4.27 |
| Even zigzag | run, 1.52 | 2.27 | 2.35 | 2.52 | 2.67 | 2.96 | 3.99 | 4.37 | 4.37 |

Stitches change by -3 to +1, jumps by none. Chosen: `auto_even_zigzag_below_mm` = 5: every ring narrower sews
thinner (0.02 to 0.93 fills). At 5 mm the gain is 0.33, at the spread, and at 6 mm it sews thicker.

Pictures (scale 8, main above branch): `notes/m15.19-even-zigzag-work/pics8/ring-{1.5,2,4,4.5}-main-over-branch.png`.
Earlier: `pics8/text-*-main-over-branch.png`, `pics8/edge-sans8-El-main-beside-branch.png` (open columns).

## Next

Bound 5 in the registry; docs (fonts section with the `even-zigzag` shot, satin page, roadmap M15.19 done as
scoped and M15.20, CHANGELOG, machine testing); `cargo xtask docs`, `shots`, `api`; goldens. Probe deleted.
Prepush, then the draft PR.

## How to run

    /home/claude/work/notes/m15.19-even-zigzag-work/cargo.sh test -p stitchcraft-engine --test suite satin_even
    PGROUPS="texts" /home/claude/work/notes/m15.19-even-zigzag-work/measure.sh
