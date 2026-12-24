# stitchcraft-vectorcraft

Layer **L3**. Adapts VectorCraft data into the engine's `Design`. `stitchcraft_vectorcraft::read(bytes,
budget)` reads a `.vectorcraft` document and returns the design and warnings about what was left out or
simplified, as `stitchcraft-svg` does for SVG. For the plug-in, it reads the object VectorCraft's plug-in
ABI v1 passes a live effect as the element the effect's family sews, with its preview level
(`read_effect`), and writes needle points back as the geometry VectorCraft draws (`effect_output`), or why
there are none (`effect_error`). It reads what VectorCraft passes a filter, and writes the objects a filter
gives back (`filter`).

**Status:** M6.1 reads formats 1 to 4, plain or compressed, with or without the data format 4 keeps after
its JSON (`src/container.rs`). It reads layers, groups, paths and compound paths in paint order, and
visibility. Fills and strokes give threads in VectorCraft's colours, CMYK, grey and Lab included
(`src/color.rs`). Strokes keep their width and join. StitchCraft's live effects say how an object sews
(`REQ-VC-004`, `src/document.rs`). The JSON is read into the few fields the adapter uses (`src/wire.rs`).
M6.2 adds what a live effect reads and writes (`src/effect.rs`). It reads paths (`src/geometry.rs`) and
parameter values (`src/values.rs`) with a document's code, and an object sews alike from a file and in
its preview. The plug-in's `preview_level` is kept apart from the element's settings, in a file as in a
live effect (`PREVIEW_LEVEL`). From M6.3 the geometry is written by hand, to a thousandth of a point
(`src/writer.rs`): stitches as lines or as a fill's ribbons, and any segments as ribbons. From M6.16 a
fill's preview is its shape with a gap along each line shown (`effect_solid`, `REQ-VC-024`), and the
plug-ins no longer return ribbons. From M6.4 a
group's or a layer's StitchCraft effects sew each path inside it, as VectorCraft draws them, in the thread
of the paint it draws over the others, which is how a graphic style applied to a group sews (`REQ-VC-006`).
From M6.5 Ink/Stitch's commands can be written in an object's or a layer's name. `stitch:ignore` leaves
it out, and `stitch:start` and `stitch:end` mark where the shape grouped with them starts or ends
(`REQ-VC-009`), which its fills and satin columns do from M8.4 (`REQ-GEN-001`). From M8.8 `stitch:origin`
and `stitch:stop-position`, anywhere, give the design its origin and stop position (`REQ-ASM-005`). From
M10.11 `stitch:guide` and `stitch:anchor` give the ripple stitches grouped with them their guide and anchor
line (`REQ-RIP-012` to `REQ-RIP-014`), and from M10.9 `stitch:guide` gives guided fills their guide too
(`REQ-VC-023`). From M8.7
the first object of a clip group or a clipping layer, its clipping object, cuts what it holds as VectorCraft
clips it (`REQ-VC-017`, `src/document/clip.rs`). Each element made inside keeps a clip of the area of each
clipping object round it, shared with the other elements it cuts. The engine cuts the element to them as it
cuts an SVG file's shapes to their clip paths (`REQ-GEN-005`). Text in a clipping object, or anything else
there the reader can't read, is named and left out of the clip. From M13.1 strokes keep their cap too. With `--auto`, `read_with` marks an object as an
automatic element when neither it nor a group or layer around it has a StitchCraft effect
(`REQ-AUTO-001`). Of such a line sewn across its width, the reader names the alignment and the width
profile VectorCraft draws, which its stitches don't follow (`REQ-AUTO-005`). From M13.7 StitchCraft's Auto
effect (`AUTO`) makes an object automatic without the switch, when it is on the object or on a group or a
layer around it, its parameters the object's settings of the rules. `read_auto_effect` reads the object
its live effect is given as those automatic elements, an area for its fill and a line along its topmost
stroke (`REQ-VC-016`). `effect_drawn` writes stitches as
ribbons for a fill or lines for a stroke, whichever paints the object.
From M6.11 a document's design settings and machine, which StitchCraft's Design Settings filter keeps with
it from VectorCraft 0.16, plan the design: `src/settings.rs` writes that data (`kept_data`) and reads it
back, the settings into the design and the machine into `VectorCraft::machine`, which `machine` reads
alone (`REQ-VC-013`).
From M6.12 `src/filter.rs` reads the selected objects VectorCraft gives a filter, each path as a document's
and the stroke a satin column would follow, and writes the objects StitchCraft's tools give back: paths in
points, paints, strokes and effect records (`REQ-VC-014`, `REQ-VC-015`). What it hands back unchanged, a
paint, a record or an opacity, it writes as the text VectorCraft gave, so VectorCraft keeps it as it was.
What it makes, it keeps as a value until the output is written (`Json`, M6.22), since serde_json parses
each raw value it makes once more.
From M10.12 a linear gradient fill sews the linear gradient of its object's topmost fill, placed by its
`geom` or fitted to the object at its angle as VectorCraft fits it (`REQ-VC-022`, `src/gradient.rs`), and a
filter gives a gradient back as a gradient paint with its `geom`.
`EXTENSIONS` lists the documents' file name extensions, a template's among them, by which `stitch plan`
tells a document from an SVG file. `read_part` is the part of a file the reader reads, which a bug-report
bundle keeps: a plain file's JSON, without the images and other data after it. `plugin_id`, `effect_id`
and `effect_name` are the plug-ins' ids and their live effects', one definition for the plug-in, this
reader and the compatibility gate. `param_text` writes a parameter's value as an element holds it, which
the gate compares settings with. `base64` writes a file's bytes as VectorCraft takes them in JSON: an
exporter's file, and the picture `stitch plan` gives VectorCraft's command line to trace (M13.10).
From M13.24 and M13.39 the reader takes the paths named `stitch:guide` out of the design as its guides, which
automatic areas follow (`REQ-VC-032`), and the objects named `stitch:keep` as marks of the parts to keep
(`REQ-VC-031`), none of them sewn. From M13.25 `src/named.rs` writes each traced shape's name into the
document VectorCraft traced, which `stitch plan picture.png --traced` writes (`REQ-VC-033`),
`src/recoloured.rs` writes other colours into some of its shapes (`REQ-VC-039`), and
`src/document/replaced.rs` names a path whose own Auto effect inside an automatic group replaces the
group's settings (`SC-W0920`, `REQ-VC-034`). From M13.26 `src/expanded.rs` writes an expanded design into
the document it came from, its parts as paths with their effects and the automatic shapes hidden and
locked, which `stitch expand picture.vectorcraft -o expanded.vectorcraft` writes (`REQ-CLI-025`).
From M14.4 `src/document/text.rs` reads a text object with StitchCraft's Lettering effect as lettering in
its embroidery font (`REQ-VC-026`), and from M14.7 one that automatic digitizing reaches without it, in the
default font (`REQ-VC-029`). From M14.5 what lies inside an object named `stitch:text` is set as lettering
(`REQ-VC-028`).
Design: `docs/src/design/vectorcraft-integration.md#reading-vectorcraft-files-stitchcraft-vectorcraft`.
The VectorCraft versions it reads are proven by `docs/src/design/compatibility-gate.md`.

