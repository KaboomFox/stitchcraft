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

## Causes found (2026-12-14, after the lead asked for them; probes in /home/claude/work/notes/fill-outline-off-work/scratch_probes.rs)
1. Edge cover of the 3-badge pictures: NOT the outline's thread. Pulled-in cover with the cap off
   (`auto_thick_cap_fills=50`) is 0.9998 with the outline on and off; with the cap 0.9720 on, 0.9492 off.
   The lost points are all on the gold discs' edges (radius 3 mm). Order (thread once): red, gold, then
   the blue ring sewn as 2 satin columns over the gold's 1 mm reach. Spots there read above 4 fills before
   the cap, and the cap above the warning's limit (`hot`) takes 16 of gold-1's row-end needle points
   (Kind::Doubled / Under), judging the blue column's cover as drawn (REQ-AUTO-112). The joined stitches
   turn, and REQ-AUTO-007's pull of 1 mm leaves the edge. With the outline on, the same happens at other
   points (order differs). Tries: (a) fill ribbons pulled in the cap's cover model: 0.9515; (b) and counted
   only as pulled above the limit too: 0.9515. Both reverted. A fix means changing REQ-AUTO-112's
   above-the-limit rule (column cover as drawn), which trades thickness for cover: not a small rule.
2. TS-13C rung 22.1 deg: cap-made. Passes with the cap off either way. Outline off, one spot reads above 4
   before the cap and the last resort takes 7.2 mm of a column's top stitches ("satin columns' top stitches
   above the warning's limit in 1 place"); outline on, none. Left 4.1 fills vs 4.0.
3. TS-13A mirror: NOT the cap (cap off gives the same 0.969 / 0.974 / 0.968). blue-1 (a ring column at
   0.6 scale) sews differently mirrored on main too: 0.986 / 0.985 / 0.986 with the outline on, just over
   0.98. Likely where the column starts (M13.83 chooses ends by the element sewn before): not traced further.

## Not done (after the lead decides)
Goldens (TS-13A..E, the 5 traced pictures of perf.toml), perf records, `cargo xtask docs`/`shots`/`api`,
changelog, roadmap row M13.95 and ROADMAP.md, before/after numbers on the traced dogs/pear/logos
(`/home/claude/work/notes/fill-outline-off-work/measure.sh` is ready), release-only `tests/auto_photos.rs`
(its ASTRAY list holds outline stitches and will move), prepush, PR.

## How to run
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/home/claude/work/targets/fill-outline-off nice -n 19 cargo test -p stitchcraft-engine --no-fail-fast`
