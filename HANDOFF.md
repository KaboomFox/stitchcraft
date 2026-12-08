# HANDOFF: M15.19, an even zigzag for narrow columns

Delete this file in the last commit before the pull request.

## State

- Built: `even_zigzag` (satin setting, StitchCraft's, off by default, satin column method only) in
  `crates/stitchcraft-engine/src/generators/satin/`: `pairs::even` (the whole column divided into the fewest
  equal steps no longer than the spacing, measured across the column as `gap` measures it, a pair every half
  step), `pairs::ring`, `pairs::even_run` (the needle's order), `short::inset_run`, `Splitter::sew_run`;
  `mod.rs` `top_stitches` takes that way when it is on.
- `auto_even_zigzag_below_mm` (rule, 2.5 for now) and `satin_settings::even_zigzag` set it on narrow automatic
  columns; the differential (`stitchcraft-testkit/src/inkstitch.rs`) sets the rule to 0.
- Requirements `REQ-SAT-033`, `REQ-AUTO-219`; cases `crates/stitchcraft-engine/tests/suite/satin_even.rs` and
  `auto/satin_settings.rs` tests. All pass.
- Probe (delete before the PR): `apps/stitchcraft-cli/tests/probe_m1519.rs`. Main is the branch with the rule
  at 0, which sets nothing, so it sews as main.

## Decided by measuring

- Division: the whole column, not each section. A ladder of 2-node rails gets a rung 0.1 CSS px from its
  start (as Ink/Stitch adds it), and a section 0.026 mm long took a whole step. On manual columns at a
  spacing of 0.44 mm: a curved column 97 stitches and 2.47 fills (whole) against 139 and 2.98 (sections); a
  tapering column with uneven rungs 103 and 2.47 against 109 and 2.97. The row is to be corrected.
- The steps are measured across the column (`gap`), not along the rails: along the rails, slanted strokes
  (A, V) took steps 7 % too close, and the fixture `kerned-word` sewed 3,357 stitches against 3,192 (+5.2 %),
  thickest 3.94 against 3.43 fills.

## Why the jumps rose: sans text (Poppins) at 8 mm, 23 to 27 (placement 0; `notes/.../joins-sans8.tsv`)

| Join (glyph#piece) | Main: leaves → arrives, mm | Branch: leaves → arrives, mm | Cause |
|---|---|---|---|
| `a` stem (glyph-1#2) → `m` (glyph-2#1) | (15.82, 0.00) → (18.63, 0.00), 2.81 run | (14.66, 0.00) → (18.63, 0.00), 3.97 jump | the stem ends on rail 1, 1.16 mm left of main's rail-2 end |
| `a` stem (glyph-17#2) → next (glyph-18#1) | (40.57, 17.19) → (43.37, 17.19), 2.80 run | (39.40, 17.19) → (43.37, 17.19), 3.97 jump | the same, line 2 |
| `4` (glyph-27): #2 → #3 | routed: 12 joins of route pieces (`#n~2`), 0.33 to 2.33 mm, no jump | (103.83, 17.19) → (100.89, 13.61), 4.64 jump | the glyph's route is not kept |
| `4` (glyph-27): #3 → #4 | (as above) | (104.92, 8.89) → (104.92, 14.89), 6.01 jump | the glyph's route is not kept |

The `4` is digitized alike on both (4 satin columns, `even_zigzag` on the branch). No `SC-W1131`, so no route
piece was left out by `REQ-FONT-051`. The route is dropped by `REQ-FONT-052`'s choice. So 2 of the 4 new jumps
come from the end rail and 2 from routing inside a glyph.

## Variants of the column's ends (step 2), STOPPED: neither keeps every text's jumps at main's

`pairs::VARIANT` (temporary switch, left at 0 = as built): P = one more half step so it starts on rail 1 and
ends on rail 2 like main; S = starts on rail 2, ends on rail 2. Rows: stitches, jumps, thickest median (most).
`notes/.../variant-1.tsv`, `variant-2.tsv`.

| Sample | Main | As built | P | S |
|---|---|---|---|---|
| serif 6 mm | 1,246, 22, 2.45 (2.60) | 1,246, 22, 2.45 | 1,246, 22, 2.45 (2.60) | 1,246, 22, 2.45 (2.60) |
| serif 8 mm | 2,719, 22, 3.22 (3.25) | 2,827, 24, 3.22 | 2,911, **33**, 3.20 (3.21) | 2,821, **25**, 3.31 (3.36) |
| serif 16 mm | 5,587, 46, 3.40 (3.49) | 5,645, 47, 3.22 | 5,732, **47**, 3.60 (3.68) | 5,676, 45, 3.34 (3.62) |
| sans 6 mm | 1,923, 23, 2.86 (2.90) | 1,983, 24, 2.97 | 2,018, 23, 3.15 (3.27) | 1,950, 23, 2.95 (3.09) |
| sans 8 mm | 2,457, 23, 3.01 (3.11) | 2,539, 27, 3.24 | 2,584, **30**, 2.75 (2.76) | 2,508, **24**, 3.18 (3.27) |
| sans 16 mm | 6,165, 32, 3.35 (3.37) | 6,130, 37, 3.33 | 6,188, **36**, 3.49 (3.52) | 6,132, **36**, 3.42 (3.50) |
| kerned-word | 3,192, 25, 3.43 (3.66) | 3,233, 25, 3.76 | 3,297, 25, **3.88** (3.97) | 3,213, 23, 3.66 (3.79) |

Pictures (scale 8, main above branch, as built): `notes/m15.19-even-zigzag-work/pics8/<text>-main-over-branch.png`
for the 6 texts and kerned-word; the edge crop `pics8/edge-sans8-El-main-beside-branch.png` (scale 24).

## STOPPED on the brief's stop conditions (corrected code, commit 2652672f3)

Main is the branch with `auto_even_zigzag_below_mm` 0; bound 2.5 mm; thickest = most fills over 25 grids laid
from the design origin, median (max) over 4 placements 0, 0.03, 0.05, 0.08 mm; times in a debug build on a
shared 2-core machine (under ~300 ms they are noise: unchanged fixtures moved 1.3x). Only changed samples:

| sample | stitches main → branch | moves | thickest median (max) | ms | jumps | stops |
|---|---|---|---|---|---|---|
| text-serif-8 | 2719 → 2827 (+4.0 %) | 22 → 24 | 3.22 (3.25) → 3.22 (3.28) | 1891 → 1853 | 22 → 24 | jumps +2 |
| text-serif-16 | 5587 → 5645 (+1.0 %) | 46 → 47 | 3.40 (3.49) → 3.22 (3.22) | 3725 → 3721 | 46 → 47 | jumps +1 |
| text-sans-6 | 1923 → 1983 (+3.1 %) | 23 → 24 | 2.86 (2.90) → 2.97 (3.09) | 743 → 767 | 23 → 24 | jumps +1 |
| text-sans-8 | 2457 → 2539 (+3.3 %) | 23 → 27 | 3.01 (3.11) → 3.24 (3.35) | 944 → 1126 | 23 → 27 | jumps +4 |
| text-sans-16 | 6165 → 6130 (-0.6 %) | 32 → 37 | 3.35 (3.37) → 3.33 (3.41) | 2161 → 2018 | 32 → 37 | jumps +5 |
| straight-1.5 | 118 → 119 (+0.8 %) | 0 → 0 | 2.24 (2.24) → 2.17 (2.17) | 2 → 2 | 0 → 0 |  |
| curve-1.5 | 136 → 137 (+0.7 %) | 0 → 0 | 2.11 (2.18) → 2.28 (2.47) | 25 → 45 | 0 → 0 |  |
| ring-1.5 | 198 → 195 (-1.5 %) | 0 → 0 | 3.20 (3.25) → 2.27 (2.40) | 39 → 40 | 0 → 0 |  |
| straight-2 | 126 → 127 (+0.8 %) | 0 → 0 | 2.51 (2.51) → 2.56 (2.56) | 2 → 2 | 0 → 0 |  |
| curve-2 | 145 → 144 (-0.7 %) | 0 → 0 | 2.42 (2.55) → 2.58 (2.61) | 28 → 28 | 0 → 0 |  |
| ring-2 | 216 → 215 (-0.5 %) | 0 → 0 | 2.48 (2.59) → 2.35 (2.40) | 40 → 39 | 0 → 0 |  |
| button-abutting | 1772 → 1767 (-0.3 %) | 2 → 2 | 3.77 (3.97) → 3.81 (3.82) | 461 → 442 | 0 → 0 |  |
| button-stacked | 1770 → 1769 (-0.1 %) | 2 → 2 | 3.80 (3.96) → 3.76 (3.87) | 467 → 468 | 0 → 0 |  |
| pear | 4681 → 4681 (+0.0 %) | 4 → 4 | 4.45 (4.54) → 4.60 (4.86) | 1957 → 1914 | 2 → 2 |  |
| lettered-patch | 3925 → 3929 (+0.1 %) | 10 → 10 | 4.23 (4.33) → 4.33 (4.36) | 446 → 486 | 8 → 8 |  |
| dog-on-turf-6 | 9758 → 9760 (+0.0 %) | 54 → 54 | 4.46 (4.55) → 4.51 (4.64) | 15765 → 14872 | 49 → 49 |  |
| dog-on-turf-9 | 9908 → 9913 (+0.1 %) | 67 → 67 | 4.43 (4.86) → 4.68 (4.86) | 14384 → 15605 | 59 → 59 |  |
| dog-running-6 | 10406 → 10406 (+0.0 %) | 46 → 46 | 4.58 (4.92) → 4.61 (4.78) | 14866 → 13964 | 41 → 41 |  |
| dog-running-9 | 11645 → 11644 (-0.0 %) | 64 → 64 | 4.54 (4.68) → 4.54 (4.69) | 17793 → 18327 | 56 → 56 |  |
| brush-tail | 63 → 64 (+1.6 %) | 0 → 0 | 2.26 (2.41) → 2.24 (2.31) | 20 → 16 | 0 → 0 |  |
| joins | 2321 → 2323 (+0.1 %) | 7 → 7 | 3.30 (3.33) → 3.30 (3.33) | 244 → 288 | 6 → 6 |  |
| kerned-word | 3192 → 3233 (+1.3 %) | 26 → 26 | 3.43 (3.66) → 3.76 (3.83) | 327 → 320 | 25 → 25 | thicker +0.33 |
| parts | 907 → 903 (-0.4 %) | 3 → 3 | 3.95 (4.02) → 3.54 (3.66) | 157 → 148 | 2 → 2 |  |

- More jump threads in 5 of 6 texts set from font files (Liberation Serif, Poppins Regular; the sample text
  in 2 lines at 6 and 8 mm, 4 lines at 16 mm). Not yet explained. Candidates, unverified: an open column now
  starts and ends on the same rail (an odd count of needle points), where main's ends on the other rail, so
  a glyph's columns leave the needle a column's width away from main's exit; and routing inside a glyph keeps
  a route only when it reads no thicker on every grid (`REQ-FONT-052`).
- `kerned-word` (fixture, letters about 1.7 mm wide) reads 0.33 fills thicker at the median, just over 0.30.
- Narrow columns alone: a ring 1.5 mm wide 3.20 to 2.27 fills, straight 1.5 mm 2.24 to 2.17; curves 1.5 and
  2 mm read 0.16 to 0.17 thicker (under the spread). Columns 0.7 and 1.0 mm sew as runs, unchanged.
- No design read from an Ink/Stitch file changes (`even_zigzag` is off unless set; the differential sets the
  rule to 0). Pictures: the dogs, pear and lettered patch within the spread, the same stitches and jumps.

Not done (waits on the owner's decision): the bound (0.7 to 4 mm with `BOUND=10`), the docs (fonts section,
roadmap row with the whole-column division, CHANGELOG, machine testing), goldens, API, prepush, the PR.

## How to run

    /home/claude/work/notes/m15.19-even-zigzag-work/cargo.sh test -p stitchcraft-engine --test suite satin_even
    PGROUPS="texts" /home/claude/work/notes/m15.19-even-zigzag-work/measure.sh   # rows: name mode stitches
        # moves thickest(median of 4 placements) thickest(max) ms jumps [slants, last gap, reach]
    Fonts: `cargo xtask corpus --font-files`, Liberation Serif and Poppins Regular from craft-fonts.
