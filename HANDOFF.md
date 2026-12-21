# HANDOFF: jump threads within a colour (EXPERIMENT x/jump-threads, never merged, no pull request)

Brief: `notes/jump-threads-prompt.md`. Branch `x/jump-threads` from main b174f477. Worktree `wt/jump-threads`, build
folder `targets/jump-threads`, notes and pictures `notes/jump-threads-work`. The other digitizer is "C".

The machine (profile brother-pe800-5x7, `TrimSupport::None`) cuts at a thread change and at a stop, never at a
jump: every jump within a colour stays on the cloth.

## Status
- [x] Step 1: measure (`xp/jump-threads/jumps.py`, `table1.py`; table `xp/jump-threads/table-main-C.md`).
- [x] Step 2: `SC_X_JUMPS` (off = main byte for byte, checked on all 76 PES files): `order`, `hide`, `stop`
  (comma list, or `all`). Code: `crates/stitchcraft-engine/src/xp.rs` (switch), `auto/neighbours/order/tour.rs`
  + `order.rs` (`Order::shorten`, parts that touch keep their order), `pipeline.rs` (`fresh_start`, the stop
  pass), `moves.rs` (`hide` window, `Stops`), `assemble.rs` (the stop).
- [x] Step 3: jump table `xp/jump-threads/table-main-order-hide-all-C.md`; board `xp/jump-threads/board-main-vs-all.md`
  (`board.py`); timing `timing.md`; pictures and sew-out files in `notes/jump-threads-work/` (pictures/, sheets/,
  sewout/), all looked at.

