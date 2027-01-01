# Docs fixtures

Small designs for the docs' pictures (`docs/shots.toml`) and command-line examples (`docs/examples.toml`),
in SVG and in VectorCraft's format. `cargo xtask docs` and `cargo xtask shots` plan them with the engine,
so a page always shows what StitchCraft does with them today. Each one is hand-written for StitchCraft and
shows one thing, but for `round-patch.vectorcraft`, which VectorCraft writes, and the pictures VectorCraft
traced: `traced-pear.vectorcraft` ([below](#the-traced-pear)) and the owner's dog, cut out of her photos
([the traced dogs](#the-traced-dogs)). Test inputs live in `conformance/fixtures/`.

| Fixture | Shows | Used by |
|---|---|---|
| `alpine-night.svg` and `alpine-night.vctemplate`, in `web/templates/` | The browser demo's starter drawing, Alpine Night, which opens from the SVG, and its finished example, the template. It is a round badge 50 mm wide in 4 colours: 2 snowy ridges over a lake, under a moon. crowecawcaw drew it for StitchCraft (pull request #260), under the repository's licence. VectorCraft 0.24.0 wrote the template from the SVG, with the Auto effect on each shape | the browser demo (`web/starter.mjs`) and the pictures its check takes |
| `badge.svg` | A red star inside a blue ring | the SVG tutorial: the `badge` shots and the `plan-badge` example; the window probe (`compat/vc-window`) |
| `traced-badge.svg` | A badge as Image Trace traces it in the Brother threads `stitch palette` writes: a red disc, a blue square and a gold disc, abutting, on white, none with settings | the picture tutorial: the `traced-badge` shots and the `plan-traced-badge` example; automatic digitizing's neighbours |
| `emblem.svg` | An emblem drawn in layers on white in 4 of those threads, each layer whole and none with settings. A navy square 50 mm wide holds a white disc with a red star on it and 3 gold bars 3 mm tall | automatic digitizing's flat-colour art: the `auto-emblem-picture` and `auto-emblem` shots |
| `layered-landscape.svg` | A landscape drawn by hand in layers, as a tracer writes a photo whose colours are stacked: a sky over the whole picture, hills, a sun, a tree and a path, none with settings | automatic digitizing's photo traced in layers: the `auto-layered-picture` and `auto-layered` shots |
| `shared-thread.svg` | A cherry drawn twice by hand with a dark shade on it, once with a small spot on the shade in the cherry's red, and under each the row of threads it would sew in. A drawing for the docs, not sewn | a small area that takes a neighbour's thread so that no thread is threaded again: the `photo-shared-thread` shot |
| `pond-patches.svg` | A pond drawn by hand in layers, as a tracer writes a photo, none of its shapes with settings. A meadow lies under the whole picture. On it lie a pond with 2 ripples 0.5 mm wide, 3 reeds 1.2 mm wide and a stone | automatic digitizing's photo style, which fills every shape: the `auto-pond-picture` and `auto-pond` shots |
| `thread-names.svg` | 6 swatches 18 mm square in 3 columns. The first column has 2 blues of one design as drawn. The second has the Brother colours the nearest pairs first named them, and the third those of least total difference | the data model's threads and palettes: the `thread-names` shot |
| `kerned-word.svg` | The words LAVA VALLEY twice, their capitals 12 mm tall, in a font of 6 letters drawn as polygons and built in code for M15.1's measure. The grey line places the glyphs as harfrust does without the font's kerning. The blue line has the kerning, and AV and VA close up. skrifa outlined each glyph. No font of anyone else's is in it | the font crates' decision: the `kerned-word` shot of [ADR-0021](../src/design/adr/0021-fonts-read-by-skrifa-and-harfrust.md) |
| `traced-pear.vectorcraft` | The photo of a pear that the `auto-pear-photo` shot draws, traced 90 mm across in 4 of those threads: a light grey backdrop, and the pear in 3 bands of green | automatic digitizing's photo: the `auto-pear-traced` and `auto-pear` shots, and the engine's cases of what a digitized picture leaves bare and lays astray (`stitchcraft_testkit::pictures::pear`) |
| `dog-on-turf-cutout.png` | The owner's photo of her dog on artificial turf, looking up at the camera, cut out of the turf: the dog on a transparent background, 191 × 410 pixels | traced into the 2 documents below |
| `dog-running-cutout.png` | Her photo of the dog running towards the camera, cut out the same way, 183 × 372 pixels | automatic digitizing's dog: the `auto-dog-photo` shot, and traced into the 2 documents below |
| `traced-dog-on-turf-6.vectorcraft` | The dog on turf, traced 100 mm tall in 6 of the machine's threads: black, greys and white | the engine's cases of what a digitized picture leaves bare and lays astray (`stitchcraft_testkit::pictures::dogs`), and its paw alone (`dog_shapes`) |
| `traced-dog-on-turf-9.vectorcraft` | The dog on turf, traced 100 mm tall in 9 threads, a front leg tan | the same cases |
| `traced-dog-running-6.vectorcraft` | The running dog, traced 100 mm tall in 6 threads, its legs tan | the same cases, and 4 shapes of its ear alone (`dog_shapes`) |
| `traced-dog-running-9.vectorcraft` | The running dog, traced 100 mm tall in 9 threads, its mouth dark brown | the `auto-dog-traced` and `auto-dog` shots, and the same cases |
| `svg-features.svg` | A drawing in 6 parts, each a feature of SVG. The first has dashes and dots. A see-through disc lies on a square, and beside it is a gradient. Below are an arrow with a marker and a nested `<svg>` that cuts a disc. The last is a square in a `<switch>`, turned by a transform in its style | the SVG features page: the `svg-features` shot |
| `wave.svg` | A smooth wave | running stitch length |
| `zigzag.svg` | The same wave, drawn 3 mm wide | the zigzag stroke's spacing and angle, and a satin column drawn as one path |
| `ripple.svg` | An arch, half a circle 30 mm across, open at the bottom | the ripple stitch's lines and joins |
| `ripple-guide.svg` | A wave 12 mm long, grouped with an arch that Ink/Stitch's guide-line marker makes a guide | the ripple stitch's guide lines |
| `ripple-satin-guide.svg` | A zigzag, grouped with a satin guide: a curved band 12 mm wide between 2 rails, with 3 rungs | the ripple stitch's satin guides |
| `e-stitch.svg` | A curved band 4 mm wide between 2 rails | the E-stitch's spacing and swapped rails |
| `s-stitch.svg` | A curved band 6 mm wide between 2 rails | the S-stitch's spacing and split stitches, the zigzag satin's spacing and its look beside a satin column, and the satin column's spacing and underlays |
| `small-letters-main-6ea87d3c.pes` | `small-letters.pes` as `main` at 6ea87d3c sewed it, before M15.29 stopped cutting a part whose pieces would still crowd: its s cut at its corners into pieces | the s kept whole: the `small-letters-main` shot |
| `applique-heart.svg`, `applique-heart.pes` | A heart of fabric with a star on it: a border 4 mm wide with `applique` on, and what `stitch plan` made of it on 2026-12-30 | [sew an appliqué](../src/user/how-to/sew-an-applique.md) |
| `bird.svg` | A bird with a tail, a beak and 2 legs, whose outline has bays and points | [make a patch](../src/user/how-to/make-a-patch.md) |
| `cat-and-name-patch.pes` | `cat-and-name.pes` as `stitch convert --patch outline` made a patch of it on 2026-12-30 | [make a patch](../src/user/how-to/make-a-patch.md) |
| `pine-badge.svg` | A badge drawn for this project, a black pine and a red sun on gold in a black ring | [the fabric's colour unsewn](../src/user/how-to/leave-the-fabric-bare.md) |
| `pine-badge.pes` | `pine-badge.svg` as `stitch plan --auto --size 76` made it on 2026-12-31 | the same page |
| `pine-badge-on-black.pes` | `pine-badge.svg` as `stitch plan --auto --fabric black --size 67` made it on 2026-12-31 | the same page |
| `basted-bird.pes` | `bird.svg` as `stitch plan --auto --baste` made it on 2026-12-31, with a basting line round it | [the basting line](../src/user/how-to/hold-the-cloth.md) |
| `cat-in-sizes.pes` | The app's design `app/designs/cat.svg` in 3 sizes: the files `stitch plan --auto --sizes 40,60,80` made on 2026-12-31, put side by side with `stitch join` | [the hoop](../src/user/how-to/fit-the-hoop.md) |
| `pets-and-names.pes` | The app's design `app/designs/cat.svg`, sewn 48 mm large, with 4 names in Pacificlo, 14 mm tall: the files `stitch names` made on 2026-12-31, put side by side with `stitch join` | [one file for each name](../src/user/how-to/one-file-for-each-name.md) |
| `cat-and-name.pes` | The app's design `app/designs/cat.svg`, sewn 80 mm large by `stitch plan --auto`, and a name under it in Pacificlo, 14 mm tall and in the ring's blue. `stitch join` made one file of them on 2026-12-30 | [2 designs in one file](../src/user/how-to/join-designs.md) |
| `built-in-fonts.vectorcraft` and `.pes` | A page of the 12 fonts built into the exporters, each writing its name but for a B in the initials. `STITCHCRAFT_FONTS=$(cargo xtask fonts) stitch export` made the PES file of the document on 2026-12-29 | lettering in VectorCraft: the `built-in-fonts` shot |
| `small-rows.pes` | The letters font built in code, `sv7 iH` at capitals 4 mm, sewn as rows (M15.30). The text is too thin for satin columns. The cli's case `req_font_068_the_small_rows_file_is_what_the_crates_sew` writes it with `STITCHCRAFT_WRITE_FIXTURE=1` | the `small-rows` shot |
| `small-rows-main-65837cf2.pes` | The same text as `main` at 65837cf2 sewed it, before M15.30: a run along each stroke's middle. The same case, run on that commit, wrote it | the `small-rows-main` shot |
| `sun-crossing-main-02918670.pes` | The sun of `sun-crossing.svg` as StitchCraft's `main` at 02918670 planned it, before M13.83 chose its columns' ends, written by the experiment's probe for the reference machine | automatic digitizing's column ends: the `sun-far-ends` shot |
| `moves.svg` | The letters i, i and l in navy, each dot 1.4 mm above its stem and the letters 1.5 mm apart, over a blue band with 2 red bars 2 mm apart on it, none with settings | moves sewn only where their thread is hidden: the `auto-moves` shot |
| `moves-main-933775f1.pes` | `moves.svg` as `main` at 933775f1 planned it with `--auto`, before M13.98: every move within 3 mm sewn as a stitch | the `auto-moves-main` shot |
| `letter-pieces.svg` | Above, one navy shape: an i whose dot lies 0.5 mm over its stem, an l with a thin i stem 0.35 mm wide 0.5 mm beside it, and a block letter with its full stop. Below, one red shape: a bar with a sliver 0.25 mm wide 0.5 mm after it, and a spot 10 mm from it. None has settings | a letter's small pieces: the `auto-letter-pieces` shot |
| `letter-pieces-main-c48086ce.pes` | `letter-pieces.svg` as `main` at c48086ce planned it with `--auto`, before M13.99: every speck without a shared edge left out | the `auto-letter-pieces-main` shot |
| `jump-stops.svg` | A red disc and, in one navy thread, a square 8 mm wide at each side of it and 2 squares 4 mm wide under it, 4 mm apart, none with settings | a stop before the longest jump threads: the `auto-jump-stops` shot |
| `photo-order.svg` | A stand-in for a traced photo, drawn in code. 46 navy pebbles lie scattered on sand. 3 leaves lie over the ways between some of them. No shape has settings | a photo's turns ordered whole: the `auto-photo-order` shot |
| `thin-strips.svg` | A stand-in for the lid of an eye in a traced photo, drawn in code. 7 curved bands lie over each other on sand, as a tracer stacks them, and thin strips of them show. No shape has settings | areas that reach less near a thick spot: the `auto-thin-strips` shot |
| `line-corners.svg` | A closed flag outline with sharp joins and an open arrow line with round ones, 3 mm wide, none with settings | a line's corners sewn mitred: the `auto-line-corners` shot |
| `line-corners-angles.svg` | 2 lines 3.5 mm wide with a round corner, one of 90° and one of 45° | a sew-out of the same: `docs/src/plan/machine-testing.md` |
| `keep-marks.svg` | 2 fish alike, each with an eye of 0.75 mm², and a circle labelled `stitch:keep` round the right one's eye | marks that keep parts: the `auto-keep-marks` shot |
| `guide-leaves.svg` | 2 leaves alike, and a line labelled `stitch:guide` over the right one | guides: the `auto-guide-leaves` shot |
| `row-ends.svg` | An A 10 mm tall in strokes 1.6 mm wide, one navy shape with no settings, whose slanted legs end its rows at every place along their grid of needle points | a row's needle points kept clear of its ends: the `auto-row-ends` shot |
| `small-letters-open.svg` | The words HOT OATH in one navy thread, letters 4 mm high in strokes 0.7 mm wide, 0.6 mm apart, none with settings | the openings of small letters: the `auto-open-letters` shot |
| `small-letters-lines.svg` | The words of `small-letters-open.svg` at 0.7 of their size: letters 2.8 mm high in strokes 0.5 mm wide | the smallest letters sewn as lines: the `auto-line-letters` shot |
| `letters-2-shades.svg` | The word SUPPLY in blue letters 5.4 mm high with a dark blue line 0.19 mm wide round them, side by side as a trace leaves them, on a grey ground, none with settings | small letters drawn in 2 shades: the `auto-whole-letters` shot |
| `letters-lined.svg` | The word Roasted in blue letters 2.9 mm high with a dark blue line 0.18 mm wide round them that runs from letter to letter, on a grey ground, none with settings | the smallest letters sewn without their line: the `auto-lined-letters` shot |
| `leaning-letters.svg` | The words of `small-letters-open.svg` slanted by 14 degrees, letters 4.3 mm high | rows that lean with the letters: the `auto-leaning-letters` shot |
| `round-ends.svg` | 4 lines 2 to 5.6 mm wide and a sun of 8 rays round a disc, all with round caps and none with settings | lines that end round: the `auto-round-ends` shot |
| `touching-fills.svg` | A shield 40 mm wide, none with settings: 2 halves in blues close to each other, a gold chevron over both and a white disc | areas that touch sewn at angles apart: the `auto-touching-fills` shot |
| `satin-frames.svg` | A shield 50 mm wide: a navy frame 3 mm wide and a gold one of 1.6 mm inside it, each an area with a hole, round a red star, none with settings | frames sew as satin: the `auto-satin-frames` shot |
| `drawn-lines.svg` | Lines as people draw them, none with settings. An arch has a border in its own yellow under a black outline, which stops at both ends. White lines on a red sign lie on the same lines in black, drawn under the sign, and a black frame lies round it. A black shape goes in and back out along one line, a line ends on the middle of another, and 4 green strokes are short, bent or go back over themselves | automatic digitizing's clean lines: the `auto-clean-lines` shot |
| `line-twice.svg` | A computer screen 58 mm wide, none with settings: 2 black frames half a millimetre apart, and a stand on 2 lines that cross at a slight angle | a line drawn twice sews once: the `auto-line-twice` shot |
| `satin-frames-ground.svg` | The patch of `satin-frames.svg` with a cream ground inside its frames, none with settings | the ground under frames that touch: the `auto-frames-ground` shot |
| `leaning-line.svg` | A closed line 2 mm wide whose top bends in 2 short steps midway between 2 corners, without settings: its mitred column leans | roadmap step M13.124, which cures it |
| `joined-letters.svg` | The word HOLE in one navy thread, letters 6 mm high in strokes 1 mm wide, 1.6 mm apart, none with settings | letters joined at their foot: the `auto-join-letters` shot |
| `thin-letters.svg` | LIFT in light navy letters 3 mm high on bare cloth, its I 0.9 mm² large, and chili in cream on a red ground with dots 0.7 mm round, none with settings | thin letters and the dots of letters: the `auto-keep-letters` shot |
| `paper-round-a-logo.svg` | A logo as a tracer writes a JPEG file of it, white paper last. In its blue frame lies white with a red O on it. Beside it on the paper are the letters O and D over a green bar. No shape has settings | the paper round a picture: the `auto-paper` shots |
| `coloured-ground.svg` | White, gold and red on a navy ground that reaches the picture's edges, as a tracer writes a flat PNG file of it. The letters O and D and a gold ring have the ground in them. No shape has settings | a coloured ground: the `auto-ground` shots |
| `small-dots.svg` | 4 letters i in one navy thread, their dots 0.38, 0.25, 0.18 and 0.13 mm² large, none with settings | a sew-out of small dots: `docs/src/plan/machine-testing.md` |
| `letters-at-foot-off.pes` | The letters font built in code, `sv7 iH` at capitals 8 mm, sewn as rows with `auto_join_letters` off, as `main` sewed it before M13.122. The cli's case `req_font_071_the_file_of_letters_not_joined_is_what_the_crates_sew` checks it | the `letters-at-foot-off` shot |
| `letters-rows-ends-off.pes` | The letters font built in code, `sv7 iH` at capitals 8 mm, sewn as rows with `auto_clear_row_ends` and `auto_rows_onward` off. The cli's case `req_auto_230_with_the_row_ends_off_the_letters_sew_another_file` checks it and writes it with `STITCHCRAFT_WRITE_FIXTURE=1` | that case |
| `script-joins.pes` | The script font built in code, `nunu` at capitals 8 mm, its letters overlapping at every join, sewn with them joined (M13.100). The cli's case `req_font_069_the_script_word_file_is_what_the_crates_sew` writes it with `STITCHCRAFT_WRITE_FIXTURE=1` | the `script-joins` shot |
| `script-joins-main-fd2d8cac.pes` | The same word as `main` at fd2d8cac sewed it, before M13.100: each letter on its own. The same case, run on that commit with the script font, wrote it | the `script-joins-main` shot |
| `crossing.svg` | 2 bands 5 mm wide and 16 mm long between 2 rails each, a bar and a post that cross at their middles | satin columns sewn as drawn and with their underlays first |
| `outlines.svg` | A star outline 1.5 mm wide and a square outline 2.4 mm wide, drawn as strokes with mitred corners, none with settings | a satin column's pull compensation by its width (the `auto-outlines` shot) |
| `joins.svg` | 3 pairs of red and blue bars side by side, 2 to 4 mm wide and 30 mm long, and a red ring 3 mm wide round a blue one | where automatic satin columns meet (the `auto-column-reach` shot), and the machine checkpoint's test piece of joins |
| `half-disc.svg` | A half disc: a straight side with 2 corners, and a curve | running stitch tolerance |
| `parallel.svg` | 14 rows 0.6 mm apart, sewn as one path | random stitch length |
| `nodes.svg` | Straight lines and one curve | manual stitch |
| `lock.svg` | An 8 mm line | lock shapes |
| `wide.svg` | A 210 mm border, wider than the reference hoop | the `plan-too-wide` example |
| `fill.svg` | A patch 32 mm by 20 mm with rounded corners and a round hole | the tatami fill's angle, staggers and underlay; the layout of the differential's pictures (the `differential-layout` shot); the contour fill's path; the linear gradient fill without a gradient |
| `star.svg` | A star, its points 15 mm from its middle and its inner corners 6 mm | the contour fill's strategies and corners |
| `sun-crossing.svg`, `sun-round.svg` | A gold disc 35.2 mm across and 8 orange rays round it, lines 5.6 mm wide with round ends, as one path. The first draws the rays top, bottom, left, right and then the diagonals, and the second in order round the disc | the order of a stroke's lines, a short tour (the `sun-order-crossing` and `sun-order-round` shots) |
| `heart.svg` | A heart 32 mm wide and 29 mm tall | cross stitch: its grid, coverage and threads |
| `meander.svg` | A square 30 mm a side with rounded corners | the meander fill's tiles, scale, angle and line, and the circular fill's spacing and travel |
| `tartan.svg` | A square 30 mm a side | the tartan fill's setts, runs and turned setts |
| `guided.svg` | A leaf 42 mm long, grouped with an S-shaped line along its middle that Ink/Stitch's guide-line marker makes a guide | the guided fill's rows, copy angle and stitch positions |
| `gradient.svg` | 3 squares 30 mm a side under linear gradients. The first is red to blue across, and the second deep gold through white to emerald green up to the right. The third is tangerine to Prussian blue down through a transparent white | the linear gradient fill's stops and row spacing |
| `widths.svg` | A line 0.6 mm wide, a letter C 3 mm wide and a disc 16 mm across, each traced as an area | automatic digitizing's stitches by width |
| `rules.svg` | A blob 4.5 by 3 mm, a letter T with a bar 4 mm and a stem 1.5 mm thick, a blob with 2 tails 0.6 mm wide, a nose 7.2 by 5.8 mm with 2 nostrils in its holes, and a leaf 12 mm long, each traced as an area | the rules that choose a shape's stitches |
| `brush-tail.svg` | A brush stroke 10 mm long whose lower side runs on 6 mm past its point as a hair of no width, out and back a cell of the region's grid apart, its points written as the grid holds them | centre lines narrower than the grid: the `auto-hair-tail-drawn` and `auto-hair-tail` shots |
| `parts.svg` | A lollipop on a stick 2.4 mm wide and a balloon on a string 0.8 mm wide, each one area | automatic digitizing's shapes in parts |
| `round-patch.vectorcraft` | The VectorCraft tutorial's patch, as VectorCraft saves the `vectorcraft-patch` shot's steps, which are the tutorial's (`cargo xtask shots --vectorcraft` writes it). A disc and a star have StitchCraft Fill and Stroke, and a border of 2 rails has StitchCraft Satin | the VectorCraft tutorial: the `vectorcraft-patch-sewn` shot and the `export-round-patch` example |

## The traced pear

`traced-pear.vectorcraft` was written by VectorCraft 0.19.0's command line (MIT OR Apache-2.0, © 2026
ArtCraft Team and the VectorCraft contributors), from its Linux release archive. `stitch plan` ran it to
trace the photo that `cargo xtask shots` draws in code (`xtask/src/shots/picture.rs`), with the steps of
[a picture from the command line](../src/design/image-to-embroidery.md#pictures-from-the-command-line):

```sh
cargo xtask shots
stitch plan docs/src/images/generated/auto-pear-photo.png -o pear.pes --colours 4 --size 90 \
  --traced docs/fixtures/traced-pear.vectorcraft --vectorcraft-cli PATH/TO/vectorcraft-cli
```

The document is kept as VectorCraft saved it. The shots plan it without VectorCraft. A test in
`xtask/src/shots/picture.rs` keeps the hash of the photo it was traced from. When the photo changes, the test
fails until the new photo is traced the same way and the test keeps its hash.

## The traced dogs

The 2 photos of a dog are the repository owner's (GitHub: KaboomFox), of her own dog. She gave them to StitchCraft on 2026-11-08 under the
MIT licence. Before they reached the repository, each was scaled down from 1536 × 2048 pixels to 1200 pixels
wide and saved as a JPEG file without metadata. The photo of the dog running first had its left 160 pixels cut
away, as they held a person. Neither photo is in the repository: only the cut-outs made from them are.

**The masks.** A mask is 255 where a photo shows the dog, made for each photo by spike M13.13. A pixel is the
dog's where at least 2 of 3 models keep it. 2 of the models, SAM ViT-B and MobileSAM, were each given a box
drawn round the dog by hand. The third was IS-Net. The holes were then filled, and the pieces of fewer than
2,000 pixels apart from the dog were dropped. Each mask was checked by eye, region by region, in crops at
three quarters of the photo's size, and was used as it was. They keep a little of what shows through the fur
at its edges, such as the yellow line through the tip of the tail on turf.

**The cut-outs.** `dog-on-turf-cutout.png` and `dog-running-cutout.png` are the photos with their masks as
alpha. Each is cropped to its mask's box with a margin of 8 pixels, within the photo. It is then scaled down
to a third of the photo's size. Each pixel averages the dog's pixels of a block of 3 × 3 pixels of the
photo, so that the turf doesn't colour the dog's edge. A pixel is opaque where the dog fills at least half of
its block, and transparent elsewhere, its colour cleared. At 100 mm tall a pixel is then 0.24 mm, finer than
a thread 0.4 mm wide. At a quarter of the photo's size, the dogs traced in 4 threads lost their eyes.
`--subject` will remove the background before VectorCraft traces a photo (M13.14). Until then, the cut-outs
are made as above.

**The traces.** VectorCraft 0.22.0's command line (MIT OR Apache-2.0, © 2026 ArtCraft Team and the
VectorCraft contributors), from the Linux release archive whose SHA-256 `compat/vectorcraft.toml` pins,
wrote the 4 documents. `stitch plan` ran it to trace each cut-out 100 mm tall in 6 and in 9 threads, with
the steps of [a picture from the command line](../src/design/image-to-embroidery.md#pictures-from-the-command-line):

```sh
stitch plan docs/fixtures/dog-running-cutout.png -o dog.pes --colours 9 --size 100 \
  --traced docs/fixtures/traced-dog-running-9.vectorcraft --vectorcraft-cli PATH/TO/vectorcraft-cli
```

Image Trace leaves the transparent pixels out, so every shape of a document is the dog's: the area the
shapes cover differs from the cut-out's dog by 0.2 % of it. In 6 threads both dogs keep a middle grey where
their fur is shaded, which fewer threads lose, and the running dog has its tan legs. 9 threads are the fewest
that give the dog on turf tan legs too, which 8 trace in warm grey. VectorCraft saves a document whose
indented JSON would be larger than 1 MiB without indenting it, so each of these 4 is 236 to 265 KB. In 4 or
5 threads they would stay under that size, indented, and be 0.87 to 1 MB. The documents are kept as
VectorCraft saved them, and the shots and cases plan them without VectorCraft. A test in
`xtask/src/shots/picture.rs` keeps the hash of each cut-out. When a cut-out changes, the test fails until it
is traced again the same way and the test keeps its new hash.
