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
- [x] step 3: scoreboard (0.3, 0.5, 1.0, 1.25, 1.5), seams, corners, byte checks
- [x] pictures, sew-out files (notes `pics/`, `sewout/`)
- Result: the bar is NOT met at any overlap (see "The bar" at the end).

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

## Step 3, seam (notes `seam.py`, `seam.json`; v2 of the switch): our files in main's frame; C in its own (comparison only)
Labels: bNN = SC_X_BORDER=N.N (b03 0.3, b05 0.5 = C's, b10 1.0, b125 1.25, b15 1.5). Covered = share of the border's
inner edge (main's satin, points 0.1 mm apart) with no bare stretch across it once every top stitch is pulled in
(testkit edge-coverage rule); worst = the widest bare stretch. In brackets: counting only bare cloth at least 0.1 mm
across both ways (one-pixel slits between fill rows dropped). The gaps lie where the ground's rows meet the border
end on, and at the satin's start and end. v1 of the switch (`seam-v1.json`) left a strip of ground along the far
side of a 3 mm border at 1.0 and more; v2 keeps the band within the overlap of what shows.

| picture | build | pull 0.3: covered % (bare at least 0.1 mm across), worst mm | pull 0.5 | pull 1.0 |
|---|---|---|---|---|
| dp1-round-stroke | main | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| dp1-round-stroke | b03 | 99.2 (100.0), 0.30 (0.00) | 99.4 (100.0), 0.30 (0.00) | 21.3 (33.3), 0.75 (0.75) |
| dp1-round-stroke | b05 | 99.4 (100.0), 0.30 (0.00) | 99.6 (100.0), 0.30 (0.00) | 44.0 (54.5), 0.55 (0.55) |
| dp1-round-stroke | b10 | 100.0 (100.0), 0.10 (0.00) | 99.7 (100.0), 0.15 (0.00) | 99.9 (100.0), 0.05 (0.00) |
| dp1-round-stroke | b125 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.9 (100.0), 0.05 (0.00) |
| dp1-round-stroke | b15 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.9 (100.0), 0.05 (0.00) |
| dp1-round-stroke | C | 99.9 (100.0), 0.10 (0.00) | 98.9 (100.0), 0.15 (0.00) | 27.8 (75.9), 0.55 (0.55) |
| dp3-rect-bigword | main | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| dp3-rect-bigword | b03 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.05 (0.00) | 61.9 (63.2), 0.95 (0.95) |
| dp3-rect-bigword | b05 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 63.4 (65.4), 0.75 (0.75) |
| dp3-rect-bigword | b10 | 99.8 (100.0), 0.50 (0.00) | 99.7 (100.0), 0.50 (0.00) | 96.6 (98.0), 0.50 (0.35) |
| dp3-rect-bigword | b125 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.30 (0.00) | 99.9 (100.0), 0.35 (0.00) |
| dp3-rect-bigword | b15 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| dp3-rect-bigword | C | 100.0 (100.0), 0.05 (0.00) | 100.0 (100.0), 0.05 (0.00) | 10.3 (61.1), 0.80 (0.75) |
| dp4-banner-smile | main | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| dp4-banner-smile | b03 | 99.8 (100.0), 0.15 (0.00) | 99.5 (100.0), 0.15 (0.00) | 44.2 (63.2), 0.85 (0.80) |
| dp4-banner-smile | b05 | 99.7 (100.0), 0.15 (0.00) | 98.1 (99.3), 0.35 (0.35) | 79.0 (85.7), 1.00 (1.00) |
| dp4-banner-smile | b10 | 99.9 (100.0), 0.10 (0.00) | 99.4 (100.0), 0.20 (0.00) | 98.2 (99.5), 0.95 (0.95) |
| dp4-banner-smile | b125 | 99.7 (100.0), 0.10 (0.00) | 99.5 (99.8), 0.20 (0.20) | 98.4 (99.7), 0.50 (0.50) |
| dp4-banner-smile | b15 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.4 (100.0), 0.20 (0.00) |
| dp4-banner-smile | C | 100.0 (100.0), 0.00 (0.00) | 99.5 (100.0), 0.05 (0.00) | 17.0 (31.9), 0.85 (0.85) |
| qp08-pill-two-lines | main | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| qp08-pill-two-lines | b03 | 99.9 (100.0), 0.15 (0.00) | 98.7 (99.9), 0.55 (0.40) | 59.5 (62.5), 1.45 (1.45) |
| qp08-pill-two-lines | b05 | 99.7 (99.9), 0.35 (0.25) | 99.1 (99.7), 0.70 (0.70) | 66.1 (71.0), 2.05 (1.85) |
| qp08-pill-two-lines | b10 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 91.2 (94.0), 0.60 (0.25) |
| qp08-pill-two-lines | b125 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.8 (100.0), 0.05 (0.00) |
| qp08-pill-two-lines | b15 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.7 (99.9), 0.60 (0.60) |
| qp08-pill-two-lines | C | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 54.0 (59.6), 0.80 (0.80) |
| qp15-oval-motif-word | main | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) |
| qp15-oval-motif-word | b03 | 99.8 (100.0), 0.20 (0.00) | 95.9 (100.0), 0.35 (0.00) | 26.9 (40.3), 1.05 (1.05) |
| qp15-oval-motif-word | b05 | 100.0 (100.0), 0.15 (0.00) | 100.0 (100.0), 0.10 (0.00) | 53.3 (63.7), 0.80 (0.75) |
| qp15-oval-motif-word | b10 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.6 (99.8), 0.50 (0.20) |
| qp15-oval-motif-word | b125 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 99.9 (100.0), 0.05 (0.00) |
| qp15-oval-motif-word | b15 | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.25 (0.00) | 99.7 (99.7), 0.55 (0.50) |
| qp15-oval-motif-word | C | 100.0 (100.0), 0.00 (0.00) | 100.0 (100.0), 0.00 (0.00) | 12.1 (20.3), 0.85 (0.85) |

## Step 3, scoreboard (quality-loop `run_ql.py`, labels pb-main and pb2-bNN = v2 of the switch; notes
`run_board2.sh`, `compare_board.py LABEL` -> board-LABEL.md). Thickest = the scorer's reading, median of 4 placements.
Photos: the 31 design photos (images/design, photo style) are byte for byte main at 0.5 and 1.0 (`photos_bytes2.sh`).
40 of the 45 design pictures sew main's files byte for byte on all 4 placements at every overlap; the 5 that
differ are step 1's.

