# stitchcraft-formats

Layer **L2**. Encodes stitch plans into machine files and decodes machine files into plans. PES (v1 header +
PEC block) for Brother and DST for everything else come first.

**Status:** writers since M1, readers since M2. Design: `docs/src/design/formats.md`.

| Module | Purpose |
|---|---|
| `lower` (private) | What every writer needs once: quantize, moves, colour changes, end, command checks; `split` for per-record limits |
| `quantize` | `quantize` (mm → 0.1 mm, half to even), `Units`, `Delta` |
| `pes` | PES v1 container; `pes::pec` the PEC block (header, stitch data, every jump trim-flagged); `pes::thumbnail` the 48 × 38 pictures |
| `dst` | Tajima DST: header, balanced-ternary records, trims as jump sequences |
| `decode` | `decode` (recognises PES, PEC, DST), `Decoded`, and the `Recorder` every reader builds plans with (limits included); `read_back`, at the crate's root, reads a file just written with its plan's threads, and finds a writer's bug (`SC-E0009`) before the command line or an exporter writes the file |
| `pes::read`, `dst::read`, `jef::read` | The readers: literal, bounded, typed errors |
| `label` | Design names as machines show them (16 safe ASCII characters) |
| `error` | `EncodeError`, each mapped to a registered diagnostic code |

## Invariants

- Quantize absolute positions once (round half to even, 0.1 mm); deltas never accumulate error.
- Each writer splits moves beyond its per-record limit evenly and documents how every command is encoded
  (byte tables in the module docs, spec vectors in their tests).
- Never write an empty plan; refuse what does not fit a format's fields instead of truncating it.
- Formats that name threads by palette entries take them from `Palette::assign` (`stitchcraft-plan`), so
  different threads stay different on the machine. What a file makes the machine do that the plan does
  not say comes with it as a note (`Encoded::notes`): DST's cuts before long jumps, and PES threads that
  share a colour.
- Canonical plans (`stitchcraft-testkit::plans`) encode to the golden files in
  `conformance/golden/formats/` byte for byte (`tests/golden.rs`; bless with `STITCHCRAFT_BLESS=1`).
- Readers treat every byte as hostile: lengths and offsets checked, records capped at the stitch budget,
  typed errors (`DecodeError`, `SC-E0603`); every truncation and byte flip of the golden files is tested;
  `indexing_slicing` is denied in this crate. `read_back` reads a file just written whole, up to as many
  records as it has bytes, since a plan within the stitch budget has more records than needle points.
- Writers round each position once (`REQ-FMT-002`): a stitch in the file is within 0.14 mm of the plan's.
- Format facts cite their sources (public descriptions; pystitch output observed as a black box) in the
  module docs and in `NOTICE`.

## Dependencies

`stitchcraft-core`, `stitchcraft-plan`; `thiserror`. Dev: `stitchcraft-testkit`.
