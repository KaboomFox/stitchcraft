# Round 6, item 1: thread past the drawn edge with `near` (past6.py, shift6.py; design sets, placement 0)

Every build laid on the drawing in main's frame (main's scorer shift and main's dump-to-file offset), the scorer's own
raster (0.4 mm thread, 8 px a mm), each pixel past the painted shape given to the stitch drawn there. The scorer's own
`past` lays each build by its OWN shift (colour agreement, steps of 0.125 mm), which moves when a stitch at the file's
edge moves the stitch box.

| picture | scorer past main / near (C) | near's shift moved | in main's frame main / near / round 6 | stitches of near past main's worst: piece (way), role, length, distance |
|---|---|---|---|---|
| ql09 | 0.56 / 0.64 (0.53) | yes, 0.125 mm both axes | 0.56 / 0.56 / 0.56 | none: the measure (pics/r6/past-shift-ql09-ql10.png) |
| ql10 | 0.52 / 0.67 (0.56) | yes, 0.125 mm in x | 0.52 / 0.52 / 0.52 | none (from the file, rounded to 0.1 mm: 0.56, one pixel): the measure |
| ql11 | 0.53 / 0.67 (0.53) | no | 0.52 / 0.62 / 0.56 | path@2:fill#6 (sections) move in, sewn between pieces, 0.82 mm, 0.62; path@2:fill#5 (sections) travel 1.02 mm, 0.56; path@1:fill#2 (sections) turn 0.34 mm, 0.56 |
| qp10 | 0.62 / 0.73 (0.62) | no | 0.62 / 0.73 / 0.62 | path@5:fill#4 (sections) move in, sewn between pieces, 1.00 mm, 0.73 |
| qt02 | 0.62 / 0.71 (0.62) | yes, 0.125 mm in x | 0.56 / 0.62 / 0.62 | 5 moves in sewn between pieces (fill#7 main way 1.00 mm, fill#6, fill#14, path@1 fill#10 sections 0.70-0.98 mm), a travel (fill#3, main way, 1.14 mm), a turn (fill#2 0.30 mm): all 0.62, one pixel over 0.56 |
| qt07 | 0.52 / 0.67 (0.50) | yes, 0.125 mm in x | 0.52 / 0.56 / 0.56 | 3 turns of sections pieces (0.32-0.45 mm), 0.53-0.56: one pixel |

Roles: row (along the piece's rows), turn (0.6 mm or less, across), travel (longer, across), move in (the first stitch of
a piece, sewn from the piece before), lock, underlay. A half of a split section can't be told from the plan dump; no
stitch past the edge is a row of one.

Cause: (1) on ql09, ql10, qt02 and qt07 the scorer's alignment step: near's stitch box moves by a stitch at its edge,
the colour fit then picks a shift 0.125 mm away and every pixel moves with it; laid in main's frame they read main's
worst, or one pixel (0.04-0.06 mm) more. (2) On ql11, qp10 and qt02 the thread that is really farther out is the move
between 2 pieces that near brings within 1 mm: it is sewn straight from a row's lengthened end (0.2 mm past the outline)
across the cloth between the letters, up to 0.73 mm past the drawn edge.

Fix (round 6 step 1, `x_best::on_cloth`, `CLOTH` 0.3 mm): a way whose sewn move in or out runs over cloth outside the 2
shapes it joins by more than 0.3 mm, and more than main's move does, is refused. Round 6 in main's frame: ql11 0.62 ->
0.56, qp10 0.73 -> 0.62 (main's), qt02 0.62 (one pixel), qt07 0.56 (one pixel). Nothing is clipped; with no switch, main.
