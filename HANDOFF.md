# HANDOFF: jump threads within a colour (EXPERIMENT x/jump-threads, never merged, no pull request)

Brief: `notes/jump-threads-prompt.md`. Branch `x/jump-threads` from main b174f477. Worktree `wt/jump-threads`, build
folder `targets/jump-threads`, notes and pictures `notes/jump-threads-work`. The other digitizer is "C".

The machine (profile brother-pe800-5x7, `TrimSupport::None`) cuts at a thread change and at a stop, never at a
jump: every jump within a colour stays on the cloth.

## Status
- [x] Step 1: measure (`xp/jump-threads/jumps.py`, `table1.py`; table `xp/jump-threads/table-main-C.md`).
- [ ] Step 2: `SC_X_JUMPS` (off = main byte for byte): `order`, `hide`, `stop` (comma list, or `all`).
- [ ] Step 3: tables, boards, pictures, sew-out files.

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

## Next
Step 2 in order: `order` (exact gaps + tour improvement, letters of one shape free to tour, the first element
after a thread change starts where it ends best), `hide` (search window grows with the jump), `stop` (a stop
in the same thread at the longest uncovered jumps, profile without trims only, a few per design).

## How to run
`python3 -I xp/jump-threads/table1.py [label=DIR ...]` (DIR holds NAME-main.dst sewn by a build).
Builds: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=targets/jump-threads
CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 nice -n 19 cargo build --release -p
stitchcraft-cli --bin stitch`.
