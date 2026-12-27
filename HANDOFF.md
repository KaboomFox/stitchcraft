# M13.137, experiment: the sewn edge has one owner

Lane: experiment. Not to be merged as it is: no requirements, no docs, and the engine's unit tests that name what went don't compile yet.

## Stage 2: the rule in the engine

`auto/edge.rs` owns where the needle goes down, and `auto/neighbours/edges.rs` moves the edges at one place of the pipeline:
relations and kinds from the drawn outlines, the reach under neighbours, the move, the outlines, order and ends, the route, the
thickness cap.

- One setting, `auto_extra_width_mm`, .1 by default: how far the thread goes past the drawn edge. The photo style sets .2, which is
  main's needle on the edge, and photos sew byte for byte as before. A saved `auto_pull_compensation_mm` is read as .1 + its
  value - .4, and `SC-W0107` says so.
- The needle lies .2 less that inside the edge, all round. A stroke keeps .4 mm, or .2 under a run round it. Letters of words up to
  4.2 mm high move .1 less. A dot under 1 mm stays. A sliver under .15 mm wide goes.
- A column drawn just over the design's least satin width stays a column. Moved in it would sew as a stroke.
- `edge_run`, a new setting of the tatami fill, sews a run round each part right after its rows. Bold letters use it, and every
  area of several parts whose whole outline shows.
- What went: the pulls of rows, letters, lines and mitres, the clear holes of columns, the slim style, and `open_gaps_mm` in
  automatic digitizing. A hand-made SVG may still set `open_gaps_mm`.

### Measured against main, all designs (lower scores are better)

| set | designs | score | better, worse | loose threads | designs over 4 fills |
|---|---|---|---|---|---|
| fresh, clean | 60 | 10942 -> 3457 | 60, 0 | 237 -> 229 | 7 -> 6 |
| dark, clean | 60 | 8773 -> 2373 | 60, 0 | 203 -> 200 | 6 -> 3 |
| fresh, JPEG | 60 | 55861 -> 50339 | 50, 0 | 320 -> 319 | 6 -> 5 |
| dark, JPEG | 60 | 52693 -> 48308 | 46, 0 | 282 -> 288 | 3 -> 4 |
| kept JPEG logos | 30 | 30237 -> 27646 | 20, 0 | 192 -> 192 | 0 -> 1 |
| drawings, 90 mm | 60 | 11235 -> 5933 | 59, 0 | 261 -> 253 | 14 -> 20 |

### Open

- `SC-W0913` is said of more designs: fresh 5 -> 16, dark 4 -> 9, drawings 7 -> 13, for needle points, 15 or more on 1 mm2. A thin
  letter as wide as drawn has shorter rows, so their ends lie closer.
- Test sheet TS-13C reports 4.1 fills in its hand-set half.
- Cloth pulled in by .4 mm shows more between shapes: 2 -> 68 mm2 over 60 fresh designs. At .2 mm it shows none.
- Tests, goldens, docs, requirements and API snapshots of what went and what came.

# Stage 1: the prototype

## What it is

`x-width/edge.py` stands in for `stitch plan`: it runs `stitch expand` (a design sews byte for byte the same expanded), moves the
outline of every automatic part so that its THREAD ends at the drawn edge plus an allowance, and plans the result.
`BIN=stitch W='ae=.1,as=0,share=.2,L=.5,Ls=.3,hs=.1,ol=1.3,og=0,br=1' python3 x-width/edge.py plan PICTURE --size MM --vectorcraft-cli CLI -o OUT.pes --report OUT.json`
is way G, the one recommended (F is the same without og=0,br=1). It needs numpy and shapely. BIN must be a build WITH the `cutout` feature, or a picture's colours aren't read.

## The rule (way G)

1. Rows' ends, satin's sides and the run round a fill: the needle lies .21 (half a thread) less .1 (allowance) inside the drawn edge.
2. Rows' sides: .1 inside, allowance 0. Rows on one grid cover their region + .17 on average, not + .42.
3. A gap: the allowance is at most a fifth of it on each side.
4. A thin stroke keeps a needle width of .5 at rows' ends and .3 along them. A dot under 1 mm stays as drawn.
5. An edge under a later shape follows the edge on top by half as much as that draws back.
6. A letter or shape with strokes of 1.3 mm and up gets a run along its moved edge after its rows. A hairline in it keeps .2.
7. A frame's rails move before its stitches are made. A negative pull compensation leaves knobs at the corners.
8. A part that is one piece as drawn stays one piece (br=1). The older rule `open_gaps_mm` is off (og=0): it adds nothing beside this one.
9. Letters up to 4 mm high take an allowance of .2 at rows' ends and .1 along them. Measured on word pages, not yet switched by height in the script.
10. Off in the photo style: 6 photos look the same and their thickest spot gets worse on 5.

## Measured, today -> F (score is the look, small parts, shut holes and loose threads, in mm2; lower is better)

| set | designs | score | better, worse | gaps .5 to 1 mm right | gaps 1 to 2 mm right |
|---|---|---|---|---|---|
| fresh, clean | 20 | 3750 -> 1064 | 20, 0 | 63.7 -> 82.9 % | 79.1 -> 90.8 % |
| dark, clean | 20 | 2798 -> 668 | 20, 0 | 66.0 -> 82.6 % | 68.1 -> 88.0 % |
| fresh, JPEG | 20 | 16605 -> 14482 | 18, 0 | 66.1 -> 81.9 % | 75.3 -> 89.2 % |
| dark, JPEG | 20 | 16360 -> 14694 | 18, 0 | 64.1 -> 79.3 % | 66.2 -> 83.9 % |
| kept JPEG logos | 10 | 5843 -> 4596 | 9, 0 | 48.6 -> 67.9 % | 71.1 -> 84.2 % |
| drawings | 20 | 3394 -> 1218 | 20, 0 | 39.9 -> 73.9 % | 67.7 -> 89.1 % |

G equals F within 2 mm2 of score on 10 designs each of fresh, dark and drawings.

## Next: the real step

Shapes are digitized, told apart and related by their DRAWN outlines. The edge moves once those relations are known and before
the order's distances, the starts and ends, and the route are found, so that threads run between the parts as sewn. Columns and
frames move their rails as they are made. Hand-made SVG with settings of its own isn't touched.
