# Leave the fabric's colour unsewn

<!-- implements: crates/stitchcraft-engine/src/auto/neighbours/fabric.rs, apps/stitchcraft-cli/tests/suite/fabric.rs -->

A logo with black letters goes on a black cap. The cap is black already. Say what colour the fabric has, and it
shows wherever the picture has that colour. The design sews faster and is softer to wear.

<!-- shot: pine-badge -->
![A round badge. A black satin ring goes round a gold disc with a black pine tree and a red sun, all sewn, on beige fabric.](../../images/generated/pine-badge.png)
<!-- /shot -->

*The badge as it is drawn, all of it sewn.*

<!-- shot: pine-badge-on-black -->
![The badge on black fabric. Only the gold disc and the red sun are sewn. The pine tree and the round edge are the bare black fabric.](../../images/generated/pine-badge-on-black.png)
<!-- /shot -->

*The same badge for black fabric. The tree and the ring are the fabric.*

## Name the colour

- **In the simple app** press the colour in the list of threads and then **My cloth is this color, so don't sew it**. **Sew it too** puts it back.
- **In VectorCraft** choose Object › Plug-ins › StitchCraft Design Settings and type the colour in **Fabric color**. It is
  [kept with the document](embroider-a-vectorcraft-design.md#keep-the-designs-settings-and-machine-with-it), and every export goes by it.
- **On the command line** add `--fabric`:

  ```sh
  stitch plan badge.png --fabric black -o badge.pes --preview badge-sewn.png
  ```

- **An agent** has it as `fabric` of the tool `plan`. Tell it what you sew on.

The colour is a thread's name, such as `black`, `white` or `red`, or the colour itself as `#rrggbb`. The preview is drawn on fabric of that
colour.

## What stays bare

- **All of that colour,** in letters, outlines and eyes as well as behind the picture. A shade off counts too, since black in a picture is seldom
  quite black.
- **What lies under it too.** Colours that a picture draws whole under the letters are cut out there.
- **A shape with settings of its own sews,** whatever its colour. In VectorCraft that is one with a StitchCraft effect.

`stitch lettering`, `convert`, `join` and `names` take `--fabric` too. They sew all of the design, and draw the preview on fabric of that colour.

`SC-I0938` says how many shapes were left out, or that the picture has nothing in that colour.

## Look at before you sew

- **The size.** `--size` counts what sews. A black ring round the badge isn't there on black fabric, so the rest is made larger to be as large as
  you asked.
- **Loose threads.** A thread that went under the black letters may now cross one. The preview shows it. Cut it when the design is done.
- **Only the colour behind the picture?** Leave out [the ground alone](../../design/image-to-embroidery.md#a-coloured-ground) with
  `--set auto_paper=any`.
