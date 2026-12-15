# HANDOFF: m13-script-joins (PROOF lane, M13.100)

Proof of `x/script-joins` (`SC_X_SCRIPT=join,whole`): the overlapping glyphs of a text sew as one, joined by
union (`crates/stitchcraft-engine/src/auto/joins.rs`), and a glyph filled whole sews as rows (`joins::whole`,
called in `auto::sewn`). New warning `SC-W1136` when the join runs out of work.

## Status
- [x] Code (joins.rs, two calls in auto/mod.rs, SC-W1136 registered).
- [ ] Corpus with the release build against the experiment's `joinwhole` files.
- [ ] Cause of the 5 texts that got thicker, and of the size changes.
- [ ] Requirements REQ-FONT-069 (join), REQ-AUTO-229 (whole), cases, docs, goldens, pictures.

## How to run
Notes `/home/claude/work/notes/script-joins-proof-work/`. Corpus: `python3 -I corpus_run.py bin/stitch-proof1 proof1`.
Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/script-joins-proof nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
