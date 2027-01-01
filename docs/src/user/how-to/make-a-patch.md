# Make a patch

A patch has a satin border round its design. StitchCraft draws the border for you, from what the design sews.

<!-- shot: patch-shapes -->
| outline | rectangle | circle,width=6,gap=3 |
|:-:|:-:|:-:|
| ![A green bird with a yellow beak and yellow legs, 3 times. The first dark blue border follows the bird's outline and bridges its bays. The second is a rectangle with round corners. The third is a circle with more cloth inside it., outline](../../images/generated/patch-shapes-1.png) | ![A green bird with a yellow beak and yellow legs, 3 times. The first dark blue border follows the bird's outline and bridges its bays. The second is a rectangle with round corners. The third is a circle with more cloth inside it., rectangle](../../images/generated/patch-shapes-2.png) | ![A green bird with a yellow beak and yellow legs, 3 times. The first dark blue border follows the bird's outline and bridges its bays. The second is a rectangle with round corners. The third is a circle with more cloth inside it., circle,width=6,gap=3](../../images/generated/patch-shapes-3.png) |
<!-- /shot -->

## Choose the shape

- `outline` follows the design. Small bays and the gaps between letters are bridged, which leaves an edge that scissors can follow.
- `circle` and `rectangle` go round it.

```sh
stitch plan cat.svg --auto --size 80 --patch circle -o cat.pes
```

`--size 80` makes the whole patch 80 mm across, its border too. The white paper round a picture doesn't count.

Add any of these after the shape, with commas between:

| Word | What it sets | Without it |
|---|---|---|
| `width=5` | how wide the border is, in millimetres | 4 |
| `gap=3` | how much cloth shows between the design and the border | 1.5 |
| `least=90` | how large a circle or a rectangle is at the least, or `least=90x40` across and down | as large as the design needs |
| `thread=Black` | the border's thread, by the machine's name for it or as `#rrggbb` | the darkest thread of the design |
| `fabric` | the machine shows where the patch's fabric goes, and stops for it | the machine sews without those stops |

An example is `--patch "outline,width=5,thread=Prussian Blue"`.

## A design you have, or a picture with a name

`stitch convert` puts the border round a finished file, and `stitch join` round 2 files that it makes one of:

```sh
stitch join cat.pes biscuit.pes --patch outline -o patch.pes
```

<!-- shot: patch-with-a-name -->
![An orange cat's face on a beige disc in a blue ring, with the name Biscuit in blue script letters under it. One blue border goes round both, wide round the disc and narrower round the name.](../../images/generated/patch-with-a-name.png)
<!-- /shot -->

No stitch of the design changes. The border comes on top of the design's size, and the whole has to fit your hoop.

## Sew it and cut it out

1. Hoop the patch's fabric itself, a firm one such as twill or felt, with a cut-away stabilizer under it.
2. Sew the design. The border comes last.
3. Cut the patch out close to the border. Leave its stitches whole.

With `fabric`, hoop a stabilizer alone, and lay the patch's fabric on it. The machine stops for you to lay it and again for you to cut it, as for
[an appliqué](sew-an-applique.md). The border then covers the cut edge.

## In the simple app

Open a picture, a drawing or a design you bought, or write a name, and press **Make it a patch**. Then choose **Around it**, **Circle** or **Square**. **Take the border off** goes back. The size shown is the
patch's, with its border.

**Add a name** works with a patch too, and the border then goes round both. The picture gets smaller to make room for the name.

A design you bought gets at most a tenth smaller to make room for its border. When the hoop is still too small, the app says so and leaves the design as it was. **Around it**
takes the least room.

**Put fabric under it** makes the patch an appliqué. The machine sews a line and stops for you to lay the fabric. It sews the line again and stops for you to cut the
fabric close outside it. The design and the border then sew on the fabric. Once you save, the app lists these steps.

## In VectorCraft

1. Select the shapes that make the patch. Make text into paths first with **Type › Create Outlines**.
2. Choose **Object › Plug-ins › StitchCraft Patch Border**, and then the shape, the width and the gap.

The border is a line above the selection, with the StitchCraft Satin effect on it. Change its colour, its width and its points as you change any other line. Turn
**Sew a fabric on** on for the stops described above.

## With an agent

The tools `plan`, `convert` and `join` of [`stitch mcp`](use-stitch-from-a-program.md) take `patch` as the command line does.
