# Judge a machine file

`stitch inspect` tells how well a PES, PEC or DST file sews, from its stitches alone. It reads a file from
another program as it reads StitchCraft's own, so 2 files of one design can be compared fact by fact. The
example is the patch of StitchCraft's conformance suite, `conformance/golden/plans/patch.pes`.

```console
{{#include ../reference/generated/inspect-patch.txt}}
```

Below the counts and threads that [Check a machine file](check-a-file.md) explains, the section judges
the stitches:

- **lengths** counts the stitches that lay thread, from the shortest to the longest. The median is the
  middle one, and 95 % of the stitches are as long as the next figure or shorter. A file with many
  stitches shorter than 1 mm hammers the fabric in a few holes. With `--profile`, the next line counts the
  stitches outside the machine's limits.
- **travel** counts the moves the frame makes without sewing, each run of jumps as one move. A short move
  is one StitchCraft sews straight on, without a jump, when it is no longer than the collapse length,
  `collapse_len_mm`. Each long one leaves a thread to cut by hand on a machine that doesn't trim.
- **thickness** is where thread lies on thread. The thickest spot is given in fills, where 1 is one layer
  of an ordinary fill. The next lines give the area at the limit that planning warns at,
  `auto_thick_warn_fills`, and the share of the design at the level planning aims for,
  `auto_thick_cap_fills`, or above.
- **hoops** names the built-in machine profiles whose hoop holds the design.

Each line says which profile or setting it is judged by.

## See where it is thick

`stitch preview --style thickness` draws the same measure as a heat map. Grey is under 2 fills and yellow
2 or more. From the warning's limit up it is orange, and red from the failing limit.

<!-- shot: inspect-patch -->
| the stitches as read | how thick they sew |
|:-:|:-:|
| ![The patch of the conformance suite, read back from its PES file. As read, it sews a red rectangle, a blue band, a green wave line and 2 gold squares joined by a jump thread. As a heat map, most of it is grey, under 2 fills of thread. A yellow diagonal, 2 fills or more, crosses the left gold square, and yellow specks mark the lock stitches. No spot is orange, 4 fills., the stitches as read](../../images/generated/inspect-patch-1.png) | ![The patch of the conformance suite, read back from its PES file. As read, it sews a red rectangle, a blue band, a green wave line and 2 gold squares joined by a jump thread. As a heat map, most of it is grey, under 2 fills of thread. A yellow diagonal, 2 fills or more, crosses the left gold square, and yellow specks mark the lock stitches. No spot is orange, 4 fills., how thick they sew](../../images/generated/inspect-patch-2.png) |
<!-- /shot -->

## Compare with an earlier version

`stitch compare` tells what a change did. Give it the earlier design and the changed one, or their machine files. Here is an
emblem sewn as it is drawn, against the same one digitized with `--auto`:

```console
{{#include ../reference/generated/compare-emblem.txt}}
```

Each measure is `better`, `worse` or `same`. The number of stitches and the size are only `different`, for
more of them is neither. For 2 designs it also lists the warnings that are new or gone. The verdict is `mixed`
when some of it is better and some worse.

No measure tells whether the design looks as it should. Look at the picture `-o` draws, with the earlier one on the left.

## Compare 2 files by their numbers

`--report OUT.json` writes the same facts as JSON, for a script or a test. The counts, `size_mm`, `threads`
and `file` have the names `stitch plan --report` gives them, so a design's plan report and the report of
a file from another program line up. Each judged value comes with the setting it is judged by, as
`{ "param": "auto_thick_warn_fills", "fills": 4.0 }`.

The thickness measure counts thread in cells 0.5 mm across, laid from the file's first needle point. The
same stitches moved by part of a cell read up to about half a fill differently at their thickest spot. So
2 files whose thickest spots differ by less than that sew alike there. The area at the limit and the share
at the cap's level move less, and say more about the whole design.

When a file sews no stitch, [`SC-I0608`](../reference/diagnostics.md) says there is nothing to judge.
