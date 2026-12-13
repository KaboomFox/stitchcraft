# HANDOFF: M13.83 proof (branch m13.83-column-ends-proof, from main 02918670)

PROOF lane. Roadmap row M13.83: an automatic column starts at the nearer end. Deleted before the pull request.

## Done

- `sewn_from_end` (StitchCraft setting, satin column method): the column lays the needle points it lays from
  its start, every layer and the top stitches turned round (`Layer::mirrored`, `Column::counted`); the 2 passes
  of an end point go to the line's start between them (`Guides::passes`). `REQ-SAT-034`.
  Why a setting, not `reverse_rails`: drawn the other way the pairs are placed from the other end, so the zigzag
  underlay lays every needle point elsewhere (`req_sat_034_…` shows it). Ink/Stitch columns stay as they are.
- The order (pipeline/ends.rs, from the experiment branch m13.83-column-ends): 4 ways per automatic open column
  (`sewn_from_end` and `swap_satin_rails` with the sides' settings), a run weighed over its whole length,
  planned again from the needle at each column. Work budget once per design; `SC-I0929` when it runs out.
  `REQ-AUTO-223`.
- Tests: generators/satin/turn/tests.rs, pipeline/ends/tests.rs, tests/suite/auto_nearer_end.rs (the sun in
  code); auto_tour's sun travel 149.1 mm became 77.3 mm.

## Next

Requirements text, measure (probe, not committed: notes folder), goldens, docs, shots, api, prepush.

## How to run

Notes: /home/claude/work/notes/m13.83-proof-work/ (`cargo.sh`, `run.sh BINARY` with the probe copied from the
experiment branch into apps/stitchcraft-cli/tests/probe_ends.rs, never committed; `rows.tsv`).
