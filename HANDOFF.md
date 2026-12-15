# HANDOFF: m13-moves-rule (PROOF of the move rule, x/letter-joins SC_X_MOVES=c)

Brief: /home/claude/work/notes/moves-rule-proof-prompt.md. Deleted before the pull request.

## Done
- Rule in `crates/stitchcraft-engine/src/moves.rs` (`Routing::sewn`, `on`, `SEWN_ANYWHERE` 1 mm, `ON` 0.3 mm),
  called from `assemble.rs` `join` before `Routing::run`. Scope: moves between elements automatic digitizing
  made (same scope as REQ-AUTO-053's runs), so Ink/Stitch files sew as Ink/Stitch sews them.

## Next
- Compare outputs with the experiment's; tests (REQ-AUTO-053 amended); goldens; docs; numbers.

## How to run
CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/moves-rule nice -n 19 cargo build --release --locked -p stitchcraft-cli
