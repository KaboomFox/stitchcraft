# Machine testing protocol

<!-- implements: crates/stitchcraft-engine/src/testsheets/**, apps/stitchcraft-cli/src/commands/testsheet.rs -->

Automated tests prove the files are what we intend. Only a machine proves they sew well. This page is
the protocol for **machine checkpoints** (MC-1 … MC-12) on the reference machine: a Brother PE800, whose
5 × 7 in hoop sews at most 130 × 180 mm. Its 4 × 4 in and small hoops have profiles too, and the TS-10
sheets test them ([ADR 0013](../design/adr/0013-brother-pe800-reference-machine.md)).

<!-- shot: testsheet-ts-13d -->
![TS-13D as it will sew, with 2 emblems at the top and the same 2 below. Each is a navy square in a white frame, with a red star on a white disc above 3 gold bars. The left one was traced abutting and the right one stacked. At the top, digitized, both sew alike. One navy fill lies under the disc and the bars. The bars and the white round each star are satin columns. At the bottom, in paint order, every shape is a fill.](../images/generated/testsheet-ts-13d.png)
<!-- /shot -->

*TS-13D, one of the sheets of MC-8.*

## Roles

- **StitchCraft generates** each test sheet deterministically: `stitch testsheet TS-xx -o TS-xx.pes`
  checks it against the profile of the hoop it is for. It prints that profile, the file's SHA-256, its
  size and counts, the threads in the order they are sewn (with the Brother palette name the machine
  shows for each) and what to check after sewing. Its size and counts are the file's, read back as the
  machine reads it. `stitch preview TS-xx.pes -o TS-xx.png` draws a picture of what the file sews on the
  reference machine, with the jump threads it leaves.
  `stitch testsheet --list` lists the sheets. The MC-1 sheets are drawn stitch by stitch, to test the
  machine and the file formats; from MC-2, sheets are drawn as designs and planned by the engine, so
  sewing them tests its stitches, locks and plan assembly too.
- **The tester sews** it with the standard setup below, photographs it, measures it, and files a
  **Sew-out report** issue (the form asks for everything on this page).
- **A maintainer turns the report into changes**: profile values, parameter defaults, new conformance
  cases, or bugs. Every profile change links its report.

## Standard setup (keep it constant)

Record anything that differs in the report.

| Item | Standard |
|---|---|
| Fabric | Medium-weight woven cotton (quilting cotton or twill), pressed |
| Stabilizer | One layer of medium tear-away; cut-away for knits (TS-09 only) |
| Needle | 75/11 embroidery needle, fresh at each checkpoint |
| Top thread | 40 wt polyester embroidery thread; colours as listed on the expected-result sheet (any brand) |
| Bobbin | 60 wt (90 wt) bobbin thread, white |
| Hoop | The 5 × 7 in hoop, unless the sheet names another; fabric drum-tight, design centred |
| Machine settings | Note the machine's speed and its own trim/jump settings (some Brother models trim automatically on long jumps) |
| Starting | Hold the thread's tail for the first few stitches: at MC-1 a tail left loose pulled the first stitches out |
| Jump threads | The PE800 cuts the thread at thread changes and stops, but at no jump (MC-1). At each thread change and stop, snip the jump threads sewn so far, and snip the rest before any pull test. The sheets never sew over a jump thread that is still there, but TS-13, which sews its pictures as any design: which jump threads they sew down is one of its checks |

## Photographing and measuring

- **Front and back**, flat, in daylight or a daylight lamp, camera straight above.
- **A ruler in every photo**, along the top and left edges, millimetre side visible.
- **Close-ups** of anything odd (loops, gaps, puckers, bird's nests), with the ruler.
- Measure with a steel ruler or calipers; report in mm with one decimal.
- Rate each item 1–5 (5 = indistinguishable from expected) and add a sentence.

## Test sheets

`stitch testsheet` writes each sheet. From M6.12, VectorCraft's Test Sheet filter draws the sheets drawn as
designs, TS-02B to TS-09, into a document, where they sew as `stitch testsheet` writes them, moved to the
middle of the artboard (`REQ-VC-015`). A checkpoint can so sew a sheet through VectorCraft's workflow.

| Sheet | What it checks | Measure / observe | First used |
|---|---|---|---|
| **TS-01** Orientation & scale | An asymmetric "F", a 100 mm cross with 10 mm ticks, 10 mm squares in the corners (120 × 120 mm) | F not mirrored or rotated; 100 mm line = 100.0 ± 0.5 mm in X and Y; squares square | MC-1 |
| **TS-02** Commands | 3 colour blocks, a stop, and rows of 2 dashes separated by jumps of 2, 5, 15 and 30 mm. The left half (red) has a trim before every jump, the right half (blue) none; PES flags every jump as a trim (REQ-FMT-010), so in a PES file the halves differ only in the plan (120 × 70 mm) | The machine stops for colours and the stop; every dash sews; which jumps were cut on each half; any loose loops | MC-1, MC-2 |
| **TS-02B** Commands, from elements | TS-02 drawn as a design and planned by the engine. Each red dash but the last sets a trim after it (`trim_after`). The blue ones set none, and the 2 mm gap between them is sewn across, because it is within the 3 mm collapse length. The green line stops halfway (`stop_after`). The stitching has a lock wherever it starts or ends (120 × 70 mm) | The machine stops for colours and the stop; does any dash pull out while the machine goes on, uncut, to the next? Once the jump threads are snipped, does each dash hold? | MC-2 |
| **TS-03** Running stitch | Lines at 1.5, 2.0, 2.5, 3.0 and 4.0 mm stitch length, bean 1× and 2×, circles at tolerances of 0.1, 0.2 and 0.5 mm, and 20 stitches placed by hand at 0.3, 0.4, 0.5, 0.7 and 1.0 mm (60 × 78 mm). The long lines alternate between left to right and right to left. The circles are sewn right to left, and each hand-placed line starts below where the last one ended | Even stitches, smooth curves, solid bean lines, and the shortest hand-placed stitch that sews cleanly: 0.3 mm or less if the 0.3 mm line is clean, since the sheet has no shorter line | MC-2 |
| **TS-04** Lock stitches | Lines 30 mm long with every lock shape but custom at both ends, trimmed after: the half stitch on first stitches of 1, 1.5 and 2.5 mm, back-and-forth at 0.5, 0.7 and 1.0 mm, drawn shapes at 70, 100 and 150 % (110 × 65 mm). The rows alternate between left to right and right to left | Snip the jump threads first. Pull each tail gently: does the lock stay, or does the thread pull out? Is the lock visible from the front? | MC-2 |
| **TS-05** Satin width ladder | 3 rows at zigzag spacings of 0.3, 0.4 and 0.5 mm, each of 10 columns 20 mm tall and 1 to 10 mm wide, with no underlay (91 × 76 mm). Each column is sewn as drawn and trimmed after; the rows alternate between left to right and right to left, and the columns between down and up, each from its corner nearest the one before | Coverage, fabric showing between stitches, edges straight, long stitches loose, how much narrower than drawn | MC-3 |
| **TS-06** Satin underlays | The same column, 6 mm wide and 30 mm tall, with no underlay, a centre walk, a contour, a zigzag, and a contour with a zigzag (62 × 30 mm). Each column is sewn as drawn and trimmed after, alternately down and up from its corner nearest the one before, the centre walk first | Edge sharpness, loft, puckering, underlay showing | MC-3 |
| **TS-07** Registration | 3 circles 60 mm across, filled in red with the default underlay at pull compensations of 0, 0.2 and 0.4 mm, then outlined in black with a running stitch along their edges (126.2 × 126 mm). Each fill and outline is trimmed after, and each outline starts where the jump to it arrives | Gap or overlap between fill and outline at 12 points around each circle, how much narrower than drawn each fill sews, puckering | MC-4 |
| **TS-08** Fill density & angle | 15 squares 30 mm wide, with the default underlay: rows at spacings of 0.25, 0.3, 0.4, 0.5 and 0.6 mm, top to bottom, and columns at angles of 0°, 45° and 90° (100 × 170 mm). Each square is trimmed after | Coverage, stiffness, puckering, visible furrows. At 0.25 mm, below the Brother's shortest stitch of 0.3 mm, a sliver at each row's start in the 0° and 90° squares, where the rows meet the edges square on (`DEV-FIN-001`). The 45° square's rows end 0.35 mm apart along its edges and keep their starts. If the machine sews 0.25 mm stitches cleanly, the report can lower the profile's shortest stitch | MC-4 |
| **TS-09** Fill underlay & travel | A rectangle 50 × 30 mm with a square hole and a round hole, and a bar 6 mm to its right, all one fill, sewn 3 times (66 × 114 mm). The top copy has no underlay. The others have the default underlay, and the bottom one 2 gap-filling rows too. Each copy is trimmed after | Travel hidden? Does the fill hold at both ends of the jump to the bar? Holes clean? A gap where the rows round a hole meet? | MC-4 |
| **TS-10A/B/C** Hoop size | Frames of 100 × 100 mm (A, the 4 × 4 in hoop), 130 × 180 mm (B, the 5 × 7 in) and 20 × 60 mm (C, the small hoop), each as large as its hoop's field, with a centre cross and an "F" in the top-left corner | The machine takes each design in its hoop without asking for a larger one, and sews it to size. The small hoop's field is the right way round | MC-1, MC-5 |
| **TS-11A** New strokes and satins | M7's new strokes and satins, a band to a thread, each sample trimmed after (127 × 144 mm). Most are hooks, straight and then turning a quarter circle, in rows that turn back on each other. Zigzag strokes (M7.2) at spacings of 0.4, 1 and 2 mm and widths of 1, 2 and 4 mm, and a line 4 mm wide whose stitches turn 45°. E-stitches (M7.3) 3 and 5 mm wide at spacings of 2 and 3 mm, along the sides of a square and round 4 circles, on appliqué fabric laid at one stop and trimmed at the next. S-stitches (M7.4) 6 and 10 mm wide at spacings of 0.4 and 0.6 mm, the 10 mm ones split at 3 mm by the default and the staggered methods. Zigzag satins (M7.5) 4 and 8 mm wide at spacings of 0.4 and 1 mm, each beside a satin column of the same width and spacing, and one 8 mm wide at 1 mm over a contour underlay | Per type, as listed on its expected-result sheet. A zigzag sews narrower than drawn, and the report says by how much, whether its sides are even round curves and which is the narrowest width that sews cleanly. The E-stitch's spine should cover the appliqué's raw edge, and its spikes hold it without puckering. The S-stitch should cover its band at 0.4 mm with its steps along the edges even, and the report says whether the default method's splits leave a furrow along the band that the staggered ones do not. The zigzag satin should cover its band at 0.4 mm as its satin column does, and the report says whether it sews narrower than the satin column beside it. Its contour underlay should not show past the zigzag at either end | MC-6 |
| **TS-11B** New fills | Contour fills (M7.7) and circular fills (M7.9), each over the default underlay and trimmed after, a row to a thread (125 × 166 mm). Top row: discs 36 mm across with rings 0.25 mm apart, sewn inner to outer round a hole 12 mm across set off its middle, as a spiral and as a double spiral. Middle row: stars 40 mm across with rings 0.4 mm apart and round, mitred and bevelled corners. Third row: 2 squares joined by a neck 3 mm wide, where the rings part. Beside them, a rectangle whose rings alternate their direction and a leaf smoothed by 0.5 mm. Bottom row, circular fills: the disc round its hole and the star again, and a rectangle whose circles fade from 0.25 mm apart at its middle to 1 mm at its corners | Fabric showing between the rings, puckering, and whether the discs sew 36 mm across. Whether inner to outer's steps show as a line across the rings, and whether the alternating rectangle looks calmer. A knot or a bump where the spirals end. Whether the mitred star's rings reach into its points where the round and bevelled ones leave a gap at each tip, and which looks best. The neck should fill, and the smoothed leaf's line should run without kinks. Whether the circular fills' rings look round and even, whether the travel between pieces of a spiral shows on the star's points or round the hole, and whether the fading rectangle is denser at its middle. The time the sheet takes | MC-6 |
| **TS-11C** Meander fills | Meander fills (M7.8), each over the default underlay and trimmed after, a row to a thread (123 × 120 mm). The top row's discs, 36 mm across, are in hexagons, squares and triangles 2 mm a side. The middle row's discs are in octagons and squares, in hexagons and triangles, and in hexagons with squares and triangles. In the bottom row a star 40 mm across is in squares and triangles. Beside it a rectangle in hexagons twice as large sews as a zigzag 2.5 mm wide kept inside it, and a leaf in hexagons half as large is turned by 30° and smoothed by 0.5 mm | Whether each tiling shows in the stitches and the line looks even, or bare patches show where it didn't reach, and which tile looks best at which size. Does the underlay show between the line's turns, or is the fill too light to hide the fabric? The zigzag should stay inside the rectangle and lie flat. On the smoothed leaf, a line without kinks and 1 mm sides sewn cleanly. Puckering where the line turns | MC-6 |
| **TS-12** Real design | A design up to 130 × 180 mm authored in VectorCraft with fill, satin, running stitch and 3 colours, its PES file written by VectorCraft's File › Export › Export As (M6.9) | Overall quality, registration between colours, and time against the estimate. Satin columns start and end at their nearest points: is the way the needle takes under them hidden? Satin columns drawn as one path: are they as wide as their strokes, and do their corners sew clean? A graphic style applied to a group: do the paths inside sew as VectorCraft shows them, with the style's settings and colour? A satin border of 2 circles joined by Make Compound Path: do its stitches go straight across all the way round? A satin column that Stroke to Satin made of a line (M6.12): does it sew as the line did with the satin effect? A fill and a line cut by Make Clipping Mask (M8.7): do they sew only inside the clipping shape, cut where VectorCraft shows them cut? | MC-5, MC-7 |
| **TS-13** Pictures digitized automatically (M13) | Test pictures drawn in code (`stitchcraft_engine::testsheets::pictures`), digitized automatically in the top half of each sheet and sewn as drawn, in paint order, in the bottom half, which sews first and stops. TS-13A has a badge traced abutting and one traced stacked, specks round a disc, a row of badges drawn badge by badge, and a bar that runs on beside a square without touching it (126 × 168 mm). TS-13B has the word MATCH in block letters 15, 10, 6 and 4 mm tall, and windows whose lines, traced as areas, are 0.3, 0.6 and 0.9 mm wide (110 × 148 mm). TS-13C has a cartoon face drawn with black lines 1, 2 and 4 mm wide, a star, and a balloon on its string (111 × 108 mm). TS-13D has an emblem 42 mm wide, a navy square with a white disc, a red star on the disc and 3 gold bars, traced abutting and traced stacked (89 × 100 mm). TS-13E has a button 23 mm across, a yellow disc with 7 orange dots in a black rim, traced abutting and traced stacked (24 × 108 mm) | Fabric showing between colours, on both halves, and on the digitized half whether each area's 1 mm overlap under the next covers the gap or shows as a ridge (M13.2, M13.16), and whether the base layer under the digitized half shows beside a shape's edge or through a fill (M13.16). Whether a stacked trace's digitized half, its covered parts cut away, sews as flat as the abutting one, and what became of the specks round the disc (M13.2). Where a shape runs on beside an area without touching it, whether the fabric that shows there as drawn reads as a gap (M13.2). The smallest letters that read. Whether each outline's columns cover the edges of the fills beside them, and whether the triple runs show as wide as their lines. A column's square end past the end of a line with round caps (M13.1), and how far it shows past the round end. Small traced rings and hairpins, filled because no satin column can follow them (M13.1), and how solid they sew beside their columns' neighbours. Colour changes, jumps, trims and time against the half in paint order, on a row of badges drawn badge by badge too, as Auto Grouping draws them (M13.3). Whether any shape covers one drawn over it, which the order must never let happen, and whether each line sewn after the fill it borders covers the fill's edge (M13.3). Lines traced as areas, 0.3, 0.6 and 0.9 mm wide, sewn along their middles (M13.4): whether each reaches as far as the line drawn, whether the 0.6 and 0.9 mm lines' triple runs show as wide as they are drawn and the 0.3 mm line's single run doesn't look thin, and whether the fills beside a line, reaching under it, leave fabric showing along it. Whether a junction's third branch, which ends at the line it meets, leaves a gap or a knot there (M13.4). Letters and outlines as wide as a satin column, sewn as satin columns between their own edges (M13.5): whether each column's stitches lie square to its stroke, round a ring and through a bend. Where a column ends under another, 0.4 mm longer, does fabric show, or a ridge? A slanted terminal should end flat along its edge as drawn, and a round one at its farthest point. Whether a crossbar sewn as a column of its own across a stem reads as one stroke. The underlays by width should hold the columns up, and 0.4 mm of pull compensation keep them as wide as drawn. The stitches that lean where strokes meet at sharp angles, as in an M or a W (`SC-W0208`), and the jumps between a letter's columns. Shapes broad in places and narrow in others (M13.6). The star's points and the balloon's string sew as columns over the fill of the star's middle and of the balloon. Do their flat ends cover the fill's edge, or leave fabric or a ridge there? Do each point's stitches lie square to it from its tip to its cut? Pictures traced in layers (M13.12). Whether the stacked emblem, its layers flattened, sews as the abutting one beside it, and how stiff it sews as drawn on the bottom half, each colour whole under the colours over it. Which sews better between the bars, the navy filled whole under the white disc and the bars or the navy sewn round them as drawn? Whether the gold bars keep their height, 2.1 mm as drawn, and their square ends. Which sews better between the dots, the button's yellow filled whole under them or sewn round them as drawn, and does the rim's column cover the yellow's edge? Whether fabric or a ridge shows round the bars, the disc, the star and the dots. Small discs no wider than a satin column are dots, filled (M13.12), as the gold discs of the row of badges and the button's dots are. Do they sew round, and does fabric show at their edges? Which jump threads a shape sews down, since the PE800 cuts none | MC-8 |
| **TS-13F** How thick a design may sew (M13.30) | A ladder of squares 15 mm a side, drawn as plain fills and not digitized (112 × 57 mm with its outlines). Top row: 1, 2, 3, 4, 5 and 6 fills on each other, left to right, each fill with the default rows of 0.25 mm, its angle turned 30° from the one under it. Middle row: the same squares under black satin outlines 2 mm wide, which sew last. Bottom row: 3 blocks 12 mm a side, each one fill cut into patches 1.5, 2 and 3 mm across that reach 1 mm under the patch sewn after them in their row and the one below. Every square and block lies on one open layer of rows, as the base layer of a digitized design sews by default, and no fill has an underlay of its own | The first square that breaks or shreds thread, or where the needle thumps, bare and under the outline. Puckers round each square, how stiff each is, and its thickness by calipers. Which block of patches is the stiffest, and whether the base layer shows between patches | MC-8 |
| **TS-14** Lettering (M14) | 3 embroidery fonts, a block, a script and a small one, each at the least and the greatest heights it sews at, and a name along an arc | Whether every glyph reads at its least height, satin coverage at its greatest, and whether the locks of small glyphs hold after the trims | MC-9 |
| **TS-15** Fonts ported automatically (M15) | 3 fonts from Google Fonts, a sans, a serif and a script, each ported at 3 heights beside the font Ink/Stitch digitized by hand from it, at the same heights. A word in satin columns 0.4, 0.6, 0.8 and 1 mm wide beside the same word in triple runs. From M15.4 each font's part is its sample, which `stitch font sample` writes from the font's own files ([MC-10: the kit](#mc-10-the-kit)), and `stitch testsheet TS-15` names that command | The least height at which each ported letter reads, with its dots, serifs and counters. Since M13.97 the ported letters sew as rows: which strokes and counters close up, the places `SC-W1134` names first. The jump threads inside letters and between them. Whether the ported letters read as well as the letters digitized by hand beside them, whose satin is drawn in their own files | MC-10 |
| **TS-16** An Ink/Stitch file (M8) | A design written as Ink/Stitch writes a file, which `stitch plan` reads, each step of M8 drawing its part. Its fill and its satin column start and end at Ink/Stitch's commands. From M8.4 a red fill 40 × 30 mm sews from its top-right corner to its bottom-left one, and a blue satin column 40 mm long starts in its middle and ends three quarters along. From M8.5 a green fill is cut by its clip path, a circle, to a quarter of a disc, and a black zigzag running stitch by a U-shaped one into 2 pieces. From M8.8 the origin lies off the design's middle, on the blue column's top edge 10 mm in from its left end, and a stop after the blue column sends the frame to a stop position 20 mm right of the fill and 10 mm above it. From M8.9 the file turns the design right on export, about its origin, so its first 4 parts sew 100 mm wide and 40 mm tall. From M8.10 a clone of the red fill, turned 45° right, sews after them, in red, below the fill once the design is turned: its rows turn with it, and it starts and ends at the corners turned from the fill's. From M8.13 2 black lines 40 mm long sew last, above the rest once the design is turned, each locked at both ends with a custom lock drawn as a path and trimmed after: straight lines and a curve at 100 %, and lines and an arc at 150 %. It is sewn beside the PES file the differential's Ink/Stitch writes of it | Where each element starts and ends, against its commands. Whether the clipped edges sew where the clip path cuts them, and the clone's rows lie at its turned angle. Do the drawn locks hold when the tail is pulled? Whether the machine puts the origin or the design's middle at the hoop's centre, where the frame waits at the stop, and whether the design sews turned right about its origin. Every difference between the 2 sew-outs | MC-11 |
| **TS-17A** Cross stitch (M10) | Cross stitch fills (M10.1, M10.2), drawn before MC-12, each trimmed after, a row to a thread, every sample but the turned square on the canvas's grid. From M10.1, in red, squares 24 mm wide of simple crosses on grids of 2 and 3 mm, with 2 and 4 threads. Below them in blue, the 2 mm square with 2 threads and the 3 mm one with 4, flipped, and a K 24 mm tall drawn as Ink/Stitch's cross-stitch fonts draw their letters, on a 2 mm grid with 2 threads, grown by 0.1 mm, its slanted edges cutting their cells in half. From M10.2, in green, squares of upright, dense upright, double and Smyrna crosses on the 3 mm grid, the double crosses with 2 threads as Jersey 15 sews them. Below them in black, squares of half crosses with 3 threads, plain and flipped, and a square 18 mm wide turned 30° with its grid, as lettering along a path turns a glyph's (114 × 114 mm) | Whether every cross's top diagonal lies the same way, and whether the stitches through the cells' middles show. Fabric between the crosses at 2 and 4 threads, and the grid that reads best at the letter's size. How the layers of the double and Smyrna crosses look, and whether the half crosses' travel stitches show on their edges. Gaps between the dense upright crosses, and the turned square's stepped edges. The time the sheet takes | MC-12 |
| **TS-17B** New fills (M10) | Tartan, guided and linear gradient fills (M10.6, M10.7, M10.9, M10.10, M10.12), drawn before MC-12, each trimmed after. From M10.6, 5 tartans 40 mm square, 3 to a row, each underlay in a thread of its own. Their setts are mirrored at the ends or repeated, and one has a weft that differs from its warp. Another has stripes 0.5 and 0.8 mm wide sewn as runs, and one is turned 30° and scaled by 150 %. From M10.7, a herringbone 3 mm wide of blue, white, red and black ends the second row. From M10.12, 3 squares 40 mm a side in a third row, in linear gradients of 2 and 3 stops at slants of their own, the last one's middle stop transparent, each underlay in its first colour. From M10.9, the fourth row starts with a leaf 48 mm from tip to tip, from the bottom left to the top right of a 40 mm square, in emerald green over its underlay. Its guided fill copies an S-shaped guide from tip to tip, 0.25 mm apart. From M10.10, beside it, a fan in yellow whose rows are the offset curves of an arc, and an egg in flesh pink whose rows are rings round a short line, started along an anchor line. From M10.9 only `stitch testsheet` draws the sheet: the leaf's guide is a marker the Test Sheet filter would have to group with it (130 × 172 mm) | Whether a tartan's warp and weft read as a weave and its runs lie flat on its fills, and how its herringbone turns. The spacing of the guided rows round the guide's bends, and where the copied rows crowd. The spacing of the fan's offset rows from its inner arc to its outer, and where the egg's rings show their joins or their starts along the anchor line. Whether a gradient's colours blend with no step between its sections, and whether the transparent stop leaves a clean gap. Colour changes, jumps and time | MC-12 |
| **TS-17C** Ripples and routing (M10) | Ripple stitches (M10.8, M10.11), drawn before MC-12, along a column of rails and rungs, from an open line towards a target point and from a closed line spiralling in. Ripples along a guide line and closed lines on a satin guide, beside a ripple with a grid. The routing tools (M10.4, M10.13): satin letters as drawn beside the same letters after auto-satin routing, and a network of running stitches as drawn beside it after auto-run routing. Drawn from M10.4 with its part, the word ROUTE in satin letters 20 mm tall with a centre walk underlay, as drawn above and routed 30 mm below. From M10.13, below them in red, 6 bean-stitched running stitches that cross, branch and pass near each other, as drawn on the left and routed with trims on the right. From M10.15, below the network in red, a bar and a post that cross at their middles, satin columns 5 mm wide and 30 mm long with a contour and a zigzag underlay, as drawn on the left and with their underlays first on the right. From M10.8, in green below the crossing columns, a ripple of 7 lines sewn back and forth along a column between 2 arches, drawn with rails and a rung. Beside it, the 8 copies of a wave shrink to a target point 20 mm above it and meet at points. On the right, a circle spirals in to its middle. From M10.11, at the bottom in green, 5 guided ripples. 8 copies of a wave follow an arch, shrinking to 30 % as they turn with it. Copies of a circle 5 mm across follow 2 curved rails, centred between them. A column of 5 lines has a grid across it 3 mm apart, sewn first, and copies of a thin diamond stand across a ladder at its rungs, an anchor line across its middle. Last, 7 copies of a zigzag along a straight guide, sewn through their nodes, are cut to a circle. 2 satin columns of one thread that cross, as drawn beside the same 2 with their underlays first (M10.15) | Whether the ripples' lines and the guided copies keep their spacing, how their joins look, and if the grid lies flat across its column with the clipped zigzag's pieces joined by no visible thread. Jumps, trims and time on the routed halves against the halves as drawn, and whether the runs under the satins show, and under the bean stitches of the lines. Whether the crossing columns, their underlays sewn first, lie flatter than as drawn. The height of each crossing above the fabric, with calipers. Whether the bar's satin bulges or its underlay shows where the post crosses it. How the needle goes back from the post's underlay to the bar | MC-12 |

## Checkpoint calendar

| Checkpoint | After | Sheets | Questions it must answer |
|---|---|---|---|
| MC-1 | M1 | TS-01, TS-02, TS-10A/B/C | Does the machine read our PES? Right size and orientation? Which trim encoding works? Does each hoop take a design as large as its profile allows, from PES v1? |
| MC-2 | M3 | TS-03, TS-04, TS-02B | Minimum stitch length and lock defaults? Do the locks hold where the machine cuts the thread, and where a jump thread is snipped? |
| MC-3 | M4 | TS-05, TS-06 | Satin spacing, width limits, underlay defaults, pull compensation |
| MC-4 | M5 | TS-07, TS-08, TS-09 | Fill spacing, pull compensation, gap-filling rows, underlay and travel defaults |
| MC-5 | M6 | TS-12, TS-10 | Is the VectorCraft workflow complete and correct? Does a test sheet drawn by the Test Sheet filter sew as `stitch testsheet` writes it? |
| MC-8 | M13.12 | TS-13, from `stitch testsheet` or drawn in VectorCraft by the Test Sheet filter with the Auto effect | Do pictures digitized automatically sew better than the same shapes in paint order? Are the widest satin column, the narrowest triple run, the overlap, the base layer, the underlays by width and the columns' pull compensation right? |
| MC-6 | M7 | TS-11A and TS-11B, from `stitch testsheet` or drawn in VectorCraft by the Test Sheet filter, and TS-11C from `stitch testsheet` | New stitch types acceptable? Are their defaults right? |
| MC-11 | M8 | TS-16, from `stitch testsheet`, beside Ink/Stitch's machine file of it, which the differential keeps (`target/conformance/differential/ts-16.inkstitch.pes`) | Does an Ink/Stitch file sew from StitchCraft's machine file as it does from Ink/Stitch's? |
| MC-12 | M10 | TS-17A, TS-17B, TS-17C, from `stitch testsheet` or drawn in VectorCraft by the Test Sheet filter, but TS-17B and TS-17C only from `stitch testsheet`. TS-17B's guided leaf, fan and egg follow guides that a filter can't group with them (M10.9, M10.10). A document's coordinates round the points where TS-17C's routed letters are cut, and a piece of its T then sews its first stitch 0.05 mm off. In M10.12 the filter drew TS-17B's linear gradients as gradient paints, which sew as the engine sews them | New stitch types acceptable, and their defaults right? Do ripple stitches keep their lines apart and their joins neat, and do guided copies follow their guides? Are there fewer jump threads on the routed designs than on the same elements as drawn? With their underlays first, do satin columns that cross lie flatter? Does each linear gradient blend its colours with no step between its stops? From M10.9, does a guided fill's rows bend with its guide and keep their spacing round its bends? From M10.10, do offset rows keep their spacing where copies would crowd, and do a buffer's rings hide their joins and their starts? |
| MC-9 | M14 | TS-14 | Do the fonts sew legibly across the heights they claim? |
| MC-10 | M15 | TS-15 | Do fonts ported automatically, sewn as rows, read as well as fonts digitized by hand? From which height does each letter read, and which strokes close up? |
| MC-7 | M12 | all | Release regression |

## MC-10: the kit

TS-15 is a font's sample sheets, one set for each font, written by `stitch font sample` from the font's own
files: no font is built into StitchCraft (M15.4). Fetch the corpus first with `cargo xtask corpus` (the
Ink/Stitch fonts) and `cargo xtask corpus --font-files` (the font files). Both are kept in
`~/.cache/stitchcraft/corpus/`, each pin in a folder named after its commit. Write each sample for the
5 × 7 in hoop, with its report beside it:

```sh
F=~/.cache/stitchcraft/corpus/fonts-*/ofl
stitch font sample "$F/roboto/Roboto[wdth,wght].ttf" -p brother-pe800-5x7 -o roboto.pes --report roboto.json --preview roboto.png
stitch font sample "$F/pacifico/Pacifico-Regular.ttf" -p brother-pe800-5x7 -o pacifico.pes --report pacifico.json --preview pacifico.png
CRAFT_FONTS_DIR=~/.cache/stitchcraft/corpus/craft-fonts-* stitch font sample "Liberation Serif Regular" -p brother-pe800-5x7 -o serif.pes --report serif.json
```

The font files sew at capitals 6 and 25 mm. The embroidery fonts digitized by hand from 2 of them sew at
the heights their own `font.json` states, from the Ink/Stitch corpus's `fonts` folder:

```sh
I=~/.cache/stitchcraft/corpus/inkstitch-*/fonts
stitch font sample "$I/cyrillic" -p brother-pe800-5x7 -o cyrillic.pes --report cyrillic.json
stitch font sample "$I/pacificlo" -p brother-pe800-5x7 -o pacificlo.pes --report pacificlo.json
```

The sheets sew the glyphs of Basic Latin, and the report measures every glyph of the font. Measured on
2026-12-06, the sheets number 9 for Roboto, 8 for Pacifico and 10 for Liberation Serif (`roboto.pes`,
`roboto-2.pes` and on). Sew them all if time allows, and at least the first and the last, which holds the
kerning pairs. `--all-glyphs` sews every glyph, 50 sheets and more for these fonts. On the sewn sheets:

- At the least height, does each glyph read, with its dots, accents and counters? Mark the glyphs the
  report lists as refused or of mixed stitch types (`totals` and `glyphs` in the JSON), and look at those
  first. Note the least height at which each glyph still reads.
- A font file's glyphs sew as rows (M13.97). Which strokes and counters close up, at which height? Look first
  where the report says `SC-W1134`. At the greatest height, do the rows lie flat and keep each stroke's edge?
- On the embroidery fonts' sheets, whose satin is drawn in their own files, do the satin columns cover at the
  greatest height?
- The jump threads inside a glyph: the report's `jumps_inside` counts them. Which show after cutting?
- Do the kerning pairs sit as close as the font means, with no letters touching?
- Beside each embroidery font's sample, does the ported font read as well?

## MC-8: the kit

Write every file of the kit from the commit under test, and give that commit in each report. A step below
that compares 2 versions names the earlier one: write that file from the commit before the step. A file
written at another commit sews as that commit planned it. `stitch inspect FILE` gives each file's stitches,
jumps and colour changes, which the rethreads and the cuts at the machine are counted against.

Since M13.97 the narrow parts of an area sew as rows of fill. An item that tests satin columns or running lines
made from an area, as those of M13.54 to M13.64 do, needs `--set auto_narrow_rows=false` in each of its commands.
A line drawn as a stroke, and the TS-13 sheets, sew as before without it.

| Kit item | Steps | How it is made |
|---|---|---|
| TS-13A to TS-13F | M13.2 to M13.46 | `stitch testsheet TS-13A -o TS-13A.pes`, and so for each sheet. The Test Sheet filter draws them too |
| The word Stitch in Small Font at 3.6 and 15.2 mm, Hello World on 2 lines, and Hello on an arc | M14.2, M14.3 | The `stitch lettering` commands below, with a copy of Ink/Stitch's font folder, and `arc.svg` from the commands after this table |
| MATCH 15 mm tall, traced, in Small Font and in Barstitch Bold | M14.8 | The traced word is TS-13B's word 15 mm tall. `stitch lettering "MATCH" --font FOLDER --height 15` sets it in each font |
| The lettered patch, traced, and the same patch with its word as text | M13.36, M13.37, M13.50, M14.5 | Made by hand. The cases draw the patch in code (`lettered_patch` in `crates/stitchcraft-testkit/src/pictures.rs`), and no command writes it to a file. Draw it as an SVG file, plan it with `--auto`, and again with `--text` round the word |
| A drawn badge with a word typed on it | M14.7 | Made by hand: no file of the repository holds text. Plan it with `--auto` |
| The demo's badge, with and without outlines | M13.27, M13.28, M13.17 | `stitch plan web/templates/alpine-night.svg --auto -o badge.pes`, and again with `--set auto_fill_outline=false` |
| The traced pear and the running dog in 9 threads in the photo style, without and with an outline round each fill | M13.95 | `stitch plan docs/fixtures/traced-pear.vectorcraft --auto --style photo -o pear.pes`, which sews no outline, and again with `--set auto_fill_outline=true -o pear-outline.pes`, and so for `traced-dog-running-9.vectorcraft`. Without the outline, does any edge read blunter, and is the line round each patch gone? |
| The traced pear, as planned and with a lattice base layer | M13.30, M13.35 | `stitch plan docs/fixtures/traced-pear.vectorcraft --auto -o pear.pes`, and again with `--set auto_base_rows=lattice` |
| The traced dogs | M13.16 to M13.55 | `stitch plan docs/fixtures/traced-dog-running-9.vectorcraft --auto -o dog.pes`, and the other 3 documents `traced-dog-*.vectorcraft` in `docs/fixtures/` the same way. For a step's setting, add its `--set`, such as `--set auto_fill_uneven=false` |
| The running dog traced from its photo, with and without `--fewer-points` | M13.51 | `stitch plan docs/fixtures/dog-running-cutout.png --auto --size 100 --colours 9 -o dog-traced.pes`, and again with `--fewer-points`. Both trace with VectorCraft's command line |
| An eye on a body: a white disc 4.4 mm across on a broad fill, with a black disc 1.8 mm across on it, as `main` plans it and with M13.61 | M13.61 | Drawn by hand, each disc its own path stacked on the one under it, or planned from the case `fish` in `crates/stitchcraft-engine/tests/suite/auto_small_details.rs`. TS-13A's abutting badge shows the same rule, and the lettered patch's border, which keeps its column, the rule's limit. Look at whether the black shows whole and round, and whether the white sews in rows with no wheel at its middle |
| Column ends, as `main` plans them and with M13.60 | M13.60 | Planned from the cases in `crates/stitchcraft-engine/tests/suite/auto_column_ends.rs`, which draw each shape in code, or drawn by hand. The bands are 5 mm tall, and a circle cuts the ends of one. The other is cut at 45° at one end. The lines are the zigzag 1.5 mm wide and lines 3 and 5 mm wide turning 90° and 120°. The review set's sunrise and zigzag show the same rules. Look at whether the stitches lie square to the band into each end, and whether fabric shows where 2 legs of a line meet |
| 9 wedges, 1.5, 2.5 and 3.5 mm wide at their base and 8°, 14° and 20° at their tip, at `auto_point_taper_mm` 0 and 2 | M13.62 | Planned from the wedges of `crates/stitchcraft-engine/tests/suite/auto_points.rs`, which draw them in code, or drawn by hand as narrow triangles, in one thread on bare fabric. The review set's sunrise shows the same rule on a fill. Look at whether each tip sews to a point, and whether the narrowed tip pulls in or frays |
| A knots piece with a line 5 mm wide turning by 60° and, over a filled square, 2 columns 3 mm wide meeting at a point and a wedge 3.5 mm wide at its base, 14° at its tip, planned with `--auto`, which sews knots by default since M13.73, and again with `--set auto_short_stitches=above_limit` | M13.64, M13.73 | Drawn in code by the cases of `crates/stitchcraft-engine/tests/suite/auto_pull_in.rs` and `auto_points.rs`, or by hand, in 2 threads, the columns over a fill of the other. Sew both plans on one piece of fabric. Look at the inside of the turn for thread piling up and for a second row of short ends, at where the 2 columns meet for fabric showing, and at whether the wedge's tip still sews to a point over the fill |
| The dog on turf and the running dog traced in 6 threads, each under the logo style and with details last, threaded once at 4.07 to 4.21 fills | M13.74 | `stitch plan docs/fixtures/traced-dog-on-turf-6.vectorcraft --auto --style logo -o turf-logo.pes`, again with `--set auto_details_last=true` in place of `--style logo`, and the same for `traced-dog-running-6.vectorcraft`. Each is threaded 6 times. The thickest spot sews above 4 fills by up to 0.21, which the sew-out checks for a broken needle or shredded thread |
| A sun of 8 rays round a disc, the rays one path drawn crossing the disc, as `main` planned it before M13.78 and with it | M13.78 | `stitch plan docs/fixtures/sun-crossing.svg --auto -o sun.pes`. The rays sew round the disc where they crossed it: check that each ray is covered as before and that no trim moved |
| A sun of 8 rays round a disc, as `main` planned it before M13.82 and with it | M13.82 | `stitch plan docs/fixtures/sun-crossing.svg --auto -o sun.pes`. The rays sew as satin columns over bare fabric where a piece of the base layer lay under them: check that no fabric shows at a ray's end and that the rays don't pucker without it |
| A sun of 8 rays round a disc, and the sample text in a sans serif with capitals 8 mm tall, as `main` planned them before M13.83 and with it | M13.83 | `stitch plan docs/fixtures/sun-crossing.svg --auto -o sun.pes` at each commit, and the text with `stitch lettering` in Poppins at 8 mm. 3 of the rays now sew from their other end, with the same needle points, their underlay and ties included: check that each ray sews as solid from either end and that no lock shows at a ray's tip. Count the jump threads to cut on the text: 23, as on `main`. |
| 2 outlines drawn as strokes, a star 1.5 mm wide and a square 2.4 mm wide, as `main` planned them before M13.92 and with it | M13.92 | `stitch plan docs/fixtures/outlines.svg --auto -o outlines.pes` at each commit, sewn side by side. Each column now sews a tenth of its width past its sides where it sewed 0.4 mm. Measure each stroke's width with calipers against the drawn 1.5 and 2.4 mm, and look for fabric between a column's stitches at its edges |
| The sample text `sass Roses eggs` in Liberation Serif at capitals 7 and 8 mm, and `Sages` over `eggs 2` at 12 mm in Liberation Mono Bold, Liberation Sans Bold and IBM Plex Sans Arabic Bold, as `main` planned them before M15.29 and with it | M15.29 | `stitch lettering "sass Roses eggs" --font LiberationSerif-Regular.ttf --height 7 -o serif7.pes`, and at 8 mm; the bold fonts with `--height 12` and the text `"Sages\neggs 2"`, from the fetched corpus (`cargo xtask corpus --font-files`), at each commit. Measured: the serif at 7 mm sews 932 stitches and 4 jump threads where `main` sewed 1,072 and 11, thickest 2.31 fills either way; at 8 mm 1,096 and 8 where 1,230 and 12, thickest 2.43 where 2.36. The bold texts read thicker: 3.39 where 3.23, 3.56 where 3.24, and 3.54 where 3.19. Look at whether the s sewn as one column reads as an s, and whether the bold texts' S sews too thick |
| The 3 lines `harbor lantern meadows` at capitals 4, 5 and 6 mm in Liberation Serif and in Liberation Sans, as `main` planned them before M15.30 and with it | M15.30 | Made by hand: no font file is in the repository. Set each line with `stitch lettering --height H` at each commit and sew them in one hoop of 100 × 100 mm. Check that the rows fill each stroke edge to edge with no bare fabric inside the letters, that the counters of e, a and o are open at 4 mm, and that the fill stands no higher than the run did. Before: 4,327 stitches and 2.92 fills. With M15.30: 9,412 stitches and 3.01 fills, read by `stitch inspect` |
| Narrow parts as rows, planned as `main` sewed them before M13.97 (`--set auto_narrow_rows=false`) and with the rows, the default | M13.97 | `stitch plan docs/fixtures/rows-letters.svg --auto -o letters.pes` and again with `--set auto_narrow_rows=false`, sewn side by side; the same for a logo and a patch drawn by hand, and for a line of text set with `stitch lettering "harbor lantern" --font SourceSans3-Regular.ttf --height 8 --set auto_base_layer=false` from the fetched corpus. A text with no base layer sews its rows straight onto the fabric, with no underlay of its own. Check that the rows lie flat and cover each letter edge to edge, and that the letters keep their drawn width with 0.2 mm of pull at each row's end. Look at whether thread sewn between letters shows. On the logo and the patch, measure whether the rows stand higher than the satin columns did, and look for the stitches between pieces |
| A traced photo and a line of text, as `main` planned them before M13.98 and with it | M13.98 | Made by hand: no traced photo is in the repository. Trace a photo in 7 colours, 90 mm across, stacked, and plan it with `--auto --style photo` at each commit. Set `stitch lettering "harbor lantern" --font SourceSans3-Regular.ttf --height 8` from the fetched corpus at each commit. Sew each pair side by side. With M13.98 a move longer than 1 mm that would lie on bare fabric or on another thread's stitching is a jump, with its tie-off and tie-in. On the photo, count the jump threads to cut, about 12 more, and look for lines of one colour across another where `main` sewed them. On the text, look at whether thread still shows between letters, and whether the locks at the new jumps raise the small letters |
| The letter pieces, as `main` planned them before M13.99 and with it | M13.99 | `docs/fixtures/letter-pieces-main-c48086ce.pes` is main's file. Plan `stitch plan docs/fixtures/letter-pieces.svg --auto -o letter-pieces.pes` at the commit under test. Sew both side by side. Does each small piece read as a dot of thread, and none sew a knot? |
| A script word, as `main` sewed it before M13.100 and with its letters joined | M13.100 | `docs/fixtures/script-joins-main-fd2d8cac.pes` is main's file and `docs/fixtures/script-joins.pes` the rule's. Sew both side by side. Do the joins lie flat, with no ridge where 2 letters met? Does any letter look smaller than in main's file? |
| A letter and a line of small text with the row ends kept clear, and as `main` sewed them before M13.102 (`--set auto_clear_row_ends=false`) | M13.102 | `stitch plan docs/fixtures/row-ends.svg --auto -o a.pes` and again with `--set auto_clear_row_ends=false`; `stitch lettering "harbor lantern" --font SourceSans3-Regular.ttf --height 4` from the fetched corpus, both ways. Sew each pair side by side. Look at the letters' edges: are they as sharp, with no notch where a row's last needle point moved? Do the needle holes along the edges stand apart? |
| A line of small text with its letters sewn onward, and as `main` sewed them before M13.104 (`--set auto_rows_onward=false`) | M13.104 | `docs/fixtures/letters-onward-off.pes` is main's way and `docs/fixtures/letters-onward.pes` the rule's. Also `stitch lettering "harbor lantern" --font SourceSans3-Regular.ttf --height 4` from the fetched corpus, both ways. Sew each pair side by side. Count the threads to cut by hand on each. Note any short thread between the letters that shows, and any upright edge that sews uneven. Look for bare cloth along the flat tops and feet, where the route's travel ran before. |
| Pebbles on sand in the photo style, and as `main` sewed them before M13.108 (`--set auto_tour=false`) | M13.108 | `stitch plan docs/fixtures/photo-order.svg --auto --style photo -o whole.pes`, and again with `--set auto_tour=false`. Sew each and count the threads to cut by hand. Time the cutting. Look for a ridge where a run lies under a leaf, and for a bump on any pebble. Then sew one of the photos of MC-8 both ways. |
| Thin strips that stack, each reaching its whole overlap and reaching less near the thick spots, and 2 photos the same way | M13.110 | `stitch plan docs/fixtures/thin-strips.svg --auto --style photo --set auto_thick_cap_fills=50 -o less.pes`, and again with `--set auto_thick_warn_fills=20` for the whole overlap: 3.67 since M13.114, and 4.63 fills. Then the photos b33 and k06, whose files are kept outside the repository: b33 sews 3.91 fills where it sewed 4.45, and k06 3.90 where it sewed 4.18. Sew each pair side by side. Pull the cloth hard both ways at the thick spot and look for cloth between the strips. Listen there for the needle thumping, and look for a broken needle or shredded thread |
| A photo planned again near its thick spots alone, and as `main` sewed it before M13.114 | M13.114 | The photo k06, whose file is kept outside the repository: `stitch plan` it with `--style photo --size 120` at each commit. Its top edge sews 4.4 fills before and 3.7 with it, along 40 mm. Sew both. Does the needle deflect or the thread shred along that edge? Then look at the same edge for bare fabric: near the thick spots the strips only meet |
| A photo over 9 thread changes in 8 colours, and laid again in 7 as `main` sewed it before M13.112 | M13.112 | The photo b33, whose file is kept outside the repository: `stitch plan` it with `--style photo` and no `--size` at each commit. The new file has 9 thread changes for 8, and 3.9 fills on its thickest spot for 4.2. Sew both. Time the rethreading. Does the eighth colour show from half a metre? Look for the area that `SC-I1212` counts |
| A photo of a dark animal laid in favour of the animal, and as `main` sewed it before M13.118 | M13.118 | The photo p16, a dark dog whose file is kept outside the repository: `stitch plan` it with `--style photo --size 90` at each commit. `SC-I1214` says that the second picture sews. Then `conformance/fixtures/cutout/dog-running.jpg` with `--size 40`. Sew each pair side by side. Do the eyes, the nose and the muzzle read from half a metre? Can you see the light in each eye, or is it lost in the pile? Look at the background: does a colour it lost show? Count the threads to cut by hand on each |
| A thing on white paper given without a style, and as `main` sewed it before M13.120 | M13.120 | Photograph a small coloured thing on a sheet of white paper that fills the picture, by a window: no such photo is in the repository. `stitch plan` it with `--size 90` and no style at each commit. `SC-I1217` says that the paper is left out. Sew both on a coloured fabric. Is the outline clean, or do row ends stand out from it? No outline is sewn round it. Look for a pale rim, for bits of the shadow and for parts of the thing that are missing |
| A logo in its own colours, and in the machine's threads as `main` traced it before M13.107 | M13.107 | Draw the left logo of `docs/fixtures/logo-colours.svg` as a PNG file 900 pixels wide and `stitch plan` it with `--size 80` at each commit. Lay the spool nearest each colour of the printed list beside the drawing before you thread. Sew both. Which one would a customer take for the logo? Note each spool and how far it is from its colour |
| A small word whose letters all sew, and as `main` sewed it before M13.116 (`--set auto_fill_uneven=true`) | M13.116 | `stitch plan docs/fixtures/small-word.svg --auto --set auto_ignore_background=false --set auto_fill_uneven=false -o word.pes`, and again with `true` for the last setting. The first has 9 letters and the second 7. Sew both. Read the word from half a metre. Look at the hole of the A and at the gaps between the letters: does the thread close any? Pull the cloth and look for fabric beside a letter |
| 2 small words with their letters kept open, and as `main` sewed them before M13.117 (`--set auto_open_letters=false`) | M13.117 | `stitch plan docs/fixtures/small-letters-open.svg --auto -o open.pes`, and again with `--set auto_open_letters=false`. Sew both side by side. Read each from half a metre. Look for cloth between the letters and in the holes of the O and the A: does the pull of upright rows close what level ones left open? Look at the thread at the letters' feet: does it show more than a jump cut by hand? Bend the cloth both ways and look for a row that lifts at a letter's foot |
| 2 words of letters 2.8 mm high sewn as lines of thread, and as rows (`--set auto_line_letters_mm=0`) | M13.142 | `stitch plan docs/fixtures/small-letters-lines.svg --auto -o lines.pes`, and again with `--set auto_line_letters_mm=0`. Sew both side by side, on a firm woven cloth and on a knit. Read each from half a metre. Look for strokes that sink into the cloth or pull aside, and rub the letters: does a stitch come loose? |
| A small word in italics whose rows lean with it, and one with level rows (`--set auto_open_letters=false`) | M13.142 | `stitch plan docs/fixtures/leaning-letters.svg --auto -o lean.pes`, and again with `--set auto_open_letters=false`. Look along the sides of the letters for stairs |
| A small word drawn in 2 blues, sewn in one thread, and each shade as drawn (`--set auto_whole_letters=false`) | M13.143 | `stitch plan docs/fixtures/letters-2-shades.svg --auto -o whole.pes`, and again with `--set auto_whole_letters=false`. Sew both side by side. Read each from half a metre. Is the second stiff, and does its lighter blue show at all? |
| A word of 2.9 mm with a line round its letters, sewn without the line, and each shade as drawn (`--set auto_whole_letters=false`) | M13.145 | `stitch plan docs/fixtures/letters-lined.svg --auto --set auto_fill_uneven=false -o lined.pes`, and again with `--set auto_whole_letters=false`. Sew both side by side, on a firm woven cloth and on a knit. Read each from half a metre. Does cloth show in the holes of the o and the d? |
| A shield whose areas sew at angles apart, and with level rows (`--set auto_turn_fills=false`) | M13.149 | `stitch plan docs/fixtures/touching-fills.svg --auto -o apart.pes`, and again with `--set auto_turn_fills=false`. Sew both side by side, on a firm woven cloth and on a knit. Are the 2 blues told apart from half a metre? Does the cloth pucker less in one, and does it show along an edge between 2 areas? Look for ribs in the blue on the right, where the base layer lies under slanted rows |
| Lines with round ends, and with square ends | M13.81 | `stitch plan docs/fixtures/round-ends.svg --auto -o round.pes`, on a firm woven cloth. For square ends, set `round_ends` to `none` on the lines. Do the ends of the lines 2, 3, 3.5, 4 and 5.6 mm wide look round? Does the thread pile up at a tip, where the stitches are 0.8 mm long, or does cloth show beside it? |
| A thin black line between areas sewn after it | M13.155 | `stitch plan docs/fixtures/thin-lines.svg --auto -o lines.pes`, on a firm woven cloth and on a knit. Look at the black line from half a metre: does it show all along? Then look close by for cloth beside it, where the red and the blue keep back. The ring round the gold disc should be as wide on all sides |
| A badge with a hairline round it in a colour it has nowhere else | M13.156 | `stitch plan` of a flat JPEG file of a badge with a dark hairline round its border, at 100 mm. Look along the border: is its edge clean all round, without short pieces of another thread? |
| A word on a machine that cuts its jumps | M13.165 | `stitch plan` of a picture of a word in letters 6 mm and 15 mm high, `-p brother-pe900-5x7` or the profile of another machine that cuts, with its jump stitch trimming on and set to 5 mm. Is every thread between the letters cut? Do the knots show on the letters of 6 mm? |
| A cartoon with thin black outlines, as an SVG file | M13.160 | `stitch plan` of an SVG drawing with ink lines 0.4 to 0.8 mm wide, with `--auto`, and again with `--set auto_fill_uneven=true`. Do the lines lie clean on the edge between 2 fills, without fabric showing beside them? |
| A badge drawn in 2 near blacks or 2 yellows, sewn in one thread for each pair, and with both kept | M13.144 | `stitch plan` of a flat drawing for which `SC-I1213` says that colours sew in one, and again with `--keep-colour` and the colour that joined. Sew both side by side. From half a metre, can the 2 threads of the second be told apart? |
| A photo of a sewn patch in the patch style, and as `main` sewed it before | M13.146 | Made by hand: no photo of a patch is in the repository. Photograph a patch of your own on white paper, and `stitch plan patch.jpg --style patch --size 90 -o patch.pes`, and again without the style. Sew both side by side on a firm woven cloth. From half a metre, do its letters read? Look closely at the border: does it close all the way round? Hold the patch beside it and compare each thread. |
| A patch with 2 touching frames in satin, and as `main` sewed it before M13.121 (`--set auto_satin_frames=false`), and frames 1 and 5 mm wide on bare cloth | M13.121 | `stitch plan docs/fixtures/satin-frames.svg --auto -o frames.pes`, and again with `--set auto_satin_frames=false`. Then a frame 1 mm wide and one 5 mm wide, each round a room of 20 mm, both ways. Sew the pairs side by side. Which border looks better from half a metre? Look for cloth between the 2 frames at the corners. Measure the thin frame's width against the file: how far does it pull in? Pull a fingernail over the wide one: do its long stitches catch or loosen? Bend the cloth at a corner and look for a hard spot |
| An SVG drawing's dashes, dots, arrowhead and see-through colours | M8.15 | `stitch plan docs/fixtures/svg-features.svg --auto -o svg.pes`. Sew it on plain cloth and cut the jump threads between the dashes. Do the 3 dashes and the 5 dots read as a dashed and a dotted line from half a metre, and does each dash hold when you pull its ends gently? In the thin ring of dashes, does a gap of 1.7 mm still show? Does the arrow's head cover the end of its line? |
| 2 touching frames on a ground, the ground 0.4 mm under them, and 1 mm as `main` sewed it before M13.125 (`--set auto_column_overlap_mm=1`) | M13.125 | `stitch plan docs/fixtures/satin-frames-ground.svg --auto -o ground.pes`, and again with `--set auto_column_overlap_mm=1`. Sew the pair side by side, on the cloth and stabilizer you use for patches. Look along the inner edge of the gold frame, at the corners first: does cloth show between it and the cream ground? If it does, measure the widest gap, since 0.4 mm is then too little. Bend both at a corner: is the one with 1 mm the harder? |
| Lines as people draw them, sewn clean, and as `main` sewed them before M13.127 (`--set auto_clean_lines=false`) | M13.127 | `stitch plan docs/fixtures/drawn-lines.svg --auto -o lines.pes`, and again with `--set auto_clean_lines=false`. Measure the black outlines with a ruler: they are drawn 2.5 mm wide. Do the clean ones still cover that much, or is 0.15 mm a side too little for the pull? Look along the black lines on the yellow arch and the red sign: does cloth show between a line and its fill? By measure it does once the thread pulls in by 0.8 mm or more. Look where the upright line of the T ends on the level one, and at the tip in the middle of the black shape: is there a gap or a hard spot? |
| An outline drawn twice, sewn once, and both lines as before M13.168 (`--set auto_clean_lines=false`) | M13.168 | `stitch plan docs/fixtures/line-twice.svg --auto -o screen.pes`, and again with `--set auto_clean_lines=false`. Sew both side by side. Is the frame's edge smooth all the way round, and does it still look as heavy as it is drawn? Bend the cloth at the frame: which of the 2 is the harder? |
| A word joined at the letters' feet, drawn and as text, and as `main` sewed it before M13.122 (`--set auto_join_letters=false`) | M13.122 | `stitch plan docs/fixtures/joined-letters.svg --auto -o foot.pes`, and again with `--set auto_join_letters=false`. Then `stitch lettering "Pine Hill" --font Font.ttf --height 5`, with a font file of your own, and again with `--height 10`, each both ways. Sew each pair side by side and cut only the threads that you would cut on a gift. Read each from half a metre. Do the threads at the feet pass for part of the word, or for a line under it? Count the threads you cut on each. Look at the gap under the dot of the i: does the thread that crosses it show? |
| 2 words round a badge, joined along the line they stand on, and as `main` sewed them before M13.122 (`--set auto_join_letters=false`) | M13.147 | `stitch plan docs/fixtures/letters-round-a-badge.svg --auto -o round.pes`, and again with `--set auto_join_letters=false`. Sew both side by side and cut no thread by hand. Does the thread between the words show less at the letters' feet, and does any thread catch on a finger? |
| Small words with their thin letters and dots, and as `main` sewed them before M13.126 (`--set auto_keep_letters=false`) | M13.126 | `stitch plan docs/fixtures/thin-letters.svg --auto -o thin.pes`, and again with `--set auto_keep_letters=false`. Then `stitch plan docs/fixtures/small-dots.svg --auto -o dots.pes`, 4 letters i with dots of 0.38, 0.25, 0.18 and 0.13 mm². Sew all 3 on woven cloth and on a knit. Down to which size does a dot hold, or does it sink into the cloth or pull out under a fingernail? Is it a dot or a knot? Read the words from half a metre. Look at the stem of each i: does the thread that goes up it to the dot show? Look for a bird's nest under the dots |
| The width of sewn thread. Bars of 1 to 4 mm, gaps of 0.5 to 1.2 mm and a word at 9 and 6 mm, 4 times with the needle at another place, and a square of 20 mm | M13.137 | `margins.pes`, 102.6 × 145.2 mm in one dark thread, 10,353 stitches, is with the owner and in no folder of the repository. In A the needle goes down 0.2 mm outside the drawn edge, as rows ended before M13.137, in B on it, in C 0.1 mm inside, the default now, and in D 0.2 mm inside. These are `auto_extra_width_mm` 0.4, 0.2, 0.1 and 0. Snip the threads, then measure in the middle of a bar. How wide and high is the square? How wide is the upright 4 mm bar in A to D, and how high the level one? In which letters does cloth show in the gap of 0.5 mm, and in the one of 0.8? Which small word reads best, and does any show cloth inside its strokes? Note the cloth and the stabilizer. The part whose bars measure 4 mm gives the default |
| A logo on white paper with its paper left out, and the white in its frame sewn and left bare | M13.129 | `stitch plan docs/fixtures/paper-round-a-logo.svg --auto -o paper.pes`, and again with `--set auto_paper=inside`. Sew both on a dark cloth. Are the holes of O and D clean, or does the cloth pucker in them? Look at the red O in the frame: the white lies whole under it now. Does it sew thicker or stiffer than the letters on bare cloth? Which of the 2 frames would you wear? |
| A logo with its navy ground sewn, and left out for navy cloth | M13.138 | `stitch plan docs/fixtures/coloured-ground.svg --auto -o ground.pes`, and again with `--set auto_paper=any`. Sew the first on light cloth and the second on navy. On the first, does the cloth pucker under the ground, and are the holes of O and D open? Look for light cloth at the letters' edges. On the second, does the bare cloth inside the gold ring pucker? |
| A logo with grain, cleaned, and as `main` took it for a photo before M13.131 (`--style photo`) | M13.131 | `stitch plan` of a logo for which `SC-I1220` is said, and again with `--style photo`. Sew both side by side. Read its small letters from half a metre, and count the spools of each |
| A pet photo whose eyes sew before the fur round them, and after it | M13.139 | Made by hand: no traced photo is in the repository. Trace one with `stitch plan pet.png --traced pet.vectorcraft -o pet.pes`, and plan the document with `--auto --set auto_details_first=true` and with `=false`. Look for cloth between an eye and the fur, and at whether the eyes are as large both ways. Count the threads cut by hand |
| Shapes of one colour joined by runs on that colour, and as `main` sewed them before M13.132 | M13.132 | `stitch testsheet TS-13B -o TS-13B.pes`, at each commit. In the top half, look at whether a run on its own colour shows as a ridge or a line from half a metre. Count the threads cut by hand |
| 4 navy squares round a red disc with a stop before the long jumps, and as `main` sewed them before M13.105 (`--set auto_stops=0`) | M13.105 | `stitch plan docs/fixtures/jump-stops.svg --auto --set auto_base_layer=false -o stops.pes`, and again with `--set auto_stops=0`. At each stop press the start button and keep the thread. Check that the machine cuts at every stop and shows it as a step of the same colour. Measure the tails it leaves on both sides of a cut. Pull them: the tie-off before the stop and the tie-in after it should hold. Look for a tail on top. Count the presses against the threads to cut on the other file |
| Lines 3 and 3.5 mm wide with corners of 45° and 90°, mitred and as `main` sewed them before M13.90 (`--set auto_mitred_corners=false`) | M13.90 | `stitch plan docs/fixtures/line-corners.svg --auto -o corners.pes` and `stitch plan docs/fixtures/line-corners-angles.svg --auto -o angles.pes`, and each again with `--set auto_mitred_corners=false`. On both files look at the outer edge of each corner for a notch or a loose stitch, at the divider for a slit, and at the inner corner for a hard spot. Bend the cloth at the divider. On the flag find where the border closes: count the needle holes there and look for a slit across it. A slit says that 0.3 mm short of the start is too far for the cloth |
| A landscape drawn in layers, as `main` planned it before M13.86 and with it | M13.86 | `stitch plan docs/fixtures/layered-landscape.svg --auto --style photo -o landscape.pes`, at each commit, and again with `--style logo`. With M13.86 the photo style sews the sky, the lowest shape, under the whole picture, where `main` left it out. Look at whether the sky lies flat and covers the fabric between the hills, the sun and the tree, and whether the whole picture puckers more for the layer under it |
| A photo traced in layers, filled whole, as M13.86 planned it and with M13.89 | M13.89 | Made by hand: no traced photo is in the repository. Trace a photo in 7 colours, 90 mm across, stacked, and plan it with `--auto --style photo` at each commit, and again with `--set auto_stitch=auto`. `stitch plan docs/fixtures/layered-landscape.svg --auto --style photo` shows the rule on the tree's trunk. Look at whether the narrow patches, filled, lie flat in the rows of the patches round them, and at the thickest spot that `stitch inspect` names, which rose by up to 1.07 fills on the photos measured |
| A brush stroke whose lower side runs on as a hair of no width | M13.75 | `stitch plan docs/fixtures/brush-tail.svg --auto -o tail.pes`. On `main` before M13.75 the plan was refused |
| A traced dog with `stitch:keep` marks, one with a `stitch:guide` line, and a leaf with a guide | M13.39, M13.24 | Made by hand in VectorCraft: no file of the repository has a mark or a guide |
| The word `Camp Elk 47` and the letters s, v and 7 in a font file, at capitals 12 and 25 mm | M15.3 | `stitch lettering "Camp Elk 47" --font SourceSans3-Regular.ttf --height 12 --trim word -o camp.pes`, and `"sv7"` at 25 mm, from the fetched corpus (`cargo xtask corpus --font-files`). Look at the s cut at its corners: whether its pieces meet cleanly at each cut, and whether the fans at its bends pile thread up. Look at whether a word that mixes satin and runs reads evenly |
| The word `aCa` in a font file at capitals 25 mm, as `main` planned it before M15.15 and with it | M15.15 | `stitch lettering "aCa" --font LiberationSerif-Regular.ttf --height 25 -o aca.pes`, from the fetched corpus (`cargo xtask corpus --font-files`), at each commit. Look at whether both a's sew alike, and whether their fills now have an underlay under them where before the C's base layer took it |
| The word `fjord café` in a font file at capitals 6 and 25 mm, as `main` planned it before M15.8 and with it | M15.8 | `stitch lettering "fjord café" --font Sancreek-Regular.ttf --height 25 -o fjord.pes`, and at 6 mm, from the fetched corpus (`cargo xtask corpus --font-files`), at each commit. Look at whether any run inside a glyph shows beside the columns sewn after it, and whether the glyphs sew thicker where runs lie |
| The word `Camp Elk` at capitals 8 mm in a font file whose stated capitals' height `SC-W1132` sets aside | M15.17 | `stitch lettering "Camp Elk" --font FONT.ttf --height 8 -o elk.pes`, with a font of the fetched corpus (`cargo xtask corpus --font-files`) for which the command says `SC-W1132`. Measure the sewn E with a ruler: it should stand 8 mm tall |
| The lettering sheet's small letters: `Camp Elk` and `fjord café` at capitals 8 mm in a serif, a sans and a brush script font file, as `main` planned them before M15.7 and with it | M15.7 | `stitch lettering "Camp Elk\nfjord café" --font FONT.ttf --height 8 -o small.pes` with Liberation Serif, Poppins and Kaushan Script from the fetched corpus (`cargo xtask corpus --font-files`), at each commit, sewn side by side. The small letters now sew as satin columns where `main` ran hollow outlines or filled stems. The brush script sews slimmer than on `main`, because pull compensation follows the width: measure a stem of each with calipers. Look at whether the narrow columns cover, whether the counters close, and whether the brush script's strokes read too thin |
| The lettering sheet's ends: `Cs,` at capitals 16 mm in Poppins, as `main` planned them before M15.6 and with it | M15.6 | `stitch lettering "Cs," --font Poppins-Regular.ttf --height 16 -o ends.pes` from the fetched corpus (`cargo xtask corpus --font-files`), at each commit, sewn side by side. `main` fills the C, and M15.6 sews it as one column ending flat along its cuts. Look at whether the flat ends cover their cuts |
| The edge of small letters sewn both ways, on the lettering sheet: `Camp Elk` and `fjord café` at capitals 8 mm in a serif and a sans font file, as `main` sews them and as an even zigzag | M15.19 | `stitch lettering "Camp Elk\nfjord café" --font LiberationSerif-Regular.ttf --height 8 -o serif.pes`, and again with `--set auto_even_zigzag_below_mm=2.5 --set auto_even_zigzag_open=true`, then the same with `Poppins-Regular.ttf`, from the fetched corpus (`cargo xtask corpus --font-files`). Look at the needle holes along the edge of the stems: in pairs as `main` sews them, evenly apart as an even zigzag. Look at whether the stems end square and reach their ends, and at the jump threads, which the even zigzag adds where a column now ends on its first rail. Also sew a ring 1.5 mm wide, a circle 12 mm across stroked 1.5 mm wide, with `stitch plan ring.svg --auto` and again with `--set auto_even_zigzag_below_mm=5`: look where it starts and ends, which the even zigzag sews thinner |
| Small letters sewn as lines keep every stroke: `fjord Vivid jig` at capitals 5 mm in Playfair Display and 4 mm in Liberation Serif, and at 8 mm in Noto Sans Condensed sewn as lines, as `main` planned them before M15.23 and with it | M15.23 | `stitch lettering "fjord Vivid jig" --font PlayfairDisplay.ttf --height 5 -o vivid.pes`, the same with `LiberationSerif-Regular.ttf` at 4 mm, and with `NotoSans-CondensedSemiBold.ttf` at 8 mm with `--set auto_min_lettering_column_mm=3`, from the fetched corpus (`cargo xtask corpus --font-files`), at each commit, sewn side by side. On `main` the V and v lose an arm, the f of the condensed face its hook (it reads rjord), and the i and j their dots. Look at whether every stroke sews, and whether each dot sewn as a small ring reads as a dot or as a blot |
| Hexmira in Small Font at 8 and 10 mm, made bolder | M14.9 | `stitch lettering "Hexmira" --font FOLDER --height 8 --widen-percent 10 -p brother-pe800-4x4 -o hexmira.pes`, at each height and at 0, 10 and 20 %. Barstitch Bold with its pull compensation scaled to the height is made by hand |
| Words on a cream field (Hexmira at 8 and 10 mm, Hexmira 7.6 mm tall, and VOLKAR in Barstitch Bold 12.5 mm tall) | M14.9, M13.50 | Made by hand: a cream field drawn 3 mm round the word, with the word set on it as text |
| Bars and rings 6, 8 and 10 mm wide | M13.54 | `bar-8mm.svg` and its relatives from the commands after this table |
| The test piece of 12 tiles under satin columns | M13.55 | Made by hand. Its tiles are fills 20 mm wide in navy and in orange, with a black satin column along each tile's top, straight on some tiles and curved on the others, in widths from 2 to 6 mm. No file of the repository draws it |
| 2 mirrored leaves, a crescent and 2 rays, once as `main` plans them and once with M13.59 | M13.59 | `one-shape.svg` from the commands after this table, `stitch plan one-shape.svg --auto -o one-shape.pes` at each commit. Look at whether the leaves sew alike and whether the crescent's fill and outline reach its points with no seam. The rays sew as on `main`, blunt at their points, for the step that will point a column |
| A cream fill with a navy line round it on a broad navy fill, with a gold square beside them, threaded once a thread and as before | M13.63 | `one-pass.svg` from the commands after this table, `stitch plan one-pass.svg --auto -o one-pass.pes`, and again with `--set auto_thread_once=false` into `one-pass-off.pes`. Count the threadings: 3, and 4 with the setting off |
| The smooth-edges test piece: lines 3 mm wide drawn as a mug's handle, a ring and a sharp corner | M13.58 | `edges.svg` from the commands after this table, planned with `--auto` into `edges.pes`, and again with `--set auto_short_stitches=crowded` into `edges-today.pes`. Sew both on one piece of fabric. Check each inside edge for a second row of short ends, each outside edge for fabric showing between the stitches, and the corner for thread piling up |
| Satin columns meeting, as `main` plans them and with M13.57: bars 2 to 4 mm wide side by side in pairs, with 2 rings round each other | M13.57 | `stitch plan docs/fixtures/joins.svg --auto -o joins.pes`, and again with `--set auto_column_reach_mm=1` into `joins-1mm.pes` |
| A circle 40 mm across, its fill in one colour and a 2 mm stroke round it in another | M13.8 | Made by hand in VectorCraft, without StitchCraft effects. `stitch plan circle.vectorcraft -o circle.pes`, and again with `--no-auto` |

The arc, the bars and the rings of M13.54, the smooth-edges piece of M13.58, M13.59's shapes and M13.63's piece, each written by one command from nothing but the command
itself:

```sh
printf '<svg xmlns="http://www.w3.org/2000/svg" width="80mm" height="40mm" viewBox="0 0 80 40"><path fill="#3a7d44" d="M16.5 10Q8 5 2 11Q9 16 16.5 10Z"/><path fill="#3a7d44" d="M17 15Q25 9 32 14Q25 20 17 15Z"/><path fill="#f4d9a0" d="M45 3Q22 18 45 33Q38 18 45 3Z"/><path fill="#e8a900" d="M55 30L56 8L57 30Z"/><path fill="#e8a900" d="M62.2 30L63 10L63.8 30Z"/></svg>\n' > one-shape.svg
printf '<svg xmlns="http://www.w3.org/2000/svg" width="110mm" height="60mm" viewBox="0 0 110 60"><path d="M 10 55 A 45 45 0 0 1 100 55" fill="none" stroke="#000"/></svg>\n' > arc.svg
printf '<svg xmlns="http://www.w3.org/2000/svg" width="72mm" height="44mm" viewBox="0 0 72 44"><path fill="#1d3557" d="M2 2H58V42H2Z"/><path fill="#1d3557" fill-rule="evenodd" d="M15.2 11.2H44.8V32.8H15.2Z M16 12H44V32H16Z"/><path fill="#f4e8c9" d="M16 12H44V32H16Z"/><path fill="#e8a900" d="M62 32H70V42H62Z"/></svg>\n' > one-pass.svg
for w in 6 8 10; do
  awk -v w=$w 'BEGIN { printf "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"60mm\" height=\"20mm\" viewBox=\"0 0 60 20\"><path fill=\"#0a55a3\" d=\"M5 %gH55V%gH5Z\"/></svg>\n", 10 - w / 2, 10 + w / 2 }' > bar-${w}mm.svg
  awk -v w=$w 'BEGIN { R = 20 + w / 2; r = 20 - w / 2; printf "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"60mm\" height=\"60mm\" viewBox=\"0 0 60 60\"><path fill=\"#ed171f\" fill-rule=\"evenodd\" d=\"M%g 30A%g %g 0 1 0 %g 30A%g %g 0 1 0 %g 30Z M%g 30A%g %g 0 1 1 %g 30A%g %g 0 1 1 %g 30Z\"/></svg>\n", 30 + R, R, R, 30 - R, R, R, 30 + R, 30 + r, r, r, 30 - r, r, r, 30 + r }' > ring-${w}mm.svg