# pb2-b03 against pb-main (design sets)

| picture | thickest: main / switch / C | stitches: main / switch / C | bare %: main / switch / C | cuts: main / switch / C | jumps seen: main / switch / C | P2 bare along the ground edge %: main / switch / C | P7 most thread in 1 mm2 at the border edge: main / switch / C |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | 3.92 / 3.38 / 4.06 | 7397 / 6820 / 8168 | 0.29 / 0.50 / 0.31 | 14 / 14 / 27 | 11 / 11 / 24 | 0.0 / 0.0 / 0.0 | 16.1 / 14.2 / 17.5 |
| dp3-rect-bigword | 3.71 / 3.24 / 3.55 | 10224 / 9544 / 11067 | 0.16 / 0.23 / 0.50 | 12 / 12 / 26 | 8 / 8 / 23 | 0.0 / 0.0 / 0.0 | 13.7 / 12.1 / 13.5 |
| dp4-banner-smile | 3.95 / 3.67 / 8.52 | 4358 / 4009 / 4388 | 0.19 / 0.31 / 0.32 | 6 / 6 / 13 | 2 / 2 / 12 | 0.0 / 0.0 / 0.0 | 16.7 / 15.5 / 35.0 |
| qp08-pill-two-lines | 3.57 / 3.46 / 3.34 | 6509 / 5997 / 6641 | 0.24 / 0.42 / 0.50 | 13 / 13 / 25 | 6 / 6 / 22 | 0.0 / 0.0 / 0.0 | 15.5 / 14.7 / 13.1 |
| qp15-oval-motif-word | 4.09 / 3.40 / 3.47 | 8430 / 7943 / 9343 | 0.13 / 0.22 / 0.28 | 13 / 13 / 24 | 10 / 10 / 20 | 0.0 / 0.0 / 0.0 | 16.6 / 15.1 / 14.0 |

Byte for byte main on all 4 placements: 40 of 45 pictures. Differ: dp1-round-stroke, dp3-rect-bigword, dp4-banner-smile, qp08-pill-two-lines, qp15-oval-motif-word.

