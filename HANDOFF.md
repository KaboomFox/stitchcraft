# HANDOFF: m13-row-ends (PROOF lane, M13.102), rule on pieces sewn as rows only (lead's decision)

## STOPPED (fourth): `auto_photos` moves with the rule on pieces sewn as rows

`cargo test --release --locked -p stitchcraft-engine --test auto_photos`: 7 of 13 fail (log
`notes/row-ends-work/test-auto-photos.log`). The traced dogs are digitized with their narrow parts sewn as rows,
so the rule reaches them. Found / recorded:
- 026 stitches astray: dog-running-6 loses `vc:42:fill` (one fewer astray); the rest as listed.
- 027 bare share (hundredths of a %): turf-6 17 / 13, turf-9 6 / 7, running-6 3 / 3, running-9 9 / 9.
- 067 area at 4 fills (hundredths of mm²? as recorded): turf-6 2675 / 2750, turf-9 3250 / 2850, running-6 2275 / 2150,
  running-9 4275 / 4750.
- 073 and 102 thickest (hundredths of a fill): turf-6 378 / 378, turf-9 347 / 367, running-6 346 / 366, running-9 376 / 375.
- 189 and 103: running-6 370 / 369, the rest as recorded.
Picture golden files (dogs, pear) were rewritten in 9b8d9039; TS sheets' goldens unchanged.


State at 501188ce: rule only in `auto::rows::settings`; measure as on main; engine suite passes. Release binary
`notes/row-ends-work/bin/stitch-rule` = df0b77db code (later commits change tests and docs only).

Numbers (standard reader): design re-off (= main byte for byte) against re-rule3, `notes/row-ends-work/table-design3.md`:
behind C main -> rule, stitches logos 9 -> 4, patches 0 -> 0, text 4 -> 3, photos 5 -> 5 (photos byte-equal to
main, 124 of 124); medians logos 2,372 -> 2,295, patches 6,005 -> 5,947, text 1,599 -> 1,521; thickest behind 4 ->
4, 3 -> 3, 0 -> 1, 5 -> 5; holes 5 -> 5, 3 -> 3, 5 -> 4; bare, past edge, cuts unchanged. No box moves (placement 0
DSTs, all kinds). Corpus rule3: 1,455 change, none fails, stitches 382 -> 363 same-face (C 340), thickest 1.98 ->
1.98, none up or down > 0.3 (most +0.16, -0.18), over 2.5 16 -> 16, over 3.25 0 -> 0; boxes equal to main on all;
differs from the experiment's `rows` files on 1,419 (the experiment cleared before the turns).

Next: other packages' tests, fixtures, goldens, docs, changelog, roadmap rows (M13.102 and a finding), machine
testing, perf, auto_photos release, mutants, prepush, PR.

# HANDOFF: m13-row-ends — STOPPED a third time (the cap takes more thread at row ends)

## Third round (measure corrected as the lead asked)

- `testkit::metrics::pulled_in` (inside `edge_coverage`) now draws the pull back along a straight line of stitches
  from each end, so a short end stitch can't hold the row out. Unit case
  `the_pull_draws_the_thread_back_along_the_row_past_a_short_end_stitch`.
- Read with the corrected measure, shared edges covered, setting off / on: stripes pull 0.3 0.9988/0.9988, 0.5
  0.9950/0.9950, 1.0 0.9831/0.9819; badges-abutting and badges-stacked 0.3 and 0.5 1.000/1.000, 1.0 0.9715/0.9480;
  badge-abutting and badge-stacked 1.000 at every pull. The rule reads below off at 1 mm: the lead's stop.
- Cause: the thickness cap (`auto_thick_cap_fills`). With the cap off (50), the rule reads exactly as off: badges
  0.9998/0.9998, stripes 0.9831/0.9831. With the cap at 3.25, at badges-abutting's row y = -2.25 (left side), the
  generator's run with the rule is ... -29, -31.15 (split), -33.30 (the row's end, as main's), -33.12 (next row);
  main's is ... -29, -33.00, -33.30, -33.12. In the plan, the rule's row stops at -31.15 and goes on to the next
  row at -30: the cap removed the end stitch, 2.15 mm long, and the turn. Main keeps its 0.3 mm end stitch there.
  So it is thread the cap takes, at row ends where it now meets long end stitches in place of short ones.

