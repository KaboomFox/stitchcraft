# Fill generators

<!-- implements: crates/stitchcraft-engine/src/normalize/region/**, crates/stitchcraft-engine/src/normalize/simplify.rs, crates/stitchcraft-engine/src/generators/tatami/**, crates/stitchcraft-engine/src/generators/contour/**, crates/stitchcraft-engine/src/generators/meander/**, crates/stitchcraft-engine/src/generators/circular/**, crates/stitchcraft-engine/src/generators/smoothing.rs, crates/stitchcraft-engine/src/generators/pull.rs -->

A fill covers the area its path bounds, its [region](#region), with rows of stitches. Tatami is P1 (M5);
contour, meander and circular are P2 (M7); guided, linear gradient, tartan and cross stitch are P3 (M10).
Cross stitch, sewn from M10.1, is described on a page of its own ([cross stitch](cross-stitch.md)).
Ink/Stitch's legacy fill is not planned, and is sewn as a tatami fill ([below](#legacy-fill-not-planned)).

A fill sews the drawing's shape with Ink/Stitch's stitches. Ink/Stitch's rows, their spacing and stagger,
the order it sews them in, its travel, underlay and compensation are what make its fills look good
embroidered. StitchCraft keeps them, with their parameters' names and defaults, and a file sews alike in
both. Where the area Ink/Stitch fills departs from the drawing, StitchCraft follows the drawing, and a
diagnostic says where the two differ. A part Ink/Stitch leaves out without a word is left out with a
warning.

A fill whose `fill` setting is off sews nothing, and nothing is said of it, as in Ink/Stitch
(`REQ-FILL-003`). The path's outline, if it has one, is sewn as its stroke settings say, and the element
before it still ends near its area, as Ink/Stitch's does.

A fill starts nearest the needle, where the elements before it left it, and ends nearest what the next
element offers ([section 5](#5-parts)). Its start and end positions take their place, which a design
places with Ink/Stitch's start and end commands or VectorCraft's start and end markers, and the element
before a fill with a start position ends nearest that (`REQ-GEN-001`). Every method uses them but the
contour fill's end, which lies where its rings end.

A fill cut to clips, its SVG clip paths or VectorCraft clipping objects, fills the part of its region inside
every one (`REQ-GEN-005`). The region is cut when it is built, before the underlay, `expand_mm` and the
method see it, as Ink/Stitch cuts its shape, so `expand_mm` grows the cut area past the clip's edge. Parts
the cut leaves too small to sew are left out as any are (`SC-W0303`), and a fill wholly outside its clips
isn't sewn (`SC-W0013`).

<!-- shot: tatami-staggers -->
| 4 staggers | 1 stagger |
|:-:|:-:|
| ![The patch sewn as a tatami fill with its rows 1 mm apart, a dot at each needle point, 4 staggers](../../images/generated/tatami-staggers-1.png) | ![The patch sewn as a tatami fill with its rows 1 mm apart, a dot at each needle point, 1 stagger](../../images/generated/tatami-staggers-2.png) |
<!-- /shot -->

## Region

A fill's region is the area an SVG renderer paints for its path, in parts with holes
(`stitchcraft_engine::normalize::region`, `REQ-FILL-001`):

1. **Rings.** Each subpath is flattened within a tenth of a CSS pixel, as Ink/Stitch flattens a fill's
   outline, and closed. A subpath of fewer than 3 distinct points bounds nothing and is left out
   (`DEV-FILL-002`).
2. **Cuts.** Wherever 2 segments cross, touch or run along each other, both are cut there, on a grid of
   2⁻³⁵ mm, about 2.9 × 10⁻¹¹ mm. The rings' points go on the grid, much as Ink/Stitch puts a fill's
   shape on a grid of 10⁻¹⁰ CSS pixels, about 2.6 × 10⁻¹¹ mm. So the corners that shapes share, which
   relative path data and transforms leave a few units in the last place apart, become one point, and a
   gap or an overlap that narrow closes. A segment that passes through the cell of a corner, or of a
   point where 2 segments cross, is bent through that point. This is snap rounding, and the edges then
   meet only at their ends however rounding left the drawing. Before it, crossings worked out in floating
   point and snapped to points nearby could leave 2 edges crossing with no point between them, and whole
   faces filled or empty against the rule. On the grid, which side of a line a point lies on and which
   way a ring turns are decided exactly. A stretch drawn more than once becomes one edge that counts how
   many times it was drawn each way.
3. **Faces.** The edges bound faces. Outside everything the winding number is 0, and crossing an edge
   from its right to its left adds its count. Every face's winding number follows from its neighbours'
   in whole numbers.
4. **Fill rule.** A face is filled when its winding number is not 0 (`nonzero`, SVG's default) or is odd
   (`evenodd`). Ink/Stitch's area differs in 2 ways, and StitchCraft follows the drawing in both
   (`DEV-FILL-001`). Ink/Stitch takes every subpath but the largest as a hole. Where `nonzero` fills a
   face inside that even-odd leaves empty, StitchCraft fills it, and `SC-I0306` says Ink/Stitch leaves it
   empty. And Ink/Stitch repairs a shape that is not valid by merging the subpaths' lines, a stretch drawn
   twice into one, and filling the faces they bound by how deeply they nest. A face beside the outside
   nests in nothing, and is always filled. Where the fill rule leaves such a face empty, a notch drawn as a
   hole along the outline or a subpath drawn twice, `SC-I0313` says Ink/Stitch fills it.
5. **Rings of the parts.** The edges between filled and empty faces are joined into rings with the
   filled side on their right. Outlines turn clockwise and holes counter-clockwise in y-up axes, the other
   way round on screen, where y points down. Where rings meet at a point, they are joined the way GEOS
   joins them, the geometry library behind Ink/Stitch's shapes. Parts that touch at a point stay apart. A
   hole that touches its outline stays a hole. Each ring starts at its point that comes first in the
   drawing, and parts and holes keep the drawing's order too.
6. **Parts too small to sew.** A part of 3 square CSS pixels or less (0.21 mm²) is too small for a row
   of stitches and is left out. Ink/Stitch leaves it out without a word. StitchCraft says so with
   `SC-W0303` (`REQ-FILL-002`). A fill under 20 square CSS pixels (1.4 mm²) gets `SC-W0304`, as
   Ink/Stitch warns of it. A fill in parts gets `SC-W0307`, since each part is sewn on its own.

The work is charged to the element's budget, one unit for each point, edge bent and grid point tested
against it, pair of edges whose spans along x overlap, half edge, ring compared with a face or an outline,
and point walked to find a ring's bounds or its place among the faces and outlines (`REQ-FILL-004`). Each
ring's bounds are found once. A ring that bounds no face is located only in the faces whose bounds cover
its own, and a hole apart from every outline only in the outlines whose bounds cover its own. Those faces are
looked up by the bounds of groups of 16 that lie near each other, so a ring passes by most faces at once.

The cuts cost the most where a region is shrunk again and again ([offset curves](offset.md#speed)). The
hot points, the corners and the points where edges cross, are kept in a sorted list. For each round they
are also put in a grid of buckets over their bounds, as many each way as the square root of their number.
A segment seeks the cells it passes through among the points of the buckets within a half cell of it,
and the edges that may cross it among those put in the same buckets (`REQ-FILL-006`). A bucket keeps its points
in order of x, and 2 binary searches find the points between a segment's ends along x: only those are tested.
2 edges in a bucket are tested for an exact crossing only when their bounds along y meet. Since M13.30
these searches find the same points with less work: TS-13B, run natively, takes 0.37 G fewer instructions. When the
edges together would fill more than 4 buckets each, the buckets are made larger. The memory used
then grows only as fast as the number of edges. Before M13.23 both searches went through everything within a segment's span along x. The raw
outline of a traced photo's background shrunk by 3.5 mm is some 85,000 short edges that lie many times
over each other, and cutting it took 950 million units of work, more than the budget of 500 million.
An area drawn like it for the requirement's case ran out of work as well. With the buckets that case
takes 21.5 million units, and the photo's background gives the same points as with the budget lifted.
Each edge is worked out once,
however many times the rings draw it. A ring is rebuilt when one of its edges is bent. A round's crossings
join the hot points at once, merged into the sorted list. The arrangement finds each point's number by its
place in that list, and groups the steps the rings take by their lower point. The steps between the same 2
points, either way round, then lie side by side in a group, and are one edge.
From M13.33 the rings are kept as the places of their points in that list while they are bent. The
edges of a round are then sorted by grouping them by their lower place, which costs a step for each
edge where a sort of the points compared each many times. Bending checks an edge again only where it
may now pass a hot point. A new edge, made by bending, may pass any of them. An older one passed none
when it was last checked, so after a round of crossings the search for it covers the cells that round
made hot, if its bounds meet theirs. The points come out the same, for less work charged. The order of the edges round each
point is sorted once, for the faces and for the rings of the parts: the order of those kept is the
order of all with the others left out.
Property tests draw random rings on a grid, and random rings with float coordinates beside near-copies of
themselves, moved or turned by a hair or drawn back, and count how many times they wind round points off
the edges. Such a point lies in the region exactly when the fill rule fills it, unless it lies in a part
left out. Every ring found is simple and turns the right way, and the edges the rings are cut into meet
only at their ends. Drawings of shapes that share corners and edges, written with relative path data as
Inkscape writes them, fill their shapes' area, in 1 part where the shapes share edges.

Regions are combined by the same cuts and faces (`stitchcraft_engine::normalize::region::ops`), as
automatic digitizing combines the shapes of a picture where they meet
([Neighbours](../image-to-embroidery.md#neighbours)). A region's parts never overlap and its outlines turn
clockwise. Its rings then wind -1 times round each point inside it and 0 times round every other point. Of
the faces that the rings of 2 regions bound, the union keeps those some ring winds round and the
intersection those wound -2 times. The difference first reverses the second region's rings, then keeps the
faces wound -1 times. A region grows or shrinks by each part's offset curves, with round corners
(`normalize::offset`), and the parts grown are joined, since they may then overlap. An intersection leaves out
the parts of either region that no part of the other comes near, and a difference those of the second. What a difference takes
away may overlap itself, so its parts aren't joined first.
The parts are taken in groups, each part's bounds within 2⁻²⁰ mm of another's of its group, about 32,000
cells of the grid. The rings of 2 groups then neither meet nor bend each other's edges, and their points
are numbered in the same order with the others there or not. So each group's faces, rings and parts come
out the same, and a group whose faces the operation keeps none of can be left out. Growing a region for
its intersection with another (`buffered_near`) grows only the groups whose bounds, grown by the
distance, come within 2⁻²⁰ mm of the other's. A region clipped to a window (`windowed`) keeps the parts within
it whole, leaves out those beyond it and clips those across its edge ring by ring. The neighbours' overlaps
combine regions so, and there a cut edge can round a cell apart
([the overlaps' work](../image-to-embroidery.md#the-overlaps-work)).

## Tatami fill

Parallel rows of running stitches across the region, with the needle points of neighbouring rows offset
so they never line up into visible furrows. Most fills in most designs are tatami. Each step below sews
as Ink/Stitch sews, on StitchCraft's region, unless it says where it differs. The roadmap's M5 steps
build them in this order.

**Parameters:** `angle`, `row_spacing_mm`, `end_row_spacing_mm`, `max_stitch_length_mm`, `staggers`,
`skip_last`, `underpath`, `running_stitch_length_mm`, `running_stitch_tolerance_mm`, `gap_fill_rows`,
`pull_compensation_mm`, `pull_compensation_percent`, `expand_mm`, `random_seed`,
`enable_random_stitch_length`, `random_stitch_length_jitter_percent`; underlay: `fill_underlay`,
`fill_underlay_angle`, `fill_underlay_row_spacing_mm`, `fill_underlay_max_stitch_length_mm`,
`fill_underlay_inset_mm`, `fill_underlay_skip_last`, `underlay_underpath`.

### 1. Rows

Rows are laid across each part of the region on its own (`stitchcraft_engine::generators::tatami::rows`,
since M5.2). They run at `angle`, counter-clockwise from horizontal on screen: at 0° left to right, at
90° up the screen. Measured across them from the design's origin, the first row of a part lies the
largest whole number of `row_spacing_mm` from the origin that does not pass the part, and the rows follow
it `row_spacing_mm` apart up to the part's far side, with none on it (`REQ-FILL-TAT-002`). Fills side by
side at the same angle and spacing then share their rows. Angles of whole right angles are exact, so rows
at 0° or 90° run exactly along the drawing's axes. The nth row lies n spacings past the first, multiplied
out, since a spacing such as 0.1 mm rounds in binary, and added up row by row its rounding grew into a
row on the far side.

With `end_row_spacing_mm`, each step to the next row is the row spacing plus the difference to the end
spacing times the distance from the first row over the part's height. The spacing then reaches the end
spacing a part's height from the first row. Ink/Stitch carries the change on beyond that. Over a part
only a few rows tall, a shrinking spacing then turns so small that the rows pile up short of the far side
without end. StitchCraft keeps the end spacing from there on (`DEV-FILL-003`).

A row's *segments* are the stretches of it in the part, its outline included, split at every point where
the row meets the outline (`REQ-FILL-TAT-010`). Those are the points where it crosses the outline or the
outline touches it from inside, and both ends of a stretch where it runs along the outline. A row along
an edge is then a segment of its own, and a row that only touches the part at a point has none. This is
how GEOS, the library behind Ink/Stitch's shapes, cuts a line with a polygon. Its answers for 2,511 rows
across 406 random polygons of grid squares and half squares, 98 of them with holes, are recorded and
checked (`conformance/fixtures/geometry/shapely-rows.txt`).
Which stretches lie inside is decided by counting the edges that cross the row, each over its height
from its lower end up to but not including its upper end.

A side drawn on a row lies a hair off it by the time it is cut: the region puts its corners on a grid
2.9e-11 mm wide, and the row's place rounds. So a point of the outline within 1e-9 mm of a row lies on
it, and a row within 1e-9 mm of a part's far side lies on that side, and is left out. A part's first and
last rows, and the segments of a row drawn along a side, then don't depend on the rounding. Ink/Stitch's
do (`DEV-FILL-012`).

The top rows alone, laid over each part grown by `expand_mm` as the fill grows it, are what a preview
shows of a fill too costly to sew within the preview's budget (`generate::rows`, since M6.3). Laying
them costs a small part of sewing the fill, since no needle point is placed and no route is searched. A
28 mm square takes 626 units of the engine's work for its rows, and 62,532 to sew.

### 2. Needle points along a row

A row's needle points lie on a grid along it, as Ink/Stitch places them
(`stitchcraft_engine::generators::tatami::stitches`, since M5.3). The grid's points are the longest
stitch apart, `max_stitch_length_mm`. A fill always has one: 4 mm when it is not set or left empty, and
0.1 mm, with `SC-W0102`, when it is 0 or less, as in Ink/Stitch. One shorter than twice the shortest
stitch is raised to that, with `SC-W0402`, as a running stitch's length is, and so is the underlay's: rows
stitched shorter would sew stitches the plan merges. Ink/Stitch stitches them as set. Measured along the rows from
the design's origin, they lie at whole numbers of stitches plus the row's offset (`REQ-FILL-TAT-003`). A
row's number is how far across the rows it lies from the origin, over `row_spacing_mm`, rounded to the
nearest whole number, halves to the even one. Its offset is the fractional part of that number over
`staggers`, times the longest stitch. Each row's points then lie a `staggers`-th of a stitch along from the row
before's and come back after `staggers` rows, so neighbouring rows never line them up into furrows. A
fraction of a stagger draws diagonals that show less. A negative `staggers` staggers the rows the other
way, and 0 counts as 1, which lines every row's points up, as in Ink/Stitch. Fills side by side at the
same angle share the grid, as they share their rows.

A segment is sewn from one end to the other, as routing decides. It takes its start, then every
grid point past the start and before the end, and then its end, unless `skip_last` is on or the last
point lies within 0.1 mm of it. A start on the grid is sewn once. Sewn the other way, a segment takes the
same grid points.

With `clear_row_ends`, StitchCraft's own switch, off by default, each top row is sewn as without it, its
turns kept, and then the needle points nearer the row's first or last point than a quarter of the longest
stitch, and at most 0.5 mm, are left out (`REQ-FILL-TAT-024`). Ink/Stitch takes every grid point past the
start, so a point can lie a few hundredths of a millimetre inside an end, where its needle hole crowds the
end's. The first and the last point stay where the turns put them. The row ends where it ends without the
switch. A first or last stitch that is then longer than the longest stitch is split into the fewest equal parts
no longer than it. The grid, its stagger, the underlay and the travel are as without the switch. Automatic digitizing turns the switch on for its pieces sewn as rows
([a row's needle points keep clear of its ends](../image-to-embroidery.md#a-rows-needle-points-keep-clear-of-its-ends)).

With `rows_order` `sections`, StitchCraft's own, the rows are sewn in sections in place of the route
(`REQ-FILL-TAT-025`, `generators::tatami::sew::sections`), as C, the other open digitizer, sews a fill. Taken
in order across, a row's segment continues a section when it overlaps exactly one segment of the row before,
the last of an open section, which overlaps no other. Each section is sewn back and forth from one of its 4
corners, and the nearest section whose way in crosses the fewest rows already sewn comes next. The way
between 2 sections is the straight way kept inside, a way along the ring, or a way over a grid of the fill
that keeps off the rows already sewn: the one that crosses the fewest of them beyond 4, then the shortest.
From a needle the run comes in at the place of the outline nearest it and goes to its first section under the rows
to come. Toward an end point every order is tried for up to 7 sections, and the last ends within 0.3 mm as near it as
any can. A grid point within the shortest stitch of a row's end is left out, and the row sewn to its end, before
the turns are kept: the turn rule took the 2 for a turn and pushed the end out along the row, which left every fourth
row of a straight stem 0.12 mm proud of its edge. Where a section ends within the shortest stitch of where the next
one starts, the 2 points move apart to it, so that the next section's first row keeps its start. Lettering sews a letter's pieces so from one letter to the next
([letters sewn onward](../fonts.md#letters-sewn-onward)).

With `enable_random_stitch_length`, random lengths take the grid's place. The point nearest the start
lies a random share of the longest stitch past it, and each next one a stitch on, longer or shorter by up to
`random_stitch_length_jitter_percent` of it, while they lie before the end. The draws come from the
element's generator, seeded with `random_seed`, in the order the segments are sewn. Ink/Stitch seeds a
generator for each segment, and its random values differ (`DEV-FILL-004`).

### 3. Routing: every segment once

Each part's segments are sewn once each, in the order Ink/Stitch routes them
(`stitchcraft_engine::generators::tatami::route`, since M5.4, `REQ-FILL-TAT-001`).

1. **Order.** The segments are taken row by row, across the rows, and within a row by how far their start
   lies from the corner of the part's bounding box where x and y are least. Each runs along its row.
2. **Graph.** Each segment is an edge between its 2 ends, and the ends are nodes. A node belongs to the
   ring nearest it, or to the outline when a hole is as near. Its place is its distance along that ring
   from the ring's start. Along each ring an edge joins each node to the next, and every other one of those
   stretches, from the first, gets a second edge. A node then meets its row and 3 stretches of ring, an
   even number of edges. Ink/Stitch's graph knows an edge between 2 nodes by its kind, so a ring of 2
   nodes doubles only one of its 2 stretches. This graph does the same.
3. **Start and end.** The fill starts at the point of its rings nearest the needle and ends at the point
   nearest its next stitch, which its end position or else the next element's shape gives (section 5). Each of the 2 points gets a
   node, which splits the stretch of that ring whose chord passes nearest it. Then the node nearest the
   needle is where the fill starts, and the one nearest the next stitch where it ends. Without a needle
   the fill starts at its first segment's start, and without a next element it ends where it starts. Only
   rings that rows reach are looked at. Ink/Stitch joins an unreached ring with straight lines, which it
   sews as rows (`DEV-FILL-006`).
4. **Even degrees.** A row through a corner of the outline, or one along it, shares a node with the row
   beside it, and some nodes then meet an odd number of edges. Ink/Stitch adds paths between such nodes
   that may run along rows, and sews those rows a second time. StitchCraft pairs the odd nodes so that the
   needle's way between pairs is shortest in all and joins each pair with an edge. Up to 16 nodes every
   pairing is weighed, and past that each node pairs with the nearest left, its ways to the others found
   only as it pairs: memory then grows with the nodes, not with their pairs. No row is sewn twice
   (`DEV-FILL-006`). A pairing edge stands for the way between its 2 nodes that Ink/Stitch's paths double:
   one edge where a row or a stretch of ring joins the 2, and several otherwise. Travel along it is never a
   handover between neighbouring rows for `skip_last`, and it ends a stretch for gap-fill rows only where it
   stands for several.
5. **Walk.** Ink/Stitch walks a copy of the graph, which its graph library makes by adding the edges
   again, node by node in the order the nodes came, each node's edges in its own order. So in the copy a
   node lists first its neighbours that came before it, in the order they came, and then the others,
   itself included, in its own order. The walk starts at the end node. At each node it takes the node's
   row if one is left, and otherwise the node's first edge left. A node lists its edges neighbour by
   neighbour, each neighbour's in the order they came. A neighbour whose last edge is taken drops out of
   the list. When the walk reaches a node with no edge left it steps back, and the edges, in the order it
   steps back over them, are the route. The route comes back to the end node, and before it the needle
   runs from the fill's start to that node. The running stitches between rows then mostly come just
   before the rows beside them, which cover them, and the rows go back and forth like a mown lawn.
6. **Between rows.** Steps between rows in a row are one stretch, from where the last row ended to where
   the next starts. The needle travels it under the rows (section 4), or with `underpath` off along the
   ring between 2 points of one ring, the shorter way round, and between 2 rings the shortest way along
   rings and rows (`DEV-FILL-006`). Ink/Stitch's needle takes the way round with fewer nodes of its
   graph, a node every CSS pixel along the outline's sides, which is about the shorter way but not always
   (`DEV-FILL-011`). It sews running stitches of the first `running_stitch_length_mm`, at least twice the
   shortest stitch, within `running_stitch_tolerance_mm`. Ink/Stitch reads a fill's value as one number,
   and sews a value of several in its default, 2.5 mm (`DEV-SAT-005`). The first running stitch would sew
   the row's end again, so it is left out. With `skip_last` the row's end is not sewn, and the first
   running stitch stays unless the next row starts beside it.
7. **The shortest stitch.** Rows the row spacing apart start and end nearer each other than the shortest
   stitch a machine sews well, and a row's first grid point can lie just past its start. A needle point
   nearer the one before it than the shortest stitch is left out, as Ink/Stitch leaves out points nearer
   than its own shortest stitch. A part's last point stays, and the points before it that are too near it
   go instead, unless that would bring it within the shortest stitch of the part's first: then it goes
   itself. This is finalize's rule, applied in the generator. Where the rows lie nearer each other than the
   machine's shortest stitch and meet an edge square on, each row hands over to the next in a stitch too
   short to sew, so the next row's first needle point is left out (`DEV-FIN-001`). The thread then runs
   from the row's end to the next row's second needle point, and a sliver at each row's start shows. On
   the Brother, whose shortest stitch is 0.3 mm, a bar 5 mm wide at Ink/Stitch's default of 0.25 mm is
   97 % covered, and at 0.3 mm or more it is covered to its edges (`REQ-FILL-TAT-004`). Ink/Stitch's
   shortest stitch, 0.1 mm by default, keeps the handover. Along an edge at a slant to the rows, their
   ends lie farther apart: the spacing over the sine of the angle between edge and rows, 0.35 mm at 45°
   for rows 0.25 mm apart, which the Brother sews.

   `turn_stitches`, StitchCraft's own switch, keeps the handover on such a machine (`REQ-FILL-TAT-014`),
   and a guided fill's lines read it too ([guided fill](guided.md#sewing-the-lines)).
   A turn is a stitch shorter than the shortest stitch between 2 stitches that run opposite ways. Its 2
   needle points move apart along the edge, each by half of the length the turn lacks, and the turn is
   then as long as the shortest stitch: 0.3 mm for rows 0.25 mm apart, each point 0.025 mm off its row.
   A row's last needle point nearer the turn than the shortest stitch is left out for it. The switch is
   off by default, so a fill with settings sews as before. Automatic digitizing turns it on for its
   fills, whose edges must cover ([covering the fabric](../image-to-embroidery.md#covering-the-fabric)).

The route follows Ink/Stitch's from the same graph. StitchCraft's rings start where the drawing starts
them, and Ink/Stitch's where GEOS's overlay starts them, so which stretches are doubled, and with them the
route, can differ (`DEV-FILL-005`).

### 4. Travel under the rows

With `underpath`, on by default, the needle runs between rows inside the part, under the rows sewn
after it, which cover it, as Ink/Stitch's does (`stitchcraft_engine::generators::tatami::underpath`,
since M5.5, `REQ-FILL-TAT-005`).

1. **Lines.** 3 gratings of lines cross the part, laid as rows are (section 1). 2 of them lie at 45° to
   the rows, one either way, their lines 2 mm apart, and the third square to the rows, its lines √2 mm
   apart. A part smaller than 10,000 square CSS pixels (700 mm²) has less room, and its lines lie half as
   far apart. The square lines pass through the crossings of the others, so the 3 make one network. Its
   nodes are the crossings, the lines' ends on the rings and the route's nodes, and along each ring an
   edge joins each node to the next. A crossing within 0.005 px of a node already found is that node.
   Where either 45° grating misses the part, the needle runs as with `underpath` off. Ink/Stitch smooths
   that way as it smooths a way under the rows, step 4, and StitchCraft keeps to the rings
   (`DEV-FILL-013`).
2. **Costs.** A piece of line costs its length in CSS pixels over its distance from the part's rings,
   simplified within 0.5 mm, plus a tenth of a pixel. A stretch of ring costs 3 times the straight line
   between its ends. Travel then keeps to the middle of the part, away from its edges.
3. **Sewn rows close lines.** Once a row is sewn, the pieces of line that cross it close, and no later
   travel follows them over it.
4. **The way.** The needle takes the cheapest way. The way is cut into points 10 px apart within 4 px of
   it, the corners of the points after its start are cut 5 times, a quarter of the way along each side
   from each end, and its own ends go back at either end: it leaves its start straight and curves from
   there. Then it is kept inside the part. Where it leaves the part or runs along a ring, the ring takes
   its place, the shorter way round, from where it leaves to where it comes back: the hole it leaves into,
   or else the outline. It is sewn in running stitches as in section 3.
5. **A hole between the lines.** Where no line joins the 2 points, as for a hole small enough to lie
   between the lines, the needle runs along the rings and rows, as with `underpath` off. Ink/Stitch goes
   straight there, but it travels between 2 rings only from the fill's start to its end, before any row
   is sewn. StitchCraft also travels between rings to pair nodes (`DEV-FILL-006`), after rows are sewn,
   which a straight way would cross.
6. **A needle inside the part.** The fill starts at the node of the network nearest the needle (since
   M5.7). For a needle on the rings or outside the part, that is the route's start. For one inside, as
   after an inset underlay, it is a node inside, and the needle travels the cheapest way from there to the
   route's start, or on to the end of the route's first stretch of travel, as Ink/Stitch's does.

Equally cheap ways, the simplified rings and the points a way is cut into follow StitchCraft's own rules,
so the way can differ from Ink/Stitch's in its details (`DEV-FILL-007`).

Travel asks the rings where a point lies on them, how far a line lies from them, and where a stitch meets
them or lies inside. Each question looks only at the ring sides near its point, line or stitch, filed in a
grid of square cells about as many as the sides, and gets the answer a look at every side would give
(`REQ-FILL-TAT-013`).

### 5. Parts

A region in parts sews them one at a time, as Ink/Stitch sews them (`REQ-FILL-TAT-008`, since M5.4).
The part nearest the needle goes first, a part the needle is in being 0 away. With no needle, the part
with the least x goes first. Ink/Stitch sorts the parts with a stable sort. GEOS's repair gave the parts
of 400 of 400 random fills tied at their least x in order of their point of least x, and of least y
among the points level with it (shapely 2.2.0, GEOS 3.14.1). Parts that tie go in that order here too.
Each part ends at its point nearest the next part. The last ends at the point of the fill nearest its
next stitch. That is the next element's first stitch when it lies in the fill. Of a satin column's
rails, the start of the first that lies in the fill is the next stitch, and of a fill's parts, the first
outline's start that does. Failing those, for a fill after a fill, it is the first start of this fill's
outlines that lies in the next, and otherwise the fill's point nearest the next element. Ink/Stitch's
geometry library finds it so ([satin](satin.md#start-and-end)).
A start position is the needle the parts are ordered by, and the first part starts nearest it. Each part
after starts nearest where the part before ended, as without one, where Ink/Stitch starts each part
nearest its start command (`DEV-FILL-023`). An end position is the last part's next stitch
(`REQ-GEN-001`).
Each part is a group of its own, which assembly joins to the next as it joins any 2 groups:
straight on within the collapse length, and otherwise with a jump and the ties and trims the element's
settings give. `SC-W0307` says the fill is in parts.

### 6. Underlay

Before its top rows, each part sews its underlay, on by default (`REQ-FILL-TAT-011`, since M5.6). The
underlay is a layer of rows for each angle in `fill_underlay_angle`, in the order given, or with none set
one at `angle + 90°`, square to the top rows. A layer's rows lie evenly `fill_underlay_row_spacing_mm`
apart (default: 3 times the row spacing), with no end spacing. Their needle points lie on the stagger
grid with the fill's `staggers`, `fill_underlay_max_stitch_length_mm` apart (default: the fill's longest
stitch), never at random lengths. `fill_underlay_skip_last` and `underlay_underpath` take the place of
`skip_last` and `underpath`.

Each layer is routed as the top rows are (sections 3 and 4). It starts at the point of the part's rings
nearest the needle and ends there, as Ink/Stitch routes a fill with nothing to end near. The next layer,
and then the top rows, start where it ended, so a part is still one run. A layer with no row is sewn round
the part's outline from its start, as the top rows are (section 8), and `SC-I0308` says so. The needle
goes on to that start as Ink/Stitch's stitch plan joins a layer to the next one: straight on within the
element's jump length, and farther with a jump. The generator makes that join itself, because Ink/Stitch
never forces locks after a layer of underlay, where assembly would after any group of an element with
`force_lock_stitches`.

From M10.15 a fill in a run of `underlays_first` sews the underlay of every part before any top rows. Its
underlay and its top rows each start and end by their own neighbours
([engine pipeline](../engine-pipeline.md#underlays-first)). Its underlay takes the parts nearest the needle
first, from its start position when it has one. Each of a part's layers then ends nearest the next part,
and the last part's nearest what the next layer offers, where the top rows would end
(`tatami::sew::underlay_sewn`). Its top is the fill sewn without its underlay, which ends at its end
position when it has one. Every fill method with this underlay sews it so, and a cross stitch fill, which
has none, is sewn whole in the second pass.

The underlay is sewn on the part shrunk by `fill_underlay_inset_mm`, and the top rows on the part grown by
`expand_mm`, or shrunk where it is negative (`REQ-FILL-TAT-012`, since M5.7). A part is grown or shrunk
as GEOS buffers a polygon, which Ink/Stitch calls, with round corners of 16 segments to a quarter circle
(`stitchcraft_engine::normalize::offset`). Each ring is offset, the offsets are cut where they cross, and
the faces they wind round clockwise at least once are the area. Before offsetting, GEOS leaves out a ring
that shrinking wears away. After, it leaves out a small ring's offset that has turned inside out. The
engine follows both rules. The polygons agree with shapely's within a nanometre for 330 random polygons,
some at the edges of both rules (`conformance/oracle/buffer.py`).

Shrinking can cut a part into pieces. Each piece is sewn on its own, in order of its point of least x, and
of least y among pieces level with each other: a run of pieces, each with its least x within a nanometre
of the one before. That is GEOS's order in all but a few cases, where GEOS orders
pieces with a sliver among them, or pieces level at their least x, as it walks its graph (`DEV-FILL-008`).
Every layer of the underlay is sewn on one piece before the next, each starting nearest the needle. Each
piece's top rows start nearest the needle too, after the piece before, and end nearest the next part or
element. Ink/Stitch starts every piece's top rows nearest where the needle was before the first
(`DEV-FILL-008`). Ink/Stitch sews each piece's top rows as a group of its own. With
`force_lock_stitches`, so does StitchCraft: assembly ties each off and jumps to the next, however near. Where shrinking wears a part away entirely, the part itself is sewn, as in Ink/Stitch,
and `SC-W0310` (inset) or `SC-W0309` (expand) says so, as Ink/Stitch warns. Ink/Stitch also warns of an
inset that wears a part away when the fill has no underlay to inset, and StitchCraft does not.

### 7. Pull compensation and gap-fill rows

The thread pulls a row in at its ends. Each top row's segment is lengthened at both ends by
`pull_compensation_mm` plus `pull_compensation_percent` of its length (`REQ-FILL-TAT-006`, since M5.8).
The first value applies at the end the rows start from at the fill's angle. A second value, if given,
applies at the other end. Where 2 segments of a row meet end to end, because the row only touches the
outline there from inside or runs along it (section 1), the row goes on in the part. Both segments end at
that point as they are, so the row is sewn once through it, as through Ink/Stitch's rebuilt part, where the
row is one segment. Ink/Stitch moves a satin's stitches with the same function, and the two settings are declared once
for both (`stitchcraft_engine::generators::pull`). A fill reads a value below 0 as 0, as Ink/Stitch does,
and `SC-W0312` says so. The route is planned on the part as drawn. The needle's ways keep their course,
but each starts where the row before it ends and ends where the next row starts, both lengthened.
Underlay is not compensated, as in Ink/Stitch.

Ink/Stitch rebuilds the part round the lengthened rows, each widened by half the row spacing with round
ends, and smooths the outline. Its rows then reach up to half a row spacing further, and it fills holes
smaller than a row spacing squared and holes the widened rows close over. Where the widened rows form
separate pieces, it keeps only the largest. StitchCraft keeps the part's holes, gaps and pieces, which the designer drew
(`DEV-FILL-009`).

Where the route leaves a stretch of more than 3 rows for another, the fabric can open a gap along its
last row before the rows past it are sewn. There, `gap_fill_rows`, rounded up to an even number, sews
that many more rows past the last one, back and forth, and comes back to where it ended
(`REQ-FILL-TAT-007`, since M5.8). A stretch's rows are counted as Ink/Stitch counts them: the rows
reached by travel. The route's first row is one of them, because Ink/Stitch's route always starts with
travel, of no length where it starts on that row. Ink/Stitch's gap fill ends a stretch where the walk
goes from one row to the next by more than one edge once the loops between them are taken out, and so does
this one. An edge that comes back to a node where an earlier one of those edges ended takes out the edges
since, and itself, but a loop back to the row it left stays. So travel out and back before a handover to the
row beside ends a stretch, and so does a pairing edge that stands for a way of several. The extra rows go
on the way the stretch went, away from the last row sewn before the last one in another row. A last row
sewn on through a joint is 2 segments of one row, and the way comes from the row before them, as
Ink/Stitch takes it from the row the needle left for that row. Each extra row is the next row of the
grid, the stretch of its segment beside the extra row before it, or the last row for the first,
lengthened as the rows are. The extra rows are one strip, stop at the part's edge, and stop where the part
ends. The hop from each to the next, and the way back, are kept inside the part as travel is. Ink/Stitch
repeats the last row a spacing further each time, and a repeat can run outside the part (`DEV-FILL-010`).
Underlay has no gap-fill rows.

### A run round the edge

With `edge_run`, StitchCraft's own switch, off by default, each part sews a running stitch round its edge after its rows
(`REQ-FILL-TAT-027`, `generators::tatami::sew::edge_run`). The ends of rows are a staircase, and the run draws them as a
line. It starts where the rows end and goes round every ring once. A ring hangs on the one that comes nearest it. The run crosses
to it where the 2 come nearest, goes round it and comes back. At the end it goes on to where the part is to end. Automatic
digitizing turns it on for bold letters and for areas of several parts
([the sewn edge](../image-to-embroidery.md#the-sewn-edge)).

A letter in strokes 1.8 mm wide, without the run and with it:

<!-- shot: edge-run -->
| the rows alone | a run round the edge, the default |
|:-:|:-:|
| ![The letter N in dark red, 10 mm high in strokes 1.8 mm wide, sewn as level rows. On the left the rows end on steps all along the slant. On the right a line of thread runs round the letter, and the slant is smooth., the rows alone](../../images/generated/edge-run-1.png) | ![The letter N in dark red, 10 mm high in strokes 1.8 mm wide, sewn as level rows. On the left the rows end on steps all along the slant. On the right a line of thread runs round the letter, and the slant is smooth., a run round the edge, the default](../../images/generated/edge-run-2.png) |
<!-- /shot -->

### 8. No rows

A part thinner than the row spacing has no row. It is sewn as a running stitch round its outline, from
the outline's start, as Ink/Stitch sews it, and `SC-W0305` says so (since M5.4). A layer of underlay with
no row is sewn so too, and `SC-I0308` says so (since M5.6). Where the fill rule leaves every face empty,
the fill sews nothing, and `SC-W0303` says so.

### 9. The fill's work

A test sheet's export runs inside VectorCraft, which allows it 10 billion instructions and 4,000 more for
each byte of the document ([an export that finishes](../vectorcraft-integration.md#an-export-that-finishes)).
The compatibility gate fails a sheet whose export takes more than 85 % of that (`REQ-VC-015`). On main
`0c1ed6d3` TS-13A took 83.5 %, and its fills' stitches are 55 % of its work. Counted natively by callgrind in
the `profiling` build at opt-level 2, TS-13A's fills spend it so, in millions of instructions:

| Work of TS-13A's fills | Millions | Share of the run |
|---|---:|---:|
| The lines under the rows (section 4), with their crossings and their costs from the rings, and the rows that close each | 398 | 18.5 % |
| Keeping each way inside its part (section 4, step 4) | 275 | 12.8 % |
| The route (section 3) | 141 | 6.5 % |
| The running stitches along each way | 113 | 5.3 % |
| The rows, the needle points, smoothing and searching the lines | 270 | 12.4 % |
| **The fills' stitches** | **1,197** | **55.5 %** |

The costs from the rings measure 672,920 distances for 43,040 lines, most of them to sides that can't be
the nearest. Keeping the ways inside places 59,472 middles of stitches, most of them far from any ring. 4
rules make the same stitches with less work, and the machine files stay the same byte for byte
(`REQ-FILL-TAT-023`).

1. **The nearest side measures fewer sides** (`REQ-FILL-TAT-020`). The question for the side nearest a
   point or a line looks at the sides filed near it. A side whose box lies farther from the line's box
   than the nearest side found so far is passed over, its distance not worked out. A line's distance from
   a side is never less than the distance between their boxes, so such a side is never the nearest. A
   margin of a millionth of a millionth of the distance covers the rounding of both. The question charges
   the work it charged before.
2. **A ray to the nearer edge** (`REQ-FILL-TAT-021`). Whether a point lies in the part is decided by the
   sides a ray from it crosses. The ray runs left if the point's row of cells has fewer cells left of
   it than right of it, and right otherwise. A ray either way crosses a ring as often, counted by parity,
   and a side through the point lies on both rays.
3. **A clear stitch after a clear stitch** (`REQ-FILL-TAT-022`). Keeping a way inside its part asks, for
   each stitch, at which points it meets the rings, and whether the middle of each piece lies in the part.
   A stitch is clear if its box meets no ring side's box and its middle lies in its box. A clear stitch
   after a clear stitch lies on the same side of the rings as the one before, in the part or out of it.
   The way between the 2 middles stays in the 2 boxes, which no ring side's box meets, so its middle is
   not looked up. Each piece of the way is kept without a list of its own.
4. **Lists in one piece** (`REQ-FILL-TAT-023`). The lines under the rows keep each node's edges, and each
   row's edges that sewing it closes, as one list for all, each node's or row's part of it in the order
   its edges came. The cheapest way and its ties stay as they were.

Counted exactly in VectorCraft v0.24.1's host on 2026-11-29 (M13.72), each export's share of its budget:
each rule alone as a prototype, and the 4 rules as built:

| Export | Main | Rule 1 | Rule 2 | Rule 3 | Rule 4 | Built |
|---|---:|---:|---:|---:|---:|---:|
| TS-13A | 83.5 % | 79.8 % | 82.6 % | 78.5 % | 82.3 % | 73.4 % |
| TS-13B | 72.4 % | 71.6 % | 72.1 % | 69.2 % | 71.6 % | 67.6 % |
| TS-13C | 75.9 % | 74.6 % | 75.7 % | 74.6 % | 75.4 % | 72.9 % |
| TS-13D | 65.5 % | 63.5 % | 64.5 % | 61.2 % | 64.8 % | 58.3 % |
| TS-13E | 45.6 % | 44.1 % | 45.2 % | 44.1 % | 45.3 % | 42.1 % |
| TS-13F | 30.6 % | 30.5 % | 30.7 % | 29.0 % | 29.5 % | 27.8 % |
| The pear | 73.3 % | 72.1 % | 72.9 % | 72.2 % | 73.1 % | 70.5 % |
| Dog on turf, 6 threads | 484.9 % | 482.0 % | 483.7 % | 481.4 % | 484.5 % | 477.8 % |

Rule 3's column has its pieces held without lists, and the last column has the perf job's split of
`REQ-AUTO-212` too. As built, TS-13A's export takes 7,782 million instructions, 12.1 % less than on main.
The other sheets the gate exports take 14 to 21 % less where they have fills, TS-07, TS-08, TS-09 and
TS-11B, and the rest change by under 0.1 %. The 19 exports' machine files are the same byte for byte, as
are the 31 golden files and the machine files of 54 other drawings and documents.

Rules 1 and 4 charge the work they charged before. Rules 2 and 3 charge less, a unit for each cell and
side they look at. Snapping the lines' crossings without a list for each cell of
the snap's grid was tried too, and took 0.1 % off TS-13A, too little to keep.

**What VectorCraft counts.** VectorCraft runs a plug-in in wasmi, an interpreter of WebAssembly, and
counts its fuel: about one unit for each instruction wasmi runs, and one for every 64 bytes a bulk copy
or fill moves. A sheet's export takes about 4.1 times its native count, and the ratio differs from one
kind of work to another. An allocation costs more there, against the rest of the work. Holding rule 3's pieces
without lists took 2.8 % off TS-13A's export and 1.6 % off its native run. The module
copies and fills memory with WebAssembly's bulk instructions, a unit for each 64 bytes, so a saving in
`memcpy` and `memset` shows less there. So a change to the work is judged by VectorCraft's count, and
the build measures it so.

**The gate's count.** The gate finds the least budget the export finishes within by halving from 2^36,
and stops within a hundredth. So its count is a multiple of the largest power of 2 under a hundredth of
it, and lies up to that step above the export's work. For TS-13A the step is 2^26, 67.1 million
instructions, 0.63 % of the budget. The gate fails above 9,017.6 million, so the largest count it passes
is 134 steps, 8,992.6 million. A saving of less than a step can show as nothing or as a whole step, and
is judged from an exact count.

### Properties (conformance)

| Requirement | Property |
|---|---|
| `REQ-FILL-TAT-001` | Every row segment is covered exactly once by top stitches |
| `REQ-FILL-TAT-002` | Measured row spacing equals the parameter (± 2 %), or follows the start→end gradient |
| `REQ-FILL-TAT-003` | Needle points follow the stagger grid: a row's points lie a `staggers`-th of the longest stitch along from the row before's, and no 2 neighbouring rows line them up. A segment ends at its end unless `skip_last` is on or its last point lies within 0.1 mm of it |
| `REQ-FILL-TAT-004` | Coverage (`stitchcraft_testkit::metrics`): rasterized at 0.05 mm with 0.4 mm thread width, ≥ 98 % of the region is covered at spacings from the machine's shortest stitch to 0.4 mm, since M5.9 |
| `REQ-FILL-TAT-005` | With `underpath`, travel takes the cheapest way along the lines under the rows not sewn yet, and its way lies inside the region (± 0.05 mm) |
| `REQ-FILL-TAT-006` | Each top row extends past its segment's ends by the compensation; the part keeps its holes and pieces |
| `REQ-FILL-TAT-007` | Gap-fill rows follow a stretch of more than 3 rows, which ends where Ink/Stitch's gap fill ends one; all rows, gap-fill rows included, and the stitches between them lie inside the part within its compensation |
| `REQ-FILL-TAT-008` | A region in parts sews each part on its own, nearest the needle first, each ending nearest the next part, the last nearest the next element |
| `REQ-FILL-TAT-009` | A 130 × 180 mm rectangle at 0.4 mm, the reference hoop's whole field, plans within the NFR-PERF-1 budget, guarded by `cargo xtask perf` since M5.9 |
| `REQ-FILL-TAT-011` | Before its top rows a part sews a layer of underlay for every angle, which starts and ends at its point nearest the needle, where the top rows then start |
| `REQ-FILL-TAT-012` | The underlay covers the part shrunk by its inset and the top rows the part grown by `expand_mm`, as shapely buffers it, within a nanometre |
| `REQ-FILL-TAT-013` | Questions about the rings look only at their sides near each point, line and stitch, and answer as a look at every side would: a 70 mm square with 14 × 14 round holes and a 120 × 60 mm background with 60 detailed holes plan within a tenth of the default work budget |
| `REQ-FILL-TAT-014` | With `turn_stitches`, a turn between 2 rows closer together than the shortest stitch stays a stitch that long, and every row of a rectangle has a needle point on both sides |
| `REQ-FILL-TAT-024` | With `clear_row_ends`, every needle point between a row's first and last lies a quarter of the longest stitch or 0.5 mm from both, the row's first and last point are where they are without it, and every end stitch is at most the longest stitch |
| `REQ-FILL-TAT-025` | With `rows_order` `sections`, every row is sewn once in one run, in sections, and no needle point lies farther outside the fill than the route's by more than 0.1 mm |
| `REQ-FILL-TAT-027` | With `edge_run`, each part sews a run round its edge after its rows, every ring once, and starts and ends where it did without |
| `REQ-FILL-TAT-020` | The side nearest a point or a line measures only the sides whose box lies within the nearest found so far, answers as a look at every side does and charges the same work |
| `REQ-FILL-TAT-021` | Whether a point lies in a part is decided by a ray to the nearer edge of the cells its row is filed in |
| `REQ-FILL-TAT-022` | A clear stitch after a clear stitch takes its place in the part from the stitch before, and travel kept inside its part is the way it was |
| `REQ-FILL-TAT-023` | The lines under the rows keep their edges in one list each, and every machine file stays the same byte for byte, with TS-13A's export at most 76 % of VectorCraft's budget |

Machine checkpoint MC-4 sews a density ladder, an angle set and a fill-with-outline registration test
to tune pull compensation ([machine testing](../../plan/machine-testing.md)).

## Contour fill

Rings that follow the region's outline inward, like growth rings (P2, M7.7), as Ink/Stitch sews its contour
fill (read at `d59c9ab`, the commit the differential pins, and at `6555892`, a commit outside the pin's history,
so `REQ-FILL-CON-008`'s differential checks the description against the pinned Ink/Stitch). Each part of the region is
filled on its own, with `row_spacing_mm` between its rings, d below.

### Rings

The rings come in levels. Level 0 is the part's outline and its holes, as drawn. Each level after it comes
from the one before, in 3 steps.

1. The outline ring is shrunk by d, without its holes.
2. Each hole ring is grown by d, and the outer edge of its growth is kept. A hole whose growth
   closes on itself loses what it encloses, which gets no more rings. The arms of a C-shaped hole meet
   that way.
3. The grown holes are joined and taken from the shrunk outline. What is left falls into pieces, each an
   outline with its holes, and the pieces make the next level.

Shrinking and growing are GEOS's buffer ([offset curves](offset.md#buffers-a-fills-part-grown-or-shrunk)),
with the corners `join_style` gives. Round corners, `0` and the default, have 8 segments to a quarter
circle. Mitred corners, `1`, have a limit of 10 times the distance, and bevelled corners, `2`, are cut
straight across. An outline shrinks with joins at its inward corners only, and a hole grows with them at
its outward corners. With mitred corners, a ring lies
farther than d from the one before at a joined corner: √2 d at a right angle. Each ring is simplified
within 0.01 CSS pixel. A piece smaller than 0.1 square CSS pixel, 0.007 mm², is dropped with its holes. The
levels end when nothing is left.

Ink/Stitch repairs the grown holes as a set of polygons, which keeps what 2 overlapping growths share as
an island of material: a small ring of its own, where a spiral can end. StitchCraft joins them
(`DEV-FILL-015`).

The rings make a tree. An outline ring's children are the outline rings shrunk from it, several where the
part narrows and parts in two. A hole works the other way: the ring grown from a hole is the parent of
the ring it grew from. A hole's largest ring hangs under the outline ring of the level where its growth
met the outline, or where nothing was left. So the tree runs from the part's outline in to its middles, and
out again to each hole. With `clockwise` on, the default, every ring runs clockwise as the drawing shows
it (y down), and the other way with it off.

### Inner to outer

`contour_strategy` `0`, the default, sews one path through the tree, ring by ring and depth first. It
starts on the outline at its point nearest the needle.

- **In.** For each child of a ring, the needle takes the first point along the ring within 1.5 d of the
  child, from where the ring starts and in its direction, or within 2.05 d where no point is that near.
  A child farther than 2.05 d from every point of the ring is not sewn, and neither is any ring under it
  (`SC-W0311`). The children are sewn in the order of their points along the ring, and the needle steps
  across to each child's point nearest its own.
- **Out.** A child is sewn round, its own children the same way, to one row spacing short of where it
  was entered. The needle steps back to the ring a row spacing past the point it left, and goes on to the
  next child's point. After its last child, a ring is sewn round to one row spacing short of its start,
  or whole when what is left of it is no longer than d. The fill ends on the outline, a row spacing short
  of where it began.
- **Directions.** A ring with a child sewn runs in its direction. A ring with none runs the other way,
  as the middles do, and the outlines of the holes and of a part too thin for a second level. The step
  out of a
  ring with children of its own then crosses the step into it. With `avoid_self_crossing` on, the
  directions alternate level by level down the tree instead, the outline in its direction, and the steps
  don't cross.
- **Smoothing.** A `smoothness_mm` above 0 smooths the path. It is spaced as a running stitch 5 times the
  smoothness long, within 2 times it, and its corners are cut 5 times, each point replaced by the points
  a quarter and three quarters along its sides, its ends kept. The path is then kept inside the part, as
  a tatami fill's travel is ([section 4](#4-travel-under-the-rows)), and cut again where its rings began,
  at the same share of its length. StitchCraft's running stitch keeps a point on each corner of the path
  it spaces, where Ink/Stitch's evenly spaced points may cut one, and the smoothed path takes more
  stitches than Ink/Stitch's (`DEV-FILL-017`).

### Single and double spiral

`contour_strategy` `1` sews one spiral in from the outline, and `2` two, one in and one back out. Both
follow a chain of rings from the outline inward. Each ring goes on to its one child, or to the child whose
middle lies nearest its own, the middle of a ring being that of its line, weighted by length. The rings
not chosen are not sewn, nor any ring under them (`SC-W0311`). At a hole, the next outline ring is
usually the nearer, and the rings round the hole are then not sewn.

- **A turn** goes from a ring to the next in the chain. Both rings are cut into N points, 20 to each
  `max_stitch_length_mm` of the outer ring's length. The points lie evenly along each ring from its start,
  and each list then starts again at its point nearest the needle. Point i of the turn lies on the line from the outer
  ring's point i to the inner ring's point i, i/(N − 1) of the way. Each turn is simplified within 0.1
  CSS pixel, and the turns are joined end to end, each without its last point but the last.
- **With `1`**, the spiral turns from the outline in to the last ring of the chain. It ends near the
  points nearest the needle.
- **With `2`**, the spiral turns in on the chain's rings 0, 2, 4 and on, and back out on rings 1, 3, 5 and
  on, reversed. It ends on ring 1 near where it began. With 3 rings it is one turn, and ring 1 is not
  sewn.
- Neither smooths, nor is kept inside the part. A turn between rings of different shapes can cut across.
- A chain too short for a turn, of one ring with `1` or of 2 or fewer with `2`, is sewn inner to outer,
  with `SC-I0315`. Ink/Stitch fails on such a part at `d59c9ab`, and sews nothing of it
  at `6555892` (`DEV-FILL-016`).

### Stitches

The path is sewn as a running stitch of `max_stitch_length_mm`, within `running_stitch_tolerance_mm`,
at random lengths when `enable_random_stitch_length` is on ([running stitch](strokes.md#running-stitch)).
Bean stitch comes next, then the repeats. Each repeat adds a copy of everything sewn so far, the other way
round, as Ink/Stitch's does, and `k` repeats sew 2^(k−1) passes. A stroke's repeats sew `k` passes.

The path is kept as its stretches: along one ring between steps, or one turn of a spiral. Each stretch,
and each step between 2 of them, is stitched as a span of its own. The running stitch spreads a span's
stitches evenly, and splits those that stray from a curve too tight for them (`DEV-RUN-002`). Over a
whole spiral, from its wide outer turns to its tight middle, that halved the inner stitches and sewed some
30 % more stitches than Ink/Stitch, whose stitches each shorten to fit. A ring, or a turn, curves about as
tightly all along.

### How it compares with Ink/Stitch

TS-11B, the contour fills' test sheet, sews each strategy, each join style, a hole, rings that part and
rings that alternate, and a smoothed path. Sewn by both programs, Ink/Stitch run as a black box
(`REQ-FILL-CON-008`), the sheet takes 10,611 stitches against Ink/Stitch's 9,885, 7 % more, its size,
threads, trims and jumps are the same, and the thread footprints overlap by 0.99. Sample by sample, the
rings lie where Ink/Stitch's lie, and the stitches along them differ as a running stitch's do
(`DEV-RUN-001`, `DEV-RUN-002`): 2 to 12 % more of them, and 68 to 96 % of each program's thread within
0.05 mm of the other's, the most on the mitred star's straight sides and the least on the discs, where 2
stitches along one curve, placed differently, lie farthest apart. The smoothed leaf takes 17 % more
(`DEV-FILL-017`).

### Start, end and underlay

Each part sews the tatami fill's underlay first ([section 6](#6-underlay)), on by default, at `angle` +
90° with 3 row spacings between its rows. Each part's underlay starts nearest the stitch before it, and
its rings nearest the underlay's last stitch. Before the first part, that stitch is the fill's start
position where it has one (`REQ-GEN-001`), and otherwise the last stitch of the elements before, or the
origin. The parts go in order of their distance from the first part's start. An end
position has nothing to replace, as in Ink/Stitch: the fill ends where its strategy ends.

### Properties (conformance)

| Requirement | Property |
|---|---|
| `REQ-FILL-CON-001` | A disc's rings lie a row spacing apart (± 5 %) down to its middle, every one sewn, clockwise as drawn or the other way with `clockwise` off; the outlines shrunk and the holes grown agree with shapely's buffer within a nanometre, for each join style, on 538 polygons |
| `REQ-FILL-CON-002` | Inner to outer starts at the outline's point nearest the needle and steps in to the middle first. It ends on the outline a row spacing short of where it began |
| `REQ-FILL-CON-003` | A smoothed path stays inside the part, out of its holes |
| `REQ-FILL-CON-004` | Single spiral starts at the outline's point nearest the needle and ends in the middle. Double spiral ends on the ring inside the outline, near where it began |
| `REQ-FILL-CON-005` | A part too narrow for its spiral is sewn inner to outer, with `SC-I0315` |
| `REQ-FILL-CON-006` | `k` repeats sew 2^(k−1) passes, bean stitch sews each stitch 3 times, and random lengths follow the seed |
| `REQ-FILL-CON-007` | The underlay's rows come first and the rings go on from them, with no jump |
| `REQ-FILL-CON-008` | TS-11B sews in Ink/Stitch as in StitchCraft, by the differential's measures |

Like every test sheet's, TS-11B's fills sew the same mirrored, turned half round, or drawn again the other way round or from another point.

## Meander fill

A line that wanders through a network of short lines without passing a point twice, as a quilter's
meander does (P2, M7.8), as Ink/Stitch sews its meander fill (read at `d59c9ab`). Each part of the region
is sewn on its own, after the tatami fill's underlay ([section 6](#6-underlay)), grown by `expand_mm`, as
a contour fill's is ([start, end and underlay](#start-end-and-underlay)).

### Tiles

A tile is a network that repeats. It is given by a cell and the 2 steps that repeat it, with the lines of
one cell, each from a point of the cell to a point of the cell or of a cell beside it. StitchCraft's tiles
are its own, made in code: 7 of the 11 regular and semiregular tilings of the plane by polygons. A
tiling's sides are its lines, each 2 mm long at a `meander_scale_percent` of 100 %.

| Tile (`meander_pattern`) | Polygons round each point | Lines that meet |
|---|---|---|
| `honeycomb`, the default | 3 hexagons | 3 |
| `squares` | 4 squares | 4 |
| `triangles` | 6 triangles | 6 |
| `octagons-squares` | 2 octagons and a square | 3 |
| `hexagons-triangles` | a triangle, a hexagon, a triangle and a hexagon | 4 |
| `hexagons-squares-triangles` | a triangle, a square, a hexagon and a square | 4 |
| `squares-triangles` | 3 triangles and 2 squares | 5 |

The 2 tilings with dodecagons are left out. Every way round a dodecagon is 11 lines, more than the 7 of a
detour ([the path](#the-path)). Over a square 100 mm a side, the path left out 91 % of the network of
dodecagons and triangles. It left out 32 % of the network that adds hexagons and squares to dodecagons.
The 2 snub tilings are not made yet.

Ink/Stitch's tiles are pictures in its repository, which StitchCraft does not copy. A meander fill set to
one of their ids, such as its default `N3-11a`, sews StitchCraft's default tile, and `SC-W0316` names the
tile it stood for (`DEV-FILL-018`).

### The network

The tile is scaled by `meander_scale_percent`, one percentage or 2 for across and down, each at least
1 %. It is turned by `meander_angle` clockwise as the drawing shows it, and repeated so that a point of it
lies at the middle of the part's bounds. Each line that lies wholly inside the part, touching its outline
at most, joins its 2 ends. A line with a free end, one no other line meets, is taken away, and then again,
until every point meets 2 lines or more. Where the lines left fall into pieces, the pieces are joined by
the shortest straight lines between their points that join them all, as few as join them (a minimum
spanning tree of the pieces, measured between their nearest points).

A part too small for any line, or whose lines all have free ends, has no network. It is sewn as a running
stitch round its outline, as a tatami fill's part too thin for rows is, and `SC-W0317` says so
(`DEV-FILL-019`). Ink/Stitch stops the whole fill with an error there.

### The path

The path runs from the point of the network nearest the needle, or else the outline's first point, to
the point nearest where it is to end. That is the point of the part nearest the next part, or for the
last part its end position or else the next element's offer, or else the point of the outline half way
round it from the start.
Where the 2 are one point, it ends at the point next nearest.

1. It begins as the path of fewest lines between them.
2. Its lines are kept in a list and drawn from it at random, the seed's draw choosing a place in the list
   (its last line moved to the place of the one drawn). Where the network allows, each line drawn is
   replaced by the first detour of 2 to 7 lines that a search finds through points the path has not
   passed. The detour's lines go into the list.
3. When the list is empty, the pairs of lines one after the other along the path are drawn from at random
   in the same way, and a pair is replaced by a detour of 3 to 10 lines that leaves out the point between
   them. The first pair replaced puts its detour's lines in the list, and step 2 goes on.
4. The path is done when no pair can be replaced.

The search for a detour goes depth first from the detour's first point, trying the points farthest from
its last point first, and takes the first detour it finds. That is the long way round where there is one,
which reaches into the points not passed. Taken the short way first, the detour of a line of a triangle
passes the triangle's third point, and a path of such detours hems itself in. Over a square 100 mm a
side, the path through the tiling of hexagons and triangles passed 69 % of its points that way and 94 %
with the long way first, for a third of the search's work. Ink/Stitch's search tries the points as its
graph stores them, and its random numbers differ from StitchCraft's. The 2 programs' paths differ for
one seed (`DEV-FILL-020`).

### Stitches

The path is smoothed by `smoothness_mm` as inner to outer's is ([smoothing](#inner-to-outer)). With
`zigzag_spacing_mm` above 0, it is cut into points half the spacing apart. Each point but the last is
moved half `zigzag_width_mm` across the path. The first goes to the right of the way to the next point as
the drawing shows it, and the next to the left, one side and then the other. With `clip` on, the path is kept inside the part as
drawn, before it was grown by `expand_mm`, as a tatami fill's travel is
([section 4](#4-travel-under-the-rows)). The path, unless it zigzags and is not clipped, is sewn as a
running stitch of `running_stitch_length_mm` within `running_stitch_tolerance_mm`. Bean stitch comes
next, then the repeats, which double the stitching each time, as the contour fill's do.

A node's fill and stroke read the same settings, and a zigzag stroke keeps 2 spacings in
`zigzag_spacing_mm`, which a meander fill cannot read as its one. The fill sews without a zigzag, as
Ink/Stitch's does, and `SC-I0106` says that it left the value to the stroke (`REQ-PRM-006`).

### Test sheet

TS-11C, the meander fills' test sheet, sews 6 tiles on discs and the seventh on a star, with a zigzag
kept inside a rectangle and a leaf whose tile is turned and whose path is smoothed. Its tiles are
StitchCraft's own. Ink/Stitch has no tile with their ids and sews each sample with one of its own tiles,
so the sheet's differential case excuses the stitches and the overlap (`DEV-FILL-018`).

### Properties (conformance)

| Requirement | Property |
|---|---|
| `REQ-FILL-MEA-001` | Each tile's points meet as many lines as its tiling has polygons round them, every line a side long; the lines sew 2 mm long at 100 %, scaled across and down apart and turned as set, with a point at the middle of the part |
| `REQ-FILL-MEA-002` | Each line of the network lies inside the part and out of its holes, and each of its points meets 2 lines or more; pieces apart are joined by their nearest points; a part with no network is sewn round its outline, with `SC-W0317` |
| `REQ-FILL-MEA-003` | The path passes no point twice. It runs from the point nearest the start to the point nearest the end, with no line or pair left that a detour could replace, as the seed draws it |
| `REQ-FILL-MEA-004` | A zigzag sews 2 points to each millimetre of the path, and clipped stays inside the part; `k` repeats sew 2^(k−1) passes and bean stitch sews each stitch 3 times; a smoothed path turns less sharply |
| `REQ-FILL-MEA-005` | The underlay's rows come first and the path goes on from them, with no jump; each part ends near the next; one of Ink/Stitch's tiles sews the honeycomb, with `SC-W0316` |
| `REQ-PRM-006` | A meander fill or a satin column given a zigzag stroke's 2 spacings sews with its own default, with `SC-I0106` |

## Circular fill

A spiral round the middle of each part, cut by the part's outline (P2, M7.9), as Ink/Stitch sews its
circular fill (read at `d59c9ab`). Each part of the region is sewn on its own, after the tatami fill's
underlay ([section 6](#6-underlay)), grown by `expand_mm`, nearest the needle first, each ending near the
next part and the last near the next element, as a meander fill's are.

### Circles

The circles lie round the middle of the part. That is the fill's target point where its design places one
with Ink/Stitch's `target_point` command (`REQ-FILL-CIR-008`), and otherwise the part's centroid. Every
part turns round the same target point, as in Ink/Stitch, and it may lie outside the part. The first circle has a radius
of 0.1 CSS pixel, so that the spiral ends at the middle. From `row_spacing_mm` out, each circle lies a row
spacing past the last, until one lies 2 spacings past the part's farthest point. That point is the one
farthest from the middle, as the discrete Hausdorff distance Ink/Stitch takes finds it.

With `end_row_spacing_mm`, the circles fade. The step from a circle to the next is the row spacing plus a
share of the way to the end spacing: the share the circle's radius is of the farthest point's distance.
The circles then lie the row spacing apart at the middle and the end spacing apart at the farthest point.
They stop 2 end spacings past it, and past the farthest point the step stays at the end spacing.
Ink/Stitch's goes on changing there. Fading to under half the row spacing over a small part, its steps
shrink towards 0 short of the last circle, which it never reaches (`DEV-FILL-021`).

Each circle has 64 sides, as GEOS buffers a point for Ink/Stitch. It starts at its right-hand point and
turns up first as the drawing shows it.

### The spiral and its pieces

The spiral is the contour fill's double spiral through the circles, from the outermost circle's first
point ([single and double spiral](#single-and-double-spiral)). It turns in on every other circle and back
out on the others, and the running stitch's first length cuts each turn into points. It starts and ends
outside the part, past its farthest point.

The part cuts the spiral wherever it meets one of the part's rings. There the spiral crosses a ring or
touches one, or starts or stops running along one. Each stretch between 2 such points lies inside the
part or outside it, and the stretches inside are the spiral's pieces, a stretch along a ring among them.
They keep the spiral's order and direction. 2 stretches that meet where the spiral touches a ring from
inside stay 2 pieces. GEOS leaves them so when it cuts a line by a polygon for Ink/Stitch. Only the sides of the
rings near each side of the spiral are looked at.

A round part's spiral may enter it once and leave it once, one piece. Any other's leaves and enters again
at each turn past the circle inside the outline, in many pieces.

### Sewing

Each piece is sewn as a running stitch of `running_stitch_length_mm` within
`running_stitch_tolerance_mm`, at random lengths when they are on. Each turn of the spiral is a span of the
running stitch, and each step between turns another, as for the contour fill's spiral
([stitches](#stitches)).

- **One piece** is sewn after the way along the outline from the needle to where the piece starts. Then
  comes the way along the outline from where it ends to the end, as Ink/Stitch sews it. Each way runs
  the shorter way round the outline. Ink/Stitch's runs along the outline from where the outline starts,
  without passing its start, which depends on how the outline was drawn (`DEV-FILL-022`). A way whose
  needle or end isn't known is left out.
- **Several pieces** are routed as a tatami fill's rows are ([section 3](#3-routing-every-segment-once)),
  each piece a row between its ends. Each is sewn once from the end the route enters it by, every needle
  point of its running stitch, but its last with `skip_last`. Between pieces the needle moves as a tatami
  fill's does between rows ([section 4](#4-travel-under-the-rows)). It runs under the pieces not sewn yet
  along lines at 45° and square to the fill's `angle`, and with `underpath` off along the rings and the
  pieces. A way along a piece follows its curve, which lies inside the part where the straight line
  between its ends need not.
- **No piece**: a part that lies between 2 turns of the spiral sews a running stitch round its outline
  from the outline's start. Ink/Stitch's falls back to the same, and `SC-W0305` says so.

The route joins pieces by the rings their ends lie on. Should no piece join 2 such rings, the needle
jumps, which for a circular fill is a bug (`SC-E0009`). A guided fill's rows can lie so, and it says
`SC-W0333` instead ([guided fill](guided.md#sewing-the-lines)).

A part that lies within its row spacing of its middle is too small for the spiral. It is sewn as one
circle with a radius of the row spacing round its middle, from the circle's right-hand point, as Ink/Stitch
sews it. `SC-W0318` says so, as the circle may stick out of so small a part.

Bean stitch then sews each stitch back and forth, but the travel between pieces, which Ink/Stitch's
leaves out of it. Each stitch of travel still takes its turn in `bean_stitch_repeats`'s list. The repeats
double the stitching each time, as the contour fill's do. Circular fills have no `smoothness_mm`, as in
Ink/Stitch.

### Test sheet

TS-11B's bottom row sews 3 circular fills. The disc round its hole set off its middle and the star are the
contour rows' shapes, and a rectangle's circles fade from 0.25 mm at its middle to 1 mm at its corners.
The differential compares the sheet with Ink/Stitch's sewing of it (`REQ-FILL-CIR-007`).

### Properties (conformance)

| Requirement | Property |
|---|---|
| `REQ-FILL-CIR-001` | The circles lie round the part's centroid, from 0.1 CSS pixel and then a row spacing apart, or fading as Ink/Stitch grades them and at the end spacing past the farthest point, out to 2 spacings past it, each of 64 sides from its right-hand point, turning up as drawn |
| `REQ-FILL-CIR-002` | The double spiral through them is cut where it meets the part's rings, and its pieces are the stretches inside, in order along it and running its way |
| `REQ-FILL-CIR-003` | One piece is joined to the needle and the end along the outline the shorter way round, all a running stitch with a span for each turn |
| `REQ-FILL-CIR-004` | Several pieces are routed as a tatami fill's rows, each sewn once as stitched, without its last point with `skip_last`, the needle travelling under the pieces not sewn yet |
| `REQ-FILL-CIR-005` | A part within a row spacing of its middle is one circle that size, with `SC-W0318`, and the outline of a part the spiral misses is sewn round, with `SC-W0305` |
| `REQ-FILL-CIR-006` | The underlay comes first, each part ends near the next, bean stitch leaves the travel out but counts it, and `k` repeats sew 2^(k−1) passes |
| `REQ-FILL-CIR-007` | TS-11B's circular fills sew in Ink/Stitch as in StitchCraft by the differential's measures |

## Guided fill (P3)

Rows that follow a guide line drawn with the fill. From M10.9 the guide is copied across each part a row
spacing at a time, its copies cut by the part, and the lines inside routed as a circular fill's pieces are,
after the tatami fill's underlay ([guided fill](guided.md)). From M10.10 Ink/Stitch's
parallel offset and buffer strategies, which offset the guide instead, are sewn too.

## Linear gradient fill (P3)

Rows square to the fill's linear gradient, which go to its stops' colours in a fixed pattern between each 2
stops, from M10.12 ([linear gradient fill](gradient.md)). Its rows are cut by the region and its
colours' rows routed as a tatami fill's rows are, each part after the tatami fill's underlay in the first
stop's colour, which the sewing of a tatami fill's parts lends it. `skip_last` shortens its rows, and the
tatami fill's `expand_mm` grows its parts. A colour's rows sew in that colour's thread as a colour block
for each part, and the underlay ends no colour block
([several threads in one element](../engine-pipeline.md#several-threads-in-one-element)).

## Tartan fill (P3)

A woven plaid from a stripe specification, its sett, which gives the warp's and the weft's stripes. Each
colour's rows slant across them at `tartan_angle` and are taken in turns of `rows_per_thread` (M10.6), or
lie in the bands of a herringbone, which slant one way and then the other (M10.7, [tartan fill](tartan.md)).
Its colours' lines are routed as a tatami fill's rows are, each part
after the tatami fill's underlay, which the sewing of a tatami fill's parts lends it, layers and all. Its
needle points are thinned to the shortest stitch as a tatami fill's are, and `skip_last` shortens its rows.
The underlay sews in the fill's own thread and ends no colour block, and each colour's rows, then its runs,
sew in that colour's thread, each a colour block (M10.5).

## Cross stitch (P3)

A cross in each cell of a grid that the region covers enough of, simple and flipped from M10.1, and every
other method of Ink/Stitch's from M10.2 ([cross stitch](cross-stitch.md)). Half crosses route their rows
as this page's tatami fill routes its rows, with `underpath` off ([section 3](#3-routing-every-segment-once)). It takes its parts in a tatami fill's order ([section 5](#5-parts)), and
its `expand_mm` from the tatami fill's settings, which grows the region before its cells are chosen.

## Legacy fill (not planned)

Ink/Stitch's first fill method, which it keeps for its older files: it gives `legacy_fill` to a fill whose
`auto_fill` is off when it opens one. Its rows lie on a tatami fill's grating, with a tatami fill's needle
points along them (`staggers`, `skip_last`), and it sews no underlay. It sews each stretch of rows that
join on its own, back and forth, with no travel stitches between stretches; `flip` starts its rows from
the other side, and `reverse` sews the whole fill backwards.

StitchCraft does not build it, since the method exists for Ink/Stitch's older files. A fill set to it is
sewn as a tatami fill with its settings and no underlay, and `SC-W0314` says so (`REQ-FILL-005`). Nor does
it take pull compensation, random stitch lengths or gap-filling rows, which Ink/Stitch's legacy fill has no
use for, but its area grows by `expand_mm` as in Ink/Stitch. It is a tatami fill in every other way too.
The element before it ends near its area, and its rows are routed and joined by travel stitches as a
tatami fill's are, between its start and end positions where it has them. Ink/Stitch's legacy fill takes
its parts in order of their distance from its start command and uses it no further (`DEV-FILL-014`).
`flip` and `reverse` are not planned, and a legacy fill that sets them gets `SC-W0105`, though a ripple
stitch reads a `reverse` of its own (M10.8). Ink/Stitch reads them for its legacy fill alone, so a fill
of another method leaves `reverse` to the node's stroke without a word, as it leaves every stroke's
setting. The VectorCraft plug-in's fill dialog does not offer the method.

