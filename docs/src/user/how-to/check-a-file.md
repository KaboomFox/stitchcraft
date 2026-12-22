# Check a machine file before sewing

StitchCraft reads PES, PEC and DST files from any software. It can describe a file and draw what the
machine will sew, before you spend thread on it. The examples use test sheet TS-02, written with
`stitch testsheet TS-02 -o TS-02.pes`.

## Describe the file

```console
{{#include ../reference/generated/inspect-ts-02.txt}}
```

- **size** is the width and height of the stitching.
- **stitches** counts the needle points, and the jumps, trims, colour changes and stops between them.
- **extent** gives the lowest and highest x and y of the stitching, from where the machine starts.
- **threads** lists the colour blocks in sewing order. Each colour is stored as a Brother palette colour
  in a PES file, which the line names. After a stop you sew on with the same thread.
- **profile** appears with `--profile`, and names the machine the file is checked against.
- **lengths**, **travel**, **thickness** and **hoops** judge the stitches: [Judge a machine
  file](judge-a-file.md) explains them. A file does not say which stitches lock the thread, and
  StitchCraft's lock stitches are as short as 0.2 mm on purpose, so of the stitches shorter than the
  machine's shortest the line also counts those 0.2 mm or longer, which may be locks.

## Look at it

```console
{{#include ../reference/generated/preview-ts-02.txt}}
```

The simple style draws each stitch as a thin line with a dot at each needle point. A red cross marks a
trim and a blue square a stop. Grey dashes show where the frame travels after a cut, and dashes in the
thread's colour show a jump thread left on the fabric. The PE800 cuts no jump, so this picture has no red cross.

<!-- shot: testsheet-ts-02-simple -->
![TS-02 in the simple style, with a dot at each needle point. Red and blue dashes show the jump threads that the reference machine leaves in place. Grey dashes show the moves after a thread change, where it cuts. A blue square marks the stop in the middle of the green line.](../../images/generated/testsheet-ts-02-simple.png)
<!-- /shot -->

Without `--style simple`, the picture shows the finished embroidery, with loose jump threads where they
will be. The [rendering design](../../design/rendering.md#styles) has the whole legend.

## What to look for

- A design larger than the hoop, or than the machine's comfort zone: see [fit the hoop](fit-the-hoop.md).
- Jump threads where you expected trims. Each one has to be cut by hand after sewing.
- Thread colours. The machine shows each block in its palette colour, and it sews whichever thread you
  load.
