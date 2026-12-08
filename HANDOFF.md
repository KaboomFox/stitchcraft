# M13.84 hand-off (in the branch; deleted before the pull request)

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
