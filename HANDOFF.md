# Hand-off: M13.92, a picture's satin column takes its pull compensation by its width

Proof lane. Brief: the lead's notes (margins and serif proofs), step 1. Deleted before the pull request.

## Done
- Requirements: REQ-AUTO-018 says a column has the pull compensation of its width (the rule of REQ-FONT-058);
  REQ-AUTO-016 and REQ-AUTO-029 point to it; REQ-FONT-058's last sentence says a picture's column takes it too.
- Case: `req_auto_018_a_column_has_the_underlay_and_settings_of_its_width` asserts 0.15, 0.2, 0.3, 0.4 by width.
- Code: `satin_settings::{column, satin_params}` and the end push in `columns.rs` use `letters::own_pull`.
- Docs: parameter text, `docs/src/user/stitches/automatic.md`, `image-to-embroidery.md` › Settings by width.

## Narrowed (lead's decision, 2026-12-13)
The rule is for a line's column only (`auto::columns` in mod.rs sets `letters::own_pull`); a part's column keeps
`auto_pull_compensation_mm` as on main, and `columns.rs` is as on main. Outlines keep the whole gain (same
numbers as the first build). Target folder for this branch: /home/claude/work/targets/m13.92.

## Next
- Engine suite on the narrowed rule; re-record moved cases with main's number; held-out run 2; docs numbers,
  roadmap row; shots, api, fmt, prepush; draft PR.

## STOPPED (2026-12-13): the brief's stop conditions are met; no pull request
The engine's suite fails 30 cases (list in the lead's work folder). Two cannot pass without weakening:
- REQ-AUTO-073 (`auto_peaks.rs`, list that only shrinks): the 2 buttons come back above the cap,
  button-abutting 3.233 -> 3.314, button-stacked 3.175 -> 3.363 fills; TS-13B 3.397 -> 3.510, TS-13D 3.746 -> 3.902.
  Lower: badges 3.989 -> 3.850, pear 3.977 -> 3.686, lettered patch 3.857 -> 3.732.
- REQ-AUTO-007 (`auto_pictures.rs`): the badges' shared edges covered once pulled in 0.9720 -> 0.9596, under 0.96.
Outlines (strokes) sew far nearer their painted edge: star 1.5 mm 0.60 -> 0.38 mm past, square 2.4 mm 0.55 -> 0.40.

## Next (if the lead decides to go on)
- Build, run the engine's and the CLI's whole suites, fix moved cases (main's number in the comment).
- Measure main beside the branch (photos, outlines, texts), held-out once, docs section + shots, PR draft.

## How to build
CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<target> nice -n 19 cargo ...
