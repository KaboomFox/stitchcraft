# M13.137, experiment: the sewn edge has one owner

Lane: experiment. Not to be merged as it is: no requirements, no docs, and the engine's unit tests that name what went don't compile yet.

## Stage 3: the proof, how far it is

### How wide drawn lines sew (the owner's note: "the lines are a lot thicker")

Every ring or frame, line and letter's stroke drawn 0.4 to 3.3 mm wide in all 6 sets, 330 designs, seen from the top, square to its middle
line. `drawn>sewn n parts`, medians in mm. B is main at 4e25c6d6, R15 this branch at bfb25e2f. Sewn at the top in the same colour.

```
ring drawn mm:          0.4-0.75         0.75-1.25         1.25-1.75          1.75-2.5           2.5-3.3
  keep   B                    -                 -                 -      2.32>2.62 n3     2.82>3.31 n19
  keep   R15                  -                 -                 -      2.32>2.37 n3     2.82>2.95 n19
  darkj  B         0.62>1.32 n3      0.75>1.38 n1     1.43>1.98 n40     2.28>2.48 n24     2.59>2.93 n21
  darkj  R15       0.62>0.97 n3      0.78>0.70 n2     1.43>1.61 n40     2.28>2.37 n24     2.59>2.76 n21
  freshj B         0.45>1.02 n2                 -     1.41>1.85 n36     2.28>2.63 n25     2.62>3.02 n22
  freshj R15       0.45>0.80 n2                 -     1.41>1.52 n36     2.28>2.52 n25     2.62>2.81 n22
  freshc B         0.45>1.02 n2                 -     1.41>2.04 n36     2.28>2.47 n25     2.62>2.85 n22
  freshc R15       0.45>0.80 n2                 -     1.41>1.56 n36     2.28>2.32 n25     2.62>2.70 n22
  darkc  B         0.62>1.23 n3      0.78>0.88 n2     1.43>2.02 n40     2.28>2.42 n24     2.59>2.79 n21
  darkc  R15       0.62>0.83 n3      0.78>0.73 n2     1.43>1.57 n40     2.28>2.28 n24     2.59>2.64 n21
  art    B                    -                 -      1.65>1.38 n2      2.09>1.97 n6     2.58>3.08 n41
  art    R15                  -                 -      1.65>1.52 n2      2.09>2.06 n6     2.58>2.68 n41
  all    B        0.55>1.17 n10      0.77>1.04 n3    1.43>1.97 n154    2.27>2.47 n107    2.63>3.00 n146
  all    R15      0.55>0.86 n10      0.78>0.71 n4    1.43>1.57 n154    2.27>2.36 n107    2.63>2.74 n146
line drawn mm:          0.4-0.75         0.75-1.25         1.25-1.75          1.75-2.5           2.5-3.3
  keep   B                    -                 -      1.40>1.20 n2      2.13>2.05 n3      2.84>3.46 n7
  keep   R15                  -                 -      1.40>1.32 n2      2.13>2.11 n3      2.84>3.17 n7
  darkj  B         0.57>0.94 n8                 -      1.44>1.01 n5      1.98>2.54 n7                 -
  darkj  R15       0.57>0.84 n8                 -      1.44>1.20 n5      1.98>2.28 n7                 -
  freshj B        0.56>0.99 n15                 -      1.44>0.69 n4      2.14>2.79 n9      2.85>3.29 n4
  freshj R15      0.56>0.85 n15                 -      1.44>1.20 n4      2.14>2.38 n9      2.85>2.95 n4
  freshc B        0.56>0.98 n15                 -      1.44>1.03 n5      2.14>2.71 n9      2.85>3.54 n4
  freshc R15      0.56>0.84 n15                 -      1.44>1.32 n5      2.14>2.36 n9      2.85>3.10 n4
  darkc  B        0.55>0.94 n11                 -      1.44>1.00 n5      2.00>2.42 n8                 -
  darkc  R15      0.55>0.83 n11                 -      1.44>1.26 n5      2.00>2.22 n8                 -
  art    B         0.65>0.65 n1      1.07>1.10 n2     1.49>1.67 n17     2.07>2.14 n34     2.63>3.08 n55
  art    R15       0.65>0.62 n2      1.07>1.02 n2     1.49>1.56 n17     2.07>2.14 n34     2.63>2.77 n55
  all    B        0.56>0.96 n50      1.07>1.10 n2     1.46>1.28 n38     2.07>2.36 n70     2.68>3.16 n70
  all    R15      0.56>0.83 n51      1.07>1.02 n2     1.46>1.39 n38     2.07>2.22 n70     2.68>2.84 n70
letter drawn mm:          0.4-0.75         0.75-1.25         1.25-1.75          1.75-2.5           2.5-3.3
  keep   B                    -      0.98>1.78 n7     1.52>2.05 n54     2.11>2.58 n67     2.70>3.14 n31
  keep   R15                  -      0.98>1.45 n7     1.52>1.81 n54     2.11>2.31 n67     2.70>2.93 n31
  darkj  B       0.54>1.24 n167    0.98>1.73 n119    1.45>2.16 n138     2.00>2.71 n67     2.89>3.50 n23
  darkj  R15     0.54>0.90 n167    0.98>1.33 n119    1.45>1.77 n138     2.00>2.35 n67     2.89>3.26 n23
  freshj B       0.51>1.18 n163    0.98>1.70 n119    1.47>2.12 n101     2.04>2.61 n53     2.80>3.42 n21
  freshj R15     0.51>0.88 n161    0.98>1.31 n119    1.47>1.82 n101     2.04>2.37 n53     2.80>3.21 n21
  freshc B       0.51>1.18 n178    0.98>1.69 n119    1.47>2.18 n101     2.04>2.59 n53     2.80>3.32 n21
  freshc R15     0.51>0.88 n178    0.98>1.30 n119    1.47>1.84 n101     2.04>2.37 n53     2.80>3.08 n21
  darkc  B       0.53>1.20 n217    0.99>1.68 n125    1.45>2.10 n138     2.00>2.68 n67     2.89>3.49 n23
  darkc  R15     0.53>0.90 n217    0.99>1.25 n125    1.45>1.74 n138     2.00>2.33 n67     2.89>3.19 n23
  art    B         0.62>0.50 n2      1.04>1.00 n9     1.55>1.85 n17     2.09>2.37 n66     2.71>3.16 n57
  art    R15       0.62>0.59 n2      1.04>1.08 n9     1.55>1.71 n17     2.09>2.24 n66     2.71>2.87 n57
  all    B       0.52>1.20 n727    0.99>1.69 n498    1.47>2.12 n549    2.05>2.59 n373    2.78>3.30 n176
  all    R15     0.52>0.89 n725    0.99>1.29 n498    1.47>1.79 n549    2.05>2.33 n373    2.78>3.04 n176
```

### All 330 designs, main -> this branch

Nearer to the picture 294, farther 0. Thread past the edge 0.30 -> 0.13 mm. Gaps of 0.5 to 1 mm right 55 -> 68 %. Holes and gaps shut 741 -> 440.
Loose threads of 3 mm or longer 1,495 -> 1,475. Stitches 3,095,563 -> 3,123,657. Designs with a spot over 4 fills 36 -> 32, 54.4 -> 46.6 mm2.
Outer rim bare when the cloth pulls by 0.2 mm: 536 -> 2,945 mm2, by 0.4 mm: 1,463 -> 4,581. Between shapes by 0.4 mm: 14,967 -> 15,356.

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
