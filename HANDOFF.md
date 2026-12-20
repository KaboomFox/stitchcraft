# HANDOFF: x/patch-border (EXPERIMENT, never merged, no pull request)

The fill under a satin border: on main, a satin column made of a stroke is sewn over the whole fill under it.
This branch cuts that fill inside the satin's width before it is planned, keeping an overlap, behind the switch
`SC_X_BORDER` (off = main byte for byte). The other digitizer is "C".

Folders: worktree `/home/claude/work/wt/patch-border`, build `/home/claude/work/targets/patch-border`,
notes `/home/claude/work/notes/patch-border-work`. Builds: `CARGO_BUILD_JOBS=1`, `nice -n 19`.

## Status
- [x] main built (release, 2e5c6ae1), copied to notes `bin/stitch-main`; the branch's build is `bin/stitch-x`
- [x] step 1: table of satin-over-fill pairs (ours, C), main's rule named, C's method in our words
- [x] step 2: switch built (`auto/neighbours/under.rs`, `SC_X_BORDER=MM`); off = main byte for byte on all 45
  design pictures (`pairs.py` compares every file)
- [ ] step 3: scoreboard, seams, corners, byte checks
- [ ] pictures, sew-out files

## Step 1 (notes `pairs.py main`, rows `step1/main/`)
Pictures of the design sets (logos, patches, text: 45) where a satin lies over a fill of another element: 5,
all patches with a stroke border on the ground (the ground is the same SVG shape's fill). The "own shape"
borders sew as fills, and the "no ground" ones lie on nothing. Satin top = its stitches at least 0.6 of its
90th-percentile length; shorter ones are its underlay. Thickest = the engine's measure replayed on the plan
dump, the most of a window centred in the satin's top.

| picture | pair (ours) | satin sewn width mm | fill under, mm (share) | thickest in band, fills: layers | C: width | C: fill under | C: thickest: layers |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | svg:circle@1:stroke over svg:circle@1:fill | 4.8 | 3.46 (72 %) | 3.82: base 0.25 + fill 1.18 + satin underlay 0.70 + satin top 1.68 | 4.3 | 0.93 (22 %) | 4.31: fill 1.30 + satin underlay 1.04 + satin top 1.97 |
| dp3-rect-bigword | svg:path@1:stroke over svg:path@1:fill | 4.2 | 3.17 (75 %) | 3.53: fill 1.52 + satin top 2.00 | 3.8 | 0.82 (22 %) | 3.61: fill 1.70 + satin top 1.91 |
| dp4-banner-smile | svg:path@1:stroke over svg:path@1:fill | 3.6 | 2.86 (80 %) | 4.09: fill 1.54 + satin underlay 0.14 + satin top 2.41 | 3.3 | 0.99 (30 %) | 8.60: fill 1.25 + satin top 7.35 |
| qp08-pill-two-lines | svg:path@1:stroke over svg:path@1:fill | 4.2 | 3.15 (75 %) | 3.85: fill 1.33 + satin underlay 0.66 + satin top 1.82 + lock 0.04 | 3.8 | 0.89 (23 %) | 3.27: fill 1.74 + satin top 1.53 |
| qp15-oval-motif-word | svg:path@1:stroke over svg:path@1:fill | 3.6 | 2.89 (80 %) | 4.12: base 0.12 + fill 1.19 + satin underlay 0.44 + satin top 2.36 | 3.3 | 0.90 (27 %) | 3.21: fill 1.58 + satin underlay 0.21 + satin top 1.42 |

Main's rule: `auto/neighbours/under.rs`, `covers` (used by `beside`): an automatic area is cut away
`auto_overlap_mm` (1 mm) inside an area or another shape's part's line or column sewn after it, but a satin
column made of a stroke (`Kind::Column`) covers nothing: the area is sewn whole under it and reaches its
overlap (1 mm) further under it (`split_of` -> `open`). The ground's edge is the stroke's centre line, so the
ground covers the inner half of the border plus 1 mm plus its rows' pull; the base layer lies under it too.

C's method in our words: every fill is cut under every shape sewn after it that covers area (fills, and satins
by the region between their rails), 0.5 mm inside that shape's edge, before it is planned; leftover pieces of
1.5 mm2 or less are dropped. A border's underlay goes by its width alone: a centre walk from 1.5 to 4 mm, contour
and zigzag wider. Ours: a contour from 2 to 4 mm, contour and zigzag wider (REQ-AUTO-018), plus the base layer.

## Step 2: the switch
`SC_X_BORDER=MM` (0 to 2): in `beside`, a satin column of a stroke sewn after an automatic area covers what lies
between its rails (of any element, its own shape's fill too); the area is cut away MM inside the edge of what
covers it there (its overlap elsewhere is unchanged) and reaches MM under it. The region is cut before the
fill is planned. A bad value is said (SC-I0904) and the switch is off. SC-I0904 also says how many areas were cut
under such columns. The satin keeps the underlay of its width (contour, 2 to 4 mm) and the base layer under it.
`SC_X_DUMP_PLAN=FILE` dumps the plan (from x/letter-joins).
