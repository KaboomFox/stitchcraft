# Sew a font's sample

Before you letter in a font, sew its sample. `stitch font sample` sews every glyph of a font at the least
and the greatest height it sews at, with 2 pangrams and the font's kerning pairs, on sheets that fit your
hoop. It also measures each glyph alone and writes what it found to a report.

## Sew a sample

Name the font, the machine file and the profile of your hoop:

```sh
stitch font sample OpenSans.ttf -p brother-pe800-5x7 -o sample.pes --preview sample.png --report sample.json
```

The font is a font file, an embroidery font's folder, or a font's family and style in the craft-fonts
checkout that `CRAFT_FONTS_DIR` names, as [`stitch lettering --font`](letter-in-a-font-file.md) takes it.
When the sample needs more than one sheet, the first is written to `sample.pes` and the next ones beside it
as `sample-2.pes`, `sample-3.pes` and on. Each preview is numbered the same way.

## The heights

An embroidery font states the heights it sews at in its `font.json`, and its sample takes them. A font file
states none, so its sample sews at capitals 6 and 25 mm tall. `--least-height` and `--greatest-height`
change them:

```sh
stitch font sample OpenSans.ttf --least-height 8 --greatest-height 20 -o sample.pes
```

`--face`, `--instance` and `--axes` pick a font of a collection, or an instance of a variable font, as they
do for lettering.

## What the sheet shows

From the top: each glyph at the least height, then each at the greatest, then the pangrams at the least
height, and the font's kerning pairs at the greatest, the 40 kerned the most. The picture shows the sample
of a small font built for StitchCraft's tests, which has 8 glyphs.

<!-- shot: font-sample -->
![TS-15, the sample sheet of a small font built in code, in black on cream. At the top, its 8 glyphs, A E L O V Y Á and a lone accent, as thin runs 6 mm tall. Below, the same glyphs as satin columns 25 mm tall on 2 rows. Below them, the pangram in capitals 6 mm tall, with only the letters the font has, and at the bottom its 3 kerning pairs LY, AV and VA 25 mm tall. Loose jump threads run between the glyphs and from each row to the next.](../../images/generated/font-sample.png)
<!-- /shot -->

A glyph that can't be sewn alone at a height is left out of the sheet at that height, so that the others
sew, and `SC-W1130` names it. So is a glyph, word or pair wider than the hoop.

## The report

`--report` writes a JSON file with each glyph at each height: the stitch types it sews as, its stitches,
jumps and trims, its jumps inside the glyph, whether it was refused, and what StitchCraft said of it. Its
totals count, for each height, the glyphs refused, the glyphs that mix stitch types and the jumps inside
glyphs. Read them beside the sewn sheet: a glyph that mixes satin columns and runs, or jumps inside
itself, is where to look first.
