# HANDOFF: m13-script-joins (PROOF lane, M13.100)

Proof of `x/script-joins` (`SC_X_SCRIPT=join,whole`): the overlapping glyphs of a text sew as one, joined by
union (`crates/stitchcraft-engine/src/auto/joins.rs`), and a glyph filled whole sews as rows (`joins::whole`,
called in `auto::sewn`). New warning `SC-W1136` when the join runs out of work.

## Status
- [x] Code (joins.rs, two calls in auto/mod.rs, SC-W1136 registered).
- [x] Corpus with the release build against the experiment's `joinwhole` files: STOP CONDITION MET (below).
- [ ] Cause of the 5 texts that got thicker, and of the size changes.
- [ ] Requirements REQ-FONT-069 (join), REQ-AUTO-229 (whole), cases, docs, goldens, pictures.

## How to run
Notes `/home/claude/work/notes/script-joins-proof-work/`. Corpus: `python3 -I corpus_run.py bin/stitch-proof1 proof1`.
Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/script-joins-proof nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.

## Lead's decision (2026-12-15): keep the union, go on to a draft pull request; bars are against main

## Was stopped: 9 texts thicker than the experiment by more than 0.1 fills (2026-12-15)

Release build of f8bd1740 (`bin/stitch-proof1`), the 1,455 corpus texts. No text fails. The same 180 texts change
against main as with `SC_X_SCRIPT=join,whole`; 1,426 files are byte-equal to the experiment's, 29 differ, all Lobster
Two, Grand Hotel and Sacramento. On the 29: 10 higher, 9 lower, median 0.00; 9 higher by more than 0.1:
1398 Sacramento 7 `Sages` 1.79 -> 2.21 (main 2.10, C 1.87), 1253 Lobster Two 7 `sass` 1.70 -> 1.98, 1236 2.11 -> 2.36
(main 2.35), 1207 1.75 -> 1.95, 1252 1.98 -> 2.15, 1409 2.02 -> 2.19, 1405 2.49 -> 2.62 (main 2.56), 1238 2.01 -> 2.13,
1407 1.96 -> 2.08. Largest falls: 1209 2.10 -> 1.75, 1206 1.95 -> 1.70, 1221 2.03 -> 1.80. Table:
`/home/claude/work/notes/script-joins-proof-work/proof1-vs-exp.md`.

The 152 changed same-face texts: thickest median main 2.60 | experiment 1.95 | proof 1.94; over 3.25: 9 | 0 | 0;
stitches 435 | 360 | 360. Against main, 169 of the 180 lower, 8 higher (1230 +0.18, 1251 +0.12, 1398 +0.11, 1405
+0.06, 964 +0.03, 1200 +0.03, 1236 +0.01, 1319 +0.01).

Cause of the difference from the experiment: the union outline alone. A temporary build that lays the members' curved
outlines together (the experiment's outline, the rest of this branch's code unchanged; not committed) sews all 29
texts byte-equal to the experiment. The union is a polygon flattened at `SHAPE_TOLERANCE`; the rows and the route
inside the joined shape then differ. Pictures `cmp/1398-pair.png`, `cmp/1253-pair.png`, `cmp/1236-pair.png`
(experiment left, proof right, stitch order blue to red): at 1253's thickest spot a travel run of the proof crosses
the first letter's rows where the experiment's route ran along them; 1398's route through the g differs too.
Not measured: SC-I0306 (the `lettering` command prints warnings only). SC-W0304 is said on 11 of the 180 texts.

## Cause split (temporary build with the experiment's plan dump, `bin/stitch-proof1-dump`; main = experiment's `stitch-main`, c48086ce)

Texts higher than main by the DST reading: 964, 1200, 1230, 1236, 1251, 1319, 1398, 1405. By the engine's own reading of the
plan (proof | main): 964 2.54 | 2.54, 1200 2.10 | 2.26, 1230 2.00 | 2.10, 1236 2.00 | 2.12, 1251 2.03 | 2.26, 1319 2.23 | 2.32,
1398 1.90 | 2.20, 1405 2.72 | 2.59. Only 1405 is higher by the engine. At every thickest spot of the proof all thread is one
joined glyph's own top (plus locks at 1251, 964, 1200): its rows in 2 or 3 passes (sections) and stitches across the rows
(travel inside the shape). 1405: across 1.29 fills (one pass of 3 stitches 0.54), rows 1.11. Main shows the same in a single
glyph: 1405's a, 2.38 fills of its own top, a pass across of 0.51; 1230's s, three passes of its rows and a lock.
Split by `tools/split2.py LABEL IDX`; pictures `pics/spots.png` (1405 main, 1405 proof, 1230 main, 1230 proof, 1398 proof).

## Size (plans, `tools/sizes2.py`)
Main sews a glyph whole on 90 of the 180: width +0.155 mm median (to +0.425), height -0.053 (to -0.367): rows pull 0.2 mm past
each side where the outline run lay on the edge, and the top and bottom rows lie inside it. Join only (90): median 0, within
+-0.2: each letter's own first and last stitches reach its tips (1213: main's last s starts at its tip, y -3.62; the joined
word's top is a row, -3.53). `inspect` sizes move in 0.2 mm steps (centred text, 0.1 mm grid).

## Diagnostics on the 180 (CLI output, every severity)
SC-I0306 main 3, join 22, experiment 0, proof 0. SC-W0304 main 21, experiment 11, proof 11 (the same texts: Jacquard 12 and
Jacquarda Bastarda 9, pixel faces; a glyph sewn whole on main is now a fill per square, 0.89 mm2 each).
