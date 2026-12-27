# M13.137, experiment: the sewn edge has one owner

Lane: experiment. Never merged. The rule is tried on expanded designs, not built into the engine.

## What it is

`x-width/edge.py` stands in for `stitch plan`: it runs `stitch expand` (a design sews byte for byte the same expanded), moves the
outline of every automatic part so that its THREAD ends at the drawn edge plus an allowance, and plans the result.
`BIN=stitch W='ae=.1,as=0,share=.2,L=.5,Ls=.3,hs=.1,ol=1.3' python3 x-width/edge.py plan PICTURE --size MM --vectorcraft-cli CLI -o OUT.pes --report OUT.json`
is way F, the one recommended. It needs numpy and shapely. BIN must be a build WITH the `cutout` feature, or a picture's colours aren't read.

## The rule (way F)

1. Rows' ends, satin's sides and the run round a fill: the needle lies .21 (half a thread) less .1 (allowance) inside the drawn edge.
2. Rows' sides: .1 inside, allowance 0. Rows on one grid cover their region + .17 on average, not + .42.
3. A gap: the allowance is at most a fifth of it on each side.
4. A thin stroke keeps a needle width of .5 at rows' ends and .3 along them. A dot under 1 mm stays as drawn.
5. An edge under a later shape follows the edge on top by half as much as that draws back.
6. A letter or shape with strokes of 1.3 mm and up gets a run along its moved edge after its rows. A hairline in it keeps .2.
7. A frame's rails move before its stitches are made. A negative pull compensation leaves knobs at the corners.
