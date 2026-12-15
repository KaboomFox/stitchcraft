# HANDOFF: x/script-joins (EXPERIMENT lane, never merged)

Connected scripts sew thicker than C's at the joins of their letters. Cut from `origin/main` c48086ce.
With no `SC_X_` variable set this branch sews as `main`.

## Switches

- `SC_X_DUMP_PLAN=FILE` (from x/letter-joins, `apps/stitchcraft-cli/src/commands/plan/xdump.rs`): the planned
  stitches with element and role, for measuring. Changes no stitch.
- `SC_X_SCRIPT=join` (`crates/stitchcraft-engine/src/auto/x_script.rs`, hooked at the top of `auto::sewing`):
  the glyphs of one text, thread and settings whose areas overlap by more than 0.01 mm², and that sew as rows,
  become one glyph before digitizing: every member's outline under the non-zero rule, in the first member's
  frame, with the trim or stop after the last. C sets a text this way (all glyph outlines in one fill, non-zero).
  Each glyph is digitized alone in its frame (`REQ-FONT-047`), so the join has to happen before `glyphs::framed`,
  not in `auto/rows.rs`: there a shape is one glyph already.

## Status

1. [x] Cause confirmed on 6 script texts (below).
2. [x] Switch built.
3. [ ] Corpus, main beside switch beside C.
4. [ ] Design sets (text, logos, patches).
5. [ ] Pictures.
6. [ ] Plain faces: stitches by role against C (numbers only).

## Numbers

### 1. The cause (main c48086ce, `cause_split.py`, 4 grids 0.25 mm apart)

Thread at the thickest window, split by glyph: "own" is the glyph with the most top thread there, "other" the
rest of the glyphs' top thread.

| text | file thickest | own glyph top | other glyph top | with `join`: file thickest | C |
|---|---:|---:|---:|---:|---:|
| 1217 Lobster Two Bold Italic 6 mm Sages | 3.48 | 2.42 | 0.75 | 2.80 | 1.85 |
| 1340 Pacifico 4 mm sass | 2.84 | 1.74 | 1.05 | 1.89 | 1.59 |
| 974 Grand Hotel 8 mm camp | 3.05 | 1.61 | 1.55 | 1.92 | 1.99 |
| 1314 MonteCarlo 8 mm sass | 2.24 | 1.29 | 1.12 | 1.95 | 1.28 |
| 1404 Sacramento 8 mm sass | 2.56 | 1.37 | 1.27 | 1.78 | 1.53 |
| 1180 Kaushan Script 4 mm camp | 2.16 | 2.19 | 0 | 2.16 (no join) | 1.58 |

5 of 6: two neighbouring glyphs both sew top rows on the thickest spot (grid 0; grid 2 agrees). Kaushan's
thickest spot is one glyph's own rows (a fill on itself, the cause x/letter-joins found), and its letters
don't overlap there: the switch changes nothing on it. With the switch every thickest spot holds one glyph.

## How to run

Notes folder `/home/claude/work/notes/script-joins-work/`: `cause_split.py BIN LABEL IDX...` (corpus rows of
`margins-serif-work/s5-corpus.json`), wrappers `bin/stitch-main`, `bin/stitch-join`.

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/script-joins nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
