# HANDOFF: M13.95, automatic fills sew no outline by default (PROOF lane) — STOPPED, waiting for the lead

Branch `m13-fill-outline-off`, from origin/main d016230c. Brief: `/home/claude/work/notes/fill-outline-off-prompt.md`.

## Done
- `auto_fill_outline` defaults to `false` (`crates/stitchcraft-engine/src/auto/params.rs`), its help text rewritten.
- REQ-AUTO-051 statement (outline only when asked) and rationale (the 226-picture table) changed.
- Case `req_auto_051_a_design_sews_an_outline_round_each_fill_where_its_edge_shows_only_when_it_asks_for_them`
  (`tests/suite/auto_neighbours.rs`): failed on main (`red#2`, `blue#2` sewn unasked), passes here; the asked
  half is the guard (outline as today with the setting on).
- Testkit: `outlined()` sets the outline on; `automatic()` sets it off (as before); new `with_outlines(elements)`.
- Tests that read the default updated with their new numbers and a comment each: glyph_tests (060, 064 x2, 068),
  testsheets (TS-13D/E said lists lose StitchesMerged, TS-13A..E sizes/stitches, TS-13B top half 44 jumps),
  suite/auto.rs `made()`, auto_fabric (ear 0 jumps), auto_peaks (badges 3.96, pear 3.85, TS-13A 3.92),
  auto_rules 030/033, auto_settings 020, auto_smooth_edges 173 (3.79), auto_sheets TS-13B jumps (41, 21).
  auto_cap (pear) and auto_pull_in (TS-13A) cases measure the cap: they now draw their design with outlines on.
- Docs started: user page `docs/src/user/stitches/automatic.md` (paragraph + new shot `auto-fill-outline`
  declared in `docs/shots.toml`, picture NOT generated yet), design page section "An outline round a fill"
  (table), machine-testing rows.

## STOP: 3 repository cases fail with the outline off, and passing them needs a weaker test or a new rule
1. `auto_pictures::req_auto_007_digitized_the_edges_..._stay_covered_once_pulled_in` (bound 0.96):
   edge coverage digitized, outline on -> off: stripes 0.9913 -> 0.9913, badge-abutting 1.0000 -> 0.9991,
   badge-stacked 1.0000 -> 0.9991, badges-abutting 0.9720 -> 0.9492, badges-stacked 0.9720 -> 0.9492.
2. `auto_sheets::req_auto_017_ts13_satin_columns_lie_square_to_their_strokes` (bound 10 deg): TS-13C's
   face outline column has a rung 22.1 deg from square at (26.73, 4.39) with the outline off.
3. `transformed::every_test_sheet_sews_the_same_mirrored_turned_or_drawn_again` (bound 0.98): TS-13A
   `ts13a:auto:badges-abutting:blue-1` keeps 0.969 (MirrorX), 0.974 (MirrorY), 0.968 (Restart).

## Not done (after the lead decides)
Goldens (TS-13A..E, the 5 traced pictures of perf.toml), perf records, `cargo xtask docs`/`shots`/`api`,
changelog, roadmap row M13.95 and ROADMAP.md, before/after numbers on the traced dogs/pear/logos
(`/home/claude/work/notes/fill-outline-off-work/measure.sh` is ready), release-only `tests/auto_photos.rs`
(its ASTRAY list holds outline stitches and will move), prepush, PR.

## How to run
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/fill-outline-off nice -n 19 cargo test -p stitchcraft-engine --no-fail-fast`