done
printf '<svg xmlns="http://www.w3.org/2000/svg" width="90mm" height="40mm" viewBox="0 0 90 40"><g fill="none" stroke="#0a55a3" stroke-width="3"><path d="M 11 13 A 8 8 0 1 1 11 27"/><circle cx="45" cy="20" r="12"/><path d="M 66 34 L 75 6 L 84 34" stroke-linejoin="miter"/></g></svg>\n' > edges.svg
```

## MC-8: the steps and their checks

Before MC-8, cases answer the TS-13 checks that its stitches can, and count the jump threads that later
stitches sew down ([image to embroidery › Testing](../design/image-to-embroidery.md#testing)). The sew-out
answers the rest, and shows whether those threads show. On 2026-11-01 TS-13B's digitized T 4 mm tall
gained the arm of its bar that it had lost, and the leg of its A 6 mm tall that sewed as a line became a
column like the other. M13.12 then changed what the digitized halves of TS-13A and TS-13B sew, as the
pictures' layers are flattened before they are digitized. It also added TS-13D. Check that each sheet's
stitches number as the [test-sheet reference](../user/reference/test-sheets.md) says. On 2026-11-08 a narrow part's column
stopped running along its cut into one of the cut's corners, where it sewed a fan of stitches and left
fabric bare beside it. The column now ends along the whole cut. TS-13C's digitized star then sews its
right-hand point from its tip to its cut. At MC-8, look at each point's end along its cut for fabric
showing at the cut's corners. Later that day M13.15 measured the column's width inside its own outline,
and made an open column's rail cut across the outline's slivers narrower than a thread. TS-13B's word
4 mm tall then sews the outer legs of its M as satin columns, 1.05 mm wide where the M's middle strokes meet
them. Do they sew as cleanly as the triple runs beside them, and does the M keep its shape?

Lettering sews from M14.2, before TS-14 is drawn. Until then, sew a word in Ink/Stitch Small Font at the
ends of its range on the PE800, from a copy of Ink/Stitch's font folder:
`stitch lettering "Stitch" --font small_font --scale 70 -o small.pes` for its least height, 3.6 mm, and
`--scale 300` for its greatest, 15.2 mm.

- At 3.6 mm, does every letter read, and do the stitches that join the letters on the fabric show?
- At 15.2 mm, do the satin columns cover, and how long do the jump threads between the letters take to cut?

From M14.3, sew 2 more on the PE800. `stitch lettering "Hello\nWorld" --font small_font --scale 200 -o lines.pes`
sews its second line back from where the first ended. With `--path arc.svg --scale 300`, `Hello` follows the
kit's arc.

- Between the 2 lines, is the thread as short as the picture draws it, and does the second line, sewn from
  the right, look like the first?
- On the arc, do the letters stand evenly, and do the columns of a turned letter cover as those of an
  upright one?

From M14.4, sew a name typed in VectorCraft on the PE800. Type 2 lines as point type, apply
**Effect › Plug-ins › StitchCraft Lettering** with Size 150, and export to PES.

- Does the text sew where it stands in the document, beside a shape drawn next to it?
- Is 7.6 mm the height you expected from the dialog, without a picture of the font on the canvas?

From M14.5, sew a lettered patch twice on the PE800. The first has its word traced as shapes. The second
is the same picture planned with `--text` round the word, in Ink/Stitch Small Font
([letter a picture](../user/how-to/letter-a-picture.md)).

- Which word reads better at 10 mm, and which at 6 mm and below?
- Is the field whole under the lettering, with no fabric showing round a letter?
- Does a word set smaller to fit its place (M13.150) still read, down to the smallest height the font sews at?

From M13.151, sew REFUELING SQ 4 times on the PE800 in 40-weight thread: traced, and in Glacial Tiny, each with capital
letters 3 and 4 mm tall. Sew the lettering at 3 mm once more in 60-weight thread with a size 8/60 needle.

- Which can be read at arm's length? Is a letter closed or a thread broken?
- Does Glacial Tiny need the thin thread its author asks for, or does ordinary thread do?
- From what height does the traced word read as well as the font?

From M14.7, sew a drawn badge with a word typed on it, as text, on the PE800. Plan the SVG file with
`--auto` and Ink/Stitch Small Font in the font folder.

- Does the word stand where the drawing has it, and is its height the one the note gave?
- Is Small Font's word, beside the drawing's typeface, a word you would sew, or would you rather have had
  the text left out?
- Does the lettering stand where the picture has the word, and is it as tall?
- Are Small Font's strokes too light beside the drawn letters?

From M14.8, sew the word MATCH 3 times at 15 mm on the PE800: traced as shapes, in Ink/Stitch Small Font
and in Barstitch Bold. `stitch lettering "MATCH" --font FOLDER --height 15` sets each font.

- Which font's strokes look like the traced letters'?
- Do Barstitch Bold's wide columns pull the fabric in, or sew too thick where 2 strokes meet?
- At 10 mm, where only Small Font sews, is the word too light beside the traced one?

M14.9 built `--widen-percent`, off by default, and plans its choice for bold lettering under the heights
Barstitch Bold sews ([design](../design/image-to-embroidery.md#bold-letters-under-the-bold-fonts-heights)).
At MC-8, sew the made-up word Hexmira at 8 and at 10 mm, each alone and on a cream field 3 mm round it,
side by side. Small Font sews with `--widen-percent` at 0, at 10 and at 20, in files made by the setting
itself for the 4 × 4 in hoop. Beside it sew Barstitch Bold set at that height and Barstitch Bold with its pull compensation scaled to the
height. The automatic choice's limits, 20 % and from 8 mm, wait for this sew-out.

- Which reads as bold as the traced block letters of the lettered patch?
- Are the counters of the a, the e and the R open, or filled with thread?
- Do Barstitch Bold's letters touch, and does a word in it still read?
- At 8 mm and 20 %, the narrowest gap between 2 of Small Font's letters is 1.0 mm by M14.9's measure, where
  it is 1.5 mm unwidened. Do the letters still stand apart in thread, or do they touch?
- Is the widened Small Font stiff or thick where its strokes meet, against today's?

MC-8 also sews one of the owner's traced dogs, `docs/fixtures/traced-dog-running-9.vectorcraft`, 100 mm
tall: `stitch plan docs/fixtures/traced-dog-running-9.vectorcraft --auto -o dog.pes`. Does the fur read as
fur, the face and the eyes as hers, and do its jump threads, which the PE800 doesn't cut, take long to
snip? 3 rows of its fills show beside thin lines of fur of another colour (M13.18): do they show?

MC-8 also sews a photo in colours of its own (M13.106), one the owner chooses.
`stitch plan photo.jpg --style photo --size 90 -o photo.pes` writes it. For each thread, take the spool nearest
the colour in the list. Does it look like the photo from half a metre, and is a spool found near each colour?
Choose a photo of an animal's face, for M13.110. Do the 2 eyes match, does the fur read as fur, and are any of
the small patches lost in the fabric or stiff?

M13.27 changed what the dog sews: 2 blobs of its fur that sewed as satin columns are fills now, as a small
star is ([which stitch a shape gets](../design/image-to-embroidery.md#which-stitch-a-shape-gets)). MC-8 also sews the demo's badge, `web/templates/alpine-night.svg`, twice:
`stitch plan web/templates/alpine-night.svg --auto -o badge.pes`, and the same with
`--set auto_fill_outline=false`.

- Do the 2 stars, 5.3 and 4 mm across, read as stars of 4 points when they are filled?
- With the outline, are the stars' points sharper, and is the run round the moon and the mountains on the
  fill's edge or beside it?

M13.8 changed what a VectorCraft document sews without a switch. It is digitized automatically, as `--auto`
digitized it. `--no-auto` sews it as drawn
([the default](../design/image-to-embroidery.md#automatic-digitizing-by-default)). A stroke round a fill
sews thicker by default, as a satin column on the fill's edge: the drawn reader fixture went from 2.74 to
3.85 fills. MC-8 sews the kit's drawn circle, once with
`stitch plan` and once with `--no-auto`. Does the column on its edge sew stiff or pucker, and is the
default the one to keep?

M13.31 moved the 2 buttons of TS-13D to a sheet of their own, TS-13E, so that VectorCraft exports each
sheet with room in its budget ([compatibility gate](../design/compatibility-gate.md#level-a--abi-contract-fast-minutes)).
No rule changed.

M13.28 changed what every automatic design sews: each fill sews an outline now
([an outline round a fill](../design/image-to-embroidery.md#an-outline-round-a-fill)).

- Does the moon's outline, 18 stitches round a circle 9.6 mm across, read as round?
- M13.17 runs the thread under shapes sewn later in place of 13 of the dog's jumps, and of one of the
  badge's ([runs in place of jumps](../design/image-to-embroidery.md#runs-in-place-of-jumps)). Does a run show through the shape over it, as a ridge or
  as a darker line under a light thread? Does one peek out at the edge of a fill?
- On the dog, do the outlines sharpen the fur's edges or draw lines that the photo doesn't have?
- An outline sews through a stretch of its edge under a later shape. Does that run show through the shape
  that covers it, or raise it?

M13.22 changed the order that the digitized halves of TS-13A, TS-13C and TS-13D sew in, and the dog's.
The elements now sew in the order that changes thread least
([sewing order](../design/image-to-embroidery.md#sewing-order)), which MC-8 checks:

- Count the dog's rethreads at the machine. Do they match the colour changes that `stitch inspect dog.pes`
  gives, and is each thread's turn as long as the plan says?
- Some satin columns now sew before the fill beside them and reach 1 mm under it, where every column sewed
  after its fill. Along the dog's columns of fur, does the fill's edge show on the column, or fabric
  between them?
- A thread that sews once jumps where it changed before. Are the dog's long jump threads, some across the
  whole design, in the way of the stitches sewn after them, or sewn down by them?

M13.21 changed what the digitized halves of TS-13A and TS-13C sew, and what the dog sews. Automatic digitizing now chooses a part's stitches from its geometry
([which stitch a shape gets](../design/image-to-embroidery.md#which-stitch-a-shape-gets)), and its bounds
are StitchCraft's own values, which MC-8 confirms or changes:

- On TS-13A, the 2 large badges' blue squares are fills, whole under their gold discs, where they were satin
  columns round the discs with stitches of 8 mm at the corners. The 3 small badges' squares are columns
  still. Which sews flatter, and does the gold disc lie flat on the fill?
- On TS-13C, the fill of the star's middle goes on into each point as far as a disc 4 mm across fits. The
  tips sew as columns. Does a point read as well as it did as one column from its cut 6.6 mm wide?
- Sew the dog twice, as planned and with **Fill uneven parts** off (`--set auto_fill_uneven=false`), which
  sews its ragged patches as columns again. `stitch inspect` gives each file's thread changes and jumps.
  Which reads better, and which takes longer at the machine?
- A blob sews as a small fill, where a column bent into its corners. Compare the dog's nostrils and the
  buttons' dots of TS-13D with a satin dot drawn by hand. Does a fill 1 to 2 mm across sew cleanly without
  an underlay?
- The longest satin stitch between a column's rails is 7 mm. Is that the right limit on the fabric sewn?

M13.16 changed what the digitized half of every TS-13 sheet sews, and what the dog sews. A design digitized automatically now sews a base layer first, an open underlay under all of
it, and its fills sew no underlay of their own. Its neighbours overlap by 1 mm where they overlapped by
0.4 mm. Its fills turn from row to row in a stitch 0.3 mm long at the outline
([covering the fabric](../design/image-to-embroidery.md#covering-the-fabric)). Whether an underlay belongs
under dense fills is disputed among digitizers, and no source gives an overlap in millimetres. Both
defaults are StitchCraft's own, set from measurements on pictures, and MC-8 confirms them on fabric or
changes them:

- Sew the dog on black fabric twice, as planned and with the base layer off. The Auto effect's dialog in
  VectorCraft turns it off (`auto_base_layer`), and each fill then sews its own underlay.
- On black, does fabric show between patches, with the base layer and without it?
- At M13.21 the top thread of this dog had 0 slivers, and left less than 0.001 % of the design bare. The
  measure passes slivers up to 0.4 mm² over the base layer or within 0.4 mm of the design's outline, and 0.5 % bare
  in all (`auto_base_sliver_mm2`, `auto_base_bare_percent`). Both limits are StitchCraft's own, set from
  the 4 traced dogs. With the base layer on, can a sliver be found by eye, and does the base layer's
  thread hide it? The running dog in 6 threads had the largest, one sliver of 0.26 mm²: sew it on black
  too when the first dog leaves the question open.
- Does the base layer's thread show beside a patch's edge, or through a lighter fill sewn over it? The
  base layer lies 0.4 mm inside the design's outline, a value of StitchCraft's own, and the measure doesn't
  model how far real thread pulls an edge in. At M13.16, by the measure, 0.23 mm² of base thread lay uncovered
  within 0.4 mm of this dog's outline on another colour, the nearest 0.18 mm from it, against 0.02 mm²
  with the base layer 0.6 mm inside. The dog on turf in 9 threads had the most, 0.70 mm² against 0.07 mm²
  ([the numbers](../design/image-to-embroidery.md#settings-of-the-cover)). Look along the outline on
  black fabric. Where base thread shows there, sew again with `auto_base_offset_mm` at −0.6 mm.
- Which dog lies flatter and softer, and which puckers less?
- Does the overlap of 1 mm show as a ridge where 2 patches meet?
- Do the fills' edges sew cleanly where the rows turn, or does the thread pile up or break there?

M13.29 measures how thick a design sews and changes nothing that sews
([how thick a design sews](../design/image-to-embroidery.md#how-thick-a-design-sews)). Its limits, the
fills of thread over one spot and the needle points per mm² that warn and that fail
([`auto_thick_warn_fills` and the 3 settings after it](../user/reference/params/auto.md)), are starting
values from public advice, which no sew-out has confirmed. MC-8 confirms them or changes them with a ladder of squares,
test sheet TS-13F, which `stitch testsheet TS-13F` writes and the Test Sheet filter draws:

- **Top row:** squares 15 mm a side of 1, 2, 3, 4, 5 and 6 fills on each other, each fill with the default
  rows of 0.25 mm and stitches of 3 mm, its angle turned 30° from the one under it, over one base layer.
  They measure 1 to 6 fills.
- **Middle row:** the same squares with a satin outline 2 mm wide on top, sewn after every fill of the
  sheet in black.
- **Bottom row:** 3 blocks 12 mm a side, each one fill cut into patches 1.5, 2 and 3 mm across that reach
  1 mm under the patch sewn after them in their row and the one below, as automatic digitizing cuts a
  traced photo.
- Not on the sheet: the top row with rows 0.4 mm apart, the fill that the sources call standard, which
  measures 0.6 to 3.8 fills. Draw it in VectorCraft as plain fills when the sheet leaves the limit open.
- Sew on medium cotton twill with one layer of medium cut-away, a 75/11 needle and 40-weight polyester,
  at the PE800's usual speed. Sew it again on a knit T-shirt when time allows: the limit should be lower
  there.
- For each square, count the thread breaks and the places where the thread shreds. Listen for a thumping
  needle. Look at the needle for a bend or a burr, and at the fabric round the square for puckers. Bend
  the square, and measure how thick it is with calipers.
- The first square that breaks thread or thumps sets the failing limit, and the square before it, less
  one, sets the warning. Then sew the running dog in 9 threads with the cap at its most,
  `--set auto_thick_cap_fills=50`, which leaves its thread as the rules lay it. Compare where it gives
  trouble with its heat map (`stitch preview --style thickness`) and with the thickest spot that `SC-W0913`
  names.

M13.30 changes what sews where areas overlap
([less thread where areas overlap](../design/image-to-embroidery.md#less-thread-where-areas-overlap)).
At MC-8, look at the edges between 2 fills of the digitized halves and of the traced dog:

- Along an edge that runs the way the rows do, the lower fill reaches 0.4 mm under the upper one, where
  it reached 1 mm. Does fabric or the base layer show along such an edge?
- Where 3 fills meet, one overlap lies under the last fill, where 2 lay. Does a spot of the base layer
  show at the corner, and is the corner flatter than it was?
- Under a part of a fill narrower than 3 mm, the fills beside it reach 0.5 mm. Does fabric show beside
  such a part?
- The base layer is one layer of rows across the fills' rows, where it was 3 layers. Do the fills lie
  flat, and do they pucker more than with `auto_base_rows` set to `lattice`? TS-13F doesn't compare the 2:
  each of its squares lies on the one layer. Export one traced picture twice, as planned and with
  `auto_base_rows` set to `lattice` on its shapes, and sew both.
- A small ragged part that sewed as a short bent satin column is a fill now. Does the fur of the traced
  dog read as well without those columns?

M13.35 takes thread away where one shape piles it up by itself
([the thickest spot](../design/image-to-embroidery.md#the-thickest-spot)). At MC-8, after TS-13F's ladder:

- On the inside of a satin column's bend, half the needle points stop a quarter or half of the column
  short of the rail. Does the inside of TS-13A's blue strip and of the lettered patch's M still look
  smooth, or does it look ragged?
- Locks are 4 stitches of 0.3 mm. Cut the jump threads of the traced pear's stem and of TS-13B's letters
  by hand. Does an end pull out?
- At a spot still above 4 fills, the last pass keeps one back and forth of a lock, and moves row ends
  back under the shapes sewn after them. Look where TS-13D's white ring meets the star, and at the traced
  dogs' seams. Is fabric showing between 2 shapes there? Is a row's end showing past its neighbour?
- A satin column narrower than 2 mm walks its middle once, where it walked there and back. Do the
  lettered patch's letters and TS-13B's 6 mm and 10 mm words still stand up off the fabric, with sharp
  edges?
- An outline no longer sews through a stretch longer than 12 mm under a fill sewn after it. On the traced
  dogs, cut the jump threads this leaves. Does the edge of each outline still look whole where it meets
  the next patch?

M13.35's cap takes needle points out of the plan where a spot still sews above the setting
`auto_thick_cap_fills` ([the cap at the end of planning](../design/image-to-embroidery.md#the-cap-at-the-end-of-planning)).
Since M13.46 it is 3.25 fills, and below 4 fills it takes none of a satin column's top stitches nor the rows
under its edges ([the cap and satin columns](../design/image-to-embroidery.md#the-cap-and-satin-columns)).
Above 4 it takes a column's top stitches as a last resort
([above the warning's limit](../design/image-to-embroidery.md#above-the-warnings-limit)). The warning
`SC-W0913` starts at 4 fills. TS-13F's ladder shows where the needle starts to struggle, and it sets the
final value of both. The reference machine trims no jump thread within a colour, so snip them before
judging a spot. At MC-8, after the ladder:

- At how many fills did the ladder's needle start to thump or break the thread? That sets the cap's
  value and the limits of `SC-W0913`.
- The cap took a base layer's and a fill's turns under later shapes on the traced dogs and on TS-13C's
  face. Is fabric showing where 2 patches meet there?
- Where 2 satin columns of one shape meet over a fill, the cap leaves up to 4.0 fills, as on the badges'
  blue rings, the lettered patch's M and the dogs. Does the needle thump there? Where the cap took a
  column's top stitch, as at the pear's stem, the M and the dog on turf in 6 threads, are the column's edges
  whole?
- Do TS-13C's face outline and eye lines cover the face and the eyes to their edges, with no fabric showing
  along their inner sides?

M13.36 keeps a traced letter's counters open and its edges whole
([holes and edges of columns](../design/image-to-embroidery.md#holes-and-edges-of-columns)). At MC-8, on
the traced lettered patch beside the patch with its word as text:

- The A's counter has no pull compensation along it. Does the cream field show through it as a
  triangle, as on the patch with its word as text? Measure it across at its base, and say whether the A reads as an A from a
  metre away.
- A straight column moves a crowded point no farther than its edge and a quarter of a thread. Run a
  finger along the M's stems and the A's legs: are their edges smooth, without the notches of MC-8's
  first sew-out?
- Where the A's legs meet its crossbar, and the M's stems meet its diagonals, does fabric or field show
  between the columns?
- M13.36 gave TS-13B's 6 mm word 2 more jump threads. Cut them by hand. Does an end pull out?

M13.37 sews a traced letter's straight strokes each as a column of its own
([letters sewn as strokes](../design/image-to-embroidery.md#letters-sewn-as-strokes)). At MC-8, compare the
traced lettered patch with the patch with its word as text:

- Do the M's stems run top to bottom with level stitches, and its middle strokes stop against them, as on
  the patch with its word as text? Does the A's apex split upright, and does its crossbar stop against both legs?
- Where a stroke stops against another, as the T's stem under its bar, the H's crossbar against its stems
  and the M's middle strokes against its stems, does fabric show where they meet after sewing? The stroke
  that stops ends on the other's side, and the other's pull compensation is what reaches past that side. If
  fabric shows, the stopping stroke reaches 0.4 mm into the other again, in a step of its own.
- TS-13D's emblems sew their white frames as columns along their sides, where they were filled. Do the
  frames' corners sew cleanly, and is the stacked emblem's white ring stiff at its thickest?

M13.50 brings lettering that automatic digitizing places into the cap's reach
([the cap and lettering](../design/image-to-embroidery.md#the-cap-and-lettering)). At MC-8, sew a made-up word
in each built-in font on a field, VOLKAR in Barstitch Bold 12.5 mm tall and Hexmira in Small Font 7.6 mm
tall, each marked on a cream field 3 mm round it, from the commit before M13.50 and from the commit under
test side by side, and the lettered patch with its word as text:

- By M13.50's measure, Barstitch Bold's joins sew 0.5 to 1.0 fills less since M13.50, with the running stitches hidden under its
  columns taken. Does the needle thump less at the K's, the X's and the W's joins?
  Do the joins still look closed, with no fabric or field between the columns?
- Small Font's joins and the patch's M sew as before M13.50, 4.5 to 5.4 fills over the field by its measure. Does the
  needle thump there, or the thread shred? If so, the field under the letters is what MC-8 changes, since no
  rule of the cap may take a column's top from lettering.
- Press each word with a thumb. Is it stiffer where the columns meet than along a stroke?

M13.54 builds wide columns: a bar or a ring between 7 and 10 mm wide, sewn as one satin column whose
stitches split at 7 mm ([wide columns](../design/image-to-embroidery.md#wide-columns)). It is off by default,
and doesn't change any picture of the set. At MC-8, sew a bar 50 mm long and a ring 40 mm across its middle, each
at 6, 8 and 10 mm wide, once with `auto_max_split_satin_width_mm` at 10 mm and once without it, side by
side, in the 4 × 4 in hoop (`brother-pe800-4x4`): 12 files. Plan each of the kit's bars and rings
with `stitch plan bar-8mm.svg --auto -p brother-pe800-4x4`, once as it is and once with
`--set auto_max_split_satin_width_mm=10`. At 6 mm both are satin columns, so that row shows the column the wider ones are measured against.
Without the setting the 8 and 10 mm ones are filled.

- Does the split satin read as satin from a metre away, or as a fill? Does it read better than the fill
  beside it?
- Look along each split column: do its needle points fall in a line, or in a ladder of short diagonals?
- Press each shape with a thumb. By M13.54's measure the split rings sew 3.5 to 3.8 fills at their thickest, where a ring
  closes, and the 10 mm ring along the inner third of its band, against 2.2 to 2.5 for the fills. Is that spot stiff, or does the needle thump there?
- Do the ring's split stitches crowd on its inner edge, and does fabric show at the outer one?

M13.18 merges the thin lines of a traced photo into the patches beside them
([neighbours](../design/image-to-embroidery.md#neighbours)). It changes what the traced dogs sew, and no
test sheet. At MC-8, sew the running dog in 9 threads from `main` before M13.18 and from after it, side by
side:

- A ragged strand of fur narrower than 1 mm now sews as part of the patch beside it, in that patch's
  thread. Does the dog still read as the photo does, its eyes, nose and the white blaze on its face clear?
  Which version looks more like fur?
- M13.18 measured 15 to 32 % fewer jump threads on the dogs. Count the ones you cut on each.
- M13.18 measured 0.31 fills more at the thickest spot of the dog on turf in 9 threads, where a satin column
  or a fill lies over 3 or 4 other fills. Does the needle thump there, or the thread fray?

M13.39 keeps the parts a person marks ([marks that keep parts](../design/image-to-embroidery.md#marks-that-keep-parts)).
Without a mark nothing sews differently. At MC-8, sew a traced dog with a `stitch:keep` mark round each eye
and its nose, beside the same dog without marks:

- A marked speck sews as a short running stitch, 1 to 2 mm long. Does the light in an eye show as a dot,
  and does its short stitch hold, or pull out once its jump threads are cut?
- A marked part sews in its own thread over the fur round it. Are its edges whole, and does fabric show
  round it?
- The rest of the dog sews in another order. Feel for thick spots away from the marks.

M13.24 sews the filled parts a guide crosses as guided fills along it
([a guide on one shape](../design/image-to-embroidery.md#a-guide-on-one-shape)). Without a guide nothing sews
differently. At MC-8, sew a traced dog with a `stitch:guide` line along its back, and a leaf or a petal with
one along its middle, each beside the same picture without guides:

- Do the rows follow the line, and does the fur or the leaf read better than with straight rows?
- A guided part still overlaps the parts round it. Does fabric show at its edges, where its rows end at
  other angles than straight rows do?
- The base layer under a guided part lies at `auto_fill_angle`. Does it show through between the bent rows?
- The rest of the picture sews in another order. Feel for thick spots near the guided parts.

M13.40 sews a detail after the fills round it where that costs no thread change, when the design has
`auto_details_last` on ([details last](../design/image-to-embroidery.md#details-last)). It landed off,
M13.45 turned it on by default, and M13.48 turned it off again. At MC-8, sew a traced dog with it off and on,
side by side:

- Its eyes and nose sew after the fur round them when it is on. Are their edges whole, without fur rows
  lying over them?
- Measure the dark parts of the face across, and compare them with the trace. Are they smaller with it
  off?
- Feel for thick spots away from the face: on, a moved fill can lay more thread elsewhere.

M13.45 turns on by default both M13.40's details last and M13.44's merging by likeness: a thin line that is
a whole part of its colour sews as a line where merging it would take the picture under 0.85 of its likeness
([merging by likeness](../design/image-to-embroidery.md#merging-by-likeness)). Of the repository's
pictures only the traced dogs and the marked patch drawn abutting sew differently. At MC-8, sew the dog on turf and the running dog in 6 threads from `main` before
M13.45 and from after it, side by side:

- The lines it keeps sew as running stitches over the patches. Do they read as the strands of fur and the
  pale strip above the nose of the photo, or as stray thread?
- M13.45 measured 4 jump threads more. Cut them by hand, and say whether an end pulls out.
- Feel the areas at 3 fills or more, which M13.45 measured at 137 mm² before and 126 mm² after, with the
  cap at 4 fills then. Is either stiffer?
- On the running dog in 6 threads, the grey ring round the tan patch on its chest sews before the patch, so
  the tan lies on top. Is its edge whole, and does it read as tan from a metre away?

M13.48 turns details last off by default again and keeps merging by likeness on. At MC-8, sew the dog on turf in 9 threads and the
running dog in 6 threads:

- M13.48 measured 4 and 7 jump threads fewer than with M13.45. Count the cuts by hand on each.
- Do the eyes, the nose and the tan chest patch keep their edges with the fur sewn after them?

M13.55 adds `auto_column_overlap_mm`, how far an area stays under a satin column that digitizing makes of a
part of another shape ([less overlap under a part's column](../design/image-to-embroidery.md#less-overlap-under-a-parts-column)).
It is empty by default, which is the whole overlap of 1 mm, until this sew-out says how little is
enough. At MC-8, in the 4 × 4 in hoop (`-p brother-pe800-4x4`), sew a test piece drawn in code at the
default and at 0.6, 0.4 and 0.2 mm. It has 12 tiles 20 mm wide, navy and orange fills, each edged along its
top by a black satin column 2, 4 or 6 mm wide, straight in one column of tiles and curved in the next. Also
sew the running dog in 9 threads at the default and at 0.4 mm:

- Along each column's lower edge, does fabric show between the column and the fill? Look closely on the
  curved tiles, where the thread pulls the column's stitches inward round the bend.
- Where the column lies on the fill, is there a ridge you can feel? Is it lower at 0.4 than at the default?
- Report the smallest value at which no fabric shows on any tile, and whether 2 mm columns need more than
  6 mm ones.
- On the dog at 0.4 mm, look for fabric beside its satin columns, and feel for the thick spots against
  the default.

M13.57 makes a satin column that digitizing made reach 0.4 mm, its pull compensation, under a satin column
sewn after it beside it, where it reached the whole overlap of 1 mm
([columns stacked on columns](../design/image-to-embroidery.md#columns-stacked-on-columns)).
`auto_column_reach_mm` sets how far, and 1 mm sews as before. The bare-fabric measure doesn't pull
stitches in, so only this sew-out says whether 0.4 mm is enough. At MC-8, sew `joins.pes` and
`joins-1mm.pes` side by side, and the dog on turf in 6 threads with `--style logo` at the default and at
`--set auto_column_reach_mm=1`:

- Along each join between a red and a blue column, does fabric show at the default? Look closely on the
  rings, where the thread pulls the stitches in round the curve, and on the 2 mm bars.
- Feel each join: is the ridge lower at the default than at 1 mm? Does the needle thump less on the dog's
  thickest spots?
- If fabric shows, sew the joins again at 0.6 mm and report the smallest value at which none shows.

M13.60 keeps a satin column's stitches square to it up to an end that a slanted or curved edge cuts, shorter
into the corner, and sews a line that turns by more than 60° at a sharp corner as a column for each leg,
the legs meeting on the corner's bisector ([a column's ends](../design/image-to-embroidery.md#a-columns-ends)).
At MC-8, sew the column ends' test piece as `main` plans it and with M13.60:

- At each end of the 2 bands, do the stitches spread along the band over the edge beside it, or lie square
  and end on the band's own edge?
- Where 2 legs of the zigzag and of the wider lines meet, does fabric show along the bisector? Is the
  corner's point sharp, and is the inside of the corner flat or a knot?

M13.62 tapers an automatic satin column's pull compensation to 0 over the last 2 mm before a point
([a column's point](../design/image-to-embroidery.md#a-columns-point)). At MC-8, sew the 9 wedges at
`auto_point_taper_mm` 0 and at 2:

- Does each tip at 2 sew to a point, and how wide is it 1 mm from the tip, against the drawing and against 0?
- Does the narrowed tip pull in shorter than drawn, or show fabric along its sides? Does the end's lock show
  as a knot past the tip?

M13.56 checks the locks of every plan the engine returns, after the cap
([the thread's state](../design/data-model.md#the-threads-state)), and changes nothing that sews. On an
automatic design the thinning pass leaves a tie-in one back and forth (`REQ-AUTO-074`): 2 needle points
where assembly sewed 4, at 2,230 of the 5,333 tie-ins M13.56 counted. Whether a lock holds is
`REQ-LCK-003`, still planned, which names TS-04. At MC-8, on any automatic design:

- Where a shape starts after a jump thread you cut, pull its thread tail. Does the tie-in hold, or does
  the end pull out?

M13.56 also makes a run's tie-off from the run's own needle points, so a run that ends on a group of one
point, sewn straight on from the group before it, ends with its tie-off where it ended with none
([placement](../design/algorithms/locks.md#placement)). The test sheets and the repository's designs
sew no such run, so they sew at MC-8 as before. At MC-8, if a design ends a shape on a
lone stitch, pull its thread tail and say whether the end holds.

M13.51 adds `stitch plan --fewer-points`, off by default, which traces a picture with fewer anchors and fewer
jags ([outlines thread can't show](../design/image-to-embroidery.md#outlines-thread-cant-show)). It changes
the rule of a third to a half of each dog's shapes. At MC-8, sew the running dog traced from its photo with
and without the option, side by side:

- Which reads more like the photo, and which has the cleaner edges?
- Count the jump threads you cut on each, and feel for thick spots where a shape sews by another rule.

M13.52 smooths each automatic area's outline within `auto_smooth_mm`, off by default
([smoothing in StitchCraft](../design/image-to-embroidery.md#smoothing-in-stitchcraft)). At MC-8, sew the
running dog in 9 threads with `--set auto_smooth_mm=0.2` beside the dog as planned:

- Do the outlines look cleaner, and do the edges of 2 areas still meet?
- The pass changes the rule of some of the dog's shapes. Does the dog still read as the photo does?

M13.63 threads each thread of an automatic design once wherever its shapes allow it
([each thread threaded once](../design/image-to-embroidery.md#each-thread-threaded-once)). A line then sews before
the fill it borders where sewing it after would thread its thread again, and the fill's rows end on it, their
pull compensation reaching onto the line's thread. At MC-8, sew the one-pass piece with the default and with
`auto_thread_once` off, side by side, and the running dog in 6 threads:

- Count the rethreads on each. Does the navy line still read as a line round the cream fill with the default,
  or do the cream rows hide it?
- Does fabric show between the cream fill and the line on either piece? Measure the widest gap.
- On the dog, find the fur lines that `SC-I0926` names. Do they still read as lines?
- Count the jump threads you cut on each.

M17.5 starts a satin column drawn in VectorCraft with `underlay_by_width` on
([the underlay of a column's width](../design/algorithms/satin.md#underlays)). It had no underlay before. At MC-3, sew 3
columns 1.5, 3 and 6 mm wide and 40 mm long with it on and with it off, side by side, on the cloth of the width ladder:

- Does the column with its underlay stand higher, and does the cloth show less between its stitches?
- Measure each column's width in its middle. Does one pull in more than the other?
- Does the underlay show beside the narrow column?

M16.11 adds [a basting line](../user/how-to/hold-the-cloth.md). At MC-3, sew `docs/fixtures/basted-bird.pes` on a towel laid on hooped stabilizer:

- Does the towel stay where it was laid? Compare with the bird sewn without the line.
- Does the line come out in one pull, and does its loose start lie outside the design?
- Are stitches of 6 mm loose enough to pull and tight enough to hold? The value is StitchCraft's own.

M16.19 leaves [the fabric's colour unsewn](../user/how-to/leave-the-fabric-bare.md). At MC-3, sew `docs/fixtures/pine-badge-on-black.pes` on black cotton:

- Does the edge of the bare tree look as clean as the edge of a sewn one, from 1 m and close up?
- Does the gold pull away from the bare parts, so that the tree sews wider than it is drawn?

M17.11 says [how long a design sews and how much thread it takes](../user/how-to/watch-a-design-sew.md#how-long-it-sews-and-how-much-thread-it-takes).
At MC-3, for 2 designs of the checkpoint, one of fills and one of letters:

- How many minutes does each thread sew, by a clock and without the changes? What speed was the machine set to? The PE800 is taken to sew 650 stitches a minute.
- Mark the thread at the spool before a block, and measure what is gone after it. How far is it from the length `stitch inspect` says?

M17.9 adds [appliqué](../user/how-to/sew-an-applique.md). At MC-3, sew `docs/fixtures/applique-heart.svg` with a piece of cotton as the fabric:

- Does the machine stop after each of the 2 lines, and does it sew on in place after the hoop was off?
- Cut 1 mm outside the line. Does the border cover the cut edge all round, and the line inside it?
- Does the fabric pull away from the border, or pucker under the star? The lines lie 1 mm inside the middle of a border 4 mm wide.

It also adds [patches](../user/how-to/make-a-patch.md). At MC-3, sew `docs/fixtures/bird.svg` with `--patch outline` on twill and cut it out:

- Does the border lie flat where it bends, inside the tail's bay and round the beak?
- Is a border 4 mm wide enough to cut beside without cutting a stitch?
- Does the design pull in so much that the gap of 1.5 mm is uneven round it?

## Report template

The GitHub issue form *Sew-out report* asks for these fields; this is the same template for notes kept
elsewhere:

```markdown
### Sew-out report — TS-__ — MC-__

- StitchCraft version / commit:
- File SHA-256 (from `stitch testsheet`):
- Machine model and firmware:            Hoop:
- Fabric / stabilizer / needle / thread / bobbin: (standard? if not, what)
- Machine speed and trim/jump settings:

| Check | Expected | Measured / observed | Rating 1–5 |
|---|---|---|---|
|  |  |  |  |

Problems seen (loops, gaps, puckers, thread breaks, bird's nests, skipped trims):

Photos attached: front ☐ back ☐ close-ups ☐ ruler visible ☐
```

## From report to change

1. A maintainer reads the report and labels it `sewout:pass`, `sewout:tune` or `sewout:bug`.
2. **Tune:** the profile or default changes in a PR that links the report; a conformance case pins the
   new value; the docs' parameter pages show the evidence link.
3. **Bug:** a failing conformance case reproducing it comes first, then the fix.
4. **Pass:** the checkpoint row in `ROADMAP.md` is ticked with the report link.
