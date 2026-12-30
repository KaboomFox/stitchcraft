# Sew an appliqué

An appliqué is a piece of fabric sewn on another, with stitches over its edge. It covers a large area with few stitches. The machine shows you where the
fabric goes, and stops for you to lay it.

<!-- shot: applique -->
| the line that places the fabric | the line that holds it | the star on the fabric | the border |
|:-:|:-:|:-:|:-:|
| ![A heart of fabric as it is sewn on, 4 times. First a red line round the heart. The second time it is the same line, sewn twice. Then a gold star is sewn in the middle. Last a red satin border, 4 mm wide, covers the line., the line that places the fabric](../../images/generated/applique-1.png) | ![A heart of fabric as it is sewn on, 4 times. First a red line round the heart. The second time it is the same line, sewn twice. Then a gold star is sewn in the middle. Last a red satin border, 4 mm wide, covers the line., the line that holds it](../../images/generated/applique-2.png) | ![A heart of fabric as it is sewn on, 4 times. First a red line round the heart. The second time it is the same line, sewn twice. Then a gold star is sewn in the middle. Last a red satin border, 4 mm wide, covers the line., the star on the fabric](../../images/generated/applique-3.png) | ![A heart of fabric as it is sewn on, 4 times. First a red line round the heart. The second time it is the same line, sewn twice. Then a gold star is sewn in the middle. Last a red satin border, 4 mm wide, covers the line., the border](../../images/generated/applique-4.png) |
<!-- /shot -->

## At the machine

1. The machine sews a line round the shape and stops. Lay the fabric over the line, larger than the shape on every side.
2. Start it again. It sews the line a second time, through the fabric, and stops.
3. Take the hoop off the machine, and leave the cloth in it. Cut the fabric close outside the line. Put the hoop back.
4. Start it again. The border covers the line and the cut edge.

A Brother machine shows each stop as a change to the same thread. Keep the thread that is on it.

Iron a fusible web on the back of the fabric before you lay it. The fabric then lies flat, and its cut edge frays less.

## In VectorCraft

1. Draw the edge of the fabric as one closed line. Give it a stroke as wide as the border: 3 to 5 mm.
2. Choose **Effect › StitchCraft › StitchCraft Satin**.
3. Turn on **Appliqué**.
4. Export the document ([how to](embroider-a-vectorcraft-design.md)).

The 2 lines sew inside the middle of the border, by a quarter of its width. **Lines inside by** gives another distance.

For an edge of single stitches in place of a full border, choose **E-stitch** as the method. It suits soft clothes.

## In the simple app

Press **Make it a patch** and then **Put fabric under it**. Your whole design then lies on one piece of fabric, inside a border ([how to](make-a-patch.md)).

## With a file or an agent

In an SVG file, the closed line has 2 attributes more than a stroke has: `inkstitch:satin_column="true"` and `inkstitch:applique="true"`. The picture
above is [this file](https://github.com/KaboomFox/stitchcraft/blob/main/docs/fixtures/applique-heart.svg):

```sh
stitch plan docs/fixtures/applique-heart.svg -o heart.pes
```

An agent sets `applique` as it sets any other setting, with the tool `set_open_stitches` of [`stitch mcp`](use-stitch-from-a-program.md). It is told what
you do at each stop, and can pass it on.

## Details on the fabric

Draw them where you like, over the border or under it. A shape that lies wholly within the border sews after the fabric is laid. The star above lies under the border in the drawing. A shape with a part outside the border is the ground the fabric lies on, and sews before it.

## When it sews only the border

`SC-W0220` says that the column isn't one closed line, or that no line fits inside it. Close the line, or draw it as a line with a stroke if it is 2
rails.
