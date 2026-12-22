# HANDOFF: x/border-tips (EXPERIMENT, never merged), cut from m13-border-corners 216f3fab (the proof of M13.90, paused)
`SC_X_BORDER_TIPS=tipfan,curve` (code `generators/satin/tips.rs`, `pairs.rs`, `compensation.rs`, `mod.rs`); no words = the proof's build.
- `tipfan`: the pairs whose outer point lies within 1 mm of a miter's tip (or that are under 0.5 mm) give way, the same length on both
  sides, to a fan: stitches from points 0.5 mm apart on each edge to the divider, every other one shorter, and one along the divider
  to the tip. Tips open like a right angle sew as far out as the sides do. `tip` (stitches across) was tried and is worse.
- `curve`: pairs lie the spacing apart where they sew, on the outside; crowded inner points move in, every 2nd, 4th and 8th by its own
  share (method read in C's Apache-2.0 code, written anew). Not along a corner's divider. Acts on EVERY automatic satin with
  `bend_open_percent` set, but not on an even zigzag.
Final build `notes/corners-proof-work/bin/stitch-t6` (d78095ea), label `t6`; sheets and tables `notes/corners-proof-work/tips/`.
Labels: main = main, p1 = the proof's build, t6-tip and t6-curve = one part alone.
Not done here: the 65 other design pictures (letters, parts, photos) with `curve`, and any test of the new code.
Back to the proof: merge main, `cargo xtask docs`, then the list in m13-border-corners' HANDOFF.md.
