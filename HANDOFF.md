# M13.84 — PARKED (2026-12-08) until the sew-outs settle the limit of 4 fills

**Why parked.** Laying the thickness grid from a fixed point works (proof below), but it flips dog-on-turf-6
across the thread-once guard's threshold (REQ-AUTO-189/215: limit 4 + tolerance 0.25). Threaded once, the cap's
own reading becomes 4.28 fills (design anchor; 4.56 with the hoop-centre anchor) where main's grid read <= 4.25,
so the design is planned again strictly: jump threads 54 -> 67, thread changes 5 -> 8, planning 1.26 -> 2.46 s
(the brief's stop condition). The robust reading (largest over 25 grids) of main's own file is 4.48, of the
branch's 4.42: a noise flip at a threshold, which only a decision on the limit or the guard can settle.

**Anchor chosen: the design coordinates' origin** (the lattice fixed in the drawing's coordinates, i.e. at
minus the centre finalize moves the plan by). Evidence: the cap-level probe (1. below) keeps identical points
under a fixed lattice where main changes them; in the pipeline probe the design anchor's reading stays 4.174
while the first shape moves (main 4.081 to 5.012); the hoop-centre anchor moves whenever the stitches' box
moves and also fails TS-13B (SC-W0913 by needle points). No anchor makes a whole moved drawing read the same:
digitizing itself changes with placement (spreads 0.21 to 0.49 fills under every anchor).

