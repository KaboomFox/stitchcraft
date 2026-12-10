# HANDOFF: m13.83-column-ends (PROOF lane, deleted before the pull request)

Roadmap row M13.83: the sewing order chooses where an open automatic satin column starts and ends. The
accepted prototype is `origin/x/column-ends` (setting `end,rail,ahead,pen`); this branch builds it for real.

## Design (what differs from the prototype)

- `crates/stitchcraft-engine/src/generators/satin/turn.rs`: a `Turn` (reversed, swapped), the settings that
  sew a column turned (`turned`: `reverse_rails`, `swap_satin_rails`, the per-side `SIDES`, per-end `ENDS`
  and `ACROSS` positions), and `ends`: where a column starts and ends, read from its rails without sewing it.
- `crates/stitchcraft-engine/src/pipeline/ends.rs`: the choice. Every turn is weighed from `ends` (no
  generation); only the chosen turn is generated, once. Join before counted only when the column starts
  where it is drawn to (a column that starts near the needle starts there every way). Join after to what the
  next element offers in every way. A glyph weighs the pen line and the advance line in place of a missing
  neighbour.
- `pipeline.rs` (`from_sewing`): the plan records the design element with the turned settings (`turned`
  cells), not the drawn element.
- Requirement: `REQ-AUTO-221` (to be written in `conformance/requirements.toml`).
- No setting and no environment switch.

## Numbers so far

Baseline on main (d1b184a5) in the notes folder `rows.tsv` (probe `apps/stitchcraft-cli/tests/probe_ends.rs`,
copied from the prototype, plus `shapes`; it is removed before the pull request).

## Next

1. Build, run the new tests, measure the branch, compare with the prototype's table and main.
2. The web shape (coordinator): the prototype makes it worse by one move; find why with a failing case.
3. Pictures, STATUS.md, then the full bar.

## How to run

Notes folder `/home/claude/work/notes/m13.83-column-ends-work/`: `cargo.sh` (rules' cargo settings; `SRC=`
another source folder), `measure.sh` (`TAG`, `ONLY`, `PROBE`, `OUT`), `main-src/` (main's source, for
baselines), `shapes/shapes.py` (the ten invented drawings, written to `shapes/svg`).
