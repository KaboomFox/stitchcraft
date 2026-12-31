# Report a bug

When StitchCraft gets a design wrong, a maintainer needs one file to see what you saw: a **bug-report
bundle**. Write one when:

- the stitches differ from the design
- a message is unclear
- StitchCraft crashes

## Write the bundle

Run `stitch bug-report` with the design, an SVG file or a VectorCraft document, and the profile and
format you sew with, and `--auto` or `--no-auto` if you planned it with that switch:

```sh
stitch bug-report design.svg --profile brother-pe800-4x4 --says "the zigzag's corners are rounded"
```

It plans the design exactly as `stitch plan` does and writes `design.bug-report.json` next to it (`-o`
names another file). The bundle holds:

- your design file, whole, or a VectorCraft document's JSON without the pictures after it, and the
  design name the machine file's label holds;
- the profile, the format (`--format pes|dst|jef|exp|vp3`, the profile's own by default) and the version of
  StitchCraft, and whether the shapes without settings were digitized automatically, as a VectorCraft
  document is unless `--no-auto` is given;
- a digest of the plan's stitches, and the machine file's size and digest;
- the messages, or the crash's message;
- what you wrote with `--says`.

**It holds your design.** Share it only where you are happy for the design to be seen.

## Report it

Open an issue at <https://github.com/KaboomFox/stitchcraft/issues>. Say what you expected and what you
got, and attach the bundle. GitHub takes `.json` files up to 25 MB. Zip a larger one first.

<!-- shot: badge-simple -->
![The badge in the simple style: the needle points of the star and the ring, and grey dashes where the frame moves from the star to the ring after the colour change](../../images/generated/badge-simple.png)
<!-- /shot -->

A picture helps too. `stitch preview FILE.pes -o picture.png --style simple` draws every stitch, as here.

## When StitchCraft finds the bug itself

StitchCraft checks each plan before writing a machine file. If a check fails (`SC-E0009`) or StitchCraft
crashes, `stitch plan` (or `stitch export`) writes the bundle for you in place of the machine file. The
bundle goes next to the file you named, as `design.bug-report.json` for `design.pes`, and `stitch plan`
refuses to write a report or a preview of that name. The command says where it is and ends with exit
status 4. Attach that bundle to an issue.

## For maintainers: replay a bundle

```sh
stitch bug-report --replay design.bug-report.json
```

This plans the bundled design again with the bundled profile and format, and compares everything the
bundle recorded:

```text
design.bug-report.json: written by StitchCraft 0.0.1 on windows x86_64, replayed by 0.0.1 on linux x86_64
  design        same: design.svg (sha256 …)
  plan          same: 118 stitches, 4 jumps, 0 trims, 2 colour changes, 0 stops (sha256 …)
  machine file  same: 1725 bytes (sha256 …)
  diagnostics   same: 2
reproduced
```

StitchCraft gives the same plan, bit for bit, for the same design, profile, format and version on every
platform, so with the version that wrote the bundle, the replay reproduces it. With another version, what
differs is listed under `then:` and `now:`: that is how to tell whether a bug is fixed. The exit status is
1 when the bundle does not reproduce. The design is in the bundle's `design.svg` field, ready to save and
open, or in `design.svg_hex` as hexadecimal when the file is not UTF-8 text, as a Latin-1 SVG is not. Of a
VectorCraft document, the bundle keeps the part StitchCraft reads, in `design.vectorcraft`: its JSON,
without the images and other data VectorCraft keeps after it. Compressed documents are kept whole, in
`design.vectorcraft_hex`. A bundle also names the commit StitchCraft was built from, when it was built from
a git checkout, which `stitch --version` shows too: until the first release, every build says the same
version.

Anyone can attach a bundle to an issue. The replay writes each character from it that a terminal would act
on as an escape, such as `\u{1b}` for the one that starts a terminal's control sequences.
