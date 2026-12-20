# Round 6, item 2: moves across the faces of sewn pieces (moves6.py)

The scorer's visible jumps (score_lp.visible_jumps) count a jump whose line has 1 mm or more not under a stitch sewn AFTER it: a
jump lying on top of a piece sewn before it counts as visible, the same as one over bare cloth. So the count does not MISS
moves on top of sewn pieces; it does not tell them apart. ql11 near: 9 visible jumps as main's 9, but 3 of near's moves cross a
sewn face by more than 1 mm (main 2): rect@2 (the rule) -> path@1:fill#5 44.8 mm with 6.1 mm on faces, fill#6 -> fill#7 17.0 mm
with 8.4 mm (main's 13.4 mm with 3.4), fill#7 -> fill#8 as main's. Full lists: moves6-ql11.md, moves6-list.md (ql11, dp5, qp12, qt05,
qt10, qt14; main, near, round 6).

Rule added (x_best, `near`, round 6 step 2, `ON_FACE` 1 mm): a way whose move in or out runs on top of the faces of pieces sewn
before (no glyph's; its own face for the move out) by more than 1 mm, where main's way's move (read in the same build) does not,
is refused. Binary bin/stitch-x6b, wrapper bin/stitch-n6b.

Counts for all 45 (moves crossing a sewn face by > 1 mm: main / near / round 6; scorer visible jumps main / near):

| picture | face-crossing moves main / near / r6 | visible jumps main / near |
|---|---|---|
| dl1-wordmark-rule | 1 / 1 / 1 | 6 / 6 |
| dl2-disc-reversed | 7 / 7 / 7 | 8 / 8 |
| dl3-arc-seal | 1 / 1 / 1 | 11 / 11 |
| dl4-icon-word-row | 1 / 1 / 1 | 9 / 10 |
| dl5-framed-stack | 1 / 2 / 1 | 11 / 11 |
| dl6-multicolour-word | 0 / 0 / 0 | 7 / 7 |
| dl7-hex-leaf | 2 / 2 / 2 | 2 / 2 |
| ql08-arc-only | 2 / 3 / 2 | 5 / 6 |
| ql09-ribbon | 7 / 6 / 6 | 5 / 4 |
| ql10-multicolour-word | 6 / 6 / 6 | 10 / 9 |
| ql11-wordmark-rule | 2 / 3 / 2 | 9 / 9 |
| ql12-seal | 0 / 0 / 0 | 9 / 7 |
| ql13-badge-outline | 4 / 4 / 4 | 9 / 10 |
| ql14-stacked-icon | 3 / 5 / 4 ** | 9 / 9 |
| ql15-icon-beside | 2 / 3 / 3 ** | 10 / 9 |
| dp1-round-stroke | 12 / 12 / 12 | 11 / 11 |
| dp2-shield-ring | 6 / 7 / 6 | 5 / 5 |
| dp3-rect-bigword | 8 / 9 / 9 ** | 8 / 6 |
| dp4-banner-smile | 2 / 3 / 3 ** | 2 / 3 |
| dp5-hex-bare | 0 / 0 / 0 | 4 / 4 |
| dp6-small-round | 3 / 3 / 3 | 3 / 3 |
| dp7-oval-5col | 8 / 8 / 8 | 4 / 4 |
| qp08-pill-two-lines | 7 / 6 / 6 | 6 / 5 |
| qp09-roundedrectangle-bigword | 6 / 6 / 6 | 17 / 17 |
| qp10-chamferedrectangle-motif-word | 6 / 6 / 6 | 11 / 11 |
| qp11-round-arcs | 12 / 11 / 11 | 9 / 9 |
| qp12-shield-motif-word | 3 / 4 / 3 | 12 / 12 |
| qp13-arcbanner-arcs | 1 / 1 / 1 | 3 / 2 |
| qp14-hexagon-bigword | 9 / 10 / 10 ** | 7 / 8 |
| qp15-oval-motif-word | 11 / 12 / 12 ** | 10 / 11 |
| qt01-line | 2 / 2 / 2 | 6 / 6 |
| qt02-two | 2 / 2 / 2 | 12 / 10 |
| qt03-arc | 3 / 3 / 3 | 14 / 14 |
| qt04-line | 1 / 2 / 1 | 7 / 7 |
| qt05-two | 6 / 6 / 6 | 14 / 18 |
| qt06-arc | 4 / 5 / 4 | 12 / 13 |
| qt07-line | 0 / 0 / 0 | 6 / 6 |
| qt08-two | 4 / 4 / 4 | 7 / 7 |
| qt09-typed | 4 / 1 / 1 | 6 / 3 |
| qt10-typed | 8 / 3 / 3 | 8 / 4 |
| qt11-typed | 8 / 1 / 1 | 10 / 11 |
| qt12-typed | 6 / 4 / 4 | 11 / 9 |
| qt13-typed | 6 / 5 / 5 | 8 / 7 |
| qt14-typed | 7 / 3 / 3 | 10 / 8 |
| qt15-typed | 7 / 4 / 4 | 8 / 4 |

Totals: 201 / 187 / 179. Near has more face-crossing moves than main on 13 pictures, round 6 on 6 (ql14, ql15, dp3, dp4,
qp14, qp15; ** above): there main's way of the same piece, read in the same build, crosses too (qp15 fill#4: main 1.47, sections
2.30 mm), because the moves before it changed, so the rule ("where main's does not") lets it through.
