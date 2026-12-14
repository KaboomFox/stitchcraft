# HANDOFF: M13.95, automatic fills sew no outline by default (PROOF lane)

Branch `m13-fill-outline-off`, from origin/main d016230c. Brief: `/home/claude/work/notes/fill-outline-off-prompt.md`.

## Done
- Case `req_auto_051_a_design_sews_an_outline_round_each_fill_where_its_edge_shows_only_when_it_asks_for_them`
  (`crates/stitchcraft-engine/tests/suite/auto_neighbours.rs`): fails on main (unasked design sewed `red#2`, `blue#2`).
- Default `auto_fill_outline` = false (`auto/params.rs`). Testkit: `outlined()` now sets the outline on,
  `automatic()` takes the defaults.

## Next
- REQ-AUTO-051 statement/rationale; run engine suite; fix tests that read the default; goldens (bless), perf,
  shots, docs, changelog, roadmap row M13.95, machine-testing row; numbers before/after; PR.

## How to run
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/fill-outline-off nice -n 19 cargo …`
