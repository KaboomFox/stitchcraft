# HANDOFF: M13.86 a photo sews its whole picture (PROOF lane)

Deleted in the last commit before the pull request.

## Done
- REQ-AUTO-221 written (conformance/requirements.toml); REQ-AUTO-150 says the photo style differs from the
  defaults in the background.
- Failing cases, before the fix:
  `req_auto_221_the_photo_style_sews_the_lowest_shape_and_other_styles_leave_their_ground_out`
  (crates/stitchcraft-engine/tests/suite/auto_settings.rs) and
  `req_auto_221_stitch_plan_sews_the_lowest_shape_in_the_photo_style_unless_a_setting_says_otherwise`
  (apps/stitchcraft-cli/src/commands/plan/tests.rs).
- docs/fixtures/layered-landscape.svg, drawn by hand, for the docs picture.

## Measured (2026-12-13, release builds, photos.py vt cutout / vt stacked)
Tables: /home/claude/work/notes/m13.86-work/photos-main.txt and photos-branch.txt, and the design doc's
"A photo's lowest shape, measured". All 18 traces 0.3 % bare at most on the branch (main up to 74.7 %).

## Next (after the fix, committed)
- The fix: `(IGNORE_BACKGROUND, "false")` in the photo preset (crates/stitchcraft-engine/src/auto/rules.rs),
  help text, docs, a shot of the layered landscape (picture + logo/photo panels), machine-testing list,
  roadmap row, ROADMAP.md.
- Measure the 9 photos with /home/claude/work/notes/x-photos-work/photos.py (PHOTOS_US, PHOTOS_TAG=-m1386,
  `vt cutout` and `vt stacked`), main's release binary beside the branch's.

## How to run
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/m13.86 nice -n 19 cargo …`
