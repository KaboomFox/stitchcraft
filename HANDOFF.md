# Hand-off: M13.99, a letter's small piece is kept (PROOF lane)

Brief: `/home/claude/work/notes/specks-rule-proof-prompt.md`. Experiment: branch `x/letter-joins`, HANDOFF section 7,
commit fadad008 (`SC_X_SPECKS=keep`). Base: origin/main c48086ce (M13.98 merged).

## The rule

A speck (an automatic area or part under its smallest area) that shares no edge with an automatic area sews as
drawn when it is at least 0.3 mm wide on average (its area over its length, the longest distance between 2
points of its outline) and lies within 1 mm of a part its own shape keeps. Any other is left out (`SC-I0905`).

## Done

- Cases in `crates/stitchcraft-engine/tests/suite/auto_neighbours.rs` (`req_auto_008_*`: dot, full stop, thin
  stem, sliver, far spot).

## Next

- Code in `crates/stitchcraft-engine/src/auto/neighbours/specks.rs`, unit cases for the bounds, requirement,
  docs, numbers on the 45 design pictures, goldens, PR.

## How to run

Cargo: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/letter-pieces nice -n 19 cargo ...`. Notes and binaries:
`/home/claude/work/notes/letter-pieces-work/` (`bin/stitch-main` is c48086ce).
