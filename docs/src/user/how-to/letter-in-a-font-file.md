# Set text in a font file

`stitch lettering` also sews text in an ordinary font file, a TrueType or OpenType font such as the ones a
computer shows text in. Nobody digitized its letters for embroidery: StitchCraft digitizes each letter's
outline as it digitizes a drawn shape, by its width at the height it sews. For lettering a person digitized
letter by letter, use an [embroidery font](set-text-in-a-font.md).

## Sew a word

Name the text, the font file, the height of its capitals in millimetres and the machine file:

```sh
stitch lettering "Camp Elk 47" --font OpenSans.ttf --height 12 -o camp.pes --preview camp.png
```

The height is the font's capitals' height, so an H is 12 mm tall, and a font file needs it. A font
states that height, and `stitch` checks it against the tops of the font's H, I, E and X. When the stated
height lies more than 5 % under the lowest of their tops or over the highest, or the font states none,
the text is set by the median of their tops, and `SC-W1132` says so. A font with neither is refused
with `SC-E1126`.

The fonts VectorCraft's users have are in [craft-fonts](https://github.com/storytold/craft-fonts). With
`CRAFT_FONTS_DIR` naming a checkout of it, name a font by its family and style, and `stitch` checks the
file against the checkout's list before it reads it:

```sh
CRAFT_FONTS_DIR=~/src/craft-fonts stitch lettering "Camp Elk 47" --font "Lato Bold" --height 12 -o camp.pes
```

## Choose the instance

A variable font has many weights in one file. `--instance` picks one of the instances it names, such as
`Bold`, and `regular`, the default, takes the one named Regular. `--axes` gives values of its axes instead:

```sh
stitch lettering "Camp Elk" --font Montserrat.ttf --axes wght=600 --height 12 -o camp.pes
```

A collection file (`.ttc`) has several fonts, and `--face` picks one, from 0.

## Space, align and trim

`--letter-spacing`, `--word-spacing`, `--line-height`, `--align` and `--trim` work as they do with an
embroidery font, in millimetres at the height you set. The text sews in reading order, letter after letter
and line after line. `--scale`, `--color-sort`, `--back-and-forth` and `--widen-percent` belong to
embroidery fonts, and setting text in a font file along a path comes later, so they are refused here.

## What sews

By default each letter sews as rows of a plain fill, edge to edge, one fill for each letter and each dot,
without an outline or an underlay of its own. A dot too small for rows runs round its outline. To sew satin
columns instead, add `--set auto_narrow_rows=false`. The rest of this section says how they sew.

With the setting off, each letter is digitized by width. A stroke too narrow for satin stitches runs, and a stroke as wide as a
satin column sews as one. A part as wide as a fill is filled. A letter's stroke that turns a corner, as in s, v
or 7, is cut there into columns. A piece that still can't be a clean satin column sews as one all the same,
or as a triple run, with `SC-W1128`. An s's spine bends so tightly that its cut would
still crowd. Such a part isn't cut: it is one satin column, with `SC-W1128`. Now and then a piece can't be
measured, and the letter's part sews filled instead, with `SC-W1129`. The picture shows an s sewn as one
column beside letters that sew as columns, at capitals 25 mm tall.

Letters too thin for satin columns, small letters of a light face, sew as rows of a plain fill, with
`SC-W1133`. The rows fill each stroke edge to edge. A run along its middle left a third of the letter
bare. A dot too small for rows runs round its outline. The picture shows letters at capitals 4 mm.

<!-- shot: small-rows -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters, capitals 4 mm tall, sewn as rows. Each stroke is filled edge to edge with short straight rows across it and a run along its edge. The letters stand solid at their drawn width. The dot of the i runs round its outline. The stitches are on the left and the letters as they sew on the right., the stitches](../../images/generated/small-rows-1.png) | ![The same letters, capitals 4 mm tall, sewn as rows. Each stroke is filled edge to edge with short straight rows across it and a run along its edge. The letters stand solid at their drawn width. The dot of the i runs round its outline. The stitches are on the left and the letters as they sew on the right., as they sew](../../images/generated/small-rows-2.png) |
<!-- /shot -->

<!-- shot: glyphs-sewn -->
![The same letters s, v, 7, i and H sewn from a font file at capitals 25 mm tall: the s as one satin column that fans round its bends, and the v, 7, i with its dot, and H as satin columns, joined left to right by thin grey jump threads.](../../images/generated/glyphs-sewn.png)
<!-- /shot -->

## What to check

- **Small text.** Under capitals of about 8 mm, the strokes of a regular weight are narrower than 1 mm and
  sew as running stitches, which look thin. Choose a bold weight or larger letters.
- **Thick and thin strokes.** A serif or display font's letters, whose strokes swell and thin, are often
  filled whole. Try a sans font.
- **Thread between letters.** The jumps inside a letter and between letters aren't cut by every machine.
  `--trim` adds trims, and the preview shows the threads to cut by hand.
- **An error stops the file.** When planning a letter says an error, no machine file is written, as with
  any design.
