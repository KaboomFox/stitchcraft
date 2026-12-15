# HANDOFF: m13-moves-rule (M13.98, PROOF of the move rule, x/letter-joins SC_X_MOVES=c)

Brief: /home/claude/work/notes/moves-rule-proof-prompt.md. Notes: /home/claude/work/notes/moves-rule-work/.
Deleted before the pull request.

## Done
- Rule: `crates/stitchcraft-engine/src/moves.rs` (`Routing::sewn`, `on`, `SEWN_ANYWHERE` 1 mm, `ON` 0.3 mm),
  called from `assemble.rs` `join` before `Routing::run`. Scope: moves between elements automatic digitizing
  made (REQ-AUTO-053's scope), so Ink/Stitch files and elements with settings sew as before. No switch.
- Cases in `moves/tests.rs` (req_auto_053_* and diag_sc_i0914_a_move_whose_...); hand mutants all caught
  (notes `mutants-moves.out`, `mutants-2.out`).
- REQ-AUTO-053 amended (statement); roadmap row M13.98; machine-testing row; design page section; user page;
  changelog (Changed); fixtures `docs/fixtures/moves.svg`, `moves-main-933775f1.pes`; shots `auto-moves`,
  `auto-moves-main` declared (not yet rendered).
- Design sets: my build's 180 PES/DST equal the experiment's sAM byte for byte; main equals lj-sA.
  Table in notes `board-design.md`.

## Next
- Engine tests (debug), auto_photos (release), goldens bless (pictures, test sheets), shots, docs, api, perf,
  corpus (`mr_corpus.py`), photos board, REQ-AUTO-053 rationale numbers, PR.

## How to run
CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/moves-rule nice -n 19 cargo build --release --locked -p stitchcraft-cli
Sets: notes/moves-rule-work/run_sets.sh (labels mr-rule, mr-main).