## Step 1: the measure
For each jump within a colour (a run of moves between 2 sewn stitches of one thread block; the move from the
hoop's middle left out): its length, and its uncovered length, the part of its straight line that no stitch sewn
AFTER it lies on (a stitch covers 0.4 mm; sampled every 0.1 mm; read in the file's own frame). Uncovered = over
cloth or over thread sewn before. "visible" = uncovered >= 1 mm. Placement-0 files of the gallery
(`notes/gallery-work/gallery/sewn/NAME-{main,C}.dst`, main = b174f477's stitches). 76 design pictures.

Totals: main 2924 jumps, 2736 visible, uncovered sum 28,587 mm; C 4942 jumps, 4477 visible, 37,991 mm.
Against the bar's test (sum not above C's and longest not above C's + 2 mm), main passes on 32 of 76 (sum alone
52, longest alone 44). Ours has fewer, shorter-in-total jumps, but its LONGEST uncovered jump is longer than C's
by more than 2 mm on 32 pictures: that is what the eye follows in the gallery.

## Step 1: how main orders and moves (code), and what C does
Main, order within a colour (`auto/neighbours/order.rs`, rule 6, `Order::place`, `Order::nearest`): after the
rules that hold what must sew before what (overlap keeps paint order, lines and columns after their fills, fewest
thread changes, details last), the free elements of a batch of one thread are taken greedily: next is the one
whose BOX lies nearest the box of the one sewn last (then box centres, then paint order). No improvement pass.
The box gap is 0 for anything inside a ring's or frame's box, so nested shapes are ordered almost by chance.
The parts of one shape with the same line number keep their split order (`Order::relate`, `parts`: every
consecutive pair chained), so the separate letters of a word drawn as one path sew in split order, whatever
lies nearest. Each element then starts at its point nearest the needle and ends near what the next offers
(`REQ-GEN-003`, `generate::approach`), even when a thread change came before it (where entering costs nothing,
the thread being cut): a ring then ends where it started, near the last colour, not near the next shape.
Main, the move rule (`assemble.rs` `Assembly::join`, `moves.rs`): same thread, a move within the collapse
length sews on; between elements digitizing made, a move over 1 mm sews on only when every point lies within
0.3 mm of the stitches of the group it leaves or reaches; otherwise a jump, unless `Routing::run` finds a run
under dense stitches (fill, satin) sewn after the move, kept 0.4 mm inside them, searched within 10 mm of the
ends' box and no longer than 2 x straight + 10 mm (A* on 0.2 mm cells), sewn in stitches up to 2.5 mm.
C, order (read in its source, not copied): it keeps paint order between colours; each stretch of consecutive
objects of one thread is toured as an open path from its first object: nearest next by the GAP BETWEEN THE
OBJECTS' OUTLINES (0 when one lies inside the other's fill; boxes only when they are more than 10 mm apart),
then 2-opt (reverse a stretch where that shortens the tour), objects within 0.5 mm of each other keeping their
order. Inside one object, its separate parts go nearest part next.
C, where it hides travel: up to 50 mm of travel kept out of sight, through the object being sewn (round its
holes), under its own satin columns still to sew, and under anything sewn later on top, on 0.25 mm cells,
keeping 0.5 mm off their edges; gaps up to 1 mm sewn across; otherwise the thread is cut (a jump here).

## Step 2 results so far (bin = targets/jump-threads build of this branch)
Jumps within a colour, all 76 (jumps / visible / uncovered sum mm): main 2924 / 2736 / 28,587; order 2457 / 2256 /
20,449; order,hide 2445 / 2244 / 20,304; order,hide,stop 2365 / 2164 / 17,203; C 4942 / 4477 / 37,991.
Bar (sum <= C's and longest <= C's + 2 mm): main 32/76, order 60, order+hide 60, all 68 (61 needed).
Worse than main by more than 2 mm (sum or longest): order 2 (G26 longest +6.2, G54 +4.1), hide 2, all 0.
Stops (all): 41 pictures get 1 to 3 (17 x 1, 9 x 2, 15 x 3), SC_X_STOP_MM=20, SC_X_STOPS=3.
Lessons: summing box or outline gaps alone is wrong for strokes: an open column runs end to end, and a satin
ring is sewn from its path's start whatever the needle (so it is modelled entered and left there).

## Step 3: the bar (SC_X_JUMPS=all against main and C, 76 design pictures)
1. Sum <= C's and longest <= C's + 2 mm on 4 of 5: MET, 68 of 76 (order alone 60, order+hide 60, main 32). The 8
   that miss: the 7 typed-text pictures sew `stitch lettering`, which the switch does not reach (byte for byte
   main; 4 of them miss), G04, G06, G20 (small logos, a few mm), G52 (sum 1698 against C's 1552).
2. Neither worse than main on any picture: MET for `all` (none, even by 0.05 mm). Not for order or hide alone
   (G26 longest +6.2 mm, G54 +4.1 mm, a few others +0.2 to +1.8 mm).
3. Thickest up by no more than 0.1 beyond its wobble: NOT MET on 2: G28 3.23 -> 3.38 (main's 4 placements all
   3.23, so wobble 0; the switch's own 4 read 3.23 to 3.47), G76 3.875 -> 4.175 (wobble 0.16; switch's 4 read 3.73
   to 4.44). Not investigated further.
4. Stitches not above main by more than 3 %: MET (largest +2.58 %, median -0.01 %).
5. Nothing sewn on top of sewn thread that main does not sew: NOT MEASURED. By construction the only new sewn
   travel is a `hide` run, which keeps to cells covered later (main's rule, only a wider search window).
6. Pictures with no jump within a colour byte for byte main: no design picture has none; switch off is byte
   for byte main on all 76 (PES compared).
Threads to cut (moves) fall by 481 in all; bare cloth up by more than 0.5 % on none. Planning time: no slowdown
measured (images 181 s main, 135 s all, for the 31; noisy).

## Round 2 (brief notes/jump-threads-round2-prompt.md), in its order
### Item 1: the thickest spot on G28 and G76: cause found, guarded (commit after 564c96f2)
- G28 (3.23 -> 3.44 at the band's start corner, x -37.9 y 9.3): the column ALONE reads 3.23 in main and 3.49 on
  the switch (other stitches made jumps, `spot.py`-style masking). Its stitches differ at 13 points, all ones the
  cap pulls in. Main sews the band first, after a jump, with a tie-in at that corner; the last pass takes those
  lock stitches (SC-I1119 "took 0.6 mm of lock stitches") and the cap then pulls the corner's crowded column
  points. The switch sews the band last, reached by a hidden run (no tie-in): the cap's own measure, which
  counts a column's stitch only as the fabric pulls it in (REQ-AUTO-112), stays under 3.25 there and pulls
  nothing; the file, read at full width, reads 3.3-3.5. Removing the run's stitches changes no reading.
- G76 (placement 1, 3.93 -> 4.44 at x -12.6..-14.1, y 18): a fill entered from the tour's new neighbour at
  (-8.9, 17.8) splits its rows into sections whose seam lies on y 17.5-18.6: rows 0.1-0.2 mm apart there
  (its gap rows), its entry travel along y 18, then a hidden run and a later fill's rows and travel on the same
  line. The planner sees it too: SC-I1119 leaves 4.5 fills there (main 3.8). Taking the entry travel out alone
  only lowers it to 4.28.
- Tried and dropped (diff in notes scratch/round2-start-abandoned.diff): runs keep off cells 3 layers deep (no
  change: the run is not the cause); rounding to 0.1 mm before the cap (no change; broke the plan check).
- Both causes live in main's code (the cap's column model and the lock pass; tatami's section seams) and are
  reached only through the entry the order gives a shape. Fix in the switch: `pipeline::plan` plans as main too
  (`xp::as_main`) and keeps main's plan where the switch's reads thicker (Thickness::of on points rounded to
  0.1 mm, as the file is read) by more than 0.05 fills, with an info diagnostic. Four placements now: G28 3.23 x4
  (main 3.23 x4); G76 3.73 / 3.93 / 3.77 / 3.85 (main 3.90 / 3.93 / 3.77 / 3.85). Cost: every plan twice.

### Item 1 revised, and item 3: order,hide never worse than main (commit after f1c25056)
- Tour cost now longest move first, then the sum (`Cost` in tour.rs for batches with lines; a multiset of moves
  for areas): alone it leaves G02 +5.2 mm sum, G26 +6.2 longest, G49/G54/G76 +0.1-0.9 longest.
- So `pipeline::plan_guarded` keeps main's plan where the switch's (a) reads more than 0.2 fills thicker
  (0.05 kept 23 plans; 0.2 is about one reading's spread between placements) or (b) leaves a longer jump
  thread showing or more in all (`xp_jumps::uncovered`, the jumps.py measure in Rust, on 0.1 mm points).
  `SC_X_DUMP=FILE` writes the plan's points with kinds and roles (for item 2).
- order,hide (bin x10, sewn/oh4): jumps 2730 / visible 2531 / sum 23,180 mm; never worse than main on any of the
  76 (python measure, 0.05 mm); bar against C 55 of 76 (round 1: 60). Main kept on 15 (8 thickness: G31 G34
  text, G68 G71 G74 photos..., 7 jumps: G02 G26 G76 G52 G54 ...). Planning time 290 s for all 76 (twice).

### Item 2: thread sewn on top of thread sewn before (xp/jump-threads/ontop.py, ontop-table.md)
From plan dumps (SC_X_DUMP): runs of travel (role Travel, or a stitch sewn on from one element to the next)
with more than 1 mm lying on thread sewn before and under none sewn after. Totals (runs / mm): main 85 / 137,
order,hide 87 / 144, all 87 / 141. More than main on 9 pictures for order,hide (G03 G09 G27 G51 G53 G57 G62 G66
G75: +0.5 to +5.3 mm each) and 12 for all (also G02 G26 G49). Not fixed this round.
`all` with the guards (sewn/all4): 2549 / 2354 / 19,591 mm; bar vs C 63 of 76; never worse than main.

### Item 4: typed text (`stitch lettering`)
What decides the jumps on main: each distinct glyph is digitized alone in its own frame (REQ-FONT-047), with no
neighbour before it and none after, so it starts at its own first piece and its last element ends wherever
nearest its own start: every glyph ends near its left, and each jump is a letter's width. The glyphs are not
free in the order (`Moving::free` leaves out glyph shapes) and `fresh_start` skips them, so round 1 never
reached them. Change (`order`): a glyph's last element ends toward the middle of the right side of its own
outline box in its frame (`pipeline::onward`): the reading direction, the same wherever the glyph stands.
7 typed pictures (main -> order,hide: jumps / longest / sum): qt09 6/6.0/24.0 -> 3/1.8/4.4; qt10 8/13.8/68.0 ->
7/9.3/33.7; qt11 10/10.8/57.5 -> 10/5.7/29.2; qt12 11/11.4/63.3 -> 7/3.4/15.9; qt13 8/12.0/54.3 -> 6/6.9/23.9;
qt14 10/10.9/72.0 -> 8/5.9/26.8; qt15 8/8.3/44.4 -> 8/4.3/23.0 (C 5.2/22.2: the one still missing the bar).
200 corpus texts (random.Random(20261221).sample of the 1,455; corpus200.py): uncovered sum 2,602 -> 991 mm,
median longest 5.0 -> 1.6 mm; bar vs C 75 -> 170 of 200; worse than main on none; thickest (one reading) median
+0.00, p90 +0.13, max +0.31 (1 text over +0.2), 46 texts lower by more than 0.1.

### Final round-2 numbers (bin x11 = 979bd7fd's code; sewn/off5, oh5, all5)
- Switch off: all 76 PES byte for byte main.
- Jumps (n / visible / sum): main 2924/2736/28,587; order,hide 2718/2519/22,953; all 2537/2342/19,365; C 4942/
  4477/37,991. Never worse than main (sum or longest, 0.05 mm) on any picture, both. Bar vs C: order,hide 58 of
  76 (round 1: 60), all 66. Main's plan kept by the guards: order,hide 15 pictures, all 9.
- Board order,hide (board-main-vs-orderhide-round2.md): stitches max +3.23 % (G43, typed), median 0.0;
  thickest beyond wobble + 0.1 only G45 (typed, 2.09 -> 2.23, one file); G28 3.23 x3 + 3.32, G76 within wobble.
- Planning time (s, main / order,hide / all): logos 1.7/3.3/3.5, patches 2.6/5.7/5.8, text 1.4/3.2/2.4,
  images 149/328/294 (every plan made twice for the guards).
- Pictures: notes jump-threads-work/pictures2/ (40), all looked at.

- Board all (board-main-vs-all-round2.md): the same three typed-text flags (G43 +3.2 % stitches, G45 thickest
  +0.14, G40 bare +0.85 %); threads to cut -324.

## Next
Round 2 handed back. Open: thread on top of sewn thread on 9 pictures (item 2), typed text G43/G45 flags,
order,hide 58 < 60 against C.
Step 2 in order: `order` (exact gaps + tour improvement, letters of one shape free to tour, the first element
after a thread change starts where it ends best), `hide` (search window grows with the jump), `stop` (a stop
in the same thread at the longest uncovered jumps, profile without trims only, a few per design).

## How to run
`python3 -I xp/jump-threads/table1.py [label=DIR ...]` (DIR holds NAME-main.dst sewn by a build).
Builds: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=targets/jump-threads
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 nice -n 19 cargo build --release -p
stitchcraft-cli --bin stitch`.
