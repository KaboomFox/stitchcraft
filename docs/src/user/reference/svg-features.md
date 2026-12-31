# SVG features

What `stitch plan drawing.svg --auto` sews of an SVG file, feature by feature, as a browser shows the
drawing. A drawing in 6 parts shows most of them:

<!-- shot: svg-features -->
![A drawing in 6 parts, sewn. At the top left, 3 blue dashes, 5 blue dots in a row and a thin blue ring in dashes. Beside them, an orange disc on a yellow square, half see-through in the drawing. Next, a light green rectangle, a fade from white to green in the drawing. At the bottom left, a dark arrow with its head. Beside it, a purple disc cut off flat at its foot. Last, an orange square that stands on a corner.](../../images/generated/svg-features.png)
<!-- /shot -->

The table's last column is for the shapes that automatic digitizing doesn't change: those with
Ink/Stitch's settings, and every shape of a file read without `--auto`. They sew as Ink/Stitch sews them.
Where that isn't what the drawing shows, a [message](diagnostics.md#sc-w0802) says so.

| Feature | What sews with `--auto` | A shape with settings, or without `--auto` |
|---|---|---|
| Paths, rectangles, circles, ellipses, lines, polygons | The shape as it is drawn | The same |
| Groups, clones (`<use>`), symbols, links | What they show, where they show it | The same |
| A nested `<svg>` | What it holds, in its place and size, cut to it | The same |
| `transform`, as an attribute or in a style, `transform-origin` | The shape where the drawing shows it | The same |
| Clip paths | The part inside | The same |
| `<switch>`, `systemLanguage` | What a browser set to English shows | The same |
| Style sheets with element, class and id selectors, and `*` | The styles they give | The same |
| Dashes (`stroke-dasharray`) | Each dash, with the line's caps. Gaps of 0.4 mm or less close | The line without gaps |
| Arrowheads and other markers | The markers, after their line | Nothing of them |
| `opacity`, `fill-opacity`, `stroke-opacity`, a colour's alpha | The colour that shows over most of the shape, on white where nothing is beneath it. A faint gloss or shade over shapes of several colours is left out | The shape's full colour |
| Linear and radial gradients | The colour the gradient shows on average | The first colour, or the whole gradient in a [linear gradient fill](../stitches/linear-gradient-fill.md) |
| A stroke of width 0 | Nothing | A line |
| Text | Lettering in an [embroidery font](../how-to/set-text-in-a-font.md) | Nothing. Convert it to paths |
| Patterns | The colour written after the pattern, or nothing | The same |
| Masks of white and black shapes | The part the mask shows | The whole shape, as if it had no mask |
| Masks that fade or are see-through | The whole shape | The same |
| Filters, such as blurs and shadows | The shape without them | The same |
| Blend modes (`mix-blend-mode`) | The shape as if it weren't blended | The same |
| Raster images | Nothing. `stitch plan picture.png` sews a picture | The same |
| Style sheets with other selectors, such as `g > rect` or `:hover`, and `@media` | None of what they set | The same |

A shape sews in one thread. So a shape that lies half on blue and half on white sews in the colour it has
over the larger part, and a fade from white to green sews in a light green. A bright middle that a gradient
fades out of, such as a sun in its glow, is lost to the average: draw it as a shape of its own. To sew each part in its own
colour, cut the shape where the colour under it changes, or give a fade a linear gradient fill.

A colour found this way that is nearly another shape's thread takes that thread, so that shapes shaded alike
don't each need a thread change. 2 shapes that touch sew in 2 threads.

A dash too small to sew is left out, as any speck is, and [`SC-I0905`](diagnostics.md#sc-i0905) says so.
The dashes of a line are joined by jump threads. A machine that doesn't cut its jumps leaves them on the
fabric, to cut by hand.
