# HANDOFF: x/column-ends (EXPERIMENT, never merged)

The question: does a short join between letters stop turning into a jump thread when the ORDER chooses each
open automatic satin column's ends (drawn or reversed, rail 1 or rail 2 first)? Roadmap row M13.83. Branch
from the M15.19 code commit 373f12d9 (the docs-refresh merge on top of it changed one picture only, and its
bot commit cannot pass the guard as a new commit of this branch).

## What was built (ten lines)

1. `crates/stitchcraft-engine/src/pipeline/ends.rs`: the prototype, behind the run-time switch `SC_X_ENDS`.
2. Hooked into `pipeline::from_sewing` (`joins_of`): for each Whole step of an open automatic satin column.
3. A variant is the same element with other settings: `reverse_rails` set to the opposite of what the
   column turns now (helper `satin::turned`), `swap_satin_rails` toggled, and per-end (push, point taper)
   and per-side (pull, contour inset, random width, positions) settings swapped. Underlay and ties follow.
4. Every variant is generated; the one with the fewest joins longer than the collapse length (3 mm), then
   the least join length, is kept; ties keep the drawn one. `margin=X` asks a variant to be X mm shorter.
5. `ahead`: the join after is weighed against what the next element offers (every variant's start when the
   next is a column too). Without it, only the join before counts.
6. A glyph is generated alone in its frame (REQ-FONT-047), so its first and last columns know no neighbour.
   `pen` stands in a line at the glyph's pen point (x 0) and one at its advance; `cross` uses the real
   neighbours (breaks "a glyph sews the same wherever it stands"; measured only to see what it is worth).
7. Probe: `apps/stitchcraft-cli/tests/probe_ends.rs`; scripts and rows in the notes folder.
8. Rings, elements in a run of underlays first, and columns with a start or end set are left as they are.
9. Known gap: the plan records the drawn element, so the cap's pull-in of lettering reads the drawn pull pair.
10. Cost: every open column is generated 2 to 4 times: a text plans about 2 times slower (sans 8 mm 1.2 s to 2.8 s).

## Numbers

Settings: (1) main's pattern, ends as drawn; (2) main's pattern, ends chosen; (3) even zigzag on open
columns, ends as drawn (M15.19 as built: `auto_even_zigzag_below_mm` 2.5, `auto_even_zigzag_open` on);
(4) even zigzag on open columns, ends and rail chosen. "Chosen" is `end,rail,ahead,pen`.
Placement spread to judge thickness by: 0.36 fills for a text, 0.30 for one shape.

Table 1. Jump threads / jump travel mm / stitches / thickest median (max over 4 placements), fills.
Chosen = end,rail,ahead,pen. Samples without glyphs: the pen has nothing to act on, the cells are the end,rail,ahead run.

| sample | (1) main, drawn | (2) main, chosen | (3) even, drawn | (4) even, chosen |
|---|---|---|---|---|
| text-serif-6 | 22 / 167.0 / 1246 / 2.45 (2.60) | 22 / 167.0 / 1246 / 2.45 (2.60) | 22 / 167.0 / 1246 / 2.45 (2.60) | 22 / 167.0 / 1246 / 2.45 (2.60) |
| text-serif-8 | 22 / 187.7 / 2719 / 3.22 (3.25) | 20 / 173.9 / 2673 / 3.21 (3.25) | 24 / 203.5 / 2827 / 3.22 (3.28) | 21 / 180.0 / 2757 / 3.23 (3.25) |
| text-serif-16 | 46 / 789.4 / 5587 / 3.40 (3.49) | 40 / 658.7 / 5620 / 3.32 (3.51) | 47 / 807.0 / 5645 / 3.22 (3.22) | 45 / 744.4 / 5619 / 3.16 (3.25) |
| text-sans-6 | 23 / 190.0 / 1923 / 2.86 (2.90) | 22 / 186.1 / 1906 / 2.84 (2.90) | 24 / 189.0 / 1983 / 2.97 (3.09) | 22 / 183.3 / 1950 / 2.84 (2.90) |
| text-sans-8 | 23 / 239.5 / 2457 / 3.01 (3.11) | 23 / 244.4 / 2443 / 2.75 (2.78) | 27 / 259.6 / 2539 / 3.24 (3.35) | 23 / 239.4 / 2495 / 3.23 (3.27) |
| text-sans-16 | 32 / 750.6 / 6165 / 3.35 (3.37) | 29 / 685.6 / 6148 / 3.29 (3.32) | 37 / 819.6 / 6130 / 3.33 (3.41) | 31 / 716.4 / 6092 / 3.20 (3.23) |
| kerned-word | 25 / 287.2 / 3192 / 3.43 (3.66) | 19 / 206.7 / 3129 / 3.43 (3.66) | 25 / 287.2 / 3233 / 3.76 (3.83) | 19 / 206.7 / 3178 / 3.71 (3.83) |
| sun-crossing | 7 / 148.7 / 2842 / 3.56 (3.63) | 7 / 77.3 / 2855 / 3.62 (3.83) | 7 / 148.7 / 2842 / 3.56 (3.63) | 7 / 77.3 / 2855 / 3.62 (3.83) |
| sun-round | 7 / 148.7 / 2841 / 3.56 (3.63) | 7 / 77.3 / 2854 / 3.62 (3.83) | 7 / 148.7 / 2841 / 3.56 (3.63) | 7 / 77.3 / 2854 / 3.62 (3.83) |
| TS-13B-auto | 47 / 530.1 / 6790 / 4.15 (4.18) | 42 / 437.8 / 6740 / 4.10 (4.18) | 47 / 530.1 / 6818 / 4.16 (4.18) | 42 / 437.8 / 6764 / 4.14 (4.18) |
| TS-13C-auto | 9 / 142.3 / 5704 / 4.58 (4.99) | 9 / 142.3 / 5688 / 4.58 (4.99) | 12 / 156.9 / 5716 / 4.34 (4.40) | 11 / 151.3 / 5697 / 4.34 (4.40) |
| pear | 2 / 72.0 / 4681 / 4.45 (4.54) | 2 / 63.0 / 4682 / 4.37 (4.66) | 2 / 72.0 / 4681 / 4.60 (4.86) | 2 / 63.0 / 4685 / 4.57 (4.78) |
| dog-on-turf-6 | 49 / 539.2 / 9758 / 4.46 (4.55) | 47 / 520.6 / 9755 / 4.52 (4.57) | 49 / 539.2 / 9760 / 4.51 (4.64) | 47 / 520.6 / 9743 / 4.44 (4.48) |

