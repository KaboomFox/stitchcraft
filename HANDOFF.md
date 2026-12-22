# HANDOFF: x/border-corners (EXPERIMENT lane, never merged)

Cut from origin/main b174f477. Work folder: `/home/claude/work/notes/border-corners-work` (pictures in `pics/`, binaries in
`bin/`, `bin/stitch-v7` is the final one). Scripts and tables are copied to `x-notes/border-corners/`. "C" is the other
open digitizer. Steps 1 to 3 are done; what is left is the lead's choice (see Recommendation).

## Round 2 (done; this section wins over the round 1 text below)

Build labels in the work folder's `bin/`: `v7` round 1's final, `new` round 2's (`stitch-r7`; `stitch-r8` only makes the `end`
length a number, `SC_X_BC_END`). Tables: `table-edge.md`, `table-round2.md`, `table-board2.md`, `worse2.txt`, `gap.txt`.

1. Round joins. Cause of the nick: in the turn round the divider's end the stitches were spaced where the rail is drawn, and pull
   sews them farther out, so 2 or 3 were missing. Sharply turning pairs are now also measured as sewn (`turns_as_sewn` in
   `generators/satin/pairs.rs`, round and bevel joins only). Notch in the sewn edge at 170 round corners, median / worst mm: main
   0.05 / 0.35, v7 0.07 / 0.51, new 0.05 / 0.16, C 0.04 / 0.31 (C pokes 0.51 / 1.17 past instead, new 0.04 / 0.07).
2. Short sides. The 5 drawings fell back for 3 reasons: no room for 2 inner corners on one side (star, diamond 4 mm, V at the
   tip), rungs crossing on a tight curve (heart), and 2 sides' rails meeting in a narrow tip (diamond 2.4, V). `Try::Tight` cuts each rail
   where its own corner needs it, keeps room in the tip and leaves out crossing rungs. All 98 drawings are made; `SC-W0219` stays
   for what can't be, and no drawing here reaches it now. Such a ring keeps its last pair on its first.
3. Gentle turns. The extra thread was underlay: contour and centre walk ran out along the divider and back. They now leave out the
   corner's shortened pairs. The chamfered patch: 1.66 main, 2.36 v7, 1.92 new, 3.59 C. Corners over 3.25 on a ground: 97 main, 94 v7,
   104 new, 137 C. They sit at the cap along the whole border, from border on ground, not from the corner. Less overlap at the divider
   (`SC_X_BC_OVER=0`) brought 105 to 69, but up to 21 needle points in 1 mm2 and 0.8 % bare after a pull: not kept.

Kept from v7: of the 70 drawings and designs with a miter or no corner, 64 have every top stitch as in v7 (the underlay differs at corners);
the others are the 5 of point 2, and one patch where the thickness cap took out 2 other stitches.

Found, not changed: with `end` the gap where a ring closes is 0.42 mm at the median and up to 0.5, in v7 too, since a last pair within 0.1 mm
of the one before is left out. It shows as a fine light line on some borders.
`SC_X_BC_END=0.3` closes it (median 0.32; the slit at one drawing 1.0 % bare to 0.0): thickest at the start, median of the drawings, main 3.52,
new 2.02, with 0.3 2.12; the hexagon 2.77 / 1.78 / 2.23 and the badge 2.49 / 1.83 / 2.29 rise most. The default stays 0.4, as v7.

**Recommendation:** prove `mitre,end` as `new` sews it, with the end 0.3 mm short instead of 0.4.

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
- (Round 1 only: 5 of 98 drawings kept main's fan.)
- Needle points in 1 mm2 rise by 1 to 3 at the median, to 15 at the most (main 14, C 33).

## x/patch-border

It changes `auto/neighbours/under.rs` and the plan command, this branch neither: `git merge-tree` conflicts in HANDOFF.md only.
They were not sewn together.

## How to run

`sh build.sh LABEL` (work folder), `builds.json` names binaries and switches, then `run.py WHO`, `table1.py main,switch,C`,
`worse.py`, `pics.py OUT realistic main,switch,C NAME:CORNER...`, `board.py` after `run_ql.py ... --label bc-switch`.

## Recommendation

See Round 2.