# pb2-b05 against pb-main (design sets)

| picture | thickest: main / switch / C | stitches: main / switch / C | bare %: main / switch / C | cuts: main / switch / C | jumps seen: main / switch / C | P2 bare along the ground edge %: main / switch / C | P7 most thread in 1 mm2 at the border edge: main / switch / C |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | 3.92 / 3.42 / 4.06 | 7397 / 6867 / 8168 | 0.29 / 0.48 / 0.31 | 14 / 14 / 27 | 11 / 11 / 24 | 0.0 / 0.0 / 0.0 | 16.1 / 14.7 / 17.5 |
| dp3-rect-bigword | 3.71 / 3.32 / 3.55 | 10224 / 9633 / 11067 | 0.16 / 0.22 / 0.50 | 12 / 12 / 26 | 8 / 8 / 23 | 0.0 / 0.0 / 0.0 | 13.7 / 12.9 / 13.5 |
| dp4-banner-smile | 3.95 / 3.79 / 8.52 | 4358 / 4038 / 4388 | 0.19 / 0.30 / 0.32 | 6 / 6 / 13 | 2 / 2 / 12 | 0.0 / 0.0 / 0.0 | 16.7 / 15.7 / 35.0 |
| qp08-pill-two-lines | 3.57 / 3.46 / 3.34 | 6509 / 6042 / 6641 | 0.24 / 0.41 / 0.50 | 13 / 13 / 25 | 6 / 6 / 22 | 0.0 / 0.0 / 0.0 | 15.5 / 16.0 / 13.1 |
| qp15-oval-motif-word | 4.09 / 3.67 / 3.47 | 8430 / 7965 / 9343 | 0.13 / 0.21 / 0.28 | 13 / 13 / 24 | 10 / 10 / 20 | 0.0 / 0.0 / 0.0 | 16.6 / 15.1 / 14.0 |

Byte for byte main on all 4 placements: 40 of 45 pictures. Differ: dp1-round-stroke, dp3-rect-bigword, dp4-banner-smile, qp08-pill-two-lines, qp15-oval-motif-word.

# pb2-b10 against pb-main (design sets)

| picture | thickest: main / switch / C | stitches: main / switch / C | bare %: main / switch / C | cuts: main / switch / C | jumps seen: main / switch / C | P2 bare along the ground edge %: main / switch / C | P7 most thread in 1 mm2 at the border edge: main / switch / C |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | 3.92 / 3.62 / 4.06 | 7397 / 6959 / 8168 | 0.29 / 0.43 / 0.31 | 14 / 14 / 27 | 11 / 11 / 24 | 0.0 / 0.0 / 0.0 | 16.1 / 15.9 / 17.5 |
| dp3-rect-bigword | 3.71 / 3.69 / 3.55 | 10224 / 9731 / 11067 | 0.16 / 0.22 / 0.50 | 12 / 12 / 26 | 8 / 8 / 23 | 0.0 / 0.0 / 0.0 | 13.7 / 13.2 / 13.5 |
| dp4-banner-smile | 3.95 / 3.79 / 8.52 | 4358 / 4105 / 4388 | 0.19 / 0.29 / 0.32 | 6 / 6 / 13 | 2 / 2 / 12 | 0.0 / 0.0 / 0.0 | 16.7 / 15.9 / 35.0 |
| qp08-pill-two-lines | 3.57 / 3.68 / 3.34 | 6509 / 6148 / 6641 | 0.24 / 0.39 / 0.50 | 13 / 13 / 25 | 6 / 6 / 22 | 0.0 / 0.0 / 0.0 | 15.5 / 15.8 / 13.1 |
| qp15-oval-motif-word | 4.09 / 3.78 / 3.47 | 8430 / 8085 / 9343 | 0.13 / 0.20 / 0.28 | 13 / 13 / 24 | 10 / 10 / 20 | 0.0 / 0.0 / 0.0 | 16.6 / 15.6 / 14.0 |

Byte for byte main on all 4 placements: 40 of 45 pictures. Differ: dp1-round-stroke, dp3-rect-bigword, dp4-banner-smile, qp08-pill-two-lines, qp15-oval-motif-word.

Standard scoreboard, patches design set (board_ql.py; logos and text are unchanged):