# HANDOFF: m13-row-ends (PROOF lane, M13.102) — STOPPED again (second build)

## Second build (after the lead's decision: keep main's row ends)

Rows are sewn as on main and the turns kept (`turned`, REQ-FILL-TAT-014); then each top row's points nearer its
own first or last point than the clearance are left out and a long end stitch split
(`generators/tatami/sew/ends.rs::cleared`, `stitches.rs::clear_row`). Release build:
`/home/claude/work/notes/row-ends-work/bin/stitch-rule`, code of commit 091dbc46 (later commits: tests only).

Stop conditions met:
- `req_auto_007_..._stay_covered_once_pulled_in` still fails: badges 0.972 main -> 0.948 rule (bound 0.96). Cause:
  the measure (`testkit::metrics::edge_coverage`) shortens a stitch by the 1 mm pull at an end where the thread
  turns. On main a row ends in a stub of a few tenths, which is shortened to nothing, and the stitch after it,
  straight on, keeps its whole length; with the rule the first stitch is the row's, and it loses 1 mm. With no
  pull, or 0.3 or 0.5 mm, both cover 100 %: the thread reaches the same edges.
- A box moves: design photo cat-4-vt-cutout, right side 451 -> 452 (0.1 mm units, placement 0 DST). One row there
  ends at 449 on main and 452 with the rule: on main finalize's thinning leaves out the row's own last point, 0.3 mm
  past the grid point before it, and keeps that grid point; with the rule the grid point is cleared and the row's
  last point stays. Every other design picture (60 drawn, 30 photos) and all 1,455 corpus texts keep main's box.

