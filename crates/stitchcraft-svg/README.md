# stitchcraft-svg

Layer **L3**. Reads SVG documents into the engine's `Design`: `stitchcraft_svg::read(bytes, budget)`
returns the design and warnings about what was left out or simplified.

**Status:** v1 (M3.3) reads paths and the basic shapes, groups and `<switch>`, transforms, the root's
size and viewBox (so positions come out in millimetres), fill and stroke colours with `currentColor`, and
everything that hides an element. A shape's fill is sewn before its stroke, as Ink/Stitch sews them.
Since M4.8 it reads each stroke's width and join (`REQ-SVG-004`), which give a satin column drawn as one
path its width and corners, and Ink/Stitch's design settings in the file's metadata (`src/settings.rs`,
`REQ-SVG-005`), from M8.9 the turn on export among them. Since M13.1 it reads each stroke's cap. With `--auto`, `read_with` marks a shape without
`inkstitch:` attributes as an automatic element (`REQ-AUTO-001`). Its corners are joined as SVG draws
them, and a transform that stretches such a line more one way than the other is named (`REQ-AUTO-005`).
Ink/Stitch's own objects are not stitched (`src/inkstitch.rs`, `REQ-SVG-003`):
- command symbols and the connectors that tie them to objects;
- lines drawn with Inkscape's connector tool;
- guide, anchor-line and pattern helper paths.

Its trim and stop commands set `trim_after` and `stop_after`, under today's names or those from before
its file version 3. Its ignore commands and `ignore_object` setting leave objects and layers out and list
them (`SC-I0805`, `REQ-ASM-004`). Since M8.4 its start, end and target commands give the elements of the
shape they are tied to their hints, at the symbol's place (`REQ-GEN-001`, `REQ-FILL-CIR-008`); the first
connector in the file counts, and a command whose place doesn't read is named and left out
(`SC-W0802`). Since M8.8 its `origin` and `stop_position` commands, wherever they are, give the design its
origin and stop position (`REQ-ASM-005`), at the symbol's place; 2 origins, or 2 stop positions in a design
with a stop, are an error (`SC-E0819`). Ink/Stitch doesn't write a file of them either. Since M10.11 its
guide lines and anchor lines steer the ripple stitches of the shapes in their group, hidden or not, as
Ink/Stitch finds them (`src/document/guides.rs`, `REQ-RIP-012` to `REQ-RIP-014`). Since M10.9 a guide line
also guides the guided fills of its group, the first that isn't a satin column (`REQ-SVG-015`).

Since M8.5 clip paths cut the shapes they clip (`REQ-SVG-011`, `src/document/clip.rs`). The clip path of a
shape, and that of each group round it, is a clip of the shape's elements, which the engine cuts them to
(`REQ-GEN-005`). A clip path is its children's areas together, each by its `clip-rule`, in the user space
of what it clips or in shares of a shape's box. A group's children count, as Inkscape draws them, and a
clip path's own `clip-path` cuts it too. `SC-W0802` names what isn't applied.

Since M10.12 a linear gradient fill's linear gradient is placed as a viewer places it, through the gradients
its `href` names, in user units or in shares of the shape's box, and after its `gradientTransform`, for the
fill to sew its colours (`REQ-SVG-014`, `src/document/gradient.rs`).

Since M8.10 a clone, a `<use>` of an element other than a command's symbol, sews what it shows in its
own place in the document's order (`REQ-SVG-012`, `src/document/clone.rs`). The reader draws its source
again under the use's map and style, a symbol in the viewport the use gives it. Each element it sews is
named after the clone (`svg:clone1/square:fill`). The commands tied to the source go with it, and its own trim,
stop and shortest lengths apply. A fill's angle turns with the clone, unless the clone's `angle` sets it,
and `flip_angle` reverses it (`REQ-SVG-013`). A clone whose `clone` setting is off sews nothing
(`SC-I0805`), and one that shows itself is left out (`SC-W0804`).

Since M8.1 each `inkstitch:*` setting of a shape is a parameter of the elements it makes, by its own name
(`REQ-SVG-009`): an Ink/Stitch file sews with its stitch types, spacings, underlays and locks. The
registry names a setting it doesn't declare (`SC-W0105`), and `SC-W0802` names a group's settings, which
change nothing in Ink/Stitch either. `stroke_first` sews a shape's stroke before its fill (`REQ-SVG-010`).

