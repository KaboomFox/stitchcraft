# HANDOFF: M13.90 corners of satin borders (PROOF; branch m13-border-corners, wt/corners-proof, targets/corners-proof)
Port of `x/border-corners` 1fff8d85b (`mitre,end`, the end 0.3 mm). Notes: `notes/corners-proof-work` (c.sh cargo, build.sh LABEL,
addbuild.py registers a build for `notes/border-corners-work` scripts, with `auto_stops=0`: the measured builds had no stops).
Code: `auto/mitre.rs` (rule), `auto/mod.rs` `columns`, `auto/params.rs` `auto_mitred_corners`, satin `mitred_corners`,
`underlay.rs` `round_corners`, `compensation.rs` `turned`, `pairs.rs`, `SC-W0219`. Old rule REQ-AUTO-178 stays: it's what sews
with the setting off, and where a corner can't be made.
Next: build p1, compare with `e3` (rows/e3), then requirements and cases, docs, mutants, perf, prepush, pictures, PR.
PAUSED 2026-12-22 for the experiment `x/border-tips` (tips and bends), asked by the lead. State of the proof: code, cases, docs text,
requirements written. Open: shots and generated docs/API not run; RESULTS and GOLDENS are placeholders in image-to-embroidery.md and
CHANGELOG.md; the engine's suite (t3.log) failed 10 cases that set or record the old corners: auto.rs (2: set the setting off),
auto_bare_base (1), auto_pull_in (2), auto_smooth_edges, ts13 sheets: look at each; then mutants, perf, prepush, pictures, PR.
