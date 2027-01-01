# Image to embroidery

<!-- implements: crates/stitchcraft-engine/src/auto/**, crates/stitchcraft-engine/src/normalize/stretch.rs, crates/stitchcraft-engine/src/moves.rs, crates/stitchcraft-engine/src/loose.rs, crates/stitchcraft-engine/src/loose/**, crates/stitchcraft-engine/src/moves/**, crates/stitchcraft-engine/src/stops.rs, crates/stitchcraft-engine/src/stops/**, crates/stitchcraft-plan/src/thickness/**, apps/stitchcraft-cli/src/commands/palette.rs, apps/stitchcraft-cli/src/trace.rs, apps/stitchcraft-cli/src/photo.rs, apps/stitchcraft-cli/src/photo/**, crates/stitchcraft-plan/src/palette/words.rs, apps/stitchcraft-cutout/src/**, apps/stitchcraft-cutout-models/src/lib.rs, apps/stitchcraft-cli/src/subject.rs, apps/stitchcraft-cli/src/subject/**, apps/stitchcraft-cli/src/commands/cutout.rs, apps/stitchcraft-cli/src/commands/expand.rs, crates/stitchcraft-svg/src/lettering/pictures.rs, crates/stitchcraft-svg/src/lettering/pictures/**, apps/stitchcraft-cli/src/text.rs, apps/stitchcraft-cli/src/keep.rs, crates/stitchcraft-engine/src/design/mark.rs, crates/stitchcraft-engine/src/design/mark/**, crates/stitchcraft-engine/src/names.rs, crates/stitchcraft-engine/src/names/** -->

Automatic digitizing makes a design that sews well from a picture of flat colours, such as a logo, clip
art or a drawing, once it is traced into shapes. Settings on the shapes are optional. StitchCraft chooses
the stitches of each shape from its geometry at the size it sews. A colour drawn under others sews what shows of
it, and neighbouring shapes overlap where they meet. Specks and the background are left out, and the
sewing is ordered for few colour changes and short jumps. Milestone M13 of the [roadmap](../plan/roadmap.md)
builds it. Photographs sewn in blended colours need another technique, outside the roadmap.

This page is long, since it keeps what each step measured beside the rule it chose. Read it by its headings:

- To use automatic digitizing, read the [user's page](../user/stitches/automatic.md) instead.
- A section says first what the code does. The parts headed "measured", "today" or "the numbers" record the
  step that built the rule, and "today" in them means the code before that step.
- By default the narrow parts of an area sew as rows of fill
  ([narrow parts sew as rows](#narrow-parts-sew-as-rows)). What this page says of an area's satin columns and
  running lines holds with `auto_narrow_rows` off, and for lines drawn as strokes where it names them.

## The flow

A picture becomes a machine file in 2 steps:

1. In VectorCraft, place the picture, scale it to the size it will sew, and trace it with Object › Image
   Trace › Make.
2. Run `stitch export picture.vectorcraft -o picture.pes --preview picture.png`.

With VectorCraft installed, `stitch export picture.png -o picture.pes` takes both steps itself
([below](#pictures-from-the-command-line)).

An Image Trace object is a group of the traced paths, with the source image hidden beside them
(`imageTrace.make` in VectorCraft's `crates/engine`, `main` at `0842941`). `stitch export` already reads
those paths, and Expand is optional. Each shape sews as this page describes. That is the default for
VectorCraft documents since M13.8, and an SVG file needs `--auto`
([below](#automatic-digitizing-by-default)). With `--no-auto` each sews as Ink/Stitch sews an SVG
shape: every area as a tatami fill and every line as a running stitch, in paint order.

VectorCraft's exporter plug-ins ([P1](rfc-vectorcraft-abi-v2.md#p1-exporter-plug-ins), 0.14) move the second
step into VectorCraft, as File › Export › Export As › PES, which StitchCraft's formats are exporters for since
M6.9. Their option **Digitize automatically** is on by default. StitchCraft's Auto effect on the traced group
(M13.7) keeps the rules' settings in the document, and previews each path's stitches.

An SVG file traced elsewhere, such as by Inkscape's Trace Bitmap, sews the same way with
`stitch plan picture.svg --auto`. Without the switch, an SVG file's shapes sew as Ink/Stitch sews them,
since the file may be one of Ink/Stitch's.

## What VectorCraft does and what StitchCraft does

The 2 programs split the work. VectorCraft's Image Trace (its `crates/trace`) already does what a picture
needs before it is embroidered:

- Its colour modes reduce the picture to a few flat colours. Its Document Library palette traces with a
  swatch library's colours exactly.
- Its Noise setting leaves out areas smaller than a number of pixels, and Ignore White leaves out white
  areas.
- Its Abutting method traces each colour's areas as paths that share their edges with their neighbours.
- Create Strokes traces lines up to its Stroke width as stroked centre lines.
- The paths are smooth curves over the steps of the pixels.

StitchCraft links none of VectorCraft's crates ([integration](vectorcraft-integration.md)), and a tracer of
its own would repeat VectorCraft's. StitchCraft does the embroidery. It chooses the stitches of each shape,
the overlaps between shapes and the order they sew in.

`stitch palette` (M13.7) writes a machine profile's thread palette as a GIMP palette file (`.gpl`).
VectorCraft loads that file as a swatch library (Window › Swatch Libraries › Other Library…), and Image
Trace's Document Library palette then traces the picture in the threads' colours.

## Automatic elements

An automatic element is a shape whose stitches StitchCraft chooses. The readers make one of:

- each object of a VectorCraft document that has no StitchCraft effect, unless `--no-auto` is given;
- each path with the StitchCraft Auto effect, on the path itself or on a group or a layer around it, with
  or without `--no-auto` (M13.7, `REQ-VC-016`). A path nearer to a StitchCraft stitch effect, its own or a
  group's, sews as that says. The effect's parameters are the shape's settings of the rules
  ([below](#settings)). A stitch effect says how an object sews, so an Auto effect beside one isn't used,
  and `SC-W0807` says so;
- each SVG element without `inkstitch:` settings, with `--auto`.

An element with settings is not digitized automatically, whether or not the switch is given: it sews as
its settings say, as far as its reader reads them. So a picture can be digitized automatically and one of
its shapes then set by hand. A shape's fill gives its area and its stroke gives its line, each with its
thread, width, join and cap, as for any element. A trim or a stop that an Ink/Stitch command asks for is
not a setting of the stitches, and an automatic element keeps it. An element sewn as several elements
keeps it for the last of them. Start and end positions, from Ink/Stitch's commands or VectorCraft's
markers, and a target point, are not kept: automatic digitizing places where its parts start and end, and
the readers say the commands and markers aren't used (`REQ-GEN-001`). The elements it makes have none. An
automatic element's clip paths are applied before it is digitized, where an ordinary element's are
applied as it is generated: the shape digitized is what its clips leave of it, and its columns follow
what shows (`REQ-GEN-005`, `auto/clips.rs`). A line's cut end takes the line's cap. A shape wholly
outside its clips is left out (`SC-W0013`).

The readers mark the element (`Element::automatic`), and they read the switch from `Reading`, which every
host takes. Before anything is generated, the engine turns each automatic element into ordinary elements
whose settings say what to sew (`stitchcraft_engine::auto`). The generators, the assembly and every host
then treat them as shapes set by hand. `SC-I0901` counts the shapes digitized, by the stitches they sew
as. An automatic line sewn across its width follows the drawing, and the reader names what the drawing
draws across the line that its stitches don't follow (`REQ-AUTO-005`). Of a VectorCraft document, that is
the line's alignment inside or outside a closed path and its width profile (`SC-W0807`). Of an SVG file,
it is transforms that stretch the line more one way than the other (`SC-W0802`). Under such transforms a
viewer draws it wider one way, and its stitches are as wide as the transforms stretch it on average. Its caps are
followed (below), and so are its corners, joined as the drawing joins them. An SVG join that is not set
is SVG's miter, limited by `stroke-miterlimit`, where Ink/Stitch reads a miter limited at 5.

Digitizing doesn't add an error of its own (`REQ-AUTO-006`). A part that its width's stitches cannot sew
is sewn otherwise, or left out with a warning, and a shape that paints nothing sews as it would without
the switch. One odd shape among hundreds never keeps a design from being written.

### Automatic digitizing by default

M13.8 makes a VectorCraft document digitized automatically without a switch. The step comes before
MC-8's sew-out, as the owner chose on 2026-11-21, and the sew-out then confirms or corrects the default
rather than waiting for it. A VectorCraft document is drawn to be embroidered. An SVG file may be one of Ink/Stitch's,
so it keeps its reading, and `--auto` asks for automatic digitizing there.

**One reading.** Without a switch, `stitch plan` reads a document as `--auto` reads it, and writes the
same machine file byte for byte, with the same diagnostics (`REQ-AUTO-163`). So the cap at the end of
planning and the warning of how thick a design sews hold under the default as they do with `--auto`. One
constant of the VectorCraft adapter, `stitchcraft_vectorcraft::AUTO_BY_DEFAULT`, is the default.
`Reading::default()` stays plain, and each host passes the reading it wants. The command line resolves its
switches in one place, `ReadingArgs::reading`, which `stitch plan`, `stitch bug-report` and `stitch expand`
call with the kind of design. The exporters' option takes the constant as its default, in the manifest and
for a host that passes no `auto`. Level B of the compatibility gate reads a document as `ReadingArgs`
reads it without a switch, and the docs pictures keep the reading each shot names.

**What doesn't change** (`REQ-AUTO-164`). The default digitizes the shapes `--auto` digitizes: an object with
no StitchCraft effect of its own and none on a group or a layer around it. The reader already leaves an
object a Fill, Satin or Stroke effect reaches to that effect (`stitchcraft_vectorcraft::document`), so a
shape set by hand sews as it was set. Every part of an expanded design has its effect and `digitized_as`,
so an expanded design is never digitized again. The Auto effect makes a shape automatic with or without
the default. Markers grouped with a shape the default digitizes are said unused (`SC-W0807`), as with
`--auto`. A text object without effects becomes lettering, as with `--auto`.

**The notice** (`REQ-AUTO-165`). One line, `SC-I0924`, says how many shapes without StitchCraft effects
the default digitized and how many are set by hand, with effects or with markers, and that `--no-auto` sews them as drawn. It
isn't said when `--auto` is given, or when no shape is digitized by default. The VectorCraft reader counts
the elements that are automatic only because the reading asked (`VectorCraft::by_default`): an element an
Auto effect reaches is automatic by the effect, and isn't counted. `stitch plan` says the notice first. A
picture is always digitized automatically, so its run has no notice. A bug-report bundle has none either.
The exporters' option shows in their dialog, and the exporters don't repeat it. Of the traced badge
with a Fill effect on one of its 4 shapes, the case of `REQ-AUTO-165`, `stitch plan` says:

```text
info SC-I0924: 3 shapes without StitchCraft effects are digitized automatically, as a VectorCraft document is by default, and 1 shape is set by hand: plan it with --no-auto to sew them as drawn.
```

**Markers** (`REQ-AUTO-166`). Under the default, a `stitch:start` or `stitch:end` marker grouped with a
shape without StitchCraft effects sets that shape by hand, as the owner chose on 2026-11-21. The shape isn't
digitized automatically. It sews as drawn from where its markers say, as with `--no-auto`. No `SC-W0807`
is said of its markers. With `--auto` the person asks for automatic digitizing of every shape without
settings. Then the shape is automatic and its marker is unused (`SC-W0807`). The Auto effect makes it
automatic too. The field `Reading::marked_as_drawn` holds the rule. The command line sets it with
the default, the exporters with their option on, and a bug-report bundle records it. One function decides
it, `by_paints` in `stitchcraft_vectorcraft::document`.

**The opt-out.** `--no-auto` sews the shapes without effects as drawn: every area a tatami fill and every
line a running stitch, in paint order (`REQ-CLI-026`). It is refused beside `--auto`, with a picture, which
is traced to be digitized automatically, and with `stitch expand`. The exporters' Digitize automatically
option is on by default, and off it is `--no-auto` (`REQ-VC-036`). A bug-report bundle records `auto` when
its run digitized automatically, so a bundle from before the default, which has no `auto`, replays plain
(`REQ-CLI-027`). A document has no setting of its own for it: a shape a person wants sewn as drawn takes
a StitchCraft Fill or Stroke effect.

**What changes, measured** on `main` at `ae75d386`, and the same on `211b2784` and on M13.8's own code, with
the reference machine, `--no-auto` against the default. The reader fixtures, larger than any hoop, were measured on a hoop of 1 m.

| Document | Shapes, automatic | Stitches | Thread changes | Jumps | Thickest, fills | At 3 fills, mm² | Above the cap, mm² |
|---|---|---|---|---|---|---|---|
| `patch`, `round-patch` | 0 of 5, 0 of 3 | unchanged | unchanged | unchanged | unchanged | unchanged | unchanged |
| `traced-badge` | 4 of 4 | 26,125 → 8,748 | 3 → 2 | 4 → 3 | 4.15 → 2.89 | 0 → 0 | 0 → 0 |
| `traced-pear` | 6 of 6 | 14,059 → 4,628 | 3 → 2 | 6 → 5 | 5.17 → 3.99 | 4.8 → 10.5 | 2.2 → 4.5 |
| `drawing-format1`, `drawing-format4` | 4 of 4 | 2,094 → 2,016 | 3 → 3 | 4 → 6 | 2.74 → 3.85 | 0 → 19.8 | 0 → 10.0 |
| `effects` | 2 of 9 | 2,171 → 2,177 | 6 → 6 | 7 → 9 | 4.25 → 3.97 | 21.2 → 17.2 | 6.2 → 2.5 |
| `features` | 12 of 12 | 3,423 → 3,696 | 8 → 3 | 12 → 22 | 3.78 → 2.91 | 0 → 0 | 0 → 0 |
| `ribbons-format1`, `ribbons-format4` | 1 of 1 | 269,405 → 230,043 | 0 → 0 | 1 → 1 | 3.26 → 1.98 | 0 → 0 | 0 → 0 |
| `traced-dog-on-turf-6` | 97 of 97 | 10,153 → 9,530 | 5 → 8 | 66 → 69 | 5.22 → 3.87 | 60.0 → 54.2 | 27.2 → 12.8 |
| `traced-dog-on-turf-9` | 115 of 115 | 10,880 → 10,100 | 8 → 12 | 87 → 75 | 5.68 → 3.97 | 74.5 → 63.8 | 44.2 → 9.0 |
| `traced-dog-running-6` | 83 of 83 | 10,885 → 10,630 | 5 → 8 | 59 → 58 | 5.26 → 3.92 | 59.5 → 53.5 | 28.8 → 11.8 |
| `traced-dog-running-9` | 107 of 107 | 12,165 → 11,779 | 8 → 11 | 76 → 76 | 5.38 → 3.98 | 79.0 → 94.0 | 41.0 → 36.5 |

Every traced document's thickest spot falls from over the warning's 4 fills, 4.15 to 5.68, to under it,
2.89 to 3.98. The badge and the pear sew a third of the stitches, since the default leaves their background
out (`SC-W0906`) where the plain reading fills it. The dogs sew a few hundred fewer stitches in 3 or 4
more thread changes, and the running dog in 9 threads has more area at 3 fills, 94 mm² against 79, as the
pear has, 10.5 against 4.8. On the drawn shapes of `drawing-format1` the default sews thicker. A stroke
round a fill becomes a satin column on the fill's edge, and the cap thins no column's top stitches
(`REQ-AUTO-112`), so 10 mm² stay above the cap and under the warning. M13.8 doesn't change a rule for it. The cost is
known, and MC-8's sew-out weighs it ([machine testing](../plan/machine-testing.md)). Planning takes about 10 times as
long, 2.3 s against 0.2 s for the dogs in a debug build at optimization level 1. `ribbons` sews too
many stitches for a PES file either way (`SC-E0602`), as a reader fixture may.

## Which stitch a shape gets

Automatic digitizing chooses the stitches of each part of a shape from the part's geometry alone, by the
first rule of one table that the part matches (M13.21, `REQ-AUTO-030`). The picture's subject
is no input of a rule, and a flower and a dog go by the same table. A part is a connected piece of what
shows of an area, once the layers are flattened and the specks are merged ([Neighbours](#neighbours)).

Width alone chose the stitch before. A blob as wide as a satin column then sewed as a column bent into its
corners, and a ragged patch of a traced photo as several columns that fan where they meet. On the traced
running dog, 62 of 107 shapes sewed so.

### The measures

- **Widest.** The diameter of the largest circle that fits inside the part. The rules use one fact about it, whether a
  circle as wide as a bound fits.
- **Width.** The diameter of the circles that fit inside the part centred on its centre lines, averaged
  along them ([width along the line](algorithms/centre-lines.md#width-along-the-line)).
- **Slenderness.** The part's area divided by its width squared, which says how long it is for its width. A
  rectangle 3 by 9 mm measures 3, a disc 0.8, and a letter drawn with an even stroke 6 or more.
- **Unevenness.** How much the width varies along the lines: its standard deviation divided by the width.
  The letters of a drawn patch measure 0.11 to 0.23, and the ragged patches of 4 traced photos 0.39 to
  0.52 at the median.
- **Lines.** How many centre lines the part has. A part of one line has no branch.
- **Reach.** How far the part lies from one of its centre lines on both sides of the line, in radii of the
  widest circle that fits inside it centred on its lines. A column has 2 rails, the part's outline on either
  side of its line. Each rail is measured by its farthest corner beside the line, and a column by the
  nearer of its rails. A part measures what its farthest column does. However its width tapers, a column
  measures 1, and a star measures 1.6 to 2.6.

### The rules

The [rules' table](../user/reference/auto-rules.md) is generated from the code's own
(`stitchcraft_engine::auto::rules::RULES`), with each bound's default, so that the table, the notice a
shape gives and the tests at each bound can't drift apart. The rules are tried in this order. First a shape whose
setting names a stitch sews so. Then a speck merges into a neighbour and a line runs. A ragged thin line has
merged into its neighbour before the rules are tried ([Neighbours](#neighbours)). A wide part sews as a
split satin column once a person raises the widest split satin column ([Wide columns](#wide-columns)).
Areas are filled next,
with compact parts and uneven parts after them, and then a part with arms. Any other part sews as satin
columns, unless its columns are refused.
One function compares every bound (`auto::rules::choose`), a length to the micrometre and a ratio to its
third decimal. A width written in another unit that converts to a bound give or take a rounding error,
such as 7 mm in CSS pixels, is that bound.

**A compact part is filled** (`REQ-AUTO-031`) because a blob has no way to run. Its centre line is what its
corners leave of its middle, so a column along that line sews stitches of unlike lengths round a point. A
fill sews rows across the blob at the design's angle. On a part under 7 mm wide a row is a stitch or 2.
The fill then looks like a satin column without the fan. A dot is the smallest compact part.

**An uneven part is filled** (`REQ-AUTO-032`) for what its columns would do: a part of several lines sews a column along each, and
the columns meet at its junctions. Where the strokes are even, as a letter's are, the columns meet cleanly.
Where the width swells and shrinks, each column fans at its ends and the outline sews scalloped. A part of
one line is held to its evenness once it is 4 mm wide somewhere, and is then filled whole, with no piece
leaving the fill: a leaf sews as one fill with its outline. A narrower one, a ray or a tapering
stroke, narrows smoothly, and one satin column sews it well
([shapes whose width swells and tapers](#shapes-whose-width-swells-and-tapers)). A piece of an uneven part that is narrower than the narrowest satin stroke leaves the
fill, cut as a narrow part of a broad one is ([Shapes in parts](#stitch-types-by-width)), and sews as a line.
The measure is of the whole part, so a letter of a thick and a thin stroke is uneven too, though each
stroke is even. A design drawn in such strokes turns the rule off, which the `logo` style does.

**A part with arms is filled** (`REQ-AUTO-050`, M13.27). A star of 4 points 5 mm across has 2 axes, and
its centre lines keep one of them. The points of the other axis are short for the star's middle, so they
are left out of the lines as bumps, as the corner of a sharp turn is
([centre lines](algorithms/centre-lines.md#strips-junctions-and-ends)). Such a star counted
one line, 0.97 mm wide and 7.5 times as slender, which is neither compact nor uneven. It sewed as one satin
column from point to point, with its 2 other points as bumps on the column's sides. This measure tells
such a part from a column. The points left out lie on both rails, far from the line. A column's rails lie
no farther from its line than the radius of its widest circle. A part that measures more than 1.4 is
filled. The corner of a sharp turn lies on one rail only. A letter V measures under 1, and keeps its
columns. The rule comes after the uneven one, so a part that was filled before is filled by the same rule as before,
and only columns moved.

2 other measures were tried first. Counting the points left out as centre lines makes a star uneven, but a
letter V 4 mm tall varies by 0.29 of its width, 0.01 under that rule's bound. Measured on one side alone,
or as the longest stitch for the line's length, a sharp corner counts as a star's point does. The
rule has 2 limits. A star of 3 points measures 0.87, since its third point lies on one rail as a corner
does, and stays a column. A star nowhere wider than the narrowest satin stroke is a line before its
columns are looked for.

**Holes** (`REQ-AUTO-033`). A part that is filled is filled whole under the areas that fill its holes, and
they sew on it ([Layers](#neighbours)). A dog's nose sews as one fill with the nostrils on it, where it sewed
as 4 columns round them. A hole that nothing fills is left open, and a part sewn as columns keeps its holes,
as a ring or a letter's counter does.

**What leaves a fill** (`REQ-AUTO-034`). A piece of an area leaves the fill only where it is narrower than
the narrowest piece of a fill, and only when the rules make it a line or a column. A balloon's string
leaves the balloon, and a wing 6 mm wide stays in the fill.

**Refused columns** (`REQ-AUTO-035`). A satin stitch longer than the widest satin column lies loose, and a
column no wider than that on average still sews one where its rails part, at a corner or round a bend. A
column's longest stitch lies between the 2 points as far along its rails, as shares of their lengths from
one rung to the next, at a corner of either rail. A part with a column that would sew a longer one is
filled, unless it is wide ([Wide columns](#wide-columns)), and `SC-I0902` gives the stitch's length. The widest satin column is the longest satin stitch a
machine sews well, so a shape may set it lower and never higher. It is the same for every machine profile,
for the reason [wide columns](#wide-columns) gives. A glyph of a font file has its refused part cut at its corners
into columns ([glyphs digitized](fonts.md#glyphs-digitized)), unless its pieces would still crowd ([a part kept whole](fonts.md#a-part-kept-whole)). For the counts M15's steps are measured by, the
engine records where each column is refused: at a stroke's end, along a bend or at a corner.

### Seeing and changing the choice

`SC-I0912` says, for each part of a shape, which rule it sewed by and the measures that decided it
(`REQ-AUTO-036`). The settings come in 3 tiers ([Settings](#settings)):

- **A shape** names its stitch with `auto_stitch`. A part that can't sew so goes by the table.
- **A design** leans the rules towards satin columns or fills with `auto_prefer`, which moves 3 bounds
  together. `auto_fill_uneven` turns the filling of uneven parts off, and `auto_fill_angle` gives every
  fill one angle, where [areas that touch](#areas-that-touch-sew-at-angles-apart) are turned apart otherwise.
- **The bounds themselves** are advanced settings. No dialog shows them, and `stitch plan --set` sets one
  on every shape digitized automatically, unless the shape sets it.

A style is a named set of values of these settings, and no rule of its own: `stitch plan --style logo` for
flat art drawn in strokes, `--style photo` for a traced photo, and `--style patch` for a photo of a sewn patch, which has the logo
style's values and is laid another way ([a photo of a patch](#a-photo-of-a-patch)). The photo style is the defaults but for
5 values. It sews the lowest shape (`REQ-AUTO-221`, [Neighbours](#neighbours)). It fills every shape
(`REQ-AUTO-222`, [The photo style fills every shape](#the-photo-style-fills-every-shape)), with no outline
(`REQ-AUTO-224`), orders each thread's shapes together
(`REQ-AUTO-240`, [a photo's turns ordered whole](#a-photos-turns-ordered-whole)), and sews every fill in level rows
(`REQ-AUTO-280`). The Auto effect's dialog has no row for the last 2, `auto_tour` and `auto_turn_fills`.

### The photo style fills every shape

The photo style sets `auto_stitch` to `fill` (`REQ-AUTO-222`, M13.89). A photo's shapes are patches of
colour. By their width, its small and narrow patches sewed as lines and satin columns over the fills beside
them, in their own directions, and its ragged thin lines merged into their neighbours. In the photo style
every part that isn't a speck is filled whole, in rows of the fill's direction, and no line merges, since
each is filled where it lies. The logo style and a design without a style choose by each part's measures
as before, and a value the shape sets, or that `--set` gives, goes before the style's.

M13.89 measured the 9 photos of [a photo's lowest shape](#a-photos-lowest-shape-measured) on 2026-12-13,
in release builds, in the photo style with M13.86 before and with M13.89 after. Right thread on top is the
share of the picture whose top thread is the colour the trace drew there, and threads to cut are the jump
threads the reference machine leaves.

| Photo, colours, trace | Right thread on top, % | Bare, % | Threads to cut | Stitches | Thickest, fills |
|---|---|---|---|---|---|
| cat 4, side by side | 89.2 → 90.2 | 0.1 → 0.1 | 83 → 60 | 23,329 → 24,063 | 4.05 → 4.22 |
| cat 8, side by side | 86.0 → 87.5 | 0.2 → 0.1 | 122 → 66 | 28,326 → 29,761 | 4.11 → 3.86 |
| coffee 6, side by side | 91.7 → 92.2 | 0.1 → 0.0 | 61 → 43 | 19,277 → 20,653 | 4.30 → 3.70 |
| coffee 10, side by side | 87.6 → 90.2 | 0.1 → 0.0 | 87 → 70 | 22,665 → 24,742 | 4.00 → 4.15 |
| rocket 5, side by side | 95.5 → 95.6 | 0.1 → 0.1 | 39 → 29 | 14,600 → 15,888 | 3.89 → 3.99 |
| motorcycle 7, side by side | 83.9 → 86.6 | 0.2 → 0.2 | 151 → 77 | 28,589 → 31,156 | 4.18 → 4.35 |
| temple 8, side by side | 89.0 → 89.5 | 0.1 → 0.1 | 96 → 53 | 23,504 → 24,097 | 4.29 → 4.46 |
| flower 4, side by side | 96.4 → 96.6 | 0.1 → 0.0 | 27 → 20 | 12,811 → 13,219 | 4.09 → 3.63 |
| flower 10, side by side | 94.7 → 95.4 | 0.0 → 0.0 | 49 → 45 | 14,987 → 15,356 | 4.10 → 4.13 |
| cat 4, stacked | 88.1 → 90.0 | 0.2 → 0.2 | 319 → 238 | 35,439 → 37,029 | 4.93 → 5.61 |
| cat 8, stacked | 85.1 → 87.2 | 0.2 → 0.2 | 260 → 229 | 35,330 → 37,031 | 5.32 → 4.70 |
| coffee 6, stacked | 89.1 → 91.7 | 0.2 → 0.2 | 220 → 179 | 32,480 → 34,670 | 4.67 → 5.28 |
| coffee 10, stacked | 87.1 → 89.4 | 0.2 → 0.2 | 202 → 189 | 32,310 → 34,549 | 4.54 → 4.52 |
| rocket 5, stacked | 94.9 → 95.6 | 0.1 → 0.1 | 137 → 107 | 20,412 → 22,544 | 4.50 → 4.32 |
| motorcycle 7, stacked | 82.7 → 86.2 | 0.3 → 0.4 | 236 → 222 | 34,037 → 36,846 | 4.65 → 5.72 |
| temple 8, stacked | 87.4 → 89.1 | 0.2 → 0.3 | 220 → 179 | 29,197 → 29,765 | 4.37 → 4.64 |
| flower 4, stacked | 96.1 → 96.5 | 0.1 → 0.1 | 129 → 100 | 18,135 → 18,643 | 4.21 → 4.30 |
| flower 10, stacked | 94.9 → 95.3 | 0.1 → 0.1 | 126 → 80 | 17,812 → 18,396 | 4.18 → 4.49 |

The right thread shows on more of every picture, by 0.1 to 3.5 points, and fewer threads are left to cut
on every picture, 4 to 81 fewer. The pictures sew 1.9 to 10.4 % more stitches. The thickest spot moves
both ways: down on 6 of the 18 traces by up to 0.62 fills, and up on 12 by up to 1.07. It reaches 5.72
fills on the stacked motorcycle, where it was 4.65, and 5.61 on the stacked cat in 4 colours, where it was
4.93. No thickness rule changed for it: the limit of 4 fills waits for sew-outs.

No shape sews nothing in the photo style now: every shape of the 18 traces is counted by `SC-I0901`. With
M13.86, 2 to 26 shapes of each trace sewed nothing, the thin lines that merged into their neighbours and
said so with `SC-I0915`. A part smaller than `auto_min_area_mm2` is a speck as before, merged or left out
with `SC-I0905`.

The style notice (`SC-I0923`) isn't changed by this step. In the logo style, the photo style is the other
style, and it now fills every line. The notice counts no line that would merge. It counts such a line
among the parts that would be filled, and calls it a part sewn as satin columns though it sews as a
running stitch. That wording is a follow-up.

### The photo style sews no outline

The photo style sets `auto_fill_outline` off (M13.95, `REQ-AUTO-224`): no fill of a photo sews
[an outline](#an-outline-round-a-fill). A photo's patches all meet other patches, and digitizing grows each fill
under the shapes sewn after it, so the outline ran only along edges that fills already cover, and laid
thread where patches meet. Measured on 2026-12-14 on traced photos sewn in the photo style, with the
outline and without it, beside C, the other open digitizer:

| Photos | Measure | Outline | No outline | C |
|---|---|---|---|---|
| 31 looked at | thickest spot of the fills, median | 4.06 | 3.62 | 3.93 |
| | as thin as C's or thinner, within the noise | 18 | 26 | |
| 60 not looked at | thickest spot of the fills, median | 4.08 | 3.58 | 3.90 |
| | stitches | 22,472 | 19,946 | 23,860 |
| | threads to cut by hand | 56 | 45 | 172 |
| | jump threads left in sight | 48 | 36 | 92 |
| | the right thread on top | 93.0 % | 94.4 % | 92.1 % |

The photos leave as little fabric bare without the outline as with it. Pictures of the photos showed the outline as a dark line round each
patch, and no edge looked blunter without it. On the test badges, with the cap at the end of planning set to
50 fills, the edges where shapes meet stay covered once pulled in as far without the outline as with it,
0.9998 of them.

The logo style and a design without a style keep the outline. Turned off there, it changed 3 cases of the
test sheets, where satin rings lie over fills: the cap above 4 fills took other row ends and a column's top
stitch, and a ring column sewed otherwise mirrored. The roadmap's step M13.96 holds them.

### The sewn edge

Since M13.137 one rule says how far the thread of every automatic shape reaches (`REQ-AUTO-270` to `REQ-AUTO-273`). It
ends 0.1 mm past the drawn edge (`auto_extra_width_mm`), whether rows, a satin column or a line sews it. The code is
`stitchcraft_engine::auto::edge`, and `auto::neighbours::edges` for the step that moves the edges.

A thread is 0.4 mm wide, so it reaches 0.2 mm past the needle point. Before the rule each kind of stitch had a margin of
its own, and none took that half thread off. The needle went down 0.2 mm past the edge at the end of a row, 0.4 mm past it
in a part's satin column and up to 0.15 mm past it in a line's. Every shape so sewed 0.4 to 1.2 mm wider than drawn.
Letters ran into each other and rings and frames looked heavy.

3 rings 1 mm wide and 1 mm apart, and a word in strokes of 1.2 mm, before the rule and with it:

<!-- shot: auto-thread-ends-main -->
![3 dark blue rings round each other and the letters H, O and E, as main sewed them before M13.137. The rings are heavy, with thin crescents of cloth between them, and the hole of the smallest is a slit. The H and the O nearly touch.](../images/generated/auto-thread-ends-main.png)
<!-- /shot -->

<!-- shot: auto-thread-ends -->
![The same rings and letters with the rule. The rings are slimmer, and even bands of cloth as wide as they are lie between them. The hole of the smallest is round. The letters stand apart, and a line of thread runs round the edge of the O.](../images/generated/auto-thread-ends.png)
<!-- /shot -->

- **The needle goes down inside the edge**, 0.2 mm less the extra width. The shapes, their neighbours and how far
  one reaches under another go by the edges as drawn. After that the edges move once, before the outlines, the order and
  the thickness cap.
- **An edge under a shape sewn later stays.** The area goes on under that shape by its [overlap](#neighbours-that-overlap).
- **A thin stroke keeps 0.4 mm between its needle points**, and 0.2 mm where a run is sewn along its edge. A stroke drawn
  narrower is widened to that. So no neck of a letter is cut. A dot under 1 mm across stays as drawn, and a sliver whose
  strokes are under 0.15 mm wide is left out.
- **A word up to 4.2 mm high sews 0.1 mm wider on each side.** Its strokes are about one thread wide, and it read better
  that way. From 5 mm on it didn't. A letter of a font file is digitized alone and has no word to go by, and its edge is
  the setting's at every height.
- **A bold letter has a run round its edge**, from strokes of 1.15 mm on. The ends of its rows are a staircase, and the
  run draws them as a line. It lies [inside the letter's fill](algorithms/fills.md#a-run-round-the-edge), and so do the
  outlines of an area of several parts. As an element of its own an outline went from part to part once more, with a loose
  thread each time.
- **The photo style** sets 0.2 mm, the needle on the edge. A photo has no drawn edges, and it sews as before, byte for
  byte.

`auto_extra_width_mm` takes the place of `auto_pull_compensation_mm`. A document that sets the old one sews with the extra
width it comes to, and `SC-W0107` says so. 0.4 mm, the old default, is 0.1.

How wide a drawn line, ring or letter's stroke sews, seen from the top. Measured on 2026-12-27 on the parts 0.4 to 3.3 mm
wide of 330 logos and drawings, as the median of each group. Groups of fewer than 10 parts are left out:

| Part | drawn, mm | parts | before, mm | now, mm |
|---|---:|---:|---:|---:|
| ring or frame | 0.55 | 10 | 1.17 | 0.86 |
| | 1.43 | 154 | 1.97 | 1.57 |
| | 2.27 | 107 | 2.47 | 2.36 |
| | 2.63 | 146 | 3.00 | 2.74 |
| line | 0.56 | 50 | 0.96 | 0.83 |
| | 1.46 | 38 | 1.28 | 1.39 |
| | 2.07 | 70 | 2.36 | 2.22 |
| | 2.68 | 70 | 3.16 | 2.84 |
| letter's stroke | 0.52 | 725 | 1.20 | 0.89 |
| | 0.99 | 498 | 1.69 | 1.29 |
| | 1.47 | 549 | 2.12 | 1.79 |
| | 2.05 | 373 | 2.59 | 2.33 |
| | 2.78 | 176 | 3.30 | 3.04 |

The same 330 designs as a whole, 270 logos from clean and JPEG files and 60 drawings:

| Measure | before | now |
|---|---:|---:|
| thread past a drawn edge, on average | 0.30 mm | 0.13 mm |
| cloth outside the shapes under thread | 35,024 mm² | 3,253 mm² |
| gaps under 0.5 mm wide, the share that shows | 38 % | 44 % |
| gaps 0.5 to 1 mm wide | 55 % | 68 % |
| gaps 1 to 2 mm wide | 71 % | 84 % |
| holes and gaps closed whole | 741 | 440 |
| jumps of 3 mm or longer in the same thread | 1,495 | 1,475 |
| stitches | 3,095,563 | 3,123,657 |
| designs with a spot above 4 fills | 36 | 32 |

By the measure that compares a plan with its picture 294 of the 330 sew nearer to it, and none farther. The other 36 changed
by less than 5 %.

**What gets worse.** There is less to spare for the cloth's pull. Pulled in by 0.2 mm
the outer rim of the shapes shows 7 mm² more cloth on a design on average, and by 0.4 mm 9 mm². Between shapes it is 0.5 and
1.2 mm². Where rows end nearer each other more needle points lie on a spot, and
`SC-W0913` is said of 93 of the designs for 50. Only [a sew-out](../plan/machine-testing.md) can tell which width the cloth
asks for: its piece sews the same shapes with 0, 0.1, 0.2 and 0.4 mm.

### Narrow parts sew as rows

Since M13.97 every part that the rules would sew along its middle, as satin columns or a running stitch,
sews as rows of a plain tatami fill instead (`REQ-AUTO-226`). A glyph's parts do too
([letters as rows](fonts.md#letters-as-rows)), and since M13.100 so does a glyph with no narrow part
([letters that overlap sew once](fonts.md#letters-that-overlap-sew-once)). The parts of a shape that sew rows and its filled parts are
joined, and each connected piece, a letter or a dot, is a fill of its own (`REQ-AUTO-227`). The pieces move
in the order as any automatic element does, nearest next. A word sews letter by letter. None of them
reaches under another fill of its shape, as the fills that a guide splits don't. Each piece has no underlay
of its own, no pull compensation and no expansion, and no fill of the shape
sews an outline (`REQ-AUTO-228`). Its thread ends [where any shape's does](#the-sewn-edge). The code is `stitchcraft_engine::auto::rows`. A frame round a
picture is the exception since M13.121: it sews as [a satin column](#frames-sew-as-satin).

Satin letters of about 6 to 12 mm sewed thicker and rougher than C's flat rows. Where an arm ends under a
stroke that runs on, its column was pushed past the join by its pull compensation, and the stroke's column
laid its own back over it: 0.8 mm of double satin at every T, and 2 columns on each other at every apex.
Round bends and in rings a column's stitches fanned. Measured on 2026-12-14 on 30 logos and texts, satin
on satin and a column crowding made half of the thread above one layer at the thickest spots. Sewn as rows,
a letter lies flat edge to edge, and no column meets another. One fill for each piece keeps a word's
letters apart: one fill for a whole shape visited the letters in its own order and ran back and forth
between them. The fill's own underlay, and the run along its edge to the underlay's start, laid a second layer
on a part this small: a square 1 mm across sewed 1.92 times one layer of thread with it and 1.71 without.
On a design with a base layer, the base layer is the underlay.

The rule was an experiment first, on the branch `x/letter-joins`. Scored on 2026-12-14 on 90 pictures
that no rule was tuned on, 30 each of logos, patches and text, beside main and C. The numbers are medians,
and (a / l / b) counts the pictures ahead of C, level with it and behind it:

| Pictures | Measure | main | rows | C |
|---|---|---:|---:|---:|
| logos | thickest, fills | 3.09 (1/6/23) | 2.62 (2/19/9) | 2.23 |
| logos | threads to cut | 19 | 5 (29/0/1) | 18 |
| logos | small text left bare | 28.1 % | 0.7 % (4/18/8) | 0.5 % |
| logos | stitches | 1,922 | 2,264 (8/11/11) | 2,082 |
| patches | thickest, fills | 3.88 | 3.29 (14/12/4) | 3.74 |
| patches | threads to cut | 21 | 7 (30/0/0) | 20 |
| patches | stitches | 4,156 | 4,917 | 6,078 |
| text | thickest, fills | 3.07 (3/2/25) | 2.03 (5/23/2) | 2.14 |
| text | bare cloth | 9.5 % | 0.2 % (7/22/1) | 0.5 % |
| text | stitches | 1,134 | 1,357 | 1,422 |

C still sews shorter longest stitches, a setting of ours, and less thread past the drawn edge, where our
moves between letters are sewn. Its logos have fewer stitches too. Every picture sews. Text sews its rows with no underlay,
straight onto the fabric where the design has no base layer, which only a sew-out can judge
([machine testing](../plan/machine-testing.md)).

A picture in the photo style sews as before: the style fills every shape whole (`REQ-AUTO-222`), and no part
is sewn along its middle. A shape that names its stitch with `auto_stitch` sews as named. `auto_narrow_rows`
off sews each part as the rules choose, satin columns and lines, as before M13.97.

A word drawn as a picture's shapes, digitized with the rows off and with them on:

<!-- shot: auto-rows -->
| rows off, as before | rows, the default |
|:-:|:-:|
| ![The letters T, A and O, 10 mm tall in strokes 1.6 mm wide, over a red rule 0.8 mm tall, drawn as a picture's shapes and digitized automatically. On the left, with the rows off, as automatic digitizing sewed them before M13.97, each stroke is a satin column. The columns of the A and the T lie on each other where they meet, and the O's stitches fan round its ring. The rule is a running line. On the right, the default: each letter and the rule is one fill of straight rows edge to edge, with no outline., rows off, as before](../images/generated/auto-rows-1.png) | ![The letters T, A and O, 10 mm tall in strokes 1.6 mm wide, over a red rule 0.8 mm tall, drawn as a picture's shapes and digitized automatically. On the left, with the rows off, as automatic digitizing sewed them before M13.97, each stroke is a satin column. The columns of the A and the T lie on each other where they meet, and the O's stitches fan round its ring. The rule is a running line. On the right, the default: each letter and the rule is one fill of straight rows edge to edge, with no outline., rows, the default](../images/generated/auto-rows-2.png) |
<!-- /shot -->

The [roadmap](../plan/roadmap.md) has later steps of their own for 2 passes of every fill's rows and for
jumps across bare cloth above 1 mm. The outline round wide fills and the thickness cap are their own steps too.

### A row's needle points keep clear of its ends

Since M13.102 each piece sewn as rows, a letter of a text or a picture's narrow part, keeps its rows' needle
points clear of their ends (`REQ-AUTO-230`, `auto_clear_row_ends`, on by default). Its rows are sewn as before,
their turns kept, and then each needle point nearer a row's first or last point than a quarter of the longest
stitch, at most 0.5 mm, is left out. A first or last stitch that this leaves longer than the longest stitch is
split into equal parts. The fill's setting is `clear_row_ends` ([needle points along a row](algorithms/fills.md#2-needle-points-along-a-row)),
and `auto::rows` sets it. The code is `stitchcraft_engine::generators::tatami::sew::ends`.

Since M13.104 `auto::rows` also sets `rows_order` to `onward` on each piece, unless
`auto_rows_onward` is off. Only the pieces of a font file's letters choose their way by it
([letters sewn onward](fonts.md#letters-sewn-onward)). A picture's
narrow part sews its rows as before.

The needle points of a fill lie on a grid, and a row's end falls anywhere along it. Where a grid point lies a
few hundredths of a millimetre inside the end, the row ends in a stitch that short, and its needle hole crowds
the end's. Measured on 2026-12-20 at the square millimetre with the most needle points of 10 drawn pictures,
104 of the 166 points ended a stitch under 0.5 mm, most of them at a row's end. C, the other open digitizer,
leaves its points out of that band at a row's ends too. The row's first and last points are where they were.
No row ends short of where it ended before. Where the cleanup of needle points too near each other left a row's
own last point out, the row now ends at that point, at most the machine's shortest stitch farther out.

Only the pieces sewn as rows do so. Tried on every fill of automatic digitizing, the rule left longer stitches
at the ends of the wide fills' rows, and where the thickness cap trims a row it takes its whole end stitch: on
the 2 badges test pictures more of the edges they share went bare (M13.103). The cap may take needle points of a
piece sewn as rows as of any fill. On the test pictures with their narrow parts sewn as rows, the shared edges are
covered as much as before. The wide fills, and every photo in the photo style, sew as before.

Scored on the design sets beside main and C, with the setting on and off. The counts in brackets are the
pictures ahead of C, level with it and behind it:

| Pictures | Measure | main | the rule | C |
|---|---|---:|---:|---:|
| logos | stitches | 2,372 (2/4/9) | 2,295 (3/8/4) | 2,210 |
| text | stitches | 1,599 (2/9/4) | 1,521 (5/7/3) | 1,524 |
| patches | stitches | 6,005 (9/6/0) | 5,947 (9/6/0) | 6,641 |
| text | thickest, fills | 2.04 (4/11/0) | 2.07 (4/10/1) | 2.24 |
| text | needle holes in 1 mm² | 15 (0/10/5) | 15 (0/11/4) | 14 |

Bare cloth, thread past the drawn edge and threads to cut don't change on any kind, and the 31 photos sew the same
files. On the font corpus every one of 1,455 texts changes, and none fails: 382 stitches at the median and 363,
where C sews 340, the thickest spot 1.98 fills either way, and no text up or down by more than 0.3 fills. Every
text keeps its box.

The letter A sewn as rows, its needle points drawn, with the row ends off and on:

<!-- shot: auto-row-ends -->
| row ends off, as before | row ends clear, the default |
|:-:|:-:|
| ![The letter A, 10 mm tall in strokes 1.6 mm wide, drawn as a picture's shape and sewn as rows, its needle points drawn as dots. On the left, with the row ends off, as before M13.102: along both slanted legs some rows have a needle point a few hundredths of a millimetre inside their end, so dots crowd along the edges. On the right, the default: no needle point lies nearer a row's end than 0.5 mm, every row ends at the edge, and a first or last stitch that would be longer than 4 mm is split in 2., row ends off, as before](../images/generated/auto-row-ends-1.png) | ![The letter A, 10 mm tall in strokes 1.6 mm wide, drawn as a picture's shape and sewn as rows, its needle points drawn as dots. On the left, with the row ends off, as before M13.102: along both slanted legs some rows have a needle point a few hundredths of a millimetre inside their end, so dots crowd along the edges. On the right, the default: no needle point lies nearer a row's end than 0.5 mm, every row ends at the edge, and a first or last stitch that would be longer than 4 mm is split in 2., row ends clear, the default](../images/generated/auto-row-ends-2.png) |
<!-- /shot -->

### The openings of small letters

Since M13.117 the letters of a small word sew upright rows where level ones would close more of their openings
(`REQ-AUTO-249`, `auto_open_letters`, on by default). The code is `stitchcraft_engine::auto::openings`.

A row's thread lies half its width past the needle point at its end, and ends 0.1 mm past the drawn edge
([the sewn edge](#the-sewn-edge)). The first and the last row of a stroke lie on a grid of their own, and end a little inside. So 2 rows
that end across an opening from each other close more of it than 2 that run along it. Most
strokes of letters stand upright, so level rows end on the gaps between the letters and on their holes. A small
word sewed as a blob that way.

**Which words turn.** For each word the ends of its rows are counted, level and upright, that lie on an opening
narrower than 1 mm, inside a letter or between 2. The word turns when the level rows have more of them, by more than
5 % of all their ends. All its letters turn together. A word is 3 pieces or more in one thread, near each other and
alike in size. There is no limit on their height: a word whose openings are all wide keeps its rows, and sews the
same stitches as with the setting off.

**What a turned letter sews.** Its rows stand upright and sew [in sections](algorithms/fills.md#2-needle-points-along-a-row).
The thread goes on to the next letter at the foot of both, or at their head where they come nearer there, sewn in place of a jump
([letters joined at their foot](#letters-joined-at-their-foot)).

**What keeps its level rows.** A line under a word, more than 4 times as wide as it is high, lies along them. A word that
doesn't lie on one colour or on bare cloth along 80 % of its edge keeps them: the pieces of a flat photo lie between
several shapes. A shape with an angle of its own keeps that. The letters of a font file are digitized one by one, so
they keep their rows too, until a rule looks at a whole text.

Measured on 2026-12-25 on 85 pages, 8 words in each of 17 faces at capitals 3 to 8 mm high, read by a program that
recognizes text. Every move under 3 mm is drawn as the thread it leaves on the cloth:

| Measure | before | the rule | C |
|---|---:|---:|---:|
| letters read | 91.9 % | 96.6 % | 91.6 % |
| words read | 76 % | 86 % | 82 % |
| words of 3 mm read | 41 % | 67 % | 49 % |
| holes 0.6 to 0.8 mm wide that show cloth | 14 to 17 % | 67 to 89 % | 21 to 33 % |
| stitches | 522,385 | 436,329 | 477,387 |
| moves between needle points | 2,368 | 2,109 | 5,064 |

Judged blind, on 28 of the words the rows before the rule were the worst 21 times and never the best. On 39 logos the
rule was better 31 times and worse on none.

What gets worse: a turned letter's sides were stepped where they lean, until [M13.142](#rows-that-lean-with-the-letters). Where
letters stand 0.6 to 1.5 mm apart a thread shows at their foot. Over all the pages 63 % more thread lies on the cloth
between letters, and 37 % less of it at half their height. 2 of the 85 pages sew more than 0.1 fills thicker, to 3.7 at
the most, and 59 thinner. Heavy narrow faces at 3 mm stay hard to read either way.

2 words of letters 4 mm high, in strokes 0.7 mm wide, with the setting off and on:

<!-- shot: auto-open-letters -->
**level rows, as before**

![The words HOT OATH in dark blue letters 4 mm high, sewn twice. Above, with level rows as before M13.117, the letters run into each other and the holes of the O and the A are half closed. Below, the default: the rows stand upright. Cloth shows between the letters and in the holes. The thread goes on from letter to letter at their foot or their head., level rows, as before](../images/generated/auto-open-letters-1.png)

**small letters open, the default**

![The words HOT OATH in dark blue letters 4 mm high, sewn twice. Above, with level rows as before M13.117, the letters run into each other and the holes of the O and the A are half closed. Below, the default: the rows stand upright. Cloth shows between the letters and in the holes. The thread goes on from letter to letter at their foot or their head., small letters open, the default](../images/generated/auto-open-letters-2.png)
<!-- /shot -->

### Rows that lean with the letters

Since M13.142 a turned letter's rows run along its strokes and not always upright (`REQ-AUTO-275`). Upright rows end on the
sides of a slanted stroke, which came out as stairs. The code is `stitchcraft_engine::auto::openings::leans`.

The angle of a letter's strokes is the one that most of the length of its edges runs at, between 50 and 130 degrees. A letter has none
when that is less than a quarter of its edges, as in an O. It has none either when nearly as much leans the other way, as in an A. Each letter
takes the median of the 5 angles nearest it. So a 7 among upright letters gets upright rows, and along a curve the rows turn from letter to
letter. A lean under 4 degrees is left out. The scraps of a photo lean any way. When rows along
them keep too few openings, upright ones are tried. Measured on 10 slanted faces at capitals of 4 to 8 mm, the words are read about as often as before, in 9 %
fewer stitches. The sides of the letters are smoother.

One word in italics, with level rows and with the default:

<!-- shot: auto-leaning-letters -->
**level rows**

![The words HOT OATH in dark blue slanted letters 4.3 mm high, sewn twice. Above, with level rows, the sides of the slanted strokes are stepped. Below, the default: the rows lean with the strokes, and their sides are smooth., level rows](../images/generated/auto-leaning-letters-1.png)

**rows that lean with the letters, the default**

![The words HOT OATH in dark blue slanted letters 4.3 mm high, sewn twice. Above, with level rows, the sides of the slanted strokes are stepped. Below, the default: the rows lean with the strokes, and their sides are smooth., rows that lean with the letters, the default](../images/generated/auto-leaning-letters-2.png)
<!-- /shot -->

### The smallest letters sew as lines

Since M13.142 the letters of a word up to 3.4 mm high sew as lines of thread (`REQ-AUTO-276`, `auto_line_letters_mm`). Their strokes are about
as wide as a thread. Filled with rows they come out twice as wide, and the letters run into each other. The code is
`stitchcraft_engine::auto::openings::lines`.

**The line.** It runs along the middle of a letter's strokes, there and back, and on to where the thread leaves for the next
letter. The middles leave out arms as short as a stroke is wide, so a `t` lost its bar and read as an `l`. Now each part of the letter that
sticks out from the lines gets a line of its own.

**What keeps its rows.** A dot, a diamond or a bold letter that a thread doesn't cover does. When more than a quarter of a word's
pieces do, all of it does. It is then no word but the scraps of a small figure, and lines would leave them bare. A word that lies on
several colours keeps its rows as well, and so do the letters of a font file.

Measured on 2026-12-28 on words in 18 faces, half of them slanted, read by a program that recognizes text. The table gives the words read:

| Capitals | before | since M13.142 |
|---|---:|---:|
| 2.5 mm | 25 % | 66 % |
| 3 mm | 51 % | 70 % |
| 3.5 mm | 69 % | 74 % |
| 4 to 8 mm, slanted | 91.7 % | 92.5 % |

Upright words of 4 mm and more sew as they did. On 108 logos, patches, texts, photos and pets the threads change as often as before, and
none has more than 10 mm more loose thread.

**What it doesn't do.** The thread between 2 letters still shows at their foot. A letter of 2.5 mm stays hard to read in 1 word of 3, and in
a heavy narrow face more often. Nothing of this has been sewn on cloth yet.

2 words of letters 2.8 mm high, in strokes 0.5 mm wide, as rows and as lines:

<!-- shot: auto-line-letters -->
**rows, as before**

![The words HOT OATH in dark blue letters 2.8 mm high, sewn twice. Above, as rows, the strokes are thick, the hole of the A is closed and those of the Os are small. Below, the default: each letter is a line of thread along the middle of its strokes, and its openings show cloth., rows, as before](../images/generated/auto-line-letters-1.png)

**lines of thread, the default**

![The words HOT OATH in dark blue letters 2.8 mm high, sewn twice. Above, as rows, the strokes are thick, the hole of the A is closed and those of the Os are small. Below, the default: each letter is a line of thread along the middle of its strokes, and its openings show cloth., lines of thread, the default](../images/generated/auto-line-letters-2.png)
<!-- /shot -->

### Small letters drawn in 2 shades

Since M13.143 the small letters of a word drawn in 2 shades of a colour sew whole in one thread (`REQ-AUTO-277`,
`auto_whole_letters`, on by default). The code is `stitchcraft_engine::auto::neighbours::shades`.

Many badges draw blue letters with a dark blue line round them. A trace gives such a letter as 2 colours, each narrower than a
thread and broken into scraps. The scraps under 1 mm² merged into what they touch most, which was often the ground. A badge read "SULLLY"
for "SUPPLY". What was left sewed twice, one shade on the other.

**A letter** is made of parts that touch, each up to 0.8 mm wide on average and one of them up to 0.35 mm. These hold of it:

- its shades are at least twice as far from the ground as from each other (CIEDE2000),
- 80 % of what lies along it is its ground,
- its strokes are up to 1.2 mm wide on average, so there is no room for 2 threads side by side,
- its shorter side is up to 9 mm.

**A word has 3 of them.** They stand near each other on one ground and have a shade in common. One alone is nearly always a detail of a
drawing. The first try joined those as well. It changed 19 of 94 logos, patches and texts, and a dragon lost its black lines. Now 4 change.

**The thread.** The word sews in the shade that stands out most from its ground. The other way, the shade with the most area, turned the
black letters of a car maker grey. A letter of the word drawn in the other shade alone changes its thread too. Each letter stays a shape of its
own, because the letters of one shape sew out of order. The slits that a trace leaves between 2 shades close. `SC-I0936` counts the letters.

Measured on 2026-12-28 on 40 pages of words with a line round their letters, read by a program that recognizes text. The table gives the
words read:

| Capitals | before | since M13.143 |
|---|---:|---:|
| 3 mm, slanted and upright | 47 % and 35 % | 41 % and 34 % |
| 4 mm | 33 % and 41 % | 68 % and 55 % |
| 5 mm | 71 % and 73 % | 96 % and 81 % |
| 6 mm | 88 % and 84 % | 88 % and 92 % |

They sew in a third fewer stitches, with 992 jumps for 1,753. On 146 pictures, 48 of them photos, the threads
change 791 times for 792. The photos sew as before.

**What it doesn't do.** Words of 3 mm stay hard to read this way, so they [sew without the line](#the-smallest-letters-sew-without-the-line-round-them). Letters drawn in full on top of their darker outline, as in many SVG files, sew
both, as before. Nothing of this has been sewn on cloth yet.

A word in blue letters 5.4 mm high with a dark blue line round them, on grey paper that is left out:

<!-- shot: auto-whole-letters -->
**each shade as it is drawn, as before**

![The word SUPPLY in blue letters 5.4 mm high with a thin dark blue line round them, sewn twice. Above, each shade on its own: the letters lie double in 2 blues. They are thick and ragged, with loose threads over them. Below, the default: one dark blue thread in thin even strokes, with open holes in both Ps., each shade as it is drawn, as before](../images/generated/auto-whole-letters-1.png)

**whole in one shade, the default**

![The word SUPPLY in blue letters 5.4 mm high with a thin dark blue line round them, sewn twice. Above, each shade on its own: the letters lie double in 2 blues. They are thick and ragged, with loose threads over them. Below, the default: one dark blue thread in thin even strokes, with open holes in both Ps., whole in one shade, the default](../images/generated/auto-whole-letters-2.png)
<!-- /shot -->

### The smallest letters sew without the line round them

Since M13.145 a word whose letters are up to 5 mm high with the line round them sews without that line (`REQ-AUTO-278`, also under
`auto_whole_letters`). The code is `stitchcraft_engine::auto::neighbours::shades::inside`.

A thread is about 0.4 mm wide. A line 0.2 mm wide round a letter 3 mm high closes the top of an `e` and the gap to the next letter.
Sewn whole with its line, the word "Roasted" was one bar. What is inside the line is the letter as it was drawn, so that sews
alone, in its own colour. The line goes to the ground.

The word is found as [the taller ones](#small-letters-drawn-in-2-shades) are. These hold of the shade inside the line:

- the other shades lie along 85 % of its edges, so it is inside them,
- it has a quarter of the letters' area,
- it is 0.28 mm wide on average, the least that a thread shows,
- the line lies within 0.4 mm of it.

The last one keeps every letter. In a word with letters in 2 blues, the letters in the second blue were taken for lines at first, and
"Roasted" sewed as "Raid". Now such a word sews whole with its line.

Letters with thinner strokes sew whole with their line. So do all letters where thin parts
[merge into their neighbours](#neighbours), as in a photo: there a letter without its line was lost in its ground. A ground
that a person set stays as it is, and the letters on it keep their line.

Measured on 2026-12-28 on pages of words with a line round their letters, read by a program that recognizes text. Each page was sewn at 5
sizes near the one named. The second set has 12 other typefaces and was saved as JPEG. The table gives the words read:

| Capitals | before, slanted and upright | since M13.145 |
|---|---:|---:|
| 3 mm | 38 % and 38 % | 52 % and 72 % |
| 3 mm, second set | 27 % and 32 % | 75 % and 73 % |
| 4 mm | 64 % and 58 % | 67 % and 68 % |
| 4 mm, second set | 71 % and 68 % | 71 % and 68 % |
| 5 mm | 92 % and 83 % | 92 % and 83 % |

The upright pages of 3 mm take 34,394 stitches for 44,172. Of 165 logos, patches, texts, photos and pets no file
changes. So the gain is shown on made pages alone, and not yet on a picture that someone drew.

**What it doesn't do.** Thin slanted serif letters of 3 mm stay hard to read: inside the line they are thinner than a thread shows.
Nothing of this has been sewn on cloth yet.

A word in blue letters 2.9 mm high with a dark blue line round them that runs from letter to letter, on grey paper that is left out:

<!-- shot: auto-lined-letters -->
**each shade as it is drawn**

![The word Roasted in blue letters 2.9 mm high with a thin dark blue line round them, sewn twice. Above, each shade on its own: the letters are thick, run into each other and have closed holes. Below, the default: one blue line of thread for each letter, with cloth in the holes of the o and the d., each shade as it is drawn](../images/generated/auto-lined-letters-1.png)

**without the line round the letters, the default**

![The word Roasted in blue letters 2.9 mm high with a thin dark blue line round them, sewn twice. Above, each shade on its own: the letters are thick, run into each other and have closed holes. Below, the default: one blue line of thread for each letter, with cloth in the holes of the o and the d., without the line round the letters, the default](../images/generated/auto-lined-letters-2.png)
<!-- /shot -->

### Frames sew as satin

Since M13.121 the border round a patch or a badge sews as a satin column along its middle, where it is drawn as an
area (`REQ-AUTO-250` to `REQ-AUTO-252`, `auto_satin_frames`, on by default). The code is
`stitchcraft_engine::auto::frames`.

A trace gives a border as a ring: an area with a hole. As [rows](#narrow-parts-sew-as-rows) it sewed long flat rows
along the top and the foot and short ones up the sides, with stairs wherever it slants or bends. Of all that looks
wrong on 60 logos, patches and words, this was seen most, on 18 of 20 patches. The same border drawn as a line was a
smooth column with [mitred corners](#a-lines-corners) already. So a ring that is a frame sews as that line.

A navy frame 3 mm wide and a gold one of 1.6 mm, with the setting off and on:

<!-- shot: auto-satin-frames -->
| level rows, as before | satin frames, the default |
|:-:|:-:|
| ![A patch shaped as a shield with a navy frame, a gold one inside it and a red star. On the left, with satin frames off, as before M13.121, both frames sew level rows, long along the top and short down the sides, with stairs along the round foot. On the right, the default: the stitches lie across both frames all the way round. The corners are mitred and the foot is smooth., level rows, as before](../images/generated/auto-satin-frames-1.png) | ![A patch shaped as a shield with a navy frame, a gold one inside it and a red star. On the left, with satin frames off, as before M13.121, both frames sew level rows, long along the top and short down the sides, with stairs along the round foot. On the right, the default: the stitches lie across both frames all the way round. The corners are mitred and the foot is smooth., satin frames, the default](../images/generated/auto-satin-frames-2.png) |
<!-- /shot -->

**A frame** is a part of an area with one hole, 0.8 to 5.5 mm wide on average, about as wide all along, round a
room at least 15 mm across. The bounds stand where 109 pictures leave a gap:

| Bound | on one side | on the other |
|---|---|---|
| room inside, 15 mm | rings of letters and small drawings: 13.7 mm or less | frames: 22.9 mm or more |
| even along 60 % of its length | the paper round a rounded patch: under 10 % | a square patch with rounded corners: 79 % or more |
| 5.5 mm wide at the most | the widest frame seen, 5.25 mm: stitches of 6.8 mm | drawn 6 mm wide, it sews the machine's longest stitch, 7 mm, and shows a nick at the corners |

Below 0.8 mm a ring is a line, which the narrowest column would cover more than twice.

**Its column.** The middle is the outline moved in by half the width, with its corners mitred. A traced corner is often
several turns a fraction of a millimetre apart, so the middle is smoothed by 0.03 mm. Each column is sewn
once by itself before it is taken, and where its stitches lean the middle is smoothed by 0.1 and then 0.2 mm. They lean along a few
middles, a fault of the mitred corners that [the roadmap](../plan/roadmap.md) has a step for.

**Beside its neighbours.** 2 frames side by side left a thin gap at each rounded corner. The drawn edge lies farther out
there than the column's, which has one width all along. So a frame reaches as much farther under the frame beside it. It
does so only beside a shape that lies along 3 quarters of its edge. Beside a few scraps it would reach out over bare
cloth. A line thinner than 0.8 mm that touches a frame sews after it, or the frame's edge would hide it. The frame's
reach there is at most the line's width, or its satin would show on the line's other side.

**What keeps its rows,** each said with `SC-I0932`:

- A frame that scraps line. The blur of a JPEG file leaves thin bits of a third colour between 2 others. They sew after
  the frame and would stand on the satin.
- A frame whose stitches would lean however its middle is smoothed.
- A frame that touches one of these. Satin beside rows hid half of the other's edge.
- All frames of a design, when finding them takes more work than the budget.

A strip of the picture's ground between 2 borders isn't a frame, and keeps its rows without a word.

Measured on 2026-12-26 on 109 pictures of logos and patches, each traced clean, softened and from a JPEG file, against
`main` at `3752eb2b`. Of the 326 plans 178 change:

| Measure | before | the rule |
|---|---:|---:|
| judged side by side, 58 clean and soft plans | 0 better | 49 better, 9 level |
| judged side by side, all 48 changed JPEG plans | 0 better | 43 better, 5 level |
| plans above 4 fills | 1 | 1 |
| threads left to cut, 3 mm or longer | 1,040 | 1,021 |
| stops in the same thread | 382 | 429 |
| thickest spot at the median, 65 clean pictures that change | 3.2 fills | 3.9 fills |
| cloth above 3 fills on each of them, on average | 3.8 mm² | 86 mm² |
| longest stitch of a frame | | 6.8 mm |

What gets worse: the thread lies thicker along the edges, where columns meet. The measure that planning goes by stays at 4
fills or under. Read finely, at places 0.1 mm apart, 27 of the 65 pass 4 somewhere, 4.4 at the most, where 1 did. Of 10
designs at 6 sizes, from 25 mm to the hoop, none fails. One passes 4 by planning's own measure, a patch 35 mm large that sews 4.2 on about
1.5 mm² along one side, where a frame, a line and the ground lie on each other. M13.125 cured it, as
[the next section](#the-ground-under-frames-that-touch) says. The machine
stops 47 times more over all the plans, for jumps of its own that start elsewhere. Where a frame turns along an arc,
its corners look a little more pointed than drawn. A frame of a millimetre on bare cloth pulls in, which only a sewn
piece can measure. A judge can tell satin from rows, so no look at them is blind to which rule made them.

#### The ground under frames that touch

Since M13.125 the ground reaches less far under a frame that touches another ring (`REQ-AUTO-254`). It keeps its pull
compensation there, 0.4 mm by default, and not its overlap of 1 mm. The code is `auto::frames`, which finds those frames,
and `auto::neighbours::under`, which cuts the ground.

Of the cloth that sewed over 4 fills on the framed patches 85 % was at the frames' corners and 14 % along their sides. At
such a corner the mitre of the inner frame lies on the outer frame's reach under it, and both lie on the ends of the
ground's rows and on the base layer. The ground is the one that can give way. Its rows pull in by about 0.4 mm, so it needs to lie that far under a
frame and no farther.

How thick the patch above sews on a cream ground, with the ground 1 mm under both frames and with the rule:

<!-- shot: auto-frames-ground -->
| the ground 1 mm under the frames, as before | 0.4 mm under them, the default |
|:-:|:-:|
| ![How thick a shield with 2 frames that touch sews on its ground, as heat maps on white. Grey is under 2 fills of thread and yellow 2 or more. With the ground 1 mm under the frames, a solid yellow band runs all along the inner frame. With the rule, the ground lies 0.4 mm under it, and the band is 2 thin lines with grey between them, broken in many places along the round foot., the ground 1 mm under the frames, as before](../images/generated/auto-frames-ground-1.png) | ![How thick a shield with 2 frames that touch sews on its ground, as heat maps on white. Grey is under 2 fills of thread and yellow 2 or more. With the ground 1 mm under the frames, a solid yellow band runs all along the inner frame. With the rule, the ground lies 0.4 mm under it, and the band is 2 thin lines with grey between them, broken in many places along the round foot., 0.4 mm under them, the default](../images/generated/auto-frames-ground-2.png) |
<!-- /shot -->

- **What touches.** A frame touches another frame, a strip of the ground between 2 frames, or a thin line round the room.
  One fills the hole of the other to 1 mm. The picture's own ground round a frame is none of these.
- **A frame that doesn't touch another ring keeps 1 mm.** No column lies on another there, so it sews thin enough. When its thread is pulled in by
  0.4 mm, less ground under it opened the cloth: 36 mm² for 6 on one patch.
- **The frames of one shape go together.** When one of them touches a ring, the ground stops short under them all.
- **A person's own value wins.** `auto_column_overlap_mm` holds under every frame once it is set. Set to 1, it sews as
  before the rule.

Measured on 2026-12-26 against `main` at `ef18bc67`, on the 326 plans of the section above. 129 change:

| Measure | before | the rule |
|---|---:|---:|
| plans above 4 fills, by planning's measure | 1 | 1 |
| plans above 4 fills somewhere, read at places 0.1 mm apart | 72 | 26 |
| cloth above 4 fills on all of them, read so | 17.7 mm² | 5.1 mm² |
| cloth above 3 fills on each changed plan, on average | 104 mm² | 18 mm² |
| thickest spot at the median, changed plans | 3.9 fills | 3.6 fills |
| cloth left bare | 102.2 mm² | 101.8 mm² |
| cloth left bare with the thread pulled in by 0.4 mm | 550 mm² | 538 mm² |
| moves of 3 mm or longer in the same thread | 1,652 | 1,680 |
| 60 plans of 10 designs, 25 mm to the hoop: above 4 fills by planning's measure | 1 | 0 |
| the same 60, read at places 0.1 mm apart | 9 | 1 |

The one plan above 4 in the first row has no frame. Judged blind as an experiment, 125 of the 129 look level, 3 better and 1 worse. 85 words
and 24 photos laid flat sew as before, byte for byte.

What gets worse: 1 plan shows a small nub where a frame's ends meet. 28 more moves of 3 mm or longer are sewn. They are the
moves from the outer frame to the ground, now 3.3 mm long for 2.9. Each lies along the frame's last stitch, in its thread. On a few
plans the pulled thread opens a little more cloth, 0.3 mm² at the most. 26 plans still pass 4 fills in places when they are read
finely, 4.35 at the most. Whether 0.4 mm is enough on cloth, only [a sewn piece](../plan/machine-testing.md) can tell.

2 other ways were tried and left out. A lower limit for the [cap](#the-cap-and-satin-columns) cut points off the frames'
own satin. With one frame going only 0.3 mm under the next, gaps opened at rounded corners.

### Lines sew clean

Since M13.127 a line that a person drew sews only where it shows (`REQ-AUTO-258` to `REQ-AUTO-261`, `auto_clean_lines`, on
by default). The code is `stitchcraft_engine::auto::neighbours::strokes`, and `auto::neighbours::under` for the fills.

People draw what other shapes hide. A line runs on under the shape beside it, 2 rooms' outlines share a wall, a path goes
back over itself, and a shape has a border in its own colour exactly under its black outline. On the screen none of that
shows. Sewn, it was one satin column on another, on a fill. That is over the owner's limit of 4 fills, so planning pulled
stitches in and took thread out, and it took it from the column on top. That was the fault seen first on drawings
with outlines: a ragged edge with the colour below looking out.

A drawing with each of these, with the setting off and on:

<!-- shot: auto-clean-lines -->
| every line sewn whole, as before | clean lines, the default |
|:-:|:-:|
| ![An arch, a sign and other shapes with thick outlines, sewn 2 ways. With every line whole, yellow stitches look out past the arch's black outline and gaps show in the white bars, where planning took thread out of 2 columns on each other. With clean lines the outlines and the bars are whole and a little slimmer, and the arch's own border sews as part of its fill., every line sewn whole, as before](../images/generated/auto-clean-lines-1.png) | ![An arch, a sign and other shapes with thick outlines, sewn 2 ways. With every line whole, yellow stitches look out past the arch's black outline and gaps show in the white bars, where planning took thread out of 2 columns on each other. With clean lines the outlines and the bars are whole and a little slimmer, and the arch's own border sews as part of its fill., clean lines, the default](../images/generated/auto-clean-lines-2.png) |
<!-- /shot -->

- **What is hidden isn't sewn.** The [layers](#neighbours) find what shows of a line as they do for an area. A line is hidden where shapes drawn after it
  cover its whole width, and where a line of its own colour lies already. It sews on for 0.6 mm there, so that no cloth
  opens, and that end has no cap. A gap too short to save a millimetre is sewn through, so a line that crosses
  another isn't cut. A piece keeps the curves the line is drawn with (`stitchcraft_engine::normalize::stretch`).
- **A line drawn twice sews once** ([below](#a-line-drawn-twice)).
- **A line that goes back over itself sews once.** It starts where it folds. A short way back, as in a mouth drawn 2 mm
  wide, is left out.
- **A fill's own border is part of the fill.** What shows of it joins the fill's region, and the rows cover it.
- **A fill is cut away under a line on it.** It stays 0.6 mm under the line's edge. The rows pull in by about 0.4 mm. Of 0.4, 0.6 and
  0.8 mm, 0.6 made planning take out the least satin. It also leaves some room for a stronger pull. A fill drawn to the middle of its outline no longer looks out past the outline either.
  `auto_column_overlap_mm` sets another length.
- **A line is as wide as any shape's edge says** ([the sewn edge](#the-sewn-edge)). Until M13.127 a line 2.5 mm
  wide had 0.25 mm of pull compensation on each side, and until M13.137 0.15 mm.

A [frame of a traced picture](#frames-sew-as-satin) sews as before, and so does every picture traced in flat colours.

Measured on 2026-12-27 against `main` at `944d8645`, on 60 drawings made by people under open licences, half of them with
outlines. Each was sewn at 3 sizes, and 32 to 33 of the 60 change:

| Measure | 40 mm, before and now | 90 mm | 120 mm |
|---|---:|---:|---:|
| satin on top that planning took out | 1,826, 40 mm | 8,678, 106 mm | 15,255, 196 mm |
| points of satin that planning pulled in | 1,401, 232 | 3,294, 296 | 4,428, 266 |
| plans above 4 fills, by planning's measure | 2, 0 | 9, 0 | 9, 0 |
| cloth above 4 fills, read at places 0.1 mm apart | 65, 11 mm² | 136, 5 mm² | 176, 4 mm² |
| thread outside the drawing | 370, 324 mm² | 1,695, 1,268 mm² | 3,014, 2,072 mm² |
| jumps of 3 mm or longer in the same thread | 165, 165 | 255, 261 | 303, 316 |
| cloth left bare | 540, 541 mm² | 2,612, 2,646 mm² | 4,653, 4,748 mm² |
| the same with the thread pulled in by 0.4 mm | 595, 599 mm² | 2,744, 2,808 mm² | 4,879, 5,017 mm² |

326 plans of logos and patches, 85 pages of words and 24 photos laid flat sew the same file, byte for byte. Of 154 other
drawings 11 change, all with slimmer borders, and none is newly above 4 fills. The experiment behind the rules was judged blind on 49 pairs together
with 2 rules that M13.128 adds. On 29 the new way was better and on 17 level. On 3 it was worse, each time for its jumps.

What gets worse: up to 4 % more jumps of 3 mm or longer, since pieces of lines start and end elsewhere. When the thread
pulls in by 0.4 mm, up to 3 % more cloth shows. In the experiment all of it was the outer tenth of a millimetre of the lines themselves. There is less to
spare for a stronger pull. On the face of TS-13C no edge between a fill and its line opens up to a pull of 0.7 mm. At
0.8 mm 7 % of their length opens and at 1 mm 31 %, where with whole lines none did. A line sews narrower than it did,
and only [a sewn piece](../plan/machine-testing.md) can tell whether its extra width makes up for the pull.

2 other ways were tried and left out. A fill that stops at the middle of its line piled its rows' turns there. One that
stops short of the line's far edge sewed thicker than one cut inside the near edge.

### A line drawn twice

People draw an edge once for each of the 2 shapes beside it, and the second line often lies half a millimetre off the first. On the
screen that is one line, a little wider. Until M13.168 each of them showed by more than 0.2 mm, so both sewed, one on
the other. Planning then took thread out of them, and their edge came out torn:

<!-- shot: auto-line-twice -->
| both lines sewn | one line, the default |
|:-:|:-:|
| ![A computer screen with a thick black frame that is drawn twice, half a millimetre apart, sewn 2 ways. With every line whole, 2 columns lie on each other and the left edge of the frame is torn. With clean lines the frame is one smooth column., both lines sewn](../images/generated/auto-line-twice-1.png) | ![A computer screen with a thick black frame that is drawn twice, half a millimetre apart, sewn 2 ways. With every line whole, 2 columns lie on each other and the left edge of the frame is torn. With clean lines the frame is one smooth column., one line, the default](../images/generated/auto-line-twice-2.png) |
<!-- /shot -->

Since M13.168 (`REQ-AUTO-288`) a line is hidden too where a line of its colour runs beside it, at least 0.9 times as wide (`AS_WIDE`
in `crates/stitchcraft-engine/src/auto/neighbours/strokes.rs`). Their middles lie no farther apart than a quarter of its width
(`BESIDE`) and their ways differ by 17° at the most. The line drawn later sews.

- **It compares middles.** The first try grew what a line covers. That cut 70 of 646 drawings, and opened gaps where a line ends at
  another or crosses it, since a covered end is as near as a covered side.
- **A line that gave way hides nothing there.** A line drawn before counts as it sews, less the 0.6 mm that it sews on past a cut.
  Without this 2 lines gave way to each other, and corners were left open.
- **What shows for less than the line is wide is left out**, between 2 stretches that the same line hides. At a sharp corner no line
  runs beside the last half millimetre, and that alone would sew as a stub. Between 2 different lines such a stretch sews. Without
  that, 2 lines that start together and part both ended early.

At a fifth of the width the second frame of a screen left a step in the first. At 0.3 a moon drawn as 2 arcs lost its shape.

**Measured** on 646 drawings made by people under an open licence, each at the size it was drawn for: 15 change, and each was looked
at. None has a thread change more, and 3 have a jump fewer. A screen with 2 frames takes 12,393 stitches for 13,101. **Left:** 2 lines
that run together at an angle still sew on each other for a few millimetres, where they lie more than a quarter of their width apart.

### Letters joined at their foot

Since M13.122 the thread goes from letter to letter at the foot of a word (`REQ-AUTO-253`, `auto_join_letters`, on by
default). The code is `stitchcraft_engine::auto::feet`, which the letters of a font file share
([fonts](fonts.md#letters-joined-at-their-foot)).

A machine that cuts no jump leaves the thread between 2 letters on the cloth. Where the letters come nearest each other is
often at half their height, and a thread there reads as a line struck through the word. At the foot it lies on the line
that the word stands on.

**Where.** 2 letters of a word are joined by places no more than 2.5 mm apart, as near the foot of both as they come so
near each other, or their head where that is nearer by 0.5 mm. A thread of that length is sewn. As a jump it would lie
there all the same with a knot at each end, and it is too short for anybody to cut.

On a machine that cuts its jumps the thread [is cut instead](#threads-that-the-machine-cuts-between-letters).

**Which words.** Those that [keep their openings](#the-openings-of-small-letters) were joined so before, up to 1.5 mm.
Now the words that keep their level rows are too, when they lie on one colour or on bare cloth as those do. In them,
letters nearer than 0.6 mm sew on where they come nearest: their own thread hides the join.

**Along the line they stand in** (M13.147, `REQ-AUTO-279`, `auto/openings/joins.rs`). At first the foot was the lowest place on the
page. That is right for a level word alone. On a badge most words run round an edge, and of 2 letters that stand on their side
the lowest places are the side of one and the middle of the other. So the thread went through the middle of those words. Now the
letters that sew one after the other in a line are a run, and where one runs aslant, down is square to the way it takes at each 2
letters. Which side that is is told once for the whole run: a word that goes to the right has its foot on its right. A word up
the side of a badge has no such side by itself, and it gets the one of the words it goes on in.

**Across a word space** the thread jumps from foot to foot too, up to 9.9 mm, as between the letters of a font file. The 2
letters have to stand beside each other in a line of 3 or more, and be alike in height. Without that the rule moved the threads
between the highlights of a letter, 2 drips and some stars, and laid them over bare cloth.

Measured on 2026-12-29 on 94 logos, patches and texts, 42 change. They have as many stitches and jumps as before. Judged blind at
the 76 places that change most, 46 are better, 24 alike and 6 worse. **What gets worse:** a word drawn upside down is joined
along its letters' heads, since the rule knows which way a word runs and not which way it reads.

**What it doesn't reach.** The dot of an `i` in a picture is a shape of its own, sewn between 2 letters where it lies
nearest, but for the [dots that are kept](#thin-letters-and-the-dots-of-letters). The letters of a font file have a rule for it.

Measured on 2026-12-26, every jump drawn as the thread it leaves:

| Measure | before | joined | C |
|---|---:|---:|---:|
| jumps a word, 85 pages of small words | 2.63 | 1.83 | 7.32 |
| level threads at half the letters' height, a word | 1.02 | 0.53 | 1.75 |
| words read by a program that recognizes text | 79 % | 81 % | 68 % |
| jumps, 109 logos and patches | 697 | 556 | |
| jumps, 108 of them as JPEG files | 1,060 | 913 | |

Judged blind at the place that changes most, 29 of the logos were better, 78 alike and none worse.

What gets worse: a little more thread lies between the letters, 11.3 mm a word on the pages for 9.6, now at the foot. It
is sewn, so nobody can cut it. 26 of the 411 plans sew more than 0.1 fills thicker and 12 thinner, and none is newly
above 4 fills.

The word HOLE in letters 6 mm high, 1.6 mm from letter to letter, with the setting off and on. It sews 339 stitches
for 364, and no jump between the letters for 3:

<!-- shot: auto-join-letters -->
**joined where they come nearest, as before**

![The word HOLE in dark blue letters 6 mm high, sewn twice. Above, joined where the letters come nearest each other, one thread crosses from the H to the O near their head and one from the O to the L above the foot. Below, joined at their foot, the threads lie on the line that the word stands on, and the gaps above it are clear., joined where they come nearest, as before](../images/generated/auto-join-letters-1.png)

**joined at their foot, the default**

![The word HOLE in dark blue letters 6 mm high, sewn twice. Above, joined where the letters come nearest each other, one thread crosses from the H to the O near their head and one from the O to the L above the foot. Below, joined at their foot, the threads lie on the line that the word stands on, and the gaps above it are clear., joined at their foot, the default](../images/generated/auto-join-letters-2.png)
<!-- /shot -->

### Threads that the machine cuts between letters

Some machines cut a jump by themselves when it is longer than a length that a person sets (`TrimSupport::LongJumps`). The shortest
length is 5 mm on most of them. The letters of a word stand a millimetre or 2 apart. So nothing between them was cut, and
[a thread at their foot](#letters-joined-at-their-foot) was the best there was. But digitizing chooses where a letter ends and
where the next one starts. Since M13.165 it chooses places far enough apart for the machine to cut there
(`REQ-AUTO-286`, `auto/openings/cuts.rs`).

**Where.** Of all the places along the 2 outlines, 0.4 mm apart, it takes the 2 whose distance is the least above the machine's
length and 1 mm. Rows end up to a millimetre from the place they are told, and with 0.3 mm to spare 72 mm of thread lay
loose on 10 pictures of text, for 57 mm with 1 mm to spare.

**Which letters.** The words are found as for a join, but heavy letters count too: nothing about a cut depends on how wide a
stroke is. A cut puts a knot on both letters, and the smallest have no room for one. So letters that sew lower than 4 mm stay
joined where a thread can be sewn from one to the next. Where they lie farther apart than 2.5 mm the thread is a jump with its
knots already, and is cut. That takes in most threads from one line of a text to the next. Letters nearer than 0.6 mm hide their thread.

**Heavy letters** sew as a fill, then a line along its edge. The letter ends where that line does, so the ring of it that
comes nearest is turned to end at the place. The base layer under such letters goes from one to the next as well, and its pieces are
parted by the same rule.

**What came of it**, planned for a PE900, with the thread that lies loose measured from the machine files:

| Pictures | Loose before | Loose after | Jumps before | Jumps after |
|---|---|---|---|---|
| 10 of text | 173 mm | 53 mm | 43 | 136 |
| 20 of a word in large letters | 135 mm | 22 mm | 84 | 164 |

In 165 pictures of all kinds no warning and no thread change came with it. Most of the thread left lies between letters lower than
4 mm.

**What it needs of the person.** The machine has to be set to trim its jumps, from the length the profile names. `SC-I0939` says so
with the count of such threads. On a machine set to a longer length these threads stay, and lie across the letters where a
join would have lain at their foot.

**Left.** The letters of a font file are joined at their foot on every machine. A profile that says a machine cuts nothing may
be wrong: for 34 models the maker's page says nothing of it.

### Thin letters and the dots of letters

A part smaller than 1 mm² is [a speck](#a-letters-small-pieces): it merges into the area beside it, or is left out. That is
right for the scraps of a trace. It is wrong for small writing, where the `I` of a light word 3 mm high is 0.9 mm² and the
dot of an `i` smaller still. On a coloured ground such a piece merged into the ground, and on bare cloth it was left out
from 1 mm off its shape. Since M13.126 a speck that is a piece of a letter is kept (`REQ-AUTO-255`, `auto_keep_letters`, on
by default). The code is `stitchcraft_engine::auto::letter_pieces`.

**Which specks.** Size can't tell a dot from a scrap, and where it stands can. A word is 3 or more parts of one thread
that stand together, and at least 2 of the parts are no specks. In 3 cases a speck is a letter's piece:

- It is a part of a word itself, as a light `I` is.
- It is smaller than a letter of a word and nearer to it than half the letter's height, as a dot, an accent or a full
  stop is.
- It stands between 2 letters, at most as far from each as that one is high (M13.163). A colon or a dash between 2 words
  has a space on each side, which is more than half a letter's height. The 2 letters lie across the speck from each other, by
  120° or more, so that a scrap over or under a word doesn't count.

It is also at least half as wide as the letter's strokes are on average, since a dot is about as wide as its stem.

**On a ground.** A speck that touches a larger part is most often a scrap: the soft edge of a shape in a JPEG file traces
into crowds of them. So on a ground a speck is kept only where all of this is true:

- 0.8 or more of the speck's edge lies on one part, its ground.
- The letter lies on the same ground. The colour inside an `o` lies in the letter, and stays out.
- The speck is 0.2 mm wide or more, half a thread. The soft edge of a shape traces narrower.
- More than half of the parts of the word are no specks. A crowd of scraps would pass for a word otherwise.
- The speck and its letter differ from their ground by a colour distance of 7 or more (CIEDE2000).

**How it sews.** A kept piece sews as rows, and its ground lies whole under it. A dot of 0.21 mm² or less is too small for
a row and runs round its outline, as [a font file's does](fonts.md#letters-joined-at-their-foot) (`REQ-AUTO-257`). Each
sews right before its letter (`REQ-AUTO-256`, `stitchcraft_engine::auto::letter_marks`). The letter before ends at its
foot, and the thread goes on into the next letter's foot, up its stem and over to the dot. The rows of the letter then
cover the way. The other letters keep their order.

LIFT in light letters 3 mm high on bare cloth and chili on a red ground, with the setting off and on. They sew 495
stitches for 430, and 5 jumps both ways:

<!-- shot: auto-keep-letters -->
**the small pieces left out, as before**

![2 words, LIFT in light navy letters on bare cloth and chili in cream on a red ground, sewn twice. Above, the small pieces are left out. LIFT, sewn as lines of thread, reads LFT, with a thread along the foot where its I was, and neither i of chili has its dot. Below, the I is there, joined to the L at its foot, and each i has its dot, reached up its stem., the small pieces left out, as before](../images/generated/auto-keep-letters-1.png)

**kept, the default**

![2 words, LIFT in light navy letters on bare cloth and chili in cream on a red ground, sewn twice. Above, the small pieces are left out. LIFT, sewn as lines of thread, reads LFT, with a thread along the foot where its I was, and neither i of chili has its dot. Below, the I is there, joined to the L at its foot, and each i has its dot, reached up its stem., kept, the default](../images/generated/auto-keep-letters-2.png)
<!-- /shot -->

**The colour distance.** The experiment had 10, from one gap in one picture. 180 more pictures were made to settle it: 60
logos with dark and low-contrast grounds, each as a clean PNG file and as JPEG files of quality 70 and 50. The table gives
the least distance from the ground of each speck that the rule keeps with no bound on the colour, over those and the 337
of before. A letter's piece covers more than half of a dot, an accent or a letter of the drawing, and all else is a scrap.

| Distance from the ground | letters' pieces, clean | letters' pieces, JPEG | scraps, clean | scraps, JPEG |
|---|---:|---:|---:|---:|
| under 3 | 0 | 0 | 0 | 22 |
| 3 to 6 | 0 | 0 | 0 | 35 |
| 6 to 7 | 0 | 0 | 0 | 2 |
| 7 to 8 | 1 | 0 | 0 | 19 |
| 8 to 10 | 0 | 0 | 0 | 12 |
| 10 to 13 | 3 | 11 | 0 | 28 |
| 13 to 16 | 0 | 6 | 2 | 14 |
| 16 to 20 | 3 | 0 | 3 | 3 |
| 20 to 45 | 8 | 14 | 3 | 38 |
| 45 and up | 25 | 27 | 3 | 19 |
| on bare cloth | 28 | 16 | 6 | 0 |

No distance parts the two: 24 scraps of one JPEG file lie 10.1 from their ground, and 14 letters' pieces
10.8 to 12.2. What parts them is the crowd. In the words of the letters' pieces 69 to 100 % of the parts are no specks, but for 2 dots of one JPEG file.
For 69 of the 173 scraps that lie on a ground it is 2 to 50 %. So the rule counts the parts, and the bound on
the colour can be low enough for every dot of the clean pictures. The nearest lies 7.7 from its ground, in a word that is
hard to read, and of the scraps that the count leaves, those under the bound lie 6.8 or
less. The next distance in the code, 13 (`palette::FAR`), is where a person sees another colour in place of another shade. With it 4 dots of the clean pictures were lost.

**Measured** on 2026-12-26 with the setting off and on, every jump drawn as the thread it leaves:

| Measure | off | on |
|---|---:|---:|
| letters and dots lost, 85 pages of small words, 3 to 8 mm | 41 of 5,772 | 0 |
| the same on 40 new pages of light and normal faces, 2.5 to 6 mm | 526 of 3,072 | 42 |
| words read by a program that recognizes text, the 85 pages | 82.9 % | 84.7 % |
| the same, the 40 pages | 45.0 % | 58.4 % |
| dots and accents lost, 109 logos and patches | 27 of 79 | 1 |
| the same, 60 new logos | 23 of 116 | 0 |
| the same, 60 dark and low-contrast logos | 27 of 165 | 0 |
| dots and accents lost, 228 of them as JPEG files of quality 70 | 77 of 359 | 24 |
| letters lost, clean and JPEG | 7 and 39 of 3,299 and 3,284 | 0 and 36 |
| jumps, the 85 pages and the 40 | 1,246 and 565 | 1,217 and 462 |
| jumps, the 229 logos clean and 228 as JPEG files | 1,185 and 1,722 | 1,195 and 1,745 |

A letter or a dot is lost when sewn thread covers less than half of it. No plan is newly above 4 fills. 12 of the logos at 6
sizes, from 25 mm to the hoop, are all at 4 or under with the setting on and off. The 109 logos were planned before
M13.125 and all else after it.

Judged blind at every place that changes, before the bound on the colour and the count of the word were settled:

| Pictures | better | level | worse |
|---|---:|---:|---:|
| 109 logos and patches, clean | 28 | 3 | 0 |
| 60 new logos, clean | 21 | 1 | 0 |
| 108 of the 109 as JPEG files | 24 | 23 | 2 |
| 60 new logos as JPEG files | 23 | 2 | 6 |
| 40 new pages of small words | 122 | 96 | 8 |

5 of the 6 were the crowd of scraps, which now stays out. The 40 places of the 60 dark logos were looked at too, not blind,
and none is worse.

What gets worse:

- More thread lies between the letters of small pages, because more letters sew: on the 40 new pages 2,061 threads
  show for 1,799, 3,088 mm of them for 2,915.
- A few dots are reached by a slanted thread from the letter before, where no way up the stem lies on the letter. The 2
  dots of an `ï` are one of these cases.
- 73 scraps of letters in the 288 JPEG plans of the 3 sets sew too, most of them bits of a letter that the file broke
  up. `auto_keep_letters` off leaves them out.
- 1 JPEG design sews its threads in another order, which takes as many thread changes. The white inside its letters now
  sews after the word, and a white thread crosses it. The order chooses among orders with as few changes, and the kept
  dots change what it chooses from.
- At 2.5 mm a word whose letters are nearly all specks still loses some: 38 of the 42 pieces.
- 11 dots of 78 in the first JPEG files are in no shape of the trace, so no rule can keep them.

### Choosing a style

The style stays the person's choice (`REQ-AUTO-150`, M13.42), but for a picture that `stitch` traces and
[recognizes as a photo](#a-photo-recognized-without-a-style). A drawing's [thin parts](#a-drawing-in-its-own-colours) are kept without a style. An `auto` style would choose `logo` or `photo`
from the picture's own measures, and no measure tried chooses well on a varied set. This section keeps
the evidence, measured on 2026-11-20 on `main` at `6c565e4c`.

**What the choice changes.** The 2 styles differed in 2 settings of the rules when this was measured.
Since M13.86 the photo style also sews the background (`REQ-AUTO-221`), and since M13.89 it fills every
shape (`REQ-AUTO-222`). `auto_prefer` of `satin` leans 3 bounds
towards columns. `auto_fill_uneven` off keeps the columns of an uneven part and sews each ragged thin line
as a line where `photo` merges it into its neighbour. So the wrong style costs:

| Picture | In its own style | In the other |
|---|---|---|
| A traced photo | its thin lines merge, and it sews thin | `logo`: 2 to 11 times the area at 3 fills, up to 7.1 fills, the cap out of budget (`SC-W0913`). With the cap's work fixed ([The cap at the end of planning](#the-cap-at-the-end-of-planning)), up to 5.5 fills |
| Flat art, lettering or a drawing | its lines and columns sew as drawn | `photo`: up to 20 % of its detail lost, as lines merge into fills (`SC-I0915`) |

Some designs sew alike in both: a badge of broad flat shapes, a drawing of even lines or a sky of flat
bands doesn't change any part's rule. The 4 traced dogs keep 1 to 5 % less of their detail in `photo`, so neither
style is better on every count.

**The set.** 25 pictures of known style and 3 undecided ones. Drawn in code for this step: flat art in an
even pen, flat art with hard bands of shade, photo-like pictures with soft edges and grain, 2 drawings in an
uneven pen, lettering on a field, and 2 flat pictures photographed, with light that falls off and grain. A
person picks `logo` for the flat art, the drawings, the lettering and the photographed art, and `photo`
for the soft pictures. A person can't place 3: a badge with a soft gradient, and 2 pictures that are half photo and half
flat art. The repository adds the 4 traced dogs, the pear, the traced badge and the lettered patch, and 4
traced photos of flowers, a bird and a building were measured locally. Each was traced by VectorCraft
0.24.1 in 6 colours, 100 mm across, from 1,000 and 500 pixels.

**The measures.** None separates the 2 groups:

- **Flat colour in the picture**, the share of pixels whose neighbours match within 3 levels: 0.80 to 0.96
  for drawn flat art, as a JPEG too, and 0.29 at most for the photo-like pictures. A photographed badge
  reads 0.001, and a dog cut out of its photo on a white ground reads 0.64, so both get the wrong style.
- **Flat colour in the subject**, the ground's colour left out: the dog reads 0.03, but a drawing in an
  uneven pen reads 0.43 from 1,000 pixels and 0.10 from 500, below a furry picture's 0.25.
- **Thin lines drawn evenly**, the roadmap's example: a trace draws every thin line ragged, a pen line
  too. Every picture had 0 to 0.006 of its thin-line area even, and the even shield's 4 lines were the only exception.
- **Small parts**, the share of parts under 2 mm²: 0 to 0.88 for flat art and 0.04 to 0.97 for photos.
  The running dog reads 0.07 at 100 mm, 0.46 at 60 mm and 0 at 150 mm.
- **Uneven parts**, the share of area in parts of several centre lines whose width varies by more than
  0.3: 0.38 for a hand-drawn flower, 0.77 from 500 pixels, and 0 to 0.26 for 5 of the photos.

Even thin lines tell nothing apart. A bound on flat colour, of the picture or of its subject, misstyles 4
of the 19 pictures with a source to measure, and a bound on small or uneven parts 6 or 7 of the 25. Each
bound moves with the picture's pixels and size. Which style sews a picture better can flip too: a lettered disc sewed
572 mm² at 3 fills in `logo` and 87 in `photo` from 1,000 pixels, and 73 and 351 from 500. A picture of
both kinds, such as a label on a photo, wants `logo` on the label and `photo` on the rest, which one style
can't give. Shape settings, marks (`--keep`) and Expand serve such a picture.

**What is said instead.** One notice, `SC-I0923` (`REQ-AUTO-151`, `auto::style`), tells the person that the
choice matters for this design and which way the other style goes. The other style is the preset whose
`auto_fill_uneven` differs from the shape's, with its values set over the shape's settings as `--style`
sets them. The notice counts 2 things:

- **Thin lines.** With `auto_fill_uneven` on, the lines that merged into their neighbours: by default, since
  the photo style fills every line and merges none (M13.89). In the logo style, the
  ragged thin lines that merging would take, found as merging finds them, which stay as they are. A merge
  keeps some of them for the picture's likeness, so the notice says that they may merge.
- **Parts.** Each part is decided again from the measures that decided it, under the other style's
  bounds. A part filled here that the other style sews as satin columns counts with its rule, and a part
  sewn as columns that the other style fills counts too.

The notice names the other style and its settings, and says nothing else: no opinion of which style is
right, and nothing of what the picture shows. A design whose counts are all 0 gets none. It changes no
stitch. The count of the parts plans nothing again, so it leaves out how a fill splits off its narrow
pieces, which `auto_prefer` leans too, and the lines that a merge keeps for the picture's likeness.

**What it costs.** The photo style adds a unit of work for each part and no geometry. The logo style
measures the thin parts of each area once more, as merging would. On the 28 pictures, each planned 3
times in each style before and after the notice, the fastest plans took 3.5 % longer in all in the logo
style and 1.6 % less in the photo style. The time goes to the 4 large traced photos, which took 1 to 8 %
longer in the logo style, where the runs' noise is about 7 %. Every machine file was the same byte for
byte. A label on fur and a building's photo planned with `SC-E0101` in the logo style, before the notice
too.

**What it says on the set.** The notice is silent on the 6 pictures that sew alike in both styles. Among them
are 3 drawn in an even pen and the traced badge. On the
other 22 it speaks in both styles, and its direction is right. Flat art planned as a photo hears that 1 to 5
of its parts, filled by the rule uneven or compact, would keep their columns, and a traced dog planned as a
logo hears that 39 to 52 of its parts would be filled and 14 to 30 of its lines may merge. Its counts
mislead:

- **A count is no weight.** The lettered disc hears of 1 part in each style, though that part, its ring,
  was 572 mm² at 3 fills in `logo` and 87 in `photo`. The lettered patch hears of 5 parts, and the
  lettered sign of 2, where under 2 % of their area sews by another rule.
- **Lines that may merge outnumber those that merge.** The soft fruit in `logo` hears of 14 lines, and 6
  merge in `photo`. The furry picture hears of 234, and 108 merge.

So the notice says that the choice matters and which way the other style goes, not how much it costs.
The previews and `SC-W0913` tell that.


### The grounds of the bounds

The narrowest and the widest satin column are established: digitizing manuals put the narrowest satin at 1
to 1.5 mm, and split a satin stitch at 7 mm to keep its look. The least slenderness, the most a width
varies and the narrowest piece of a fill are StitchCraft's own. Their values come from measurements of 9
pictures, which are 2 traced dogs, 2 traced photos, a pear, 3 emblems and a lettered patch, whose letters all kept
their columns.
Between a slenderness of 2 and 4 the running dog's result moves by 7 shapes of 107. The bound of a
part with arms, 1.4, lies between what was measured on 2026-11-15. Drawn bands, leaves, crosses and letters measure at
most 1.0, the lettered patch's letters at most 1.19, and the dogs' parts that sew as columns at most 1.23.
Drawn stars of 4, 5 and 6 points measure 1.61 to 2.62, and 5 blobs of the dogs' fur 1.51 to 2.11. MC-8 confirms the
defaults or changes them.

### What it costs

Measured on the 4 traced dogs on 2026-11-14, against the step before (`tests/auto_photos.rs` records the
numbers):

| Traced dog | Shapes sewn as satin columns | As fills | Jumps | Thread changes | Slivers | Bare |
|---|---:|---:|---:|---:|---:|---:|
| On turf, 6 threads | 64 to 27 | 4 to 45 | 124 to 82 | 10 to 12 | 4 to 0 | 0.204 to 0.020 % |
| On turf, 9 threads | 73 to 31 | 3 to 49 | 143 to 94 | 12 to 22 | 10 to 1 | 0.346 to 0.097 % |
| Running, 6 threads | 59 to 21 | 6 to 47 | 113 to 81 | 12 to 16 | 3 to 1 | 0.107 to 0.026 % |
| Running, 9 threads | 79 to 29 | 7 to 60 | 135 to 112 | 18 to 28 | 2 to 0 | 0.073 to 0.001 % |

The satin stitches that lean along their column (`SC-W0208`), which a fan sews, fell from 26 to 34 a dog to
4 to 8. The thread changes rose with M13.21, and each is a rethread by hand on a machine with one needle.
A design of many small fills has many lines, each of which sews after the fills it borders. M13.22
searches for the order that changes thread least, and the dogs changed thread 8, 12, 8 and 12 times
([Sewing order](#sewing-order)). Measured then, on 2026-11-14, with `auto_fill_uneven` off they changed thread 6, 9, 7 and 10 times and
jumped 113, 135, 105 and 132 times, where they jumped 84, 91, 79 and 108 times as planned. The switch trades
thread changes for jump threads. Each later step's thread changes are recorded in `tests/auto_photos.rs`.

M13.27's rule for a part with arms fills 5 parts of the dogs that sewed as columns, blobs of fur 2 to 13 mm²
large, and the 2 stars of the lettered patch. Measured on 2026-11-15 against the step before, the thread
changes stay as they were:

| Picture | Parts that moved | Stitches | Jumps |
|---|---:|---:|---:|
| Dog on turf, 6 threads | 2 | 10464 to 10420 | 84 to 79 |
| Dog on turf, 9 threads | 0 | 11158 | 91 |
| Running dog, 6 threads | 1 | 11331 to 11330 | 79 |
| Running dog, 9 threads | 2 | 13108 to 13115 | 108 to 106 |
| Lettered patch | 2 | 25333 to 25340 | 37 |
| Alpine Night, the demo's badge | 2 | 5419 to 5443 | 9 |

### Shapes whose width swells and tapers

Built in M13.59 (`REQ-AUTO-174`, `REQ-AUTO-175`). A shape whose width swells and tapers sews as one fill
with its outline, and a piece of a broad part whose width falls to a point stays in the part's fill. A satin
column that narrows to a point still ends blunt: holding its pull compensation was measured and left out
(below). The owner reviewed 18 drawings
sewn by automatic digitizing on 2026-11-21, and 3 of her notes have one cause, the choice between a satin
column and a fill for a shape whose width changes along it:

- 2 leaves of one kind, mirrored, sewed differently: one as a fill with an outline, the other as a satin
  column without one. The demo badge's lake, a flat top over a curved bottom, 5.6 mm at its widest, sewed as a
  column without an outline beside fills that have one.
- A crescent sewed as a fill in its middle with a satin column at each tip. The tips zigzagged unevenly,
  and a line showed where their stitches met the fill's rows.
- The rays of a sunrise, narrow wedges, ended blunt.

#### The rules today, measured

Measured on 2026-11-22 on `main` at `1952f48c`, on the 18 drawings, the repository's SVG fixtures and
traced documents, the engine's set of 16 designs with the TS-13 sheets, 18 sheets of letters (3 fonts at
3 heights, drawn and traced) and 4 traced photos measured locally. Each row counts the parts of one centre
line whose width varies by more than 0.3 of itself, and the pieces cut from broad parts:

| Cause | Drawings and fixtures | Dogs and pear | Engine's set | Photos |
|---|---:|---:|---:|---:|
| One line is held to no evenness, so it sews as a column (a pointed oval, a leaf, a ray) | 10 | 15 | 6 | 22 |
| Its column is refused for crowding, more than 2 mm of one rail to 1 mm of the other, so it is filled | 11 | 53 | 0 | 35 |
| A tapering piece of a broad part leaves the fill as a column (a crescent's tips, a star's points) | 8 | 2 | 21 | 2 |
| Its points lie far from the line on both sides, so it is filled by the rule for arms (a small star) | 7 | 3 | 0 | 7 |

- **Twins.** The 2 leaves measure alike: 3.66 mm wide, slenderness 4.0 and 4.1, width varying by 0.39 and
  0.39. The column of one is refused for crowding at 2.11 mm to 1 mm. The other's column
  measures under that bound of 2. Of 773 pairs of like parts in one design (area and widest within 10 %, width within 5 %,
  varying within 0.05 of each other, as many lines), 3 outside the letters sewed differently: the leaves
  and 2 pairs of specks 1.2 mm wide in a traced photo, each by the same crowding bound. The letters' 81
  pairs are different letters.
- **Columns of pointed ovals.** A part of one line isn't held to its evenness (`REQ-AUTO-032`). A pointed
  oval 4 to 6 mm wide sews as one column when its rails don't crowd. Such a column sews no outline, since the outline goes
  round fills only (`REQ-AUTO-051`).
- **Pieces.** A broad part's narrow pieces leave its fill (`REQ-AUTO-019`). Each piece is narrower than
  4 mm by the cut, so a crescent's tips and a star's points sew as columns beside the fill, and their stitches meet
  the fill's rows along the cut.
- **Blunt points.** A column moves each needle point out by its pull compensation, 0.4 mm, however narrow
  the stitch. 0.5 mm from a ray's point the ray is drawn 0.13 mm wide, and it sews 0.91 to 1.00 mm wide.
  A filled leaf with its outline sews 0 to 0.25 mm wide there.
- **Letters.** No part of one line in the letters varies by more than 0.3 of itself.

#### The candidates, measured

Each was prototyped behind a switch and planned on every input of the set, against `main`: the CLI's set of drawings,
fixtures, documents and photos, and the engine's set apart from it. Area is at the cap (3.25 fills) or above.

| Candidate | Parts that change kind | Area above the cap | Above 4 fills | Thickest | Jump threads | Stitches |
|---|---|---|---|---|---|---|
| a. A part of one line held to the evenness bound, 0.3, and filled whole | 17 of the drawings and fixtures, 17 of the dogs and pear, 18 of the engine's set, 24 of the photos | drawings 106.3 to 100.8 mm², documents 373.8 to 364.3, photos 65.2 to 35.2, TS-13D 18.25 to 4.25 | photos 1.2 to 0 mm² | same or lower everywhere | drawings 125 to 119, photos 1,103 to 1,085 | +0.2 % |
| b. Only a broad part's tapering pieces stay in its fill | 7, 2, 18, 2 | drawings 104.5, photos 58.9 | same | same | drawings 124 | same |
| d. A column's pull compensation held to 40 % of each stitch's width on each side | none | drawings 106.5, documents 362.1, photos 56.2, badges 7.5 to 9.5 | same | 3.9 to 4.0 on one dog, pear 3.99 to 3.84 | same | same |
| n + b + d. As a, for a part at least 4 mm wide somewhere, with b and d | 9, 2, 18, 2 | drawings 101.0, documents 360.1, photos 48.8, TS-13D 4.25 | photos 1.2 (as today) | as with d | drawings 124, photos 1,102 | same |

No candidate raises a design above 4 fills that sewed under it. The traced patch sews 4.2 fills and 2 photos
4.2 and 4.4 with each of them, as today.

- **Points.** 0.5 mm from each drawn point, the sewn width falls from 0.91 to 1.00 mm to 0.00 to 0.34 mm
  for the rays with a, and to 0.20 to 0.32 mm with d. The lake's and the leaf's points sew 0.00 to 0.34 mm
  wide as fills.
- **Twins.** With a, n or b no like pair outside the letters sews differently, but the 2 pairs of specks
  1.2 mm wide in the photo, which stay narrower than 4 mm and still meet the crowding bound.
- **Letters.** a and n don't change any letter. d changes 16 of the 18 sheets: 129 fewer stitches of 333,608,
  their area above the cap 514 to 512.5 mm², and the thickest spot of 2 sheets of small letters from 3.77
  to 3.88 and 3.5 to 3.7 fills. TS-13A, B and E sew as they do today with every candidate.
- **Bare fabric** is the same on every design of the engine's set with every candidate.
- **Time.** Planning the drawings and the dogs took 15.4 s, 17.3 s with a and 16.8 s with n + b + d, the
  fastest of 2 runs each, where runs differ by about 10 %.

What a person sees (previews of the night, the flower, the sunrise and the badge, today and with n + b + d,
looked at whole and close up):

- **Better.** The crescent is one fill whose outline runs to both points, its rows even to the tips. The
  leaves sew alike. The lake is filled and outlined to its points as the shapes round it are. The rays
  narrow to a point.
- **Worse with a.** Filled, a ray 1.8 mm wide is rows of 1 or 2 stitches inside an outline, and reads as
  striped. Its outline joins the next ray's with a running stitch: 5 stitches, 14.8 mm of yellow thread,
  lie on the sky outside the sun, where today a jump thread is cut. n keeps the rays as columns.
- **Still wrong.** Jump threads cross the crescent's lower point and the sky between the rays, as they do
  today. A star's points, a crescent's tips and a ring's seam were not looked at beyond these 4 designs.
  d raises 2 sheets of small letters by 0.1 to 0.2 fills, under 4.

c, deciding like parts together, isn't needed on this set. With the rules above only the crowding
bound still parts twins, on specks. e, an outline round a column among outlined fills, isn't needed either:
with n no column 4 mm or wider is left of a pointed oval. The remaining columns keep about one width (bars,
rings, strokes, letters) or are narrower than a fill's narrowest piece (rays, strands of fur).

#### The rules

The owner chose n + b + d on 2026-11-22. n and b are built by the settings there are. d was built, measured
with M13.60 on main, and left out of the step on 2026-11-22: it made a design sew above 4 fills.

- **A part of one line** at least `auto_min_fill_width_mm` (4 mm) wide somewhere, whose width varies by
  more than `auto_max_unevenness` (0.3) of itself, is filled whole when `auto_fill_uneven` is on: a leaf, a
  lens, a petal. Its outline draws its points (`REQ-AUTO-174`). A narrower one keeps its column.
- **A piece of a broad part** whose width varies by more than `auto_max_unevenness` stays in the part's
  fill. An even piece, a lollipop's stick or a balloon's string, leaves it as before (`REQ-AUTO-175`).

`auto_prefer` moves both bounds, so `satin` keeps a leaf 5.4 mm wide and varying by 0.39 a column. The
`logo` style, with `auto_fill_uneven` off, keeps every part of one line a column as today. A tapering
piece stays in its fill in every style. The piece rule is part of one shape's treatment, and a drawing in
strokes has no broad part to cut. A shape that should sew otherwise names its stitch: `auto_stitch` of
`satin` sews a narrow part as columns, and `fill` fills the shape whole. Both exist today. One part of a
shape can't be set apart from the others, and Expand serves that.

What changes besides: `REQ-AUTO-032` no longer exempts a part of one line, and the star points of
`star.svg` and TS-13C sew in their fills. The leaf of the rules' fixture `rules.svg`, 4 mm wide at most,
keeps its column.

How it is built. The rules measure a part of one line against a fill's narrowest piece only when its width
varies by more than the bound and uneven parts are filled (`Measures::fill_wide`, in
`auto::columns::measured`): that shrinks the part once, and other parts cost nothing more. A piece that
tapers is kept in the fill as the narrow parts are sorted (`auto::narrow`), and its shape's `auto_stitch`
of `satin` keeps it a column.

#### Built, measured on main with M13.58, M13.60 and M13.61

Measured on 2026-11-22 on main at `0cd6362a`, which has M13.58's satin edges, M13.60's column ends and
M13.61's wheels, against the build, on the set above. Area is at the cap (3.25 fills) or above:

| Set | Area above the cap | Above 4 fills | Jump threads |
|---|---|---|---|
| The 18 drawings | 64.6 to 61.8 mm² | none, as on main | 125 to 124 |
| The fixtures | 2.7 to 1.2 mm² | none | 63 to 59 |
| The traced documents | 363.7 mm², as on main | none | 335 to 334 |
| 4 photos | 59.3 to 52.8 mm² | 1.2 mm², as on main | 1,103 to 1,101 |
| The engine's set | 121.25 to 105.25 mm² | none | 171 to 167 |
| 18 sheets of letters | 571.5 mm², as on main | 13 mm² on one sheet, as on main | 2,026, as on main |

- **Points.** The crescent's, the leaves' and the lake's points sew 0.00 to 0.35 mm wide as fills. The
  leaves sew alike. Letters sew as they did.
- **TS-13D.** The white disc round the abutting emblem's star is a ring whose width varies between the
  star's points, of one line and wider than 4 mm in places. It is filled whole under the star now, and the
  star sews on it with its points whole. The sheet's thickest spot falls from 3.97 to 3.79 fills, and its
  area above the cap from 19.25 to 3.25 mm². M13.61 left it a column, since its rails differ by 1.12 times.
- **Thickness.** No design's thickest spot rises on the engine's set, the dogs or the letters. The
  traced dog on turf in 6 threads sews 50.25 mm² at 3 fills or more, where it sewed 52.25.
- **Worse.** The flower's right leaf, filled with its outline over the stem's column, sews 1.2 mm² above
  the cap, where main sews none, and its thickest spot rises from about 3.5 to 3.6 fills.
- **Time.** Planning the drawings and the traced documents took 25.08 s on main and 25.13 s with the build,
  the fastest of 4 runs each on a machine busy with another build. Another round of 3 runs measured 3.2 %
  more, within the noise of such runs.
- **Points that stay blunt.** A satin column that tapers to a point, as a sun's ray does, still ends about
  0.9 mm wide 0.5 mm from its point, since pull compensation moves each needle point 0.4 mm out however
  narrow the stitch. Holding the compensation to 40 % of the stitch's width pointed the rays, 0.00 to
  0.32 mm wide there, and lowered the area above the cap of the traced documents from 363.7 to 344.4 mm².
  It also raised 5 designs' thickest spots by up to 0.09 fills, and a traced dog sewn with its details last
  went to 4.008 fills. It was left out, and a column's point is a step of its own.
- **A crescent's points.** The outline runs through each point once, in along one edge and out along the
  other (`REQ-AUTO-175`'s case). The fill's last rows reach to 0.2 mm from the point, and their turns run
  0.1 to 0.2 mm beside the outline for the last 0.5 mm. In a preview they read as a fork. They lie under the
  outline's thread, which is 0.4 mm wide. Holding a fill back from an outline at its points would move
  every outlined fill, and is left for a step of its own.

M13.58 keeps a column's spacing on the inside of a bend and pulls stitch ends in only where a spot would
sew above 4 fills. A pointed oval sewn as a column fans its stitches round its ends, and M13.58 would open the
outside of that fan. Filled, the oval has no fan, so the 2 steps meet only on the columns n keeps.

### Outlines drawn 2 ways

The rules measure a part's geometry. Until M13.53 the result also depended on the outline's drawing: how
many points it has, where they fall and where a ring starts. The same outline drawn 2 ways that sew alike
within a thread's width could sew by 2 rules. Every step that touches outlines then reshuffled which
shapes were columns, and its own effect couldn't be seen through that noise. Measured on main `6f5703b7`
(2026-11-20).

#### Causes in the code

Each finding below has its smallest pair of outlines drawn by hand, at most 0.02 mm apart, which sew by
2 rules today. They are the cases of `REQ-AUTO-135` to `REQ-AUTO-138` (`tests/auto_drawing.rs`).

- **A cap or a tip.** An end of a centre line is a cap when its corner lies inside the circle on its chord,
  edge included ([centre lines](algorithms/centre-lines.md#strips-junctions-and-ends)). A square corner lies
  exactly on that circle. A bar 2 mm wide and 12 mm long whose corner moves 0.02 mm towards its middle
  leaves the 2 corners beside it at 89.6°, outside the circle. That end becomes a tip, the line runs on into
  a corner, and the end's other corner lies 1.40 times as far from the line as the bar's widest circle
  reaches. The bar sews by the rule arms, as a fill, where drawn square it sews as a column.
- **Every point goes into the triangulation.** The triangulation cuts long edges but keeps every point
  of the outline. Points added along an edge change its junctions and where the rungs fall, and rungs that
  cross are held in place into a fan, which the crowding test sees. A bar whose end leans 0.02 mm sews as a
  column drawn with 4 corners and is refused for crowding drawn with a point every 0.1 mm, 2.98 mm of one
  edge to 1 mm of the other. A wedge does the same at 3.4 mm, and a quarter ring at 2.66 mm.
- **A column read back.** A part's columns are drawn with rails and rungs and read back as any satin column
  is read, to within a millionth of a millimetre (`generators::satin::drawn`). When one rung reads back
  otherwise the whole part is refused and filled (`SC-I0902`). An L or a T with one end corner moved
  0.02 mm is refused so. A T whose stem joins its bar 0.02 mm off square is refused when its ring starts at
  another corner.
- **Direction and place.** A ring drawn the other way round doesn't change a rule on any picture, and a
  whole picture moved 0.05 mm changed 2 shapes of more than 10,000.

#### The measure of stability

The probe draws every automatic shape of a picture again in 6 ways, within 0.02 mm of the drawing. A curve split
in 2 at its middle is the same curve with twice the points. A dense drawing has a straight piece every 0.1 mm.
A jittered one has every point moved 0.02 mm in a direction its position chooses, so that a point that 2 shapes
share moves alike in both. The others start each ring halfway round, draw it the other way, or move the
picture 0.05 mm. A shape changes when the rules of its parts change, specks aside. The set is the
repository's traced pictures, the traced lettered patch and the hand-made pairs, 392 shapes, and 558 letters
of 3 fonts at 3 heights, as drawn and as traced from pictures of them. A local set of 4 traced photos,
8,833 shapes, is never committed.

| Set | Shapes | Split | Dense | Jittered | Started elsewhere | Reversed | Moved | Any |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Pictures | 392 | 37 | 108 | 64 | 17 | 0 | 0 | 163 |
| Letters | 1,116 | 91 | 174 | 180 | 5 | 0 | 1 | 324 |
| Photos | 8,833 | 165 | 242 | 313 | 32 | 0 | 1 | 489 |

Each of the 4 traced dogs has 27 to 38 of its 69 to 92 shapes change. A shape whose measure lies within
10 % of a bound of the rules may fall either way however the outline is drawn, and no rule can keep it
steady: 70 of the pictures' 163 and 126 of the letters' 324 are so. In 346 of the photos' 489 a column
can't be drawn under one of the drawings.

#### A fix, prototyped

The prototype measures and draws each part on its outline drawn again in one standard way:

- **Thinned.** A point goes when the ring without it stays within 0.05 mm of every point it had between its
  neighbours. The point whose leaving moves the ring least goes first, a tie going to the lower point.
  A point whose triangle with its neighbours holds another point of the part stays, so that no ring comes
  to cross another. The result doesn't depend on where a ring starts or which way it runs.
- **Evenly spaced.** Between its corners, where it turns by more than 30°, each ring is cut again into
  even pieces no longer than its area over its perimeter, from its lowest point when it has no corner.
  A run between 2 corners is cut into twice as many even pieces until it lies within 0.05 mm of the
  thinned ring. Without that, a large part's pieces cut across its curves, and its fill laid 9 stitches
  over its neighbour on a dog of 6 threads.
- **A cap within 0.05 mm.** An end is a cap when its corners lie within 0.05 mm outside the circle on its
  chord.
- **A rung left out.** A column that reads back otherwise is drawn again without the first rung whose
  leaving makes it read back, and refused only when none does.

With all 4, the shapes that change fall from 163 to 98 on the pictures and
from 324 to 38 on the letters. Drawing more points changes 6 letters where it changed 174. Of the 98 left,
39 have a measure within 10 % of a bound and 21 a column that can't be drawn. On the photos the count
falls only from 489 to 389, and 203 of those have a column that can't be drawn under one of the drawings. The letters as drawn and as
traced sew by other rules 20 times, against 32 today. Without the even spacing the counts are 114 and 109, and without the rung left out a few more.

#### The fix on today's outlines

The fix alone, on the outlines as drawn today, moves 66 of the pictures' 374 shapes from one kind of stitch
to another, 47 without the even spacing, most of them from a fill to satin columns. It moves 81 of the 1,116
letters, 61 of them so.
The column the knife edge refused today is now drawn, and it costs thread:

| Picture | Area at 3 fills, mm² | Thickest spot, fills | Jump threads | Stitches astray |
|---|---|---|---|---|
| Dog on turf, 6 threads | 54.3 to 64.8 | 3.87 to 3.99 | 60 to 54 | 4 to 7 |
| Dog on turf, 9 threads | 63.8 to 66.8 | 3.97 to 3.83 | 62 to 66 | 3 to 1 |
| Running dog, 6 threads | 53.5 to 79.0 | 3.92 to 3.99 | 49 to 45 | 1 to 20 |
| Running dog, 9 threads | 94.0 to 133.5 | 3.98 to 4.11 | 64 to 63 | 4 to 7 |
| Traced pear | 10.5 to 8.8 | 3.99 to 3.87 | 2 to 3 | 0 to 4 |
| Traced lettered patch | 420.0 to 498.5 | 4.25 to 4.56 | 42 to 49 | 0 |

On the photos the fix alone changes the kind of stitch of 212 of 8,833 shapes, adds 1.5 to 3 % to the
stitches and 2 to 9 % to the jumps. The badge sews as it did. Stitches change by up to 4 %, and planning takes as long. Without the even spacing
the area at 3 fills of the dogs and the patch rises by 9 to 36 % too, and planning takes 40 % longer. On the traced patch the A
and the M of its upper word, filled today, sew as satin columns that fan and cross, which looks worse, and the
likeness falls by 2.2 %. Many of the knife edges refused poor columns today, and a stable rule keeps
those columns unless the column test also changes.

#### A column judged as it sews

The knife edges above refused many poor columns by accident. A test in their place has to judge the
column on the stitches it will sew, so that the outline's drawing can't change the verdict. The
prototype samples each column's stitches as the rules pair its rails, one every 0.4 mm, and measures them:

| Measure | What a sewer sees |
|---|---|
| Crossing | A stitch crosses one of the next 5 away from their ends |
| Lean | The angle between a stitch and square to the way the column runs |
| Fan | The most of one rail paired with 1 mm of the other |
| Swing | How much the stitches' lengths spread: 90th percentile less 10th, over the median |
| Slope | The most a stitch's length changes per millimetre the column runs |
| Aspect | How many times as long as wide the column is |
| Outside | The share of the stitches' length more than 0.1 mm outside the part |
| Bare | The share of the part's inside, 0.15 mm in from its edge, that no stitch covers |

Lean, fan, swing and slope are also taken on the column's body, a median width or more from each end,
because a column's ends fan by design where they run under another column.

The trade sets satin's width and leaves its shape to the digitizer's eye. Wilcom gives about 10 mm as the
widest satin and 12 mm at most, and uses fill for large areas
([stitch techniques](https://wilcom.com/resources/blog/embroidery-stitch-techniques)). Another guide gives
0.8 to 8.9 mm, satin for most lettering and fill from about 2.5 mm
([stitch types](https://web.archive.org/web/2026/https://forum.embroideres.com/blogs/entry/180-machine-embroidery-stitch-types-and-limitations)).
Wilcom's turning satin turns its stitches evenly along the shape, tighter at pointed ends
([turning stitches](https://docs.wilcom.com/embroiderystudio/e4/en/MainHelp/Digitizing/input/Digitize_columns_of_turning_stitches.htm)).
Ink/Stitch, read at `d59c9ab`, checks a satin column's rails and rungs as drawn and warns about a column
narrower than 0.3 mm. It doesn't judge how the stitches lie, because a person draws each column.

The measures were taken on 4 groups. The columns that main makes and the redrawn outline keeps were
taken as mostly good, and the columns that only the redrawn outline makes as often poor. The 832 columns
of the 2 built-in fonts are digitized by hand. Letters as drawn and as traced are twins. The groups
overlap on every measure:

| Group | Columns | Body fan, 90th / most | Body swing, 90th / most | Body lean, 90th / most, ° |
|---|---:|---|---|---|
| Kept, pictures | 40 | 4.6 / 5.5 | 0.74 / 1.35 | 19 / 21 |
| Kept, letters | 748 | 5.8 / 20 | 0.57 / 0.79 | 22 / 53 |
| Added, pictures | 31 | 3.1 / 10 | 1.04 / 1.34 | 23 / 36 |
| Added, letters | 64 | 12 / 20 | 0.62 / 0.78 | 33 / 50 |
| Built-in fonts, by hand | 832 | 1.9 / 3.3 | 0.21 / 1.68 | 34 / 70 |

No stitch crosses in any kept column, and 1 added picture column and 1 photo column cross. The
columns that main makes fan more than those digitized by hand: the 90th percentile of the kept letters'
body fan is 5.8, and the hand-digitized fonts' 99th percentile is 3. A shape measured within 10 % of a
bound may fall either way however it is drawn. With the bounds below, 133 of 965 judged parts lie within
10 % of the fan bound, 68 of the body swing bound and 53 of the body slope bound.

The hand-digitized bounds, taken from the built-in fonts' 99th percentile, let no stitch cross another
and bound the body's lean, fan, swing and slope at 35°, 3, 0.55 and 0.9, with swing within 1.2,
outside within 1 % and bare within 10 %. The letter-keeping bounds keep the columns of the letters that main keeps: body lean 45°, fan 12, body
swing 0.8, body slope 1.8, outside 2 % and bare 20 %. The shift test, the whole picture moved 0.05 mm,
gives the noise: up to 8.5 mm² of area at 3 fills and 0.37 fills at the thickest spot.

| Picture | Area at 3 fills, mm²: main, redrawn, redrawn and judged | Thickest spot, fills | Stitches astray | Jump threads |
|---|---|---|---|---|
| Dog on turf, 6 threads | 54.3, 69.0, 42.5 | 3.87, 3.99, 3.85 | 4, 4, 3 | 60, 59, 55 |
| Dog on turf, 9 threads | 63.8, 64.3, 41.8 | 3.97, 3.83, 3.69 | 3, 1, 3 | 62, 64, 59 |
| Running dog, 6 threads | 53.5, 68.3, 59.3 | 3.92, 4.00, 3.94 | 1, 2, 1 | 49, 54, 53 |
| Running dog, 9 threads | 94.0, 121.3, 65.0 | 3.98, 3.99, 3.99 | 4, 6, 4 | 64, 57, 55 |
| Traced pear | 10.5, 4.0, 4.0 | 3.99, 3.40, 3.40 | 0, 0, 0 | 2, 2, 2 |
| Traced lettered patch | 420.0, 500.8, 431.8 | 4.25, 4.56, 4.56 | 0, 0, 1 | 42, 50, 39 |

The badge sews as on main. Judged by the hand-digitized bounds, the pictures' area at 3 fills falls
below main's on 4 of the 6 and rises 5.8 mm² on the running dog, within the noise. The patch rises
11.8 mm², and its thickest spot 0.31 fills. The patch also gains 1 stitch astray, and loses 2.2 % of its
likeness with the even spacing. The same 38 shapes of the patch are sewn. On the patch the lower word sews
cleaner than on main while the C and the H of the upper word sew rougher. Of the 1,116 letters,
391 move from satin columns to a fill, and their joins pile less thread: by M13.47's measures the share
of joins more than 1.5 times as thick as their stroke falls in every kind of join, from 0.29 to 0.68 on
main to 0.14 to 0.51. Other measures of the joins get worse. The area sewn twice, over the stroke's width
squared, rises at corners from 0.21 to 0.38 and on curves from 0.23 to 0.30. Stitches shorter than 0.5 mm
rise from 0.62 to 1.63 a join on curves and from 0.78 to 1.38 at corners. Filled at 12 mm the letters look
clean, but the trade sews most lettering in satin for its sheen.

The bounds are knife edges too. Under the 6 drawings, 165 of the pictures' 392 shapes and 324 of the
1,116 letters change rule on main, and 100 and 38 with the first prototype. The redrawn outline whose runs
lie within 0.05 mm of the thinned ring leaves 102 and 55. Judged by the hand-digitized bounds, 99 and 173
change: jittering alone moves 133 letters, most between a column and a fill. Judged by the
letter-keeping bounds, 99 and 95 change. The letters as drawn and as traced sew by other rules 68 times
with the hand-digitized bounds, against 32 on main and 22 with the redrawn outline alone. The
letter-keeping bounds change only 53 letters to a fill, and leave the patch's area at 500.8 mm², as
without a test.

On the 4 traced photos the hand-digitized bounds lower the magnolia's area at 3 fills from 217.5 to
198.8 mm². They raise the coleus's from 306.3 to 336.0 mm², the goose's from 156.8 to 179.3 mm² and the
coleus's thickest spot from 4.16 to 5.31 fills, as the redrawn outline alone does.

So no set of bounds meets the step's bar on the pictures and the letters together. The area at 3 fills
comes with every column the redrawn outline adds, poor or not: a well-formed narrow column adds 2.8 to
11 mm², because it lies on its neighbours' 1 mm overlaps. The hand-digitized fonts' columns keep a body fan
within 3 and a body swing within 0.55 on the same kinds of letters, so the columns that look poor fan
where the rules place their rungs.

#### Rungs placed and less overlap

A third prototype kept the outline drawn again, with its even spacing, and changed 2 things in place of a
test. It was measured on the same set as the first 2.

**Rungs placed from the rails.** The rungs come from the 2 rails alone, not from the triangulation. Both
rails are sampled at even steps of at most 0.1 mm. The rungs follow the pairing of the rails that runs
forward on both and makes the stitches shortest: the sum of each rung's length times how far the centre
moves on. Every such pairing moves the centre the same distance in all. The shortest one lies square
across a straight column and turns about the inside of a bend. Its rungs run forward on both rails, which keeps
them from crossing there.
Taken as it is, it piles a bend's stitches on the inner corner: one column of the running dog fanned 20
to 1. So the pairing is eased. How far one rail runs ahead of the other is averaged over the column's
median width on each side, which keeps both rails running forward and spreads a bend's turn over 2 widths.
A rung is kept every millimetre of the centre line.

On the columns that the outline drawn again makes, the eased rungs lower the body fan's 90th percentile
from 3.6 to 1.9 on the pictures and from 4.5 to 2.4 on the letters. The share of columns within the
hand-digitized bounds rises from 0.74 to 0.81 on the pictures and to 0.87 on the letters. The stitches lean
more: the body lean's 90th percentile rises from 19° to 26° on the pictures and from 15° to 26° on the
letters, and 5 picture columns and 2 letter columns
cross where 2 and none did. Easing over 2 or 3 widths leans and crosses more. Placed rungs also crowd
less, so fewer parts are refused: judged on them, the pictures make 154 columns where they made 120, and
the running dog's area at 3 fills rises from 94 to 130 mm². So the prototype chooses each part's rule on
the rungs as found and sews its columns on the placed rungs.

**Less overlap under a part's column.** An area sewn before a part's satin column reaches its whole overlap
of 1 mm under it, and is cut away under it only 1 mm inside the column's edge. A column narrower than
2 mm then lies whole on the area, and with its own underlay and top stitches the spot sews 3 fills. A
column's stitches reach its pull compensation of 0.4 mm past both rails because the thread pulls it in
that far, and an area's rows pull in as far across them. So an area under the column has to lie only its pull
compensation inside the column's edge, and the prototype keeps 0.4 mm of it there. On
main this alone lowers every traced picture's area at 3 fills, the patch's from 420 to 278.5 mm². The
fabric measure doesn't find a gap with 0.4 mm kept, or with none kept, because it doesn't pull stitches in:
a sew-out has to show how much a column needs. Keeping 0.2 mm would hold the dogs' area within the noise
of main's, but no measure gives 0.2 mm, so it would be tuned to them.

| Picture | Area at 3 fills, mm²: main, third prototype | Thickest spot, fills | Stitches astray | Jump threads |
|---|---|---|---|---|
| Dog on turf, 6 threads | 54.3, 64.3 | 3.87, 3.94 | 4, 5 | 60, 57 |
| Dog on turf, 9 threads | 63.8, 59.5 | 3.97, 3.85 | 3, 2 | 62, 64 |
| Running dog, 6 threads | 53.5, 61.8 | 3.92, 4.05 | 1, 1 | 49, 54 |
| Running dog, 9 threads | 94.0, 112.0 | 3.98, 4.00 | 4, 7 | 64, 57 |
| Traced pear | 10.5, 3.0 | 3.99, 3.74 | 0, 0 | 2, 2 |
| Traced lettered patch | 420.0, 400.5 | 4.25, 4.28 | 0, 1 | 42, 50 |
| Traced magnolia, photo | 217.5, 226.3 | 4.22, 3.97 | 2,880, 2,901 | |
| Traced coleus, photo | 306.3, 338.0 | 4.16, 5.31 | 82, 94 | |
| Greylag goose, photo | 156.8, 207.3 | 4.37, 3.80 | 2,373, 2,381 | |
| Traced castle, photo | 91.8, 96.3 | 3.82, 4.53 | 1,939, 1,931 | |

The badge sews as on main, and planning takes 5 % longer. The third prototype misses the bar in each of
its parts. The running dog's area at 3 fills rises 18 mm² and the other dog's 10 mm², where the noise is
8.5 mm², and 2 photos rise 32 and 50 mm². The coleus's thickest spot rises 1.15 fills and the castle's
0.71, as with the outline drawn again alone. The running dog gains 3 stitches astray and the patch 1,
which the even spacing brings. Under the 6 drawings 101 of the pictures' shapes and 54 letters change
rule. The outline drawn again alone gives 102 and 55, and the bar is fewer than 100 and 38. The letters as drawn and as traced sew by other
rules 22 times, against 32 on main. By M13.47's measures of the joins, the share of joins more than 1.5
times as thick as their stroke rises at apexes from 0.62 to 0.70 and at crossings from 0.68 to 0.71, and
falls a little at most other kinds. By eye, a placed column lies straighter than main's (the black column
on the dog on turf), but the patch's A and M of the upper word and its T and LEM of the lower word sew as
rougher satin where main fills them cleanly. Serif letters sewn as satin lose their serifs.

So placing rungs well helps the columns it is given, and keeping less overlap under a part's column takes
thread away on main as much as with the outline drawn again. The same measures fail as before. The area at 3
fills comes with the columns that the outline drawn again adds, wide ones too, and with the fills it
reshapes. The 2 photos' thickest spots and the stitches astray come with the outline drawn again and its
even spacing, not with any column.

#### The step stopped

The owner chose on 2026-11-20 to stop the step after these 3 rounds, and main's rule stays. No prototype
meets the step's bar. Measured against main on each round's base, the outline drawn again alone raises the
area at 3 fills by up to 29 % and sews the patch's letters with fanned columns. A refusing test with fixed
bounds adds knife edges of its own and fills 391 letters. Rungs placed from the rails, with less overlap
under a part's column, still raise the dogs' and 2 photos' area and the stitches astray.

2 findings may become steps of their own:

- **Less overlap under a part's satin column.** Keeping only the pull compensation, 0.4 mm, lowers main's
  own area at 3 fills: the patch's falls from 420 to 278.5 mm² on base `efb23abe`. A sew-out has to show
  how much overlap a column needs before a profile may change.
- **Rungs placed from the rails on the columns main already makes.** Placed rungs fan less (the 90th
  percentile of the fan falls from 3.62 to 1.87 on the pictures) but lean more and cross more. They were
  measured only with the outline drawn again, never alone.

The step opens again only with a rule that keeps the drawing out of the choice and doesn't raise the area
at 3 fills, measured on every picture and letter of the set. The prototype's choices would then stand as they were measured: a
tolerance of 0.05 mm, a quarter of a running stitch's own tolerance of 0.2 mm and 2.5 times the jitter
measured; a column that reads back otherwise fixed where it is built, since leaving out its rung hides the
cause of most of the photos' changes; and every automatic part measured on its outline drawn again, with
no setting to turn it off.

#### What isn't built

Nothing: `REQ-AUTO-135` to `REQ-AUTO-139` are planned, and their cases are marked planned. The cases of
`REQ-AUTO-135` to `REQ-AUTO-138` fail on main. The case of `REQ-AUTO-139` passes on main: it measures
each column's stitches in the plan against the bounds that a rule which reopens the step must keep. The 3 prototypes' code and the
measures are kept with the step's notes, not in the repository.

### Wide columns

A part between 7 and 10 mm wide that is otherwise a good column, a border or a bar, sews as one satin
column whose stitches split at 7 mm (M13.54, `REQ-AUTO-152` to `REQ-AUTO-156`), once a person raises
`auto_max_split_satin_width_mm`. The owner chose this in the stitch-rules work, so that a wide border keeps
satin's sheen where a fill reads flat. It is off by default (`auto::wide`).

**What the trade does.** Digitizing software splits a satin stitch longer than about 7 mm, which would lie
loose and snag, into shorter ones. Wilcom's Auto Split is "used primarily to prevent long stitches
in wide columns", with the tip "Use a length of 7.00 mm to preserve the satin effect"
([split satin stitches](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Quality/quality/quality-17.htm)).
It "distributes needle penetrations in a random pattern so that they do not form a line down the middle of
the shape" ([long satin stitches](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Quality/quality/quality-16.htm)).
BERNINA's Satin Special spreads its splits at random for the same reason
([split long stitches](https://softwarehelp.bernina.com/en/MainHelp/PART_Digitizing/stitches/stitches-14.htm)).
Wilcom's blog puts the widest satin at about 10 mm
([a column judged as it sews](#a-column-judged-as-it-sews)). mySewnet keeps
patterned satin for columns "wider than about 8-10 mm", and asks for zigzag and edge-walk underlay
together under very wide satin
([satin column](https://softwarehelp.mysewnet.com/MSW/140/Embroidery/Topics/Satin_Column.htm)). Wilcom
supports wide columns with zigzag and double zigzag underlay
([zigzag underlay](https://docs.wilcom.com/embroiderystudio/27/en/OnlineHelp/Quality/stabilizing/stabilizing-12.htm)).
Ink/Stitch's satin column splits a stitch longer than `max_stitch_length_mm` by its `split_method`. Its
documentation names the default, simple and staggered methods, `random_split_jitter_percent`,
`random_split_phase`, `min_random_split_length_mm` and `split_staggers`
([satin column](https://inkstitch.org/docs/stitches/satin-column/)). StitchCraft's satin generator has them
since M4.5 (`REQ-SAT-003`, [top stitches](algorithms/satin.md#top-stitches-method-satin_column)).

**The machine's longest stitch is another limit.** The reference profile's longest stitch is 12 mm, a common
value for Brother home machines that MC-1 and MC-2 confirm. Wilcom's machine formats give 12.1 mm for
ternary coding and 12.7 mm for binary
([stitch and jump length](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Setup/machines/machines-3.htm)).
The widest satin column, 7 mm, is how long a satin stitch lies well, which the thread and the fabric decide,
not the machine. So it stays one value for every profile, and a wide column's stitches split at it.

**The rule.** A row of the table, tried just before the area rule. Its parts are wider than
`auto_max_satin_width_mm` somewhere and no wider than `auto_max_split_satin_width_mm` anywhere, to the
micrometre. Such a part is `wide` when the other rules would make it a column and it has one centre line
whose width varies by at most `auto_max_unevenness` of itself. It sews as a satin column whose stitches split at 7
mm. Any other such part is an area, as before. A stroke as wide sews as a wide column along its centre line
(`REQ-AUTO-156`). Only a whole part is wide. A piece cut from a broader part keeps today's rules.

- **One line and even** (`REQ-AUTO-153`). Where 2 wide columns meet, each fans its split stitches into the
  other. A column whose width swells has stitches of unlike lengths, whose splits fall unevenly.
- **Refused** (`REQ-AUTO-154`). A wide part's columns are refused when they can't be drawn or crowd their
  stitches on one rail, as a satin column's are. A stitch longer than 7 mm between the rails is no reason,
  since it is split. A ring drawn 10 mm wide measures its longest stitch at 10.003 mm between its points, and
  held to the bound as `REQ-AUTO-035` holds a column it was refused at the width it was drawn to.
- **How it is drawn.** M13.53 found that the rules react to how an outline is drawn
  ([outlines drawn 2 ways](#outlines-drawn-2-ways)). The bound is a new edge of that kind, so it holds
  within a tolerance, `WIDE_TOLERANCE`, 0.05 mm: an eighth of the thread's width, which no stitch shows. A
  ring drawn 10 mm wide with 180 points a side measures 10.003 mm where its points fall, and a person who
  sets the bound to the width they drew expects it to be wide. Every case at the bound uses the constant. No
  part of the set lies between 9 and 11 mm wide and would sew a wide column. If M13.53's judge of a column as
  it sews is built (`REQ-AUTO-139`), a wide column meets it too.
- **Its holes.** The layers close the holes of a filled part under what fills them (`REQ-AUTO-033`). A wide
  part sews along its middle, so it keeps its holes, as a column does.
- **The split** (`REQ-AUTO-155`). `max_stitch_length_mm` 7, the default method, `random_split_phase` on
  and `random_split_jitter_percent` 10. The underlay is a contour and a zigzag, as for a column wider than 4
  mm.

**What the split looks like.** Measured with a prototype on bars, rings, arches and stroked circles drawn in
code at 7.5, 8.5 and 10 mm, with each split method. A split point is a needle point inside the column
between 2 points far across from it. The table gives the bar 8.5 mm wide.

| Split | Rows of split points, 0.25 mm apart | Next split point within 0.2 mm | Stitches | Under 0.5 mm | Thickest |
|---|---:|---:|---:|---:|---:|
| Default, equal parts | 6, 252 of 257 in one | 98 % | 5105 | 31 | 3.96 fills |
| Simple | 7, 251 of 257 in one | 98 % | 4932 | 31 | 3.84 fills |
| Staggered, 4 | 9, 3 rows of 62 or 63 | 0.5 % | 5321 | 31 | 3.90 fills |
| Random phase, 10 % jitter | 21, none over 15 | 8 % | 5384 | 146 | 3.73 fills |

The stitches and the thickest spot are the whole drawn sheet's. Equal parts and simple splits put nearly every split point on
one line along the column, the line the trade avoids. Staggered splits never meet their neighbour's but repeat
every 4 stitches, a ladder of short diagonals. Random phase scatters them, and only 6 to 9 % meet the next
at any width. The prototype counted only 6 split points of a simple split at 7.5 mm. That was the measure,
not the generator: simple splits each stitch 7 mm from its start, and at 7.5 mm, with the pull
compensation, that point lies 1.3 mm from the far rail, where the count, which takes a point between 2
neighbours more than 2 mm across from it, leaves it out. The build's satin generator splits all 251.

**Which parts of the set change: none.** The build confirmed it with the setting at 10 mm: every design
and photo sews the same stitches, thread, jumps and thickness, and plans in the same time. A traced dog's
patch that crowds 6.2 to 1 and Alpine Night's far ridge, whose column can't be drawn, each add an
`SC-I0902` for a part refused as a wide column. On the 13 repository designs (the 4 traced dogs, the pear, the 2
traced badges, the lettered patch, the round patch, the patch, the badge, the emblem and Alpine Night) and
the 4 local photos, 13 parts are wider than 7 mm and no wider than 10 mm.

| Parts 7 to 10 mm wide | Why none is a wide column |
|---|---|
| 7 of the traced dogs, 7.4 to 9.8 mm | 6 have 2 centre lines or more and vary by more than 0.3, and one crowds its stitches 6.2 to 1 |
| The traced badge's gold disc and Alpine Night's moon | compact |
| Alpine Night's far ridge and 3 parts of the photos | their columns can't be drawn |

No part of the set lies within 10 % of the bound, 9 to 11 mm wide, and would flip there. The lettered patch's
border, the badges' rings and the emblem's frame are 7 mm wide or less, or wider than 11 mm. The rule is
for drawn artwork, and its cases are drawn in code.

**What it costs.** The build's numbers (2026-11-20), the drawn sheet of a bar, a ring, an arch and a stroked
circle, with the setting at 7 mm, as on `main`, and at 10 mm:

| Measure | 7.5 mm, off and on | 8.5 mm, off and on | 10 mm, off and on |
|---|---:|---:|---:|
| Thickest spot, fills | 2.38, 3.89 | 2.63, 3.73 | 2.72, 3.94 |
| Area at 3 fills or more | 0, 7.5 mm² | 0, 10.5 mm² | 0, 27.0 mm² |
| Thread | 13.6 m, 20.3 m | 15.2 m, 23.2 m | 17.2 m, 27.5 m |
| Stitches | 5467, 5022 | 5892, 5384 | 6372, 6740 |
| Stitches under 0.5 mm | 880, 147 | 902, 146 | 906, 323 |
| Jumps, jump threads | 10 and 6, 4 and 0 | 10 and 6, 4 and 0 | 10 and 6, 8 and 4 |
| Bare fabric | 0.01, 6.86 mm² | 0.02, 5.83 mm² | 0.08, 2.70 mm² |
| Stitches astray | 0, 0 | 1, 0 | 1, 0 |
| Next split point within 0.2 mm, on the bar | | 7.8 % | 5.8 % |

At 7.5 mm, 8.4 % of the bar's split points lie within 0.2 mm of the next. Planning took as long either way, 0.03 to
0.04 s for the sheet. At 10 mm the ring is wide now that its long stitch no longer refuses it, and the
arch is refused for crowding its inner rail 2.1 to 1 and filled, with `SC-I0902`.

What gets worse is thickness and thread: the columns sew about 50 % more thread than the fills. The thick
spots have 2 causes. At 7.5 and 8.5 mm they lie where a ring or a stroked circle closes. There its last
stitches lie over its underlay and its first, as on a 6 mm column (3.35 fills over 3.75 mm²). At 10 mm the ring also
passes 3 fills along the inner third of its band all round: its inner rail is 15 mm from the centre against
25 mm for the outer. Its stitches lie 1.67 times as close there, over the zigzag underlay. The bare
fabric lies in a thin band along the inner edge of the curved columns, the arch and the stroked circle,
where the crowded needle points moved in along their stitches (`REQ-AUTO-071`, retired in M13.58). It is a satin column's own,
5.92 mm² on the sheet 6 mm wide. The bars and the rings leave none. The short stitches and the jumps of a
fill's row ends mostly go.

**Decisions** (main, 2026-11-20, the owner's first concern being how thick a design sews):

1. **Off by default everywhere**, the `logo` style included: `auto_max_split_satin_width_mm` is 7 mm
   unless a person raises it. A wide column sews thicker and with half as much thread again, so no style
   turns it on before the owner has sewn it at MC-8. With the default, every design sews as on `main`.
2. **The upper bound is the person's**, up to 12 mm (`WIDEST_SPLIT_SATIN`). The docs give 10 mm as the
   trade's usual widest, and what a wider column costs.
3. **The split, at a random phase with 10 % jitter.** It is the only method of the 4 whose split points don't
   fall in lines. Random means the design's seeded generator: the same design sews the same stitches
   every time.
4. **7 mm stays one value for every profile**, as above.
5. **The bound holds within a tolerance**, as above.

**What isn't built.** A wide piece of a broader part, a wide column of several lines, and patterned satin
(mySewnet's patterns, Wilcom's program splits) are left out.

### Areas that touch sew at angles apart

Since M13.149 the rows of 2 areas that touch lie 30 degrees or more apart (`REQ-AUTO-280`, `REQ-AUTO-281`, `auto_turn_fills`, on by
default). The code is `stitchcraft_engine::auto::angles`.

Every fill used to sew level. 2 areas of like colour then ran into each other, since the light falls alike on both. All the
fills pulled the cloth the same way too.

The largest area takes its angle first. Of the angles 30 degrees or more from those of the areas it touches, an area takes the one
whose rows break least. A row breaks at a gap in the area, such as a hole or the space between 2 teeth of a comb, and the needle has to
travel or jump to go on. Level rows come first where several break equally often. Where no angle is far enough from every neighbour, the
area takes the one farthest from the nearest.

These keep their rows or share them:

- **Areas of one colour on one ground share an angle.** The ground is the largest of the larger areas they touch, or bare cloth. Letters
  of one word at several angles looked like a mistake.
- **A part whose strokes are 3 mm wide or less on average keeps its rows.** Small letters have
  [rules of their own](#the-openings-of-small-letters), and thin lines sewn on the slant got rough edges.
- **An area with an `auto_fill_angle` other than 0 keeps it**, and so does one with `auto_turn_fills` off. Those beside it turn from it.
- **The letters of a font file keep theirs.**
- **None is turned where the broad parts make up less than 40 % of the fills' area.** A few turned patches among many level scraps look like
  a mistake.

Every angle is also 30 degrees or more from the rows of [the base layer](#covering-the-fabric), which stand upright. The first
try let areas take upright rows. They sank between the rows of the base layer, and the fill came out ribbed.

**Measured** on 2026-12-29 at 100 mm, on 99 logos, words and patches, and on 102 photos of people, pets and sewn patches. Each number is the
mean of a picture:

| | level, as before | all at 45° | each area apart | the default |
|---|---:|---:|---:|---:|
| drawings, stitches | 16,953 | 17,637 | 17,049 | 16,935 |
| drawings, jumps | 33.7 | 36.8 | 36.5 | 33.7 |
| drawings, stops | 2.2 | 2.2 | 2.2 | 2.2 |
| drawings, mm² over 3.25 fills | 56.6 | 52.0 | 55.2 | 56.3 |
| photos, stitches | 29,944 | 31,353 | 30,203 | 29,944 |
| photos, jumps | 63.6 | 63.4 | 64.0 | 63.6 |
| photos, mm² over 3.25 fills | 148.2 | 135.5 | 131.3 | 148.2 |

"Each area apart" is the 30 degrees and the fewest breaks alone, with nothing kept and nothing shared. The 201 pictures were judged by eye too.

- **All at 45°** closes the holes of small letters and roughens thin lines. 10 words take 12.9 jumps each for 8.0, and one emblem 32,802
  stitches for 23,055. Areas side by side still look alike.
- **Each area apart** parts the areas as well as the default does. It gives the letters of one word several angles, and takes 12.6 jumps
  a word.
- **The default** changes 51 of the 99 drawings and no photo. Judged by eye, the 51 look as good as before or better. The gain is in how they look, and jumps, stops
  and thickness are within 1 % of what they were.

The photo style turns the rule off. A photo has hundreds of small patches. With their rows turned it looked restless, and took 1 to 2 %
more stitches in some.

A photo traced in VectorCraft and sewn without the photo style goes by the default. Before the limit of 40 % the 4 traced dogs, whose broad parts
make up 16 to 32 %, sewed 3 fills or more on 132 mm² for 117. 2 stitches of 2 mm crossed a neighbour. With the limit they sew as before.
Of the drawings the limit keeps 5 more level, with 1 or 2 broad areas each. The traced pear has 3 broad areas, and they turn.

**What it doesn't do.** The limit is no test for photos. Sewn as drawings, 36 of 51 photos of people and pets have more than 40 % in broad
parts, and need the photo style to stay level. Nothing of this has been sewn on cloth yet, which alone shows the angle that pulls least.

A shield whose halves are 2 blues close to each other:

<!-- shot: auto-touching-fills -->
| level rows, as before | areas that touch apart, the default |
|:-:|:-:|
| ![A shield whose halves are 2 blues close to each other, with a gold chevron over both and a white disc. On the left every fill has level rows, as before M13.149, and the blues look much alike. On the right, the default: the left half is level and the right half slants. The chevron and the disc slant the other way. Each area stands apart., level rows, as before](../images/generated/auto-touching-fills-1.png) | ![A shield whose halves are 2 blues close to each other, with a gold chevron over both and a white disc. On the left every fill has level rows, as before M13.149, and the blues look much alike. On the right, the default: the left half is level and the right half slants. The chevron and the disc slant the other way. Each area stands apart., areas that touch apart, the default](../images/generated/auto-touching-fills-2.png) |
<!-- /shot -->

## Stitch types by width

An automatic element is measured at the size it sews, in millimetres (`REQ-AUTO-002`). Its width at a place
is the diameter of the largest circle that fits inside it there. This section says how each stitch is
made once the [rules](#which-stitch-a-shape-gets) have chosen it.

A stroke is a line as wide as it is drawn (M13.1):

- No wider than `min_satin_stroke_width_mm` it sews as a running stitch along its path (`REQ-AUTO-002`),
  tripled from 0.5 mm wide (below). A satin column that narrow is too narrow to stitch across
  (`REQ-SAT-015`), so the bound is the same.
- Up to 7 mm it sews as a satin column as wide as its stroke, with its path as the column's centre line,
  as a satin column drawn as one path does (`REQ-SAT-016`, `REQ-AUTO-003`). A centre line is one subpath,
  so a stroke of several sews a column for each, in order. The second and later columns are named after
  the stroke with `#2`, `#3` and so on. A traced line's ends are round or square, and its caps are part of
  the line drawn. An open end with a round or square cap reaches half the stroke's width past the path's
  end, straight on, as far as the cap does. A round cap that shows ends the column in a half circle
  ([round ends of lines](#round-ends-of-lines), `REQ-AUTO-282`).
  A column cannot follow a subpath that turns more tightly than the stroke is wide, such as a small ring
  traced from a dot. Nor can it follow a subpath shorter than a CSS pixel. Its rails would fold over
  themselves, or vanish. The rails the satin column would make tell whether it can follow a subpath. A
  subpath it cannot follow sews as the area it paints, filled as a wider line is (`SC-I0902`). So does a
  dot that a round or square cap draws. A dot with a butt cap draws nothing, and is left out (`SC-W0401`).
- Wider than that, the area it paints is filled (`REQ-AUTO-004`), unless it is no wider than the widest split
  satin column: then it sews as a [wide column](#wide-columns) along its path (`REQ-AUTO-156`). That area is each segment widened by
  half the stroke's width to each side, with its corners joined as the stroke's join joins them and its
  open ends capped with its cap. It is the stroke's area within the shapes' tolerance. A miter longer
  than its limit is cut square. Those pieces, joined into one area, are the fill's outline. A part of it smaller than 1 mm²
  is a speck, merged into a neighbour or left out as specks are ([Neighbours](#neighbours)). An area that would reach more
  than 10 m from the origin is left out (`SC-W0903`). No design lies there.

  The pieces are not handed to the area code one by one, which would cost many times the work of their
  outline. Each open subpath is one ring instead. It follows the right side forward, the end cap, the left
  side back and the start cap. The outer side goes round each join, and the inner side goes in to the
  path's point and out again. A closed subpath is 2 rings, one for each side. Such rings wind round each
  point as many times as the pieces cover it. The nonzero rule then fills exactly the pieces' union. A line
  of more than 32 chords is cut into lengths of 32 chords. Each length is a ring made into its area alone,
  and the areas are then joined. A 10 mm line a metre long fills within the default budget that way.

**Triple runs** (M13.4, `REQ-AUTO-015`). A running stitch that automatic digitizing makes is a triple run
from 0.5 mm wide: each stitch is sewn 3 times, bean stitch 1. A running stitch sewn once is as fine as the
thread, and a line drawn half a millimetre wide or wider sews bolder tripled. A stroke is as wide as it is
drawn, and a narrow part (below) as wide as the circles that fit inside it along the middle. Widths are
compared to the micrometre, and MC-8 confirms or changes the bound.

Every automatic satin column, a stroke's as well as a shape's, has the settings of its width (M13.5,
[below](#settings-by-width)). A shape's area is a tatami fill apart from its narrow parts (M13.4), its
parts as wide as a satin column (M13.5) and the narrow parts of its broad ones (M13.6).

**Narrow parts** (M13.4, `REQ-AUTO-013`). A part of a shape that is narrower than
`min_satin_stroke_width_mm` everywhere sews as a running stitch along its centre line, as a stroke that
narrow does. No circle that wide fits inside such a part: shrunk by half the width with the polygon buffer
of M5.7, nothing of it is left. The width is taken half a micrometre wider, so that a part as wide as the
bound, give or take a rounding error, is narrow, as a stroke is. Before that, a part smaller than 1 mm² is a
speck ([Neighbours](#neighbours)), and stays in the area. So does a part whose centre line has no length, a
dot.

- **What sews.** The rest of the shape is a tatami fill, and each narrow part's line sews after it, in the
  order of the parts. It is named after the shape with `#2`, `#3` and so on, or with the shape's own name
  when nothing of it is filled. A trim or a stop after the shape follows its last part.
- **Its width.** A part's width at a point of its centre line is the diameter of the largest circle centred
  there that fits inside it. Averaged along the line, leaving out the piece that runs on into a tip's
  corner, it says whether the part is a triple run
  ([centre lines](algorithms/centre-lines.md#width-along-the-line)). A strip as wide all along as a stroke
  is as wide as the stroke.
- **To its neighbours** a narrow part's line paints the part. It sews after a fill it borders. An area
  sewn before it reaches under it, and is cut away under the part where the part covers it, as under an
  area ([Neighbours](#neighbours)).
- **Once the layers are flattened.** A shape's parts are found in what it sews once the layers are
  flattened ([Neighbours](#neighbours)): what shows of it, with the holes its details fill closed. A
  stacked trace's dark outline under the colours inside it shows as a ring, and sews as lines and columns,
  as an abutting trace's outline does. A broad area's holes under its details are closed, so the strips of
  it between the details are part of its fill. The parts are found before specks merge and before each
  area reaches under its neighbours.
- `SC-I0901` counts a shape whose every part runs as a running stitch, and any other as a tatami fill.
  Finding a part's width and centre line is part of the work of digitizing its shape. A part whose width
  or centre line can't be found, a bug, stays in the fill, and `SC-E0009` names its shape. A part with
  stretches narrower than the region's grid gets its centre line without them
  ([centre lines](algorithms/centre-lines.md#narrower-than-the-grid)).

**Parts as wide as a satin column** (M13.5, `REQ-AUTO-016` to `REQ-AUTO-018`). Filled, a part as wide as a
satin column sews rows no longer than it is wide wherever they cross it. A digitizer sews it as satin
columns along its strips and round its rings. A part that isn't narrow, and is nowhere wider than 7 mm, is
as wide as a satin column. Shrunk by 3.5 mm, taken half a micrometre wider, nothing of it is left. Such a
part sews a satin column along each of its centre lines, between its own outlines
([centre lines](algorithms/centre-lines.md#columns)):

- **Its columns.** Each line sews one column over the triangles round it. A line is cut where it turns by
  more than 60°, so that the column before a corner covers it and the one after ends under it, as an arm
  of a T ends under its bar. A branch of the line is a column of its own however short, as each arm of a
  t's crossbar is. A branch to the second sharp corner of an end is a bump instead, sewn with the column
  beside it. So is a tooth, a step of a traced outline as narrow as the narrowest satin stroke somewhere
  and no longer than its junction is wide. A column of its own, it would sew a short line beside the column
  and cut that column in 2. A column's rails are the part's outline on either side, and its rungs lie
  square to it.
- **Their ends.** A column that ends where another runs on ends under it: it sews first, and is 0.4 mm
  longer at that end by its push compensation, so that no fabric shows where they
  meet. Otherwise a column
  ends at its farthest point along its line, flat along the end's edge when that lies within 20° of square
  to the column, and at a point otherwise.
- **Their order.** A column that ends under another sews before it. Then the longest sews first, and each
  next column is the one with an end nearest where the last one ended, sewn from that end. A ring starts
  at its rung nearest. Where the columns that end under each other go round, as a pinwheel's bars do, the
  first in that order sews first, and the last ends on top of it.
- **Their width.** A column is as wide as the circles that fit inside the part along its line, as a narrow
  part is, without the piece of its line into a tip's corner. One no wider than the design's narrowest
  satin stroke runs along its line as a triple run, unless the column is wider than that stroke somewhere
  along its line, but at its 2 ends, or reaches farther than that from its line beside it. Both are
  measured inside the column's own outline, the triangles round its line. A running stitch covers a
  thread's width along its line, so where the column is wider, the fabric beside the line shows unless an
  area sewn before it reaches under it. Measured on average alone, the strands of fur in the owner's traced
  dog that widened at an end ran, and so did its small blobs, each beside other lines, and they left fabric
  bare. So did a column whose line ran along one side of a bump 1.4 mm across: the bump's triangles were the
  column's, far from its line. Where 2 strokes meet, the part is wider than either, by where
  the junction's triangle has its corners. Measured inside the part, the circle at the junction of a T in
  strokes 0.9 mm wide was up to 1.13 mm, and the T's bar sewed as a satin column one way round and as a
  triple run mirrored. A column's own outline crosses to the other column there. A line's end lies where it
  meets another line or runs into a corner, and measures that. On TS-13B, the outer legs of the M 4 mm
  tall, 0.81 mm wide on average, are 1.05 mm wide where the M's middle strokes meet them, inside their own
  outlines, and sew as satin columns.
- **A dot.** A part whose every line is shorter than half its width along it is a dot, and stays in the
  fill, as a part whose line has no length does. A disc or a square has no way to run, and its lines are
  only what its triangles leave of its middle. Its corners lie on one circle, where the triangulation
  ties, and how each tie breaks depends on where the part lies and how it is drawn. Without the rule, of 2
  dots alike one could sew a column across and the other a fill. A disc's or a square's lines are 0.4
  times as long as it is wide, and discs and squares no wider than a satin column are fills wherever they
  lie. A rectangle 3 mm wide is a column from 3.5 mm long.
- **What sews.** The columns sew after the rest of the shape's area, named as a narrow part's lines are,
  and paint the part to its neighbours. `SC-I0901` counts a shape as satin columns when none of it is
  filled and one of its parts sews a satin column.
- **Drawn.** Each column is drawn with its rails and rungs, as the Stroke to Satin filter draws one, and
  read back it must give them. A part whose triangles don't make a column round one of its lines, or one
  of whose columns is read otherwise, stays in the fill, and `SC-I0902` says so. A rung added to tell a
  column's rails from its rungs goes across an end that doesn't reach under another column where one can
  take it ([satin columns](algorithms/satin.md#drawn-with-its-rails-and-rungs)).

**Shapes in parts** (M13.6, `REQ-AUTO-019`). A shape wider than 7 mm in places and narrower in others sews
in parts. Its broad parts are a tatami fill, and its narrow parts sew over the fill as lines and columns,
as a digitizer sews a balloon's string over the balloon:

- **Its broad parts** are what an opening with a disc 7 mm across leaves: the shape shrunk by 3.5 mm and
  grown back by 3.5 mm, with the polygon buffer of M5.7, each taken half a micrometre wider, as the bound
  is. An opening finds them without the shape's centre lines.
- **Its narrow parts** are the rest of the shape, cut where they meet the broad parts. The opening rounds
  each convex corner of a broad part, and leaves the corner as a narrow part. A narrow part that reaches
  less than 1 mm² beyond 3.5 mm from the broad parts is such a corner, or a stub too short for a column,
  and stays in the fill, as a speck does. Length along its centre line tells no corner. The piece a
  square corner leaves has a horn along each side of the corner, and its centre line runs 6 mm along
  them, less than half a millimetre wide.
- **The cut.** Where a narrow part meets a broad one, the opening leaves an arc, and a column would end
  there in a point at one of its corners. Each narrow part is cut square there instead, at a chord across
  it square to the way its sides run on, from the end of the arc that lies farther along that way. What
  lies past the chord goes to the fill. A chord that would cross the outline of the piece or of the part
  is left out, and the arc stays. That holds a hair from the chord's end too. Where an arc ended
  2.5e-10 mm before a corner of a traced cat's ear, the chord crossed the edge after the corner, and the
  piece had no triangulation (M13.23). A column ends flat along the cut, however long it is, so that a
  star's points end along the star's middle. The triangles that touch the cut are the column's end, and
  its line stops where they start ([centre lines](algorithms/centre-lines.md#columns)).
- **What sews.** Each narrow part sews as a part of its own. One narrower than
  `min_satin_stroke_width_mm` everywhere runs along its centre line, and one no wider than 7 mm sews as
  satin columns. Any other stays in the fill. The fill is the shape without its narrow parts. It sews
  first, and reaches the overlap, 1 mm, under the lines and columns sewn over it ([Neighbours](#neighbours)).

**Centre lines.** A narrow part's centre line, its width along it and the rungs across it come from a
constrained Delaunay triangulation of its outline, with points added along its long edges so that no
triangle is much longer than the part is wide:

- Each edge of a triangle that lies inside the part is a chord across it, as long as the part is wide
  there.
- A triangle with 2 inside edges is part of a strip, and its inside edges are the strip's rungs.
- A triangle with 3 inside edges is a junction, where 3 strips meet, and one with 1 is an end.

The centre line joins the middles of the chords (M13.4, `REQ-AUTO-014`). A round end stops it about half
its width from the end, on its middle, and a sharp point draws it on to the point. The small bumps of a traced outline, and
the corner past a sharp turn, would branch it, and are left out. A branch longer than its junction is
wide is an arm, and has a line, as each arm of a small T's bar has. At each junction left, the 2 branches that
run on most nearly straight are one line and the third ends there, and a ring has a closed line. No piece
of the line is sewn twice. A part's lines sew one after another, the longest first, each from its end
nearest where the last one ended. The [centre lines](algorithms/centre-lines.md) page has the rules in
full.

A part as wide as a satin column sews a column along each of its lines (M13.5, above). Its rails are the
part's outline on either side, and its rungs come from the triangles across it. A junction joins the 2
lines that run on most nearly straight, and the column of the third ends under theirs. A ring, such as a
letter O, is a closed column between its outer and inner outlines. The satin generator sews these columns
as it sews columns drawn with rails and rungs.

### Settings by width

Every automatic satin column, a stroke's or a part's, has the underlay of its width (`REQ-AUTO-018`),
compared to the micrometre. These are starting values, and MC-8 confirms or changes them:

| Column width | Underlay |
|---|---|
| Below 2 mm | Centre walk |
| 2 to 4 mm | Contour |
| Above 4 mm | Contour and zigzag |

A stroke's column is as wide as its thread is to lie, and a part's as its width along its line. How far past its edge
the thread of either ends is [the one rule of every shape](#the-sewn-edge). Past a rail that a shape
sewn after the column runs along, the column sews by the overlap instead
([Neighbours that overlap](#neighbours-that-overlap)). A column ends at its rails' ends rather
than at the point nearest the next shape, which would join its ends to the next shape with a straight run
across it. Fills keep the tatami fill's defaults, underlay included.

#### How wide a line sews

A line's column is drawn 0.2 mm narrower than the line, since its thread lies half its width past the needle on each side
and `auto_extra_width_mm` past the edge. It is never made narrower than the narrowest satin stroke, so a line drawn wide
enough for satin sews as satin. Until M13.137 each side had a pull compensation in place of that: 0.4 mm at first,
a tenth of the width from M13.92 on, and 0.15 mm at the most from M13.127 on.

<!-- shot: auto-outlines -->
![A blue star outline 1.5 mm wide and a red square outline 2.4 mm wide, drawn as strokes, as they sew on cream: each a satin column whose stitches run across the stroke. Their corners are mitred: the stitches lie square to each side and get shorter into the corner. Each column's stitches end 0.15 mm past the stroke's edges on both sides.](../images/generated/auto-outlines.png)
<!-- /shot -->

### Holes and edges of columns

A letter traced as an area is cut into columns, and the reader has to see its counters and straight
edges. On MC-8's traced lettered patch (2026-11-17) the owner found the A black all over, and notches
along the letters' edges. 2 rules keep them (M13.36):

- **A hole shows what lies under it** (`REQ-AUTO-084`). The thread round a hole ends 0.1 mm inside it, as at any edge, so
  a hole 1.4 mm across keeps about three quarters of itself. Before M13.137 a column's pull compensation reached 0.4 mm past each
  rail, and the 3 columns round the A's counter sewed over all but 7 % of it.
- **An even column keeps its edge** (`REQ-AUTO-085`). Beside a junction a straight stem's other rail runs
  round the junction's corner, and the stem's outer points lie 0.3 mm apart, closer than the 0.35 mm at
  which a point moves in ([The thickest spot](#the-thickest-spot)). Every other point then moved in by a
  quarter of the column, 0.25 mm past its edge, and left a notch: 6 on the M's stems, 0.65 mm apart. A
  column whose stitches pair no more than 1.5 mm of one rail with a millimetre of the other moves its
  first crowded point no farther than 0.1 mm, a quarter of a thread, inside its
  edge, counted from where the needle goes down, and the point's thread still covers the edge. A column that fans, at a bend or where it ends on the slant under another, keeps the
  quarter: held there too, TS-13A rose from 4.28 to 4.57 fills and the badges from 4.40 to 4.58.

Where 2 columns of one shape meet, the one that ends under the other reaches 0.4 mm past
the chord between them. No join of the patch's letters or TS-13B's words opened a gap a thread wide, on
`main` or since: the gaps the owner saw were the notches.

Measured with the cases' plans (`tests/auto_letters.rs`, `fabric::shown`), before (`main` at M13.35)
and after. The thickest spot and the jump threads include the start rule of
[a narrow column](#a-narrow-column-walks-once):

| Design | A's counter showing | Notches in letters | Thickest, fills | At 3 fills or more, mm² | Jump threads |
|---|---:|---:|---:|---:|---:|
| Lettered patch | 7 % → 62 % | 6 → 0 | 4.33 → 4.20 | 52.0 → 43.3 | 8 → 8 |
| TS-13B's word, 15 mm | 25 % → 73 % | 14 → 5 | 3.88 → 3.63 | 4.5 → 1.0 | 7 → 7 |
| TS-13B's word, 10 mm | 7 % → 62 % | 6 → 0 | 3.63 → 3.28 | 0 → 0 | 8 → 8 |
| TS-13B's word, 6 mm | 0 → 41 % | 0 → 0 | 3.78 → 3.44 | 0 → 0 | 3 → 5 |

The 15 mm word's M and C keep 5 notches where their points fan. The 4 mm word runs along its letters'
middles, and its A's counter, 0.56 mm across inside, isn't kept open.

### Smooth satin edges

M13.58 built this section's rules (`REQ-AUTO-170` to `REQ-AUTO-173`, `REQ-SAT-030`). Before it, a column moved its
crowded points in as it was made (`REQ-AUTO-071`, retired), which is now the `crowded` value of `auto_short_stitches`.

The owner reviewed 18 simple drawings sewn by automatic digitizing on 2026-11-21. On most of them the
biggest fault was the small stitches. On the inside of a curve every other stitch of a satin column ends
short of the edge, and the short ends sew a second row inside it. Her words: "it just feels like the stitch
needs to be longer so instead of having kind of two rows, you just have one". How thick a design sews stays
her first concern, with the warning's limit of 4 fills.

#### Crowding on the inside of a bend

A column places its pairs of needle points the zigzag spacing apart at the outside of a bend, as Ink/Stitch
does ([Top stitches](algorithms/satin.md#top-stitches-method-satin_column)). On the inside they lie closer, by the ratio of the 2
radii. A straight column's points lie 0.4 mm apart, so a distance of 0.35 mm moves in the points of almost
every curve. A ring 3 mm wide whose inside is 24 mm from its centre has inside points 0.353 mm apart, and 12
scattered stitches of it end short. On the 18 drawings 1,044 needle points move in. At 0.25 mm 208 do, and
the owner found that better.

A looser distance alone breaks the limit on one test design. TS-13C's digitized half then sews 4.11 fills
at one spot, where 3.92 is its thickest today. The spot is on the inside edge of the face's outline, a
column 4.8 mm wide that curves gently: its inside points lie 0.316 mm apart and its outside points 0.41 mm.
Hair lines cross it there, over the face's fill and the base layer. The layers at that spot:

| Layer | Fills |
|---|---:|
| Base layer | 0.25 |
| Face, fill | 1.00 |
| Outline, satin column | 1.57 |
| Hair, first line | 0.79 |
| Hair, second line | 0.50 |

At 0.35 mm the outline's inside points there move in, and the spot stays under 4. At 0.25 mm they don't.
The cap's last resort (`REQ-AUTO-112`) can take a column's point out only by joining its 2 stitches into one
along the far rail, and here no point passes its test of cover. With no point moved in at all, 4 of
the 16 designs of `REQ-AUTO-073` sew above 4 fills. TS-13A's blue strip fans 25 stitches into a corner and lays 4.32 fills by itself, 6.05 with the gold
fills and the base layer under it. The last resort took 575 mm of its top stitches there and left the
corner at 6.05. The running dog in 6 threads reaches 4.1 fills at 0.20 mm where a column of 1.5 fills crosses a fill of
1.2 fills and 3 more layers.

So the stitches that crowd matter only where the layers under and over them reach the limit. TS-13C's
column crowds in a gentle curve, and TS-13A's in a fan.

#### Rules for smooth edges

- **Spacing on the inside** (`REQ-AUTO-170`). An automatic column measures the spacing
  between its pairs on the inside of a bend, and lets the outside open to 1.25 times the spacing, 0.5 mm,
  before the inside crowds. At 0.5 mm the outside's stitches lie 1.25 thread widths apart, the cover of a
  column sewn at a spacing of 0.5 mm along that edge. A bend whose inside radius is 0.8 of its outside's or
  more sews with no crowding at all, and a tighter one crowds by the ratio of its radii over 1.25.
- **Every stitch runs full length as it is made** (`REQ-AUTO-170`). An automatic column moves no needle
  point in: digitizing sets its `short_stitch_distance_mm` to 0, and its `short_stitch_inset` to 25 50, the
  first held as `REQ-AUTO-085` holds it, which is what the cap pulls a point in by.
- **Thickness decides where an end moves in** (`REQ-AUTO-171`). Where a spot still sews above the warning's
  limit once the cap's 3 kinds are done, the cap's last resort first pulls in crowded points of the
  columns there that move no point in as they are made. A point is crowded when it lies closer than its
  column's spacing and 5 % to its rail's point before or after it: 0.42 mm at the spacing of 0.4 mm. The
  inside of a bend keeps its points the spacing apart within 5 %, so this takes in every point there. At
  0.35 mm, 2 traced dogs with their details sewn last sewed 4.12 and 4.04 fills, and at the spacing itself
  one still sewed 4.04, where both sewed under 4 before: their points lay 0.41 mm apart, and none moved. A point moves in along its 2 stitches, towards the middle of
  their other ends, from where it first was, by its column's first inset and then by its second. Of those that lower the thickest spot, the one that lowers it most moves first, one
  at a time. A point whose 2 neighbours on its rail have both moved stays. The edge keeps every other
  stitch. A lettering column's points stay, and a column that pairs evenly moves a point no farther past its
  edge than `REQ-AUTO-085` holds it, since its first inset is held. It stops once no spot is above the limit or no point lowers it, and then
  the last resort takes points as `REQ-AUTO-112` says.
- **SC-I1119 counts what moved** (`REQ-AUTO-172`). The note says how many column points the cap pulled in,
  and where.
- **Today's look is one setting away** (`REQ-AUTO-173`). `auto_short_stitches` is `knots` by default
  since M13.73, and `above_limit` gives the columns of M13.58. `crowded` gives today's columns: the spacing kept on the outside, and a point closer than 0.35 mm
  moved in by 25 % and then 50 %, as `REQ-AUTO-071` says. A shape that sets `short_stitch_distance_mm` or
  `short_stitch_inset` keeps its own, as before.

The bend's spacing is a satin column's own setting, `bend_open_percent` (`REQ-SAT-030`), 0 by default, which keeps
Ink/Stitch's spacing on the outside. Automatic digitizing sets 25 on its columns. A satin column a person
draws, and lettering, keep 0. The rules are in these files:

| Rule | Where |
|---|---|
| Spacing on the inside | `generators/satin/pairs.rs`, the gap between 2 pairs |
| No point moved in as made | `auto/mod.rs`, `satin_params` |
| Crowded points pulled in | `auto/cap/pull.rs`, before the cap's last resort takes points |
| The columns it may pull in | `pipeline.rs`, the automatic columns with `short_stitch_distance_mm` 0 |
| The setting | `auto/params.rs`, a rule of automatic digitizing |

The cap moves needle points for the first time. Until now it only took them out. A moved point keeps its
place in the run. The plan keeps its jumps, trims and thread changes (`REQ-AUTO-102`).

#### Smooth edges measured

Prototyped on 2026-11-21 on main `1952f48c` (a patch kept outside the repository), on 4 sets:

- the 18 review drawings,
- the repository's 29 SVG drawings in `docs/fixtures`,
- the 4 traced dogs and the traced pear,
- 6 traced photos outside the repository, of cats, geese, a building and a castle.

A needle point counts as shortened when the plan of the same rule with no point moved in has none there.
The area above the cap counts pieces of 1 mm² or more at 3.25 fills or more:

| Rule | Shortened points: drawings, SVG, dogs, photos | Thickest | Area above the cap, mm²: drawings, dogs, photos | Stitches of the drawings |
|---|---:|---:|---:|---:|
| Today, 0.35 mm | 1,044, 374, 616, 119 | 4.00 | 106, 75, 31 | 59,087 |
| 0.25 mm | 208, 79, 411, 81 | 4.00 | 166, 90, 32 | 59,057 |
| (a) Pulled in above 4 fills | 41, 5, 26, 18 | 4.00 | 181, 104, 40 | 59,055 |
| (c) Inside spacing, and 0.25 mm | 101, 211, 246, 60 | 4.00 | 62, 60, 29 | 58,378 |
| (c) and (a), the rules above | 8, 2, 19, 7 | 4.00 | 69, 79, 29 | 58,376 |

The goose sews 4.4 fills with every rule, as it does today. Planning takes as long with each rule, within
the noise of the machine. On the 16 designs of `REQ-AUTO-073`, planned in place:

| Rule | Shortened points | Thickest | Above 4 | Area above the cap, mm² | Rail gaps over 0.55 mm |
|---|---:|---:|---:|---:|---:|
| No point moved in | 0 | 6.05 | 4 designs | 210 | 82 |
| Today, 0.35 mm | 2,310 | 4.00 | none | 92 | |
| 0.25 mm | 1,278 | 4.11 | TS-13C | 101 | |
| (b) 0.25 mm, TS-13C's outline at 0.35 | 1,467 | 4.00 | none | 103 | |
| (a) Pulled in above 4 fills | 296 | 3.99 | none | 209 | |
| (c) and (a), the outside at 1.1 times | 221 | 3.99 | none | | 134 |
| (c) and (a), at 1.25 times | 155 | 4.00 | none | 121 | 433 |
| (c) and (a), at 1.5 times | 99 | 4.00 | none | | 1,194 |

A rail gap is the distance between a column's needle point and the one before it on the same rail. The
bare-fabric measure (`fabric::unsewn`) found the same bare share with every rule on every design. The cases
of `REQ-AUTO-085` pass with each rule: no notch in the patch's letters or TS-13B's words.

The costs of each rule:

- **(a) alone** moves in 85 to 99 % fewer points, and every crowded column sews up to 4 fills where
  today's 0.35 mm held it lower. The area above the cap doubles on the 16 designs, from 92 to 209 mm².
- **(b)**, 0.25 mm with a second plan, changes one column of TS-13C back to today's look all along. It
  moves in more points than 0.25 mm alone, and it plans a design twice when a spot is above the limit.
- **(c) alone** opens every bend's outside. At 1.25 times it removes the crowding of gentle curves at its
  source, lays 1.2 % fewer stitches and less thread in bends. It needs (a), or a distance, where a fan
  crowds: TS-13A's strip still sews 5.38 fills with no point moved in.
- **(c) and (a)** move in 36 points on the 58 drawings, traced dogs and photos where today moves in 2,153.
  The area above the cap falls on the drawings and stays within 6 % on the dogs and photos. At 1.5 times
  the outside opens 2.8 times as often past 0.55 mm for 56 fewer points. At 1.1 times 66 more points
  move in.

Built (2026-11-22), the rules measure close to the prototype. On the 58 drawings, traced dogs and photos the
cap pulled in 5, 22 and 5 points, 32 in all. The area above the cap is 66, 82 and 29 mm², where the
prototype left 69, 79 and 29. The drawings sew 58,424 stitches, 1.2 % fewer than the 59,087 of before. The
goose still sews 4.4 fills, as before, and no other design sews above 4 fills. Ten sew a tenth or 2 more
at their thickest than before, under the limit: the shield, the photo cat and the 2 traced dogs in 6
threads 4.0, and the zigzag fixture 3.7 at its sharp inside corner. On the 16 designs of `REQ-AUTO-073` no design sews above 4 fills. The patch's lettering
sews 3.95 fills at its thickest, where the prototype, which opened lettering's bends too, sewed 3.97.
TS-13D's thickest spot, 3.97 fills as before, is on the inside edge of the ring round its star: the
ring's own top stitches lay 2.68 fills there, over the star's fill and the base layer, and the cap pulled
its points in. A disc with a dot on it is filled whole under the dot (`REQ-AUTO-182`) and sews 3.16 fills
either way. Asked to sew as satin, its ring is a wheel round the dot and sews 3.98 fills, where it sews
3.70 with `crowded`. Planning TS-13A takes 9.5 % more instructions and TS-13D 4.7 % more, the work of
pulling points in (`conformance/perf.toml`).

One test design shows a cost of (c). TS-13B's thickest spot becomes a place where 2 fills meet, 3.46 fills
with no column there, which the cap can't lower and today's 3.85 column spot hides. `REQ-AUTO-073`'s case
lists it.

#### Decisions on smooth edges

1. **The rules above, by default**, at 1.25 times: the fewest ends moved in, no spot above the limit, and
   less thread above the cap on the drawings than today.
2. **A setting for today's look**: `auto_short_stitches` `crowded` gives today's look on a whole design, and a
   shape's own short-stitch settings give it on one shape.
3. **A sew-out decides the 1.25**: the test piece of MC-8's kit (`docs/src/plan/machine-testing.md`) sews
   a mug's handle, a ring and a sharp corner both ways.
4. **`REQ-AUTO-071` retires once the rules are built.** Its distance is kept as the `crowded` setting.

### Letters sewn as strokes

Block letters and a logo's bars are drawn in strokes: straight bands of nearly even width that meet at
joins. An embroidery font sews each stroke as a satin column of its own, its stitches across it. The
columns along a part's centre lines run on round the corners where strokes meet. An M's middle strokes
took in the corners of its stems there, their rails ran on unevenly, and their stitches leaned up to 56°. TS-13B said so 6
times (SC-W0208). A part that reads as strokes now sews a column along each (`REQ-AUTO-087`), and where
2 strokes meet one runs through and the other stops (`REQ-AUTO-088`). The code is
`normalize/strips/strokes.rs` and its joins `strokes/joins.rs`, called from `auto/columns.rs`.

**Reading the strokes.** Each ring of the part is cut into straight runs, from its sharpest corner: a run's
points lie within 0.05 mm of the line between its ends. 2 runs are a stroke's sides when all of these hold.
They run opposite ways within 5°, and lie as far apart at both ends within a tenth. They are at least the
narrowest satin stroke and at most the widest satin column apart, and overlap along each other by half that
width. The longer is as long as the width and the shorter half as long. The part fills the band between
them but for 2 % of it. Sides on
the same 2 lines, within 2° and a tenth of the width, are one stroke, as an E's stem is between its arms.

**Joins.** 2 strokes meet where their bands, a width longer at each end, share more of the part than
0.02 of their widths' product (0.01 mm² at least). A stroke runs through when the part goes on past the
join by half its width both ways along it. Of 2 that both do, as in a cross, the longer runs through and
the other loses its band, narrowed on each side by its stitches' reach across, and sews in 2 columns. Of 2
that end there, the one whose end lies more nearly square to it runs through, by more than 0.15 of its
width. An M's stem has a square top and runs through, and its middle stroke, cut on the slant, stops. Alike, 2 strokes
whose lines meet between 15° and 60° are cut along the line that halves the angle between them, as at the
top of an A and the bottom of an M's V, and each reaches max(0, reach / 2 - reach cos) past that line.
There, reach is 0.4 mm and cos the cosine of its line to the halving line. At a blunter
join, as at an L's corner, the longer runs through. Cut along a halving line there, each would end in a
point at the corner's outside, and the 2 tips and their pull compensation piled 4.34 fills on TS-13D's
white frame, where the columns along their centre lines laid 4.17.

**Where a stroke stops.** A stroke that stops keeps its side of the other's near side, moved into the
other by reach (1 - cos), the cosine of the angle between the 2 lines. That stub is part of the stroke's end when it
lies within the flat end's 20° along the stroke, and it does for a stroke wider than reach / tan 20°,
1.1 mm. A wider stroke then ends on the other's side. Restored as rails of the stroke, the stub made TS-13D 4.55 fills thick where it is 4.23, the lettered
patch 4.09 where it is 4.00 and TS-13B 3.90 where it is 3.85, and no measure showed a gap either way, so
the stub is left out until a sew-out shows fabric where 2 strokes meet (MC-8). The stroke that stops sews first,
and ends under the other without a push compensation.

**Columns.** Each stroke's piece is the part inside its band, cut so. The pieces must cover the part but for
1 % of it. A piece's rails are its 2 sides from its end least far along the stroke to its end farthest. An
end whose points lie within tan 20° of the width along the stroke is flat, and any other ends in a point,
as a column ends along an edge within 20° of square (`REQ-AUTO-016`). A rung lies square to the stroke at
every corner of either rail. A flat end on the slant gets one more, past its corner farther in by twice
the corners' spread along the stroke, so that the stitches between pair no more than 1.5 of one rail with
1 of the other. A rung 0.1 mm past the corner notched the A's feet. The middle line has a point every half
width, so that a stroke's thin tips measure as the centre lines' do. A piece's points within 0.001 mm of a
corner of the part are that corner, so that a rail runs along a hole's edge where the hole does
(`REQ-AUTO-084`): without that the A's counter fell to 7 %.

**When a part keeps its centre lines' columns.** The rule runs only on a part that wasn't cut from a broad
one and reads as 2 strokes or more that meet. Its centre lines must give 2 columns or more, none of them a
ring. Its columns are kept only when none of them runs (`REQ-AUTO-016`). Strokes are straight only:
a curved stroke, as a C's or an S's, or a D's bowl, keeps today's columns, and curved strokes are a
candidate for a later step.

**Measuring the lean.** A stitch leans by the angle between it and the square to its stroke, over the zigzag
top stitches 0.4 mm long or more, leaving out the 2 at each end of a column. Those follow the column's
end. A flat end 19° on the slant measured 31° with the zigzag's own 10° at 6 mm, which says nothing of
how the column lies along its stroke.

Measured with the cases' plans before (`main` at M13.36) and after, built at opt-level 1. Small Font's M at
10 mm measures 3.71 fills and its A 3.31, alike:

| Design | M's most lean | A's most lean | Thickest, fills | At 3 fills or more, mm² | Jump threads |
|---|---:|---:|---:|---:|---:|
| Lettered patch | 54.5° → 16.7° | 28.0° → 25.2° | 4.20 → 4.00 | 43.25 → 40.75 | 8 → 8 |
| TS-13B's word, 15 mm | 51.4° → 18.9° | 31.6° → 24.1° | 3.63 → 3.18 | 1.0 → 0 | 7 → 7 |
| TS-13B's word, 10 mm | 54.5° → 16.7° | 28.0° → 25.2° | 3.26 → 3.13 | 0 → 0 | 8 → 8 |
| TS-13B's word, 6 mm | 56.2° → 18.9° | 29.5° → 21.8° | 3.44 → 3.37 | 0 → 0 | 5 → 6 |
| TS-13B's digitized half | | | 3.99 → 3.85 | 12.25 → 4.25 | 44 → 46 |
| TS-13D's digitized half | | | 4.17 → 4.23 | 67.75 → 51.25 | 12 → 12 |

TS-13D's one rise sits at the stacked emblem's white ring, not on a stroke. The white frame now sews as
strokes, with one bar through at each corner, and the ring's column starts elsewhere. Its area at 3 fills or more
fell by 16.5 mm². The emblems' white frames, refused as columns before, sew as strokes, and TS-13B's M no
longer says that its stitches lean. The 4 mm word runs along its letters' middles, as before. Every other
test picture sews as it did. Taking the strokes from the centre lines instead fails: the M's middle stroke
is free for only 1.5 widths, too short to fit a line to.

### A column's ends

The owner reviewed 18 drawings sewn by automatic digitizing on 2026-11-21. Of the sunrise she wrote "main
issues are the blue bottom band". That band is 5 mm tall, and a circle cuts its ends. It sews as a column
whose stitches spread like a fan at both ends, over the border beside it. Of the mug she wrote "biggest
issues is handle", a curved band that meets the cup. M13.60 measured every end of every automatic column,
to find whether a column's stitches can lie square to it up to its end and stop at the shape's own edge.

#### A column's end today

The set has 63 designs. Besides the 18 review drawings, it holds the repository's 28 SVG fixtures and 6
traced documents (the 4 dogs, the pear and the round patch), 6 traced photos kept locally, and the digitized
halves of TS-13A to TS-13E. At each end, the stitches whose middles lie within one
column width of it are measured. A stitch's lean is the angle between the line from one needle point to
the point after next and a line square to the column's way, which is the mean of its 2 rails' ways beside
the stitch. Taken over 2 stitches, the satin's own zigzag cancels, and a square column leans 0. An end's
kind comes from its outline: square, slanted (more than 20° from square), curved, round, pointed, or a
column shorter than 3 widths, which is mostly a traced fleck. Needle points are measured against the drawn
shapes of the column's colour, less how far past its rails the column sews in its middle.

| Kind of end | Ends | Median of each end's most lean | Ends with a stitch over 20° | The same with (a), below |
|---|---:|---:|---:|---:|
| Square | 184 | 4.8° | 8 % | 4.8°, 8 % |
| Pointed, a taper to a point | 44 | 10.7° | 9 % | 11.0°, 11 % |
| Round | 38 | 15.8° | 34 % | 15.8°, 34 % |
| Slanted, the edge straight | 37 | 28.5° | 62 % | 18.9°, 50 % |
| Curved, as a circle cuts it | 21 | 24.3° | 67 % | 20.0°, 48 % |
| A column shorter than 3 widths | 34 | 14.4° | 32 % | 13.3°, 27 % |

What lies past an end, nothing, another colour or a shape of the same colour, changes these little. No end
leaves fabric bare: 0.04 % of the area within a width of the ends on average. No needle point lies more than
0.7 mm beyond the drawn shape past the column's own reach in its middle, and 21 ends of 358 reach 0.2 mm or
more farther. 17 of them are traced pictures and sheets, and 4 are round-capped lines of the drawings,
whose columns end square past the line's end, as REQ-AUTO-003 says. (a) moves none of them.

The fans come from how a part's column ends (REQ-AUTO-016, [centre-line columns](algorithms/centre-lines.md#columns)).
An end edge more than 20° from square ends at its farthest corner, so one rail runs on along the end edge to
meet the other there. The rung nearest that end runs square to the mean of its 2 rails' ways, and one of
them is the end edge. The rung leans by half the end's slant, and the stitches between it and the corner
spread like a fan. Each of the sunrise band's 25 stitches within 5 mm of an end leans more than 20°, up to
37°. Their ends lie 0.4 mm, the band's pull compensation, over the border ring, which sews before the band.
A band with a 45° end leans 32° there.

The mug's handle is a stroke whose square ends lie 1 mm inside the cup. It sews before the cup, which
covers its ends, and they lean 8° to 9°, as its middle does. What looks ragged where it meets the cup is the
comb of short stitches along the inside of its bend, which M13.58's step is about.

Corners of drawn lines belong here too. The review set's zigzag, a line 1.5 mm wide with sharp corners,
sews each corner as one column turning: its stitches fan round the inner corner, up to 57.7° along the
line, and `SC-W0208` names 6 stretches, 2 at each corner. Those are 6 of the 14 `SC-W0208` of the whole
set. A line drawn with round joins, the shield's edge, turns its 90° corner as a bend and isn't warned of.

#### The candidates, measured

Each candidate was prototyped and the whole set planned with it. The rows count the 324 ends of columns
longer than 3 widths and the set's 63 designs.

| | Today | (a) square ends | (a) and (d) mitred corners |
|---|---:|---:|---:|
| Ends with a stitch over 20° | 69 | 63 | 65 |
| End stitches over 20° | 227 | 163 | 171 |
| The drawings' end stitches over 20° | 69 | 20 | 28 |
| `SC-W0208` | 14 | 12 | 6 |
| Area above the cap, mm² | 1,281.2 | 1,282.5 | 1,282.5 |
| Stitches | 319,780 | 319,745 | 319,788 |
| Ends with bare fabric, share of their area | 0.04 % | 0.04 % | 0.04 % |

- **(a) Square up to the end.** At an end whose last stretch runs straight, both rails within 20° of the
  column's way for one width before it, the end's slanted or curved edge becomes part of the rail that stops
  first, and rungs square to the way every 0.5 mm replace the column's own rungs from where either rail
  leaves the way to the end's farthest corner. The stitches lie square and grow shorter into the corner.
  The way at the end is the mean of the 2 rails' ways over their last half width, past an end edge folded
  into one rail. The sunrise's band leans 6.8° at most where it leaned 37°, a 45° end 9.6° where it leaned
  32°, and no needle point lies farther past the drawn shape than before. Square ends, tapers to a point and
  columns that bend into their ends are left as they are: a letter C cut along its radii keeps its stitches.
  Most slanted ends of the traced dogs and photos are left too, since their columns wander before their ends.
- **(b) Run under the shape of one's colour.** Of the ends that meet a shape of their own colour, those of
  drawn shapes lean 3° to 9°. A part's column ends under the column it meets by its pull compensation
  (REQ-AUTO-016), and a split shape's columns sew after its fill and reach over it (REQ-AUTO-019). Nothing
  measured is left for (b) to mend, so it isn't proposed.
- **(c) A cap along a slanted end.** With (a) the fabric at an end doesn't show, so a cap isn't needed.
- **(d) Mitred corners.** A line whose centre line turns by more than 60° at a corner drawn sharp, the
  bound a part's lines are cut at ([centre-line columns](algorithms/centre-lines.md#columns)), sews as one column per
  leg, each ending on the corner's bisector, from its inner corner to the miter's point, and squared as (a)
  squares a slanted end. A line narrow enough to walk its middle once (REQ-AUTO-075) walks its whole centre
  line first and then sews the legs' tops back from its far end, so that no travel stitch crosses a leg. The
  zigzag doesn't give `SC-W0208`, and a needle point lies on each miter's point, where today the nearest
  lies 0.23 to 0.37 mm short of it.

Measured with M13.59's prototype, its shapes that swell and taper filled whole, only 3 pointed ends of the
drawings stop being columns: the lake, a leaf and the crescent's tips. The sunrise's band stays a column, so
each finding above holds with M13.59. M13.58 changes how a column spaces its stitches in a bend, which (a)
and (d) don't touch.

#### What gets worse

- With (a), 2 ends of traced pictures lean more: one of the running dog's (39° to 53°) and one fleck of a
  photographed cat. The area above the cap rises by 1.0 mm² on TS-13C and 0.75 mm² on a dog, and a cat's
  thickest spot from 3.91 to 3.94 fills.
- With (d), the zigzag's thickest spot rises from 2.36 to 2.81 fills at its corners, under the cap, and it sews
  43 stitches more. The 2 legs' needle points meet along each bisector, where a sew-out must show whether a
  seam opens.

The pictures looked at (the band, the zigzag, the letter C, a dog) show the fans gone. They still show the
band 1.5 mm tall above the sunrise's 5 mm one fanning by 2 stitches, since its end is too short for a
straight stretch, and a short stitch of each leg crossing at the zigzag's lower points.

#### What is built

The owner chose (a) and (d) on 2026-11-22, as rules with no setting (REQ-AUTO-177, REQ-AUTO-178,
`stitchcraft_engine::auto::ends`). A setting would only keep the fan. A shape that should sew otherwise can be
expanded and drawn by hand ([Expand](#expand)).

- **Square ends.** Each end of a part's column that isn't a ring is squared as (a) says, before the column is
  drawn with its rails and rungs. An end edge within 20° of square stays the column's end, the bound at which
  a part's column ends along an edge, and its stitches lean with it. The sunrise's band 1.5 mm tall ends so:
  a circle cuts it 15° from square, and its stitches lean 15° and 17°, none over 20°.
- **Each end on the rails as they come.** Each end is measured on the column's rails as they come, and the
  end edge one end joins to a rail is no corner of the other's. A corner of a rail is an end edge folded into
  it only when it lies nearer that end than the rail's other end. Measured one end after the other, a short
  column's start took its finish's joined edge for its own fold or for a bend: a leg of a line 5 mm wide
  leaned 43.5° at its start, and the middle leg 10 mm long of a U-shaped line 5 mm wide leaned 41°. The
  running dog's end that leaned 53° in phase 1 now leans as on `main`.
- **Mitred legs.** With `auto_mitred_corners` off, or where a corner can't be made in one column
  ([a line's corners](#a-lines-corners)), an open stroke drawn with straight segments and a miter join, whose rails pair its points one
  for one, is cut at each corner turning more than 60°. Each leg is a column of its own, named after the
  subpath with `~leg1`, `~leg2` and so on from its start. A line that walks its middle once sews that walk as
  a running stitch under the subpath's own name, then its legs' tops from the far end back with no underlay.
  A wider line sews its legs from its start, one after the other, with an underlay for each, and the next leg
  starts where the last ended. Curves, closed lines and corners whose miter its limit cuts square keep one
  column.

Measured on the 63 designs again with the build, on `main` with M13.58's smooth satin edges and with both
rules:

| | `main` | Built |
|---|---:|---:|
| Ends with a stitch over 20° | 64 | 61 |
| End stitches over 20° | 216 | 165 |
| The drawings' end stitches over 20° | 65 | 29 |
| `SC-W0208` | 14 | 6 |
| Area above the cap, mm² | 1,243.0 | 1,240.5 |
| Stitches | 318,133 | 318,186 |

Drawn lines 3 mm and 5 mm wide, turning 60°, 90° and 120°, were added to the set. A turn of 60° keeps one
column. At 90° and 120°, `main` sews each corner as one column whose stitches are no longer shortened, up to
3.78 fills thick and with 0.5 to 1.0 mm² of fabric showing within 3 mm of the corner. Mitred, no fabric
shows there, the thickest spot is 2.95 to 3.95 fills, and the area above the cap falls from 5.75 to
1.0 mm². A turn of 60° keeps its knot at the inside of the corner: 3.83 fills on the line 5 mm wide, where
it was 2.63 before M13.58. A parallelogram slanted 45° at both ends leans 9° and 13° where it leaned 32°
and 34°. A middle leg 1.2 to 2 widths long between 2 sharp corners leans 3.7° at most, as the mean of 2
stitches.

At the zigzag's inner corners the 2 legs' stitches meet: 13 or 14 stitches have their middles within 1 mm
of each, against 5 to 7 when it sewed as one column. The shortest stitch there is 2.1 mm, and the zigzag's
shortest is 0.41 mm, longer than the machine's 0.3 mm. Its needle points lie 0.03 to 0.09 mm past each
miter's point, against 0.2 to 0.37 mm as one column. Its thickest spot is 2.81 fills, where `main` with
M13.58 sews 3.50.

What got worse: the sunrise's thickest spot rose from 3.91 to 3.98 fills, though its area above the cap fell
from 7.0 to 5.25 mm². The photographed cat's area above the cap rose by 0.5 mm². A column 0.59 mm wide of a
photographed building reaches 0.2 mm farther past its curved end, and a fleck of the cat 0.73 mm wide has 5
stitches over 20° where it had 2, its most lean the same. The rules leave curves as they are, and the wavy zigzag fixture's
cusp sews 3.73 fills as on `main`. The sew-out at the next
machine checkpoint sews the bands and lines as `main` plans them and with M13.60 ([machine
testing](../plan/machine-testing.md)).

### Round ends of lines

A line drawn with round caps sewed as a column with square ends until M13.81, 2 corners past the half circle that
was drawn at each. The rays of a sun looked like blocks. Such an end is now a
[round end](algorithms/satin.md#round-ends) of its column (`REQ-AUTO-282`), where the cap shows. An end cut away
under what hides it has no cap. Traced pictures sew as before, since VectorCraft traces areas and draws no line:
48 of them, a quarter of those kept for this, sew the same file.

<!-- shot: auto-round-ends -->
| square ends, as before | round ends, the default |
|:-:|:-:|
| ![4 blue and red lines of 2 to 5.6 mm and a sun of 8 orange rays round a gold disc, all drawn with round ends. On the left every line ends square, as before M13.81, and the rays look like blocks. On the right, the default: each line ends in a half circle, as it is drawn., square ends, as before](../images/generated/auto-round-ends-1.png) | ![4 blue and red lines of 2 to 5.6 mm and a sun of 8 orange rays round a gold disc, all drawn with round ends. On the left every line ends square, as before M13.81, and the rays look like blocks. On the right, the default: each line ends in a half circle, as it is drawn., round ends, the default](../images/generated/auto-round-ends-2.png) |
<!-- /shot -->

Measured on 2026-12-30 against `main` at `f6fb5172`, on 480 drawings of OpenMoji (CC BY-SA 4.0), taken evenly from
the 4,302 that draw round caps. 425 to 429 of them change. Each drawing was laid over the picture of what sews, where they fit best:

| Measure, before and now | 40 mm | 90 mm | 120 mm |
|---|---:|---:|---:|
| thread outside the drawing, mm² | 12,713, 12,452 | 18,828, 17,956 | 25,032, 23,853 |
| drawing left bare, mm² | 3,501, 3,509 | 18,708, 18,705 | 32,131, 31,900 |
| moves without sewing | 4,555, 4,621 | 5,213, 5,273 | 5,381, 5,400 |
| their length, m | 33.2, 33.7 | 71.2, 72.4 | 99.1, 100.8 |
| points of satin that planning pulled in | 3,874, 3,495 | | 4,930, 4,440 |

- **The moves are longer, by up to half a line's width each.** The thread left a square end at a corner, which stuck
  out towards the next line. It leaves a round end near its tip. On the sun, 7 moves add up to 146 mm for 134.
  Some then pass 3 mm, the length up to which a move is sewn on.
- **Planning pulls in a tenth fewer points of satin,** since no corner lies on what is beside the line. A few small
  drawings at the limit of thickness have more pulled in. A stack of books 40 mm wide has 53 points, for 20.
- **The first try went wrong on 2 of 72 drawings.** It made a rung at the foot of each round end. On a line
  that comes back to its own start that rung found the rails of the other end, and stitches ran along the line.

### A line's corners

A satin column that turns a sharp corner fans. Its outer edge is far longer than its inner one. The stitches lean
along the line, lie open outside and crowd inside. An automatic stroke's column instead stays one column and sews
its corners mitred (`REQ-AUTO-233`, M13.90, `stitchcraft_engine::auto::mitre`). `auto_mitred_corners` turns the rule
off, and the strokes then sew as they did before it.

<!-- shot: auto-line-corners -->
| in a fan, as before | mitred, the default |
|:-:|:-:|
| ![The outline of a navy flag with sharp corners and a red arrow with a round one, lines 3 mm wide. In a fan the stitches lean along the sides, crowd inside each corner and lie open outside it. Mitred, the default, they lie square to each side up to the line that divides the corner, and get shorter into it., in a fan, as before](../images/generated/auto-line-corners-1.png) | ![The outline of a navy flag with sharp corners and a red arrow with a round one, lines 3 mm wide. In a fan the stitches lean along the sides, crowd inside each corner and lie open outside it. Mitred, the default, they lie square to each side up to the line that divides the corner, and get shorter into it., mitred, the default](../images/generated/auto-line-corners-2.png) |
<!-- /shot -->

**A corner.** A point of the flattened line where it turns by 29° or more, both at the point and over a quarter of
the line's width to each side. A drawn curve can turn sharply in its last hair, and the second test leaves it alone.

**The divider.** From the inner corner a line runs to the outside along the corner's bisector and ends 0.3 mm short of
the outer edge. The inner rail runs out along one side of it and back along the other. Rungs every 0.5 mm, square
to each side, pair the outer edge with the divider. The stitches so get shorter into the corner, and end on the
divider. The last 0.3 mm turn round its end.

**The outer rail.** The edge the stroke's join paints, sharp, round or cut flat. A miter past its limit was squared off
4 half widths out, a spike on a heart's notch. It runs from its bevel to a point one stroke width past it.

**The tip.** Near a sharp tip the stitches are too short to sew, and the edge showed a nick. The column's
`mitred_corners` is `sharp` there, and its last millimetre sews as a fan centred on the divider
([mitred corners](algorithms/satin.md#mitred-corners)). It is `round` for a round or a bevel join.

**Bends.** Between its corners a line can bend, and a round join is a bend of its own. The column's stitches opened
there by up to a quarter, and pull compensation opened them further. Each automatic stroke's column now has
`closed_bends` on (`REQ-AUTO-235`), which keeps the outside closed and thins the inside
([closed bends](algorithms/satin.md#closed-bends)). The columns of an area's parts and of letters keep
their bends. With it, letters sewn as satin columns read 0.14 to 0.17 fills more at the median of their thickest spots.

**Over a fill.** The thread of a line and of the fill under it add up. On a tight bend the ends inside lie much closer than
those outside, and with the outside closed the middle of the line lay above the cap. There the outside may open by 15 %,
to 0.46 mm between stitches (`REQ-AUTO-236`, `stitchcraft_engine::auto::ground`). Thread 0.4 mm wide
still covers what lies between them, and the stitches run from edge to edge. A line lies over a fill where one of its 2 edges does along half of
its length: a patch's border lies on the patch with its inner edge alone.

**Underlays.** The centre walk and the contours go round the corner and leave the divider out. Running out along it
and back, they laid a second and a third thread there. They stay under the line: a contour that took a crescent's 2 tips
for one corner ran straight across its opening, 22 mm on bare cloth. Of 175 crescents drawn 1.5 to 5 mm wide, 6 sewed such
a line. The slimmest 4, whose 2 arms lie on each other for most of their way, can't be mitred and fan as before.

**Pieces.** The line is cut into a piece for each corner, on the side between 2 corners, shared by how much of it each
one's inner edge takes. Each piece's rails are made as a whole line's are, its corner is cut into them, and the
pieces are joined. A line one of whose corners can't be made is tried once more for short sides. Each rail is cut
where its own corner needs it, the divider's 2 rails lie 0.05 mm to each side of it, and rungs that would cross are
left out. When that fails too, or when the line turns back on itself, the line sews as with the setting off, and
`SC-W0219` says why.

**The end of a closed line.** A closed column sewed its last pair of needle points on its first. It now stops 0.3 mm
short of its start (`REQ-AUTO-234`). At one spacing, 0.4 mm, the gap reached 0.5 mm on some borders, because a pair
within 0.1 mm of the one before is left out, and it showed as a slit. A column made at the second try may start
leaning, with its rails close to a divider. It still ends on its start, since a gap there would be a wedge.

**The older rule.** It cuts an open line with sharp joins into a column for each leg
([a column's ends](#a-columns-ends)). It adds starts, ties and moves, and it can't mitre a closed line or a round join.
It stays for the setting off, whose stitches are those of before, and for a line whose corner can't be made in one
column.

**Measured** (2026-12-22, 453 corners of 98 drawings and 11 design pictures, 4 placements each). The first 3 rows are
medians of each corner's thickest spot, in fills, with the most in brackets.

| Measure | Main | The rule | C |
|---|---|---|---|
| 285 drawn corners, nothing under them | 2.63 (5.01) | 2.38 (3.74) | 6.27 (17.52) |
| 138 drawn corners over a fill | 3.38 (4.11) | 3.47 (4.04) | 7.56 (13.24) |
| 30 corners of design pictures | 1.63 (3.79) | 2.23 (3.40) | 3.52 (9.28) |
| Corners of the 285, of the 138 and of the 30 above 3.25 fills | 61, 97, 6 | 13, 120, 3 | 226, 137, 16 |
| Bare cloth at the 285, the 138 and the 30, median | 2.3, 0.8, 1.4 % | 0.1, 0.0, 0.1 % | 0.5, 0.2, 1.2 % |
| Corners of the 423 drawn with a gap over 0.6 mm in their outer edge | 360 | 47 | 66 |
| Needle points in 1 mm², most | 14 | 16 | 33 |
| A closed line's start, median | 3.52 | 2.25 | 6.95 |
| Jumps | 107 | 107 | 197 |
| Stitches | 152,455 | 164,920 | 165,324 |

Of the 76 design pictures, 11 change, the ones with a border sewn as a satin line. On every measure of the standard
scoreboard each of the 11 reads as main does, within the measure's own wobble, or better.

**What stays worse.** Main leaves cloth open where the rule lays thread, so some corners sew thicker:

- A corner over a fill reads 3.47 fills at the median where main reads 3.38, and 120 of 138 are above the cap where 97
  were. A design picture's corner reads 2.23 where main reads 1.63. The most is lower on both.
- Up to 16 needle points lie in 1 mm² at a corner over a fill, against 12.
- The middle of a small star drawn 4 mm wide, where 5 corners overlap, reads 3.74 fills. Main reads 4.18.
- 47 corners keep a gap of 0.6 to 1 mm between needle points on the outer edge, most of them round ones up to 0.76 mm.
- Cloth that pulls in by 0.3 mm would show 4.4 % bare at the notch of a heart 1.5 mm wide, where main shows 1.5 %.

### A column's point

The owner reviewed 18 drawings sewn by automatic digitizing on 2026-11-21. Among the biggest issues she named
"the points for the rays". The sunrise's 7 rays are wedges 2.2 mm wide at their base and 14.7° at their tip,
and each sews as a satin column that ends blunt. M13.62 measured every column end that a drawing brings to a
point, and prototyped ways to sew it as a point without sewing thicker.

#### A column's point today

An end is a point by the column's rails as drawn:

- The rails meet. The chord across the end is under 0.3 mm or a quarter of the column's median width.
- Neither rail has an end edge folded into it, as [a column's ends](#a-columns-ends) finds one.
- The 2 rails don't both turn by 60° or more within 3 widths of the end, which makes a round end.

The point's angle is the angle between the rails over their last 1 mm. Along the line from the tip to the
middle of the rails 2 mm in, the drawn width and the sewn width are measured 0.25, 0.5, 1 and 2 mm from
the tip. The sewn width is the spread across of the column's top stitches clipped to a band 0.2 mm each side
of the line, half the zigzag spacing. Only the zigzag's diagonals cross the line itself.

The set is the review set's 18 drawings, the repository's fixtures and traced documents, 6 traced photos
kept locally and TS-13A to TS-13E, 63 designs. It has 36 pointed ends. 29 of them show, on fabric or on
another colour. 7 join a shape of their own colour, the mitred legs of a line among them. The
rays' angle is 14.7°, the traced dogs' points 27° to 85°. The photos have none.

| Distance from the tip | 0.25 mm | 0.5 mm | 1 mm | 2 mm |
|---|---:|---:|---:|---:|
| A ray, drawn | 0.06 | 0.13 | 0.26 | 0.52 |
| A ray, sewn | 0.85 to 0.90 | 0.90 to 0.96 | 1.06 to 1.11 | 1.31 to 1.37 |
| The 29 points, sewn wider than drawn, median | 0.84 | 0.77 | 0.82 | 0.79 |

Each point sews about 0.8 mm wider than drawn at every distance. That is the automatic column's pull
compensation, 0.4 mm on each side (`auto_pull_compensation_mm`), which every pair of needle points gets
whatever its width. The pair at the tip has no length and stays a point. The next pair lies about 0.2 mm in,
widened to 0.85 mm. The column ends in a bar with one stitch out to the tip. The other parts of an end
don't make it blunt:

- No stitch near a tip is shorter than the machine's 0.3 mm. The stitches into a tip are 0.41 to 1.56 mm
  long, since the compensation makes each pair long.
- A column that starts at its point sews its lock there, 8 needle points within 1 mm of a ray's tip. A
  column that ends at its point sews the end's lock there.
- The centre walk of a narrow column stops 0.6 mm short of a tip it starts from.
- [A column's ends](#a-columns-ends) squares slanted and curved ends and leaves points as they are.

The points lie on other thread. Within 1 mm of a tip the thickest spot sews 1.7 to 3.95 fills, 3.07 at the
median, most of it the fill or overlap under the column.

#### A hold on the compensation and the cap

M13.59 first limited each side's pull compensation to 40 % of the stitch's width. It made 5 designs' thickest
spots rise by up to 0.09 fills and a traced dog with its details sewn last sew 4.008 fills
(`req_auto_103`, release only, which runs at opt-level 1 with `--include-ignored`). A held stitch is a part
of today's stitch. The hold lays less thread at a point. Measured with the cap and the warning set to 9
fills, so that the cap takes nothing, the dog's spot sews 5.069 fills on `main` and 5.040 held. Its
neighbour 0.5 mm away sews 4.915 and 4.482, since the pointed column there lays 0.56 fills of thread where it
laid 1.00. The cap then runs as usual. On `main` it took the shared column's top points down to 1.10 fills to
bring the neighbour under 4, which held the first spot at 3.918. Held, the neighbour needed less, the cap
took that column only to 1.33 fills, and the first spot stayed at 4.008. The other rises are the same: the
cap is greedy and takes a column's top points only above 4 fills, so a point that lowers one spot changes
where the cap stops at another. A rule at points has to be measured after the cap, on the release-only dog
cases too.

#### The candidates, measured

Each candidate was prototyped and planned on the set. The rows give the 29 points that show and the 57
designs other than the photos. A point's excess is its sewn width less its drawn width.

| | `main` | (a) hold 40 % | (a) taper 2 mm | (a) taper 1 mm | (c) open | (b) run | taper 2 mm and (c) | taper 2 mm and (b) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Excess 0.5 mm in, median | 0.77 | 0.35 | 0.17 | 0.35 | 0.17 | −0.13 | 0.10 | −0.13 |
| Excess 0.5 mm in, most | 1.29 | 0.95 | 0.40 | 0.74 | 0.98 | 0.98 | 0.41 | 0.41 |
| Excess 1 mm in, median | 0.82 | 0.61 | 0.44 | 0.80 | 0.82 | 0.81 | 0.44 | 0.41 |
| Farthest from a tip to its nearest needle point, mm | 0.75 | 0.59 | 0.51 | 0.56 | 1.31 | 1.19 | 1.25 | 1.19 |
| Most fabric bare within 1 mm of a tip | 0 % | 0 % | 0.6 % | 0.6 % | 7.2 % | 7.5 % | 7.5 % | 7.2 % |
| Area above the cap, mm² | 1,184.25 | 1,176.25 | 1,177.5 | 1,184.25 | 1,179.5 | 1,176.5 | 1,172.0 | 1,169.75 |
| Designs whose thickest spot rises | | 2 | 3 | 3 | 0 | 0 | 3 | 2 |

- **(a) Pull compensation that tapers with the column.** Held to a share of the width, 40 % as M13.59 had
  it, the compensation falls at every column narrower than 1 mm, and a point sews 1.8 times as wide as
  drawn. Held to 20 % it changes every column under 2 mm, and 6 designs' thickest spots rise by up to 0.16
  fills. Tapered by distance, each side's compensation is the full 0.4 mm times the pair's distance from a
  tip over a length. Columns change in the last stretch before a point and nowhere else. Over 2 mm a ray sews 0.30 to 0.40 mm
  wide 0.5 mm from its tip, where it sewed 0.90 to 0.96, and 0.66 to 0.78 mm 1 mm in, where it sewed 1.06
  to 1.11. The across stitch 0.2 mm from the tip falls under 0.3 mm, and the engine leaves it out, so the
  tip is one stitch to the pair 0.6 mm in. Over 1 mm the point sews twice as wide as over 2 mm, and a dog reaches
  4.000 fills.
- **(b) A run to the tip.** The column stops where the drawing is 0.5 mm wide and a running stitch goes on
  to the tip. The column's blunt end moves 1 to 2 mm back from the tip, and up to 7.5 % of the fabric
  within 1 mm of a tip shows.
- **(c) Fewer, longer stitches into the tip.** Where the drawing is narrower than 0.5 mm, the pairs lie
  the spacing times 0.5 mm over the width apart, 1.5 mm at most. The pairs keep their compensation, so the
  end stays as wide, with fewer stitches. Needle points within 1 mm of a tip fall from 208 to 95, and fabric
  shows. With the taper the engine's shortest stitch already drops the across stitches under 0.3 mm, so (c)
  adds nothing that (a) needs.
- **(d) A test by symmetry.** Telling a point from a slanted end by how far each rail turns from the
  column's way agreed with M13.60's kinds at 9 of 14 traced ends that meet, since traced outlines wander.
  Every end whose rails meet is a drawn point of the shape, a slanted end's farthest corner as well, so the
  taper applies at each, and M13.60's cases pass with it.

The build, measured again on `main` with M13.57's columns that reach 0.4 mm under a later satin column, sews
the set as the prototype did. With the taper over 2 mm, on each set:

- The 64 designs planned by the command line, the wedges of the sew-out piece among them: the area above the
  cap falls from 1,208.75 to 1,197.0 mm², the photos' from 28.75 to 25.5, and 25 of 319,181 stitches go.
  The 38 points that show sew 0.17 mm wider than drawn 0.5 mm from their tips at the median, where they
  sewed 0.78. The bird's 4.37 fills is `main`'s own.
- The engine's 16 designs' area above the cap falls from 104.5 to 100.25 mm². The 2 badges rise from 3.96
  to 3.99 fills, TS-13A from 3.95 to 3.99.
- 18 sheets of traced letters sew 572.0 mm² above the cap, where they sewed 571.5. One sheet's thickest spot
  rises from 3.97 to 3.99 and 2 fall. The 2 above 4 are `main`'s own, at 4.18 and 4.44.
- The release-only dog cases, run at opt-level 1: the area at 3 fills falls from 50.25, 64.0, 52.75 and
  91.0 mm² to 49.5, 60.5, 49.0 and 84.75. The thickest spots move from 3.99, 3.91, 3.92 and 3.99 to 3.96,
  3.91, 3.99 and 3.98. With details last (`req_auto_103`) no dog sews above 4.
- On the command line's set the mug rises from 3.33 to 3.47 fills, its base layer's route doubled at a
  spot, and the running dog in 6 threads from 3.92 to 3.99. No design sews above 4 that sewed at 4 or under.
- The cases of [a column's ends](#a-columns-ends), the traced letters' (`REQ-AUTO-085`), the shapes that
  swell and taper and the small details pass. TS-13A, TS-13B and TS-13C sew their points narrower, and
  TS-13B sews 3 stitches fewer.

The pictures looked at (the sunrise's rays, the wedges, the mug's saucer, the rules' leaf, TS-13B's m, a
dog) show each point drawn to its tip. The travel stitches across the sunrise's sky are as on `main`.

#### What is built

The owner chose the taper over 2 mm on 2026-11-22, as a default with a setting (`REQ-SAT-032`,
`REQ-AUTO-183`):

- A satin column has `point_taper_mm`, a setting of StitchCraft's own, 0 by default, one length or one for
  each end ([satin columns](algorithms/satin.md#compensation)).
- Automatic digitizing sets it on each satin column from `auto_point_taper_mm`, 2 mm by default, unless the
  shape sets it. A person who wants the blunt end of before sets `auto_point_taper_mm` to 0, for a design
  with `--set` or for one shape in its settings. At 0 every pair is widened by the whole
  compensation and a point ends blunt.

With a rule and no setting, a person couldn't sew the old end if the sew-out shows a point that pulls in. A
setting off by default would leave the rays blunt.

The build sews the set as the prototype did, design by design. A column's lock at a point follows its last
stitches back into the column ([locks](algorithms/locks.md#placement)). Of the 18 points that sew a lock
within 1.5 mm of their tip, every lock needle point lies within 0.06 mm of the drawn shape, where on
`main` they lay up to 0.30 mm outside it. A leaf 12 mm long and 3 mm wide sews its locks 0.04 mm outside its
outline at most, against 0.21 mm at 0. A lock past a narrowed tip would show as a knot. What looks like one
in the pictures at the leaf's and the saucer's tips is the last stitch into the tip with the lock on it,
inside the shape.

#### Open points

- **The cap's greed.** Several thickest spots now rest just under the warning's limit: the running dog in 6 threads at
  3.99 fills, the 2 badges and TS-13A at 3.99, a sheet of letters at 3.99. The area above the cap
  falls on every set. The cap takes a column's top points only above 4 fills, one spot after another, so a
  point that lowers one spot changes where it stops at another (a hold on the compensation and the cap,
  above). A cap that looks at the spots it leaves just under 4 would settle these. That is a step of its
  own.
- **The mug's base layer.** Its thickest spot rises from 3.33 to 3.47 fills, where its base layer runs twice
  over a spot. The base layer's route changes with the saucer's narrower tips.
- **Wider points.** Wedges wider than about 22° at their tip are filled with their outline by the rule
  `uneven`, and their points are drawn by the fill's outline. Only narrower wedges and the tapering ends of
  longer parts are columns with points.

## Neighbours

The shapes of a traced picture meet. VectorCraft's Abutting method traces each area with a hole where the
next one lies, and its Overlapping method, like Inkscape's Trace Bitmap with its Stack option, traces each
colour whole, over the colours under it. Sewn as drawn, either sews badly where shapes meet, and digitizing
mends it in 5 steps, in this order (`stitchcraft_engine::auto::neighbours`, M13.2, M13.12 and M13.18).

1. **Background** (`REQ-AUTO-009`). The lowest shape is the picture's background when it is an automatic
   area with a shape on another path drawn on it, and its outlines cover the box around the design to within
   0.5 mm of each side, its holes and notches aside. Its colour is one that paper may have, white, cream or light grey. In any other
   colour it is part of the picture and sews ([a coloured ground](#a-coloured-ground)). The box is the one around what every shape covers,
   the background's own included, along their curves and not their handles, which may reach past the picture. So a disc in the corner of a square, lowest but covering
   less of the box, is part of the picture. A shape on its own path is the same object's: the readers make a
   fill and its stroke 2 elements on one path, and a design of one shape with a stroke sews it. The strokes
   a VectorCraft trace draws under its shapes along their shared edges, which VectorCraft calls seam fills,
   are never the lowest shape: the reader leaves them out ([REQ-VC-037](vectorcraft-integration.md)). Where a
   shape of a tightly cropped picture touches its edge, the Abutting method cuts a notch in the background
   instead of a hole. A part of the box its outlines leave is a notch when the areas drawn on it fill it, to
   within twice the shapes' tolerance, and it runs along the outlines at least as far as along the box's
   sides, measured 0.5 mm inside them. A part that runs further along the sides is no notch. A disc or a
   rounded square that reaches the sides leaves such parts in its corners, and sews as the picture, though
   the shapes in its corners fill the rest. The cost of this rule is a background cut away along a whole
   side, by a bar down the side say, or cut in two by a band from side to side, which is sewn. The
   background is left out with `SC-W0906` before anything is digitized. With a StitchCraft effect, it sews
   as that effect says. Finding it has the work budget to itself, and a background that needs more is sewn,
   which `SC-W0906` says. What shows of the background inside the picture once the layers are flattened
   (step 2) is sewn: its parts that come no nearer than 0.5 mm to the box's sides. A trace that stacks its
   colours draws the background whole under the picture, a white disc on a badge included, which a trace
   whose colours abut draws as a shape of its own. Such a part sews as the background's own area, and
   `SC-W0906` counts it.

   A picture's plain paper is left out wherever it lies in the paint order, not only as the lowest shape:
   [the paper round a picture](#the-paper-round-a-picture).

   The photo style sews the lowest shape (`REQ-AUTO-221`, M13.86): it sets `auto_ignore_background` off. A
   tracer that stacks a photo's colours draws its commonest colour as one shape under the whole picture,
   and that shape is part of the photo. Measured on 2026-12-12 on 9 photos traced so into 4 to 10 colours,
   leaving it out left a temple 36.5 % bare and 2 flowers 72.3 and 74.7 %. The logo style and a design
   without a style leave it out when it has the colour of paper. A value the
   shape sets, or that `--set` gives, goes before the style's, so `--set auto_ignore_background=true` leaves
   a white backdrop out with `SC-W0906` as before, and `--set auto_paper=any` one of any colour. [M13.86's numbers](#a-photos-lowest-shape-measured)
   are below.
2. **Layers** (`REQ-AUTO-023`, M13.12). Digitized as drawn, a stacked colour's stitches would be chosen for
   its whole shape, though most of it is hidden. Taken as it shows, a broad area with details on it splits
   into narrow columns between them, traced either way, as a flower's middle does round its dots. A
   digitizer fills such an area whole and sews the details on top. So before anything is digitized, the
   layers are flattened, in 3 parts (`auto::neighbours::layers`).

   - **What shows.** The automatic areas drawn after an area are taken from it where they overlap it by
     more than twice the shapes' tolerance, as the order measures an overlap ([Sewing
     order](#sewing-order)). Rounding leaves hairlines where edges drawn as one meet, as round a disc drawn
     a hair larger than the disc on it. A part of what is left that is narrower than twice the shapes'
     tolerance everywhere, measured as a narrow part is, is such a hairline and is dropped. An area that
     they cover whole sews nothing (`SC-I0904`), and so does one of which only hairlines are left.
   - **Details.** Where what shows of an area is wider than its widest satin column somewhere
     (`auto_max_satin_width_mm`), the area is digitized whole under its details, the automatic areas that
     fill one of its holes. They fill the hole when what they leave of it is no wider than twice the shapes'
     tolerance, or smaller than the area's smallest area. The hole is closed, and the area's stitches are
     chosen by its width with the hole closed ([Stitch types by width](#stitch-types-by-width)). An area,
     or a part of one, no wider than a satin column everywhere, such as a letter or an outline, keeps its
     holes, and the shapes in them sew beside it. Closed, it would be a broad fill under them. Specks in a
     hole aren't details. When only specks fill a hole, the hole is left open, and the specks merge into the
     area round them (step 4), which closes it. A hole is filled from the parts whose boxes meet its own, and costs
     the work of those parts alone.
   - **Moved back.** The area sews before its details, so that they lie on it. It moves back in paint
     order past them, past the automatic areas whose part that shows doesn't overlap it, and past the
     other shapes whose boxes don't come within twice the shapes' tolerance of its box. It never moves
     across a stop, nor when it has a stop after it. The areas move the largest first, so that an area
     moves before the areas inside it. Once all have moved, a hole whose details don't all sew after its
     area is left open: sewn after them, the area would cover them. The area couldn't move back past them,
     or another area that has one of them for a detail moved back past it. On a red square with a white
     ring on it and the red showing again as a bullseye in the ring's hole, the ring moves back before the
     red, the bullseye being its detail, and the red's hole is opened again round the ring.

   The overlaps (step 5) then cut the area away under its details, the overlap inside their edges. So a trace
   that stacks its colours sews as one whose colours abut. An area whose region changed is given its new
   outline, and one whose region is what it was keeps its path as drawn. `SC-I0908` counts the areas that
   sew only what shows of them and those digitized whole under their details.

   Each area has the work budget to itself at each step of the flattening, and again when it is given
   what it sews. It costs a unit for each shape and each part it looks past, and the work of those near
   it. An area that needs more work for a step does without it. One that needs more to find what shows of
   it is sewn as it is drawn, in its place, but for the background, which is left out whole. The other
   areas' holes are found without it. When finding an area's details needs more work, its holes are kept
   open. When its move does, it keeps its place, and the holes whose details then sew before it are opened
   again. When giving it its region does, it is sewn as it is drawn, and isn't counted as digitized whole.
   `SC-I0908` names each. `SC-E0009` names an area whose region the region code fails to join, a bug,
   which is treated the same way.

   All the areas of a design together have the work of 4 budgets (`REQ-AUTO-247`). Once it is spent the areas left do
   without, and one `SC-I0908` says of how many steps. The largest of 157 plans of photos took 0.73 of a budget. A
   photo traced in the machine's 61 threads, 6,212 shapes, took over 40.

   The test pictures ([Testing](#testing)) sew alike traced either way. An emblem 60 mm wide, a navy
   square with a white disc, a red star on the disc and 3 gold bars, on white, sews the same shapes with
   each thread. The navy square is one tatami fill of 1,848.5 mm², sewn first. The white disc is one fill
   of 380.7 mm² as its layers are flattened, sewn after it: the disc's 531 mm² less the star, which it then reaches under. The bars
   sew as satin columns 3.00 mm wide, as drawn, and the star as one fill. The stitches of the 2 traces
   differ by about 1 %, because the traces draw their colours in different orders. A button, a yellow disc
   24 mm across with 7 orange dots in a black rim 2.5 mm wide, sews the same shapes with each thread either
   way, and as many stitches, 1,925, 1,845 of them in the same places. Its yellow
   is one fill of 445.9 mm² under the dots, each dot a fill too, and its rim a satin column 2.50 mm wide.
   `tests/auto_pictures.rs` keeps the pictures sewing so.
3. **Thin lines** (`REQ-AUTO-090`, M13.18). A trace of a photo draws soft shading and the strands of fur as
   thin lines between patches. Each sewed as a running stitch between 2 fills, which ended their rows on it:
   the traced dogs sewed 15 to 34 shapes so, and those lines caused most of their stitches astray, their
   slivers and their jump threads. A digitizer sews such a strand as part of the patch it lies in. So once the
   layers are flattened, and before the stitches of any area are chosen, a part of an automatic area that is
   narrower than the narrowest satin stroke everywhere, and is no speck, is a thin line when its width varies
   along its centre lines by `auto_min_line_unevenness` of its width or more, measured as a column's
   unevenness is ([The measures](#the-measures)). It merges into the automatic area it shares the longest
   edge with, which may be the rest of its own area, the edge measured as a speck's is (step 4). Every area
   gives up its thin lines first. A line then goes into what its neighbours keep. On a tie it goes into the
   area that sews first. A thin line that doesn't touch an automatic area sews as a line. The thin lines of a
   shape that turns `auto_fill_uneven` off sew as lines, as with the `logo` style and in a picture told to be a
   [flat drawing](#a-drawing-in-its-own-colours). So do the thin lines of a shape that names its stitch. An area
   whose every part merges sews nothing. `SC-I0915` names each line merged, by its area, and where it went
   (`auto::neighbours::lines`). The bound of 0.05 is StitchCraft's own. The dogs' 80 thin lines vary by 0.09
   to 0.46 of their width, and TS-13B's window lines, drawn with an even pen 0.3 and 0.6 mm wide, by 0.01.
   The rule goes by the line's width and how it varies, never by what the picture shows. Each area has the
   work budget to itself to find its thin lines, and each line to find where it goes. One that needs more
   keeps its lines, and `SC-I0915` says so. The measure of thread astray paints the picture with each line
   merged in its neighbour's colour (`auto::as_merged`), since the neighbour's thread covers it by the rule.

   Lines merge only while the picture keeps its likeness (`REQ-AUTO-095`, M13.44,
   `auto::neighbours::lines::parts`). A line that doesn't touch another piece of its colour is a part of the
   picture by itself, as [the likeness measure](#likeness) counts parts, and merged into a neighbour of
   another colour it takes its colour away, as with a twig or the pale rim of a petal. The
   lines of one colour that touch each other are one group. A group that touches a piece of its colour that
   is no speck merges freely, since its colour still shows there. Any other group that is a part costs the
   picture's likeness 1 of its colour's parts, divided by the number of colours. The groups that share an
   edge with an area merge the cheapest first, those of the colour with the most parts, and of 2 as cheap
   the smaller, while their cost stays within `auto_min_likeness` of the picture's likeness. The rest sew
   as lines, and `SC-I0915` says so. A part is defined once, by `auto::is_part`, and the measure imports it.
   It is 0.85 by default since M13.45. At 0 nothing is measured and every line merges
   ([Merging by likeness](#merging-by-likeness)).
4. **Specks** (`REQ-AUTO-008`). An automatic area, or a part of one, smaller than 1 mm² is too small to sew:
   it would sew a knot. It is merged into the automatic area it shares the longest edge with, which may be
   its own. A speck that fills a hole goes into the area around it, and no hole shows where it was. One that
   rounding left a hair from the rest of its own area rejoins that. On a tie, it goes into the area drawn
   first. The edge 2 shapes share is how much of the area's rings lies within twice the shapes' tolerance
   of the speck. A speck that lies mostly on a ground nearer its colour is left out, and the ground shows
   ([The ground under a speck](#the-ground-under-a-speck)). A speck that doesn't share an edge with an automatic area sews as it is drawn when it is a
   letter's piece ([A letter's small pieces](#a-letters-small-pieces)). Any other is left out, and so is
   one whose neighbours need more work to find than the budget allows it: put back as drawn, it could
   overlap a speck merged in beside it. `SC-I0905` names each speck, by its area rounded to a hundredth of a square millimetre and
   kept under 1 mm², and where it went. A line filled because it is too wide for a column (M13.1) is an area
   too, so a part of it that small is a speck.
5. **Overlaps** (`REQ-AUTO-007`). Pull draws stitches in from the edges of their shape, so shapes that only
   meet show fabric between them. Each automatic area reaches its overlap, 1 mm, under each area, satin
   column, filled line or part's line or column sewn after it, from where it touches that shape, and no
   further than that shape as it is sewn. Under an area it reaches that far along its rows and less across
   them, half as far under a narrow part, and not where an area sewn before it already sews
   ([Less thread where areas overlap](#less-thread-where-areas-overlap)). The areas are taken from the last sewn to the first, so each
shape is taken as it is sewn: across a line narrower than the overlap, an area reaches on under the area beyond it.
   Shapes touch where their edges meet within twice the shapes' tolerance, so a gap that rounding left
   between edges drawn as one closes too. Along an edge where a shape runs on near the area without
   touching it, the area doesn't reach, and fabric shows between them as drawn, but for the overlap round
   the end of where they touch. A satin column covers the
   area between its rails as they are sewn, turned to run the same way. Where an area or a part's line or
   column sewn after the area covers part of it, as the details on an area digitized whole do, the area is
   cut away under that shape, the overlap inside the shape's edge, and that part is sewn once. Sewn whole, it
   would sew twice there, stiff and thick. A part of the area that such shapes cover whole sews nothing,
   however near their edge it lies. So does an area they cover whole. A trim or a stop after
   such an area has no place, as after any element that sews nothing (`SC-W0505`). `SC-I0901` counts only
   the shapes that sew. A part's line or column covers its part, and isn't cut away itself. It sews
   nothing when the areas, and the lines and columns of other shapes' parts, sewn after it cover the part
   whole, and it sews whole when they cover the part in places. A satin column or a line digitized from a
   stroke and sewn after an area goes over it, and the area is sewn whole under it, but under a line's satin column it is
   [cut away as well](#lines-sew-clean). Cutting a fill round
   small letters adds stitches and can leave gaps
   ([Inkscape forum](https://inkscape.org/forums/embroidery/techniques-for-making-text-on-top-of-a-fill-more-crisp/)).
   `SC-I0904` counts the areas that reach under others and those cut away. It also names each area cut away
   whole, which sews nothing. The areas are named in the order they are sewn.

Only automatic areas change. A shape with settings is sewn as they say, and a satin column or a line
digitized from a stroke or a part keeps its stitches: a column is sewn past its rails by its pull
compensation, 0.4 mm ([Settings by width](#settings-by-width)), and by the overlap past a rail that a shape
sewn after it runs along ([Neighbours that overlap](#neighbours-that-overlap)). A fill that bounds no area is left to its fill, which says so.
The areas are taken from the last sewn to the first, so that each meets the shapes after it as they are
sewn. Each area has the work budget to itself for its specks and for its overlaps, and costs the work of the
shapes near it and a unit for each other shape it looks past, not the work of the whole design: what a
shape sewn after it paints is found once, with the work budget to itself. An area whose overlaps need more
keeps the region it has, and a speck that needs more is left out. `SC-I0904` and `SC-I0905` say so. A satin
column whose area needs more is not reached under, which `SC-I0904` says too. The regions are combined by
one function, which cuts the rings of both where they meet and keeps the faces by their winding numbers
(`normalize::region::ops`).

**Measured.** The test pictures ([Testing](#testing)) are sewn as drawn, each shape a tatami fill, and
digitized, and the edges where their shapes meet are measured with the thread pulled in by 0.4 mm, the
pull the overlap is there to make up for: the share of the edges that the top stitches' thread covers
once each is pulled in where the thread turns (edge coverage, `stitchcraft_testkit::metrics`).

| Test picture | As drawn | Digitized | Stitches as drawn | Stitches digitized |
|---|---|---|---|---|
| Stripes, 3 abutting | 98.9 % | 100 % | 2,994 | 3,221 |
| Badge, abutting | 89.1 % | 97.2 % | 3,761 | 3,764 |
| Badge, stacked | 100 % | 97.2 % | 3,981 | 3,764 |
| Badges in a row, abutting | 94.2 % | 99.9 % | 4,947 | 4,867 |
| Badges in a row, stacked | 100 % | 99.9 % | 4,872 | 4,867 |

The abutting badge's shapes, sewn as drawn, leave a tenth of their edges bare. Digitized, they overlap, and
97.2 % is covered. The stripes' edges are covered as drawn too, but by the running stitches the fills travel
on along them, under their rows, not by the rows: digitized, the rows themselves overlap. The stacked badge as
drawn sews its lower colours whole under the upper ones, which covers its edges with 217 more stitches,
6 %, sewn twice. Digitized, it sews the abutting badge's stitches, every one. The row of badges, each
the badge at three fifths of its size and sewn in the order below, covers its edges as the badge does, and
stacked it sews the abutting row's stitches. Without pull, every edge is covered as drawn and
digitized alike, to within a hundredth. `tests/auto_pictures.rs` keeps the numbers
from falling back, and MC-8 tells whether 0.4 mm is the pull on the machine.

### The ground under a speck

A trace of a drawing with hatched shades is full of specks. What a bit of hatching beside a letter touches is other specks,
which never take one, and the letter. So it went into the letter and sewed in the letter's colour. On a brown sign with white
words 64 bits of hatching, 30 mm² in all, hung on the letters as white shreds. The ground of the sign lies under them all, in a
brown much nearer theirs.

Since M13.167 (`REQ-AUTO-287`) such a speck is left out and the ground shows, when 3 things hold:

- The area it shares the longest edge with lies along less than half of its edge (`BESIDE` in
  `crates/stitchcraft-engine/src/auto/neighbours/specks.rs`). An area along more of it surrounds the speck, which is then a dot of
  noise in that area. Tried without this, such a dot in a red leaf sewed as a white hole.
- An area drawn before the speck covers 0.9 of it (`COVERED`). The last one drawn is the ground.
- The ground is nearer the speck's colour than the area beside it, by CIEDE2000. Tried without this, the hub of a white wheel
  on a green shield showed green, for its grey is nearer the white.

The rule leaves out a speck that doesn't share an edge with any area: the dot of an i drawn on a ground is
[a letter's piece](#a-letters-small-pieces).

2 other rules were tried first. Specks taken in the order of the edge they share changed little. A bound on how far apart the
colours of a speck and its area may lie cleaned half of one word at 25 to 35 and no word whole.

**Measured** on 128 pictures of logos, patches, words, drawings, pets and photos: 12 change, none with a thread change more. Beside
the sign, a thin axle inside a white ring no longer sews as a white bar. What gets worse:
bits of an area that specks had joined to it now sew on their own, as at most 6 fills under 1.4 mm² in a picture (`SC-W0304`).

### A letter's small pieces

A trace tiles its picture. The specks it leaves share an edge with a neighbour and merge into it. A speck
that doesn't share an edge with an automatic area is something drawn on its own. Measured on 409 pictures
and 1,455 texts on 2026-12-15, every such speck was a piece of a letter, 27 pieces in all, and none was on a
traced photo. Most were the dots of an i. The others were thin stems and a full stop. Left out, the word
read wrong: "f ne candles", "est n neteen ten".

Such a speck sews as it is drawn when 2 things hold (M13.99, `REQ-AUTO-008`):

- It is at least 0.3 mm wide on average: its area over its length, the longest distance between 2 points of
  its outline. That is most of a thread's width, so a row of thread covers it. A sliver narrower would sew a
  knot.
- It lies within 1 mm of a part its own shape keeps, as a dot lies over its stem. That part is an
  automatic area or a narrow part of one, whatever it sews as. A spot far from its shape is no
  letter's piece.

Since M13.126 [the place of a speck in a word](#thin-letters-and-the-dots-of-letters) is looked at first, and keeps many more. Any
other is left out, as before, and `SC-I0905` says which (`PIECE_WIDTH` and `PIECE_NEAR` in
`crates/stitchcraft-engine/src/auto/neighbours/specks.rs`). The pieces measured 0.32 to 0.82 mm wide and 0.25 to 0.84 mm from their shape.
The bounds weren't fitted to them. Every picture's specks were letters' pieces, so drawn cases test both
bounds: a sliver 0.25 mm wide beside a letter and a spot 3 mm from its shape stay out.

![A navy i, l with a thin stem, and a block letter with its full stop over a red bar with a sliver and a far spot, in the simple style, as main sewed them before M13.99. Main leaves out the small pieces, the i's dot with them.](../images/generated/auto-letter-pieces-main.png)

![The same shapes with M13.99. The letters' small pieces sew as drawn, each reached by a jump. The sliver and the far spot are still left out.](../images/generated/auto-letter-pieces.png)

**Measured** on the design sets (medians of main, the rule and C). Small text left bare on text falls from
0.69 to 0.38 % (C 0.19 %), and on logos from 0.44 to 0.42 % (C 1.55 %). Bare cloth on logos falls from 0.38
to 0.22 % (C 0.56 %). On the 11 pictures the rule changes, small text left bare falls on every one, from
4.93 to 0.77 % at the most, and the thickest spot rises on none. Each gains 12 to 38 stitches.

### A photo's lowest shape, measured

M13.86 measured 9 photos on 2026-12-13, each traced by a tracer 90 mm across into 4 to 10 colours, once
with its colours cut out side by side and once stacked, and planned with `--style photo`, on `main` at
`cb90aa93` and with the photo style that sews the lowest shape. Bare is the share of the picture that no
thread covers. Stitches and the thickest spot, in fills, are as `stitch inspect` reads them.

| Photo, colours, trace | Bare, % | Stitches | Thickest, fills |
|---|---|---|---|
| cat 4, side by side | 0.1 → 0.1 | 23,329 → 23,329 | 4.05 → 4.05 |
| cat 8, side by side | 0.2 → 0.2 | 28,326 → 28,326 | 4.11 → 4.11 |
| coffee 6, side by side | 0.1 → 0.1 | 19,277 → 19,277 | 4.30 → 4.30 |
| coffee 10, side by side | 0.1 → 0.1 | 22,665 → 22,665 | 4.00 → 4.00 |
| rocket 5, side by side | 0.1 → 0.1 | 14,600 → 14,600 | 3.89 → 3.89 |
| motorcycle 7, side by side | 0.2 → 0.2 | 28,589 → 28,589 | 4.18 → 4.18 |
| temple 8, side by side | 36.5 → 0.1 | 20,681 → 23,504 | 4.14 → 4.29 |
| flower 4, side by side | 74.7 → 0.1 | 6,928 → 12,811 | 3.78 → 4.09 |
| flower 10, side by side | 72.3 → 0.0 | 9,186 → 14,987 | 3.96 → 4.10 |
| cat 4, stacked | 1.9 → 0.2 | 34,589 → 35,439 | 4.92 → 4.93 |
| cat 8, stacked | 1.9 → 0.2 | 34,433 → 35,330 | 5.40 → 5.32 |
| coffee 6, stacked | 0.2 → 0.2 | 32,480 → 32,480 | 4.67 → 4.67 |
| coffee 10, stacked | 0.2 → 0.2 | 32,310 → 32,310 | 4.54 → 4.54 |
| rocket 5, stacked | 61.9 → 0.1 | 15,121 → 20,412 | 4.35 → 4.50 |
| motorcycle 7, stacked | 0.3 → 0.3 | 34,037 → 34,037 | 4.65 → 4.65 |
| temple 8, stacked | 0.2 → 0.2 | 29,197 → 29,197 | 4.37 → 4.37 |
| flower 4, stacked | 71.0 → 0.1 | 12,405 → 18,135 | 4.72 → 4.21 |
| flower 10, stacked | 71.0 → 0.1 | 12,174 → 17,812 | 4.33 → 4.18 |

Every photo sews 0.3 % bare at the most. Where the rule didn't find a background on `main`, the photo
sews the same stitches. Where it left the lowest shape out, the photo sews 2 to 85 % more stitches,
since that shape sews now, and its thickest spot moves by -0.51 to +0.31 fills. The 2 stacked cats were
1.9 % bare on `main`, where their lowest shape was left out but for what showed of it inside the picture. A rocket drawn in layers by a script, in 5
colours, was 31.7 % bare and is 0.0 %.

### The paper round a picture

A logo saved as a JPEG file lies on white paper, and the paper isn't meant to sew. [The background rule](#neighbours) looks at the
lowest shape. A tracer draws the commonest colour first, and on a patch that is the patch's own. So the paper wasn't the lowest
shape in 146 of 180 traces of JPEG files, and a white square sewed behind the patch. Since M13.129 the paper is found wherever it
lies (`REQ-AUTO-264` to `REQ-AUTO-268`, `auto_paper`). The code is one module, `stitchcraft_engine::auto::neighbours::paper`, which
says of each white area what it is: paper, a hole that shows it, a hole that shows a ground, or a part of the drawing.

**What is paper.** One light, nearly grey colour: white, cream or light grey. Old and unbleached paper is creamier than white paper is ever tinted another hue. So near yellow the colour may lie 15 from grey, and 10 elsewhere. A photo's paper has the same bounds
([a photo recognized without a style](#a-photo-recognized-without-a-style)), and they are written once, in
`stitchcraft_plan::palette::color`. In that colour, the parts that come to the edge of the box round the picture are paper in 2 cases:

- Together they run along more than half of the box's sides.
- 2 or more of them each run at least as far along the sides as inside the picture. The corners round a tightly cropped patch do.

The shapes of the picture also have to cover the whole box, as a trace of a picture without a see-through part does. A white
patch with round corners on nothing leaves its corners bare, so it is no paper.

**A see-through picture.** A PNG file whose edge is see-through was cut out of its paper already. What is white at its edge is
drawn, such as the light border of a patch. That border has the shape that paper has, so `stitch plan`
sets `auto_paper` to `lowest` when a pixel of the picture's edge is see-through (`REQ-CLI-049`).

**The holes of letters.** A trace whose colours abut draws the white in an o as a shape of its own. It shows what the letter lies
on when the letter is no wider than a satin column or than its hole, and has 2 holes at the most. A white star on a patch
fills a hole of the patch too, but the patch is broad, so the star is drawn. What such a hole shows depends on where the letter
lies:

- On the paper, the hole is left out with it.
- On a ground of the hole's own colour, such as the white of a seal, the hole is a part of that ground. The ground sews whole
  under the letter. A patch of its own in each o sewed before, with loose threads from one to the next.
- On anything else, the hole is a shape of the drawing.

**A word's holes go together** (M13.164, `REQ-AUTO-289`). The hole of a heavy R is narrower than its strokes, and the joined letters of
a script are one shape with more than 2 holes. By the rule above both sewed white beside letters that showed the cloth. Such a hole
is now left out when fewer than half of the parts of its word have one that sews. 2 bounds keep this to writing. The
holes cover at most a quarter of what the letter does, and nothing of a third colour lies in the box round it. An emblem's oval has larger
holes, and its white sews. Of 144 logos and patches as JPEG files on white, 6 changed, each a word with uneven holes before. Without the 2
bounds 5 more did, and lost white that is drawn. 
**A word in joined script** (M13.166, `REQ-AUTO-285`) is one shape and often has no letters near it to go by. It is told by how it
is drawn. It has 3 holes or more, it is longer than high, and its strokes are thin for its height. Its holes may cover 6 tenths of what
it does, as those of a light script do. Of 60 words in 12 fonts 10 change, and none of the 144 logos and patches. A short word that is nearly as high
as long isn't told so, such as `dog` with its deep `g`, and neither is a very light script. Their holes still sew white.

The ground in a frame, a ring round a room of 15 mm or more, stays a shape of its own, as it was when the frames were measured
([the ground under frames that touch](#the-ground-under-frames-that-touch)).

**Rims.** A JPEG file rings beside an edge. On cream or light grey paper that traces as white strips round the drawing, up to half a
millimetre wide. A strip goes with the paper when it lies between the paper and the drawing, is 0.6 mm wide or less on average, and
its colour is at most 9 from the paper's (`REQ-AUTO-268`). In the traces of 319 JPEG files 204 light parts against the paper
are such rims, 0.53 mm wide at the most and 3.4 to 8.5 from the paper, and 1 is drawn, 2.4 mm wide. A white line on cream paper has the paper on both sides,
so it sews. So a white outline thinner than that, drawn between a patch and cream paper, is lost.

**What an outline encloses.** White inside a drawn outline with words or a drawing in it is part of the drawing, and sews. That is
the owner's choice of 2026-12-27. On a white shirt it could stay bare, and `--set auto_paper=inside` leaves it out. A
white ring no wider than a satin column, as beside a border, sews either way.

<!-- shot: auto-paper -->
**the paper sewn, as before**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the paper sewn, as before](../images/generated/auto-paper-1.png)

**the paper left out, the default**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the paper left out, the default](../images/generated/auto-paper-2.png)

**the white in the frame left out too**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the white in the frame left out too](../images/generated/auto-paper-3.png)
<!-- /shot -->

**Measured** on 2026-12-27 on 319 logos and patches as JPEG files, and on the 229 of them that are clean PNG files, main beside
the branch:

| Measure | main | branch |
|---|---:|---:|
| JPEG files whose paper sews, 3 mm² or more | 273 | 16 |
| thread on paper, the JPEG files | 335,800 mm² | 18,400 mm² |
| stitches, the JPEG files | 3,370,000 | 2,620,000 |
| jumps, the JPEG files | 2,498 | 1,758 |
| plans over 4 fills by planning's own measure, the JPEG files | 3 | 4 |
| stitches, the PNG files | 1,771,000 | 1,747,000 |
| jumps, the PNG files | 1,204 | 864 |
| holes of letters on a ground that show less than a tenth of themselves, of 951 | 227 | 130 |

13 of the 16, and nearly all of that thread, are the white inside a drawn ring, which is meant to sew. The other 3 have thin lines or slivers beside an edge. Of
the PNG files only the holes of letters on a ground change. The median hole there is as open as before. 40 photos sew the same bytes.

What gets worse:

- A picture whose white bars run up to its left and right sides loses them, 1 of 30 made to keep their white. By their
  shape they are paper beside a patch.
- A bold round letter that `main` filled under a patch in its hole now sews as rows, as the other letters of its word do. It has no
  outline round it, its edge has steps, and about half of its hole is left. Seen on 59 letters, on 50 of the 548 plans. By eye
  `main`'s o is better. The cure is where the sewn edge lies (M13.137).
- 2 plans go from 4.0 and 3.9 fills to 4.1, on less than 0.1 mm². With the paper gone the threads sew in another order. In the
  experiment one hexagon patch sewed 5.8 fills so: a thin line of a false third colour (M13.135) sewed 2nd and not 5th,
  and its thread went through a bend about 9 times. As built it sews 4.0.
- White lines that echo a letter on cream, with the cream on both sides, still sew, as on `main` (M13.136).

### A coloured ground

Since M13.138 a ground of another colour than paper sews (`REQ-AUTO-009`, `REQ-AUTO-269`). The background rule left out the lowest shape
whatever its colour. A logo on a blue square lost the square, and its white letters lay on bare cloth, each with a loose blob of blue
in its hole. Whether it did hung on the order in which the tracer drew the shapes: of 40 logos drawn on a coloured ground, 27
lost it as PNG and JPEG files, and 39 as SVG files.

Now one question decides, the same for the lowest shape, for the paper round a patch and for a photo's paper: may paper have this
colour? A white, cream or light grey ground is left out, and any other sews.

<!-- shot: auto-ground -->
**the ground sewn, the default**

![The logo sewn 2 ways on grey-blue cloth. Above, navy thread fills the whole ground round the gold ring, the letters O and D and the gold bar, and inside them. Below, only the ring, the red square, the letters and the bar are sewn, and the cloth shows everywhere else., the ground sewn, the default](../images/generated/auto-ground-1.png)

**the ground left out, for cloth of its colour**

![The logo sewn 2 ways on grey-blue cloth. Above, navy thread fills the whole ground round the gold ring, the letters O and D and the gold bar, and inside them. Below, only the ring, the red square, the letters and the bar are sewn, and the cloth shows everywhere else., the ground left out, for cloth of its colour](../images/generated/auto-ground-2.png)
<!-- /shot -->

**A choice.** White lettering on black is often meant for a black shirt, and no picture says so. So `SC-I0933` names the ground's
colour, and `auto_paper=any` leaves it out. The cloth has the ground's colour then. What outlines enclose in that colour is left out
with it, narrow strips too. It is one setting: in the `photo` style, which turns `auto_ignore_background` off, `any` leaves the backdrop out as well.

**What counts as a ground** lies round the picture as paper does ([the paper round a picture](#the-paper-round-a-picture)). A border
drawn to the picture's edge does too. It is no wider than a satin column, so it isn't a ground. But a ground with a line round the picture
on it is as narrow outside that line, so what the line encloses counts too. 3 stripes have no ground, since none runs along more than half of the sides.

**Measured** on 2026-12-27, `main` with the paper rule beside the branch. The look is the share of the drawn area that differs to the
eye at arm's length:

| Set | Designs that change | Drawn, left bare | The look, off by |
|---|---:|---:|---:|
| 40 logos on a coloured ground, SVG | 39 | 138,038 to 63 mm² | 51.2 to 4.6 % |
| the same, PNG | 27 | 94,444 to 0 mm² | 31.8 to 2.1 % |
| the same, JPEG | 27 | 94,464 to 0 mm² | 31.8 to 2.1 % |
| 30 logos with white of their own, JPEG | 2 | 14,090 to 1,768 mm² | 10.9 to 5.0 % |
| 36 logos on 12 papers, JPEG | 7 | none | 12.6 to 6.8 % |

The papers run from white to champagne. Without the wider bound for cream, 16 of those 36 as PNG files get worse, since their paper then sews.
60 dark and 60 fresh logos on white sew the same bytes as PNG and JPEG files, and so do 40 photos. No design of any set got worse.

What it costs:

- The JPEG files on a coloured ground take 71 % more stitches, since the ground sews.
- The smallest holes of bold letters close on a sewn ground. As PNG files 97 of 205 are shut, and 71 were. Before, they held a loose blob
  of the ground's colour. The cure is where the sewn edge lies (M13.137).
- A pale tint less than 10 from grey, such as the palest blue, is still taken for paper.

### The fabric's colour

A logo with black letters on a black cap needn't sew them. A design's settings may name the fabric's colour (`DesignSettings::fabric`,
`REQ-AUTO-284`, `stitchcraft_engine::auto::neighbours::fabric`). An automatic shape within 6.6 of it by CIEDE2000 isn't sewn, and what shows of it is
cut out of the automatic areas under it. A trace that stacks its colours draws those whole, so they would sew where the fabric is to show. What
lies over the shape stays: a red dot on a black disc on gold sews on the gold.

It comes after [the paper](#the-paper-round-a-picture) and [the ground](#a-coloured-ground) are found, since both go by all that covers the
picture's box. A coloured ground in the fabric's colour goes with the rest, whatever `auto_paper` says. A line under a black shape isn't cut, and
shows there. Shapes with settings sew as they say.

The 6.6 was chosen on 57 drawings on 2026-12-31, each sewn for the colour of one of its threads. At 10, a colour of its own was left out with it on 6 of them,
from 6.8 away: the gloss on a button was one, and the shaded side of a red box another. The off-black #1d1d1d lies 6.5 from black, and paler greys
are a person's to name. `SC-I0938` then says which colour is the nearest.

### An outline round a fill

A tatami fill's rows end at its edge, and the thread pulls each row's end in. On a small shape with points,
such as a star 5 mm across, the ends of the rows are most of what shows, and the points sew blunt. A
digitizer runs a stitch round such a shape after filling it, which draws the edge as one line.
`auto_fill_outline` does that for a design (M13.27, `REQ-AUTO-051`), read of its lowest automatic
shape as the base layer's settings are.

Each automatic area then sews a running stitch along its edge, in its own thread, in an element of its own
straight after the area, named after it with `#2`. The edge is the area's as the layers and the specks
leave it, before the area reaches under its neighbours: what shows of it. Where a shape sewn after the area
touches the edge, the area lies under that shape by the overlap, and a run along the edge would lie under
that shape's stitches and thicken them. So the outline leaves out the edge within `auto::TOUCHING` of each
shape sewn after the area, and of each other element of the area's own shape, whose columns and lines are
the same shape going on. A line digitized from a stroke goes over an area, and hides no edge. The edge is
cut into pieces no longer than 0.5 mm, and a piece shows when its middle lies in none of those shapes. The
pieces that show in a row are one line, a ring where the whole edge shows. A line shorter than 3 mm is left
out, since 2 stitches beside a neighbour's edge sew a knot.

The setting is on by default since M13.28. M13.27 left it off, for the jumps it cost a traced photo.
Shown the badge's stars with and without it, the owner said that outlines were better all along. The Auto
effect's dialog has a row for it ([Settings](#settings)). The photo style turns it off
([the photo style sews no outline](#the-photo-style-sews-no-outline)).

An outline's stitches follow a round edge. A running stitch keeps to its path within its tolerance, which
is 0.2 mm unless a shape sets it. Stitches 2.5 mm long stray 0.16 mm from a circle 9.6 mm across, so the
badge's moon was outlined with 12 sides. An outline has a tolerance of `auto::OUTLINE_TOLERANCE`,
0.1 mm, unless its shape sets `running_stitch_tolerance_mm`. Its stitches are then shorter where the edge
bends, never shorter than the machine's shortest stitch, and the moon has 18 sides.

An outline is sewn with as few jumps as its lines allow (`REQ-AUTO-052`). A traced area's edge is hidden
wherever a neighbour sewn later touches it, often for a few millimetres, and each hidden stretch parted 2
lines by a jump. The outline now sews through a hidden stretch of `BRIDGE`, 25 mm, or less, along the edge
and under the shape that covers it, at a stitch for each 2.5 mm. The longest hidden stretch of a ring stays
out, because sewing it would join nothing. Under a fill sewn after the area the limit is 12 mm
([the outline under a later fill](#the-outline-under-a-later-fill)). Of an outline's lines, the one with an end nearest where the
next element starts sews last and ends there. An open line is turned round for that if need be, and a ring
starts at its corner nearest that place.

What the outline costs, measured on 2026-11-15 with the setting off and on:

| Picture | Stitches | Jumps | Thread changes |
|---|---:|---:|---:|
| Alpine Night, the demo's badge | 5443 to 5575 | 9 | 3 |
| Pear | 5096 to 5517 | 4 | 2 |
| Lettered patch | 25340 to 25944 | 37 to 38 | 4 |
| Dog on turf, 6 threads | 10420 to 11400 | 79 to 84 | 8 |
| Dog on turf, 9 threads | 11158 to 12261 | 91 to 97 | 12 |
| Running dog, 6 threads | 11330 to 12479 | 79 to 82 | 8 |
| Running dog, 9 threads | 13115 to 14417 | 106 to 109 | 12 |

An outline sews in its fill's thread straight after the fill, and doesn't change the thread. Before the 2
wins the traced dogs' outlines brought 19 to 30 jumps each, and they bring 3 to 6 now. Sewing through every
hidden stretch, whatever its length, brings 0 to 3, for 400 more stitches on each dog: 25 mm is where the
stitches spent stop buying jumps. The jumps that are left come from a fill joined from 2 parts of one
shape, whose 2 outlines each leave out the edge between the parts, from a ring and a line of one outline
that lie far apart, and from hidden stretches longer than 25 mm. Each jump is a thread that a machine with
one needle leaves to cut by hand. Since M13.17 the needle runs under the shapes sewn later wherever a hidden
way exists ([runs in place of jumps](#runs-in-place-of-jumps)).

## Covering the fabric

The fabric's colour can't be chosen. It may be black, so a design has to cover the fabric by itself. The
measure of bare fabric ([Sewing order](#sewing-order), `REQ-AUTO-025`) passes a patch under 1 mm², and its
disc needs 0.45 mm of bare fabric on the grid, so a sliver 0.4 mm wide between 2 shapes passes too. On the
traced dog such slivers lay between strands of fur and beside the nose, and on dark fabric each was a dark
line. M13.16 of the [roadmap](../plan/roadmap.md) made the measure stricter, and built one underlay under
the whole design and a wider overlap between neighbours to meet it (`REQ-AUTO-027` to `REQ-AUTO-029`,
`REQ-RND-003`).

### The stricter measure

`stitchcraft_testkit::fabric::cover` paints the picture as the measure of bare fabric does (`REQ-AUTO-027`).

- **The design** is what the picture paints, with the slits between its shapes that are narrower than a
  thread: the painted places closed with a disc 0.4 mm across. A hole a thread wide or wider stays fabric.
- **Its edge**, the outermost 0.2 mm of the design, isn't measured. A fill's first row lies up to a row's
  spacing inside the outline, and beyond the outline is fabric anyway.
- **Bare** is the part of the rest that the top stitches don't cover, and **open** the part that the thread of every role leaves uncovered. The
  base layer is underlay: it shows in a bare place, and it doesn't make the place covered.
- **A gap** is a place where a disc 0.35 mm across fits on bare places, 7 pixels of the grid. A strip of
  fabric 0.4 mm wide holds 7 or 8 pixels by where it lies, so this disc fits in every such strip, and the
  9 pixels of the older measure's disc fit in none.
- **The base layer lies under** a place inside the shape that one of its pieces fills
  ([below](#one-underlay-under-the-whole-design)).
- **The rim** is the band along the design's outline that the base layer's offset leaves without a base
  layer, 0.4 mm wide by default. A part of the design narrower than twice that is all rim.
- **A sliver** is a gap no larger than `auto_base_sliver_mm2`, 0.4 mm², whose every place has the base
  layer under it or lies in the rim: its part without the base layer lies wholly within that band. Over the base layer its thread shows in place of the fabric. In the
  rim a sliver lies at the outline and reads as part of it.

A picture passes when no fabric shows inside its design, counting the base layer:

- Every gap is a sliver. Fabric shows in a larger gap, and in one with a place further inside than the rim
  that the base layer isn't under.
- With a base layer, the top stitches leave no more than `auto_base_bare_percent`, 0.5 %, of the design
  bare: the slivers and the places narrower than a thread together.

A design without a base layer has nothing under a gap. It passes with no gap at all and with no more than
0.15 % of its design bare, twice what a picture without gaps leaves. A design that turns `auto_base_layer`
off is told that fabric may show (`SC-I0911`). `Cover::faults` gives the verdict, by the settings of the
design.

Measured on 2026-11-10 at `8b8b23bd`, before the step, when a picture passed with no gap and 0.15 % bare:

| Picture, digitized | Design | Bare | Share bare | Gaps |
|---|---:|---:|---:|---:|
| Traced pear | 2,252 mm² | 1.87 mm² | 0.083 % | 0 |
| Traced dog on turf, 6 threads | 1,639 mm² | 8.47 mm² | 0.517 % | 12 |
| Traced dog on turf, 9 threads | 1,639 mm² | 12.67 mm² | 0.773 % | 17 |
| Traced running dog, 6 threads | 1,944 mm² | 5.35 mm² | 0.275 % | 7 |
| Traced running dog, 9 threads | 1,944 mm² | 6.26 mm² | 0.322 % | 8 |
| Stripes, 3 abutting | 1,800 mm² | 5.91 mm² | 0.328 % | 0 |

The stripes failed on their bare share alone. Of the red stripe's 160 rows only 93 had a needle point on
its outer side, and the others turned 0.8 or 1 mm short of it, which left notches narrower than a thread
along the 2 outer sides. A turn between 2 rows was a stitch shorter than the machine's shortest and was
dropped. Automatic fills now keep their turns as stitches
([tatami fill](algorithms/fills.md), `REQ-FILL-TAT-014`).

As built, measured on 2026-11-14:

| Picture, digitized | Bare | Share bare | Slivers | Of them reaching into the rim | Largest sliver |
|---|---:|---:|---:|---:|---:|
| Traced pear | 0 | 0 % | 0 | 0 | |
| Traced dog on turf, 6 threads | 0.33 mm² | 0.020 % | 0 | 0 | |
| Traced dog on turf, 9 threads | 1.59 mm² | 0.097 % | 1 | 0 | 0.17 mm² |
| Traced running dog, 6 threads | 0.51 mm² | 0.026 % | 1 | 0 | 0.26 mm² |
| Traced running dog, 9 threads | 0.02 mm² | 0.001 % | 0 | 0 | |

No fabric shows on any of them. The test pictures, the stripes among them, and the dogs' pieces don't leave a
gap. `tests/auto_cover.rs` holds their cases. The whole dogs are cases of `tests/auto_photos.rs`, which
runs in the release build. That file records each dog's row of this table, and its case fails when a
number changes. A dog whose slivers grow then shows before it comes to a limit.

These are the numbers since M13.21, which fills the dogs' ragged patches
([which stitch a shape gets](#which-stitch-a-shape-gets)). The limits were set at M13.16, when the dogs left
19 slivers and 0.07 to 0.35 % of their designs bare. Those slivers lay beside thin strands of fur. A strand
that sews as a running stitch is as wide as
its thread and can't reach under a neighbour, so the overlap can't close the fabric beside it. A thin
column's end sewn further under its neighbour closed 4 of them and laid 19 more stitches astray, so it
isn't built ([below](#neighbours-that-overlap)). The owner's decision of 2026-11-14 leaves a gap this small
to the base layer. 3 of the 19 reached into the rim, each by no more than 0.42 mm from the outline. Both limits are StitchCraft's own, set from the dogs: their slivers were 0.09 to
0.335 mm², and the dog on turf in 9 threads left the most bare. They are settings
([Settings](#settings)), and MC-8 confirms them on black fabric or changes them.

### One underlay under the whole design

Ink/Stitch has this as its Knockdown Fill tool. Its documentation says that the tool can make a global underlay
and that the offset is then usually negative ([fill tools](https://inkstitch.org/docs/fill-tools/) as read
on 2026-11-10). What it does, read
in `lib/extensions/knockdown_fill.py` at `d59c9ab` and told in our words
([ADR-0012](adr/0012-read-dont-copy.md)):

- **Outlines.** It takes the area each selected element sews. For a fill that is its shape, grown by its
  `expand`, and for a satin column the area between its rails as sewn, its pull compensation included. A
  running stitch counts as a band 0.3 mm wide along its path, and a ripple as a band of that width along each
  line of its stitches. A zigzag stroke counts as a band as wide as it sews, and a clone as what its elements make.
- **The outer shape.** It unites the outlines and offsets the union by the offset asked for, outwards when
  positive and inwards when negative. The join style, round or mitre or bevel, shapes the corners that the
  offset makes, with a mitre limit of 5 unless another is given, and never under 0.1. It then drops points
  that lie within 0.3 px, 0.08 mm, of the line between their neighbours.
- **Holes.** Each piece of that shape becomes one path. With "keep holes", on by default, the path has the
  piece's holes, and otherwise only its outer ring.
- **Place.** The paths go before the first selected element in drawing order, so they sew first.
- **Stitches.** Each path is a fill whose row spacing follows the stitch length asked for, 3 mm by default:
  `row_spacing_mm` is the length times √3/2, written to 4 decimals, with `max_stitch_length_mm` the length
  and `staggers` 2. Its underlay sews at `fill_underlay_angle` "60 -60" with the same length and spacing, and
  `underpath` and `underlay_underpath` are off. Rows at 0°, 60° and −60° that far apart and staggered over 2
  rows put the needle points on a lattice of triangles as long a side as the stitch.
- It can also frame the selection with a rectangle or a circle that the selection is cut out of, for
  embossing. StitchCraft doesn't take that.

Run as a black box at `d59c9ab` on small shapes drawn for it, it gives these numbers, which StitchCraft's
cases match where they share a setting:

| Shapes | Options | What it makes |
|---|---|---|
| 2 squares 20 mm a side that meet | offset 0 | one rectangle 40 by 20 mm |
| the same | offset −1 mm | one rectangle 38 by 18 mm, its 4 corners sharp |
| the same | offset 1 mm, round | 42 by 22 mm, each corner rounded through 1 or 2 more points |
| the same | offset 1 mm, mitre and bevel | 42 by 22 mm with 4 sharp corners, and with each corner cut 1 mm back |
| an L with arms 10 mm wide and its inner corner at (20, 20) | offset −1 mm | that corner at (19, 19) with a mitre, cut from (19, 20) to (20, 19) with a bevel, and rounded through (19.29, 19.29) |
| a square 30 mm a side with a hole 6 mm a side | offset −1 mm | a square 28 mm a side with a hole 8 mm a side, and no hole without "keep holes" |
| the same with a hole 1.5 mm a side | offset 1 mm | no hole, which the offset closed |
| 2 squares 0.3 mm apart | offset 0 and 0.2 mm | 2 paths, and one path |
| a satin column 4 mm wide, compensation 0.4 mm | offset 0 | a band 4.8 mm wide |
| a rectangle 40 by 20 mm, knocked down | stitch length 3, 2 and 1.5 mm | 624, 1,006 and 1,618 stitches |
| the running dog in 9 threads, 107 fills | offset 0 | one piece of 1,940 mm² with an outline of 294 mm and no hole |
| the same | offset −0.6 mm, stitch length 3, 2 and 1.5 mm | 1,767 mm² in 1,418, 2,372 and 3,553 stitches |

StitchCraft's base layer (`REQ-AUTO-028`) is that fill, made by automatic digitizing itself:

1. **When.** A design with automatic shapes gets one, unless `auto_base_layer` is off. Shapes with settings
   are sewn as they say and aren't part of it.
2. **The outer shape** is the union of what is painted by every automatic element that sews, once the
   background is left out, the layers are flattened and the specks are merged ([Neighbours](#neighbours)). An area paints its
   region and a line the area its stroke covers. The union is closed by half a thread, grown by 0.2 mm and
   shrunk by as much with round joins, so that a slit narrower than a thread between 2 shapes is part of
   it, as it is part of the design that the measure reads.
3. **Offset and holes.** The shape is offset by `auto_base_offset_mm`, −0.4 mm, with round joins. Ink/Stitch's
   join styles differ only at the corners an offset makes, and a setting can follow when one is asked for.
   Its holes are kept unless `auto_base_keep_holes` is off. A piece smaller than the smallest area is left
   out, and so is one with no room for a row of the base layer's stitches. A part of the design narrower than twice the inset has no base layer. It sews as a line or a
   column, and a column still sews the underlay of its width, which shapes its edges. A piece that no
   area lies on is left out too ([A piece under lines alone](#a-piece-under-lines-alone)).
4. **Stitches.** Each piece is a tatami fill with the parameters Ink/Stitch's tool writes, at the stitch
   length `auto_base_stitch_length_mm`, 3 mm. StitchCraft's tatami fill has each of them, so no stitch code
   is new, and the nightly differential can sew Ink/Stitch's own knockdown path beside it.
5. **Underlay all through.** Every stitch of the base layer has the underlay's role, its top rows too. The
   measures go by a stitch's role. They take a row that has the top's role for cover, and they don't find it
   astray where it shows.
6. **Thread.** It is the thread that paints the largest area of the picture, the one painted first of 2
   as large. On the pear, the dogs and the badges that thread is also the first one sewn, and the base
   layer doesn't add a thread change. The digitized halves of TS-13A, C and D start in another thread and change
   thread once more.
7. **Order.** It is the element `stitchcraft:base`, its pieces after the first named `#2` and so on. It sews
   before every automatic element, at the place of the first one, and the order of
   [Sewing order](#sewing-order) leaves it there.
8. **The fills on it** sew no underlay of their own: digitizing turns their `fill_underlay` off. On the
   running dog in 9 threads the fills' own underlays were 601 of its 11,996 stitches on 2026-11-10.
9. **Said.** `SC-I0909` says the base layer's area, pieces and thread, and how many pieces it left out because no area lies on them. A base layer whose shape needs more
   work than the budget allows is left out with `SC-W0910`, and every fill then keeps its underlay. A
   design that turns the base layer off is told that fabric may show (`SC-I0911`). That is information and
   no warning, since the design sews as its settings ask. M13.21's specification planned that code for
   the message that says which rule chose a shape's stitches, and it takes the next free one.

What it costs on the running dog in 9 threads, by Ink/Stitch's counts above at an offset of −0.6 mm, and
how much of a gap 3 directions of thread 0.4 mm wide would hide, as it sewed before M13.30 gave it one
layer ([Less thread where areas overlap](#less-thread-where-areas-overlap)):

| Stitch length | Row spacing | Stitches | Less the fills' own underlays | At 600 stitches a minute | Of a gap, hidden |
|---|---:|---:|---:|---:|---:|
| 3 mm | 2.60 mm | 1,418 | 817 more, 6.8 % | 2.4 minutes | 39 % |
| 2 mm | 1.73 mm | 2,372 | 1,771 more, 14.8 % | 4.0 minutes | 55 % |
| 1.5 mm | 1.30 mm | 3,553 | 2,952 more, 24.6 % | 5.9 minutes | 67 % |

The plan has no sewing speed, and 600 stitches a minute is an assumption. A base layer this open doesn't
cover a gap. It puts thread of one colour under it, which shows less than black fabric does. The overlap is
what covers the gaps, and a sliver is what it leaves to the base layer.

As built, at the default stitch length of 3 mm, against the same picture with the base layer off, whose
fills sew their own underlays:

| Picture, digitized | Base layer's stitches | Stitches with it | Without it | Difference | At 600 stitches a minute |
|---|---:|---:|---:|---:|---:|
| Traced pear | 1,156 | 5,096 | 5,295 | 199 fewer, 3.8 % | 0.3 minutes less |
| Traced dog on turf, 6 threads | 1,201 | 10,463 | 11,921 | 1,458 fewer, 12.2 % | 2.4 minutes less |
| Traced dog on turf, 9 threads | 1,188 | 11,185 | 12,850 | 1,665 fewer, 13.0 % | 2.8 minutes less |
| Traced running dog, 6 threads | 1,322 | 11,297 | 13,015 | 1,718 fewer, 13.2 % | 2.9 minutes less |
| Traced running dog, 9 threads | 1,313 | 13,071 | 15,183 | 2,112 fewer, 13.9 % | 3.5 minutes less |

Every picture sews fewer stitches on one base layer than with an underlay under each fill. Before M13.21
the dogs sewed 675 to 1,027 more with it: most of their patches were satin columns then, which sew an underlay
with or without the base layer.

#### A piece under lines alone

The base layer has 2 jobs: thread, not fabric, in a slit where 2 shapes meet, and the underlay of the
fills on it. A piece of it that no automatic area lies on is left out (`REQ-AUTO-220`), whether the area
sews as a fill or as the lines and columns of its parts. A piece that an area lies on, wholly or in part,
sews whole, under the lines and columns on it too. So only a piece under stroked lines alone goes:

- **An area's columns** leave slivers where they meet, and the base layer covers them. A first rule left
  out every piece with no fill on it. On letters that sew as columns it opened 2 gaps of 0.09 and
  0.20 mm² that the cover check finds. Such a piece stays.
- **A stroked line's column** sews the underlay of its width whether a base lies under it or not, and has
  no slit of its own. Where it meets an area, a slit narrower than a thread is closed before the offset,
  so the line's piece and the area's are one, and it stays. A line that ends 1 mm short of an area has a
  piece of its own, and the millimetre between them is fabric in the drawing too.
- **A running stitch** is never wider than the narrowest satin stroke. The inset doesn't leave a piece of
  its own under it. A run across an area lies on the area's piece, which stays.

`SC-I0909` gives the area and the count of the pieces that sew, and how many it left out. When no piece is
left, as with a dot too small for a row beside a stroked line, it says that no area lies on a part wide
enough for a base layer, and each fill keeps the underlay of its settings.

<!-- shot: bare-base-sun -->
![The sun in the simple style: a gold disc, filled, and 8 orange rays round it sewn as satin columns. The gold base layer lies only under the disc, 0.4 mm inside its edge, and its upright rows show through the fill. No gold row lies under the rays, which sew their own underlay over the fabric.](../images/generated/bare-base-sun.png)
<!-- /shot -->

Measured on 2026-12-08 with and without the rule, on the reference machine. The sun is
`docs/fixtures/sun-crossing.svg`: a disc 17.6 mm in radius, filled, with 8 rays round it 5.6 mm wide that sew
as satin columns. The corner is a line 4 mm wide that turns a right angle, beside a filled square 30 mm a side.

| Design | Pieces | Jump threads | Travel | Stitches | Thickest spot |
|---|---|---|---|---|---|
| The sun | 9, now 1 | 14, now 7 | 379 mm, now 151 | 3,185, now 2,842 | 3.42 fills, now 2.93 |
| The corner | 2, now 1 | 2, now 0 | 87 mm, now 30 | 1,876, now 1,773 | 3.10 fills, now 2.80 |

Placed 0.03, 0.05 and 0.08 mm away, the sun reads 3.31 to 3.51 fills before and 2.78 to 3.09 after: the fall
is larger than the reading's spread. The cover check doesn't find a gap or a fault in either, before or after.
The 13 other test pictures, the test sheets and their digitized halves, the pear, the lettered patch, the 4
traced dogs and every SVG file in `docs/fixtures` but the 2 suns sew the same. That includes the lettered
fixture whose letters sew as columns: no piece of their base layers lies under lines alone.

### Neighbours that overlap

Digitizing guides extend the colour sewn first under its neighbour by 1 to 1.5 mm on large areas and about
1 mm on small ones. mySewnet's manual says that compensation doesn't prevent gaps between neighbours, and
that overlap does. The owner brought both to this step on 2026-11-09. Before it an area reached 0.4 mm under the
shapes sewn after it, and a satin column sewed 0.4 mm past both rails, whatever lay beside it
([Neighbours](#neighbours)). `REQ-AUTO-029` changed 3 things:

1. **`auto_overlap_mm` is 1 mm.** An area reaches that far under each shape sewn after it, from where it
   touches it and no further than that shape, as today.
2. **A satin column sews under its neighbour too, by the rail.** Along a rail where a shape sewn after the column runs for
   more than half the rail's length, the column sews past that rail by the overlap. Ink/Stitch's
   `pull_compensation_mm` takes one value for each rail, and Ink/Stitch can sew such a column.
3. **What shows of a column ends where every shape's thread does,** 0.1 mm past its edge
   ([the sewn edge](#the-sewn-edge)). A rail with no shape sewn after it beside it gets that. A column then doesn't
   grow wider over a colour sewn before it or over fabric.

An area is cut away under a shape sewn after it that covers part of it, the overlap inside that shape's
edge. A shape narrower than twice the overlap then lies on the area whole.

A column's end under another column reaches 0.4 mm under that
column, not the overlap. Sewn 1 mm longer, the ends of thin columns laid 19 more stitches astray on the
dogs, and the end of a column 4.4 mm wide skewed its last stitches and left 3.2 mm² bare (the piece
`blaze` of `tests/auto_cover.rs`). By the owner's decision of 2026-11-14, the small gaps at such ends
are left to the base layer.

Measured before the step, the setting as it then was bounded what the overlap could do. Raised, it also
widened every satin column on both sides, which laid stitches astray, so these are not the step's numbers:

| Picture, digitized | 0.4 mm, today | 1 mm | 1.5 mm |
|---|---|---|---|
| Traced pear | no gap, 0.083 % bare | no gap, 0.074 % | no gap, 0.072 % |
| Traced dog on turf, 6 threads | 12 gaps, 0.517 % | no gap, 0.049 % | 2 gaps, 0.074 % |
| Traced dog on turf, 9 threads | 17 gaps, 0.773 % | 2 gaps, 0.136 % | no gap, 0.046 % |
| Traced running dog, 6 threads | 7 gaps, 0.275 % | 3 gaps, 0.215 % | no gap, 0.057 % |
| Traced running dog, 9 threads | 8 gaps, 0.322 % | one gap, 0.070 % | no gap, 0.041 % |

At 1 mm the pictures sewed 2.2 to 4.7 % more stitches, and at 1.5 mm 3.9 to 9.5 % more. At 1 mm one gap of
the running dog in 6 threads was new, 2.0 mm² at (40.9, 42.4): the skewed end of the blaze's column.

### Thin lines sewn before their neighbours

Each thread is sewn once where that can be, so the thread of a badge's black ground often sews first, and the badge's black
outlines with it. The areas on both sides of such a line come later. Each ends [0.1 mm past its edge](#the-sewn-edge),
which is on the line, and a line 0.4 mm wide showed 0.2 mm. Outlines of figures, the rings of a flag and the rigging in a park's
logo were all but gone. Since M13.155 an area ends a little before the thin strokes of a smaller shape sewn earlier
(`REQ-AUTO-283`, `auto::edge::laid_thin`):

- **A stroke is thin from 0.15 to under 0.8 mm.** A narrower one is most often a false line that a JPEG file leaves along an edge. A
  wider one shows well enough, and up to 0.8 mm the rule fades out over 0.25 mm. Without that, a line whose width goes to and fro across the
  bound had steps along its edge.
- **The area's needle lies a thread's width from the line's.** The line then shows as wide as if it were sewn on top. The needle of a hairline
  goes down past its edge, since a stitch has a least length. Its neighbours keep back from the edge, or the points of a star turn blunt.
- **It holds under a later shape too.** An edge under a shape sewn later otherwise stays as drawn. Beside a line that made a notch where the later shape
  began.
- **An area isn't cut in 2.** Between 2 lines a narrow place could close, and the area fell into parts with a jump between them. Such an area is
  moved again and covers the lines within 1 mm of the break, in up to 3 tries. Along the rest of its edge it still keeps back.
- **A photo sews as before,** because its needle lies on the edge ([the sewn edge](#the-sewn-edge)).

<!-- shot: auto-thin-lines -->
![A black band with a red bar on it, over a flag whose red and blue halves meet at a gold disc. A black line 0.5 mm wide parts the halves and runs round the disc. Its thread sews first, with the band, and the line shows all along between the 3 areas sewn after it.](../images/generated/auto-thin-lines.png)
<!-- /shot -->

Measured on 2026-12-30 against `main` at `f6fb5172`, on 183 files of logos and patches 100 mm large. The PNG files among them were also saved as
JPEG. 70 files sew otherwise, with 1,158,787 stitches for 1,158,021 and 1,989 jumps for 1,959. How much of a thin line's area shows its own thread, on the 36
drawings whose sewing could be laid over the picture closely enough:

| Line, mm | sewn before all its neighbours, before and now | sewn after them |
|---|---:|---:|
| 0.2 to 0.5 | 43 %, 49 % | 95 % |
| 0.5 to 0.8 | 54 %, 63 % | 77 % |
| 0.8 to 1.1 | 62 %, 63 % | 90 % |

The owner's dog, traced 4 times, has 100.5 mm² at 3 fills of thread or more for 117.25, since an area no longer lies on such a line. The
thickest spot of the 2 running dogs rises by 0.09 and 0.21 fills, to 3.54 and 3.70, below the warning's 4. In 3 places a line drawn narrower than a
thread shows as wide as its thread, up to 0.21 mm past its edge.

**What is left.** The slits of a large ground between the strokes on it, such as the red between golden feathers, still close. They are part of
a shape larger than the one that covers them, and the rule is for smaller ones. A dot inside a thin ring gets smaller, since it keeps back
from the ring all round. A few more jumps cross the badge where such dots are.

### Less thread where areas overlap

An overlap is thread under thread. M13.29 measured that the overlaps cause most of the thread where a
traced picture sews thick ([How thick a design sews](#how-thick-a-design-sews)), and the owner's first
concern on 2026-11-16 was that thickness. `REQ-AUTO-067` (M13.30) takes away the part of an overlap that
the pull doesn't ask for (`auto::neighbours::under`):

1. **The overlap follows the rows.** The thread pulls a row in at its ends and not sideways. So an area
   reaches its overlap, 1 mm, along its rows, and 0.4 mm across them, counted from where the thread on top ends. What it sews
   under a shape is every point of that shape within an ellipse with those half axes round a point where the
   2 touch. Across its rows the overlap is never wider than along them.
2. **Half as far under a narrow part.** Under a part of an area that is narrower than 3 overlaps, the
   overlap is half: 0.5 mm along the rows, and across them no more than that. A part is narrow where no disc 3
   overlaps across fits on the area. The areas on both sides of a part just under 3 mm wide then leave a
   third of it free, where 2 whole overlaps filled a part 2 mm wide between them. This is the owner's idea of
   2026-11-16, and digitizers work so by hand: one guide extends the lower colour 1.5 mm under bold areas,
   1 mm under fine details and 0.3 to 0.5 mm under delicate lettering
   ([Stitch Era's magic wand, a retailer's article](https://embroideryhoopstore.com/blogs/articles/stitch-era-magic-wand-digitizing-that-actually-stitches-clean-vector-vs-bitmap-underlay-and-the-1-5-mm-overlap-fix)).
3. **One overlap under a shape.** Where 2 areas would both sew under a shape sewn after them, only the
   area sewn first sews there. This is the owner's idea too: one overlap then lies under the shape at that
   place, where 2 lay at the corner of 3 shapes. The areas are taken from the first sewn to the last. A piece of an overlap that this cuts off from what shows of its area is left out.

Under a satin column, and under the part that a running stitch or a column sews along the middle of, an area
reaches its whole overlap whichever way its rows run, as before. A column's stitches don't cover its
ends and its bends as a fill's rows cover an area, and a running stitch covers a thread's width of its part.
Where what an area sews across a line's part meets a shape beyond the line, the area reaches on under
that shape from there. Of the 2 areas beside a line of fur, the one sewn first then sews the line's part
and 1 mm under the other, and the other gives the part up: their overlap is whole, whatever the line's
width.

When parting an area's overlaps needs more work than the budget allows, the area sews its whole overlap,
and `SC-I0904` says so. `SC-W0913` tells of a place at the warning's limit of thread, 4 fills by default.

**Where the thread lay.** Before the step, the running dog in 9 threads had 629 mm² at 3 fills or more.
Each stitch of its plan was put to what it sews, and the thread summed over each window of 1 mm, as the
measure sums it. The mean window of the thick area had 4.0 fills:

| Thread in the thick area | Fills, mean |
|---|---:|
| Overlaps of other areas | 1.47 |
| Satin columns | 0.84 |
| The area's own fill | 0.71 |
| Base layer | 0.43 |
| Outlines | 0.25 |
| Running lines | 0.18 |
| Lock stitches | 0.11 |
| Travel stitches | 0.03 |

Of the thick area, 61 % had the overlaps of 2 areas or more on it, and 20 % those of 3 or more. An outline lay
on an overlap in 59 %, and an overlap under a column or a line in 33 %. 2 columns joined in 6 %. Locks
made half a fill or more in 7 %, and travel stitches in 1 %. A third of the thick area lay between 3.0
and 3.5 fills, because a straight edge between 2 fills is at the limit by itself. The upper fill and the
overlap are a fill each, and the ends of their rows a quarter each. The base layer adds 0.3 to 0.45, and
the upper fill's outline a quarter.

**What was measured.** Each change was built as a switch and measured alone and with the others on the
standard pictures. These are the running dog's numbers in 9 threads. The bare share is what the top thread
leaves of the design ([covering the fabric](#covering-the-fabric)). The last column is that share once every
top stitch is pulled in by 0.4 mm where the thread turns, with the gaps that then open:

| Change | At 3 fills or more, mm² | At 6 or more | Bare, % | Stitches | Pulled in: bare, %, and gaps |
|---|---:|---:|---:|---:|---|
| As sewn before | 629 | 6.2 | 0.000 | 14,380 | 0.037, none |
| One overlap under a shape | 522 | 0 | 0.000 | 13,984 | 0.140, 1 |
| The overlap across the rows 0.4 mm | 528 | 2.0 | 0.000 | 13,574 | 0.056, none |
| Half the overlap under a narrow part of an area | 502 | 1.0 | 0.012 | 14,019 | 0.148, 1 |
| Half the overlap under columns and lines' parts | 589 | 4.8 | 0.007 | 14,241 | 0.098, 1 |
| At every other turn, the rows go on past the area | 538 | 2.2 | 0.013 | 14,246 | 0.115, 1 |
| A column reaches 0.4 mm past a rail | 611 | 5.2 | 0.000 | 14,380 | 0.043, none |
| No outline along an edge another area reaches under | 548 | 2.2 | 0.000 | 13,400 | 0.038, none |
| An overlap of 0.5 mm | 437 | 1.0 | 0.012 | 13,638 | 0.173, 1 |
| No overlap | 155 | 0 | 0.409 | 12,849 | 2.533, 47 |
| The rules as built, with the overlap across a line | 491 | 1.2 | 0.000 | 14,028 | 0.077, none |

The owner also asked on 2026-11-16 whether the overlap could sew every other row. A fill sews its rows out
and back, so a row can't stop short alone: it was built as rows that reach on past the area at every other
turn. With the other rules it measured the same thick area as the overlap by the rows, 393 mm² against 395, and left
twice the fabric bare. It was left out, and nothing in the fill changed.

Half the overlap under columns and under the parts of lines took 5 to 8 points more off. It left 6 slivers
on the dog on turf in 9 threads, where an area no longer reached across a line of fur, and on the running
dog in 6 threads it opened a gap of 0.6 mm² beside a column, which fails the check of the cover. A column
that reaches 0.4 mm past its rail takes 3 % off a dog and reverses `REQ-AUTO-029`. Leaving the outline out
along an edge that an area sewn before reaches under takes 13 to 17 points more off, the largest change
left. The owner chose the outlines ([An outline round a fill](#an-outline-round-a-fill)), so that is hers
to decide. The area sewn last keeping a shared place, in place of the first, opened 4 to 8 gaps once the
thread was pulled in: the first area's rows then end on its own edge with the shape. Without the overlap
across a line's part, the 2 areas beside a line of fur overlapped by 1 mm less the line's width, and the
running dog left 0.184 % bare once pulled in. With both areas keeping the line's part, the cover was as
before and the dogs had only 11 to 16 % less thick area.

**The base layer has one layer.** The overlaps were not all of it. The base layer sewed as Ink/Stitch's
knockdown fill does, in 3 layers 60° apart. Each layer sews along the piece's edge from the end of one row to the next, so 3 in 10 of the base layer's millimetres of thread lay along its own edge: 894 of 2,995 mm on
the running dog in 9 threads. There it measured 1.2 to 1.5 fills, and 2.3 at its worst, under the ends of
the fills' rows and under the outline. It measured 1 fill or more on 106 mm² of that dog's 1,841. Every
automatic fill had the rows of one angle then, `auto_fill_angle`. So the base layer now sews one layer, its rows
across the fills' rows: the underlay a fill is usually given, once under the whole design. The setting
`auto_base_rows` at `lattice` sews the 3 layers as before, for a fabric with pile.

Measured and left out: the base layer cut away under the overlaps, which leaves 43 to 58 % more thick area,
since each layer of each piece then sews along its new edges, beside each edge between 2 fills. The base layer cut
away under satin columns leaves 2 to 5 % more and a gap with nothing under it. With `underpath` on, the needle moves from row to row inside the base layer and not along its edge, which leaves 1 to 2 % more. 2 layers leave 10 to 17 % less than 3, and one
layer 22 to 29 % less, whichever way its rows run. The check of the cover gives each of these the same result: it knows where the base layer's shape lies, and not where its thread does.

**A part whose one satin column would crowd its stitches is filled** (`REQ-AUTO-068`). What was left at 6
fills or more was no overlap and no fill. A fill's own thread reaches 2.5 fills nowhere on the dogs. A
satin column of a small ragged part does: a column lays 1.25 fills where it runs straight, and each dog had
34 to 40 mm² where one column alone laid 2.5 or more, up to 6.6. A column sews as many needle points on one
rail as on the other, so where one rail is short its stitches meet: a part 3 mm across of the dog on turf
sewed 19 stitches from a rail 5 mm long to one of 0.8 mm. A part that would sew as one column is now
filled when the column would sew more than 2 mm of one rail to 1 mm of the other. A part of several columns
isn't measured, since a column that ends under another is cut on the slant and fans there by the way it is
drawn: measured on every part, the bound filled every T and the letters of TS-13B. A part with a hole stays
a column too, as the white round TS-13D's star does: its fill would sew in pieces round the star. Measured
by the whole rails' lengths, the bound filled almost nothing: the dogs' columns crowd at one bend.

**What it changed**, as `--auto` sews each picture, before the step and after it:

| Picture | Thickest, fills | At 3 fills or more, mm² | At 6 or more, mm² | Bare, % | Stitches | Jump threads |
|---|---|---|---|---|---|---|
| Lettered patch | 5.8 to 5.3 | 142 to 107 | 0 | 0.000 | 4,736 to 4,089 | 7 |
| TS-13A, digitized half | 5.7 to 5.6 | 124 to 78 | 0 | 0.003 | 13,809 to 11,524 | 18 |
| TS-13B, digitized half | 6.6 to 5.6 | 120 to 49 | 0 | 0.059 to 0.062 | 8,205 to 6,973 | 43 |
| TS-13C, digitized half | 6.2 to 5.1 | 339 to 145 | 0 | 0.000 | 7,233 to 6,111 | 13 |
| TS-13D, digitized half | 7.5 to 6.5 | 229 to 109 | 1.0 to 0 | 0.000 | 10,293 to 8,878 | 12 |
| TS-13E, digitized half | 5.3 to 4.9 | 99 to 33 | 0 | 0.000 | 3,108 to 2,767 | 5 |
| Traced pear | 6.4 to 6.5 | 40 to 24 | 0 | 0.000 | 5,517 to 4,689 | 2 |
| Traced dog on turf, 6 threads | 8.4 to 5.5 | 436 to 178 | 11.8 to 0 | 0.025 to 0.017 | 11,382 to 10,514 | 69 to 71 |
| Traced dog on turf, 9 threads | 8.5 to 5.5 | 480 to 206 | 11.0 to 0 | 0.081 to 0.038 | 12,238 to 11,489 | 79 to 80 |
| Traced running dog, 6 threads | 7.9 to 6.1 | 511 to 184 | 6.5 to 0 | 0.025 to 0.000 | 12,427 to 11,550 | 60 to 58 |
| Traced running dog, 9 threads | 8.0 to 7.0 | 629 to 280 | 6.2 to 0 | 0.000 | 14,380 to 13,259 | 83 to 74 |

The overlaps alone left the dogs 363, 378, 412 and 491 mm² at 3 fills or more. With the base layer in 3
layers and the rest as it is now, they have 268, 320, 292 and 400.

The step's aims were no place at 6 fills or more and half the area at 3 or more on each dog, with the
cover as it was. No picture has a piece of 1 mm² or more at 6 fills or more, the smallest that the measure
counts, though single spots of 4 pictures measure 6.1 to 7.0. The dogs have 55 to 64 % less area at 3
or more. The cover is as it was by its check. No gap lies where the base layer isn't under it, and the bare share is lower or as it was. The dog on turf in 9 threads has one sliver of 0.18 mm², and the running dog in 6 lost its one. What is worse:

- The dog on turf in 9 threads changes thread 13 times where it changed 12, and the step's aim was no more
  than before. It was traced, by sewing each of that dog's 19 crowded parts as a column again. The dog
  changes thread 12 times with the parts of 2 grey shapes at the top of the picture as columns, which sew
  3.9 and 2.7 mm of one rail to a millimetre of the other. It also does with 2 parts of a tan and a pale
  grey shape lower down as columns, 4.9 and 5.9 mm to a millimetre. One part alone doesn't do it. The
  cause is rule 2 of the [sewing order](#sewing-order): a line sews after the fill it borders, and a line
  beside a column sews when its thread does. Each part that became a
  fill makes the lines of other threads that touch it wait for its thread. The search for the fewest
  changes is exact, so with these fills every order within rules 1 and 2 has 13 or more. The twelfth change comes
  back only by sewing 2 crowded columns again, or by letting a line sew before a fill it borders, which
  M13.22 measured: more stitches astray and more slivers. Neither was done.
- The dogs' satin columns are fewer: 10, 13, 6 and 11 where they were 25, 31, 21 and 28. The parts that
  sewed as short bent columns sew as flat fills, which changes the look of the fur close up.
- 16 stitches of the dogs show on another colour for 1 mm or more, where 14 did. Each of the new ones was
  traced: a row of the area sewn first lies on the part of a running line 0.5 to 0.8 mm wide, beside the
  line's thread, where the area beyond lay before. No cheap change takes them away. The line's thread is
  0.4 mm wide and its part wider, so a row of one of the 2 areas lies on the part beside the thread, or
  the fabric shows there. With both areas sewing the part, as before the step, the dogs kept all but 11
  to 16 % of their thick area, and with neither sewing across it the running dog left 0.184 % bare once
  pulled in.
- The dog on turf leaves 2 and 1 more jump threads. One is a jump inside an outline in 2 pieces. The others
  are moves that were under the 3 mm an element's end may lie from the next start, and are 3.0 to 4.0 mm
  now that an end moved by up to 1 mm.
- Once the thread is pulled in by 0.4 mm at every turn, 3 of the dogs leave 0.1 to 0.7 mm² more of their
  area with no thread at all on it, of 1,640 to 1,940 mm², and one 0.15 mm² less.
- A fill's base is thinner. Whether a fill lies flat on the fabric over one layer is for MC-8 to sew: nothing
  here measures it.

A straight edge between 2 fills that crosses their rows still measures about 2.9 fills by itself: the
upper fill 1.0, the ends of its rows 0.25, the overlap 1.0, the ends of its rows 0.25, the base layer 0.1
and the outline 0.25. The 178 to 280 mm² that the dogs keep at 3 fills or more are such edges with a column or a third shape beside them. 2 parts could still go. One is the outline along an edge between 2 areas, which the owner chose. The other is the overlap itself, which costs cover. The demo's badge was
not measured again.

#### Less overlap under a part's column

An area reaches its whole overlap, 1 mm, under a satin column that digitizing makes of a part of another shape
and sews after it. A column narrower than 2 mm then lies whole on the area, and with its own underlay and
top stitches the spot sews 3 fills ([rungs placed and less overlap](#rungs-placed-and-less-overlap)).
`auto_column_overlap_mm` (M13.55, `REQ-AUTO-157`, `REQ-AUTO-158`) sets how much the area keeps there
instead, from 0 to 2 mm (`auto::neighbours::under`):

- Where such a column covers the area, the area is cut away up to the setting inside the edge of what covers
  it. Where an area sewn after it meets the column, that edge is the area's, and the area is cut away its whole
  overlap inside it.
- Where the area meets such a column, of its own shape or of another, it reaches the setting under it,
  whichever way its rows run.
- A wide column whose stitches split ([wide columns](#wide-columns)) is such a column too, and the area
  under it keeps the setting there as well.
- Empty, the default, the setting is the area's overlap, and a value above the overlap reads as the
  overlap. The area is then taken as before the setting, step for step, and every design sews as it did. The exceptions
  are [a frame that touches another](#the-ground-under-frames-that-touch), since M13.125, and [a drawn line](#lines-sew-clean), since M13.127.

The setting leaves every other overlap as it was, but for that under a drawn line's column. Under an area, under a part's running line, and under a satin column that is
a person's own or lettering's, the area reaches as far as before. The base layer, the cap, and a
column's reach past its rails stay as they were. A part's column that sews before an area beside it reaches
past its rail under the area instead, and the setting doesn't apply there. The sewing order chooses that
freely where the 2 don't overlap once the layers are flattened. On a test piece of navy and orange fills
edged by columns of the other colour, it sewed half the columns before their fills, for one thread change
fewer.

The thread pulls a column's stitches in by its pull compensation, 0.4 mm by default, which they sew past both
rails. So an area that lies less than that under the column may show fabric beside it once sewn, and 0.4 mm
is the least that the pull argues for. The setting goes down to 0 so that a sew-out can show the edge. An
expanded design (`REQ-AUTO-142`) keeps its areas as the setting cut them and drops the setting.

Measured on every picture of the set at the default and at 0.6, 0.4 and 0.2 mm, in that order in each cell. The area
at 3 fills or more and the thickest spot are as `fabric::thickness` measures them. The bare fabric is
`fabric::cover`'s, with no stitch pulled in:

| Picture | Area at 3 fills, mm² | Thickest spot, fills | Bare fabric, mm² | Stitches astray |
|---|---|---|---|---|
| Dog on turf, 6 threads | 54.3, 49.5, 50.5, 41.8 | 3.87, 3.99, 3.93, 3.95 | 0.67, 0.61, 0.61, 0.54 | 4 at each |
| Dog on turf, 9 threads | 63.8, 64.3, 60.8, 50.5 | 3.97 at each | 0.64, 0.66, 0.81, 0.72 | 3 at each |
| Running dog, 6 threads | 53.5, 52.8, 53.0, 56.3 | 3.92, 3.94, 3.96, 3.95 | 0.22, 0.22, 0.21, 0.26 | 1, 1, 1, 2 |
| Running dog, 9 threads | 94.0, 91.0, 90.8, 85.3 | 3.98, 3.98, 3.99, 3.98 | 0.38, 0.43, 0.54, 0.56 | 4, 3, 3, 3 |
| Traced pear | 10.5, 7.5, 5.5, 4.8 | 3.99, 3.78, 3.87, 3.85 | 0.01, 0.06, 0.08, 0.08 | 0 at each |
| Traced lettered patch | 420.0, 349.5, 278.5, 176.8 | 4.25, 4.00, 4.00, 3.99 | 0.09, 0.24, 0.04, 0.06 | 0 at each |
| Traced magnolia, photo | 217.5, 216.5, 210.5, 189.3 | 4.22 at each | 0.68, 0.86, 0.91, 0.94 | 2,880 at each |
| Traced coleus, photo | 306.3, 306.8, 306.8, 303.8 | 4.16 at each | 3.94, 3.93, 3.94, 3.98 | 82 at each |
| Greylag goose, photo | 156.8, 158.0, 155.5, 154.5 | 4.37 at each | 1.03, 1.09, 1.11, 1.07 | 2,373, 2,374, 2,374, 2,374 |
| Traced castle, photo | 91.8, 91.8, 90.8, 90.8 | 3.82 at each | 0.82 at each | 1,939 at each |

The badge, the round patch and the marked patch sew alike at every value, since no part's column edges
their areas. The likeness doesn't change on any picture, the stitches change by less than 1 %, and the jump
threads by one at the most. The default's numbers are those M13.53 measured on main.

The numbers show 4 things.


- **Less thread where columns edge fills.** At 0.4 mm the area at 3 fills falls on 9 of the 10 traced
  pictures, most on the patch, whose letters are columns over a field, and rises 0.5 mm² on the coleus. On
  the running dog in 6 threads, the goose and the castle it changes by 1.3 mm² or less, within this
  measure's noise, which M13.53 put at 8.5 mm². At 0.2 mm it falls further on all but the running dog in 6
  threads, which rises 2.8 mm² and gains a stitch astray.
- **The thickest spot** falls 0.25 fills on the patch and 0.1 to 0.2 on the pear. It rises 0.06 to 0.12 on
  the dog on turf in 6 threads, under the cap's limit at every value.
- **The bare fabric can't say how little is enough.** The measure lays every stitch where the plan puts
  it, and no thread pulls in. It doesn't find a gap at any value, as it found none with no overlap at all in
  M13.53. Its small rises, up to 0.18 mm² on the running dog in 9 threads, are slivers between an area and
  a column as planned, which the pull can only widen. A sew-out has to show where fabric opens.
- **The cost to plan** is one more pass of geometry for each area beside a part's column. The dogs took 6
  to 23 % longer. The photos' times varied by up to half between runs in no order, which is the noise of
  a machine shared with other builds.

The sew-out ([machine testing](../plan/machine-testing.md)) sews a test piece of fills edged by columns
2, 4 and 6 mm wide at each value, and the running dog in 9 threads at the default and at 0.4 mm.

### The overlaps' work

VectorCraft stops an export that runs past its budget
([an export that finishes](vectorcraft-integration.md#an-export-that-finishes)). A traced dog needs
several times that budget, so it sews only from the command line, and on a traced dog the overlaps of this
page took 71 to 75 % of the work. M13.66 measured that work by stage and by function, and made it cheaper
without changing a stitch: the bar is the same machine file, byte for byte.

**The work measured.** Measured on 2026-11-23 with callgrind, as the perf job counts
(`xtask/src/pictures.rs`), on a build of main f1689168:

- Nearly all of it is geometry. Each union, intersection, difference and growth of a region is one
  arrangement of its rings, snap rounded on a grid (`normalize::region::snap`). The rounding alone takes
  half of a dog's whole run, and growing regions takes 31 %.
- Allocating and copying memory take about 10 % of a dog's run, inside that geometry.
- `near_later` compares the bounds of 2 shapes first, so a pair far apart costs no geometry. Work repeated on
  the same input is 1.9 % of the region operations' time on a dog, so a cache would win little.
- Every union of an area's neighbours took each neighbour whole. A dog's large areas lie beside most of
  its small ones, so each small area paid for the points of every large one beside it. On one dog thinned
  to 25, 49, 73 and 97 of its shapes, the overlaps took 0.41, 1.84, 5.57 and 15.0 billion instructions,
  close to the cube of the number of shapes.

**The window.** Only what lies near an area can change what it reaches under or where it is cut away
(`REQ-AUTO-205`). So each region an area combines its neighbours in takes them only within a window
(`ops::windowed`):

| What is combined | Its window |
|---|---|
| The shapes beside the area | the area's bounds, grown by 3 overlaps, 4 times `TOUCHING` and 0.5 mm |
| The shapes beyond a line's part the area crosses | the bounds of what it crosses, grown by 4 times `TOUCHING` and 0.5 mm |
| The places the area reaches from, for each kind of shape | that kind's bounds, grown by the overlap the area keeps under it and 0.5 mm |
| The overlaps that areas sewn before it already sew | the bounds of its own overlap, grown by 0.5 mm |

Parts wholly inside the window are taken as they are. Those beyond it, or only touching it, are left out.
One across the edge is clipped to the window, ring by ring, with the window's sides as the clipping lines.
The area is cut away up to an overlap inside the shapes beside it and reaches up to 2 overlaps past its
edge. Each step keeps only what lies at least 0.5 mm inside its window, and there the clipped regions are
the same sets as whole ones. Each point the window looks at costs a unit of work, so a far part of a
neighbour costs a look and no geometry.

There is no setting, because the window sews every design as it sewed before.

**The regions, bit for bit.** An edge the window cuts ends at a new point, which the grid
rounds, so inside the window the edge may turn by less than a grid cell, 2^-35 mm. A crossing on it may
then round to the next cell. Of the 885 regions the overlaps leave in 84 designs (the golden files'
sheets and plans, the 18 review drawings, the repository's SVG fixtures with `--auto` and its VectorCraft
documents), 882 were the same bit for bit. The 3 of the shield had 5 points one cell apart, with as
many points, and its machine file was the same. Ways that keep every region exact were measured too:

| Way, measured on 2026-11-23 | Regions the same | Dog on turf, 6 threads | Running dog, 9 threads | Pear | TS-13A |
|---|---:|---:|---:|---:|---:|
| Clipped to the window, as built | 882 of 885 | -35.1 % | -30.3 % | -8.5 % | -1.2 % |
| Whole parts whose bounds meet the window | 885 | -14.5 % | -8.7 % | -5.9 % | -0.1 % |
| Whole parts, with every part within 10 mm of one kept | 885 | 0.0 % | -0.3 % | 0.0 % | 0.0 % |

Only the last is exact whatever the drawing. Snap rounding bends an edge through each hot point it passes,
anywhere along its length, so a point left out or added a cell from a kept edge can change it. The last way
leaves out only groups whose bounds lie apart, as an intersection already does (`ops::kept`), and so saves
nothing. The second keeps whole parts, and a dropped part a cell from a kept one could still move it. The
clip keeps the most work off and moves a point by a cell at most. A machine file's points lie on a grid of
0.1 mm. A cell can change one only if a value that the planner rounds or compares lies within a cell of
its edge. That can't be ruled out for every drawing, but a drawing nudged
by as little would sew differently too. The golden files of the sheets, the plans and the traced pictures
(`REQ-AUTO-206`) are what check it, and none moved.

| Picture | Main, millions | With the window |
|---|---:|---:|
| TS-13A | 2,228 | -1.2 % |
| TS-13B | 1,798 | -3.8 % |
| TS-13D | 1,688 | -2.1 % |
| TS-13E | 1,151 | -0.3 % |
| TS-13F | 665 | 0 |
| Traced pear | 2,202 | -8.5 % |
| Dog on turf, 6 threads | 20,246 | -35.1 % |
| Dog on turf, 9 threads | 17,299 | -27.5 % |
| Running dog, 6 threads | 17,558 | -32.6 % |
| Running dog, 9 threads | 21,452 | -30.3 % |

The counts are of a local build, which counts within 4 % of CI's, and the perf job's records follow CI's.
TS-13C crashes valgrind on that machine, and CI counts it. The dogs' overlaps fell by 39 to 47 %, and the
thinned dog's to 0.30, 1.38, 3.57 and 7.89 billion. Every run took as much memory as before, or less.

**Other ways.** The rounding redoes its bookkeeping for every edge in each round. Counted on a dog, most
of its rounding does 3 rounds, and doing only the edges that changed would save about one of them, some 4 %
of a dog and nearly nothing on TS-13A. The split into parts by the rules takes 7 % of a dog and 22 % of the
pear. Both wait for a step of their own.

**The dogs and VectorCraft's budget.** The count inside VectorCraft can't be read on the machine the step
was measured on, which has no WebAssembly target. On the sheets CI's compatibility job counts 4.16 to 4.57
times the native count. By that ratio the dogs take 447 to 621 % of their budget with the window, against
650 to 885 % before. The rest of a dog's run, with no overlaps at all, would still take 188 to 250 %. So
cheaper work alone doesn't make a dog export inside VectorCraft. With the heavy budget that StitchCraft's
RFC proposes ([P10](rfc-vectorcraft-abi-v2.md#p10-an-export-budget-that-fits-a-traced-photo), not yet
raised upstream), the dogs would take 49 to 68 % of it, against 72 to 98 % before. The pear takes 82 to
90 % of its budget, against 89 to 98 %.

**Room on the sheets.** TS-13A spends 54 % of its work on its fills' stitches and 10 % on the overlaps. The
window takes 1.2 % off it. CI's compatibility job counted its export at 84.1 % of its budget with the
window, against 84.8 % on main, and TS-13B to TS-13D at 72.8, 75.6 and 64.2 %, against 75.3, 77.6 and
65.8 %. The gate stays at 85 %, and a step that adds work to TS-13A's fills needs to take it off the fills.
CI's perf job counted the dogs at 11.8 to 14.8 billion instructions and the pear at 2.0 billion, and
their records follow.

### On black fabric

A preview is drawn on unbleached cotton or on white. `Settings::on` of the renderer names another fabric
colour, a docs shot names it with its `fabric` key, and the user page of automatic digitizing shows the
pear and the dog on black fabric beside cream (`REQ-RND-003`). The realistic style's shading is checked on
black, where a shadow drawn darker than the fabric can't show.

Cover isn't all that black fabric asks. A third photo of the owner's dog, in glasses, traced in 12 threads
on 2026-11-10 and no fixture yet, loses its black tail and chest and the top of its head on black fabric:
black thread on black fabric, with nothing to outline it. The measures here don't read that, and it isn't in a step
yet. The same trace fails the older measure, with a bare patch of 1.74 mm² in the glasses.

### Settings of the cover

The base layer's 4 settings, the 2 limits of the measure, the overlap and the extra width are rows
of the [Settings](#settings) table.

The base layer lies 0.4 mm inside the design's outline. The step first built it 0.6 mm inside, the pull
compensation and half a thread. 5 of the dogs' 19 slivers then reached into that band, where nothing lay
under them. The owner's decision of 2026-11-14 is 0.4 mm, on 3 grounds. Ink/Stitch's contour underlay of a
satin column lies 0.4 mm inside each rail by default (`contour_underlay_inset_mm`). A digitizing guide's
worked example puts its edge run 0.4 mm inside the edge
([Embroidery Legacy](https://embroiderylegacy.com/?p=29571), as the owner's research of that day read
it). And it is our pull compensation: the base layer lies as far inside the outline as a column sews
past it. Ink/Stitch's Knockdown Fill does nothing of its own at its edge, and its documentation doesn't give an
offset for a global underlay. The value is StitchCraft's own.

Measured at both offsets, the base layer's thread lies nowhere outside the design. The table gives how
much of it no top thread covers within 0.4 mm of the outline, on a shape of another colour than its own:

| Picture, digitized | At −0.6 mm | At −0.4 mm | Of that in the outermost 0.2 mm | Nearest the outline at −0.4 mm |
|---|---:|---:|---:|---:|
| Traced pear | 0 | 0.02 mm² | 0 | 0.21 mm |
| Traced dog on turf, 6 threads | 0.06 mm² | 0.55 mm² | 0.13 mm² | 0.05 mm |
| Traced dog on turf, 9 threads | 0.07 mm² | 0.70 mm² | 0.18 mm² | 0.05 mm |
| Traced running dog, 6 threads | 0.02 mm² | 0.15 mm² | 0.06 mm² | 0.10 mm |
| Traced running dog, 9 threads | 0.02 mm² | 0.23 mm² | 0.04 mm² | 0.18 mm |

These are places that the top thread leaves bare at either offset: the bare shares are the same. At
−0.6 mm fabric shows in them, and at −0.4 mm the base layer's thread. The dogs' stitches astray, moves
and jump threads are the same at both, and 3 of the 5 slivers still reach into the band. The measure
paints each stitch where the plan puts it, so it can't tell how far real thread pulls a shape's edge in,
and whether the base layer then shows beside it. MC-8 sews the dog on black fabric with the base layer
on and off to see that, and to confirm the defaults
([machine testing](../plan/machine-testing.md)). A dark base layer under a white fill may show through
it, which only a sew-out tells.

## How thick a design sews

The owner asked on 2026-11-15 whether so many overlaps would be too thick for the needle after several
colours. Her machine is a Brother PE800 with one needle. A design digitized automatically puts thread on
thread on purpose. Each area reaches 1 mm under the shapes sewn after it, and the base layer lies under
all of them. An outline, when the design sews one, lies on a fill's edge. The measure of the bare fabric counts covered pixels and
can't tell 1 layer from 6. So a finished plan is measured for its thickness too
(`stitchcraft_plan::thickness`, `REQ-AUTO-060` to `REQ-AUTO-062`).

### The 2 measures

A plan is measured where the machine sews it, each needle point on the machine's grid of 0.1 mm. The
engine's own positions have digits that no file shows. Measured on those, the warning of VectorCraft's
export differed from the one `stitch export` gives for the same file (the compatibility gate on
2026-11-16). The grid is laid from the plan's first needle point (M13.35). The same stitches measure
the same wherever they lie. On the machine's own grid, a test sheet drawn on a page measured otherwise
than its machine file, and the last pass ([The last pass](#the-last-pass)) changed the two otherwise. A coordinate is rounded to a millionth of a millimetre first. Shapes drawn on
round numbers put needle points half way between 2 points of the grid, and without that such a point
goes to one or the other by the last digits of its position.

Both are sums over a window of 1 mm², on square cells 0.5 mm wide. Each cell is 10 pixels of the grid
that the bare fabric is measured on, so the 2 pictures can be laid on each other. The measures have a
value at each spot, a corner of the cells, whose window is the 4 cells that meet there. Spots so lie
half a window apart. The cells are
this coarse because planning measures every design. On cells of 0.2 mm the measure took 80 % as long as
planning a test sheet, and VectorCraft stopped the export of TS-13A for the instructions it ran. On these
cells it takes 2 to 3 %.

**Thread, in fills.** Every stitch is a ribbon of thread 0.4 mm wide, whatever its role, since the needle
goes through underlay and travel stitches as it goes through top stitches. A window's thread is the
length of the ribbons in it, times 0.25 mm, over its area. A fill with rows 0.25 mm apart, which is
StitchCraft's fill by default, so measures 1, and the number reads as "this many fills deep". A satin
column measures 1.25, because it lays 2 stitches every 0.4 mm. The base layer measures 0.3.

The sources count objects on each other, and a fill is the object here. Counted in layers of thread, one
of our fills is 1.6 layers, because its rows lie closer than a thread is wide. The fill that the sources
call standard has rows 0.38 to 0.4 mm apart, so ours is the denser one. To read a number of this page in
layers of thread, multiply it by 1.6.

**Needle points per mm².** Each stitch's needle point counts once. A lock's are left out, since every
design ties its locks on purpose. This measure finds what the first one misses: short stitches and turns
bunched in a small patch, which cut the fabric and break thread on their own.

A square 15 mm a side that the engine fills 1, 2, 3 and 6 times measures as many fills 2 mm inside its
edge: 1.03 times the layers on average, since the needle also travels under its rows, and 0.89 to 0.97
times at the least.

### The limits

| Measure | Warning | Failing | Where the number is from |
|---|---:|---:|---|
| Thread, in fills | 4 | 6 | Brother's troubleshooting table names "three or more overlapping stitches" as a fault of the design, and the warning started at 3. From M13.46 it starts at 4 ([The cap and the warning](#the-cap-and-the-warning)). Embrilliance's density map turns red at 6 layers |
| Needle points per mm² | 15 | 30 | Our own. The rows of one fill end 5 to a square millimetre along its edge, so these are the edges of 3 and of 6 fills on each other |

A place counts when 1 mm² of it in one piece is at the limit or over it: 4 spots beside each other, each
standing for the quarter of a square millimetre round it. 3 rows that cross in a point are no fault.

No source publishes a measured limit for a home machine, and the sources disagree. One vendor wants all
layers together to be about 1 fill, a retailer finds 2 full designs on each other too much for a PE800,
Brother says 3 and Embrilliance 6. So the 4 values are starting values for a 75/11 needle and
40-weight polyester thread. They are settings of the shape, `auto_thick_warn_fills` and the 3 beside
it. A machine profile's values change only with a sew-out report, and these have none yet.
[MC-8](../plan/machine-testing.md) sews a ladder of squares to confirm them or change them.

### The warning

Planning measures a design that has an automatic shape, against the limits of its lowest one. When a
place is at a warning's limit or over it, planning says `SC-W0913` once, and the design is written all
the same. No design is refused for its thickness until a sew-out shows where one fails. The message gives the most of
each measure and where, the 3 shapes with the most thread at the thickest spot, and the areas at the 4
limits. A design drawn by hand is not measured: its author chose every layer.

`stitch preview --style thickness` draws the heat map of a machine file (`REQ-RND-004`). Thread under 2
fills is grey, and thread of 2 fills or more yellow. From 4 fills it is orange, and from 6 red.

The user page shows [the running dog's](../user/stitches/automatic.md#how-thick-it-sews).

A plan is measured once, and the measure keeps the stitches it went through. What lies at the
thickest spot is found from those: only a stitch whose box reaches within 1 mm of the spot is followed
again. A limit above the largest value has nothing over it, and the spots are not searched for it.
Counted in processor instructions on the sheets TS-13A and TS-13B, the measure takes
1.9 % of planning. Before these 3 savings it took 2.7 %.

### What designs measured before M13.30

Measured on 2026-11-16 as `--auto` sewed each picture before M13.30, with the base layer and the outline
on. What M13.30 changed is measured in [Less thread where areas overlap](#less-thread-where-areas-overlap).
The last 2 pairs of columns give the thickest spot and the area at 3 fills or more with one of them off.

| Picture | Design, mm² | Thickest, fills | At 3 fills or more, mm² | At 6 or more, mm² | Most needle points | Base layer off | Outline off |
|---|---:|---:|---:|---:|---:|---:|---:|
| Lettered patch | 1,813 | 5.8 | 142 | 0 | 14 | 6.0, 156 | 5.8, 142 |
| Alpine Night, the demo's badge | 1,963 | 6.2 | 161 | 0 | 20 | 7.5, 194 | 5.2, 142 |
| TS-13A, digitized half | 5,756 | 5.7 | 124 | 0 | 22 | 5.8, 163 | 5.5, 115 |
| TS-13B, digitized half | 2,610 | 6.6 | 120 | 0 | 21 | 7.4, 96 | 5.5, 110 |
| TS-13C, digitized half | 2,201 | 6.2 | 339 | 0 | 19 | 7.0, 355 | 6.7, 343 |
| TS-13D, digitized half | 3,524 | 7.5 | 229 | 1.0 | 13 | 8.3, 347 | 7.5, 223 |
| TS-13E, digitized half | 845 | 5.3 | 99 | 0 | 11 | 5.2, 118 | 5.3, 97 |
| Traced pear | 2,252 | 6.4 | 40 | 0 | 17 | 6.4, 82 | 6.0, 28 |
| Traced dog on turf, 6 threads | 1,639 | 8.4 | 436 | 11.8 | 34 | 10.7, 560 | 8.2, 369 |
| Traced dog on turf, 9 threads | 1,639 | 8.5 | 480 | 11.0 | 31 | 9.1, 633 | 8.6, 403 |
| Traced running dog, 6 threads | 1,944 | 7.9 | 511 | 6.5 | 29 | 8.8, 682 | 7.9, 401 |
| Traced running dog, 9 threads | 1,944 | 8.0 | 629 | 6.2 | 28 | 9.2, 808 | 8.0, 516 |

The badge is measured on its PES file, and its area is that of a disc 50 mm across. The lettered patch
sews no outline, because its letters are satin columns.

On TS-13B the letters of one word measure differently, and that is what sews. In the word 15 mm tall
the base layer has a piece under the M, the A, the T and the H, whose strokes sew as 2 to 4 columns
each. It has none under the C, which sews as one column with an underlay of its own. A piece of the
base layer is the letter moved in by 0.4 mm, and it is kept only where a disc as wide as the base layer's
rows are apart, 2.6 mm, fits on it. The strokes are 2.7 mm wide. A disc fits only where 2 strokes
join, and the C is one stroke with no join. The smaller words
have no base layer, and a letter is thick there where its columns meet: the M has 4 columns and 3
joins. In the word 4 mm tall the M and the A still sew as columns, and the other letters as lines of
running stitch.

Every standard picture is over the warning's limit somewhere, and a quarter to a third of each traced
dog is. Each part of the stack has its own share:

- **The 1 mm that areas reach under their neighbours causes most of it.** Without any overlap the running
  dog in 9 threads has 155 mm² at 3 fills or more where it has 629 mm², and the other dogs 141 to
  144 mm². Among small patches the overlaps of several neighbours lie on each other.
- **The base layer makes a design thinner.** It replaces an underlay under each fill, which is more
  thread: with the base layer off the dogs have 28 to 34 % more area at 3 fills or more.
- **The outline adds 18 to 28 %** on the dogs. It lies on the edge, where 2 fills already do.

At a dog's thickest spot 5 layers or more lie on each other, each with 0.3 to 3.2 fills: small patches
whose overlaps cover each other whole. The dogs also have 46 to 104 mm² with 15 needle points or more to
a square millimetre, in patches 1 to 2 mm across whose rows are short and whose turns lie beside each
other.

The [runs in place of jumps](#runs-in-place-of-jumps) lie under later fills and add little: 1 to
12 mm² at 3 fills or more on a dog, 2 % at the most. Each dog's thickest spot stays within 0.1 of a fill.

### What would take thread away

This step measures and changes nothing that sews. Each row was measured on the running dog in 9 threads
by changing one setting, and the bare share is what the top thread leaves of the design
([covering the fabric](#covering-the-fabric)), 0.000 % then, on 2026-11-16:

| Change | At 3 fills or more, mm² | Bare, % of the design | Stitches |
|---|---:|---:|---:|
| As sewn then | 629 | 0.000 | 14,380 |
| No outline (`auto_fill_outline` off) | 516 | 0.000 | 13,076 |
| No overlap (`auto_overlap_mm` 0) | 155 | 0.409 | 12,849 |
| Overlap of 0.5 mm | 437 | 0.012 | 13,638 |
| Smallest area 4 mm² (`auto_min_area_mm2`) | 567 | 0.000 | 13,671 |
| Smallest area 10 mm² | 323 | 0.138 | 11,321 |

Halving the overlap takes away 30 % and still covers. Merging patches under 10 mm² takes away 49 %, and
changes the picture. 2 more ways needed code. One cuts an area's overlap away where 2 fills already lie
under it, as other embroidery software removes hidden stitching. The other sews the overlap with rows
twice as far apart. Fills with rows 0.4 mm apart would lower every number of this page by 37 %. M13.30
built and measured both, with the bare-fabric measure checking each change
([Less thread where areas overlap](#less-thread-where-areas-overlap)).

### The thickest spot

M13.30 left thickest spots of 5.5 to 7 fills, and the owner read them as what will sew: "5.5 to 7 just
won't work". She is right to. The area at 3 fills or more says how much of a design is thick, and the
thickest spot says whether any of it is too thick to sew. A report gives both. M13.35 aims at no spot of
1 mm above 4 fills on any test design (`REQ-AUTO-073`), and its cases list each design still above that
with its thickest spot, a list that only shrinks.

Each design's 10 thickest spots were split by element and by kind of thread on 2026-11-16. On the sheets
and the pear one shape lays 2 to 4 fills by itself at the thickest spot, in 2 out of 3 such spots or more:

- **A satin column fans.** Its stitches keep their spacing on the outside of a corner or a bend, and on the
  inside they meet. TS-13A's blue strip sews 25 stitches from 5 mm of one rail to 1 mm of the other, 3.6 to
  4.6 fills by itself. Where 2 columns of one letter join, both sew whole, 2.3 and 1.9 fills in the M.
- **Lock stitches pile up.** A half stitch lock is 4 stitches of up to 1 mm, about 1 fill where it lies.
  The pear's stem ties in and off at one end, 1.9 fills of locks, and at TS-13B's thickest spot a fill, its
  outline and a line lock, 2.75 fills.
- **A narrow column walks its middle twice.** The centre walk goes there and back, 0.5 fill under the
  column's 1.25.

On the traced dogs every kind adds a little at the peaks. At their spots of 4 fills or more a column gives 1.0 to 1.6
fills, the overlap 0.85, a fill's rows 0.45, its turns and travel 0.6 to 0.8, the outline 0.3 to 0.4 and
the locks 0.2 to 0.45. In a third of those spots 5 elements or more meet, each with 0.3 fill or more.

2 rules for single shapes come first. An automatic column moved its crowded needle points in
(`REQ-AUTO-071`, until [Smooth satin edges](#smooth-satin-edges) made it the `crowded` setting): a point closer than 0.35 mm to the last one left on its rail moves in by 25 % of its
stitch, the next by 50 %, as digitizing programs shorten stitches in a sharp turn. A rail's points lie
0.4 mm apart on a straight column, so no straight column loses any of its width. A larger distance takes
more thread away only because it thins every column's edges. And everything digitizing makes locks in
steps as long as the reference machine's shortest stitch, 0.3 mm (`REQ-AUTO-072`), as advised for small
lettering. Steps of 0.4 mm did nearly as well on the sheets, but where 3 areas meet at a corner the first
stitch is short, the half stitch there is short too, and 0.4 mm steps made the corner 4.15 fills where it
was 3.76. Measured with the case's plans:

| Design | Thickest, fills, M13.30 | Now | At 3 fills or more, mm², M13.30 | Now |
|---|---:|---:|---:|---:|
| Lettered patch | 5.31 | 5.04 | 107 | 75 |
| TS-13A, digitized half | 5.56 | 4.28 | 78 | 26 |
| TS-13B, digitized half | 5.65 | 4.29 | 49 | 20 |
| TS-13C, digitized half | 5.07 | 4.51 | 145 | 108 |
| TS-13D, digitized half | 6.46 | 5.17 | 109 | 69 |
| TS-13E, digitized half | 4.86 | 3.65 | 33 | 15 |
| Traced pear | 6.45 | 5.01 | 24 | 23 |
| Traced dog on turf, 6 threads | 5.54 | 5.24 | 178 | 161 |
| Traced dog on turf, 9 threads | 5.54 | 5.23 | 206 | 188 |
| Traced running dog, 6 threads | 6.05 | 5.21 | 184 | 170 |
| Traced running dog, 9 threads | 7.01 | 6.53 | 280 | 275 |

Stitches and jump threads stay as they were. The bare share of the dog on turf in 9 threads grew from
0.00038 % to 0.00041 %, and one jump thread of TS-13E's digitized half is no longer sewn down, neither traced. The plans here sew each design where it draws its shapes,
so a spot can differ from `stitch plan --auto`'s by up to 0.8 fill, as the 0.5 mm cells fall.

Alone, the locks took TS-13B from 5.65 to 4.58 fills and the pear to 5.35, and the columns took TS-13A to
4.73. No outline round fills halves the dogs' area at 3 fills or more and moves their thickest spots
little. It isn't built.

#### The last pass

The rules of single shapes can't bring the dogs to the cap: 5 to 8 elements meet at their thickest spots,
each with a little thread, and no rule of one shape knows the sum: the finished plan does. So a plan of a design digitized
automatically is measured once, and where a spot sews above the cap a last pass takes thread
(`REQ-AUTO-074`, `auto/thin.rs`). Taking a needle point out of a run takes no thread away, since its 2
stitches become one as long, and cutting a run leaves a jump thread. Thread leaves a spot only where the
stitching doubles back on itself, or where the end of a row can move. The pass looks at the stitches
within 2 mm of a spot above the cap and takes, in this order:

1. travel that goes out and comes back within 0.1 mm of where it was 2 needle points before: those 2
   points go, and the stitch before them runs on to the one after;
2. a lock's stitches beyond one back and forth, where it has 4 or more;
3. the base layer's row ends, where a row turns to the next within 1 mm and the 2 rows run nearly
   opposite ways: the end and the next row's start move back along their rows by the overlap
   (`auto_overlap_mm`), or by half of it;
4. the other shapes' top row ends, moved the same way.

A row's end moves only where it is hidden at both places: the top stitches of the elements sewn after it
lay 1 fill or more at its old and new points. The pass measures them from the plan's end, so that thread
taken from a later shape no longer hides an earlier one. The pass skips a change that would leave
a spot it lays thread in thicker than both the cap and what it was. It skips one that would make a stitch
shorter than the machine's shortest (a lock's 0.2 mm into or out of a lock point) or than the turn it
replaces, or longer than the machine's longest. It keeps every top stitch that shows, and it doesn't make
a jump thread. It keeps the measure up to date stitch by stitch (`Thickness::add` and `remove`) and hands
it to `SC-W0913`, so that the design is measured once. `SC-I1119` says what it took.

#### A narrow column walks once

What the last pass left at the thickest spots was mostly satin columns: a column's zigzag of 1.3 to 2.8
fills and its underlay of 0.6 to 0.8, over a fill's rows that run on under it. The pass can't take a
centre walk's way back without turning the column. So a column narrower than 2 mm, which has only a
centre walk under it, walks its middle once (`REQ-AUTO-075`, `center_walk_underlay_repeats` 1), as
digitizing guides give a narrow column one run down its middle. The walk then ends at the column's
far end, and the top stitches sew back to where it started. The order of a part's columns knows that: the
next column is the one with an end nearest the start of such a column. A shape that sets the repeats
keeps them. Measured with the cases' plans on 2026-11-17, the last pass in both columns:

| Design | Thickest, fills, last pass | Walked once | At 3 fills or more, mm² | Walked once | Jump threads | Walked once |
|---|---:|---:|---:|---:|---:|---:|
| Lettered patch | 4.73 | 4.33 | 78 | 58 | 7 | 8 |
| TS-13A, digitized half | 4.28 | 4.28 | 31 | 31 | 18 | 18 |
| TS-13B, digitized half | 4.02 | 3.99 | 31 | 24 | 43 | 42 |
| TS-13C, digitized half | 4.49 | 4.49 | 113 | 112 | 13 | 13 |
| TS-13D, digitized half | 4.17 | 4.17 | 79 | 79 | 12 | 12 |
| TS-13E, digitized half | 3.71 | 3.42 | 27 | 9 | 5 | 5 |
| Traced pear | 4.78 | 4.55 | 26 | 21 | 2 | 2 |
| Traced dog on turf, 6 threads | 4.91 | 4.53 | 172 | 164 | 71 | 73 |
| Traced dog on turf, 9 threads | 4.75 | 4.51 | 200 | 192 | 80 | 81 |
| Traced running dog, 6 threads | 5.15 | 5.15 | 190 | 184 | 58 | 58 |
| Traced running dog, 9 threads | 6.27 | 6.00 | 276 | 265 | 74 | 72 |

The designs sew 5 to 100 stitches fewer. A jump thread starts or ends elsewhere where a column now ends at
its start, so a dog has 2 more or 2 fewer. The lettered patch has one more, and one fewer that no later
stitch sews down. Where 2 columns of one shape join, the one that ends under the other reaches its pull
compensation, 0.4 mm, past the chord between them. Ending it at the chord took TS-13A to 4.15 and TS-13B
to 3.79 fills, and changed the dogs by 0.01 or less. The thread pulls such an end back by about as much,
which opens the join. The joins are left as they were.

A column that walks once starts at its start (`REQ-AUTO-086`, `start_at_nearest_point` off). Started at the
point of it nearest the needle, it ran along its middle under itself to its start before its walk, and
its top stitches came back to where it began. The run, the walk, the lock and its last stitches met at
one spot there. That spot moved with the shape sewn before: the lettered patch's M measured 4.32
fills at its V, and 4.48 when the A before it ended 0.4 mm further left (M13.36). Starting at its start,
the patch's thickest spot is 4.20 fills and the traced pear's 4.20, where they were 4.33 and 4.55. With the
rules of [holes and edges](#holes-and-edges-of-columns) too, the traced dogs' are 4.53, 4.49, 5.07 and 5.63 fills, where they were 4.53, 4.51, 5.07 and 5.89, and their area
at 3 fills or more is 130.5, 156.5, 142.0 and 207.75 mm², where it was 132.25, 160.0, 146.25 and 209.75. It
costs jumps. The dogs in 9 threads leave one jump thread more each. TS-13B's digitized half leaves 44 where
it left 42, as the 6 mm word's A and T jump to the far end of a column, and of TS-13C's 13 one is sewn down
where 5 were.

#### The outline under a later fill

An outline sews through a hidden stretch of its edge up to 25 mm ([an outline round a fill](#an-outline-round-a-fill)),
under the shape that hides it. Where a fill sewn later hides the stretch, the run lies along the edge where
that fill's rows end over the area's overlap, beside the fill's own outline. The dogs' thread piles up
along those edges between 2 patches. The owner chose on 2026-11-16 that an outline's thread may be left out only where
a fill sewn later covers it, so that what shows doesn't change. So a stretch that a later fill hides, in
part or whole, is sewn through only when it is 12 mm or shorter (`REQ-AUTO-076`, `FILL_BRIDGE` in
`auto/neighbours/outline.rs`). Each stretch left out costs a jump, and a short one lays little thread.
Measured with the probe's plans on 2026-11-17:

| Dog | Thickest, fills, walked once | Now | At 3 fills or more, mm² | Now | Jump threads | Now |
|---|---:|---:|---:|---:|---:|---:|
| On turf, 6 threads | 4.53 | 4.53 | 164 | 154 | 73 | 74 |
| On turf, 9 threads | 4.51 | 4.51 | 192 | 181 | 81 | 84 |
| Running, 6 threads | 5.15 | 5.07 | 184 | 174 | 58 | 61 |
| Running, 9 threads | 6.00 | 5.89 | 265 | 234 | 72 | 74 |

The sheets, the pear and the lettered patch don't change. Leaving out every stretch under a later fill
took the dogs' area at 3 fills or more down by 12 to 19 %, for 3 to 11 jump threads more each, and took
the dog on turf's thickest spot up to 5.09: the last pass could no longer move row ends that the stretch
had hidden. With no outline at all, which would change what shows, the dogs' thickest spots are still
4.50 to 5.62.

#### The thickest spots left

The cap of 4 fills isn't met. TS-13B and TS-13E's digitized halves are under it, at 3.99 and 3.42. The
other sheets, the pear and the lettered patch sew 4.17 to 4.55 fills at their thickest spots, where 2
satin columns of one shape join, where a column wider than 2 mm lies over a fill's rows, or, on TS-13C,
where 7 elements meet. The traced dogs sew
4.51 to 5.89. At their thickest spots 5 to 9 elements meet, each with 0.3 to 2 fills: columns that join,
the rows of the fills under them (the rims), the turns and travel of small fills, and the base layer. No
rule tried here takes enough of that without opening fabric or showing less of an outline. The lowest
honest cap now is about 4.5 fills on the sheets, the pear and the lettered patch, and 6 on the dogs.

With the ragged thin lines merged into their neighbours (M13.18, [Neighbours](#neighbours)), the traced dogs
sew 4.69, 4.80, 4.62 and 5.63 fills at their thickest spots, and 141.5, 153.25, 130.5 and 187.5 mm² at 3
fills or more. The dogs on turf sew thicker, at new spots where a satin column or a fill lies over 3 or 4
other fills.

#### The cap at the end of planning

Sewing a picture's thin lines as lines (M13.44) and sewing details last (M13.40) change the order the
blocks sew in. A changed order moves where fills start and end and which shape reaches under which,
so a spot far from the change can pile up thread. No rule about a line or a detail foresees that. Each
step tried planning twice and keeping the thinner plan, which doubled a traced photo's export. The owner
asked on 2026-11-18 for one general cap at the end of planning instead, which every design meets whatever
its shapes and their order (`REQ-AUTO-099` to `REQ-AUTO-103`). Its value is the setting
`auto_thick_cap_fills`, since MC-8's sew-out will set the real limits. It was 4 fills when M13.35 built it,
and is 3.25 by default since M13.46 ([the cap's default](#the-caps-default)). The numbers of this section
are M13.35's, measured with the cap at 4.

**Why the last pass stops.** The thread at every spot above 4 fills was split on 2026-11-18, in pieces of
0.2 mm, by kind. A piece of top thread counts as hidden where the top stitches of the shapes sewn after it
lay a fill or more:

| Design | Spots above 4 | Top that shows | Top under later shapes | Base layer | Locks | Travel |
|---|---:|---:|---:|---:|---:|---:|
| Badges | 3 | 49 % | 45 % | 3 % | 3 % | 0 % |
| TS-13A, digitized half | 5 | 39 % | 57 % | 4 % | 1 % | 0 % |
| TS-13C, digitized half | 13 | 36 % | 60 % | 3 % | 0 % | 0 % |
| TS-13D, digitized half | 2 | 49 % | 46 % | 2 % | 3 % | 0 % |
| Traced pear | 4 | 43 % | 49 % | 4 % | 3 % | 0 % |
| Traced dogs | 19 to 82 | 40 to 45 % | 47 to 54 % | 3 to 6 % | 1 to 3 % | 0 to 2 % |
| 4 other traced photos | 142 to 259 | 40 to 52 % | 43 to 54 % | 3 % | 1 to 2 % | 1 % |

No other underlay lies there. The last pass takes travel that doubles back, locks beyond one back and
forth, and row ends. Of the hidden top thread it takes only a row's end where the next row starts within
1 mm, moved back along the row. A satin column's stitches cross the column, each the next one's turn, so a
column that ends under another column of its shape, or under a later shape, keeps all of them. The middle
of a row it can't shorten. It never takes top thread that shows, and part of that covers nothing that other
stitches don't already cover: a column's points crowded in a bend or a join, a fill's short rows bunched at
a narrow tip.

**One rule.** A needle point taken out of a run joins its 2 stitches into one. That takes thread only where
the run turns at the point, and it doesn't leave a jump thread. So the cap looks at the finished plan alone, its
stitches with their roles and elements, and its measure. Where a spot sews above the cap, it takes needle
points out of the stitches that lay thread there, when other stitches already cover the places those stitches covered. A
stitch covers the places within half a thread, 0.2 mm, of it, as the bare-fabric measure paints it. The
kinds go in this order, each through the plan from its end:

| Kind | A needle point goes when | Why it comes here |
|---|---|---|
| Underlay and travel | top stitches sewn after it cover all of the joined stitch | Nobody sees it, and the thread above it already lies flat on the fabric |
| A shape's top under later shapes | the top stitches of shapes sewn after it cover the places its 2 stitches covered | Nobody sees it either, but it is the overlap that keeps fabric from showing between 2 shapes when the fabric pulls |
| A shape's own top | its own other top stitches and those of later shapes cover the places its 2 stitches covered | It shows, so it goes last, and only where it is doubled |

Through the plan from its end, a later shape loses its thread before an earlier one is judged under it, as in
the last pass. The joined stitch is no longer than the longest stitch of its element and kind, top or not,
so no stitch is longer than its shape already sews, and no shorter than the shorter of the 2 or the
machine's shortest. A lock's needle points, and the one after a lock, stay. A point stays when taking it would
leave a spot that the joined stitch lays thread in thicker than both the cap and what it was. Each needle
point the cap leaves is one of the plan's, in the same order. The jumps, the trims and the thread changes
are those of the plan. The cap reads roles, elements and places, whatever the picture shows. It takes
needle points only of the elements that digitizing made. A shape with settings of its own keeps the
stitches they give it, and its stitches cover and lay thread like the others. A test sheet's half as drawn sews so.
`SC-I1119` says what the last pass took and then what each kind of the cap's gave, and what is left above
the cap ([The cap and the warning](#the-cap-and-the-warning)).

The cap is `stitchcraft_engine::auto::cap`. It goes through the needle points whose stitch in or out comes
within 1 mm of a spot above the cap, and judges cover by the top stitches within 2.5 mm of such a spot,
found once. Places farther off count as not covered, and that keeps the points of a long stitch. Each kind goes
through the plan up to 4 times, and stops once a time takes nothing or no spot is above the cap. It keeps
the last pass's measure up to date with the pass's own helpers, so the design is still measured once. It
works on copies.

**Its work** (`REQ-AUTO-101`). The cap has the work budget once. A needle point goes only once it has been
judged whole, so a cap that runs out of work keeps the points it took until then. The plan they leave is
measured again with the budget's work once more. `SC-I1119` then says what the cap took before it ran out.
A cap that runs out before it takes a point leaves the plan as the last pass left it, and says so.

Until this fix the last resort judged every column point near a spot above the warning's limit, in full,
for each point it took: its cover and the measure with the joined stitch. Its work grew with the number of
those points times the number it took, so it grew with the square of the design. A point can lower the
thickest spot only when its 2 stitches pass within 1 mm of it and lay thread there. The cap now judges
those points alone. Each point taken then costs the work of the points round its spot. The traced dog in 9 colours,
planned in the `logo` style, needed 598 million units against the budget of 500 million, 587 million of
them in the last resort. The cap ran out and took nothing, and the dog sewed 7.1 fills thick where the
`photo` style sews 4.0. It now takes 22.5 million units, 12 million of them in the last resort, and sews
4.6 fills thick, the plan the old cap made with no limit on its work. 4 columns far apart take 4 times the work of
one, where they took 15 times.

Measured on 2026-11-20 on the set of [Choosing a style](#choosing-a-style), 28 pictures planned in both
styles, against `main` at `a1887433`. 52 of the 56 plans sew byte for byte as before, and 2 planned in neither
then, refused with `SC-E0101` by a bug since fixed: a column along a hole kept open read its 2 rails' pull
compensations as one length. The 4 that change are those whose cap ran
out of work, all in `logo`. The area is what is left at the cap, 3.25 fills or more:

| Picture, `logo` | Thickest spot | Area at the cap | Stitches | Jumps | Time to plan |
|---|---:|---:|---:|---:|---:|
| Traced dog on turf, 9 colours | 7.1 to 4.6 fills | 445 to 379 mm² | 10,454 to 9,852 | 85 to 85 | 14.7 to 4.2 s |
| Traced running dog, 6 colours | 6.9 to 4.9 fills | 457 to 398 mm² | 11,065 to 10,473 | 65 to 65 | 11.1 to 4.0 s |
| Traced running dog, 9 colours | 6.9 to 4.7 fills | 465 to 387 mm² | 12,041 to 11,381 | 89 to 89 | 12.4 to 4.0 s |
| A badge, flat art photographed and traced | 7.0 to 5.5 fills | 352 to 342 mm² | 17,284 to 17,021 | 17 to 17 | 21.5 to 8.5 s |

No cap of the set runs out of work any more. In `photo` the same dogs sew 3.9 to 4.0 fills: the last resort
stops when no column point lowers the thickest spot, so `logo` keeps more of a photo's thread.

Until M13.46 the cap took a satin column's top stitches too. Where a column's points crowded in a bend,
the third kind could take one. The stitch left then crossed part of the column only. On TS-13C's face
outline it lay 14° from square, where `REQ-AUTO-017` holds the columns' rungs to 10°. Since M13.46 the cap
takes none of a column's top stitches ([The cap and satin columns](#the-cap-and-satin-columns)).

A joined stitch no longer than the longer of its 2 left the dogs at 4.02 to 4.18 fills: the next row's start
lay too far for the stitch into a turn. With the element's own longest stitch as the bound they come to 4.00.

**Measured** with a prototype on the plans of the cases, on 2026-11-18. The jump threads, the thread
changes, the slivers and the likeness stay as they were on every design. The cap as built measures the
same but for 3 designs, which differ a little: TS-13C's digitized half comes to 3.96
fills and 95.75 mm² at 3 fills or more, the badges to 19.50 mm² and TS-13D's half to 50.75 mm².

| Design | Thickest, fills | With the cap | At 3 fills or more, mm² | With the cap | Bare, % | With the cap | Needle points taken |
|---|---:|---:|---:|---:|---:|---:|---:|
| Badges | 4.40 | 3.99 | 23.75 | 19.00 | 0.0080 | 0.0080 | 3 |
| Lettered patch | 4.00 | 3.98 | 40.75 | 40.25 | 0.0029 | 0.0029 | 1 |
| TS-13A, digitized half | 4.28 | 3.99 | 26.00 | 23.75 | 0.0118 | 0.0133 | 7 |
| TS-13C, digitized half | 4.49 | 3.95 | 102.50 | 96.50 | 0.0000 | 0.0000 | 10 |
| TS-13D, digitized half | 4.23 | 3.97 | 51.25 | 50.50 | 0.0004 | 0.0004 | 3 |
| Traced pear | 4.20 | 3.86 | 13.75 | 13.00 | 0.0003 | 0.0003 | 7 |
| Traced dog on turf, 6 threads | 4.69 | 4.00 | 141.50 | 137.25 | 0.0102 | 0.0102 | 67 |
| Traced dog on turf, 9 threads | 4.80 | 4.00 | 153.25 | 150.75 | 0.0101 | 0.0101 | 57 |
| Traced running dog, 6 threads | 4.62 | 4.00 | 130.50 | 129.00 | 0.0004 | 0.0004 | 33 |
| Traced running dog, 9 threads | 5.63 | 4.00 | 187.50 | 176.50 | 0.0050 | 0.0050 | 187 |
| Traced magnolia | 5.54 | 4.00 | 462.75 | 442.00 | 0.0042 | 0.0054 | 439 |
| Traced coleus | 10.46 | 4.22 | 894.50 | 853.25 | 0.0067 | 0.0057 | 1059 |
| Traced goose | 5.60 | 4.00 | 499.50 | 482.75 | 0.0068 | 0.0068 | 473 |
| Traced building | 5.88 | 4.00 | 225.75 | 221.50 | 0.0002 | 0.0012 | 123 |

TS-13B and TS-13E's digitized halves and the other test pictures are under 4 fills already, and the cap
leaves them as they were. Of the 4 traced photos, which aren't in the repository, the coleus keeps one spot
at 4.22 fills, where 9 elements meet over a run of travel that no later top stitch covers end to end. The
cap takes 1 to 2 % of a photo's stitches, and fewer of the others'. The bare share rose on TS-13A, the magnolia
and the building by about 0.001 % of the design, where a joined stitch's ribbon misses a corner that the pixels
of the bare-fabric measure catch.

Without the third kind, the badges stay at 4.40 fills, TS-13A at 4.16 and the pear at 4.16. What holds
those spots is a shape's own top thread laid twice over the same places.

**With the orders the later steps make.** The cap has to work for whatever order a step chooses. So each
design was planned again with the thin lines kept at a likeness of 0.85 (M13.44, `auto_min_likeness`, its
branch at `16d729db`) and with the details sewn last and no guard (M13.40, at `ed6b6421`), each from its
branch before it merged:

| Design | Thin lines kept, fills | With the cap | Details last, fills | With the cap |
|---|---:|---:|---:|---:|
| Badges | 4.40 | 3.99 | 4.40 | 3.99 |
| Lettered patch | 4.20 | 4.00 | 4.20 | 4.00 |
| TS-13A, digitized half | 4.28 | 3.99 | 4.28 | 3.99 |
| TS-13B, digitized half | 3.99 | 3.99 | 3.99 | 3.99 |
| TS-13C, digitized half | 4.49 | 3.95 | 4.49 | 3.95 |
| TS-13D, digitized half | 4.17 | 3.99 | 4.17 | 3.99 |
| Traced pear | 4.20 | 3.86 | 4.20 | 3.86 |
| Traced dog on turf, 6 threads | 4.57 | 4.00 | 5.49 | 4.00 |
| Traced dog on turf, 9 threads | 4.80 | 4.00 | 4.69 | 4.00 |
| Traced running dog, 6 threads | 4.62 | 4.00 | 5.03 | 4.00 |
| Traced running dog, 9 threads | 5.63 | 4.00 | 5.02 | 3.99 |
| Traced magnolia | 5.68 | 4.00 | 5.26 | 4.00 |
| Traced coleus | 7.39 | 4.12 | 10.13 | 4.00 |
| Traced goose | 7.03 | 4.01 | 5.64 | 4.07 |
| Traced building | 5.75 | 4.00 | 5.65 | 4.03 |

The jump threads, the thread changes, the slivers and the likeness stayed as each branch had them. With the
details last, the dog on turf in 6 threads rose to 5.49 fills and the running dog in 6 to 5.03, and the cap
brought both to 4.00. The goose, the building and the coleus kept a spot at 4.01 to 4.12 fills in one order
or the other.

**Which cap every picture meets.** 4 fills when M13.35 measured, on every design of the repository in each of the 3 orders. Of the
4 traced photos outside it, the magnolia meets it in each order and the others come within 0.22 fills.
With the cap at 3.5 the badges, TS-13A and D and the pear come under it, but the lettered patch stays at 3.70,
TS-13B at 3.74, TS-13C at 3.68 and the dogs at 3.61 to 3.98 (`sweep` of the prototype, thickest spots
only). At 3 the thickest spots stay where they were at 3.5, while the area at 3 fills or more falls to
10 to 20 mm² on the dogs, for 976 to 1,461 needle points fewer. That trade, and what it does to the bare share,
was not measured, and MC-8 decides it.

**What it costs.** Counted in processor instructions, the cap took 1.8 % of planning TS-13A's digitized half,
0.8 % of TS-13C's, 0.4 % of the pear's and nothing of TS-13B's, which has no spot above the cap. It looks only
at the stitches within 2.5 mm of a spot above the cap, found once, as the last pass does, and it takes the
last pass's measure. The prototype that made a cover of every top stitch, and found the spots again each
round, took 11 % on TS-13A.

**Decisions for the owner.**

- The cap's value: 4 fills by default. Every test design and the traced dogs met it, and nothing lower was
  met by all of them. Recommended until MC-8 sews the ladder, and taken. M13.46 lowered it to 3.25
  ([the cap's default](#the-caps-default)).
- The third kind takes a shape's own top stitches, which show, where its other stitches cover the same
  places. Without it 3 designs stay above 4 fills. Recommended, since what shows doesn't change colour and
  the bare share moves by 0.001 % at most.
- The traced coleus, goose and building keep a spot at 4.01 to 4.22 fills in one order or more, where no
  needle point may go by these rules, and `SC-W0913` names it. Recommended as it is: a rule for that one spot would be tuned to one picture.
- The last pass runs before the cap, as now. Its row ends move rather than go, which the cap can't do. Whether the
  cap alone would do as well is a measurement for the build phase.

#### The cap and satin columns

The owner asked on 2026-11-18 whether her machine can sew designs this thick. The trade's rule of thumb is
that one layer of satin over a fill sews well, and that 2 dense layers on each other risk broken needles
and thread. In this page's measure a fill under a satin column is 2 to 3 fills, so a cap of 4 is at the
edge. With the cap at 3 the area at 3 fills or more nearly went, but a ring of satin got a ragged inner edge
and a satin letter showed specks of fabric where its strokes join (M13.46).

**Why.** The cap's test of cover checks whether the places along a needle point's 2 stitches lie within half a
thread of other top thread. A column's stitches lie 0.4 mm apart or closer, nearer still at an inner edge or
in a bend. The stitches beside any of its points pass that test. The test reads places along stitches. It misses
the column's edge, which its needle points make, and the angle of its stitches, since a place on a stitch
says nothing of either. Traced on TS-13C's and the lettered patch's
digitized shapes with the cap at 3, the cap took 95 points of columns:

| Kind | Points of columns | What the joined stitch does |
|---|---:|---|
| A shape's top under later shapes | 49 | It runs 45° across the column, half of them more, where a later shape covers part of it. Where that shape's edge pulls in, it shows |
| A shape's own doubled top | 46 | A point on one edge goes, and its 2 stitches across become one stitch of 0.4 mm along the other edge: a notch in the edge |

The same cap took 158 points of fills' top stitches and 7 of underlay, which change nothing that shows. At
4 fills the cap changed the columns of 11 of the 24 designs measured, by 1 to 10 points, in the same 2 ways.
The last pass moved no column's stitch.

**The rule.** Below the warning's limit the cap takes no needle point of a satin column's top stitches
(`REQ-AUTO-112`), and above it only as a last resort ([Above the warning's limit](#above-the-warnings-limit)).
The column keeps the edge and the angle that digitizing gave it. Its underlay and travel are the cap's to take, and so
are the stitches of the fills under it and beside it. A column is an element that digitizing made whose
stitch type is satin, which planning knows from the stitches each element generates. The rule reads that
and the stitches' roles, and no picture, shape or limit of its own.

**A column's edge.** Lowered to 3.5, the cap left TS-13C's face columns covering 0.982 of the edges under
them, once pulled in, where `REQ-AUTO-007` holds them to 0.99. The last pass and the cap took the overlap that the face's
and the eyes' rows lay under the columns, which keeps a column's edge covered when the fabric pulls the
column in. The last pass moved those rows' ends back from under the columns, and the cap took 44 points of
them by its second kind, where it took 5 at 4. Either alone left the edges at 0.982 or 0.983. Both read a
column's stitches where they are drawn. So since M13.46, below the warning's limit (`REQ-AUTO-114`):

- the last pass counts no satin column's thread as hiding a row's end;
- the cap counts a column's top stitch as covering a place only as the fabric pulls it, shortened by the
  overlap at each end where the thread turns by 10° or more, as `REQ-AUTO-007` measures;
- where taking a point makes a stitch beside it turn where it ran straight on, the part that the pull then
  moves in must stay covered.

Judging every covering stitch as pulled, the fills' rows too, kept the overlap under every shape, but left the
cap nearly nothing to take: at 4 the dogs sewed up to 5.63 fills. Only a column pulls in so hard that its
edge needs the rows under it.

**Where a joined stitch lies.** With the cap at 3.25, a stitch the cap joined across a bend of the ear's
rows lay beside the shape for 1.7 mm, on another colour, where `REQ-AUTO-026` allows 1.5. And on TS-13E a
stitch it joined measured 0.262 mm on the plan's own points, off the machine's grid, at least 0.3 mm on the
grid, where `REQ-PLAN-002` asks every stitch to be as long as the machine's shortest. So a joined top stitch lays its
thread only where its shape's own top thread or a later shape's lies, and its length is checked on the
plan's points as well (`REQ-AUTO-100`).

#### The cap's default

With these rules every design was planned with the cap at 4, 3.75, 3.5, 3.25 and 3, and each was held to
every requirement, with `auto_details_last` off (M13.48). 3.25 is the lowest at which the cases of every requirement pass.
At 3 the cap joins the base layer's row ends, hidden under the top, across the rows that `REQ-AUTO-028`
holds straight. A bare share that rises far under its limit doesn't count against a cap, and the spots that
satin columns hold are reported, not counted. The numbers are under
[Above the warning's limit](#above-the-warnings-limit), with the cap's last resort.

#### Above the warning's limit

Left whole everywhere, the columns held spots at up to 5.25 fills on a traced dog with the cap at 3.25, and
the badges at 4.40. Main's cap, which took their points, kept every repository design and dog at 4.00 or less.
The owner's question was whether her machine can sew these designs, so this step can't raise the thickest
spot. Above the warning's limit, 4 fills (`auto_thick_warn_fills`), a spot is too thick to sew well, and that
outweighs a column's edge (`REQ-AUTO-112`):

- The last pass counts a column's thread as hiding a row's end where the turn lays thread in a spot above
  the limit.
- The cap's 3 kinds go first through the needle points near such a spot, judging a column's stitches as
  drawn, without the checks of a column's pulled edge and of where a joined stitch lies. Then they go down
  to the cap with every rule.
- What is still above the limit then loses top points of the columns whose stitches lay thread there, one at
  a time. The candidates are the points that lower the thickest spot by half as much as the best one, or
  more. Of those the cap prefers one whose joined stitch runs across the column, turning less than 45° from
  the stitch into the point, and then the one that turns least. It stops once no spot is above the
  limit.
- No change takes a spot at the limit or under it above it (`REQ-AUTO-074`, `REQ-AUTO-100`). The check read
  only the thickest spot along the stitches a change adds, so a stitch across a spot of 7 fills could raise
  a spot of 3.75 beside it to 4.25. Each spot held to what it was blocked changes that add a hundredth of a
  fill anywhere above the cap, which left the dogs at up to 5.1 fills, so the check is at the limit.

The least change alone took more than it had to. A point whose stitches barely lower the spot changes a
column for nothing: on the dog on turf in 6 threads, where 2 columns of one shape meet over a fill at 4.36
fills, it took 2 points that lowered the spot by less than a hundredth before the 3 that brought it under 4.

**Measured** on 2026-11-19, main against this step, each at its defaults. The plan with the cap at 50 fills
has every top needle point of a column, and the points it has that this plan lacks are the points taken. A notch is a new
stitch of a column that turns more than 45° from the one it replaced, and a leaning stitch one that turns 10°
to 45°:

| Design | Thickest, main | M13.46 | At 3 fills or more, mm², main | M13.46 | Column points taken, main | M13.46 | Notches, main | M13.46 | Leaning, main | M13.46 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Badges | 3.99 | 4.00 | 19.50 | 18.25 | 3 | 2 | 3 | 2 | 0 | 0 |
| Lettered patch | 3.98 | 3.98 | 40.25 | 38.75 | 1 | 1 | 1 | 1 | 0 | 0 |
| TS-13A, digitized half | 3.99 | 3.99 | 23.75 | 19.50 | 6 | 2 | 4 | 2 | 2 | 0 |
| TS-13B, digitized half | 3.85 | 3.85 | 4.25 | 3.25 | 0 | 0 | 0 | 0 | 0 | 0 |
| TS-13C, digitized half | 3.96 | 3.92 | 95.75 | 83.75 | 9 | 1 | 2 | 1 | 1 | 0 |
| TS-13D, digitized half | 3.97 | 3.97 | 50.75 | 41.50 | 0 | 0 | 0 | 0 | 0 | 0 |
| TS-13E, digitized half | 3.39 | 3.24 | 2.50 | 2.50 | 0 | 0 | 0 | 0 | 0 | 0 |
| Traced pear | 3.86 | 3.99 | 13.00 | 10.50 | 1 | 1 | 1 | 1 | 0 | 0 |
| Traced dog on turf, 6 threads | 4.00 | 3.87 | 131.25 | 54.25 | 2 | 3 | 2 | 3 | 0 | 0 |
| Traced dog on turf, 9 threads | 4.00 | 3.97 | 149.00 | 63.75 | 0 | 0 | 0 | 0 | 0 | 0 |
| Traced running dog, 6 threads | 4.00 | 3.92 | 129.00 | 53.50 | 3 | 1 | 1 | 0 | 0 | 1 |
| Traced running dog, 9 threads | 4.00 | 3.98 | 176.50 | 94.00 | 10 | 7 | 7 | 7 | 1 | 0 |
| Traced magnolia | 4.00 | 4.22 | 521.25 | 217.50 | 1 | 1 | 1 | 1 | 0 | 0 |
| Traced coleus | 4.12 | 4.16 | 959.25 | 306.25 | 0 | 0 | 0 | 0 | 0 | 0 |
| Traced goose | 4.00 | 4.37 | 489.25 | 156.75 | 3 | 0 | 2 | 0 | 1 | 0 |
| Traced building | 4.00 | 3.82 | 255.75 | 91.75 | 0 | 0 | 0 | 0 | 0 | 0 |

On the repository's designs and the dogs no spot is above 4.00. The columns lose 18 points where main's cap
took 35, with 17 notches where it made 21 and 1 leaning stitch where it made 4. The area at 3 fills or more
falls by 58 to 64 % on the dogs. Against main, the dog on turf in 6 threads loses 3 column points where
main's cap took 2, one more notch, and the running dog in 6 threads has 1 leaning stitch where main's has
none. The badges' thickest spot is at the limit, 4.00, where main's is 3.99, and the pear's 3.99, where
main's is 3.86. The cases of `REQ-AUTO-102` hold the bare share within its limit and the slivers, jumps,
thread changes and likeness to those of the cap at 50 fills.

Of the 4 traced photos outside the repository, the magnolia keeps a spot at 4.22 fills, the coleus at 4.16
and the goose at 4.37, where main's cap held them to 4.00, 4.12 and 4.00. Each is a spot of fills alone, 4
to 9 of them, whose top thread shows. Before the cap the goose's spot was at 4 fills or less, and it rose
during the cap. That isn't traced further here.

**What holds a spot above the cap.** At 3.25 the thickest spot of each design above it, split by element, and
the step whose work its cause is. This step doesn't add a rule for them:

| Design | Thickest | Satin columns' top | Other top | Under | What lies there | Owner |
|---|---:|---:|---:|---:|---|---|
| Badges, TS-13A's badges | 4.00, 3.99 | 3.21 to 3.43 | 0.41 to 0.65 | 0.12 to 0.16 | 2 columns of one ring meet over a fill | M13.47, joins |
| Lettered patch, TS-13B's word | 3.98, 3.85 | 2.95 to 2.99 | 0 to 1.02 | 0 to 0.86 | 2 columns of the M meet over the field | M13.47, joins |
| Traced dog on turf, 6 threads | 3.87 | 2.08 | 1.51 | 0.27 | a column over a fill where 2 columns of one shape meet | M13.47, joins |
| Buttons | 3.52 to 3.66 | 1.89 to 2.09 | 1.26 to 1.62 | 0 to 0.31 | the rim's column over the disc | none yet: a column over a fill |
| TS-13D, digitized half | 3.97 | 2.24 | 1.48 | 0.25 | one column of a white ring over the star and the navy | none yet: a bend |
| Traced pear | 3.99 | 2.40 | 1.38 | 0.22 | the stem's 2 columns, of 2 shapes, over a fill | M13.49, columns of 2 shapes over a fill |
| TS-13C, digitized half | 3.92 | 2.31 | 1.36 | 0.25 | the eyes' lines over the face and the eyes | none yet: a column over a fill's turns |
| Traced dog on turf, 9 threads | 3.97 | 1.85 | 1.54 | 0.58 | a column over a fill and the base layer | none yet: a column over a fill |
| Traced running dog, 6 threads | 3.92 | 0 | 2.86 | 1.06 | 4 fills and the base layer, whose tops show | none yet: fills alone |
| Traced running dog, 9 threads | 3.98 | 0 | 3.80 | 0.18 | 4 fills, whose tops show | none yet: fills alone |

M13.47 and M13.49 are steps on the joins of traced letters that the owner parked on 2026-11-19, since words
on a patch sew as marked text in a built-in font ([roadmap](../plan/roadmap.md)). Their measures of joins
are used on this page.

On the 2 running dogs the thickest spot is now one of fills alone, 3.92 and 3.98 fills, above the cap of
3.25. The cap took what its rules let it there. Their top thread shows, and the cap takes a shape's own top
only where it is doubled.

#### The cap and the warning

The cap is what planning aims at. The limits of `REQ-AUTO-061` are what a person acts on. A spot that satin
columns hold stays above the cap of 3.25 on 10 of the 20 repository designs. The warning used to name the cap there, and
it started at 3 fills, which nearly every design has somewhere, so it was said of nearly every design. Since M13.46 (`REQ-AUTO-113`):

- `SC-I1119` says what the last pass and the cap took and what is left above the cap, whenever a spot was
  above it, also when nothing could be taken.
- `SC-W0913` warns at its own limits and never names the cap. Its limit of thread is 4 fills, where it was
  3. One layer of satin over a fill measures 2 to 3 fills and sews well, and 2 dense layers on a fill measure
  4 or more. The failing limit stays at 6.

With the cap's last resort no digitized design of the repository and no dog sews above 4 fills, but the
marked patch, whose lettering the cap covers since M13.50 ([the cap and lettering](#the-cap-and-lettering)). TS-13A, D and
E still warn, at places of their halves as drawn, which the cap doesn't touch.

#### The cap and lettering

The owner compared, on 2026-11-19, a patch's word sewn from its traced letters with the same word marked
([text in pictures](#text-in-pictures)) and sewn in a built-in font. She chose the marked text for words on
patches: its joins are clean and it leaves fewer jump threads. The cap is for her machine, and it didn't
reach lettering. A lettering element has settings of its own, the font's, and the cap takes needle points
only of the elements digitizing made. M13.50 measured how thick lettering sews and what may go
(`REQ-AUTO-119` to `REQ-AUTO-124`). The rules hold for any text, any built-in font, any size it sews at and
any background.

**How thick lettering sews.** Every letter and digit of the 2 built-in fonts was planned at 3 heights each,
alone and on a field, an automatic fill 3 mm round it, as a patch's field lies under its word. So were 4
made-up words, the lettered patch with its word marked, and TS-13B's 4 words marked. Measured on
2026-11-19 with M13.46's cap, which doesn't reach lettering:

| Letters, 62 a set | Thickest, fills | Median of the letters' thickest | At 3 fills or more, mm² | At 4 or more |
|---|---:|---:|---:|---:|
| Small Font, 3.6, 7.6 and 15.2 mm, alone | 3.72 to 4.28 | 2.95 to 3.21 | 2 to 16 | 0 |
| Small Font, on a field | 4.87 to 5.35 | 3.96 to 4.15 | 175 to 1,361 | 1.0 to 14.8 |
| Barstitch Bold, 12.5, 22.5 and 32.5 mm, alone | 4.99 to 5.36 | 3.74 to 4.00 | 172 to 202 | 3.5 to 6.2 |
| Barstitch Bold, on a field | 6.31 to 6.67 | 4.60 to 5.00 | 1,296 to 3,820 | 189 to 257 |

The marked patch sews 4.53 fills at its thickest spot and 75.25 mm² at 3 fills or more, TS-13B's words 4.16
and 11.0. At a letter's thickest spot lie, on average:

| Thread at the thickest spot | Small Font | Barstitch Bold |
|---|---:|---:|
| The top stitches of the columns that meet there: 2 at 55 to 85 % of the spots, 1 or 3 at the others | 1.8 to 2.1 | 2.3 to 2.6 |
| The columns' own underlay | 0.48 to 0.75 | 0.33 to 0.40 |
| The font's running stitches, which run between a letter's columns and fill its narrow parts | 0.21 to 0.29 | 0.45 to 0.99 |
| Locks, where the thread jumps to the next letter or part | 0.1 to 0.5 | 0.1 to 0.5 |
| The field's top stitches and the base layer, on a field | 1.15 to 1.24 | 1.16 to 1.19 |

A hand-digitized font overlaps its columns where they join on purpose. Thread pulls a column narrower, and
columns that only touch part and show fabric between them. The overlap that pull compensation gives is what
keeps them joined, and on narrow strokes it is enough without more
([Wilcom's help on digitizing custom fonts](https://docs.wilcom.com/embroiderystudio/27/en/OnlineHelp/Management/custom_fonts/custom_fonts-23.htm);
a retailer's article puts it at 0.2 mm on stable fabric and 1 mm or more on knits,
[Hooping Station](https://hoopingstation.com/blogs/articles/ink-stitch-push-pull-compensation-for-satin-fonts-the-overlap-trick-that-stops-gaps-plus-underlay-settings-that-actually-matter)).
Barstitch Bold sets 0.3 mm of pull compensation and Small Font 0.2. So the 2 columns at a join are the
font's own drawing, and the overlap within its pull compensation must stay.

**What may go, by geometry.** The cap takes a needle point out of a run and joins its 2 stitches. That
takes thread where the run turns, and none from the middle of a straight run.

| Thread | What became of it | Rule |
|---|---|---|
| The field and the base layer under the letters | A fill's rows run straight under a letter. The cap takes none of them. Cut away under the letters, as an area is under a shape digitized from an area, the field turned its rows at every letter's edge, and those turns piled up. Cut 0.5 mm inside the letters' edges, Small Font at 15.2 mm went from 4.87 fills to 6.23 at its thickest, with 14 times the area at 4 fills or more, and cut 1 mm inside, to 5.70 with twice the area. A field sews whole under lettering, as an area does under a column digitized from a stroke | none |
| A column's own underlay | Tagged top today, since a font's column sews whole. The cap read it as the column's surface. Tagged underlay, the cap's first kind takes its turns where top stitches sewn after it cover them | `REQ-AUTO-120`, `REQ-AUTO-122` |
| The font's running stitches under a later column | The cap's second kind, as for any shape's top under later shapes, once the column covers as its own pull compensation pulls it | `REQ-AUTO-119`, `REQ-AUTO-121` |
| Locks | They stand where the thread jumps, and the owner cuts those threads by hand. The last pass keeps one back and forth of each, as for any design | `REQ-AUTO-119` |
| A column's top under another column | Not the cap's: the overlap is the font's. Taken by the second kind where wholly under a later column, it took little more than the rules above, and the column's end under the other is what pull compensation needs | none |

A column's underlay stays where no other column lies over it. It holds the column's top up and keeps its
edges sharp, and taken wherever its own top hid it, it went at every column's end. Where 2 columns overlap
the other's top holds them. Taking the underlay out of each column more than its pull compensation inside
another, in the plan rather than by the cap, didn't lower a letter's thickest spot by more than 0.1 fills: a
centre walk or a contour lies along its own column's middle, and seldom inside the other.

**Whose lettering.** Lettering that automatic digitizing places is digitizing's: the text a marker names in
a picture (M14.5) and a text object that automatic digitizing letters (M14.7). It is in the cap's reach
(`REQ-AUTO-119`), its columns are columns (`REQ-AUTO-112`), and a design of lettering alone is measured with
the default limits. A lettering object a person places sews by its own settings, as every element with
settings does. The cap leaves it as it is, and `SC-W0913` tells of a spot above the warning's limit
(`REQ-AUTO-124`). Planning knows the lettering it may change by a mark the lettering passes give the elements
they place, `Element::lettered`: `Lettered::Digitized` from the passes of marked text and text objects, and
`Lettered::Set` where a person sets text in a font. The elements' ids aren't that mark, since a person may
name a shape so, and no file holds it. A design with lettering of either kind and no automatic shape is
measured by the rules' default limits. With nothing in the cap's reach, its plan is only measured.

**Underlay tagged.** A lettering column sewn whole tags as underlay every needle point the satin generator
joins before its first top stitch (`REQ-AUTO-120`), the underlays and the needle's way to them included. Other columns sewn whole keep every stitch tagged top. Tagged on every column, the
underlay changed TS-13D by 9 stitches, since the cap's rules for digitized columns were measured with their
underlay tagged top. That is a step of its own.

**How far a column covers.** A lettering column's stitch covers a place only as its own pull compensation pulls it in, at
each end where the thread turns: `pull_compensation_mm` and `pull_compensation_percent` of the stitch's length,
the larger of the 2 sides' each, and 0.2 mm at the least (`REQ-AUTO-121`). It covers so even where the cap
judges other columns' cover as drawn, above the warning's limit.

**The last resort and lettering.** Above the warning's limit, M13.46's cap takes a satin column's top
stitch as a last resort. On lettering it does not, and the last pass moves no end of a lettering column's
stitches back along it (`REQ-AUTO-123`): where 3 columns cross at 7.8 fills, it narrowed a column by 2 stitches. Measured on the 744 letters and the
words with the rules above and with the last resort, against the rules alone:

| | Rules above | With the last resort |
|---|---:|---:|
| Thickest spot, letters alone, Barstitch Bold | 4.13 to 4.68 | 3.96 to 3.99 |
| Thickest spot, letters on a field, Barstitch Bold | 5.47 to 5.74 | 4.64 to 5.01 |
| Thickest spot, letters on a field, Small Font | 4.87 to 5.35 | 4.44 to 5.35 |
| The marked patch | 4.53 | 4.38 |
| Columns' top thread taken | none | 5,364 mm |
| Notches, a joined stitch along a column's edge | 0 | 629 |
| Stitches turned 10° to 45° | 0 | 137 |
| Joins with more fabric bare, of 1,444 (M13.49's measure of the stitched letter) | 16 | 245 |
| Joins where the line between 2 columns' stitches shows longer | 11 | 149 |

Moving today's letters 0.05 mm, the noise of these measures, bares 12 joins more and makes the line between 2 columns longer at 10. The
rules' 16 barer joins are 0.0025 mm² more at the median and 0.06 mm² at the most, on Barstitch Bold's 6 and
e at 32.5 mm on a field. In the stitched previews the last resort ragged the inner edge of an S and an 8 and changed the angle of
an X's crossing, a Z's corner and an M's top. The owner chose lettering for how it looks. And on a field it
leaves the thickest spots above the limit all the same, where the field and 2 columns' tops make 3.0 to 3.8
fills by themselves.

**Measured** on the build, on 2026-11-20, against `main` at M13.46's merge, over the same sets:

| Set | Thickest today | Built | At 3 fills or more today, mm² | Built | At 4 or more today | Built |
|---|---:|---:|---:|---:|---:|---:|
| Small Font alone | 3.72 to 4.28 | 3.71 to 3.85 | 21 | 16 | 0 | 0 |
| Small Font on a field | 4.87 to 5.35 | 4.87 to 5.35 | 2,048 | 2,038 | 20.0 | 19.0 |
| Barstitch Bold alone | 4.99 to 5.36 | 4.13 to 4.72 | 568 | 266 | 14.5 | 4.8 |
| Barstitch Bold on a field | 6.31 to 6.67 | 5.79 to 5.96 | 7,467 | 7,015 | 677.8 | 325.0 |
| Made-up words, Barstitch Bold, on a field | 5.95 to 6.60 | 5.15 to 6.10 | 1,071 | 1,016 | 138.0 | 53.2 |
| The marked patch | 4.53 | 4.53 | 75.25 | 75.00 | 0 | 0 |
| TS-13B's words marked | 4.16 | 3.68 | 11.00 | 2.50 | 0 | 0 |

No column's top stitch moved on any letter, word or picture. The cap took 3,936 mm of the font's running
stitches under later columns, and the last pass shortened the locks at jumps. It took
3 needle points of a column's underlay. The prototype took 790 mm of underlay, since it counted any later
element's top over it, the font's running stitches too, where the build counts another column's only
(`REQ-AUTO-122`). So Barstitch Bold on a field sews 0.2 to 0.3 fills more at its thickest than on the
prototype. The jumps, the jump threads, 210 in all, and the trims are those of today on every design, and
the plans have 0.8 % fewer stitches. Planning every design together took 5.0 s, against 4.5 s today, on the
shared machine at opt-level 1. A set of 62 letters alone had no cap to run before, and now takes 7 to 95 ms
more.

The look of the 1,444 joins, by M13.49's measures of the stitched letters, against `main` moved 0.05 mm:

| Joins worse, of 1,444 | Moved 0.05 mm | Built |
|---|---:|---:|
| More fabric bare | 12 | 16 |
| A longer line between 2 columns' stitches | 10 | 14 |
| A raggeder edge, of about 1,000 | 10 | 22 |

The built letters bare no join by more than 0.03 mm², and 0.0003 mm² at the median. All the worse joins are
Barstitch Bold's, 6 of the barer ones on its e and 4 on its 6. At 32.5 mm on a field the cap took 10 needle
points of the e's running stitches under its columns, and 8 of the 6's. M13.47's lean changed at 328 joins, 242 of them less: it
reads the running stitches, which lie hidden under the columns. The previews of 17 letters in each font at 2
heights on a field, and of the marked patch, look as today's.

The rules leave Small Font as it was. Its thickest spots are 2 columns' tops, the field and the base
layer, and a centre walk along each column, and none of those may go. The marked patch keeps its spot of 4.53
fills, where 2 columns meet over the field between the M and the A.

**Decisions for the owner.**

- Lettering that digitizing places is in the cap's reach, and a person's own lettering is warned of and
  never changed. Recommended, since the rule doesn't read the font, the text or the size.
- The last resort leaves lettering's columns whole (`REQ-AUTO-123`). Recommended, since it changed the
  letters' look on the previews and still left the spots on a field above the limit. The other choice is
  M13.46's rule for every column, which took the marked patch to 4.38.
- The field sews whole under lettering. Recommended: cut away, it turned its rows at the letters' edges
  and sewed thicker.
- Small Font on a field stays at 4.9 to 5.4 fills at its thickest joins, and the marked patch at 4.53. What
  MC-8 shows decides whether a word on a patch needs more. A lighter field under the letters would be a
  setting of the field's, in a step of its own. M13.50 doesn't add one.

#### Columns stacked on columns

The owner's limit is 4 fills, the warning's (`SC-W0913`), and the cap of 3.25 keeps automatic designs under it
by taking needle points out. 2 kinds of design still ended above the cap or the limit. Under `--style logo`,
since the cap's last resort was fixed (#327), 4 traced pictures ended at 4.6 to 5.5 fills, where `--style photo`
sews them at 3.9 to 4.0. And since M13.8 a drawn document is digitized automatically by default, and the drawn
fixture went from 2.74 to 3.85 fills. M13.57 measured what lies stacked there and prototyped 6 ways to take
it away. The build phase made the rule, its setting and the message (`REQ-AUTO-167` to `REQ-AUTO-169`),
measured again on main as it was after M13.58, M13.60 and M13.61.

**How it was measured.** Every document of the set was planned with main's engine at `de4f7934`, under the
default style, whose values are the photo style's, and under the logo style. The set is made of the repository's
documents and fixtures with the traced dogs, pear and patch and the drawn fixtures among them, the test
pictures traced by M13.42, and 13 traced photos of the owner's, which stay outside the repository. 4
fixtures of effects and ribbons have no automatic shape and were left out, which leaves 41 designs. At each spot of 3.25 fills or
more, the stitches in the spot's window were split by shape and by layer: a fill's top, the base layer, a
column's top, a column's underlay, a part's running line, travel and locks. A spot's cause is the top
thread that lies there, counting a shape that lays 0.3 fills or more. The table's rows name the causes. The split adds
up to the measure's value within 3 %.

| What lies on each other at a spot | Designs | mm² at 3.25 fills or more | mm² at 4 or more | Fills by layer there, on average |
|---|---:|---:|---:|---|
| 2 or more columns over a fill, of 2 or more shapes | 38 | 2,773.0 | 393.2 | column tops 2.32, fill 0.94, column underlay 0.24, base 0.12 |
| One column over a fill | 67 | 2,428.0 | 69.2 | fill 1.37, column top 1.32, running line 0.35, column underlay 0.22, base 0.16 |
| 2 or more columns with no fill under them, of 2 or more shapes | 37 | 1,701.5 | 481.2 | column tops 2.95, column underlay 0.38, base 0.16, travel 0.14 |
| 2 or more columns over a fill, of one shape | 44 | 1,220.8 | 196.8 | column tops 2.17, fill 1.01, column underlay 0.28, base 0.13, running line 0.13 |
| A running line over a fill | 45 | 342.5 | 15.5 | fill 2.27, running line 0.95, base 0.18 |
| 2 or more columns with no fill under them, of one shape | 32 | 340.0 | 47.2 | column tops 2.68, column underlay 0.43, base 0.17 |
| One column alone | 22 | 97.0 | 6.0 | column top 2.11, its underlay 0.72, base 0.27, running line 0.21 |
| Fills alone | 59 | 40.5 | 0.0 | fill 2.5 to 3.2, running line 0.2 to 0.4 |

The designs are counted once for each style, 82 in all. Under the default style the whole set has 32.4 mm²
at 4 fills or more, and under the logo style 1,176.7.

The table shows 4 things.

- **2 columns' tops on each other** make 67 % of the area above the cap, and 92 % of the area at 4 fills
  or more. They lay 2.2 to 3.0 fills of top thread between them. Where they
  meet, the one sewn first sews the whole overlap, 1 mm, past its rail under the next
  ([neighbours that overlap](#neighbours-that-overlap), `REQ-AUTO-029`), and the next lays its pull
  compensation, 0.4 mm, back over it. That is 1.4 mm of 2 columns' stitches on each other along every join.
- **One column over a fill** spreads over the most designs, but it lays 1.3 fills of top on 1.4 of the
  fill's, and seldom reaches 4. The fills on the base layer sew no underlay of their own, so what lies under
  such a column is the fill's top, its overlap under the column and the base layer.
- **The drawn fixture** is neither. Its thickest spot, 3.85 fills, is the cyan ring, which digitizing reads
  as one closed satin column. Its stitches crowd the inner rail: 2.33 fills of its own top, 0.86 of its
  underlay and 0.51 of the base layer. There is no fill under it, and no candidate below changes it. It
  stays under the limit.
- **A part's running line over a fill** adds 0.9 fills to 2.3 of the fill's in a few places. The cap
  takes those, and they seldom reach 4.

**Why the cap leaves it.** The cap takes needle points in this order. First it takes underlay and travel that
later top stitches cover, then a shape's top where later shapes cover it, and last a shape's own top where
it is doubled.
Its limits, each with its reason:

- A satin column's top points stay below the warning's limit (`REQ-AUTO-112`). Taken, a point leaves a notch
  in an edge or a stitch that leans across the column: M13.46 found 95 such points on 2 designs with the cap
  at 3.
- A column's underlay is tagged as its top in the plan. The cap leaves it as well. The rules of
  `REQ-AUTO-112` were measured that way, and an underlay keeps a column's edges in place.
- Above the limit, the last resort takes columns' top points one at a time, each one that lowers the
  thickest spot by half as much as the best one or more, and none that takes a spot at the limit or under it
  above it. It stops when no point does. Where 2 columns' tops lie on each other, a point taken from one
  leaves the other's thread, and its joined stitch runs along the rail through the same spot: the spot
  hardly falls.
- Lettering's columns are never in the last resort (`REQ-AUTO-123`, M13.50), since thinned letters showed.
- The base layer's rows are held straight (`REQ-AUTO-028`): with the cap at 3 it joined their ends across
  the rows, and so the cap is 3.25.

**The candidates.** Each was a prototype in the engine, measured on the designs where it and main's engine
were both measured in full. A design whose plan a candidate didn't change keeps main's numbers.

- **a.** The area cut away 0.4 mm under a part's column, M13.55's `auto_column_overlap_mm` at the value its
  own numbers support.
- **b.** No fill underlay under a column. Moot: the fills on the base layer sew no underlay of their own.
- **c.** A centre walk in place of the column's usual underlay where a fill lies under it.
- **d.** The cap opening a column's spacing evenly along the whole column, never unevenly, down to half its
  density, where the column lies on a fill.
- **e.** The logo style sewing a part's column as a running line where it would end above the cap.
- **f.** Found by the measuring: a column reaches its pull compensation, 0.4 mm, past a rail under a
  later satin column, and not the overlap. Under a later fill it reaches the overlap as before.

Thickness, on the 39 designs measured with every candidate (all but the traced goose and building, which
took 45 minutes each). "Shortened ends" counts the stitch ends the crowded rule pulls in (`REQ-AUTO-071`).

| Style | Candidate | Designs changed | Thickest | Designs above 4 | mm² at 3.25 or more | mm² at 4 or more | Shortened ends | Designs made thicker |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| logo | main | | 5.64 | 24 | 6,461 | 865.0 | 24,448 | |
| logo | a | 32 | 5.52 | 18 | 5,328 | 602.2 | 24,446 | 1 |
| logo | c | 26 | 5.64 | 24 | 6,374 | 848.5 | 24,448 | 2 |
| logo | d | 32 | 5.64 | 20 | 3,690 | 463.0 | 16,529 | 4 |
| logo | e | 31 | 5.64 | 16 | 1,969 | 251.5 | 10,654 | 1 |
| logo | f | 26 | 5.64 | 20 | 4,678 | 273.0 | 24,026 | 0 |
| default | main | | 4.54 | 10 | 1,280 | 2.5 | 5,085 | |
| default | a | 31 | 4.73 | 7 | 633 | 2.5 | 5,085 | 7 |
| default | c | 11 | 5.02 | 10 | 1,268 | 5.5 | 5,085 | 1 |
| default | d | 30 | 4.37 | 8 | 297 | 2.5 | 3,000 | 1 |
| default | e | 3 | 4.54 | 9 | 1,136 | 2.5 | 4,556 | 0 |
| default | f | 11 | 4.54 | 7 | 662 | 2.5 | 4,956 | 0 |

The rest of the measures, on the 30 designs that took less than 45 minutes to measure with every
candidate, under the logo style, where the candidates change most:

| Candidate | Bare fabric, mm² | Stitches astray | Jump threads | Thread changes | Stitches | Seconds to plan | Designs made worse, and by how much at most |
|---|---:|---:|---:|---:|---:|---:|---|
| main | 177.8 | 3,264 | 2,409 | 164 | 452,626 | 494 | |
| a | 183.2 | 3,267 | 2,407 | 164 | 451,875 | 513 | bare fabric on 11, 1.72 mm², and 1 to 2 jump threads and stitches astray on 2 |
| c | 177.8 | 3,264 | 2,409 | 164 | 452,590 | 509 | thickest spot on 2, 0.49 fills, and area at 4 fills on 2 |
| d | 192.2 | 3,578 | 2,461 | 164 | 443,104 | 413 | bare fabric on 14, 3.48 mm², stitches astray on 3, 274, jump threads on 6, 15, and detail on 1 |
| e | 558.4 | 8,313 | 2,575 | 168 | 439,881 | 389 | bare fabric on 13, 62.2 mm², stitches astray on 20, 1,430, jump threads on 12, and detail on 4, 16.7 points |
| f | 189.1 | 3,264 | 2,408 | 164 | 453,497 | 378 | bare fabric on 9, 2.66 mm² |

Under the default style f changed 9 of these designs, and made 1 worse, by 0.16 mm² of bare fabric.

A design counts as made worse by more than 0.02 fills, 1 mm², 0.1 mm² of bare fabric, 1 stitch astray, 1
jump thread or thread change, or half a point of detail.

The candidates compare as follows.

- **a** lowers the area at 3.25 fills by half on the default style, but sewed 7 designs thicker there, a
  traced label from 3.98 to 4.73 fills.
- **b** has nothing to take.
- **c** hardly moves a spot, and the round patch, whose columns a person drew, sewed 5.02 fills where it
  sewed 4.54.
- **d** opens the columns' spacing where 2 meet, and its stitches lie farther apart: the previews show
  lighter, striped columns on the badge and the lettering. It sewed 4 designs thicker, a traced dog from
  4.62 to 4.93 fills.
- **e** takes most of the area at 4 fills away, but a running line in place of a column leaves the fill's
  edge bare: 3 times the bare fabric and 2.5 times the stitches astray.
- **f** takes 68 % of the area at 4 fills or more away under the logo style, and half the area at 3.25 under
  the default, and sews no design thicker, with no stitch astray, jump thread or thread change more. Its cost
  is bare fabric, up to 2.7 mm² more on 9 designs of 30, where the bare-fabric measure doesn't pull
  stitches in. On the traced goose and building it changed less than 0.02 fills.
- **a and f together** took the logo style to 188.0 mm² at 4 fills, but sewed 2 designs thicker, a traced dog
  from 4.62 to 4.83 fills, and 5 under the default style.

Previews of 3 unlike designs, a traced dog and a lettered badge under the logo style and a drawn badge
under the default style, were drawn before and after f and d and looked at. f looks as main's engine does,
and the spots at 4 fills or more are mostly gone from the thickness preview. d shows lighter, striped
columns. The pictures are of the owner's photos and stay outside the repository. The docs' picture of 2 columns
meeting is planned from `docs/fixtures/joins.svg`, at the default and at 1 mm
([where satin columns meet](../user/stitches/automatic.md#where-satin-columns-meet)).

**The rule.** M13.57 builds f (`REQ-AUTO-167`). It is a default with a setting, `auto_column_reach_mm`
(`REQ-AUTO-168`), 0.4 mm by default, from 0 to 2 mm, where 1 mm sews as before:

- It acts on the cause the measure shows, a column's reach under a later column, with no second plan, size
  limit or guard for a picture. On main at `de4f7934` it didn't sew any design thicker on either style, and didn't add a stitch astray,
  a jump thread or a thread change.
- The bare-fabric measure doesn't pull stitches in, so it can't say how little reach is enough on fabric,
  and it rose on 9 designs of 30 under the logo style. The setting is the control if the sew-out shows
  fabric between 2 columns. The rule goes on the next machine checkpoint's list
  ([machine testing](../plan/machine-testing.md)).

It doesn't take the logo style under the limit: 20 designs of 39 stay above 4 fills. What is left there is
the same 2 columns' tops, which the last resort doesn't thin, and lettering's columns, which it leaves
whole. So the logo style also says so (`REQ-AUTO-169`).

**As built.** A column that digitizing made reaches `auto_column_reach_mm` past a rail along which a satin
column sewn after it runs for more than half the rail's length. Along any other shape it reaches the overlap,
and a rail along both reaches the smaller. Setting 1 mm sews exactly as main did. The build was measured again
on main after M13.58, M13.59, M13.60 and M13.61, which changed what sews there. The set is 37 designs. 31 of them are the
first table's that still exist, with the lettered patch the cases draw. The other 6 are the traced photos
that M13.58 and M13.60 measured. The 9 local photos of the first table were deleted and are left out. TS-13A to TS-13E plan the same
with the rule, so their golden files don't move.

| Style | Reach | Designs changed | Designs above 4 | mm² at 3.25 or more | mm² at 4 or more | Bare fabric, mm² |
|---|---|---:|---:|---:|---:|---:|
| logo | 1 mm, main | | 17 | 4,820 | 742.8 | 198.5 |
| logo | 0.4 mm, the default | 19 | 14 | 3,584 | 182.5 | 210.9 |
| default | 1 mm, main | | 6 | 881 | 1.2 | 40.8 |
| default | 0.4 mm, the default | 8 | 4 | 521 | 1.2 | 40.8 |

On that main, 2 columns' tops on each other still make 91 % of the logo style's area at 4 fills or more. At
0.4 mm the logo style keeps a quarter of that area, and the default style 59 % of its area at 3.25. Measured
before M13.59 with the prototype, 0.3 mm took a little more, 167.2 mm² at 4 fills where 0.4 mm left 182.5, but
bared fabric on 10 designs, and 0.6 mm left 308.5 mm². M13.59 fills more shapes whole and changed these totals
by less than 2 %. Bare fabric rose on 9 logo designs, by 2.61 mm² at most,
on the snap badge, whose count of gaps stayed 2. Its realistic preview shows its joins closed, and main's
navy showing through between 2 of its rings is gone.

One design's thickest spot rose. The traced pear, under the default style, sews 3.95 fills at its stem,
where 2 satin columns lie side by side, and sewed 3.86. Its area at 3.25 fills or more fell from 3.5 to 2.75
mm². On main that spot sews 4.38 fills before the cap, above the warning's limit. There the cap pulls 2 crowded
points in and takes 6.3 mm of doubled top stitches. With a column 0.4 mm under the other, the spot stays under 4 before the
cap, and the cap, which leaves a column's top stitches below the limit, takes 1.7 mm. The cap acts only
above 4, so a spot it used to lower to 3.86 can now rest at 3.95. That is an open point for a later step on
the cap. No design sews above 4 fills that sewed at 4 or under it on main.

**The message.** When a design ends with a spot at the limit or above it, and a shape digitizing made lays
thread there and has `auto_prefer` set to `satin`, as the logo style sets it, `SC-W0913`'s hint reads:

> Sew a test piece of it first. `stitch preview --style thickness` draws the thick places. The logo style
> sews more of this design as satin columns, which lie on each other there: `--style photo` fills more of
> it, which often sews thinner.

The hint is `SC-W0913`'s own, not a new code: the warning already names the place and what lies there. It
names the photo style, which sewed every design measured thinner. It doesn't name `auto_column_reach_mm`,
which is on by default.

**Shortened stitch ends.** Automatic digitizing pulls a column's crowded stitch ends in (`REQ-AUTO-071`,
`REQ-AUTO-085`), and M13.58 measures a rule that keeps every stitch full length unless a spot would sew
above 4 fills. Rule f takes 0.6 mm off a column's width along a join, and so a few crowded ends with it:
24,026 where main pulls in 24,448 under the logo style. It lowers the thickest spots where columns meet, which gives M13.58's rule more room there. d
pulled in far fewer ends, 16,529, because its stitches lie farther apart, but it showed as lighter,
striped columns on every preview. The drawn fixture's ring is a case for M13.58: its inner rail's ends are
pulled in today, and sewn full length they lay more thread at its thickest spot.

#### The cap below the limit

The cap aims at 3.25 fills (`auto_thick_cap_fills`) and the owner's limit is 4 (`SC-W0913`). Since M13.58 the cap
takes a satin column's points only where a spot would sew above 4: it pulls crowded points in, then takes points
out as its last resort ([smooth satin edges](#smooth-satin-edges)). The fixes of 2026-11-22 each left spots resting
just under 4 where main had them lower, and none above. M13.64 measured where designs rest between the cap and
the limit, and why, and prototyped 6 rules. The owner chose c and e, built in M13.64's second phase
([what was built](#what-was-built)).

**How it was measured.** A probe in the prototype wrote one row for each plan after the cap, from the plan
measured afresh. Each spot of 3.25 fills or more was split by layer, and the spot was given one cause, the first
that fits. The causes are a spot still above 4, a column's top where the spot was above 4 before the cap ("the cap
stopped at the limit"), a column's top under 4 all along, lettering, shapes sewn by their own settings, and fills
alone. The set is 67 designs under the default and the logo style. It holds the 18 drawings of the owner's review,
the repository's 30 SVG fixtures and 6 traced documents, 6 traced photos of the owner's, which stay outside the
repository, M13.60's corners, M13.62's wedges, M13.58's edges piece and the bends and turns drawn for the
Ink/Stitch comparison. The 5 TS-13 sheets were planned whole by `stitch testsheet` and as their digitized halves
by the engine, with the engine's 16 designs of `REQ-AUTO-073`, 18 sheets of traced letters and the 4 dogs with
details last (`req_auto_103`). The CLI ran at opt-level 1, as did the release-only dog cases. Numbers are on main
at `acdda98f`.

**Where designs rest, and why.** Under the default style the set has 224.5 mm² of spots at 3.25 fills or more.
64 % of it is a column's top under 4 all along, 10 % a column's top where the cap stopped at the limit, and 26 %
fills alone. Under the logo style it has 1,500.5 mm², of which 65 % is a column's top under 4 and 25 % a column's top where
the cap stopped at the limit. 7 % is still above 4, and 3 % is fills alone. The engine's set is 79 % and 21 % columns, the letters 72 % and 22 %
columns and 6 % above 4, the dogs 64 % and 16 % columns and 20 % fills. Lettering is 0.25 mm² on one design. So
columns hold 3 quarters of the area or more: the cap leaves them whole under 4. Fills alone are what the cap's own
kinds can't take without baring fabric. M13.63's rule for a fill's row ends over a line sewn before it acts there,
and they are counted apart here. Under the 2 styles, 15 plans of the set rest between 3.9 and 4 fills.

**The cap stops at the first spot it can't lower.** The pull-in and the last resort each work on the thickest spot
and stop when no point lowers it. Every other spot above 4 is then left as it is. On TS-13A the half set by hand
sews 5.31 fills, which the cap may not touch, and the whole sheet keeps 39.50 mm² at 4 fills or more where its
hand-set half has 39.25 alone. Going on to the next spot instead takes the whole sheet to 35.25. On the letters it
takes the 2 sheets above 4, at 4.44 and 4.18 fills, to 4.00, and under the logo style 3 of the 4 traced dogs from
4.09 to 4.16 fills to 4.00 or under, the fourth from 4.17 to 4.09. It moves nothing on a design whose thickest spot the cap lowers.

**What smooth edges cost.** A pulled-in point is a stitch end inside the column's edge, a second row where several
sit side by side. The pull-in was prototyped down to 3.75, 3.5 and 3.25 fills everywhere, each point moved by its
first share only below 4. Under the default style, on the 61 designs without the photos, the area at 3.25 fills or
more and the points pulled in were:

| Pull-in down to | Area at 3.25 or more (mm²) | Points pulled in (shown) | Logo style area | Logo style points |
| --- | --- | --- | --- | --- |
| 4, main | 133.0 | 24 (23) | 901.2 | 287 |
| 4, going on past a spot it can't lower | 133.0 | 24 (23) | 860.8 | 454 |
| 3.75 | 119.2 | 102 (95) | 715.2 | 1,122 |
| 3.5 | 88.0 | 255 (238) | 461.0 | 2,165 |
| 3.25 | 61.2 | 602 (571) | 301.0 | 3,478 |

Each square millimetre taken off moves 5.7 points from 4 to 3.75, 4.9 from 3.75 to 3.5 and 12.9 from 3.5 to 3.25
(4.6, 4.1 and 8.2 under the logo style). A point "shown" is one whose new end no later shape covers: 93 %. The
cost shows on the review's heart banner. Pulled in down to 3.5, 34 points along the banner's inside edge end a
quarter of the column short. They show as red teeth along the edge, the second row of ends that M13.58 took away,
for 15.2 to 11.8 mm² and a thickest spot of 3.85 to 3.84 fills. The lettered patch's M shows a notch, a pit 0.045
mm², where a point moved by its second share. `REQ-AUTO-085` limits only the first share.

**Knots at tight turns.** Where a column turns tightly, its inside crowds into a knot: a 5 mm line turning by 60°
sews 3.83 fills, a 3 mm band whose end hooks back 3.71 and the zigzag's cusp 3.73. A point there lies closer to its
rail's neighbour than half the spacing, 0.2 mm, which is where the rails' lengths differ by 2.5 times or more, the
outside being opened to 0.5 mm at the most (`REQ-AUTO-170`). Pulling in only such points, and points whose new end
a later shape covers, below 4 and down to the cap, the corner sews 3.09 fills, the hook 3.24 and the cusp 3.24.
The banner, the shield and the pear keep their edges. At 0.1 mm the hook stays at 3.27, and at 0.3 mm the banner
gets 4 points and the shield 2: gentle bends start there.

**The candidates.** Each was planned on every design of the set. The last column names each design whose thickest spot rose.

| Candidate | Default area | Points | Logo area | Engine's set | Letters (thickest) | Dogs, details last | Thickest spots that rose |
| --- | --- | --- | --- | --- | --- | --- | --- |
| main | 133.0 | 24 | 901.2 | 100.2 | 572.0 (4.44) | 73.0 | |
| a: pull-in down to 3.5 everywhere | 88.0 | 255 | 461.0 | 28.0 | 333.8 (3.98) | 45.5 | none, teeth on gentle bends |
| b: as a, down to 3.25, choosing the point that lowers every spot above the level most | 42.2 | 510 | 247.0 | 7.8 | 57.0 (4.16) | 18.5 | 3, up to 0.08 fills |
| c: knots and covered ends only, down to the cap | 114.2 | 120 | 594.5 | 56.8 | 373.5 (4.00) | 62.8 | none |
| d: fewer stitches into a knot as made, at 0.1 mm | 133.2 | 14 | 851.8 | 80.2 | 507.0 (4.18) | not run | 3, up to 0.61 fills |
| d2: M13.60's mitre at turns over 45° | 129.5 | 20 | 897.8 | not run | not run | not run | 1, 0.04 fills |
| e: going on past a spot it can't lower | 133.0 | 24 | 860.8 | 100.2 | 516.0 (4.00) | 73.0 | none |

All but d and d2 go on past a spot the cap can't lower. a, b and c hold their pull-in so that no spot above 4
gets thicker: without that hold, pulling in down to 3.25 took a letters sheet from 4.44 to 6.16 fills, and with
the hold on every move of the cap, not only on the pull-in's, the traced dogs rose from 4.16 to 6.40. Taken before
the cap's work above 4, the pull-in below it ran a letters sheet out of work. d sets `short_stitch_distance_mm` on
automatic columns, 0.1 and 0.167 mm, so that points closer than that move in as they are made. Its moved ends
crowd again a quarter of the way in: the 60° corner rose from 3.83 to 3.95 fills and a traced dog under the logo
style from 4.16 to 4.77. d2 is the Ink/Stitch comparison's advice (`notes/inkstitch-check-work`, section 2): sew a
sharp turn as 2 joined pieces. M13.60's mitre cuts only the corners of a line drawn straight, so it reaches the 60°
corner, 3.83 to 3.45 with 43 more stitches, and no curve, cusp or closed line: the hook and the zigzag keep their
knots. The pull-in at knots lowers the corner further, to 3.09, as one column with the same stitches. The last resort
taken down to 3.25 as well took 133.0 to 38.0 in the default style and adds little to the pull-in's 42.5: it
takes visible column points, and isn't proposed.

**What must not get worse.** Candidate c moves no point of the banner, the shield, the pear under the default
style or the review's mug. The engine's suites of smooth edges, column ends, points, traced
letters, columns, cover, one shape and small details pass, and `REQ-AUTO-172`'s bound holds at 204 points. What
fails is what records the change: `REQ-AUTO-073`'s list, whose badges fall from 3.99 to 3.98 fills, the lettered
patch from 3.95 to 3.86, TS-13C from 3.93 to 3.89 and TS-13D from 3.79 to 3.75. The release-only dog cases, run at
opt-level 1, keep every thickest spot or lower it, 3.91 to 3.77 on the dog on turf in 9 threads. Their recorded area at 3
fills falls on all 4, from 8,475 to 8,150 on the running dog in 9 threads, which leaves one sliver more. Bare fabric is unchanged on the engine's
sets. The 6 photos fall under the logo style from 4.67 to 4.36 fills on the goose and from 4.48 to 4.36 on the cat.
With all 67 designs, the default style's area falls from 158.5 to 139.5 mm² and the logo style's from 1,295.0 to
874.2, its area above 4 from 27.8 to 1.2. Plan times moved within the noise of a shared machine. With c the cap's
own measure agreed with the plan measured afresh on every design. With the
knot taken at 0.1 or 0.3 mm, or the pull-in down to 3.25 everywhere, one traced dog under the logo style ended
thicker than the cap's measure said, 4.35 against 4.02: an update of the measure during the pull-in misses
something there. The build re-measures after the pull-in below the limit, and keeps it only where no spot ends
thicker.

**The rule (c and e).** The cap goes on to the next spot above the limit when no point lowers the thickest
one (`REQ-AUTO-194`). Then, below the limit and down to the cap, it pulls in a column's crowded points at its
tight turns, closer than half the spacing to their rail's neighbour, and points whose new end a later shape
covers. Each moves by its column's first share only, and no spot above the limit gets thicker (`REQ-AUTO-195`).
Both come with a value of the existing setting `auto_short_stitches`, `knots`. M13.64 added the rule and its
fix as that value, and left `above_limit`, the columns of M13.58, the default until VectorCraft's export budget
had room, as the next paragraphs say. M13.73 made `knots` the default ([the default](#the-default-m1373)).
`crowded` gives the columns of before M13.58 (`REQ-AUTO-196`).

##### What was built

The cap runs its pull-in and its last resort as before, each stopping at the first spot where every point
fails to lower it. Where a column of its is sewn with `knots`, it then runs both again, going on past such spots. Main's first run is kept as it was so that a large letter sheet
doesn't run the last resort out of work, as the measuring found. Going on, they look only at the spots that
have a top stitch of their points' shapes near, from the stitches the cap already files by cells of a
millimetre for their cover. For a spot, the points looked at are those at either end of such a stitch. Among
them are all the points with a stitch within 1 mm of the spot that the cap looked at before, in the same
order. The spots
wait in order of their thread, thickest first. A spot whose thread changed goes back in its new place. Going
through every spot of the measure for each spot passed by, and every point for each spot, cost TS-13D, whose
hand-set half sews far above 4 fills, 25 times its plan's work. Then come the pull-ins below the limit, on the
columns sewn with `knots`, of points near a spot above the cap. A point is a knot when its rail's neighbour
lies closer than half the column's zigzag spacing, compared as lengths are, so a neighbour exactly 0.2 mm
away makes none. In a column with `closed_bends` on ([a line's corners](#a-lines-corners)) a knot is closer than two fifths of it, 0.16 mm, since
the outside keeps to 0.4 mm there and the rails' lengths then differ by the same 2.5 times. It is measured on the
plan's own points, and none is within 2 pairs of the column's ends, where the last pair can lie near the one before.
Without knots at all, corners above the cap with nothing under them rose from 13 to 25 of 285. Its new end is covered when a top stitch of another shape sewn later covers the first 0.1 mm
of its way back. The cap's measure is held during these pulls: no spot that a moved stitch lays thread in
ends thicker than the larger of what it was and the limit. The measure is kept up to date as above the limit,
with no second measure of the plan: the test sheets' work has no room for one. A first build measured the
plan afresh after the pulls and would undo them where that measure was thicker. On the engine's set and the
67 designs it found nothing to undo, and the cases of `REQ-AUTO-195` check the kept measure against the plan
measured afresh.

The pass costs work where it moves points, and the test sheets' exports in VectorCraft have little room: the gate
of `compat/vc-contract/tests/contract.rs` fails a sheet above 85 % of the instructions VectorCraft allows an
export, and TS-13A uses 84.8 % on main. So the cap was made cheaper where it already worked. The measure keeps
the thickest spot it found until a change takes thread from that spot or makes another as thick, so the cap's
checks of whether a spot is above a level no longer go through every spot after each change. A change only
tried, to see how much it would lower a spot, keeps that spot too. The cap finds its candidate points for each
zone in one pass over the plan, not one pass for each kind. Measured with callgrind at opt-level 1, with `knots`
on, TS-13A takes 3,219 million instructions where main takes 3,228, TS-13B 2,534 where main takes 2,566 and
TS-13E 1,582 where main takes 1,592. Every sheet sews byte for byte as before these changes. The 18 letter
sheets took 27 s where main took 29 s.

That held CI's native perf records, but not the gate: inside VectorCraft, compiled to WebAssembly, TS-13A's
export took 9,261 million of the 10,609 million instructions allowed with `knots` by default, 87.3 %, where it
takes 8,993 million on main. The native savings from keeping the thickest spot between changes were not there in
the WebAssembly build, whose instructions count differently, while the pull-in's own work was. That is
why the perf job passed and the gate failed. So `knots` stays a
value to set. `REQ-AUTO-194` alone by default failed the gate too: TS-13A's export took 9,127 million
instructions, 86.0 %, while natively at opt-level 1 it took 3,175 million where main takes 3,228. So the fix
comes with `knots` as well. With `above_limit`, the default, the cap runs only what main runs and sews byte
for byte as main, in 3,140 million instructions at opt-level 1 on TS-13A. Going on past spots costs TS-13A
about 35 million natively, 1.1 % of its work. The default flips to `knots` in a step of its own once a test
sheet has that room in VectorCraft's export budget. With `knots` TS-13A takes 87.3 % of it, and with
`REQ-AUTO-194` alone 86.0 %. It has to fall under 85 %, where main takes 84.8 %: from 87.3 %, about 2.7 % of
its work. M13.66's window on
the neighbours' overlaps gives about 1.2 % of that, and the rest has to come off the fills' stitches or off the
pull-in's own work in WebAssembly. The tables below measure the setting's effect: the set planned with `knots`.

Measured on the build, `a0d380b7` on main `acdda98f`, at opt-level 1, as the prototype was:

| Set | Main: mm² at 3.25 or more | Built | Prototype | Points pulled in, built (prototype) |
| --- | --- | --- | --- | --- |
| 67 designs, default style | 158.5 | 140.2 | 139.5 | 124 (137) |
| 67 designs, logo style | 1,295.0, 27.8 above 4 | 912.5, 1.2 above 4 | 874.2, 1.2 above 4 | 2,132 (2,298) |
| The engine's 16 designs | 100.2 | 58.2 | 56.8 | 189 (204) |
| 18 sheets of letters | 572.0, thickest 4.44 | 373.0, thickest 4.00 | 373.5 | 1,885 (1,956) |
| 4 dogs, details last | 73.0 | 63.8 | 62.8 | 55 (63) |

No design's thickest spot rose against main on any set, and the cap's own measure agreed with the plan
measured afresh on every design. The build pulls in fewer points than the prototype. The prototype
compared distances without slack, and it took a point whose neighbour lies 0.2 mm away, short by rounding
alone, as a knot. Run with a knot of 0.1999999 mm the prototype pulls none on the star fixture under the logo
style, where at 0.2 it pulls one. So the 2 badges keep 3.99 fills, where the prototype sewed 3.98, and the
anchor 3.93 where it sewed 3.91. The 60° corner sews 3.09 fills, the bends' hook 3.24 and the zigzag's cusp
3.24, as in the prototype. Of the 124 points pulled in under the default style, 91 end where no later shape
covers them, all of them at knots or above 4: 63 below the limit. On the heart banner, the shield and the mug
no point moves. The pear under the logo style has 2 points pulled in at knots, and M13.58's edges piece one,
as in the prototype.

**With each thread threaded once.** M13.63 merged while this step was built. Measured again on main `f08be379`,
with M13.63, at opt-level 1:

| Set | Main: mm² at 3.25 or more | Built |
| --- | --- | --- |
| 67 designs, default style | 161.8 | 136.5 |
| 67 designs, logo style | 1,152.2, 25.5 above 4 | 791.0, 1.0 above 4 |
| The engine's 16 designs | 100.2 | 58.2, 190 points pulled in |
| 18 sheets of letters | 572.0, thickest 4.44 | 348.8, thickest 4.00 |
| 4 dogs, details last | 66.2 | 51.2 |

No design's thickest spot rose. The thickness guard of M13.63 (`REQ-AUTO-189`) plans a design again with each
line after its fills when the order that threads each thread once sews above 4. It reads the thickest spot
from the cap's measure, which this step lowers. On main it plans the goose under both styles, the building and 3 traced dogs
under the logo style again, and keeps the first order for all of them. With `knots` the goose, the building
and the dog on turf in 9 threads keep it too. The dog on turf and the running dog in 6 threads now sew 3.99
fills with each line after its fills, at the limit or under it, where that order sewed above 4 on main.
So the guard keeps that order for them and says so with `SC-W0927`: they are threaded more times. With details last, the 2 dogs in 6 threads fall
back as on main, to 3.95 and 3.96 fills. The guard's cases pass as they stand.

M13.63 left 2 spots for this step, with details last and each thread threaded once: on the dog on turf in 6
threads, 4.07 fills where a white fill's rows end at a narrow end over another fill, a line and the base layer.
On the running dog in 6 threads, 4.18 fills where 4 fills meet at a point with the ends and locks of 3 running
lines. With `knots`, this step leaves both as they are: 4.066 and 4.176 fills. The pull-in and the last resort move only
satin columns' top points, and no such point lowers either spot.

**Open points.** Where a design still rests just under 4 after c, a column lies whole over a fill: TS-13A's strip
of 2.56 fills over 1.00 of fill and 0.25 of base sews 3.99, and the traced running dog 3.98. No point there is
crowded. Taking that column's points, or the fill's rows under it, shows, and is a step of its own.

##### The default (M13.73)

M13.72 made a fill's work cheaper and gave TS-13A's export room in VectorCraft's budget. M13.73 makes `knots`
the default and changes nothing else: neither the cap's rule nor the thread-once guard. Counted exactly in
VectorCraft's host, as M13.72 counts, TS-13A's export takes 73.35 % of the budget on main `4d2aee0f` and
75.63 % with `knots` by default: 8,024 million of the 10,609 million instructions allowed, where it took 7,782
million. TS-13B to TS-13E rise by 0.1 to 1.3 points, TS-13D most, and TS-13F not at all. The gate stays at 85 %.

Measured on main `4d2aee0f` at opt-level 1, `above_limit` against `knots`, 69 designs and 139 plans: the 18
drawings of the review set and the repository's 35 drawings and traced documents, the 4 traced dogs among them,
each under the default and the logo style, TS-13A to TS-13E whole, the 18 sheets of letters and the engine's
pictures. The fixture `wide` doesn't fit the hoop either way.

| Set | Designs | Thinner with `knots` | mm² at 3.25 or more | mm² at 4 or more | Threadings |
| --- | --- | --- | --- | --- | --- |
| Review drawings, default style | 18 | 3 | 58.8 to 54.2 | 0 to 0 | 63 to 63 |
| Review drawings, logo style | 18 | 2 | 76.0 to 65.2 | 0 to 0 | 63 to 63 |
| The repository's drawings, default style | 35 | 4 | 84.0 to 67.0 | 0 to 0 | 84 to 84 |
| The repository's drawings, logo style | 35 | 6 | 709.8 to 482.0 | 9.5 to 0 | 84 to 87 |
| Sheets of letters | 18 | 15 | 572.0 to 348.8 | 13.0 to 0 | 18 to 18 |
| The engine's pictures | 10 | 1 | 63.0 to 39.8 | 0 to 0 | 32 to 32 |
| TS-13A to TS-13E | 5 | 0 | 1,036.5 to 1,010.8 | 648.0 to 643.8 | 72 to 72 |

No design's thickest spot rose. Jumps went from 3,221 to 3,233 and stitches rose by 217 of 693,438. No plan
has a trim or a stitch under the machine's shortest either way. The 2 large letter sheets in sans bold lose
their thickness warning.

It costs threadings on 2 designs. Under the logo style, the 2 traced dog test pictures in 6 threads are threaded more times. The dog
on turf is threaded 7 times where it was threaded 6, and the running dog 8 times. Their thickest spots fall
from 4.21 and 4.32 fills to 3.99, and their jumps rise from 81 to 88 and from 65 to 70. Threaded once, with
`knots`, they still sew 4.21 and 4.08 fills. With each line after its fills they sew 3.99, under the limit, so the
guard of `REQ-AUTO-189` keeps that order and says so with `SC-W0927`, as the measure with M13.63 above found
with `knots` set. With `above_limit` both orders sewed above 4, and the first came back.

## Likeness

Each merge of automatic digitizing takes a jump thread or a thread change away: a speck (`REQ-AUTO-008`)
and a thin line (`REQ-AUTO-090`) sew as part of their neighbour. A merge can also take what makes a picture
read, such as an eye or a stripe. The rules go by geometry and can't tell an eye from noise. The
likeness measure checks afterwards what the geometry kept (`REQ-AUTO-093`,
`stitchcraft_testkit::fabric::likeness`).

### The measure

The trace is the design as drawn, before anything merges, painted as [the bare fabric](#covering-the-fabric)
paints it at 0.05 mm on a grid round the design alone. The stitches are painted on the same grid: each pixel
has the colour of the last top stitch whose thread, 0.4 mm wide, covers its centre. Underlay and travel
stitches lie under the top stitches, as locks do, and are left out.

1. A colour's parts are its pixels that touch at a side or a corner.
2. A part counts when it is as large as the smallest area sewn by default, 1 mm², and a disc a thread across
   fits in it. Smaller, it is a speck, which the rules merge or leave out, and no stitch of its own sews it
   narrower.
3. A part's core is its pixels that a disc a thread across, centred on them, fits in.
4. A pixel is shown when the stitches have its colour within half a thread of it.
5. A part is kept when half of its core or more is shown.
6. A colour's likeness is the share of its parts kept, and the picture's is the mean of its colours'.

A share of matching pixels is ruled by the large patches. An eye of 1.44 mm² on a field 20 mm wide is
0.36 % of the picture, and its loss moves that share by less than the stitches' edges move it. Each part
counts once, whatever its size, and so the eye's loss halves the likeness of that picture of 2 colours. Each
colour counts once too, so the few dark parts of a face weigh as much as a colour's many pieces of shading.
A change that keeps every part keeps the likeness, however it moves the stitches.

The core leaves out a strip half a thread wide along a part's edge, where its neighbours' rows end. A strand
1.4 mm wide that a running stitch sews along its middle shows its colour on 0.8 mm of its core's 1 mm, and is
kept. The parts of the traced dogs are shown on less than a fifth or more than three fifths of their cores, so
the line at a half moves no count.

A traced photo has hundreds of bits of texture smaller than 1 mm². Counted, they ruled the measure as the large
patches rule a share of pixels: 476 of a traced magnolia's 972 parts that a thread fits in are such bits.
Parts that digitizing merges as specks show when the smallest area is raised.

### The pictures measured

Measured on 2026-11-17, digitized as main sews them, and with `auto_fill_uneven` off, which sews thin lines
as lines as before M13.18 ([Neighbours](#neighbours)). The photos marked * are local and not in the
repository, since their licences are not its own.

| Picture | Kind | Parts | Kept | Likeness | With thin lines as lines |
|---|---|---:|---:|---:|---:|
| The pear | a photo of a fruit | 5 | 5 | 1.000 | 1.000 |
| The lettered patch | a drawing | 8 | 8 | 1.000 | 1.000 |
| TS-13A to TS-13E, digitized halves | drawings | 16, 31, 11, 14, 18 | all | 1.000 | 1.000 |
| The dog on turf, 6 threads | an animal photo | 97 | 75 | 0.814 | 0.993 |
| The dog on turf, 9 threads | an animal photo | 111 | 83 | 0.779 | 0.947 |
| The running dog, 6 threads | an animal photo | 77 | 66 | 0.898 | 0.970 |
| The running dog, 9 threads | an animal photo | 100 | 88 | 0.921 | 0.983 |
| A magnolia * | a flower photo | 496 | 233 | 0.480 | 0.981 |
| A coleus * | a leaf photo | 841 | 395 | 0.454 | 0.986 |
| A greylag goose * | a bird photo | 342 | 167 | 0.483 | 0.989 |
| A castle * | a building photo | 191 | 81 | 0.434 | 0.932 |

The dogs lose strands of fur and shading, and the dog on turf the pale strip above its nose. The magnolia
loses its thin twigs and the pale rims of its petals, and the shadows along its branches. Each is a thin line,
which merges into the patch beside it. With the smallest area raised to 3 mm², more parts merge as specks,
and the dogs keep 0.764, 0.631, 0.768 and 0.773.

### The limit

The pictures in the repository keep a likeness of 0.75 or more (`REQ-AUTO-094`), and each case records its
picture's number, so that any change that takes a part away shows. The limit is the lowest likeness of those
pictures, the dog on turf in 9 threads at 0.779, rounded down to a twentieth. The traced dogs and the pear set
it among photos, and the lettered patch and the test sheets' digitized halves among drawings.

Before M13.44 the local flowers, bird and building kept 0.43 to 0.48, under the limit. Thin lines are half
of their parts, and the rule of `REQ-AUTO-090` merged them all. With their thin lines sewn as lines they keep
0.93 to 0.99. Merging now keeps the picture's likeness ([Merging by likeness](#merging-by-likeness)).

The before and after sheet shows the share of detail lost, 1 less the likeness, in percent, from the same
function ([before and after sheet](before-after-sheet.md)).

### Merging by likeness

Thin lines merge only while the picture keeps `auto_min_likeness` of its likeness ([Neighbours](#neighbours),
`REQ-AUTO-095`, M13.44). The setting is 0.85 by default since M13.45. At 0 every line merges, as before the
rule.

It was merged at 0, off, because keeping lines can make a spot sew thicker far from any line. A line kept sews as
a running stitch, and the sewing order then puts the blocks of a colour in another order. A fill that sewed
first at a spot can then sew over others there. On one photo measured at 0.85 the thickest spot rose from 5.60
to 7.03 fills, at a place 3.6 mm or more from every line kept, where the block order had changed. Merging any
quarter of the lines kept there left 7.03 to 7.62 fills. Merging all of them put that spot back, and the
thickest spot moved to another place at 7.55. On another photo the thickest spot moved too, and the block
order changed there as well. Where a reorder piles thread can't be told from a line, so no rule about lines
prevents it, and planning twice to check costs a second plan. The answer is one cap on thickness at the end of
planning that every design meets, whatever its order (M13.35). With the cap merged, the owner turned the
setting on by default (M13.45). [Details last](#details-last) gives the numbers of both settings on.

The measurements below are evidence of what the rule does, at a bound of 0.85 and as each picture sews with
the setting off. No picture is the rule's goal. The photos marked * are local. Thickest is the thickest spot in fills, and the area is at 3 fills or
more, in mm².

| Picture | Likeness | Shapes as running stitches | Jump threads | Thickest | Area |
|---|---|---|---|---|---|
| The dog on turf, 6 threads | 0.814 → 0.856 | 3 → 6 | 57 → 60 | 4.69 → 4.57 | 141.50 → 136.00 |
| The dog on turf, 9 threads | 0.779 → 0.829 | 4 → 8 | 58 → 62 | 4.80, the same | 153.25 → 153.50 |
| The running dogs, 6 and 9 threads | 0.898 and 0.921 | 1 and 3 | 49 and 64 | 4.62 and 5.63 | 130.50 and 187.50 |
| The pear, the lettered patch, TS-13A to TS-13E | 1.000 | no change | no change | no change | no change |
| A magnolia * | 0.480 → 0.849 | 32 → 199 | 155 → 313 | 5.54 → 5.68 | 462.75 → 545.75 |
| A coleus * | 0.454 → 0.841 | 30 → 304 | 237 → 473 | 10.46 → 7.39 | 894.50 → 1,004.75 |
| A greylag goose * | 0.483 → 0.820 | 21 → 98 | 95 → 170 | 5.60 → 7.03 | 499.50 → 517.75 |
| A castle * | 0.434 → 0.779 | 3 → 64 | 54 → 104 | 5.88 → 5.75 | 225.75 → 267.00 |

The running dogs and the drawings sew as on main, and the dogs on turf keep 3 and 4 lines. Their strands of
fur lie among many pieces of their colours, so each is a small share of its colour. The flowers' twigs, the
shadows along their branches and the pale rims of their petals are most of what their colours have there,
and they sew as lines: the photos keep 0.78 to 0.85, where they kept 0.43 to 0.48. That costs them 50 to 236
jump threads more. The goose's thickest spot rises by 1.43 fills and the magnolia's by 0.14, and the coleus's
falls by 3.07.

Merging counts only what it loses itself. The measure also counts the parts that specks and stitches astray
lose. It also counts as parts some lines that are too narrow for a disc a thread across as merging measures
them on their outlines, but not on the measure's grid. So a
picture keeps less than the bound: at a bound of 0.8 the goose kept 0.782 and the castle 0.728, under the
limit. With no line merged that is a part, the castle keeps 0.918. A bound of 0.85 kept every picture
measured at 0.75 or more, so 0.85 is the value to raise it to.

2 other ways were measured and not taken. Counted colour by colour, each colour keeping 0.75 of its parts,
merging kept more lines on the dogs, 6 and 8 on the dogs on turf, which left them 5 and 7 jump threads more,
and the running dog in 6 threads 0.39 fills thicker. Counted over the picture, a colour with many pieces gives
up its lines for a colour with few. The other way merged first the lines closest in colour (CIEDE2000) to the
area each would go into. At 0.8 the magnolia kept 0.802 and the coleus 0.793 so, the same as with the cheapest
first, with 30 and 71 jump threads more. It moved what is lost
from dark lines on dark patches to the pale rims of petals on pink ones.

## Sewing order

Automatic elements sew in an order StitchCraft chooses (`stitchcraft_engine::auto::neighbours::order`,
M13.3). The order is chosen after specks are merged, so that a speck merged into an area is no element of
its own, and before areas reach under their neighbours, which follows it. VectorCraft's Auto Grouping
draws each shape together with the shapes inside it. Sewn in paint order, a picture traced with it changes
thread at nearly every shape, and each change is a stop to rethread a home machine. The order comes from 6
rules.

1. **What overlaps keeps its paint order** (`REQ-AUTO-010`). Of 2 shapes whose paint overlaps, the lower
   sews first, or it would cover the upper one. Paint order is the design's, with each area digitized whole
   moved back before its details ([Neighbours](#neighbours)). An area paints the region it sews once the
   layers are flattened, and a satin column the area between its rails as they are sewn. Lines paint the
   areas their strokes paint as drawn, and a part's line or column the part. Shapes that only meet, as
   abutting paths do, may sew in either order. Rounding leaves a sliver no wider than twice the shapes'
   tolerance between edges drawn as one, and shapes overlap only where their overlap is wider. Where 2 lines
   0.1 mm wide cross, they overlap.
2. **A line after the fill it borders.** A line that touches a fill without overlapping it sews after the
   fill and covers its edge. Its running stitch is as wide as its thread. It can't reach under the fill, and a
   fill sewn after it lays the ends of its rows on it. Rule 1 comes first. A line that rule 1 already sews
   before the fill, through the shapes it overlaps, keeps its place. M13.63 plans that it gives way where it
   costs a threading ([each thread threaded once](#each-thread-threaded-once)).
3. **The fewest thread changes** (`REQ-AUTO-037`, M13.22). Within rules 1 and 2 the elements sew in
   batches of one thread. Once a thread is sewing, every element of it that is free to sew does, and those
   they free: an element is free when every element that must sew before it has. Sewing more of a thread
   now never costs a change later, so an order is a row of batches, and the row that changes thread least
   is searched for. The base layer sews before the first automatic element, so its thread is sewing when
   that element's run starts. Threads are the same when their colours are, as plan assembly
   counts thread changes. A PES file gives different colours different palette entries while they last
   (`REQ-THREAD-002`), so 2 colours are one thread to the machine only past the palette's 64 entries. An
   element sewn in several threads (M10.5), as a tartan fill is and a gradient fill will be, moves as one.
   Its colours stay together, in the order its generator sews them. It is a batch of its own, which costs a
   change unless the thread it starts in is sewing. The batch of the thread it ends in follows it
   (`REQ-AUTO-024`). Its threads are read before it is generated, from its shape and settings.
4. **A satin column after the fill it borders, where that costs no thread change.** A satin column that
   automatic digitizing made covers the fill's edge when it sews after the fill. Sewn first, it reaches
   its overlap under the fill ([Neighbours](#neighbours)), so the fabric is covered either way. Of the
   rows with the fewest changes, the search takes the one in which fewer columns sew before a fill they
   border. The column then waits for a later batch of its thread when the row has one after the fill.
   Satin columns with settings go by rule 2.
5. **Details last, where that costs no thread change** (`REQ-AUTO-096` to `REQ-AUTO-098`, M13.40),
   when the design turns `auto_details_last` on. An eye, a nose or a mark on a patch sews after the shapes round it, so that no fill's rows lie over it
   ([Details last](#details-last)). Of the rows with the fewest changes, the search takes the one in which
   fewer details sew before a shape round them, as it does for rule 4, and a detail waits for a later
   batch of its thread when the row has one. A line or a column round a detail goes by rules 2 and 4.
6. **The nearest next.** Of the free elements of a batch, the next is the one whose box lies nearest
   the box of the element sewn last. On a tie it is the one whose box's centre lies nearest, and then the
   one drawn first. Each element then starts and ends at its points nearest its neighbours
   (`REQ-GEN-003`). The lines of a stroke of several subpaths are elements of their own here, and their
   tour is weighed against the order they were drawn in ([a shape's lines](#a-shapes-lines)). The photo style
   orders the whole batch together ([a photo's turns ordered whole](#a-photos-turns-ordered-whole)).

**The search** (`stitchcraft_engine::auto::neighbours::order::fewest`). Finding the fewest thread changes
under rules of what sews before what is hard in general, and a design has few threads. The search keeps
rows of batches as far as they go, each with the elements it has sewn and the thread it leaves sewing. It
goes on from the row with the fewest changes so far and still needed, one for each thread that has
elements left. Its first whole row then has the fewest changes of any order. Of 2 rows that sew the same
elements and leave the same thread sewing, it keeps the one with fewer changes, then the one with fewer
columns before their fills, then the one found first. It tries the threads of the free elements in paint
order. A design then sews the same on every run. Each run of elements that nothing moves across is searched
on its own, and starts in the thread the run before it left. Where elements with settings of a run sew
before its first automatic element, the base layer sews between them and it, which the search doesn't
count. `order/fewest/tests.rs` compares the search with every order of 300 small runs drawn at random.

`tests/auto_order.rs` checks rules 1 to 4 together on random designs of squares and lines, wherever the
shapes fall.

Elements with settings keep their order among themselves, and automatic elements move round them within
the rules. The parts of one line of a shape sewn as several elements, such as a column and its legs at a
mitre, keep their order too. The part with a trim or a stop after the shape sews after its other parts, so
that the trim still comes after the whole shape. `--sort-colours` lets the elements
with settings move as well (`REQ-AUTO-011`), whether or not `--auto` is given. It is for a design drawn in
an order that suits drawing it rather than sewing it. The switch is the command line's. VectorCraft's
exporters order the automatic elements when their `auto` option is on, and sew the elements with settings
as drawn.
An element with a stop after it keeps its place: the elements drawn before it sew before it, and those
drawn after it after it. A user sets a stop for a reason, such as placing appliqué fabric, and it comes
where it was drawn. `SC-I0907` says when the order isn't paint order, with the thread changes of each, those
inside the elements sewn in several threads among them.
M10's routing tools don't start from this order. They route satin columns and running stitches drawn by
hand as Ink/Stitch's tools route them, and write the route into the document ([routing tools](routing.md#order)).
Each element that automatic digitizing makes sews its underlay just before its own top stitches. The
rules leave `underlays_first` off ([ADR-0018](adr/0018-underlays-first-is-a-setting-of-each-element.md)).

Shapes are near when their boxes come within twice the shapes' tolerance of each other. An automatic area's
box is round its region, and a narrow part's line's round the part. Any other shape's box is round its
path's points, grown for a stroke by half its width times √(L² + 1) for a miter limit L. That holds the
corners of a miter clipped at its limit, as a satin column's rails clip it. Other strokes grow by half their
width times √2, which holds a square cap's corners. Rule 4 measures with the same boxes. The order finds a
shape's paint only when the shape is near an element that moves.

**Work** (`REQ-AUTO-012`). Each element has the work budget to itself to find how it lies beside the
shapes drawn after it. It costs a unit for each of them, and the work of those near it. One that needs
more keeps its place in paint order as an element with a stop after it does: nothing moves across it.
An element after it that one before it frees still waits its turn after it, and each element sews once. A
shape whose paint can't be found within the budget keeps its place beside the shapes near it. Finding the
rows of batches has the budget once for the whole design. It costs a unit for each element looked at and
1,000 for each row kept. The default budget keeps 500,000 rows at most. From the run that needs more
on, the elements sew as they did before M13.22. Each thread sews while an element of it is free, then the
thread of the first free element in paint order, and every satin column sews after the fills it borders.
Placing the elements has the budget once more, and costs a unit for each free element looked at each time
an element is placed. An order that needs more sews the elements not placed by then in paint order, after
the others.
`SC-I0907` says each. `SC-I0904` says it of a satin column instead, whose area the areas sewn before it
then don't reach under either. A fill's generator needs the work of its region too, and says it of a fill
(`SC-E0004`).

**Measured.** The test pictures, sewn as drawn and digitized as [Neighbours](#neighbours) sews them.

| Test picture | Thread changes as drawn | Digitized | Jumps as drawn | Digitized |
|---|---|---|---|---|
| Stripes, 3 abutting | 2 | 2 | 3 | 3 |
| Badge, abutting | 2 | 2 | 3 | 3 |
| Badge, stacked | 2 | 2 | 3 | 3 |
| Badges in a row, abutting | 8 | 2 | 9 | 7 |
| Badges in a row, stacked | 8 | 2 | 9 | 7 |

The stripes and the badge on its own have one shape of each colour, which no order sews with fewer
changes, and digitizing keeps their order. The row of 3 badges, each 30 mm across, is drawn badge by badge,
as Auto Grouping draws it. It changes thread 8 times as drawn. Digitized, each thread sews its 3 shapes one
after another, and the row changes thread twice. Its red discs touch, and the needle sews on from one to
the next without a jump. The row jumps 7 times instead of 9. `tests/auto_pictures.rs` keeps the numbers
from falling back.

**Measured on the traced dogs** (M13.22). The fewest thread changes that any order has under each rule,
found by an exact search outside the engine, beside what the dogs sewed and sew:

| Traced dog | Sewn before M13.22 | Rule 1 alone | Rules 1 and 2 | Every column after its fill too | Sewn |
|---|---:|---:|---:|---:|---:|
| On turf, 6 threads | 12 | 5 | 8 | 8 | 8 |
| On turf, 9 threads | 22 | 8 | 12 | 13 | 12 |
| Running, 6 threads | 16 | 5 | 8 | 9 | 8 |
| Running, 9 threads | 28 | 8 | 12 | 14 | 12 |

Rule 1 costs the dogs nothing: with it alone each thread sews once, which is 5 changes in 6 threads and 8
in 9. Rule 2 costs 3 or 4 changes. A dark line of fur sews after the lighter fills it borders, and the
dark fills under those sew before them. The dark thread then sews twice. Every column after its fill would
cost up to 2 more, which rule 4 saves. Taking each thread while it lasted, as the order did before, cost 4
to 16 changes more than the rules need. With the running lines free to sew before the fills beside them,
the dogs change thread 5 and 8 times, but lay 29 stitches astray where M13.21 laid 21, and leave 4
slivers where it left 2: a fill sewn after a line ends its rows on the line. So rule 2 stays a rule.
A trace drawn colour by colour changes thread less in paint order than as sewn, 5, 9, 7 and 12 times on
the dogs, because its lines then sew before the fills beside them.

Fewer thread changes leave more jump threads. The machine cuts the thread at a change and not at a jump,
so a thread that sews once jumps where it changed before. With M13.22's order the dogs jumped 84, 91, 79 and
108 times, where they jumped 82, 94, 81 and 112 times, and left 77, 78, 70 and 95 jump threads to cut by
hand, where they left 71, 73, 64 and 84. Later steps moved these counts, and `tests/auto_photos.rs` records
each step's: since M13.48 the dogs leave 60, 62, 49 and 64 jump threads, with the runs under the shapes sewn
later (M13.17, [runs in place of jumps](#runs-in-place-of-jumps)). The traced pear and the test pictures change thread once for each thread after
the first, as they did. The digitized halves of the TS-13 sheets change thread 2, 4, 4 and 6 times, where
they changed 5, 4, 5 and 8 times. TS-13B's black sews twice: its base layer and letters first, and the
lines of its windows after the fills they border. The search keeps 87 to 3,584 rows of batches on the
dogs, and 12,313 on a traced plant of 972 elements, of the 500,000 the default budget allows.

**What shows** (`REQ-AUTO-025`, `REQ-AUTO-026`). Digitized, a picture's stitches should cover the fabric
wherever it has a colour, and lay thread only where it has that thread's colour.
`stitchcraft_testkit::fabric` measures both on any design and its plan, a photo traced into shapes as well
as a test picture. It paints the picture on a grid of 0.05 mm as a viewer paints it, each place in the
colour of the last shape drawn over it, the background left out but where it shows inside the picture. Bare fabric is the part of the
picture's colours that the top stitches leave uncovered, each stitch's thread 0.4 mm wide, opened with a
disc as wide as the thread: a sliver narrower than a thread beside a running stitch closes as the thread
spreads. A patch of 1 mm² or more, the smallest area that digitizing sews, fails. A top stitch is astray
where it shows on another colour or on bare fabric for 1 mm or more, past the 0.4 mm of pull
compensation. The overlap lies under a shape sewn later, which covers it. An underlay or travel stitch is astray wherever it shows, and any stitch astray
fails. The moves sewn on from one element to the next (`REQ-ASM-002`) and the jump threads that the PE800
leaves are counted apart.

| Test picture, digitized | Largest bare patch | Longest stretch astray | Moves astray | Jump threads |
|---|---:|---:|---:|---:|
| Stripes, 3 abutting | 0 | 0.10 mm | 0 | 0 |
| Badge, abutting or stacked | 0 | 0.35 mm | 0 | 0 |
| Badges in a row, abutting or stacked | 0 | 0.40 mm | 0 | 4 |
| Emblem, abutting or stacked | 0 | 0.35 mm | 0 | 2 |
| Button, abutting or stacked | 0 | 0.40 mm | 6 | 0 |
| Traced pear | 0 | 0.44 mm | 0 | 2 |

The button's 7 dots sewed on from one to the next, each move 2.7 mm long across its yellow. Since M13.98 those 6
moves are jumps ([runs in place of jumps](#runs-in-place-of-jumps)). The pear leaves 2
jump threads, where it left 4: the narrow ends of its olive and dark olive bands are uneven, and sew as
fills with their bands (M13.21). `tests/auto_fabric.rs` keeps the moves and the jump threads as measured.
The traced dogs don't leave a bare patch. They showed 3, 5, 3 and 9 moves and left 60, 62, 49 and 64 jump threads with
M13.48. Since M13.155 they show none and leave 44, 50, 33 and 46, as `tests/auto_photos.rs` records them.

The owner's dog, traced from her 2 photos in 6 and in 9 threads (M13.15, `docs/fixtures/README.md` › The
traced dogs), lays no stitch astray since M13.137, and the case in `tests/auto_photos.rs` fails on any. With
M13.46 there were 12, and 9 before M13.137. They were rows of fills and stitches of outlines that reached past
the edge of a thin, ragged shape and showed beside it. Before M13.21 the dogs laid 7 stitches astray. 2 of
them were satin stitches 7.89 and 4.72 mm long that fanned across a shape biting into their column, and
M13.21, which fills where columns sewed, removed those. The dogs' moves astray are moves from one element to
the next, as the button's are. Their jump threads are those that no later shape covers: each
thread sews its shapes one after another, and the PE800 cuts no jump. Each dog takes
too long to digitize and measure in the tests' debug build, so CI's `perf` job runs these cases in the
release build ([conformance](conformance.md#cases-in-the-release-build)). The pieces of the dogs that
showed fabric before the rules above, the paw of the dog on turf and the running dog's ear, are cases of
`tests/auto_fabric.rs` too.

### A photo's turns ordered whole

The nearest next is a guess made one shape at a time. The last shapes of a thread's turn are then those left
over, far apart, and each leaves a thread to cut by hand. A traced photo has 50 shapes in a turn. With
`auto_tour`, which the photo style turns on, rule 6 orders each turn whole (`REQ-AUTO-240`, M13.108,
`stitchcraft_engine::auto::neighbours::order::tour`). A turn is a batch of rule 3. Its shapes stay in it, and
rules 1 to 5 hold as before.

<!-- shot: auto-photo-order -->
**the nearest shape next, as before**

![46 navy pebbles scattered on sand, with 3 rust-red leaves over some of the ways between them, as they sew. Navy threads join the pebbles. With the nearest shape next, long threads cross the picture from the pebbles left for last, and 2 run over others. Ordered together, the threads go round from each pebble to one beside it, and the long ones are gone. 2 red threads between the leaves are the same in both., the nearest shape next, as before](../images/generated/auto-photo-order-1.png)

**each thread's shapes ordered together, the photo style**

![46 navy pebbles scattered on sand, with 3 rust-red leaves over some of the ways between them, as they sew. Navy threads join the pebbles. With the nearest shape next, long threads cross the picture from the pebbles left for last, and 2 run over others. Ordered together, the threads go round from each pebble to one beside it, and the long ones are gone. 2 red threads between the leaves are the same in both., each thread's shapes ordered together, the photo style](../images/generated/auto-photo-order-2.png)
<!-- /shot -->

**What a move costs.** Between every 2 fills of the turn the gap is measured from outline to outline. The
nearest next goes by boxes, and the box of a crescent holds shapes far from it. A thread that shows for 4.5 mm
or more costs 100 mm on top of its length, so the fewest of those come first. One that shows for more than
1 mm costs 15 mm, and one that a later turn covers only its length and its locks.

**Runs under later shapes** (`REQ-AUTO-241`). Planning sews a run in place of a jump where later stitches
cover the way ([runs in place of jumps](#runs-in-place-of-jumps)). The order now knows those ways before any
stitch is made. It paints the shapes of every turn on a grid of 0.4 mm, and finds the shortest hidden way from
each fill to each other. A fill ends at its point nearest the next shape, which may be another than the one
the run leaves from. So the fill is told to end there, and the next to start where the run comes out. A start
or an end that a person drew stands.

**The search.** It starts from the nearest next and from up to 8 greedy orders. It moves up to 3 shapes at a
time and turns stretches round while that is cheaper, and shakes the best order 40 times. On 480 small turns
drawn at random it finds the best of all orders each time (`order/tour/search/tests.rs`).

**Turns that stay.** A turn keeps the nearest next when the new order would leave more threads that show, and
when it holds a line, a column or a shape with settings. When the search needs more work than the budget
allows, every turn does, and `SC-I0907` says so.

**A neck crossed too often** (`REQ-AUTO-242`, `stitchcraft_engine::pipeline`'s `calm`). Where 2 parts of an
area meet in a neck, the needle goes through it each time it changes sides. How often depends on where the fill
starts and ends, and the cap can't take such a way without cutting the thread. So a fill that alone lays more
than 3.25 fills on a spot is sewn again from other starts to other ends. At most 20 ways are tried, and the least
thick is kept.

**Planned again** (`REQ-AUTO-243`, `stitchcraft_engine::pipeline`'s `again`). A design that sews a spot above 3.75 fills
is planned again up to 6 times. The fills on its thickest spot are first sewn the least thick way. Then areas reach less
near its thick spots. The least thick plan is kept. The order of the threads and the shapes stays as it is, and is found
once. A fill that nothing changed for keeps its stitches, wherever the needle now comes from. An expanded design has the
order first chosen, and none of what planning does about its thickness.

**The aim** (`REQ-AUTO-248`). The warning comes at 4 fills, and a plan again aims a quarter of a fill lower. The measure
reads a square millimetre at places half a millimetre apart, and between 2 of them a spot sews more than either says.
Read at places 0.1 mm apart, 363 plans of photos sew 0.22 fills more in the median, and 0.65 at the most.

**Reaching less near a thick spot** (`REQ-AUTO-244`, `under::near`). Shapes about as thin as the overlap, side by
side, each lie whole under the next. Every order stacks them. So near each thick spot the areas lie half as far under the
others, then a quarter, and at last they only meet. Away from the spots each stays as the first plan had it.

**Asked again.** A large fill crosses itself wherever its parts meet, and a change near one spot moves those places. So a
plan again leaves new thick spots. They are near ones too from then on, and up to 3 plans go on with no reach near all of
them. `SC-I0904` says how far the areas of the plan kept still reach there.

**A large design** (`REQ-AUTO-245`). A plan again costs as much as the design has stitches. One of more than 60,000 that
sews 4 fills or less is planned again no more than twice.

A spot is read in a square of 1 mm, and thread in it comes from edges up to an overlap outside it. So near is 1.5 mm
to each side of the spot's middle. Everywhere else an area reaches as far as ever.

<!-- shot: auto-thin-strips -->
**each strip lying its whole overlap under the next**

![How thick a curved stack of thin strips sews, like the lid of an eye in a traced photo, as heat maps on white. Grey is under 2 fills of thread, yellow 2 or more and orange 4 or more. With every strip lying its whole overlap under the next, the stack is yellow with 2 orange spots, one at its left end and one near its middle. Lying half as far near them, the middle is yellow alone, and there are small orange spots at both ends, the right one new. Where the strips only meet near all of those, no spot is orange, and the middle of the stack is mostly grey., each strip lying its whole overlap under the next](../images/generated/auto-thin-strips-1.png)

**half as far near the thick spots, which leaves others**

![How thick a curved stack of thin strips sews, like the lid of an eye in a traced photo, as heat maps on white. Grey is under 2 fills of thread, yellow 2 or more and orange 4 or more. With every strip lying its whole overlap under the next, the stack is yellow with 2 orange spots, one at its left end and one near its middle. Lying half as far near them, the middle is yellow alone, and there are small orange spots at both ends, the right one new. Where the strips only meet near all of those, no spot is orange, and the middle of the stack is mostly grey., half as far near the thick spots, which leaves others](../images/generated/auto-thin-strips-2.png)

**only meeting near all of them, as the photo style plans it**

![How thick a curved stack of thin strips sews, like the lid of an eye in a traced photo, as heat maps on white. Grey is under 2 fills of thread, yellow 2 or more and orange 4 or more. With every strip lying its whole overlap under the next, the stack is yellow with 2 orange spots, one at its left end and one near its middle. Lying half as far near them, the middle is yellow alone, and there are small orange spots at both ends, the right one new. Where the strips only meet near all of those, no spot is orange, and the middle of the stack is mostly grey., only meeting near all of them, as the photo style plans it](../images/generated/auto-thin-strips-3.png)
<!-- /shot -->

**Measured** (2026-12-25, 121 photos at 3 sizes each, 363 plans in 8 threads, the photo style). Above 4 fills sewed 6 at
the limit, up to 4.5, with the order given up first and 3 plans again above 40,000 stitches. None does now, and the most
is 3.9. The cloth above 4 fills, read finely, went from 36.3 to 3.5 mm² in all. Threads to cut and thread changes stay,
and the faces and eyes looked at are as they were. 188 plans start under 3.75 fills and sew stitch for stitch as before.

The overlap covers what the thread pulls in at an edge, so giving it up could show cloth. 2 measures disagreed on
that. Each shape of 5 of the photos was drawn in by 0.3 mm on every side, and gaps up to 0.6 mm wide opened.
Drawn in along the rows alone, 1 photo still opened 2 gaps, 0.47 mm wide. So by the shapes the rule failed. But
shapes don't show the thread that lies there already. So the stitches themselves were drawn, as thread 0.4 mm wide
with each row's end pulled in by 0.3 mm. On the 7 photos the cloth that shows grew by 0.009 % of the picture at the
most. On 6 of them no new patch is wider than 0.23 mm. The seventh has one 0.34 mm wide, narrower than a thread. It
comes from the order. The first plan has the same order, and against it nothing opens wider than 0.10 mm. A
[sew-out](../plan/machine-testing.md) decides.

Letting the shapes on the thickest spot reach less along their whole edge cured as many photos. It opened gaps on up to 2.4 %
of the picture by the first measure, 0.2 % for this rule, so it isn't done.

**Photos only.** On 76 logos, patches, texts and older photos the order gained few threads on the flat
designs. On 3 of them it sewed the letters of 2 lines to and fro between the lines with as many threads, which
looked worse. The logo style and a design without a style keep the nearest next.

**Measured** (2026-12-23, 73 traced photos in the photo style, `auto_tour` off and on). A loose thread is a
jump of 5 mm or more, stops and thread changes apart.

| Photos | Loose threads | Their length, m | Above 4 fills |
|---|---|---|---|
| 28 of pets | 567 → 340 | 8.8 → 4.0 | 3 → 1 |
| 25 with much texture | 686 → 424 | 10.5 → 4.9 | 0 → 0 |
| 20 others | 476 → 295 | 7.2 → 3.4 | 2 → 0 |
| all 73 | 1,729 → 1,059 | 26.5 → 12.3 | 5 → 1 |

71 photos have fewer loose threads and none has more, with the same 583 thread changes. The one photo above 4
fills falls from 5.0 to 4.5. Its trace lays 5 strips about 1 mm high along the top edge, and each reaches 1 mm
under the next. No order thins that, and it is a step of its own (M13.109). Planning takes 1.12 times the
processor time over the 73, 1.08 at the median, and more than 1.5 times on 2 of those planned again.

### Each thread threaded once

The owner's machine has one needle, and each change of thread is a rethread by hand. Of the traced dogs she
wrote on 2026-11-22 that each colour should be sewn in one go, "this is also because of depth: on a sewing, a
shade is all one depth". In her answers she added "Please expect 1 color is one rethreading, so 9 layers would
be 9 rethreads". So a design of N threads should be threaded N times. All of one shade then sews together,
with N − 1 changes. M13.63 measured where the extra threadings come from and
what sewing each thread once costs. How thick a design sews is still her first concern (the limit of 4 fills,
`SC-W0913`), and a rule must hold on every design of the varied set.

#### The extra threadings today

The set has 77 designs: the 18 review drawings, the repository's 30 SVG fixtures and its traced round patch,
the 9 test pictures, the traced pear, the lettered patch, the digitized halves of TS-13A to TS-13E, the 4 traced
dogs and 8 traced photos kept locally, 2 of them traced in 9 and 12 threads. The TS-13 sheets as a whole are
left out: their drawn halves have settings and sew in paint order. A design is threaded once for each run of
colour blocks in its plan. Where it is threaded more often than it has threads, the order's rules are read as a
graph of threads, with an arrow from one thread to another wherever an element of the first must sew before
an element of the second. An order threads each thread once exactly when that graph has no loop, and each loop
names the shapes that close it.

| Design | Threads | Threaded | By rule 2 and the search | By the base layer | By shapes drawn under and over |
|---|---:|---:|---:|---:|---:|
| Dog on turf, 6 threads | 6 | 9 | 3 | 0 | 0 |
| Dog on turf, 9 threads | 9 | 13 | 4 | 0 | 0 |
| Running dog, 6 threads | 6 | 9 | 3 | 0 | 0 |
| Running dog, 9 threads | 9 | 12 | 3 | 0 | 0 |
| A traced bird | 6 | 11 | 5 | 0 | 0 |
| A traced building | 6 | 10 | 3 | 0 | 1 |
| A traced cat | 6 | 9 | 2 | 0 | 1 |
| A traced coleus leaf, 9 threads | 9 | 47 | 37 | 0 | 1 |
| A traced magnolia, 12 threads | 12 | 48 | 36 | 0 | 0 |
| TS-13B, digitized half | 4 | 5 | 1 | 0 | 0 |
| The flower of the review set | 4 | 5 | 0 | 1 | 0 |
| The house of the review set | 4 | 6 | 0 | 0 | 2 |

The other 65 designs thread each thread once. Of the 103 threadings beyond one a thread, 97 come from rule 2,
[a line after the fill it borders](#sewing-order). A dark line of fur borders a lighter fill that lies on a
dark fill. The dark fill sews before the light fill and the line after it, and the dark thread is threaded twice. In the traced photos lines of
each shade border fills of the others, and rule 2 alone makes loops through up to 6 threads. On the coleus
and the magnolia traced in 9 and 12 threads the search for the fewest changes ran out of work after 204,000 and
312,000 rows, and the order fell back to sewing each thread while it lasts: 47 and 48 threadings.

One threading comes from the base layer. It sews in the thread of the largest area, before every automatic
element. The flower's pink head lies over its green stem, so pink can't sew first: the base layer sews pink,
then the stem green, then the head pink again.

5 come from shapes truly drawn under and over another shade, in 4 designs of the 77: the house, and 3 traced
photos. The house's red chimney has a brown outline, and the red roof is drawn over the chimney's foot and its
outline, with a brown outline of its own. Red lies under brown at the chimney and over it at the roof. In the
building a dark fill digitized whole lies under a grey part's line, and a grey fill digitized whole under a
dark part's line elsewhere. None of the dogs, the pear, the test pictures, the fixtures or the other 17 drawings
has a shade under and over another.

Each element of the set sews in one thread. The underlay of each element sews in its own thread just before
its top stitches, so it doesn't add a threading. No search ran out on the other 75
designs.

#### The candidates, measured

Each candidate was prototyped and the set planned with it, in the tests' build at opt-level 1. The fabric is
measured as the dogs' cases measure it (`stitchcraft_testkit::fabric`), on the 69 designs that are planned
quickly enough. The 2 photos traced in 9 and 12 threads are left out of the totals and named apart. (b) and
(c) were measured with a first form of (d), whose base layer took the first thread of the free search.

| On 75 designs | Today | (a) Rule 2 gives way | (a) and (d) the base layer | (a) and (b) a fill ends short | (a) and (c) the lower shape is cut |
|---|---:|---:|---:|---:|---:|
| Threading each thread once | 65 | 71 | 72 | 72 | 75 |
| Threadings beyond one a thread | 29 | 5 | 4 | 4 | 0 |
| Jump threads to cut | 435 | 412 | 418 | 435 | 420 |
| Stitches astray | 1,638 | 1,618 | 1,641 | 1,635 | 1,630 |
| Slivers | 2 | 3 | 3 | 5 | 3 |
| Area above the cap, mm² | 272.8 | 277.0 | 271.5 | 245.0 | 270.5 |
| Designs newly above 4 fills | none | 1 | 1 | 1 | 2 |
| Rows the order's search keeps | 2,990 | 1,360 | 1,220 | 2,496 | 2,373 |

- **(a) Rule 2 gives way, as rules 4 and 5 do.** A line sews after the fill it borders where that costs no
  threading, and otherwise with its thread. Of the orders with the fewest threadings the search takes the one
  with the most lines after their fills, as it does for columns. The dogs are threaded once a thread, 5, 8, 5
  and 8 changes where they had 8, 12, 8 and 11. The base layer still adds the flower's threading. Alone, (a)
  starts every design in the base layer's thread, and on TS-13B that put the black lines before the panes:
  the panes' rows, pull compensation included, covered the lines 0.3 and 0.6 mm wide. The likeness measure
  doesn't see that, since the lines are a small share of the black.
- **(d) The base layer sews in the thread the best order starts with.** The search is made once from the
  largest area's thread and once with no thread sewing. The base layer takes the largest area's thread unless
  the free search finds an order with fewer threadings, or as few with more lines after their fills, and then
  the thread that order starts with. The flower's base layer sews in green, and TS-13B's in red: its black
  words and lines sew last, its lines after the panes as today. 0.066 % of its area is bare, where 0.069 % was,
  and 0.225 % with (a) alone.
- **(b) A fill sewn after a line ends short of it.** A fill is cut back by its pull compensation, 0.4 mm, from
  a line sewn before it, so that its rows don't cover the line. The lines show, but fabric opens beside them:
  the dogs' bare share grows 1.6 to 3.4 times more, and the set has 2 slivers more. (a) alone sews TS-13B's
  lines first, and with (b) as well its bare share grows from 0.07 % to 0.77 %. At
  0.2 mm a traced bird sewed 6.6 fills thick. Reaching onto the line instead, half its width, covered the
  lines and cost the dogs up to 0.06 of their likeness. The proposal leaves both out.
- **(c) The lower shape of a loop is cut away.** Where the graph of threads still has a loop, the direction of
  it whose arrows are all an automatic area under a shape of another thread, with the least overlap, gives
  way: those areas sew after the shapes on them and are cut away under them, as an abutting trace sews. Every
  design is threaded once a thread. The house's red fills end at their outlines and its thickest spot falls
  from 3.88 to 3.63 fills, but a traced cat's rises from 3.87 to 4.23. Kept as rule 2 and cut where loops
  close, (c) doesn't reach the dogs: there rule 2 alone closes the loops, a dark line beside a grey fill and a
  grey line beside a dark fill.

The coleus and the magnolia traced in 9 and 12 threads are threaded 10 and 12 times with (a) and (d), where
they were 47 and 48, and the search keeps 133 and 1,452 rows. The magnolia's thickest spot falls from 4.52 to
4.00 fills. With one pass the search mostly takes one batch a thread, and it no longer runs out on these photos.

#### What is built

The owner asked for one threading per colour in so many words, and M13.63 builds (a) and (d), with a setting
and 2 notices. Rule 2 and rule 3 of the [sewing order](#sewing-order) now read:

2. **A line after the fill it borders, where that costs no thread change** (`REQ-AUTO-184`). A line that
   touches a fill without overlapping it sews after the fill and covers its edge where the row of batches with
   the fewest changes allows it, as a column does by rule 4. Otherwise it sews in the batch of its thread,
   before the fill, and the fill's rows end on it. With `auto_thread_once` off (`REQ-AUTO-186`) it always sews
   after the fill, and the whole order is the one before M13.63: the base layer keeps the largest area's thread
   and rule 4 doesn't hold for a part's running line.
3. **The fewest thread changes.** The base layer sews before the first automatic element, in the thread that
   the order with the fewest changes starts with (`REQ-AUTO-185`). The search is made once from the largest
   area's thread and once with no thread sewing, and the base layer keeps the largest area's thread unless the
   free order changes thread less, or as little and sews more lines and columns after their fills.

Rule 4 now holds for a part's running line too: a satin column sews after a part's running line of another
shape that it borders, where that costs no thread change. Sewn first, the column reaches its overlap under
the line's part (`REQ-AUTO-029`). With one pass the running dog in 9 threads sewed a part's column, then a
part's running line along it, on a fill, and the column's overlap under the line made a spot of 4.15 fills,
where main sewed 3.26 there with the column last. With the column after the line the spot sews 3.96 fills.

**Thickness before threading** (`REQ-AUTO-189`). A line sewn before its fill can raise a spot: the fill's
rows end over the line, where the last pass and the cap could take their ends under a line sewn after it.
With `auto_details_last` on, 2 traced dogs sewed 4.07 and 4.18 fills that way, where main sews 3.96 and 3.99.
The owner's first concern is whether her machine sews the design. So a design threaded once that sews a spot
above the warning's limit is planned again with each line after the fills it borders, as with
`auto_thread_once` off, the order before M13.63. When that plan sews at the limit or under it, it comes back,
and `SC-W0927` says how many more times the threads are threaded. Both dogs then sew as main sews them, each
threaded 3 times more. A plan above the limit pays for the second plan only when the strict rules wouldn't
allow its order: where a line sews before a fill it borders or a column is held after a part's line, and
where the base layer has another thread than the largest area's. An order they allow is itself a strict order with as few thread
changes, so there is nothing to weigh. Main's search may break a tie between such orders another way. That
such a design sews as main does is measured on the set, not proved. The guard reads each plan's thickest spot from the cap's measure, so no
plan is measured twice: measured again, the dog on turf in 6 threads took 7 % more instructions.

`SC-W0925` (`REQ-AUTO-187`) names the shapes where a shade is drawn under and over another, and `SC-I0926`
(`REQ-AUTO-188`) counts the lines that sew before a fill of another thread beside them and names the 3 with
such fills on the most sides, the smallest first. Both are found from the order and the shapes, with no
raster. The notice `SC-I0907` now says how many times the machine is threaded beside the thread changes:
"threaded 6 times, with 5 thread changes, where paint order is threaded 9 times".

#### Measured with the build

The whole set, 78 designs with the sew-out piece, planned with the build in the tests' build at opt-level 1,
and measured as above, on main with M13.62. The build sews as the prototype of (a) and (d) did on every design,
but where rule 4 now moves a column after a part's line. 9 designs sew above 4 fills at the default
settings. The thickness guard plans 2 of them again, the goose and the magnolia, whose orders the strict rules
wouldn't allow. Sewn strictly they are above 4 too, at 4.37 and 4.52. Each keeps its first plan. With
`auto_details_last` on, the dog on turf and the running dog in 6 threads fall back, each threaded 3 times
more, and sew as main sews them.

| On 78 designs | main | built |
|---|---:|---:|
| Threading each thread once | 65 | 74 |
| Threadings beyond one a thread | 104 | 5 |
| Jump threads to cut, on 70 designs | 437 | 410 |
| Stitches astray, on 70 designs | 1,638 | 1,636 |
| Slivers, on 70 designs | 2 | 3 |
| Area above the cap, mm² | 281.0 | 301.0 |
| Area at 4 fills or more, mm² | 0 | 0 |
| Designs above 4 fills that were at or under 4 | | none |

| Traced dog | Threaded | Jump threads | Stitches astray | Slivers | Bare, thousandths of a percent | Thickest spot, fills |
|---|---|---|---|---|---|---|
| On turf, 6 threads | 9 → 6 | 59 → 49 | 4 → 2 | 0 → 1 | 41 → 68 | 3.96 → 3.99 |
| On turf, 9 threads | 13 → 9 | 62 → 59 | 3 → 2 | 0 → 0 | 38 → 44 | 3.91 → 3.95 |
| Running, 6 threads | 9 → 6 | 49 → 41 | 1 → 3 | 0 → 0 | 12 → 31 | 3.99 → 3.91 |
| Running, 9 threads | 12 → 9 | 64 → 56 | 4 → 1 | 0 → 0 | 21 → 56 | 3.98 → 3.97 |

The area at 3 fills or more on the dogs is 75.75, 51.75, 55.25 and 96.25 mm², where main sews 49.5, 60.5, 49.0
and 84.75: a fill's rows that end over a line sewn before it are not taken, as rows under a later line were. It
is a cost of this step, and the cap's step owns it.

The coleus and the magnolia are threaded 10 and 12 times where they were 47 and 48. The flower and TS-13B's
digitized half are threaded 4 times where they were 5, and a traced bird 6 times where it was 11. The magnolia's thickest spot
falls from 4.52 to 4.05 fills. The order's search keeps 133 and 1,452 rows on the 2 photos, where it ran out.

#### What gets worse

- **What shows of a thin line.** A line sewn before a fill beside it loses up to the fill's pull compensation,
  0.4 mm, under the fill's rows. Measured on each running line of the set, as the share of its top thread that
  no later stitch covers. On the 4 traced dogs 37 fur lines newly show less than half their thread, the worst
  2, 13 and 13 %. 18 of the 37 that main hides as much now show more, so 56 lines show less than half where main
  has 37. On the traced magnolia and the traced coleus leaf, measured whole only for the build, 80 and 81
  lines show less than half where main's 19 and 30 do. No line of
  the drawings, the fixtures, the test pictures or the TS-13 halves does, and the likeness of every design
  measured is as it was. Round a fill on the sew-out piece's dark fill, a line 0.3, 0.6 and 0.8 mm wide keeps 0.49, 0.82
  and 0.92 of its thread, where with the setting off it keeps all of it (`REQ-AUTO-188`). Holding the fill's
  pull compensation back to the line's near edge gives the stitches of (b), which left more fabric bare. Held
  back to the line's thread, our measure wouldn't show a gap, but it doesn't model the pull: on the machine the
  rows would pull in about 0.4 mm short of the line. So nothing is held back, `SC-I0926` names where to look,
  and the sew-out piece decides.
- **Fabric beside the lines.** An area reaches its overlap only under the shapes sewn after it
  (`auto::neighbours::under`, `beside` with `near_later`). Where a part's running line sews before the areas
  beside it, none of them reaches under the line's part, so the line's whole part is left to the line, whose
  running stitch covers only its middle. Sewn after them, the line had the first area's overlap under all of
  its part. On the dogs the bare share rises up to 2.8 times, with 1 sliver more, all under the limits. On the
  traced magnolia the cover's check finds 3 new gaps of 0.13 to 0.61 mm² where main finds none. On the traced
  coleus leaf it finds 2 new gaps of 0.30 and 0.63 mm², and 3 that grow from 0.12 to 1.07, 0.74 to 1.20 and
  0.19 to 0.65 mm². No design of the repository's own set changes its count of gaps. Keeping the line's part
  to the area, and keeping the line seen, is the next step's.
- **The area above the cap.** It rises on the dog on turf in 6 threads from 14.0 to 23.0 mm², in 9 threads from
  8.0 to 10.0 mm², on the running dog in 6 threads from 11.0 to 13.25 mm², on the coleus from 6.5 to 13.5 mm² and
  on the magnolia from 16.5 to 26.25 mm², and falls on 4 designs. No design has an area at 4 fills or more, and none rises above 4 that was at or under it.
- **The base layer's thread.** On 5 designs the base layer sews in another thread: the flower in green, TS-13B
  in red, 2 dogs in white and one in tan. Under a slit it shows that thread, where it showed the largest area's.
- **Jump threads.** The machine cuts at a change of thread and not at a jump. Fewer changes leave fewer jump
  threads, but a thread that sews once crosses farther: the running dog's brown jumps across its muzzle.

The lettered patch, the digitized halves of TS-13A and TS-13C to TS-13E, and the fish whose eye M13.61 keeps
on top sew as they did: only the designs named above change.

#### Threaded once a little above the limit (M13.74)

The guard of `REQ-AUTO-189` compared one number of each plan, its thickest spot as the cap measured it. When
the order threaded once sewed it above the warning's limit, 4 fills, and the order with each line after its
fills sewed it at 4 or under, the second order came back. Area, the count of spots and the price of a
threading weren't weighed. With knots by default (M13.73) it took the second order on 2 traced dog test pictures
in 6 threads under the logo style. The owner asked on 2026-11-30 how much thicker threading once is, and agreed
that threading once should be kept that close to the limit, with the tolerance taken from the whole set.

**The set.** 133 designs, each planned in both orders. The 18 review drawings and the 37 fixtures, with the 4
traced dogs and the pear among the fixtures, are planned under the default and the logo style, plain, with `auto_details_last` on and
with `auto_min_likeness` at 1, which keeps more lines that border fills. The TS-13 sheets and the 12 test
pictures are planned the same way, and so are the 18 letter sheets under the default style, plain and with
details last. Pieces drawn in code add lines that end over the tips of fills and cross each other. A disc of 6,
12 or 20 wedges in 2 or 3 threads has a red line 0.3, 0.8 or 1.2 mm wide in the gap along each border. The line
touches the wedges on both sides without overlapping them, and all the lines meet at the centre, at the wedges'
tips. A checker of red and blue squares has red lines in its gaps that cross where 4 corners meet. That makes
711 plans of each order, 6 of which fail on the hoop as they do today (`wide`). The orders differ in 143. The
order threaded once sews above 4 fills in 171, and of those the orders differ in 68.

**The plans the guard changed.** 8 of them, all traced photos, 5 plans apart from repeated settings. Threaded
once they sew 4.07 to 4.21 fills, and with each line after its fills 3.95 to 3.99. Above the limit lie 1 to 3
spots of a quarter of a mm² each, never a piece of 1 mm², the least area the thickness warning counts (`PIECE`).
The thickness warning was said of all 8 for their needle points, in both orders. The second order cost 1 to 4
threadings and 5 to 22 jumps each, 18 and 73 in all. On the running dog with details last it left 49 jump
threads to cut, 745 mm of them, against the first order's 28 and 498 mm, and more of them crossed its light
face. On the other plans the second order doesn't help. The dog on turf in 9 threads sews 4.14 and 4.09 fills,
at 4 more threadings, and with both above 4 the first comes back.

**The measure's resolution.** The thickest spot moves when the measure's grid of 0.5 mm is laid elsewhere (the
findings of [M13](../plan/roadmap.md#m13--image-to-embroidery), 13). With the grid laid 0.1 to 0.4 mm further,
the second orders' 3.95 to 3.99 fills read 3.96 to 4.31 at the least and 4.39 to 5.04 at the most, at or above
the first orders' most in 3 of the 5 plans. So the guard may not act on a difference smaller than its measure
resolves: a second order that reads 3.99 against 4.21 is not known to be thinner. 0.25 fills is one more row of
a fill across a spot of 1 mm, under half the range of the median design there.

**The candidates**, weighed on the set's totals: 2,166 threadings with the guard as it was, 2,148 with none, and
the same area at 4 fills or more both ways, 2,069.8 mm² in pieces the warning counts.

| Rule: the strict order comes back only when | Plans that keep threading once | Threadings |
|---|---|---|
| (a) the thickest spot is above the limit by more than 0.1 or 0.15 fills | 4 of the 8 | 2,157 |
| (a) the same, by more than 0.2 | 6 | 2,150 |
| (a) the same, by more than 0.25 | 8 | 2,148 |
| (b) a piece the warning counts reaches the limit, of 1 mm² or more | 8 | 2,148 |
| (c) the excess over the limit is above 0.05 to 0.2 fills for each threading saved | 5 to 6 | 2,153 to 2,150 |

Rule (b) takes its area from the warning, but it keeps threading once far above the limit: lines 0.3 mm wide
that meet over fills sew 4.85 to 5.68 fills in spots under 1 mm², which it would keep. Rule (c) needs the
second plan for every design above the limit, to count its threadings. Rule (a) is built, at 0.25 fills.

**What is built** (`REQ-AUTO-215`, `REQ-AUTO-216`). The setting `auto_thread_once_tolerance_fills`, 0.25 fills
by default, from 0 to 2, read from the lowest automatic shape. A design threaded once whose thickest spot sews
above the limit by the tolerance or less comes back as it is, without a second plan, and `SC-W0928` gives how
far above the limit it is and the setting. Further above, the guard works as before: thickness first. At 0 the
design sews as before. The thickness warning isn't enough by itself, since it counts pieces of 1 mm² or more
and says nothing of the other order. No design drawn in code was found whose order threaded once sews more
than 0.25 fills above the limit while the other order sews under it. The search covered 150 wheels and 40 sets of
stripes with lines in their gaps, under 3 settings each, and 18 wheels held to 2 lower limits. So that side is
pinned by the guard's own case, which gives it the 2 measures. Drawn in code, a wheel of 10 wedges under the logo
style, with lines 0.8 mm wide, sews 4.07 fills threaded once and stays so, with `SC-W0928`.

Within the tolerance the design is planned once. Counted by callgrind on the test build, the running dog in 6
threads with details last takes 20.1 billion instructions where it took 41.5 billion with its second plan. No
TS-13 sheet makes a second plan either way. In VectorCraft's budget, counted exactly by its host, TS-13A's export
takes 75.67 %, where it takes 75.64 % on main: every automatic element reads one setting more.

**What changes.** On the set, the plans the guard changed are threaded once again, and no other plan changes.
They sew their thickest spot at 4.07 to 4.21 fills, where it read 3.95 to 3.99.

| Traced dog test picture, settings | Threadings | Jumps | Thickest spot, fills |
|---|---|---|---|
| Dog on turf in 6 threads, logo style | 7 → 6 | 88 → 81 | 3.99 → 4.21 |
| Running dog in 6 threads, logo style | 8 → 6 | 70 → 65 | 3.99 → 4.08 |
| Dog on turf in 6 threads, details last | 9 → 6 | 69 → 64 | 3.95 → 4.07 |
| Running dog in 6 threads, details last | 9 → 6 | 65 → 43 | 3.96 → 4.18 |
| Running dog in 9 threads, `auto_min_likeness` 1 | 13 → 9 | 90 → 73 | 3.95 → 4.18 |

The logo rows hold with details last and with `auto_min_likeness` 1 too. The repository's release-only dog
cases pin the 2 with details last, and the dog on turf with fills that don't follow uneven parts. Under the
default style, and on every drawing, fixture, test sheet and letter sheet, nothing sews differently. The
running dog in 6 threads with details last, held to a tolerance of 0 and at the default:

<!-- shot: auto-thread-once-tolerance -->
| Tolerance 0: each line after its fills, threaded 9 times | Tolerance 0.25, the default: threaded once, 6 times |
|:-:|:-:|
| ![The traced running dog in 6 threads with its details sewn last, twice side by side. On the left, held to a tolerance of 0, each line sews after its fills and the threads are threaded 9 times: black jump threads cross its white face and muzzle in a web. On the right, at the default tolerance, each thread is threaded once and fewer jump threads cross the face. A tan thread still runs from a leg up beside the face, and grey ones cross between the legs., Tolerance 0: each line after its fills, threaded 9 times](../images/generated/auto-thread-once-tolerance-1.png) | ![The traced running dog in 6 threads with its details sewn last, twice side by side. On the left, held to a tolerance of 0, each line sews after its fills and the threads are threaded 9 times: black jump threads cross its white face and muzzle in a web. On the right, at the default tolerance, each thread is threaded once and fewer jump threads cross the face. A tan thread still runs from a leg up beside the face, and grey ones cross between the legs., Tolerance 0.25, the default: threaded once, 6 times](../images/generated/auto-thread-once-tolerance-2.png) |
<!-- /shot -->

#### Open points

- **A shade at 2 depths.** 5 threadings are left in 4 designs. The house has 2, and a traced building, a traced
  cat and the coleus have one each. `SC-W0925` names the shapes so that a person can change the drawing, and the house with its
  hidden outlines cut away sews each thread once. A later step could sew them once too. Candidate (c) cut away the lower shape where a loop
  of threads closes, and every design of the set was threaded once a thread. Its rule chose the shape that
  loses its depth by the least overlap, and the traced cat then sewed 4.23 fills thick where it sewed 3.87. The
  step needs a rule for the depth under which every design stays at or under the cap, measured on the set.
- **The lines a fill sews over.** A remedy would end the fill's rows short of the line's thread without letting
  the fabric show where they pull in. The sew-out piece shows whether the lines read and whether fabric shows.
- **The fallback is for the whole design.** Sewing only some threads' lines after their fills could keep a
  design under the limit at fewer threadings.
- **Fill tips and line ends at one point.** Where the tips of several fills meet the ends of running lines and
  their locks, the cap can't take the thread today: it moves a row's end or joins 2 stitches, and these are
  neither. A fill or a line sewn earlier raises what later fills lay there. Taking the row ends over a line sewn
  before back to the line's edge, tried for this step, didn't lower such a spot. The cap's step owns it.

**The sew-out piece.** A navy fill 56 mm by 40 mm, broad enough to be digitized whole, a cream fill 28 mm by
20 mm drawn on it, a navy line 0.8 mm wide round the cream fill, abutting it as a traced line abuts its fill,
and a gold square beside them (`docs/src/plan/machine-testing.md` › MC-8: the kit). On main navy is threaded
twice, since the navy fill sews before the cream fill and the line after it. With one pass the line sews with the navy fill, and the
cream fill's rows end on it. Sewn both ways side by side, it shows what the trade costs on fabric: whether the
line still reads as a line and whether fabric shows beside it.

### Details last

(`REQ-AUTO-096` to `REQ-AUTO-098`, M13.40.) A digitizer sews an eye, a nose or a mark on a patch after the
fills round it, so that no fill's rows lie over it. StitchCraft can't tell an eye from a speck of noise,
and no rule may know what a picture shows. A detail is known by geometry and order alone. It is an
automatic area that meets a larger automatic area without overlapping it, and that the shapes round it
close in on. The strip one tolerance wide round its region lies under what the other shapes paint,
grown by twice the shapes' tolerance, for 3 quarters of its area or more (`order::Order::closed_in`). An eye or a mark has
neighbours all round it. A patch at the picture's edge is open along it, and a patch of fur is larger
than the shapes inside it.

**What the layers' rule missed.** [Neighbours](#neighbours) already digitizes an area wider than a satin
column whole under the details in its holes, and moves it back before them. That rule missed 4 cases,
each shown on main before M13.37 by a case of `tests/auto_details.rs`:

1. A detail where 2 or more patches meet lies in the hole of none of them, and the rule left it where it
   was drawn. The cases draw a mark 12 mm square where 2 patches meet.
2. An area no wider than a satin column keeps its holes. Where it sews as a fill, as a ring 3 mm wide
   round a square did, the square in its hole sewed first. Since M13.37 such a ring sews as satin
   columns, which sew after the square as an outline does, and the square reaches under them: no miss.
   A ring that asks to sew as a fill sews before the square with the setting off too, and the case
   stays to keep it so.
3. An area that can't move back past a shape with settings near it opens its hole again, and the detail
   sewed first (`REQ-AUTO-097`). A stop keeps every element on its side of it, so a detail drawn before
   a stop still sews before an area drawn after it.
4. A fill sewn after a detail eats its edge. On the marked patch, sewn on main, the black dot measures
   5.5 mm where it is drawn 6 mm, and the diamond 11.7 mm where it is drawn 12 mm: the later fill's rows
   and their pull compensation reach over them.

**Wishes to the search.** Each detail sews after the larger areas it meets where that costs no thread
change, as a satin column does after its fill (rule 4 above). Of the rows of batches with the fewest
changes, the search takes the one that sews fewer details early. A detail then waits for a later batch of
its thread. The owner's machine has one needle, and each thread change is a rethread by hand. As hard
rules, details last took the traced photos in 6 threads from 8 thread changes to 13 and 14. In 9 threads
the search ran out of its budget, and they changed thread 35 and 38 times.

**Off by default** (`REQ-AUTO-098`, M13.48). The rule runs only when the design's lowest automatic
shape has `auto_details_last` on. Off, the order skips the search for details, and a design sews as it did
before M13.40. The rule landed off, and waited for one cap on thickness at the end of planning (M13.35). Reordering fills can
raise the thread at a spot where no detail lies. A fill that moves for a detail starts and ends
elsewhere, and its own travel runs elsewhere under its rows. It also reaches under other neighbours. On
one traced photo the thread over one spot rose from 4.69 fills to 5.49 by one wish:
the fill that moved crossed the spot 3 times more with its own travel, 9.50 mm of its thread in a box 1 mm
across where it had 3.76 mm, with the same stitches. On another the wishes changed which of the rows with
equally few changes the search took, and a fill sewn later retraced a row. Nothing in the shapes' geometry
told the wishes that do this from those that help. Leaving out the wishes of details whose rim the larger
area covers less than a share, for every share tried from a quarter to all of it, kept one photo at its
old thickest spot and raised another. A check that plans twice and keeps the better plan, or a cut-off by
the number of areas, would only hide that. An area count can't even tell a photo from a logo: a traced
photo can have fewer areas than a badge. Once the cap limits every spot, a reorder can't pile thread
anywhere, and so M13.45 turned the setting on by default. M13.48 turned it off again, for its jump
threads ([off by default again](#details-last), below).

**A detail inside a detail** (`REQ-AUTO-108`, M13.45). A detail can have details of its own, as a pupil on
an iris or a window in a door does. With both settings on, a traced dog's grey area that the darker fur
closes in on moved to sew after the fur, while the tan patch on it, which would cost a thread change to
move, stayed where it was. The grey's outline and rows then lay over the tan's edge. So a detail moves only
together with what sews on top of it. A wish moves its second element later. Its nest is that wish, each
wish that something sews after that element, a detail of it or a satin column bordering it, and the
nests of those. The search grants a nest whole or not at all. It also keeps the row itself from doing the
same. Of the rows with the fewest changes it takes the one that misses the fewest inner wishes, those whose
first element another wish moves, and only then the one that misses the fewest wishes. So wherever a row
with as few changes keeps a pupil on top, the search doesn't take one that sews the iris after the fur and
leaves its pupil under it. A nest goes by the shapes' sizes and where they meet. It doesn't need a second
plan or a measure of what shows. The cases in `tests/auto_details.rs` and `order/fewest/tests.rs` draw a pupil on
an iris where 3 patches meet.

Making every smaller area that a moving detail meets one of its followers, as the nest's own wishes are,
was measured and not taken. With more inner pairs to weigh in the choice of the row, the search took a row
that left the dog's tan patch under the grey's edge again. The small areas of the dogs that show less, by
each area's own pixels that show its thread (`fabric::shown`), were as many as before.

**Measured** (2026-11-18, planned at opt-level 2), off and then on:

| Picture | Thread changes | Jump threads | Details sewn early | Thickest spot, fills | Likeness |
|---|---|---|---|---|---|
| Dog on turf, 6 threads | 8, 8 | 57, 57 | 14, 15 of 43 | 4.69, 5.49 | 0.814, 0.814 |
| Dog on turf, 9 threads | 12, 12 | 58, 58 | 28, 16 of 51 | 4.80, 4.69 | 0.779, 0.779 |
| Running dog, 6 threads | 8, 8 | 49, 52 | 30, 20 of 35 | 4.62, 5.03 | 0.898, 0.898 |
| Running dog, 9 threads | 11, 11 | 64, 69 | 32, 20 of 50 | 5.63, 5.02 | 0.921, 0.921 |
| Marked patch, abutting | 3, 3 | 1, 1 | 3, 0 | 3.85, 3.41 | 1, 1 |
| Marked patch, stacked | 3, 3 | 1, 1 | 0, 0 | 3.39, 3.39 | 1, 1 |

The jump threads are those the machine leaves to cut (`stitchcraft_testkit::fabric`). The badges, the
emblem, the button, the pear and the lettered patch sew the same either way. On, the thickest spot fell
on 3 of these pictures and rose on 2, at spots away from any detail.

**Cost.** Counted in instructions with callgrind (`stitch export --auto`, a build without link-time
optimization, 2026-11-18). Off, every picture of `cargo xtask perf` writes a machine file byte for byte
the same as before M13.40, and its count moves by 0.24 % or less, within what a build's layout moves it.
On, the pear takes 8.3 % more, the dog on turf in 6 threads 13.6 % more and the running dog in 9 threads
9.8 % more.

**Open question.** Where a detail sews before a fill, the fill's rows and pull compensation reach about
0.25 mm over its edge, and a later step could end them at the detail's edge.

**Both on by default** (M13.45, `REQ-AUTO-103`). With the cap merged, the owner turned on details last and
merging by likeness, at 0.85 ([merging by likeness](#merging-by-likeness)), on 2026-11-18. Each design of the
repository sews as before, stitch for stitch, but the traced dogs and the marked patch drawn abutting, which
now sews as the stacked one does. Measured on 2026-11-19 at opt-level 2,
main before M13.45 and then this step, with the area at 3 fills or more in mm², the bare share in
thousandths of a percent and the likeness in thousandths. What shows of each area is its own pixels that
show its thread (`fabric::shown`): the last column counts the areas under 20 mm² that show 0.1 mm² or more
less, and more, with the sum of each. The photos marked * are local:

| Picture | Thickest, fills | Area | Bare | Likeness | Jump threads | Thread changes | Stitches | Small areas showing less, more |
|---|---|---|---|---|---|---|---|---|
| Dog on turf, 6 threads | 4.00, 4.00 | 137.25, 126.00 | 10, 21 | 814, 856 | 57, 61 | 8, 8 | 9,985, 9,999 | 2 of 80 (0.6 mm²), 12 (9.4 mm²) |
| Dog on turf, 9 threads | 4.00, 4.00 | 150.75, 130.00 | 10, 10 | 779, 829 | 58, 66 | 12, 12 | 10,675, 10,697 | 7 of 98 (6.0 mm²), 24 (18.9 mm²) |
| Running dog, 6 threads | 4.00, 4.00 | 129.00, 106.75 | 0, 1 | 898, 898 | 49, 56 | 8, 8 | 11,077, 10,853 | 9 of 65 (8.7 mm²), 14 (15.8 mm²) |
| Running dog, 9 threads | 4.00, 4.00 | 176.50, 173.75 | 5, 2 | 921, 921 | 64, 71 | 11, 11 | 12,369, 12,546 | 7 of 86 (5.2 mm²), 16 (16.9 mm²) |
| Marked patch, abutting | 3.95, 3.98 | 14.25, 14.25 | 0, 0 | 1000, 1000 | 1, 1 | 3, 3 | 4,077, 4,054 | none |
| A magnolia * | 4.00, 4.00 | 441.75, 470.50 | 5, 6 | 480, 848 | 155, 335 | 9, 10 | 34,258, 36,938 | 107 of 1,982 (65.1 mm²), 266 (359.7 mm²) |
| A coleus * | 4.22, 4.01 | 851.50, 899.00 | 6, 53 | 454, 839 | 237, 511 | 12, 13 | 56,886, 60,741 | 231 of 3,932 (139.5 mm²), 461 (623.7 mm²) |
| A greylag goose * | 4.00, 4.00 | 482.50, 473.25 | 7, 16 | 483, 822 | 95, 171 | 8, 10 | 36,668, 37,981 | 35 of 1,784 (18.0 mm²), 140 (211.7 mm²) |
| A castle * | 4.00, 4.00 | 221.75, 228.50 | 1, 10 | 434, 779 | 54, 114 | 8, 9 | 26,201, 27,892 | 30 of 1,412 (26.5 mm²), 86 (125.6 mm²) |

The machine file holds as many stitches as the plan. The dogs keep their thickest spots within the cap, and
all 4 sew less area at 3 fills or more. The lines kept and the details moved cost the dogs 4 to 8 jump
threads and the photos 60 to 274. More small areas show more than show less: the details now sew on top.
What got worse:

- Each local photo changes thread once or twice more. A line kept sews after the fills it borders, which
  can bring its thread back. Which lines did it was not traced.
- The coleus keeps a spot at 4.01 fills, where it kept 4.22, and `SC-W0913` names it. It also leaves 2
  slivers, and its bare share rises from 0.006 % to 0.053 %, within the cover's limit of 0.5 %.
- 2 to 14 % of the small areas show less. On the running dog in 6 threads a patch of 16 mm² shows 2.2 mm²
  less: an area of 108 mm² beside it now sews after it. The search took another row of threads with as few
  changes, to grant wishes elsewhere, and that area's thread now sews later. A nest binds only what a wish
  moves, not a whole thread's batch that a change of row moves. Traced by the order of the 2 areas alone.

Planning takes longer where lines are kept, since each line is measured as a part: by the clock on a shared
machine, the local photos but the magnolia took 1.8 to 2.2 times as long. Counted in instructions by CI,
the dogs' exports took 10.6 to 13.3 % more and the pear's 9.4 % more before nests, and the test sheets as
much as before (`conformance/perf.toml`).

These leave every limit as it was, since a limit comes from the whole set.

**Off by default again** (M13.48, `REQ-AUTO-098`). Shown the cost of each setting alone on the traced dogs,
the owner kept merging by likeness on and turned details last off by default on 2026-11-19. Measured at
opt-level 2 with M13.45's nests, each dog with merging by likeness on: the jump threads with details last
off, then on. The last column counts the areas under 20 mm² that details last makes show 0.1 mm² or more
more, and less, with the sum of each, as the table above does:

| Picture | Jump threads, off, on | Likeness | Small areas showing more, less |
|---|---|---|---|
| Dog on turf, 6 threads | 60, 61 | 856, 856 | 2 of 80 (2.7 mm²), none |
| Dog on turf, 9 threads | 62, 66 | 829, 829 | 20 of 98 (12.1 mm²), 7 (5.8 mm²) |
| Running dog, 6 threads | 49, 56 | 898, 898 | 14 of 65 (15.8 mm²), 9 (8.7 mm²) |
| Running dog, 9 threads | 64, 71 | 921, 921 | 16 of 86 (16.9 mm²), 7 (5.1 mm²) |

Merging by likeness alone costs the dogs 3, 4, 0 and 0 jump threads, and raises the likeness of the 2 dogs
where it costs. Details last adds 1, 4, 7 and 7 more and leaves the likeness as it is. The owner's machine
trims no jump thread within a colour, so each is cut by hand. Most of the cost is the row of threads: to
grant a wish, the search takes another row with as few thread changes, and a thread's whole batch then
sews later. That is the cause M13.45 traced on the running dog in 6 threads. The setting stays, for a
design where an eye or a mark must keep its edge clear. It comes back on by default once the search's
tie-break no longer moves a whole batch of a thread later for a wish, and the dogs show a clear gain for
it.

### A small detail on top

(`REQ-AUTO-182`, M13.61.) The owner reviewed 18 drawings sewn by automatic digitizing on
2026-11-21. Of the fish she wrote: "biggest issues is the black part of the eye". The eye is a white disc
4.4 mm across on the body, and the pupil a black disc 1.8 mm across on the eye. It sewed as a wheel of white
stitches that all ran in to the pupil, and the black showed only between their ends. The rule she was shown
was: a small shape drawn over another sews last, whole, and can be seen.

**What happens today, measured.** Every filled shape of 50 mm² or less that lies at least a tenth over a
shape painted before it in another colour was measured, on main `1952f48c`, in 63 designs: the 18 drawings,
the fixtures' SVG files and documents with the 4 traced dogs and the pear among them, 6 traced photos and
the TS-13A to E sheets. A shape is **seen** when its own thread is on top on at least half of what shows of it,
each stitch drawn 0.4 mm wide in sewing order. Its stitches run **in rows** when at least 0.4 of its top
stitches longer than 0.5 mm run within 20° of their commonest way. A wheel's run every way. A probe kept
out of the repository measured both from each plan, and `tests/auto_small_details.rs` holds them as
cases.

| Cause | Drawings, fixtures, sheets (39) | Dogs and pear (111) | Photos (820) |
|---|---|---|---|
| A ring round a detail sewn as one satin column, a wheel | 1, the eye: the pupil seen on 0.40 | none | none |
| Sewn before the shape under it | 2: the pupil, a snowcap (seen, 0.83) | 9, all seen | 13, 2 not seen |
| No wider than 1 mm, so one running line | 1, the camp's pole: seen on 0.35 | 4, all seen | 56, 5 not seen |
| Merged: a speck under 1 mm², or a thin line or a like colour into a neighbour | none | 93, 21 not seen | 720, 529 not seen |
| Other: whole, after the shape under it | 35, 1 not seen (a line on TS-13B, 0.47) | 5, all seen | 30, all seen |

The merged shapes are the tracer's noise, merged on purpose (`SC-I0905`, `SC-I0915`). The stars, dots and
rays on top all sew whole and in rows, after what they lie on. The night sky's dots of 1.2 to 3.2 mm² are
small fills of 21 to 33 needle points, and the flower's middle and TS-13E's dots are fills too. The wheel is
the eye's alone among the small shapes. The same cause sews 2 larger shapes badly: TS-13D's white disc round
its red star sews over the star's points, and TS-13A's blue badge, a square round a gold disc, fans into its
corners and shows fabric between its stitches.

**Why the eye sews as a wheel.** The layers are flattened first (`REQ-AUTO-023`). The eye sews only what
shows of it: a ring round the pupil, 0.9 to 1.7 mm wide. Areas that the rules fill are digitized whole under
their details, with their holes closed, but a narrow area keeps its holes, as an outline round a letter does.
The ring is narrow and sews as one satin column round the pupil. Its inner rail is the pupil's edge, 0.5 to
1.3 mm from the eye's centre. Pull compensation takes the inner ends 0.4 mm further in, to 0.13 to 0.9 mm
from the centre: 40 stitch ends on a circle 3 mm round. The column would sew 2.4 mm of its outer rail to 1 mm
of its inner one. A column that crowds more than 2 to 1 is filled (`REQ-AUTO-068`), but a part with a hole
isn't measured, because a fill in its place would sew in pieces round what fills the hole. Then the pupil, a
compact fill, sews before the eye. Only a fill moves back before its details, and a column round a detail
goes by the order's rules 2 and 4 (see [sewing order](#sewing-order)). So the white's ends cover 60 % of the black,
and the eye's middle is the fish's thickest spot, 3.55 fills.

**The cap takes no small shape.** Planned with the cap lifted, the 960 small shapes that sew gain 368 of
9,492 needle points (3.9 %). Most are lock stitches and travel. What shows of each changes by
0.09 of its area at most, either way, on lines of the photos. The pupil keeps 25 of its 32 points and is seen
on 0.40 either way. The cap and the last pass don't hide a small shape: the order and the wheel do.

**Candidates, measured** on all 63 designs with a prototype that was never committed. Changes are against main, and the second column counts the small shapes seen.

| Candidate | Small shapes seen | Thickest, area above the cap | Stitches / thread changes / jump threads | Changes |
|---|---|---|---|---|
| a. The crowding bound for a ring round a detail | 410 → 411: the pupil 0.40 → 1.00 | fish 3.55 → 3.23, TS-13D's area above the cap 881 → 867 mm² | +197 (fish +10, TS-13A +19, TS-13D +140, the goose photo +28) / none / none | 4 designs |
| b. Details last on (`auto_details_last`), with a | 411 → 411: the snowcap 0.83 → 1.00, 84 photo shapes move both ways | dogs' area above the cap up on 3 of 4 (running dog in 9 threads 36.5 → 42.3 mm²) | 1,439 fewer / none / 992 → 1,017 (dogs +1, +2, +8, +7) | 8 designs |
| c. No cap on small shapes | no change: the cap takes no visible thread from them | not measured | not measured | none |
| d. Line weight by drawn width (the pole) | the pole, a line 1 mm wide, sews as one running line | not measured | not measured | a queued step |
| M13.58 alone (spacing kept on the inside, no shortened ends) | 410 → 410: the pupil 0.40 → 0.23 | fish 3.55 → 3.99 | its own (M13.58's section) | the eye worse |
| M13.58 with a | 410 → 411: the eye as with a alone | fish 3.23, TS-13A's area at 4 fills or more 43.3 → 40.0 mm² against M13.58 alone | +100 against M13.58 alone / none / none | 3 designs |

**a. The crowding bound for a ring round a detail.** The eye's ring then crowds, its holes close under
the pupil, and the eye, a disc 4.4 mm across, is compact and filled whole. It sews in rows (0.26 → 0.73 of
its stitches one way), before the pupil, and is cut away under it as any area digitized whole is. The pupil
shows whole, sewn after it, and the eye's thickest spot falls to 3.23 fills. Of the 63 designs only 4
change. TS-13D's white disc becomes a fill under its star, whose points then show, and TS-13A's badge a fill
under its disc, with no fabric between its stitches. On the goose photo one part of 0.92 mm², merged as a
speck before, sews 28 stitches of its own. The photo's area above the cap falls by 1 mm². Held to rings whose
holes other areas fill, the rule keeps a ring on bare fabric a column, as a case shows. A fill in that
ring's place would sew in pieces round the hole, and that was the reason rings weren't measured. Prototyped
first for every ring, the bound changed the fish and the 2 sheets alone.

**b. Details last on by default.** It moves 1 more small shape after the shape under it, the alpine
snowcap. The snowcap lies in a notch of its ridge, and the layers' rule looks only at holes. It costs 25 jump threads,
most on the dogs, and raises their area above the cap. That is the cost M13.48 measured when it turned the
setting off (see Off by default again above). It stays a setting.

**c and d.** Whether a small shape is seen depends on its stitch. A fill or a column shows whole down to the
night sky's smallest dot, 1.2 mm² and 21 needle points. A speck under 1 mm² merges into its neighbour on
purpose. A shape no wider than the narrowest satin stroke sews as one running line, which covers about a
third of a shape 1 mm wide. Sewing a line as wide as it is drawn is the queued step "line weight by drawn
width", for lines and narrow shapes alike, not this one.

**M13.58 and the eye.** M13.58 keeps a column's stitches full length and spaces them on the inside of a
bend. The eye's ring is all bend, 5 to 1 between its rails once compensated. Its inner ends crowd more: measured with M13.58's prototype, the pupil is seen on 0.23 and the eye's middle sews 3.99 fills.
M13.58's rule alone makes the eye worse. With rule a there is no ring left to bend, and the 2 rules don't
meet.

**Phase 1 proposed rule a,** a ring whose holes other automatic areas fill held to the crowding bound, as
it measured it on 63 designs. The owner said yes on 2026-11-22, with no setting.

**The build measures the bound from end to end of the rails.** It ran the engine's own test pictures too, and one
of them showed what the 63 designs didn't. The lettered patch is a red plate with a cream field stacked on
it, and shown, the plate is a border 3 mm wide round the field. Measured by a stretch, as `REQ-AUTO-068`
measures a part without holes, the border crowds at each of its cut corners, more than 2 mm of its outer
edge to 1 mm of its inner one. Rule a filled it whole under the field: the patch lost its satin border,
sewed 108 more stitches, and its thickest spot rose from 3.98 to 4.00 fills. So the ring is measured from end
to end of its rails. It closes its holes only when one of its rails, the whole way round, is more than 2 times as long as
the other, a wheel.

| Ring | Its column's rails, outside / inside | Crowds a stretch | Crowds as a whole |
|---|---|---|---|
| The fish's eye round its pupil | 13.82 / 5.65 mm, 2.45 | yes | yes: filled under the pupil |
| TS-13A's abutting badge, a square round a gold disc | 48.00 / 18.84 mm, 2.55 | yes | yes: filled under the disc |
| TS-13D's white disc round its star | 57.17 / 51.13 mm, 1.12 | yes, at the star's points | no: a column, as on main |
| The lettered patch's border round its field | 177.86 / 157.37 mm, 1.13 | yes, at its corners | no: a column, as on main |
| The guard ring, 3 mm wide round a disc 10 mm across | 50.26 / 31.41 mm, 1.60 | no | no |

On the 63 designs only the fish and TS-13A change, where rule a changed 4. TS-13A sews 19 more stitches and the fish 10, and TS-13A's
digitized half sews down 8 of its 18 jump threads where it sewed down 9. No thread change or jump thread is
added, and no design sews thicker. In the cases a square border and a round one,, each 3 mm wide round a
field stacked on it, keep their columns. `columns.rs` measures the ring (`ring_crowds`) when `layers.rs`
looks for details. The rule has no setting: `auto_stitch` set to satin, or to run, still sews a ring as
asked.

**Open points, measured and left to later steps.** TS-13D's white is a ring whose hole is the star, so its
width varies between the star's points and its notches. Its column sews after the star it borders, and its
inner ends are pulled over the star's points. That is not this step's test: a wheel is. Measured with
M13.59's prototype (a part whose width varies by more than 0.3 filled whole), the ring, 2.87 mm wide on
average and varying by 0.39, is filled whole under the star. The round fills'
outlines are polygons of chords up to 1.1 mm, which lie 0.08 to 0.09 mm inside the circle, under a
thread's width.

### A shape's lines

A stroke drawn as one path of several subpaths, such as the rays of a sun, is digitized into one element or
more for each subpath, and each subpath is a line of its own (`REQ-AUTO-218`, M13.78). Before M13.78 the parts
of a shape kept their drawn order. Its lines sewed in the order they were drawn, while separate shapes
already sewed the nearest next. A sun whose rays were drawn top, bottom, left, right and then the diagonals
sewed them in that order, and its thread crossed the disc from ray to ray.

The lines now move as shapes do, by rule 6. The parts of one line keep their order: a satin column and its
legs at a mitre, or the fill of a part a column can't follow. The part with a trim or a stop after the shape
sews after every other part of the shape, so the trim or the stop still comes after the whole shape.

**The tour is weighed against the drawn order.** The nearest next looks one move ahead, and the line nearest
the last one sewn can lead away from the lines still to sew. With the tour alone, the face of test sheet
TS-13C left 2 jump threads more: after the smile it took one eye's ring and its pupils before the other
eye, and the drawn order did better. So a batch that holds 2 lines of one shape is placed twice, once as the
tour and once with the lines of each shape in their drawn order (`order::run`). The drawn order is kept
unless the tour moves less. The measure (`order::moves`) takes each move as long as the gap between the
boxes of the 2 elements. That is the least the plan's move can be, since each element starts and ends at its
points nearest its neighbours. The tour moves less when fewer of its moves are longer than the jump length
of the element they leave, or when as many are and its moves are shorter in all. Equal moves keep the drawn
order. The measure can't know which moves later stitching hides ([runs in place of
jumps](#runs-in-place-of-jumps)), so it counts the moves that may leave a jump thread. A batch with no 2
lines of one shape is placed once, as before.

**Measured** on 2026-12-07, `main` at `ee19dc55e` against M13.78, planned with `--auto` for the Brother
PE800 at 5 by 7 inches. The sun is a disc 35.2 mm across with 8 rays round it, lines 5.6 mm wide in one
thread (`docs/fixtures/sun-crossing.svg` and `sun-round.svg`), drawn 3 ways. Travel is the length of the
plan's moves:

| The sun's rays drawn | Moves, `main` | Moves, M13.78 | Travel, `main` | Travel, M13.78 |
|---|--:|--:|--:|--:|
| As one path, crossing the disc | 15 | 15 | 533 mm | 379 mm |
| As one path, round the disc | 15 | 15 | 220 mm | 220 mm |
| As 8 paths, crossing the disc | 15 | 15 | 379 mm | 379 mm |

Drawn as one path crossing the disc, the rays now sew as the same rays drawn as 8 shapes did already. The
reference machine's file then has 7 places where the thread is cut where it had 12, and the thickest spot
stays 3.4 fills.

The 38 other designs, the test pictures, the test sheets with their digitized halves and the 4 traced dogs,
sew as on `main` in every measure: jump threads, moves, travel, thread changes, thickest spot and stitches.
None changes thread more often, and none sews thicker. Without the drawn order to weigh, the tour alone left
TS-13C 20 jump threads where `main` leaves 18.

The sun drawn crossing the disc and the sun drawn round it now sew alike. Both pictures show the plan, the
moves dashed. Each ray starts and ends at its end nearer the rays before and after it
([a column's nearer end](#a-columns-nearer-end)). The rays end round, as they were drawn
([round ends of lines](#round-ends-of-lines)).

<!-- shot: sun-order-crossing -->
![The sun drawn crossing its disc in the simple style: 8 orange rays, one path drawn top, bottom, left, right and then the diagonals, round a gold disc that sews first as a tatami fill. The rays sew as satin columns in order round the disc, and dashes show the short moves between them, each from the end of a ray to the next ray beside it. Small blue squares mark the stops before the 3 longest, where the machine cuts the thread. No move crosses the disc. The rays end round, as they were drawn.](../images/generated/sun-order-crossing.png)
<!-- /shot -->

<!-- shot: sun-order-round -->
![The same sun with its rays drawn in order round the disc, in the simple style. It sews as the sun drawn crossing does. The gold disc sews first and the orange rays round it after, with the same short moves between the rays' ends at the disc.](../images/generated/sun-order-round.png)
<!-- /shot -->

**Left to later steps.** Most of the travel left is the base layer's. Its pieces under the rays sew first,
in the order they were found, and cross the disc from piece to piece. The base layer's pieces sewn in a tour
too take the sun drawn crossing to 218 mm, and TS-13C to 17 jump threads. But 4 digitized
halves of the test sheets then read thicker, TS-13E's above the cap. That reading moves with the plan's first
stitch, and by less than a design's placement alone moves it (M13.84, parked after measuring). So M13.85
tours the pieces and judges them against that spread.
M13.82 leaves out a base piece with no fill on it.

### A column's nearer end

Digitizing draws a column the way its shape's outline runs, and the order goes another way. A column sewn
from its drawn start to its drawn end made the needle go to its far end. On the sun above, 4 of the
rays' moves ran 24.5 mm, each from a ray's outer end to the middle of the next ray. Between 2 letters, a
short join became a jump thread where the next letter's column started at its far end.

**The rule** (`REQ-AUTO-223`, M13.83, `stitchcraft_engine::pipeline` and its `ends` module). The order chooses
the ends of each open satin column that automatic digitizing made, and of each glyph's column, sewn whole by
the satin column method with no start or end position. A column may sew from its start or from its end.
Sewn from its end, it lays the same needle points, its underlay and its ties included
([satin columns](algorithms/satin.md#sewn-from-its-end), `REQ-SAT-034`). A column made from a centre line may
also sew with either rail first: 4 ways. The other rail first is offered only to a column made from a centre
line, whose pairs lie square across its line, so that swapping its rails sews its mirror image. A column
drawn as rails can have pairs skewed to its line, as a letter's diagonal cut flat by the cap line has, and
with its other rail first each stitch that advances its zigzag leans the other way: the 6 mm M of TS-13B
leaned 37.8°. The order turns a column by its own settings, `sewn_from_end`, and `swap_satin_rails` with the
settings given for each side swapped, and the plan records the column with them.

- Columns sewn one after the other are a run. Every way of every column is weighed over the whole run: the
  join from the needle before the run, the joins between its columns, and the join to the nearest place
  where the element after the run may start, in every way that element may be sewn.
- A join longer than the jump length leaves a jump thread. Fewer jump threads come first, then less
  travel. Of ways as cheap, the column keeps the way its settings sew it.
- A column that starts near the needle is entered on its line, the same every way, and is weighed by its
  rails. It then runs under itself to its start, and it is sewn only the ways whose run isn't longer than
  the run of the way its settings sew it. One that starts where it is drawn to is weighed from that start.
- Where each way starts and ends is read from the column's rails. The chosen way is generated once.
  The cost of the rest of the run after each column, each way, is weighed once. Each column is chosen from
  where the needle is, since the ends read from the rails lie a little off the stitches.
- A glyph is planned alone in its frame (`REQ-FONT-047`). Its first column has no needle before it, so it
  weighs the distance across to the line of the glyph's pen point, and its last column the distance to the
  line of its advance.
- Rings keep their way, and so do the columns of a run of underlays first and a column a person drew, in a
  file with its own settings.
- Reading and weighing the ways has the work budget once for the whole design. Where it runs out, the
  column it ran out at and the columns after it sew as their settings say, and `SC-I0929` names that
  column.

<!-- shot: sun-far-ends -->
![The sun drawn crossing its disc, as main sewed it before M13.83: the gold disc and 8 orange rays round it, the moves between the rays dashed. 4 of the moves run from the outer end of a ray to the middle of the next ray, past the disc.](../images/generated/sun-far-ends.png)
<!-- /shot -->

The same sun with the rule is the picture in [a shape's lines](#a-shapes-lines): each move between rays runs
from the end of one ray at the disc to the next ray's end beside it.

<!-- shot: column-from-each-end -->
| From its start | From its end |
|:-:|:-:|
| ![A blue satin column 6 mm wide along a curve, with a contour and a zigzag underlay, its stitches 1.2 mm apart so that the underlay shows, sewn twice. Sewn from its start and from its end, it lays the same needle points. The orange rings of its lock stitches lie at both ends in each, where it starts and where it stops, and they lie on other rails at its right end., From its start](../images/generated/column-from-each-end-1.png) | ![A blue satin column 6 mm wide along a curve, with a contour and a zigzag underlay, its stitches 1.2 mm apart so that the underlay shows, sewn twice. Sewn from its start and from its end, it lays the same needle points. The orange rings of its lock stitches lie at both ends in each, where it starts and where it stops, and they lie on other rails at its right end., From its end](../images/generated/column-from-each-end-2.png) |
<!-- /shot -->

**Measured** on 2026-12-13 against `main` 02918670, with the rule as it stands, with the probe of the experiment branch
`m13.83-column-ends`. Each cell gives the jump threads and their length in millimetres on the first of 4
placements. Then it gives the thickest spot over 25 grids, the median of the 4 placements. A text's reading moves by
up to 0.36 fills with placement, and a drawing's by 0.30.

| Design | `main` | With the rule |
|---|---|---|
| Sun drawn crossing its disc | 7, 148.7 mm, 3.56 fills | 7, 104.1 mm, 3.56 fills |
| Text in a serif, capitals 8 mm | 22, 187.6 mm, 3.22 fills | 22, 184.3 mm, 3.22 fills |
| Text in a serif, capitals 16 mm | 46, 790.2 mm, 3.40 fills | 45, 736.0 mm, 3.40 fills |
| Text in a sans serif, capitals 6 mm | 23, 194.0 mm, 2.86 fills | 21, 174.1 mm, 2.86 fills |
| Text in a sans serif, capitals 8 mm | 23, 243.7 mm, 3.01 fills | 23, 226.1 mm, 3.03 fills |
| Text in a sans serif, capitals 16 mm | 33, 746.9 mm, 3.32 fills | 30, 698.1 mm, 3.32 fills |
| A kerned word | 25, 287.2 mm, 3.43 fills | 20, 220.7 mm, 3.65 fills |
| TS-13B's digitized half | 47, 530.1 mm, 4.15 fills | 42, 475.1 mm, 4.15 fills |
| A tree drawn as lines | 6, 115.7 mm, 4.62 fills | 5, 92.7 mm, 4.56 fills |
| A flower drawn as lines | 9, 133.8 mm, 4.27 fills | 9, 100.0 mm, 4.37 fills |
| The dog on turf, traced in 6 threads | 49, 539.2 mm, 4.46 fills | 47, 522.3 mm, 4.52 fills |

Every design changes thread as often as on `main`, and none leaves more jump threads. The serif text at 6 mm,
TS-13C's digitized half and the chevrons leave as many jump threads, as long, as on `main`. A web of 8 spokes
round a hub travels 43.3 mm, as on `main`, and its thickest spot reads 4.36 fills where it read 4.52. No
thickest spot rises by more than a reading moves with placement. The largest rises are the kerned word's,
3.43 to 3.65 fills, and the pear's, 4.45 to 4.60.

Parallel stripes still sew every bar the same way. A column that starts near the needle starts there
whichever way it sews, and runs under itself to its start. Weighing that run as a join was measured and made
the texts and the sun worse. Not weighing it at all made a web of 8 spokes round a hub sew thicker: each
spoke, sewn from its outer end, was entered at the hub, where the spoke before it ended, ran under its whole
length, and sewed back. With 2 ways, every spoke put 2 more stitches through the hub's middle, and the hub's
thickest spot read 6.17 fills where it read 4.52 on `main`. So a way that runs farther under the column than
the way its settings sew it isn't offered.

### Details sewn first

An eye, a nose or a mark lies in a hole of the area round it. Sewn after that area, each is reached by a jump,
and the thread lies loose across the area until someone cuts it. Sewn before it, the area covers those threads
(`REQ-AUTO-274`, M13.139). The setting is `auto_details_first`, off by default.

**Which details move.** The layers' rule closes the holes that details fill, so that the area sews whole under them.
With the setting on, a hole isn't closed when a detail in it has a thread that sews 2 parts or more. The area is
sewn round the detail then, and the order lets the detail go first where that costs no thread change. An area counts
only when it fills 0.35 of its box, because a frame isn't a ground for what lies inside it.

**What stays on top.** Rows sewn after a thin stroke eat into it. A thread stays on top when one of its details
is narrower than 1 mm everywhere, and when 3 or more of its details are a word.

**The edge between them.** The area's rows sew over the detail's edge, where the detail's lay over the area's
before. So the area keeps back to where the detail's thread would have ended ([the sewn edge](#the-sewn-edge)),
and the detail reaches 1 mm under the area.

**The base layer** sews in the first thread of the order. That is a dark one when eyes sew first, and it would
show through a light area. None is laid when its thread is much darker than the largest area's.

**Which of the 2 orders.** No order is better on every picture. The area's own thread may have to jump, or the
threads change more often. An area sewn later can cover a colour that the picture needs. So `stitch plan`
plans a picture both ways where 15 mm or more of loose thread shows, and measures the 2 plans
(`stitchcraft_engine::plan_tidy`). The second is kept when it shows less loose thread by 15 mm and by a tenth,
in no more thread changes than the first or than 9. Each thread must also keep two thirds of the cells where
it showed. For a machine that cuts its jumps a picture is planned once.

**A second plan that can't be kept stops early** (M13.153). Most second plans are dropped, and they took 41 % of the time of 330
pictures sewn 100 mm large, most of it to plan them again for thinner spots. That moves few of the threads between the
details. So the loose thread is measured before that. The plan goes no further when it would save too little even with a fifth
less of it. On 2026-12-29 that stopped 306 of 544 second plans, at 3 sizes, and none of the 73 that were kept. The share was
chosen on 291 of them, 100 mm large, and then tried on the other 253. It can be wrong: 1 plan that was dropped for its colours
lost half of its loose thread after that point. A picture whose second plan stops wrongly sews with its details last.

Measured before the plan's lines are ordered, the same rule was wrong on a coat of arms, whose loose thread fell from 377 to 247 mm.

`stitch plan` makes the 2 plans at once (`REQ-CLI-076`, [engine pipeline](engine-pipeline.md#7-incremental-and-parallel-planning)).

**What a document does.** A document sews by its setting alone, because VectorCraft's time for an export has no
room for a second plan and the plug-in and `stitch export` sew alike. The document that `--traced` writes is
sewn in the same order with `--set auto_details_first=true`, as `SC-I0934` says.

**Measured on 2026-12-27.** Of 108 logos, patches, texts, photos and pets, 17 sew with their details first, and
the rule's measure reads 3,568 mm of loose thread on them for 4,800. A measure of the machine files, made apart
from the rule's, reads 28,326 mm on all 108 for 30,420. It reads 26 and 16 mm more on 2 of the 17, and which
of the 2 measures is right there was not traced. The threads change 575 times for 588. The order was made on 70 of
the pictures and then tried on 38 new ones, where 8 changed and none got more loose thread. The limit of two
thirds was set after both. Without it 4 more pictures changed, and each lost much of a colour: the rule read
39 % left of the grass of a park's logo.

### Runs in place of jumps

Between 2 shapes of one thread the needle jumps, and a machine with one needle cuts no thread at a jump:
each is a thread to cut by hand. Where the stitches sewn later cover a way from one shape to the next, plan
assembly sews a run along it instead (`REQ-AUTO-053`, M13.17, `stitchcraft_engine::moves`). The needle
neither ties off nor jumps. The run is a row of travel stitches of the element it leads to, 2.5 mm long at
most, and the shapes sewn after it hide it. Assembly decides it, because only there is it known where the
needle is and whether a move is sewn on or jumped (`REQ-ASM-002`). Only moves between elements that
automatic digitizing made are looked at. Elements with settings keep their jumps, as Ink/Stitch sews them.

**What covers** is read from the stitches as generated, and not from the shapes: a fill with rows far
apart covers nothing, whatever its outline says. Every stitch of the top layers is painted 0.4 mm wide on
2 grids of 0.2 mm. One records, for each cell, the last fill or satin column whose thread covers it. The
other records the last stitches of any kind, whose colour is what shows there. Underlays and the base layer
are not painted. A cell is hidden from a move when a fill or satin column sewn after the move covers it
and every cell within 0.4 mm of it. The run then lies as far inside what covers it as an underlay lies
inside its fill, clear of the ends of the rows, where a fill covers least. A cell is also hidden where the
stitches that show are of the run's own colour and sewn after the move. The outline that follows a fill
is such: the run lies under it as the first pass of a double line.

**The ends.** An element ends on its own stitches and starts at its own edge, so a run can't be hidden
from its first millimetre to its last. Within 0.8 mm of each end, less than the 1 mm at which a stretch of
thread counts as showing (`REQ-AUTO-026`), it may cross cells of its own colour sewn before, and cells
covered later without the 0.4 mm to spare.

**The way** is the shortest over the cells a run may cross, found by a search that goes on from the way
that is cheapest so far with what is still ahead. It steps to the 8 cells round a cell and counts in whole
tenths of a cell. Equal ways are taken in a fixed order, which gives a design the same runs on every
machine. A run goes round what would show it, up to twice the move and 10 mm in length. The search stays within
10 mm of the box of the move's ends. The way is then pulled straight wherever the straight line
keeps to those cells, and each straight piece is sewn in equal stitches, with a needle point at every
corner, so that no stitch leaves the way.

**A way on its own colour** (M13.132). Often nothing sewn later covers a way, and the jump thread would lie
across another colour or bare fabric. Where 1 mm or more of the straight thread would show so, the search
runs once more. This time it may cross every cell where the run's own colour shows. The run is then a row of
stitches on a fill of its colour, which is hard to see. A thread across another colour is easy to see and has
to be cut. Any hidden way comes before such a run. Where the jump thread would lie on its own colour the jump
stays. The strokes of a font file's glyph are left as they are: their route inside the glyph is found before
(`REQ-FONT-050`).

**A move sewn on only where its thread is hidden** (M13.98). Within the collapse length, 3 mm, plan
assembly would sew the move as one stitch (`REQ-ASM-002`), over bare fabric and over other threads too.
Between groups that automatic digitizing made, a move is sewn on only when it is 1 mm long at most, or
when it lies on the stitches of the group before it or the group after it. Every point along it, a half
cell apart, must lie within 0.3 mm of one of their stitches, half a thread's width and a little more. Only
the stitches near the move's middle are looked at. Any other move is a jump, which becomes a run where a
way is hidden. A jump sews our own lock at each end, the half stitch, as any jump does
(`stitchcraft_engine::moves::SEWN_ANYWHERE`, `ON`).

![The navy letters i, i and l over a blue band with 2 red bars, in the simple style, as main sewed them before M13.98: the moves from dot to stem, letter to letter and bar to bar are stitches across the fabric and the band.](../images/generated/auto-moves-main.png)

![The same letters with the rule. Each move from dot to stem and bar to bar is a jump drawn faint, with an orange ring for the lock at each end. The letters are joined at their foot by short sewn threads, since M13.122.](../images/generated/auto-moves.png)

A move sewn on whose stitch would show for 1 mm or more on another colour or on bare fabric becomes a run
where a way is hidden. Where none is, it stays a stitch. Before M13.98 every move within the collapse
length was such a move. M13.17 measured that a jump there left each traced dog 5 to 15 jump threads more,
and kept the stitch. M13.98 makes most of those moves jumps after all: a line of one thread across
another's stitching can't be taken out after sewing, and a jump thread can be cut.

**Measured** (2026-12-15, the experiment `x/letter-joins`, medians of main, the rule and C). On 90 unseen
pictures the thread past the drawn edge of logos falls from 1.01 to 0.56 mm (C 0.62), and of texts from
0.90 to 0.62 mm (C 0.63). Patches stay at 0.62 mm (C 0.53). Threads to cut on logos rise from 5 to 10, where
C leaves 18. On the 45 design pictures the rule adds 199 jumps and 1,383 stitches, every one a lock stitch:
7 stitches and 2.08 mm of thread a jump. On the 1,455 texts of the font corpus the thickest spot is higher
on 169 texts, 7 of them by more than 0.3 fills, and 2 are newly over 3.25. On the 31 design photos in the
photo style, 546 moves that lay on another thread's stitching become jumps, about 18 a photo. Threads to
cut rise from 67 to 79 at the median, where C leaves 247. The thickest spot moves from 4.06 to 4.13 fills at
the median, as the spot moves between grids, not by the locks.

**Alternatives measured.** The other digitizer's lock, 4 stitches of 0.4 mm, made 268 corpus texts thicker
than our half stitch does, and put a design picture over 3.25: our lock stays. Keeping sewn a move that the
stitching sewn later covers from end to end changed 12 of the 558 new jumps on the photos: the runs above
already sew such moves.

**Work.** Painting, the searches and the look at the stitches near each move share the work budget once for the whole design. Each cell of the
grids costs 100 units. The default budget then allows a design of 450 mm by 450 mm, and a larger design
gets the same memory at most. A stitch costs a unit for each cell of its box, and a search costs a unit
for each cell of its box and for each cell it looks at. The look at a move costs a unit for each stitch of
its 2 groups, and one for each stitch near it at each point looked at. When the work runs out, the moves from there on are sewn on or jumped as they
were, and `SC-I0914` names the element where it ran out.

**Measured before it was built** (2026-11-15, main `399f82b7`). The traced dogs left 76, 84, 73 and 96
jump threads, each a jump between 2 groups of one thread. Of those, 8, 9, 17 and 22 had a way hidden but
for its ends, and 14 to 23 more had a way that shows only on its own colour. For the others every way
crosses another colour that nothing later covers. No order of the shapes could leave fewer than 53, 58, 43
and 50, counted with every shape of a thread's run still to sew and free to start and end anywhere. The
lines that sew after the fills they border, and the last thread, have nothing sewn after them. The traced
pear's 2 jumps have no hidden way, and of the 6 of the badge `web/templates/alpine-night.svg` one has.

**Measured as built.**

| Picture | Jump threads before | Now | Thread in runs |
|---|---:|---:|---:|
| Traced pear | 2 | 2 | 0 |
| Dog on turf, 6 threads | 76 | 69 | 64 mm |
| Dog on turf, 9 threads | 84 | 79 | 28 mm |
| Running dog, 6 threads | 73 | 60 | 93 mm |
| Running dog, 9 threads | 96 | 83 | 109 mm |
| TS-13B, digitized half | 44 | 43 | 7 mm |

The dogs sew 18 to 52 stitches fewer than before, because the needle sews on into a run and out of it
without a lock. Their thread changes, their slivers and their stitches astray are as they were. TS-13A,
TS-13C and TS-13D sew as they did: their shapes of one thread lie apart on bare fabric.

**Measured with ways on its own colour** (2026-12-27, 70 logos, patches, words, photos and pets). The loose thread that
shows falls from 17,758 to 17,267 mm, by more than 10 mm on 11 pictures, and grows by as much on none. Jumps fall
from 2,906 to 2,835, and the thread changes stay. TS-13B's digitized half leaves 35 jump threads for 44. A search
up to 3 times the move and 30 mm showed 0.7 % less thread and changed letters that sewed well. The limit stays.

**Alternatives measured.** With
0.2 mm to spare in place of 0.4 mm the dogs left 0 to 5 jump threads fewer, with runs under the very ends
of a fill's rows. With a limit of 4 times the move and 20 mm, one dog of the 4 lost 2 more jumps, for
90 mm more thread. An order that sews next the shape with a hidden way to it could come nearer the 43 to
58 jumps that no order betters. The order is chosen before a stitch is generated, and what covers is read
from the stitches, so that is a step of its own.

## Settings

The rules' values are StitchCraft's own parameters, registered as any other
([parameter registry](params.md), [reference](../user/reference/params/auto.md)), since M13.7
(`REQ-AUTO-020`). Each rule goes by the settings of the shape it digitizes (`stitchcraft_engine::auto::AutoParams`):

The settings come in 3 tiers. The Auto effect's dialog shows the first 2, and the third is the rules' bounds,
which `stitch plan --set KEY=VALUE` sets on every shape digitized automatically, as a document can on one.
The [rules' reference](../user/reference/auto-rules.md) lists every setting with its default and its tier,
generated from the registry. The table below gives the dialog's settings and the rules each one changes.
The advanced settings are the rules' bounds and the limits of the measures, and each is described with
its rule on this page.

| Tier | Setting | Key | Rules |
|---|---|---|---|
| A shape | Stitch | `auto_stitch` | the stitch the shape sews as, where its parts can: left at `auto`, the rules choose |
| A design | Satin or fill | `auto_prefer` | leans the least slenderness, the most a width varies and the narrowest piece of a fill together, by half |
| A design | Fill uneven parts | `auto_fill_uneven` | whether a part of several lines whose width varies is filled |
| A design | Fill angle | `auto_fill_angle` | the angle of every fill made of the shape, and at 0 areas that touch are turned apart |
| A design | Outline round fills | `auto_fill_outline` | whether each fill sews [an outline](#an-outline-round-a-fill), read of the lowest shape |
| A design | Overlap | `auto_overlap_mm` | an area reaching under its neighbours and cut away under them, a satin column past a rail that a shape sewn after it runs along |
| A design | Extra width | `auto_extra_width_mm` | how far past its drawn edge the thread of every shape ends |
| A design | Leave out the background | `auto_ignore_background` | the background, read of the lowest shape |
| A design | Plain paper left out | `auto_paper` | the paper, read of the lowest automatic shape |
| A design | Base layer | `auto_base_layer` | whether the design sews one, read of the lowest shape whose settings read, as its other settings are |
| A design | Base layer's stitch length | `auto_base_stitch_length_mm` | its rows' stitches and their spacing |
| A design | Base layer keeps holes | `auto_base_keep_holes` | whether the outer shape keeps its holes |

A design's settings are a shape's too: VectorCraft's Auto effect on a group or a layer sets them on every
path inside it. The Auto effect's dialog held 13 rows after M13.16 and was 903 px tall in a window of 900.
With the bounds and the 2 limits of the measure left out it holds 12. M13.28 gave the outline's switch a
row, and the base layer's offset became an advanced setting to make room. No picture so far has needed
that fine adjustment changed, where the base layer's switch,
its stitch length and its holes each change what one sees.

The defaults are the values on this page, and MC-8 confirms or changes them. A shape that sets none of the
settings takes the defaults, and an automatic shape with a setting that doesn't read sews nothing
(`SC-E0101`). Each area reaches its own overlap under the shapes sewn after it, and its specks are its own
parts smaller than its smallest area, wherever they go. The narrowest satin column is the design's
`min_satin_stroke_width_mm`, one value for the whole design, and the underlay of a column's width (above)
is no setting.

An automatic element reads the settings before it is sewn as any stitch type, and the ordinary elements it
becomes don't ([parameter registry](params.md#settings-of-automatic-digitizing)). They are in no stitch
family's dialog, and a shape that sets them is still automatic. VectorCraft's Auto effect (M13.7) sets them
from its dialog for the paths it is on and those inside the group it is on, and with `--auto` every other
shape takes the defaults.

## A border round the design

A design that is made a patch gets its border after all of the above ([patches](algorithms/satin.md#patches)). The border goes by the elements that digitizing made,
and is none of them. So the order chosen for the threads leaves it last, and the thread between 2 parts never runs under it. When a design is planned again for
its thickness or its loose thread, the border is made again with it.

## Previews in VectorCraft

The Auto effect is a live effect like the plug-ins of each stitch family
([plug-ins](vectorcraft-integration.md#plug-ins)). VectorCraft runs a group's effects on each path inside
it (`REQ-VC-006`), so the effect on a traced group previews every path's stitches, each sewn as its width
says. A live effect is given its path and its paints alone. Like `stitch export`, it reads the path as an
area when a fill paints it, and as a line along its topmost stroke. Its preview shows each shape's
stitches without the overlaps, the merged specks or the order, which `stitch export` adds. VectorCraft
draws what a live effect returns with every paint of its object. The stitches come back as gaps in the area that
the fill fills when a fill paints the object, and as lines that its stroke draws otherwise.

Digitizing is most of a preview's work, from about 1,450 instructions a unit to 2,260 in VectorCraft
0.18.0's host, and a live effect has 50 million ([live-effect previews](vectorcraft-integration.md#live-effect-previews-within-v1-budgets)).
A square's takes 12,900 units, an L's 21,000 and a ring's 31,800. The auto level digitizes within eight
tenths of the budget, then shows each element made as auto shows its family's: a fill's top rows, and a
satin column's and a running stitch's every stitch. When that costs too much it shows the outline, as a
larger square, an L, a ring and most traced letters do. Exact shows every stitch, and outline the path,
a fill's shape whole. A preview that costs more than the level allows shows less, with `SC-I0810`, as the
other effects' previews do. The command line's preview always shows every stitch.

Tracing again replaces the group with a new one, without the effect. Apply the effect after the last
trace, or use `--auto`, which works without it.

## With VectorCraft's newer plug-in features

- **Exporters** (0.14, [P1](rfc-vectorcraft-abi-v2.md#p1-exporter-plug-ins)). File › Export › Export As › PES
  plans the document inside VectorCraft, and its `auto` option digitizes the objects without effects
  (M6.9). The flow is then trace and export, both in VectorCraft.
- **Effects in filter objects** (0.15, [P8](rfc-vectorcraft-abi-v2.md#p8-effects-and-stroke-style-in-filter-objects)).
  A filter could set on each path the effect of the family its width chose. The user then adjusts it in
  that effect's dialog.
- **Budget classes** ([P4](rfc-vectorcraft-abi-v2.md#p4-budget-classes-for-live-effects), still proposed for
  live effects). The Auto effect's previews of large shapes would get the heavy budget.

## Text in pictures

Text traced from a picture is shapes, and the rules for shapes sew its letters: strokes as satin columns,
small parts as running stitches. Small letters come out ragged, and neighbours that the tracing joined sew
as one blob. An embroidery font is drawn for the needle, and lettering sets text in one
([fonts](fonts.md#lettering)). M14.5 puts lettering where a picture's text is. A person marks the text and
says what it reads, since nothing here reads a picture. Spike M14.6 looks for a way to find and read the
text without a marker. A drawing's text that is still a text object sews without a marker: from M14.7 automatic
digitizing letters it ([text objects in automatic digitizing](fonts.md#text-objects-in-automatic-digitizing)).

The pass is `stitchcraft_svg::lettering::pictures`. It works on a design once a reader has made it and
before anything is digitized (`REQ-AUTO-063` to `REQ-AUTO-066`). What is left of the traced shapes is then
digitized as if the letters had never been traced, with its overlaps and its base layer.

### A stop before the longest jump threads

Several entry-level machines cut the thread at a thread change but at no jump. Every jump inside a colour then
leaves a thread on top of the design, and the longest run from one side of it to the other. For such a machine
planning puts a stop in the same thread before the longest of them (`REQ-AUTO-231`, M13.105,
`stitchcraft_engine::stops`). The machine cuts there and waits, and sews on when a person presses the start button.

<!-- shot: auto-jump-stops -->
| no stops, as before | a stop before the longest jumps, the default |
|:-:|:-:|
| ![A red disc with a navy square on each side and 2 small navy squares under it, as they sew on a machine that cuts no jump. Without stops, navy threads run on top of the design from square to square, one of them across the disc. With the stops, the default, the long threads are gone. The short one between the 2 small squares is left to cut., no stops, as before](../images/generated/auto-jump-stops-1.png) | ![A red disc with a navy square on each side and 2 small navy squares under it, as they sew on a machine that cuts no jump. Without stops, navy threads run on top of the design from square to square, one of them across the disc. With the stops, the default, the long threads are gone. The short one between the 2 small squares is left to cut., a stop before the longest jumps, the default](../images/generated/auto-jump-stops-2.png) |
<!-- /shot -->

**Which jumps.** A jump is measured by the part of its straight way that later stitches leave uncovered, since a
thread under later stitching doesn't show. A jump with 10 mm or more uncovered gets a stop, the longest first, 3 in a
design at the most. `auto_stop_jump_mm` and `auto_stops` set the 2 numbers, and 0 stops turns the rule off
(`REQ-AUTO-232`). Only jumps between elements that digitizing made are looked at, a font file's letters among
them. A design drawn with stitch settings of its own sews as set. A thread change or a stop that the design
has on the way already cuts the thread.

**Which machines.** The rule goes by one property of the machine's profile, how it trims
(`stitchcraft_plan::TrimSupport`). Only a profile that trims nothing gets the stops. Other machines trim every
jump over a length that a person sets on the machine, often between 1 and 50 mm, or trim where the file asks.
Their plans stay as they were.

**What the file has.** The PES and DST writers write every stop as a change to the same thread. So the stop
works wherever the machine cuts at a thread change, and the machine's screen shows one more step of the same
colour. A machine or a program set to merge steps of one colour drops the stop and leaves the jump thread as
before.

**The stitches stay as they were.** A jump already has a tie-off before it and a tie-in after it. The stops go
into the finished plan, after the cap, between the two. A letter's trial plans have none, because
they count its jumps.

**Measured** (2026-12-21, 76 design pictures, main, the rule and C). The uncovered jump thread falls from
28,587 to 22,319 mm, where C leaves 37,991. The 45 logos, patches and texts fall from 3,376 to 1,228 mm with 1.8
stops each. The 31 photos fall from 25,211 to 21,091 mm with 3 each: a photo has scores of jumps, and most stay
to be cut by hand. The longest thread falls from 40 to 10 mm at the median. On no picture is the sum or the
longest thread above main's. The stitches and the thickest spot are main's on all 76.

### The marker

A marker is a shape named `stitch:text` and the text, such as `stitch:text SAMPLE PATCH`. The name is an
object's name in VectorCraft's Layers panel, and an object's label in an SVG file, Inkscape's
`inkscape:label`. Both readers already give a shape's name to its element, so one pass serves both. The
marker needs a fill or a stroke, since a reader is given only objects that paint. It is never sewn.

| The marker is | Its area | The text |
|---|---|---|
| a closed shape, such as a rectangle | what its outline encloses | lies level across it |
| an open line with a stroke | what lies within half the stroke's width of the line, between its ends | follows the line, the letters' tops to the left of the way the line is drawn |

A line is for text on an arc, as round a badge. It is drawn through the middle of the letters in the
direction the text reads, with a stroke wide enough to cover them. The line says which way the letters
stand, which the letters' shapes alone don't say. A straight line drawn at a slant sets slanted text the
same way. Finding the arc from the letters without a line was left out: it is a guess where a drawn line
is not, and M14.6 decides whether text is found without help at all.

A font other than the default, and lettering's trims and sorted colours, follow the text in double quotes:
`stitch:text "SAMPLE PATCH" font=geneva_simple trim=word`. The font is named by its folder, as a Lettering
effect names one. It is found where the reader's fonts are
([lettering in VectorCraft](vectorcraft-integration.md#lettering)). The default is the font built into the
plug-ins. A setting that doesn't read is named with `SC-W1113`, and the marker is still used. The scale and
the spacing are found from the traced letters, so a marker doesn't set them.

From the command line, `--text LEFT,TOP,WIDTH,HEIGHT:TEXT` marks a rectangle (`REQ-CLI-020`). The 4 numbers
are percent of the box round the design's shapes. A traced picture's background is traced too, so that box
is the picture, and a share of it can be read off the picture whatever size it sews at:

```sh
stitch plan patch.png -o patch.pes --text '20,35,60,30:MATCH'
```

The text after the colon is written as a marker's name writes it. An option marks level text only. For
text on an arc, `--traced` writes the traced document, a line is drawn on it in VectorCraft, and the
document is planned. A picture with a transparent margin measures from what was traced, not from the
picture's own edge.

### Which shapes are the letters

Every subpath that lies wholly inside the marker is taken out, of every element. A subpath is one closed
outline. Image Trace keeps all the areas of one colour in one compound path, so a letter is a subpath of
its colour's path, not an object, and the hole it leaves in the colour round it is a subpath of that
colour's path. Taking both out removes the letter and closes the hole. An island of the background's
colour inside a letter, its counter, goes the same way. What is left of the background is its own outline,
so it sews whole under the lettering. A picture drawn in layers has no holes to close, and its letters are
taken out as whole objects.

So the background is told from the letters by reaching outside the marker. For what lies wholly inside, colours
are not compared, since a traced edge has specks of other colours along it.

**A letter at the edge** (M13.152). A person draws a marker a little tight, and a letter pokes out of it. Until then it stayed
as it was traced and the font sewed it as well, so the word read EDIYA COFFEEE. Now a subpath that crosses the edge is a
letter when 3 things hold:

- it is in the letters' thread, the one that painted the most of what lies wholly inside;
- the middle of its box is inside the marker;
- it stands in the letters' row, past it by at most a tenth of their height.

Its hole in the colour round it goes too, found by its box, within 0.1 mm on every side. The middle is asked for, not the share
of points inside, since a closed outline counts its first point twice, and one bar was judged by where its outline started.

Measured on 2026-12-29 on 22 words of 14 logos and patches, sewn 50 and 100 mm large: 5 words had letters that sewed twice, 17 outlines
at each size. None has now. The lettering of the other 17 words is as before. The hatching behind NATIONAL PARK SERVICE crosses 3 markers
with 26 to 30 outlines, in another thread than the letters, and stays. On one patch at 50 mm the closed hole changed the order
of the threads, and one is threaded once more.

Any other subpath that crosses the marker's edge stays as it was traced. When more than half of its points lie
inside, it may be a letter the tracing joined to something outside, and `SC-W1114` counts those. Points are those of the outline flattened within 0.05 mm
(`stitchcraft_engine::design::mark::FLAT`): a piece a tenth as tall as the shortest letter an embroidery
font sews still measures within 2 %.

### Size and place

What was taken out is measured along and across the line the text follows. A closed marker's line is
level, so along is across the page and across is up. The text is set once at the font's own size and
measured the same way. Then:

- **Height.** The scale, to a tenth of a percent, makes the box of what the text sews as tall as the box
  of what was taken out. The box holds parts that reach below the baseline, so a `p` in the text is
  measured with its tail.
- **Baseline.** The text's box is centred on the traced letters' box across the line. The baseline lies
  as far above the box's bottom as the text's lowest point lies below the baseline.
- **Width.** Every gap between 2 glyphs, a gap between words too, is widened or narrowed by one amount
  until the text is as wide as the traced letters. The amount is at most half the text's height wider
  and a tenth of it narrower. Past half a height a word reads as separate letters. Closer than a tenth,
  the strokes of neighbours sew over each other. The text is then centred on the traced letters along
  the line.
- **Too wide.** A text that is still wider, by more than a tenth of the traced letters' height, is set smaller
  until it is as wide as they are ([a text too wide for its place](#a-text-too-wide-for-its-place)).
- **Along an arc.** The baseline is the marker's line moved sideways to the baseline's distance, each
  corner of it pushed out along the line that halves the corner. Lettering along a path then places each
  glyph on it and turns it whole ([along a path](fonts.md#along-a-path)).

The scale stays within the heights the font sews at. Letters shorter or taller than that are set at the
nearest height the font sews, centred on the traced letters, and 2 warnings say so: lettering's own
`SC-W1106`, with the font's range, and `SC-W1115`, with both heights and both widths in millimetres.
`SC-W1115` is also said of a text set smaller to fit, and when the text ends up more than a tenth of the letters' height from their width.
The traced letters are not kept in such a case. Text at a height the font sews well reads better than a
blob, and the picture shows the difference.

A font that sews in one thread takes the thread that painted the most of what was taken out. A hole
counts against its thread, so the background, whose holes are as large as the letters, never wins. A font
of several colours keeps its own. The lettering's elements sew after the last element a subpath was taken
from, which puts them on the background. `SC-I1112` names each marker with the count of outlines taken
out, both heights, the text and the font.

### A text too wide for its place

Built in M13.150 (`REQ-AUTO-064`). An embroidery font's letters are often wider than a logo's. Until then a
text kept the traced letters' height whatever its width, so it ran past both ends of its place. On a badge
the first and last letters sewed on bare cloth beside it, and the badge sewed smaller, since the letters
counted in the design's size.

A narrower word that fits reads better than a tall one that doesn't. The height gives way. The gaps close
by a tenth of the text's own height first. Then the text is set at the scale that makes it as wide as the traced
letters. On an arc a smaller text's baseline moves towards the middle of the band, where the arc is longer or
shorter, so the scale is found again until it stays. The font's smallest height is the end of it: a text that is
too wide there stays too wide, and `SC-W1115` gives both widths. A text of one letter keeps its height.

Measured on 2026-12-29 on 22 words of 14 logos and patches, set in the font StitchCraft chose. Sewn 100 mm
large, 17 were too wide before, by 46 mm at the worst. One is now, by 8 mm: letters 3.2 mm tall, where the font
sews no smaller than 3.6 mm. Sewn 50 mm large, 18 were and 15 still are, for the same reason. A narrower font that
sews smaller fits 9 of those and the one at 100 mm ([Glacial Tiny](#the-font-chosen-by-the-letters-weight), M13.151).

### Markers that can't be used

Nothing is taken out before the lettering is set. A marker without text, one that encloses no area, one
with nothing wholly inside it, and one whose font isn't found, doesn't read or draws none of the text's
characters are each named by `SC-W1113` with the reason. The traced shapes then sew as they were, so a
design is never left with a hole and no text.

### What it sews

Measured as `stitch plan --auto` plans each picture, in Ink/Stitch Small Font, which sews from 3.6 to
15.2 mm. The thickness numbers are M13.29's
([how thick a design sews](#how-thick-a-design-sews)):

| Picture | Letters | Sewn as | Stitches | Jumps | Thickest spot, fills | At 3 fills or more, mm² |
|---|---|---|---|---|---|---|
| The lettered patch | 10 mm | traced | 4,669 | 10 | 5.5 | 150.5 |
| | | lettering | 4,615 | 6 | 5.1 | 128.5 |
| TS-13B's 4 words | 15, 10, 6 and 4 mm | traced | 2,941 | 27 | 5.1 | 32.0 |
| | | lettering | 3,317 | 12 | under 3 | 0 |
| The sample emblem, 100 mm, traced by VectorCraft 0.22 | 6.3 mm, on 2 arcs | traced | 25,934 | 36 | 7.5 | 681.5 |
| | | lettering | 25,138 | 24 | 6.4 | 614.2 |

The thickness doesn't get worse. Lettering lies on a whole background where traced letters were stacked
columns that overlap at their joints. The background has no overlap to reach under a letter any more.

Small Font's strokes are thinner than the bold block letters of TS-13B. At 15 and 10 mm the traced block
letters sew well as they are, and the lettering looks lighter than the picture. At 6 mm and below, and for
the emblem's letters, the lettering is the one that reads. From M14.8 a second, bolder font is built in,
and [the font is chosen by the letters' weight](#the-font-chosen-by-the-letters-weight).

### The font chosen by the letters' weight

The owner asked on 2026-11-16 why lettering that replaces big letters looks lighter than the picture.
The stitches were right. The one font built in was a light one. M14.8 measures how bold letters are and
builds in a bold font to choose by that measure (`REQ-AUTO-080`, `REQ-AUTO-081`).

**The measure** is the width of a stroke over the height of a letter, found the same way on a traced
outline and on a font's satin columns (`pictures::weight`). Each closed outline is taken at 48 places
evenly spaced along it. From each a ray goes straight into the shape, as far as the next edge. The side
that is in is the one where the ray meets the outlines an odd number of times. The stroke's width is the
median of those distances. The long sides of a stroke outweigh its ends and its joints, whose rays run
along the stroke and find its length. So an I and an O of one pen measure alike, which the area over the
outline's length doesn't give.

- **Traced letters** are the subpaths taken out of the thread that painted the most of them. The holes
  the letters leave in the colour round them belong to another thread and aren't measured. A letter drawn
  as a line is as wide as the line. The height is the one the lettering is fitted to.
- **A font** is measured on its capital letters A to Z. Each satin column's 2 rails are closed into an
  outline. The height is the median height of what each letter draws. Both are as drawn: a column's pull
  compensation and the thread's own width add to what sews, for traced letters as for a font's.

Measured so, at the fonts' own sizes, for the fonts of Ink/Stitch's library at `c7e3a05` that came into
question:

| Font | Licence | Stroke over height | Capital letters sew from, mm | To, mm |
|---|---|---|---|---|
| Barstitch regular | OFL | 0.096 | 12.2 | 36.5 |
| Ink/Stitch Small Font, built in | OFL | 0.125 | 3.8 | 16.2 |
| Ink/Stitch Medium Font | OFL | 0.126 | 12.1 | 24.2 |
| Geneva Simple Sans | CC BY-SA | 0.150 | 10.0 | 19.9 |
| Кирилиця, from Roboto | OFL | 0.175 | 7.9 | 28.8 |
| TT Directors | OFL | 0.186 | 9.3 | 25.9 |
| **Barstitch Bold, built in** | OFL | 0.188 | 12.5 | 32.5 |
| Glacial Tiny 60 AGS | OFL | 0.215 | 2.8 | 8.4 |
| Manga Impact | OFL | 0.244 | 8.6 | 43.2 |
| TT Masters | OFL | 0.271 | 9.0 | 27.1 |
| Ink/Stitch Masego | OFL | 0.275 | 13.9 | 20.9 |

And the traced letters:

| Picture | Letters | Stroke over height |
|---|---|---|
| The lettered patch, MATCH | 10 mm | 0.18 |
| TS-13B's 4 words | 15, 10, 6 and 4 mm | 0.18 |
| The sample emblem's 2 arcs, traced by VectorCraft 0.22 | 6.3 mm | 0.24 and 0.23 |

The block letters are drawn with strokes 18 percent of their height wide
(`testsheets::pictures::word`), and the measure finds that. Small Font is a third lighter than they
are. Barstitch Bold is within a twentieth of them.

**Why Barstitch Bold.** It is the nearest in weight to the block letters among the clean faces. It has
capital and small letters and 157 glyphs. Its licence file has a copyright line and no reserved name
([what was checked](fonts.md#fonts-built-into-the-plug-ins)). 2 fonts as bold sew smaller, and neither was
taken:

- TT Directors sews from 9.3 mm, which would hold the patch's 10 mm letters. It has capital letters only.
  Its licence file names a designer and no copyright holder, and says the font comes from a demo of a
  typeface that is sold. The OFL's notice needs a copyright line to carry.
- Кирилиця, drawn from Roboto, sews from 7.9 mm and has a copyright line. Its files are 3.4 MB, more than
  twice Barstitch Bold's, and an export that letters in it would read a glyph file of 2.5 MB.

TT Masters, from the same designer, sews from 9.0 mm, and its licence file is the same as TT Directors':
a demo of a typeface that is sold, and no copyright line.

Manga Impact and Masego are display faces, and bolder than the block letters by as much as Small Font is
lighter.

**The choice** (`pictures::ranked`). A marker that names a font is set in it. Without a font name, it is
given one of the fonts the reader's host offers, which are the fonts built in that the host has
([in VectorCraft](vectorcraft-integration.md#lettering)):

1. The fonts whose heights hold the letters' height come first. When none holds it, the fonts that sew
   nearest to it take their place.
2. Of those, the font nearest in weight to the letters is chosen, and the earlier in the list when 2 are
   as near. Letters without a width to measure take the earliest.
3. When the text is [too wide for its place](#a-text-too-wide-for-its-place) in that font, even at its smallest, the next
   nearest in weight is tried, and the first that fits is taken (M13.151). When none fits, the least too wide is.
   The next font is read only then, since reading a font is most of what a marker costs.

The height comes before the weight because a font sews only at the heights it was drawn for. Bold
letters set taller than the picture's would run into their neighbours and past the marker. A font's
heights are those of its capital letters: how tall it draws them, times its least and its greatest scale.

`SC-I1118` names the marker, the letters' height and weight, and the font with its weight, and says which
of 4 things happened. It gives weights to 2 places, as the fonts' are written down: 0.13, 0.19 and 0.21.

| The letters | Set in | The note says |
|---|---|---|
| 15 mm, strokes 0.18 | Barstitch Bold | it is the nearest in weight of the fonts that sew at that height |
| 15 mm, strokes 0.14 | Small Font | the same |
| 10 mm, strokes 0.18 | Small Font | Barstitch Bold is the nearest in weight and sews from 12.5 mm, and leaving the text unmarked sews the traced letters |
| 7 mm, strokes 0.18 | Glacial Tiny | the same as the first |
| 7 mm, strokes 0.13, too long for Small Font | Glacial Tiny | Small Font is too wide for the place of the letters, even at its smallest |
| 40 mm, any | Barstitch Bold | no font here sews at that height, and this one sews nearest to it |

**Glacial Tiny joined the 2** (M13.151) for words under 4 mm, which sew worst of all as shapes. Measured on 2026-12-29 on 22
words of 14 logos and patches, the words over a tenth of their height too wide for their place:

| The picture is sewn | On `main` | Set smaller to fit (M13.150) | With Glacial Tiny |
|---|---|---|---|
| 100 mm large | 17 | 1 | 0 |
| 50 mm large | 18 | 15 | 6 |

A text reader read 76 white words on a coloured ground, 19 words in 4 typefaces, from the stitches as drawn. The font is chosen
as above:

| Capital letters | On `main` | With Glacial Tiny |
|---|---|---|
| 2.5 mm | 27 | 46 |
| 2.8 mm | 34 | 51 |
| 3.2 mm | 56 | 59 |
| 3.6 mm | 72 | 68 |
| 4 mm | 73 | 72 |
| 5 mm | 71 | 76 |

At 3.6 mm Small Font reads better alone, but 65 of its 76 words are too wide for their place there, and 2 are now.
What a thread does on cloth at these heights only [a sew-out](../plan/machine-testing.md) shows.

The fonts' numbers are written in `stitchcraft_vectorcraft::lettering::HELD`, since a plug-in chooses a
font before it reads one. A build that has the fonts measures them again (`REQ-FONT-022`). With fewer
than 2 fonts offered there is nothing to choose, and the marker is set in the default font without a
note.

**Bold letters from 8.4 to 12.5 mm** are the gap. Barstitch Bold doesn't sew that small, nor Glacial Tiny that large, so Small Font
sets them at their own height. They look lighter than the picture, as before this step. The note
says from what height the bold font sews. Traced block letters sew well as shapes from about 10 mm, so
from 10 to 12.5 mm the person can leave the text unmarked. M13.148 found that a drawn logo's letters look best as shapes
from about 4 mm.

**A text object** has no traced letters. Its Lettering effect sews in the font it names, or in the
default font. Since M14.8 a bold text object sews in a bold font where one sews its height
([text objects in automatic digitizing](fonts.md#text-objects-in-automatic-digitizing)).

**Left for later.** M14.9 built `widen_percent` for bold letters under 12.5 mm
([below](#bold-letters-under-the-bold-fonts-heights)), and its automatic choice waits for the owner's
sew-out. The effect's dialog has no list of fonts.

### Bold letters under the bold font's heights

Barstitch Bold sews capital letters from 12.5 mm, the least scale its `font.json` gives, 0.5, times
the 25.0 mm it draws them at. Lettering keeps a scale within the font's `min_scale` and `max_scale` with
`SC-W1106`. Lettering on patches is often 6 to 12 mm tall and bold, and
there a marker or a bold text object gets Small Font's strokes whatever the drawing's weight. M14.9
measured the gap on the 62 letters and digits of both fonts, and 4 ways to close it, on 2026-11-20. The
probes are kept outside the repository, beside the hand-off of the step.

**The measures**, of each letter set alone and on a field 3 mm round it, with M13.50's cap:

- the stroke as sewn, the median length of the satin columns' top stitches with their pull compensation,
  given in millimetres and in heights of the capital letters;
- the narrowest column: the least of a letter's columns' median widths;
- counters: the holes in the thread's cover, 0.5 fills or more on a grid of 0.1 mm, against those the
  font sews at a large height. A counter is open to read when a circle 1 mm wide fits it, the narrowest
  satin column of digitizing;
- letters that run together: the parts of the cover of a sheet of 9 lines against the letters on them;
- the thickest spot, and the area at 4 fills or more on the field.

**Today.** Small Font sews every letter at every height from 5 to 14 mm. No stitch is under 0.3 mm, and no
letter's columns run into the next letter's. Its pull compensation, 0.2 mm on each side, is the same at every
height, so it sews heavier for its height the smaller it is set. Of the 22 counters of its letters:

| Capitals, mm | Stroke sewn, mm | Of the height | Narrowest column, mm | Counters open to read | Thickest, alone and on a field | On a field at 4 fills or more, mm² |
|---:|---:|---:|---:|---:|---|---:|
| 5 | 1.01 | 0.20 | 0.87 | 3, the A's closed | 3.65 and 4.90 | 2.0 |
| 6 | 1.12 | 0.19 | 0.96 | 8 | 4.21 and 5.09 | 3.2 |
| 7 | 1.25 | 0.18 | 1.05 | 16 | 3.95 and 5.03 | 2.8 |
| 8 | 1.38 | 0.17 | 1.15 | 16 | 3.72 and 5.16 | 4.0 |
| 9 | 1.51 | 0.17 | 1.24 | 19 | 3.93 and 5.14 | 4.0 |
| 10 | 1.63 | 0.16 | 1.33 | 21 | 3.93 and 5.22 | 6.8 |
| 11 | 1.74 | 0.16 | 1.43 | 22 | 3.76 and 5.05 | 8.5 |
| 12 | 1.85 | 0.15 | 1.52 | 22 | 4.35 and 4.99 | 13.5 |
| 14 | 2.08 | 0.15 | 1.71 | 22 | 3.80 and 4.94 | 14.2 |

Barstitch Bold at 13 mm sews strokes 3.06 mm wide, 0.24 of the height, with 19 of its 21 counters open to
read, 5.78 fills at its thickest on a field and 64 mm² at 4 fills or more. 18 of the 64 letters of the
sheet touch the next one there, 8 at 16 mm. The font's spacing is drawn tight, and its 0.3 mm of pull
compensation on each side closes it at its least height.

So the gap is narrower than the heights say. At 6 mm Small Font sews strokes 0.19 of the height wide, as
heavy for their height as the traced block letters are drawn (0.18). The difference grows with the height,
to 0.15 against Barstitch Bold's 0.24 at 12 mm.

**The candidates.** Each was planned at every height from 5 to 14 mm. At 6, 8, 10 and 12 mm, stroke
in heights, counters open to read (of 21 for Barstitch Bold, 22 for Small Font), counters closed, the area at
4 fills or more on a field, and the letters of 64 that touch the next:

| Candidate | 6 mm | 8 mm | 10 mm | 12 mm |
|---|---|---|---|---|
| Today, Small Font | 0.19, 8, none, 3, none | 0.17, 16, none, 4, none | 0.16, 21, none, 7, none | 0.15, 22, none, 14, none |
| A, Barstitch Bold set below its least scale | 0.29, 0, 7 closed, 50, 54 | 0.26, 4, a and e, 41, 49 | 0.25, 15, none, 56, 40 | 0.24, 18, none, 57, 24 |
| A2, as A with its pull compensation scaled with the height | 0.24, 0, A a e, 17, 52 | 0.24, 3, none, 29, 40 | 0.24, 17, none, 40, 35 | 0.24, 18, none, 58, 24 |
| B, Small Font with columns widened 33 % | 0.26, 3, A e 4, 35, 2 | 0.25, 14, the 4, 44, none | 0.24, 18, none, 62, none | 0.23, 20, none, 84, none |
| B2, Small Font with columns widened 20 % | 0.23, 3, A and 4, 17, none | 0.22, 16, none, 22, none | 0.21, 19, none, 39, none | 0.20, 21, none, 48, none |

A column widened by a percent gains that part of its width on each side, the effect of Ink/Stitch's
`pull_compensation_percent` added to the glyph's own. Every candidate sews its columns 1 mm wide or more
from 6 mm up and its stitches 0.3 mm long or more, and every letter plans. The thickest spot on a field stays between 5.0 and 5.9
fills in all of them. Barstitch Bold sews 5.78 at 13 mm today.

Where each fails:

- **A and A2** run the letters together. Barstitch Bold's letters touch at 13 mm already, and below it
  more of them do: 35 of 64 at 10 mm with A2, 40 at 8 mm. The counters of a and e close under 9 mm in A, and
  in A2 every counter is still a hole down to 7 mm but under 1 mm wide, too small to read once sewn. A
  wider letter spacing would part the letters and make the word longer than the traced one it replaces.
- **B** closes the 4's counter at 8 and 9 mm, and leaves 14 counters of 22 open to read at 8 mm against
  16 today. It doubles the area at 4 fills or more against B2.
- **B2** keeps today's counters from 8 mm up, 16 of 22 at 8 mm and 21 at 12 mm, and keeps the letters
  apart. Under 8 mm it closes the A and the 4 and leaves 3 of 22 open to read at 6 mm, against 8 today. It
  is a little lighter than Barstitch Bold, 0.20 to 0.22 of the height against 0.24.

**A third font.** Ink/Stitch's library, read at `c7e3a05`, has no bold font for 6 to 12 mm. Its small fonts
end at 8.4 to 9.0 mm by their own ranges, and its medium ones start at 9 to 12. Glacial Tiny 60 AGS (OFL)
is the boldest small one, strokes sewn 0.22 of the height at its greatest size, 8.4 mm by its range, and sews 5.4 fills at
its thickest alone and 6.8 on a field, with 559 mm² at 4 fills or more on a field at that size. Excalibur
Small says it is in the public domain, and its narrowest columns sew 0.53 mm wide. None of them was measured for weight
by M14.8's measure, and none is a better start than the 2 fonts built in.

**What the trade does.** Digitizers put the narrowest satin column at about 1 mm, the needle's width,
and 1.5 mm in a font made for embroidery
([ASI](https://members.asicentral.com/news/how-to/may-2018/keep-your-small-letters-crisp/),
[ZSK](https://www.zsk.de/en/services/how-to-overview/small-embroideries.php),
[Embrilliance](https://embrilliance.com/Help/Platform%20Win%201169/digitizingtipsforfontcreation.htm)).
Columns of small letters are widened, the counters opened and the underlay left out or kept to a centre
walk
([Impressions](https://impressionsmagazine.com/how-to-digitize-small-lettering/)). A quarter inch, 6 mm, is
the usual least height of text in 40-weight thread, and finer thread or a run-stitch font goes below it, a
continuous run at about 3 mm
([Ignition Drawing](https://web.archive.org/web/2026/https://www.ignitiondrawing.com/blog/Small-Lettering-Guide-Part-2)). A font's least
size, such as 6 mm for a serif text font, is given with the font
([Hatch](https://hatchembroidery.com/resources/blog/choosing-the-right-size-embroidery-lettering-for-your-project)).
No source gives a least size for counters. The 1 mm used here is the narrowest column's.

**The design** (`REQ-FONT-024`, `REQ-AUTO-140`, `REQ-AUTO-141`). The setting is built, and off by default.
**`widen_percent`** is a lettering setting of StitchCraft's own beside Ink/Stitch's, from 0 to 50 and 0 by
default. With 20, a satin column 1 mm wide sews 0.2 mm wider on each side: lettering adds the value
to the `pull_compensation_percent` of every satin column it places. Running stitches and fills don't
change, and a value outside 0 to 50 is set at the nearest with `SC-W0102`, as the parameters' registry
holds a value in its range. A glyph's own value that doesn't read stays, for the planner to refuse. At 0
a text sews as it did before. `stitch lettering --widen-percent`, the Lettering effect's dialog and its
record take it by that name.

The 2 automatic choices (`REQ-AUTO-140`, `REQ-AUTO-141`, planned) wait for the owner's sew-out to confirm
their limits:

- **A marker** with letters bolder than their font and too small for a bolder one has its text widened.
  The percent is 50 × (the letters' weight over the font's, less 1), rounded and at most 20. A widening under 5 % is left out. Letters under 8 mm are set as today,
  since a widened Small Font closes its counters there. `SC-I1118` gives the percent, or says why
  the letters aren't widened.
- **A bold text object** that the bold font can't sew at its height sews in the default font widened as
  far toward the bold font's weight, with the same limits and the same note.

B2 opens as many counters as today's Small Font from 8 mm up, measured on all 62 letters and digits, and
that sets the 2 limits, 20 % and 8 mm. A sew-out confirms them or moves them, as it does a profile's values.

**The build's numbers.** Measured on 2026-11-20 with the setting itself, on Small Font's 62 letters and
digits. Each cell gives the stroke in heights, the narrowest column in mm, counters open to read of 22, the
thickest spot alone and on a field in fills, and the area at 4 fills or more on a field in mm²:

| widen_percent | 8 mm | 10 mm | 12 mm |
|---|---|---|---|
| 0, today | 0.17, 1.15, 16, 3.72 and 5.16, 4 | 0.16, 1.33, 21, 3.93 and 5.22, 7 | 0.15, 1.52, 22, 4.35 and 4.99, 14 |
| 10 | 0.20, 1.30, 16, 4.04 and 5.14, 10 | 0.19, 1.52, 19, 4.50 and 5.24, 19 | 0.18, 1.74, 21, 4.25 and 5.34, 27 |
| 20 | 0.22, 1.45, 16, 4.25 and 5.24, 22 | 0.21, 1.71, 19, 4.13 and 5.27, 39 | 0.20, 1.97, 21, 4.31 and 5.30, 48 |

They match prototype B2. Small Font's glyphs don't set a pull compensation in percent, so the prototype's
value equals the setting's. All 22 counters of the set are holes in the thread, though the A, the B, the a, the e and the 4 keep
theirs under 1 mm, and at 8 mm and 20 % the R joins them. The 64 letters stand apart, and the narrowest gap
between 2 letters falls from 1.5 to 1.0 mm at 8 mm. Every stitch is 0.3 mm or longer.

**A finding for the sew-out.** Barstitch Bold's letters touch at its least heights today, as measured
above. This step leaves its spacing as it is, and MC-8 shows whether the touching shows in thread.

### Decisions for the owner

Each has a recommendation, which the step took.

- **A name marks the text.** The marker is a shape or a line with a name, as every other marker in a
  VectorCraft document is. A dialog of its own would need a filter, and a filter can't keep a shape's
  settings before VectorCraft 0.15. Recommended: the name.
- **A line through the letters for an arc.** The other choice is to find the arc from the letters, which
  can't tell which way they stand. Recommended: the drawn line.
- **Letters no font sews as tall** are set at the nearest height the font sews, with 2 warnings. The other
  choice leaves them traced. Recommended: lettering, since small traced letters are the ones that sew
  worst.
- **The limits of the spacing**, half a height wider and a tenth narrower, are starting values that no
  sew-out has confirmed. The lettered patch that [machine testing](../plan/machine-testing.md) sews both
  ways from M14.5 can show them.
- **`--text` in percent of the design's box.** Pixels of the picture are the other choice, and need the
  picture's size, which `stitch` didn't read when this was decided. Recommended, and taken: percent.
- **A bolder font built in.** Decided on 2026-11-16: the owner asked for one, and M14.8 built in
  Barstitch Bold.
- **Bold letters from 6 to 12.5 mm**, which the bold font doesn't sew, are set in Small Font at their own
  height, with a note. The other choices are to leave them traced, which sews badly under 10 mm, and to
  set them in the bold font at 12.5 mm, taller than the picture has them. Recommended, and taken: the light
  font and the note.
- **Bold letters from 8 to 12.5 mm** (M14.9). The recommendation is Small Font with its columns widened
  ([bold letters under the bold font's heights](#bold-letters-under-the-bold-fonts-heights)), by at most 20 %
  and from 8 mm. Its counters open as today's do, and its letters stand apart. Barstitch
  Bold set below its least height is bolder and runs its letters together. A third font from Ink/Stitch's
  library is the other choice, and none of them sews at 9 to 12 mm by its own range. MC-8 sews the
  candidates side by side.
- **A text object's bold weight.** Recommended in M14.5: it doesn't choose the bold font, so documents sew
  as they did. M14.8 changed that, and a bold text object sews in the bold font where it can
  ([text objects in automatic digitizing](fonts.md#text-objects-in-automatic-digitizing)).

## Marks that keep parts

Automatic digitizing decides by geometry and measures alone which small shapes are specks to merge (step 4 of
[Neighbours](#neighbours)) and which thin lines merge into their neighbours (step 3, and
[merging by likeness](#merging-by-likeness)). [Details last](#details-last) decides by geometry too which parts
sew last. Geometry can't know which small part a person cares about. The same speck is noise in one picture and
the point of another, such as a bird's eye or the dot over a letter, and in other pictures a flower's centre or
a window. M13.39 lets the person say so with a mark, which works on any subject and names none.

### The rule

A mark is an area of the design. Automatic digitizing sews the parts that lie wholly inside it by their width,
where it would merge them, and changes nothing else (`REQ-AUTO-104` to `REQ-AUTO-107`).

- **Which parts.** The parts of the automatic areas as the layers leave them once flattened (step 2), each one
  connected piece of one area with its holes. The speck and line steps look at these pieces. A part is inside
  a mark when every point of its outline is, flattened within 0.05 mm as a text marker's subpaths are.
- **Specks.** Automatic digitizing doesn't merge a marked speck into the area beside it, or leave it out. It
  sews by its width, as a larger part does. Narrower than the narrowest satin stroke everywhere, it is a
  running stitch along its middle, and wider, satin columns or a fill. A speck of 0.8 mm², 1.6 mm by 0.5 mm,
  sews a running stitch 1.6 mm long.
- **Thin lines.** A marked thin line sews as a line in its own thread, whatever the likeness bound
  (`auto_min_likeness`).
- **Colour.** Merged, a part sews in its neighbour's thread, and marked, in its own. The threads of a picture
  are the trace's, and a mark doesn't change them.
- **Partly inside.** Automatic digitizing decides a part that crosses the mark's edge as if there were no mark,
  since a part cut at the mark's edge would sew an edge the picture doesn't have. A person who wants it drawn
  draws the mark larger.
- **Left alone.** The rules of the background, the flattened layers, the widths, the order, the overlaps, the
  base layer and the cap on thickness go as without a mark. The order they find can differ, since every part
  sewn is a shape more ([what marks sew](#what-marks-sew)). A marked part reaches under its neighbours, and
  they reach under it, as for any part. A speck or a line outside the mark may still merge into it. Details
  last stays its own setting: a marked detail sews last when `auto_details_last` is on, as it would unmarked.
  The mark doesn't name a stitch. For another stitch, a person gives the part its own effect, as for any
  shape.

One mark covers what the row of M13.39 asked: a marked part's lines and specks don't merge, and it sews by the
rule of its width. A second mark, to merge what the rules sew, isn't proposed, since the pictures measured
didn't need one.

### Drawing a mark

A mark is a shape named `stitch:keep`, or `stitch:keep` and a note of the person's own, such as `stitch:keep
left eye`. The name is read as every marker's: in any case, after any white space. Its area is read as a
[text marker's](#the-marker) is, by the same code. A closed shape's area is what its outline encloses. For an
open line with a stroke, it is the band within half the stroke's width of the line, between its ends. A line suits a whisker or a twig. The mark needs a
fill or a stroke, since a reader is given only objects that paint, and a rectangle or an ellipse drawn with a
stroke and no fill shows the picture under it. It is never sewn.

- **In VectorCraft**, the person draws the mark with VectorCraft's own tools over the traced picture and names
  it in the Layers panel. VectorCraft's plug-in ABI v1 has no canvas tools. A group or a layer so named is not
  a mark, and `SC-W0807` says so (`REQ-VC-031`).
- **In an SVG file**, the mark is an element whose `inkscape:label` is the name.
- **From the command line**, `--keep LEFT,TOP,WIDTH,HEIGHT` marks a rectangle in percent of the box round the
  design's shapes, as `--text` does, read by the same code (`REQ-CLI-021`). The marks are named `keep-1`,
  `keep-2` and so on, and a bug-report bundle keeps them with the rules' settings.

```sh
stitch plan bird.png -o bird.pes --keep '62,18,6,5'
```

**Read when the design is planned.** The roadmap's row planned an Apply Marks command. Instead a reader takes
the marks out of the design's elements and gives them to the design, as it reads text markers, so `stitch`,
File › Export and the bug report each read them on every plan. A command would copy what the names already say,
and its result would go stale when the picture is traced again. The Auto effect's preview shows each shape
alone and doesn't merge, so it looks the same with a mark or without one
([previews](#previews-in-vectorcraft)).

### Where it runs

The readers take each mark out of the design's elements and give it to the design, with its id
(`stitchcraft_engine::design::mark::Mark`, `mark::taken_out`). An object painted with a fill and a stroke
is read as 2 elements of one path, and is one mark. The reading of a marker's area lies in the engine
(`design::mark::Area`), and the text markers of `stitchcraft_svg::lettering::pictures` use it from there.
Planning reads each mark's area once (`auto::marks`), with the budget's work to itself. Automatic
digitizing tests a part against the marks where a step would take the part away: in the width rules, which
leave a speck in its area's fill (`auto::narrow`), and in the steps of thin lines (`auto::neighbours::lines`)
and of specks (`auto::neighbours::specks`). The step of thin lines tests every part of every automatic
area, so that each mark knows what it holds. Testing a part costs a unit for each mark, and where the box
round the part lies in the box round the mark, a unit for each of the part's points and each segment of
the mark, charged to the budget that step has for the part. A part that needs more is decided as if there
were no mark, and `SC-I0916` says so. Without marks, nothing is tested and nothing is charged.

`SC-I0916` names each mark with the parts that lie wholly inside it, and how many of them sew that would have
merged, as specks and as thin lines. `SC-W0917` names a mark that encloses no area, a mark with no part wholly
inside it and a mark in a design without an automatic shape, which then sews as without it.

### What marks sew

Measured on 2026-11-19 with the build, on `main` with M13.35's cap and before M13.45, so with both
`auto_min_likeness` and `auto_details_last` off (`stitch plan --auto`'s numbers, as M13.41's
measure and M13.29's count them, and the stitches of the PES file read back). No picture is a goal: one
procedure marked each, never an eye. Each picture was planned without marks. Its 3 largest parts that the
plan loses ([likeness](#likeness)) were then each marked by the box round them, grown by 0.5 mm, as a person
draws a rectangle round an eye. A picture that loses none was marked round its 3 smallest parts, and TS-13A
round 3 of the specks it merges.

| Picture | Marks | Likeness | Parts kept | Thickest spot, fills | At 3 fills or more, mm² | Jump threads | Thread changes | Stitches | Export's count | Specks merged | `SC-I0915` notes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Dog on turf, 6 threads | none | 0.814 | 75 of 97 | 4.00 | 137.25 | 57 | 8 | 9,985 | 9,985 | 0 | 22 |
|  | 3 | 0.832 | 78 of 97 | 4.00 | 130.50 | 59 | 8 | 10,045 | 10,045 | 0 | 19 |
| Dog on turf, 9 threads | none | 0.779 | 83 of 111 | 4.00 | 150.75 | 58 | 12 | 10,675 | 10,675 | 0 | 29 |
|  | 3 | 0.814 | 87 of 111 | 4.00 | 154.75 | 62 | 12 | 10,856 | 10,856 | 0 | 25 |
| Running dog, 6 threads | none | 0.898 | 66 of 77 | 4.00 | 129.00 | 49 | 8 | 11,077 | 11,077 | 0 | 14 |
|  | 3 | 0.942 | 69 of 77 | 4.00 | 134.50 | 52 | 8 | 11,170 | 11,170 | 0 | 11 |
| Running dog, 9 threads | none | 0.921 | 88 of 100 | 4.00 | 176.50 | 64 | 11 | 12,369 | 12,369 | 0 | 15 |
|  | 3 | 0.938 | 91 of 100 | 4.00 | 190.00 | 67 | 12 | 12,473 | 12,473 | 0 | 12 |
| Pear | none | 1.000 | 5 of 5 | 3.86 | 13.00 | 2 | 2 | 4,660 | 4,660 | 0 | 0 |
|  | 3 | 1.000 | 5 of 5 | 3.86 | 13.00 | 2 | 2 | 4,660 | 4,660 | 0 | 0 |
| Lettered patch | none | 1.000 | 8 of 8 | 3.98 | 40.25 | 8 | 2 | 4,026 | 4,026 | 0 | 0 |
|  | 3 | 1.000 | 8 of 8 | 3.98 | 40.25 | 8 | 2 | 4,026 | 4,026 | 0 | 0 |
| TS-13A | none | 1.000 | 16 of 16 | 3.99 | 23.75 | 18 | 2 | 11,513 | 11,513 | 7 | 0 |
|  | 3 | 1.000 | 16 of 16 | 3.99 | 23.75 | 23 | 3 | 11,563 | 11,563 | 0 | 0 |
| TS-13B | none | 1.000 | 31 of 31 | 3.85 | 4.25 | 46 | 4 | 6,895 | 6,895 | 0 | 0 |
|  | 3 | 1.000 | 31 of 31 | 3.85 | 4.25 | 46 | 4 | 6,895 | 6,895 | 0 | 0 |
| TS-13C | none | 1.000 | 11 of 11 | 3.96 | 95.75 | 13 | 4 | 6,064 | 6,064 | 0 | 0 |
|  | 3 | 1.000 | 11 of 11 | 3.96 | 95.75 | 13 | 4 | 6,064 | 6,064 | 0 | 0 |
| TS-13D | none | 1.000 | 14 of 14 | 3.97 | 50.75 | 12 | 3 | 7,994 | 7,994 | 0 | 0 |
|  | 3 | 1.000 | 14 of 14 | 3.97 | 50.75 | 12 | 3 | 7,994 | 7,994 | 0 | 0 |
| TS-13E | none | 1.000 | 18 of 18 | 3.39 | 2.50 | 5 | 2 | 2,716 | 2,716 | 0 | 0 |
|  | 3 | 1.000 | 18 of 18 | 3.39 | 2.50 | 5 | 2 | 2,716 | 2,716 | 0 | 0 |
| Badge, abutting | none | 1.000 | 3 of 3 | 3.01 | 0.00 | 0 | 2 | 3,431 | 3,431 | 0 | 0 |
|  | 3 | 1.000 | 3 of 3 | 3.01 | 0.00 | 0 | 2 | 3,431 | 3,431 | 0 | 0 |
| Badge, stacked | none | 1.000 | 3 of 3 | 3.01 | 0.00 | 0 | 2 | 3,431 | 3,431 | 0 | 0 |
|  | 3 | 1.000 | 3 of 3 | 3.01 | 0.00 | 0 | 2 | 3,431 | 3,431 | 0 | 0 |
| Emblem, abutting | none | 1.000 | 6 of 6 | 3.57 | 1.25 | 2 | 3 | 4,997 | 4,997 | 0 | 0 |
|  | 3 | 1.000 | 6 of 6 | 3.57 | 1.25 | 2 | 3 | 4,997 | 4,997 | 0 | 0 |
| Emblem, stacked | none | 1.000 | 6 of 6 | 3.39 | 1.00 | 2 | 3 | 4,998 | 4,998 | 0 | 0 |
|  | 3 | 1.000 | 6 of 6 | 3.39 | 1.00 | 2 | 3 | 4,998 | 4,998 | 0 | 0 |
| Button | none | 1.000 | 9 of 9 | 3.96 | 2.75 | 0 | 2 | 1,847 | 1,847 | 0 | 0 |
|  | 3 | 1.000 | 9 of 9 | 3.96 | 2.75 | 0 | 2 | 1,847 | 1,847 | 0 | 0 |
| Marked patch | none | 1.000 | 5 of 5 | 3.95 | 14.25 | 1 | 3 | 4,077 | 4,077 | 0 | 0 |
|  | 3 | 1.000 | 5 of 5 | 3.95 | 14.25 | 1 | 3 | 4,077 | 4,077 | 0 | 0 |
| Magnolia | none | 0.480 | 233 of 496 | 4.00 | 441.75 | 155 | 9 | 34,258 | 34,258 | 1,522 | 277 |
|  | 3 | 0.504 | 246 of 496 | 4.00 | 490.25 | 184 | 9 | 35,092 | 35,092 | 1,441 | 264 |
| Coleus | none | 0.454 | 395 of 841 | 4.22 | 851.50 | 237 | 12 | 56,886 | 56,886 | 3,250 | 487 |
|  | 3 | 0.461 | 401 of 841 | 4.22 | 877.25 | 282 | 12 | 57,527 | 57,527 | 3,175 | 480 |
| Goose | none | 0.483 | 167 of 342 | 4.00 | 482.50 | 95 | 8 | 36,668 | 36,668 | 1,486 | 184 |
|  | 3 | 0.493 | 171 of 342 | 5.09 | 492.75 | 114 | 8 | 37,160 | 37,160 | 1,453 | 180 |
| Castle | none | 0.434 | 81 of 191 | 4.00 | 221.75 | 54 | 8 | 26,201 | 26,201 | 1,334 | 116 |
|  | 3 | 0.449 | 85 of 191 | 4.00 | 230.25 | 69 | 8 | 26,715 | 26,715 | 1,302 | 112 |

- **The marked parts sew.** Of the 48 parts the likeness measure finds inside the marks of the dogs and the
  photos, 47 sew. The other, a part of 5 mm² in the goose, sews as a line that shows less than half its area. Each photo's
  likeness rises, by 0.007 for the coleus to 0.044 for the running dog in 6 threads.
- **The pictures whose marks merge nothing sew as without them,** stitch for stitch: the pear, the lettered
  patch, TS-13B to TS-13E, the badges and emblems traced either way, the button and the marked patch. No part
  lies wholly inside a mark of the lettered patch or inside any of TS-13C's 3, since the part the likeness
  measure sees is a piece of a larger area, and `SC-W0917` says so. TS-13A sews all 7 of its marked specks
  as short running stitches, with 5 more jump threads, 1 more thread change and 50 more stitches. 96 of its stitches far from the marks
  start or end elsewhere.
- **Outside the marks, a traced photo sews in another order.** Each marked part is an element of its own,
  and the order of the whole design ([sewing order](#sewing-order)) is found again. Of the stitches more than
  2 mm from every mark, 51 to 1,394 of a dog and 1,629 to 7,468 of a photo start or end elsewhere. So the
  area at 3 fills or more moves both ways, from 6.75 mm² less on the dog on turf in 6 threads to 48.5 mm²
  more on the magnolia.
- **The cap holds but for one spot.** Every picture sews at most 4 fills where it did, but the goose: a
  spot about 19 mm from its marks sews 5.09 fills, where one shape of grass lays 2.6 fills by itself, and
  `SC-W0913` names it "above the cap". The coleus sews 4.22 fills with marks and without them.
- **Marked specks cost jump threads.** The boxes round the parts of a traced photo take in specks of the
  trace's noise too: 32 to 84 of them in a photo's 3 marks, and 4 to 13 thin lines. They cost the photos 15
  to 45 jump threads. The dogs' marks took in no speck, and cost 2 to 4.
- **What it costs to plan.** Without marks nothing is tested, and every picture sews as on `main`. With
  the pear's 3 marks, `stitch export --keep` took 1,074,680 instructions more of 3.18 billion (0.03 %),
  testing every part of every area against the marks, and wrote the same file. With the marks of the
  running dog in 6 threads it took 3.4 % more, 29.38 billion, for the parts that now sew and the new order
  (callgrind, a build at opt-level 1).

### Decisions

The owner's choices of 2026-11-18, each the one recommended. The owner confirmed the 4th, that marks keep
specks too, on 2026-11-18.

- **One mark, `stitch:keep`.** The row asked that a marked part's lines and specks don't merge, and that it
  sews by its own rule. That is one rule, so one mark does both. Other names were `stitch:detail`, which
  suggests the order of [details last](#details-last) that a mark doesn't change, and `stitch:favour`, which
  doesn't say what it does. Chosen: `stitch:keep`.
- **Read when planned, with no Apply Marks command,** as text markers are. Chosen: no command.
- **Wholly inside.** Automatic digitizing decides a part crossing the mark's edge as if it were unmarked. One other
  choice sews a part when most of it is inside, which is a guess. Another cuts a part at the edge, which sews an
  edge the picture doesn't have. Chosen: wholly inside, as text markers take their letters.
- **Marks sew specks too.** The row asked that a marked part's specks don't merge, and a dot under 1 mm², such
  as the light in an eye, is a speck. A mark also takes in the specks of a trace's noise, which cost the photos
  7 to 39 jump threads and no likeness. The other choice sews marked thin lines and merges specks.
  Chosen: sew specks, since a mark is the person's word. `SC-I0916` counts the specks, so a person can
  draw a tighter mark.
- **A marked speck sews by its width,** usually a short running stitch. The other choice is a fill, which sews
  a knot under 1 mm². Chosen: by its width.
- **The rest of a photo may sew in another order.** Each marked part is a shape more to order. Holding the
  rest of the order fixed would need a second order for marked designs. Chosen: accept it, and let
  M13.35's cap bound the thickness, as for details last and likeness.
- **Details last stays its own setting.** A mark could also sew its parts last. That moves fills, which can
  thicken a spot elsewhere, as M13.40 measured. Chosen: marks don't change the order. Details last is
  its own setting, off by default since M13.48.

### What isn't built

- The Auto effect's preview in VectorCraft shows each shape alone, so it can't show what a mark sews. The
  exported file and its preview picture do.
- A mark that merges what the rules sew, or that names a stitch.

## A guide on one shape

Automatic digitizing chooses the rows of each fill by geometry: every fill has the rows of `auto_fill_angle`,
or is [turned apart](#areas-that-touch-sew-at-angles-apart) from those it touches.
No rule can know the form that the rows of fur or a ribbon follow. The person draws it. Before M13.24 a guided fill needed the shape taken out of automatic digitizing by hand,
which lost its overlaps with its neighbours, the base layer under it and its place in the sewing order. A
guide keeps all of them, and works on any subject without naming one.

### The rule

A guide is a line the person draws over the picture. Each filled part of an automatic area that the line
crosses sews as a guided fill whose rows follow it. The other parts and the steps after them sew as
without the guide (`REQ-AUTO-109` to `REQ-AUTO-111`).

- **Which parts.** The parts the rules by width leave filled ([stitch types by width](#stitch-types-by-width)):
  the broad parts of an area, its compact and uneven parts, and the broad pieces of a part split by width. A
  part follows a guide when a stretch of the guide's line lies inside it where the area shows. An area
  digitized whole under the details that fill its holes ([neighbours](#neighbours), `REQ-AUTO-023`) shows only round them, so a
  guide drawn over a detail steers the detail and leaves the area under it alone. Specks, under the smallest area
  `auto_min_area_mm2`, stay in the area's fill and merge as before.
- **The parts it crosses.** Unlike a mark, which keeps the parts lying wholly inside it, the guide steers the
  parts it crosses. The guided fill lengthens the guide straight on at both ends until its rows cover
  the whole part ([guided fill](algorithms/guided.md)). A guide that crosses only a corner of a large part steers all of
  it. The person sees that in the exported file's preview and draws the guide again.
- **Parts sewn along their middles keep their stitches.** A satin column already lays its stitches across
  its width, which follows the part's form, and a running stitch follows its centre line. Such a part
  sews the same stitches when a guide crosses it, and `SC-I0918` counts it.
- **2 guides on one part.** The part follows the guide drawn last, the one a person sees on top. Blending
  2 guides would guess what the person meant.
- **One element for each area and guide.** The parts of one area that follow one guide are one element,
  since a guided fill sews several parts nearest the needle first. These elements come after the area's
  other elements, its fill and its parts sewn along their middles, in the order the guides are drawn, so
  that the other elements keep their names. The first element of an area keeps its name and the others are
  numbered, so a guided fill is the area's own element when nothing else of the area sews. The area keeps
  its thread.
- **Left alone.** The background, the flattened layers, the specks and the thin lines go as without a guide,
  and so do the rules by width, the overlaps, the base layer and the cap on thickness. The guided fill takes
  its own defaults and the area's other settings. The base
  layer keeps its rows across `auto_fill_angle`, so under a guided fill it lies at an angle that changes
  along the rows. Each element a guide makes is a shape more to order, so the order can change
  ([what guides sew](#what-guides-sew)).

### The guide's line

The guide's line is its first subpath, as a guided fill reads its guide with the copy strategy, its
default. Its stroke's width is ignored. A closed guide is opened where it
closes, as a guided fill opens it. Other subpaths are ignored.

### Drawing a guide

A guide is a shape named `stitch:guide`, or `stitch:guide` and a note of the person's own, such as
`stitch:guide left petal`. The name is read as a mark's, by the same code (`design::mark::note`), and the
readers take guides out of the elements beside the marks (`mark::taken_out`). It is never sewn.

- **In VectorCraft**, the person draws the guide with the Pen or Pencil tool over the traced picture and
  names it in the Layers panel. VectorCraft's plug-in ABI v1 has no canvas tools. `stitch:guide` is the
  name VectorCraft documents already give a guide grouped with the shapes it steers ([the markers
  table](vectorcraft-integration.md)). A path so named keeps that meaning for shapes with settings, and is
  also a guide of the design for every automatic area it crosses, wherever it lies in the layers. A traced
  picture lies in one layer, and a person draws all its guides in that layer. A guide its group doesn't use is no
  longer said to be unused (`SC-W0807`) when the design has an automatic shape, and an automatic shape
  grouped with a guide alone is no longer told that its markers are unused. `SC-W0919` names a guide that
  steers nothing (`REQ-VC-032`).
- **In an SVG file**, the guide is a path whose `inkscape:label` is the name. Ink/Stitch's guide line, a
  path with its marker grouped with a shape, keeps its Ink/Stitch meaning and guides only that group.
- **From the command line**, `--guide X,Y,X,Y…` draws a guide through 2 points or more, in percent of the
  box round the design's shapes as `--keep` reads its numbers, joined by straight lines. A few points
  serve, since the guided fill smooths its rows. The guides are named `guide-1`, `guide-2` and so on, and a
  bug-report bundle keeps them with the rules' settings (`REQ-CLI-022`).

```sh
stitch plan leaf.png -o leaf.pes --guide '20,80,45,50,60,20'
```

**What the notices say.** `SC-I0918` names each guide with the areas and the number of parts that follow
it, and the parts it crosses that keep their stitches. `SC-W0919` names a guide that crosses no filled
part of an automatic area, whose line has no length, or that is in a design with no automatic shape. The
design then sews as without it. The Auto effect's preview in VectorCraft draws straight rows until a live
effect is given its document's other objects (the [RFC](rfc-vectorcraft-abi-v2.md)'s P6). The exported
file and its preview picture follow the guide.

### Where it runs

Planning reads each guide's line once, beside the marks (`auto::marks`). In the rules by width
(`auto::guides`), each filled part that is no speck is tested against the guides' lines, as a running
stitch is cut to its clips (`normalize::region::cut::inside`). Each pair of a segment of a line and a side
of the part costs a unit of work of the area's element. A design without guides tests
nothing. The guided fill then sews as it does for a shape set by hand.

### What guides sew

Measured on 2026-11-19 with the build on `main` at `7486520b`, built at opt-level 1, by the numbers of
M13.41's measure and M13.29's count, and the stitches of the PES file read back. No picture is a goal: one
procedure drew every guide, never a form, and phase 1's prototype measured the same guides. Each picture
was planned without guides. Its 3 largest filled parts were then each given a guide along their longest
axis, the line between the 2 points of the part's outline farthest apart, bent so that its middle lies a
fifth of its length to the left, through 25 points. A guide drawn so crosses other parts too, as a person's
would. The last column counts, among the elements of the areas that the guides miss, those that sew the
same stitches as without guides.

| Picture | Guides | Parts that follow | Likeness | Thickest spot, fills | At 3 fills or more, mm² | Bare, % | Slivers | Jump threads | Thread changes | Stitches | Export's count | Other areas' elements the same |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Dog on turf, 6 threads | none |  | 0.856 | 4.00 | 131.25 | 0.021 | 0 | 60 | 8 | 10,068 | 10,068 |  |
|  | 3 | 16 in 16 areas | 0.856 | 4.00 | 144.00 | 0.030 | 0 | 55 | 9 | 10,374 | 10,374 | 35 of 117 |
| Dog on turf, 9 threads | none |  | 0.829 | 4.00 | 149.00 | 0.010 | 0 | 62 | 12 | 10,742 | 10,742 |  |
|  | 3 | 13 in 13 areas | 0.829 | 4.00 | 164.25 | 0.015 | 0 | 59 | 12 | 11,167 | 11,167 | 68 of 143 |
| Running dog, 6 threads | none |  | 0.898 | 4.00 | 129.00 | 0.000 | 0 | 49 | 8 | 11,077 | 11,077 |  |
|  | 3 | 15 in 15 areas | 0.898 | 4.00 | 139.50 | 0.005 | 0 | 46 | 11 | 11,422 | 11,422 | 62 of 117 |
| Running dog, 9 threads | none |  | 0.921 | 4.00 | 176.50 | 0.005 | 0 | 64 | 11 | 12,369 | 12,369 |  |
|  | 3 | 8 in 8 areas | 0.921 | 4.00 | 213.75 | 0.014 | 0 | 63 | 13 | 12,659 | 12,659 | 56 of 174 |
| Pear | none |  | 1.000 | 3.86 | 13.00 | 0.000 | 0 | 2 | 2 | 4,660 | 4,660 |  |
|  | 3 | 5 in 4 areas | 1.000 | 4.00 | 16.75 | 0.007 | 0 | 3 | 2 | 5,218 | 5,218 | 2 of 3 |
| Lettered patch | none |  | 1.000 | 3.98 | 40.25 | 0.003 | 0 | 8 | 2 | 4,026 | 4,026 |  |
|  | 3 | 1 in 1 area | 1.000 | 3.98 | 49.75 | 0.002 | 0 | 8 | 2 | 4,328 | 4,328 | 13 of 15 |
| TS-13A | none |  | 1.000 | 3.99 | 23.75 | 0.013 | 1 | 18 | 2 | 11,513 | 11,513 |  |
|  | 3 | 5 in 5 areas | 1.000 | 3.99 | 24.00 | 0.014 | 1 | 18 | 2 | 12,021 | 12,021 | 30 of 30 |
| TS-13B | none |  | 1.000 | 3.85 | 4.25 | 0.066 | 0 | 46 | 4 | 6,895 | 6,895 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.85 | 3.25 | 0.066 | 0 | 46 | 4 | 7,035 | 7,035 | 72 of 72 |
| TS-13C | none |  | 1.000 | 3.96 | 95.75 | 0.000 | 0 | 13 | 4 | 6,064 | 6,064 |  |
|  | 3 | 5 in 4 areas | 1.000 | 3.99 | 107.25 | 0.005 | 0 | 15 | 4 | 6,368 | 6,368 | 14 of 18 |
| TS-13D | none |  | 1.000 | 3.97 | 50.75 | 0.000 | 0 | 12 | 3 | 7,994 | 7,994 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.99 | 101.00 | 0.000 | 0 | 12 | 3 | 9,008 | 9,008 | 17 of 19 |
| TS-13E | none |  | 1.000 | 3.39 | 2.50 | 0.000 | 0 | 5 | 2 | 2,716 | 2,716 |  |
|  | 3 | 7 in 7 areas | 1.000 | 3.41 | 2.75 | 0.018 | 0 | 5 | 2 | 3,023 | 3,023 | 22 of 22 |
| Badge, abutting | none |  | 1.000 | 3.01 | 0.00 | 0.000 | 0 | 0 | 2 | 3,431 | 3,431 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.22 | 0.00 | 0.010 | 0 | 0 | 2 | 3,957 | 3,957 | 1 of 1 |
| Badge, stacked | none |  | 1.000 | 3.01 | 0.00 | 0.000 | 0 | 0 | 2 | 3,431 | 3,431 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.22 | 0.00 | 0.010 | 0 | 0 | 2 | 3,957 | 3,957 | 1 of 1 |
| Emblem, abutting | none |  | 1.000 | 3.57 | 1.25 | 0.000 | 0 | 2 | 3 | 4,997 | 4,997 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.62 | 3.00 | 0.000 | 0 | 2 | 3 | 6,188 | 6,188 | 4 of 4 |
| Emblem, stacked | none |  | 1.000 | 3.39 | 1.00 | 0.000 | 0 | 2 | 3 | 4,998 | 4,998 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.71 | 1.00 | 0.000 | 0 | 2 | 3 | 6,153 | 6,153 | 4 of 4 |
| Button | none |  | 1.000 | 3.96 | 2.75 | 0.000 | 0 | 0 | 2 | 1,847 | 1,847 |  |
|  | 3 | 4 in 4 areas | 1.000 | 4.00 | 2.25 | 0.009 | 0 | 0 | 2 | 2,014 | 2,014 | 10 of 10 |
| Marked patch | none |  | 1.000 | 3.95 | 14.25 | 0.000 | 0 | 1 | 3 | 4,077 | 4,077 |  |
|  | 3 | 3 in 3 areas | 1.000 | 3.97 | 15.25 | 0.005 | 0 | 1 | 3 | 4,503 | 4,503 | 2 of 6 |
| Magnolia | none |  | 0.849 | 4.00 (above the cap) | 521.25 | 0.006 | 0 | 313 | 10 | 38,197 | 38,197 |  |
|  | 3 | 26 in 25 areas | 0.848 | 4.00 | 603.00 | 0.005 | 0 | 302 | 10 | 39,946 | 39,946 | 289 of 560 |
| Coleus | none |  | 0.841 | 4.12 (above the cap) | 959.25 | 0.041 | 1 | 473 | 13 | 62,219 | 62,219 |  |
|  | 3 | 15 in 15 areas | 0.842 | 4.01 (above the cap) | 977.25 | 0.041 | 1 | 459 | 13 | 62,249 | 62,249 | 424 of 1020 |
| Goose | none |  | 0.820 | 4.00 | 489.25 | 0.016 | 0 | 170 | 10 | 38,352 | 38,352 |  |
|  | 3 | 10 in 9 areas | 0.820 | 4.00 | 549.25 | 0.014 | 0 | 169 | 10 | 39,509 | 39,509 | 270 of 384 |
| Castle | none |  | 0.779 | 4.00 | 255.75 | 0.010 | 0 | 104 | 9 | 28,526 | 28,526 |  |
|  | 3 | 7 in 6 areas | 0.779 | 4.00 | 280.00 | 0.009 | 0 | 102 | 9 | 29,395 | 29,395 | 122 of 210 |

- **The parts follow their guides.** Each guide steered up to 16 filled parts, the parts it was drawn along
  and those it crossed on the way. The rows bend with the guide in the preview pictures, and the export
  sews what the plan says, stitch for stitch.
- **The repository's drawn designs sew the rest as before.** TS-13A, TS-13B, TS-13E, the badges, the
  emblems and the button sew the same stitches in every element of the areas the guides miss. Elsewhere
  the order changes. Each element a guide makes is a shape more to order, so the rest of a traced photo or
  dog starts and ends elsewhere. Thread changes rise by up to 3, on the running dog in 6 threads.
- **The cap holds.** No guided picture sews above 4 fills where `main` doesn't, and the coleus, which sews
  4.12 fills on `main`, sews 4.01. The prototype sewed the goose at 4.02 and the castle at 4.28, where
  parts of one area that rounding left a hair apart each reached under the other once a guide made them 2
  elements. Such fills stay one area for the overlaps (`REQ-AUTO-110`). The area at 3 fills or more grows
  on most pictures, by up to 82 mm² of the magnolia's 521 and 50 mm² on TS-13D, since a guided fill sews
  more stitches than the tatami fill it replaces: its copies lie closer where the guide bends.
- **The fabric is covered as before.** The prototype left up to 0.23 % of a design bare, at the edges where the
  guided rows ended square on: automatic digitizing keeps a fill's turns as stitches (`turn_stitches`), and
  the guided fill didn't read it, so every second row started a needle point inside the edge. It reads it
  now ([guided fill](algorithms/guided.md#sewing-the-lines)). What is left is at most 0.018 % more of a
  design, on TS-13E, and 0.009 % on a dog, where a few rows meet the outline at a slant and end short of
  it, far under the limit of 0.15 %.
- **A guide over a detail leaves the area under it alone.** The badge's preview showed a guide drawn over
  its disc steering the field round it too, since the field is digitized whole under the disc. The guide's
  line is now tested where the area shows.
- **The likeness doesn't move,** by at most 0.001, since a guide doesn't change a part's colour or place.
- **What it costs to plan.** The guided fills cost more or less than tatami fills by their stitches, and the
  test against the guides is a small share of it. With the prototype, planned and measured with its 3
  guides, the pear took 1.2 % more instructions than without them, and the running dog in 6 threads 4.1 %
  less (callgrind, opt-level 1).

### Decisions for the owner

Each with the recommendation, which the step took on 2026-11-19. The roadmap's row no longer
says the area is grouped with the guide.

- **Which parts follow: those the guide crosses.** The roadmap's row planned an area grouped with the guide.
  A traced picture is hundreds of shapes in one layer, and a person can't easily group one of them, and in
  VectorCraft a guide in that layer is already grouped with all of them. The other choices are the parts
  wholly inside the guide's stroke, read as a mark's band, which leaves out the large parts whose rows show
  most, and the parts of the shapes grouped with it. Recommended: the parts it crosses, drawn over the
  picture as a mark is.
- **One name, `stitch:guide`.** VectorCraft documents already name a guide so. The other choice is a name
  of its own, such as `stitch:rows`, which would keep the 2 readings apart but gives a person 2 names for
  one idea. Recommended: one name, with both readings.
- **The guide drawn last steers** a part that 2 cross. The other choices, the guide nearest the part's
  middle or the one with the longest stretch inside it, are guesses a person can't see. Recommended: the
  last drawn.
- **Columns and running stitches keep their stitches.** The other choice sews a crossed part no wider than
  a satin column as a guided fill too. A column's stitches already follow its form. Recommended: keep them.
- **No setting, the guided fill's defaults.** The guide is enough, as the row says. A person who wants
  other rows gives the shape its own effect, as for any shape. Recommended: no setting.
- **The rest of a photo may sew in another order,** as for marks. Each element a guide makes is a shape
  more to order. Recommended: accept it, and let M13.35's cap bound the thickness.

### What isn't built

- A guide that steers satin columns. Their stitches already lie across the part's width.
- A guide with an area, which would steer only the parts inside it, or a guide's stroke read as a band.
  The prototype's guides did their work without them.
- Turning the base layer to follow a guided fill.

## Names of shapes

A traced photo has hundreds of shapes, and every manual control starts with the same question: which shape
is this? A mark ([marks that keep parts](#marks-that-keep-parts)), a guide (M13.24) and a shape's own
effect all need the person to find the shape in VectorCraft. Before M13.25 a notice named a shape by its
element id alone, `vc:63:fill`, which is the number VectorCraft keeps in the file. The Layers panel never
shows that number. Roadmap step M13.25 gave each shape of a traced design a name that the Layers panel, the notices
and the report all show (`REQ-AUTO-125` to `REQ-AUTO-127`, `REQ-VC-033`, `REQ-CLI-023`), and said when a
path's own Auto effect replaces its group's (`REQ-VC-034`, `SC-W0920`). The engine's `names` module
builds the names.

### What VectorCraft shows

Read in VectorCraft's source at `3f8d7a0`, its `.vectorcraft` format and the Layers panel's code. The app's
window wasn't run: VectorCraft isn't built here.

- **A row shows the object's name.** A node of a `.vectorcraft` document has an optional `name`. The Layers
  panel shows `Node::display_name()` (`crates/doc`): the name when there is one, else the kind in angle
  brackets, `<Compound Path>`, `<Path>` or `<Group>`. In a traced document no node has a name. It is a
  layer with one group in it, and in the group a compound path or a path for each shape. So a traced photo shows hundreds of rows
  that read `<Compound Path>`.
- **Search All finds by name.** The panel's search keeps the rows whose shown name, in lower case, contains
  what the person typed (`list_rows` in `crates/ui-egui/src/panels/layers.rs`). A name written into the file
  is what a person can search for. A query matches inside longer names, so `fill 1` also finds
  `Fill 12, Red`.
- **A long name is cut at the row's end.** The panel paints the name clipped to the row, which loses its
  right end on a narrow panel. VectorCraft keeps at most 255 characters of a name.
- **A name stays a name.** StitchCraft's reader gives an element its node's name already (`Element::name`),
  and a name that begins with `stitch:` is a marker. A name StitchCraft writes must never begin with it.

Seen on 2026-11-20 in VectorCraft's own window, by the pinned release on CI (the shot
`vectorcraft-layers-names`): at the panel's default width, a row of a shape in the traced group shows about
20 characters, and cuts the rest with no `…`. With the thread first, `Dark Olive column (1)`, of 21, lost
its closing bracket, and `Russet Brown column (1)`, of 23, showed only its first 18, without its number.
So the kind and the number come first ([the parts of a name](#the-parts-of-a-name)). In the shot of the
same pear with the kind first, 4 of the 6 names show whole. `Fill 1, Russet Brown` and `Fill 2, Russet Brown`,
its narrow part sewn as rows (`REQ-AUTO-226`), show their kind and number and are cut in the thread's name, now
with a `…`. The
accessibility tree doesn't give the rows' text. The probe says so and keeps the picture. Not checked: whether a
person can read the names at the panel's smallest row size.

### The parts of a name

A name tells a person how the shape sews, which one of them it is and its thread, in that order: `Fill 3,
Red`, `Column 1, Deep Gold`, `Line 12, Black`. The Layers panel cuts off a long name's end. The parts
that tell 2 shapes of one thread apart come first, in the 20 characters a row shows. The row's picture shows the
thread's colour, and the thread's name is the part a person can lose.

- **The thread** is the thread's name. A traced shape's colour is one of the machine's threads exactly,
  since the trace uses the library's colours as they are, so its name is the palette's name of that colour.
  A colour that no thread of the palette has is written as its hex code, `#7d6f00`.
- **How it sews** is the way the shape's main part sews: the part that keeps the id of its lowest element,
  which is an area's fill, or its first narrow part when nothing of it is filled, or a stroke's first
  column. A shape none of whose parts keeps that id goes by its first part in the sewing order. A fill of
  any method is `Fill`, a satin column is `Column`, and a running stitch or another stroke is `Line`. A
  shape that sews nothing is `Left out`, as the background the design leaves out is (`SC-W0906`), and so
  is one merged whole into its neighbours.
- **The number** counts the shapes of that thread and that way of sewing in the Layers panel's order, from
  its top row, 1 first. The top row is the object drawn last. A comma follows the number, so that a
  search for `fill 1,` doesn't also find `Fill 12, Red`.
- **A shape** is what the elements of one object make. Their ids differ only in their last part
  (`vc:6:fill` and `vc:6:stroke` are of `vc:6`), and the parts digitizing makes of them add `#` or `~`
  and more to an element's id (`vc:6:fill#2`). A part has its shape's name.

Measured on 2026-11-20 by `stitch plan --auto --report` on the repository's 6 traced documents, the badge,
the pear and the 4 dogs: the longest name has 22 characters (`Column 1, Russet Brown`, `Left out 1, Dark
Brown`), and the kind, the number and the comma take at most 12 (`Left out 10,`). By the rule, the longest
kind is `Left out`, of 8, and Expand's `Base layer`, of 10. The longest name of a thread a trace can match
has 15 (`Wisteria Violet`), and an applique entry of the Brother palette, which a trace never matches, 17
(`Applique Position`). The longest name is then `Base layer 1, Applique Position`, of 31. The kind, the
number and the comma fit in the panel's 20 characters for any number of up to 8 digits.

**Where it sews.** A name doesn't say where the shape is in the sewing order. The order is chosen again at
every plan, and one small edit moves many shapes in it, as the measures below show. So the report lists
the shapes in their sewing order at each plan, each with its place, which the name doesn't give.

### How stable names are

Measured on 2026-11-19 with a probe test (not committed), on the repository's traced badge, pear and 2
dogs and on 2 of the 4 local photos, a magnolia and a coleus. Each design was read with
`--auto`, digitized, and for the first 4 also planned on the reference machine. Then each of 9 shapes,
spread through it, was deleted, or painted in another of the design's colours, and the names were made again.
A count is of the other shapes whose names changed.

Planned twice unchanged, every design gave the same names: digitizing is deterministic.

| Number counted | Badge (3) | Pear (5) | Dog on turf (78) | Dog running (92) |
| --- | --- | --- | --- | --- |
| In the whole sewing order | 0 to 2 | 0 to 3 | 30 to 60 | 18 to 70 |
| By thread in the sewing order | 0 to 2 | 0 to 2 | 7 to 54 | 1 to 32 |
| By thread and kind in the sewing order | 0 | 0 | 3 to 25 | 1 to 29 |
| By thread and kind in the Layers panel's order | 0 | 0 | 5 on average | 4 on average |

The first 3 rows are for the deletion of 4 shapes. Deleting one shape reorders the sewing of shapes far from
it, and a name with its place in the sewing order changes for up to 3 in 4 of the others. A number in the
Layers panel's order changes only for the shapes of the same thread and kind below the one deleted.

On the local photos, numbered by thread and kind in the Layers panel's order, a deletion renamed 23 of the
magnolia's 424 other shapes on average. With the number counted by thread alone, without the kind, it renamed
45. The magnolia and the coleus, of 704 shapes, gave the same names when digitized twice.

The names as built were measured on 2026-11-19 with a probe test (not committed) that planned each design
on the reference machine, at opt-level 2, and then planned it again with each of 4 shapes deleted, spread
through it. Here every shape counts, those merged whole into their neighbours too, which are `Left out`.
The longest names were measured with the thread first, `Russet Brown column (1)`. Every name in the
order of 2026-11-20 is one character shorter, a comma and a space in place of a space and 2 brackets.

| Design | Shapes | Longest name | Others renamed by a deletion | Plan |
| --- | --- | --- | --- | --- |
| Badge | 4 | 18 | 0 | under 0.1 s |
| Pear | 6 | 23 | 0 | 0.2 s |
| Dog on turf, 6 threads | 97 | 22 | 0 to 10 | 2 s |
| Dog running, 9 threads | 107 | 22 | 0 to 2 | 2 to 3 s |
| Magnolia | 2,014 | 26 | 84 to 430 | 43 to 69 s |
| Coleus | 3,985 | 25 | 176 to 631 | 84 to 104 s |
| Goose | 1,813 | 27 | 23 to 362 | 104 to 136 s |
| Building | 1,444 | 26 | 10 to 289 | 100 to 111 s |

Every design gave the same names when planned twice, and no thread was named by its hex code: the traced
colours are the machine's threads. On a photo a deletion renames up to a fifth of the other shapes. A
deleted shape changes which specks and thin lines merge into their neighbours, so shapes move between `Fill`
and `Left out`, and the numbers of their thread below them move with them. Naming is one pass over the
elements and the steps, and isn't timed apart from planning. The trace's own time wasn't measured, since
VectorCraft isn't built here.

So the names are written once, when the picture is traced, and are then the shapes' own names, as a name a
person gives one is. StitchCraft never renames a shape that has a name. A shape the person draws later has
none, and it is named, for that plan only, by the same rule with the next free number.

### Places that show the names

One function of the engine makes a name (`names::name`), and one of `stitchcraft-core` gives the words that
name a shape in any message (`diag::called`): its name in quotes, then its element id for a bug report,
`"Fill 3, Red", vc:63:fill`. Planning gives each diagnostic about a shape with a name that name
(`Diagnostic::name`), and its headline shows it. Every place below uses them.

- **The traced document.** `stitch plan picture.png --traced FILE` writes each shape's name into its node,
  and changes nothing else in the document (`REQ-VC-033`). The design that is planned is that document, with its names,
  so planning `FILE` again sews the same stitches and says the same notices.
- **The notices.** A notice about a shape names it, and so does a warning of the reader. A line of `stitch
  plan` has the name before the id, `info SC-I0912 ("Fill 3, Red", vc:63:fill): …` (`REQ-AUTO-127`). The
  shapes at `SC-W0913`'s thickest spot are named the same way, each in brackets: `("Fill 3, Red",
  vc:63:fill) #ed171f 2.1`. `SC-I0916` and `SC-I0918` are about a mark and a guide, which they name by
  its id as before, and they count the parts they keep or steer.
- **The report.** Each diagnostic with an element has its `name` too, and a list `shapes` gives each shape's
  name, id, thread, kind and place in the sewing order (`REQ-CLI-023`).
- **The bug-report bundle** of a picture keeps the traced document with its names. A replay then names the
  shapes as the run did.

### A path's own Auto effect inside an automatic group

A group's Auto effect makes everything inside it automatic with its settings. A path inside with an Auto
effect of its own sews by its own settings alone (`REQ-VC-016`), since the nearest effects say how a path
sews. VectorCraft writes an effect with every parameter, its defaults included (`merged_params` in its
`crates/effects`, read at `3f8d7a0`), so the path's own effect stores every setting, and the reader can't
tell a setting the person chose from one left at its default. The group's settings can't be merged under
the path's.

The roadmap row said this happens without a word. A case showed that `SC-W0807` said it, in the
words for StitchCraft effects that reach a path from 2 levels: "it is sewn as the nearest say". A person
learns from them neither which of the group's settings the path loses nor which path it is, since an unnamed
path is only "the object" with its id. The warning `SC-W0920` is said in place of `SC-W0807` where an
Auto effect lies inside an automatic group, with the path's name and both values of every group setting
that the path's own effect sets otherwise, leaving out those the group keeps at their defaults
(`REQ-VC-034`). The stitches stay as they are today.

### Decisions taken

The owner took the 6 recommendations of phase 1 on 2026-11-19:

- Names are written once, at the trace, and kept as the shapes' own names. Names made again at every plan
  would follow the sewing order and change for many shapes after each edit.
- The number counts in the Layers panel's order, and the report gives the place in the sewing order beside
  the name.
- The number stands in brackets, so that a search finds one shape.
- The shapes left out are named too, as `left out`, since notices name the background.
- The layers keep their order. Automatic digitizing cuts an area away under the areas over it in the
  layers, and the layers' order is part of the design.
- A new code, `SC-W0920`, says that an Auto effect inside an automatic group replaces the group's settings,
  so that `stitch explain` can say what to do.

### What isn't built

- `SC-I0916` and `SC-I0918` don't name the shapes whose parts a mark keeps or a guide steers. The marks
  and the guides count the parts in digitizing, before the shapes have names.
- The VectorCraft plug-in's previews don't show names. A document opened in VectorCraft has the names
  `--traced` wrote, and a path the person draws later has a name for each plan only.
- VectorCraft's own Layers panel isn't changed.

## Expand

Expand (M13.26) is the other way out of automatic digitizing. Marks, guides and names steer a design while
it stays automatic. When no control gives what a person wants, Expand makes the design ordinary elements
with ordinary effects, which the person edits one by one, as the automatic digitizing of other embroidery
software leaves a design. The expanded design sews as the automatic one sewed, and it no longer changes
when the picture, its marks or the Auto effect's settings change. Phase 1 recorded this decision on
2026-11-20, with a prototype measured on 13 designs of the set of pictures, and the owner took each of its
recommendations. The build followed the same day: `stitch expand` and `auto::expand`.

### The decision

Planning already turns every automatic element into ordinary elements before anything is generated
([automatic elements](#automatic-elements)). Expand writes those elements out, each with the settings that
say what it sews, and every later plan reads them as shapes set by hand. A second digitizer, or a
translation of the rules into other settings, isn't needed: the elements are the ones the automatic plan
sews.

Planning does more after digitizing, by which elements digitizing made, and no setting of an element says
so today. Between 2 elements that digitizing made, the needle runs under later shapes in place of a jump
(`REQ-AUTO-053`). Every stitch of the base layer is underlay (`REQ-AUTO-028`). The cap at the end of
planning thins the elements digitizing made and the lettering it placed, with the limits of the lowest
automatic shape (`REQ-AUTO-074`).

Expand keeps them with one new setting common to every stitch effect, `digitized_as`: `no`, the default,
for a shape set by hand, `part` for an element that sews as digitizing made it, `base` for a piece of
the base layer, and `lettering` for lettering that digitizing placed, which keeps its underlay and its
pull in the cap's reach (`REQ-AUTO-120`, `REQ-AUTO-121`). Planning reads it from any element, so a person can also set it by hand, or turn it off
on a part. The cap's limits become design settings, kept with the document as its machine is
([design settings](vectorcraft-integration.md#design-settings-and-machine-kept-with-the-document)). With
them the expanded design plans to the automatic plan exactly (`REQ-AUTO-142`, `REQ-AUTO-143`).

### The parts and their settings

Each part is an object, in the order the parts sew, and each object's effect is its family's
([parameter registry](params.md)). Ink/Stitch's names are used where its parameters are the
interoperability contract.

| What digitizing makes | The ordinary element | Its settings |
|---|---|---|
| An area's fill, with its angle, underlay and overlap | the area as digitizing sews it, which reaches under the shapes sewn after it and holds the specks merged into it | the fill effect, tatami, with `angle`, `row_spacing_mm`, `max_stitch_length_mm`, `staggers`, `underpath`, `fill_underlay` and `turn_stitches`, and for a piece sewn as rows `clear_row_ends` and `rows_order` |
| A satin column | a line along the column's centre, as wide as the column (`REQ-SAT-016`) | the satin effect with `satin_column`, the underlay of its width, `pull_compensation_mm`, `push_compensation_mm`, the short stitches and the nearest start and end |
| A line, a narrow part and an outline | a line along the path the stitches follow | the stroke effect, with `bean_stitch_repeats` for a triple run and `running_stitch_tolerance_mm` |
| A guided fill (`REQ-AUTO-109`) | the fill, and its guide line grouped with it | the fill effect, guided |
| Lettering it placed | the letters' columns and lines, as they sew | as a satin column and a line |
| A part left out, the background or a speck | nothing | none |
| Lettering it placed for a marker | its columns | `digitized_as` = `lettering` |
| A piece of the base layer | a fill under the details | the fill effect, with `digitized_as` = `base` |
| The run from one part to the next | nothing: planning finds it | `digitized_as` = `part` on both |
| The cap's thinning | nothing: planning thins the plan | `digitized_as` = `part`, and the design's limits |
| The sewing order | the objects' order | none |
| The lock stitches of a small part | | `lock_start`, `lock_end` and their scales |

The prototype counted the settings the parts carry on the 13 designs below. Every one is in the
parameters registry. Ink/Stitch has all but `turn_stitches`. The fill effect's dialog leaves
`turn_stitches` out, and VectorCraft admits only the parameters a manifest declares. The dialog needs
the row. 2 elements also carried `auto_fill_outline`, a setting of the Auto effect. Expand drops every
`auto_` key.

Each part takes its shape's name ([names of shapes](#names-of-shapes)), numbered as the notices number
the parts. What Expand can't keep is said by a coded warning, and nothing is dropped silently:

- Lettering becomes columns, and its text can't be edited as text. Lettering set in a font no longer
  marks its underlay as lettering does (`SC-W0922`).
- A shape that needs more work than the budget allows is left out, as planning leaves it out
  (`SC-E0004`), and `SC-W0922` names it.
- A part cut to a clip is written whole into a VectorCraft document, which `SC-W0922` names. No part of
  the set has one: digitizing cuts its shapes to their clips first.
- An SVG file sewn by Ink/Stitch loses `digitized_as` and the design's limits, so Ink/Stitch sews it with
  jumps and without the cap.

A guided fill is written with its guide, in a group with it, as are a part's start, end and target markers.

### Expand on the command line and in VectorCraft

**The command line.** `stitch expand picture.vectorcraft -o expanded.vectorcraft` writes the documented
`.vectorcraft` format, and `-o expanded.svg` an SVG file with Ink/Stitch's attributes
(`stitchcraft_svg::written`). It reads the design as `stitch plan --auto` does. Each object of a layer that
holds an automatic shape stays in the document, hidden and locked, below a new group of the expanded
parts, "Expanded embroidery", as Image Trace keeps the source image beside its paths
(`stitchcraft_vectorcraft::expanded`). The document stays the one VectorCraft saved but for those objects'
`visible` and `locked`, the new group, the document's `next_id` and the Design Settings filter's data, which
keeps the cap's limits. A picture given to `stitch expand` is traced first, as `stitch plan` traces it.

**VectorCraft, today.** In one undo step, a filter may replace the selected paths with new objects that
have StitchCraft's effect records, as Stroke to Satin does
([tools](vectorcraft-integration.md#tools-stroke-to-satin-and-test-sheet)). An Expand filter can't work
today:

- A filter reads a path's own effects alone ([routing filters](vectorcraft-integration.md#tools-the-routing-filters)).
  The Auto effect is usually on the traced group, so the filter can't read the rules' settings.
- Digitizing a design takes an export's work. TS-13A to TS-13C took 7.9 to 8.0 billion instructions to
  export, where a heavy filter gets 1 billion, and a traced photo needs 51 to 69 billion
  ([P10](rfc-vectorcraft-abi-v2.md#p10-an-export-budget-that-fits-a-traced-photo)).

So in VectorCraft a person runs `stitch expand` and opens the document it writes. The smallest change to
ask of VectorCraft, through the [plug-in features RFC](rfc-vectorcraft-abi-v2.md), is
[P11](rfc-vectorcraft-abi-v2.md#p11-the-effects-of-a-paths-groups-in-a-filter). With it a filter reads the
effects of the groups round each path. A heavy filter needs P10's budget as well. A filter
can't make a group either, which a guided fill's guide needs. That is a later ask, and until then an
Expand filter leaves the guide out and says so.

### How faithful it is

**Measured** on 2026-11-20 with the prototype, `main` at `ebbdd62a`, built at opt-level 2. Each design is
planned automatic, then expanded with ordinary effects alone, without `digitized_as` and the cap's
limits, and planned again with the same origin:

| Design | Stitches | Jumps | Jump threads | Thickest, fills | At 3 fills or more, mm² | Needle points as with the cap off |
|---|---:|---:|---:|---:|---:|---|
| Dog on turf, 6 threads | 9,530 → 10,219 | 69 → 78 | 60 → 69 | 3.87 → 5.09 | 54.25 → 138.00 | no |
| Dog on turf, 9 threads | 10,100 → 10,887 | 75 → 82 | 62 → 69 | 3.97 → 5.13 | 63.75 → 151.50 | no |
| Dog running, 6 threads | 10,630 → 11,169 | 58 → 69 | 49 → 60 | 3.92 → 4.96 | 53.50 → 128.75 | no |
| Dog running, 9 threads | 11,779 → 12,674 | 76 → 92 | 64 → 80 | 3.98 → 5.85 | 94.00 → 190.50 | no |
| Pear | 4,628 → 4,674 | 5 → 6 | 2 → 3 | 3.99 → 4.35 | 10.50 → 13.50 | no |
| Lettered patch | 4,000 → 4,033 | 11 → 12 | 8 → 9 | 3.98 → 4.00 | 38.75 → 40.50 | no |
| Badges | 4,619 → 4,655 | 7 | 4 | 4.00 → 4.56 | 18.25 → 24.75 | yes |
| Emblem | 4,992 → 4,997 | 6 | 2 | 3.25 → 3.57 | 0.00 → 1.25 | yes |
| TS-13A, digitized half | 11,484 → 11,522 | 21 | 18 | 3.99 → 4.29 | 19.50 → 26.50 | yes |
| TS-13B, digitized half | 6,868 → 6,913 | 51 → 54 | 46 → 49 | 3.85 | 3.25 → 4.25 | no |
| TS-13C, digitized half | 5,949 → 6,081 | 18 → 20 | 13 → 15 | 3.92 → 4.54 | 83.75 → 104.25 | no |
| TS-13D, digitized half | 7,928 → 8,012 | 16 | 12 | 3.97 → 4.73 | 41.50 → 53.25 | yes |
| TS-13E, digitized half | 2,712 → 2,716 | 8 | 5 | 3.24 → 3.39 | 2.50 | yes |

On every design the thread changes, the order of the elements, the stitches astray and the likeness are
the same. Bare fabric is the same or less. With the cap off in the automatic plan, 5 designs have every
needle point the same, in the same order, and differ only in the base layer's stitches, which are
underlay in the automatic plan and top stitches once expanded (187 to 1,085 a design). The other 8 jump
where the automatic plan runs under later shapes, 1 to 16 jumps more, with 2 to 128 needle points
different round them. So the cap and the runs account for every difference measured, and the base layer
for every difference of the stitches' parts.

**The tolerance.** With `digitized_as` and the design's limits, the expanded design's plan is the automatic
plan. It has the same threads. Each stitch lies at the same point, with the same kind and part, in the
same order. So the machine file is the same byte for byte. The planning functions are deterministic and get the same
elements and the same 3 sets. The requirement holds the 2 plans to the bit. A document written out reads its points
back to within a unit in the last place of a point (`stitchcraft_vectorcraft::filter`). A fill's rows
could then fall on the other side of a rounding. The case of a written document,
`req_cli_025_an_expanded_document_sews_as_the_automatic_design`, plans the traced badge from the
VectorCraft document and the SVG file `stitch expand` writes, and compares their PES bytes with the
automatic design's. A PES file holds tenths of a millimetre, so stitches within 0.001 mm of each other
write the same bytes unless one lies on a rounding's edge, and none of the badge's does. The 2 dogs on
turf have such points ([the build's measure](#the-builds-measure)). A person's edit breaks it.
So does a format that can't store a part's settings, and a guide that a filter can't group with its fill.

Stitched previews of a traced dog, the lettered patch and TS-13C, automatic beside expanded with
ordinary effects alone, show the extra jump threads, such as one along TS-13C's balloon string.

### Other embroidery software

- Wilcom EmbroideryStudio's Auto-Digitize makes objects of chosen kinds, Tatami Fill, Turning Satin,
  Centerline Run and Outline Run, with the current properties, and a person then edits their properties,
  stitch angles, entry and exit points and sequence
  ([Auto-digitize individual shapes](https://docs.wilcom.com/embroiderystudio/28/en/OnlineHelp/Automatic/automatic/automatic-11.htm)).
  Its Smart Design sets the sequence by closest join, and the person reorders colours and turns underlay
  on or off ([Auto-digitize entire designs](https://docs.wilcom.com/embroiderystudio/27/en/OnlineHelp/Automatic/automatic/automatic-10.htm)).
  The pages describe one run from the artwork to the objects, and describe no link that updates them.
- Hatch Embroidery's Auto-Digitize leaves objects that a person reshapes, gives another fill type in Object
  Properties and orders in the Sequence tab ([a user guide](https://makerspaces.northeastern.edu/create/library/embroidery-2-diy-training-using-hatch-auto-digitize/)).
- Brother PE-Design's Auto Punch sets, before it converts, which areas sew and which become lines, and is
  run again with Retry after a change
  ([PE-Design 8 manual, p. 128](https://www.manualsdir.com/manuals/377010/brother-pe-design-8.html?page=128)).
- Ink/Stitch has no automatic digitizing of a picture. Its Jump to Stroke tool makes the jumps between
  elements running stitches placed under the following stitches
  ([stroke tools](https://inkstitch.org/docs/stroke-tools/)), which is how `digitized_as` = `part` sews.

A person coming from them finds the same objects with properties, in an order that is the sewing order,
which they edit freely. What differs: the expanded fills already reach under their neighbours and have a
base layer under them, and planning keeps the runs under later shapes and the cap while the parts keep
`digitized_as`.

### Decisions for the owner

Each with the recommendation of phase 1:

1. **One setting, `digitized_as`, for what ordinary effects can't say.** Recommended. The other way is
   to freeze each run as a stroke, as Ink/Stitch's Jump to Stroke does. The cap would then be lost
   with a warning. On the dogs that raises the area at 3 fills or more 2 to 2.6 times, and a run frozen in place
   no longer lies under the shape a person moves.
2. **The traced group stays, hidden and locked, under the expanded parts.** Recommended, so the person can
   compare and go back. The other way deletes it.
3. **Lettering placed for a marker becomes its columns.** Recommended, since they are what sewed. The other
   way writes a text object with the lettering effect. A person can then edit its text. The lettering's
   own rules sew it, and their stitches can differ from the automatic plan's.
4. **The command line first, VectorCraft through P11.** Recommended. A `.vectorcraft` exporter would
   write a second document, and a filter can't run until P11 and P10 are in VectorCraft.
5. **The cap's limits as design settings.** Recommended. The other way keeps them on each part, where
   the parts could disagree.
6. **The name.** VectorCraft's Object › Expand already makes an Image Trace object plain paths.
   Recommended: `stitch expand` on the command line, and Expand Embroidery in VectorCraft's menus, so
   that the 2 commands aren't mistaken for each other.

### The build's measure

**Measured** on 2026-11-20, the branch built at opt-level 2, with a measuring program kept out of the
repository. Each design is planned automatic, expanded, and planned again with the same
origin: at the engine, read back from the SVG file `stitch expand` writes, and, for the 5 designs traced
into a VectorCraft document, read back from the document it writes.

| Design | Parts | Engine | SVG file | `.vectorcraft` document |
|---|---:|---|---|---|
| Dog on turf, 6 threads | 157 | bit for bit | bit for bit | 4 needle points fewer of 9,599 |
| Dog on turf, 9 threads | 175 | bit for bit | bit for bit | 2 needle points more of 10,175 |
| Dog running, 6 threads | 150 | bit for bit | bit for bit | within 1.4e-13 mm |
| Dog running, 9 threads | 192 | bit for bit | bit for bit | within 1.5e-13 mm |
| Pear | 10 | bit for bit | bit for bit | within 5.7e-14 mm |
| Lettered patch | 16 | bit for bit | bit for bit | |
| Badges | 16 | bit for bit | bit for bit | |
| Emblem | 10 | bit for bit | bit for bit | |
| TS-13A to TS-13D, digitized halves | 22 to 78 | bit for bit | bit for bit | |
| TS-13E, digitized half | 34 | bit for bit | within 6.4e-14 mm | |

A VectorCraft document keeps points in points. A part's millimetres read back to within a unit in their
last place. Most products of a float and a point's size can't be written to read back exactly. The 2 dogs
on turf sew the same few needle points otherwise at the engine when every point of their expanded design
moves by a unit in its last place, so a fill's row there lies on a rounding's edge. Every other plan is the
automatic one to 1e-13 mm. The traced badge of the command line's case writes the same PES bytes through both files.

**Editing a part.** The largest fill of each expanded design was turned 45°, sewn as a contour fill, or
deleted, and the other parts whose stitches changed were counted. On the badges, the emblem and TS-13A none
to 3 change: the outline that sews with the fill and the part sewn next, which starts nearest where it ends.
On the traced dogs 13 to 97 of 150 to 192 parts change. The cap at the end of planning accounts for most of
them: it thins the plan where it sews thick, and an edited part changes where that is. With the cap out of
reach, the turn doesn't change another part on the 9-thread dog on turf, and changes 18 on the 9-thread
running dog: the parts the needle sews under between 2 parts, and the next ones. A person who wants a part left alone by the cap sets its
`digitized_as` to `no`.

Stitched previews of the running dog, the lettered patch and TS-13C, automatic beside expanded beside
expanded with its largest fill turned, show the first 2 alike. The golden files stay as they were, since every
design sews as before.

### What isn't built

The Expand Embroidery filter in VectorCraft waits for the RFC's P11 and P10. Until then the person runs
`stitch expand` and opens the document. The manifests declare `digitized_as` and `turn_stitches`
already (`REQ-VC-035`).

## Pictures from the command line

`stitch plan picture.png` and `stitch export picture.png` trace the picture with VectorCraft's command line,
as spike M13.9 decided ([ADR-0015](adr/0015-pictures-traced-by-vectorcraft.md)) and M13.10 built
(`REQ-CLI-012`, `REQ-CLI-013`). A design whose extension is `.png`, `.jpg` or `.jpeg`, in any case, is a
picture. VectorCraft publishes `vectorcraft-cli` with each release, and `stitch` runs the one
`--vectorcraft-cli` names, or else the one on the `PATH`:

```sh
vectorcraft-cli run --commands - --export FOLDER/traced.vectorcraft
```

It gives it 4 steps on standard input, where a picture of any size fits. They are the compatibility gate's
`trace` case's:

1. `swatch.library.load` loads the colours to trace in as a swatch library: a flat drawing's own
   ([below](#a-drawing-in-its-own-colours)), or else the threads `stitch palette` writes for the machine.
2. `file.place` places the picture's bytes, fitted inside a square `--size` millimetres across, or else
   inside the machine's hoop 0.5 mm in from each side, its aspect kept.
3. `imageTrace.make` traces it in colour with the library's colours as they are, at most `--colours` of
   them, by the Abutting method, so that the shapes share their edges. With `--fewer-points` it fits their
   outlines with fewer points ([the tracer's options](#the-tracers-options)).
4. `imageTrace.expand` keeps the paths, without the picture.

VectorCraft saves the document into a folder of the command's own beside the machine file, named as
`stitch`'s temporary files are, and the folder is removed once the document is read. It runs with
`VECTORCRAFT_NO_PREFS` set, so that it neither reads nor writes the user's VectorCraft preferences, and a
picture traces the same for everyone. The document is then the design. It is read with `--auto`, planned for
the machine `--profile` names or else the reference machine, and named after the picture. `--traced` writes
it beside the machine file, to correct the trace in VectorCraft. A bug-report bundle keeps it too, so that a
replay doesn't need VectorCraft.

**The picture's size.** VectorCraft places a picture at its own resolution, or 72 pixels to the inch when
its file says none, so a logo a few hundred pixels across would sew larger than any hoop. `stitch` fits the
picture into the machine's hoop unless `--size` gives the length of its longer side. The size is the
picture's, its background included, and the shapes left once the background is out sew smaller. Fitted to
the hoop, the picture keeps 0.5 mm from each side, for the thread that ends past a shape's edge and for the tolerance
that shapes meet within. Fitted to the hoop itself, a picture whose shapes reach its sides
would sew past the hoop, which `SC-E0701` refuses. With `--turn 90` or `-90` (`REQ-CLI-057`) the picture is fitted into the hoop
as it lies turned. A wide one then fills the hoop's longer side.

**A photo** is laid flat in 8 colours of its own first, and steps 1 to 3 take those colours and that picture
([below](#a-photo-in-its-own-colours)). What follows is of a flat drawing.

**How many colours.** A flat drawing is traced in all of its own, up to 10. `--colours` asks for fewer, and the
count takes in the background's colour. A badge in 3 colours on white traces in 4. A picture whose colours `stitch`
can't read is traced in at most 6 of the machine's threads, Image Trace's own default.

**When VectorCraft can't trace.** A command line that can't be started, missing from the `PATH` or from
the path named, is `SC-E0815`, which says how to install it, or to trace the picture in VectorCraft. One
that fails or doesn't save the document is `SC-E0816`, which ends with what it said. Then nothing is written but
the report.

StitchCraft traces nothing itself. A tracer of its own would repeat VectorCraft's, which a harness
measures. It would also trace a picture otherwise than VectorCraft does, and the command line would then
sew it unlike the tutorial's flow.

## A drawing in its own colours

M13.107 and M13.116 (`REQ-CLI-038` to `REQ-CLI-042`). A logo has few colours, and each is meant. The reference machine names 61
threads, most of them vivid. Traced in those, dark brown turned pink on some logos, navy near black and a pale blue
white. So `stitch` finds the colours a drawing is drawn in and has VectorCraft trace it in exactly those:

<!-- shot: logo-own-colours -->
![A round logo, drawn twice. On the left a dark brown ring goes round a pale blue sky with a dark red sun, dark teal mountains and a navy lake with a pale blue wave on it. On the right the ring is nearly black, the sky and the wave are a greyish white, the sun is pink and the lake is dark grey. The mountains are the same dark teal.](../images/generated/logo-own-colours.png)
<!-- /shot -->

The left one is the logo, and it now sews in those colours. The right one shows the threads the same picture was
traced in before.

**The drawing is placed as it is given,** but for the rims of its soft edges, below. The swatch library and the count of
colours change too. A photo is laid flat first. A drawing isn't, since its soft edges say where an outline runs between 2 pixels.

**Flat pixels first** (`photo/own.rs`). A pixel is flat when the 4 beside it lie within 3 levels of it in each channel
([above a photo](#a-photo-in-its-own-colours)). A soft edge has none. In 277 PNG files of the measured set, clean or
small with soft edges, every colour of the flat pixels was a drawn one, and 2 colours 5 apart stayed 2.

**A JPEG file has noise.** Beside an edge its flat pixels drift off their colour, by up to 17 levels. A picture
counts as noisy when more than 0.2 % of its flat pixels lie off every colour found. There a colour near a commoner one counts
only where it lies more than 8 pixels from anything else, which is the width of a JPEG block. On the measured JPEG files the drift
reached 8 pixels at the most, and drawn colours that close reached 14 and more. A whole block may drift too, so 2
colours less than 4.5 apart (HyAB) are one there. On one JPEG file of 127 a green was found twice, 3.7 apart.

**Then what no blend explains.** A thin line or a small letter in a colour of its own may have no flat pixel. The
pixels of a soft edge are blends of 2 colours of the drawing, one of which lies beside them. In a JPEG file the lightness and the
colour of a pixel are blended apart, so each is compared alone. The pixels that are no such blend are left. The one
colour that explains most of them, blended with what each lies on, is a colour of the drawing too. It is looked for again until
too few are left. One within 15 (HyAB) of a known colour isn't taken, since a thin line gives its colour only
to within 5 to 10.

**A drawing's thin parts sew as they are drawn** (M13.116, `REQ-CLI-041`). A photo's trace has soft shading and
strands of fur, and thin lines of it merge into the patch they lie in ([neighbours](#neighbours)). A small letter
of a logo is such a line too, a few letters at a time went into the ground, and words read "CASTE" for "CASTLE". A
flat drawing has no shading, so what is thin in it is a letter or a line. `stitch plan` and `stitch expand` set `auto_fill_uneven`
to false on a picture told to be a drawing, unless a style or the setting itself is given. Since M13.160 they do so for
an SVG file too:

<!-- shot: logo-small-word -->
**thin lines merged, as a photo's are and a logo's were**

![The words TIN CASTLE in cream letters 4 mm high on a dark blue ground, sewn twice. Above, the I and the L are gone, and the ground covers their places. Below, all 9 letters are sewn., thin lines merged, as a photo's are and a logo's were](../images/generated/logo-small-word-1.png)

**thin parts sewn as they are drawn, as a flat drawing's are**

![The words TIN CASTLE in cream letters 4 mm high on a dark blue ground, sewn twice. Above, the I and the L are gone, and the ground covers their places. Below, all 9 letters are sewn., thin parts sewn as they are drawn, as a flat drawing's are](../images/generated/logo-small-word-2.png)
<!-- /shot -->

The document that `--traced` writes doesn't hold the setting. Digitized again by itself it needs `--set auto_fill_uneven=false`, or
the logo style, which sets it too.

**An SVG file's outlines sew** (M13.160). A thin line whose width varies by 5 % merged into the area beside it in an
SVG file as well, and a drawing lost its ink: a badger's black outlines went into its white head and the blue behind it.
That rule is for the strands of a traced photo, and most SVG files were drawn, not traced. So with `--auto` its lines are kept.
`ReadingArgs::rules_of` sets it for every command that digitizes one.

Measured on 2026-12-30 on 459 random drawings, 341 logos and 118 cartoons, 27 had lost lines. On the last 399 of them:

| | Lines merged | Lines kept |
|---|---|---|
| Drawings that sew the same | | 330 |
| Stitches | 2,828,377 | 2,835,770 |
| Thread changes | 723 | 725 |
| Jumps | 3,505 | 3,513 |
| Drawings over 4 fills somewhere | 6 | 5 |

An SVG file can be a trace of a photo too. 18 photos traced by VectorCraft into SVG files, 100 mm wide, sewed with 335,593
stitches, 147 thread changes and 11 of them over 4 fills. With their lines kept it is 352,887, 134 and 7, and they show more: a car's
wheels, the fence behind a dog. `--style photo` sews such a file thinner still, all 18 under 4 fills, and
`SC-I0923` names it. A VectorCraft document keeps the default, since Image Trace is how most of them are made and
its plug-in shows the setting.

**The rims of soft edges are painted over first** (`photo/own/rims.rs`, `REQ-CLI-042`). A soft edge from a dark
ground to a pale letter passes the colours between them. Where a third colour of the drawing lies there, the trace
draws a thin rim of it along the edge. Merged lines had taken the rims with them. Kept, they sewed, most of all in JPEG
files, whose edges are a few pixels wide. So each pixel is taken as the nearest of the drawing's colours, and a
run of them is a rim when all of this holds:

1. No disc 5 pixels wide of its colour covers it.
2. 2 other colours lie beside it, each along a fifth of its edge or more. A letter has one ground all round.
3. Its colour is the nearest to some blend of those 2. In a JPEG file the colour of an edge runs ahead of its lightness or
   behind it, by up to a quarter of the way.
4. No more than a fifth of its pixels are of its colour, within 10 (HyAB). A line drawn there has its own pixels. With a tenth
   as the bound no more drawn rings were kept, and JPEG files had 6.0 mm² of foreign thread a picture in place of 3.6.

Each pixel of a rim is painted in the nearer of the 2 colours. The fourth point came from drawn rings. 60 patches
were drawn by a program with a thin ring between a border and a patch. In clean pictures the first 3 points alone, looked for in the traced shapes, lost
19 of the 45 rings under 1 mm wide. With the fourth none is lost. A colour named with
`--keep-colour` has no rims: with it a person names a thin line whose colour is a blend.

**A rim beside a drawn line** (M13.155). A JPEG file also leaves a rim along a thin line, and leaves the line few pixels of its own colour.
The gold line round a football club's badge lay between red and a white rim 1 pixel wide. Gold is a blend of red and white, and the line was
painted over in white. So the run whose pixels lie farther from its colour is judged first, here the white one, and what it is
painted in counts for the other. Gold is no blend of red and blue, and it stays. Of 183 files 13 sew otherwise by this, with 594 stitches less.

**A line of no traced colour** (M13.156). A black hairline round a space patch was too small a part of the drawing for black to be traced.
Its pixels took the nearest colour, a blue 60 away, and pieces of blue sewed round the white border. No blend of the colours beside it
looks like that blue, so it was no rim by the third point. Now a run is painted over too when more than half of its pixels lie over 40 (HyAB)
from its colour. The patch has one clean border, with 28,835 stitches for 31,674. Of the 183 logos and patches of M13.155 17 sew
otherwise, most by a few stitches. One of the patch's stars got thinner.

**What isn't found.** A thin line whose colour lies between those of its ground and of another part of the
drawing, such as a grey line on dark green in a drawing with white in it. Its pixels are the same as those of a soft
edge between the 2. It takes the nearest colour of the drawing. A pixel of it named with `--keep-colour X,Y` brings it back. In a large clean
file such a line has flat pixels, and none was missed.

**`--colours`, `--keep-colour`, `--drop-colour`.** Asked for fewer colours than the drawing has, the one whose loss shows
least joins the one nearest it: its pixels times the distance. A colour named to keep never joins another. A
thread's name means each drawn colour it is the machine's nearest to. A colour as `#rrggbb` or a pixel means the
drawn colour like it. When the drawing has none, the colour given is one more. So VectorCraft traces a drawing once.

### Colours too alike for 2 spools

M13.144 (`REQ-CLI-058`, `photo/own/twins.rs`). A drawing put together from several files often has 2 yellows or 2 blacks that
nobody chose. Each was traced as a colour of its own, and asked for a spool more and often a stop more. Now 2 colours
that look the same in thread are one before the drawing is traced. The commoner one stays.

| 2 colours | Joined when less apart than (CIEDE2000) | Measured pairs |
|---|---|---|
| any | 4 | 2 yellows 0.7 and 1.0, 2 oranges and 2 pale blues 2.7, 2 navies 3.8 |
| both near black, with a lightness of 15 or less and a chroma of 6 or less | 9 | 6.3, 7.7 and 8.0 |
| a pale and a bright yellow, which stay 2 | | 7.1 |

The distance is CIEDE2000. By HyAB, which the rest of this section uses, the 2 navies are more than 11 apart, as far as colours
that anyone tells apart.

A colour joins the nearest of those that stay, never one that has joined another. So a row of shades, each like the next, doesn't
end up as one. A colour named with `--keep-colour` neither joins another nor takes one in, so naming one of the 2
brings both back. `SC-I1213` names each colour that joined one.

Measured on 2026-12-28 on 98 logos, patches and words, sewn 100 mm long. 7 of them have such a pair. All 98 together need 427 spools for
436, and 387 thread changes for 396. In 2 of the 7 more of the drawing shows. A winged horse has the gold lines of its wing again,
and an eagle its black outline. The other 91 machine files are the same to the byte. None of the 7 has been sewn on cloth.

### What is said of a drawing's colours

`SC-I1213` lists the colours, each with the machine's thread nearest it and how far off that is
by CIEDE2000. The plan, its preview and its lists keep the drawn colour, as for a photo.

**Measured** on 2026-12-25 on 109 logos, patches and words, 64 of them drawn by a program from a fixed seed with thin
lines, close colours and small letters. Each was given as a clean PNG file 1,200 pixels long, as a small one of 420 pixels with soft edges and
as a JPEG file of quality 70. The distance is the mean over the drawing, HyAB, between its colour and the thread on top. A colour is lost when the
thread that covers most of it lies more than 20 from it.

| Files | Pictures | Distance, 61 threads | Distance, own colours | Colours lost, 61 threads | Colours lost, own | Thread changes, before and now | Loose threads |
|---|---|---|---|---|---|---|---|
| clean PNG | 109 | 24.0 | 3.3 | 164 of 386 | 2 | 2.8 and 2.9 | 7.4 and 7.1 |
| small PNG | 109 | 25.4 | 5.4 | 171 of 386 | 6 | 3.9 and 3.9 | 10.0 and 9.4 |
| JPEG | 108 | 26.1 | 6.4 | 177 of 378 | 15 | 4.5 and 3.8 | 14.1 and 10.1 |

Each of the 326 came nearer. 23 of them sewed over 4 fills on a spot before, and 6 do now. What is left of the distance is mostly thin letters
and lines that the plan leaves out ([neighbours](#neighbours)), and the edges of stitches. Of 4,935 small and large letters 408
were left out so, and 458 before.

**Measured with the thin parts kept and the rims painted over** on the same 326 pictures. A letter is lost when less than half of it shows
another colour than what lies round it. Thread is foreign when the drawing has no such colour within 0.6 mm:

| Files | Letters lost before, and now | Foreign thread before, with the lines kept, and now | Thread changes | Loose threads |
|---|---|---|---|---|
| clean PNG | 91 and 2 of 1,650 | 0.9, 1.1 and 1.2 mm² | 2.9 and 2.7 | 7.1 and 7.1 |
| small PNG | 142 and 7 of 1,650 | 0.5, 1.7 and 1.8 mm² | 3.9 and 3.7 | 9.4 and 9.4 |
| JPEG | 175 and 13 of 1,635 | 3.2, 12.8 and 3.6 mm² | 3.8 and 3.5 | 10.1 and 10.0 |

75 more logos and patches, never looked at while the rules were made, were measured once in the same 3 kinds of file. That was before the
fourth point's bound went from a tenth to a fifth. Of 3,957 letters 660
were lost before and 71 are now. Foreign thread fell in each kind, in JPEG files from 2.0 to 0.7 mm² a picture, and loose threads from
8.0 to 7.6. One of the 225 pictures sews over 4 fills on a spot, 4.2, where 2 did, up to 4.6.

No logo of the measured set sews over 4 fills on a spot, as before. The 78 pictures of photos laid flat sew in 6.3 thread changes for
6.7 and 40 loose threads for 38. Of 2,005 holes in letters and other openings under 1.3 mm wide the thread closes 180. Before it was 364.
Of 37 rules, rings and hairlines drawn in each kind of file 1, 8 and 19 are lost, and 3, 10 and 22 were.

**What is left.** The I and the L above have room. Small bold letters close up. So does an opening in a narrow part: a leaf drawn round a white
vein 0.7 mm wide sews as rows, where it was a fill before, and the thread closes its vein. In JPEG files a small word whose colour isn't found takes the nearest 2 of the
drawing's, a letter in one and a letter in the other. A letter on a ground close to it in colour frays. The ringing of a JPEG file can leave near-white specks beside a small letter. The gap between them and the letter
is then a blend of 2 colours and is painted as one of them, so in one patch a letter of a small word has a white speck over it. A thin line whose colour lies between
those beside it is taken for a rim, more often than before in small pictures: 5 of 20 rings for 4.

78 more pictures were 31 photos laid flat in 4 to 9 colours, which `stitch` takes for drawings. In all their colours they came nearer on 69 of the 78,
from 23.0 to 7.4, with 6.7 thread changes for 4.9 and 38 loose threads for 30. One JPEG file went from 3.9 fills to 5.7
on its thickest spot. Of the 9 that came no nearer 6 were drawn in the machine's threads already, and lie within 0.3 of
before. On the other 3, one picture in 3 files, the grey wall that covers most is now left out as the background.

160 plans of SVG files and of photos keep their bytes.

**Tried and dropped.** Before the trace, each pixel of a soft edge that lies nearest a colour not beside it was given the
side of the edge it is on. Small letters weren't kept better, 0.86 of their pixels for 0.87, and the colours weren't
nearer, 5.4 for 5.3.

## A photo in its own colours

M13.106, M13.110, M13.112, M13.113 and M13.118 (`REQ-CLI-028` to `REQ-CLI-037`, `REQ-CLI-043`, `REQ-CLI-044`). Thread is sold in hundreds of colours, and the reference machine
names 61, most of them vivid. Traced in those 61, a photo's skin, fur and grass take colours the photo
doesn't have. So `stitch` picks a photo's colours from the photo, lays it flat in them and has VectorCraft
trace that flat picture.

<!-- shot: photo-own-colours -->
![On the left, a photo of a yellow-green pear with a brown stem on a light grey backdrop. A small red berry lies at its lower right. On the right, the same photo laid flat in 8 colours. The pear is in 4 flat greens from pale to dark olive, with ragged edges between them. Its stem is brown. The berry is one flat red. Below is a swatch of each colour, the one that covers most first. They run from light grey through 4 greens to red, a greyish green and brown. The greyish green shows only as a thin rim on the pear.](../images/generated/photo-own-colours.png)
<!-- /shot -->

**A drawing or a photo.** A logo has its colours already, and it is traced as it is given. `stitch` tells the
2 apart by the picture's flat pixels (`photo/drawing.rs`). A pixel is flat when the 4 beside it lie within 3
levels of it in each channel. In a flat drawing at least a quarter of the opaque pixels are flat, and 98.75 %
of those are of 8 colours at the most. The bounds were set on 300 pictures of 30 logos and patches, drawn in 3
sizes with soft edges, as PNG files and as JPEG files at quality 90 and 70, and on 250 photos. On other
pictures, looked at once, all 610 of drawings were told right and 247 of 250 photos. A photo taken for a
drawing is a dark shape before a plain sky ([below](#a-photo-that-passes-for-a-drawing)). A drawing in more than 8
flat colours, or with a gradient or a shadow, is taken for a photo. One with [grain](#grain-in-a-drawing) is told without it.

**The photo style decides** (`REQ-CLI-037`). With `--style photo` the picture is laid as a photo whatever its pixels
say. Large photos need it: of 48 of 5 to 42 megapixels 6 have the flat pixels of a drawing. Traced as they are, 5 of
them became 3,522 to 28,633 shapes. `SC-I1208` says when the pixels are a drawing's. A logo planned in the photo
style takes colours of its soft edges, so it is planned without. Without a style,
[2 more tests](#a-photo-that-passes-for-a-drawing) tell such a photo.

**The size.** The photo is resampled to 8 pixels to the millimetre of the size it sews at
(`photo/sheet.rs`), in light. A photo of 12 megapixels takes no more work after that than a small one.

**Large sizes** (`REQ-CLI-035`). With no `--size` a photo sews as large as the hoop holds. Each step's work is
bounded all the same:

- The colours are picked from at most 130,000 averaged pixels, which a photo of 90 mm has. They hardly change with the
  size. On 2 photos those at 90 and 300 mm lay within 1 step of 255 of each other.
- The parts that look alike are looked for in those pixels too.
- The photo is laid at 8 pixels to the millimetre up to 250 cm², more than the hoops of the reference machine hold. Sewn
  larger, as in the largest hoops of other machines, it is laid at fewer, and `SC-I1211` says at how many.
- Each of the 3 steps has the work budget to itself.

**The pick** (`photo/pick.rs`, `REQ-CLI-031`). The 8 colours are picked together: those with the least sum of
squared distances from the photo's pixels to the nearest of them. The distance is the difference in lightness
and, added to it, the step in CIELAB's plane of hues, where strength counts 1.5 times and hue twice. A pixel
counts more the rarer its colour is, and up to 3 times as much where it stands out from what is round it. The
square and those weights give a small red roof a thread, and hue counted twice keeps grey-green off skin.

Every pixel counts. An earlier build picked from a sample of 5,000 pixels. Another draw of the sample then
moved the 8 colours by 2 to 16 on average at nearly the same sum, and the look of a face with them. The pick
now goes in 3 steps:

1. The pixels are gathered in cells of colour, 3 units wide, each its pixels' mean and all they count. For the
   search the cells are 5 units wide or more, so that there are 600 at the most.
2. The search begins from 20 sets. In each, the one swap that lowers the sum most is made, again and again, until none
   does.
3. In the 10 best sets each colour moves off the cells by smaller and smaller steps while the sum falls. The best
   set then is the photo's. The sets move one after another, the best first. A photo of very many colours may use up the work
   budget on the way. The best set done by then is taken, and until M13.157 such a photo wasn't sewn at all.

With the threads a person names, the set is picked from those by the same sum.

**The laying** (`photo/lay.rs`, `REQ-CLI-032`). Each pixel takes the nearest colour, with the photo's fine light and
dark made 0.7 times stronger first. That leaves thousands of patches, and each is a start, an end and often a
thread to cut. So a patch joins the neighbour that costs least when the cost is under the patch's price. The
cost is the area it covers times how much further from the photo it comes to lie. The price has 3 parts:

- It is 18 times the photo's median fine contrast, from 9 to 100. A soft photo then keeps as many patches
  as a crisp one.
- Each millimetre past 5 to the nearest other patch of its thread adds 12, up to 30 mm. A patch alone in its
  corner costs a long jump.
- What stands out costs up to 3 times as much to join, as an eye or a nose does.

A patch under 0.3 mm² always joins.

**The subject's share** (`photo/second.rs`, `REQ-CLI-043`, `REQ-CLI-044`, M13.118). The pick shares the 8 threads out over
the whole photo, so a lawn or a shelf can take those that a dark face needs. With `--style photo` the photo is
laid a second time in favour of its subject, and that picture sews where it is clearly better. `SC-I1214` says so. Below, a
drawn dog on a lawn gets a grey for its muzzle and the light in each eye. The pink and the red of the flowers become one
thread:

<!-- shot: photo-subject-threads -->
![A drawn photo of a black dog with brown eyes, a grey muzzle and a pink tongue on a lawn with yellow, white, pink and red flowers, before a house with a red roof. Beside it is the photo laid flat in 8 colours, twice. In the first the muzzle is black with 4 brown streaks, and the eyes are dull brown rings without a light. In the second the muzzle is one dark grey, the eyes are a clearer brown with a light in each, and the roof, the red and the pink flowers and the tongue share one red.](../images/generated/photo-subject-threads.png)
<!-- /shot -->

1. **The first picture** is picked and laid as above, and its look-alikes are laid alike, as below.
2. **The subject** is what the [subject cut-out](#subject-cut-out)'s models find without marks: a number m from 0 to 1 for
   each pixel. It is read at the 1,024 pixels MobileSAM sees. The map of a large photo is no larger for that.
3. **The second pick** counts each pixel 0.25 + 0.75 m times as much.
4. **The clear spots** are places that differ from what lies round them on every side, as an eye does. An edge or a hair is
   like something along itself. For each radius r of 0.7, 1, 1.5, 2.2 and 3.2 mm, the photo is averaged over 0.4 r, and each
   place compared with the 8 places 1.6 r away. A spot is as strong as the least of the 8 distances, over L / 50 + 0.5, where
   L is the lightness round it. The strongest places stronger than 4 are kept, 60 at the most, none within the larger radius of
   one kept before.
5. **The second laying** adds 8 w to what a wrong colour counts at a pixel. w is 1 less a 60th for each spot stronger than this
   one, out to r from its middle, and falls to 0 at 1.8 r. The look-alikes' step follows here too, since it can bring back an
   eye.
6. **The colour test.** By the pick's own distance, at most 1 % of the subject and 10 % of the background may have their
   nearest colour more than 12 further off than in the first pick. It is made before the second laying, which is left out when
   it fails.
7. **The spot test.** For each clear spot the 8 steps from its middle outwards are read in the photo and in both laid pictures,
   at 4 pixels to the millimetre. A picture shows the share of the photo's step that goes the same way, held to between -0.5
   and 1. The sum over the spots of m times what the second shows more must be 0.5 or above.

The better picture then goes on to the tracer and the plan as any photo does. When it takes too many thread
changes and is laid again, its colours are picked and its patches weighed the same way. A place that belongs to a clear spot by a
half or more keeps its first price then.

| Number | Why |
|---|---|
| 0.25 | The background still gets threads. Set before any result was seen |
| 0.7 to 3.2 mm | The eyes marked by hand on photos of 90 mm are 1.3 to 4 mm wide |
| 0.4 r and 1.6 r | The middle without its edge, and a place safely outside the spot |
| L / 50 + 0.5 | 1.5 at a middle lightness and a third of that at black, since a step shows more in the dark |
| 60 spots | 29 of 42 marked eyes were among the clearest hundredth of their photo, and 60 cover about that much |
| 8 | The eyes lost fell from 11 to 7 of 42. 16 was no better |
| 12, 1 % and 10 % | They part the photos that gained from those that lost by their colours. Set on the 79 photos looked at first |
| 0.5 | Half a spot, so that a tie leaves the first picture. Set on the same photos |

**Why 2 pictures.** The second alone was looked at blind, as sewn, on 47 dark faces: 19 were better and 6 worse. Where it lost,
the 8 threads had mostly shifted a little, and a face fell to the other side of a border. Bounds on how far a colour may move
saved some of those faces and cost as many others, and so did swapping one thread at a time. The 2 tests hold back the bad
pictures: on 73 faces 19 are better and 3 worse.

**Measured** on 40 photos of pets, 20 dark and 20 others, chosen by a hash and looked at by nobody before. They were planned
90 mm across and compared blind, once, with every number fixed. 28 change. Of those 15 are better, 2 worse and 11 alike. No
photo has fewer eyes than before, and 5 have more. That was the experiment's program. The build chooses the same picture
on 145 of its 151 photos. Of the other 6, 4 lie within 0.2 of the spot test's bound, and on the 2 others the 8 colours or the
60th spot differ. Its second pictures have the same colour as the experiment's on 98.6 % of the pixels at the median. Of the 40
pets 30 change with the build. Looked at beside the first picture, none has lost an eye. The 10 others sew the same bytes as
before. In 87 plans of 47 photos, 10 of them at 5 sizes from 60 mm to the hoop's, each has at most 8 colours, 9 thread
changes and 3.9 fills.

**What it costs.**

- Processor time. At 90 mm a plan takes 13.2 seconds at the median of 10 photos, where it took 7.6, and as large as the hoop
  holds 20.4, where it took 17.5. The slowest took 40. Finding the subject takes 5 of them.
- Memory. The models need 411 MB, where a plan of a photo took 66 MB at 90 mm.
- 11 % more thread cuts on the 40 photos, 1,802 before and 2,000 now, and 2 % more stitches.
- The background can lose a colour, as the pink of the flowers above.

**What it doesn't do.** The eyes of very dark dogs stay lost: of 11 dark dogs 5 had none before and none now, since brown, black
and the light in an eye are 3 colours in 2 to 4 mm². A light animal on a ground of nearly its own colour can lose its outline.
Where a photo has 2 animals, the cut-out may find one of them.

**When there is one picture.** Without `--style photo`, with `--subject` and with threads a person names the photo is laid once.
So it is when no subject is found or the search for it fails, and `SC-I1215` says why. The plan never stops for it. A `stitch` built
without its `cutout` feature can't read a photo at all, and `SC-W1209` says so. The models' results may differ in their last bits
from one processor to another ([ADR-0019](adr/0019-subject-cut-out-before-tracing.md), decision 7), so a photo close to one of
the tests can sew in the other picture on another computer. The document `--traced` writes sews the same everywhere.

**Look-alikes** (`photo/alike.rs`, `REQ-CLI-033`). A person sees the eyes of a face before anything else, and one eye
in black beside one in brown looks wrong. The last step of each laying finds small parts that look alike in the photo, by
colour, size and outline, mirrored or moved. It looks for no eye and no face. It does 2 things:

- 2 patches that are each other's only look-alikes, laid in 2 threads, both take the thread that stands out
  more.
- Where one stands and its look-alike was lost, the lost one comes back, at least 1.2 mm² large. The engine
  sews nothing under 1 mm² as a patch of its own.

The step changes the pixels of those patches only. On 140 photos it changed 75 patches on 55 of them. Each was
looked at beside the photo: about half look better, the rest the same.

**Fewer changes, all the colours** (`photo/turns.rs`, `REQ-CLI-036`). A photo's thread changes are known only once
its shapes are ordered. A thread often comes back for a few tiny areas, each a detail on a detail. In the picture the
small red spot on the cherry's shade can't sew before the shade, and the shade can't sew before the cherry. So red is
threaded twice. In the shade's thread the spot costs a few square millimetres and saves a rethread by hand:

<!-- shot: photo-shared-thread -->
![A red cherry on grey, drawn twice, with a dark red shade along its lower right side. On the left a small red spot lies on the shade, ringed. Under it 4 spools stand for the threads in the order they sew: grey, red, dark red and red again, the last one ringed. On the right the ring on the shade is empty, as the spot sews in the dark red round it. Under it are 3 spools: grey, red and dark red.](../images/generated/photo-shared-thread.png)
<!-- /shot -->

With `--style photo`, a photo that takes more than 9 thread changes as it was first laid is brought to 9 that way, and
all its colours stay:

- **An area may take the thread of an area it overlaps,** above or below it. It takes no other.
- **It costs** what it covers in mm² times how much further from the photo it then lies, up to 3 times as much the more it
  stands out from what is round it. The photo is compared with what shows of it between the areas on it, by the
  pixels whose middles lie in it. In an eye 1 mm² large most of the pixels it touches are the fur's.
- **What a person looks at stays.** Where more than 30 % of an area lies in the tenth of the photo that stands out most,
  it changes only when the other thread is at most 10 further off. Here the pixels it touches count too, where they
  say more.
- **A pair stays a pair.** 2 parts that the look-alikes' step laid alike, or of which it brought one back, never change.
- **For each row of threads tried the cheapest areas are found exactly** (`photo/turns/cut.rs`). Each area is a chain of
  links from a source to a sink, one link for each turn, as wide as its price in that turn's thread. A cut through the
  chains gives each area a turn. The links between the chains keep it from cutting an area before the one under it. The
  cheapest cut costs what the most water costs that flows through.
- **The row is looked for.** Of the photo's own row each way to leave turns out is tried. From each of the 20 cheapest the
  search goes to the cheapest row that swaps 2 turns or changes one, again and again until none is cheaper. A row of more
  than 14 turns isn't looked at.
- **All of them together cost no more than 5 for each mm² of the photo** (M13.159). Dearer than that they are what the photo shows, and it is
  laid again.

The new threads are written into the traced document (`stitchcraft_vectorcraft::recoloured`), which is planned again.
It is kept when it sews in 9 changes or fewer, and `SC-I1212` says how many areas changed. A design that sews too thick can
be planned with a thread change more (`REQ-AUTO-189`). Where each thread's turn is ordered whole, such an order isn't
taken when it goes over 9, and the other ways to sew it thinner follow (`REQ-AUTO-246`). Which area lies over which comes
from the engine: `stitchcraft_engine::plan_within` stops at the order of a design in too many changes and gives it back.

Measured on 2026-12-24 on 109 plans of 85 photos, 73 of them 90 mm across, 12 as large as the hoop holds and 12 at both
sizes. The 92 that took 9 changes or fewer sew as before, byte for byte. Of the other 17:

- All sew in 9 changes and 8 colours. Laid again, 14 of them had 7 colours.
- 1 to 7 areas changed on 16 of them, and 18 on one. They cover 1 to 173 mm².
- The thickest spot is 4.0 fills, where one was 4.2.
- Detail is level: 0.863 and 0.868 at the median, and none differs by more than 0.02. In details half as large it is
  0.725 and 0.724, and worse on 2, by 0.02 and 0.04.
- 6 of them take 1 or 2 thread changes more than laid again: 9, where they took 7 or 8.
- The median time is 16 seconds, for 18 before. The slowest takes 48, for 49, and 4 take longer. Both programs were timed one
  after the other on a busy machine.
- Bare cloth, with each row end pulled in 0.3 mm, stays within 0.01 % of the picture on 12. On 5 it rises by up to
  0.04 %, along the picture's outer edge, where the rows end ragged before and after. 1 mm in from the edge none rises
  by more than 0.009 %.

48 more photos, never looked at, were planned in both sizes and scored in numbers. 22 of the 96 plans change, and 72 are the
same bytes. The other 2 are of 1 photo that takes over 15 minutes with this rule and without it (M13.113). All 22 have 9 changes
and 8 colours, where 18 had 7. Detail is 0.877 before and 0.882 after on average, and 0.741 and 0.745 in details half as
large. One photo above the limit of 4 fills goes from 4.5 to 4.7 on its thickest spot. Of its cloth 9.0 mm² was
above 4 fills before, and none to a tenth of a mm² is now.

A second bar was tried and dropped: that no area changes that touches a small patch standing out, such as the rim of an
eye. It held back 20 to 50 % of a photo's areas, and 2 of the 17 no longer came to 9.

**Laid again over 9 thread changes** (`REQ-CLI-034`). Where no small areas bring a photo to 9 thread changes,
`stitch plan` lays the photo again at twice each patch's price. What stands out keeps its first price, since
dearer for all alike the photo lost an eye. If the design still has more than 9, the photo is laid in 7 colours at the
first price, and since M13.158 then in 6 and in 5. Since M13.159 the areas of each such design may take a neighbour's thread too. A new design is kept only when it sews with fewer changes, and `SC-I1210` gives the count before and
after. Before M13.112 a photo over 9 was always laid again: of 93 photos 3 twice and 5 three times, and none ended over 9. With `--colours` a photo is laid once.

Measured on 2026-12-30 on 103 photos with no setting: 2 were left over 9, both photos of a patch. The first took 10 changes and takes 9 in 6 colours,
and its gold border gets a few brown patches. The second took 11 and takes 8 in 5 colours. There the light blue behind an eagle becomes the dark blue
beside it, and the letters lose their ragged second brown. The other 101 sew the same file.

**No large area in a wrong colour** (M13.159). The cheapest areas could be dear ones. In a city's seal, a drawing with too many shades to pass for one,
the white inside the ring sewed black: 4,710 mm². Measured on 2026-12-30 on 138 pictures laid as photos, against M13.158. In 4 the areas came to 8.5 to 101 for each
mm², and in the dearest of the others to 4.0. With the limit of 5, and the areas looked at after each laying, 6 pictures sew otherwise:

| Picture | Before | Now |
|---|---|---|
| a city's seal | its white ground black | white, in 6 colours. The small star in its middle takes the olive round it |
| a brigade's patch | its red ring and its red number black | red, in 7 colours |
| a space mission's patch | half of a white planet grey | white, in 7 colours |
| a fire department's patch | light blue rims and a ribbon white | light blue, in 6 colours. The green leaves are dark grey |
| a patch with an eagle | 5 colours, its light blue gone | 8 colours, the light blue there |
| a police patch | its letters in broken outlines | whole letters, in 6 colours |

All 138 sew in 9 thread changes or fewer.

A laying over 9 is planned no further than its order, but for the one that sews in the end. The colours and the look-alikes come from
the photo alone. The next laying takes them from the one before.

**How long it takes** (2026-12-24, 2 cores, 12 photos, medians). The hoop's size is what a photo takes with no
`--size`, 129 to 179 mm. "Before" is main before M13.110.

| Size | Seconds before | Seconds now | Slowest before | Slowest now | Detail before | Detail now | Thickest before | Thickest now |
|---|---|---|---|---|---|---|---|---|
| 60 mm | 1.1 | 3.9 | 5.8 | 7.2 | 0.62 | 0.71 | 4.6 | 3.9 |
| the hoop's | 4.7 | 16.3 | 23.9 | 46.6 | 0.82 | 0.87 | 4.2 | 4.2 |

At the hoop's size 8 of the 12 show more fine detail than before and none less.

**The count is 8.** The owner's rule is that a photo sews in fewer than 10 thread changes. `--colours` asks for
more or fewer.

**Measured** on public sets of photos, kept out of the repository, 90 mm across. In 8 colours of its own in
place of the machine's 61, the mean distance to the photo (HyAB) fell from 19.9 to 10.0 on 100 photos and from
19.4 to 9.9 on 250 others (M13.106). Each of the 350 came nearer. The table is of the laying by price
(M13.110), sewn, medians. "Before" is M13.106's laying, which joined every patch under 4 mm². Detail is how much of
the photo's fine light and dark the sewn picture shows, where 1 is all of it. The distance is seen from half a
metre. In the rows of real thread each colour is the nearest of a chart of 425.

| Photos | Laying | Detail | Distance, picked colours | Distance, real thread | Loose threads | Most thread changes |
|---|---|---|---|---|---|---|
| 73 | before | 0.80 | 5.8 | 9.6 | 30 | 10 |
| 73 | by price | 0.86 | 6.3 | 9.9 | 32 | 9 |
| 20 others, of people | before | 0.82 | 7.9 | 11.6 | 33 | 9 |
| 20 others, of people | by price | 0.86 | 8.3 | 11.5 | 31 | 9 |
| 27 pets, unseen | before | 0.79 | 6.4 | 10.4 | 31 | 9 |
| 27 pets, unseen | by price | 0.85 | 7.2 | 10.6 | 29 | 9 |
| 40 held out | before | 0.81 | 6.2 | 9.8 | 32 | 10 |
| 40 held out | by price | 0.84 | 6.9 | 10.4 | 33 | 9 |

The rule was made on the first 93. The other 67 were chosen by a fixed seed when it was done, and scored once in
numbers alone. The 27 were unopened before. The 40 were never looked at, and were scored once before in numbers for
earlier rules.

- **Detail is better** on 61 of the 73, 18 of the 20, 24 of the 27 and 36 of the 40, and worse on none.
- **The colours seen from half a metre are 0.5 to 0.7 further off** in the picked colours. On the 73 they are further on
  30 and nearer on 6, and on the last 67 further on 31 and nearer on 5. Most of that is the price of more small patches. One blue sky turned grey, and another sky lost its
  clouds.
- **In real thread they are 0.3 further off** on the 73 and 0.6 on the 40. Each colour is rounded to a spool alone, so 2 can
  move apart. Picked from the 425 threads in place of the photo's own colours, 8 colours came nearer the photo than
  before on 47 of the 73. A list of a person's own threads is the next step, and the pick takes any list already.
- **Stitches** rise by 11 % at the median of the 73.
- **Loose threads and thickness** are of plans before the turns were ordered whole. With that order 25 threads are left
  loose at the median, for 24 before this laying. 3 of the 73 sew over 4 fills on a spot, 5.3 at the most, where none did
  before. The finer picture lays more strips on each other there.

**Faces.** 30 faces of people and 31 of pets were looked at enlarged, as sewn, beside the photo. Of the people 19 look
better than before, 8 the same and 3 worse. Of the pets it is 18, 11 and 2. Both eyes are there and alike on 15 of the 24
pets that show 2, where they were on 12. The 5 worse ones have skin or fur in deep shadow that falls into black, or a
patch of a foreign hue on the skin.

2 ways to choose a better set for faces were tried, on one half of 93 photos, and dropped. Sets within 5 % of the
least sum can differ much in a face, and the least sum isn't the best face more often than chance.

- **The set that keeps what stands out nearest once laid**, of those within 5 %, changed 23 of the 45 photos of the
  other half. There 2 faces of people were better and 2 worse, and so it was with the pets: a pink nose came back on
  one cat, and a dog's pink tongue turned grey.
- **Each part of the picture counted, not each pixel,** took detail from the faces of pets, 0.92 to 0.88.

**How large a face must be.** A face needs room, since the engine sews no patch under 1 mm². 12 clear faces were laid
at 8 to 30 mm from the forehead to the chin and looked at flat. Both eyes and the mouth could be read on 5 of them at 15 mm,
on 8 at 20 mm and on 10 at 25 mm, and hardly on any under 12 mm.

<!-- shot: photo-face-sizes -->
![A drawn portrait of a woman in brown hair and a blue top, and to its right the same laid flat in 8 colours or fewer with a face 10, 15 and 25 mm tall. At 10 mm the face is one bare patch of skin. At 15 mm it has its lips, a shadow down one side and one dark spot for an eye. At 25 mm both eyes are there with their whites, and both brows.](../images/generated/photo-face-sizes.png)
<!-- /shot -->

**Threads a person names.** With `--keep-colour` or `--drop-colour` the colours are picked from the machine's
threads: the kept ones, and with them those that bring the photo nearest. The photo is traced once then.

**The thread's identity is the wanted colour.** The plan, its preview, its report and the printed list keep
it. A PES file has room for one of the machine's entries for each thread. The machine's screen shows the nearest of
those, and each thread gets an entry of its own ([data model](data-model.md)). An entry much more
colourful than the thread, paler or of another hue counts as further from it, since CIEDE2000 alone names a grey by a
vivid entry of its lightness and a dark red by a fuchsia. The list gives each thread's own colour in plain words and as `#rrggbb`, and the screen's name
beside it (`REQ-THREAD-004`).

**What it doesn't do.** A small colour that nothing near it shares can still lose its thread: of 2,802 on the 73
photos about 1 in 8 did, and a ninth thread didn't cure it. On 9 of 24 photos of animals the 2 eyes still
differ, mostly where one lies in shadow. Dark skin before a dark, muted background can share a thread with
it. Nothing of this has been sewn on fabric yet.

**When the picture can't be read** by `stitch`, it is traced as it is, in the machine's threads, and
`SC-W1209` says why. So it is with a `stitch` built without its `cutout` feature, which decodes pictures and
is on by default.

## A photo that passes for a drawing

M13.115 (`REQ-CLI-045`). A tree before a white sky, or a thing on a black ground, has the flat pixels of a drawing: the sky
is one colour, and the leaves aren't flat, so [the first test](#a-photo-in-its-own-colours) leaves them out. Traced as a drawing, each leaf becomes a
shape. So without a style `stitch` counts the pieces the picture falls into, and lays it as a photo when there are more than 9,000.

<!-- shot: photo-or-drawing -->
![On the left, a photo of a tree with a brown trunk and a round crown of small green leaves before a white sky. In the middle, a part of it near the trunk drawn larger, in the 10 colours or fewer of a drawing. It shows hundreds of separate leaves, small green or brown discs on white and on the trunk. On the right, the same part laid flat as a photo. The crown is a few broad patches of light and dark green. They turn grey-green and grey where the leaves thin out, and the brown trunk stands beside them.](../images/generated/photo-or-drawing.png)
<!-- /shot -->

On the left is such a photo, drawn by a program. In the middle is a part of it as it would be traced as a drawing, and on the
right the same part laid as a photo.

**The count** (`photo/own/pieces.rs`). Each pixel takes the nearest of [the colours the picture is drawn in](#a-drawing-in-its-own-colours),
10 at the most. A piece is 4 pixels or more of one colour, joined at their sides. The count comes before
the trace and stops at the bound. It took 1.4 to 3.2 seconds on 6 photos of 13 to 36 megapixels, and under 0.1 seconds on a logo 1,200
pixels wide. `--colours` doesn't change it, since what a picture is doesn't depend on how it is traced.

**The bound** was measured on 2026-12-26:

| Pictures | How many | Most or least pieces | Points of the trace | Own colours |
|---|---|---|---|---|
| logos, patches and words, 300 to 1,200 pixels wide | 326 | 619 at the most | 4,634 at the most | 1 to 9 |
| the same enlarged 3 and 7 times, or with a soft shadow | 551 | 2,026 at the most | not traced | 2 to 11 |
| the same drawn 300 to 6,000 pixels wide, clean and as JPEG files at quality 70 and 50 | 2,015 | 4,640 at the most | not traced | 1 to 9 |
| photos laid flat in 4 to 9 colours | 79 | 2,671 at the most | 50,670 at the most | 4 to 10 |
| large photos that pass for drawings, of 48 | 6 | 18,836 at the least | 85,066 at the least | 4 to 13 |

9,000 is about twice the most of a drawing and half the least of the photos. The points of the finished trace part the groups
too, less clearly, and the trace of the 6 photos alone takes 21 to 51 seconds. Neither the number of shapes nor of colours
parts them. One of the 6 photos has 918 shapes in its own colours, and another has 4 colours. Squares of
17 pixels off every colour of the drawing, which no clean logo has, turn up in soft shadows and in small JPEG files.

**What changes.** Of the 6 photos, 90 mm large, 2 were planned before M13.115, in 265 and 377 seconds. One ended with `SC-E0004`
after 565 seconds. The documents of 2 were larger than the 64 MB `stitch` reads (`SC-E0816`), and one plan was stopped for lack of
memory on a machine of 8 GB. Now each is planned, in 9 to 18 seconds, 7 to 16 of them processor time. At 60, 75, 90 and 120 mm and as large as
the hoop holds they sew in at most 8 colours and 8 thread changes. 5 of those 30 plans sewed over 4 fills on a spot, up to 7.0, until such a photo
got [the whole photo style](#a-photo-recognized-without-a-style). For the 405 drawings and flat photos of the measured set that
pass the first test, VectorCraft gets the same bytes as before.

**Photos under the bound.** Made smaller, a photo has fewer pieces. The 6 and 3 others of the 48 pass for a drawing at 300 to 3,000 pixels
in 33 pictures. 10 of those fall into more than 9,000 pieces, all 1,200 pixels wide or more. The other 23, and one of 250 small photos,
were traced as drawings, in 1 to 32 seconds of processor time and 4 to 848 shapes. Most look truer laid as a photo.

**Rough places** (M13.120, `REQ-CLI-048`, `photo/rough.rs`) tell 9 of those 24, and 9 of 12 pictures of things on white paper that
passed for drawings. Fur, leaves and stone are nowhere flat, and light and dark change to and fro in them. A drawing's areas are
flat, and its soft edges and shadows get darker one way. So a pixel is rough when no pixel up to 8 across and down from it is
flat, and the changes in lightness round it are steep and point different ways. Small letters are rough too, so a photo
needs 11,000 rough pixels, and they must be 7.5 % or more of the picture without its plain ground.

| Pictures | How many | Rough pixels, where their share is 7.5 % or more | Share, where there are 11,000 or more |
|---|---|---|---|
| drawings, and photos laid flat, 300 to 6,000 pixels wide, clean, enlarged, with shadows and as JPEG files | 4,777 | 5,614 at the most | 0.2 % at the most |
| photos told now | 18 | 11,780 at the least | 8.3 % at the least |

The bound of 11,000 also keeps small pictures out: a photo 300 pixels wide with 10,304 is still traced as a drawing. The
search takes up to 4 seconds on 24 megapixels, on a busy machine. The pieces for each pixel, the flat share of what isn't ground and
the distance from the blends of 2 colours were measured too, and part nothing.

**Photos laid flat already**, by a posterizing program, stay drawings. They hold few colours on purpose, and their
patches trace as they are.

## Grain in a drawing

M13.131 (`REQ-CLI-070`). Programs that make pictures leave grain, and so do scans and films: each pixel lies a few levels off its colour, by
chance. No pixel of such a logo is [flat](#a-photo-in-its-own-colours), so it was taken for a photo. Its thin lines broke, and
shades of that noise took threads. Now `stitch` takes the noise off and looks again. When a flat drawing lies under it, that is traced
[in its own colours](#a-drawing-in-its-own-colours), and `SC-I1220` says so.

<!-- shot: drawing-grain -->
![A badge in navy lines on cream, 3 times: a boat with 2 sails over waves and the word HAVEN, in 2 rings. On the left it has grain, like fine sand. In the middle, laid flat as a photo, the lines of the sails, the waves and the outer ring are broken, a part of the V is grey, and pale pink clouds lie on the cream. On the right, cleaned, every line is whole and the cream is even.](../images/generated/drawing-grain.png)
<!-- /shot -->

On the left is a badge with grain, drawn by a program. In the middle it is laid flat as the photo it was taken for, and on the right it is
as `stitch` traces it now.

**The cause, proved.** Of 61 drawings in grain of 3 levels none was told a drawing. All 61 failed the test of flat pixels. Only the 2
that fail without grain too had more than a few colours.

**Taking it off** (`photo/grain.rs`). The spread of the levels is measured in squares of 11 by 11 pixels. In the calmest quarter of them it is the noise alone. From 0.8
levels on, each pixel becomes the mean of those round it that lie within 3 times the noise of it. A pixel across an edge lies
farther off and doesn't count, and no edge is blurred. It is done 3 times, with steps of 1, 2 and 4 pixels, since soft grain is blotches a few pixels wide.

**Is it a drawing?** (`photo/drawing.rs`). A photo without noise is flatter too, so the test is stricter than for a clean picture:

| Test | Bound | What it keeps out |
|---|---|---|
| Flat pixels in 8 colours or fewer | 99.75 % of them, where a clean picture needs 98.75 % | most photos |
| The commonest colour and those that lead on from it, each a step of 4 levels from the last | 12 steps at the most | a sky or water that fades. Drawings had 10 at the most, and photos that passed the other tests 16 or more |
| What lies beside that ground is flat | a quarter of it, unless it is under 1 % of the picture | a skier on snow, a bird in the sky |
| What is flat there is in 7 colours or fewer | 99.5 % of it | what is left |

Then come the [2 tests](#a-photo-that-passes-for-a-drawing) that every drawing without a style gets.

**Large pictures.** Cleaning 48 million pixels takes 25 seconds, and nearly no photo hides a drawing. So of a picture over a
million pixels tiles are looked at first, a million pixels of them at the most. The rest is cleaned only when they look like a drawing. A photo of 48
million pixels takes under a second to tell.

**Measured** on 2026-12-29 with 99 logos, patches and words, each with 8 kinds of grain:

| Grain | Told drawings before | Now |
|---|---|---|
| none | 80 | 80 |
| even, of 3, 6 and 10 levels | 0, 0 and 0 | 78, 76 and 74 |
| in light and dark alone, 4 levels | 23 | 79 |
| soft, 4 levels | 17 | 76 |
| in blotches, 3 levels | 26 | 73 |
| a film's, as a JPEG file | 81 | 81 |
| soft, as a JPEG file | 53 | 65 |

Of 40,805 photos none became a drawing that wasn't one before. The bounds were set on 22,335 of them, and the other 18,470 were asked once,
with every number fixed.

281 of the grainy drawings were sewn 100 mm large, before and after. 147 change, and each was looked at. They sew in 2.3 thread changes on average where
they took 6.6, with 18 jumps where they had 37. Letters and thin lines are whole again. In one of them, in one kind of grain, the thin gold
lines on a horse's wing are missing. The same 99 drawings enlarged to 4,000 pixels were tried too, every other one: of 40 told without grain 37 are told with it.

**What isn't told.** 19 of the 99 drawings aren't told one without grain either: they have shadows, fades or more than 8 colours. Details fainter than about 3
times the noise go with it.

**`--style logo`** says that the picture is a drawing, and the pieces aren't counted. Such a photo is then traced as before M13.115. Of 2 tried, one was planned in
175 seconds and one ended with `SC-E0004` after 405.

## A photo recognized without a style

M13.120 (`REQ-CLI-046`, `REQ-CLI-047`). Most people won't know `--style photo`. Until M13.120 a photo without it was laid flat as a photo and
then planned with the defaults, which are a logo's. Now it gets the whole style: every setting, the second picture in favour of its subject and the plans again where it sews
thick. `SC-I1216` says so, and that `--style logo` chooses otherwise. There is one list of settings, the preset `photo` in the engine's
`auto/rules.rs`. What was said of the trace picks it (`ReadingArgs::rules_of` in `cli.rs`), so the machine file has the same bytes as with
`--style photo`.

**What it changes.** 122 photos, 90 mm large, planned on 2026-12-26 without a style, as `main` did and now:

| | Before | Now |
|---|---|---|
| over 4 fills on a spot | 44, up to 6.7 | none, up to 3.995 |
| largest area left out | 43 | 2, both white paper |
| thread changes | 7.7 on average, 9 at the most | 8.1 on average, 9 at the most |
| stitches, on average | 20,356 | 21,016 |
| threads cut, in all | 7,083 | 6,511 |
| processor time, on average | 7.1 s | 12.4 s |

Among the 41 areas that were lost and now sew are a night sky, the sea and the dark head of a dog. 36 of the photos were looked at blind,
columns shuffled: 17 are better, 3 slightly worse and 16 alike. 10 of the photos at 60, 75 and 120 mm and at the hoop's size gave 17 plans of
40 over 4 fills before and none now, and take 15 seconds of processor time for 9.

**Plain white paper** (`photo/paper.rs`, `REQ-CLI-047`). A thing photographed on paper is wanted without it: the paper is the fabric's own colour, and sewn it is a grey
square with more stitches than the thing. So without a style the paper is left out, and `SC-I1217` says that `--style photo` sews it.

<!-- shot: photo-on-paper -->
![On the left, a photo of a yellow-green pear with a brown stem and a small red berry on light grey paper, with a faint shadow under the pear. In the middle, all of it laid flat in 8 colours. The paper is one light grey square. On it lie the pear in 4 greens, with a thin grey rim, and the berry in one red. On the right, the same laid flat without the paper, on blue fabric. The fabric shows round the pear and the berry up to their edges. There is no rim, the pear has a pale yellow highlight as well, and the berry has 2 reds.](../images/generated/photo-on-paper.png)
<!-- /shot -->

1. **Which photo.** 80 % or more of the picture's edge lies within 10 of one light, nearly grey colour. 96 pictures of 24 things on 4 papers have
   97.8 % or more. Of the photos without paper one has more than 57 %, a pale pavement from above. A round patch cropped to its rim
   fills the picture to its sides, and the paper shows only in the corners. So since M13.141 60 % is enough where the first 2 mm
   of the edge on both sides of all 4 corners are paper.
2. **How far it goes.** From the edge on, while each pixel is grey and within 2.5 of the ones beside it. A soft shadow
   goes with it, and a pale outline stops it. The pavement's joints stop it too, 90 mm large. Of what has its colour 27 % is reached, where a paper has 89 % or more.
   The bound is a half.
3. **What it can't take.** A white dog is as light and smooth as the paper in places. What the cut-out's models find to be the
   subject by a half stays, but for strips up to 1 mm wide, since the models draw an outline a little wide.
4. **The rim.** Up to 3 pixels at the thing's edge are blends with the paper. They take the thing's colour, or a pale line would sew round it.
5. **The outline.** The paper ends at whole pixels of 0.25 mm, which gave the fills a ragged edge. So the outline is smoothed
   over 0.35 mm and cut on pixels half as large.

20 pictures of things on paper take 10,792 stitches on average, 13,020 before, and sew 3.9 fills at the most, 4.4 before. The paper is taken out before the colours are picked, so all 8 are the thing's.
Tried first, the engine's own [background rule](#a-photos-lowest-shape-measured) left out the paper alone. The shadows and a pale rim sewed, and a pale head was lost with the paper.

M13.141 was measured on 83 photos on 2026-12-28: scans of patches, coins on white, snow, fog, white skies and animals. It changes 2 and
no other, both patches cropped to their rims, with 74 and 79 % of their edge paper. They sew 2,574 and 2,136 stitches fewer.

**What it doesn't do.** A steep shadow that a patch throws on its paper sews as pale scraps along the rim, as on 1 of those 2. Laid in the photo style, a leopard on white loses many of its spots. Paper that a thing encloses, as between a tail and a leg, sews. So does snow, which is a place. The answer can hang on the size. At 90 and
120 mm the pale pavement sews. At 60 and 75 mm its joints are finer than the pixels it is laid from, so it is left out as paper. With
`--keep-colour` or `--drop-colour` the models don't run, so a white thing on white can lose parts. On 1 of the 122 photos the second
picture costs a dog the tan spots over its eyes, as it does with `--style photo`. The 24 things were cut out of photos by the same models that hold
the subject here, so a white thing in a real photo may fare worse than the white dog did.

## A photo of a patch

M13.146 (`REQ-CLI-059` to `REQ-CLI-061`, `SC-I1218`, `SC-I1219`). A patch is sewn in 2 to 8 threads, and its photo shows each of them in light, in
shade and in the shine of satin. Laid as [a photo](#a-photo-in-its-own-colours), those lights are colours of their own, so a patch of 2 threads sews in
8, and each of its letters in ragged pieces of 3 of them. `stitch plan --style patch` tells the light from the thread, and lays the
patch flat in its threads. VectorCraft then traces a flat drawing, which sews with the logo style's settings.

<!-- shot: photo-of-a-patch -->
![On the left, a photo of a round sewn patch on a cream table. A white peak stands on green ground before a navy sky with a gold sun, and the border is gold. Its threads are lighter and darker by turns, and it throws a soft shadow. In the middle, the photo laid flat as a photo. The table is a grey square, the border is striped in 2 golds, and thin dark lines run along the peak. On the right, the patch laid in the patch style, on blue fabric, larger, without the table. It has 4 flat colours: navy, gold, white and green.](../images/generated/photo-of-a-patch.png)
<!-- /shot -->

**The steps** (`apps/stitchcraft-cli/src/photo/patch/`):

1. **The table goes** (`backdrop.rs`). A light, nearly grey colour round half of the picture's edge is a backdrop. A lamp lights it from one side, so
   its colour is a smooth surface over the picture, fitted to what was found of it a few times over. The patch's soft shadow goes with it. It is
   told by being grey without an edge, and by darkening towards the patch. The patch then fills the size asked for.
2. **The texture goes** (`smooth.rs`). Each pixel takes the middle value of the 25 round it, and then twice the mean of those near it that look like it.
   That spares the edges. A patch is laid 800 pixels along its longer side at every size, since its stitches are as fine as its photo.
3. **The threads are found** (`threads.rs`). Thread in shade is the same colour with less light: its lightness and its strength fall together. So a place is measured
   against a thread in the light that brings the 2 nearest. What is left over counts in full, a change of light a little, and the shine along
   a strong hue by a quarter. 28 colours far apart are found first. The one that is missed least goes, again and again, until the next would
   be missed.
4. **It is laid** (`flat.rs`). How badly each thread explains a place is averaged over half a millimetre, along the picture's edges and not across them.
   Then 2 threads that are one in other light are joined by how they lie: shade and shine run along a thread in strips. Patches of thread
   under 0.8 mm² take the thread they touch.

A picture that is [a flat drawing](#a-drawing-in-its-own-colours) by its pixels is traced as one in this style too, since a drawing has no light and shade. On
20 drawn emblems the steps above lost white lines and small letters.

**Measured** on 2026-12-29, 100 mm large, against the same photos without a style:

| Photos | How many | Thread changes | At the most | Stitches, on average |
|---|---|---|---|---|
| that the bounds were chosen on | 58 | 8.7 → 3.7 | 11 → 7 | 36,250 → 21,602 |
| of patches, never used for that | 16 | 9.1 → 5.8 | 12 → 15 | 30,530 → 22,569 |
| the same 16, with what they led to | 16 | 9.1 → 5.2 | 12 → 9 | 30,530 → 21,912 |

The 16 led to 2 changes. A drawing is traced as a drawing, and a patch that takes more than 9 thread changes is laid again more simply, as
[a photo](#a-photo-in-its-own-colours) is. The 74 were looked at side by side on a screen. None has been sewn from.

**Tried and dropped.** Counting only the places that are flat lost thin letters and small figures. Joining threads by their hue alone turned the
dark brown letters of a gold badge gold, so neither may be far darker than the other. Joined threads take the richer of
their 2 colours: the middle of both turned gold olive.

**What it doesn't do.**

- **A dark or speckled backdrop** stays, such as a jacket or a table of stone, and sews.
- **A white border on white,** or a grey one as light as the table, can go with the table in part or whole.
- **2 threads of nearly one hue** can be read as one, such as 2 blues. So can a colour that only a few tiny details have. `--keep-colour X,Y` keeps one.
- **Words under about 3 mm** run together, as in every style.
- **A small change of the picture can change the threads found.** On 2 of the 58 a small figure sewed or didn't by a few pixels more or less in the crop.
- **It isn't chosen by itself.** `stitch` doesn't tell a photo of a patch from other photos.

## A picture in 6 threads

Roadmap step M13.20. The owner's machine has one needle, so each thread change is a rethread by hand, and a
design in 6 threads is what she wants to sew. Phase 1 measured what the colour count costs on a varied set
on 2026-11-20, on main `571d3928`. `stitch plan` lists each thread's share of the stitches
(`REQ-AUTO-162`). A person keeps a colour of the picture (`REQ-AUTO-160`) or leaves one out
(`REQ-AUTO-161`). The owner chose each of them on 2026-11-21.

### The colour count today

`stitch plan picture.png` asks Image Trace for at most `--colours` of the machine's threads, 6 unless it
says otherwise ([how many colours](#pictures-from-the-command-line)). The tracer chooses the threads, and
flat art takes fewer than asked: the emblem traces in 4 at every count, the lettered patch in 5 and the
pear in 9 at most. StitchCraft merges no colours before planning. After it, automatic digitizing merges specks
and thin lines into their neighbours, which may take a part's thread away ([likeness](#likeness)), and a
mark keeps a part from merging ([marks that keep parts](#marks-that-keep-parts)). A mark keeps a part's
shape. It can't give the part a thread the trace didn't choose. The sewing order sews each thread as long
as it can ([sewing order](#sewing-order)). `stitch plan` lists the threads in the order the machine sews them, one
line each time a thread is threaded, and the report has the same list under `threads`. How much each
thread sews is the [list of shares](#the-list-of-shares).

### What 6 threads costs

Each picture was traced 100 mm across in the reference machine's threads, by VectorCraft 0.24.1's command
line with the steps of [pictures from the command line](#pictures-from-the-command-line), and digitized
with the defaults. The set is the 2 cut-outs of the dog, the pear, the drawn emblem, a lettered patch drawn
in code, and 4 photos from Wikimedia Commons kept locally. One is of magnolia blossoms and one of a goose. The
other 2 show coleus leaves and a castle by a pond.

- **Colour error** is the mean distance in Oklab, times 100, between the picture and its trace, on a grid
  of 0.25 mm.
- **A small detail** is a piece of the picture of 1 to 25 mm² whose pixels each lie 0.10 or more in Oklab
  from the median colour of the 4 mm round them, and whose mean colour lies 0.12 or more from the mean of
  a ring 1 mm wide round it. It is bright when it is lighter than its ring by 0.05 in lightness, or more
  colourful by 0.05 in chroma. The trace keeps a detail when the thread that covers most of it differs from
  the one that covers most of its ring, and lies nearer the detail's own colour than the ring's.
- **Likeness** is the [likeness](#likeness) of the stitches to the trace. The thickest spot is
  [the cap's](#the-thickest-spot) measure, in fills. Stitches, jumps and thread changes are the plan's.

| Picture | Colours | Threads | Thread changes | Colour error | Small details kept | Bright ones kept | Likeness | Stitches | Jumps | Thickest spot | Plan, s |
|---|---|---|---|---|---|---|---|---|---|---|---|
| dog-turf | 4 | 4 | 5 | 8.3 | 14 of 20 | 6 of 10 | 0.86 | 8,618 | 45 | 3.93 | 2 |
| dog-turf | 6 | 6 | 8 | 6.8 | 13 of 20 | 7 of 10 | 0.86 | 9,530 | 69 | 3.87 | 3 |
| dog-turf | 9 | 9 | 12 | 6.8 | 13 of 20 | 7 of 10 | 0.83 | 10,100 | 75 | 3.97 | 3 |
| dog-turf | 12 | 11 | 13 | 6.8 | 13 of 20 | 7 of 10 | 0.84 | 10,021 | 75 | 3.99 | 3 |
| dog-run | 4 | 4 | 5 | 9.8 | 22 of 37 | 11 of 17 | 0.93 | 9,264 | 47 | 3.97 | 2 |
| dog-run | 6 | 6 | 8 | 7.3 | 19 of 37 | 10 of 17 | 0.90 | 10,630 | 58 | 3.92 | 3 |
| dog-run | 9 | 9 | 11 | 6.6 | 19 of 37 | 12 of 17 | 0.92 | 11,779 | 76 | 3.98 | 4 |
| dog-run | 12 | 12 | 15 | 6.3 | 21 of 37 | 12 of 17 | 0.90 | 12,117 | 79 | 4.18 | 3 |
| pear | 4 | 3 | 2 | 3.3 | 1 of 1 | 0 of 0 | 1.00 | 5,509 | 5 | 4.00 | 0 |
| pear | 6 | 5 | 4 | 3.1 | 1 of 1 | 0 of 0 | 1.00 | 6,783 | 8 | 3.74 | 1 |
| pear | 9 | 8 | 8 | 3.1 | 1 of 1 | 0 of 0 | 1.00 | 7,063 | 11 | 3.48 | 1 |
| pear | 12 | 8 | 8 | 3.1 | 1 of 1 | 0 of 0 | 1.00 | 7,063 | 11 | 3.48 | 1 |
| emblem | 4 | 4 | 4 | 0.3 | 20 of 23 | 20 of 21 | 1.00 | 17,185 | 7 | 3.96 | 0 |
| emblem | 6 | 4 | 4 | 0.3 | 20 of 23 | 20 of 21 | 1.00 | 17,185 | 7 | 3.96 | 0 |
| emblem | 9 | 4 | 4 | 0.3 | 20 of 23 | 20 of 21 | 1.00 | 17,189 | 7 | 3.96 | 0 |
| emblem | 12 | 4 | 4 | 0.3 | 20 of 23 | 20 of 21 | 1.00 | 17,189 | 7 | 3.96 | 0 |
| patch | 4 | 4 | 3 | 6.6 | 17 of 22 | 16 of 21 | 1.00 | 22,103 | 35 | 4.25 | 2 |
| patch | 6 | 5 | 4 | 6.2 | 18 of 22 | 17 of 21 | 1.00 | 22,295 | 47 | 4.25 | 3 |
| patch | 9 | 5 | 4 | 6.2 | 18 of 22 | 17 of 21 | 1.00 | 22,295 | 47 | 4.25 | 2 |
| patch | 12 | 5 | 4 | 6.2 | 18 of 22 | 17 of 21 | 1.00 | 22,295 | 47 | 4.25 | 3 |
| magnolia | 4 | 4 | 6 | 7.4 | 21 of 41 | 13 of 25 | 0.84 | 34,702 | 247 | 3.94 | 57 |
| magnolia | 6 | 6 | 10 | 6.5 | 22 of 41 | 15 of 25 | 0.85 | 36,095 | 324 | 4.22 | 62 |
| magnolia | 9 | 9 | 15 | 6.4 | 23 of 41 | 17 of 25 | 0.85 | 35,818 | 388 | 4.21 | 62 |
| magnolia | 12 | 12 | 47 | 6.3 | 24 of 41 | 17 of 25 | 0.85 | 35,558 | 376 | 4.52 | 77 |
| goose | 4 | 4 | 5 | 7.3 | 6 of 79 | 3 of 71 | 0.82 | 34,523 | 125 | 3.89 | 112 |
| goose | 6 | 6 | 10 | 6.3 | 51 of 79 | 48 of 71 | 0.82 | 36,047 | 181 | 4.37 | 97 |
| goose | 9 | 9 | 14 | 6.0 | 50 of 79 | 47 of 71 | 0.83 | 36,256 | 184 | 4.04 | 104 |
| goose | 12 | 12 | 16 | 5.8 | 38 of 79 | 36 of 71 | 0.84 | 35,977 | 177 | 4.01 | 98 |
| castle | 4 | 4 | 7 | 7.5 | 36 of 61 | 9 of 24 | 0.73 | 28,201 | 119 | 4.40 | 48 |
| castle | 6 | 6 | 9 | 7.2 | 31 of 61 | 6 of 24 | 0.78 | 27,188 | 114 | 3.82 | 53 |
| castle | 9 | 9 | 13 | 6.4 | 35 of 61 | 9 of 24 | 0.83 | 28,402 | 121 | 4.21 | 77 |
| castle | 12 | 12 | 18 | 6.2 | 42 of 61 | 10 of 24 | 0.83 | 30,127 | 153 | 3.96 | 57 |
| coleus | 4 | 4 | 6 | 11.0 | 5 of 24 | 2 of 19 | 0.83 | 52,871 | 305 | 3.71 | 123 |
| coleus | 6 | 6 | 13 | 10.4 | 4 of 24 | 2 of 19 | 0.84 | 57,546 | 487 | 4.16 | 123 |
| coleus | 9 | 9 | 46 | 10.0 | 11 of 24 | 10 of 19 | 0.84 | 58,718 | 623 | 3.98 | 113 |
| coleus | 12 | 12 | 54 | 9.4 | 13 of 24 | 12 of 19 | 0.84 | 57,769 | 633 | 4.40 | 95 |

From 4 to 6 threads the colour error falls on every photo, by 0.3 to 2.5. From 6 to 9 it falls by 0 to
0.9, and the thread changes rise by 3 to 5 on 5 of the 6 traced photos, and by 33 on the coleus. The coleus
in 9 and 12 threads and the magnolia in 12 run [the sewing order's](#sewing-order) search out of its
budget, and sew in the greedy order (`SC-I0907`). The small details kept don't rise with the
count: the goose keeps 51 of 79 in 6 threads and 38 in 12, since a count with more threads splits a
detail's ring between 2 of them. The stitches, the jumps, the thickest spot and the time to plan change
little with the count.

The colours a person misses are the small ones. Image Trace ranks the threads by the area each would
cover. The coleus is purple leaves with magenta veins, and in 6 threads it traces with no purple or magenta
thread: grey, green, brown and black. It keeps 2 of its 19 small bright details. In 9 threads it gains a
violet and keeps 10, in 12 a purple and keeps 12. The castle traces its sunlit walls in the sky's light
blue in 6 threads, and gains White in 9.

### Keeping a colour

`--keep-colour COLOUR` names a colour the trace must have, for `stitch plan` and `stitch expand`. COLOUR
is a thread of the machine by its name, in any case, a colour as `#rrggbb`, which keeps the thread nearest
it by the palette's own matching, or a pixel of the picture as X,Y, from its left and top edges, which
keeps the thread nearest that pixel's colour, its alpha left aside. A name is the first thread of that
name. Brother's palette has 2 named Flesh Pink, and the other is named by its colour. VectorCraft then
traces a picture whose colours can't be read twice. A photo is traced once ([above](#a-photo-in-its-own-colours)),
and so is a flat drawing, in its own colours ([above](#a-drawing-in-its-own-colours)).

1. It traces the picture in at most `--colours` less the kept threads, chosen from the machine's threads
   without the kept ones. These are the threads the tracer itself would choose for the rest. Image Trace
   takes 2 colours at the least, and the first trace is in 2 when fewer are left. With as many kept
   threads as `--colours` there is no first trace.
2. It traces the picture again in a swatch library of exactly the threads the first trace's shapes are
   filled in and the kept ones, and this trace is the design.

The colours are read before VectorCraft runs (`apps/stitchcraft-cli/src/colours.rs`). A mistake costs no
trace. Each name that is no thread is answered with the 3 nearest names, by the count of letters to
change. A pixel outside the picture, and more kept threads than `--colours`, are usage errors too. A pixel
needs the picture decoded, which `stitch` does only with its `cutout` feature. A build without it, such as
the WASI one that makes the golden files, refuses a pixel with a usage error that names the feature. A
kept thread the second trace leaves out, since no part of the picture is nearer its colour than the other
threads', is the warning `SC-W0822`.

Measured with the build on 2026-11-21, at 6 colours and 100 mm, VectorCraft 0.24.1, by one rule for every
picture in place of a person: keep the thread nearest the colour of the most visible small bright
detail the 6-colour trace loses, the largest by area times contrast. The pear loses none.

| Picture | Kept | Thread changes | Colour error | Small details kept | Bright ones kept |
|---|---|---|---|---|---|
| dog-turf | Gray, a thread it has | 8, as before | 6.85, as before | 13 of 20, as before | 7 of 10, as before |
| dog-run | Silver, for a grey | 8 to 7 | 7.35 to 7.41 | 19 to 21 of 37 | 10 to 12 of 17 |
| emblem | Prussian Blue, a thread it has | 4, as before | 0.32, as before | 20 of 23, as before | 20 of 21, as before |
| patch | Warm Gray, `SC-W0822` | 4, as before | 6.16 to 6.14 | 18 of 22, as before | 17 of 21, as before |
| magnolia | Amber Red, for a pink | 10 to 9 | 6.48 to 6.60 | 22 to 23 of 41 | 15 to 16 of 25 |
| goose | Silver, for a gold-brown | 10 to 9 | 6.27 to 6.32 | 51 to 39 of 79 | 48 to 36 of 71 |
| castle | Warm Gray, for an olive | 9 to 11 | 7.22 to 7.26 | 31 to 29 of 61 | 6 of 24, as before |
| coleus | Amber Red, for a green | 13 to 12 | 10.38 to 10.60 | 4 to 16 of 24 | 2 to 14 of 19 |

A kept colour takes the place of one of the tracer's threads, so the count of threads stays and the colour
error moves by 0.25 at most. The coleus keeps 12 more of its small details, and the goose loses 12. A
picture traced in a thread it already has sews as before. A trace takes 0.5 to 3.4 seconds on the set,
and a kept colour traces twice.

Before the build, phase 1 kept a colour by trace scripts of its own:

The coleus in 6 threads, Dark Fuchsia kept from a vein: the first trace chose grey, green, pewter, brown
and black. It keeps 17 of its 24 small details for 4, and 15 of its 19 bright ones, more than 12 threads
keep. Its colour error falls from 10.4 to 10.3, where 9 threads give 10.0, since the veins are a small
share of the leaves. It sews 11 thread changes where 6 threads sew 13, and 9 threads 46. In 6 threads the
castle's sunlit walls trace in the sky's light blue. With White kept they are white, 6.5 % of its area,
and the yellow-green of its hill goes, for a colour error of 7.3 where it had 7.2 and 11 thread changes
for 9.

The other threads are the tracer's choice, and no rule of StitchCraft's drops one. Measured with a stand-in
for a person, who keeps the colour of the most visible small bright detail the trace lost:

- dropping the thread of least area dropped the patch's red stars, 1.3 % of its area.
- dropping the nearer of the 2 nearest threads raised the running dog's colour error from 7.35 to 7.96.
- the tracer's own 5 threads with the kept one kept the patch as it was, gave the running dog 12 of its 17
  bright details for 10, and the coleus 16 of 24 details for 4. On the goose, a small grey kept cost it 12
  details, and the castle gained nothing.

So which colour matters is the person's to say, as for [marks](#marks-that-keep-parts) and the
[style](#choosing-a-style). A kept thread that the second trace covers with no area gets a warning, since
the person asked for it.

### Leaving a colour out

`--drop-colour COLOUR` leaves a thread out of the library of every trace, for `stitch plan` and
`stitch expand`. COLOUR reads as for `--keep-colour`. The pixels of the thread left out take the nearest of the
others. Without a kept colour the picture is traced once. A colour both kept and dropped, and dropping
every thread but one, are usage errors before VectorCraft runs. The roadmap's row planned a merge of 2
traced colours into one thread, which is not built. On the 7
pictures that traced in 9 threads, leaving out the nearer of the 2 nearest threads gave the colour error
and the details of the tracer's own 8 threads, within 0.06 and 2 details. So a merge of the nearest pair is
one colour fewer, which `--colours` gives. A person who lacks a thread, or wants a rethread less, names the
one that goes. Recolouring the traced shapes into the other thread after the trace would give pixels a
colour farther than their nearest thread. The trace leaves the thread out instead.

### The list of shares

`stitch plan` lists each thread once under `shares`, in the order it is first threaded: the stitches it
sews, their share of the plan's stitches and how many times it is threaded. The report has the same list
under `shares`. One count makes both (`commands/plan/shares.rs`), so they can't disagree. In 9 threads 6
of the 7 pictures that trace in 9 have a thread that sews under 3 % of the stitches: the goose has one of
1.0 % and the pear one of 0.9 %. In 6 threads only the patch has one, its red stars at 1.9 %. A person
sees which thread sews little before rethreading for it, and decides. The list chooses nothing.

A thread is its colour and its name, as the machine file names it. The sewing order can thread one twice,
when a thread sews under another's shapes and again over them: it is one spool, so it is one share,
threaded 2 times. The same colour by another name is another thread. A stop keeps the thread in the needle,
so it is no threading. The stitches counted are all the plan's stitches in the thread, underlay and lock
stitches among them, as the `stitches` line counts them: each uses the spool and the time.

The shares are rounded to a tenth of a percent by largest remainder, so that the shares as shown add up
to exactly 100.0. Each is rounded down to a tenth, and the tenths left over go one each to the shares
with the largest remainders, the thread threaded first among equal ones. 3 threads of one stitch each
show 33.4, 33.3 and 33.3. A thread too small to show a tenth shows 0.0 with its stitches counted. A
plan without stitches shows 0.0 for each thread it threads. The count runs over the plan the engine made,
which the work budget already bounds, as the plan's other counts do, so it charges no meter.

### What VectorCraft's command line allows

Read in its command list (`vectorcraft-cli commands`, 0.24.1), the steps
[ADR-0015](adr/0015-pictures-traced-by-vectorcraft.md) allows:

- `imageTrace.make`'s `palette` `documentLibrary` traces in at most `colors` of a library's colours, as they
  are. The tracer chooses which. No option gives a colour a place among them.
- `keepColors` traces only the library's colours within about 30 levels of the listed ones and leaves the
  rest of the picture out. Measured, the coleus with 2 colours listed kept 38 % of its area, and a listed
  colour the trace hadn't found traced as no area. It can't keep a colour.
- `swatch.library.load` loads any list of threads as the library, which is how a colour is kept or left
  out.
- `edit.colors.adjustBalance` with `includeImages` changes the red, green and blue of a placed picture
  before the trace, a correction of brightness and colour cast.

In VectorCraft itself a person traces with Image Trace's panel and chooses its palette: a colour group of
the document's swatches, `colorGroup` in `imageTrace.make`, traces in exactly the threads they put in it.
Since the plug-in traces nothing, its dialog doesn't need a control for a kept colour.

### Tone correction of a cut-out's parts

The row planned a tone correction, of brightness and colour cast, for each kept part of a cut-out, and a
share of the threads for each. No picture of the set needs it. The set's photos are lit evenly. The
dim photo that showed the need is the owner's own, which can't be a test case here. A correction for each part
needs the cut-out to name its parts, and a share of threads for each needs a trace for each part. A
correction of the whole picture is `edit.colors.adjustBalance` before the trace, or the person's own
photo editor. It is left to a step of its own, with dim pictures to measure it on.

### Decisions for the owner

Each with the recommendation.

- **The default count stays 6.** It is the default already. 4 threads raise every photo's colour error by
  0.3 to 2.5 and lose the goose's details. 9 threads cost 3 to 33 thread changes more on each traced photo
  for 0 to 0.9 of colour error. Recommended: 6.
The owner answered on 2026-11-21: yes to each.

- **A kept colour, named or clicked.** `--keep-colour` with a thread's name, a colour or a pixel.
  Recommended: each of them. A person sees a pixel, and the share list shows a name.
- **The rest of the threads are the tracer's.** The other choices are a rule that drops the smallest or the
  nearest thread, which failed on 2 pictures of 5, or a full list of threads from the person, which
  `--keep-colour` given 6 times already is. Recommended: the tracer's.
- **A dropped colour in place of a merge.** Recommended: `--drop-colour`, since a merge of the nearest
  pair is one colour fewer.
- **The order of building.** Recommended: the list of shares first. It guesses nothing and serves every
  design. Then `--keep-colour` and `--drop-colour` together, since they read colours alike.
- **No tone correction of a cut-out's parts in this step.** Recommended: a step of its own, once there are
  dim pictures to measure.

### What isn't built

- A merge of 2 traced colours into one thread. Measured, a merge of the nearest pair is one thread fewer,
  which `--colours` gives, and `--drop-colour` names any other.
- A rule that keeps a colour without being asked. The stand-in's choice, the most visible small detail
  lost, helped 2 pictures of 5 and cost one of them details.
- A kept colour drawn in VectorCraft as a mark is. A pixel of the picture says the same.
- Tone correction, and a share of the threads, for each part of a cut-out.

## Outlines thread can't show

Roadmap step M13.51 measured the outlines of traced pictures and gives `stitch plan` an option,
`--fewer-points`, off by default, that asks Image Trace for fitting options of its own (`REQ-CLI-024`). Step M13.52 built the smoothing pass that this
section describes, as a setting off by default (`REQ-AUTO-131` to `REQ-AUTO-134`), and the notice
`SC-I0921`.

The owner, on 2026-11-19: "often time there are too many points and you need to simplify the number of
points in the shape". She simplifies traced shapes by hand in a drawing program before she sews them. The
trade treats it as a fault: clusters of tiny points sew dense spots and ragged edges. Wilcom's
[Smooth Curves](https://docs.wilcom.com/embroiderystudio/e4/en/MainHelp/Automatic/vectors/Smoothing_curves.htm)
and Bernina's Smooth curves each take one precision value. Bernina's help page on it, at
`softwarehelp.bernina.com`, answers 404 since 2026-11-30, and the Internet Archive has no copy of it. A higher value leaves fewer points, which follow the outline less closely.

### The points and wobble of traced outlines

Every traced picture of the repository was measured, with a traced lettered patch and 4 traced photos kept
outside it. The test sheets' traced halves are drawn exactly in code and have no wobble. A thread is
0.4 mm wide.

| Picture | Shapes | Anchors | Anchors per mm | Most on one subpath | Points needed within 0.1 mm | Jags per 10 mm | Teeth per 10 mm |
|---|---|---|---|---|---|---|---|
| The pear | 6 | 592 | 0.51 | 267 | 13 % | 0.57 | 2.28 |
| Dog on turf, 6 threads | 97 | 1,902 | 0.81 | 146 | 12 % | 0.75 | 1.74 |
| Dog on turf, 9 threads | 115 | 2,096 | 0.84 | 161 | 11 % | 0.67 | 1.82 |
| Dog running, 6 threads | 83 | 1,827 | 0.75 | 115 | 11 % | 0.46 | 1.45 |
| Dog running, 9 threads | 107 | 2,090 | 0.74 | 91 | 11 % | 0.45 | 1.46 |
| Lettered patch, traced | 37 | 3,230 | 0.75 | 176 | 7 % | 1.55 | 0.53 |
| Photo of a flower | 2,014 | 51,613 | 3.07 | 1,905 | 9 % | 8.08 | 2.81 |
| Photo of a leafy plant | 3,985 | 118,672 | 3.74 | 1,132 | 11 % | 14.84 | 3.07 |
| Photo of a bird | 1,813 | 68,099 | 3.49 | 3,629 | 10 % | 11.14 | 3.15 |
| Photo of a building | 1,444 | 63,361 | 4.14 | 3,932 | 12 % | 16.58 | 2.18 |

- **The shapes share their edges exactly.** Image Trace's Abutting method gives 2 neighbours the same
  anchors along the edge they share. Of the pear's 294 distinct anchors, 282 belong to 2 shapes and 8 to 3,
  where 3 colours meet. The edges coincide to less than a micrometre. 69 % of the pear's outline length
  and 89 to 99 % of the others' lies along another shape.
- **Few points draw what thread shows.** The column of points needed counts the points of a polyline
  that stays within 0.1 mm of the outline flattened ([Douglas and Peucker, 1973](https://doi.org/10.3138/FM57-6770-U75U-7727)),
  as a share of the flattened outline's points.
- **A jag** is a turn of 20° or more that turns back within 0.4 mm along the outline, measured on the
  outline resampled every 0.05 mm, the direction taken over 0.1 mm. Thread is wider than a jag.
  **A tooth** turns back within 0.4 to 1.6 mm, and thread shows it.
- **The pear's ragged colour edges are teeth.** Its photo's pixel is 0.28 mm. Where one band of colour
  meets the next in a gradient, the trace follows a staircase of 3 to 5 pixels, and its teeth stand 0.5 to
  1.5 mm tall.

**What the wobble costs.** The planner's rules read an outline's points. The traced dogs, given as the
same outlines flattened to polylines within 0.005 mm, sew 16 to 22 of their 69 to 92 shapes by another
rule, most of them `refused` for columns where the curves gave columns. Today the 4 dogs sew 12,659
stitches under 0.5 mm, 29 % of their stitches, and lay 12 stitches astray. A move of the whole picture by
0.05 mm in x and y, the shift test of M13.47, changes the rule of no shape on any of these pictures.

**Traced letters flip for another reason.** M13.47 found traced letters sewn as fills where the same
letters drawn exactly sew as columns. Its 558 letters, 3 typefaces at 6, 12 and 25 mm, each traced from a
render of 40 pixels per mm, were measured. 32 letters sew by another rule than their exact outlines. The
H of the sans-serif bold at 12 mm is refused for columns because its stems' inner edges lean 0.025 mm over
4.5 mm. That edge is a straight line, and smoothing leaves a straight line where it is. Smoothed at 0.1 and 0.2 mm, 55 and 46 traced letters
sew by another rule than their exact outlines smoothed the same way, and smoothing alone changes the rule
of about 50 exact letters. A block H, T and L drawn with one jog of 0.025, 0.05 or 0.1 mm at an inner
corner sew as columns, as they do without the jog. A leaning stem belongs to the columns' design, and
smoothing doesn't fix it.

### The tracer's options

`stitch plan picture.png` asks Image Trace for its mode, palette, colours and method, and leaves its
fitting options at their defaults, which are Paths 50, Corners 75 and Noise 25, with Snap Curves To Lines
off. The tracer fits an edge once for both shapes that share it. Its options smooth an edge without
opening a gap. The pear and the 4 dogs were traced again from their sources by VectorCraft 0.24.1's command line, once for each value,
and planned by `main` at `00b45915`. The counts are the 5 pictures' together:

| Options | Anchors | Jags per 10 mm | Teeth per 10 mm | Colour error | Stitches under 0.5 mm | Astray | Jump threads | Detail lost | Shapes |
|---|---|---|---|---|---|---|---|---|---|
| Defaults (50, 75, 25, off) | 8,507 | 0.58 | 1.75 | 30.1 | 13,430 | 12 | 237 | 9.9 % | 408 |
| Paths 0 | 7,070 | 0.58 | 1.76 | 30.1 | 13,106 | 17 | 221 | 9.9 % | 408 |
| Paths 25 | 7,505 | 0.58 | 1.75 | 29.9 | 13,380 | 17 | 222 | 9.9 % | 408 |
| Paths 100 | 16,469 | 1.08 | 1.70 | 29.5 | 13,825 | 2 | 233 | 10.4 % | 408 |
| Corners 0 | 8,037 | 0.39 | 1.41 | 30.2 | 13,594 | 11 | 215 | 10.0 % | 408 |
| Corners 25 | 8,011 | 0.38 | 1.43 | 30.2 | 13,319 | 7 | 217 | 10.1 % | 408 |
| Corners 100 | 9,678 | 1.09 | 2.06 | 29.9 | 13,722 | 7 | 237 | 9.6 % | 408 |
| Noise 10 | 10,832 | 0.74 | 1.88 | 28.5 | 14,002 | 44 | 285 | 12.6 % | 702 |
| Noise 50 | 7,166 | 0.52 | 1.68 | 31.4 | 12,817 | 11 | 196 | 2.2 % | 276 |
| Noise 200 | 4,841 | 0.40 | 1.50 | 36.7 | 10,081 | 2 | 73 | 0.0 % | 115 |
| Snap Curves To Lines | 8,466 | 0.58 | 1.72 | 30.2 | 13,188 | 10 | 232 | 9.9 % | 408 |
| Paths 25, Corners 25 | 6,307 | 0.29 | 1.24 | 30.0 | 13,112 | 8 | 220 | 10.2 % | 408 |
| Paths 0, Corners 0 | 5,336 | 0.23 | 1.06 | 30.2 | 13,190 | 13 | 218 | 9.8 % | 408 |

The colour error is the mean distance in RGB between the trace and its source picture, over the picture's
pixels. Detail lost is the likeness measure's, against the trace itself. A trace that drops shapes
doesn't lose detail by that measure, and its colour error shows the loss.

- **Paths** sets how closely a curve follows the pixels: within 0.08 pixels at 100, 0.33 at 50 and 0.78
  at 0. At 0 it saves 17 % of the anchors and changes nothing else.
- **Corners** sets the turn that makes a corner: 90° at 0, 49° at 75 and 35° at 100. Each step of a
  staircase turns about 90°. The default keeps a staircase as corners. At 0 or 25 the jags fall by a
  third.
- **Noise** is the size in pixels below which an area is dropped. Raised, it drops the dogs' small shapes and
  their detail with them: the colour error rises by 1.4 at 50 and 6.6 at 200. Lowered to 10, it adds 294
  shapes and 32 stitches astray.
- **Snap Curves To Lines** moves each measure by less than 2 neighbouring values of Paths or Corners do.

**Built (M13.51).** `stitch plan --fewer-points` sends Paths 0 and Corners 0 for a picture it traces, in
every style. Noise stays 25. Without the option, the default, `stitch plan` doesn't send a fitting option,
as before M13.51. Corners 0 rounds each turn under 90° of a drawn logo, such as an octagon's, so a person
leaves the option out for a logo.

Each picture was traced from its source by VectorCraft 0.24.1's command line with the defaults and with
the 2 options, and planned by this step's code. The pictures are the pear, the 4 dogs, the badge of the
compatibility gate drawn flat and a stitched preview of the lettered patch, traced as a photo of it.
Each cell gives the trace with the defaults, then with the options. Area at 3 fills is the area under 3
fills of thread or more:

| Measure | Pear | Dog on turf, 6 | Dog on turf, 9 | Dog running, 6 | Dog running, 9 | Badge | Lettered patch |
|---|---|---|---|---|---|---|---|
| shapes traced | 6 to 6 | 97 to 97 | 115 to 115 | 83 to 83 | 107 to 107 | 12 to 12 | 749 to 749 |
| anchors | 592 to 346 | 1902 to 1195 | 2096 to 1361 | 1827 to 1126 | 2090 to 1308 | 754 to 326 | 13642 to 9800 |
| jags/10mm | 0.57 to 0.13 | 0.75 to 0.24 | 0.67 to 0.35 | 0.46 to 0.2 | 0.45 to 0.22 | 0.21 to 0.1 | 0.4 to 0.19 |
| teeth/10mm | 2.28 to 1.66 | 1.74 to 1.04 | 1.82 to 1.11 | 1.45 to 0.72 | 1.46 to 0.75 | 0.52 to 0.07 | 0.43 to 0.36 |
| colour error | 23.5 to 23.6 | 29.9 to 30.5 | 29.1 to 29.4 | 36.0 to 35.5 | 31.8 to 31.9 | 13.7 to 14.1 | 74.1 to 74.6 |
| stitches | 4628 to 4551 | 9530 to 9459 | 10100 to 9859 | 10630 to 10240 | 11779 to 11849 | 3144 to 3726 | 16683 to 16964 |
| Stitches under 0.5 mm | 757 to 735 | 2582 to 2609 | 2797 to 2727 | 2969 to 2828 | 3263 to 3357 | 355 to 568 | 2196 to 2203 |
| jump threads | 2 to 2 | 60 to 53 | 62 to 60 | 49 to 48 | 64 to 55 | 11 to 8 | 354 to 321 |
| thread changes | 2 to 2 | 8 to 7 | 12 to 11 | 8 to 8 | 11 to 11 | 2 to 3 | 8 to 8 |
| thickest fills | 3.99 to 3.81 | 3.87 to 4.0 | 3.97 to 3.96 | 3.92 to 4.04 | 3.98 to 3.99 | 4.0 to 3.98 | 3.92 to 4.0 |
| Area at 3 fills (mm²) | 10.5 to 9.0 | 54.2 to 74.5 | 63.8 to 80.5 | 53.5 to 70.5 | 94.0 to 114.2 | 32.8 to 21.8 | 31.8 to 101.2 |
| bare % | 0.0 to 0.0 | 0.04 to 0.02 | 0.04 to 0.01 | 0.01 to 0.0 | 0.02 to 0.01 | 1.06 to 0.29 | 1.23 to 1.96 |
| astray | 0 to 0 | 4 to 5 | 3 to 3 | 1 to 3 | 4 to 2 | 13 to 21 | 90 to 118 |
| detail lost % | 0.0 to 0.0 | 14.4 to 13.9 | 17.1 to 16.1 | 10.2 to 10.8 | 7.9 to 8.0 | 25.0 to 6.2 | 16.3 to 16.3 |
| Parts sewn | 9 to 10 | 156 to 148 | 174 to 177 | 149 to 138 | 191 to 178 | 22 to 22 | 428 to 472 |
| Time to plan (s) | 0.5 to 0.5 | 4.2 to 2.6 | 5.7 to 4.7 | 5.4 to 4.2 | 6.0 to 6.5 | 0.3 to 0.3 | 14.0 to 11.7 |
| shapes whose rule changes | 0 of 5 | 40 of 78 | 50 of 90 | 29 of 69 | 35 of 92 | 5 of 9 | 69 of 550 |

- **Better.** The anchors fall by 28 to 57 %, the jags by 48 to 77 % and the teeth by 16 to 87 %. The dogs
  sew 1.5 % fewer stitches and leave 8 % fewer jump threads, and the colour error and the detail lost
  stay within 1 of what they were. Every picture traces into the same shapes, so no shape is lost. The
  badge's ring keeps more of its likeness, since it is traced as a ring of even width.
- **Worse.** The dogs have 28 % more area at 3 fills, 340 mm² where they had 266, and one of them sews
  4.04 fills at its thickest spot, past the 4 fills where the warning starts. The lettered patch has 3
  times the area at 3 fills, and 118 stitches astray where it had 90. The badge, flat art traced without
  the `logo` style, sews 18 % more stitches and 60 % more short ones.
- **Rules.** 29 to 50 of each dog's 69 to 92 shapes sew by another rule, as the shapes' outlines change.
  The pear's shapes sew as they did.

**Off by default.** The previews of the dogs with and without the options look alike to the eye, with
other jumps, and the options change how a
traced picture sews far more than its outlines change. A shape's stitch rule reacts to how its outline
is drawn, so a third to a half of each dog's shapes sew by another rule, more of the design sews thick,
and one dog passes the warning's limit. That rule reacts to how an outline is drawn, and the fewer
points change it. The option stays off. M13.53 looked for a rule that doesn't
react, and the owner stopped it on 2026-11-20 with main's rule kept. A rule that keeps the drawing out of
the choice without raising the area at 3 fills would open the question again.

The committed traces of the pear and the dogs are not traced again: they are the inputs of their own
cases, and this step changes only what `stitch plan` asks the tracer.

### Smoothing in StitchCraft

The tracer's options reach only pictures `stitch plan` traces itself. A document traced in VectorCraft by
hand, or by another tracer, reaches StitchCraft as it is. The pass below smooths an automatic area's
outline at a tolerance, before anything is digitized. M13.52 built it. The numbers below are a prototype's,
measured in M13.51 on traces made with the tracer's defaults.

**The rule.** The setting `auto_smooth_mm` is how far a point of an outline may move. 0 turns the pass off.

1. **Edges.** The outlines of the automatic areas whose setting is on are cut into edges at their
   junctions: a point where 3 or more edges meet. A segment is the same in 2 outlines when its ends and
   control points are, either way round, so an edge 2 areas share is one edge. An edge shared with an
   area whose setting is 0, or with a shape with settings, stays as drawn. An edge 2 areas share is
   smoothed at the smaller of their settings.
2. **Corners.** Its corners cut an edge again. A corner is a point where the outline's direction
   over 4 times the tolerance before it and after it differs by 60° or more, the sharpest point of each
   run of such points. Junctions and corners stay where they are. A staircase of pixels smaller than the
   tolerance turns both ways within that span, and so has no corner.
3. **Smoothing.** Each piece between fixed points is resampled every fifth of the tolerance and smoothed
   by a Gaussian whose deviation is the tolerance, measured along the piece. The piece is reflected through
   each fixed end, so that the ends stay. The smoothed piece may lie no farther than the tolerance from the
   piece as drawn, nor the piece as drawn from it (their Hausdorff distance). Where it would, or where a
   ring would gain or lose more than 10 % of its area, the deviation shrinks by 0.7, up to 8 times, and
   then the piece stays as drawn.
4. **Crossings.** An edge whose smoothed line would cross another line is smoothed again with half the
   deviation. That repeats until the line crosses none, and at last the edge stays as drawn.
5. **Fewer points.** The smoothed edge is drawn with the fewest of its points that stay within 0.02 mm
   of it, and every area along it takes that line.

Every area that shares an edge has the same line along it, so no gap or overlap opens between them. The
pass charges the element's budget for each point it resamples and each pair of segments it tests for a
crossing. An area whose pass needs more keeps its outline, and `SC-I0921` names it.

**The literature.** Douglas and Peucker keep the points that lie farthest from a chord, so they keep the
tips of jags, and cut points without smoothing. Visvalingam and Whyatt
([1993](https://eprints.lancs.ac.uk/id/eprint/135032)) remove the point whose triangle with its
neighbours has the least area, one point after another, and leave outlines less jagged. Saalfeld
([1999](https://www.bohrium.com/paper-details/topologically-consistent-line-simplification-with-the-douglas-peucker-algorithm/811959494144688129-144))
showed that removing points can make a line cross another, and gave tests that keep it from doing so.
PostGIS's [ST_CoverageSimplify](https://postgis.net/docs/ST_CoverageSimplify.html) simplifies the edges a
set of polygons shares, each once, with a variant of Visvalingam and Whyatt, so that the polygons still
cover their area without gaps: the shared edges of the rule are the same idea. A Gaussian along a curve
is the smoothing of curvature scale space
([Mokhtarian and Mackworth, 1992](https://www.cs.ubc.ca/~mack/Publications/b2hd-IEEE-PAMI92.html)). It
pulls a convex curve inward by about the deviation squared over twice its radius, under 0.01 mm for a
radius of 2 mm at 0.2 mm. The rule uses the Gaussian because it averages a jag away, where a method that
keeps points keeps its tip.

**VectorCraft's Simplify.** `object.path.simplify` refits each path, or each run of selected segments
between anchors that stay
([its MCP guide](https://github.com/storytold/vectorcraft/blob/main/docs/mcp.md#simplify)). It refits a
path on its own, and its guide doesn't say that a run refits the same way in both directions, so the 2
shapes of a shared edge can take 2 different lines. `stitch plan doc.vectorcraft` also runs without
VectorCraft. The pass is StitchCraft's. A Simplify that refits the edges a selection's shapes share once
is a candidate for the plug-in features RFC.

### The prototype's numbers

The prototype is a script of the step's notes, written from the rule above without the 10 % area bound.
It smoothed each picture at 4 tolerances, and `main` at `00b45915` planned the results. Points are those
needed within 0.02 mm, each shared edge counted once. Short stitches and stitches are the change from the
pictures as traced. Recoloured is the share of the picture's area whose colour the smoothing changed,
drawn at 10 pixels per mm.

| Tolerance | Points, 4 dogs | Points, 4 photos | Jags, dogs | Jags, photos | Teeth, dogs | Short stitches, dogs | Stitches, dogs | Short stitches, pear | Short stitches, patch | Recoloured, dogs | Recoloured, photos | Dogs' shapes whose area moved over 10 % | Photos' shapes lost |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0.1 mm | 11,481 to 11,647 | 224,528 to 177,423 | 0.58 to 0.71 | 12.7 to 8.0 | 1.62 to 1.70 | -1 % | -0.3 % | +3 % | -13 % | 1.5 to 1.8 % | 2.8 to 6.0 % | 0 | 0 |
| 0.2 mm | 11,481 to 11,727 | 224,528 to 144,448 | 0.58 to 0.58 | 12.7 to 4.1 | 1.62 to 1.37 | -3 % | -1.7 % | -6 % | -12 % | 1.8 to 2.2 % | 4.0 to 8.7 % | 0 | 0 |
| 0.4 mm | 11,481 to 10,659 | 224,528 to 113,794 | 0.58 to 0.23 | 12.7 to 1.8 | 1.62 to 0.69 | -6 % | -2.9 % | -15 % | -13 % | 3.0 to 3.9 % | 5.9 to 12.7 % | 14 | 41 |
| 0.8 mm | 11,481 to 8,838 | 224,528 to 85,922 | 0.58 to 0.06 | 12.7 to 1.0 | 1.62 to 0.24 | -16 % | -8.7 % | -21 % | -15 % | 6.1 to 7.6 % | 8.3 to 17.8 % | 136 | 1287 |

- **At 0.1 and 0.2 mm** nothing moves farther than half a thread. The photos, traced at 3 to 4 anchors per
  mm, need 21 % fewer points at 0.1 mm and 36 % fewer at 0.2 mm, and at 0.2 mm their jags fall from 12.7 to 4.1 in every 10 mm.
  Planned at 0.2 mm, the 4 photos sew 7 % fewer stitches and 18 to 24 % fewer stitches under 0.5 mm, with as many jumps, and plan in 18 to 59 % less time. Their fabric measures, stitches astray and likeness, were not run: each takes hours on the shared machine. The dogs and the pear, already fitted as curves at under 1 anchor per mm, need as many
  points as before, and sew 3 and 6 % fewer short stitches at 0.2 mm. The traced lettered patch sews 12 % fewer and 4
  more of its parts as satin columns.
- **At 0.4 mm** the jags and teeth of the dogs halve, and the outlines move as far as a thread is wide.
- **At 0.8 mm** the pear's teeth are gone in the step's pictures, but 7 % of the dogs' area
  changes colour and 136 of their shapes grow or shrink by more than 10 %. The photos lose 1,287 small
  shapes, which the area bound keeps.
- **Rules.** The dogs sew 17 to 29 of their shapes by another rule at 0.1 and 0.2 mm, about as many as the
  same outlines flattened, with more columns (48 to 59 at 0.2 mm) and as many refused. The shift test
  doesn't change a rule at 0.2 mm either. At 0.4 mm 104 parts are refused where 85 are today. Not every changed rule is better: on the flower photo at 0.2 mm, a petal's part that was filled sews
  as a column whose stitches fan along an edge still ragged at a thread's scale.
- **Points on the dogs.** The tracer has already fitted their outlines as curves. The pass draws a smoothed
  curve with straight lines within 0.02 mm, which takes as many points. The tracer's Paths 0 and Corners 0
  are what cuts their points.

### The setting and the notice

- **`auto_smooth_mm`**, a length from 0 to 1 mm among the Advanced settings, labelled "Smooth
  outlines". The Auto effect's dialog holds 12 rows, so it has none. 0 is off and the default, for a document and for a picture `stitch plan` traces alike. A
  person sets it with `--set auto_smooth_mm=0.2`. 0.2 mm is half a thread: on every picture of the set it
  cut short stitches, with nothing moved that thread shows.
- **`SC-I0921`**, info, once for the design: "The outlines of 107 automatic areas were smoothed within
  0.2 mm: they are drawn with 3126 points, where 3067 drew them within 0.02 mm." It names the areas
  whose pass needed more than the budget, which keep their outlines.
- **Shapes a person drew.** VectorCraft's Expand leaves plain paths, so a document doesn't say which of
  its shapes were traced. StitchCraft never smooths a document's shapes unless the setting asks, and never a shape with
  settings. An edge such a shape shares stays as drawn on both sides.

### The owner's decisions

On 2026-11-20 the owner decided:

1. **The tracer's options.** Paths 0 and Corners 0 as an option of `stitch plan`, off by default, as for
   the smoothing pass. M13.51 built it.
2. **The smoothing pass.** Off by default everywhere, pictures `stitch plan` traces included, and built all
   the same as a setting (M13.52).
3. **The pear's teeth.** Thread shows them, so no default removes them. A person who wants a clean edge
   between 2 bands of colour sets `auto_smooth_mm` to 0.8 mm.
4. **Traced letters that flip.** Not these steps': a later step looks at the columns' rule for a stem that
   leans by a pixel.

### What M13.52 built

The pass is the engine's `auto::smooth` module, run on the automatic areas after their clips and before the
background and the layers. Its cases are in `crates/stitchcraft-engine/tests/suite/auto_smooth.rs` and in the
module's own tests. 2 things differ from the rule above:

- **Corners next to each other.** The 4 corners of a rectangle are 4 points next to each other in its outline.
  A run of turning points goes on only while its points lie within 4 times the setting of each other along
  the line: then a rectangle keeps its 4 corners, and a thin strip's end is one turn.
- **An edge that keeps its line.** An edge whose smoothed line has the same points as drawn, a straight side
  for one, keeps the segments it was drawn with.

### The build's numbers

The step's probe planned every picture of the set off, at 0.2 mm and at 0.4 mm, with the branch at
`076162e9` built at opt-level 2. The fabric measures of the 4 local photos were not run, since each takes
hours. Points are those of `SC-I0921`, which counts an edge 2 areas share once for each area. The other
columns are the change from the setting off.

| Pictures | Points at 0.2 mm | Short stitches at 0.2 mm | Short stitches at 0.4 mm | Stitches at 0.2 mm | Planning time at 0.2 mm | Rules changed at 0.2 mm |
|---|---|---|---|---|---|---|
| 4 traced dogs | 19047 to 18271 | -3.0 % (-0.2 to -6.8 %) | -4.7 % | -0.9 % | -9 % | 21 to 27 of 69 to 92 shapes |
| The pear | 1295 to 1408 | -5.9 % | -12.8 % | -0.7 % | as before | none |
| The lettered patch | 17972 to 19959 | -12.8 % | -10.8 % | -3.3 % | -32 % | 156 of 550 |
| The flat badge | 1503 to 1426 | -15.2 % | -12.7 % | -8.1 % | -50 % | none |
| 4 traced photos | 387799 to 244567 | -21.3 % (-19.2 to -22.9 %) | -25.7 % | -7.1 % | -45 % | 72 to 277 shapes each |

What gets worse at 0.2 mm:

- **Stitches astray** rise on every dog, from 1 to 4 to between 4 and 9. At 0.4 mm they reach 10 to
  25. A shape whose part changes rule sews its stitches a little off the drawn outline.
- **The area at 3 fills or more** grows on 3 of the 4 dogs, by 6 to 33 %, and the thickest spot by up to
  0.15 fills, still under the cap's warning.
- **The lettered patch** loses 133 of its thin traced lines. Each was a sliver just over 1 mm², and smoothed
  within a tenth of its area it falls under the speck bound, 0.96 to 1.0 mm², and merges into its neighbour. So the patch
  sews 260 shapes where it sewed 389, with 73 fewer jump threads, but its bare fabric grows from 1.2 to
  1.9 % and its stitches astray from 90 to 128.
- **More columns on the photos.** The flower photo sews 27 parts as satin columns where it sewed 13, and
  their stitches fan along edges that are still ragged at a thread's scale.

The likeness of the dogs moves by less than 0.01 either way, and the pear and the badge sew as before but
for shorter stitches. The area bound keeps every ring within a tenth of its area, and every ring stays. The
probe's pictures, off, at 0.2 mm and at 0.4 mm, are in the step's notes.

Against the prototype, the build cuts short stitches as much. The dogs sew 3 % fewer and the pear 6 %, as
the prototype's did, the patch 13 % where it cut 12 %, and the photos 19 to 23 % where it cut 18 to 24 %. Its points
differ for 2 reasons. The notice counts a shared edge for each of its areas, where the prototype counted
it once. A straight side is drawn with the segments it had, where the prototype drew every edge anew. So the dogs need
4 % fewer points at 0.2 mm, where the prototype's needed 2 % more. The pear and the patch need 9 and 11 %
more, since a smoothed curve takes more points within 0.02 mm than the curves the tracer fitted.

## Subject cut-out

A photo's background traces into shapes of its own, such as turf, a fence or tyres behind a dog. The
background rule leaves out one shape, the lowest, when it lies behind everything ([Neighbours](#neighbours)).
So `--subject` cuts a picture's subject out before VectorCraft traces it, as spike M13.13 decided
([ADR-0019](adr/0019-subject-cut-out-before-tracing.md)) and M13.14 built (`REQ-CLI-014` to `REQ-CLI-019`).
It is off by default, and a picture given without it is traced as [above](#pictures-from-the-command-line). Its models also
tell the photo style where the subject is, which then sews with its background ([a photo in its own
colours](#a-photo-in-its-own-colours)).

**The steps.** With `--subject`, `stitch` changes the picture before the 4 steps VectorCraft takes, in
`stitchcraft-cutout`:

1. It decodes the picture with the `image` crate, as VectorCraft decodes it:
   a PNG or JPEG file by what its bytes say, at most 16,384 px on a side and 50 megapixels in all. A photo that a phone stored on its side is turned upright, as its metadata says (`REQ-CLI-077`).
2. It finds the subject's box. `--subject-box X0,Y0,X1,Y1` gives it in the picture's pixels. Otherwise
   U²-Net-p maps how likely each pixel is to belong to the main subject, at 320 × 320 px, the picture
   squeezed to that square by Lanczos's filter and normalized as rembg normalizes it. The map is stretched
   to run from 0 to 1, and its values of a half or more fall into pieces of pixels that touch, corners
   included. The box is the one round the piece with the most of the map in it, scaled back to the picture.
3. MobileSAM cuts the subject out of the box, with input and output prepared as SAM's own code prepares
   them. The encoder takes the picture once, the longer side scaled to 1,024 px, each side rounded to a whole
   pixel, normalized and padded with zeros to a square. Its decoder takes the points of `--subject-point`,
   labelled 1, and of `--not-subject`, labelled 0, then the box's 2 corners, labelled 2 and 3, each scaled
   as the picture's side along it is. It gives a map of 256 × 256 logits across the square, which is scaled
   to the square, cut to the picture's part of it and scaled to the picture, each time bilinearly between
   the pixels' middles. The logistic function of each value, times 255, is the pixel's alpha, or the
   picture's own where that is lower.
4. The picture with that alpha, cropped to the box round the pixels of an alpha of 128 or more, is made
   a PNG file. It is laid flat in [colours of its own](#a-photo-in-its-own-colours), as any photo is, and
   `file.place` places it where it would place the picture, so `--size` and the hoop fit the subject.

Image Trace leaves out the pixels whose alpha is under 128, and gives a pixel on the cut edge the colour
beside it (VectorCraft's `crates/trace` at `3f8d7a0`). The trace then contains the subject alone, with no
background for the background rule to find. If MobileSAM keeps none of the pixels, or if U²-Net-p's map has
no piece above a half and no box is given, `SC-E1202` says so and suggests `--subject-box`. A picture the
cut-out can't read is `SC-E1203`. `stitch` then writes the report alone, as when VectorCraft can't trace.
Every loop over the picture charges the budget, which runs out with `SC-E0004`. A cut-out made says the box
it came from, how much of the picture it kept and its size (`SC-I1206`), and the report keeps it all.

**Correcting a cut-out.** A cut-out is wrong when the box contains more than the subject and MobileSAM keeps
it, or when MobileSAM keeps less than the subject. `--not-subject X,Y` marks a point of what isn't the
subject, and `--subject-point X,Y` a point of what is, each as often as needed and in the picture's pixels.
The decoder takes the points with the box, U²-Net-p's when the user gives none, since a point without a box
can lose much of the subject. A box without area or one that extends past the picture, a point outside it, and any
of these options or `--cutout` without `--subject` are usage errors, and so is `--subject` for a design that
isn't a picture. `--cutout FILE` writes the cut-out beside the machine file, with the other files asked for,
all or none, so that the user can see what was kept.

**In VectorCraft.** A filter can't read or replace a placed image, and a plug-in couldn't run the models
within its budget (ADR-0019, decision 2). `stitch cutout PICTURE -o FILE` writes the cut-out alone, with
the same marks, and says what it kept as `stitch plan` does. The user places it where they would place the
photo, and traces it with Image Trace as the tutorial does. A picture whose background another program made
transparent traces as its subject too, without `--subject`. The owner's traced dogs were made so (M13.15,
`docs/fixtures/README.md` › The traced dogs).

**The models** are 3 ONNX files, 49.0 MB together, which tract 0.23.10 runs in `stitchcraft-cutout`, a library
of the apps' layer that only `stitch` depends on:

| File | Model | Its weights' licence | Size | Made |
|---|---|---|---:|---|
| `u2netp.onnx` | [U²-Net-p](https://github.com/xuebinqin/U-2-Net), 1.1 million parameters | Apache-2.0 | 4.6 MB | rembg's ONNX conversion of its author's checkpoint |
| `mobilesam-encoder.onnx` | [MobileSAM](https://github.com/ChaoningZhang/MobileSAM)'s encoder, 5.7 million parameters | Apache-2.0 | 28.0 MB | exported from its authors' checkpoint |
| `mobilesam-decoder.onnx` | MobileSAM's decoder, 4.1 million parameters | Apache-2.0 | 16.5 MB | exported from its authors' checkpoint |

The files are committed, in a package of their own, `stitchcraft-cutout-models`, and built into the program, so
nobody has to download one (M13.119, [ADR-0019](adr/0019-subject-cut-out-before-tracing.md)'s decision 5).
`models/models.toml` there pins each file's size and SHA-256, and a test compares them. The authors' licences, a
notice and the record of how the files were made are beside them. `export.py` made MobileSAM's 2 files from the
checkpoint in MobileSAM's repository at a pinned commit, with MobileSAM's own code and PyTorch's exporter, in the
packages `requirements.txt` pins by hash. U²-Net-p's author publishes its checkpoint on Google Drive and Baidu
alone, so its file is rembg's conversion of it, as rembg's own release publishes it, the file M13.13 measured:
rembg is under the MIT licence, and the weights under the Apache-2.0 licence, as the author wrote in issue 208.

The `rebuild` job of the workflow `models.yml` checks where the committed files come from. It exports MobileSAM's
2 files again, and stops unless the committed files give what PyTorch gives from the authors' checkpoint, within
0.0001 for the encoder's embedding and 0.001 for the decoder's outputs. The decoder's export must have the committed
file's bytes. The encoder's has one of 2 sums by the machine, so its bytes may differ. U²-Net-p's file must be the one rembg
publishes.

tract would seed a random operator from the computer's own randomness, so a model that has one is refused before
it runs (`SC-E1205`). A model tract can't run is `SC-E1204`. NOTICE names the models and their licences.

**Built in, or left out.** The cut-out is `stitch`'s `cutout` feature, on by default, which brings tract and
the `image` crate in. A build without it has the same options, and `--subject` and `stitch cutout` stop there
with `SC-E1207`, which says the build leaves the cut-out out. That build doesn't have a byte of the
models. The WASI build that makes the golden files
(`cargo xtask wasm --goldens`) is one. tract's own CI only checks that tract-onnx builds for `wasm32-wasip1`,
and with `getrandom`'s JavaScript backend chosen (`ci/cross.sh`). It runs tract-core's and tract-linalg's
tests there, and no model. The golden files never cut a subject out, and without the feature that build
doesn't depend on tract building for WASI or on `getrandom` there. In the release build for Linux x86_64, `stitch` is
90.6 MB with the cut-out, or 84.8 MB once stripped (2026-12-25). 49 MB of it are the models, whose pages are read
only when a subject is cut out. The owner accepted the larger program.

**Replays.** The models run in `stitch` alone, and their results may differ in their last bits from one
processor to another. A bug-report bundle of a picture already contains the document VectorCraft traced.
With `--subject` it also records the models' SHA-256 sums, the box, where it came from, the points and the
crop, and leaves the picture out. Its replay says the picture was cut out and runs without the models and
without VectorCraft.

**Measured.** The cut-out was measured on the owner's 2 photos of her dog, against masks checked by eye
([ADR-0019](adr/0019-subject-cut-out-before-tracing.md)). With tract in `stitchcraft-cutout`, the cut-out
from U²-Net-p's box kept the dog at an intersection over union (IoU) of 0.985 on turf and 0.987 running. It
kept 0.5 % and 0.4 % of the dog's area wrongly and lost 1.0 % and 0.8 % of it. A point on the tyre behind the
running dog that isn't the subject gave 0.988. U²-Net-p alone kept that tyre, 19.8 % of the dog's area. M13.13
measured 0.985 and 0.988 with a third-party export of MobileSAM, whose encoder holds other weights than its
authors' checkpoint. On the 2.1 GHz Xeon of the [technical design](tdd.md), with one thread, onnxruntime
took 0.5 s for U²-Net-p, 1.6 s for MobileSAM's encoder and 0.1 s for its decoder. tract took 1.0 to 1.2 s,
2.5 to 2.9 s and 0.15 to 0.23 s. In Rust, with tract, the whole cut-out of a photo took 5.1 to 5.4 s and
343 MB at most.

**Cases** (M13.14). The 2 photos are committed as prepared, 1,200 px wide, with a mask of each checked by
hand, and recorded in `conformance/fixtures/README.md`. The owner took them of her own dog and gave them
under the MIT licence. The models' outputs for them are fixtures too, U²-Net-p's map and MobileSAM's map of
each prompt, saved from what tract gave. The cases of the box, the marks, the alpha, the crop and the file
run on those fixtures without the models, and so does `REQ-CLI-019`'s case of the bounds. Stand-ins for the
models, tiny ONNX files with their inputs and outputs, run through the same tract runner in the cases of
`stitch plan --subject` and `stitch cutout`. One picture drawn in code, a red disc
on grey stripes that touches a blue square, has exact masks. With the models, 2 points on the disc must keep
the disc alone, and a box round the square the square alone (`REQ-CLI-015`). `REQ-CLI-016`'s cases
compare the committed files with their pins, look for them in the built `stitch`, and have tract load them.
A job of its own, `models`, runs the cases that need the models, which every other job leaves out, and
[conformance](conformance.md#cases-with-the-models) says why. It compares tract's maps with the fixtures, and
each cut-out with its mask, which it must match at an IoU of 0.97 or more, with at most 2 % of the subject's
area kept wrongly and 3 % lost.

## Testing

- Each rule gets its requirements and failing cases before its code ([ADR-0008](adr/0008-conformance-first.md)).
- The test pictures are drawn in code, as the test sheets are (`stitchcraft_engine::testsheets::pictures`),
  and no logo or picture of anyone else's is used. From M13.15 the owner's dog, cut out of her 2 photos
  and traced, is a test picture too ([sewing order](#sewing-order)), and from M13.14 the subject cut-out's
  cases use the photos ([above](#subject-cut-out)).
- Each test picture's automatic plan is compared with its plan in paint order: colour changes, jumps,
  trims, stitches, and how much of each shape and of each shared edge the stitches cover
  (`stitchcraft_testkit::metrics`). The cases measure the pictures where `stitchcraft_testkit::pictures`
  places them.
- Level B of the [compatibility gate](compatibility-gate.md) has a case, `trace`, in which VectorCraft's
  command line traces a picture drawn in the threads `stitch palette` writes, and StitchCraft sews the
  document it saved, on every track. In its case `picture`, `stitch plan` traces the picture itself.
- `stitch plan`'s own tests run it with a stand-in for VectorCraft's command line, the test program itself,
  which saves a document VectorCraft 0.18.0 traced (`apps/stitchcraft-cli/tests/picture.rs`).
- TS-13 sews the test pictures at MC-8 ([machine testing](../plan/machine-testing.md)), each twice. A
  sheet's top half is digitized automatically, and its bottom half is sewn as drawn, in paint order. The
  bottom half sews first and stops, so that nothing digitized moves into it, and each half's thread
  changes, jumps and time can be read. TS-13A sews the pictures of neighbours and sewing order, TS-13B
  block letters and lines traced as areas, TS-13C a face drawn with lines and shapes in parts, TS-13D
  the emblem and TS-13E the button, each traced abutting and stacked
  ([test sheets](../user/reference/test-sheets.md)). TS-13D sews the emblem 42 mm wide, at 0.7 times its
  size. There the white round each star is narrower than a satin column, and sews as a column round the
  star, while the navy is one fill under the disc and the bars. The PE800 cuts no jump, and the sew-out
  reports where a shape sews down the thread of a jump before it.
- `tests/auto_fabric.rs` measures what each test picture and the traced pear of the user pages leave bare
  and lay astray, digitized ([Sewing order](#sewing-order)). The pear is read from
  `docs/fixtures/traced-pear.vectorcraft`, a photo that VectorCraft traced, with the ragged edges a trace
  has.
- `tests/auto_sheets.rs` answers the TS-13 checks that the sheets' own stitches can, moved to where each sheet
  draws its shapes (`stitchcraft_testkit::pictures::sheet`). Where the bar runs on beside the square, each
  ends its rows at its own edge. The specks sew as the disc, and no shape sews over one drawn over it. A line
  traced as an area runs to within its width of its ends, and its branch from the line it meets. The smile's
  column ends where its round caps end, the columns' rungs lie within 10° of square to their strokes, and the
  face's columns cover the edges of the areas under them. The sew-out shows what only the machine can: whether
  fabric or a ridge shows once the thread pulls in, and how small a word still reads.
- The same cases count the jump threads each half leaves on the PE800, snipped at each thread change and
  stop, and how many a later stitch of their colour sews down (`stitchcraft_testkit::stitches`). Digitized,
  the letters sew as columns with a jump between each 2. A thread that sews once jumps between its shapes
  where it changed before M13.22, and the PE800 cuts at a thread change and not at a jump, so the digitized
  halves of TS-13A, TS-13C and TS-13D leave 3, 1 and 2 jump threads more. With an outline after each fill
  (M13.28) TS-13D's half left 2 more again, while it held the buttons that TS-13E has now (M13.31):

  | Sheet | As drawn: jump threads | sewn down | Digitized: jump threads | sewn down |
  |---|---:|---:|---:|---:|
  | TS-13A | 8 | 0 | 18 | 9 |
  | TS-13B | 6 | 0 | 43 | 19 |
  | TS-13C | 9 | 4 | 13 | 5 |
  | TS-13D | 1 | 0 | 11 | 3 |
  | TS-13E | 0 | 0 | 4 | 1 |

- Ink/Stitch sews the TS-13 sheets too, every night ([conformance](conformance.md#l3--inkstitch-differential-nightly),
  `REQ-AUTO-021`). Ink/Stitch can't choose a picture's stitches, but it can sew what StitchCraft chose:
  the elements StitchCraft sews a sheet with, written as an SVG file with their parameters. Its machine
  files then agree with StitchCraft's by every measure of the differential. Their thread footprints overlap
  StitchCraft's by 0.97 or more. StitchCraft sews 6 to 10 % fewer stitches, as it leaves out stitches
  shorter than the machine's shortest (`DEV-FIN-001`): fitted to the machine as StitchCraft fits its own
  plans, Ink/Stitch's files come within about 1 % of StitchCraft's stitches. Ink/Stitch's extra trims and
  jumps are jumps that go nowhere at thread changes, which a StitchCraft PES file has no record of
  (`DEV-FMT-001`), and without them the trims and jumps agree within 1.
- A wrong choice sews alike in both programs. So, every night too, the lines of each shape sewn wholly as
  running stitches are compared with the lines Ink/Stitch's Fill to Stroke draws for it (`REQ-AUTO-022`).
  The shapes are TS-13B's word 4 mm tall and its windows' lines, and the letters T, H and E from 3 to 10 mm
  tall in lines from 0.3 to 0.9 mm wide. Each branch Ink/Stitch finds has one of StitchCraft's, and away
  from their ends the lines lie within 0.15 of a width of each other.

Codes 0900 to 0999 are automatic digitizing's, and 1200 to 1299 the subject cut-out's
([diagnostics](diagnostics.md)). Text in pictures uses lettering's codes, of 1100 to 1199, and the cap's
`SC-I1119` is among them too.
