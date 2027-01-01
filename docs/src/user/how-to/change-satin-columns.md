# Cut, make and thin satin columns

<!-- implements: crates/stitchcraft-engine/src/satin_tools.rs, apps/stitchcraft-vc-plugin/src/satin_tools.rs -->

StitchCraft Satin Tools is a filter in VectorCraft that changes how satin columns are drawn. One of its tools cuts a column in pieces. The
others turn a filled shape into columns and a column into a line.

Install `stitchcraft-satin-tools.wasm` with **Object › Plug-ins › Install Plug-in…** and allow it ([install](../install.md#allow-the-5-filters)).
StitchCraft Satin must be installed too. Each tool's change is one step, which **Edit › Undo** takes back.

## Cutting a column

Cut a column to sew a part of it in another colour, or to turn the stitches of one half another way.

<!-- shot: satin-tools-before-cut -->
![A curved satin column in VectorCraft, drawn as 2 blue rails with short rungs between them. 2 straight lines stand across it.](../../images/generated/satin-tools-before-cut.png)
<!-- /shot -->

*A column drawn with rails and rungs, and 2 lines across it.*

<!-- shot: satin-tools-cut -->
![The curve as 3 satin columns, cut where the lines stood. The middle one is red and the outer ones are blue.](../../images/generated/satin-tools-cut.png)
<!-- /shot -->

*Cut there, and the middle piece painted.*

1. Put a line across the column with the Pen, from side to side. Leave it without a fill.
2. Select the line and the column. Several lines and several columns work too.
3. Choose **Object › Plug-ins › StitchCraft Satin Tools** and then **Cut columns where a line crosses**.

Each piece has the column's settings and sews the stitches that the column sewed there. The lines that cut are gone, and one that crosses no column
stays.

## Make columns of a filled shape

A stem, a frame or a letter that somebody drew as a filled shape can sew as satin.

<!-- shot: satin-tools-filled -->
![A green L in VectorCraft, a plain filled shape.](../../images/generated/satin-tools-filled.png)
<!-- /shot -->

*A filled L.*

<!-- shot: satin-tools-columns -->
![The same L as 2 satin columns: green zigzag stitches across the upright and across the foot.](../../images/generated/satin-tools-columns.png)
<!-- /shot -->

*Its 2 columns, each with rails that can be moved.*

Select the shape and choose **Filled shapes to columns**. The columns have the colour of the fill. StitchCraft finds them as
[automatic digitizing](../stitches/automatic.md) does. That works where the shape is 1 to 7 mm wide everywhere. One with a wider part stays as it is, and
so do some pointed shapes.

## Make a line of a column

Select a column drawn with rails and choose **Columns to lines**. It becomes the line along its middle, with the stroke's weight as wide as the
column. It still sews as a satin column, and now its weight says how wide. So a column gets thinner or wider in one step. To sew it as
a running stitch, give it the StitchCraft Stroke effect instead.

[Stroke to Satin](vectorcraft-columns-and-presets.md) makes a line into a column with rails again.

## With an agent

An agent that works in VectorCraft runs the filter with `plugin.run`, the id `dev.stitchcraft.satin-tools` and the tool's name as the
dialog has it:

```json
{ "id": "dev.stitchcraft.satin-tools", "params": { "tool": "Filled shapes to columns" } }
```
