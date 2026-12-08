# HANDOFF: x/column-ends (EXPERIMENT, never merged)

The question: does a short join between letters stop turning into a jump thread when the ORDER chooses each
open automatic satin column's ends (drawn or reversed, rail 1 or rail 2 first)? Roadmap row M13.83. Branch
from `m15.19-even-zigzag` (5355101d5).

## Status

- Prototype written: `crates/stitchcraft-engine/src/pipeline/ends.rs`, hooked into `pipeline::from_sewing`
  (`joins_of`), helper `satin::turned` in `generators/satin/column.rs`.
- Probe: `apps/stitchcraft-cli/tests/probe_ends.rs`.
- First table (cells: jump threads, jump travel mm, stitches, thickest median (max of 4 placements)).
  Settings: 1 main's pattern as drawn, 3 even zigzag on open columns as drawn (M15.19 as built), 2 and 4 the
  same with ends chosen; tag E = `end,rail,ahead`, P = `end,rail,ahead,pen`. P differs from E only on glyphs
  (the suns, TS-13, pear and dog have none), so their P cells are E's.

| sample | 1 | 3 | 2E | 4E | 2P | 4P |
|---|---|---|---|---|---|---|
| text-serif-6 | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) | 22 j, 167.0 mm, 1246 st, 2.45 (2.60) |
| text-serif-8 | 22 j, 187.7 mm, 2719 st, 3.22 (3.25) | 24 j, 203.5 mm, 2827 st, 3.22 (3.28) | 24 j, 215.0 mm, 2687 st, 3.22 (3.26) | 24 j, 214.8 mm, 2778 st, 3.23 (3.25) | 20 j, 173.9 mm, 2673 st, 3.21 (3.25) | 21 j, 180.0 mm, 2757 st, 3.23 (3.25) |
| text-serif-16 | 46 j, 789.4 mm, 5587 st, 3.40 (3.49) | 47 j, 807.0 mm, 5645 st, 3.22 (3.22) | 40 j, 678.8 mm, 5612 st, 3.32 (3.51) | 45 j, 774.0 mm, 5610 st, 3.16 (3.25) | 40 j, 658.7 mm, 5620 st, 3.32 (3.51) | 45 j, 744.4 mm, 5619 st, 3.16 (3.25) |
| text-sans-6 | 23 j, 190.0 mm, 1923 st, 2.86 (2.90) | 24 j, 189.0 mm, 1983 st, 2.97 (3.09) | 24 j, 206.3 mm, 1918 st, 2.84 (2.90) | 25 j, 203.4 mm, 1962 st, 2.84 (2.90) | 22 j, 186.1 mm, 1906 st, 2.84 (2.90) | 22 j, 183.3 mm, 1950 st, 2.84 (2.90) |
| text-sans-8 | 23 j, 239.5 mm, 2457 st, 3.01 (3.11) | 27 j, 259.6 mm, 2539 st, 3.24 (3.35) | 27 j, 278.1 mm, 2473 st, 2.72 (2.78) | 27 j, 272.7 mm, 2525 st, 3.23 (3.27) | 23 j, 244.4 mm, 2443 st, 2.75 (2.78) | 23 j, 239.4 mm, 2495 st, 3.23 (3.27) |
| text-sans-16 | 32 j, 750.6 mm, 6165 st, 3.35 (3.37) | 37 j, 819.6 mm, 6130 st, 3.33 (3.41) | 29 j, 709.4 mm, 6133 st, 3.28 (3.32) | 32 j, 756.7 mm, 6084 st, 3.23 (3.41) | 29 j, 685.6 mm, 6148 st, 3.29 (3.32) | 31 j, 716.4 mm, 6092 st, 3.20 (3.23) |
| kerned-word | 25 j, 287.2 mm, 3192 st, 3.43 (3.66) | 25 j, 287.2 mm, 3233 st, 3.76 (3.83) | 19 j, 206.7 mm, 3129 st, 3.43 (3.66) | 19 j, 206.7 mm, 3178 st, 3.71 (3.83) | 19 j, 206.7 mm, 3129 st, 3.43 (3.66) | 19 j, 206.7 mm, 3178 st, 3.71 (3.83) |
| sun-crossing | 7 j, 148.7 mm, 2842 st, 3.56 (3.63) | 7 j, 148.7 mm, 2842 st, 3.56 (3.63) | 7 j, 77.3 mm, 2855 st, 3.62 (3.83) | 7 j, 77.3 mm, 2855 st, 3.62 (3.83) | - | - |
| sun-round | 7 j, 148.7 mm, 2841 st, 3.56 (3.63) | 7 j, 148.7 mm, 2841 st, 3.56 (3.63) | 7 j, 77.3 mm, 2854 st, 3.62 (3.83) | 7 j, 77.3 mm, 2854 st, 3.62 (3.83) | 7 j, 77.3 mm, 2854 st, 3.62 (3.83) | 7 j, 77.3 mm, 2854 st, 3.62 (3.83) |
| TS-13B-auto | 47 j, 530.1 mm, 6790 st, 4.15 (4.18) | 47 j, 530.1 mm, 6818 st, 4.16 (4.18) | 42 j, 437.8 mm, 6740 st, 4.10 (4.18) | 42 j, 437.8 mm, 6764 st, 4.14 (4.18) | - | - |
| TS-13C-auto | 9 j, 142.3 mm, 5704 st, 4.58 (4.99) | 12 j, 156.9 mm, 5716 st, 4.34 (4.40) | 9 j, 142.3 mm, 5688 st, 4.58 (4.99) | 11 j, 151.3 mm, 5697 st, 4.34 (4.40) | - | - |
| pear | 2 j, 72.0 mm, 4681 st, 4.45 (4.54) | 2 j, 72.0 mm, 4681 st, 4.60 (4.86) | 2 j, 63.0 mm, 4682 st, 4.37 (4.66) | 2 j, 63.0 mm, 4685 st, 4.57 (4.78) | - | - |
| dog-on-turf-6 | 49 j, 539.2 mm, 9758 st, 4.46 (4.55) | 49 j, 539.2 mm, 9760 st, 4.51 (4.64) | 47 j, 520.6 mm, 9755 st, 4.52 (4.57) | 47 j, 520.6 mm, 9743 st, 4.44 (4.48) | - | - |

- Reading so far: E (a glyph sees only its own neighbours) makes serif 8 and sans 8 worse: a glyph's last
  column has nothing after it to weigh, and the near-equal starts pick a variant at random. P (the glyph's
  pen line and advance stand for the unknown neighbours) brings setting 4 to setting 1's count or below on
  every text. The suns keep 7 jumps but travel 77 mm instead of 149.
- Next: the cross variant (real neighbours across glyphs), ablations (end only, rail only, no lookahead,
  margin), pictures.

## The switch

`SC_X_ENDS`, read at run time by the engine, commas between: `end`, `rail`, `ahead`, `pen`, `cross`.
Unset: main's behaviour. See the module docs of `pipeline/ends.rs`.

## How to run

Scripts are in the notes folder (`cargo.sh`, `measure.sh`); the probe runs as
`SETTINGS=1:0:false,3:2.5:true SC_X_ENDS=... TAG=... PROBE=texts,fixtures,sheets,pictures FONTS=serif=...,sans=...
cargo test -p stitchcraft-cli --test probe_ends -- --ignored --nocapture` with the rules' cargo settings.
