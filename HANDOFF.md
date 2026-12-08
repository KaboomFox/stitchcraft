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
1. Proof (cap/tests/grid.rs probe): IN PROGRESS.
