# HANDOFF: M13.105, a stop before the longest jump threads (PROOF, branch m13-jump-stops)
Done: rule (`crates/stitchcraft-engine/src/stops.rs`, called at the end of `pipeline::from_sewing`), settings
`auto_stop_jump_mm`, `auto_stops`, `SC-I0931`, cases (`src/stops/tests.rs`, `tests/suite/auto_stops.rs`),
requirements REQ-AUTO-231/232, design and user docs, changelog, roadmap, machine-testing row, shot `auto-jump-stops`.
Bar on 76 pictures: sum 28,587 -> 22,319 mm, worse on none, same stitches and thickest on all, off = main's bytes.
Next: recorded numbers in other packages, `cargo xtask docs|shots|api|conformance --bless`, hand mutants, prepush, PR.
