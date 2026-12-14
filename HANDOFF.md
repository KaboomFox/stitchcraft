# HANDOFF: x/letter-joins (EXPERIMENT lane, never merged)

Satin letters of about 6 to 12 mm come out thicker and rougher than C's (C fills letters with flat rows).
Baseline 2026-12-14: thickest spot, median of the design sets, ours 3.19 / C 2.28 (logos), 3.00 / 2.24 (text).
Cut from `origin/main` 65837cf2. With no `SC_X_` variable set this branch sews as `main`.

## Switches

- `SC_X_DUMP_PLAN=FILE` (`apps/stitchcraft-cli/src/commands/plan/xdump.rs`): `stitch plan` and `stitch
  lettering` write the planned stitches as JSON to FILE: each sewn stitch with its element and role, each
  digitized element's stitch type and whether it is a glyph, and the engine's thickest spot and its layers.
  Measuring only; it changes no stitch.

## Status

1. [ ] Measure where the thread of the thickest spots comes from (logos and text design sets, font corpus).
2. [ ] Try 1.
3. [ ] Try 2 (only if try 1 misses the stop).

## How to run

Notes folder `/home/claude/work/notes/letter-joins-work/` (outside the repository):
- `causes.py BIN LABEL [--set K=V] [--env K=V] [names]`: sews the design pictures of logos and text with the dump,
  replays the engine's thickness measure per element and role, and splits the thread at every spot of 3 fills or
  more by cause. Rows in `out/LABEL/`.

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/letter-joins nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.

## Numbers

(none yet)
