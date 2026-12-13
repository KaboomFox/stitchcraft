# HANDOFF: x/thin-parts (EXPERIMENT lane, never merged)

Cut from x/fixes (5290724e). Question: a part of a filled shape 0.4 to 1.0 mm wide (text a drawing program turned
into outlines, hairlines of a logo) sews today as one running line along its centre line and leaves up to half of
its painted area bare. Can it sew about as wide as drawn?

## Switches (read in `crates/stitchcraft-engine/src/auto/x_thin.rs`, hooked in `auto/mod.rs` `sewn`)

Only a narrow part (`narrow::Along::Narrow`) of an area that is not a font glyph is touched; off, nothing moves.

- `SC_X_THIN_PARTS=satin`: each centre line of the part a satin column drawn by its rails, as wide as the part at
  each point (the diameter of the largest circle there, found with `narrow::Edges` as the part's width is), never
  narrower than `SC_X_THIN_FLOOR` (mm, default 0.8); pull compensation `SC_X_THIN_PULL` (mm a side, default 0); no
  underlay, or one centre walk with `SC_X_THIN_UNDER=walk`. A line whose column cannot be drawn runs tripled and
  says `SC-I0902`.
- `SC_X_THIN_PARTS=triple`: the run, each stitch 3 times, whatever its width.
- `SC_X_THIN_PARTS=mixed`: satin for a line whose part is at least `SC_X_THIN_SPLIT` (mm, default 0.6) wide on
  average, tripled below.

## How to run

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/x-thin-parts nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
Scripts and pictures: `/home/claude/work/notes/x-thin-parts-work/` (make_set.py draws the design set,
score_thin.py measures every way beside main and C, sheets.py makes the pictures).

## Measured

(filled in as it comes)
