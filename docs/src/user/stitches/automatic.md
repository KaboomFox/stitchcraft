# Automatic digitizing

Automatic digitizing makes a machine file from a picture without a setting on any of its shapes. StitchCraft
chooses the stitches of each shape from its shape and mends the places where shapes meet. It also orders the
sewing for few colour changes. It is made for 2 kinds of picture:

- [Flat-colour art](#flat-colour-art), such as logos, badges, clip art and drawings. Its colours are solid
  shapes, stacked in layers or abutting.
- [A photo reduced to a few flat colours](#a-photo-in-a-few-colours), such as 4. It sews in those flat
  colours, as flat-colour art does.

## Flat-colour art

Logos, badges, clip art and drawings have a few flat colours, each of them one solid shape or more. The
emblem below, `docs/fixtures/emblem.svg`, is drawn in layers in 4 of the machine's threads, each layer whole
under the layers drawn over it.

**The picture**

<!-- shot: auto-emblem-picture -->
![An emblem in 4 solid colours, drawn in layers. A navy square on white holds a white disc with a red star on it, and 3 gold bars below the disc, each shorter than the one above it.](../../images/generated/auto-emblem-picture.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-emblem -->
![The emblem digitized automatically. The navy square, the white disc and the red star sew as tatami fills, and the gold bars, narrow parts, as rows of a fill each, edge to edge. The white round the square is left out.](../../images/generated/auto-emblem.png)
<!-- /shot -->

The navy square and the white disc are broader than a satin column, and each is filled whole under the
shapes on it. The bars are 3 mm tall and sew as rows, a fill each ([narrow parts as rows](#stitches-by-shape)). The white round the square is the picture's
background, its paper, and is left out.

To digitize such art:

- Art drawn in VectorCraft, or opened there from an SVG file, is made of shapes already. Select them,
  choose **Effect › Plug-ins › StitchCraft Auto**, and write the machine file
  ([how](../how-to/embroider-a-vectorcraft-design.md#write-the-machine-file)). On the command line,
  [`stitch plan`](../reference/cli.md#stitch-plan) and `stitch export` digitize a VectorCraft document so
  without a switch, and `--no-auto` sews its shapes as drawn. Add `--auto` for an SVG file, as in
  `stitch plan emblem.svg --auto -o emblem.pes`.
- A picture of the art, a PNG, JPEG or HEIC file, is traced into shapes first.
  `stitch plan emblem.png -o emblem.pes` traces it with VectorCraft's command line, in the colours it is drawn in, then
  digitizes the shapes.
  In VectorCraft, Image Trace traces it
  ([from a picture to a machine file](../tutorials/picture-to-machine-file.md)).

## The paper round a logo

A logo saved as a JPEG file has white paper round it. The paper is the fabric's place, so it isn't sewn, and neither is what
shows of it in the holes of the letters. The logo below, `docs/fixtures/paper-round-a-logo.svg`, is drawn as a tracer writes such
a file.

<!-- shot: auto-paper-picture -->
![A logo on white paper. A blue square frame holds a red letter O on white. Beside it stand the letters O and D in blue over a green bar.](../../images/generated/auto-paper-picture.png)
<!-- /shot -->

<!-- shot: auto-paper -->
**the paper sewn, as before**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the paper sewn, as before](../../images/generated/auto-paper-1.png)

**the paper left out, the default**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the paper left out, the default](../../images/generated/auto-paper-2.png)

**the white in the frame left out too**

![The logo sewn 3 ways on grey-blue cloth. Above, white thread fills the whole square of paper round it. In the middle, the cloth shows round the logo and in the holes of O and D, and the white in the blue frame is sewn, round the red O and in its hole. Below, the cloth shows in the frame too., the white in the frame left out too](../../images/generated/auto-paper-3.png)
<!-- /shot -->

`stitch plan logo.jpg -o logo.pes` does so for white, cream and light grey paper. It says `SC-W0906` when it leaves paper out.
White that an outline encloses, with words or a drawing in it, belongs to the logo and is sewn. You can choose otherwise with
`--set`:

| Setting | What is left out |
|---|---|
| `auto_paper=around` | the paper round the logo and in the holes of its letters, the default |
| `auto_paper=inside` | the white inside outlines too, as for a seal on a white shirt |
| `auto_paper=any` | a coloured ground too, as in the next section |
| `auto_paper=lowest` | the paper only when it is the lowest shape, as before |
| `auto_ignore_background=false` | nothing, so all of the white sews |

A PNG file with a see-through edge has no paper round it. What is white at its edge is part of the picture and is sewn.

## A logo on a coloured ground

A ground of another colour than paper is part of the logo, and it sews. The logo below lies on navy that reaches the picture's
edges.

**The picture**

<!-- shot: auto-ground-picture -->
![A logo on a navy ground that reaches the picture's edges. A gold square ring holds a red square. Beside it stand the letters O and D in white over a gold bar.](../../images/generated/auto-ground-picture.png)
<!-- /shot -->

**Sewn 2 ways**

<!-- shot: auto-ground -->
**the ground sewn, the default**

![The logo sewn 2 ways on grey-blue cloth. Above, navy thread fills the whole ground round the gold ring, the letters O and D and the gold bar, and inside them. Below, only the ring, the red square, the letters and the bar are sewn, and the cloth shows everywhere else., the ground sewn, the default](../../images/generated/auto-ground-1.png)

**the ground left out, for cloth of its colour**

![The logo sewn 2 ways on grey-blue cloth. Above, navy thread fills the whole ground round the gold ring, the letters O and D and the gold bar, and inside them. Below, only the ring, the red square, the letters and the bar are sewn, and the cloth shows everywhere else., the ground left out, for cloth of its colour](../../images/generated/auto-ground-2.png)
<!-- /shot -->

The ground takes most of the stitches. When your cloth has its colour already, such as a black shirt for white lettering on
black, leave it out:

```sh
stitch plan logo.png --set auto_paper=any -o logo.pes
```

The ground goes then, and so does all of its colour in letters and inside outlines. `stitch plan` says `SC-I0933` when a
coloured ground sews, and names its colour and this choice. A border drawn to the picture's edge, up to 7 mm wide, isn't taken for a ground.
In VectorCraft delete the ground's shape instead.

## A photo in a few colours

A photo's colours blend into each other. VectorCraft's Image Trace reduces them to a few flat colours first,
such as 4 of the machine's threads, the backdrop's colour among them. The traced shapes are then digitized as
flat-colour art is. The photo sews in those few flat colours, and its blended shading isn't reproduced.
[Image to embroidery](../../design/image-to-embroidery.md) leaves photos sewn in blended colours outside the
roadmap.

**The photo**

<!-- shot: auto-pear-photo -->
![A photo of a yellow-green pear with a brown stem on a light grey backdrop, lit from the top left. Its skin shades smoothly from a pale highlight to a dark olive side, with a little grain.](../../images/generated/auto-pear-photo.png)
<!-- /shot -->

**Traced in 4 threads**

<!-- shot: auto-pear-traced -->
![The pear photo traced in 4 of the machine's threads: a light grey square, and on it the pear in 3 flat greens. It is pale green where the light falls, olive in a band across its middle and dark olive on its shaded side, and its stem is olive and dark olive. The bands' edges are ragged where the shading crossed from one thread to the next.](../../images/generated/auto-pear-traced.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-pear -->
![The traced pear digitized automatically. Its 3 greens sew as tatami fills, whole to the narrow ends of the olive and dark olive bands. Its stem sews as rows, an olive and a dark olive fill side by side, and the light grey square is left out. The machine cuts the thread at a stop before each of the 2 jumps between the stem and the bands.](../../images/generated/auto-pear.png)
<!-- /shot -->

**Digitized, on black fabric**

<!-- shot: auto-pear-black -->
![The traced pear digitized automatically, as it sews on black fabric: the same stitches as on unbleached cotton. No black shows inside the pear, between its 3 greens or along its stem.](../../images/generated/auto-pear-black.png)
<!-- /shot -->

The photo is drawn in code for these pages. `stitch plan` traced it 90 mm across with VectorCraft 0.19.0, into
`docs/fixtures/traced-pear.vectorcraft`. The pear's shading became 3 bands of green, and the backdrop the
4th colour, which is left out as the picture's background. The thread of each darker band sews a side of
the stem too, between the band's 2 ends. Each jumps once to the stem, and a stop before the
jump has the machine cut the thread ([jump threads](#jump-threads)).

To digitize a photo:

- `stitch plan pear.png --size 90 -o pear.pes` picks 8 colours from the photo itself, 90 mm across, has it
  traced in them and digitizes the shapes ([how to](../how-to/sew-a-photo.md)). `--colours 4` asks for 4,
  the backdrop's among them.
- In VectorCraft, trace it with Image Trace's **Colors** set to 4, then give the traced shapes StitchCraft's
  Auto effect
  ([from a picture to a machine file](../tutorials/picture-to-machine-file.md#2-trace-the-picture-in-those-threads)).

## A photo traced in layers

A tracer can write a photo's colours stacked: each colour one shape, whole under the colours drawn over it,
and its commonest colour lowest, under the whole picture. That lowest shape is part of the photo, and not
the fabric. A coloured one sews in every style ([a logo on a coloured ground](#a-logo-on-a-coloured-ground)). A white or light
grey one, such as an overcast sky, is taken for paper and left out (`SC-W0906`), and the picture sews with a hole where it
shows. Plan such a design with `--style photo`, which sews it. The landscape below, `docs/fixtures/layered-landscape.svg`, is drawn by hand so. Its sky lies under the
whole picture, and the hills with a tree and a path lie over it, with the sun.

**The picture**

<!-- shot: auto-layered-picture -->
![A landscape 60 mm by 40 mm drawn in layers, as a tracer writes a photo. A light blue sky lies under the whole picture with a yellow sun in it. Green hills with a wavy top cross its lower part, with a dark green tree on them and a brown path up them.](../../images/generated/auto-layered-picture.png)
<!-- /shot -->

**Digitized with and without its sky**

<!-- shot: auto-layered -->
| the sky left out, `auto_paper=any` | the sky sewn |
|:-:|:-:|
| ![The landscape digitized automatically in the photo style, 2 ways. On the left the sky is left out, and the fabric shows above the hills round the sun and the tree. On the right the sky sews as a light blue tatami fill under the whole picture, and no fabric shows., the sky left out, `auto_paper=any`](../../images/generated/auto-layered-1.png) | ![The landscape digitized automatically in the photo style, 2 ways. On the left the sky is left out, and the fabric shows above the hills round the sun and the tree. On the right the sky sews as a light blue tatami fill under the whole picture, and no fabric shows., the sky sewn](../../images/generated/auto-layered-2.png) |
<!-- /shot -->

On 9 photos traced in layers into 4 to 10 colours, the `photo` style left no more than 0.3 % of the
picture bare, where leaving the lowest shape out left up to 74.7 % bare. To leave the lowest shape out in the `photo`
style, as for a photo whose backdrop is the fabric's colour, add `--set auto_paper=any`.

## The photo style fills every shape

In the `photo` style every shape is filled whole, a small or narrow patch too, in rows of the fill's
direction: no part of it sews as a line or a satin column on top of the fills, and no thin line merges
into its neighbour. A photo's narrow patches then sew in the direction of the patches round them. On 9 photos traced into 4 to 10 colours, the right thread showed on 0.1 to 3.5
points more of each picture, and 4 to 81 fewer jump threads were left to cut, for 2 to 10 % more stitches.
The thickest spot moved by -0.62 to +1.07 fills ([the numbers](../../design/image-to-embroidery.md#the-photo-style-fills-every-shape)),
so check `SC-W0913` and the thickness preview. To sew a shape by its width in the `photo` style, give it
**Stitch** `auto`, or add `--set auto_stitch=auto` for every shape.

The pond below, `docs/fixtures/pond-patches.svg`, is drawn by hand in layers with narrow patches: reeds
1.2 mm wide and ripples 0.5 mm wide.

**The picture**

<!-- shot: auto-pond-picture -->
![A pond 50 mm by 35 mm drawn in layers, as a tracer writes a photo. A light green meadow lies under the whole picture with a blue pond on it. 3 dark green reeds stand at the pond's left, 2 pale wavy ripples cross the water, and a grey stone lies on the bank.](../../images/generated/auto-pond-picture.png)
<!-- /shot -->

**Sewn by width, and filled**

<!-- shot: auto-pond -->
| by width | photo style |
|:-:|:-:|
| ![The pond digitized automatically in the photo style, its shapes sewn by their width on the left and all filled on the right. On the left the reeds sew as satin columns and the ripples as running stitches over the pond's fill. On the right the reeds and the ripples sew as tatami fills in rows of the fill's direction., by width](../../images/generated/auto-pond-1.png) | ![The pond digitized automatically in the photo style, its shapes sewn by their width on the left and all filled on the right. On the left the reeds sew as satin columns and the ripples as running stitches over the pond's fill. On the right the reeds and the ripples sew as tatami fills in rows of the fill's direction., photo style](../../images/generated/auto-pond-2.png) |
<!-- /shot -->

## The photo style sews no outline

In the `photo` style no fill sews an outline round its edge. A photo's patches all meet other patches, and
the fills already reach under each other there, so an outline only ran a line of thread round each patch and
added thread where patches meet. On 91 traced photos, the thickest spot fell from 4.06 to 3.62 fills at
the median, and on 60 of them the photos sewed 11 % fewer stitches and left a fifth fewer threads to cut,
with no fabric more bare ([the numbers](../../design/image-to-embroidery.md#the-photo-style-sews-no-outline)).
To sew the outlines in the `photo` style, add `--set auto_fill_outline=true`.

**The traced pear in the photo style, without and with an outline round each fill**

<!-- shot: auto-photo-outline -->
| the photo style | with an outline, as before |
|:-:|:-:|
| ![The traced pear digitized automatically in the photo style, without and with an outline round each fill. On the left each green, the light grey ground and the stem sew as tatami fills that meet edge to edge, with no line along their edges. On the right a darker running stitch in each fill's own thread runs round each patch, along the ragged edges between the greens and round the pear. In both, the machine cuts the thread at a stop before each jump between the stem and the bands., the photo style](../../images/generated/auto-photo-outline-1.png) | ![The traced pear digitized automatically in the photo style, without and with an outline round each fill. On the left each green, the light grey ground and the stem sew as tatami fills that meet edge to edge, with no line along their edges. On the right a darker running stitch in each fill's own thread runs round each patch, along the ragged edges between the greens and round the pear. In both, the machine cuts the thread at a stop before each jump between the stem and the bands., with an outline, as before](../../images/generated/auto-photo-outline-2.png) |
<!-- /shot -->

## A photo with its background removed

A photo's background, such as the turf a dog stands on, traces into shapes of its own, which sew too. To sew
the subject alone, add `--subject`, which cuts it out before the photo is traced
([cut a photo's subject out](../how-to/cut-out-a-photos-subject.md)):

```sh
stitch plan dog.jpg --subject --colours 9 --size 100 -o dog.pes
```

Or remove the background in any program that makes it transparent, and save the photo as a PNG file. Image
Trace leaves transparent pixels out. The dog below was cut out by a mask checked by hand.

In the `photo` style the lowest shape sews when it covers the whole picture, such as a white ground that a
tracer draws round the subject ([a photo traced in layers](#a-photo-traced-in-layers)). To leave it out, add
`--set auto_paper=any`.

**The photo, cut out**

<!-- shot: auto-dog-photo -->
![The owner's photo of her dog running towards the camera, cut out of its background: a tricolour dog, black, white and tan, its mouth open and its ears flying, on white.](../../images/generated/auto-dog-photo.png)
<!-- /shot -->

**Traced in 9 threads**

<!-- shot: auto-dog-traced -->
![The running dog traced in 9 of the machine's threads, in flat patches. Its back and ears are black and grey, and its face and chest white. Its legs and cheeks are tan, and its mouth dark brown. The patches' edges are ragged where the fur's shading crossed from one thread to the next.](../../images/generated/auto-dog-traced.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-dog -->
![The traced running dog digitized automatically. Its patches sew as tatami fills, the broad and the ragged alike, its thin, ragged strands of fur as part of the patches beside them, and its narrow even parts as rows of fills, in black, greys, white, tan and dark brown. Thin threads run straight between patches of one colour, jumps that the machine doesn't cut.](../../images/generated/auto-dog.png)
<!-- /shot -->

**Digitized, on black fabric**

<!-- shot: auto-dog-black -->
![The traced running dog digitized automatically, as it sews on black fabric: the same stitches as on unbleached cotton. Its white face and chest and its tan legs stand out, and its black patches merge with the fabric. No black fabric shows between its patches.](../../images/generated/auto-dog-black.png)
<!-- /shot -->

`stitch plan` traced the cut-out 100 mm tall with VectorCraft 0.22.0, into
`docs/fixtures/traced-dog-running-9.vectorcraft`. The fur's shading became flat patches in 9 threads, which
digitize as fills by their shape, their narrow parts as rows ([stitches by shape](#stitches-by-shape)).
Its ragged patches sew as flat fills, and its nose as one fill with the nostrils on it. Its thin, ragged
strands of fur sew as part of the patches beside them ([thin lines](#neighbours)). The fabric is covered
where the dog has a colour, on black fabric as on cream ([covering the fabric](#covering-the-fabric)). 3
stitches, 1.3 to 1.5 mm long, still lie where they shouldn't, beside thin pieces of fur. The thin straight
lines are jumps between patches of one colour, which the reference
machine leaves for you to cut by hand: 40 of them. Where patches sewn later cover a
way from one patch to the next, StitchCraft sews the thread under them instead ([jump threads](#jump-threads)).
The dog's 9 threads are threaded 9 times, with 8 thread changes: each thread sews all its shapes at once
([each thread threaded once](../../design/image-to-embroidery.md#each-thread-threaded-once)).

## How it chooses the stitches

Automatic digitizing chooses the stitches of each shape without settings. A shape with settings sews as they
say. The pictures below show shapes as they are drawn, and then digitized automatically. Sewn as drawn, an
SVG file without `--auto` or a VectorCraft document with `--no-auto`, each of those shapes sews as one
[tatami fill](tatami-fill.md), whatever its width.
[Image to embroidery](../../design/image-to-embroidery.md) gives every rule in full.

### Stitches by shape

Each part of a shape sews by the first rule that it matches. The rules go by the part's shape alone,
never by what the picture shows: a flower and a dog sew by the same rules. The
[rules' reference](../reference/auto-rules.md) has the table with each bound's value, and
[image to embroidery](../../design/image-to-embroidery.md#which-stitch-a-shape-gets) says why each rule
is there.

- **A line.** A part nowhere wider than the design's narrowest satin stroke runs along its middle, as a
  triple run when it is wide enough to show.
- **An area.** A part wider than the widest satin column somewhere is a tatami fill.
- **A blob.** A part no wider than a satin column, and short for its width, is a small tatami fill. A
  column along its middle would sew its stitches into a fan round a point. The smallest blob is a dot.
- **A ragged patch.** A part that branches, and whose width swells and shrinks along its branches, is a
  tatami fill too. Sewn as a column along each branch, its edge would be scalloped. Its thin tails leave
  the fill and run.
- **A column.** Any other part sews as satin columns between its own edges, as a letter, a leaf, a ring and a
  tapering stroke do.

**Narrow parts as rows.** By default a line and a column sew neither as a run nor as satin: each sews as
rows of a plain tatami fill, with the shape's filled parts (`auto_narrow_rows`). Each connected piece of the
shape, a letter or a dot, is one fill, sewn edge to edge as rows alone, its rows
0.2 mm longer at each end. The pieces sew nearest next. Satin letters sewed thicker where their strokes met,
and their stitches fanned round bends. Rows lie flat. Lines drawn as strokes keep their runs and columns.

**For satin,** add `--set auto_narrow_rows=false`, or turn **Narrow parts as rows** off in the Auto effect's
dialog. The lines and columns that the rules above choose then sew. Where this page speaks of an area's satin
columns or running lines, the design is sewn so. The `logo` style and the `satin` choice of **Satin or fill**
lean the rules towards satin, but sew none in an area while `auto_narrow_rows` is on
([narrow parts sew as rows](../../design/image-to-embroidery.md#narrow-parts-sew-as-rows)).

A satin stitch longer than 7 mm lies loose, so a part whose column would sew one is filled instead, unless
[wide columns](#wide-columns) are on. A part that is filled is filled whole under the shapes that fill its holes, and they sew on it.

A letter's counter, such as the hole in an A or an O, shows the fabric or the field under it. The thread round it
ends 0.1 mm inside its edge. Straight columns keep their edges straight, and where a column bends or fans, the stitches
that crowd on the inside of the bend are shortened.

The pictures are drawn from `docs/fixtures/rules.svg`. Its 5 shapes are a blob, a letter T of a thick and a
thin stroke, a blob with 2 tails, a nose with 2 nostrils and a leaf.

**As drawn**

<!-- shot: auto-rules-drawn -->
![5 shapes as drawn, in flat colours in a row on white. From the left: a red blob 4.5 mm wide and 3 mm tall, a blue letter T with a bar 4 mm thick and a stem 1.5 mm thick, a red blob with 2 thin tails, a black oval nose with 2 gold nostrils, and a blue leaf 12 mm long with pointed tips.](../../images/generated/auto-rules-drawn.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-rules -->
![The same shapes digitized automatically. The blob sews as a small tatami fill, and so does the letter T, bar and stem. The blob with tails sews as one fill, its tails in rows with it. The nose sews as one fill with the 2 nostrils sewn on it. The leaf, a part for a satin column, sews as one fill of rows from tip to tip.](../../images/generated/auto-rules.png)
<!-- /shot -->

The T shows the rule's limit. Each of its strokes is even, but they are unlike each other, so the letter as
a whole counts as ragged and is filled. For satin on art drawn in strokes of changing thickness, turn both
**Narrow parts as rows** and **Fill uneven parts** off ([changing the choice](#changing-the-choice)), and the T
sews as 2 satin columns.

A part whose width swells and tapers is filled whole when it is 4 mm wide somewhere
(`auto_min_fill_width_mm`), such as a leaf or a petal. Its outline runs to its points, and 2 like leaves sew
alike. A narrower one, such as a ray, keeps its satin column. Where a broad shape narrows to a point, as a
crescent moon's tips do, the point stays in the shape's fill, while an even stick or string still sews as a
column over it. The `satin` choice of **Satin or fill** keeps a leaf a column, and so does the `logo` style.

A small star is filled too. Its centre line runs from one point to the point opposite, and one satin
column along that line would sew the other points as bumps on its sides. StitchCraft measures how far a
shape lies from its centre line on both sides, and fills one that lies much farther out than a column
does. A cross with square arms sews a column along each arm, and a letter V keeps its columns: its corner
lies on one side only.

Each fill sews an outline, but in the `photo` style ([the photo style sews no outline](#the-photo-style-sews-no-outline)):
a running stitch round its edge in its own thread, sewn after its rows. The outline
draws the points of a small shape, which the ends of a fill's rows leave blunt, and its stitches are
shorter where the edge bends, so that the outline of a round shape is round. It sews where the edge shows, and not along
an edge that a shape sewn later covers. To sew without outlines, turn **Outline round fills** off in the
Auto effect's dialog, or on the command line:
`stitch plan badge.svg --auto -o badge.pes --set auto_fill_outline=false`. A traced photo then sews about
a tenth fewer stitches, and leaves a few jump threads fewer to cut.

### Stitches by width

A line, a column and an area differ by their width. A shape's width at a place is the diameter of the
largest circle that fits inside it there. A stroke is a line as wide as it is drawn, and its width chooses
its stitches: one as wide as a satin column sews as a
[satin column drawn as one path](satin-column.md#drawn-as-one-path). A narrow part of an area sews as rows
by default, and with `auto_narrow_rows` off as a line or a column by its width. The
pictures are drawn from `docs/fixtures/widths.svg`, a line 0.6 mm wide, a letter C 3 mm wide and a disc
16 mm across, each traced as an area.

**As drawn**

<!-- shot: auto-widths-drawn -->
![3 shapes as drawn, in flat colours in a row on white. On the left lies a blue line 18 mm long and 0.6 mm wide. Beside it are a red letter C 16 mm tall and 3 mm wide, open to the right, and a gold disc 16 mm across.](../../images/generated/auto-widths-drawn.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-widths -->
![The same shapes digitized automatically. The line and the C, narrow enough for a running stitch and a satin column, sew as rows of a fill each, edge to edge. The disc sews as a tatami fill.](../../images/generated/auto-widths.png)
<!-- /shot -->

### Shapes in parts

A shape can be broad in one place and narrow in another, such as a letter with thin serifs or a balloon
on a string. Its broad parts are filled, and its narrow parts sew as rows with them, one fill for each
piece, or with `auto_narrow_rows` off as columns and lines that reach into the fill. The pictures are drawn from `docs/fixtures/parts.svg`, a lollipop on a stick 2.4 mm wide and a
balloon on a string 0.8 mm wide, each one area.

**As drawn**

<!-- shot: auto-parts-drawn -->
![2 shapes as drawn, side by side in flat colours on white, each one area. On the left is a red lollipop, a disc 14 mm across on a stick 2.4 mm wide. On the right is a blue balloon 12 mm wide and 15 mm tall on a string 0.8 mm wide. The stick and the string end level at the bottom.](../../images/generated/auto-parts-drawn.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-parts -->
![The same shapes digitized automatically. The lollipop's disc and the balloon sew as tatami fills. The stick and the string sew as rows, each one fill with the disc or the balloon it hangs from.](../../images/generated/auto-parts.png)
<!-- /shot -->

### Neighbours

The shapes of a traced picture meet, and sewn without `--auto` they sew badly there. Digitizing mends that
in 6 steps:

1. **The background.** The lowest shape, when it covers the whole picture with the other shapes drawn
   on it, is the background. In white, cream or light grey it is taken for paper and left out (`SC-W0906`, and
   `auto_ignore_background` to keep it). In another colour it sews ([a logo on a coloured ground](#a-logo-on-a-coloured-ground)). The `photo` style keeps it, since a photo traced in layers has
   its commonest colour under the whole picture ([a photo traced in layers](#a-photo-traced-in-layers)). What shows of it inside the picture still sews, such as a white
   disc on a badge whose colours are stacked.
   A picture's plain paper is left out too, wherever the tracer drew it ([the paper round a logo](#the-paper-round-a-logo)).
2. **Layers.** VectorCraft's Image Trace draws a picture's colours abutting, each area with a hole where
   the next one lies, or stacked, each colour whole under the colours drawn over it. Each shape sews only
   what shows of it, and a picture sews alike whichever way it was traced. A broad area with details on it,
   such as dots on a flower's middle, is filled whole. It sews first, and its details sew on top. Outlines
   and letters, no wider than a satin column (`auto_max_satin_width_mm`), keep their holes, and the shapes
   inside them sew beside them (`SC-I0908`).
3. **Thin lines.** A photo traces soft shading and the strands of fur as thin, ragged lines between
   patches. Each would sew as a running stitch that the fills beside it end their rows on. So a part
   narrower than a satin column can be, whose width varies along it, sews as part of the fill of the shape
   it shares the longest edge with (`SC-I0915`). A line of even width, as a pen draws it, sews as a
   line. Turn **Fill uneven parts** off (`auto_fill_uneven`) to keep every line, as the `logo` style does.
   `stitch plan` turns it off itself for an SVG file and for a picture that is a flat drawing.
   The `photo` style fills every shape, a thin line too, so in it no line merges and none sews as a line
   ([the photo style](#the-photo-style-fills-every-shape)).
   A line that doesn't touch another piece of its colour, such as a twig or the pale rim of a petal, is a detail
   of its own, and merged it is lost. So lines merge only while the picture keeps a share of its detail,
   **Least likeness kept when lines merge** (`auto_min_likeness`), those of the colours with the most
   pieces first, and the rest sew as lines. The default, 0.85, keeps 0.75 or more of every picture
   measured. Each line kept sews as a running stitch and can add a jump thread: the photos measured sewed 61
   to 274 more shapes as running stitches and 50 to 236 more jump threads. Lower the setting for fewer jump
   threads where the fine lines matter less, such as a photo sewn small, or set it to 0 to merge every line.
   Keeping lines changes the order the shapes sew in. The cap on thread (`auto_thick_cap_fills`) works
   in any order.
4. **Specks.** A shape or a part of one smaller than 1 mm² would sew a knot. It is merged into the shape
   it shares the longest edge with (`SC-I0905`, `auto_min_area_mm2`). Where the shape under it is nearer its
   colour, that one shows instead. One that doesn't touch another shape is
   left out, unless it is a letter's piece, such as the dot of an i or a full stop: then it sews as drawn.
   A thin letter of a small word, and a dot on a coloured ground, are kept too (`auto_keep_letters`).
   Words up to 3.4 mm high sew as lines of thread, not as fills (`auto_line_letters_mm`, `SC-I0935`).
   Small letters with a thin line of a darker shade round them sew in one thread (`auto_whole_letters`, `SC-I0936`).
   In a flat drawing the smallest of them sew without that line.
5. **Overlaps.** The thread pulls stitches in from the edges of their shape, so shapes that only meet show
   fabric between them once sewn. Each area reaches 1 mm under the shapes sewn after it that it
   touches (`SC-I0904`, `auto_overlap_mm`). An area filled whole under its details is cut away under them,
   1 mm inside their edges, so that each place sews once. A satin column sews 1 mm past a side that a
   shape sewn after it runs along. Any other edge sews 0.1 mm wider than drawn
   ([how wide a shape sews](#how-wide-a-shape-sews)). A drawing's lines sew only where they show, a line
   drawn twice sews once, and a fill lies 0.6 mm under the edge of a line on it. Turn **Clean lines** off (`auto_clean_lines`) to sew every line whole.
6. **The angle of the rows.** The rows of areas that touch lie 30 degrees or more apart, so that 2 like colours side by side are
   told apart. Letters of one colour share an angle, and small letters and thin lines keep level rows. A photo's fills are all level.
   `--set auto_turn_fills=false` sews every fill level, and an `auto_fill_angle` other than 0 sews every fill at that angle.
7. **The base layer.** One open underlay sews first under the whole design
   ([covering the fabric](#covering-the-fabric)).

The pictures are drawn from `docs/fixtures/traced-badge.svg`, a badge traced on white with its colours
abutting. Without `--auto`, the white round the badge sews too, and each colour sews up to the next with no
overlap.

**As drawn**

<!-- shot: traced-badge-drawn -->
![The traced badge as drawn, 60 mm square, in 4 flat colours that meet edge to edge. White fills the square round a red disc 50 mm across. A blue square 20 mm wide lies in the middle of the disc, and a gold disc 10 mm across in the middle of the blue square.](../../images/generated/traced-badge-drawn.png)
<!-- /shot -->

**Digitized**

<!-- shot: auto-badge -->
![The same badge digitized automatically. Its white background is left out, and each colour sews under the edges of the colours sewn on it.](../../images/generated/auto-badge.png)
<!-- /shot -->

### Covering the fabric

You can't choose the colour of the fabric a design is sewn on, and on black fabric every place the thread
leaves bare is a dark spot. So a design digitized automatically sews one base layer first, under all of
it: an open fill of stitches 3 mm long, in the thread that the picture has the most of. Its rows run across the rows of the fills on it. For a towel or a fleece, `auto_base_rows` set to `lattice` sews it in 3
directions, which holds the pile down and lays 3 times the thread. It
lies 0.4 mm inside the design's outline, so that it doesn't show beside the edge. The fills sewn on it
sew no underlay of their own (`SC-I0909`).

With the base layer and the overlap of 1 mm, the pear and the traced dogs cover the fabric inside their
outlines. Where
thin lines of fur meet, the top thread still leaves a sliver here and there, and the base layer's thread
shows in it in place of the fabric. The running dog above has none in
1,944 mm² of design, and the same dog in 6 threads has 1, of 0.26 mm². With the base layer that dog sews
2,112 stitches fewer than with an underlay under each fill, and the pear 199 fewer.

To sew without the base layer, turn `auto_base_layer` off. Each fill then sews its own underlay, and
StitchCraft says that fabric may show between shapes (`SC-I0911`). The
[settings](../reference/params/auto.md) also set the base layer's stitch length, whether it keeps the
design's holes, and, among the advanced ones, its offset. 2 more are limits that StitchCraft's own checks hold a design to, and
nothing sews differently by them: the largest sliver, 0.4 mm², and the most the top thread may leave to
the base layer, 0.5 % of the design. The reference machine hasn't sewn a base layer yet, and
[MC-8](../../plan/machine-testing.md) sews the dog on black fabric with it and without.

### How thick it sews

Shapes that overlap put thread on thread, and a needle that has to go through too much of it deflects
and shreds or breaks the thread. StitchCraft measures every design it digitizes: how many fills of thread
lie over each spot, and how many times the needle goes down in each square millimetre. One fill is what
a tatami fill lays by default. When a place of 1 mm² or more has 4 fills or more, or 15 needle points or
more, `stitch plan` warns (`SC-W0913`) and still writes the file. The warning names the thickest spot and
the shapes stacked there.

StitchCraft aims to keep every spot at 3.25 fills or less, a limit called the cap. Once the design is planned,
a last pass and then the cap take thread away at each spot above it. They take thread that other stitches
cover, first under the shapes sewn later and then where a shape lays its stitches twice over the same
place. They take only the stitches of the shapes they digitized. Below 4 fills they leave a satin column's top
stitches and the rows under its edge. A column keeps its edge and its angle. What shows keeps its
colour, and no jump thread or thread change is added. `SC-I1119` says what they took and what is left above
the cap, which is mostly where 2 satin columns meet over a fill.

Above 4 fills, the warning's limit (`auto_thick_warn_fills`), a spot is too thick to sew well. There the last
pass and the cap take the rows under a column's edge too, and what is still above 4 fills then loses a
column's top stitches, one at a time, those that change the column least, until the spot is at 4 fills. The
warning comes only where a place of 1 mm² has 4 fills or more. The advanced setting `auto_thick_cap_fills`
moves the cap.

A photo that still sews above 4 fills is planned again in the `photo` style, first in other orders. If none helps,
the shapes near the thick spots reach less far under each other, and `SC-I0904` says so
([how](../../design/image-to-embroidery.md#a-photos-turns-ordered-whole)).

<!-- shot: auto-dog-thickness -->
![How thick the traced running dog sews, as a heat map on white. Most of the dog is grey, under 2 fills of thread. Yellow bands, 2 fills or more, run along the edges where 2 patches overlap, and wider where several small patches meet, on its chest, its face and its legs. No spot is orange, 4 fills, or red, 6 fills or more.](../../images/generated/auto-dog-thickness.png)
<!-- /shot -->

`stitch preview dog.pes --style thickness -o thick.png` draws this picture of any machine file. Grey is
thread under 2 fills, yellow is 2 or more, orange 4 or more and red 6 or more. On the dog above nothing is
orange: its thickest spot has 3.8 fills.

The limits are starting values for a 75/11 needle and 40-weight polyester thread. They come from the
public advice of machine and software makers, who disagree. The reference machine hasn't sewn a design
to confirm them yet. Until [MC-8](../../plan/machine-testing.md) has, sew a test piece of the
thickest part before a whole design, slowly, and listen for the needle thumping. The
[settings](../reference/params/auto.md) `auto_thick_warn_fills` and the 3 beside it move the limits.

### Sewing order

The shapes sew in an order StitchCraft chooses. 6 rules decide it, each where the rules before it leave a
choice:

1. Of 2 shapes that overlap, the lower sews first, as drawn.
2. A running line sews after a fill it borders where that costs no thread change, and covers its edge.
   Elsewhere it sews with its thread, before the fill, and the fill's rows end on it.
3. The thread changes as seldom as rule 1 allows. On a machine with one needle, each change is a rethread
   by hand, so a design of 6 threads is threaded 6 times wherever its shapes allow it. Each thread sews
   every shape it can before the next thread starts, and StitchCraft searches for the row of threads with
   the fewest changes. The base layer sews first, in the thread that row starts with.
4. A satin column sews after a fill or a part's running line it borders where that costs no thread change.
   Where it sews first, it reaches 1 mm under the fill.
5. A detail, such as an eye or a mark on a patch, sews after the larger shapes round it where that costs
   no thread change, so that no fill's rows lie over it. Any shape whose neighbours close in on it and
   are larger counts as one. StitchCraft finds it by its outline and its neighbours alone, not by what
   the picture shows.
   The rule is off by default. It costs no thread change, but on traced photos it leaves 1 to 7 more
   jump threads to cut by hand and shows no more of the picture. Turn it on with
   `--set auto_details_last=true` when no fill's rows may lie over the edge of an eye or a mark, as on a
   logo or a drawing with small marks on large patches. The cap on thread still applies.
   `--set auto_details_first=true` does the opposite. Eyes and marks sew before the area round them, which
   covers the threads between them. Small letters and thin lines stay on top. `stitch plan` tries both orders
   on a picture and says `SC-I0934` when it took this one.
6. Of the shapes a thread may sew, the nearest sews next.

A thread comes back only where a shade is drawn both under and over another, as a roof drawn over a
chimney's outline that is drawn over the chimney: `SC-W0925` names the shapes, so that you can change the
drawing. Traced from a photo in 6 threads, a dog is threaded 6 times, and in 9 threads 9 times. A dark line
of fur then sews with the dark fill under the light fill it borders, and the light fill's rows end on it and
cover up to half of its thread on that side: `SC-I0926` counts those lines and names the ones to look at.
On a machine with several needles that changes thread by itself, `--set auto_thread_once=false` sews every
line after the fills beside it, as before M13.63. A thread is then threaded again where that needs it. `stitch plan`
says how often the machine is threaded, and `SC-I0907` compares the order with paint order.

Thickness comes first. When the order that threads each thread once leaves a spot thicker than the warning's
limit, 4 fills by default, and sewing each line after the fills beside it keeps the design at the limit or
under it, the design sews that way: `SC-W0927` says how many more times its threads are threaded.

### Jump threads

Between 2 shapes of one thread that don't touch, the needle jumps. A machine with one needle, such as the
reference machine, leaves the thread of a jump for you to cut. Where shapes sewn later cover a
way from one shape to the next, StitchCraft sews a run along it instead: stitches 2.5 mm long at most,
0.4 mm or more inside what covers them, which you won't see once those shapes are sewn. The run goes round
a place where it would show, as long as that is no farther than twice the jump and 10 mm. A run under the
outline that follows a fill, in the fill's own thread, lies where the outline will.

What is left are the jumps that nothing sewn later covers:

- the jumps of the thread that sews last
- a jump across a shape sewn earlier, or across bare fabric
- a jump whose end lies more than 0.8 mm from the nearest place that a later shape covers
- the jumps between shapes with settings of their own, which sew as you set them

The traced pear keeps its 2 jumps to the stem, over the background, which sews nothing.

A move of 1 mm or less from one shape to the next is sewn as a stitch. A longer move, up to 3 mm, is sewn
only where it lies on the stitches of the shape before it or the shape after it, within 0.3 mm. Anywhere
else its thread would lie on bare fabric or on another colour. There it is a jump, or a run under a later
shape. A jump thread can be cut, and a stitch across another colour can't be taken out. So a design leaves
a few more jump threads to cut: a traced photo about 12 more. A stitch that does stay and would show on another colour for 1 mm or more
becomes a run if a way is covered. The runs are always on. `SC-I0914` says when a design needs more work than the budget
allows to look for them, and then sews with its jumps.

**Fewer on a photo.** The `photo` style orders the shapes of each thread together, so that the needle goes round
them with less thread between. On 73 traced photos that left 4 in 10 fewer loose threads to cut. Runs
under later shapes are found while the order is chosen. `--set auto_tour=false` sews the nearest shape next, as
the other styles do ([why](../../design/image-to-embroidery.md#a-photos-turns-ordered-whole)).

<!-- shot: auto-photo-order -->
**the nearest shape next, as before**

![46 navy pebbles scattered on sand, with 3 rust-red leaves over some of the ways between them, as they sew. Navy threads join the pebbles. With the nearest shape next, long threads cross the picture from the pebbles left for last, and 2 run over others. Ordered together, the threads go round from each pebble to one beside it, and the long ones are gone. 2 red threads between the leaves are the same in both., the nearest shape next, as before](../../images/generated/auto-photo-order-1.png)

**each thread's shapes ordered together, the photo style**

![46 navy pebbles scattered on sand, with 3 rust-red leaves over some of the ways between them, as they sew. Navy threads join the pebbles. With the nearest shape next, long threads cross the picture from the pebbles left for last, and 2 run over others. Ordered together, the threads go round from each pebble to one beside it, and the long ones are gone. 2 red threads between the leaves are the same in both., each thread's shapes ordered together, the photo style](../../images/generated/auto-photo-order-2.png)
<!-- /shot -->

**A stop before the longest.** Many entry-level machines cut the thread when it changes, but at no jump. For
such a machine StitchCraft puts a stop in the same thread before the longest jump threads left: up to 3, each
before a jump that would leave 10 mm of thread or more on top of the design. The machine cuts the thread there
and waits. Keep the thread, press the start button, and it sews on. `SC-I0931` lists the stops.

<!-- shot: auto-jump-stops -->
| no stops, as before | a stop before the longest jumps, the default |
|:-:|:-:|
| ![A red disc with a navy square on each side and 2 small navy squares under it, as they sew on a machine that cuts no jump. Without stops, navy threads run on top of the design from square to square, one of them across the disc. With the stops, the default, the long threads are gone. The short one between the 2 small squares is left to cut., no stops, as before](../../images/generated/auto-jump-stops-1.png) | ![A red disc with a navy square on each side and 2 small navy squares under it, as they sew on a machine that cuts no jump. Without stops, navy threads run on top of the design from square to square, one of them across the disc. With the stops, the default, the long threads are gone. The short one between the 2 small squares is left to cut., a stop before the longest jumps, the default](../../images/generated/auto-jump-stops-2.png) |
<!-- /shot -->

The machine's screen shows each stop as one more step in the same colour. If the machine, or a program the
file passes through, is set to merge steps of one colour, the stop is lost and the jump thread is left for
you to cut, as before. The stops aren't made for a machine that trims jumps by itself, or where the file asks.

Set [`auto_stops`](../reference/params/auto.md#auto_stops) to 0 for none, or higher for more, and
[`auto_stop_jump_mm`](../reference/params/auto.md#auto_stop_jump_mm) for the shortest jump thread that gets
one. On the command line: `--set auto_stops=0`.

Some machines cut a jump thread by themselves when it is longer than a length you set. With the profile of such a machine,
the letters of a word in a picture end and start far enough apart for the machine to cut the thread between them. Turn on the
machine's trimming of jump stitches, and set its length to the one that `SC-I0939` names, 5 mm on most machines. Letters lower than
4 mm stay joined by a thread at their foot. A machine that cuts no jump, such as the PE800, joins all letters so.

### Corners of a line

A line sewn as a satin column has its corners mitred. The stitches lie square to each side of the corner and get
shorter into it, as the 2 sides of a picture frame meet. The line is one column all the way round. A corner costs no jump
and no tie.

<!-- shot: auto-line-corners -->
| in a fan, as before | mitred, the default |
|:-:|:-:|
| ![The outline of a navy flag with sharp corners and a red arrow with a round one, lines 3 mm wide. In a fan the stitches lean along the sides, crowd inside each corner and lie open outside it. Mitred, the default, they lie square to each side up to the line that divides the corner, and get shorter into it., in a fan, as before](../../images/generated/auto-line-corners-1.png) | ![The outline of a navy flag with sharp corners and a red arrow with a round one, lines 3 mm wide. In a fan the stitches lean along the sides, crowd inside each corner and lie open outside it. Mitred, the default, they lie square to each side up to the line that divides the corner, and get shorter into it., mitred, the default](../../images/generated/auto-line-corners-2.png) |
<!-- /shot -->

A corner is a place where the line turns by 29° or more. Its outside is as the stroke draws it, sharp, round or cut
flat. The tip of a sharp one sews as a small fan that closes its edge. A corner so sharp that the stroke's miter limit cuts it
flat ends in a short point.

Where the line bends, its outside is as closed as its straight parts. On the inside, where the stitches crowd, every
second one stops short. Over a fill, where the thread of both adds up, the outside opens a little, to 0.46 mm between
stitches.

The column of a closed line, such as a patch's border, stops 0.3 mm short of where it started. Its last stitches
then don't lie on its first.

A line with sides too short for its width can't be mitred. Its corners sew in a fan, and `SC-W0219` says so. Draw it narrower
to get the corners back. To sew every line in a fan, turn
[`auto_mitred_corners`](../reference/params/auto.md#auto_mitred_corners) off: `--set auto_mitred_corners=false`.

### Settings by width

Each satin column digitizing makes has the underlay of its width. A shape's column has 0.4 mm of pull
compensation, and a line's column a tenth of its width on each side, from 0.1 mm up to 0.4 mm:

| Column width | Underlay |
|---|---|
| Below 2 mm | Centre walk |
| 2 to 4 mm | Contour |
| Above 4 mm | Contour and zigzag |

Fills keep a tatami fill's defaults, but sew no underlay of their own on the base layer, and turn from row to row in a stitch at the outline. These are starting values, which the next
sew-out at the machine checkpoint confirms or changes.

### Text

A text that is still text in the drawing sews as lettering in an embroidery font, whose letters were
digitized one by one for the needle. An SVG file's text is such a text, and so is point type in a
VectorCraft document. The word stands where the drawing has it, on its baseline and about as tall, in the
text's colour.

Its letters are not those of the drawing's typeface. StitchCraft doesn't look up the typeface of a text in a
drawing yet. The text comes out in the embroidery font's letters, which are light and upright in Ink/Stitch Small
Font. A bold text sews in Barstitch Bold, whose strokes are half again as wide, when its font size is 51
points (17.9 mm) or more. A smaller bold text sews in Small Font, and the report says from what size it
would sew bold. Small Font's letters are wider than most typefaces', so a line at the text's height would often run past
the shape it is drawn on. StitchCraft keeps each line to the length the text most likely had in the
drawing: half the font size for each character, or the length an SVG file states with `textLength`. It
closes the letters up a little, then sews the line smaller. The report says for each text which font was
used, how tall it sewed and why, and how long its longest line is (`SC-I1116`):

```sh
STITCHCRAFT_FONTS=~/embroidery-fonts stitch plan badge.svg --auto -o badge.pes
```

`stitch` finds the font in the folder `STITCHCRAFT_FONTS` names, and VectorCraft's exporters have Small
Font built in. Without a font the text is left out, and `SC-W1111` says so.

- **To keep the typeface's look**, make paths of the text in the drawing program, with Path › Object to Path
  in Inkscape or Type › Create Outlines in VectorCraft. The letters then sew as shapes.
- **To sew a text in a font file** without a drawing, use `stitch lettering`
  ([set text in a font file](../how-to/letter-in-a-font-file.md)).
- **To choose the embroidery font and its size** in VectorCraft, give the text StitchCraft's Lettering
  effect ([letter in VectorCraft](../how-to/letter-in-vectorcraft.md)).
- **To sew the design without the text**, hide or delete the text in the drawing.

Small Font sews letters from 3.6 to 15.2 mm tall, which is text from about 15 to 61 points. Smaller and
larger text sews at the nearest of those heights, and `SC-W1106` says so. A line that is still too long
at 3.6 mm sews at 3.6 mm, and `SC-W1117` says by how much it is longer than the text's place. Text on a path, vertical text and
VectorCraft's area type are left out with a warning.

### Smoothed outlines

A traced outline wobbles by less than a thread is wide. The wobble can't show in thread, but it sews short
stitches along the edge, and a ragged edge where 2 colours meet. **Smooth outlines** (`auto_smooth_mm`)
smooths each automatic area's outline before anything is digitized, with no point moved farther than the
setting:

```sh
stitch plan photo.jpg -o photo.pes --set auto_smooth_mm=0.2
```

Corners stay where they are. Where 2 areas meet, their shared edge is smoothed once, so no gap opens
between them. StitchCraft leaves an outline as drawn when its area would change by more than a tenth. A shape with settings is never
smoothed. The report says how many outlines were smoothed (`SC-I0921`).

It is off by default, for traced pictures and documents alike, and no dialog shows it. Smoothing changes
which parts of a shape sew as satin columns, and not every change is better: the traced dogs sew a quarter
of their shapes by another rule at 0.2 mm, with a few more stitches astray and more area at 3 fills. Try
it on a traced photo, whose outlines wobble most. At 0.2 mm, half a thread, the test photos sewed a fifth
fewer stitches under 0.5 mm and planned in about half the time. On flat art or a traced drawing it changes
little. On a picture with many thin traced lines it can merge some of them into their neighbours.
[Image to embroidery](../../design/image-to-embroidery.md#the-builds-numbers) gives the numbers for each
test picture.

### Wide columns

A border, a ring or a bar between 7 and 10 mm wide is filled by default. **Widest split satin column**
(`auto_max_split_satin_width_mm`) sews such a part as one satin column instead, its stitches split into
pieces no longer than 7 mm. An area needs `auto_narrow_rows` off too. A line drawn that wide doesn't:

```sh
stitch plan border.svg --auto -o border.pes --set auto_max_split_satin_width_mm=10 --set auto_narrow_rows=false
```

A part sews so when it is wider than a satin column somewhere and no wider than the setting anywhere. It
also has to be a good column, with one centre line along which its width varies little, whose stitches
don't crowd on one edge. A line drawn that wide sews so too. An L, a T, a fork or a wedge that widens from 7 to 10 mm
stays a fill. The splits fall at random places along each stitch, so that their needle holes don't sew a
seam down the middle of the column. On a shape that sets `split_method` or `max_stitch_length_mm` itself, its value is used.

Use it where a wide border should shine as satin does, for a frame round a patch or a band of colour in a
logo. It has a cost. A split column sews about half as much thread again as the fill it replaces, and it
sews thicker where a ring closes over its first stitches. It is off by default, its default the widest
satin column, at which no part is wide, and no style turns it on. The trade sews split satin up to about 10
mm wide. The setting goes up to 12 mm, and wider columns sew thicker still. The machine checkpoint MC-8 sews
bars and rings 6, 8 and 10 mm wide both ways before the default can change. The traced pictures and the
designs in the repository sew the same with it on: their parts that wide are blobs, branch, or crowd.

### How wide a shape sews

Every edge that shows sews 0.1 mm past where it is drawn, whether rows, a satin column or a line sews it. That makes up
for what the fabric pulls in. **Extra width** (`auto_extra_width_mm`) sets how far. Set more for a soft or stretchy fabric that pulls
in more, and 0 to have the thread end on the drawn edge:

```sh
stitch plan logo.svg --auto -o logo.pes --set auto_extra_width_mm=0.2
```

The word and the rings below are sewn as drawn plus 0.1 mm. [Image to embroidery](../../design/image-to-embroidery.md#the-sewn-edge)
shows them as they sewed before and gives the numbers.

<!-- shot: auto-thread-ends -->
![The same rings and letters with the rule. The rings are slimmer, and even bands of cloth as wide as they are lie between them. The hole of the smallest is round. The letters stand apart, and a line of thread runs round the edge of the O.](../../images/generated/auto-thread-ends.png)
<!-- /shot -->

Letters of a picture up to 4.2 mm high sew 0.1 mm wider still on each side, since their strokes are about one thread wide. A photo sews
0.2 mm past the edges of its patches. The setting was `auto_pull_compensation_mm` before, and a document that
sets that sews with the extra width it comes to.

### Less overlap under a column

Where a narrow part of a shape sews as a satin column over the edge of a fill, the fill lies 1 mm under the
column, its whole overlap. A narrow column then lies wholly on the fill, and the spot sews thick.
**Overlap under a column** (`auto_column_overlap_mm`) keeps less of the fill there:

```sh
stitch plan photo.jpg -o photo.pes --set auto_column_overlap_mm=0.4
```

It changes only the fills under such columns, wide columns with split stitches among them. A fill under another fill, under a running line, or under a
satin column you drew as a stroke or as lettering keeps its overlap. Left empty, the setting is the overlap.
The exception is a border that touches another one, as on a patch with 2 of them. There the fill keeps 0.4 mm,
or their corners sew too thick. To have the whole overlap there too, set 1.

It is empty by default until a sew-out shows how little is enough, and no dialog shows it. A column's thread
pulls in by up to about 0.4 mm, so with less than that fabric may show between the fill and
the column. At 0.4 mm the test pictures sewed less area at 3 fills of thread or more, most of all a traced
patch whose letters are columns on a field. Sew a small piece first, and look along each column's inner edge
for fabric showing between it and the fill, and for a ridge where the two lie on each other.
[Image to embroidery](../../design/image-to-embroidery.md#less-overlap-under-a-parts-column) gives the
numbers.

### Where satin columns meet

Where 2 satin columns that digitizing made lie side by side, the one sewn first lies a little way under
the other, 0.4 mm, so that no fabric shows along the join. **Reach under a column**
(`auto_column_reach_mm`) sets how far:

```sh
stitch plan logo.svg --auto -o logo.pes --set auto_column_reach_mm=1
```

1 mm, the whole overlap, sews as StitchCraft did before M13.57: 1.4 mm of 2 columns' stitches then lie on
each other along every join, and designs with many columns, under `--style logo` most of all, sewed their
thickest spots there. Along a fill, or along any other shape sewn after it, a column still lies the whole
overlap under it. A value above the overlap reads as the overlap, and no dialog shows the setting.

<!-- shot: auto-column-reach -->
| 0.4 mm, the default | 1 mm, as before |
|:-:|:-:|
| ![How thick the bars and rings of joins.svg sew, as heat maps on white. 3 pairs of red and blue bars 2 to 4 mm wide stand side by side. A red ring 3 mm wide lies round a blue one. Grey is under 2 fills of thread, and yellow 2 fills or more. At 0.4 mm, the default, the yellow line along each join between 2 columns is narrow. At 1 mm, as before, it is wider, where the column sewn first lies 1 mm under the other., 0.4 mm, the default](../../images/generated/auto-column-reach-1.png) | ![How thick the bars and rings of joins.svg sew, as heat maps on white. 3 pairs of red and blue bars 2 to 4 mm wide stand side by side. A red ring 3 mm wide lies round a blue one. Grey is under 2 fills of thread, and yellow 2 fills or more. At 0.4 mm, the default, the yellow line along each join between 2 columns is narrow. At 1 mm, as before, it is wider, where the column sewn first lies 1 mm under the other., 1 mm, as before](../../images/generated/auto-column-reach-2.png) |
<!-- /shot -->

The bars and rings of `docs/fixtures/joins.svg`, sewn at the default and at 1 mm, show it in the thickness
style: the band along each join is narrower at the default. Only a sew-out shows whether 0.4 mm is enough
on your fabric. Sew a small piece first, and look along each join for fabric between the columns, on curves
most of all. If it shows, set `auto_column_reach_mm` to 0.6 mm or more.
[Image to embroidery](../../design/image-to-embroidery.md#columns-stacked-on-columns) gives the numbers.

### Smooth satin edges

A satin column's stitches run from edge to edge, and on the inside of a curve they keep their spacing: the
outside opens up to 0.5 mm, where a straight column's stitches lie 0.4 mm apart. Its inside edge sews as one
row. A stitch ends short of the edge where the spot would otherwise sew more than 4 fills of thread,
where a column fans into a corner over other shapes. There the plan pulls the crowded ends in, a quarter
of the column and then half, and the report says how many (`SC-I1119`).

**Short stitches** (`auto_short_stitches`) says how much of this is done. Its default, `knots`, also thins a
column below 4 fills, down to the
cap of 3.25. There the plan pulls in only the ends of a tight turn and ends that a shape sewn later
covers, each by a quarter of the column. A tight turn is where the ends on the inside lie closer than half
the column's spacing, 0.2 mm, or 0.16 mm on a line: a column 5 mm wide turning by 60° sews 3.1 fills there, where it sews 3.8
with `above_limit`, which pulls ends in only above 4 fills. On a gentle curve the plan moves no end in. Above 4
fills `knots` also goes on past a spot it can't thin, such as one of shapes sewn by their own settings, and
thins the others.

The third choice, `crowded`, gives the look from before M13.58:

```sh
stitch plan drawing.svg --auto -o drawing.pes --set auto_short_stitches=crowded
```

With `crowded` every column keeps its spacing on the outside, and every end closer than 0.35 mm to the one
before it on its edge moves in by a quarter of the column. The next such end moves in by half. A column sews a little less
thread at the inside of its curves so, and its inside edge shows a second row of short ends. A shape that
sets `short_stitch_distance_mm` or `short_stitch_inset` sews by those settings either way, and so does one
that sets `bend_open_percent`, the satin column's setting for how far the outside opens.

The cost of the default is on the outside of a tight curve. Its stitches lie up to 0.5 mm apart, and
on a thin fabric a thread-thin gap can show between them. Sew the test piece of the next machine
checkpoint both ways before you change the setting on a whole design.

### Changing the choice

Each shape says which rule chose its stitches, with the numbers that decided it (`SC-I0912`, in the report
of `stitch plan --report`). The settings that change the choice come in 3 tiers:

- **For a shape**, **Stitch** (`auto_stitch`) names its stitch: a running stitch, satin columns or a tatami
  fill. A part that can't sew so goes by the rules.
- **For a design**, **Satin or fill** (`auto_prefer`) leans the rules towards satin columns or towards
  fills, **Fill uneven parts** (`auto_fill_uneven`) turns the filling of ragged patches off, **Fill
  angle** (`auto_fill_angle`) gives every fill's rows one angle, and **Outline round fills** (`auto_fill_outline`)
  turns the outlines off. In VectorCraft, apply StitchCraft's Auto effect to
  the layer or the group, and set them in its dialog.
- **Advanced**, each rule's bound is a setting too, such as the least slenderness of a column, and so is
  the base layer's offset (`auto_base_offset_mm`). No dialog shows these. On the command line, `--set` sets one on every shape digitized automatically:
  `stitch plan photo.jpg -o photo.pes --set auto_min_slenderness=4`.

A style is a named set of these settings. `stitch plan --style logo` suits flat art drawn in strokes: it
merges no thin line and fills no uneven part whole. With `--set auto_narrow_rows=false` its strokes sew as satin. `--style photo` suits a traced
photo. It fills every shape. It also sews a white or light grey lowest shape, which the defaults leave out as paper. `--style patch` suits
[a photo of a sewn patch](../how-to/sew-a-photo.md#a-photo-of-a-patch): it has the logo style's settings, and reads which threads the patch was sewn in first. The
[rules' reference](../reference/auto-rules.md) lists what each style sets, and every setting with its tier.

Which style a design needs is your choice. `stitch plan` gives a picture that it takes for a photo
[the photo style](../how-to/sew-a-photo.md#without-the-photo-style) by itself, and guesses for nothing else. Flat art, lettering and ink
drawings keep their lines and columns in the `logo` style, and lose detail in the `photo` style. A traced
photo sews thin in the `photo` style, and thicker in the `logo` style. A picture of both kinds, such as a label on a photo, wants each style in a part of it. Give that
part its own settings in VectorCraft, or hold its lines with a mark (`--keep`).

When the other style would sew the design otherwise, planning says so once
([`SC-I0923`](../reference/diagnostics.md#sc-i0923)). It counts the thin lines merged or kept and the
parts filled or sewn as satin columns that the other style would sew another way, and names that style.
The notice doesn't change what sews, and it doesn't say which style is right: plan the design in the other
style and compare the previews. A design that both styles sew alike doesn't get it.

### Settings

Each rule goes by the settings of the shape it digitizes, and a shape that sets none takes the defaults,
as every shape does with `--auto`. VectorCraft's Auto effect sets them, and the
[reference](../reference/params/auto.md) gives each one's range and default. The narrowest satin column
is the design's `min_satin_stroke_width_mm`, and the underlay of a column's width is no setting.
