# From a picture to a machine file

A picture of a few flat colours, such as a badge or a logo, becomes a machine file without a setting on any
of its shapes. VectorCraft traces the picture in your machine's threads, and StitchCraft chooses the stitches
of each traced shape ([automatic digitizing](../stitches/automatic.md)).

The quick way is one command, `stitch plan badge.png -o badge.pes`, which needs VectorCraft's command line
([below](#from-the-command-line)). The steps here do the same by hand in VectorCraft, where you see the trace
and can correct it.

## You need

- StitchCraft's `stitch` command ([install](../install.md)).
- VectorCraft, for its Image Trace.
- A picture with a few flat colours, such as a PNG file, that fits your hoop once placed.

To try step 3 without a picture, use StitchCraft's own example, `docs/fixtures/traced-badge.svg`.

## 1. Write your machine's threads

```console
{{#include ../reference/generated/palette.txt}}
```

`stitch palette` writes your machine's threads as a GIMP palette, which VectorCraft loads as a swatch
library. Each colour is a thread's own, named as the machine names it. They are the 61 colours
that a Brother machine names, the one thread list StitchCraft has.

## 2. Trace the picture in those threads

In VectorCraft:

1. Load the threads with **Window › Swatch Libraries › Other Library…**, and open `threads.gpl`.
2. Place the picture with **File › Place…**.
3. With the picture selected, open the **Image Trace** panel. Set **Mode** to Color, **Palette** to Document
   Library and **Library** to the threads. **Colors** is how many colours the picture has, its background
   included. With **Method** set to Abutting, the shapes share their edges. Then press **Trace**.
4. Keep the traced shapes, without the picture, with **Object › Image Trace › Expand**.
5. Save the document, here as `traced-badge.vectorcraft`.

Each traced shape is filled in one of your threads. Don't give the shapes StitchCraft's Fill, Stroke or
Satin effect: StitchCraft chooses the stitches of a shape without one.

## 3. Digitize it

```console
{{#include ../reference/generated/plan-traced-badge.txt}}
```

The example is `traced-badge.svg`, a badge drawn as Image Trace traces one. For the document you saved, run
`stitch plan traced-badge.vectorcraft -o traced-badge.pes`: a VectorCraft document is digitized
automatically without `--auto`.

What StitchCraft did, and the message that says so:

- **It chose the stitches** (`SC-I0901`, and `SC-I0912` for each shape). A broad area sews as a tatami fill.
  A narrow part, such as a letter or a bar, sews as rows of fill too, edge to edge. Here all 3 shapes are
  broad.
- **It left the background out** (`SC-W0906`). The white round the badge was traced lowest and covers the
  whole picture, so it is taken for paper. A ground in another colour would sew.
- **It filled shapes whole under others** (`SC-I0908`). The red disc and the blue square are each filled under the
  shape in their hole, which sews on top.
- **It cut away what is covered** (`SC-I0904`), 1 mm inside the edge of the shape on top (`auto_overlap_mm`).
  No fabric shows where 2 shapes meet once the thread pulls in, and nothing sews twice.
- **It sewed a base layer first** (`SC-I0909`), under the whole design. It holds the fabric still, so the
  shapes on it sew no underlay of their own.

Each notice about one shape names it, such as "Fill 1, Red" ([find a shape by its
name](../how-to/find-a-shape.md)).

`shares` lists the threads in the order you first use them. It gives each one's stitches, underlay included, and
their share of the design. It also says how many times you thread it. A machine with one needle is rethreaded by hand for each
thread, so look here for a thread that sews little. The badge's gold disc sews 184 stitches, 5.4 % of it.
Whether to leave such a thread out is your choice (`--drop-colour`, [below](#from-the-command-line)). A
report (`--report`) has the same list.

<!-- shot: traced-badge -->
![The traced badge digitized automatically. A red disc with a blue square on it and a gold disc in the middle sew as tatami fills, with no white round them.](../../images/generated/traced-badge.png)
<!-- /shot -->

### In VectorCraft, the Auto effect

VectorCraft's exporters digitize the traced shapes automatically, with the rules' defaults. To change their
settings, select the traced group and choose **Effect › Plug-ins › StitchCraft Auto**. Its dialog has the
settings of the rules in sections named **Stitches by shape**, **Neighbours**, where **Overlap** is how far a
shape is cut away under the next, and **Base layer**. Each starts at its default, and the button after a field
opens its help ([reference](../reference/params/auto.md)). The rules' bounds, such as the widest satin
column and the smallest area sewn, aren't in the dialog: `stitch plan --set` sets them. **Preview**, in a
section of its own, chooses how much of the stitches the canvas shows: auto, exact or outline. The
**Preview** checkbox under the OK button is VectorCraft's, and shows the effect on the canvas while the dialog is open.

<!-- shot: vectorcraft-auto-dialog -->
![The StitchCraft Auto dialog in VectorCraft. The settings of automatic digitizing's rules are in sections named Stitches by shape, from Stitch to Narrow parts as rows, Neighbours, from Overlap to Leave out the background, and Base layer. A section Preview comes last, with its drop-down at auto. Each row has a label with a field, a drop-down or a checkbox, and a button after a field or a drop-down opens the setting's help page. At the top right are the OK and Cancel buttons and VectorCraft's own Preview checkbox, checked.](../../images/generated/vectorcraft-auto-dialog.png)
<!-- /shot -->

Each traced shape then shows the stitches StitchCraft chooses for it, as far as VectorCraft lets a live
effect work them out: a fill's top rows, and a column's or a line's stitches. A shape that needs more,
such as a letter or a ring, shows its outline instead, and the machine file has every stitch whichever
shows. A filled shape is drawn solid in its own colour either way, as thread will cover it. Zoom in to see
the hairline gaps that mark its rows or stitches. The effect keeps its settings with the document, which **File › Export › Export As** and `stitch export`
sew by, with **Digitize automatically** on or off and with `--no-auto` too
([how](../how-to/embroider-a-vectorcraft-design.md)). VectorCraft stops the export of a large traced
picture, a photo for one, and `stitch export` then writes it
([what to do](../how-to/embroider-a-vectorcraft-design.md#when-vectorcraft-stops-the-export)). Trace again and the group is new, without the
effect: apply it after the last trace.

### From the command line

With VectorCraft's command line installed ([install](../install.md#vectorcrafts-command-line)), `stitch`
takes the steps above itself:

```sh
stitch plan badge.png -o badge.pes --traced badge.vectorcraft
```

It does steps 1 to 3 by itself. When
`stitch` can't start VectorCraft's command line, it says so with `SC-E0815`: trace the picture in VectorCraft
instead. These options change the trace:

| Option | What it does |
|---|---|
| `--size 80` | Sews the picture 80 mm on its longer side, background included. Without it the picture fills your hoop |
| `--colours 4` | Traces at most 4 colours. Without it, a flat drawing keeps all of its own, up to 10, and a photo gets 8. Count the background too: the badge has 3 colours on white |
| `--keep-colour "dark fuchsia"` | Gives a small colour a thread, such as a red flower that a photo in 8 colours would lose, or a thin line of a logo. Name a thread as `stitch palette` names it, or give a colour as `#c70156`, or a pixel of the picture as `X,Y` |
| `--drop-colour "dark fuchsia"` | Leaves a thread out. Its colours take the nearest of the others |
| `--fewer-points` | Draws the shapes with about a third fewer points and fewer jags. It rounds a logo's corners and changes how many shapes sew, so it is off by default |
| `--traced badge.vectorcraft` | Keeps the document VectorCraft traced, to correct in VectorCraft and digitize again. Its shapes have the names the notices use |
| `--subject` | Cuts a photo's subject out first, so that its background isn't sewn ([how](../how-to/cut-out-a-photos-subject.md)) |

Give `--keep-colour` or `--drop-colour` once for each colour. `SC-I1213` lists the
colours a flat drawing was traced in, and `SC-W0822` says when no part of the picture is nearest a kept colour. To trace by hand as
`--fewer-points` does, set **Paths** and **Corners** to 0 under **Advanced** in the Image Trace panel.

Small letters and thin lines of a flat drawing sew as they are drawn. The document that `--traced` keeps doesn't hold
that choice, so digitize it again with `--style logo` or `--set auto_fill_uneven=false`.

## 4. Sew it

Load `traced-badge.pes` and sew it as in [your first sew-out](first-sew-out.md#3-load-it-on-the-machine).
Thread each colour as the machine names it, when it stops for it.

## Next

- [Automatic digitizing](../stitches/automatic.md) shows how each shape's stitches are chosen, what is done
  where shapes meet, and how to digitize a photo.
- [Keep small parts](../how-to/keep-small-parts.md), such as an eye, and [letter a
  picture](../how-to/letter-a-picture.md), whose traced letters sew better as text.
- [Fit a design to the hoop](../how-to/fit-the-hoop.md), when the traced picture is larger than your hoop.
