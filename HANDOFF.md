# HANDOFF: M13.94 hairlines (proof attempt of experiment x/thin-parts f18c6fd2) — STOPPED, no pull request

Branch m13-thin-parts from main 6ea87d3c. A narrow part of a picture's area, and a run among its columns too narrow
for satin, sews as a satin column of its own width, floor 0.6 mm, spacing 0.4 mm, no pull, no underlay
(`crates/stitchcraft-engine/src/auto/hairline.rs`, hooked in `auto/mod.rs` `sewn`). A font glyph is untouched.
Only the code is here: no requirement, cases, diagnostic, docs or roadmap row (the brief stops before them).
`hairline.rs` still names placeholder ids (REQ-AUTO-236, SC-I0918) and emits SC-I0902 on its fallback; fix before any proof.

## Why it stopped (brief stop condition 2: "past the edge" worse on more pictures than better)

Main = release build of 6ea87d3c (notes/margins-serif-work/stitch-main2), branch = release build of this commit, no switches.
- Design set (21 drawings of x/thin-parts): past the edge better on 1, worse on 11 (band 0.1 mm); median 0.64 -> 0.90 mm.
- Held-out set (60 pictures, run once, no rule change after): better on 1, worse on 4 (t2-italic 1.03->1.25,
  t3-caps-4mm 0.64->1.15, t4-long-6mm 0.50->0.75, t6-accents-nonlatin 0.88->1.12); 12 pictures changed.
Thickness, not formally a stop but near it: t6-accents-nonlatin thickest 3.95 -> 4.13 fills (all 4 placements 4.08-4.13,
0.0 mm2 at 4 fills by `inspect`); l4-seal 3.46 -> 3.83 (placements 3.73-3.91 against 3.46-3.55).
Gains: held-out bare % better on 7, never worse; t2-italic bare 51.1 -> 6.8, t3-caps 30.5 -> 2.7, t4-long 50.1 -> 6.4;
threads to cut better on 9, worse on 1. Design set bare 34.2 -> 3.7 %, thin bare 35.0 -> 3.9 %, stitches 1.87 x.
Pictures looked at (text, badge, snowflake, seal, capitals) read better than main.

Numbers and pictures: notes/thin-parts-proof-work/ (design-stops.md, heldout-stops.md, heldout/vs_main.md, pics/).
Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/thin-parts-proof nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
Next (the lead's call): the worse "past" comes from where the columns' ends and travel land, as the experiment said
(travel across letters, square ends at corner cuts); a fix of that is a new experiment, not this proof.
