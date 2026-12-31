# Install StitchCraft

There is no download yet. Build the `stitch` command and the [VectorCraft plug-ins](#the-vectorcraft-plug-ins) from their
source on Linux, macOS or Windows. To try StitchCraft first, open the [browser demo](../browser-demo.md): there is nothing to install.

You need the `stitch` command for every tutorial. The [plug-ins](#the-vectorcraft-plug-ins) and
[VectorCraft's command line](#vectorcrafts-command-line) are for some of them, and each page says so.

## Build it

Install Rust with [rustup](https://rustup.rs/), then get the source and build it:

```sh
git clone https://github.com/KaboomFox/stitchcraft
cd stitchcraft
cargo install --locked --path apps/stitchcraft-cli
```

The repository names the Rust version it is built with, and rustup fetches that version the first time.
cargo puts `stitch` in its `bin` folder, which rustup adds to your `PATH`.

## Check it

```sh
stitch --version
```

It prints `stitch`, its version number and the commit it was built from. Then write a file and a picture of it:

```sh
stitch testsheet TS-01 -o TS-01.pes
stitch preview TS-01.pes -o TS-01.png
```

`TS-01.png` should look like this:

![The preview of TS-01, the first test sheet. It has a cross with ticks, an upright F and 4 small squares, in black thread.](../images/generated/testsheet-ts-01.png)

To update StitchCraft, run `git pull` in the `stitchcraft` folder and the `cargo install` line again.

## The VectorCraft plug-ins

The plug-ins say how each object of a [VectorCraft](https://github.com/storytold/vectorcraft) drawing
sews, and show its stitches. You need VectorCraft 0.25 or later for all of them.

There is no download of them yet, and you build them from source.

1. [Build the plug-ins](#build-them-yourself) into a folder that can stay where it is.
2. In VectorCraft's desktop app, open **Edit › Preferences › Plug-ins & Scratch Disks**. Choose the `plugins` folder in it
   as the **Additional Plug-ins Folder**, and start VectorCraft again. It installs the plug-ins in it whenever it starts.
3. For Stroke to Satin, Patch Border, Satin Tools and the 2 Auto-Route filters, choose **Object › Plug-ins › Install Plug-in…** and pick each file
   in the `install-by-hand` folder. They ask for more work than a filter usually may do, so VectorCraft asks you first. Once you
   allow one, VectorCraft keeps it.

To paint with the threads of your machine, choose **Window › Swatch Libraries › Other Library…** and open the file in the `threads`
folder. Each swatch has the name its thread has on the machine. [Sew in the threads you have](how-to/sew-in-your-threads.md) is for a
design that is finished.

To update, build them into the same folder again, and
install the 5 filters once more. In VectorCraft on the web, open each file with **File › Open** instead, once each time
VectorCraft is opened.

[Embroider a VectorCraft design](how-to/embroider-a-vectorcraft-design.md) shows how to use the plug-ins. Keep the `stitch` program at
hand too: VectorCraft stops the export of a design as large as a traced photo, and `stitch export` writes it
([when VectorCraft stops the export](how-to/embroider-a-vectorcraft-design.md#when-vectorcraft-stops-the-export)).

### What is in it

| Module | VectorCraft shows it as | Where |
|---|---|---|
| `stitchcraft-fill.wasm`, `stitchcraft-stroke.wasm`, `stitchcraft-satin.wasm` | StitchCraft Fill, Stroke and Satin, one effect for each kind of stitch | Effect › Plug-ins |
| `stitchcraft-auto.wasm` | StitchCraft Auto, which chooses each shape's stitches from its shape | Effect › Plug-ins |
| `stitchcraft-lettering.wasm` | StitchCraft Lettering, which sews a text in an embroidery font | Effect › Plug-ins |
| `stitchcraft-letters.wasm` | StitchCraft Letters, which [draws a name as it sews](how-to/draw-a-name-in-vectorcraft.md) | Object › Plug-ins |
| `stitchcraft-pes.wasm`, `stitchcraft-dst.wasm`, `stitchcraft-jef.wasm`, `stitchcraft-exp.wasm`, `stitchcraft-vp3.wasm` | PES embroidery, DST embroidery, JEF embroidery, EXP embroidery and VP3 embroidery (StitchCraft) | File › Export › Export As |
| `stitchcraft-open.wasm` | StitchCraft Embroidery Files, which opens a [design you bought](how-to/open-a-design-you-bought.md) | File › Open and File › Place |
| `stitchcraft-playback.wasm` | Playback and page to print, which exports a page to [watch the design sew](how-to/watch-a-design-sew.md) and print it at its real size | File › Export › Export As |
| `stitchcraft-settings.wasm` | StitchCraft Design Settings, which keeps a design's settings and machine with the document | Object › Plug-ins |
| `stitchcraft-testsheet.wasm` | StitchCraft Test Sheet, which draws a test sheet | Object › Plug-ins |
| `stitchcraft-tartan.wasm` | StitchCraft Tartan, which sets a tartan's sett | Object › Plug-ins |
| `stitchcraft-stroke-to-satin.wasm` | StitchCraft Stroke to Satin, which makes lines into satin columns | Object › Plug-ins |
| `stitchcraft-patch-border.wasm` | StitchCraft Patch Border, which draws a satin border round the selection to [make a patch](how-to/make-a-patch.md) | Object › Plug-ins |
| `stitchcraft-satin-tools.wasm` | StitchCraft Satin Tools, which [cuts satin columns, makes them of filled shapes and makes lines of them](how-to/change-satin-columns.md) | Object › Plug-ins |
| `stitchcraft-route-satins.wasm`, `stitchcraft-route-runs.wasm` | StitchCraft Auto-Route Satin Columns and Auto-Route Running Stitch | Object › Plug-ins |

The exporters and the Fill, Satin and Lettering effects need VectorCraft 0.14 or later, Tartan 0.15, Design Settings and Test
Sheet 0.16, Stroke to Satin, Patch Border, Satin Tools and the 2 Auto-Route filters 0.17, and Letters and Embroidery Files 0.25. [VectorCraft
compatibility](reference/compatibility.md) lists the releases they are tested with.

### Allow the 5 filters

When VectorCraft asks about installing a filter "which asks for a heavy budget", choose **OK**. From
VectorCraft 0.24.1 the **OK** button is grey for half a second after the question appears, and a
script that controls the app can't choose it for you. To install such a filter without the app, give
VectorCraft's command line `--allow-plugin-grants`:

```sh
vectorcraft-cli run --allow-plugin-grants --cmd plugin.install \
  --params '{"path": "/path/to/install-by-hand/stitchcraft-stroke-to-satin.wasm", "allowHeavy": true}'
```

VectorCraft keeps the filter, and the app installs it again when it starts. To install a filter you
built again in place of the one VectorCraft has, add `"replace": true` to the parameters: the app asks
first. [VectorCraft compatibility](reference/compatibility.md) says which releases ask.

### Build them yourself

With the source from [Build it](#build-it), one command builds the 21 modules with their embroidery fonts and writes the
folder, here `StitchCraft`:

```sh
rustup target add wasm32-unknown-unknown
cargo xtask download StitchCraft
```

## VectorCraft's command line

`stitch plan` traces a picture, a PNG, JPEG or HEIC file, with VectorCraft's command line, `vectorcraft-cli`
([from a picture to a machine file](tutorials/picture-to-machine-file.md#from-the-command-line)). VectorCraft
publishes it with each [release](https://github.com/storytold/vectorcraft/releases): beside the app in the
Windows and Linux downloads, and as a zip of its own for macOS. Put it in a folder on your `PATH`, or name it
with `stitch plan --vectorcraft-cli`. Check it with `vectorcraft-cli --version`. Only `stitch plan`
and `stitch expand` use it, to trace a picture.

## The subject cut-out's models

The 3 models that `stitch plan --subject` and `stitch cutout` run
([cut a photo's subject out](how-to/cut-out-a-photos-subject.md)) come with the source and are built into
`stitch`. They take 49 MB of the download and of the program. Their authors and licences are in the
[notice](https://github.com/KaboomFox/stitchcraft/blob/main/apps/stitchcraft-cutout-models/models/NOTICE.txt) beside them.

Up to December 2026 `stitch` downloaded the models on first use. It no longer reads the environment variable
`STITCHCRAFT_MODELS` or the folder `stitchcraft/models` in your cache folder (`$XDG_CACHE_HOME`, `~/.cache`, or
`%LOCALAPPDATA%` on Windows), and you can delete both.

## Next

[Sew your first test sheet](tutorials/first-sew-out.md), [turn an SVG into a PES
file](tutorials/svg-to-pes.md) or [digitize a picture](tutorials/picture-to-machine-file.md). The [command line](reference/cli.md) reference lists every command.