Other cases failing (causes not yet split): `req_font_069` joined 2.070 / apart 2.157; TS-13 stitches A 23,777 ->
24,077, B 14,378 -> 14,512, C 9,973 -> 9,975, D 19,533 -> 19,549, E same; `req_auto_002` (a plan's exact points);
`req_auto_073` TS-13C 3.94 -> 3.95; `req_auto_173` TS-13C 3.93 -> 3.91.

Numbers (standard reader; design sets labelled re-off = this build with the setting off, byte-equal to main's
fs-x0 on all 244 placed files, and re-rule2): `notes/row-ends-work/table-design.md`, corpus
`notes/row-ends-work/corpus_stats.py rule2`.

## First build (experiment's order)

Brief: `/home/claude/work/notes/row-ends-proof-prompt.md`. Experiment: branch `x/fill-stitch`, `SC_X_FILL=ends,split`.
Build folder `/home/claude/work/targets/row-ends`, notes `/home/claude/work/notes/row-ends-work`. No pull request opened.

## Why stopped

The brief: "If rows no longer reach as far as they did (an edge pulled in), that is a fault: stop and hand back."
`req_auto_007_digitized_the_edges_the_test_pictures_shapes_share_stay_covered_once_pulled_in` fails with the rule on:
the shared edges of the badges pictures covered once pulled in, off (main) / on: badges-abutting 0.972 / 0.948,
badges-stacked 0.972 / 0.948 (bound 0.96). stripes 0.991 / 0.991, badge-abutting 1.000 / 1.000, badge-stacked
1.000 / 1.000. And rows end short of where main ended them (below).

## Built

- `clear_row_ends` (tatami, StitchCraft's own, off by default): `generators/tatami/stitches.rs` (`clearance`,
  `CLEAR_SHARE`, `CLEAR_MOST`, `split_ends`), `Stitching::clear_ends`; the top rows only.
- `auto_clear_row_ends` (`auto::ROW_ENDS`, on by default): `auto/fills.rs::turning` sets `clear_row_ends` on the fills
  automatic digitizing makes (moved out of `auto/mod.rs`, at the 1,500-line limit). The base layer doesn't take it.
- The differential's `stitchcraft_testkit::inkstitch::digitized` sets it off, as it sets the satin rules off.
- Requirements `REQ-FILL-TAT-024`, `REQ-AUTO-230` (rationale numbers still the experiment's). Cases
  `tests/suite/fill_row_ends.rs` (7, pass), `tests/suite/auto_row_ends.rs` (2, pass), cli
  `req_auto_230_with_the_row_ends_off_the_letters_sew_main_s_file` (not run yet; fixture
  `docs/fixtures/letters-rows-main-2e5c6ae1.pes` is main's `letters-rows.pes`). Fixture `docs/fixtures/row-ends.svg`
  (no shot yet). `fills.md` text and property row.

## Byte equality (release build of this branch, `notes/row-ends-work/bin/stitch-rule`)

- Font corpus, 1,455 texts: on = experiment's `corpus/f4es` byte for byte (0 differ); `--set auto_clear_row_ends=false`
  = `corpus/main` byte for byte (0 differ). None fails.
- Design sets (`ql.py`, run_ql with the reader set to this build since score_lp's reader folder is gone): logos 60,
  patches 60, text 60 placed files equal to `design-fs-f4es` (0 differ); images 97 of 124 compared so far, 0 differ.
  So the experiment's numbers stand as restated in the brief.

## Causes found

- The 0.1 mm shift: the turn rule (`turned`, REQ-FILL-TAT-014) takes a stitch of a few hundredths at a row's start or
  end, between 2 stitches that run opposite ways, for a turn, and moves its 2 points apart by half of what it falls
  short of 0.3 mm. On main that pushed a row's end point past the row's own (pulled) end by up to 0.15 mm. With the
  rule the short stitch doesn't exist, so the row ends at its segment's end and pull. Typed `lumthimo` 4.5 mm: the l's
  row at its top starts at -0.320 with the rule, -0.438 on main (a 0.064 mm first stitch pushed out by 0.118): the
  word is 0.118 mm narrower, on the left only, and centring moves it 0.059 mm, which the DST grid rounds to 0.1.
  Design pictures (experiment builds): 15 of 45 change their box, a side moving in by up to 0.118 mm or out by up to
  0.063 mm; at the 3 sides checked (qt12, dp5, qt02) the extreme point is a turn point 0.3 mm from the next.
  Case `req_fill_tat_024_the_rows_still_reach_the_fill_s_sides`: rectangle 20 mm, main 20.005 wide, rule 20.000.
- So the rule pulls rows in from where main's turn rule had pushed them; that is the stop condition, and it shows in
  REQ-AUTO-007's edge coverage (badges 0.972 -> 0.948).
- Thickest on photos (k01-8-vt-stacked, k21-8-vt-stacked, placed copies, `notes/row-ends-work/thick/`): with the cap
  off (`auto_thick_cap_fills=50`) the exact thread in the engine's thickest window on the 0.1 mm grid is the same or
  lower with the rule (k21 6.376 -> 6.327, k01 7.541 -> 7.393 and 7.245 -> 7.249), total thread +0.013 % / -0.083 %.
  The rises are the measure's steps (k01 placement 3: same exact thread 5.130, engine +0.09) and the cap's other
  choices (k01 placement 1's thickest moves to another place).

## Other cases that fail with the rule (not restated; proposed edits in notes/row-ends-work/proposed-restatements.diff)

- `req_font_069_a_joined_word_sews_one_layer_of_rows_at_its_join`: joined 2.070 / apart 2.150 (main 1.961 / 2.147),
  margin 0.1 not met. Exact thread at the spot on the grid: 2.3553 rule, 2.3548 main; the measure reads +0.11.
- `req_font_064_a_text_of_heavy_bowls...`: thickest 3.084 -> 3.094. Exact thread +0.021 fills: one row there reaches
  -0.053 where main's turn ended it at +0.005.
- `ts13_sheets_have_the_sizes_and_stitches...`: sizes same; stitches A 23,777 -> 23,808, B 14,378 -> 14,398, C 9,973
  -> 9,988, D 19,533 -> 19,561, E 5,918 -> 5,920.
- `req_auto_173_crowded_gives_today_s_columns`: TS-13C thickest 3.93 -> 3.91.
- `req_auto_067_where_3_areas_meet...`: corner 2.92, below the case's 3.0 floor (thinner).

## Not done

Goldens, docs pictures and shots, generated docs, changelog, roadmap row, machine-testing row, perf records,
auto_photos in release, other packages' tests, mutants, prepush, the pull request.
