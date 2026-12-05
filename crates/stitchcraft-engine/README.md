# stitchcraft-engine

Layer **L2**. Turns a `Design` (host-independent elements with shapes, parameters and threads) into a
checked `StitchPlan`: digitize automatic elements → normalize → validate → generate per element →
assemble → finalize → check.

**Status:** the input model, `design::Design`, since M3.3 (`docs/src/design/data-model.md`); stroke
normalization (`normalize::stroke`) and the running stitch (`generators::running`) since M3.4, with its
repeats, bean stitch (`generators::passes`) and random length since M3.5; manual stitch
(`generators::manual`) since M3.6. Lock stitches (`locks`) of each shape, at either end of a group, are
here since M3.7. Since M3.8 the entry point, `plan`, sends each element to its generator (`generate`) and
joins the groups into one plan (`assemble`). Since M3.9 it fits the plan to the machine and checks it
(`finalize`), and a plan that `plan` returns can be written as it is. Since M13.56 the check runs again on the plan `plan` returns, after the cap, with each run's locks (`check`). Since M4.1 a satin column's path
is read as its rails and rungs (`normalize::satin`), as Ink/Stitch reads it. Since M4.2 its top stitches
are placed as Ink/Stitch places them (`generators::satin`), since M4.3 compensated and varied at random
as Ink/Stitch does, since M4.4 inset where they crowd on curves, and since M4.5 split where they are
long. Since M4.6 its underlays come first, as Ink/Stitch sews them, and since M4.7 it starts and ends
at its nearest points. Since M4.8 a column drawn as one path and too narrow to stitch across is sewn as a
stroke, and since M4.9 a wider one is sewn between rails made from its centre line
(`normalize::centre_line`), offset as shapely offsets them (`normalize::offset`). Since M5.1 a fill's
region is built by its fill rule (`normalize::region`), and what it leaves out is said, and since M5.2
its tatami rows are laid as Ink/Stitch lays them (`generators::tatami`). Since M5.4 a tatami fill is
sewn part by part, its rows in the order Ink/Stitch routes them (`generators::tatami::route`), since
M5.5 its needle runs between rows under the rows sewn after it (`generators::tatami::underpath`),
since M5.6 each part sews its underlay first, a layer for each angle (`generators::tatami::sew`),
since M5.7 the underlay covers the part shrunk by its inset and the top rows the part grown by `expand_mm`,
as shapely buffers it (`normalize::offset`), and since M5.8 the top rows are lengthened by the pull
compensation a satin's stitches share (`generators::pull`), with gap-filling rows where the route leaves a
stretch of rows (`generators::tatami`). Since M7.2 a zigzag stroke is sewn as Ink/Stitch sews it
(`generators::zigzag`), and since M7.3 an E-stitch, a satin column's spikes from a spine along its first
rail. Every satin method then names stitches that lean far along the column, and top stitches longer than
12 mm (`generators::satin`). Since M7.4 an S-stitch sews each pair once across, every other one back the
other way, and since M7.5 a zigzag satin sews a zigzag between the rails, its pairs at half the spacing.
Since M7.7 a contour fill sews rings that follow each part's outline inward, offset with the corners its
`join_style` gives, as one line of running stitches after the tatami fill's underlay, inner to outer or in
a spiral or double spiral (`generators::contour`). Its smoothed path shares `generators::smoothing` with a
tatami fill's travel. Since M7.8 a meander fill wanders through the sides of a tiling made in code inside
each part, never passing a point twice, as one line after the same underlay (`generators::meander`).
Since M7.9 a circular fill sews a double spiral round each part's middle, cut by the part, its pieces
routed as a tatami fill's rows after the same underlay (`generators::circular`). The needle runs between
them as it runs between rows (`generators::tatami::sew::lines`). Since M8.4 an element's start and end
positions and its target point (`design::Hints`), which Ink/Stitch's commands and VectorCraft's markers
give, take the place of the needle before it, of the next element's offer and of a circular fill's
centroid, for the stitch types that use them (`generate`). Since M8.5 an element's clips (`design::Clip`),
which SVG clip paths give, cut a fill's region when it is built and a stroke's lines where they cross a
clip's outline (`normalize::region::cut`). Automatic digitizing cuts its shapes first (`auto::clips`), and a
satin column is sewn whole. From M8.7 VectorCraft's clipping objects give clips too, and a clip's shapes
are shared by the elements it cuts. Since M10.1 a cross stitch fill sews a cross in each cell of its grid
that it covers enough of, the crosses that share a join in one run (`generators::cross`). Since M10.2 it
sews each of Ink/Stitch's 12 methods, the half crosses in rows routed as a tatami fill's, on a grid that
may turn. Since M10.6 a tartan fill weaves the warp and weft of its sett in rows, each colour's lines
routed as a tatami fill's rows after the same underlay and sewn in its own thread, its narrow stripes as
runs (`generators::tartan`). Since M10.7 its rows can lie in a herringbone's bands, and its editor makes a
sett from a code or a threadcount (`generators::tartan::editor`).
Since M10.8 a ripple stitch sews lines that run along a satin column, read as
a satin column reads its rails and rungs, or copies of a line that shrink to its target point, as one
running stitch (`generators::ripple`). Since M10.11 the copies can follow a guide line or stand between a
satin guide's rails. A grid may cross them. Clips cut the ripple and route its pieces as a tatami fill's rows.
Since M10.12 a linear gradient fill shares out the colours of its shape's linear gradient among rows square
to it, each colour's rows routed as a tatami fill's rows and sewn in its own thread (`generators::gradient`).
Since M10.9 a guided fill's rows are copies of a guide line drawn with it, a row spacing apart, cut by each
part and routed as a circular fill's pieces after the tatami fill's underlay (`generators::guided`).
Since M13.1 a shape without settings, read with `--auto`, is digitized automatically before anything else
(`auto`). A line no wider than the design's narrowest satin stroke runs, a line up to 7 mm wide becomes
satin columns along its centre line, and a wider line becomes the tatami fill of the area it paints
(`auto::area`). Digitizing doesn't add an error of its own. A glyph of a font file (`Lettered::Glyph`, M15.3) has no speck and is never the background, keeps its order, and a part of it that the column rule refuses is cut at its corners into satin columns (`auto::corners`). Since M13.2 the automatic areas are then sewn
as neighbours (`auto::neighbours`). The picture's background is left out and specks merge into the areas
beside them. Each area reaches 0.4 mm under the shapes sewn after it from where it touches them, or is cut
away under the areas and parts that cover it. Regions are combined, grown and shrunk with
`normalize::region::ops`.
Since M13.3 the elements sew in an order of their own (`auto::neighbours::order`), chosen between the
specks and the overlaps. Shapes that overlap keep their paint order, and a line sews after the fill it
borders. The thread then changes as seldom as those rules allow (M13.22), the nearest element next. Elements with settings keep
their order unless `--sort-colours` is given (`Design::sort_colours`), and an element with a stop after
it keeps its place. Since M13.4 a part of an automatic area narrower than the narrowest satin stroke
everywhere runs along its centre line (`auto::narrow`), which a constrained Delaunay triangulation of the
part (`normalize::triangulation`) gives through the middles of its chords (`normalize::strips`). A running
stitch that automatic digitizing makes is tripled from 0.5 mm wide. Since M13.5 a part no wider than a satin
column sews as satin columns along its centre lines, between its own outlines (`auto::columns`,
`normalize::strips::columns`), drawn with rails and rungs (`generators::satin::drawn::from_rails`), and
every automatic satin column has the underlay of its width and a pull compensation of 0.4 mm. Since M13.6
a part wider than a satin column in places is split (`auto::split`). An opening with a disc as wide as a
satin column leaves its broad parts, which are filled. Its narrow parts, cut square where they meet them,
sew over the fill as lines and columns. The test pictures that the TS-13 sheets sew, digitized beside
the same shapes in paint order, are drawn here too (`testsheets::pictures`), so that the cases measure
what the machine sews. Since M13.7 the rules' values, 7 mm, 0.5 mm, 0.4 mm and 1 mm² above, and whether
the background is left out, are each shape's own settings, the defaults when it sets none
(`auto::AutoParams`, registered last in `registry::PARAMETERS`). Automatic elements read them before they
sew as any stitch type. Since M13.12 a traced picture's layers are flattened before anything is digitized
(`auto::neighbours::layers`). Each automatic area sews what shows of it, the background only inside the
picture. An area wider than a satin column somewhere is digitized whole under the areas in its holes, sews
before them and is cut away under them. TS-13D and TS-13E sew such pictures traced both ways. A part no wider than a
satin column whose centre lines are each shorter than half its width, a disc or a square, is a dot, which
stays in the fill (`auto::columns::DOT`).
The later steps of automatic digitizing each have a module, described in
`docs/src/design/image-to-embroidery.md`. Since M13.16 a base layer sews first under the whole design
(`auto::neighbours::base`). Since M13.18 thin lines merge into the patches beside them, and since M13.44
a line stays where merging it would take the picture under its likeness (`auto::neighbours::lines`). Since
M13.21 one table of rules chooses a part's stitches from its geometry (`auto::rules`). Since M13.24 a guide
turns the rows of the filled parts it crosses (`auto::guides`), and since M13.39 a mark keeps the parts it
encloses (`auto::marks`, `design::mark`). Since M13.25 every shape has a name the notices give
(`names`). Since M13.26 an automatic design is expanded into the ordinary elements it sews as
(`auto::expand`). Since M13.28 each fill sews an outline where its edge shows (`auto::neighbours::outline`).
Since M13.29 planning warns of a design that sews thick (`auto::thick`). Since M13.35 a last pass takes
thread where a spot sews above the cap (`auto::thin`), and the cap then takes needle points (`auto::cap`).
Since M13.42 a notice says how the style changes the design (`auto::style`). Since M13.52 an area's
outline can be smoothed (`auto::smooth`), and since M13.54 a part up to `auto_max_split_satin_width_mm`
wide can sew as a split satin column (`auto::wide`).
Since M6.12 a column drawn as one path can be drawn with its rails and rungs instead, for a host's Stroke
to Satin tool (`generators::satin::drawn`). They sew as the column does. A design can be moved
(`Design::moved`), as a host draws a test sheet (`testsheets`, `TestSheet::design`). Since M10.4 satin
columns, and the strokes among them, are routed as Ink/Stitch's Auto-Route Satin Columns routes them
(`route`, `docs/src/design/routing.md`), each column cut into pieces that sew its pairs
(`generators::satin::cut`). Since M10.13 running stitches alone are routed as Ink/Stitch's Auto-Route
Running Stitch routes them, the lines cut where they cross and pass near each other (`route::Tool::Runs`).
Since M10.5 a generator may sew groups of an element in threads of their own (`generators::Colour`), as
the tartan and linear gradient fills do. Assembly then changes thread inside the element and trims after each
of its colour blocks when it trims, and the sewing order moves the element as one, by the thread it starts
in and the one it ends in (`generate::colours`).
Design:
`docs/src/design/engine-pipeline.md` and `docs/src/design/algorithms/`.

## Invariants

- Knows no host, file format or renderer; never does I/O.
- Generators are pure functions of (shape, typed params, hints, seed, budget); output is deterministic.
- Never panics; every loop over data charges the budget; every fallback emits a coded diagnostic.
- Elements are generated independently from geometry-based hints, so results can be cached and planned in
  parallel without changing the output.

## Dependencies

`stitchcraft-core`, `stitchcraft-params`, `stitchcraft-plan`; `thiserror`; `serde_json`, which writes a
tartan's sett as the editor's JSON (`generators::tartan::editor`); `svgtypes`, whose path-data
parser alone reads a custom lock's path, from the setting's text (`locks::path`). Tests also use `proptest` and
`stitchcraft-testkit`. Curves are flattened here, not with `kurbo`, so every platform gets the same
points (`docs/src/design/engine-pipeline.md` › Normalize), and a fill's region is built here, not with
`i_overlay`, so it keeps the drawing's points and charges the budget (ADR 0005).

The `field` example uses `stitchcraft-testkit` too. It plans the reference hoop's whole field for
`cargo xtask perf` (NFR-PERF-1). The `insets` example shrinks a region 150 mm across 300 times with
`normalize::offset::buffer`, as contour fill does, for the same check (NFR-PERF-3).
