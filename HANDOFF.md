# HANDOFF: x/small-text (EXPERIMENT lane, never merged)

Small plain text (4 to 5 mm) sews more stitches and thicker than C's. Cut from `origin/main` 83dfb453 (M13.100 merged).
With no `SC_X_` variable set this branch sews as `main`.

## Switches

- `SC_X_DUMP_PLAN=FILE` (from x/letter-joins, `apps/stitchcraft-cli/src/commands/plan/xdump.rs`): the planned stitches
  with element and role, for measuring. Changes no stitch.

## Status

1. [ ] Question 1 (runs between letters), numbers.
2. [ ] Question 2 (rows: needle points on short rows, sections, travel), numbers.
3. [ ] Question 3 (where the locks lie), numbers.
4. [ ] Switches built.
5. [ ] Corpus, main beside each switch beside C; no switch = main byte for byte.
6. [ ] Design sets.
7. [ ] Pictures.

## How to run

Notes folder `/home/claude/work/notes/small-text-work/`: `q1.py BIN LABEL [VAR=VALUE...]`, `q2.py DIR...`.
Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/small-text nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
