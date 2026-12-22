# Stitch types

StitchCraft turns each element of a design into stitches of one type. In an SVG file an element is the
stroke or the fill of a shape, and each sews in its own thread colour.

| Stitch type | Sews |
|---|---|
| [Running stitch](running.md) | strokes: outlines, details, lettering at small sizes |
| [Bean stitch](running.md#bean-stitch-and-repeats) | strokes, each stitch sewn 3 times or more |
| [Manual stitch](running.md#manual-stitch) | strokes whose nodes are the needle points |
| [Zigzag stroke](zigzag.md) | strokes as wide as their line: light borders, couched looks |
| [Ripple stitch](ripple-stitch.md) | strokes, in lines that shrink to a point or run along a column from edge to edge |
| [Satin column](satin-column.md) | wide strokes and borders |
| [E-stitch](e-stitch.md) | satin columns as appliqué edges: a spine along one rail, with spikes to the other |
| [S-stitch](s-stitch.md) | satin columns sewn one way at a time: a stitch across at each step, joined along the edges |
| [Zigzag satin](zigzag-satin.md) | satin columns sewn as a zigzag, every stitch slanting from one edge to the other |
| [Tatami fill](tatami-fill.md) | areas, in rows of running stitches, Ink/Stitch's legacy fill among them |
| [Contour fill](contour-fill.md) | areas, in rings that follow the outline inward, sewn as one line |
| [Meander fill](meander-fill.md) | areas, in one line that wanders along the sides of a tiling |
| [Circular fill](circular-fill.md) | areas, in a spiral round their middle |
| [Guided fill](guided-fill.md) | areas, in rows that bend with a guide line drawn beside them |
| [Tartan fill](tartan-fill.md) | areas, in a plaid of rows that weave the colours of a sett's stripes, each in its own thread |
| [Linear gradient fill](linear-gradient-fill.md) | areas, in rows that blend the colours of a linear gradient, each in its own thread |
| [Cross stitch](cross-stitch.md) | areas, in crosses on a grid, as counted cross stitch and Ink/Stitch's cross-stitch fonts |

Every element also gets [lock stitches](locks.md) where its stitching starts and ends, and a trim or a
stop after it when it asks for one. A fill or a satin column starts near where the element before it left
the needle, and ends near where the next one starts. A design can say where instead, with Ink/Stitch's
start and end commands in an SVG file or objects named `stitch:start` and `stitch:end` in a VectorCraft
document ([how](../how-to/embroider-a-vectorcraft-design.md#start-end-origin-and-stop-position-markers)). StitchCraft can also choose the stitches of a shape without settings
([automatic digitizing](automatic.md)).

<!-- shot: patch -->
![The patch as it will sew. A red fill with rows at 45 degrees has a blue satin band and a green curve of running stitch under it. Under them, 2 gold squares with upright rows have the loose thread of the jump between them. The placement line and the start marker are not sewn.](../../images/generated/patch.png)
<!-- /shot -->

*One design in 3 stitch types: a red tatami fill, a blue satin column and a green running stitch.*

## Setting parameters

A parameter belongs to one element. Ink/Stitch stores parameters in the SVG file as attributes, such as
`inkstitch:running_stitch_length_mm="1.5"`, and StitchCraft's parameters have the same names and
defaults.

`stitch plan` reads these attributes from each shape of an SVG file, and the VectorCraft plug-in sets them.
A shape with a fill and a stroke gives both the same settings, as in Ink/Stitch, and
`inkstitch:stroke_first` sews the stroke first. A setting of a stitch type StitchCraft doesn't sew yet is
kept, and `SC-W0105` names it. Settings on a group don't change what sews, as in Ink/Stitch, and
`SC-W0802` says so. Ink/Stitch's trim and stop commands are read too.

The pictures on these pages set parameters on the engine directly, to show what each one does.
