# EXPERIMENT: a picture's column takes its pull compensation by its width (2026-12-13)

`SC_X_PULL_SHARE=1` gives a picture's satin column the pull compensation a glyph's column has
(`letters::own_pull`): the smaller of `auto_pull_compensation_mm` and a tenth of the column's width, and
0.1 mm at the least. Without it every picture column takes `auto_pull_compensation_mm`, 0.4 mm, on each side
whatever its width. C lengthens a satin stitch by 0.15 mm at each end, and by a tenth of the stitch at the most.

Stroked outlines, sewn beside the stroke as a browser paints it (20 px to the millimetre, thread 0.4 mm
wide). "Outside" is the thread outside the painted stroke, and "past" the farthest it reaches.

| Outline | Way | Outside, mm² | Past, mm | Stitches |
|---|---|---:|---:|---:|
| Star, 2.4 mm | as is | 34.6 | 0.57 | 524 |
| | by width | 23.6 | 0.42 | 523 |
| | by width, setting 0.15 | 17.2 | 0.36 | 523 |
| | C | 15.5 | 0.32 | 465 |
| Square, 2.4 mm | as is | 45.3 | 0.51 | 347 |
| | by width | 25.8 | 0.35 | 347 |
| | by width, setting 0.15 | 21.3 | 0.35 | 347 |
| | C | 17.9 | 0.30 | 334 |
| Ring, 1.5 mm | as is | 30.1 | 0.57 | 200 |
| | by width | 13.1 | 0.32 | 200 |
| | C | 13.6 | 0.35 | 219 |
| Star, 1.5 mm | as is | 35.2 | 0.57 | 368 |
| | by width | 17.5 | 0.35 | 369 |
| | C | 16.6 | 0.36 | 371 |

Also measured, and not kept: the even zigzag on every column (`auto_even_zigzag_below_mm=10`,
`auto_even_zigzag_open=true`) leaves the edge as uneven as before (the star's edge varies by 0.11 mm
without it and 0.12 mm with it).

Not settled here: whether 0.15 mm leaves fabric between colours. Only a sew-out says.
