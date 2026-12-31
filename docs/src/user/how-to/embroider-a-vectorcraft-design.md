# Embroider a VectorCraft design

Draw the design in VectorCraft, and say how each object sews with the StitchCraft plug-ins, which show
its stitches as you work. Then write the machine file with VectorCraft's **File › Export › Export As**,
from VectorCraft 0.14, or with `stitch export` from the saved document. Both write the same file. A
design too large for VectorCraft's export, such as a traced photo, is written by `stitch export`
([below](#when-vectorcraft-stops-the-export)).

## Choose each object's stitches

With the [plug-ins installed](../install.md#the-vectorcraft-plug-ins), select an object and choose
**Effect › Plug-ins › StitchCraft Fill**, **StitchCraft Stroke** or **StitchCraft Satin**. The dialog
holds Ink/Stitch's settings for that kind of stitch, and the object shows its stitches in place of its
art. The thread is the colour of the object's fill for a fill, and of its stroke for a stroke or a satin
column.

From VectorCraft 0.14 each setting has a label and its unit, in the sections of the
[parameter reference](../reference/params.md). Rest the pointer on a label for its help, or press the
button after the field for its page in the reference. A setting shows only when it applies: a satin's
staggers show for staggered splits. VectorCraft before 0.14 lists every setting, each under its Ink/Stitch
name.

StitchCraft digitizes an object without a StitchCraft effect automatically: it chooses the object's
stitches from its shape, as for a picture traced into shapes. To sew such an object as drawn instead, with its
fills filled and its strokes sewn as running stitch, apply StitchCraft's Fill or Stroke effect to it. To
sew every such object as drawn, turn **Digitize automatically** off as you export, or write the file with
`stitch export --no-auto`. **Effect › Plug-ins › StitchCraft Auto** sets the rules' settings of an object,
or of the group or the layer it is in.

- A line up to 1 mm wide runs, or up to the narrowest satin stroke the document keeps
  ([below](#keep-the-designs-settings-and-machine-with-it)). From 0.5 mm wide it is a triple run, each
  stitch sewn 3 times.
- A line up to 7 mm wide is a satin column as wide as drawn, its round or square caps included.
- A wider line, or an area, is a tatami fill. A narrow part of an area, such as a stroke of a traced letter,
  sews as rows of fill too, edge to edge. To sew such parts as satin columns and running stitches instead,
  turn **Narrow parts as rows** off in the Auto effect's dialog.

The Auto effect's dialog has the settings of these rules, with the numbers above as their defaults
([reference](../reference/params/auto.md)). A path with the effect on it or on its group shows the
stitches StitchCraft chooses for it on its own, as far as VectorCraft lets a live effect work them out.
Most traced letters and shapes with holes show their outlines instead. A path with a StitchCraft
stitch effect of its own sews as that effect says, and an Auto effect beside one on the same object isn't
used. The machine file has every stitch, whichever shows.

Objects are sewn in the order they are drawn, the bottom one first. StitchCraft orders those it digitizes
automatically for few thread changes. [Satin columns and presets in VectorCraft](vectorcraft-columns-and-presets.md) shows
how to draw a column with 2 rails, and how to keep settings in graphic styles.

## Leave out what isn't to be sewn

Name an object or a layer `stitch:ignore`, by double-clicking its name in the Layers panel, and it is left
out with everything in it. Placement lines, notes and pictures to trace stay in the drawing this way. A
note can follow the name after a space, as in `stitch:ignore placement line`. Upper and lower case are
read alike. A hidden object is left out too.

VectorCraft's preview can't see names. An object named `stitch:ignore` that a StitchCraft effect sews, its
own or its group's, still shows its stitches there, and `stitch export` leaves it out.

## Clip art to a shape

Draw the shape over the art, select both, and choose **Object › Clipping Mask › Make**. The art sews only
where it shows inside the shape, in the machine file and in `stitch export` alike. A fill sews the part of
its area inside, and a stroke the pieces of its line inside, each on its own. Satin columns are sewn
whole, as Ink/Stitch sews them, and StitchCraft says so (`SC-W0217`). Art wholly outside the shape isn't
sewn (`SC-W0013`). A clipping mask inside another cuts its art to both shapes.

Clip with a path or a compound path. StitchCraft doesn't read the outlines of text, so make paths of text
with **Type › Create Outlines** before you clip with it: until then it clips all the art away, and
StitchCraft says why. Give StitchCraft's effects to the objects in the clipping mask rather than to the
mask itself. VectorCraft runs a group's effects on the clipping shape too, and then shows the art cut to
the stitches they draw there, where the machine file cuts it to the shape (`SC-W0807`).

## Write the machine file

With the [exporters installed](../install.md#the-vectorcraft-plug-ins), choose **File › Export › Export
As**, and **PES embroidery (StitchCraft)** or **DST embroidery (StitchCraft)** as the format. Once the file
is picked, a dialog shows 3 options:

- **Digitize automatically** chooses the stitches of the objects without a StitchCraft effect, as `stitch export` does. It is on by default. Off, those objects sew as drawn,
  as with `stitch export --no-auto`. The objects the Auto effect reaches are digitized automatically
  either way.
- **Machine**, the machine the design is planned for: `document`, the one the document keeps
  ([below](#keep-the-designs-settings-and-machine-with-it)), or the Brother PE800 when it keeps none,
  unless another is chosen.
- **Hoop**, one of that machine's. `usual` is the hoop the document keeps, or the largest of a machine chosen here. The menu has the hoops
  of every machine, and the export says so when the machine hasn't the one chosen. The [list of machines](../reference/profiles.md)
  has each machine's.

A DST file doesn't store its colours. Its export names the threads in the order the machine stops for them. Copy that list before you close
the message.

The design takes the file's name, which machines show. What `stitch export` would say about the design
shows with the export's warnings, one line for each message. When one of them is an error, nothing is
written, and VectorCraft says the first. VectorCraft stops an export that needs more work than it allows
([below](#when-vectorcraft-stops-the-export)).

Or save the document, and run `stitch export` on it. This patch has a fill, a satin border, a curve of
running stitch and 2 squares in a group that a graphic style's fill effect sews. Its placement line is
named `stitch:ignore placement line`:

```console
{{#include ../reference/generated/export-patch.txt}}
```

<!-- shot: patch -->
![The patch as it will sew. A red fill with rows at 45 degrees has a blue satin band and a green curve of running stitch under it. Under them, 2 gold squares with upright rows have the loose thread of the jump between them. The placement line and the start marker are not sewn.](../../images/generated/patch.png)
<!-- /shot -->

`stitch export` writes the file for the machine `--profile` names, or else the one the document keeps, or
else `brother-pe800-5x7`, and `--preview` adds a picture. It is [`stitch plan`](../reference/cli.md#stitch-plan) by another name, which
reads an SVG file the same way and takes the same options.

StitchCraft reads documents of up to 64 MiB. Pictures embedded to trace from can make one larger: place
them with **Link** checked in VectorCraft's Place dialog, and VectorCraft saves a small preview of each
in the document instead.

### When VectorCraft stops the export

VectorCraft lets an export do a fixed amount of work. When a design needs more, VectorCraft doesn't write
the file, and its message names the "instruction budget". A picture traced into shapes with the Auto
effect on it is such a design: it needs 5 to 6 times what VectorCraft allows. VectorCraft doesn't tell the
exporter how much work is left, so StitchCraft doesn't warn you first. The design is fine, and StitchCraft
writes it outside VectorCraft:

- On the desktop, save the document and run `stitch export FILE.vectorcraft -o FILE.pes`. A traced photo
  takes about a second. Add `--preview FILE.png` for the picture of its stitches.
- In the [browser demo](../../browser-demo.md), press **Export PES** or **Export DST** in the Start here
  panel.

Both write the file VectorCraft's export would have written.

## Keep the design's settings and machine with it

From VectorCraft 0.16, a document can keep the machine it is for, and the 3 lengths Ink/Stitch keeps
with a design for all of its objects. With the [plug-ins installed](../install.md#the-vectorcraft-plug-ins),
choose **Object › Plug-ins › StitchCraft Design Settings**, set them, and press OK:

- **Machine**, the machine the design is planned for, the Brother PE800 by default.
- **Hoop**, one of that machine's, its largest by default (`usual`). For a [hoop that isn't listed](fit-the-hoop.md#a-hoop-that-isnt-listed), choose `my own size`, the last, and give its width and height.
- **Basting line**, a loose line that [holds the cloth](hold-the-cloth.md).
- **Fabric color**, which [isn't sewn](leave-the-fabric-bare.md).
- **Shortest jump**, **Shortest stitch** and **Narrowest satin stroke**, in millimetres. Rest the pointer
  on a label for what each does.
- **Turn on export**, for a machine that doesn't turn a design to fit its hoop. In the machine file, 90
  turns the design right about the hoop's centre and -90 turns it left, as Ink/Stitch's rotate on export
  does.

The document saves them. The exporters and `stitch export` plan the design for the machine it keeps,
unless the export's **Machine** and **Hoop** options or `--profile` name another. They use its settings as they use
an SVG file's design settings. Whatever is selected, the filter leaves every object as it is.

VectorCraft opens the dialog at the defaults each time, not at what the document keeps, so set all 7 when
you run it again. A live effect isn't given what the document keeps. The stitches shown as you work are
planned for `brother-pe800-5x7` with the default settings, and a longer shortest stitch shows only in the
machine file and in `stitch export --preview`. A setting that StitchCraft can't read keeps its default,
and `stitch export` says so (`SC-W0812`).

## Draw a test sheet

The [test sheets](../reference/test-sheets.md) drawn as designs, TS-02B to TS-09 and the TS-13 sheets,
can start from VectorCraft 0.16 and later. With the [plug-ins installed](../install.md#the-vectorcraft-plug-ins), choose
**Object › Plug-ins › StitchCraft Test Sheet**, pick the sheet, and press OK. Rest the pointer on
**Sheet** for what each one tests. The sheet is drawn in the middle of the artboard, each shape with its
StitchCraft effect and settings, and shows its stitches. Write it as any design, with **File › Export ›
Export As**. Selected objects stay as they are, and the sheet goes above them, in their group or layer.

The sheet sews as `stitch testsheet` writes it, moved. A fill's rows lie where the document's origin puts
them, so they may fall a little elsewhere across a shape, and look the same. TS-17A's crosses lie on a grid
from the document's origin too, and the sheet moves by whole multiples of 6 mm so that each keeps its cell.
Its turned square lays its grid from its own corner, which moves with it.
The threads keep their colours but not their names in the Brother palette, and the machine file is the same.
StitchCraft Stroke, Satin and Fill must be installed: VectorCraft gives a new object only the effects of
installed plug-ins. The TS-13 sheets need StitchCraft Auto too, which their top halves' shapes have. TS-01,
TS-02 and TS-10A to TS-10C are drawn stitch by stitch, and come from `stitch testsheet` alone. So does TS-16,
whose fill and satin column start and end at positions that the filter would have to draw as markers.

## Read what it says

Each line under the summary names an object by its id in the document, such as `vc:10`, and says what
was done with it. In the patch, the placement line is left out, as its name asks (`SC-I0811`). The group's own gold fill, which the graphic style put on it, isn't
sewn as a shape of its own, and gives the squares their thread. Other messages name what isn't sewn as it
is drawn, with the VectorCraft command that makes it sewable, such as **Type › Create Outlines** for text
(`SC-W0807`). Text sews in an embroidery font once it has StitchCraft's Lettering effect
([letter in VectorCraft](letter-in-vectorcraft.md)), and text under the Auto effect sews in one without it. The [diagnostic codes](../reference/diagnostics.md) page explains each code, as
`stitch explain SC-W0807` does.

## Start, end, origin and stop position markers

A small path named `stitch:start` or `stitch:end`, grouped with a fill or a satin column, marks where the
fill or the column starts or ends, as Ink/Stitch's start and end commands do. The patch's red fill starts
at its start marker. A marker is never sewn, and a group or a layer is never a marker. Put one of each in
a group: StitchCraft names a second one, and uses the first. The middle of the marker counts, so draw it
small, such as a dot or a short line, where the needle is to go in or come out.

A marker grouped with a shape without a StitchCraft effect sets that shape by hand. StitchCraft doesn't
digitize it automatically. It sews as drawn, a fill filled and a stroke run, from where the marker says.
With `stitch export --auto`, or under the Auto effect, the shape is digitized automatically all the same,
and the marker is unused (`SC-W0807`).

A small path named `stitch:origin`, anywhere in the document, is the design's origin, which goes to the
hoop's centre, as Ink/Stitch's origin command is. Without one, the middle of the design goes there. One named
`stitch:stop-position` is where the frame moves before each stop, clear of the needle, so you can place an
appliqué or check the work. Draw at most one of each. StitchCraft doesn't write a file of a design with 2
origins, or with 2 stop positions and a stop (`SC-E0819`), and neither does Ink/Stitch.

## When it sews wrong

`stitch bug-report design.vectorcraft --says "what is wrong"` writes a bundle that includes the document.
[Report a bug](report-a-bug.md) says what to do with it.
