# Hand-off: M13.92, a picture's satin column takes its pull compensation by its width

Proof lane. Brief: the lead's notes (margins and serif proofs), step 1. Deleted before the pull request.

## Done
- Requirements: REQ-AUTO-018 says a column has the pull compensation of its width (the rule of REQ-FONT-058);
  REQ-AUTO-016 and REQ-AUTO-029 point to it; REQ-FONT-058's last sentence says a picture's column takes it too.
- Case: `req_auto_018_a_column_has_the_underlay_and_settings_of_its_width` asserts 0.15, 0.2, 0.3, 0.4 by width.
- Code: `satin_settings::{column, satin_params}` and the end push in `columns.rs` use `letters::own_pull`.
- Docs: parameter text, `docs/src/user/stitches/automatic.md`, `image-to-embroidery.md` › Settings by width.

## Next
- Build, run the engine's and the CLI's whole suites, fix moved cases (main's number in the comment).
- Measure main beside the branch (photos, outlines, texts), held-out once, docs section + shots, PR draft.

## How to build
CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<target> nice -n 19 cargo ...
