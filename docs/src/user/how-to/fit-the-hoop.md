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

## Larger than the comfort zone

A profile may also have a comfort zone: the part of the hoop where the fabric is taut enough for the
stitches to land where they should. A design larger than it is still written, with a warning.
`stitch explain` says more about any code:

```console
{{#include ../reference/generated/explain-sc-w0702.txt}}
```

The built-in profiles have no comfort zone yet. A sew-out that shows a hoop's edges sewing badly would
give its profile one.
