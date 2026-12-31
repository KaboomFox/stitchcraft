# Sew a photo in a few threads

`stitch plan photo.jpg` picks 8 colours from the photo, has VectorCraft trace it in them and digitizes the
shapes. You need VectorCraft's command line ([install](../install.md#vectorcrafts-command-line)).

```sh
stitch plan photo.jpg --style photo --size 90 -o photo.pes --preview photo-sewn.png
```

A photo from an iPhone is a HEIC file, and `stitch` takes it as it comes. Your Mac opens it, and so does a Windows computer that has Microsoft's HEIC
extensions. If `SC-E0828` says that yours can't, mail the photo to yourself from the phone, which sends a JPEG file.

`--style photo` sews the whole picture, its background too
([styles](../stitches/automatic.md#a-photo-traced-in-layers)). Without it `stitch`
[tells by the pixels](#without-the-photo-style) whether the picture is a photo, and gives a photo the same style. Below on the left is a photo. On the right it
is laid flat in the 8 colours picked, which is what VectorCraft traces, and the swatches show the colours:

<!-- shot: photo-own-colours -->
![On the left, a photo of a yellow-green pear with a brown stem on a light grey backdrop. A small red berry lies at its lower right. On the right, the same photo laid flat in 8 colours. The pear is in 4 flat greens from pale to dark olive, with ragged edges between them. Its stem is brown. The berry is one flat red. Below is a swatch of each colour, the one that covers most first. They run from light grey through 4 greens to red, a greyish green and brown. The greyish green shows only as a thin rim on the pear.](../../images/generated/photo-own-colours.png)
<!-- /shot -->

## Read the list of threads

`stitch plan` prints the threads in the order they sew. This is the start of such a list:

```text
threads   1. brown (#7b4a2d), shown as Brother PEC 24 "Dark Brown", about 9.4 m
          2. olive green (#75882b), shown as Brother PEC 17 "Russet Brown", about 12 m
```

- **The words and the colour after them are the thread to use.** Hold your spools or your thread chart against
  the colour, here `#7b4a2d`, on a screen, and take the nearest. 2 threads can have the same words, so go by the
  colour.
- **"shown as" is what the machine's screen says.** A PES file can only name one of the machine's own 61
  colours. The nearest may look different, as Russet Brown does beside this green. Don't thread by it.
  `SC-W0607` says when the 2 are far apart.
- **The length is [about how much of it is sewn](watch-a-design-sew.md#how-long-it-sews-and-how-much-thread-it-takes).**

The preview shows each thread in its own colour, and the report (`--report photo.json`) lists the colours too.

## Change the colours

- `--colours 6` picks 6. Fewer colours are fewer thread changes, and small colours go first. Each colour
  more adds one or 2 changes.
- `--keep-colour` and `--drop-colour` name threads of the machine to use or to leave out. The colours are then
  picked from the machine's threads alone.
- `--subject` cuts the subject out first, and the colours are picked from it alone
  ([how](cut-out-a-photos-subject.md)).

## The animal or person in the photo

The subject of the photo, such as a dog on a lawn, can get a larger share of the 8 threads than
what is behind it. `stitch plan` finds the subject by itself, lays the photo both ways and sews the better one. Below on the
left is a drawn photo, in the middle the same with every part counted alike, and on the right as it sews:

<!-- shot: photo-subject-threads -->
![A drawn photo of a black dog with brown eyes, a grey muzzle and a pink tongue on a lawn with yellow, white, pink and red flowers, before a house with a red roof. Beside it is the photo laid flat in 8 colours, twice. In the first the muzzle is black with 4 brown streaks, and the eyes are dull brown rings without a light. In the second the muzzle is one dark grey, the eyes are a clearer brown with a light in each, and the roof, the red and the pink flowers and the tongue share one red.](../../images/generated/photo-subject-threads.png)
<!-- /shot -->

`SC-I1214` says when the subject was favoured:

```text
info SC-I1214: 2 pictures of the photo were laid, and the second sews: its subject got a larger share of the threads than its background, and the small spots of the subject, as eyes are, show better.
```

- **Look at the background in the preview.** It may have lost a colour, as the pink flowers here did.
- **Look at the outline of a light animal** on a ground of nearly its own colour. It can get lost. `--keep-colour` with a thread of
  the machine brings a colour back. The photo is then laid once, in threads of the machine.
- **The eyes of a very dark dog** often stay lost at 90 mm.

`SC-I1215` says when no subject was found. Every part of the photo then counts alike.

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
Some photos still have more than 9, or would come to 9 only by changing a large area. `stitch plan` lays those again with fewer small patches, and then in 7, 6 and 5 colours until one has no more than 9.
`SC-I1210` says so:

```text
info SC-I1210: The photo took 11 thread changes, more than 9, so it was laid again more simply. It now takes 8.
```

Each time takes some seconds more. `--colours 8` keeps the first plan, with every small patch.

## Size and time

Without `--size` the photo sews as large as the hoop holds. That takes `stitch plan` about 20 seconds, and up
to 50 for a photo of many small shapes. At 90 mm it takes about 13. Finding the subject takes 5 of them and 411 MB of memory. A photo that sews larger than 250 cm² is laid a little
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

A logo from a program that makes pictures, or from a scan, often has grain: each pixel lies a little off its colour, like fine sand. `stitch` takes
that noise off first, and `SC-I1220` says so:

<!-- shot: drawing-grain -->
![A badge in navy lines on cream, 3 times: a boat with 2 sails over waves and the word HAVEN, in 2 rings. On the left it has grain, like fine sand. In the middle, laid flat as a photo, the lines of the sails, the waves and the outer ring are broken, a part of the V is grey, and pale pink clouds lie on the cream. On the right, cleaned, every line is whole and the cream is even.](../../images/generated/drawing-grain.png)
<!-- /shot -->

On the left is a badge with grain, in the middle what a photo's rules make of it, and on the right what is traced.

## Without the photo style

Leave out `--style photo` and `stitch` tells a photo from a drawing by its pixels. `SC-I1216` says that it took the picture
for a photo, which then sews as with the style. A dark tree before a white sky looks
like a drawing at first, since most of it is one flat colour. Its leaves fall into thousands of pieces, so it is laid as
a photo all the same:

<!-- shot: photo-or-drawing -->
![On the left, a photo of a tree with a brown trunk and a round crown of small green leaves before a white sky. In the middle, a part of it near the trunk drawn larger, in the 10 colours or fewer of a drawing. It shows hundreds of separate leaves, small green or brown discs on white and on the trunk. On the right, the same part laid flat as a photo. The crown is a few broad patches of light and dark green. They turn grey-green and grey where the leaves thin out, and the brown trunk stands beside them.](../../images/generated/photo-or-drawing.png)
<!-- /shot -->

`SC-I1208` then says so. If your picture is a logo after all, give `--style logo`. Give `--style photo` when `stitch` takes your
photo for a drawing, as it may with one under 600 pixels wide.

## A photo of a patch

For a photo or a scan of a sewn patch give `--style patch`. A photo shows each thread of the patch in many shades. This style
reads which few threads the patch was sewn in, and sews it in those, with clean letters and borders:

```sh
stitch plan patch.jpg --style patch --size 90 -o patch.pes --preview patch-sewn.png
```

Below on the left is such a photo, in the middle as `--style photo` lays it flat, and on the right as `--style patch` does, on blue fabric:

<!-- shot: photo-of-a-patch -->
![On the left, a photo of a round sewn patch on a cream table. A white peak stands on green ground before a navy sky with a gold sun, and the border is gold. Its threads are lighter and darker by turns, and it throws a soft shadow. In the middle, the photo laid flat as a photo. The table is a grey square, the border is striped in 2 golds, and thin dark lines run along the peak. On the right, the patch laid in the patch style, on blue fabric, larger, without the table. It has 4 flat colours: navy, gold, white and green.](../../images/generated/photo-of-a-patch.png)
<!-- /shot -->

`SC-I1218` lists the threads, and `SC-I1219` says that the table round the patch was left out:

```text
info SC-I1218: The picture was read as a patch sewn in 2 threads, and laid flat in them: dark blue #243274, light yellow #dfac2d.
info SC-I1219: What lies round the patch was left out, and the patch fills the size asked for.
```

- **Lay the patch on something light and plain,** such as a sheet of paper. A dark or patterned ground is sewn too. Crop the
  photo to the patch if it lies on one.
- **Look for a missing colour in the preview.** 2 blues can be read as one. Name a pixel of the missing one with `--keep-colour X,Y`.
- **Look at a white or light grey border.** It can go with a light table. Crop the photo to the patch, or lay it on a coloured sheet.
- **Tiny words run together.** Sew the patch larger, or set the words again with [`stitch lettering`](set-text-in-a-font.md).

A patch may be somebody's badge or trademark. Ask before you sew one that isn't yours.

## A thing on white paper

Photograph a small thing on a sheet of white paper that fills the picture, and leave out the style. `stitch plan` then leaves the
paper out, and its soft shadows too. Below on the left is such a photo, in the middle all of it laid flat, and on the right
without the paper, on blue fabric:

<!-- shot: photo-on-paper -->
![On the left, a photo of a yellow-green pear with a brown stem and a small red berry on light grey paper, with a faint shadow under the pear. In the middle, all of it laid flat in 8 colours. The paper is one light grey square. On it lie the pear in 4 greens, with a thin grey rim, and the berry in one red. On the right, the same laid flat without the paper, on blue fabric. The fabric shows round the pear and the berry up to their edges. There is no rim, the pear has a pale yellow highlight as well, and the berry has 2 reds.](../../images/generated/photo-on-paper.png)
<!-- /shot -->

```text
info SC-I1217: No style was given, and the picture was taken for a photo of a thing on plain white paper, so it is planned in the photo style without the paper.
```

- **To sew the paper too,** give `--style photo`.
- **Leave paper on every side of the thing.** It is left out only when it makes up at least four fifths of the picture's edge.
- **Look at a white thing in the preview.** It can lose parts to the paper. A coloured sheet and [`--subject`](cut-out-a-photos-subject.md) avoid that.
- **Paper inside the thing sews,** as in the handle of a cup.
