# HANDOFF: x/small-text (EXPERIMENT lane, never merged)

Small plain text (4 to 5 mm) sews more stitches and thicker than C's. Cut from `origin/main` 83dfb453 (M13.100 merged).
With no `SC_X_` variable set this branch should sew as `main` (not yet shown on the corpus).

**Continued 2026-12-20.** Step 1 done: the release build compiles with both switches, no fix needed
(`bin/stitch-x` in the notes; wrappers `bin/stitch-ends`, `bin/stitch-rows`, `bin/stitch-both` set `SC_X_SMALL`).
Step 2 done: with no switch the branch sews main's 1,455 corpus texts byte for byte (`corpus_run.py`, 0 of 1,455
files differ from `bin/stitch-main`).

**Round 2, part B (2026-12-20): `SC_X_SMALL=sections` built** (`crates/stitchcraft-engine/src/generators/tatami/sew/x_sections.rs`,
hooked in `Part::sew` by a new `Stitching::sections`, set in `generate.rs::fill_settings` on rows pieces). Binary in the notes:
`bin/stitch-x` (round 1's build kept as `bin/stitch-x-r1`); wrappers `bin/stitch-sections`, `bin/stitch-es` (ends,sections),
`bin/stitch-esr` (ends,sections,rows). Measurements below under "sections" as they come in.

## Switches (built)

- `SC_X_DUMP_PLAN=FILE` (from x/letter-joins, `apps/stitchcraft-cli/src/commands/plan/xdump.rs`): the planned stitches
  with element and role. Changes no stitch.
- `SC_X_SMALL=ends` (`crates/stitchcraft-engine/src/x_small.rs`, hooked in `pipeline.rs` where a glyph's element gets
  its `Neighbours`): a glyph's piece sewn as rows gets the design's needle and the next element's `Approach`, both
  taken into its frame (`Frame::local`), so the tatami route starts nearest the letter before and ends nearest the
  letter after. On main it gets neither, and starts and ends at its first row's start. Assembly ties only where the
  thread is cut (`assemble.rs::join`), so no change is needed for "a letter reached by a sewn move ties neither in nor off".
  This breaks `REQ-FONT-047` (a glyph sews the same wherever it stands) for rows glyphs, on purpose.
- `SC_X_SMALL=rows` (`generators/tatami/stitches.rs`, new field `Stitching::clear`, 0 everywhere but here; set in
  `generate.rs::fill_settings`): on a piece sewn as rows (marked by `auto::rows::settings`: tatami, no underlay,
  `pull_compensation_mm` 0.2, `expand_mm` 0), a grid point keeps min(stitch / 4, 0.5 mm) from both ends of its row, as
  C does. It applies to every rows piece, glyphs and pictures' narrow parts alike.
- `SC_X_SMALL=sections` (`sew/x_sections.rs`; C's method in our words in its module docs): on a rows piece, the rows
  grouped into sections (a row's segment joins the section of the one segment of the row before it overlaps, when
  that one overlaps no other), each sewn back and forth (joins straight where inside, else a dogleg along the rows),
  from any of its 4 corners; next the section with the nearest start; ways between sections = straight kept inside
  (`clamp`) or either way along the ring, costed by rows of sewn sections crossed (up to 4 hidden). When that order
  crosses more, or the piece must end near a point (`ends`), every order is tried (up to 8 sections, DP over sets):
  fewest rows seen, then shortest travel, ending on a section whose end is within 1 mm of the nearest. The section
  holding the row nearest the end point is split in 2 halves when that row is more than 3 rows from both its ends.
  Not built: C's hidden-zone routing under later elements, and its gap rows; main's gap-fill rows are not sewn.

## `sections` measured (round 2, part B, 2026-12-20; final build = commit after 654861c4)

How it was got to: build 1 (sections, straight / ring ways only, crossing sewn rows where nothing better) rose 125 texts
by > 0.3 with `ends,sections` (up to +1.34, 69 newly over 2.5): script and italic faces, many small sections, the
nearest-next order crossing sewn rows. Build 2 added the way under the rows still to sew (`Grid::under`, a cell grid
of 0.1 mm with steps onto sewn rows 50 times dearer, then straightened) and C's cut where even that crosses more than
4 sewn rows. Build 3 also left out segments under 0.3 mm as C does: it left letters bare (Montserrat Italic `sass`
lost most of its strokes, whose rows are all that short), so it was taken out again; the final build is build 2
(its corpus files are identical to build 2's).

No switch: 0 of 1,455 corpus files differ from `bin/stitch-main` (`corpus/x1`).

30 texts (`q1.py`, `q2.py`, `q3.py`, `q3b.py`; logs `x-notes/small-text/q*-{sections,es,esr}.log`; es = ends,sections,
esr = ends,sections,rows):

| 30 texts | main | ends | sections | es | esr | C |
|---|---:|---:|---:|---:|---:|---:|
| moves between letters sewn / cut | 15 / 85 | 98 / 2 | 42 / 58 | 84 / 16 | 84 / 16 | 84 / 34 |
| median gap of a sewn move, mm | 2.62 | 0.53 | 2.17 | 1.13 | 1.15 | 1.11 |
| cuts inside a letter | 0 | 0 | 5 | 8 | 8 | 67 |
| runs per text median (mean) | 4 (3.83) | 1 (1.07) | 3 (3.1) | 1 (1.8) | 1 (1.8) | 4 (4.37) |
| lock stitches per text | 28 | 7 | 21 | 7 | 7 | 27 |
| thickest, median | 2.07 | 1.99 | 1.65 | 1.65 | 1.67 | |
| texts with lock thread at the thickest window | 28 | 10 | 8 | 6 | 4 | |
| thickest spot with tie-in and tie-off of one piece | 19 | 0 | 0 | 1 | 0 | |
| needle points on rows | 251 | 254 | 248 | 244 | 228 | 219 |
| row stitches under 0.5 mm | 16.7 | 17.8 | 16.2 | 16.3 | 2.0 | 2.5 |
| stitches crossing the rows > 0.6 mm, median (mean) | 16.5 | 21.0 | 6.0 (6.3) | 4.0 (6.1) | 4.0 (6.1) | 10.0 (9.5) |

Corpus, same-face medians main / switch / C (`corpus-h-{sections,es,esr}.md`):

| height | thickest: sections / es / esr | stitches: sections / es / esr | jumps es | runs es | lock-like es |
|---|---|---|---|---|---|
| 4 | main 1.96: 1.62 / 1.56 / 1.54 (C 1.75) | main 277: 248 / 238 / 223 (C 224) | 4 -> 0 (C 3) | 4 -> 1 (3) | 36 -> 11 (27) |
| 5 | 1.95: 1.58 / 1.57 / 1.56 (1.87) | 346: 319 / 305 / 284 (300) | 4 -> 2 (4) | 4 -> 2 (4) | 38 -> 18 (36) |
| 6 | 1.99: 1.56 / 1.56 / 1.56 (1.94) | 413: 388 / 370 / 346 (371) | 4 -> 3 (5) | 4 -> 3 (5) | 38 -> 27 (45) |
| 7 | 1.98: 1.57 / 1.58 / 1.58 (2.00) | 483: 451 / 438 / 407 (450) | 4 -> 4 (5) | 4 -> 4 (5) | 39 -> 36 (47) |
| 8 | 2.00: 1.57 / 1.58 / 1.58 (2.02) | 551: 518 / 508 / 468 (530) | 4 -> 4 (6) | 4 -> 4 (6) | 39 -> 37 (54) |
| all | 1.98: 1.58 / 1.57 / 1.57 (1.93) | 382: 350 / 338 / 317 (340) | 4 -> 2 (5) | 4 -> 2 (5) | 38 -> 22 (45) |

Thickest against main over all 1,455 (`rise.py`, `rise-*.md`):

| all 1,455 | changed | rise / fall > 0.05 | rise / fall > 0.3 | largest rise | over 2.5 (main 16) | newly over 2.5 | over 3.25 |
|---|---:|---:|---:|---:|---:|---:|---:|
| rows | 1455 | 160 / 171 | 3 / 1 | +0.33 | 16 | 1 | 0 |
| ends | 1375 | 444 / 641 | 100 / 130 | +1.02 | 30 | 24 | 0 |
| ends,rows | 1455 | 448 / 671 | 93 / 147 | +0.84 | 29 | 22 | 0 |
| sections | 1455 | 70 / 1320 | 13 / 934 | +0.77 | 7 | 5 | 0 |
| ends,sections | 1455 | 60 / 1336 | 16 / 947 | +0.82 | 13 | 10 | 0 |
| ends,sections,rows | 1455 | 59 / 1330 | 18 / 962 | +0.82 | 11 | 9 | 0 |

THE BAR (ends,sections: no more than 3 texts rising by 0.3, none newly over 2.5) is NOT met: 16 rise by more than 0.3,
10 go newly over 2.5 (Playfair Italic camp, Amita Bold and Regular camp, Jacquard 12 sass, Kaushan Script camp,
MonteCarlo Sages 4/6/8 mm). All are script, italic or blackletter faces; at 7 mm none rises by 0.3. By height, rise > 0.3:
4 mm 3, 5 mm 5, 6 mm 4, 7 mm 0, 8 mm 4. The 3 worst, the thickest window's thread by kind of stitch (`roles2.py`: row =
along the rows, turn = 0.6 mm or less, travel = longer and not along), main -> es:

| text | thickest | row | turn | travel | lock |
|---|---|---:|---:|---:|---:|
| 1307 MonteCarlo 6 mm Sages | 2.04 -> 2.96 | 1.20 -> 1.17 | 0.79 -> 0.66 | 0.05 -> 0.91 | 0 -> 0.23 |
| 869 Amita Bold 8 mm camp | 2.13 -> 2.84 | 1.31 -> 1.14 | 0.15 -> 0.42 | 0.31 -> 0.84 | 0.36 -> 0.43 |
| 1131 Jacquard 12 5 mm sass | 2.13 -> 2.49 | 1.32 -> 1.09 | 0.46 -> 0.42 | 0.36 -> 0.98 | 0 |

So what still rises is travel between sections (0.8 to 1.0 fills more at the spot) and, where the thread is cut inside a
letter, its locks: these glyphs break into 10 to 45 small sections (MonteCarlo `ages` 45), past the 8 an order is
searched for, so the nearest-next order leaves sections whose way in runs under or along rows sewn later or crosses up
to 4 sewn rows, several times through one spot.

`pieces2.py` (all 1,455, `pieces2-es.json`): no text loses a piece; no run untied (0 / 0); runs 5,849 -> 4,339. Its
bare-cloth reading (stitches drawn 0.4 mm wide from the plan dump) says 6.6 % of what main covers is bare at 4-5 mm
(median), but on the narrow letters that is main's travel beside its rows going away, not rows missing (looked at:
Montserrat Italic `sass`, every stroke sewn once with sections, twice on main); it is no measure of bare cloth here.

## Measured with the switches (2026-12-20)

### `ends` (step 3)

30 texts (`q1.py`, `q3.py`, `q3b.py`; logs in `x-notes/small-text/*-ends.log`):

| 30 texts | main | ends | C |
|---|---:|---:|---:|
| moves between letters: sewn / cut | 15 / 85 | 98 / 2 | 84 / 34 |
| median gap of a sewn move | 2.62 mm | 0.53 mm | 1.11 mm |
| runs per text, median (4 mm, 5 mm) | 4 (3, 4) | 1 (1, 1) | 4 (3, 6) |
| lock stitches per text | 28 | 7 | 27 |
| thickest, median | 2.07 | 1.99 | |
| lock thread at the thickest window, median (texts with any) | 0.41 (28/30) | 0.00 (10/30) | |
| thickest spot holding a tie-in and tie-off of the same piece | 19/30 | 0/30 | |

Corpus by height (`corpus_h.py ends`, `x-notes/small-text/corpus-h-ends.md`): 1,375 of 1,455 texts change (275 of
291 at each height). Same-face texts, medians main / ends / C:

| height | n | thickest | stitches | jumps | runs | lock-like end stitches | over 3.25 |
|---|---:|---|---|---|---|---|---|
| 4 | 256 | 1.96 / 1.92 / 1.75 | 277 / 264 / 224 | 4 / 0 / 3 | 4 / 1 / 3 | 36 / 9 / 27 | 0 / 0 / 0 |
| 5 | 250 | 1.95 / 1.88 / 1.87 | 346 / 334 / 300 | 4 / 0 / 4 | 4 / 1 / 4 | 38 / 10 / 36 | 0 / 0 / 0 |
| 6 | 253 | 1.99 / 1.91 / 1.94 | 413 / 400 / 371 | 4 / 0 / 5 | 4 / 1 / 5 | 38 / 10 / 45 | 0 / 0 / 0 |
| 7 | 257 | 1.98 / 1.92 / 2.00 | 483 / 479 / 450 | 4 / 2 / 5 | 4 / 2 / 5 | 39 / 18 / 47 | 0 / 0 / 0 |
| 8 | 257 | 2.00 / 1.96 / 2.02 | 551 / 556 / 530 | 4 / 3 / 6 | 4 / 2 / 6 | 39 / 20 / 54 | 0 / 0 / 0 |
| all | 1273 | 1.98 / 1.92 / 1.93 | 382 / 364 / 340 | 4 / 0 / 5 | 4 / 1 / 5 | 38 / 10 / 45 | 0 / 0 / 0 |

- Thickest of the changed texts: rise 444, fall 641 (by more than 0.05), median -0.03. Beyond the placement noise
  (0.3): rise 100, fall 130, by height 4 mm 16/33, 5 mm 20/30, 6 17/20, 7 23/19, 8 24/28. None goes over 3.25 (0 on
  main, 0 with ends); over 2.5: 16 on main, 30 with ends. Most raised: Playfair Display 8 mm Sages 1.97 -> 2.99,
  Carlito 5 mm sass 1.82 -> 2.55, Playfair 8 mm sass 1.98 -> 2.68. The cause, split at the spot (`cause_split`): all
  of it is the glyph's own top (rows and its in-fill travel), no lock: a route that starts and ends inside the letter
  sews some of its travel over rows already sewn. The lock thread it takes away is 0.4 fills; this adds up to 0.9.
- `pieces.py` over all 1,455: no text loses a piece; no run is left without a tie at either end (0 main, 0 ends);
  runs 5,849 -> 2,524.
- Script words joined by M13.100 (one glyph): `sass` and `camp` in Pacifico, Grand Hotel, MonteCarlo, Sacramento and
  Lobster Two do not change (one piece, nothing before or after it). `Sages` changes (the S and the joined `ages`
  meet), stitches equal, thickest about the same (`script_faces.py ends`).
- Outline sizes move in 293 texts, by 0.2 to 0.4 mm (DST size read at 0.2 mm steps): where a run starts and ends moved.

### `rows` (step 4)

30 texts: moves, runs and locks as on main (runs 4, locks 28, sewn moves 15 of 100); thickest 2.09 median (main 2.07,
within noise); locks at the thickest window 0.41; tie-in and tie-off of the same piece at the thickest spot 20/30
(main 19). `q2.py` (rows read from the DST files; `x-notes/small-text/q2-rows.log`):

| per text | main | rows | ends | C |
|---|---:|---:|---:|---:|
| needle points on rows | 251 | 237 | 254 | 219 |
| row stitches, median / mean | 1.00 / 1.06 | 1.10 / 1.17 | 1.00 / 1.04 | 1.10 / 1.20 |
| row stitches under 0.5 mm | 16.7 | 4.5 | 17.8 | 2.5 |
| stitches crossing the rows by > 0.6 mm | 16.5 | 16.5 | 21.0 | 10.0 |

So `rows` makes the row stitches like C's (short ones 16.7 -> 4.5, C 2.5) and leaves the crossing travel alone;
`ends` adds crossing travel (16.5 -> 21): that is where its thickness rises come from.

Corpus (`corpus-h-rows.md`): all 1,455 texts change. Thickest unchanged in the median at every height; rise / fall
by more than 0.05: 160 / 171; beyond 0.3: 3 rise (max +0.33), 1 falls; over 3.25: 0 / 0; over 2.5: 16 / 16.
Stitches, medians main / rows / C: 4 mm 277 / 264 / 224, 5 mm 346 / 328 / 300, 6 413 / 392 / 371, 7 483 / 455 / 450,
8 551 / 516 / 530, all 382 / 362 / 340 (-5 %). Jumps, runs, locks unchanged. `pieces.py`: no piece lost, no run
untied; sizes move by 0.2 mm in 91 texts.

### Both together (step 5)

30 texts: sewn moves 98 / 100, runs 1, locks 7 per text, thickest 1.96 median (main 2.07, ends 1.99), lock thread at
the thickest window 0.00 (9/30 texts have any), same-piece tie-in and tie-off at the thickest spot 0/30; rows: needle
points 239 per text (C 219), stitches under 0.5 mm 4.7 (C 2.5), crossing stitches 21.0 (main 16.5, C 10.0).

Corpus (`corpus-h-both.md`), same-face medians main / both / C:

| height | n | thickest | stitches | jumps | runs | lock-like end stitches | over 3.25 |
|---|---:|---|---|---|---|---|---|
| 4 | 256 | 1.96 / 1.91 / 1.75 | 277 / 250 / 224 | 4 / 0 / 3 | 4 / 1 / 3 | 36 / 9 / 27 | 0 / 0 / 0 |
| 5 | 250 | 1.95 / 1.87 / 1.87 | 346 / 314 / 300 | 4 / 0 / 4 | 4 / 1 / 4 | 38 / 9 / 36 | 0 / 0 / 0 |
| 6 | 253 | 1.99 / 1.91 / 1.94 | 413 / 380 / 371 | 4 / 0 / 5 | 4 / 1 / 5 | 38 / 10 / 45 | 0 / 0 / 0 |
| 7 | 257 | 1.98 / 1.92 / 2.00 | 483 / 447 / 450 | 4 / 2 / 5 | 4 / 2 / 5 | 39 / 18 / 47 | 0 / 0 / 0 |
| 8 | 257 | 2.00 / 1.96 / 2.02 | 551 / 521 / 530 | 4 / 3 / 6 | 4 / 2 / 6 | 39 / 20 / 54 | 0 / 0 / 0 |
| all | 1273 | 1.98 / 1.91 / 1.93 | 382 / 345 / 340 | 4 / 0 / 5 | 4 / 1 / 5 | 38 / 10 / 45 | 0 / 0 / 0 |

All 1,455 change; rise / fall by more than 0.05: 448 / 671; beyond 0.3: 93 rise (max +0.84), 147 fall; over 3.25:
0 / 0; over 2.5: 16 / 29. No piece lost, no run untied, runs 5,849 -> 2,529.

### Pictures (step 7; in `/home/claude/work/notes/small-text-work/pics/`, all looked at)

- `sheet-main-ends-01..07.png`, `sheet-main-rows-01..07.png` (`SHEET_H=4,5 sheets.py main ends|rows 9`): every text
  that changes at 4 and 5 mm, main | switch | C. With `ends` the orange jump lines between letters are gone on nearly
  every word; every letter is there and reads as on main. With `rows` the words look the same as main at this scale.
- `order-1.png`, `order-2.png` (`order.py`): 6 letters (Caladea 4 mm a, Liberation Sans 4 mm s, Playfair 5 mm a,
  Carlito 5 mm a, Inter 4 mm m, Merriweather 4 mm e) with the stitch order. Main starts and ends each letter at one
  top corner with the long moves out of it; `ends` starts at the side the letter before lies and ends at the side of
  the next, as wanted. But on the a of Playfair and of Carlito, `ends` crosses the bowl with 2 or 3 long travel
  lines over sewn rows (that is the +0.7 to +1.0 fills). C sews those letters in sections back and forth with no
  travel across sewn rows. `rows` changes no route; its row ends still reach the outline.
- `thick-both.png`, `thick-rows.png` (`close.py`, 8 px/mm, realistic and thickness): 4 texts. The long lines between
  letters on main's realistic preview are gone with both; the thickness view of Playfair camp shows more yellow in the
  a with both. Letters read in all.
- `bare-rows-worst.png` (16 px/mm): the 3 texts the bare-cloth measure (`bare.py main rows`) names worst. Edges are
  not eaten or left bare: the difference is a route line moving, not a row end.
- Bare-cloth (`bare.py`, 582 texts at 4 and 5 mm, stitches 0.4 mm wide): cloth main covers and `rows` leaves bare,
  median 0.09 mm2 (0.21 %), at most 2.2 mm2 (4.8 %, all route lines, see above); newly covered median 0.06 mm2.

### `rows` on the design sets (steps 4 and 6; `x-notes/small-text/scoreboard-st-{main,rows}.md`)

`run_ql.py KIND design --bin bin/stitch-{main,rows} --label st-{main,rows}`, `board_ql.py --label ...`. Every one of
the 15 logos, 15 patches and 15 text pictures changes (all have rows pieces). Stitches fall 2 to 6 % on each picture
(logos median 2,372 -> 2,291, patches 6,005 -> 5,860, text 1,599 -> 1,517; C 2,210 / 6,641 / 1,524); cuts the same.
Right-colour and bare cloth unchanged within 0.1 % on every picture but one (qt15 bare 14.3 -> 14.5). Board, ours
against C (ahead / level / behind), main -> rows: logos stitches 2/4/9 -> 3/8/4, past the drawn edge 3/11/1 ->
5/10/0; patches stitches 9/6/0 -> 10/5/0, sewn first 9 -> 8 of 15; text stitches 2/9/4 -> 5/7/3. The longest stitch
rises in the median (logos 4.2 -> 4.4 mm, patches 4.4 -> 4.7, text 4.1 -> 4.5; C 3.1 / 3.1 / 3.0): a row whose
grid point is dropped near an end sews one longer stitch. Thickest: logos 2.59 -> 2.65 (within noise, same counts),
patches 3.28 -> 3.28.

10 design photos (photo style: dog-on-turf-6, dog-running-6, pear, k08 cutout, k21 cutout, cat-4, k06 cutout, k09
cutout, temple-8, k03 cutout; `run_ql.py images design ... NAMES`): `rows` changes none of the 40 files (photo style
sews no rows piece).

### Both on the design sets (step 6; `scoreboard-st-both.md`)

`ends` changes only what `stitch lettering` sews: the 15 logos, 15 patches and the 8 drawn text pictures (qt01-08)
are byte for byte as with `rows` alone; the 7 typed texts (qt09-15) change. Typed texts, main -> both (C):

| picture | stitches | threads to cut | thickest |
|---|---|---|---|
| qt09 | 629 -> 560 (522) | 6 -> 1 (7) | 2.30 -> 1.95 (2.06) |
| qt10 | 1599 -> 1461 (1524) | 8 -> 1 (13) | 2.19 -> 2.02 (2.13) |
| qt11 | 1428 -> 1349 (1415) | 10 -> 9 (13) | 1.93 -> 2.28 (2.04) |
| qt12 | 1628 -> 1528 (1635) | 11 -> 5 (17) | 2.04 -> 2.23 (2.24) |
| qt13 | 1404 -> 1318 (1372) | 8 -> 1 (18) | 2.03 -> 2.28 (2.08) |
| qt14 | 1948 -> 1790 (2208) | 10 -> 7 (15) | 2.00 -> 1.98 (2.45) |
| qt15 | 1053 -> 912 (880) | 8 -> 1 (5) | 2.09 -> 2.25 (2.20) |

Text board, ours against C (ahead / level / behind), main -> both: threads to cut 13/0/2 -> 14/0/1, jumps left visible
12/2/1 -> 14/1/0, stitches 2/9/4 -> 4/9/2, needle holes 0/10/5 -> 2/11/2, thickest 4/11/0 -> 4/11/0 (median 2.04 ->
2.15, C 2.24), right thread 2/12/1 -> 2/13/0. Thickest rises on 4 of the 7 typed texts (+0.16 to +0.35) and falls
on 3: the same travel over sewn rows as on the corpus.

## Not done

- Step 8 (C's section order) not built.
- `ends` alone was not run on the design sets: on them it changes only the 7 typed texts, and `both` shows those.
- No sew-out. No requirement, test, mutant or doc work (experiment lane).

## Recommendation

`rows` goes to a proof now; `ends` does not, until step 8 (sewing a glyph's rows in sections, with no travel across
rows already sewn) is built under it and the corpus shows its thickness rises gone. `rows`: -5 % stitches on the
corpus and 2-6 % on every logo, patch and text, short row stitches 16.7 -> 4.5 per text (C 2.5), thickness, colour,
bare cloth and photos unchanged, no edge eaten. Its proof must settle: how a rows piece is marked (today by its three
settings, so a hand-drawn fill with the same settings changes too), the longest-stitch rise (median +0.2 to +0.4 mm),
every golden file of lettering, logos and patches, and a machine checkpoint entry. `ends` cuts runs 4 -> 1, locks
38 -> 10 and jumps 4 -> 0 per text and takes the stacked tie-in and tie-off off the thickest spot (19/30 -> 0/30), but
raises the thickest by more than 0.3 fills on 100 of 1,455 texts (up to +1.0); its proof would restate
`REQ-FONT-047` as "a glyph sews the same wherever it stands, except where it starts and ends, which its neighbours
set".

## Answers (main 83dfb453, 30 plain same-face texts: 15 faces at 4 mm and 15 at 5 mm, words Sages / sass / camp in turn)

### 1. Runs: the moves between letters

`q1.py` (C's needle points given the piece of our nearest top point; median fit 0.13 mm).

| | moves between letters | sewn | cut | gap when sewn | gap when cut | least gap between the 2 letters, at cuts |
|---|---:|---:|---:|---:|---:|---:|
| ours | 100 | 15 | 85 | 2.62 mm | 3.64 mm | 0.16 mm |
| C | 118 | 84 | 34 | 1.17 mm | 4.31 mm | 0.23 mm |

- Runs per text: ours median 4 (mean 3.83), C median 4 (mean 4.37). At 4 mm both 3, at 5 mm ours 4 and C 6. So on
  current main the brief's "5 against 3" does not hold for this sample. It came from an older main and one word.
- Where the cuts fall: all 85 of ours are between letters. Of C's 101 cuts, 34 are between letters and 67 inside a
  letter (C writes a trim as 3 tiny jumps and the move; each counted once).
- Why: on main each glyph is sewn alone in its frame with no needle and no next element. Its fill starts at its first
  row's start and ends there, so the move to the next letter runs from one letter's start corner to the next one's,
  about an advance long (3.64 mm), and the move rule (`moves.rs`: sewn anywhere only up to 1 mm) cuts it. Yet all 85
  cut moves join letters whose stitches come within 1 mm (median 0.16 mm). C goes to the nearest piece next and sews
  the way across under its own unsewn rows and the hops of up to 1 mm between them (`route.rs`, `connect` in
  `design.rs`; it refuses a way over more than a few rows already sewn).
- Expected from `ends`: most letter moves under 1 mm and sewn, so fewer runs and locks. Not yet measured.

### 2. Rows (`q2.py` on the same 30 DST files)

| per text | ours | C |
|---|---:|---:|
| rows | 103 | 97 |
| needle points on rows | 251 | 219 |
| row stitches, median / mean | 1.00 / 1.06 mm | 1.10 / 1.20 mm |
| row stitches under 0.5 mm | 16.7 | 2.5 |
| stitches crossing the rows by > 0.6 mm | 16.5 | 10.0 |

Mean points per row by row length: 0-1 mm 2.12 against 2.00; 1-2 mm 2.32 against 2.14; 2-3 mm 2.93 against 2.75.

- Why: ours (`tatami/stitches.rs`, Ink/Stitch's rule) takes the row's start, every stagger-grid point past it, and the
  end unless it lies within 0.1 mm, so a grid point can land just past a row's start or just before its end. C
  (`stitch/fill.rs`, `needles`) keeps grid points min(len / 4, 0.5 mm) from both ends. Both use 3 mm stitches and
  stagger 4. That accounts for most of the +32 points.
- Travel: ours is the Euler-circuit route with underpath travel between stretches of rows. C groups rows into sections
  (a row over exactly one row before joins its section, going round a corner along the rows where a straight join
  would leave the shape), sews each back and forth, and goes to the nearest section next. That gives +6.5 crossing
  stitches per text for ours.

### 3. Locks on rows (`q3.py`, `q3b.py`)

- Lock stitches per text: ours 28 (4 mm 21, 5 mm 28), C 27 (4 mm 18, 5 mm 45). All of ours lie on the glyph's own
  rows, 16 of 28 along them (C 18.5 of 27 along x).
- At the thickest window: thickest 2.07 fills median, of which locks 0.41 (mean 0.40). Lock thread is there on 28 of
  30 texts.
- The thickest spot holds a tie-in AND a tie-off of the same glyph on 19 of 30 texts (two locks within 0.6 mm on 19,
  one on 5). Cause: the glyph starts and ends at the same corner (see 1), so its tie-in and its tie-off land 0.2 mm
  apart on its first row. The count of locks is like C's. What differs is that ours stack.
- `ends` should take both away at once: a letter left by a sewn move has no tie-off, and its end is no longer at its
  start.

## Next (as first written; steps 1-7 done 2026-12-20, step 8 not built)

1. Build: `cd /home/claude/work/wt/small-text && CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
   CARGO_TARGET_DIR=/home/claude/work/targets/small-text nice -n 19 cargo build --release -p stitchcraft-cli --bin stitch`
   (the deps are built, so it is only the workspace crates now). Fix any compile error.
2. Copy to `notes/small-text-work/bin/stitch-x`. Check that it sews main's files with no switch: `corpus_run.py bin/stitch-main main`,
   `corpus_run.py bin/stitch-x x0`, `corpus_cmp.py main x0` must say 0 changed.
3. `q1.py bin/stitch-x ends SC_X_SMALL=ends`, `q3.py ... ends SC_X_SMALL=ends`, `q3b.py bin/stitch-x SC_X_SMALL=ends`,
   `q2.py out/q1-rows` after `q1.py bin/stitch-x rows SC_X_SMALL=rows`, and both together.
4. Corpus per switch with wrapper scripts that set `SC_X_SMALL` (as script-joins' `bin/stitch-join`); `corpus_cmp.py`, by
   height. Then the design sets (`quality-loop-work/run_ql.py KIND design --bin ... --label st-...`, `board_ql.py`) and
   10 design photos if `rows` changes pictures' shapes. Never `unseen`.
5. Pictures: `sheets.py main ends 9` etc., close views, thickness previews; look at all of them.

## Files

Notes folder `/home/claude/work/notes/small-text-work/` (copies of the scripts and main's results in `x-notes/small-text/`):
`q1.py BIN LABEL [VAR=VALUE...]` (writes `q1-LABEL.json`, DSTs in `out/q1-LABEL/`), `q2.py DIR...`, `q3.py BIN LABEL [VAR=VALUE...]`,
`q3b.py BIN [VAR=VALUE...]`; results `q1-main.log`, `q1-main.json`, `q2-main.log`, `q3-main.json`. Copied from script-joins-work
(paths fixed): `corpus_run.py`, `corpus_cmp.py`, `sheets.py`, `roles.py`, `cause_split.py`, `close.py`, `spot.py`, `area2.py`.
`bin/stitch-main` is main plus the dump (no switch code). No pictures yet. Corpus not run yet.
