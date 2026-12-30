# Look at one object of a design

`stitch plan` tells how a whole design sews. `stitch objects` tells it for each object: its stitches, its thread, its
place and what is wrong with it. It also draws a part of the design close up. It doesn't write a machine file.

## Close up

Name an area with `--region`, as its left, top, width and height in millimetres from the hoop's centre. Down is plus.
Here is the top of the star on the [emblem](../stitches/automatic.md):

```console
{{#include ../reference/generated/objects-emblem.txt}}
```

<!-- shot: emblem-star-tip -->
![The top of the emblem's star close up, 12 mm across. The red star's tip lies on the white disc. The rows of the 2 slant apart, and a red line of stitches follows its 2 sides to the point. Above the disc's round edge the navy ground shows.](../../images/generated/emblem-star-tip.png)
<!-- /shot -->

The line `thickest` gives the spot with the most thread and says whose thread it is, in fills. One layer of an
ordinary fill is about 1. StitchCraft warns from 4.

## One object alone

`--object` shows an object without the others, so you see what sews under them. Give its name, or its element, which
stands in brackets after the name:

```sh
stitch objects emblem.svg --auto --object "Fill 1, White" -o disc.png
```

Give `--object` several times for several objects. [Find a shape by its name](find-a-shape.md) tells where the names come from.

`--look simple` draws each stitch as a line with its needle points, and `--look thickness` colours the thread by how thick it lies.
Without `--scale` the picture is as close as 1000 pixels show.

## From a program

`--report OUT.json` writes the same as JSON. Each entry of `objects` has:

- `stitches`, `jumps`, `trims`, `threads` and `box_mm`, the box round its stitches.
- `parts` with the settings that were changed from their defaults.
- `problems`, its warnings and errors, and `notes`. Each has a `hint` when there is one, and `at_mm` when it has a place.

Places are in millimetres from the hoop's centre. `hoop` says where that centre lies on your drawing.

An agent has the command as [the tool `objects`](use-stitch-from-a-program.md#give-an-agent-the-tools), and `see_open_objects` for the design open in VectorCraft.
