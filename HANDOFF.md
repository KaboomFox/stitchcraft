# HANDOFF: x/small-text (EXPERIMENT lane, never merged)

Small plain text (4 to 5 mm) sews more stitches and thicker than C's. Cut from `origin/main` 83dfb453 (M13.100 merged).
With no `SC_X_` variable set this branch should sew as `main` (not yet shown on the corpus).

**Round 4 (2026-12-20): `SC_X_SMALL=best,all` built and measured; the bar is NOT met, `all` stays out of the proof; see "Round 4" below.** **Round 3 (2026-12-20): `SC_X_SMALL=best` built and measured, the bar for `ends,best` met; see "Round 3" below and its
recommendation.** Round 2 part B (sections) results are in "`sections` measured" below; round 1 notes follow. Step 1 done: the release build compiles with both switches, no fix needed
(`bin/stitch-x` in the notes; wrappers `bin/stitch-ends`, `bin/stitch-rows`, `bin/stitch-both` set `SC_X_SMALL`).
Step 2 done: with no switch the branch sews main's 1,455 corpus texts byte for byte (`corpus_run.py`, 0 of 1,455
files differ from `bin/stitch-main`).

**Round 2, part B (2026-12-20): `SC_X_SMALL=sections` built** (`crates/stitchcraft-engine/src/generators/tatami/sew/x_sections.rs`,
hooked in `Part::sew` by a new `Stitching::sections`, set in `generate.rs::fill_settings` on rows pieces). Binary in the notes:
`bin/stitch-x` (round 1's build kept as `bin/stitch-x-r1`); wrappers `bin/stitch-sections`, `bin/stitch-es` (ends,sections),
`bin/stitch-esr` (ends,sections,rows). Measurements below under "sections" as they come in.

## Round 6 (brief `notes/round6-edge-leadin-prompt.md`; the last round for pieces that are no glyph): the bar is NOT met, parked

Item 1 done (`x-notes/small-text/r6-item1.md`): past the drawn edge is partly the scorer's alignment step (ql09, ql10,
qt02, qt07: near's shift moves 0.125 mm; in main's frame they read main's worst or one pixel more; picture
`notes/small-text-work/pics/r6/past-shift-ql09-ql10.png`) and partly real: a move between 2 pieces sewn straight across
the cloth (ql11 0.62, qp10 0.73). Fix: `x_best::on_cloth` refuses a way whose sewn move runs over cloth > 0.3 mm outside
the shapes it joins and more than main's (binary `bin/stitch-x6a`, wrapper `bin/stitch-n6a`). Tools: past6.py,
shift6.py, edge6.py (close views `pics/r6/edge-*.png`).

Item 2 done (`x-notes/small-text/r6-item2.md`): the visible-jump count counts a jump on top of a sewn piece as visible, but does
not tell it from one over cloth; near has more moves crossing a sewn face by > 1 mm than main on 13 of 45 pictures (ql11 3
against 2). Rule added (`x_best::Faces`, `on_faces`, `ON_FACE` 1 mm; binary `bin/stitch-x6b`, wrapper `bin/stitch-n6b`):
13 -> 6 pictures (ql14, ql15, dp3, dp4, qp14, qp15 keep +1; there main's way of the piece crosses too, in the same build).

Item 3 built (`x_sections`, `LEAD` 0.3 mm): with `near`, where the first section starts farther from the needle than the
outline point nearest it by > 0.3 mm, a lead-in from that point (or the needle, inside the piece) over the piece's own
grid (`Grid::under`, nothing sewn yet) to the first row; in both the held and the loose order. Binary `bin/stitch-x6`,
wrapper `bin/stitch-n6`. Ways (`x-notes/small-text/ways6.txt`, logos and patches, placement 0): of round 5's 41 pieces
refused for a cut move in (and > 0.05 lower), 19 now keep sections; of round 4's 174, 126 (round 5: 117). Main kept on
187: sections thicker 84, sewn move over cloth 58, a cut more 16, move over a sewn face 10, other 17. ql08's N now keeps
sections (2.15 against 2.92 alone): in this build both ways' move in are cut (the needle lies 1.1 mm from the N's outline).

