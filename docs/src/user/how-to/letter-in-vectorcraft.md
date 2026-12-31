# Letter in VectorCraft

A text object of a VectorCraft document sews in an embroidery font: a font whose letters were digitized
one by one for the needle. You type the text in VectorCraft, give it StitchCraft's Lettering effect, and
export. To see the letters as they sew while you type, use [StitchCraft Letters](draw-a-name-in-vectorcraft.md) instead. [Set text in an embroidery font](set-text-in-a-font.md) describes the fonts and lettering's
settings, which the command line shares.

## Letter a text

1. With the Type tool, click on the canvas and type the text. A click makes point type, which is the kind
   that sews. Press Enter for a new line.
2. With the text selected, choose **Effect › Plug-ins › StitchCraft Lettering**.
3. Choose a **Font** from the list, and set **Size**. Choose OK.
4. Choose **File › Export › Export As**, and the PES or DST format of StitchCraft.

<!-- shot: vectorcraft-lettering-dialog -->
![The StitchCraft Lettering dialog in VectorCraft. Font is a drop-down at Ink/Stitch Small Font. Under it are Size at 100 percent, Align, Letter spacing, Word spacing and Line spacing at 0 mm, a checked box Sew lines back and forth, Sort colours, Trim and Widen columns, and last an empty field Another font. At the right are the OK and Cancel buttons and VectorCraft's own Preview checkbox, checked.](../../images/generated/vectorcraft-lettering-dialog.png)
<!-- /shot -->

The text can still be retyped, and the effect's dialog opens again from the Appearance panel.

<!-- shot: vectorcraft-plugins-menu -->
![VectorCraft's Effect menu, open at Plug-ins, which lists the 5 StitchCraft effects, Auto, Fill, Lettering, Satin and Stroke.](../../images/generated/vectorcraft-plugins-menu.png)
<!-- /shot -->

## What you see before the export

On the canvas the text keeps the look VectorCraft gives it, in its own font, and the embroidery font
isn't shown. VectorCraft gives an effect a text's outlines without its characters, and the effect can't
draw the letters that sew. The sewn text will differ from the text on the canvas in 3 ways:

- **Its letters** are the embroidery font's, whatever font the text has in VectorCraft.
- **Its size** is the effect's **Size**, in percent of the embroidery font's own height. The font size of
  the text in VectorCraft, and a text stretched by its handles, change nothing that sews.
- **Its width** is what the embroidery font's letters take. A line ends elsewhere than on the canvas.

The text sews from where its first line starts on the canvas, on its baseline, and turned as the text is
turned. To see what will sew, export and open the file's picture: `stitch preview text.pes -o text.png`
draws any machine file.

## Choose the size

Ink/Stitch Small Font is 5.08 mm tall at 100 percent, and sews from 70 to 300 percent:

| Size | Height |
|---|---|
| 70 % | 3.6 mm |
| 100 % | 5.1 mm |
| 150 % | 7.6 mm |
| 200 % | 10.2 mm |
| 300 % | 15.2 mm |

A size outside a font's range is set at the nearest size the font sews at, and the export says so
(`SC-W1106`).

## The other settings

Each is lettering's own, with the same meaning as on the command line:

- **Align** places each line from the left, centred or to the right of the point the text starts at.
- **Letter spacing**, **Word spacing** and **Line spacing** add millimetres, at a size of 100 percent.
- **Sew lines back and forth** sews every other line from its end, so that the thread between 2 lines is
  short. Small Font is drawn for both directions.
- **Sort colours** is for a font of several colours.
- **Trim** adds a trim after each line, word or letter. Leave it off for a machine that cuts no thread,
  such as the Brother PE800: there a trim only adds a jump to cut by hand.

A font that sews in one thread sews in the colour the text is filled with.

## Which fonts there are

An exporter has the fonts it was built with. Those that
[`cargo xtask download`](../install.md#the-vectorcraft-plug-ins) builds have 12, and so do the browser demo's.

<!-- shot: built-in-fonts -->
![12 embroidery fonts sewn in dark blue on cream, a page 126 mm wide. Small Font is in thin plain letters. Glacial Tiny beside it is bold and less than half as tall. Barstitch is in heavy block letters, and Regular beside it in lighter ones. Pacificlo is in a round joined script, with Pacificlo tiny half as tall beside it. Allegria is in a slanted script with a long swash on its A, and Auberge in an upright script. Excalibur is in heavy letters with curved feet, and Venezia in letters with square serifs. Roaring 20s is in letters half solid and half thin outline. A large B with a curl at its foot stands on the right. Thin jump threads lead from line to line.](../../images/generated/built-in-fonts.png)
<!-- /shot -->

*Each font writes its name, but for the B in Initials Medium. The thin lines are jump threads.*

Choose one in **Font**. The size is a percentage of the font's own, and each font sews well only
between 2 sizes:

| Font | Size | Capital letters |
|---|---|---|
| Ink/Stitch Small Font, for small letters | 70 to 300 % | 3.6 to 15 mm |
| Barstitch Bold | 50 to 130 % | 12 to 31 mm |
| Glacial Tiny 60 AGS, for the smallest letters | 50 to 150 % | 2.8 to 8.4 mm |
| Barstitch Regular | 50 to 150 % | 12 to 35 mm |
| Pacificlo, a round script | 80 to 140 % | 14 to 25 mm |
| Pacificlo Tiny, the same script for small names | 25 to 55 % | 4.4 to 9.7 mm |
| Allegria 55, a script with swashes | 40 to 140 % | 22 to 78 mm |
| Auberge Small, an upright script | 20 to 55 % | 7 to 19 mm |
| Excalibur KOR | 50 to 140 % | 8.6 to 24 mm |
| Roaring Twenties KOR | 70 to 150 % | 10 to 22 mm |
| Venezia, with serifs | 70 to 180 % | 12 to 30 mm |
| Initials Medium, for one letter | 70 to 200 % | 53 to 151 mm |

Glacial Tiny was drawn for [thin thread and a thin needle](letter-a-picture.md#which-font-the-text-is-set-in).

At 100 percent, Pacificlo Tiny and Auberge Small are set at their greatest size, and the export says so.

The font is Small Font until you choose another. A text object's font isn't chosen for you, as a
[marked picture's](letter-a-picture.md#which-font-the-text-is-set-in) is. Each font's licence is in the
`licences` folder of a build, and on the demo's site beside the page, such as `fonts/small_font/LICENSE`. Exporters built with `cargo build` have the fonts of the folder that `STITCHCRAFT_FONTS_DIR`
names, and none without it.

**Another font** takes one that isn't in the list, and wins over the list. A font goes by its folder's name, `small_font`, or by its
own, `Ink/Stitch Small Font`. When the export
doesn't find the font you named, it leaves the text out and says `SC-W1111`, with the fonts it has.

## What doesn't sew

- **Area type and type on a path.** Their lines break and bend by the widths of the letters on the canvas,
  which the embroidery font doesn't share. Write point type instead. `stitch lettering --path` sets a
  text along a path from the command line.
- **Vertical type.**
- **A text without the effect,** unless it is under the Auto effect. It is left out, and the export
  says so. Type › Create Outlines makes shapes of its letters instead, which sew as any shapes do.

## Text under the Auto effect

A text under StitchCraft's Auto effect sews without the Lettering effect. It sews in Small Font where it
stands, about as tall as it is typed ([automatic digitizing](../stitches/automatic.md#text)). Put the
Auto effect on the text, or on the group or the layer it is in. The export says which font stood in
(`SC-I1116`). The canvas shows the Auto effect's stitches on the outlines of the typed letters, which is
not what the export sews. Give the text the Lettering effect to choose the font and the size yourself:
its settings then count, and the Auto effect leaves the text to it.

## In the browser demo

The [browser demo](../../browser-demo.md) installs StitchCraft Lettering with the other plug-ins. Type a
text, apply the effect from **Effect › Plug-ins**, and export to PES: the file downloads.

## From the command line

`stitch export` and `stitch plan` sew a document's lettered texts too. They look for the font in the
folder that `STITCHCRAFT_FONTS` names, where each font is a folder of its own:

```sh
STITCHCRAFT_FONTS=fonts stitch export name.vectorcraft -o name.pes
```
