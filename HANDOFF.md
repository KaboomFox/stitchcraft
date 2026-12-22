# HANDOFF: M13.90 corners of satin borders (PROOF; branch m13-border-corners, wt/corners-proof, targets/corners-proof)
Port of `x/border-corners` and `x/border-tips` (both kept). Notes `notes/corners-proof-work` (c.sh cargo, bb.sh LABEL release build, addbuild.py, wait.sh).
Code: `auto/mitre.rs` (rails), `satin/mitred.rs` (dividers, the tip's fan), `satin/short.rs` `closed` (bends), `pairs.rs`, `underlay.rs`,
settings `auto_mitred_corners`, satin `mitred_corners`, `closed_bends`; `SC-W0219`. One automatic setting turns all of it off.
Decided 2026-12-22: `curve` only on lines (as satin letters it thickens by 0.14 to 0.17 at the median; `cmpcol.py`); none of the 65 other design pictures changes.
Fan's numbers chosen: APART 0.55/0.5, DEPTHS (experiment label t7i; full tables t7k = 0.55/0.55).
Next: build `f1`, compare; cases REQ-AUTO-233/234/235, REQ-SAT-035/036/037; the 8 old failing cases; off = main's bytes; 300 corners under 1.2 s;
docs (RESULTS, GOLDENS placeholders), shots, API, mutants, perf, prepush, PR draft with golden-change.
