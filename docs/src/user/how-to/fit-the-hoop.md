# Fit a design to the hoop

Each [machine profile](../reference/profiles.md) is a machine with one of its hoops, and its hoop size is
the largest area the machine sews in that hoop. There are profiles for 41 machines of Baby Lock, BERNINA, Brother, Husqvarna Viking, Janome and PFAFF. The
reference Brother PE800 has one for each of its 3 hoops, and it is the only machine that has sewn StitchCraft's files so far. The 5 × 7 in hoop sews 130 × 180 mm, the 4 × 4 in hoop 100 × 100 mm and the small hoop
20 × 60 mm. Commands plan for the 5 × 7 in hoop unless `--profile` names another.

## Larger than the hoop

Here a border is 210 mm long, and `stitch plan` ends with an error instead of writing the file:

```console
{{#include ../reference/generated/plan-too-wide.txt}}
```

The exit status is 1. Make the design smaller, as below, or split it into parts that are sewn in separate
hoopings. When turning the design by 90° makes it fit, the error offers that instead.

## Another size

`--size` draws the design larger or smaller before its stitches are planned, so they stay as long and as close as they should be:

```sh
stitch plan border.svg --size hoop -o border.pes    # as large as the hoop holds
stitch plan border.svg --size 90 -o border.pes      # 90 mm on its longer side
```

The size is that of everything drawn, a white page behind the design included, though it isn't sewn. The report of `--report`
gives it as `drawn_mm`, beside `size_mm`, which is what sews. Columns get wider and narrower with the drawing. Look at
the preview after a large change.

## Several sizes at once

A logo may go on a cap, a shirt and a bag. `--sizes` makes a file for each:

```sh
stitch plan cat.svg --auto --sizes 40,60,80 -o cat.pes --preview sizes.png
```

<!-- shot: cat-in-sizes -->
![The same orange cat's face on a beige disc in a blue ring, in 3 sizes. The smallest and the middle one are side by side, and the largest is below them.](../../images/generated/cat-in-sizes.png)
<!-- /shot -->

*`cat 40 mm.pes`, `cat 60 mm.pes` and `cat 80 mm.pes`.*

Each is planned with the stitches that its size needs. When the hoop is too small for one of them, `stitch` says which and doesn't write a file.
In the simple app press **Several sizes** beside a picture or a drawing. An agent gives `sizes` to the tool `plan`.

## Another way round

`--turn 90` turns the design to the right, `--turn -90` to the left and `--turn 180` upside down. Some machines, such as the PE800,
don't turn a design themselves. With `--size hoop` a long design then fills the hoop's longer side:

```sh
stitch plan border.svg --turn 90 --size hoop -o border.pes
```

## A smaller hoop

Name the hoop's profile, and StitchCraft checks the design against that hoop. Test sheet TS-10B fills the
5 × 7 in hoop, so the 4 × 4 in hoop is too small for it:

```console
{{#include ../reference/generated/testsheet-ts-10b-4x4.txt}}
```

<!-- shot: testsheet-ts-10b -->
![TS-10B as it will sew. The blue frame is 130 mm wide and 180 mm high, as large as the 5 × 7 in hoop's field. It has an F at the top left and a small cross in the centre.](../../images/generated/testsheet-ts-10b.png)
<!-- /shot -->

*TS-10B is as large as the 5 × 7 in hoop's field.*

`stitch profiles` lists every profile with its hoop.

## A hoop that isn't listed

Many hoops are sold that no list has, such as magnetic ones. Write @ after the id of your machine's profile, and then the width and
the height that the machine can sew in the hoop, in millimetres:

```sh
stitch plan border.svg --profile brother-pe800-5x7@120x200 --size hoop -o border.pes
```

Take the size from the machine's screen or from the paper that came with the hoop, since the frame measures more than the machine sews in it.
Each side can be 10 to 1000 mm. All other facts are the machine's own. StitchCraft doesn't know which hoops fit on a
machine, so a size larger than yours takes would let the needle hit the frame.

- In the simple app press **Change** beside the machine's name, and then **My hoop isn't here**.
- In VectorCraft choose `my own size` as the hoop in [StitchCraft Design Settings](embroider-a-vectorcraft-design.md#keep-the-designs-settings-and-machine-with-it),
  which then asks for the width and the height. Each export takes them from the document.
- An agent gives the same id as `profile`.

## Larger than the comfort zone

A profile may also have a comfort zone: the part of the hoop where the fabric is taut enough for the
stitches to land where they should. A design larger than it is still written, with a warning.
`stitch explain` says more about any code:

```console
{{#include ../reference/generated/explain-sc-w0702.txt}}
```

The built-in profiles have no comfort zone yet. A sew-out that shows a hoop's edges sewing badly would
give its profile one.
