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

## STOPPED (brief's stop condition: a case got worse), 2026-12-15
Engine tests with the rule, failures (main -> rule):
- `auto_peaks::req_auto_073` (debug suite): TS-13C's digitized half thickest 3.89 -> 3.94 fills.
- `tests/auto_photos.rs` (release): req_auto_073/102 dog-running-6 thickest 3.60 -> 3.66; req_auto_067 area at
  3 fills or more (0.01 mm2): turf-6 2825 -> 2750, turf-9 2750 -> 2850, running-6 1900 -> 2150, running-9
  4725 -> 4750; req_auto_189/103 details last dog-running-6 3.51 -> 3.69 (both orders).
- req_auto_026 dogs: stitches astray unchanged (same 11); moves that show 5,5,5,4 -> 0,0,0,0; jump threads
  35,45,26,37 -> 42,50,33,43. No dog worse in thread that shows.
- `auto_fabric::req_auto_026`: button-abutting and button-stacked (moves, jumps) (6,0) -> (0,6).
- `auto_sheets::ts13_the_jump_threads_...`: TS-13B digitized (41,22) -> (44,22).
- ts13 sheets (restated in e8a193a6): TS-13B/C/D/E stitches 14,378/9,973/19,533/5,918 and top-half jumps 48/16/16/18;
  the relation `d > 2b only for TS-13B` now also holds for TS-13E (18 > 8): not restated.
Photos (31 design, photo style, main 933775f1 vs rule): thickest median 3.62 | 3.62 (C 3.93), 4 higher
(cat-8-stacked 3.63 -> 3.79), 2 lower; threads to cut 51 -> 69 (C 247); jumps in sight 44 -> 60; stitches
22,439 -> 22,516. Notes `board-images.md`, `board-design.md`, `auto_photos-rule.txt`.

## STOPPED AGAIN: the cause is not the locks (coordinator's step 2), 2026-12-15
One measurement, throwaway test (not committed), `Thickness::of` on each plan as the cases measure it,
thread at the thickest spot by element and role, main (rule switched off by hand) beside the rule.
Notes `split-rule.txt`, `split-main.txt`, `at-rule.txt`, `at-main.txt`.
- TS-13C digitized: rule's spot (36.60, 21.49) 3.94, 0 lock thread; main there 3.83 (main's own spot (26.10, 7.49)
  3.89, the rule 3.89 there too). The +0.12 is top thread of the face fill (0.19 -> 0.27) and the eyes (1.04 -> 1.08),
  the eye-lines the same (2.34): fill rows the cap's last pass took on main and leaves with the rule.
- dog-running-6: rule's spot (40.88, 46.35) 3.66, 0 lock thread; main there 3.39 (main's spot (40.88, 43.85) 3.61,
  same with the rule). +0.24 travel of vc:66 (a run under later shapes that main did not sew there: a move the rule
  refused, routed under) and vc:19's top 0.78 -> 1.00, vc:38's 0.80 -> 0.69 and 0.41 -> 0.33 (the cap takes other
  rows).
- dog-on-turf-9's spot has 0.16 fills of lock thread, but its thickest is unchanged (3.67).
- The details-last runs (3.51 -> 3.69) were not split.

## Next (if the lead goes on)
- Engine tests (debug), auto_photos (release), goldens bless (pictures, test sheets), shots, docs, api, perf,
  corpus (`mr_corpus.py`), photos board, REQ-AUTO-053 rationale numbers, PR.

## How to run
CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/moves-rule nice -n 19 cargo build --release --locked -p stitchcraft-cli
Sets: notes/moves-rule-work/run_sets.sh (labels mr-rule, mr-main).