Measured (`x-notes/small-text/r6-table.md`, main | near r5 | round 6 | C; labels st-main, st5-ebn, st6-r6):
logos thickest 2/9/4 2.59 | 3/7/5 2.57 | 2/8/5 2.57 (C 2.28); stitches 2/4/9 2372 | 5/6/4 2210 | 4/7/4 2299 (C 2210);
cuts 12 all; visible jumps 9 | 9 | 9; past behind C 1 | 3 | 2 (ql10, ql11). Patches: thickest 3.28 | 3.23 | 3.23; cuts
12 | 10 | 12; visible 7 | 6 | 7; past behind C 5 | 6 | 4. Text: thickest 2.04 | 1.85 | 1.89; visible 8 | 7 | 7; past behind
C 1 | 2 | 2 (qt06, qt07). Per picture against main (round 6): no thickest rise > 0.1 on logos or patches (largest +0.09
ql09), text qt09 +0.20 (a glyph, round 3's); cuts at most +1; visible jumps > +1 only qt05 (14 -> 16); longest jump
thread > +1 mm: logos 0, patches 0 (r5 2 each), text 4; ql08 2.77 -> 2.07 (C 2.04; its N in sections with the lead-in);
ql11 2.46 -> 2.55 (r5 1.83: its pieces refused by the cloth rule). Moves crossing a sewn face (moves6-all-r6.txt): totals
201 / 187 / 175, more than main on dp4 and qp15 (+1 each; r5 13 pictures). Past the edge in main's frame
(past6-r6.md): ql10 equal to main, ql11, qt07, qt06 one pixel (0.04 mm, turns at sections' row ends): the scorer's
alignment step and frame. Photos 10 of 10 byte for byte main; corpus 1,455 files equal round 3's; planning time x2.7
logos, x2.8 patches, x3.9 text (timing6.log, machine shared).
Pictures (all looked at): `notes/small-text-work/pics/r6/real-*.png` (31 strips main | r5 | r6 | C),
`sheet-all-1..3.png` (45, main | r6), `past-shift-ql09-ql10.png`, `edge-ql11-qp10.png`, `edge-ql11a.png`, `edge-qp10a.png`.
Every word whole. Round 6 brings back main's lines on ql11 (down to the rule), dp5, qp12 and qp08; qt05 keeps r5's extra
lines between its words.

Recommendation (round 6): park `all,near` (the brief's rule for this last round): the bar is missed on qt05's visible
jumps (+2), on 2 pictures with one more move over a sewn face (dp4, qp15), and on past the edge behind C (logos 2, text
2 against 1), the last mostly the scorer's 0.125 mm alignment step. Take round 3's `ends,best` (glyphs only) to its proof
alone.

## Round 5: `SC_X_SMALL=ends,best,all,near` (2026-12-20/21; brief `notes/round5-ends-all-prompt.md`) - IN PROGRESS

Built (commit "round 5 step 1"; binary `notes/small-text-work/bin/stitch-x5`, wrapper `bin/stitch-ebn`): for a rows piece
that is no glyph's, `x_best` sets `x_small::with_near` while generating `sections`; `x_sections::sewn` then (reusing the
round-2 code, no second one) splits the section holding the row nearest the next element AND the one nearest the needle
in halves whenever that row is not an end of its section, holds the order to start on a state within 0.3 mm
(`NEAR_TIE`) of the nearest start to the needle and end on one within 0.3 mm of the nearest end; where that order takes
more ways over sewn rows than round 2's order, round 2's is sewn (no travel on sewn rows to reach an end). The choice
(`x_best`, non-glyph with `near`): a way whose move in or out is cut (> 1 mm) where main's is sewn is refused; a way
whose move out is longer than main's by > 1 mm is refused; within 0.05 fills: fewest cuts, then shortest moves in+out,
then fewest stitches. Glyphs untouched. The best log now adds the start distance as a 5th field.

Measured so far: `x-notes/small-text/r5-table.md` (r5table.py: main | r4 | near | C, per picture with longest jump
thread), `ways5-ebn.txt` (ways kept; of round 4's 174 refused pieces 117 now keep sections: logos 77/106, patches
40/68), `q1sets-ebn.log`. Photos 10 of 10 byte for byte main.

The bar (near against main; r5-table.md): logos and patches pass on visible jumps (max +1), threads to cut (max 0) and
thickest (no rise > 0.1); text fails on qt05 (visible jumps 14 -> 18, as round 4) and qt09 (thickest +0.20, round 3's
glyph choice). Past the drawn edge behind C: logos 1 -> 3 (ql09, ql10, ql11 at 0.64-0.67 against C 0.53-0.56), patches
5 -> 6, text 1 -> 2: FAILS. Bare within band everywhere. Logos stitches behind C 9 -> 4: passes. So the bar is NOT met.
Pictures (all looked at), `notes/small-text-work/pics/r5/`: `real-NAME.png` (36 pictures, main | r4 | near | C,
realistic with jump threads), `order5-1.png`, `order5-2.png` (the 6 drawn letters), `sheet-all-1..3.png` (45, main | near).

What the pictures show: every word of the 45 whole, no letter or part missing. Jump threads: near removes r4's new long
threads on dp5 (r4's 2 threads from the bar to the border become 1, 31 mm against main's 9 mm), qp12 (r4's 42 mm line to
the border gone; one 30 mm line from the star to the border's top-left instead of main's straight one), dp2, ql12 and
ql15 (r4's extra lines gone); qp08 is back to main's lines. Still more than main: dl4 and ql13 (one more short line in
the word), dp4 (a line under Rovers), qt05 (the extra lines between the two words, as r4). Order panels: qp11's w, ql11's
W, qp15's w, qp12's W sew in blocks with no line across, as r4 (qp15's w now enters from the bottom left); dl3's n is now
entered along its top and has a line under its first stem (sewn before the stem's rows, hidden); ql08's N keeps main's
way (long travel across it), as r4.

ql08, dl6, ql14 (q1sets-ebn.log; thickest main | r4 | near, C): ql08 2.77 | 2.77 | 2.74, C 2.04: the spot is still the
N's rows (2.80), kept on main's way because its sections' move in is 1.3 mm (cut) where main's is 0.9 mm (sewn); sections
reads 2.15 against 2.92. dl6 3.21 | 2.90 | 3.12, C 1.88: the spot is its `a`, rows 1.50 + locks 1.05 + base 0.66, as
before (no change reaches the locks and base). ql14 2.24 | 2.31 | 2.31, C 1.99: 9 of its 10 refused pieces now keep
sections, but its spot is a drawing's rows piece on its base layer with a lock (1.11 + 0.84 + 0.53), unchanged.

Of round 4's 174 refused pieces, 117 now keep sections (logos 77 of 106, patches 40 of 68). Main is still kept on 137
pieces: 62 sections thicker by > 0.05, 58 a cut more (46 of them the move IN: a section can start only at a row's end,
while main starts at the outline point nearest the needle), 4 a move cut where main's is sewn, 3 move out > main + 1 mm,
10 tie-break.

Corpus: 1,455 lettering files byte for byte round 3's `ends,best` (`corpus_runb.py bin/stitch-ebn r5ebn`, 0 differ, 0
failed): glyph choices unchanged. Planning time (timing5.log, CPU s, machine shared): logos 1.4 -> 3.1 s summed (x2.2,
most 0.30 s), patches 2.3 -> 4.4 (x1.9, most 0.59), text 1.3 -> 4.4 (x3.5, most 0.67).

Not run: no sew-out; unseen sets never; `best,all,near` without `ends`; timing on an idle machine; the cause of each
past-the-edge rise (ql09, ql10, ql11, qp10, qt02, qt07) was not split.

Recommendation (round 5): `all,near` is NOT ready to join round 3's proof. It mends what round 4 broke on logos and
patches (visible jumps and threads to cut never more than main's + 1, the long new jump threads mostly gone, 117 of 174
refused pieces kept in sections, stitches behind C on 4 logos against main's 9), but the bar fails on past the drawn edge
(behind C on 3 logos against main's 1, 6 patches against 5, 2 texts against 1) and the spots it set out to lower stay
(ql08's N refused by its move in; dl6 and ql14 made by locks and base layer). Next experiment, not proof: (1) let a
sectioned piece start at the outline point nearest the needle with a lead-in under its first section's own rows still
to sew (46 refusals are the move in; ql08's N is one); (2) find why rows' ends move past the drawn edge in near (split
halves and the 0.3 mm tie take rows whose lengthened ends sew outward) and measure that per piece. When those pass, the
proof must settle: the choice rule (moves counted, 1 mm, 0.05 fills) as a requirement with cases; the mark of a rows
piece set by `auto::rows`, not by its settings; and a time limit (x2 to x3.5 now).

## Round 4: `SC_X_SMALL=best,all` (2026-12-20; brief `notes/round4-all-rows-prompt.md`)

Built (commit "round 4 step 2"): with `all` beside `best`, a piece sewn as rows that is NO glyph's (the narrow parts of
drawn lettering and of drawings in logos and patches) chooses too (`pipeline.rs`, the non-glyph branch; `x_best.rs`).
It already starts nearest the needle and ends nearest the next element on main, so its ways are main's and `sections`,
both with main's neighbours; `ends` adds no way for it, so `best,all` and `ends,best,all` differ only in glyphs, as
round 3's `best` and `ends,best` do. Its needle and next element count for its cuts only when they have its thread. A way
that needs more cuts than main's is never kept (for a non-glyph piece only: a glyph's choice stays round 3's, so `all`
changes no lettering file). The dump (`SC_X_DUMP_PLAN`) now writes each element's thread and whether it is a rows piece.
Binary `notes/small-text-work/bin/stitch-x4`; wrappers `bin/stitch-ba` (best,all), `bin/stitch-eba` (ends,best,all).

### Question 1: what makes each design logo's and patch's thickest spot (main; `q1sets.py`, `q1table.py`, `q1sets-main.md`)

The plan dump at placement 0, the engine's thickness measure replayed per element and role (4 grids, the one with most);
each element's top classed as a rows piece, fill, satin or run, of lettering (half its top points on the set's text mask)
or of a patch's border (its thread is the border's) or of the drawing. C from its DST the same way as far as a stitch file
allows: a run between jumps by its shape (satin / fill / run by the share of stitches that turn back), lettering or not,
its short end stitches (lock-like) and long cross stitches in a fill (travel). Board: logos behind C on thickest (by more
than the 0.30 band) are dl6, ql08, ql10, ql15; patches dp5, qp12, qp15 (and dp6 level).

The maker of the spot (the element kind with most top thread there; * = behind C):

| kind | rows piece of lettering | rows piece of a border | fill of lettering (wide letters, not rows) | fill of the drawing | satin of the drawing / border |
|---|---|---|---|---|---|
| 15 logos | 6: dl1, dl5, dl6*, ql08*, ql11, ql14 | 0 | 2: dl3, ql10* | 4: dl2, dl4, ql09 (rows letters 1.37 on it), ql15* | 3: dl7, ql12, ql13 |
| 15 patches | 3: dp6, dp7, qp11 (each on a fill or another rows piece) | 2: dp5*, qp09 | 0 | 3: dp2, qp12*, qp14 | 7 (border): dp1, dp3, dp4, qp08, qp10, qp13, qp15* |

- Logos: a rows piece of drawn lettering makes the spot on 6 of 15 (7 with ql09, where it lies on the ribbon's fill).
  Of the 4 behind C, 2 are rows pieces: ql08 (the piece alone, 2.80 at placement 0) and dl6 (the 12 mm `a`: its rows
  1.50 + the base layer under it 0.78 + two locks, the base's tie-off and the piece's tie-in, 0.53 each). ql10's is a
  wide fill of a 9 mm italic letter (not rows): 3.15 in itself, its route over its own rows; ql15's a fill of the icon
  with a running stitch on it. So a better way for rows pieces can close at most 2 of the 4 (dl6 only partly: its locks
  and base layer stay); ql10 and ql15 need the fill's own route (a wide fill sewn in sections, or its travel kept off
  its rows) and lines laid on fills.
- Patches: the border's satin makes the spot on 7 of 15 (with the ground fill under its edge); rows pieces of lettering
  on 3, none of them behind C; the 3 behind are dp5 (a rows piece of the border + underlay), qp12 (a fill of the drawing
  + base 1.0 + locks 0.53) and qp15 (border satin on the ground fill). So rows pieces can touch at most dp5 there.
- C at its own thickest spot: on lettering on 12 of 15 logos (its fill rows 1.0 to 3.1 fills; its travel across them
  0.5 to 1.1 on 5 of them; lock-like end stitches 0.4 to 1.0 on 6). C's spot lies on lettering where ours lies on the
  drawing on 3 logos (dl2, dl4, dl7) and 6 patches (dp2, dp5, qp08, qp09, qp14, qp15).

### Bare cloth on the typed texts (step 3; `bare_draw.py`, `bare_frame.py`; pictures `notes/small-text-work/pics/r4/bare-*.png`)

Round 3's `ends,best` against main on the 7 design typed texts (scorer's bare %): qt09 0.00 -> 0.00, qt10 14.60 -> 15.03,
qt11 1.15 -> 1.30, qt12 0.00 -> 0.01, qt13 0.26 -> 0.26, qt14 0.77 -> 0.78, qt15 14.31 -> 14.22. The scorer's shift is the
same on all but qt14 (y 12.375 -> 12.25). `bare_frame.py` redraws both from the plan dumps as the scorer does (0.4 mm
stitches, 8 cells a mm, positions rounded to the file's 0.1 mm, the same shift) and gets the scorer's numbers exactly
(qt10 14.60 / 15.03, qt11 1.15 / 1.30). With `ends,best` the text's frame moves by 0.037 mm (qt10; the file is centred on
the stitches' box, and a lock or travel stitch at the edge moved), but laid back in main's frame it still reads 15.02:
the frame is not the cause. (A frame offset of 0.014 mm alone moved it by 0.1 point: the measure is that sensitive.)
What it is (`bare-frame-qt10z.png`, `bare-frame-qt11z.png`, 200 px a mm; red = bare with ends,best and covered on main,
grey = bare in both): no sliver between sections and none at a turn inside a letter. The cells lie on the letters' outer
edges, along the outermost row (a strip of 1 or 2 cells under the bottom row or over the top row, qt11) and beside the
ends of rows on slanted edges (qt10), next to drawn area that neither build sews. Main covers them only by its route:
its travel runs along the outline at those edges, and the scorer draws a stitch 0.4 mm wide with flat ends, so a cell
0.2 mm past a row's end or beside the outermost row is covered only by a stitch running along the edge. `sections` sews
no travel along the outline (its joins go straight inside or back along a row), so those cells go bare. Newly bare /
newly covered: qt10 1.56 / 0.73 mm2, qt11 0.52 / 0.19 mm2. No step of the section way leaves a gap inside a letter, so no
change was tried: covering the strip would mean sewing along the outline, which is the travel the experiment takes away.
C covers qt11 whole (0.0 %), so its outermost rows lie nearer the edge than ours; that is a question for the rows' grid,
not for sections.

### Question 2: why `sections` cost threads to cut on logos (`q2sets.py`, `q2sets-sections.log`)

Cuts of the 15 logos at placement 0 (lock to lock gaps in the dump, equal to the board's counts): main 179, `sections`
207 (+28). Of `sections`' cuts: 133 are main's too and 31 are thread changes; 31 are moves between 2 rows pieces of the
same word that main SEWS (gap 0.3 to 1.3 mm, inside the 1 mm rule's reach or under later rows) and that `sections` leaves
1.0 to 12.4 mm apart (median about 3 mm); 6 are inside one piece, between its sections (dl2 3, dl7 1, ql10 2); 9 of
main's cuts go. Why: on main a non-glyph rows piece's route ends at any point of its outline nearest the next letter
(travel along the ring is free); in sections a piece can end only where a section's last row ends, at a corner of a
row, and the order search that ends near a point stops at 8 sections, so the end lies a section's width or more from the
next letter and the move is cut. The rule "no way needing a cut main's way does not" is what `all` adds for these pieces.

### Step 4: measured (`run_sets4.sh`, `r4table.py`, `x-notes/small-text/r4-table.md`; labels st-main, st-eb, st4-ba, st4-eba)

The design sets, ahead / level / behind C and the median (full table in `r4-table.md`; `best,all` and `ends,best,all` are
byte for byte the same on logos and patches, as they should be):

| logos | main | ends,best (r3) | best,all = ends,best,all | C |
|---|---|---|---|---|
| thickest | 2/9/4, 2.59 | 2/9/4, 2.59 | 2/8/**5**, 2.55 | 2.28 |
| stitches | 2/4/9, 2372 | same | 4/7/4, 2200 | 2210 |
| needle holes | 2/8/5, 17 | same | 4/8/3, 16 | 16 |
| threads to cut | 14/0/1, 12 | same | 14/0/1, 12 | 18 |
| visible jumps | 14/0/1, 9 | same | 14/0/1, 10 | 15 |
| bare / right thread / past edge | 6/8/1 0.2; 4/11/0; 3/11/1 | same | 6/8/1 0.3; 4/11/0; 3/12/0 | |

| patches | main | ends,best,all | C |
|---|---|---|---|
| thickest | 7/5/3, 3.28 | 7/5/3, 3.23 | 3.67 |
| stitches | 9/6/0, 6005 | 11/4/0, 5877 | 6641 |
| needle holes | 6/6/3, 15 | 7/6/2, 15 | 18 |
| threads to cut | 13/1/1, 12 | 13/1/1, 10 | 18 |
| visible jumps | 13/1/1, 7 | 12/2/1, 8 | 12 |
| past the drawn edge | 2/8/5 | 2/7/**6** | |
| bare, right thread, small text | as main within the band | | |

| text (8 drawn + 7 typed) | main | ends,best (r3) | best,all | ends,best,all | C |
|---|---|---|---|---|---|
| thickest | 4/11/0, 2.04 | 8/6/1, 1.97 | 11/3/1, 1.88 | 12/2/1, 1.88 | 2.24 |
| stitches | 2/9/4, 1599 | 3/8/4, 1535 | 6/7/2, 1447 | 5/8/2, 1452 | 1524 |
| threads to cut | 13/0/2, 10 | 14/0/1, 9 | 14/0/1, 8 | 14/0/1, 8 | 15 |
| visible jumps | 12/2/1, 8 | 14/1/0, 7 | 14/0/1, 8 | 14/0/1, 8 | 15 |
| past the drawn edge | 4/10/1 | 4/10/1 | 3/9/3 | 3/9/3 | |

Per picture against main (ends,best,all):

| | logos | patches | text | 10 photos |
|---|---|---|---|---|
| files byte for byte main (4 placements) | 0 of 15 | 0 of 15 | 0 of 15 | **10 of 10** |
| thickest rise > 0.1 / > 0.3 | 0 / 0 (largest +0.07, ql14) | 0 / 0 (+0.02) | 1 / 0 (qt09 +0.20, round 3's) | 0 |
| thickest fall > 0.1 / > 0.3 | 3 / 1 (dl1 -0.27, dl6 -0.32, ql12 -0.18) | 1 / 0 (qp11 -0.19) | 12 / 8 | 0 |
| threads to cut above main by > 1 | 0 (max +1) | 0 (max 0) | 0 (max +1) | 0 |
| visible jumps above main by > 1 | **2** (ql12 9->12, ql15 10->13) | **2** (dp4 2->4, qp08 6->9) | **1** (qt05 14->18) | 0 |
| bare up / down by > 0.5 | 0 / 0 (max +0.32, ql08) | 0 / 0 (max +0.42, qp09) | 0 / 0 (max +0.43, qt10) | 0 |
| stitches, median change | -99 | -138 | -118 | 0 |

The drawn texts qt01-08 gain most: thickest 1.97/2.21/2.02/2.02/2.42/2.44/1.95/2.15 -> 1.88/1.89/1.97/1.48/1.91/1.74/1.85/1.96.

**THE BAR is NOT met.** Logos are behind C on thickest on 5 pictures, main on 4 (ql14 2.24 -> 2.31 crosses the 0.30 band by
a rise of 0.07, within the placement noise; none of main's 4 behind becomes level: dl6 3.21 -> 2.90, ql08, ql10, ql15 as
main); patches 3 as main (not fewer). Visible jumps rise by 2 to 4 on 2 logos, 2 patches and 1 drawn text (the moves
are counted as cuts by both ways at 1 mm, so the no-new-cut rule lets `sections` end farther from the next piece: main's
1.0-1.4 mm moves become 2-5 mm, e.g. qp08 [1.0, 1.8, 1.1, 1.4] -> [1.0, 1.7, 3.7, 2.7, 2.1, 4.8, 2.0]). Past the drawn
edge falls behind C on one more patch and 2 more texts. Kept: no thickest rise over 0.1 on logos and patches, threads to
cut at most +1, bare cloth within its band everywhere, photos byte for byte main.

Why so little on logos (`ways4.py`, `ways4-eba.txt`; the last choice of each piece, placement 0): of 577 rows pieces
(logos 319, patches 258), `sections` is kept on 336 (logos 178, patches 158) and main on 241 (141, 2 of them unread, and
100). Main is kept
because `sections` reads more than 0.05 lower but needs one cut more on 106 logo and 68 patch pieces; because `sections`
reads thicker on 20 and 19; on a tie-break on 13 and 13. The pieces that make the spots lose it that way: ql08's N
(path@2:fill#6, main 2.92 / 1 cut against sections 2.15 / 2 cuts) and ql11's W (path@2:fill#6, kept at placement 0 where
its end lies 0.4 mm from the next letter, refused at placements 1-3 where it lies 1.3 mm away; main's way reads 2.76-2.89
alone, sections 1.80-1.85). `ends,best,all` changes the cause split at placement 0 (`q1sets-eba.md`) on dl1, dp5, dp7,
ql09, ql11 (2.39 -> 1.69), qp11; dl6's locks and base layer stay.

Font corpus: `ends,best,all` writes the same 1,455 lettering files as round 3's `ends,best` (`corpus_runb.py`, hashes:
0 differ, 0 failed): `all` changes no lettering.

Planning time (`timing4.py`, `timing4.log`; CPU seconds of each child, placement 0, main and `ends,best,all` in turn):
logos 1.0 -> 1.7 s summed (x1.8, median 0.07 -> 0.12 s a picture, most 0.17 s), patches 1.5 -> 2.5 s (x1.6, most 0.31 s),
text 0.8 -> 2.6 s (x3.1, most 0.40 s, typed qt12).

### Step 5: pictures (all in `/home/claude/work/notes/small-text-work/pics/r4/`, every one looked at)

- `sheet-NAME.png` for all 30 design logos and patches (every one changes): main | ends,best,all | C, realistic and
  thickness at 8 px a mm. Every word reads as on main on all 30, no letter or part missing. Less yellow on dp5 (the
  border's left side), dl1 and ql11 (small text), dp1 (lettering), dl2 (OBRIN on the disc); about the same elsewhere. New
  long jump threads across the picture: dp5 (2, from the bar to the border, 27 and 30 mm), dp2 (along the left border),
  qp11, qp12, qp14 (one each, into a border); more lines across letters on dl4 (Vesk), dl6 (zemba) and ql11 (VINVESUX).
- `order4-1.png`, `order4-2.png`: 6 drawn letters with the stitch order (blue first, red last; jumps orange; locks black),
  main | ends,best,all | C: qp11's w, ql11's w, qp15's w, qp12's W, dl3's n, ql08's N. Main crosses each letter with long
  travel lines over its sewn rows; with ends,best,all each is sewn in blocks back and forth with no line across, as C's.
  dl3's n is entered and left by a jump with locks, as on main.
- `bare-qt10-typed.png`, `bare-qt11-typed.png` (the scorer's own cells), `bare-qt10-zoom.png`, `bare-frame-qt10.png`,
  `bare-frame-qt10z.png`, `bare-frame-qt11z.png` (from the dumps, main's frame): see "Bare cloth" above.

### Not run (round 4)

No sew-out. The unseen sets (never). `best,all` on the photos (its code path is the same as `ends,best,all` there). The
cause split for C is from its stitch file only (no element or role in it). No change was tried for the bare cells (they
are not slivers between sections) and none for the visible jumps or the refused pieces (not in the brief's build).

### Recommendation (round 4)

`all` stays OUT of round 3's proof. The bar is missed on logos and patches (thickest behind C on 5 and 3 pictures against
main's 4 and 3; visible jumps up by 2 to 4 on 4 of them; past the edge one more behind on patches), and what it gains
there is small (3 logos and 1 patch fall by more than 0.1). The cause is not the section way inside a letter, which the
pictures show is right, but its end: a piece in sections can end only at a section's last row, so it lands 1-5 mm from the
next piece where main's ends 0.3-1.3 mm away, and the no-new-cut rule then refuses it on 174 of 577 pieces, the pieces of
the spots among them. What would have to change: let a sectioned piece end where main's does, at the point of its
outline nearest the next piece (travel from the last section along the ring or under its own rows), and count the
move's length (not only a cut at 1 mm) in the choice; then measure again. Even then, 4 of the 7 behind pictures have
their spot outside rows pieces (ql10 a wide letter fill, ql15 a fill with a line on it, qp12 a fill with base layer and
locks, qp15 the border satin) and dl6's is a rows piece with the base layer and two locks on it: those need the fill's own
route and the locks kept off the spot, not `all`. The drawn texts (qt01-08) gain a lot with `all` and could be a step of their own once the
end is fixed.

## Round 3: `SC_X_SMALL=best` (2026-12-20; brief `notes/round3-best-prompt.md`)

Built (`crates/stitchcraft-engine/src/pipeline/x_best.rs`, hooked in `pipeline.rs::from_sewing` where a glyph's piece is
generated; `x_small::with_sections` forces `sections` on or off for one generation). For each glyph piece sewn as rows:
generate main's way and `sections`, and with `ends` also `ends` and `ends,sections`; read each alone with the measure of
`REQ-FONT-062` (`auto::glyphs::kept::on_grids`: 25 shared grids from the frame's (0, 0), the glyph's pen point; the most
thread on a spot of any). Never keep a way more than 0.05 fills over main's; among the ways within 0.05 of the lowest:
fewest cuts (gaps over 1 mm, `moves::SEWN_ANYWHERE`, inside the piece, from the needle, to the next element), then the
end nearest the next element (0.1 mm steps), then fewest stitches. `SC_X_BEST_LOG=FILE` appends one line per choice
(element, way kept, each way's reading/cuts/end/stitches). Wrappers: `bin/stitch-best`, `bin/stitch-eb` (ends,best);
round 2's build kept as `bin/stitch-x-r2`.

### Step 1: the 30 texts (`q1.py`, `q2.py`, `q3.py`, `q3b.py`; logs `x-notes/small-text/q*-{best,eb}.log`, `q2-best.log`)

| 30 texts | main | es | best | ends,best | C |
|---|---:|---:|---:|---:|---:|
| moves between letters sewn / cut | 15 / 85 | 89 / 11 | 39 / 61 | 70 / 30 | 84 / 34 |
| median gap of a sewn move, mm | 2.62 | 1.16 | 2.22 | 1.48 | 1.11 |
| cuts inside a letter | 0 | 0 | 0 | 0 | 67 |
| runs per text median (mean) | 4 (3.83) | 1 (1.37) | 3 (3.03) | 2 (2.0) | 4 (4.37) |
| lock stitches per text (4 mm / 5 mm) | 28 (21 / 28) | 7 (7 / 7) | 21 (14 / 28) | 14 (14 / 14) | 27 (18 / 45) |
| thickest, median | 2.07 | 1.65 | 1.72 | 1.62 | |
| texts with lock thread at the thickest window | 28 | 2 | 18 | 11 | |
| thickest spot with tie-in and tie-off of one piece | 19 | 0 | 6 | 1 | |
| needle points on rows | 251 | 247 | 248 | 246 | 219 |
| row stitches under 0.5 mm | 16.7 | 16.5 | 16.9 | 16.6 | 2.5 |
| stitches crossing the rows > 0.6 mm, median (mean) | 16.5 | 7.5 (8.4) | 8.0 (9.0) | 8.5 (8.4) | 10.0 (9.5) |

So on plain faces `ends,best` keeps the thickness of es (1.62 against 1.65) but gives back part of its joins: 30 of 100
moves are cut (es 11), 2 runs a text (es 1), 14 locks (es 7). Cause: the choice is by thickness first, and on many
pieces `sections` from main's start (no needle, no next) reads more than 0.05 fills lower than `ends,sections`, so the
piece starts and ends where main's would and the move to the next letter is cut. The tie-breaks only act within 0.05.

### Step 2: the corpus (`corpus_runb.py BIN LABEL --ways`, `corpus_h.py`, `rise.py`, `ways.py`, `pieces.py`; files `x-notes/small-text/{corpus-h,rise,ways}-{best,eb}.md`, `pieces-eb.log`)

Same-face texts (1,273), medians:

| height | thickest main / es / best / ends,best (C) | stitches main / es / best / eb (C) | jumps es / best / eb | runs es / best / eb | lock-like main / es / best / eb (C) |
|---|---|---|---|---|---|
| 4 | 1.96 / 1.61 / 1.65 / 1.58 (1.75) | 277 / 239 / 250 / 242 (224) | 0 / 3 / 2 | 1 / 3 / 2 | 36 / 10 / 27 / 18 (27) |
| 5 | 1.95 / 1.61 / 1.64 / 1.60 (1.87) | 346 / 305 / 319 / 308 (300) | 0 / 4 / 2 | 1 / 4 / 2 | 38 / 10 / 36 / 20 (36) |
| 6 | 1.99 / 1.67 / 1.65 / 1.62 (1.94) | 413 / 374 / 388 / 380 (371) | 2 / 4 / 3 | 2 / 4 / 3 | 38 / 18 / 36 / 27 (45) |
| 7 | 1.98 / 1.66 / 1.68 / 1.64 (2.00) | 483 / 439 / 451 / 445 (450) | 2 / 4 / 3 | 2 / 4 / 3 | 39 / 19 / 37 / 31 (47) |
| 8 | 2.00 / 1.67 / 1.65 / 1.61 (2.02) | 551 / 510 / 518 / 515 (530) | 3 / 4 / 4 | 3 / 4 / 4 | 39 / 27 / 37 / 36 (54) |
| all | 1.98 / 1.64 / 1.65 / 1.61 (1.93) | 382 / 338 / 352 / 345 (340) | 2 / 4 / 3 (main 4, C 5) | 2 / 4 / 3 (main 4, C 5) | 38 / 18 / 36 / 27 (45) |

Thickest against main, all 1,455 texts (`rise.py`):

| all 1,455 | changed | rise / fall > 0.05 | rise / fall > 0.3 | largest rise | over 2.5 (main 16) | newly over 2.5 | over 3.25 |
|---|---:|---:|---:|---:|---:|---:|---:|
| es (round 2) | 1455 | 226 / 1134 | 95 / 706 | +1.42 | 41 | 37 | 2 |
| best | 1387 | 48 / 1159 | 2 / 725 | +0.45 | 3 | 1 (Henny Penny 4 mm sass 2.37 -> 2.53) | 0 |
| ends,best | 1392 | 44 / 1236 | 2 / 806 | +0.40 | 1 | 0 | 0 |

`pieces.py` (ends,best, all 1,455): no text loses a piece; runs not tied at both ends 0 (main 0); runs 5,849 -> 4,145 (es 3,057).

**THE BAR for `ends,best` is met**: 2 texts rise by more than 0.3 (at most 3), none newly over 2.5, none over 3.25, no
piece lost, no run untied. Of es's gain (medians, same-face): thickest kept whole and more (1.98 -> 1.61, es 1.64: 109 %),
stitches 37 of 44 (84 %), jumps and runs 1 of 2 (50 %), lock-like stitches 11 of 20 (55 %).

Ways kept, pieces (`ways.py`; the last choice of each element, the one sewn; groups: script/display as `q1.py` names
them, italic by file name, else the corpus's kind):

| ends,best | main | sections | ends | ends,sections | pieces |
|---|---:|---:|---:|---:|---:|
| italic | 108 (7 %) | 638 (43 %) | 36 (2 %) | 713 (48 %) | 1495 |
| mono | 9 (7 %) | 52 (40 %) | 0 | 69 (53 %) | 130 |
| sans | 53 (3 %) | 701 (45 %) | 33 (2 %) | 773 (50 %) | 1560 |
| script/display | 222 (9 %) | 1304 (55 %) | 107 (5 %) | 728 (31 %) | 2361 |
| serif | 22 (3 %) | 413 (53 %) | 13 (2 %) | 332 (43 %) | 780 |
| all | 414 (7 %) | 3108 (49 %) | 189 (3 %) | 2615 (41 %) | 6326 |

`best` alone: main 758 (12 %), sections 5,568 (88 %); script/display 16 % main, italic 14 %, serif 6 %.

So half the pieces keep `sections` sewn from main's start (no needle, no next): it reads lower than `ends,sections` by more
than 0.05 there, and the move to the next letter is then cut. That is where es's joins and locks are given back.

The 3 worst risers of ends,best, the thickest window's thread (`roles2.py`, `cause_split.py`; main -> eb):
- 867 Amita Bold 6 mm camp 2.07 -> 2.47: the m (glyph-2, kept ends,sections, read alone 2.235 against main's 2.233);
  its own top 2.02 (row 1.03, turn 0.57, travel 0.53) plus a lock 0.30 that main had elsewhere.
- 1246 Lobster Two 5 mm Sages 1.84 -> 2.14: the joined `ages` (kept `ends`, read alone 1.886 < main 1.959) at the S's
  side: own top 0.95-1.40, the S 0.16-0.57, a lock 0.51.
- 497 Nunito Sans Italic 6 mm Sages 1.84 -> 2.12: the g (kept ends,sections, 1.967 < 1.996): own top 1.80-2.01, a lock 0.32.
In all 3 the piece read alone is no thicker; what lifts the text is a lock (tie-in or tie-off at a cut) that now lands on
the piece's thickest spot, and once a neighbour. The piece's reading leaves out the locks assembly adds.

### Step 3: the design sets and 10 design photos (`run_sets3.sh`; `typed.py`, `x-notes/small-text/typed-eb.md`)

`best` only chooses for a glyph's pieces (the hook is where a glyph's piece is generated), so it changes only what
`stitch lettering` sews. Checked file by file against `design-st-main/sewn`: the 15 logos, the 15 patches, the 8 drawn
text pictures (qt01-08) and the 10 design photos (dog-on-turf-6, dog-running-6, pear, k08, k21, cat-4, k06, k09,
temple-8, k03 cutouts) sew byte for byte as main with `ends,best`; so logos' threads to cut are main's (12 median), and
every other measure of those sets is main's. The 7 typed texts (qt09-15) change, with `best` and with `ends,best`.

The first run's scoring failed (the scorer's reader, `targets/x-fixes-rel/release/stitch`, was gone); the lead rebuilt it
from the same commit (5290724e) and the sets were run again with it (`run_sets3.sh`, no fault). Boards:
`x-notes/small-text/scoreboard-st-{eb,best}.md`. Logos (stitches 2372, threads to cut 12, thickest 2.59), patches
(6005 / 12 / 3.28) and photos: as main, file for file. Threads to cut on logos are not above main's: equal.

Typed texts, from the scorer's rows (stitches / threads to cut / thickest / jumps left visible / right thread %):

| picture | main | es | best | ends,best | C |
|---|---|---|---|---|---|
| qt09 | 629 / 6 / 2.30 / 6 / 100.0 | 539 / 1 / 1.95 / 1 / 99.5 | 575 / 3 / 2.49 / 3 / 99.9 | 572 / 3 / 2.50 / 3 / 100.0 | 522 / 7 / 2.06 / 6 / 99.9 |
| qt10 | 1599 / 8 / 2.19 / 8 / 85.4 | 1422 / 1 / 1.63 / 1 / 84.4 | 1447 / 7 / 1.96 / 7 / 85.4 | 1452 / 4 / 1.63 / 4 / 85.0 | 1524 / 13 / 2.13 / 13 / 83.6 |
| qt11 | 1428 / 10 / 1.93 / 10 / 98.8 | 1355 / 11 / 1.56 / 11 / 98.6 | 1363 / 12 / 1.61 / 11 / 98.6 | 1361 / 11 / 1.56 / 11 / 98.7 | 1415 / 13 / 2.04 / 13 / 100.0 |
| qt12 | 1628 / 11 / 2.04 / 11 / 100.0 | 1545 / 7 / 1.89 / 7 / 100.0 | 1551 / 10 / 1.79 / 10 / 100.0 | 1542 / 9 / 1.89 / 9 / 100.0 | 1635 / 17 / 2.24 / 17 / 99.5 |
| qt13 | 1404 / 8 / 2.03 / 8 / 99.7 | 1330 / 3 / 1.96 / 3 / 99.8 | 1342 / 7 / 1.89 / 7 / 99.7 | 1343 / 7 / 1.89 / 7 / 99.7 | 1372 / 18 / 2.08 / 18 / 98.8 |
| qt14 | 1948 / 10 / 2.00 / 10 / 99.2 | 1800 / 6 / 1.64 / 6 / 99.2 | 1843 / 11 / 1.86 / 11 / 99.2 | 1830 / 9 / 1.69 / 8 / 99.2 | 2208 / 15 / 2.45 / 15 / 99.7 |
| qt15 | 1053 / 8 / 2.09 / 8 / 85.7 | 917 / 1 / 1.64 / 1 / 84.7 | 952 / 4 / 1.60 / 4 / 85.7 | 945 / 4 / 1.62 / 4 / 85.8 | 880 / 5 / 2.20 / 5 / 81.2 |

Text board medians (ahead / level / behind C), main -> ends,best: stitches 1599 (2/9/4) -> 1535 (3/8/4); threads to cut
10 (13/0/2) -> 9 (14/0/1); jumps left visible 8 -> 7 (14/1/0); thickest 2.04 (4/11/0) -> 1.97 (8/6/1); right thread,
bare, past the edge, longest stitch as main. (es's text board, 1.66 thickest, also changed the 8 drawn pictures, whose
rows pieces `sections` sewed; best changes only typed text.) ends,best: thickest falls on 6 of 7 typed texts, RISES on
qt09 by 0.20 (2.30 -> 2.50; es 1.95), the one behind C; threads to cut 1 more than main on qt11 (as es).
(`typed.py`, my own reading of the same files with `bin/stitch-main inspect`, gave the same stitches and thickest.)

### Step 4: the cost (`timing.py`; `x-notes/small-text/timing-{corpus,line}.log`)

CPU seconds of `stitch lettering` (user + system of the child, one run at a time, builds interleaved text by text; the
machine was loaded by another helper's build, which CPU time feels less than wall time):

| | main | es | ends,best |
|---|---:|---:|---:|
| corpus, 1,455 texts, CPU s summed (median per text) | 31.9 (0.021) | | 110.5 (0.068), 3.5 x |
| 400 letters, Carlito 4 mm, 14 lines of a pangram | 0.24 | 1.32 | 2.41, 10 x |
| 400 letters, MonteCarlo 4 mm, same lines | 1.80 | 64.96 | 45.75, 25 x |

(A first try with one 400-letter line did not fit the hoop: SC-E0701, nothing written; those numbers were thrown away.)
Why: on main a glyph is digitized and planned once wherever it stands (`REQ-FONT-047`), so a repeated letter costs
little; with `ends` each letter's piece depends on its neighbours and is planned at every place, 4 ways, each read on
25 grids, and `sections` searches orders (up to 8 sections) for pieces that must end near a point. Script faces with
many sections pay most.

### Step 5: pictures (in `/home/claude/work/notes/small-text-work/pics/`, every one looked at)

- `order-b-1.png`, `order-b-2.png` (`ORDER_VARS='main=;es=ends+sections;best=best;ends,best=ends+best' order.py`): the six
  letters (Caladea 4 mm a, Liberation Sans 4 mm s, Playfair 5 mm a, Carlito 5 mm a, Inter 4 mm m, Merriweather 4 mm e),
  main | es | best | ends,best | C. `best` keeps `sections` from main's start on 5 of 6 (Inter's m keeps main's route): each
  is sewn in blocks back and forth as with es, but starts and ends where main's would, so the moves out are long (orange).
  `ends,best`: Caladea a, Playfair a, Carlito a, Inter m and Merriweather e sew as es does (start near the letter before,
  end near the next); Liberation Sans s keeps `sections` sewn with main's neighbours (none: it reads 0.05 lower), whose
  travel runs up through the s (grey) and ends next to its start with a lock, then a cut.
- `order-b-3.png`, `order-b-4.png`: 6 letters of round 2's worst risers (MonteCarlo 6 and 4 mm `ages`, Shojumaru 4 mm S,
  Kaushan 4 mm m, Lobster Two 4 mm camp, Sancreek 4 mm a). es's long travel lines across the joined letters are gone:
  best and ends,best keep main's route on MonteCarlo 4 mm, Kaushan m and Lobster Two; on MonteCarlo 6 mm best keeps main's
  and ends,best `ends`; both keep `sections` on the S of Shojumaru (less travel across it than es). Sancreek's a: best
  `sections`, ends,best `ends`, with 2 lines across its middle (`corpus/{best,eb}-ways/NNNN.log`).
- `thick-eb.png` (realistic and thickness, 8 px/mm, main | ends,best | C): the 4 texts. As es; Playfair Italic camp has 2
  small yellow spots (main 3, es 4) and keeps main's long line from c to p.
- `thick-eb-worst.png`: round 2's 3 worst (MonteCarlo 6 and 4 mm Sages, Shojumaru 4 mm SAGES): no yellow left (es had it
  on all 3); main's long line across Sages is gone; words read.
- `thick-eb-risers.png`: round 3's 3 worst (Amita 6 mm camp, Lobster Two 5 mm Sages, Nunito Sans Italic 6 mm Sages): one
  small yellow spot each (the m, the S, the g), where the lock lands; letters read.
- `sheet-main-eb-01..07.png` (`SHEET_H=4,5 sheets.py main eb 9`; looked at in halves, `pics/view/eb-*.png`): all 559
  changed texts at 4 and 5 mm. Every word reads as on main, no letter or stem missing; jump lines between letters fewer
  than main's on most words, more than es's: a script or display word (Shojumaru, Sacramento, Reenie Beanie, Lobster Two,
  Jacquard) keeps one or two lines across.

qt09 (Pagella 4.5 mm lumthimo, `try/qt09.log` in the notes): its thickest spot is at the second m, which keeps main's
way (main 1.823 alone, the lowest; `ends,sections` 1.892); the window holds row 1.24, turn 0.46, travel 0.48 and a lock
0.15 fills: the m's neighbours now end and start beside it.

### Recommendation (round 3)

`ends,best` goes to a proof, as one step with `rows` or right after it: the bar is met (2 texts rise by more than 0.3,
none newly over 2.5, none over 3.25, no piece lost, no run untied), thickest falls as far as es's (1.98 -> 1.61), stitches
keep 84 % of es's gain, and logos, patches and photos do not change. The proof must settle:
1. `REQ-FONT-047` restated: a glyph's piece sewn as rows may start near the letter before and end near the letter after,
   and is sewn whichever of main's way, `sections`, `ends,sections` (and `ends`) reads least thick alone by
   `REQ-FONT-062`'s measure, never more than 0.05 fills above main's way; every other piece of a glyph sews the same
   wherever it stands. The reading should count the lock a cut at either end adds: the 3 worst risers and qt09 rise by a
   lock that lands on the piece's thickest spot, which the piece read alone does not see.
2. How a rows piece is marked: today by its 3 settings (`x_small::rows_piece`); the proof needs a mark that
   `auto::rows` sets on the element, so a hand-drawn fill with the same settings is not caught.
3. The planning time: 3.5 x main's CPU on the corpus (110.5 against 31.9 s), 10 x on 400 plain letters (2.41 against
   0.24 s), 25 x on 400 script letters (45.8 against 1.8 s), because a repeated letter is no longer planned once. Set a
   limit and meet it: drop `ends` alone (kept on 3 % of pieces), reuse a letter's plan where its neighbours' sides are
   the same, and read the 25 grids only for the ways within reach of the lowest.
It gives back half of es's joins (sewn moves 70 of 100 against 89, runs 2 against 1, locks 14 against 7 on the 30
texts), because `sections` from main's start often reads lowest; that is a choice for the proof, not a fault: the bar
says thickness first.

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

## `sections` measured (round 2, part B, 2026-12-20; the build of the commit that carries this text)

Switch words: `sections`; `cut` (with `sections`: where no way avoids more than 4 rows already sewn, the run ends and
the next section is a run of its own, as C cuts; without it the way over the fewest sewn rows is taken). Wrappers in the
notes: `bin/stitch-sections`, `-es` (ends,sections), `-esc` (ends,sections,cut), `-esr` (ends,sections,rows).

How it got here (each corpus run kept under `corpus/r1`, `v3`, `v4`, `v5` in the notes):
1. Straight and ring ways only: es rose 125 texts by > 0.3 (69 newly over 2.5), script and italic faces.
2. + the way under the rows still to sew (`Grid::under`) and C's cut: 16 rise, 10 newly over 2.5. BUT that build had a
   bug: toward an end point the nearest-next order could leave the last section unsewn (a stem of Carlito's `m` was
   missing in the sheets), so its low numbers were partly thread missing. Not a result.
3. A filter of C's (segments under 0.3 mm not sewn) left whole strokes of narrow letters unsewn: taken out.
4. Bug fixed (sections that can end near the end point kept for last; every section sewn), and no cut: the cut, sewn
   by assembly as a straight move when short, closed Montserrat's `c` into an `o` (looked at). 128 rise.
5. Final: the nearest-next order takes first the sections whose way in is hidden (fewest sewn rows crossed, then
   nearest). `cut` became a switch word to measure C's cut beside it.

No switch: 0 of 1,455 corpus files differ from `bin/stitch-main` (`corpus/x1b`, final build).

30 texts (`q1.py`, `q2.py`, `q3.py`, `q3b.py`; logs `x-notes/small-text/q*-{sections,es,esc,esr}.log`):

| 30 texts | main | ends | sections | es | es + cut | esr | C |
|---|---:|---:|---:|---:|---:|---:|---:|
| moves between letters sewn / cut | 15 / 85 | 98 / 2 | 43 / 57 | 89 / 11 | 89 / 11 | 89 / 11 | 84 / 34 |
| median gap of a sewn move, mm | 2.62 | 0.53 | 2.32 | 1.16 | 1.15 | 1.19 | 1.11 |
| cuts inside a letter | 0 | 0 | 0 | 0 | 7 | 0 | 67 |
| runs per text median (mean) | 4 (3.83) | 1 (1.07) | 3 (2.9) | 1 (1.37) | 1 (1.6) | 1 (1.37) | 4 (4.37) |
| lock stitches per text (4 mm / 5 mm) | 28 (21 / 28) | 7 | 21 (14 / 28) | 7 (7 / 7) | 7 | 7 | 27 (18 / 45) |
| thickest, median | 2.07 | 1.99 | 1.67 | 1.65 | 1.64 | 1.66 | |
| texts with lock thread at the thickest window | 28 | 10 | 8 | 2 | 7 | 2 | |
| thickest spot with tie-in and tie-off of one piece | 19 | 0 | 0 | 0 | 0 | 0 | |
| needle points on rows | 251 | 254 | 249 | 247 | 246 | 231 | 219 |
| row stitches under 0.5 mm | 16.7 | 17.8 | 16.6 | 16.5 | 16.2 | 2.0 | 2.5 |
| stitches crossing the rows > 0.6 mm, median (mean) | 16.5 | 21.0 | 7.0 (7.8) | 7.5 (8.4) | 6.0 (7.0) | 7.5 (8.4) | 10.0 (9.5) |

Corpus, same-face medians main / switch / C (`corpus-h-{sections,es,esc,esr}.md`; n 256, 250, 253, 257, 257, 1273):

| height | thickest main: sections / es / es+cut / esr (C) | stitches main: sections / es / es+cut / esr (C) | jumps / runs es | lock-like es (C) | over 3.25 es |
|---|---|---|---|---|---|
| 4 | 1.96: 1.65 / 1.61 / 1.59 / 1.59 (1.75) | 277: 248 / 239 / 241 / 224 (224) | 4->0 / 4->1 | 36->10 (27) | 0 |
| 5 | 1.95: 1.60 / 1.61 / 1.59 / 1.59 (1.87) | 346: 319 / 305 / 305 / 283 (300) | 4->0 / 4->1 | 38->10 (36) | 0 |
| 6 | 1.99: 1.62 / 1.67 / 1.61 / 1.65 (1.94) | 413: 387 / 374 / 375 / 346 (371) | 4->2 / 4->2 | 38->18 (45) | 1 |
| 7 | 1.98: 1.60 / 1.66 / 1.65 / 1.68 (2.00) | 483: 451 / 439 / 443 / 411 (450) | 4->2 / 4->2 | 39->19 (47) | 0 |
| 8 | 2.00: 1.61 / 1.67 / 1.62 / 1.67 (2.02) | 551: 514 / 510 / 515 / 476 (530) | 4->3 / 4->3 | 39->27 (54) | 0 |
| all | 1.98: 1.62 / 1.64 / 1.61 / 1.64 (1.93) | 382: 348 / 338 / 340 / 317 (340) | 4->2 / 4->2 | 38->18 (45) | 1 |

Thickest against main over all 1,455 (`rise.py`; by height in `rise-*.md`):

| all 1,455 | rise / fall > 0.05 | rise / fall > 0.3 | largest rise | over 2.5 (main 16) | newly over 2.5 | over 3.25 |
|---|---:|---:|---:|---:|---:|---:|
| rows | 160 / 171 | 3 / 1 | +0.33 | 16 | 1 | 0 |
| ends | 444 / 641 | 100 / 130 | +1.02 | 30 | 24 | 0 |
| ends,rows | 448 / 671 | 93 / 147 | +0.84 | 29 | 22 | 0 |
| sections | 162 / 1197 | 61 / 808 | +0.89 | 28 | 25 | 0 |
| ends,sections | 226 / 1134 | 95 / 706 | +1.42 | 41 | 37 | 2 |
| ends,sections,cut | 130 / 1251 | 40 / 820 | +1.17 | 11 | 8 | 0 |
| ends,sections,rows | 221 / 1150 | 88 / 719 | +1.42 | 39 | 35 | 2 |

THE BAR (ends,sections: no more than 3 texts rising by 0.3, none newly over 2.5) is NOT met: 95 rise by more than 0.3
and 37 go newly over 2.5 (with C's cut 40 and 8). The rises are in script, italic, blackletter and display faces
(MonteCarlo, Shojumaru, Kaushan Script, Lobster Two, Sancreek, Sacramento, Amita, Amiri Italic, Playfair Italic), at
every height (es, rise > 0.3: 4 mm 20, 5 mm 20, 6 mm 14, 7 mm 21, 8 mm 20). The 3 worst for es, the thickest window's
thread by kind of stitch (`roles2.py`: row = along the rows, turn = 0.6 mm or less, travel = longer, not along):

| text | thickest main -> es (es+cut) | row | turn | travel | lock |
|---|---|---:|---:|---:|---:|
| 1307 MonteCarlo 6 mm Sages | 2.04 -> 3.23 (3.01) | 1.20 -> 1.18 | 0.79 -> 0.60 | 0.05 -> 1.45 (1.22) | 0 |
| 1425 Shojumaru 4 mm Sages | 1.97 -> 3.13 | 1.36 -> 1.97 | 0.27 -> 0 | 0.04 -> 1.16 | 0.30 -> 0 |
| 1305 MonteCarlo 4 mm Sages | 2.24 -> 3.14 (3.07) | 1.00 -> 0.44 | 0.81 -> 0.43 | 0.43 -> 2.27 (1.57) | 0 |

Why: what rises is travel between sections, never the rows. These glyphs split into 9 to 45 sections (MonteCarlo
`ages` 45, Amita `m` 13, Kaushan 19): small sections at hairlines, joins and swashes. Past 8 sections no order is
searched; nearest-next leaves sections that can be reached only over rows already sewn (2 to 5 such ways a piece), or
under rows sewn later, where the travel still stacks: several ways meet in one spot under a join. C, with the same
sections, cuts there (and has fewer: it leaves out rows under 0.3 mm, which here are whole strokes).

`pieces2.py` (all 1,455): no text loses a piece and no run is untied, es and es+cut; runs 5,849 -> 3,057 (es), 4,312
(es+cut). Its bare-cloth reading is no measure here (it counts main's travel beside narrow rows), see the pictures.

### `sections` on the design sets (`run_sets2.sh`, `board_ql.py --label st-...`; `x-notes/small-text/scoreboard-st-*.md`)

`sections` changes all 60 of our PES files of the 15 logos, 15 patches and 15 text pictures (every one has rows pieces),
and none of the 40 files of the 10 design photos (photo style sews no rows piece). `ends` changes only the typed texts,
so es and es+cut were run on the text set alone. No picture's thickest rises by more than 0.3 with any variant; it falls
by more than 0.3 on 4 logos (sections, esr), 0 patches, and 9 (sections), 11 (es, esr) and 13 (es+cut) text pictures.
Medians, with (ahead / level / behind C):

| set, measure | main | rows | sections | ends,sections,rows | ends,sections | es + cut | C |
|---|---|---|---|---|---|---|---|
| logos stitches | 2372 (2/4/9) | 2291 (3/8/4) | 2186 (4/8/3) | 2109 (7/5/3) | | | 2210 |
| logos threads to cut | 12 (14/0/1) | 12 | 15 (13/0/2) | 15 (13/0/2) | | | 18 |
| logos thickest | 2.59 (2/9/4) | 2.65 | 2.57 (5/6/4) | 2.55 (5/6/4) | | | 2.28 |
| logos needle holes | 17 (2/8/5) | 17 | 16 (4/9/2) | 16 (5/8/2) | | | 16 |
| patches stitches | 6005 (9/6/0) | 5860 | 5833 (12/3/0) | 5677 (13/2/0) | | | 6641 |
| patches threads to cut | 12 (13/1/1) | 12 | 10 (13/1/1) | 10 (13/1/1) | | | 18 |
| patches thickest | 3.28 (7/5/3) | 3.28 | 3.23 (7/6/2) | 3.23 (7/5/3) | | | 3.67 |
| text stitches | 1599 (2/9/4) | 1517 (5/7/3) | 1447 (8/5/2) | 1342 (14/1/0) | 1422 (8/7/0) | 1446 (7/7/1) | 1524 |
| text threads to cut | 10 (13/0/2) | 10 | 10 (14/0/1) | 7 (14/0/1) | 7 (14/0/1) | 11 (13/0/2) | 15 |
| text thickest | 2.04 (4/11/0) | 2.04 | 1.78 (11/4/0) | 1.70 (12/3/0) | 1.66 (12/3/0) | 1.65 (13/2/0) | 2.24 |
| text needle holes | 15 (0/10/5) | 15 | 13 (6/6/3) | 11 (7/7/1) | 11 (7/6/2) | 13 (4/9/2) | 14 |
| text longest stitch, mm | 4.1 | 4.5 | 4.1 | 4.5 | 4.1 | 4.1 | 3.0 |

Bare cloth, right thread on top and small-text bare are unchanged within the band on every set; past the drawn edge
moves by 0.0 to 0.05 mm in the median (text sections 0.64 -> 0.67, 3 behind C against 1).

### Pictures of `sections` (final build; in `/home/claude/work/notes/small-text-work/pics/`, every one looked at)

- `order-s-1.png`, `order-s-2.png` (`ORDER_VARS=... order.py`): the six letters (Caladea 4 mm a, Liberation Sans 4 mm s,
  Playfair 5 mm a, Carlito 5 mm a, Inter 4 mm m, Merriweather 4 mm e), main | ends | sections | ends,sections | es+cut |
  C. With sections each letter is sewn in blocks back and forth, as C's are; the long lines across sewn bowls that
  `ends` had (Playfair and Carlito a) are gone. Carlito's a: the move into it (grey) runs under the bowl still to sew.
  Inter's m: stems and arches in blocks; a lock only where the letter is left by a jump.
- `order-s-3.png`: Montserrat 4 mm c and Carlito 5 mm m. With `cut` the c's mouth is closed by a sewn move (the c reads
  as an o): why the cut is a switch and not the default. The m keeps all 3 stems (build 2 lost one).
- `thick-es.png` (8 px/mm, realistic and thickness, main | es | C): the 4 texts. Long lines between letters gone; Playfair
  Italic camp shows more yellow (over 2.5) than main; the other 3 none.
- `thick-es-worst.png` (MonteCarlo 6 mm and 4 mm Sages, Shojumaru 4 mm SAGES) and `thick-esc-worst.png` (MonteCarlo
  6 and 4 mm, Sancreek 4 mm Sages, with cut): the yellow sits where several letters or swashes join (the g of MonteCarlo,
  the ends of Shojumaru's S); the words read.
- `sheet-main-es-01..07.png` (`SHEET_H=4,5 sheets.py main es 9`): all 582 texts at 4 and 5 mm, main | es | C. Every
  word reads as on main, no letter or stem missing; the orange jumps between letters are gone on nearly all; a few
  script and display words (Shojumaru, Sacramento, Lobster Two) keep long lines across a word.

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

- No sew-out. No requirement, test, mutant or doc work (experiment lane). `x_sections.rs` has a debug print
  (`SC_X_SECTIONS_DEBUG`) and `eprintln!`, fine for an experiment, not for a proof.
- `ends` alone was not run on the design sets (round 1); `ends,sections` and es+cut on the text set only (they change
  only lettering there). `pieces2.py` was run for es and es+cut, not for sections and esr.
- Not built from C's method: its section-order search past 8 sections (C stops at 6-7 too), its leaving out rows under
  0.3 mm (tried, it unsewed narrow letters), and its trims inside a letter as the default (a switch word: assembly sews a
  short cut straight, see `order-s-3.png`).
- The bare-cloth reading from DST files (`bare.py`) cannot compare switches that move a text's first stitch (`ends`);
  `pieces2.py` reads the plan instead, but counts main's travel beside narrow rows; neither is a bare-cloth measure here.

## Recommendation (round 2, part B)

`rows` goes to a proof now, as one step (round 1's case stands; the bar was met). `sections` does not, yet, with or
without `ends`: the bar for `ends,sections` is missed by far (95 texts rise by more than 0.3, 37 newly over 2.5,
against 3 and 0), all in script, italic, blackletter and display faces, and all of it travel between sections in
letters that split into 9 to 45 small sections. What it gives elsewhere is large: thickest median 1.98 -> 1.64 (C 1.93),
stitches 382 -> 338 (C 340), runs 4 -> 2, lock-like stitches 38 -> 18, stitches across rows 16.5 -> 7.5 (C 10), no
design picture rising, text pictures ahead of C on thickness 12 of 15. The next experiment (not a proof) must make a
letter with many small sections stop stacking travel: fewer sections (small ones joined to the section they touch, or
sewn as part of it) or an order search that scales past 8, judged on the 95 risers and the 582 sheets.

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