## Invariants

- Depends on VectorCraft only through its documented file format and plug-in JSON, never its crates.
- Contains no stitch logic, only translation.
- Never fails on content it can skip. Kinds of objects, paints and colours it doesn't read are named
  and left out (`SC-W0807`), and so is geometry it can't use (`SC-W0808`). Only a file that is not a
  VectorCraft document, or is too large, is refused (`SC-E0806`). The reader is fuzzed nightly
  (`fuzz/fuzz_targets/read_vectorcraft.rs`).
- What it leaves out is said, with `SC-W0807` and `SC-W0808`, with `SC-I0809` for the layers and guides
  VectorCraft doesn't print, with `SC-I0811` for what a name leaves out, or with `SC-W0812` for a design
  setting or a machine kept with the document that it can't read. Only what VectorCraft draws
  nothing for is left out without a word, and a name on it is not read.
- Positions are points times 25.4/72, and the same on every platform. So are colours, whose Lab
  conversion uses `stitchcraft_core::math`, never the platform's maths.
- Work is bounded: at most 64 MiB of JSON, unpacked, nesting as deep as the JSON reader allows, and the
  budget charged for every object, appearance item, effect, anchor and element, and for each segment of the
  clips each element holds.

## Dependencies

`stitchcraft-core`, `stitchcraft-params`, `stitchcraft-plan`, `stitchcraft-engine`, and `stitchcraft-svg`
for lettering and the font reader, which set a text object that has the Lettering effect, a text object
that automatic digitizing reaches without it (`REQ-VC-029`) and the text
of a path named `stitch:text` (`src/lettering.rs`, an edge inside layer 3 that `xtask/src/layers.rs` lists); `serde` and
`serde_json` (the document's JSON) and `flate2` with its Rust backend (compressed files), which builds
for `wasm32-unknown-unknown`. `cargo xtask layers` keeps `flate2` here and in the test kit.
