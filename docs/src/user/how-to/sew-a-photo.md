# Sew a photo in a few threads

`stitch plan photo.jpg` picks 8 colours from the photo, has VectorCraft trace it in them and digitizes the
shapes. You need VectorCraft's command line ([install](../install.md#vectorcrafts-command-line)).

```sh
stitch plan photo.jpg --style photo --size 90 -o photo.pes --preview photo-sewn.png
```

`--style photo` sews the whole picture, its background too
([styles](../stitches/automatic.md#a-photo-traced-in-layers)). Below on the left is a photo. On the right it
is laid flat in the 8 colours picked, which is what VectorCraft traces, and the swatches show the colours:

<!-- shot: photo-own-colours -->
![On the left, a photo of a yellow-green pear with a brown stem on a light grey backdrop, a small red berry at its lower right. On the right, the same photo laid flat in 8 colours: the pear in 4 flat greens from pale to dark olive with ragged edges between them, its stem brown, and the berry red with a dark side. Below, a swatch of each colour, the one that covers most first: light grey, 4 greens, red, brown and a greyish green that shows only as a thin rim on the pear.](../../images/generated/photo-own-colours.png)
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
  colours, and the nearest of them may be another colour, as Russet Brown is for this green. Don't thread by it.
  `SC-W0607` says when the 2 are far apart.

The preview shows each thread in its own colour, and the report (`--report photo.json`) lists the colours too.

## Change the colours

- `--colours 6` picks 6. Fewer colours are fewer thread changes, and small colours go first. With 8 a
  photo takes 7 to 9 thread changes, and each colour more adds one or 2.
- `--keep-colour` and `--drop-colour` name threads of the machine to use or to leave out. The colours are then
  picked from the machine's threads alone.
- `--subject` cuts the subject out first, and the colours are picked from it alone
  ([how](cut-out-a-photos-subject.md)).

## What a photo loses

A soft pattern, such as a leopard's spots, fades into the fur around it. Dark skin before a dark, muted
background may share a thread with it. With 8 colours, small bright things can take the thread of
something near in colour: of a row of 5 bright hats, the pink one sewed in the red one's thread. Look at the
preview before you sew. These are results on a screen, and no photo sewn this way has been judged on fabric yet.

A logo or a drawing in a few flat colours isn't treated as a photo. It is traced as it is, in at most 6 of the
machine's threads.
