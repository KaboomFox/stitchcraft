# HANDOFF: M13.90 corners of satin borders (PROOF; branch m13-border-corners, wt/corners-proof, targets/corners-proof)
Port of `x/border-corners` 1fff8d85b (`mitre,end`, the end 0.3 mm). Notes: `notes/corners-proof-work` (c.sh cargo, build.sh LABEL,
addbuild.py registers a build for `notes/border-corners-work` scripts, with `auto_stops=0`: the measured builds had no stops).
Code: `auto/mitre.rs` (rule), `auto/mod.rs` `columns`, `auto/params.rs` `auto_mitred_corners`, satin `mitred_corners`,
`underlay.rs` `round_corners`, `compensation.rs` `turned`, `pairs.rs`, `SC-W0219`. Old rule REQ-AUTO-178 stays: it's what sews
with the setting off, and where a corner can't be made.
Next: build p1, compare with `e3` (rows/e3), then requirements and cases, docs, mutants, perf, prepush, pictures, PR.
