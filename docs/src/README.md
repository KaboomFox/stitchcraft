# StitchCraft

StitchCraft turns drawings, pictures and text into files that an embroidery machine sews. It is a command,
`stitch`, and a set of plug-ins for [VectorCraft](https://github.com/storytold/vectorcraft), an open-source
drawing app.

![A navy emblem in stitches, with a red star on a white disc and 3 gold bars.](images/generated/auto-emblem.png)

*An emblem drawn in flat colours, as StitchCraft sews it without a setting on any shape.*

## Start here

- **You want to see it work.** [Open the browser demo](demo/index.html), with nothing to install. Its
  [guide](browser-demo.md) says what to press.
- **You have a picture or a drawing to embroider.** [Install StitchCraft](user/install.md) and follow
  [from a picture to a machine file](user/tutorials/picture-to-machine-file.md).
- **You are new to embroidery.** Read the [embroidery basics](user/explanation/embroidery-basics.md).
- **You want to know what it can do.** The [user guide](user/) lists the tutorials, the guides and every
  stitch type.
- **You want to change the code.** Read [contributing](contributing/), then the
  [technical design](design/tdd.md).

## What it sews today

StitchCraft reads SVG files, Ink/Stitch's files, VectorCraft documents, and PNG and JPEG pictures, which
VectorCraft's command line traces first. It sews strokes, satin columns and fills with the settings you give
them. [Automatic digitizing](user/stitches/automatic.md) chooses the stitches where you give none. It
[sets text](user/how-to/) in embroidery fonts and in ordinary font files.

It isn't finished. Know these limits before you start:

- The plug-ins for VectorCraft are a [download](user/install.md#the-vectorcraft-plug-ins). You build the `stitch` command from source.
- It writes PES files, Brother's format, and DST files, Tajima's.
- The 3 built-in [machine profiles](user/reference/profiles.md) are the 3 hoops of one machine, the Brother
  PE800, and the thread list is Brother's.
- Most defaults haven't been checked on fabric yet. Sew a small test first.

The [roadmap](plan/roadmap.md) lists every step, done and open.
