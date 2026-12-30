# Watch a design sew

`stitch preview` plays a machine file stitch by stitch before you spend thread on it. You see the order, and each jump the thread makes.

<!-- shot: watch-it-sew -->
| after 4,428 stitches | after 6,200 | after 9,000 |
|:-:|:-:|:-:|
| ![A design half sewn, 3 times. First only a beige disc, with a cat's head left bare in it but for lines of underlay. Then the head is orange down to the muzzle, with the rest of its outline sewn. Last the head is whole with blue eyes, a blue satin ring lies round the disc, and the first 3 letters of a name are sewn under it., after 4,428 stitches](../../images/generated/watch-it-sew-1.png) | ![A design half sewn, 3 times. First only a beige disc, with a cat's head left bare in it but for lines of underlay. Then the head is orange down to the muzzle, with the rest of its outline sewn. Last the head is whole with blue eyes, a blue satin ring lies round the disc, and the first 3 letters of a name are sewn under it., after 6,200](../../images/generated/watch-it-sew-2.png) | ![A design half sewn, 3 times. First only a beige disc, with a cat's head left bare in it but for lines of underlay. Then the head is orange down to the muzzle, with the rest of its outline sewn. Last the head is whole with blue eyes, a blue satin ring lies round the disc, and the first 3 letters of a name are sewn under it., after 9,000](../../images/generated/watch-it-sew-3.png) |
<!-- /shot -->

*One file at 3 moments of its playback.*

Give the output a name that ends in `.html`:

```sh
stitch preview cat.pes -o cat.html
```

Open `cat.html` in any browser, on a computer or a phone. It works without a network, and the design stays in the file.

- **Play** starts it, and **Speed** says how fast it goes. The space bar plays and pauses too.
- The slider goes to any stitch. **One stitch back** and **One stitch on** are for a close look.
- The list has the threads in the order they sew. Choose one to go to its first stitch.
- The ring is the needle.

## What to look for

- A border that sews before the fill it goes round. The fill can push it out of place.
- A loose thread across a part that is finished. It has to be cut by hand on a machine without a trimmer.
- A thread that goes on the machine twice.

It plays the design as your machine sews it when you name the machine with [`--profile`](fit-the-hoop.md), since some cut the thread at a jump
and others don't.

## Print it at its real size

Press **Print at real size** on the page, or print the page from the browser's menu. The print shows where the design goes before the cloth is in the hoop.

1. Print at 100 %. Turn off "fit to page". The line of 5 cm on the print has to measure 5 cm.
2. Lay the print on the cloth where you want the design.
3. The 2 dashed lines cross at the middle of the hoop. Mark the middle and the ends of the lines on the cloth.
4. Put the cloth in the hoop with your mark in its middle.

The print also has the size, the threads in order, and about how long the design sews. The time is an estimate at 600 stitches a minute, without the time to
change threads. A design larger than a sheet comes on several, with lines to cut and join them at. A4 and US letter paper both work.

`--title "For the quilt"` puts a name on the page.

## A picture of one moment

`--until` draws only the first stitches, as many as you say:

```sh
stitch preview cat.pes --until 6200 -o half.png
```

## In the simple app, in VectorCraft and with an agent

In the simple app, press **Watch it sew** under the design. **Pause** stops it, and the slider goes to any stitch.
**Print it at this size** opens the page in your browser, where you print it.

In VectorCraft, choose **File › Export › Export As** and **Playback and page to print (StitchCraft)**. It writes the same page of the
[document](embroider-a-vectorcraft-design.md), with the options a machine file has.

An agent has the command as the tool `preview` of [`stitch mcp`](use-stitch-from-a-program.md). Ask it to show you how the design sews.