| set | measure | pb-main: ahead/level/behind C, median | pb2-b03: ahead/level/behind C, median | pb2-b05: ahead/level/behind C, median | pb2-b10: ahead/level/behind C, median | C median |
|---|---|---|---|---|---|---|
| patches | stitches (lower is better) | 9 / 6 / 0, 6005 | 11 / 4 / 0, 5997 | 11 / 4 / 0, 6005 | 11 / 4 / 0, 6005 | 6641 |
| patches | threads to cut (lower is better) | 13 / 1 / 1, 12 | 13 / 1 / 1, 12 | 13 / 1 / 1, 12 | 13 / 1 / 1, 12 | 18 |
| patches | jumps left visible (>=1 mm uncovered) (lower is better) | 13 / 1 / 1, 7 | 13 / 1 / 1, 7 | 13 / 1 / 1, 7 | 13 / 1 / 1, 7 | 12 |
| patches | longest stitch mm (lower is better) | 0 / 4 / 11, 4.4 | 0 / 4 / 11, 4.4 | 0 / 4 / 11, 4.4 | 0 / 4 / 11, 4.4 | 3.1 |
| patches | thickest, fills (median of 4) (lower is better) | 7 / 5 / 3, 3.28 | 9 / 4 / 2, 3.24 | 8 / 5 / 2, 3.28 | 8 / 3 / 4, 3.28 | 3.67 |
| patches | mm² at 4 fills or more (lower is better) | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 0.0 |
| patches | bare % (lower is better) | 1 / 12 / 2, 0.1 | 1 / 12 / 2, 0.2 | 1 / 12 / 2, 0.2 | 1 / 12 / 2, 0.2 | 0.3 |
| patches | right thread on top % (higher is better) | 1 / 12 / 2, 94.7 | 1 / 12 / 2, 94.7 | 1 / 12 / 2, 94.7 | 1 / 12 / 2, 94.7 | 95.3 |
| patches | past the drawn edge mm (lower is better) | 2 / 8 / 5, 0.62 | 2 / 8 / 5, 0.62 | 2 / 8 / 5, 0.62 | 2 / 8 / 5, 0.62 | 0.53 |
| patches | needle holes in 1 mm² (lower is better) | 6 / 6 / 3, 15 | 6 / 6 / 3, 15 | 6 / 6 / 3, 15 | 6 / 6 / 3, 15 | 18 |
| patches | small text (cap <=6 mm) bare % (lower is better) | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 0.0 |
| patches | small text wrong thread % (lower is better) | 2 / 10 / 3, 0.2 | 2 / 10 / 3, 0.2 | 2 / 10 / 3, 0.2 | 2 / 10 / 3, 0.2 | 0.5 |
| patches | all text wrong thread % (lower is better) | 1 / 13 / 1, 0.2 | 1 / 13 / 1, 0.2 | 1 / 13 / 1, 0.2 | 1 / 13 / 1, 0.2 | 0.5 |
| patches | all text bare % (lower is better) | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 2 / 13 / 0, 0.0 | 0.0 |

Where the engine's thickest spot is (k=0 file, plan dump): on the border in every build but dp3 at 0.3. The stack
there is the border's own thread doubled (2.0 to 3.15 fills: its start and end overlap, dp4's corners) over the
ground's cut edge (0.3 to 1.4): cutting the ground lowers the band, not the satin's own doubling.

