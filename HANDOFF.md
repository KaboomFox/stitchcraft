# HANDOFF: m13-rows-rule (PROOF lane, M13.97)

Proof of the rows rule kept from the experiment `x/letter-joins` (its rule A: `SC_X_ROWS=all` with
`SC_X_ROWFIX=one,pieces,twice,ends`). Cut from origin/main d016230c. This file is deleted before the pull request.

## How the rule is expressed

- A new setting of automatic digitizing, `auto_narrow_rows` (Toggle, default on, `auto/params.rs`). On, and with
  `auto_stitch` left at `auto`, every part the rules sew along its middle (satin columns or a running stitch, a
  glyph's too) sews as rows; a glyph's dot too short for its lines still runs round (`REQ-FONT-067`). Off, or a stitch
  named: as main. Per shape, as `auto_stitch` is.
- Code: `auto/rows.rs` (gathering, pieces, settings), hooks in `auto::sewn` (mod.rs), `Sewn::rows` / `Shapes::rows` in
  `auto/neighbours` (no outline: `outline.rs`; no reach between pieces of one shape: `under.rs`).
- Requirements `REQ-AUTO-226` (rule), `-227` (pieces), `-228` (settings, no outline). `REQ-FONT-068` now reads
  "with `auto_narrow_rows` off". `REQ-AUTO-051` names the rows fill as having no outline.
- Testkit: `automatic()` and `outlined()` ask for the old behaviour (`auto_narrow_rows` false unless set);
  `in_rows()` is the new helper. Cases: `crates/stitchcraft-engine/tests/suite/auto_rows.rs`.
- Differences from the experiment, on purpose: a shape whose every part sews rows counts as a fill in `SC-I0901`
  (the experiment counted it a running stitch); the join of the parts charges the shape's own budget (the experiment
  used a fresh one); a shape that names its stitch keeps it (the experiment rowed it).

## Status

- [x] code ported; simplified after the first run (`rows.rs`: `on`, `Gathered`, `taken`, `pieces`, `add`, `settings`;
  `Digitized::rows` is a bool, every element of a shape sewn as rows has `Sewn::rows`).
- [x] release build bbf373ab: the 45 design pictures' 180 PES and 45 DST files equal the experiment's
  (`sets/KIND/design-rowsA/sewn/`), and the 1,455 corpus texts equal `corpus-sA.json` by sha. Board:
  `notes/rows-rule-work/board-proof.md`; corpus: `notes/rows-rule-work/corpus-summary-proof.md`.
- [x] engine tests green at 41f06410 (testkit `automatic`/`columns`/traced fixtures ask for columns; glyph test
  builders and TS-13 pictures too). CLI: lettering even-zigzag and hoop-sides cases updated; fixtures written.
- [x] merged origin/main 134bdcf6 (M13.95/M13.96 rows, REQ-AUTO-224).
- [ ] rerun engine and other packages' tests after the simplification and merge
- [ ] release build; golden pictures (`conformance/golden/pictures/*.pes`, written by `stitch export`); perf
  records (`cargo xtask perf --record`); `cargo xtask docs`, `shots`, `api`; changelog goldens list
- [ ] byte compare again with the final build (45 design pictures)
- [ ] prepush, hand mutants, PR

## How to run

`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/rows-rule
nice -n 19 cargo …`. Notes: `/home/claude/work/notes/rows-rule-work/`.
