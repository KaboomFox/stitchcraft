# HANDOFF: x/script-joins (EXPERIMENT lane, never merged)

Connected scripts sew thicker than C's at the joins of their letters. Cut from `origin/main` c48086ce.
With no `SC_X_` variable set this branch sews as `main`.

## Switches

- `SC_X_DUMP_PLAN=FILE` (from x/letter-joins, `apps/stitchcraft-cli/src/commands/plan/xdump.rs`): the planned
  stitches with element and role, for measuring. Changes no stitch.
- `SC_X_SCRIPT=join` (`crates/stitchcraft-engine/src/auto/x_script.rs`, hooked at the top of `auto::sewing`):
  the glyphs of one text, thread and settings whose areas overlap by more than 0.01 mm², and that sew as rows,
  become one glyph before digitizing: every member's outline under the non-zero rule, in the first member's
  frame, with the trim or stop after the last. C sets a text this way (all glyph outlines in one fill, non-zero).
  Each glyph is digitized alone in its frame (`REQ-FONT-047`), so the join has to happen before `glyphs::framed`,
  not in `auto/rows.rs`: there a shape is one glyph already.

## Status

1. [x] Cause confirmed on 6 script texts (below).
2. [x] Switch built.
3. [x] Corpus, main beside switch beside C.
4. [ ] Design sets (text, logos, patches).
5. [x] Pictures (sheets of all 120 changed texts, close views of 4 joins and 2 raised texts).
6. [x] Plain faces: stitches by role against C (numbers only).

## Numbers

### 1. The cause (main c48086ce, `cause_split.py`, 4 grids 0.25 mm apart)

Thread at the thickest window, split by glyph: "own" is the glyph with the most top thread there, "other" the
rest of the glyphs' top thread.

| text | file thickest | own glyph top | other glyph top | with `join`: file thickest | C |
|---|---:|---:|---:|---:|---:|
| 1217 Lobster Two Bold Italic 6 mm Sages | 3.48 | 2.42 | 0.75 | 2.80 | 1.85 |
| 1340 Pacifico 4 mm sass | 2.84 | 1.74 | 1.05 | 1.89 | 1.59 |
| 974 Grand Hotel 8 mm camp | 3.05 | 1.61 | 1.55 | 1.92 | 1.99 |
| 1314 MonteCarlo 8 mm sass | 2.24 | 1.29 | 1.12 | 1.95 | 1.28 |
| 1404 Sacramento 8 mm sass | 2.56 | 1.37 | 1.27 | 1.78 | 1.53 |
| 1180 Kaushan Script 4 mm camp | 2.16 | 2.19 | 0 | 2.16 (no join) | 1.58 |

5 of 6: two neighbouring glyphs both sew top rows on the thickest spot (grid 0; grid 2 agrees). Kaushan's
thickest spot is one glyph's own rows (a fill on itself, the cause x/letter-joins found), and its letters
don't overlap there: the switch changes nothing on it. With the switch every thickest spot holds one glyph.

### 2. The corpus (1,455 texts; main c48086ce, `join`, C from `c-rows.json`)

`corpus_run.py`, `corpus_cmp.py`, `area2.py`. No text fails. 120 texts change, all of 5 faces: Lobster Two 60 of 60,
Grand Hotel, MonteCarlo, Pacifico and Sacramento 15 of 15 each. The other 38 faces (1,335 texts, Kaushan Script
included) sew the same file as main, byte for byte.

| same-face texts | n | thickest main / join / C | stitches | jumps | over 3.25 |
|---|---:|---|---|---|---|
| all | 1273 | 2.00 / 1.99 / 1.93 | 387 / 385 / 340 | 4 / 4 / 5 | 9 / 1 / 0 |
| changed | 109 | 2.56 / 2.02 / 1.95 | 390 / 352 / 312 | 4 / 0 / 4 | 9 / 1 / 0 |
| Grand Hotel | 15 | 2.71 / 1.97 / 2.02 | 356 / 319 / 284 | 4 / 0 / 4 | 0 / 0 / 0 |
| Lobster Two | 60 | 2.52 / 2.06 / 1.98 | 428 / 373 / 356 | 4 / 0 / 4 | 8 / 1 / 0 |
| MonteCarlo | 9 | 2.14 / 2.01 / 1.45 | 406 / 356 / 251 | 4 / 0 / 5 | 0 / 0 / 0 |
| Pacifico | 15 | 2.93 / 2.01 / 2.07 | 353 / 304 / 294 | 4 / 2 / 5 | 1 / 0 / 0 |
| Sacramento | 10 | 2.25 / 1.98 / 1.89 | 346 / 308 / 224 | 4 / 0 / 5 | 0 / 0 / 0 |