| picture | build | engine thickest (k=0 file) | where | stack: element top/under |
|---|---|---|---|---|
| dp1-round-stroke | main | 3.77 | border (-0.9, -29.9) | stitchcraft:base 0.0/0.25, circle@1:fill 1.18/0.0, circle@1:stroke 2.34/0.0 |
| dp1-round-stroke | b03 | 3.68 | border (-0.9, -28.9) | stitchcraft:base 0.0/0.25, circle@1:fill 1.27/0.15, circle@1:stroke 2.0/0.0 |
| dp1-round-stroke | b05 | 3.46 | border (-0.9, -28.9) | stitchcraft:base 0.0/0.25, circle@1:fill 1.21/0.0, circle@1:stroke 2.0/0.0 |
| dp1-round-stroke | b10 | 3.69 | border (-0.9, -29.9) | stitchcraft:base 0.0/0.25, circle@1:fill 0.89/0.15, circle@1:stroke 2.4/0.0 |
| dp1-round-stroke | b125 | 3.87 | border (-0.9, -29.9) | stitchcraft:base 0.0/0.25, circle@1:fill 1.07/0.15, circle@1:stroke 2.4/0.0 |
| dp1-round-stroke | b15 | 3.88 | border (-0.9, -29.9) | stitchcraft:base 0.0/0.25, circle@1:fill 1.23/0.0, circle@1:stroke 2.4/0.0 |
| dp3-rect-bigword | main | 3.61 | border (-34.1, -22.6) | path@1:fill 1.36/0.0, path@1:stroke 2.25/0.0 |
| dp3-rect-bigword | b03 | 3.21 | elsewhere (8.4, -0.1) | stitchcraft:base 0.0/0.25, path@1:fill 1.43/0.0, path@2:fill#6 1.53/0.0 |
| dp3-rect-bigword | b05 | 3.25 | border (-41.1, -20.1) | stitchcraft:base 0.0/0.25, path@1:fill 0.97/0.0, path@1:stroke 2.03/0.0 |
| dp3-rect-bigword | b10 | 3.48 | border (-17.1, -22.6) | stitchcraft:base 0.0/0.25, path@1:fill 1.05/0.0, path@1:stroke 2.18/0.0 |
| dp3-rect-bigword | b125 | 3.64 | border (34.9, -22.6) | stitchcraft:base 0.0/0.25, path@1:fill 1.16/0.0, path@1:stroke 2.23/0.0 |
| dp3-rect-bigword | b15 | 3.49 | border (-42.6, 2.4) | path@1:fill 1.32/0.0, path@1:stroke 2.17/0.0 |
| dp4-banner-smile | main | 3.90 | border (39.4, 1.2) | path@1:fill 1.55/0.0, path@1:stroke 2.35/0.0 |
| dp4-banner-smile | b03 | 3.92 | border (-31.6, -11.3) | path@1:fill 0.77/0.0, path@1:stroke 3.15/0.0 |
| dp4-banner-smile | b05 | 3.75 | border (-31.6, -11.3) | path@1:fill 0.6/0.0, path@1:stroke 3.15/0.0 |
| dp4-banner-smile | b10 | 3.90 | border (-31.6, -11.3) | path@1:fill 0.75/0.0, path@1:stroke 3.15/0.0 |
| dp4-banner-smile | b125 | 3.80 | border (38.9, 2.7) | path@1:fill 0.98/0.16, path@1:stroke 2.56/0.09 |
| dp4-banner-smile | b15 | 3.98 | border (-31.6, -11.3) | path@1:fill 0.83/0.0, path@1:stroke 3.15/0.0 |
| qp08-pill-two-lines | main | 3.89 | border (-37.8, 0.8) | stitchcraft:base 0.0/0.25, path@1:fill 0.84/0.0, path@1:stroke 2.8/0.0 |
| qp08-pill-two-lines | b03 | 3.89 | border (-37.8, 1.3) | stitchcraft:base 0.0/0.25, path@1:fill 0.34/0.15, path@1:stroke 3.15/0.0 |
| qp08-pill-two-lines | b05 | 3.85 | border (-37.8, 1.3) | stitchcraft:base 0.0/0.25, path@1:fill 1.0/0.15, path@1:stroke 2.45/0.0 |
| qp08-pill-two-lines | b10 | 3.82 | border (-37.8, 1.3) | stitchcraft:base 0.0/0.25, path@1:fill 1.12/0.0, path@1:stroke 2.45/0.0 |
| qp08-pill-two-lines | b125 | 3.78 | border (-37.8, 0.8) | stitchcraft:base 0.0/0.25, path@1:fill 0.73/0.0, path@1:stroke 2.8/0.0 |
| qp08-pill-two-lines | b15 | 3.64 | border (-37.8, 1.3) | stitchcraft:base 0.0/0.25, path@1:fill 0.94/0.0, path@1:stroke 2.45/0.0 |
| qp15-oval-motif-word | main | 3.70 | border (38.7, -0.5) | path@1:fill 1.24/0.0, path@1:stroke 2.42/0.04 |
| qp15-oval-motif-word | b03 | 3.39 | border (38.2, -0.5) | stitchcraft:base 0.0/0.25, path@1:fill 0.92/0.16, path@1:stroke 2.07/0.0 |
| qp15-oval-motif-word | b05 | 3.71 | border (38.2, -0.5) | stitchcraft:base 0.0/0.25, path@1:fill 1.43/0.07, path@1:stroke 1.96/0.0 |
| qp15-oval-motif-word | b10 | 3.39 | border (38.2, -0.5) | stitchcraft:base 0.0/0.25, path@1:fill 1.07/0.0, path@1:stroke 2.07/0.0 |
| qp15-oval-motif-word | b125 | 3.53 | border (38.7, -0.5) | path@1:fill 1.19/0.0, path@1:stroke 2.34/0.0 |
| qp15-oval-motif-word | b15 | 3.47 | border (40.2, -0.5) | stitchcraft:base 0.0/0.32, path@1:fill 1.05/0.0, path@1:stroke 2.1/0.0 |

