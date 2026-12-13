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

## Measured (2026-12-13, probe of the experiment, debug, rows in the notes' rows.tsv)

Jumps / travel mm / thickest median (max of 4 placements), main 02918670 then branch:
sun-crossing 7/148.7/3.56(3.63) -> 7/77.3/3.56(3.63); serif-8 22/187.6 -> 20/175.8; serif-16 46/790.2 -> 42/693.1;
sans-6 23/194.0 -> 20/169.1; sans-8 23/243.7 -> 24/230.6 (OPEN: +1); sans-16 33/746.9 -> 30/653.7;
kerned 25/287.2 -> 18/198.6 (median 3.43 -> 3.60, max 3.66 same); TS-13B 47/530.1 -> 40/418.4; TS-13C same;
tree 6/115.7 -> 3/41.2 (max 4.67 -> 4.89); pear 2/72.0 -> 2/63.0 (max 4.54 -> 4.74); dog-6 49/539.2 -> 47/520.6.

## Open

- sans 8 mm: 24 jump threads against 23 (glyph planned alone weighs only x to the advance line; M15.27).
- REQ-AUTO-085 case fails: the traced c at 6 mm shows a pit 0.15 mm across (0.0225 mm²) at the end its
  walk-once column now ends at: the walk's last point there merges into the first top stitch (join rule).
- Goldens, shots, api, perf counts, prepush.

## How to run

Notes: /home/claude/work/notes/m13.83-proof-work/ (`cargo.sh`, `run.sh BINARY` with the probe copied from the
experiment branch into apps/stitchcraft-cli/tests/probe_ends.rs, never committed; `rows.tsv`).
