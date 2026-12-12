# Photos traced into 4 to 10 colours, ours beside a second program

An experiment of 2026-12-12 (see "Experiments before proof" in `AGENTS.md`). It is never merged. The
roadmap rows M13.86 to M13.89 came out of it.

The question was where a second open-source embroidery program, called C here, sews a traced photo better
than we do. Both programs get the same drawing and one script measures both stitch files.

## What is here

- `photos.py` makes the drawings, runs both programs and measures. `sheets.py` draws the pictures.
- `rows-*.tsv` are the measured tables, one row a picture, ours and C side by side.
- The drawings, the stitch files and the pictures are not kept here (`.gitignore`). A stitch file made by
  another program never goes into this repository.

## The pictures

Nine cases from six photos: a cat, a cup, a rocket, a motorcycle, a temple and a flower. They are the
sample pictures that scikit-image and scikit-learn install. Each is 90 mm wide.

Four kinds of drawing:

| Table | Who cut the photo into colours | How the shapes lie |
|---|---|---|
| `rows-flat.tsv` | the script (k-means in Lab) | side by side, grouped by colour |
| `rows-stacked.tsv` | the script | in layers, the commonest colour whole at the bottom |
| `rows-traced-cutout.tsv` | tracer T | side by side |
| `rows-traced-stacked.tsv` | tracer T | in layers |

Tracer T is an open-source tracer (MIT OR Apache-2.0), version 1.0.0, run at its defaults with
`--hierarchical stacked` or `cutout`, `--max-colors N` and `-f 8`.

## Run it

```sh
export STITCH=…/release/stitch   # this branch, built for release
export C_BIN=…                   # C's command line
export TRACER_BIN=…              # tracer T's command line
python3 -I photos.py                  # flat
python3 -I photos.py stacked          # layers
python3 -I photos.py traced stacked   # tracer T, layers
python3 -I photos.py traced cutout    # tracer T, side by side
python3 -I sheets.py [stacked|traced] # pictures of 3 cases each
```

It needs numpy, OpenCV, Pillow, scipy, scikit-image, scikit-learn and Playwright with Chromium.

## The measures

- **Right thread on top.** The share of the picture whose top thread is the colour the drawing paints
  there. Thread is drawn 0.4 mm wide. Each thread counts as the colour its own program printed for it.
- **Bare.** The share of the picture with no thread.
- **Thread changes, moves, travel, thickest.** From `stitch inspect` on each file. C's thread changes come
  from C's own report, because a PES header holds 255 threads at the most and C's files go past it.

## What it found

- Both programs show the right thread equally often, within 2.5 points on every picture.
- Side by side, C sews thinner: 2.8 to 4.1 fills at the thickest spot against our 3.9 to 4.4.
- In layers, C piles thread along the seams between colours: 6.2 to 14.9 fills against our 3.8 to 5.2. C
  sews 19 to 97 % more stitches than we do there.
- On tracer T's layers 7 of our 9 pictures keep 1.0 to 12.8 mm² at 4 fills or more (M13.88).
- We leave fewer jump threads on every picture, 23 to 70 % of what C leaves.
- C sews in the drawing's order. On tracer T's drawings it changes thread 13 to 356 times for 4 to 10
  colours. We change thread 3 to 10 times. C's desktop app has a command that groups colours, which its
  command line does not offer and these runs do not use.
- By default we leave the lowest shape out as the picture's background. On tracer T's drawings that left
  36.5 to 74.7 % of 3 pictures bare (`rows-traced-cutout-default-background.tsv`). Every other table is run
  with `auto_ignore_background=false` (M13.86).
- On the script's layers we thread 3 and 5 times more than once per thread to stay at the limit (M13.87).

## Three mistakes the first run made

1. It guessed each thread's colour from where its stitches lay. That is wrong for a program that sews a
   layer whole. A PES file names only the machine's nearest colours, so the colours now come from what
   each program prints.
2. The flat drawing listed its shapes by size with the colours mixed. C sews in that order, so it changed
   thread at every shape. The shapes are now grouped by colour.
3. It took a third of a picture left bare for a fault of the measure. It was the background rule.
