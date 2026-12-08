# HANDOFF: x/column-ends (EXPERIMENT, never merged)

The question: does a short join between letters stop turning into a jump thread when the ORDER chooses each
open automatic satin column's ends (drawn or reversed, rail 1 or rail 2 first)? Roadmap row M13.83. Branch
from `m15.19-even-zigzag` (5355101d5).

## Status

- Prototype written: `crates/stitchcraft-engine/src/pipeline/ends.rs`, hooked into `pipeline::from_sewing`
  (`joins_of`), helper `satin::turned` in `generators/satin/column.rs`.
- Probe: `apps/stitchcraft-cli/tests/probe_ends.rs`. Numbers: not yet.

## The switch

`SC_X_ENDS`, read at run time by the engine, commas between: `end`, `rail`, `ahead`, `pen`, `cross`.
Unset: main's behaviour. See the module docs of `pipeline/ends.rs`.

## How to run

Scripts are in the notes folder (`cargo.sh`, `measure.sh`); the probe runs as
`SETTINGS=1:0:false,3:2.5:true SC_X_ENDS=... TAG=... PROBE=texts,fixtures,sheets,pictures FONTS=serif=...,sans=...
cargo test -p stitchcraft-cli --test probe_ends -- --ignored --nocapture` with the rules' cargo settings.