Table 2. Which choice matters: jump threads on the texts, setting 2 / setting 4. (1) and (3) for reference.
P = end,rail,ahead,pen; Pe = end only; Pr = rail only; Pn = no lookahead; Pm = P with margin 0.5 mm;
E = end,rail,ahead (glyph sees only its own neighbours); X = end,rail,ahead,cross (real neighbours across glyphs).

| sample | (1) | (3) | P | Pe | Pr | Pn | Pm | E | X |
|---|---|---|---|---|---|---|---|---|---|
| text-serif-6 | 22 | 22 | 22 / 22 | 22 / 22 | 22 / 22 | 22 / 22 | 22 / 22 | 22 / 22 | 22 / 22 |
| text-serif-8 | 22 | 24 | 20 / 21 | 21 / 20 | 22 / 24 | 30 / 26 | 21 / 20 | 24 / 24 | 18 / 18 |
| text-serif-16 | 46 | 47 | 40 / 45 | 43 / 46 | 42 / 47 | 56 / 60 | 40 / 44 | 40 / 45 | 42 / 47 |
| text-sans-6 | 23 | 24 | 22 / 22 | 24 / 24 | 23 / 23 | 27 / 28 | 22 / 22 | 24 / 25 | 19 / 19 |
| text-sans-8 | 23 | 27 | 23 / 23 | 27 / 25 | 22 / 22 | 33 / 33 | 23 / 23 | 27 / 27 | 22 / 22 |
| text-sans-16 | 32 | 37 | 29 / 31 | 29 / 31 | 32 / 35 | 32 / 37 | 29 / 30 | 29 / 32 | 29 / 31 |
| kerned-word | 25 | 25 | 19 / 19 | 21 / 21 | 23 / 23 | 30 / 30 | 19 / 19 | 19 / 19 | 19 / 19 |
| sun-round | 7 | 7 | 7 / 7 | 7 / 7 | 7 / 7 | 7 / 7 | 7 / 7 | 7 / 7 | 7 / 7 |

## Answers

- (2) against (1): fewer jumps on 5 of 6 texts and kerned-word (serif 8 22 to 20, serif 16 46 to 40, sans 6
  23 to 22, sans 8 23 to 23, sans 16 32 to 29, kerned-word 25 to 19), TS-13B 47 to 42, the dog 49 to 47.
  The suns keep 7 jumps but travel 77 mm instead of 149: the 24.5 mm moves from a ray's outer end are gone.
- (4) brings the even zigzag's jumps to (1)'s count or below on every text: 22, 21, 45, 22, 23, 31 against
  22, 22, 46, 23, 23, 32. Not on TS-13C (rings even too): 11 against 9 ((3) 12).
- Thickness: nothing reads thicker beyond the spread from choosing ends (largest: the sun's max 3.63 to 3.83,
  +0.20, median +0.06). Without lookahead it does: sans 8 (4) 3.24 to 3.83.
- What matters: the lookahead. The start is already free (start at nearest point), so only the end changes,
  and only the join after sees it; without `ahead` every text gets worse (sans 8 33 jumps). End alone or rail
  alone are each mixed; both together are best. Inside a glyph the pen and advance lines are needed (E,
  without them, makes serif 8 and sans 8 worse: the last column of a glyph picks a variant by noise). The
  real neighbours (`cross`) do better still on setting 2 (serif 8 18, sans 6 19) but cost the glyph's
  sameness. The margin changes little.

## What I would do differently in the real step

- Decide ends where the order is decided, over a glyph's whole sequence (a small search over both ends of
  each column), not greedily one column at a time during generation.
- Keep a glyph the same wherever it stands by digitizing it in a few end variants (enter left, leave right),
  and let the text pick per neighbour; the pen-line stand-in is a heuristic.
- Carry the chosen variant element into the plan (the cap's pull-in reads its settings).
- Generate once and mirror instead of 2 to 4 generations, once "a column sews the same from either end" holds.

## Pictures (notes folder, not in the repository)

- /home/claude/work/notes/x-column-ends-work/pics/sans8-real-1-2P-4P.png
- /home/claude/work/notes/x-column-ends-work/pics/sun-round-real-1-2P-4P.png
- /home/claude/work/notes/x-column-ends-work/pics/sans8-diagram-a-to-m.png (the a-to-m join: 2.81 mm run,
  3.97 mm jump, 1.55 mm run; the three crops are not aligned, each plan's picture starts at its own bounds)

## How to run

Notes folder `/home/claude/work/notes/x-column-ends-work/`: `cargo.sh` (the rules' cargo settings),
`measure.sh` (one probe run; `SC_X_ENDS`, `TAG`, `SETTINGS`, `ONLY`, `PES`, `DETAIL`), `rows.tsv` (every row),
`final.py` (the tables), `stack.py` (pictures). Example:
`SC_X_ENDS=end,rail,ahead,pen TAG=P SETTINGS=2:0:false,4:2.5:true ./measure.sh`.
