# Convert between machine formats

`stitch convert` reads a PES, PEC, DST, JEF, EXP or VP3 file and writes it as PES, DST, JEF, EXP or VP3. The output file's extension
picks the format, or `--format` names it. Each format records some things the others cannot, and the
command says what changed.

<!-- shot: testsheet-ts-02 -->
![TS-02 as it will sew on a machine that cuts no jump. It has 4 red rows of 2 dashes on the left and 4 blue ones on the right. Loose threads join the dashes and the rows on both sides, thinner than the stitches. A green line lies below them, with a gap at its stop.](../../images/generated/testsheet-ts-02.png)
<!-- /shot -->

*Test sheet TS-02, which the examples convert.*

## PES to DST

DST is the format most commercial machines read. Here test sheet TS-02 is converted and the new file
read back:

```console
{{#include ../reference/generated/convert-ts-02-dst.txt}}
```

- **Colours.** A DST file records where the colour changes are, without the colours. The machine pauses
  at each colour change, and you load the next thread yourself. Note the thread list before you convert.
- **Stops.** DST has one pause command, for colour changes and stops alike. The stop in TS-02 reads back
  as a third colour change.
- **Trims.** DST has no trim command either. StitchCraft writes a trim as 3 short jumps that end where
  they started, and a machine set to cut at 3 jumps in a row cuts there.
- **Long jumps.** A DST record moves the frame at most 12.1 mm, and a longer jump takes several records.
  A jump longer than 24.2 mm takes 3 or more, and a machine set to 3 cuts the thread there too.
  `SC-I0605` counts these extra cuts. After a tie-off they save you cutting the jump thread by hand.
  Without one, the end of the stitching can pull out.
- **Jumps in a PES file.** StitchCraft flags every jump in a PES file as a trim, as Ink/Stitch does, so
  TS-02 reads back with a trim before each of them, and its DST file cuts there. Only a PES file with
  plain jumps, as some other programs write, gets the extra cuts that `SC-I0605` counts.

## DST to PES

A PES file needs a colour for each thread, and a DST file has none to give. StitchCraft makes up a colour
for each, red first and then blue, and `SC-W0604` says so. The PES file gives each the Brother colour nearest it. The machine
shows a new colour at each thread change, and pauses there as the DST file did. The colours only tell the threads apart. Load the
threads the design's author gives, or name them with `--thread`.

The [machine formats design](../../design/formats.md) describes how each format is written and read.

## Turned, or a little larger

A design you bought may lie the wrong way for your hoop, or be a little too large:

```sh
stitch convert bought.pes -o turned.pes --turn 90
stitch convert bought.pes -o smaller.pes --scale 95 --preview smaller.png
```

`--scale` takes 90 to 110 percent. The file keeps the stitches it has, so a smaller design has them nearer together and a larger one farther
apart. With more than a tenth it would sew stiff, or the cloth would show between the rows.

## To JEF, for a Janome

```sh
stitch convert badge.pes -o badge.jef
```

- **Colours.** A JEF file names each colour by the nearest of Janome's 78 threads, as a PES file does with Brother's.
- **Size.** The design has to fit in 200 × 200 mm. For a larger one on a Memory Craft 550E, use DST.
- **Name.** A JEF file has no name inside. The machine shows the file's.

StitchCraft's JEF files haven't sewn on a Janome yet. Try a small design on spare cloth first.

## To EXP, for a BERNINA or a Melco

```sh
stitch convert badge.pes -o badge.exp
```

- **Colours.** An EXP file has none. The machine stops for each thread, so keep the list that `stitch` prints. A PES file
  does name its threads, and the BERNINA machines with a [profile](../reference/profiles.md) read PES too.
- **Stops.** A stop is a thread change.
- **Name.** An EXP file has no name inside. The machine shows the file's.

StitchCraft's EXP files haven't sewn on a machine yet either.

## To VP3, for a Husqvarna Viking or a PFAFF

```sh
stitch convert badge.pes -o badge.vp3
```

- **Which machines.** Many of both makers read VP3. Yours says so in its guide, under file formats. The newest type of both is VP4, which
  StitchCraft doesn't write.
- **Colours.** A VP3 file has the colour and the name of each thread as they are.
- **Jumps.** The file has none. The machine moves from one hole to the next, and the thread lies the same as after a jump.
- **Name.** A VP3 file from StitchCraft has no name inside. The machine shows the file's.

StitchCraft's VP3 files haven't sewn on a machine yet. Try a small design on spare cloth first.