# pb2-b125 against pb-main (design sets)

| picture | thickest: main / switch / C | stitches: main / switch / C | bare %: main / switch / C | cuts: main / switch / C | jumps seen: main / switch / C | P2 bare along the ground edge %: main / switch / C | P7 most thread in 1 mm2 at the border edge: main / switch / C |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | 3.92 / 3.80 / 4.06 | 7397 / 7006 / 8168 | 0.29 / 0.42 / 0.31 | 14 / 14 / 27 | 11 / 11 / 24 | 0.0 / 0.0 / 0.0 | 16.1 / 16.2 / 17.5 |
| dp3-rect-bigword | 3.71 / 3.69 / 3.55 | 10224 / 9837 / 11067 | 0.16 / 0.22 / 0.50 | 12 / 12 / 26 | 8 / 8 / 23 | 0.0 / 0.0 / 0.0 | 13.7 / 13.3 / 13.5 |
| dp4-banner-smile | 3.95 / 3.73 / 8.52 | 4358 / 4159 / 4388 | 0.19 / 0.29 / 0.32 | 6 / 6 / 13 | 2 / 2 / 12 | 0.0 / 0.0 / 0.0 | 16.7 / 15.4 / 35.0 |
| qp08-pill-two-lines | 3.57 / 3.75 / 3.34 | 6509 / 6210 / 6641 | 0.24 / 0.38 / 0.50 | 13 / 13 / 25 | 6 / 6 / 22 | 0.0 / 0.0 / 0.0 | 15.5 / 15.0 / 13.1 |
| qp15-oval-motif-word | 4.09 / 3.81 / 3.47 | 8430 / 8162 / 9343 | 0.13 / 0.19 / 0.28 | 13 / 13 / 24 | 10 / 10 / 20 | 0.0 / 0.0 / 0.0 | 16.6 / 15.6 / 14.0 |

Byte for byte main on all 4 placements: 40 of 45 pictures. Differ: dp1-round-stroke, dp3-rect-bigword, dp4-banner-smile, qp08-pill-two-lines, qp15-oval-motif-word.

# pb2-b15 against pb-main (design sets)

| picture | thickest: main / switch / C | stitches: main / switch / C | bare %: main / switch / C | cuts: main / switch / C | jumps seen: main / switch / C | P2 bare along the ground edge %: main / switch / C | P7 most thread in 1 mm2 at the border edge: main / switch / C |
|---|---|---|---|---|---|---|---|
| dp1-round-stroke | 3.92 / 3.94 / 4.06 | 7397 / 7062 / 8168 | 0.29 / 0.42 / 0.31 | 14 / 14 / 27 | 11 / 11 / 24 | 0.0 / 0.0 / 0.0 | 16.1 / 16.3 / 17.5 |
| dp3-rect-bigword | 3.71 / 3.67 / 3.55 | 10224 / 9896 / 11067 | 0.16 / 0.22 / 0.50 | 12 / 12 / 26 | 8 / 8 / 23 | 0.0 / 0.0 / 0.0 | 13.7 / 13.1 / 13.5 |
| dp4-banner-smile | 3.95 / 3.82 / 8.52 | 4358 / 4198 / 4388 | 0.19 / 0.29 / 0.32 | 6 / 6 / 13 | 2 / 2 / 12 | 0.0 / 0.0 / 0.0 | 16.7 / 17.0 / 35.0 |
| qp08-pill-two-lines | 3.57 / 3.71 / 3.34 | 6509 / 6259 / 6641 | 0.24 / 0.37 / 0.50 | 13 / 13 / 25 | 6 / 6 / 22 | 0.0 / 0.0 / 0.0 | 15.5 / 14.8 / 13.1 |
| qp15-oval-motif-word | 4.09 / 3.79 / 3.47 | 8430 / 8189 / 9343 | 0.13 / 0.19 / 0.28 | 13 / 13 / 24 | 10 / 10 / 20 | 0.0 / 0.0 / 0.0 | 16.6 / 15.9 / 14.0 |

