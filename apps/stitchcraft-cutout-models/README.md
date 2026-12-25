# stitchcraft-cutout-models

This crate holds the 3 models of the [subject cut-out](../stitchcraft-cutout/README.md), as the bytes of their
ONNX files. They are built into `stitch`, so nobody has to download them
([ADR-0019](../../docs/src/design/adr/0019-subject-cut-out-before-tracing.md)).

| File | Model | Made |
|---|---|---|
| `u2netp.onnx` | U²-Net-p (Apache-2.0) | rembg's ONNX conversion of its author's checkpoint, as rembg publishes it |
| `mobilesam-encoder.onnx` | MobileSAM's image encoder (Apache-2.0) | exported from its authors' checkpoint by [`models/export.py`](models/export.py) |
| `mobilesam-decoder.onnx` | MobileSAM's prompt encoder and mask decoder (Apache-2.0) | the same |

## Invariants

- **The files are the pinned ones.** [`models/models.toml`](models/models.toml) has each file's size and
  SHA-256, and a test compares them. They are the files of StitchCraft's release `cutout-models-1`.
- **Only the cut-out brings them in.** `stitchcraft-cutout` alone may depend on this crate
  (`cargo xtask layers`), and does so under its `models` feature. The WASI build of `stitch`, the browser demo
  and the VectorCraft plug-ins don't have them.
- **Data alone.** The crate has 3 statics and no code.
- **The licences stay with the files.** `models/` has the authors' licences and
  [`NOTICE.txt`](models/NOTICE.txt). A packaged `stitch` has to be given out with them.

## Change a model

Git keeps every version of a file, and each new one adds its size to every clone. Change one only for a better
cut-out.

1. Make the file, with `export.py` for MobileSAM's, and put it in `models/`.
2. Change its size and SHA-256 in `models.toml`, and what it was made from. Bring `NOTICE.txt` and the record
   [`EXPORT.md`](models/EXPORT.md) up to date.
3. Save the models' outputs again, which the cases of the later steps read:
   `STITCHCRAFT_CUTOUT_BLESS=1 cargo test -p stitchcraft-cutout --test models -- --ignored`.

The workflow `.github/workflows/models.yml` then exports MobileSAM's 2 files again from the authors' checkpoint
and fetches U²-Net-p from rembg's release, and compares the committed files with them.

## Dependencies

None. Its tests read the pins with `toml` and the sums with `sha2`.
