# Sew a photo in a few threads

`stitch plan photo.jpg` picks 8 colours from the photo, has VectorCraft trace it in them and digitizes the
shapes. You need VectorCraft's command line ([install](../install.md#vectorcrafts-command-line)).

```sh
stitch plan photo.jpg --style photo --size 90 -o photo.pes --preview photo-sewn.png
```

`--style photo` sews the whole picture, its background too
([styles](../stitches/automatic.md#a-photo-traced-in-layers)). It also lays every picture as a photo, where `stitch`
otherwise [tells by its pixels](#without-the-photo-style) what it is. Below on the left is a photo. On the right it
is laid flat in the 8 colours picked, which is what VectorCraft traces, and the swatches show the colours:

<!-- shot: photo-own-colours -->
![On the left, a photo of a yellow-green pear with a brown stem on a light grey backdrop. A small red berry lies at its lower right. On the right, the same photo laid flat in 8 colours. The pear is in 4 flat greens from pale to dark olive, with ragged edges between them. Its stem is brown. The berry is one flat red. Below is a swatch of each colour, the one that covers most first. They run from light grey through 4 greens to red, a greyish green and brown. The greyish green shows only as a thin rim on the pear.](../../images/generated/photo-own-colours.png)
<!-- /shot -->

## Read the list of threads

`stitch plan` prints the threads in the order they sew. This is the start of such a list:

```text
threads   1. brown (#7b4a2d), shown as Brother PEC 24 "Dark Brown"
          2. olive green (#75882b), shown as Brother PEC 17 "Russet Brown"
```

- **The words and the colour after them are the thread to use.** Hold your spools or your thread chart against
  the colour, here `#7b4a2d`, on a screen, and take the nearest. 2 threads can have the same words, so go by the
  colour.
- **"shown as" is what the machine's screen says.** A PES file can only name one of the machine's own 61
  colours. The nearest may look different, as Russet Brown does beside this green. Don't thread by it.
  `SC-W0607` says when the 2 are far apart.

The preview shows each thread in its own colour, and the report (`--report photo.json`) lists the colours too.

## Change the colours

- `--colours 6` picks 6. Fewer colours are fewer thread changes, and small colours go first. Each colour
  more adds one or 2 changes.
- `--keep-colour` and `--drop-colour` name threads of the machine to use or to leave out. The colours are then
  picked from the machine's threads alone.
- `--subject` cuts the subject out first, and the colours are picked from it alone
  ([how](cut-out-a-photos-subject.md)).

## Thread changes

Nearly every photo takes 9 thread changes at the most. Often a thread is needed a second time for a few tiny areas alone.
When the first plan of a photo without `--colours` has more than 9, those areas take the thread of a neighbour, and the
photo keeps its 8 colours. Below, the small red spot on the cherry's shade would need red a second time. `SC-I1212` says
how many areas changed:

<!-- shot: photo-shared-thread -->
![A red cherry on grey, drawn twice, with a dark red shade along its lower right side. On the left a small red spot lies on the shade, ringed. Under it 4 spools stand for the threads in the order they sew: grey, red, dark red and red again, the last one ringed. On the right the ring on the shade is empty, as the spot sews in the dark red round it. Under it are 3 spools: grey, red and dark red.](../../images/generated/photo-shared-thread.png)
<!-- /shot -->

```text
info SC-I1212: The photo took 11 thread changes, more than 9, so 4 areas took the thread of a neighbour, 12.6 mm² in all. It now takes 9, with every colour kept.
```

Look at those areas in the preview. An area that stands out in the photo changes only to a thread that is about as near.
Some photos still have more than 9. `stitch plan` lays those again with fewer small patches, and then in 7 colours.
`SC-I1210` says so:

```text
info SC-I1210: The photo took 11 thread changes, more than 9, so it was laid again more simply. It now takes 8.
```

Each time takes some seconds more. `--colours 8` keeps the first plan, with every small patch.

## Size and time

Without `--size` the photo sews as large as the hoop holds. That takes `stitch plan` about 16 seconds on 2 cores, and up to 47
for a photo of many small shapes. At 60 mm it takes about 4. A photo that sews larger than 250 cm² is laid a little
coarser, and `SC-I1211` says so.

## Eyes and other pairs

2 small parts that look alike in the photo, such as the eyes of a dog, are sewn in one thread where that can be
told. It can fail when one eye lies in shadow. Look at the eyes in the preview first.

## A photo of a face

Sew a face 25 mm tall or more, from the forehead to the chin. Under 15 mm it is hard to read. `--size` sets the longer side
of the whole photo, so crop the photo close to the face, or give a larger size. The picture shows a drawn portrait and
the same laid flat, with a face 10, 15 and 25 mm tall:

<!-- shot: photo-face-sizes -->
![A drawn portrait of a woman in brown hair and a blue top, and to its right the same laid flat in 8 colours or fewer with a face 10, 15 and 25 mm tall. At 10 mm the face is one bare patch of skin. At 15 mm it has its lips, a shadow down one side and one dark spot for an eye. At 25 mm both eyes are there with their whites, and both brows.](../../images/generated/photo-face-sizes.png)
<!-- /shot -->

The advice comes from 12 faces laid flat at 7 sizes and looked at on a screen. Skin in deep shadow can turn black, and a bright
light on the skin can turn white. Look at the preview first.

## Limits

Dark skin before a dark, muted background may share a thread with it. A small bright thing can still take the
thread of something near it in colour. Spools change the picture more than anything here: 2 colours that lie
close in the list can end on spools that lie far apart. Lay the spools beside each other in the order of the list
before you sew, and swap one that jumps out. These are results on a screen, and no photo sewn this way has
been judged on fabric yet.

A logo or a drawing in a few flat colours is traced as it is given, in the colours it is drawn in. `SC-I1213` lists them.
Choose the spool nearest each.

## Without the photo style

Leave out `--style photo` and `stitch` tells a photo from a drawing by its pixels. A dark tree before a white sky looks
like a drawing at first, since most of it is one flat colour. Its leaves fall into thousands of pieces, so it is laid as
a photo all the same:

<!-- shot: photo-or-drawing -->
<!-- /shot -->

`SC-I1208` then says so. If your picture is a logo after all, give `--style logo`. Give `--style photo` for any photo you
sew. It also sews the background, and it cuts fewer threads.
