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

## Stopped: 9 texts thicker than the experiment by more than 0.1 fills (2026-12-15)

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
