# HANDOFF: x/border-corners (EXPERIMENT lane, never merged)

Cut from origin/main b174f477. Work folder: `/home/claude/work/notes/border-corners-work`. Scripts are copied to
`x-notes/border-corners/`. "C" is the other open digitizer.

## Step 1 (done): main and C, before building

- Census (`census.py`, from `stitch expand` of every design picture): 11 of 69 pictures sew any satin (the rest sew rows
  and runs); 5 have a satin that turns 30 degrees or more, 30 corners in all: a hexagon outline (1.2 mm, 60 deg, miter),
  a badge outline (1.6 mm, 45 deg, round join), 2 banners (3 and 4 mm, 90 deg, round), a chamfered patch (3.5 mm, 45 deg,
  round). The 7 typed texts sew by `lettering` and are not in the census. No photo has one.
- 4 of the 5 have a ROUND join and all turn 92 deg or less. The earlier method (x/corners, x/point) took only miter
  joins turning over 60 deg, so on the design pictures it would have changed nothing.
- On main today: `auto/ends.rs` `mitred` and `legs` (REQ-AUTO-178) sew an OPEN line's miter corners over 60 deg as a column
  per leg. Not on main: closed outlines, round joins, the square join, the point past the miter limit, the plain bevel
  (`normalize/offset/generator.rs` still squares a miter off 4 half widths past the corner).
- 98 invented drawings beside them (`drawings.py`): 316 corners over turns 30 to 175 deg, 1.2 to 5 mm, both joins.
- Table: `x-notes/border-corners/table-step1.md`.
