# stitchcraft-cutout

This crate is the subject cut-out of `stitch plan --subject` and `stitch cutout`. It cuts a photo's subject out
before VectorCraft's command line traces it, and the background is left unsewn ([ADR-0019](../../docs/src/design/adr/0019-subject-cut-out-before-tracing.md),
[image to embroidery](../../docs/src/design/image-to-embroidery.md#subject-cut-out)).

## Steps

1. It decodes the picture, a PNG or JPEG file, as its file stores the pixels (`picture`).
2. It finds the subject's box, the one `--subject-box` gives or else the one round the piece of U²-Net-p's
   map above a half with the most of the map in it (`salient`).
3. MobileSAM's encoder takes the picture, and its decoder the box and the points the user marks
   (`segment`, `marks`). Its map is each pixel's alpha.
4. The picture with that alpha, cropped to the box round the pixels of an alpha of 128 or more, is written
   as a PNG file (`cut`).

tract runs the 3 models from their ONNX files, on one thread (`run`). [`cut_out`](src/lib.rs) does every
step but the runs, which it asks of a `Models`. Some tests give it the models' outputs
for the test photos, saved as fixtures. Others give it stand-ins, tiny models with the real ones' inputs and
outputs.

## Invariants

- **Only `stitch` depends on it.** It is a library of the apps' layer (`Class::AppLibrary` in
  `xtask/src/layers.rs`): the library crates of layers L0 to L3 don't run models or read pictures, and
  `image` and `tract-onnx` are allowed here alone. It isn't built for the web.
- **Never crashing.** Every loop over the picture charges the budget (`work`), and every failure is a coded
  diagnostic, `SC-E1202` to `SC-E1205`, or `SC-E0004` when the budget runs out. A cut-out made says what it
  kept, `SC-I1206`.
- **Random operators refused.** A model with a random operator is refused before tract reads it (`SC-E1205`), so that
  `deny.toml`'s exception for `tract-onnx-opl`'s `rand` and `getrandom` stays unused.
- **Files, processes and the environment untouched.** The crate gets the picture as bytes, and the models are
  part of the program.

## The models

The 3 ONNX files are in a package of their own, [`stitchcraft-cutout-models`](../stitchcraft-cutout-models/README.md),
with their pins, their licences and the record of how they were made. `run::Files::built_in` gives them. Only
this crate may depend on that package.

## Features

`models`, on by default, is the cut-out itself: `image`, tract, the 3 models and the steps that use them. Without
it the crate is the marks and the budget, which `stitch`'s grammar reads, so that `stitch` builds without the
cut-out (its `cutout` feature), as the WASI build that makes the golden files does.

## Tests

- `src/**`: each step's cases, and the runner on the stand-ins. One case has tract load the 3 models.
- `tests/photos.rs`: the steps on the owner's 2 photos of her dog, from the models' outputs saved as
  fixtures. Masks checked by hand score them (`REQ-CLI-019`).
- `tests/models.rs`: the models themselves. Its cases are ignored as "models only" outside the models' job
  (`.github/workflows/models.yml`), as they run the models many times. One picture is drawn in code, a red disc on grey
  stripes that touches a blue square, whose masks are exact.

The fixtures are in `conformance/fixtures/cutout/`, each with its row in that folder's index.

## Dependencies

| Crate | Why |
|---|---|
| `stitchcraft-cutout-models` | the models' files |
| `stitchcraft-core` | diagnostics, the budget, deterministic maths |
| `image` (jpeg, png) | decoding the picture and resizing it for the models, and encoding the cut-out |
| `tract-onnx` (no default features) | running the models from their ONNX files |
| `sha2` | the sums a report records of the models a cut-out ran |
