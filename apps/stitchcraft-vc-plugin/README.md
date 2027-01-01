# stitchcraft-vc-plugin

StitchCraft's plug-ins for VectorCraft, built as WebAssembly modules for VectorCraft's sandboxed plug-in
ABI v1 (no imports; JSON in linear memory).

**Status:** one live effect for each stitch family, from M6.2: *StitchCraft Stroke*, *StitchCraft Satin*
and *StitchCraft Fill*. Each sews the object it is applied to, with the parameters set in its dialog, and
shows as much of the stitches as VectorCraft lets a live effect spend on, in place of the object's art
(M6.3, `src/preview.rs`). A stroke and a satin column show their stitches, and a fill its rows; the
outline shows when they cost too much, and the dialog's `preview_level` picks a level. VectorCraft's own
commands are the tools, and its Graphic Styles keep the effects' settings as presets (M6.4,
`docs/src/user/how-to/vectorcraft-columns-and-presets.md`). From VectorCraft 0.14 a stroke or a satin effect
follows its object's stroke, so a satin column drawn as one path and a zigzag stroke show their stitches as
wide as it (M6.8, `REQ-VC-010`). From M6.9, 2 exporters too, *PES embroidery (StitchCraft)* and *DST
embroidery (StitchCraft)*, which write the file `stitch export` writes from VectorCraft 0.14's File ›
Export › Export As (`src/export.rs`, `REQ-VC-011`). From M6.10 the dialogs label each parameter, with its
unit, help and help page, in the registry's groups as sections, and show it only for the methods it
applies to (`src/dialog.rs`, `REQ-VC-012`). VectorCraft reads those keys from 0.14, and older releases
ignore them. From M6.11 a filter, *StitchCraft Design Settings*, keeps the design settings and the machine
with the document as VectorCraft 0.16 keeps a filter's data, and the exporters plan for the machine kept
(`src/settings.rs`, `REQ-VC-013`). An older VectorCraft would drop that data, and there the filter
declines with `SC-E0813`. From M6.12 2 more filters are the tools. *StitchCraft Stroke to Satin* makes
each selected line into a satin column drawn with its rails and rungs, which sews as the line did, a heavy
filter of VectorCraft 0.17 (`src/stroke_to_satin.rs`, `REQ-VC-014`). *StitchCraft Test Sheet* draws a test
sheet into the document from 0.16, each object with its effect (`src/testsheet.rs`, `REQ-VC-015`). From
M13.7 a fourth live effect, *StitchCraft Auto*, makes the object, or each path inside the group, a shape
whose stitches StitchCraft chooses by its width, with the settings of automatic digitizing's rules in its
dialog, and previews the stitches it chooses for each path on its own (`REQ-VC-016`). The Test Sheet
filter draws the TS-13 sheets with it. From M10.4 a heavy filter, *StitchCraft Auto-Route Satin Columns*,
replaces the selected satin columns, and the strokes among them, with one route through them, as
Ink/Stitch's tool of that name does, its dialog Ink/Stitch's options (`src/route_satins.rs`, `REQ-VC-018`).
Paths named `stitch:route-start` and `stitch:route-end` selected with them mark the route's ends
(`REQ-VC-019`). From M10.13 another, *StitchCraft Auto-Route Running Stitch*, replaces the selected running
stitches with one route as Ink/Stitch's tool of that name does, through the same run
(`src/route_runs.rs`, `REQ-VC-020`). From M10.7 *StitchCraft Tartan*, a filter of VectorCraft 0.15, sets the
selected paths' tartan fills' sett from a code of its stripes, which the fill dialog then shows as text from
VectorCraft 0.14 (`src/tartan.rs`, `REQ-VC-021`). From M6.16 a fill's preview is its shape with a gap along
each row, which VectorCraft paints solid, and the cases measure how much of the shape it covers
(`src/preview/coverage.rs`, `REQ-VC-024`). From M14.4 *StitchCraft Lettering*, a live effect for text
objects, keeps the embroidery font a text sews in and lettering's settings, which the exporters read with
the document (`src/lettering.rs`, `REQ-VC-027`). The exporters are built with the fonts they sew texts in
(`src/fonts.rs`, `REQ-FONT-021`, and [Fonts](#fonts) below).
From M17.10 *StitchCraft Letters*, a generator, draws words typed in its dialog as the objects they sew as (`src/letters.rs`, `REQ-VC-049`). Its
fonts are packed by the build script, so that a name is drawn within what VectorCraft gives a generator.
From M17.9 *StitchCraft Patch Border*, a heavy filter, draws a satin border round the selection (`src/patch_border.rs`, `REQ-VC-046`).
Without a feature the module is M0.6's *hello* effect, which returns the object's geometry unchanged. The
contract tests measure the host's costs with it (`docs/src/design/vectorcraft-integration.md`).

## Build

```sh
rustup target add wasm32-unknown-unknown
cargo build -p stitchcraft-vc-plugin --release --target wasm32-unknown-unknown --features fill
# target/wasm32-unknown-unknown/release/stitchcraft_vc_plugin.wasm, the StitchCraft Fill plug-in
```

The feature is the family, `stroke`, `satin` or `fill`, `auto` for the Auto effect, the machine format, `pes`
`dst`, `jef`, `exp` or `vp3`, or the filter, `settings`, `stroke-to-satin`, `testsheet`, `route-satins`, `route-runs`, `patch-border`, `satin-tools` or `tartan`.
`lettering` is the effect that keeps a text object's embroidery font, and `letters` the generator that draws words as satin objects.
Without one, the build is *hello*. Each build writes the same file, so copy it before building the next.
`cargo xtask compat contract --ref <tag>` builds every module into `target/compat/plugins/` and loads them into
VectorCraft's host.

In VectorCraft: **Object › Plug-ins › Install Plug-in…** (or `File › Open` the `.wasm`), then
**Effect › Plug-ins › StitchCraft Fill**, **File › Export › Export As** with an exporter, or a filter under
**Object › Plug-ins**. VectorCraft installs Stroke to Satin, a heavy filter, only once the user allows it:
from Install Plug-in…, not from the Additional Plug-ins Folder.

## Invariants

- `src/abi.rs` is the **only** place in StitchCraft allowed to use `unsafe` (raw pointers across the ABI);
  every block carries a `// SAFETY:` comment, checked by `cargo xtask unsafe-audit`. Everything else is
  safe Rust tested natively, and every module contains all of it. The feature only picks what
  `vc_manifest` and `vc_run` serve (`MODULE`).
- Plug-in ids come from one function, `plugin_id`. The VectorCraft adapter owns it, with the effect ids
  documents record, as it reads those records, and the plug-in re-exports it.
- Manifests are made from the parameter registry and satisfy VectorCraft's rules (validated by tests,
  `REQ-VC-002`). A record of a manifest's defaults sews as an element without settings.
- What a dialog shows comes from the registry too, and never changes what sews: VectorCraft gives the
  plug-in the value of a row it hides. Each help page is a page of the book, which
  `cargo xtask docs --check` finds (`REQ-VC-012`).
- Contains no engine logic: the VectorCraft adapter reads the object and writes the stitches, and the
  engine sews it. An exporter calls the reader, the engine and the format writer as `stitch export` does,
  with its budget, and Level B of the compatibility gate checks that the files are the same.
- A live effect never makes an object vanish. When it can't show stitches, VectorCraft draws the object as
  it is, with the reason as the plug-in's last error. A filter returns each object it is given, since
  VectorCraft deletes one a filter leaves out. It declines with a coded diagnostic rather than change part
  of a selection.
- The design settings are read and written in one place, `stitchcraft_vectorcraft::settings`, by the
  names, labels and help of `stitchcraft_engine::design::SETTINGS`, which the SVG adapter reads
  Ink/Stitch's with.
- A preview spends at most what VectorCraft allows (`REQ-VC-003`). The plug-in prices the engine's work in
  instructions, with numbers the contract tests measure, and the engine stops before VectorCraft would. A
  fill's exact preview, which the user picks, is the exception, and VectorCraft bounds it. Stroke to Satin
  prices its work against a heavy filter's budget the same way.
- The tools' objects sew as what they stand for. A column made by Stroke to Satin sews as its line did,
  and Test Sheet's objects sew as the sheet's design does, moved to where they are drawn. Each setting is
  stored in its effect's record as the value its dialog row takes.

## Fonts

A text object with the Lettering effect sews in an embroidery font, and a plug-in can't read files. So the
exporters are built with their fonts in them: `build.rs` builds in those `built-in-fonts.txt` lists, from the folder the
build option `STITCHCRAFT_FONTS_DIR` names, and none without it
([fonts built into the plug-ins](../../docs/src/design/fonts.md#fonts-built-into-the-plug-ins)):

```sh
STITCHCRAFT_FONTS_DIR=/path/to/fonts cargo build -p stitchcraft-vc-plugin --release \
  --target wasm32-unknown-unknown --features pes
```

No font file is in this repository. A font joins the list only under the SIL Open Font License or CC0, and
whoever publishes a module publishes each font's licence file beside it, as `web/build.py` does.

## Dependencies

`serde` and `serde_json` (the ABI's JSON), `stitchcraft-params` and `stitchcraft-engine` (the registry, and
the sewing), `stitchcraft-plan` (the machine profiles and formats), `stitchcraft-core` (diagnostics and the
budget), `stitchcraft-formats` (the exporters' files) and `stitchcraft-vectorcraft` (`plugin_id`, what a
live effect reads and writes, and the documents an exporter reads), `stitchcraft-svg` (lettering's settings,
for the Lettering effect's dialog, and the font reader, for the fonts built in) and `stitchcraft-render` (the
picture of the file an exporter returns with it).