(MonteCarlo and Sacramento: C sews their hairlines as a run or not at all, so C's numbers there are of less thread.)

Area of thread at 2 fills or more (4 grids, mean, mm²), the 120 changed texts, median: main 1.81, join 0.13, C 0.09;
lower with join on 98, higher on 21. Thickest lower on 98 changed texts, higher on 17, median change -0.31.
Newly over 3.25: 1 (1239 Lobster Two Italic 8 mm `sass`, 3.22 to 3.75).

**What raises 17.** 12 of the 17 are texts where the joined glyph is sewn by the least-thick fallback
(`REQ-FONT-062`, `glyphs/least.rs`): read alone with the rules its thickest spot reaches the warning's limit, so
it is digitized again as any shape is, a whole fill with its underlay and a run round its outline, which reads
lower at its peak but lays 2 fills over a wide area (1256 Lobster Two 5 mm `camp`: 2.17 to 2.95; 1239). The
rules' reading of the joined word is high because the fill's own route travels over its rows (the cause
x/letter-joins found, "a fill on itself"; `spot.py join 1256`: travel across the m-p join). Main sends 30 of these
120 texts' glyphs that way, join 23 (11 of them not raised). The other 5 rise by 0.03 to 0.18, within placement
noise. `SC-I0306` (non-zero fills a place wound twice) is newly said on 19 texts: the joined outline is the
members' outlines laid together, not their union; a proof would union them. `SC-W0304` goes from 12 texts to 0.

### 3. Pictures (looked at, all)

`/home/claude/work/notes/script-joins-work/pics/`:
- `sheet-main-join-01.png`, `-02.png`: all 120 changed texts, main (blue) | join (green) | C (red), needle
  stitches from the DST files. Every cell looked at (in 12 tiles at full size). Each joined word reads as one
  connected word: no gap opened at any join, no letter cut short; main's dark seams at the joins (Lobster Two
  `sass`, Pacifico, Grand Hotel `camp`) are gone. Diagonal travel lines across the rows show on several joined
  words (962, 1234, 1239, 1347, 1349, 1256).
- `close-joins-a.png` (1217, 974), `close-joins-b.png` (1224, 1340): realistic and thickness previews at 24 px/mm,
  main | join | C. 974's yellow (2 fills) at the a-m and m-p joins is gone with join; 1217 (Lobster Two Bold
  Italic) loses its peak (3.48 to 2.80) but its joined glyph goes the fallback way, and its 2-fill area doubles
  (7.6 to 14.9 mm²).
- `close-raised.png` (1256, 1239): the fallback way, outline run round every letter, wide 2-fill area.
- `spot-1256-join.png`, `spot-1217-join.png`, `spot-1217-main.png`: stitches round the thickest spot by order.

Size: 22 changed texts differ from main by 0.2 to 0.4 mm in width or height (DST's 0.1 mm grid and the
fallback's outline run); no letter is shorter in the pictures.

### 4. Plain faces: where our extra stitches come from (numbers only, main c48086ce; `roles.py`)

15 plain faces, one text each at 4 and at 8 mm, same face as C. Ours by the plan's roles: only lock and top
(rows have no underlay and no travel). Both read the same way from DST: up to 6 stitches of 0.6 mm or less at each
end of a run of needle stitches ("ends", the locks), and the rest.

| median | ours 4 mm | C 4 mm | ours 8 mm | C 8 mm |
|---|---:|---:|---:|---:|
| needle stitches | 307 | 242 | 629 | 603 |
| runs (between jumps) | 5 | 3 | 5 | 7 |
| ends (lock-like), stitches | 45 | 27 | 46 | 66 |
| ends, thread mm | 12.1 | 9.6 | 12.5 | 24.2 |
| the rest, stitches | 272 | 208 | 583 | 522 |
| the rest, thread mm | 208 | 170 | 590 | 579 |
| rows (direction turns) | 96 | 95 | 201 | 211 |
| ours' plan: lock / top stitches | 35 / 279 | | 35 / 589 | |

At 4 mm ours ties every glyph in and off (5 runs, 7 lock stitches each end, 35), C ties fewer runs (3): +18 stitches.
The rest is +64 stitches and +38 mm of thread (22 %) at the same number of rows, so the same row spacing: ours lays
more thread per row on small letters (longer rows past the edge, or turns sewn along the edge), not more rows. At
8 mm the rows' thread is within 2 % of C's and C ties more. At our thickest window at 4 mm the locks carry 0.39
fills (median; 8 mm 0.51), the rest one glyph's own top (1.68). The +0.19 at 4 mm sits on locks laid on rows.

## How to run

Notes folder `/home/claude/work/notes/script-joins-work/` (copies in `x-notes/script-joins/`): `cause_split.py BIN LABEL
IDX...` (corpus rows of `margins-serif-work/s5-corpus.json`); `corpus_run.py BIN LABEL` then `corpus_cmp.py main join`,
`area2.py main join`, `sheets.py main join 9`, `close.py OUT.png 24 IDX...`, `spot.py LABEL IDX OUT.png R GRID`,
`roles.py BIN`. Wrappers `bin/stitch-main` (this branch, no switch), `bin/stitch-join`. Design sets:
`quality-loop-work/run_ql.py KIND design --bin bin/stitch-join --label sj-join`, `board_ql.py --label sj-join`.

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/script-joins nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
