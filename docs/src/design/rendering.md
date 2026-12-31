# Rendering previews

<!-- implements: crates/stitchcraft-render/src/**, apps/stitchcraft-cli/src/commands/preview.rs -->

`stitchcraft-render` draws a stitch plan as a PNG image: for `stitch preview`, for the images in these
docs, and for conformance diffs. Two promises shape it:

- **What is shown is what sews** (`REQ-RND-001`). Machine files store positions rounded to 0.1 mm, so
  a preview drawn from the unrounded plan shows stitches that "move" once the file is saved.
  StitchCraft rounds every position with the writers' own function (`Point::to_tenths`) before drawing
  anything.
- **The same bytes everywhere** (`REQ-RND-002`). A preview is a pure function of the plan and the
  settings, so documentation images can be compared byte for byte on every pull request.

`stitch plan --preview` draws the machine file it wrote, read back as `stitch preview` reads it, in the
design's colours (`REQ-CLI-008`). Each colour block is drawn in its own thread, those of an element sewn in
several threads among them (`REQ-THREAD-003`).

**What cuts the thread is the machine's.** A preview is drawn for a machine, whose profile says how it
trims (`TrimSupport`): `stitch plan --preview` for the profile it planned for, `stitch preview` for
`--profile` or the reference machine, a test sheet's picture for its hoop. A thread change cuts, and so
does a stop, which PES and DST write as a thread change. A trim cuts only on a machine that obeys the
format's trim command, and a machine that cuts long jumps by itself cuts where the next hole lies farther
from the last than its setting. The reference PE800 obeys no trim command: at machine checkpoint MC-1 it
cut the thread between colours, and at no jump between places sewn in one colour, trim-flagged or not.
Its previews draw a jump thread where a plan or a file has a trim, and PES flags every jump as one
(`REQ-FMT-010`), so they draw the jump threads the operator cuts by hand.

<!-- shot: inspect-patch -->
| the stitches as read | how thick they sew |
|:-:|:-:|
| ![The patch of the conformance suite, read back from its PES file. As read, it sews a red rectangle, a blue band, a green wave line and 2 gold squares joined by a jump thread. As a heat map, most of it is grey, under 2 fills of thread. A yellow diagonal, 2 fills or more, crosses the left gold square, and yellow specks mark the lock stitches. No spot is orange, 4 fills., the stitches as read](../images/generated/inspect-patch-1.png) | ![The patch of the conformance suite, read back from its PES file. As read, it sews a red rectangle, a blue band, a green wave line and 2 gold squares joined by a jump thread. As a heat map, most of it is grey, under 2 fills of thread. A yellow diagonal, 2 fills or more, crosses the left gold square, and yellow specks mark the lock stitches. No spot is orange, 4 fills., how thick they sew](../images/generated/inspect-patch-2.png) |
<!-- /shot -->

## Two steps: scene, then pixels

```text
StitchPlan ──Scene::of──▶ Scene (machine units, plain data) ──Scene::render──▶ PNG
```

The **scene** is what the fabric will show, on the 0.1 mm grid. Tests compare scenes, which says *what*
differs; only the golden files compare pixels.

| Scene item | Meaning |
|---|---|
| Hole | A place where the needle goes down, in sewing order, with the thread's colour |
| Arrival `Sewn` | A stitch laid from the previous hole (`StitchPlan::sewn_stitches`, the single definition of "sewing") |
| Arrival `Loose` | The frame moved without sewing and the thread was not cut: a jump thread that lies loose until cut by hand |
| Arrival `Cut` | The thread was cut since the previous hole (a thread change, a stop, or a trim the machine makes), or this is the first hole |
| Mark `Trim`, `Stop` | Where the needle is when the machine cuts, or pauses and cuts |

Jumps are not in the scene. The thread runs straight from hole to hole however the frame travelled, so a
place where a jump paused changes nothing on the fabric, and machine files split long jumps into pieces
anyway. Marks describe what the machine does, not how a file spells it, in the same way as the round-trip
oracle (`stitchcraft_testkit::equivalence`): two trims in a row cut once, the order of commands at one
spot does not matter, and a trim after the last hole cuts nothing that stays. So marks are a sorted set
and trailing trims are left out. The test for `REQ-RND-001` relies on this: for every test sheet and for
random plans, on a machine that obeys the trim command, the scene of a plan with a trim before every jump
equals the scene of its PES file read back. The only differences allowed are the ones PES cannot record:
palette colours instead of chosen colours, and no stitch roles. On the reference machine, a test sheet's
PES file shows the jump threads its plan does.

## Styles

| | Realistic | Simple |
|---|---|---|
| Purpose | The finished embroidery | Checking a design |
| Background | Unbleached cotton `#f4efe6`, or the fabric colour the settings name (`Settings::on`, `REQ-RND-003`) | White, or that colour |
| Stitch | Thread 0.4 mm wide (40 wt): dark edge, body, light crest, round ends | Thin line in the thread's colour |
| Needle hole | (the stitch ends show it) | Dot |
| Loose jump thread | Thinner thread, on top of what is under it | Dashed, thread colour |
| Travel after a cut | Nothing | Dashed, grey |
| Lock stitch | (like any stitch) | Orange ring |
| Trim, stop | Nothing | Red cross, blue square |

A third style, `thickness`, draws no stitch. It colours each pixel by how many fills of thread lie over
the spot under it, measured on the scene's stitches (`REQ-RND-004`,
[how thick a design sews](image-to-embroidery.md#how-thick-a-design-sews)). The picture has the size of
the other 2 at the same scale.

With a key (`Settings::keyed`, `REQ-RND-006`), the thickness picture gets a strip 9 mm high under it: a
bar from margin to margin of 4 boxes in the steps' colours, and under each border between 2 boxes the
number of fills where the next step starts. The key takes its colours from the style's own fills, and its
numbers from the limits the style measures against (`stitchcraft_plan::thickness`). It can't disagree
with the picture. The repository doesn't keep a font, so the figures are drawn as up to 7 straight bars each, as a
calculator shows them (`key.rs`). Only the thickness style has a key: the other styles have no steps.

A scene can also carry guides (`Scene::guides`, `REQ-RND-005`), lines of the design that aren't sewn,
such as a ripple stitch's guide line or a satin column's rails. They are drawn first, in every style, 0.1 mm
wide (at least a pixel) in grey `#a6a6a6`. The stitches lie on them, and the image grows to hold them. A
plan doesn't know its design's lines, so a scene of a plan has none: the docs shots add them
([docs pipeline](docs-pipeline.md#images-six-kinds-each-reproducible)).

Everything is drawn in sewing order, so later stitches lie on earlier ones as they do on the fabric. The
realistic style draws loose jump threads because they *are* on the fabric when the hoop comes off the
machine; a design whose machine trims shows its cuts, which is what test sheet TS-02 is about.

## Size and scale

The scale is in pixels per millimetre (default 8, about 200 dpi; 0.1 to 50), so a design looks the same
at every scale, only sharper. The image is the design's extent plus a 2 mm margin on each side. Images
are at most 4,096 pixels on a side (64 MiB of pixels); a larger request is refused with `SC-E0005`, whose
message gives the largest scale that fits. Drawing charges the caller's work budget: one unit per element
plus one per pixel of its length, so `SC-E0004` stops a pathological request instead of a long wait.

### A part of a design

`Scene::framed` draws a box of the design instead of all of it (`REQ-RND-007`), with the same margin round it. The scene
keeps every hole. The canvas cuts a stitch that crosses the edge. The picture shows the same there as the whole
design's. `stitch objects --region` uses it, and a docs shot with `region`.

## The playback

A finished picture doesn't show the order. `Playback::of` lists the scene's holes in the order they sew, each with its arrival
(`REQ-RND-008`). It also lists the threads the machine is given and the hole each starts at. A thread that sews nothing is left out. So the
playback shows what the picture shows, with the same cuts and loose threads for the same machine.

`Playback::page` writes it as one HTML file, with the design as numbers and a script that draws them on a canvas. The page doesn't load
other files, and its content security policy blocks every connection. A design's name and its threads' names come from files that others made, so they
are escaped for the place they stand in. `Playback::json` gives the same numbers without the page.

| Who asks | How |
|---|---|
| A person at a command line | `stitch preview FILE -o OUT.html` (`REQ-CLI-073`) |
| An agent | the tool `preview`, which is that command. The answer has the picture of the file |
| A person in the simple app | **Watch it sew**, which draws the numbers of `stitch preview -o FILE.json` in the app's window |
| A person in VectorCraft | the exporter `<ns>.playback` (`REQ-VC-045`) |

**On paper** the page is a worksheet (`REQ-RND-010`). The browser makes it when the page is printed, from the same numbers. The design is drawn at its
real size with lines through the hoop's centre, where the machine starts. Those lines reach out of the design, since a person marks the cloth beside
the paper. A browser can shrink a page to its margins, and a page can't ask whether it does. So it has a line of 5 cm to measure. Sheets hold what
A4 and US letter both have room for. The stitches are printed flat, because fine rows of edges come out as dark bands.

The time and each thread's length come from the plan ([how](data-model.md#sewing-time-and-thread-length)), and the page says "about".

`playback::sewn_until` cuts a design after one of its stitches (`REQ-RND-009`), for `--until` and for the docs, where nothing plays. A stop
or a trim after the last of them is still to come, and is left out.

**Decided against:** a video or an animated picture. It is far larger than the numbers, can't stop at a stitch and needs an encoder. A PDF for the print, which would be a second
file and a second writer. A browser saves the page as a PDF.

## Determinism

| Risk | Answer |
|---|---|
| SIMD code paths giving different rounding | tiny-skia is built without its `simd` feature: the same scalar pipeline on every CPU |
| Platform trigonometry | Only lines and circles are drawn; tiny-skia flattens circles and round caps (conics) with arithmetic and square roots, never reaching its cubic root-finding or rotations; `f32::sin` & co. are disallowed in `clippy.toml` |
| Coordinates | Grid positions are integers below 2^24, converted to `f32` exactly |
| PNG encoding | png with miniz_oxide: pure Rust, no timestamps, versions pinned by `Cargo.lock` |

The golden PNG files in `conformance/golden/render/` are compared by `cargo test` on Linux, macOS and
Windows. Like every golden file, they change only on purpose: re-bless with `STITCHCRAFT_BLESS=1 cargo
test -p stitchcraft-render --test preview` in a pull request labelled `golden-change` that says why in
`CHANGELOG.md`.

## Later

- The hoop and the comfort zone drawn around the design, from a machine profile.
- Thread direction and sheen for fills and satins. The density map is drawn: it is the `thickness` style.
- Inside VectorCraft the plug-in returns stitch geometry and VectorCraft draws it on its own canvas;
  this renderer is for files, the command line and the docs.