A file an older Ink/Stitch saved is read as Ink/Stitch updates it (`src/version.rs`, `REQ-SVG-007`).
Before file version 4, for one, a fill's stitches were 3 mm long, and a shape of such a file gets that
length as a parameter. Since M8.3 the reader makes the updates of the shapes' settings too. In a file
before version 3, a zigzag stroke's pull compensation is halved for each side, a satin column starts
and ends where it is drawn, and a start or end command works at its connector's end on its object
(M8.4). In a file before version 4, a fill with `auto_fill` off is a legacy fill. `SC-I0818` counts the shapes
and commands each update changed. A file with Ink/Stitch's content and no version, which Ink/Stitch asks its user about,
and one from a newer Ink/Stitch are read as they are, with `SC-W0802`.

Since M14.1 `font::read` reads an embroidery font in Ink/Stitch's format from the files of its folder
(`src/font/`, `REQ-FONT-002` to `REQ-FONT-007`). It reads the font's `font.json` and licence file, and the
glyph files of each direction. Each glyph is a design of its own, with its box and its file's baseline.
One meter of the budget counts the whole font. `SC-E1101` refuses a font it can't read, and `SC-W1102` to
`SC-I1105` name what it reads otherwise than written, as Ink/Stitch's lettering reads it. The glyph
differential cuts its glyphs with the same code (`font::each_glyph`).

`stitchcraft_svg::lettering` sets a text in such a font (`src/lettering/`, `REQ-FONT-009` to `REQ-FONT-013`). It
chooses a glyph for each character and places the glyphs by the font's advances and kerning and the spacing
asked for. The scale stays within the heights the font sews at. In a font whose `auto_satin` is on, the
engine's routing joins the text's satin columns. The result is a design, which hosts plan as any other.

`stitchcraft_svg::lettering::glyphs` sets a text in a font file (M15.3, `REQ-FONT-039`), each glyph an automatic
element marked `Lettered::Glyph`, with the same spacing, alignment and trims. It is behind the feature
`font-files`, which `stitch` turns on: without it the crate links no font crate, and the plug-ins don't.

`stitchcraft_svg::lettering::sample` makes a font's sample for `stitch font sample` (M15.4, `REQ-FONT-043`,
`REQ-FONT-044`). Lettering itself sets its rows through a `Setter`, and the rows are stacked onto sheets that
fit a hoop. Each glyph is also set alone and planned, to report what it sews as. `OnSheets` chooses the glyphs the
sheets sew, Basic Latin's by default, and the report measures every glyph whichever it is. Its font-file `Setter` is behind the feature `font-files` too.

`stitchcraft_svg::lettering::pictures` puts lettering where a picture's traced text is (`src/lettering/pictures.rs`,
`REQ-AUTO-063` to `REQ-AUTO-066`). In a design read by any reader, what lies wholly inside an element named
`stitch:text` is taken out, and the text is set there as tall as it was. Nothing is taken out before the
lettering is set.

`stitchcraft_svg::lettering::objects` sews a text object under automatic digitizing (`src/lettering/objects.rs`,
`REQ-AUTO-069`, `REQ-AUTO-070`): each line in the host's default embroidery font, 0.7 of its font size tall,
at its anchor. With `auto`, the reader gives a file's `<text>` elements as text objects for a host with
fonts to set (`src/document/typed.rs`, `REQ-SVG-017`). A text object sews every line or none.

From M14.3 lettering follows a path: `src/lettering/along.rs` places each glyph on the path's first subpath
and turns it the way the path runs (`REQ-FONT-015`, `REQ-FONT-016`). `src/lettering/order.rs` adds the
trims that lettering's `trim` setting puts after glyphs. It sorts a multicolour font's colours too (`REQ-FONT-018`,
`REQ-FONT-019`). From M14.8 `src/lettering/pictures/weight.rs` measures how bold letters are, the width of
their strokes over their height, the same way on traced outlines and on a font's satin columns, and the
font that takes the place of traced letters is chosen by it (`REQ-AUTO-080`). From M14.9 the setting
`widen_percent`, StitchCraft's own and 0 by default, widens each satin column of a text by adding to its
pull compensation (`REQ-FONT-024`).

