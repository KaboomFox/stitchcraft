# HANDOFF: M15.19, an even zigzag for narrow columns

Delete this file in the last commit before the pull request.

## State

- Built: `even_zigzag` (satin setting, StitchCraft's, off by default, satin column method only) in
  `crates/stitchcraft-engine/src/generators/satin/`: `pairs::even` (each section into the fewest equal steps
  no longer than the spacing, a pair every half step), `pairs::ring`, `pairs::even_run` (the needle's order),
  `short::inset_run`, `Splitter::sew_run`; `mod.rs` `top_stitches` takes that way when it is on.
- `auto_even_zigzag_below_mm` (rule, 2.5 for now, to be measured) and `satin_settings::even_zigzag` set it on
  narrow automatic columns; the differential (`stitchcraft-testkit/src/inkstitch.rs`) sets the rule to 0.
- Requirements `REQ-SAT-033`, `REQ-AUTO-219`; cases `crates/stitchcraft-engine/tests/suite/satin_even.rs`.

## Next

1. Cases pass; then the pictures and numbers of the brief, step 2, main beside the branch.
2. Measure the bound (0.7 to 4 mm), and the whole-column division against the per-section one.
3. Docs, regenerated pages, goldens, API, prepush, draft PR.

## How to run

    CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 \
      CARGO_TARGET_DIR=/home/claude/work/targets/m15.19 nice -n 19 \
      cargo test -p stitchcraft-engine --test suite satin_even

## Numbers so far

None yet.
