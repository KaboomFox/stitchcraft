# HANDOFF: x/corners (EXPERIMENT lane, never merged)

How the corners of stroked outlines sew, and what a very thin stroke sews as. Cut from x/small-letters
(3a205615), called "base": with no `SC_X_` switch set it sews as base.

## How to run

- Switches, all read in `crates/stitchcraft-engine/src/auto/x_corners.rs`: `SC_X_DUMP` (each automatic
  stroke's column writes centre line, rails, rungs to stderr as `XDUMP {json}`), `SC_X_BEVEL` (a miter past
  its limit bevels, as SVG paints it), `SC_X_CORNERS=mitre|square` (a closed outline sews a column per side
  between its corners turning more than 60 degrees).
- Build: `cargo build -p stitchcraft-cli --bin stitch` with the machine's settings. The samples, measures and
  sheets are made by a script in the notes folder (not in the repository).

## Status

In progress: (a) cause found, (b) first numbers. See below as it fills in.
