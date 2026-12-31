# SVG input

<!-- implements: crates/stitchcraft-svg/src/** -->

The SVG adapter, `stitchcraft-svg`, turns an SVG file into a [`Design`](data-model.md#engine-input-design-stitchcraft-engine)
and a list of warnings. It reads what an SVG viewer draws, in millimetres, and reports what it leaves
out. The engine never sees SVG ([architecture](architecture.md#hosts-ports-and-adapters)).

<!-- shot: testsheet-ts-16 -->
![TS-16 as it will sew, turned right. A black zigzag in 2 pieces is on the left, with a green quarter of a disc beside it. Next is a blue satin column 40 mm long. The red tatami rectangle right of it is 30 mm wide and 40 mm tall, and its rows run down. Below the red rectangle, its red clone, turned 45° from it, its rows along its long sides. Above them, 2 black lines 40 mm long with small locks drawn as paths at their ends.](../images/generated/testsheet-ts-16.png)
<!-- /shot -->

*TS-16, an Ink/Stitch file, as StitchCraft reads and sews it.*

## What becomes an element

- **Shapes.** Each `<path>`, `<rect>`, `<circle>`, `<ellipse>`, `<line>`, `<polyline>` and `<polygon>`
  that paints becomes one element per paint. A fill becomes an area and a stroke becomes an outline.
  A `<line>` has no fill.
- **Where a shape starts.** A running stitch starts where its path starts and runs the way it runs, and
  each basic shape starts and runs as Ink/Stitch reads it. A circle or an ellipse starts at its top and
  turns left on screen. SVG 2 starts it at its right and turns the other way, which only dashes show, so
  an automatic element's dashes are cut from the ellipse SVG 2 draws.
- **Order.** Elements follow document order, which is SVG's paint order and the sewing order. A
  shape's fill is sewn before its stroke, as Ink/Stitch sews them, and the outline covers the fill's edge.
  When `paint-order` paints the stroke first, `SC-W0802` says the fill is sewn first.
- **Groups.** `<g>`, `<a>`, `<switch>` and a nested `<svg>` ([below](#nested-svg-elements)) pass their
  transform and style to their children. A `<switch>` draws only its first child that a viewer draws and
  whose conditions pass. Ink/Stitch sews every child of a switch, and drops the transforms of the switch
  and of the elements above it (`DEV-SVG-004`).
- **Conditions.** The adapter reads a drawing as a viewer set to English and without extensions reads it,
  so that a file sews the same on every machine (`REQ-SVG-021`). An element with `requiredExtensions` is not
  drawn, in a switch or outside one, nor one whose `systemLanguage` names no `en` and no variety of it.
  `SC-I0805` lists those left out for their language. A root element for another language is sewn, and
  `SC-W0802` says so.
- **Flattening transforms.** A transform that flattens an element to a line or a point, such as
  `scale(0 1)` or `matrix(1 1 1 1 0 0)`, has no inverse, and a viewer doesn't show the element or what is
  in it (CSS Transforms 1, transform function lists). They are left out with `SC-W0804`. Ink/Stitch
  sews them flattened: a stroke along the line it becomes (`DEV-SVG-012`).
- **Ids.** An element's id is `svg:<label>:fill` or `svg:<label>:stroke`. The label is the SVG
  element's `id`, or `<tag>@<n>` for the n-th element of that kind. A repeated id gets `~2`, `~3` and
  so on (`stitchcraft_core::Labels`, as in the VectorCraft adapter). The adapter's own diagnostics name
  the SVG element as `svg:<label>`.
- **Names.** An `inkscape:label` becomes the element's name.
- **Automatic elements.** Read with `--auto` (`Reading::auto`), a shape with no attribute in Ink/Stitch's
  namespace is an automatic element, whose stitches StitchCraft chooses by its width
  ([image to embroidery](image-to-embroidery.md#automatic-elements), `REQ-AUTO-001`). The trim and stop
  of Ink/Stitch's commands attached to it still apply. A shape with any `inkstitch:` attribute, or an
  `embroider_` attribute as Ink/Stitch's early versions wrote its settings, is not automatic: it sews as
  its settings say ([below](#settings-of-a-shape)).
  Read with `--sort-colours` (`Reading::sort_colours`), the design's shapes with settings sew in the order
  StitchCraft chooses too ([image to embroidery](image-to-embroidery.md#sewing-order), `REQ-AUTO-011`).

## Geometry and units

- The root's `width`, `height`, `viewBox` and `preserveAspectRatio` map user units to millimetres. A
  user unit is a CSS pixel, 1/96 inch, unless they say otherwise. A root with only a width or only a
  height takes the other from its viewBox's shape, as SVG 2 sizes an image, and a percentage counts as
  missing. Ink/Stitch takes both sides from the viewBox, in pixels, when either is missing
  (`DEV-SVG-009`).
- The page's top left corner is the design's origin, which a tatami fill lays its rows from
  (`REQ-FILL-TAT-002`). Ink/Stitch maps a viewBox that does not start at 0 by scaling it first and then
  moving it by its start in pixels. Its rows and their needle points lie a fraction of a row spacing
  elsewhere then (`DEV-SVG-015`). Inkscape writes viewBoxes that start at 0, and with those they lie
  alike.
- A viewer ignores a root `width`, `height` or `viewBox` that is empty, and a `preserveAspectRatio` that
  does not read. The adapter ignores them too, and `SC-W0804` names each. A `width`, `height` or
  `viewBox` that does not read could put the design at any size, and the file is refused (`SC-E0801`).
  So is a size of 0 or less, and a viewBox with no area, in which a viewer draws nothing.
- Transforms compose through every ancestor. The matrices use `stitchcraft_core::math`, so the result
  is the same on every platform ([determinism](determinism.md)).
- A `transform` is an attribute or CSS's property, in a `style` attribute or a style sheet, which overrides
  the attribute (`REQ-SVG-023`). CSS writes it with units, `translate(10px, 5%) rotate(45deg)`, and one that doesn't
  read is ignored and named with `SC-W0804`. A turn or a scale leaves the place that
  `transform-origin` names in the nearest viewport where it is. Another `transform-box` isn't applied, and `SC-W0802` says so. Ink/Stitch reads the
  attribute alone (`DEV-SVG-029`).
- Path data is read as SVG viewers draw it, arcs included. An error in the data, or in the list of
  points of a `<polyline>` or `<polygon>`, ends the path at the error, and `SC-W0804` names it. inkex
  skips what is not a number in a list of points, and Ink/Stitch sews the rest (`DEV-SVG-010`).
- A path has the subpaths a viewer draws. A move-to with nothing drawn after it is no subpath, and a
  command that draws after a closepath starts a new subpath where the closed one started. inkex keeps
  such a move-to as a subpath of one point and runs the closed subpath on, so Ink/Stitch can count other
  subpaths, which tell a satin column's rails from its rungs (`DEV-SVG-011`).
- An arc becomes cubic curves as inkex, which Ink/Stitch reads files with, cuts it: in equal pieces, one
  more than the whole quarter turns it makes. Manual stitch puts a needle point on each piece's end, as
  Ink/Stitch's does. inkex counts the quarter turns in floating point, and its rounding can cut an arc of
  a whole number of quarter turns into one piece fewer (`DEV-SVG-002`).
- A `<circle>` or an `<ellipse>` starts at its top and goes round anticlockwise on screen, as inkex
  draws it, so a stroke round it starts and runs as Ink/Stitch's does.
- A `<rect>` with one radius rounds its corners with it, and one with a radius of 0 has square corners.
  An `<ellipse>` with one radius is a circle of that radius. That is how SVG 2 draws them. inkex rounds
  a rect whose `rx` or `ry` is 0 with the other, and takes an ellipse's missing radius as 0
  (`DEV-SVG-006`).
- Positions are exact to within a micrometre (`REQ-SVG-001`). Any path data reads without failing the
  adapter, and fuzzing checks it (`REQ-SVG-002`).
- A length may have spaces around it. One that does not read is 0, as in a viewer, and `SC-W0804` names
  it. A percentage is of the viewport's width, height or diagonal over √2, an `em` is 16 user units and
  an `ex` 8, as with a viewer's default font. inkex reads them as 0 in a shape's attributes
  (`DEV-SVG-005`).

## Nested svg elements

An `<svg>` element inside the drawing draws what is in it in a viewport of its own (`REQ-SVG-022`,
`crates/stitchcraft-svg/src/document/nested.rs`). The viewport lies at the element's `x` and `y`. Its
`width` and `height` are the element's, or those of the viewport round it. The `viewBox` is fitted to it by
`preserveAspectRatio`. A percentage inside is of the `viewBox`, or of the viewport without one. The
viewport cuts what is in it, as a clip path does, unless `overflow` is `visible` or `auto`. A symbol's
viewport cuts nothing ([Clones](#clones)). Ink/Stitch sews what a nested `<svg>` holds without its place and
its scale (`DEV-SVG-028`).

## Colour and visibility

- `fill`, `stroke`, `color` and `currentColor` give the thread colour. An automatic element's follows what
  shows of it ([below](#paints-and-lines-of-an-automatic-element)). On any other, a gradient gives its first colour
  and a pattern its fallback colour, each with a warning. A linear gradient fill's linear gradient gives its
  first colour without one, and the fill sews the gradient ([below](#gradients)). A gradient of one colour, such as an Inkscape
  swatch, gives that colour without one. Its first colour is that of its first stop a viewer shows, one
  not fully transparent and of a `stop-opacity` above 0. A gradient without stops paints nothing, as in a
  viewer. So do one whose stops a viewer doesn't show and a reference to an element the file does not
  have, unless a colour is written after it. Ink/Stitch sews such a fill in black (`DEV-SVG-007`).
- Colours read as editors write them. Keywords such as `currentcolor` may be in any case. An ICC colour
  after the sRGB one, which Inkscape's colour-managed picker writes, is left for the sRGB colour.
- Properties come from presentation attributes (`fill="red"`), the rules of style sheets and the `style`
  attribute, in the order of CSS's cascade, as in a viewer (`REQ-SVG-006`). A rule overrides a
  presentation attribute, and the `style` attribute overrides a rule. Of 2 rules, the more specific one
  applies (more ids, then more classes, then an element name), and of 2 as specific, the later one. An
  `!important` declaration overrides all of these. A paint, colour, stroke width, join or miter limit
  that does not read gives way to the next declaration, as in CSS. When none of an element's paints
  reads, the inherited paint stays, and `SC-W0802` names the value. inkex takes the declaration the
  cascade puts first whether it reads or not, and Ink/Stitch sews a fill whose colour does not read in
  black and leaves such a stroke out (`DEV-SVG-008`). `display`, `visibility`, `opacity`,
  `fill-opacity`, `stroke-opacity`, `fill-rule` and `paint-order` are read as inkex reads them, from
  the declaration the cascade puts first. A value there that does not read is ignored, and the
  declarations after it are not used, where a viewer would use the next one.
- Style sheets are the `<style>` elements of the file, wherever they are, whose type is CSS. Illustrator
  and CorelDRAW write a drawing's colours as classes there. The adapter reads a rule whose selector is an
  element name or `*` followed by classes and ids, such as `rect`, `.cls-1`, `#logo` or `path.st0.st1`.
  It reads a list of such selectors, such as `.a, .b`, as well. One `SC-W0802` names the other selectors,
  such as `g > rect` or `a:hover`, and the at-rules, such as `@media` and `@import`. What they set is not
  used. Ink/Stitch reads styles through inkex, which applies more kinds of selector.
- `display: none` hides an element and everything in it. A hidden or fully transparent paint is left
  out, as a viewer leaves it out. `visibility` hides a paint, and so does an `opacity` of 0 on its
  element or above it. A `fill-opacity` or `stroke-opacity` of 0 makes its paint clear, as does a colour
  that is `transparent` or has an alpha of 0, `currentColor` where `color` is such a colour, and a
  gradient whose stops a viewer doesn't show. Ink/Stitch leaves out only what `display` hides and a fill
  whose `fill-opacity` is written `0` (`DEV-SVG-003`). The insides of `<defs>` and `<symbol>` are drawn
  only where a clone shows them ([below](#clones)), those of `<marker>` where an automatic element's line has
  the marker, and those of `<pattern>`, `<clipPath>` and `<mask>` never. `context-fill` and `context-stroke`
  paint only a marker's or a clone's content, and outside them they paint nothing. Ink/Stitch sews them black.
- Ink/Stitch sews a fill's linear gradient in its first stop, and a swatch in its colour, like the
  adapter, but every other gradient and every pattern in black, whatever colour is written after it
  (`DEV-SVG-013`).

## Gradients

A shape whose `inkstitch:fill_method` is `linear_gradient_fill` sews the linear gradient its fill is
painted with ([linear gradient fill](algorithms/gradient.md)). The reader places it as a viewer does, in
the design's millimetres, once it has read the shape's outline (`REQ-SVG-014`).

A gradient takes what it doesn't say from the gradient its `href` names, and that one from the next, each
once and at most 16 deep. Inkscape keeps a gradient's stops in one gradient and its vector in another that
names it. The vector's `x1`, `y1`, `x2` and `y2` come from the nearest linear gradient that gives each.
`gradientUnits` and `gradientTransform` come from the nearest gradient that gives them, a radial one too.
The stops come from the first gradient that has any.

With `gradientUnits="userSpaceOnUse"`, as Inkscape writes it, the vector is in user units, and a percentage
is a share of the viewport. Otherwise it is in shares of the box round the shape's outline, curves and all,
SVG's default. A gradient without a vector then runs along the box's top from its left side to its right.
The `gradientTransform` applies before the box and the shape's own transforms.

A stop's offset is a number or a percentage, kept from 0 to 1 and never before the stop before. A stop's
colour is its `stop-color`, the nearest `color` for `currentColor`, or black where the stop doesn't give a
usable one. Its opacity is its `stop-opacity` times its colour's alpha.

A gradient of fewer than 2 stops, or in a box whose width or height is 0, places none, and the fill sews
its colour fading out (`SC-W0329`). A length or a transform that can't be used is named with `SC-W0804`,
and left as a viewer leaves it. A gradient more than 10 m from the origin is named and not sewn. A radial
gradient is no linear gradient: its first colour is sewn, with the warning a gradient gives.

Ink/Stitch reads the gradient's own vector as user units, whatever its units, and none from the gradients
it names. A gradient without a vector of its own sews in its last colour there (`DEV-SVG-027`).

## Paints and lines of an automatic element

An automatic element's stitches cover the drawing, so what a viewer shows is sewn for it. A shape with
settings, and any shape read without `auto`, sews as Ink/Stitch sews it. Its line is whole, its markers are
left out and its thread has its full colour. `SC-W0802` says each of these that the drawing shows otherwise (`REQ-SVG-025`).
The letters of an embroidery font sew so too, and a text says it once ([lettering](fonts.md#lettering)).

- **Dashes** (`REQ-SVG-018`, `document/dash.rs`). The line of the element has a subpath for each dash, which
  the engine sews as a line of its own with the element's caps. The dashes are cut in the shape's user units,
  before its transforms, and the part of a Bézier curve stays one. Where a closed subpath ends inside the
  dash it started in, the 2 are one dash round its start. Where a dash has the length 0 and round or square caps, the
  reader makes a line a thousandth of the stroke's width long, which gives the caps their direction. A gap of 0.4 mm or less, after the caps
  have reached into it, closes: a thread is that wide. So dashes lie at least a thread apart, which bounds how
  many a line within 10 m can have. A dash too small to sew is the engine's to leave out (`SC-I0905`).
- **The colour a gradient shows** (`REQ-SVG-020`, `document/gradient.rs`). A linear or radial gradient is
  placed as in [Gradients](#gradients) and read at about 1,000 points spread over the element. The mean of the
  colours there, each counted by its opacity, is the thread. So a stop counts by the share of the shape in its
  colour, and one beside the shape isn't counted.
  The average of a gradient with a bright middle, such as a sun in its glow, loses the middle. Such a gradient
  is 2 areas to the eye, and sewing it in bands is a step of its own (M8.16).
- **What shows through** (`REQ-SVG-019`, `document/shown.rs`). Once every element is read, the reader looks at
  61 to 64 points of each element that has an alpha or an opacity below 1. At each point it lays the elements
  that cover it over one another, from the lowest up, over white. The colour at the most points is the
  element's thread, and of 2 at as many, the lighter. An `opacity` is a veil over its element with all in it:
  what is under the veil is composed first and faded as one picture. The search has half of the budget, and
  when that is spent, the elements left are laid over white, which `SC-W0802` says.
- **A sheen is left out** (M13.162, `REQ-SVG-028`, `document/shown.rs`). A gloss over a whole logo is faint, and sewn in one
  thread it hides all the shapes it only tints. The reader weighs 2 mistakes at the points it looked at: how far the element's thread
  is from what the drawing shows, and how far the threads beneath are without it. When the second is
  smaller in all, the element isn't sewn, and `SC-W0802` says so. Over one colour its thread is exact, so there it
  sews. Beneath a point lies the highest element that sews, so many faint layers over one another are weighed from
  the lowest up, and one of them sews once they add up. More than a tenth of a pale
  ray shows on bare fabric, so it is a part of its own and sews. White over fabric doesn't show and isn't counted. An
  element with a command tied to it sews too.
  Measured on 2026-12-30 on 183 logos with something see-through: 157 sew as before. 12 of the others sewed as a blank
  blob or without a main part, the lighthouse in its blue disc and the blades of a fan among them. 1 comes out in patches, a mesh of 40 soft
  gradients. All 183 take 2 % more stitches, 1,013 thread changes where they took 963, and 6 sew over 4 fills where 5 did.
- **One thread for colours nearly alike** (`REQ-SVG-026`, `document/shown.rs`). The colours above come out a shade
  apart where the drawing means one. One less than 3 by CIEDE2000 from another element's thread takes that
  thread, the nearest, unless the thread sews something whose box meets the element's. In a drawing of a city, 4
  walls with a gradient each had 4 threads. Automatic digitizing sews each thread once
  ([sewing order](image-to-embroidery.md#sewing-order)). It sewed the windows' threads before 3 of the walls. The
  walls then reached over the windows and sewed them narrower. With one thread for the walls, the windows sew after
  them at their full size.
- **Markers** (`REQ-SVG-024`, `document/marker.rs`). The reader draws a marker's content at each corner of the
  line as it draws a clone's content, in the marker's own viewport. The elements are named after the shape:
  `svg:arrow/head:fill`. They come after the shape's own fill and stroke, whatever `paint-order` says.

An element's stroke of width 0 or less has no line.

## Clip paths

A shape that a `clip-path` cuts shows only inside it, and sews only what shows (`REQ-SVG-011`). The
adapter reads each clip path into a clip of the shape's elements, and the engine cuts them to it
(`REQ-GEN-005`, [engine pipeline](engine-pipeline.md)). The code is in `crates/stitchcraft-svg/src/document/clip.rs`.

- **Which clip paths.** The `clip-path` property of the shape, and of each group, link (`<a>`) and
  `<switch>` round it, as an attribute, in a `style` or by a style sheet's rule, names a `<clipPath>` by
  `url(#id)`. The shape must lie inside every one. A clip path's own `clip-path` cuts it too, as
  another clip. Ink/Stitch reads only the shape's and its groups' (`DEV-SVG-018`), and no clip path's own
  (`DEV-SVG-017`).
- **Its area.** A clip path is its children's areas together, each filled by its `clip-rule`, which they
  inherit from the clip path: a path or basic shape, or a `<use>` of one at the use's `x` and `y`. A
  group's children count, as Inkscape draws them, because Inkscape puts the group it clips with in the
  clip path as it is. SVG doesn't allow a group there, and a browser leaves one out. Children that aren't
  displayed (`display: none`, `visibility: hidden`) are left out, as are lines, which have no inside, and
  text, which the adapter doesn't read. A child's paint doesn't matter. Ink/Stitch pools every
  child's subpaths and takes the largest for the outline and the rest for holes, whatever their rules,
  so where 2 children overlap it leaves the overlap out (`DEV-SVG-016`).
- **Where it lies.** In the user space of the element it clips, that element's own transform included,
  after the clip path's transform and each child's. With `clipPathUnits="objectBoundingBox"`, its
  coordinates are shares of the box round the shape, curves bounded where they turn. The transforms of
  the elements the clip path itself lies in don't move it. Ink/Stitch puts the clipped element's
  transform in place of the clip path's, reads `objectBoundingBox` as user space and applies the
  transforms round the clip path (`DEV-SVG-017`).
- **What it leaves.** A fill's area is cut before its underlay, `expand_mm` and its method see it, so
  `expand_mm` grows the cut area past the clip's edge, as in Ink/Stitch. A stroke's line is cut where it
  crosses the clip's outline, and each piece sews on its own, in order along it. A satin column is sewn
  whole, as Ink/Stitch sews it (`SC-W0217`). A clip path with no area, empty or of lines or text alone,
  hides the whole shape in a viewer. The shape isn't sewn then (`SC-W0013`). Ink/Stitch takes such
  a clip path for none and sews the shape whole (`DEV-SVG-019`).
- **Exceptions.** A `clip-path` that names nothing, or an element that isn't a clip path, clips nothing,
  as in a viewer. `SC-W0802` names the rest: a CSS shape such as `circle(50%)`, clip paths that name each
  other in a loop, `objectBoundingBox` on a group, whose box the adapter doesn't measure, a `clip-path` on
  a clip path's child, which neither program applies, what lies in more than 16 groups in a clip path,
  and the root's. An Inkscape power clip is read from
  the clip path the file holds, as a viewer draws it, where Ink/Stitch reads the path effect's settings
  (`DEV-SVG-020`).

## Masks

A viewer shows a shape through its `mask`: whole where the mask is white, nothing where it is black or empty. Drawing
programs write a clip path as a mask of one white shape, so a shape digitized automatically is cut to its mask (M13.161,
`REQ-SVG-027`). Ink/Stitch doesn't read masks. A shape with its settings, and every shape of a file read
without `auto`, sews whole, and `SC-W0802` says so. The code is in `crates/stitchcraft-svg/src/document/mask.rs`.

- **From a mask to clips.** What a mask shows at a point is what the last shape painted there says. A point shows
  when a white shape covers it, and a white one lies over every black shape there. So the
  mask becomes clips of the shape's elements, which the engine cuts to already: the white shapes together,
  and a clip per black shape, of all but its area and the white shapes painted after it. No other stage knows of masks.
- **White and black.** A colour's light times its opacity says how much a mask shows. From 0.75 on it
  counts as white, and up to 0.25 as black. A shape that is 0.25 opaque or less says nothing.
  With `mask-type: alpha` how opaque a shape is counts alone. A gradient counts when all of its stops say the same.
- **Its region.** The `x`, `y`, `width` and `height` of the mask cut it too. The default is larger than
  the box, by a tenth of it on each side, and cuts nothing.
- **What isn't read.** `SC-W0802` names a mask that is see-through or fades, since thread can't. It names one with a
  line, text, a picture or a pattern in it, and one in units of a group's box, which the adapter doesn't measure. Such a mask
  cuts nothing, and the shape sews whole.

Measured on 2026-12-30: 68 of 2,097 logos have masks. 12 of them didn't sew at all, larger than the hoop
with what their masks hide. All 68 sew cut to their masks. The other 56 take 491,028 stitches in all where they took 556,232,
355 thread changes for 379 and 880 jumps for 1,013. 399 other drawings sewed the same byte for byte, but for the 4 with masks.

## Stroke width and join

A stroke's width and join give a satin column drawn as one path its width and its corners
([single-path satin](algorithms/satin.md#single-path-satin)). Other strokes are sewn along their paths,
however wide they are drawn. Both are read as Ink/Stitch reads them (`REQ-SVG-004`), except an automatic
element's join, read as SVG draws it. Its cap matters only to an automatic element, whose stitches cover
the line as it is drawn (`REQ-AUTO-003`).

- **Width.** The width is `stroke-width`, inherited, 1 user unit when nothing sets it. It is a length in
  the shape's own user units, as in a viewer, and a percentage is of the viewport's diagonal over √2.
  The transforms down to the shape scale it by the average of how far they stretch the x and y axes.
  That is exact when they scale both axes alike. Under an uneven scale or a skew, a viewer draws the
  stroke wider one way than the other, and the average is the middle way. An automatic line sewn across
  its width is then as wide as that average all along. `SC-W0802` names such a line (`REQ-AUTO-005`).
  The transforms scale a stroke with `vector-effect: non-scaling-stroke` too, as
  Ink/Stitch scales it, though a viewer does not.
- **Join.** `round` and `bevel` are read as they are named. A `miter` join is limited by
  `stroke-miterlimit`, 4 when nothing sets it, as SVG says. Any other join, or none, is a miter limited
  at 5, as in Ink/Stitch. SVG 2's `miter-clip` and `arcs` count as other joins. An automatic element's
  corners follow the drawing instead (`REQ-AUTO-004`). There, a join that is not set is SVG's initial
  miter, limited by `stroke-miterlimit`, and so are `miter-clip` and `arcs`, which few viewers draw.
- **Cap.** `stroke-linecap`, inherited, `butt` when nothing sets it: `butt`, `round` or `square`, in any
  case. Ink/Stitch sews no cap, and reads none.
- **Values that do not read.** A width, join or limit that does not read is ignored, as a viewer
  ignores it, and `SC-W0804` names it. A cap that does not read is ignored too, without a word: it changes
  nothing for a shape with settings. A negative width and a limit below 1 do not read. A stroke too
  wide to measure, such as `1e308in`, is left out with `SC-W0804`. Its fill is still sewn.

Ink/Stitch reads a width in `%`, `em` or `ex` as 0, and a join written in capitals as no join at all. The
adapter reads them as a viewer draws them (`DEV-SVG-001`).

## Settings of a shape

Ink/Stitch keeps how each shape sews in attributes of its namespace on the shape's own node, each named
after its setting: `inkstitch:fill_method`, `inkstitch:row_spacing_mm`, `inkstitch:satin_column` and the
rest. Each is a parameter of every element the shape makes, under its own name and with its own text
(`REQ-SVG-009`). A shape with a fill and a stroke gives both elements the same parameters, as Ink/Stitch
gives them to both of its own. The registry reads them as it reads a VectorCraft effect's (`REQ-PRM-002`).
It strips the white space round a value and names a value it can't read. A setting it doesn't declare,
such as a misspelt key, is kept, and `SC-W0105` names it.

The adapter applies 2 settings itself, and they are parameters of neither element. `ignore_object` leaves
the shape out ([below](#inkstitch-objects)). `stroke_first`, when it says yes in one of Ink/Stitch's
words, sews the stroke before the fill (`REQ-SVG-010`). Otherwise the fill sews first, whatever SVG's
`paint-order` says. Ink/Stitch's trim and stop commands turn on `trim_after` and `stop_after` over the
shape's own settings, as Ink/Stitch adds them.

Ink/Stitch doesn't read a group's settings, but for `ignore_object`. `SC-W0802` names the others a group
has, which don't change what sews. The [compatibility contract](inkstitch-compat-contract.md) lists every setting, with
the milestone in which StitchCraft reads it.

A setting of StitchCraft's own that a stitch type reads is an attribute of Ink/Stitch's namespace as well,
read as every other. From M10.15, `inkstitch:underlays_first` on a shape sews its elements' underlays
with those of the elements beside them that set it, before their top stitches
([underlays first](engine-pipeline.md#underlays-first),
[ADR-0018](adr/0018-underlays-first-is-a-setting-of-each-element.md)). Ink/Stitch (read at `d59c9ab`)
reads only the settings on its own list of attributes, so it sews such a shape as one without the
attribute. Its Params dialog leaves the attribute in place, Duplicate Params copies it to other shapes
with the rest of the shape's settings, and Remove Embroidery Settings deletes it with them.

## Ink/Stitch objects

An Ink/Stitch SVG has 3 kinds of object that Ink/Stitch reads and does not sew. The adapter sews none of
them (`REQ-SVG-003`).

- **Commands.** The `trim` and `stop` commands turn on the object's `trim_after` and `stop_after`. The
  `ignore_object` and `ignore_layer` commands leave out an object or a layer, as the
  `inkstitch:ignore_object` setting does when it says yes in one of Ink/Stitch's words, which a toggle
  reads too, and `SC-I0805` lists each object left out. The
  `starting_point` and `ending_point` commands give the start and end positions of every element of the
  shape they are tied to, which its fills and satin columns start and end at (`REQ-GEN-001`). The
  `target_point` command gives the point its circular fill turns round (`REQ-FILL-CIR-008`) and its
  ripple stitch aims at (`REQ-RIP-002`). Each is at its symbol's place: the `<use>` element's `x` and
  `y` under the transforms of the use and of the groups above it, as Ink/Stitch places it. Of 2 commands
  of a kind on a shape, the first connector in the file counts. A command whose place doesn't read is
  named with `SC-W0802` and left out, and so are those of a shape digitized automatically, whose parts
  start and end where automatic digitizing places them. The `origin` and `stop_position` commands are
  tied to nothing, and count wherever they are, in `<defs>` and hidden layers too, as Ink/Stitch finds
  them. Each gives the design a setting at its symbol's place (`REQ-ASM-005`). The origin goes to the
  hoop's centre, and the frame moves to the stop position before each stop. Ink/Stitch refuses a file with
  2 origins, or 2 stop positions and a stop, and StitchCraft does too (`SC-E0819`,
  [why](engine-pipeline.md#origin-stop-position-and-turn-on-export)). The
  [command table](inkstitch-compat-contract.md#commands) gives what the adapter does with each of the 12
  commands. Before its file version 3, Ink/Stitch named 7 of them otherwise, such as
  `fill_start` for `starting_point`: the adapter reads those as the commands they became in any file,
  where Ink/Stitch renames them only in the files it updates and sews the old symbol elsewhere
  (`DEV-SVG-014`).
- **Connectors** tie a command to its object.
- **Helper paths** have one of Ink/Stitch's start markers. They steer the stitches of other objects. From
  M10.11 the adapter reads guide lines and anchor lines, as Ink/Stitch at `d59c9ab` finds them
  (`REQ-RIP-012` to `REQ-RIP-014`). Ink/Stitch looks for a shape's helpers among the other children of its
  group and nowhere else, so the adapter does too. A guide line or an anchor line is a shape with a stroke,
  hidden or not, whose `style` attribute starts it with Ink/Stitch's marker. A stroke's guide is the first
  satin column among the guide lines, its `satin_column` on, or else the first guide line. From M10.9 a
  fill's guide is the first guide line that is no satin column, as Ink/Stitch's fill looks past satin
  guides (`REQ-SVG-015`, [guided fill](algorithms/guided.md#the-guide-line)). The anchor line is the first
  anchor line that isn't a satin column. Each goes to the shape's elements under the transforms above it.
  The guide keeps its stroke's width and join and its settings, and the anchor line its whole path. A ripple
  stitch reads the start and the end of the anchor's first subpath
  ([ripple stitch](algorithms/strokes.md#guided-ripples)), and from M10.10 a guided fill starts its closed
  rows where any subpath of it crosses them
  ([guided fill](algorithms/guided.md#rows-that-close-and-the-anchor-line)). A guide line or an
  anchor line in no group steers nothing. Ink/Stitch's pattern helpers aren't applied yet.

`SC-W0802` reports a connector that ties no command, a helper path that isn't applied or steers nothing, an
`ignore_layer` command in no layer, and a command on an object that is not stitched. The module docs of `crates/stitchcraft-svg/src/inkstitch.rs` describe how the adapter
finds these objects, with the Ink/Stitch files they were read from.

## Clones

A clone is a `<use>` element that names another element, its source. Inkscape makes one with Edit › Clone ›
Create Clone, and places each symbol with one. A clone sews what it shows, in its own place in the
document's order, as Ink/Stitch sews a clone (`REQ-SVG-012`). A `<use>` of one of Ink/Stitch's command
symbols is a command instead ([above](#inkstitch-objects)). The code is in
`crates/stitchcraft-svg/src/document/clone.rs`, whose module docs say what was read of Ink/Stitch and what
was run.

- **What it shows.** The source and everything in it, drawn as a viewer draws it. The source is drawn under
  its own transform, which the use's `x` and `y` move and the use's transform places. It inherits the use's style, and the
  source's own declarations win over it, the rules of a style sheet that select the source among them.
  There `context-fill` and `context-stroke` paint with the use's fill and stroke, as Chrome and Firefox draw
  them. A clip path on the use cuts what it shows. A clone in the source is drawn the same way, inside the
  one that shows it. Ink/Stitch drops the use's presentation attributes and the rules that select the
  source by its id, and sews context paints black (`DEV-SVG-021`).
- **Ids.** The elements a clone sews are named after it: the fill of the shape `square` that the clone
  `clone1` shows is `svg:clone1/square:fill`. So 2 clones of one shape sew elements with ids of their own.
- **Symbols.** A `<symbol>` is drawn in the viewport the clone gives it. Its `viewBox` fits the use's
  `width` and `height`, as its `preserveAspectRatio` says, or the symbol's own size when the use sets none,
  as SVG 2 has it, or else the page. What lies outside that viewport is sewn too, as Inkscape draws it,
  though a browser cuts it off. Ink/Stitch sews a symbol's content in its own units at the use's place, whatever
  its size (`DEV-SVG-022`).
- **Settings.** A clone has 3 settings of its own, which the
  [compatibility contract](inkstitch-compat-contract.md#clones-use) lists. When `clone` is off, the clone
  sews nothing, and `SC-I0805` lists it. `angle` and `flip_angle` set the angles of its fills (below). The
  clone's `trim_after` and `stop_after`, and a trim or a stop command tied to it, trim or stop after the last
  element it sews. Its `min_stitch_length_mm` and `min_jump_stitch_length_mm` apply to every element it
  sews. Ink/Stitch reads none of a clone's other settings, and `SC-W0802` names them.
- **Commands.** The commands tied to the source apply to what the clone sews, at places that move with
  it, as Ink/Stitch copies them. So do the commands in the source whose connectors are in it too. A command
  tied to a shape in the source from outside it applies only where the source itself is drawn. Of the
  other commands tied to the clone, Ink/Stitch applies none, and `SC-W0802` names them.
- **Angles.** A fill's angle is fixed to the page in Ink/Stitch, not to the shape, so a clone that turns a
  fill turns its angle with it (`REQ-SVG-013`). The direction of the fill's rows is taken through the map
  from where the source is drawn to where the clone draws it, and the angle is rounded to 6 decimal places,
  as Ink/Stitch writes it. A fill at 30° sews at -15° in a clone turned 45° right, and at 150° in one
  mirrored left to right. A symbol has no place of its own. Its fills turn with the clone's transform
  alone, as Ink/Stitch turns them. A clone's own `angle` gives all its fills that angle instead, and
  `flip_angle` reverses the angle they sew at. Clones inside clones turn it each in its own place, the
  innermost first. A shape digitized automatically keeps the angle digitizing chooses, and `SC-W0802` names
  a clone's `angle` or `flip_angle` there.
- **What is left out.** A use doesn't draw anything when its link leads to no element, or to one that
  isn't SVG's, as in a viewer. When a clone shows itself, directly or through other clones, it is left out
  with `SC-W0804`, as a viewer leaves it out, and the rest of the file is sewn. So is a clone inside more
  than 16 others, with `SC-W0802`, which bounds how deep the reader goes. The reader charges the budget for
  what a clone shows each time it shows it. A small file of clones of clones that would draw a billion
  shapes runs out of it and is refused.

Ink/Stitch fails on a clone that shows itself, and on a use whose `x` or `y` has a unit, such as `10mm`.
It sews the drawing of a command's symbol whose id ends in a copy's `-2` as a clone, besides applying the
command (`DEV-SVG-023`). It resolves the clones in a clone's source first and applies only their angles
there, so such a clone sews though its `clone` setting is off, without its trim, stop and shortest stitch
and jump, and a command it copies stays where it moves it, wherever the clone round it draws the shape. It
moves a command it copies only when the command's connector is in a group, where Ink/Stitch's Attach
Commands puts it, and leaves one at the root where it was. And it gives everything a clone sews the clone's
shortest stitch and jump, the design's when the clone sets none, where the adapter keeps the source's
(`DEV-SVG-024`).

## Design settings

Ink/Stitch keeps 4 settings for the whole design in the file's first `<metadata>` element. Each is an
element of Ink/Stitch's namespace whose text is the value, and the first of each name counts. The lengths
in millimetres, `collapse_len_mm`, `min_stitch_len_mm` and `min_satin_stroke_width_mm`, become the
design's collapse length, shortest stitch and narrowest satin stroke (`REQ-SVG-005`).
`SC-W0802` names a value that is not a number of 0 or more, and the design keeps its default. The
defaults are in the [data model](data-model.md#engine-input-design-stitchcraft-engine). The settings'
names, with the label and help a dialog shows, are listed once in `stitchcraft_engine::design::SETTINGS`,
which a VectorCraft document's settings are read with too
([integration](vectorcraft-integration.md#design-settings-and-machine-kept-with-the-document)).

StitchCraft writes such files too (`stitchcraft_svg::written`): `stitch expand` an expanded design, and the
test kit the differential's test sheets, so that Ink/Stitch can sew them (`stitchcraft_testkit::inkstitch`).
It writes a design's elements with their parameters and names, and the settings that aren't StitchCraft's
defaults. It names Ink/Stitch's namespace by the reader's own constant,
`stitchcraft_svg::inkstitch::INKSTITCH_NS`.

The fourth, `rotate_on_export`, turns the design about the hoop's centre as it is written into a machine
file, for machines that don't turn a design to fit their hoop (M8.9). It is the design's turn on export,
a number of degrees, right for a positive one ([engine pipeline](engine-pipeline.md#origin-stop-position-and-turn-on-export)).
Ink/Stitch's preferences offer 90 either way, and its writer turns by any number, as does StitchCraft.
`SC-W0802` names text that is not a number, which turns nothing. Ink/Stitch takes text that isn't JSON as
no turn, and doesn't write a file for JSON that isn't a number. Ink/Stitch also keeps `thread-palette`
there, which names the threads in its own lists and print-outs and doesn't change what the adapter sews,
and the file's version (below). `SC-W0802` names any other element of Ink/Stitch's there.

A file `stitch expand` writes also keeps the cap's limits for its parts, by the names of the Auto effect's
settings, such as `auto_thick_cap_fills` (M13.26). They are StitchCraft's own, which Ink/Stitch passes over,
and `SC-W0802` names a value that doesn't read ([Expand](image-to-embroidery.md#expand)).

## Files of older Ink/Stitch versions

Ink/Stitch numbers the files it works on, `inkstitch_svg_version` in the metadata, 4 at the commit the
contract checks. When it opens a file of an older version that has content of its own, an element or an
attribute in its namespace or an `embroider_` attribute, it updates the file so that it sews as it did:
the defaults that have changed since are written into the shapes that relied on them
(`crates/stitchcraft-svg/src/version.rs` says how it was found). The adapter reads such a file as
Ink/Stitch updates it (`REQ-SVG-007`), with the changed defaults as parameters of the shapes, and
`SC-I0818` says how many shapes changed:

- in a file of version 1, a polyline whose `style` attribute sets a stroke is a manual stitch;
- in a file of version 1 or 2, a zigzag stroke's `pull_compensation_mm`, unless 0, is halved into
  `stroke_pull_compensation_mm`, which applies to each side from version 3 (M8.3);
- in a file of version 1 or 2, a satin column starts and ends where it is drawn, with
  `start_at_nearest_point` and `end_at_nearest_point` off (M8.3);
- in a file of version 1 or 2, a `starting_point` or `ending_point` command works at its connector's end
  on its object, where it worked then, rather than at its symbol (M8.4);
- in a file of version 1 to 3, a shape whose fill is sewn, without a longest stitch of its own, sews
  3 mm stitches, the default before version 4, where today's default is 4 mm;
- in a file of version 1 to 3, a fill with `auto_fill` off is a legacy fill, sewn as a tatami fill without
  underlay (`DEV-FILL-014`), and `fill_method` `auto_fill`, the tatami fill's name before version 4, is a
  tatami fill (M8.3).

Each shape gets the updates of each version after its file's, in the order of the versions, over the
settings it has, as Ink/Stitch updates it. One digitized automatically sews by the rules instead.
Ink/Stitch asks its user whether a file with its content and no version is an old design, which it then
updates, or objects pasted into a new file. The adapter can't ask. It reads such a file as it is and says
so with `SC-W0802`, as it says that a file of a version above 4 is read as version 4.

The update's other changes alter nothing the adapter sews. The
[compatibility contract](inkstitch-compat-contract.md#file-versions) lists them all, with the milestone
that applies them.

## Reports

- `SC-W0802` reports a feature that is not stitched. Text read without `auto`, images and the style
  sheet rules that are not read are such features. So are filters, blend modes, a mask that isn't plain ([Masks](#masks)), the markers, dashes and
  opacities of shapes that aren't automatic, a group's
  Ink/Stitch settings, the settings of Ink/Stitch's early versions (`embroider_` attributes), what is not
  applied of a clip path ([Clip paths](#clip-paths)) and what is not applied of a clone
  ([Clones](#clones)). It reports a file Ink/Stitch would update, or warn about, that is read as it is: one
  with Ink/Stitch's content and no file version, or of a newer version.
- `SC-I0818` says how many shapes of a file an older Ink/Stitch saved are read as its update changes
  them, for each change.
- `SC-W0804` reports geometry that cannot be used:
  - path data or a list of points with an error, stitched up to the error
  - a transform that does not parse, or that flattens what it draws, left out with its contents
  - an element that draws nothing
  - a point more than 10 m from the origin
  - a stroke width, join, miter limit or list of dashes that does not read, and a stroke too wide to measure
  - a `transform` property or a `transform-origin` that does not read, and a nested `<svg>` of no area
  - an empty root `width`, `height` or `viewBox`, and a root `preserveAspectRatio` that does not read
  - a clone that shows itself, a symbol's `viewBox`, `preserveAspectRatio` or size that does not read, a
    symbol's viewport of no area, and a clone whose source's place does not read
- `SC-E0801` refuses a file that is not SVG, or that is larger than the adapter reads. It refuses a file
  whose size cannot be used too: a root `width`, `height` or `viewBox` that does not read, a size of 0
  or less, a viewBox with no area, or a size so large that the viewBox scales to no number, however
  `preserveAspectRatio` fits it.

## Text objects

Without `auto` a `<text>` element is left out with `SC-W0802`. With `auto` it is read as a text object
(M14.7, `REQ-SVG-017`), which sews as lettering in an embroidery font
([text objects in automatic digitizing](fonts.md#text-objects-in-automatic-digitizing)). The reader has
no fonts. It gives each text object with its place among the design's elements (`Svg::texts`), and
`stitch` sets them once the file is read, as it sets the text of a marker.

A viewer lays a text's characters out with the widths of its typeface, which the reader doesn't have and
the embroidery font doesn't share. The reader takes what doesn't depend on a width:

- **Lines.** The `<text>` element starts a line at its `x` and `y`, or at the origin without them. A
  `<tspan>` with an `x` or a `y` starts a new line, as editors write the lines of a text. A `dx` or a `dy`
  written where a line starts moves its start. A `y` alone keeps the `x` of the line before, though a
  viewer goes on where that line's last letter ended. A `<tspan>` or a link (`<a>`) without a place goes on in
  its line.
- **Characters.** White space is collapsed and trimmed, unless `xml:space="preserve"` keeps it. Characters
  that a viewer doesn't show are not read: those with `display: none`, with `visibility: hidden`, or
  with neither a fill nor a stroke.
- **Size, anchor, colour and typeface** are those of the element a line's first visible character is in.
  The size is the nearest `font-size` that is a length, times the shares nearer to the character: `em`,
  `ex` as half an `em`, and percent. Without one it is CSS's 16 pixels. A size that is a word, such as
  `larger`, isn't read. The anchor is `text-anchor`. The colour is the fill's, or the stroke's for a text
  without a fill. The typeface is `font-family`, which the note names.
- **Weight.** The text is bold when the `font-weight` of its first line that shows is `bold`, `bolder` or
  700 and above (`REQ-AUTO-082`). A bold text can sew in the bold font
  ([fonts](fonts.md#text-objects-in-automatic-digitizing)).
- **A stated length.** The `textLength` of a `<text>` element of one line, or of a `<tspan>` that starts
  a line, is the length the line's lettering is fitted to, scaled as the transforms scale along the
  baseline. Without one the length is estimated.
- **Transforms** place each line's anchor. They scale the font size as they scale across the baseline, and
  they turn the text as they turn the baseline.
- **Clips** of the groups around the element cut the lettering.

`SC-W0802` says what isn't followed, once for each element:

| Left out | What sews |
|---|---|
| Text on a path (`<textPath>`) | The rest of the element. `stitch lettering --path` sets a text along a path |
| A place for each letter: a list of numbers in `x`, `y`, `dx` or `dy`, a `dx` or `dy` inside a line, `rotate`, a `textLength` inside a line or of a text of several lines | The line, its letters spaced as the embroidery font spaces them, from the first place of a list |
| A transform that stretches, mirrors or slants the text | The text upright, as tall as it is drawn, turned as its baseline is |
| The element's own `clip-path` | The lettering uncut |

Vertical text (`writing-mode`) is not stitched, and `SC-W1111` says so: an embroidery font's glyphs are
drawn to sew along a line. Text that an editor flows into a shape (`<flowRoot>`) is left out with
`SC-W0802` as before, and so is text inside a clip path. `direction` isn't read: an embroidery font sets a
right-to-left script in its own direction.

## Text and limits

A file is UTF-8 text, or ISO-8859-1 when its XML declaration says so, which the adapter turns into UTF-8.
A file in any other encoding is refused when it has a byte outside ASCII.

A file is at most 64 MiB with a million XML nodes, and its style sheets have at most a million selectors,
declarations and at-rules. Illustrator declares its namespaces as XML entities, and an entity whose value
is plain text is read. A file is refused when an entity's value holds markup or other entities, or when
its references would expand the file past 64 MiB. Without these rules a small file could need a large
amount of memory. Only the document type declaration's internal subset, `<!DOCTYPE svg [ … ]>`, declares
entities: a declaration in a comment or in character data declares nothing. A name declared twice counts
at its longer value. XML keeps the first declaration, and the limit must hold whichever the parser keeps.
Reading charges the budget for each XML node, path segment and 8 bytes of a transform, point list or
style sheet. Each element is charged for its classes, the style sheet rules tested against it and the
declarations it takes, and for 8 bytes of its `style` attribute each time it is read: a gradient's stops
are read again for each shape the gradient paints ([budgets](data-model.md#budgets)).

## Fonts

The adapter also reads embroidery fonts in Ink/Stitch's format, folders of a `font.json` and glyph files,
with `stitchcraft_svg::font` ([the reader](fonts.md#the-reader)). Each glyph's design is read as an SVG file
is read, within the budget the whole font shares. A glyph's box and its file's baseline are measured on the
page the root's size and viewBox give, which the adapter maps the drawing with too. From M14.2,
`stitchcraft_svg::lettering` sets a text in such a font, each glyph's design placed and scaled into the
text's design ([lettering](fonts.md#lettering)). Along a path, each glyph's design is turned too
([along a path](fonts.md#along-a-path)).

A shape's `inkscape:label` is its element's name. From M14.5, a shape labelled `stitch:text` and a text
marks text in a traced picture (`REQ-SVG-016`). The reader has no fonts, so it reads the shape as any
other, and `stitch` sets the lettering once the file is read
([text in pictures](image-to-embroidery.md#text-in-pictures)). From M13.39, the reader takes a shape labelled `stitch:keep`
out of the elements and gives it to the design as a mark
([marks that keep parts](image-to-embroidery.md#marks-that-keep-parts)), and from M13.24 a path labelled
`stitch:guide` as a guide ([a guide on one shape](image-to-embroidery.md#a-guide-on-one-shape)). Ink/Stitch's
guide line, a path with its marker, guides only the shape grouped with it.
