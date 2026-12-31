# Open a design you bought

VectorCraft opens a design you bought, such as a PES file, with every stitch it has. You can draw beside it, and export both as one
file.

<!-- shot: vectorcraft-bought-design -->
![VectorCraft's canvas with an orange cat's face on a beige disc in a blue ring and the name Biscuit under it, a finished design placed from its machine file, inside an oval green satin border drawn around it.](../../images/generated/vectorcraft-bought-design.png)
<!-- /shot -->

*A finished design placed in a drawing, with a satin border drawn around it.*

You need VectorCraft 0.25 or later, with [StitchCraft Embroidery Files and StitchCraft Stroke](../install.md#the-vectorcraft-plug-ins) installed.

## Open it or place it

- **File › Open** opens the file as a new document.
- **File › Place** puts it in the document you have open, as one group with the file's name.

Both take files ending in `.pes`, `.pec`, `.dst` and `.jef`. Keep the ending your file came with, since VectorCraft goes by it.

## What you get

Each part the machine sews without cutting the thread is an object, named for its thread. The lowest in the **Layers** panel sews first.
Each has StitchCraft Stroke with the method Manual stitch and **Keep every stitch** checked.

A design has very short stitches at the ends of its parts. They are the knots that keep the thread from coming loose. **Keep every stitch**
has them sewn. Leave it checked.

- **Another thread:** select the object and change its stroke's colour.
- **Another place, or turned:** move or turn the group. The stitches keep their lengths.
- **More text:** use [StitchCraft Lettering](letter-in-vectorcraft.md), such as for a name.
- **Without a part:** delete its object.

Then [export it](embroider-a-vectorcraft-design.md#write-the-machine-file) for your machine. The design sews the stitches it came with.

## What to know

- **Size.** The stitches move apart as you make the design larger, and together as you make it smaller. Stay within a tenth. For more, ask the
  seller for the size you want.
- **A DST file has no colours.** VectorCraft shows its threads in made-up ones, and `SC-W0604` says so. Give each object the colour of the thread you use.
- **It is stitches, not shapes.** A fill in it is a line back and forth, so you can't change its angle or its density.

## Without VectorCraft

The simple app opens the same files. It turns a design, fits it to your hoop and adds a name. With the `stitch` program,
[`stitch convert`](convert-formats.md#turned-or-a-little-larger) turns one and [`stitch join`](join-designs.md) puts 2 together. An agent
has both as tools.
