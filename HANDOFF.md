# HANDOFF: M13.89 a photo's shapes are filled (PROOF lane)

Deleted in the last commit before the pull request. Stacked on m13.86-photo-whole-picture (#416).
The pull request is opened only once #416 is merged.

## Done
- REQ-AUTO-222 written; failing case
  `req_auto_222_the_photo_style_fills_every_shape_and_other_styles_choose_by_width`
  (crates/stitchcraft-engine/tests/suite/auto_settings.rs): on the M13.86 branch the stem sews satin and the
  wire a line in the photo style.

## Measured (2026-12-13)
/home/claude/work/notes/m13.89-work/table.md (photos.py, M13.86 vs M13.89), nothing-m1386.txt / nothing-m1389.txt
(shapes that sew nothing: 2 to 26 per trace before, 0 after). Landscape is unchanged byte for byte; pond-patches.svg
added for the docs picture.

## Next (rule committed)
- `(STITCH, "fill")` in the photo preset; check nothing is lost silently (a narrow part filled).
- Measure the 9 photos (photos.py vt cutout / vt stacked) with release builds of M13.86 (notes/m13.86-work/stitch-branch)
  and this branch; count shapes that sew nothing (svg paths minus SC-I0901's count).
- Docs, shots (auto-layered photo panel moves), machine testing, roadmap, ROADMAP.md, automatic.md cut-out note.

## How to run
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/m13.86 nice -n 19 cargo …`
