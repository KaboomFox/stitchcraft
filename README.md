<h1 align="center">StitchCraft</h1>

<p align="center"><b>Machine embroidery for <a href="https://github.com/storytold/vectorcraft">VectorCraft</a>, in pure Rust.</b><br>
Vector art in, machine files out: PES for Brother machines, and DST.</p>

<p align="center">
  <a href="https://kaboomfox.github.io/stitchcraft/dev/"><img alt="Documentation" src="https://img.shields.io/badge/docs-user%20guide-8a5cf6"></a>
  <img alt="Pure Rust" src="https://img.shields.io/badge/pure-Rust-b83a24?logo=rust&logoColor=white">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-555555">
</p>

StitchCraft turns drawings and pictures into files that an embroidery machine sews. It is a command-line
tool, `stitch`, and a set of sandboxed WebAssembly plug-ins for VectorCraft, the open-source vector drawing
app. It reads the embroidery settings that Ink/Stitch stores in SVG files, so designs move between the tools.

<p align="center">
  <img alt="An emblem as it will sew: a navy square with a white disc and a red star on it, and 3 gold bars, all in stitches." src="docs/src/images/generated/auto-emblem.png" width="360">
</p>

## What it does today

- **Sews a drawing.** An SVG file, an Ink/Stitch file or a VectorCraft document becomes a machine file, in
  all 17 of Ink/Stitch's stitch types.
- **Digitizes a picture.** Automatic digitizing chooses the stitches of each shape of a drawing or a traced
  picture, covers the fabric under them and orders them for few thread changes. No shape needs a setting.
- **Sews text,** in embroidery fonts of Ink/Stitch's format and in TrueType and OpenType font files.
- **Works inside VectorCraft,** with previews of the stitches and export from its own menu.
- **Checks machine files.** It inspects, draws and converts the PES, PEC and DST files of other programs.

What isn't there yet:

- It writes PES and DST files only.
- Its 3 built-in machine profiles are the 3 hoops of one machine, the Brother PE800. A PES or DST file may
  sew on another machine, but no profile checks it.
- It has one thread list, Brother's.
- It has no packaged release. You build it from source.
- Few of its defaults are proved on fabric. The test sheets that will prove them are ready to sew.

[ROADMAP.md](ROADMAP.md) says what is being worked on and what comes next.

## Use it

Build the `stitch` command from source ([install](docs/src/user/install.md)), then plan a design:

```sh
stitch plan design.svg -o design.pes --preview design.png
```

The [user guide](https://kaboomfox.github.io/stitchcraft/dev/user/) has tutorials, how-to guides and a
page for each stitch type. New to embroidery? Read the
[embroidery basics](https://kaboomfox.github.io/stitchcraft/dev/user/explanation/embroidery-basics.html) first.

## Try it in a browser

The [browser demo](docs/src/browser-demo.md) runs StitchCraft inside VectorCraft's web editor, with a
drawing to turn into stitches and export. [`web/README.md`](web/README.md) says how it is built.

## How it is built

- **Never crashes.** Every file and setting is untrusted input. The code doesn't panic, its work is bounded,
  and every problem is a coded diagnostic with an explanation.
- **Deterministic.** The same design produces the same file on Linux, macOS, Windows and the web.
- **Checked.** Behaviour is written as numbered requirements, and a conformance suite runs on every pull
  request. Test sheets for a real Brother machine check what software can't.
- **Docs that follow the code.** The reference pages and the pictures are generated from the code, and CI
  fails when one is out of date.
- **Tested against VectorCraft every day:** its stable releases, pre-releases, `release` branch and `main`.

## Read more

| | |
|---|---|
| The whole design on one page | [Technical design document](docs/src/design/tdd.md) |
| How the code is organised | [Architecture](docs/src/design/architecture.md) |
| Every step, done and open | [Roadmap](docs/src/plan/roadmap.md) |
| How it is checked | [Conformance](docs/src/design/conformance.md) · [Machine testing](docs/src/plan/machine-testing.md) |
| How it fits VectorCraft | [Integration](docs/src/design/vectorcraft-integration.md) · [Compatibility gate](docs/src/design/compatibility-gate.md) |
| Contributing | [AGENTS.md](AGENTS.md) · [CONTRIBUTING.md](CONTRIBUTING.md) |

## Quick start (developers)

```sh
cargo xtask ci                      # all gates
cargo test --workspace              # tests only
cd docs && mdbook serve             # the documentation site, live
```

## Workspace

Libraries are in `crates/`, the command line, the plug-ins and the photo cut-out in `apps/`, and the
repository's own tools in `xtask/`. [Architecture](docs/src/design/architecture.md) says what each one does.
`cargo xtask layers` checks that each depends only on the layers below it.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. StitchCraft is an
independent implementation and contains no Ink/Stitch code; it uses Ink/Stitch's parameter names for file
interoperability ([NOTICE](NOTICE)).

<sub>StitchCraft is an independent project, not affiliated with Ink/Stitch, ArtCraft or Brother.
Brother and PES are trademarks of their respective owners.</sub>
