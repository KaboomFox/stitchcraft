# HANDOFF: m13.83-column-ends (EXPERIMENT lane since 2026-12-10; not merged from this state)

Roadmap row M13.83: the sewing order chooses where an open automatic satin column starts and ends. The accepted
prototype is `origin/x/column-ends`. The lead moved this step to the experiment lane after ten more shapes; a
proof may follow on the lead's word.

Branch m13.83-column-ends (the code at 935e9c29c). Lane: EXPERIMENT (no proof work).

## What the branch does

- Open satin columns that automatic digitizing made (and glyphs' columns), sewn whole, satin column method, no
  start or end set, not rings: each may sew as drawn or reversed, either rail first. A turn is made only by
  settings (reverse_rails, swap_satin_rails, per-side, per-end and across settings swapped), so underlay and
  ties turn with the column (generators/satin/turn.rs).
- Where each way starts and ends is read from the rails, without generating (satin::ends); only the chosen way
  is generated, once.
- Consecutive open columns form a run; the run is weighed as a whole (dynamic programming over the 4 ways of
  every column: fewest joins above the jump length, then least length; ties keep the drawn way), from the
  needle (or a glyph's pen line) to the element after the run in every way it may start (or the glyph's
  advance line). At each column the rest of the run is planned again from the real needle (pipeline/ends.rs).
- The plan records the design element with the turned settings, not the drawn one.

## Table: main (d1b184a5) against branch, probe of the prototype (median of 4 placements for thickness and ms)

| sample | main: jumps / travel mm / stitches / thickest median (max) / ms | branch: same | prototype jumps |
|---|---|---|---|
| text-serif-6 | 22 / 167.0 / 1246 / 2.45 (2.60) / 288 | 22 / 167.0 / 1246 / 2.45 (2.60) / 332 | 22 |
| text-serif-8 | 22 / 187.6 / 2726 / 3.22 (3.25) / 1625 | 21 / 177.6 / 2688 / 3.23 (3.36) / 1965 | 20 |
| text-serif-16 | 46 / 790.2 / 5576 / 3.40 (3.49) / 3103 | 42 / 691.5 / 5556 / 3.32 (3.51) / 3787 | 40 |
| text-sans-6 | 23 / 194.0 / 1906 / 2.86 (2.90) / 639 | 20 / 174.9 / 1868 / 2.75 (2.83) / 773 | 22 |
| text-sans-8 | 23 / 243.7 / 2449 / 3.01 (3.11) / 837 | 23 / 237.5 / 2427 / 2.78 (2.83) / 1079 | 23 |
| text-sans-16 | 33 / 746.9 / 5582 / 3.32 (3.37) / 1611 | 30 / 675.2 / 5574 / 3.29 (3.45) / 2128 | 29 |
| kerned-word | 25 / 287.2 / 3192 / 3.43 (3.66) / 284 | 18 / 198.6 / 3120 / 3.43 (3.66) / 352 | 19 |
| sun-crossing | 7 / 148.7 / 2842 / 3.56 (3.63) / 186 | 7 / 77.3 / 2862 / 3.62 (3.83) / 280 | 7 / 77.3 |
| sun-round | 7 / 148.7 / 2841 / 3.56 (3.63) / 185 | 7 / 77.3 / 2861 / 3.62 (3.83) / 285 | 7 / 77.3 |
| shape-anchor | 3 / 60.8 / 1501 / 4.40 (4.43) / 213 | 2 / 25.7 / 1493 / 4.44 (4.63) / 296 | 3/45* |
| shape-block-letters | 9 / 224.0 / 3484 / 4.35 (4.41) / 303 | 9 / 163.4 / 3475 / 4.27 (4.37) / 456 | 10/186* |
| shape-chevrons | 4 / 45.2 / 1795 / 2.37 (2.39) / 61 | 4 / 45.2 / 1795 / 2.38 (2.39) / 119 | 5/73* |
| shape-dashes | 11 / 171.0 / 1147 / 2.73 (2.79) / 87 | 10 / 105.9 / 1125 / 2.73 (2.79) / 153 | 11/129* |
| shape-fence | 11 / 273.5 / 5023 / 4.69 (5.35) / 920 | 11 / 260.6 / 5026 / 4.76 (5.35) / 1203 | 12/282* |
| shape-flower | 9 / 133.8 / 2297 / 4.27 (4.55) / 353 | 8 / 48.5 / 2251 / 4.44 (4.60) / 447 | 11/90* |
| shape-snowflake | 16 / 171.2 / 2733 / 3.92 (3.97) / 361 | 13 / 126.7 / 2677 / 3.92 (4.02) / 462 | 14/144* |
| shape-stripes | 6 / 68.4 / 2468 / 2.46 (2.59) / 48 | 6 / 39.6 / 2468 / 2.41 (2.50) / 52 | 7/66* |
| shape-tree | 6 / 115.7 / 1050 / 4.62 (4.67) / 127 | 3 / 41.1 / 1055 / 4.74 (4.76) / 123 | 4/60* |
| shape-web | 3 / 43.3 / 4193 / 4.52 (4.69) / 630 | 3 / 30.9 / 4086 / 4.51 (4.65) / 880 | 4/48* |
| TS-13B-auto | 47 / 530.1 / 6790 / 4.15 (4.18) / 1023 | 40 / 418.4 / 6741 / 4.10 (4.18) / 1478 | 42 |
| TS-13C-auto | 9 / 142.3 / 5704 / 4.58 (4.99) / 1381 | 9 / 142.3 / 5688 / 4.58 (4.99) / 1707 | 9 |
| pear | 2 / 72.0 / 4681 / 4.45 (4.54) / 1762 | 2 / 63.0 / 4682 / 4.37 (4.66) / 1748 | 2 |
| dog-on-turf-6 | 49 / 539.2 / 9758 / 4.46 (4.55) / 13025 | 47 / 520.6 / 9752 / 4.52 (4.57) / 14501 | 47 |

Prototype column: texts from its hand-off; shapes marked * are the coordinator's numbers counted by
`stitch inspect` (main counted that way differs from the probe's count, e.g. tree 7/134 there, 6/115.7 here).
Thickness spread to judge by: 0.36 fills for a text, 0.30 for a shape. Nothing reads thicker beyond it (largest:
sun max 3.63 to 3.83, anchor max 4.43 to 4.63, flower median 4.27 to 4.44).

Planning time (debug build, ms, median of 4 placements). The ms column above is one run each on 2026-12-10, of
the code before the last refactor (the branch 1.15 to 1.32 times main on the texts). The current code (935e9c29c),
timed in turns main, branch, main, branch on 2026-12-12, each in its own target folder:

| text | main run 1 / run 2 | branch run 1 / run 2 | branch / main, means |
|---|---|---|---|
| serif 6 | 248 / 233 | 239 / 285 | 1.09 |
| serif 8 | 2035 / 1465 | 1696 / 2050 | 1.07 |
| serif 16 | 3330 / 2536 | 2936 / 3938 | 1.17 |
| sans 6 | 694 / 828 | 747 / 636 | 0.91 |
| sans 8 | 930 / 1205 | 1198 / 815 | 0.94 |
| sans 16 | 1745 / 2015 | 1421 / 1580 | 0.80 |
| kerned word | 322 / 362 | 474 / 360 | 1.22 |
| all 7 | 9304 / 8644 | 8711 / 9664 | 1.02 |

The same code differs by up to 35 % between its own 2 runs on this shared machine, so the branch is within
noise of main: about 1.0 times overall, no sample above 1.22 on its means. Only the chosen way of a column is
generated; the ways are read from the rails.

Caution found on the way: Cargo names a workspace's packages' artifacts the same wherever the workspace lies, so
main's source copy and the worktree built into one target folder mixed their engines. Every number above was
checked against that: branch rows differ from main, main rows match the first baseline, and the current code
was rebuilt after a clean and gave the branch rows again (sun-round 77.3 mm, sans 8 mm 23 / 237.5).

## Pictures

Moves without sewing in red, main left, branch right (the drawing counts every jump, so the sun shows 8 where the
probe's jump-thread count says 7); realistic previews of the texts, main above branch:

- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-anchor-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-block-letters-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-chevrons-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-dashes-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-fence-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-flower-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-snowflake-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-stripes-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-tree-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/shape-web-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/sun-round-moves.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/text-sans-16-realistic-main-above-branch.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/text-sans-8-realistic-main-above-branch.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/text-serif-16-realistic-main-above-branch.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/text-serif-8-realistic-main-above-branch.png

## Findings so far

- Web: not worse on the branch (3 / 43.3 mm to 3 / 30.9 mm).
- Stripes: still every bar the same way. The moves are short (39.6 mm against 68.4), but each bar is entered at
  its left end, runs under itself to its right end and sews back: a column that starts near the needle starts
  there whichever way it sews, so its run under itself isn't in the cost. Weighing that run (as join length)
  was measured: it made sans 8 mm 24 jumps (main 23), the sun 117.6 mm (77.3 without) and the web thicker (5.16
  against 4.51 fills). Not kept.
- Whole-run planning against one-step lookahead (both measured): the same totals over the texts (176 against
  175 jumps), better on TS-13B (40 against 42) and the kerned word (18 against 19), worse on serif 16 mm (42
  against 40); the serif 16 mm difference comes through the glyph routing decision (decide), whose glyph-alone
  plans change with the ends, not from a join the planner misjudged.

## M15.20 on this branch (2026-12-12)

Probe `apps/stitchcraft-cli/tests/probe_ends.rs` (SETTINGS `a:-:-` leaves the settings as the design has them;
`b:2.0:true` and `c:2.5:true` set `auto_even_zigzag_below_mm` and `auto_even_zigzag_open` on every element).
Cells: jump threads / jump travel mm / stitches / thickest median (max of 4 placements), fills / most needle points
in one square millimetre (grid from the design's origin, first placement).

| sample | (a) branch as it is | (b) even zigzag below 2.0 mm, open | (c) below 2.5 mm, open |
|---|---|---|---|
| text-serif-6 | 22 / 167.0 / 1246 / 2.45 (2.60) / 14 | 22 / 167.0 / 1246 / 2.45 (2.60) / 14 | 22 / 167.0 / 1246 / 2.45 (2.60) / 14 |
| text-serif-8 | 21 / 177.6 / 2688 / 3.23 (3.36) / 14 | 22 / 193.9 / 2764 / 3.23 (3.25) / 14 | 22 / 193.9 / 2764 / 3.23 (3.25) / 14 |
| text-serif-16 | 42 / 691.5 / 5556 / 3.32 (3.51) / 14 | 45 / 716.9 / 5606 / 3.13 (3.28) / 14 | 45 / 716.9 / 5608 / 3.14 (3.22) / 14 |
| text-sans-6 | 20 / 174.9 / 1868 / 2.75 (2.83) / 13 | 22 / 179.5 / 1938 / 2.84 (2.90) / 13 | 22 / 179.5 / 1938 / 2.84 (2.90) / 13 |
| text-sans-8 | 23 / 237.5 / 2427 / 2.78 (2.83) / 13 | 24 / 239.2 / 2509 / 3.18 (3.27) / 13 | 24 / 239.2 / 2509 / 3.18 (3.27) / 13 |
| text-sans-16 | 30 / 675.2 / 5574 / 3.29 (3.45) / 13 | 29 / 667.5 / 5600 / 3.25 (3.37) / 12 | 30 / 676.6 / 5605 / 3.24 (3.48) / 12 |
| kerned-word | 18 / 198.6 / 3120 / 3.43 (3.66) / 14 | 18 / 198.6 / 3169 / 3.71 (3.83) / 16 | 18 / 198.6 / 3169 / 3.71 (3.83) / 16 |

Read: the even zigzag on open columns still costs jump threads on the branch where it changes anything: serif 8
21 to 22, serif 16 42 to 45, sans 6 20 to 22, sans 8 23 to 24; sans 16 30 to 29 (b) and 30 (c); the kerned word
18 either way. Thickness: lower on serif 16 (median 3.32 to 3.13, max 3.51 to 3.22 at 2.5) and sans 16 (max 3.45
to 3.37 at 2.0), higher on sans 8 (median 2.78 to 3.18) and the kerned word (3.43 to 3.71, max 3.66 to 3.83),
beyond the 0.36 spread on sans 8. Serif 6 doesn't change at all. Needle points per square millimetre: the same, but
the kerned word 14 to 16 and sans 16 13 to 12. Before M13.83 (row M15.20) the even zigzag cost jumps on every text;
on the branch it still costs them on 4 of 6, so the finding holds.

Pictures (`stitch preview --style realistic --scale 16`, first line, (a) above (c)):
- /home/claude/work/notes/m13.83-column-ends-work/pics/M15.20-text-sans-8-a-above-c.png
- /home/claude/work/notes/m13.83-column-ends-work/pics/M15.20-text-serif-8-a-above-c.png

Also in /home/claude/work/notes/m13.83-column-ends-work/M15.20.md.

## How to run

Notes folder `/home/claude/work/notes/m13.83-column-ends-work/`: `cargo.sh` (rules' cargo settings; `SRC=main-src`
builds main's source copy in its own target folder `/home/claude/work/targets/m13.83-main`, because Cargo names a
workspace's artifacts the same wherever the workspace lies, and a shared target folder mixed main's and the
branch's engine), `measure.sh` (`TAG`, `ONLY`, `PROBE`, `OUT`, `DUMP`, `PES`), `main-src/` (main d1b184a5),
`shapes/shapes.py` (the ten invented drawings), `draw.py` (main beside branch, moves without sewing in red),
`rows.tsv` (every measured row; tags: 1main/1main2 main, 1greedy one-step lookahead, 1dp whole run with the run
under the column weighed, 1dp0/1rh0 whole run, 1branch the branch).
The probe `apps/stitchcraft-cli/tests/probe_ends.rs` is the prototype's with shapes and dumps added; it is not
for a pull request.