From M13.26 `src/written.rs` writes a design's elements as an SVG file with Ink/Stitch's attributes: what
`stitch expand -o design.svg` writes (`REQ-CLI-025`), and the files of the Ink/Stitch differential
(`stitchcraft_testkit::inkstitch`). The reader reads each element's shape, colour and parameters back as
they were written.

From M13.39 and M13.24 the reader takes the elements named `stitch:keep` out of the design as marks, and
those named `stitch:guide` as guides, never sewn (`src/document/mod.rs`, `REQ-AUTO-104`, `REQ-AUTO-111`).

From M8.15 an automatic element sews what a viewer shows of it (`REQ-SVG-018` to `REQ-SVG-020`, `REQ-SVG-024`,
`REQ-SVG-025`): its dashes (`src/document/dash.rs`), the colour its gradient shows on average
(`src/document/gradient.rs`), the colour it shows over what is beneath it (`src/document/shown.rs`, which also gives colours worked out
a shade apart one thread, `REQ-SVG-026`) and its markers
(`src/document/marker.rs`). For every shape, nested `<svg>` elements, CSS transforms and `transform-origin`
(`src/document/nested.rs`) and the conditions of `<switch>` are read as a viewer set to English reads them
(`REQ-SVG-021` to `REQ-SVG-023`).

Style sheets set properties as in a viewer (`src/sheet.rs`, `REQ-SVG-006`). Their rules with element,
class and id selectors, the ones Illustrator and CorelDRAW write, are read, in the order of CSS's cascade.
One `SC-W0802` names the other selectors and the at-rules.

Design: `docs/src/design/data-model.md` (the `Design`), `docs/src/design/architecture.md#hosts-ports-and-adapters`.

## Invariants

- Contains no stitch logic; only translation.
- Never fails on content: any path data, degenerate arcs included, is read the way SVG viewers draw it
  (`REQ-SVG-002`); the reader is fuzzed nightly (`fuzz/fuzz_targets/read_svg.rs`). Only a file that is not
  SVG at all, or whose size cannot be read, is refused (`SC-E0801`).
- Nothing is dropped silently: `SC-W0802` for SVG features it does not stitch, `SC-W0804` for geometry
  it cannot use, `SC-I0805` for what the file itself asks to leave out, unless a viewer would not show it
  either. Ink/Stitch's command symbols and their connectors are its controls, not drawing, so they are
  left out without a word; a command that is not applied is noted.
- Positions are exact to within a micrometre (`REQ-SVG-001`) and the same on every platform: transforms
  and arcs use `stitchcraft_core::math`, never the platform's trigonometry.
- Work is bounded. A file is at most 64 MiB with its entities expanded (`src/text.rs`) and a million XML
  nodes, and its style sheets have at most a million selectors, declarations and at-rules. Reading
  charges the budget two units per XML node, one in the pass that indexes the file and one in the pass
  that reads it, and the search for Ink/Stitch's file version a unit per node it looks at and per step up
  from an element of its name. Style sheets cost a unit per 8 bytes, and each element a unit per class,
  per rule tested against it and per declaration it takes. A clone costs what it shows each time it shows
  it, and a unit per node it looks at to find out whether it shows itself. Clones nest at most 16 deep, and
  markers with them. Looking for what lies beneath see-through shapes has half of the budget to itself, and
  a drawing that needs more keeps the colours its shapes have over white (`SC-W0802`).
- Parameters round-tripping unchanged through any SVG file is planned (`REQ-PRM-003`, in no step yet). The
  elements `src/written.rs` writes read back with their parameters.

## Dependencies

`stitchcraft-core`, `stitchcraft-params`, `stitchcraft-plan`, `stitchcraft-engine`; `roxmltree` (the XML
tree) and `svgtypes` (SVG's micro-syntaxes), the versions in VectorCraft's lockfile. Only this crate
reads them, but for the engine, which reads a custom lock's path with `svgtypes`' path-data parser
(`cargo xtask layers`). A font's `font.json` is read with `serde_json`, and its glyph names are put in
Unicode's NFC with `unicode-normalization`, the version in VectorCraft's lockfile. With the feature `font-files`,
`stitchcraft-outlines` reads font files for `lettering::glyphs`.