**What a successor does first.** Read the lead's decision on the limit / the thread-once guard (e.g. a guard
that reads the largest over several grids). Then rerun the table: build `stitch` release with the measuring
switch (committed in this branch: `M1384` = "" main | origin | design | max; `parked/measuring.patch` is the
same diff), run `python3 -I parked/measure.py OUT main,design` and `parked/spread.py`; the pipeline probe is
`parked/probe_m1384.rs` (copy into crates/stitchcraft-engine/tests/ to run). Rows of the run measured here:
`parked/rows-all.jsonl`; pictures (main left, branch right): `parked/pics/`. Before any pull request the
measuring switch (thickness.rs `probe`, finalize.rs `set_anchor` call), `parked/` and this file come out, and
the real change is built conformance-first (the probe test cap/tests/grid.rs becomes the requirement's case).

## Details (as written while working)

Brief: /home/claude/work/notes/m13.84-thickness-grid-prompt.md. Notes and pictures:
/home/claude/work/notes/m13.84-thickness-grid-work/. Cargo: `bash /home/claude/work/notes/m13.84-thickness-grid-work/cargo.sh ARGS`
(rules' settings, target /home/claude/work/targets/m13.84). If that folder is gone, the script is 3 lines:
cd to the worktree, then `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/m13.84 nice -n 19 cargo "$@"`.

## What the code does on main (read 2026-12-08)
- `Thickness::of` (plan/thickness.rs): needle points rounded to 0.1 mm FROM THE FIRST STITCH (`first`, `placed`);
  cells laid by `Grid::round` from the placed stitches' box min minus a cell. Both move with the first stitch.
- `Thickness::on_grid(plan, at)` + `Grid::laid` already exist: spots on whole cells from `at`. The lettering
  guard reads 25 such grids from the glyph's pen point (auto/glyphs/kept.rs `grids`, `on_grids`; decide.rs).
- `of_stitches` (render raster.rs, the thickness picture) lays from the first stitch too.
- Machine files round ABSOLUTELY in plan coordinates (formats/quantize.rs, `Point::to_tenths`).
- finalize.rs `fitted` -> `centred(plan, settings.origin)`: plan moved so settings.origin, else the centre of
  the Normal stitches' box, is (0,0); then `turned`. This runs BEFORE the cap (pipeline.rs `after_finalize`).
  So in the cap's coordinates a whole-design move is a no-op when origin is None, and a change that moves
  the box's extreme stitches moves every coordinate.
- Cap and warning: auto/thick.rs `finished`/`measured` call `Thickness::of`; cap.rs re-measures with it.

## Progress
1. Proof — DONE (2026-12-08). cap/tests/grid.rs probe (cap unit level, no finalize): a zigzag "mark" sewn first
   at (x, 0.3+0.6x), then rows 4 mm turned 17 deg ("under", Top) with a zigzag over them ("over", 4 fills) at
   (10.37, 5.21). Kept needle points of "under" (count; * = differ from x=0):
   main (first-stitch anchor):
     (0.25,0.0625): 29 | x0.01: 30* x0.03: 30* x0.05: 28* x0.08: 31* x0.2: 30* x0.37: 28* mark-last: 27*
     (0.3125,0.078): 26 | 26 26* 22* 24* 26 24* last 24*
     (0.29,0.081):  28 | 28 24* 27* 27* 27* 25* last 29*
   fixed lattice at the plan origin (M1384=origin): every column identical (24 / 28 ...): mechanism PROVED.
   Measuring switch (uncommitted, in the tree): env M1384 = (unset: main) | origin (lattice + rounding at plan
   (0,0), i.e. the hoop centre after finalize's centring) | design (at -centre: design coordinates' origin,
   set by finalize `centred` through `thickness::probe::set_anchor`) | max (max over 25 grids 0.1 mm apart,
   a placement-robust READING for tables only).

2. Anchor data — DONE (2026-12-08). Release `stitch` built with the measuring switch (patch:
   /home/claude/work/notes/m13.84-thickness-grid-work/measuring.patch; scripts in .../tools/measure.py, spread.py;
   pipeline probe .../probe/probe_m1384.rs, copied into crates/stitchcraft-engine/tests/ to run). Rows:
   .../runs/all/rows.jsonl. "Robust" = max over 25 grids 0.1 mm apart on the written PES (M1384=max inspect).
   - Pipeline probe (mark + 3 turned squares, mark moved 0.013/0.05/0.05 out/0.37), the plan's own reading:
     cap off (auto_thick_cap_fills 50): main 4.204, 4.204, 4.081, 4.165, 5.012 ; design 4.174 x4, then 4.120
     (only at 0.37, where shape c's own digitizing changes: c differs with the cap off too, so the pipeline
     probe can't isolate kept points; the cap-level probe in 1. does). cap on: main 3.757, 3.757, 3.905, 3.896,
     3.720 ; origin 3.874, 3.874, 3.899, 3.787, 3.931 (the mark is at the box corner, so the box moves) ;
     design 3.874, 3.874, 3.874, 3.874, 3.871.
   - Whole drawing moved by d = 0, .03, .05, .08 mm (x) and 0.7 d (y), robust spread: rules.svg 0.211 under all
     3 anchors; traced-badge 0.332 all 3; sun-crossing main 0.487, origin 0.136, design 0.329. The stitch count
     changes with d on main too (rules 828/819/822/821): digitizing itself (fill rows) depends on where the
     drawing lies, so no anchor makes a moved design read the same. One element moved (rules.svg): blob 0.048
     all; nose main 0.071, origin/design 0.212.
   - Choice on the data: design coordinates' origin ("design"): the only anchor under which a change to one
     shape leaves the others' reading alone; origin (hoop centre) moves whenever the stitches' box moves.

3. Table, all test pictures (secs = planning wall time, 1 run; thick/area4 = robust reading of the whole file;
   auto = robust reading of the automatic half y<0 of a TS-13 sheet):
   picture        main: stitches jumps chg thick auto secs | design: stitches jumps chg thick auto secs
   TS-13A         23777 36 19 5.52 4.280 0.22 | 23771 36 19 5.52 4.299 0.23
   TS-13B         14415 66 16 4.47 3.946 0.18 | 14415 66 16 4.47 3.946 0.22  (origin: SHEET FAILS, SC-W0913 by
                  needle points 15/mm2 in 1 mm2, which the sheet forbids)
   TS-13C          9971 27  9 4.43 4.329 0.17 |  9940 27  9 4.43 4.345 0.17
   TS-13D         19534 23 10 6.28 4.634 0.16 | 19530 23 10 6.28 4.572 0.16
   TS-13E          5822 10  8 6.13 4.101 0.11 |  5822 10  8 6.13 4.266 0.10
   TS-13F         18543 21  1 12.38 12.38 0.07| same
   dog-on-turf-6   9758 54  5 4.48  -   1.26  |  9559 67  8 4.42  -  2.46   <== STOP: +13 jumps, +3 changes, 2x time
   dog-on-turf-9   9908 68  8 4.29       1.19 |  9929 68  8 4.23     1.17
   dog-running-6  10406 46  5 4.81       1.17 | 10406 46  5 4.41     1.16
   dog-running-9  11645 63  8 4.32       1.48 | 11664 63  8 4.51     1.55
   pear            4681  4  2 4.50       0.18 |  4676  4  2 4.37     0.21
   sun-crossing    3185 16  1 4.23       0.03 |  3182 16  1 3.78     0.03
   sun-round       3189 16  1 3.96       0.03 |  3183 16  1 3.72     0.03
   rules / traced-badge / round-patch: identical (the cap doesn't act)
   origin anchor: same picture (dog-on-turf-6 67 jumps, 8 changes, 2.50 s) plus TS-13B failing.
   WHY dog-on-turf-6: REQ-AUTO-189/215. Threaded once, the cap's own reading is 4.28 (design) / 4.56 (origin),
   above limit 4 + tolerance 0.25, so the design is planned again strictly (SC-W0927: 3.85 fills, 3 more
   threadings). On main its own grid read <= 4.25, although the robust reading of main's file is 4.48.
   A threshold flip on the measure's noise, the case REQ-AUTO-215's rationale names.
   Pictures (main left, branch=design right): .../pics/dog6-realistic-main-left-branch-right.png (the branch
   shows more jump threads across the body), dog6-thickness-..., ts13e-thickness-...

## STOPPED (brief's stop condition: a picture leaves more jump threads). Not done: lettering (fonts not
fetched), requirements, code beyond the measuring switch, docs, PR. Decision needed from the lead.
