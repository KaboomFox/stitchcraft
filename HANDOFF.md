# HANDOFF: x/border-corners (EXPERIMENT lane, never merged)

Cut from origin/main b174f477. Work folder: `/home/claude/work/notes/border-corners-work` (pictures in `pics/`, binaries in
`bin/`, `bin/stitch-v7` is the final one). Scripts and tables are copied to `x-notes/border-corners/`. "C" is the other
open digitizer. Steps 1 to 3 are done; what is left is the lead's choice (see Recommendation).

## Round 2 (in progress)

Build labels (binaries in the work folder's `bin/`): `v7` is round 1's final one, `new` is `bin/stitch-r7`, this commit's code.

- Done, 1 (round joins): spacing in the fan at the divider's end is measured where the needle goes, pull included, not where
  the rail is drawn, so the arc gets the stitches it needs (`turns_as_sewn`, round and bevel joins only, `pairs.rs`).
- Done, 2 (short sides): a second try (`Try::Tight`) for a line of which a corner couldn't be made: each rail of a side is cut
  where its own corner needs it, the divider keeps room in a narrow tip, and rungs that cross are left out.
- Done, 3 (gentle turns): the underlay doubled in the divider; it now leaves out the corner's shortened pairs (`unspurred`).
- Left: measure `new` on all drawings, byte checks, tables, pictures, the sew-out file.

## The switch: `SC_X_BORDER_CORNERS`, words `mitre` and `end`, joined by a comma

- `mitre` (`crates/stitchcraft-engine/src/auto/border_corners.rs`): a stroke, closed or open, with any join, keeps ONE
  column. At each point where its line turns 29 degrees or more its inner rail runs out along the line that divides the 2
  sides, to 0.3 mm (the shortest stitch) short of the outer edge, and back; rungs square to each side reach that divider,
  so the stitches stay square and shorten into the corner. The outer rail is the painted edge (miter, round, bevel). Past
  the miter limit it runs from the bevel to a point one stroke width past it (the owner's "we need the point").
  Underlays stay out of the divider (`underlay_skips_spurs`, an experimental setting set only on these columns).
- `end`: a closed column stops one spacing (0.4 mm) short of its start, where main sews its last pair on its first.
- A line whose corner can't be made sews as main does, with `SC-W0219` saying how many corners and why.
- `SC_X_BC_FROM`, `_FAN`, `_SHORT`, `_OVER`: the measures' numbers (29 deg, 0.3, 0.3, 0.2 mm). `SC_X_BC_DUMP` prints rails.

It isn't the earlier method (a column per side): that added starts, ties and moves, and took only miter joins over 60
degrees. Its square join shows a step in the outer edge. The mitre as one column has no more starts than main.

## Step 1: main and C, before building

- Census (`census.py`, from `stitch expand` of every design picture): 11 of the 69 pictures it reads sew any satin (the rest
  sew rows and runs); 5 have a satin that turns 30 degrees or more, 30 corners: a hexagon outline (1.2 mm, 60 deg, miter), a
  badge outline (1.6 mm, 45 deg, round), 2 banners (3 and 4 mm, 90 deg, round), a chamfered patch (3.5 mm, 45 deg, round).
  The 7 typed texts sew by `lettering` and are not in the census. No photo has one.
- 98 invented drawings beside them (`drawings.py`): 423 corners, turns 30 to 160 deg, 1.2 to 5 mm, both joins.
- What is wrong on main: 30 to 60 deg, the stitches lean along the side; 70 to 100, a fan with slits outside; over 100, long
  stitches along the edge with bare cloth between; past the miter limit, a square spike 4 half widths long. C is clean to
  the corner and piles 4 to 17 fills on it, and stops short of a sharp tip.
- On main today: `auto/ends.rs` `mitred` and `legs` (REQ-AUTO-178) sew an OPEN line's miter corners over 60 deg as a column
  per leg. Not on main: closed outlines, round joins, the square join, the point past the limit, the plain bevel
  (`normalize/offset/generator.rs` `limited_miter` squares it off).

## Step 3: main, switch, C (tables: `table-step3.md`, `table-corners.md`, `table-board.md`, `worse.txt`)

- Medians per corner are in `table-step3.md`; the design scoreboard is in `table-board.md`: nothing past a band is worse.
- Off: 76 of 76 design pictures byte for byte main (31 photos and 15 texts among them). `mitre` changes 5 of 76 design pictures, `mitre,end` 11; no photo, no text.
- Jumps: 107 on main and with the switch over the 109 drawings; 991 and 981 mm.

## Worse, or not solved

- 44 of 453 corners read over 0.3 fills thicker than main's (18 of them at 28 to 49 deg, 13 over 128 deg); 10 of the 44 are over
  3.25, all on patches with a ground or 5 mm wide. All 453 but 13 are at or under C's.
- A heart's notch at 1.5 and 2.4 mm (both sides curve away): bare 0.5 to 2.7 % and 0.2 to 1.6 %.
- Round joins: a nick of about a thread's width in the outer edge at the corner; main's edge is smoother there.
- 5 of 98 drawings keep main's fan with SC-W0219: strokes nearly as wide as their sides are long.
- Needle points in 1 mm2 rise by 1 to 3 at the median, to 15 at the most (main 14, C 33).

## x/patch-border

It changes `auto/neighbours/under.rs` and the plan command, this branch neither: `git merge-tree` conflicts in HANDOFF.md only.
They were not sewn together.

## How to run

`sh build.sh LABEL` (work folder), `builds.json` names binaries and switches, then `run.py WHO`, `table1.py main,switch,C`,
`worse.py`, `pics.py OUT realistic main,switch,C NAME:CORNER...`, `board.py` after `run_ql.py ... --label bc-switch`.

## Recommendation

Prove `mitre,end` as one roadmap step (the outline-corner step), and sew one 90 degree and one 45 degree corner first.
