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

The print also has the size, the threads in order, and [how long the design sews](#how-long-it-sews-and-how-much-thread-it-takes). A design larger than a sheet comes on several, with lines to cut and join them at. A4 and US letter paper both work.

`--title "For the quilt"` puts a name on the page.

## How long it sews, and how much thread it takes

Each command that makes or reads a machine file says both, and so do the page and its print:

```text
time      about 4 minutes of sewing at 650 stitches a minute
threads   1. Red (#ed171f), shown as Brother PEC 5 "Red", about 8.0 m
          2. Prussian Blue (#0e1f7c), shown as Brother PEC 1 "Prussian Blue", about 1.5 m
```

- The time goes by the machine you name with [`--profile`](fit-the-hoop.md), or choose in the simple app. It is taken to sew as fast as its maker says it embroiders. One set slower takes longer, and so do long stitches.
- `stitch profiles` lists each machine's speed. Some makers don't say it. For those, 600 stitches a minute are assumed.
- The time to change threads isn't in it.
- The length is the thread from the spool, with the cloth it goes through and the ends that are cut off. The thread on the bobbin isn't in it.
- A thread that goes on twice has a line for each time. Add them up to see whether a spool is enough.

## A picture of one moment

`--until` draws only the first stitches, as many as you say:

```sh
stitch preview cat.pes --until 6200 -o half.png
```

## In the simple app, in VectorCraft and with an agent

The simple app shows the time under the design's size, and beside each thread how many yards it takes. Press **Watch it sew** under the design. **Pause** stops it, and the slider goes to any stitch.
**Print it at this size** opens the page in your browser, where you print it.

In VectorCraft, choose **File › Export › Export As** and **Playback and page to print (StitchCraft)**. It writes the same page of the
[document](embroider-a-vectorcraft-design.md), with the options a machine file has. The time and each thread's length are on it.

An agent has the command as the tool `preview` of [`stitch mcp`](use-stitch-from-a-program.md). Ask it to show you how the design sews, or how long it takes. The report
of each tool that makes a file has `minutes`, and `metres` for each thread.
