# HANDOFF: M13.94 hairlines (proof of experiment x/thin-parts f18c6fd2)

Branch m13-thin-parts from main 6ea87d3c. A narrow part of a picture's area, and a run among its columns too narrow
for satin, sews as a satin column of its own width, floor 0.6 mm, spacing 0.4 mm, no pull, no underlay
(`crates/stitchcraft-engine/src/auto/hairline.rs`, hooked in `auto/mod.rs` `sewn`). A font glyph is untouched.

Status: code in; measuring main beside the branch (design set, then the 60-picture held-out set once).
Scripts: notes/thin-parts-proof-work/score_proof.py (design set), heldout/score.py (HELDOUT_MAIN, HELDOUT_FIXES).
Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/thin-parts-proof nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
Next: stop conditions of the brief, then requirement, cases, docs, shots, roadmap.
