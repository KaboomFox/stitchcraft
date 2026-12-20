# HANDOFF: x/small-text (EXPERIMENT lane, never merged)

Small plain text (4 to 5 mm) sews more stitches and thicker than C's. Cut from `origin/main` 83dfb453 (M13.100 merged).
With no `SC_X_` variable set this branch should sew as `main` (not yet shown on the corpus).

**Continued 2026-12-20.** Step 1 done: the release build compiles with both switches, no fix needed
(`bin/stitch-x` in the notes; wrappers `bin/stitch-ends`, `bin/stitch-rows`, `bin/stitch-both` set `SC_X_SMALL`).
Step 2 done: with no switch the branch sews main's 1,455 corpus texts byte for byte (`corpus_run.py`, 0 of 1,455
files differ from `bin/stitch-main`).

## Switches (built)

- `SC_X_DUMP_PLAN=FILE` (from x/letter-joins, `apps/stitchcraft-cli/src/commands/plan/xdump.rs`): the planned stitches
  with element and role. Changes no stitch.
- `SC_X_SMALL=ends` (`crates/stitchcraft-engine/src/x_small.rs`, hooked in `pipeline.rs` where a glyph's element gets
  its `Neighbours`): a glyph's piece sewn as rows gets the design's needle and the next element's `Approach`, both
  taken into its frame (`Frame::local`), so the tatami route starts nearest the letter before and ends nearest the
  letter after. On main it gets neither, and starts and ends at its first row's start. Assembly ties only where the
  thread is cut (`assemble.rs::join`), so no change is needed for "a letter reached by a sewn move ties neither in nor off".
  This breaks `REQ-FONT-047` (a glyph sews the same wherever it stands) for rows glyphs, on purpose.
- `SC_X_SMALL=rows` (`generators/tatami/stitches.rs`, new field `Stitching::clear`, 0 everywhere but here; set in
  `generate.rs::fill_settings`): on a piece sewn as rows (marked by `auto::rows::settings`: tatami, no underlay,
  `pull_compensation_mm` 0.2, `expand_mm` 0), a grid point keeps min(stitch / 4, 0.5 mm) from both ends of its row, as
  C does. It applies to every rows piece, glyphs and pictures' narrow parts alike. Not built: C's section order
  (rows joined into sections with doglegs along the rows) and its travel rules. Decide that after measuring `rows`.

## Answers (main 83dfb453, 30 plain same-face texts: 15 faces at 4 mm and 15 at 5 mm, words Sages / sass / camp in turn)

### 1. Runs: the moves between letters

