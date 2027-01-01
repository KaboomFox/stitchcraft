# How-to guides

Each guide solves one problem.

<!-- shot: patch -->
![The patch as it will sew. A red fill with rows at 45 degrees has a blue satin band and a green curve of running stitch under it. Under them, 2 gold squares with upright rows have the loose thread of the jump between them. The placement line and the start marker are not sewn.](../../images/generated/patch.png)
<!-- /shot -->

## Machine files and hoops

- [Check a machine file before sewing](check-a-file.md) with `stitch inspect` and `stitch preview`
- [Watch a design sew](watch-a-design-sew.md), stitch by stitch, in a browser, and print it at its real size
- [Judge a machine file](judge-a-file.md): its stitch lengths, moves, thickness and hoops, in words and as JSON
- [Use stitch from a program or an agent](use-stitch-from-a-program.md): what it can do and what it found, as JSON
- [Convert between machine formats](convert-formats.md) with `stitch convert`
- [Fit a design to the hoop](fit-the-hoop.md) when it is larger than the hoop or the comfort zone
- [Sew in the threads you have](sew-in-your-threads.md) in the place of a design's own
- [Put 2 designs in one file](join-designs.md), such as a picture and a name
- [Make one file for each name](one-file-for-each-name.md) of a list, such as the shirts of a team

## Drawing in VectorCraft

- [Embroider a VectorCraft design](embroider-a-vectorcraft-design.md) with the plug-ins and
  `stitch export`
- [Open a design you bought](open-a-design-you-bought.md), with every stitch it has
- [Make satin columns and keep presets in VectorCraft](vectorcraft-columns-and-presets.md) with
  VectorCraft's own commands and Graphic Styles
- [Route satin columns](route-satin-columns.md) in VectorCraft, as Ink/Stitch's Auto-Route Satin Columns
- [Cut, make and thin satin columns](change-satin-columns.md) in VectorCraft
  routes them
- [Route running stitches](route-running-stitches.md) in VectorCraft, as Ink/Stitch's Auto-Route Running
  Stitch routes them
- [Make a patch](make-a-patch.md): a satin border round a whole design
- [Sew an appliqué](sew-an-applique.md): a piece of fabric under a satin border
- [Leave the fabric's colour unsewn](leave-the-fabric-bare.md), as the black of a logo on a black cap
- [Hold the cloth with a basting line](hold-the-cloth.md), for a towel or a cap that doesn't go in the hoop
- [Sew underlays first](sew-underlays-first.md) where satin columns cross, or a border lies over a fill

## Text

- [Set text in an embroidery font](set-text-in-a-font.md) with `stitch lettering`
- [Set text in a font file](letter-in-a-font-file.md), TrueType or OpenType, with `stitch lettering --font`
- [Sew a font's sample](sample-a-font.md) before you letter in it, with `stitch font sample`
- [Draw a name in VectorCraft as it sews](draw-a-name-in-vectorcraft.md), straight or bent
- [Letter in VectorCraft](letter-in-vectorcraft.md): a text object sews in an embroidery font
- [Letter a picture](letter-a-picture.md): an embroidery font in place of the letters a picture was traced with

## Pictures

- [Sew a photo in a few threads](sew-a-photo.md), in colours picked from it, and read the list of threads
- [Cut a photo's subject out](cut-out-a-photos-subject.md) before it is traced, so that its background
  isn't sewn (`stitch plan --subject`)
- [Keep small parts of a picture](keep-small-parts.md), such as an eye, from merging into their
  neighbours, with a mark
- [Make the rows of a fill follow a form](guide-the-rows.md), such as fur or a petal, with a line drawn
  over the picture
- [Look at one object of a design](look-at-one-object.md), its stitches and problems, or an area close up
- [Find a shape by its name](find-a-shape.md) in VectorCraft's Layers panel, the notices and the report
- [Expand an automatic design](expand-an-automatic-design.md) into shapes you edit one by one
  (`stitch expand`)

## When something goes wrong

- [Report a bug](report-a-bug.md) with a bundle that reproduces it (`stitch bug-report`)

A guide on stopping a fill from puckering waits for the sew-outs. StitchCraft can't yet open an Ink/Stitch design in
VectorCraft with its settings (step M8.12 of the [roadmap](../../plan/roadmap.md)), but `stitch plan` sews an
Ink/Stitch file as it is.
