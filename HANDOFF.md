# Hand-off: M15.6 ends and serifs (branch m15.6-ends-serifs)

Deleted in the last commit before the pull request. A successor continues from this file alone.

## The step

Three rules, each built and measured alone against main (`41e92b6c2`), each left out with its numbers when it
meets a stop condition of the brief:

- (b) a stroke cut on a slant within 55° of square ends flat along its cut, stitches turning over the last
  1.5 cut-lengths;
- (c) a refused part with a hole is cut from an inside corner to its hole, then at its corners, kept only
  when every piece is a column;
- (a) a short slab serif is the end of its stem's column, which runs on to the serif's end and ends flat.

They are built in that order: (b) and (c) touch the fewest files, and (a) needs the others' measures.

## Status

- [x] measuring probe (outside the repository: the notes folder's `probe_m156.rs`, copied into
  `apps/stitchcraft-cli/tests/` and excluded from git; `state.sh STATE rings texts words` builds and runs it,
  `run.sh STATE corpus` runs the corpus) and main's texts
- [ ] main's corpus (running, slow in a debug build)
- [ ] (b) slanted ends
- [ ] (c) the hole cut
- [ ] (a) slab serifs
- [ ] requirements, tests, docs, generated pages, pull request

## How to run

Every cargo: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=<own target folder> nice -n 19 cargo …`, one at a time.

## Numbers so far

Main (`41e92b6c2`), texts in lines that fit the hoop, 4 placements 0 to 0.08 mm, debug build:

| text | stitches | jumps | travel mm | thickest median (max) | ms |
|---|---|---|---|---|---|
| serif 6 | 1,246 | 22 | 167.0 | 2.45 (2.60) | 416 |
| serif 8 | 2,719 | 22 | 187.7 | 3.22 (3.25) | 2,075 |
| serif 16 | 5,587 | 46 | 789.4 | 3.40 (3.49) | 4,494 |
| sans 6 | 1,923 | 23 | 190.0 | 2.86 (2.90) | 858 |
| sans 8 | 2,457 | 23 | 239.5 | 3.01 (3.11) | 1,180 |
| sans 16 | 6,165 | 32 | 750.6 | 3.35 (3.37) | 2,447 |

(b) slanted ends, measured alone against main (main's texts measured again beside it, same load):

| text | stitches | jumps | travel mm | thickest median (max) | ms main → (b) | SC-W1128 |
|---|---|---|---|---|---|---|
| serif 6 | 1,246 → 1,246 | 22 → 22 | 167.0 → 167.0 | 2.45 (2.60) → 2.45 (2.60) | 432 → 463 | 0 → 0 |
| serif 8 | 2,719 → 2,726 | 22 → 22 | 187.7 → 187.6 | 3.22 (3.25) → 3.22 (3.25) | 2,667 → 2,758 | 1 → 1 |
| serif 16 | 5,587 → 5,576 | 46 → 46 | 789.4 → 790.2 | 3.40 (3.49) → 3.40 (3.49) | 5,774 → 5,225 | 3 → 3 |
| sans 6 | 1,923 → 1,906 | 23 → 23 | 190.0 → 194.0 | 2.86 (2.90) → 2.86 (2.90) | 1,213 → 1,082 | 1 → 0 |
| sans 8 | 2,457 → 2,449 | 23 → 23 | 239.5 → 243.7 | 3.01 (3.11) → 3.01 (3.11) | 1,489 → 1,451 | 3 → 3 |
| sans 16 | 6,165 → 5,582 | 32 → **33** | 750.6 → 746.9 | 3.35 (3.37) → 3.32 (3.37) | 3,337 → 2,686 | 4 → 3 |

STOP: the sans text at 16 mm leaves one jump more than main. (b) is left out of this step, its code removed,
these numbers kept for the pull request and a new roadmap row. The open ring of the row's case sews flat at
30 to 50° with (b) (rails ending 1.79, 1.95 and 2.19 mm apart, the cut's length), and is filled on main.
