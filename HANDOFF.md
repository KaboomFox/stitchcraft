# M13.106: a photo in 8 threads of its own (the proof)

Brief, scripts, numbers and sheets are in the work notes. The experiment's hand-off is on `x/photo-colours`.

## Checked before the code
- 20 flat logos and patches as PNG files, soft and hard edges: the pick for photos harms every one of them. It gives 3 to 8 colours for 2 to 7
  drawn. It breaks small lettering. So a flat drawing must be told from a photo and stay as today.
- A test that tells them apart: a pixel is flat when its 4 neighbours are within 6 levels of it. On 300 pictures of 30 drawings (3 sizes, soft edges,
  JPEG at 90 and 70, transparent) at least 41 % of the pixels are flat and 8 colours hold at least 99.3 % of those. On 250 photos only 1 passes
  both, a bird before a plain sky.
- No `--palette` option exists. A person names threads with `--keep-colour` and `--drop-colour`: the pick is then from the machine's threads.
- `stitch` decodes pictures with its `cutout` feature, on by default. Only the WASI build for the golden files leaves it out, and it can't start VectorCraft.
- VectorCraft's command line isn't on this machine, so its hand-over is covered by a case on the exact commands sent.

## Plan
`apps/stitchcraft-cli/src/photo/`: `sheet` (resampled to 4 px/mm), `drawing` (the test), `pick`, `lay`. `trace::picture` calls it.

## State
Built, with cases, docs and the shot. Port check, the 12 photos sewn and the logos are measured (work notes, `photo-proof-work/`). Left: a clean
`cargo xtask prepush`, delete this file, then the draft pull request (body in the work notes, `pr.md`).