`q1.py` (C's needle points given the piece of our nearest top point; median fit 0.13 mm).

| | moves between letters | sewn | cut | gap when sewn | gap when cut | least gap between the 2 letters, at cuts |
|---|---:|---:|---:|---:|---:|---:|
| ours | 100 | 15 | 85 | 2.62 mm | 3.64 mm | 0.16 mm |
| C | 118 | 84 | 34 | 1.17 mm | 4.31 mm | 0.23 mm |

- Runs per text: ours median 4 (mean 3.83), C median 4 (mean 4.37). At 4 mm both 3, at 5 mm ours 4 and C 6. So on
  current main the brief's "5 against 3" does not hold for this sample. It came from an older main and one word.
- Where the cuts fall: all 85 of ours are between letters. Of C's 101 cuts, 34 are between letters and 67 inside a
  letter (C writes a trim as 3 tiny jumps and the move; each counted once).
- Why: on main each glyph is sewn alone in its frame with no needle and no next element. Its fill starts at its first
  row's start and ends there, so the move to the next letter runs from one letter's start corner to the next one's,
  about an advance long (3.64 mm), and the move rule (`moves.rs`: sewn anywhere only up to 1 mm) cuts it. Yet all 85
  cut moves join letters whose stitches come within 1 mm (median 0.16 mm). C goes to the nearest piece next and sews
  the way across under its own unsewn rows and the hops of up to 1 mm between them (`route.rs`, `connect` in
  `design.rs`; it refuses a way over more than a few rows already sewn).
- Expected from `ends`: most letter moves under 1 mm and sewn, so fewer runs and locks. Not yet measured.

### 2. Rows (`q2.py` on the same 30 DST files)

| per text | ours | C |
|---|---:|---:|
| rows | 103 | 97 |
| needle points on rows | 251 | 219 |
| row stitches, median / mean | 1.00 / 1.06 mm | 1.10 / 1.20 mm |
| row stitches under 0.5 mm | 16.7 | 2.5 |
| stitches crossing the rows by > 0.6 mm | 16.5 | 10.0 |

Mean points per row by row length: 0-1 mm 2.12 against 2.00; 1-2 mm 2.32 against 2.14; 2-3 mm 2.93 against 2.75.

- Why: ours (`tatami/stitches.rs`, Ink/Stitch's rule) takes the row's start, every stagger-grid point past it, and the
  end unless it lies within 0.1 mm, so a grid point can land just past a row's start or just before its end. C
  (`stitch/fill.rs`, `needles`) keeps grid points min(len / 4, 0.5 mm) from both ends. Both use 3 mm stitches and
  stagger 4. That accounts for most of the +32 points.
- Travel: ours is the Euler-circuit route with underpath travel between stretches of rows. C groups rows into sections
  (a row over exactly one row before joins its section, going round a corner along the rows where a straight join
  would leave the shape), sews each back and forth, and goes to the nearest section next. That gives +6.5 crossing
  stitches per text for ours.

### 3. Locks on rows (`q3.py`, `q3b.py`)

- Lock stitches per text: ours 28 (4 mm 21, 5 mm 28), C 27 (4 mm 18, 5 mm 45). All of ours lie on the glyph's own
  rows, 16 of 28 along them (C 18.5 of 27 along x).
- At the thickest window: thickest 2.07 fills median, of which locks 0.41 (mean 0.40). Lock thread is there on 28 of
  30 texts.
- The thickest spot holds a tie-in AND a tie-off of the same glyph on 19 of 30 texts (two locks within 0.6 mm on 19,
  one on 5). Cause: the glyph starts and ends at the same corner (see 1), so its tie-in and its tie-off land 0.2 mm
  apart on its first row. The count of locks is like C's. What differs is that ours stack.
- `ends` should take both away at once: a letter left by a sewn move has no tie-off, and its end is no longer at its
  start.

## Next (in order)

1. Build: `cd /home/claude/work/wt/small-text && CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
   CARGO_TARGET_DIR=/home/claude/work/targets/small-text nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`
   (the deps are built, so it is only the workspace crates now). Fix any compile error.
2. Copy to `notes/small-text-work/bin/stitch-x`. Check that it sews main's files with no switch: `corpus_run.py bin/stitch-main main`,
   `corpus_run.py bin/stitch-x x0`, `corpus_cmp.py main x0` must say 0 changed.
3. `q1.py bin/stitch-x ends SC_X_SMALL=ends`, `q3.py ... ends SC_X_SMALL=ends`, `q3b.py bin/stitch-x SC_X_SMALL=ends`,
   `q2.py out/q1-rows` after `q1.py bin/stitch-x rows SC_X_SMALL=rows`, and both together.
4. Corpus per switch with wrapper scripts that set `SC_X_SMALL` (as script-joins' `bin/stitch-join`); `corpus_cmp.py`, by
   height. Then the design sets (`quality-loop-work/run_ql.py KIND design --bin ... --label st-...`, `board_ql.py`) and
   10 design photos if `rows` changes pictures' shapes. Never `unseen`.
5. Pictures: `sheets.py main ends 9` etc., close views, thickness previews; look at all of them.

## Files

Notes folder `/home/claude/work/notes/small-text-work/` (copies of the scripts and main's results in `x-notes/small-text/`):
`q1.py BIN LABEL [VAR=VALUE...]` (writes `q1-LABEL.json`, DSTs in `out/q1-LABEL/`), `q2.py DIR...`, `q3.py BIN LABEL [VAR=VALUE...]`,
`q3b.py BIN [VAR=VALUE...]`; results `q1-main.log`, `q1-main.json`, `q2-main.log`, `q3-main.json`. Copied from script-joins-work
(paths fixed): `corpus_run.py`, `corpus_cmp.py`, `sheets.py`, `roles.py`, `cause_split.py`, `close.py`, `spot.py`, `area2.py`.
`bin/stitch-main` is main plus the dump (no switch code). No pictures yet. Corpus not run yet.
