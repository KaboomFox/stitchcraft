# Hold the cloth with a basting line

A towel, a cap or a thick jacket often doesn't go in the hoop. You hoop the stabilizer and lay the cloth on it, and the first stitches then push
it about. A basting line is a loose line of long stitches round the design. It sews first and holds the cloth down.

<!-- shot: basting-line -->
![A green bird with a yellow beak and yellow legs. A thin line of long stitches goes round it in a rectangle, a little way outside.](../../images/generated/basting-line.png)
<!-- /shot -->

*The line lies 5 mm outside the design.*

1. Turn it on, as below.
2. Lay the cloth on the hooped stabilizer and press start. The machine sews the line.
3. The machine cuts the thread, or stops for you to cut it. Press start again, and the design sews.
4. Take the cloth out of the hoop and pull the line out. It has no knots.

It sews in the first thread of the design, so there is no other thread to put on.

## Turn it on

- **In the simple app** press **Hold the cloth first**.
- **In VectorCraft** choose Object › Plug-ins › StitchCraft Design Settings and tick **Basting line**. It is
  [kept with the document](embroider-a-vectorcraft-design.md#keep-the-designs-settings-and-machine-with-it), and every export has it.
- **On the command line** add `--baste`:

  ```sh
  stitch plan bird.svg --auto --baste -o bird.pes
  ```

  `stitch lettering`, `convert`, `join` and `names` take it too. With `stitch convert` a design you bought gets one.
- **An agent** gives `baste` to the same tools.

## When there is no room

In a hoop with less room the line lies nearer the design, down to 1.5 mm. With less than that `SC-W0704` says so, and the design sews without it.
Make the design a little smaller, or choose a larger hoop.