Byte for byte main on all 4 placements: 40 of 45 pictures. Differ: dp1-round-stroke, dp3-rect-bigword, dp4-banner-smile, qp08-pill-two-lines, qp15-oval-motif-word.

## Corners (only dp4's border turns over 40 degrees within 1.5 mm; seam.py, the engine's measure replayed, most
of any window within 2 mm, max of 4 grids; the replay reads about 0.1 to 0.2 above the engine's own reading)
| dp4 corner | main | 0.3 | 0.5 | 1.0 | 1.25 | 1.5 | C (its own corners) |
|---|---|---|---|---|---|---|---|
| 1 | 3.43 | 3.28 | 3.59 | 3.44 | 3.54 | 3.68 | 8.09 |
| 2 | 3.67 | 3.81 | 3.69 | 3.84 | 3.65 | 3.96 | 7.85 |
| 3 | 3.77 | 3.41 | 3.58 | 3.88 | 3.91 | 3.77 | 8.08 |
| 4 | 4.09 | 3.65 | 3.82 | 3.93 | 3.96 | 3.79 | 8.60 |
Main is already above the cap (3.25) at every dp4 corner; the switch does not bring a corner under it. C's corners
read 7.9 to 8.6 (its satin piles at the corners); ours never comes near that.

## The bar (5 pictures of step 1)
- Thickest falls where the border made it: at 0.3 and 0.5 it falls on all 5 (0.11 to 0.69); at 1.0 qp08 rises
  0.11 (3.57 -> 3.68), at 1.25 by 0.18, at 1.5 by 0.14 (dp1 +0.02 too). The spot stays on the border: the border's
  own start/end overlap and dp4's corners (2.0 to 3.15 fills of its own thread), which the cut does not touch.
- Seam covered at 0.3 and 0.5 mm pull: counting bare cloth at least 0.1 mm across, 1.0 (and 1.25 but one 0.2 mm
  spot on dp4, and 1.5) cover it on every picture; 0.3 and 0.5 leave gaps (0.5: dp4 0.35 mm, qp08 0.7 mm). With
  one-pixel slits counted, none is 100 % (slits between the ground's cut rows, 0.5 mm long).
- Seam at 1.0 mm pull no worse than main: NOT met at any overlap. Main 100 %. 0.3: 33-63 %, 0.5 (C's): 54-86 %,
  1.0: 94-100 % (worst 0.95 mm, dp4's inner corner), 1.25: 99.7-100 %, 1.5: 99.7-100 %. C itself: 20-76 %.
- Bare cloth within its band (0.5 %): met at every overlap (+0.01 to +0.21).
- Stitches not above main: met at every overlap of v2 (-3 to -8 %).
- No corner reading above the cap: not met, by main or by any overlap (dp4, above).
- Everything else unchanged: met. 40 of 45 design pictures byte for byte main on all 4 placements; the 31 design
  photos byte for byte; logos and text scoreboards identical.

## Pictures (notes `pics/`), sew-out (notes `sewout/`)
pair-NAME.png (main | 1.0 | C, realistic over thickness), seam-NAME.png and seams-all.png (1.0 mm pull, main |
1.0), sheet-all.png (45 pictures, main | 1.0). v1 pictures in pics/v1. Sew-out: dp1-round-stroke-main.pes and
dp1-round-stroke-border-b10.pes.

## How to run
`bin/stitch-x` is this branch (release). `SC_X_BORDER=1.0 bin/stitch-x plan FILE.svg --auto -o OUT.pes`.
Notes scripts: `pairs.py LABEL [--env SC_X_BORDER=V] [names]` (step 1 and dumps), `seam.py`, `run_board2.sh`,
`compare_board.py LABEL`, `pics.py b10`, `photos_bytes2.sh`.
