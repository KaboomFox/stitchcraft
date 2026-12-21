# Sew a font's sample

Before you letter in a font, sew its sample. `stitch font sample` sews a font's glyphs at the least and the
greatest height it sews at, with 2 pangrams and the font's kerning pairs, on sheets that fit your
hoop. It also measures every glyph alone and writes what it found to a report.

## Sew a sample

Name the font, the machine file and the profile of your hoop:

```sh
stitch font sample OpenSans.ttf -p brother-pe800-5x7 -o sample.pes --preview sample.png --report sample.json
```

The font is a font file, an embroidery font's folder, or a font's family and style in the craft-fonts
checkout that `CRAFT_FONTS_DIR` names, as [`stitch lettering --font`](letter-in-a-font-file.md) takes it.
A sample often needs more than one sheet. The first goes to `sample.pes`, the second to `sample-2.pes`
beside it, and so on, and the previews are numbered the same way.

## The heights

An embroidery font's sample sews at the heights its `font.json` states. A font file states none, and
its sample sews at capitals 6 and 25 mm tall. `--least-height` and `--greatest-height`
change them:

```sh
stitch font sample OpenSans.ttf --least-height 8 --greatest-height 20 -o sample.pes
```

`--face`, `--instance` and `--axes` pick a font of a collection, or an instance of a variable font, as they
do for lettering.

## The sheets

By default the sheets sew the glyphs of Basic Latin, the letters, digits and punctuation of English text:
94 glyphs at most, 8 to 10 sheets of the 5 × 7 in hoop for most fonts. `--all-glyphs` sews every glyph of
the font, which for a font of hundreds of glyphs takes 50 sheets or more. `--characters` sews the glyphs of
the characters you name, such as another script's letters:

```sh
stitch font sample Roboto.ttf --characters "АБВГДЕЖЗабвгдеж" -o cyrillic.pes
```


The first rows sew each glyph at the least height, and the next ones sew each at the greatest.
Below them come the pangrams at the least height and the font's kerning pairs at the greatest, the 40
kerned the most. The picture shows the sample
of a small font built for StitchCraft's tests, which has 8 glyphs.

<!-- shot: font-sample -->
![TS-15, the sample sheet of a small font built in code, in black on cream. At the top, the 6 of its 8 glyphs that are Basic Latin's, A E L O V Y, 6 mm tall. Below, the same glyphs 25 mm tall on 2 rows. Every letter sews as rows of a fill, edge to edge. Below them, the pangram in capitals 6 mm tall, with only the letters the font has, and at the bottom its 3 kerning pairs LY, AV and VA 25 mm tall. Loose jump threads run between the glyphs and from some rows to the next.](../../images/generated/font-sample.png)
<!-- /shot -->

A glyph that can't be sewn alone at a height is left out of the sheet at that height, so that the others
sew, and `SC-W1130` names it. So is a glyph, word or pair wider than the hoop.

## The report

`--report` writes a JSON file with every glyph of the font at each height, whichever the sheets sew, and
lists those on the sheets in `on_sheets`. It lists the stitch types the glyph sews
as and counts its stitches, its jumps inside the glyph and more. It says whether the glyph was refused,
and what StitchCraft said of it. Its
totals count, for each height, the glyphs refused, the glyphs that mix stitch types and the jumps inside
glyphs. Read them beside the sewn sheet. Look first at the glyphs that mix satin columns with runs,
and at those that jump inside themselves.
