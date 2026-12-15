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
- `SC_X_SCRIPT=whole` (`x_script::whole_rows`, hooked in `auto::sewn`): a glyph whose parts are all filled (no part
  sewn along its middle; the rules "arms" and "refused" do this) sews them as rows when its rules sew rows, as its
  narrow parts would: no underlay of its own, no outline, 0.2 mm row pull (`rows::settings`). Main sews such a glyph
  as itself, a fill with its underlay and a run round its outline. Combine: `SC_X_SCRIPT=join,whole`.
- `SC_X_SCRIPT=rules` (with `join`): a joined glyph keeps the rules' way, not re-digitized as any shape for its
  thickness (`REQ-FONT-062`) or its text's heavy strokes (`REQ-FONT-064`). Measured: it changes no corpus file
  (all 1,455 the same as `join`), so the least-thick fallback was not what sent joined words to a whole fill. Dead.

## Status

1. [x] Cause confirmed on 6 script texts (below).
2. [x] Switch built.
3. [x] Corpus, main beside switch beside C.
4. [x] Design sets (text, logos, patches).
7. [x] `whole`, found from the texts `join` raised (section 2), and `join,whole` measured on everything again.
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

**What raises 17.** 12 of the 17 are texts where the joined glyph is sewn whole: a fill with its underlay and a
run round its outline, which lays 2 fills over a wide area (1256 Lobster Two 5 mm `camp`: 2.17 to 2.95; 1239).
It is not the least-thick fallback (`SC_X_SCRIPT=rules` changes no file); it is the shape rules: a joined word has
no part sewn along its middle (`SC-I0912`, "sews by the rule arms ... reaching 1.99 times as far as its widest
circle"), and `auto::sewn` then sews the shape as itself, outside the rows code. Main does the same to single glyphs
(Lobster Two Bold Italic's `a`, "refused"): 30 of these 120 texts in main, 23 with join. The other 5 rise by 0.03
to 0.18, within placement noise. Hence `whole` (below). `SC-I0306` (non-zero fills a place wound twice) is newly said on 19 texts: the joined outline is the
members' outlines laid together, not their union; a proof would union them. `SC-W0304` goes from 12 texts to 0.

### 2b. `join,whole` and `whole` alone (corpus, same scripts)

| same-face texts | n | thickest main / join+whole / C | stitches | jumps | over 3.25 |
|---|---:|---|---|---|---|
| all | 1273 | 2.00 / 1.98 / 1.93 | 387 / 382 / 340 | 4 / 4 / 5 | 9 / 0 / 0 |
| changed | 152 | 2.60 / 1.95 / 1.98 | 435 / 360 / 347 | 4 / 2 / 5 | 9 / 0 / 0 |
| Grand Hotel | 15 | 2.71 / 1.92 / 2.02 | 356 / 319 / 284 | 4 / 0 / 4 | 0 / 0 / 0 |
| Lobster Two | 60 | 2.52 / 1.95 / 1.98 | 428 / 352 / 356 | 4 / 0 / 4 | 8 / 0 / 0 |
| MonteCarlo | 9 | 2.14 / 2.01 / 1.45 | 406 / 356 / 251 | 4 / 0 / 5 | 0 / 0 / 0 |
| Pacifico | 15 | 2.93 / 1.96 / 2.07 | 353 / 296 / 294 | 4 / 0 / 5 | 1 / 0 / 0 |
| Sacramento | 10 | 2.25 / 1.98 / 1.89 | 346 / 308 / 224 | 4 / 0 / 5 | 0 / 0 / 0 |
| Shojumaru | 15 | 2.45 / 1.92 / 2.15 | 491 / 428 / 448 | 4 / 4 / 7 | 0 / 0 / 0 |
| Limelight | 15 | 2.08 / 1.87 / 1.96 | 444 / 385 / 375 | 4 / 4 / 5 | 0 / 0 / 0 |
| Liberation Mono | 60 | 2.05 / 1.99 / 2.00 | 417 / 416 / 388 | 4 / 4 / 6 | 0 / 0 / 0 |

| by height, same-face | n | thickest main / join+whole / C | stitches |
|---|---:|---|---|
| 4 mm | 256 | 2.00 / 1.96 / 1.75 | 278 / 277 / 224 |
| 5 mm | 250 | 1.98 / 1.95 / 1.87 | 350 / 346 / 300 |
| 6 mm | 253 | 2.01 / 1.99 / 1.94 | 417 / 413 / 371 |
| 7 mm | 257 | 2.00 / 1.97 / 2.00 | 489 / 483 / 450 |
| 8 mm | 257 | 2.05 / 2.00 / 2.02 | 561 / 551 / 530 |

180 texts change (the 120 of `join` and 60 more of 16 faces with a glyph sewn whole: Shojumaru 10, Merriweather 7,
Liberation Mono 6, Jacquarda Bastarda 9 6, Liberation Serif 5, Jacquard 12 5, Jersey 15 5, ...); 22 of 43 faces
sew main's file. No failure. Thickest lower on 172, higher on 5 (most +0.18, 1230; then +0.12, +0.03, +0.01,
+0.01: within placement noise), median -0.68. Over 3.25: main 9, join+whole 0. Area at 2 fills or more on the
180, median: main 3.09 mm², join+whole 0.06, C 0.13; higher than main on 2 texts. Against `join` alone, `whole`
changes 83 texts, lower on all 83 (median -0.86). `whole` alone: 90 texts, lower on 89, higher on 1 (+0.03).
`SC-I0306` and the 0.2 to 0.4 mm size changes remain as under `join`.

The 6 cause texts with join+whole (file thickest): 1217 1.81 (C 1.85), 1340 1.89, 974 1.92, 1314 1.95, 1404 1.78,
1180 2.16 (unchanged, no overlap).

**Design sets** (`run_ql.py ... --label sj-main | sj-join | sj-joinwhole`, `board_ql.py`; scoreboards
`quality-loop-work/scoreboard-sj-*.md`). Drawn text and logos are paths, not glyphs: logos and patches sew main's
files with every switch. Of the text set only the 2 typed texts in a font change: qt12-typed (a script) with
`join`: stitches 1646 to 1628, jumps in sight 12 to 11, thickest unchanged; qt10-typed (a serif) with `whole`:
thickest 2.76 to 2.19, stitches 1689 to 1599, bare 15.6 to 14.6 %. Text set medians: thickest 2.04 all three
(C 2.24), stitches 1646 / 1628 / 1599 (C 1524); thickest behind C on 1 picture with main, 0 with join+whole.
Picture `pics/design-typed-qt10-qt12.png` (realistic, scale 8), looked at: qt10 loses its outline runs, qt12 reads
as main's.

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
- `close-coverage.png` (1310, 1258, 1210): the texts whose covered area moved most with join (0.90 to 1.13 of
  main's; median 0.99): 1258 is the whole-fill way with its outline ring; 1310 and 1210 read as main.
- join+whole: `sheet-main-joinwhole-01.png` to `-04.png`, all 180 changed texts, every cell looked at (22 tiles):
  each word reads joined, no gap at a join, no letter cut short; the plain and display faces that `whole` changes
  (Liberation Mono and Serif, Merriweather, Abril Fatface, Shojumaru, Limelight) lose main's outline runs and
  crossing underlay and look like C's rows; Jacquard 12, Jacquarda Bastarda 9 and Jersey 15 are not the same face
  in C. `close-jw-joins-a.png` (1217, 974), `close-jw-joins-b.png` (1224, 1340): no 2-fill spot left at any join
  in the thickness view; `close-jw-raised.png` (1256, 1258): the outline ring that `join` gave them is gone.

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

At 4 mm ours ties every glyph in and off (5 runs, 7 lock stitches at each glyph, 35), C ties fewer runs (3): +18
stitches. The rest is +64 stitches and +38 mm of thread (22 %) at the same number of rows (96 against 95), so the
same row spacing. Split by direction (rows run along x in both): stitches over 0.6 mm across the rows, ours 14 (16 mm)
against C's 4 (5 mm), travel inside letters; along the rows 135 stitches (150 mm) against 113 (139 mm), so our row
stitches are shorter on small letters (1.11 against 1.23 mm) and a row has more needle points. At 8 mm the rows'
thread is within 2 % of C's and C ties more (66 end stitches to our 46). At our thickest window at 4 mm the locks
carry 0.39 fills (median; 8 mm 0.51), the rest one glyph's own top (1.68): at 4 mm the gap to C (2.00 against 1.75 on
current main, all 256 same-face texts) sits on locks laid on rows. Not changed by any switch here.

## Recommendation

Prove `join,whole` as one roadmap step: the glyphs of one text and thread whose areas overlap are one glyph, and a
glyph sewn whole sews rows when its rules sew rows. In the proof, join the outlines by union (here they are laid
together under non-zero, which says `SC-I0306` on 19 texts), and give the 0.2 to 0.4 mm size changes a case. Drop
`rules`. Not measured: whether `whole` should hold for automatic shapes that are not glyphs (pictures' shapes).
Next on letters, from section 4: the locks at 4 mm (a lock per glyph, laid on rows).

## How to run

Notes folder `/home/claude/work/notes/script-joins-work/` (copies in `x-notes/script-joins/`): `cause_split.py BIN LABEL
IDX...` (corpus rows of `margins-serif-work/s5-corpus.json`); `corpus_run.py BIN LABEL` then `corpus_cmp.py main join`,
`area2.py main join`, `sheets.py main join 9`, `close.py OUT.png 24 IDX...`, `spot.py LABEL IDX OUT.png R GRID`,
`roles.py BIN`. Wrappers `bin/stitch-main` (this branch, no switch), `bin/stitch-join`, `bin/stitch-joinr`, `bin/stitch-whole`,
`bin/stitch-joinwhole`. Design sets:
`quality-loop-work/run_ql.py KIND design --bin bin/stitch-join --label sj-join`, `board_ql.py --label sj-join`.

Build: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=/home/claude/work/targets/script-joins nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`.
