# Set text in a font file

`stitch lettering` also sews text in an ordinary font file, a TrueType or OpenType font such as the ones a
computer shows text in. Nobody digitized its letters for embroidery: StitchCraft digitizes each letter's
outline as it digitizes a drawn shape, at the height it sews. For lettering a person digitized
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
embroidery fonts and are refused here. So is `--path`: StitchCraft can't yet set text in a font file along a path.

## What sews

Each letter sews as rows of a plain fill, edge to edge. A letter is one fill, and so is each dot. A dot too
small for rows runs round its outline. The letters look flat and even at every size, small ones too.

<!-- shot: letters-rows -->
| the stitches | as they sew |
|:-:|:-:|
| ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., the stitches](../../images/generated/letters-rows-1.png) | ![The same letters s, v, 7, i and H, capitals 8 mm tall, sewn as glyphs with their narrow parts as rows, the default since M13.97. The stitches are on the left and the letters as they sew on the right. Each letter is one flat fill of short straight rows edge to edge: the s lies smooth round its bends, and the v's strokes meet at its foot in one fill. The dot of the i is a fill of its own. Short sewn threads join the letters, and a jump thread runs from the 7 to the i along their foot., as they sew](../../images/generated/letters-rows-2.png) |
<!-- /shot -->

## Satin letters instead

For letters with satin's shine, turn the rows off:

```sh
stitch lettering "Camp Elk 47" --font OpenSans.ttf --height 12 --set auto_narrow_rows=false -o camp.pes
```

Each stroke then sews by its width:

- A stroke as wide as a satin column sews as one, and a stroke wider than 7 mm is filled. A stroke that
  turns a corner, as in s, v or 7, is cut there into columns.
- An s's spine bends too tightly for a clean column. Such a stroke sews as one column all the same,
  or as a triple run, with `SC-W1128`. Now and then a piece can't be measured, and that part of the letter
  is filled, with `SC-W1129`.
- When the text's strokes are too thin for satin, the whole text sews as rows after all. `SC-W1133` says so,
  and from what height it would sew satin.

<!-- shot: glyphs-sewn -->
![The same letters s, v, 7, i and H sewn from a font file at capitals 25 mm tall: the s as one satin column that fans round its bends, and the v, 7, i with its dot, and H as satin columns, joined left to right by thin grey jump threads.](../../images/generated/glyphs-sewn.png)
<!-- /shot -->

## What to check

- **Small text.** Look at the preview at life size. The holes of an a or an e close first. Choose a bolder
  weight, or larger letters.
- **Thick and thin strokes,** with satin letters. A serif or display font's letters, whose strokes swell and
  thin, are often filled whole. Try a sans font.
- **Thread between letters.** The jumps inside a letter and between letters aren't cut by every machine.
  `--trim` adds trims, and the preview shows the threads to cut by hand.
- **An error stops the file.** When planning a letter says an error, no machine file is written, as with
  any design.
