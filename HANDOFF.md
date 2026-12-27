# M13.137, experiment: the sewn edge has one owner

Lane: experiment. Never merged. The rule is tried on expanded designs, not built into the engine.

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
