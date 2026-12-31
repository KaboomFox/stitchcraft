# Put 2 designs in one file

`stitch join` adds a machine file to another: a name to a picture, or a date to a design you bought. The stitches of both stay as they are.

<!-- shot: cat-and-name -->
![An orange cat's face with blue eyes and a white muzzle, on a beige disc with a blue satin ring. Under the ring the name Biscuit is sewn in blue script letters.](../../images/generated/cat-and-name.png)
<!-- /shot -->

*A drawing and a name, each planned alone and then joined.*

First make the name with `stitch lettering`, and then join the 2 files:

```sh
stitch lettering --font pacificlo --height 14 "Biscuit" -o name.pes
stitch join cat.pes name.pes -o both.pes --preview both.png
```

Here is what it says, for a badge with a heart under it:

```console
{{#include ../reference/generated/join-badge-heart.txt}}
```

## Place the second design

- **`--place`** picks a side of the first design: `below`, `above`, `left` or `right`. It is `below` when you don't say. `on` lays the
  second one on the middle of the first.
- **`--gap`** is the distance between them, 5 mm when you don't say.
- **`--at X,Y`** is for any other spot. It is where the middle of the second one goes, in millimetres to the right of the middle of the
  first and below it. `--at=0,-40` is 40 mm above it.
- **`--turn-added 90`** turns the second one alone, and **`--turn 90`** the joined design.

The joined design lies in the middle of the hoop. When the machine's hoop doesn't hold it, `stitch` says so and doesn't write a file. Give your
machine with [`--profile`](fit-the-hoop.md).

## Threads

The second design sews last, on top of the first. That changes for a thread both have when the 2 don't touch. The blue name above sews
right after the blue ring, and the blue goes on the machine once. A PES file has a machine's own threads, so 2 blues are one thread when the file gives them the same.

A DST file has no colours. Say them with [`--thread`](sew-in-your-threads.md), counting the threads of the first file and then those of
the second.

## A name on top of a picture

A name sewn over a filled picture lies on the picture's thread. Where that comes out too thick, `SC-W0913` says so. Look for a spot without
stitches, or choose light lettering.

The simple app does this with **Add a name**. An agent has the same command as the tool `join` of [`stitch mcp`](use-stitch-from-a-program.md). In VectorCraft you put a picture and a
[text](letter-in-vectorcraft.md) in one document, and it exports as one file.
