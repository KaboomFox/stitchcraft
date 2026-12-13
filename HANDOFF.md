# Hand-off: compat-craft-geom (removed before the pull request)

Brief: the nightly `compat` workflow fails on main (runs 48729137733 of 2026-12-11, 48941853921 of 2026-12-12).

## Causes, verified

1. `track (main)`, Level A: `no matching package named vectorcraft-geom` (run 48941853921, track (main) log).
   VectorCraft `e9f767728a` (2026-12-06) removed `crates/geom`; its workspace takes `craft-geom` from
   `storytold/craft-libs` at a pinned `rev` (`abf735f1…` on main `6c265235f4`). v0.25.2, v0.25.3 and the
   `release` branch (`c390b247d7` = v0.25.3) still have `vectorcraft-geom`. The contract uses `BezPath`,
   `FillRule`, `PathData::from_bezpath`, `Point`, `Rect`, `shapes::{rectangle, ellipse}`: same exports and
   signatures in both; `rectangle` and `ellipse` are identical; `from_bezpath` differs only for a closed
   contour of one curve or of zero length.
2. `moves into VectorCraft (main)`: not geometry. Log: `rustc 1.99.0 is not supported by the following
   packages: stitchcraft-* requires rustc 1.100`. VectorCraft `64249d1ce7` (2026-12-07) raised
   `workspace.package.rust-version` to 1.100 and pins `rust-toolchain.toml` 1.100.0; joined, our crates
   inherit 1.100 while the folder's own `rust-toolchain.toml` pins 1.99.0.
3. `traced-photo` (not ours): main says "stopped at its instruction budget (up to 11456936000 …)" where the
   scenario expects "exceeded its instruction budget".

## Done

- `xtask/src/compat/geometry.rs` + `prepare_contract`: template without a geometry line, `geom` added from
  `cargo metadata`; contract imports `geom::`.
- `xtask/src/join.rs`: `toolchain()` and its test; run() removes our `rust-toolchain.toml` when VectorCraft
  pins one.
- Docs: compatibility-gate.md (Level A), ADR-0011 (Joined), vectorcraft-integration.md (facts table).

## Measured

- Reproduced cause 2 locally (VectorCraft main 6c265235f4 + this branch's HEAD at 9d4fd5c8 as `stitchcraft/`,
  `cargo xtask compat join ..` then `cargo xtask ci --group lint`): exit 101, `stitchcraft-* requires rustc 1.100`.
- `cargo test -p stitchcraft-xtask`: 367 + 2 passed (with geometry.rs and the toolchain test).
- Item 3: VectorCraft `a44087b097` ("Fix #8352: a stopped export names the plug-in and the limit", in main on
  2026-12-09, in no release) rewords a stopped export to "the exporter “…” stopped at its instruction budget
  (up to N instructions for this export): no file was written"; the scenario's `fails` and `OVER_BUDGET`
  (`xtask/src/compat/scenario.rs`) say "exceeded its instruction budget". Not changed (brief).

- Cause 1b, hidden behind cause 1: with the geometry fixed, the contract against main stopped at
  `vectorcraft-js@0.25.3 requires rustc 1.100` (contract built with our 1.99.0). Fix: `compat/toolchain.rs`,
  the contract builds with the toolchain VectorCraft pins at the ref (1.100.0 on main), ours where none.
- `cargo xtask compat contract --ref 6c265235f4…` (main): 25 passed, geometry craft-geom rev abf735f1, Rust
  1.100.0 (log notes/compat-geom-work/contract-main-6c265235-pass.log). Without the fonts CI builds in.
- rustup updated itself 1.28.2 -> 1.29.3 during the first toolchain check; `--no-self-update` added since.

## How to run the gate here

`target` in the worktree is a link to /home/claude/work/targets/compat-geom (the gate reads `<root>/target`).
`cargo xtask compat contract --ref <sha>`; log in /home/claude/work/notes/compat-geom-work/contract-main.log.

## Plan

- Contract: the template has no geometry line; `prepare_contract` asks `cargo metadata` which geometry
  crate the target's `vectorcraft-plugins` depends on, and adds it as `geom` (code `use geom::…`).
- Join: when VectorCraft pins a toolchain, joining removes ours as it removes our Cargo.toml and lock.

## Settings

`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/compat-geom nice -n 19 cargo …`
VectorCraft clone: /home/claude/work/notes/compat-geom-work/vc (read-only).
