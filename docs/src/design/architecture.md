# Architecture

<!-- implements: crates/stitchcraft-engine/src/lib.rs, apps/stitchcraft-cli/src/*.rs, apps/stitchcraft-cli/src/rethread/tests.rs, apps/stitchcraft-cli/src/join/tests.rs, apps/stitchcraft-cli/src/commands/names.rs, apps/stitchcraft-cli/src/commands/names/tests.rs, apps/stitchcraft-cli/src/commands/many.rs, apps/stitchcraft-cli/src/commands/sizes.rs, apps/stitchcraft-cli/src/commands/sizes/tests.rs, apps/stitchcraft-cli/src/commands/convert.rs, apps/stitchcraft-cli/src/commands/join.rs, apps/stitchcraft-cli/src/commands/join/tests.rs, apps/stitchcraft-cli/src/commands/mod.rs, apps/stitchcraft-cli/src/commands/profiles.rs, apps/stitchcraft-cli/src/commands/compare.rs, apps/stitchcraft-cli/src/commands/compare/tests.rs, apps/stitchcraft-cli/src/commands/objects.rs, apps/stitchcraft-cli/src/commands/objects/tests.rs, apps/stitchcraft-cli/src/commands/describe.rs, apps/stitchcraft-cli/src/commands/report.rs, apps/stitchcraft-cli/src/commands/mcp.rs, apps/stitchcraft-cli/src/commands/mcp/*.rs -->

This page is the map of the code: which crate owns what, which way dependencies point, and where a
new piece of code belongs. If you are about to add a file and are not sure where, the
[decision table](#where-does-my-code-go) at the end answers it.

<!-- shot: vectorcraft-patch-sewn -->
![The VectorCraft tutorial's patch as it will sew. The blue fill's rows run at 45 degrees, and a white star of running stitch lies on it, inside a gold satin border.](../images/generated/vectorcraft-patch-sewn.png)
<!-- /shot -->

*A VectorCraft document, planned by the engine and drawn by the renderer.*

## Principles

1. **The engine doesn't read a host's documents.** It never sees an SVG document, VectorCraft, files or
   the network. Hosts adapt *their* documents into a `Design` and consume a `StitchPlan`. A custom lock drawn
   as a path is a setting's text in SVG's path syntax, which the engine reads as it reads any setting
   ([locks](algorithms/locks.md#reading-a-path)).
2. **Pure core, effects at the edges.** Generators are deterministic functions of their inputs.
   File I/O, clocks, environment variables and terminals live only in apps and `xtask`.
3. **One source of truth per concept.** Parameters live in the registry, diagnostics in the
   diagnostics registry, machine profiles in profile data. Everything else (UI schemas, CLI flags,
   docs pages, test strategies) is generated from them.
4. **Layering is enforced, not suggested.** `cargo xtask layers` fails the build when a crate
   reaches up or sideways.
5. **Small modules with one job.** Files over 800 lines warn and over 1,500 fail
   (`cargo xtask filesize`); a stitch type is a module, not a branch in a big match.

## Crates and layers

```text
L3  stitchcraft-svg          stitchcraft-vectorcraft        (adapters)
      │                         │
L2  stitchcraft-engine ◀───────┘     stitchcraft-formats   stitchcraft-render
      │                                  │                     │
L1  stitchcraft-plan ◀──────────────────┴─────────────────────┘     stitchcraft-outlines (font files)
      │
L0  stitchcraft-core ◀── stitchcraft-params

apps:  stitchcraft-cli (bin `stitch`) ◀── stitchcraft-cutout (its subject cut-out) ◀── stitchcraft-cutout-models
       stitchcraft-vc-plugin (wasm32 cdylib)
test:  stitchcraft-testkit (dev-dependency only)
tools: stitchcraft-xtask (`xtask/`, run as `cargo xtask`)
```

| Crate | Layer | Owns | Must not |
|---|---|---|---|
| `stitchcraft-core` | L0 | `Mm`, `Point`, `Vec2`, tolerances, deterministic math (`libm` wrappers), `SplitMix64` RNG, `Budget`, `Diagnostic`/`Code`/`Severity` | depend on any workspace crate |
| `stitchcraft-params` | L0 | `params!`, `ParamSpec`, `ParamSet`, value parsing and validation, the registry audit (the list of declarations is `stitchcraft_engine::registry`) | know any stitch algorithm |
| `stitchcraft-plan` | L1 | `Stitch`, `StitchKind`, `ColorBlock`, `StitchPlan`, `Thread`, palettes, `MachineProfile`, plan invariants | generate stitches; read/write files |
| `stitchcraft-outlines` | L1 | font files read, a line of text shaped and each glyph's outline in font units ([fonts](fonts.md#glyph-outlines)). skrifa and harfrust are allowed here alone | read files from disk; know how a glyph sews |
| `stitchcraft-engine` | L2 | `Design`/`Element`/`Shape`, automatic digitizing, normalization, generators, the borders of appliqués and patches, plan assembly, finalizing for the machine, the check of the plan that is returned, and from M10.4 routing | depend on formats, render or any adapter |
| `stitchcraft-formats` | L2 | readers/writers (PES/PEC, DST, …), quantization, format limits | depend on engine (it encodes *plans*) |
| `stitchcraft-render` | L2 | CPU preview images of plans (thread look, simple look, overlays) | depend on engine |
| `stitchcraft-svg` | L3 | SVG → `Design` (geometry, styles, `inkstitch:*` attributes, commands), plan → SVG, and embroidery fonts in Ink/Stitch's format (`font`, M14.1) | contain stitch logic |
| `stitchcraft-vectorcraft` | L3 | `.vectorcraft` → `Design` (commands in names included), effect records ↔ `ParamSet`, plug-in JSON objects | contain stitch logic |
| `stitchcraft-testkit` | test | fixtures, `proptest` strategies, invariant assertions | be a normal dependency |
| `stitchcraft-cli` | app | the `stitch` command; all filesystem access, and the one program StitchCraft starts, VectorCraft's command line, which traces a picture ([ADR-0015](adr/0015-pictures-traced-by-vectorcraft.md)) | contain engine logic |
| `stitchcraft-cutout` | app library | the subject cut-out that `stitch` runs before a photo is traced, and the map of the subject that the photo style weighs a photo by. It reads the photo and runs its models with tract ([ADR-0019](adr/0019-subject-cut-out-before-tracing.md)). `image` and `tract-onnx` are allowed here alone | be a dependency of anything but `stitchcraft-cli`; run a model with a random operator |
| `stitchcraft-cutout-models` | app library | the bytes of the cut-out's 3 models, built into `stitch`, with their pins and licences | be a dependency of anything but `stitchcraft-cutout`; contain code |
| `stitchcraft-vc-plugin` | app | VectorCraft ABI v1 shim + plug-in manifests | contain engine logic; `unsafe` outside `abi.rs` |
| `stitchcraft-xtask` | tools | gates (`ci`, `layers`, `docs`, `cleanroom`, …), generators, compatibility runs; works from its own folder, on StitchCraft's packages only ([ADR-0011](adr/0011-movable-into-vectorcraft.md)) | ship to users |

Intra-layer edges are allowed only where listed: `stitchcraft-params → stitchcraft-core`, and
`stitchcraft-vectorcraft → stitchcraft-svg` for the lettering of a document's text
([lettering](vectorcraft-integration.md#lettering)). The table
lives in `xtask/src/layers.rs` and is append-only, like VectorCraft's. An app library (`Class::AppLibrary`
there) is a library of the apps' layer that only the app or app library it names may depend on.

### Why this split

- **`plan` below `engine` and `formats`** lets the formats crate encode and decode plans without
  pulling in geometry and generators; a file converter (`stitch convert a.dst b.pes`) links only L0–L2
  formats code.
- **`params` at L0** because both the engine (typed views) and the adapters (attribute mapping) need
  it, and because docs/UI generation must not depend on algorithms.
- **Adapters at L3** so the engine can be tested without any host, and a new host (another editor,
  a web service) is one crate, not a refactor.
- **Two apps** because the CLI needs the filesystem and threads while the plug-in must stay inside a
  sandbox with no imports.

## External dependencies

Dependencies are added deliberately and recorded in the crate's `README` section "Dependencies".
`cargo-deny` enforces the licence allow-list (MIT, Apache-2.0, BSD-2/3, ISC, Zlib, Unicode) and denies
GPL/AGPL/LGPL.

| Need | Crate | Licence | Where |
|---|---|---|---|
| Deterministic transcendental math | `libm` 0.2 | MIT | core |
| Errors | `thiserror` 2 | MIT/Apache | all libraries |
| XML / SVG syntax | `roxmltree`, `svgtypes` | MIT/Apache | svg, and engine for `svgtypes`' path-data parser alone, which reads a custom lock drawn as a path |
| A font's `font.json`, and its glyph names in Unicode's NFC | `serde_json`, `unicode-normalization` 0.1 | MIT/Apache, and Unicode-3.0 for its tables | svg |
| `.vectorcraft` documents: JSON, its coordinates read exactly, unpacked from gzip by a Rust backend | `serde`, `serde_json`, `flate2` 1 | MIT/Apache | vectorcraft |
| Rasterizing previews, and reading VectorCraft's pictures to compare them | `tiny-skia` 0.12 | BSD-3-Clause | render, xtask |
| JSON reports, and the plug-in's JSON | `serde_json` | MIT/Apache | cli, vc-plugin |
| Content hashes of bug-report bundles, and of the models a cut-out ran | `sha2` 0.11 | MIT/Apache | cli, cutout |
| A photo read for the subject cut-out and resized for its models, and the cut-out written | `image` 0.25 (jpeg, png) | MIT/Apache | cutout |
| The cut-out's models run from their ONNX files | `tract-onnx` 0.23, without its default features | MIT/Apache | cutout |
| CLI parsing | `clap` 4 | MIT/Apache | cli, xtask |
| Tooling's TOML and JSON | `toml`, `toml_edit`, `serde_json` | MIT/Apache | xtask |
| Tests | `proptest` | MIT/Apache | dev only |

The engine's geometry is its own, with no crate for curves, regions, offsets, nearest points or graphs:
spike M0.7 accepted that ([ADR-0005](adr/0005-geometry-stack.md)). Versions above are those
`Cargo.toml` asks for (2026-11-21), and `Cargo.lock` is the truth.

## Hosts: ports and adapters

The engine exposes one entry point and one input type:

```rust,ignore
pub fn plan(design: &Design, profile: &MachineProfile, budget: &Budget) -> PlanOutcome;

pub struct PlanOutcome {
    pub plan: Option<StitchPlan>,   // None when nothing could be sewn
    pub diagnostics: Vec<Diagnostic>,
    pub names: Names,               // the shapes' names and sewing places
}
```

The machine profile is an input because the shortest stitch a generator may sew is the machine's, and
finalizing (M3.9) fits the plan to the machine's longest stitch and hoop.

and a per-element entry point, which `plan` calls for each element and live previews call for one:

```rust,ignore
pub fn generate(element: &Element, settings: &DesignSettings, profile: &MachineProfile,
                neighbours: &Neighbours, budget: &Budget) -> Generation;

pub struct Generation {
    pub generated: Option<Generated>,   // the element's stitch groups and their threads; None when it is skipped
    pub diagnostics: Vec<Diagnostic>,
}
```

A live preview sees one object, so it has no neighbours, and it sews on the reference machine.

A third entry point, `route`, gives elements back in a sewing order, with the satin columns cut
and runs added under them, as Ink/Stitch's routing tools do. VectorCraft's routing filters and lettering
call it ([routing tools](routing.md#the-function), [ADR-0017](adr/0017-routing-is-one-engine-function.md)).

Adapters only translate:

| Adapter | From | To |
|---|---|---|
| `stitchcraft-svg` | SVG document (+ `inkstitch:*` attributes, command symbols) | `Design` |
| `stitchcraft-vectorcraft` | `.vectorcraft` JSON (+ commands in names), plug-in input objects, effect records | `Design` / `Element` |
| `stitchcraft-vc-plugin` | ABI v1 call (JSON in linear memory) | `generate` → preview geometry JSON |
| `stitchcraft-cli` | files and flags, a picture traced by VectorCraft's command line | `plan` → formats/render/report |

A future in-tree VectorCraft crate would be a fifth adapter calling the same functions.

### A program or an agent as the caller

An agent that runs `stitch` needs to know what it can ask for, and `stitch describe` tells it as JSON (`REQ-CLI-050`).
Each part of the answer comes from the registry the program goes by. The commands and their arguments come from the
grammar that parses them, the exit statuses from `Status`, the parameters from the engine's registry, the
diagnostics from `Code`, and the machines from the built-in profiles. The schema of the parameters has one function, `param_schema::of`, which
`cargo xtask docs` writes the reference's `params.schema.json` with too. A new command, parameter or code is described as soon as it exists.

Every other command writes what it found with `--report` (`REQ-CLI-051`). `commands::report` writes what
2 commands both say, such as a file, a plan's counts and a diagnostic, so both name it alike. It writes the report all or none
with the command's other files, and alone when the design has errors.
`stitch objects` (`REQ-CLI-064`) plans a design as `stitch plan` does and keeps what a machine file loses: each stitch has the element it came
from, and the names say which shape that is. Beside a thread's colour code the report gives the colour in words, which the simple app shows.

`stitch mcp` is a third caller's way in, over the Model Context Protocol (`REQ-CLI-052` to `REQ-CLI-055`). Each tool
but one is a command, made from the grammar, and a call is parsed as a command line is. The other, `folders`, lists the designs an
agent may read. The server limits an agent,
which may act on what a stranger wrote. It reads and writes only in the folders a person names, and it can't
choose a program to run. With `--vectorcraft` the server starts VectorCraft's own behind it and passes its tools on, so that an agent draws and
sees the stitches through one server ([ADR-0023](adr/0023-one-server-for-an-agent.md)).

## Errors and diagnostics

- **Diagnostics** describe problems with the user's design (a satin with three rails, a fill smaller
  than its row spacing, a design larger than the hoop). They are values, collected, coded and shown;
  planning continues where it can.
- **Errors** (`Result<_, XxxError>`) describe failures to do the work (a file is truncated, a budget is
  exhausted, an I/O failure). Each crate has one `thiserror` enum; apps turn errors into diagnostics
  or exit codes.
- Nothing below the apps prints, exits or panics.
- **A bug in StitchCraft** is neither. It shows as a failed plan check (`SC-E0009`) or as a panic despite
  the lints. The command line catches it and ends with exit status 4. For `stitch plan` it also writes a
  bug-report bundle that reproduces the bug ([determinism](determinism.md#bug-reports)). A VectorCraft
  exporter declines with it, so VectorCraft doesn't write the file.
- **The command line's own promises.** A command refuses outputs that name the same file as each other or
  as a file it reads (`REQ-CLI-007`). `stitch plan` counts the bug-report bundle it would leave on a bug as
  one of them. It writes each file under a temporary name of its own, created
  new and synced before it is renamed into place (`REQ-CLI-006`). Built for WASI, as
  `cargo xtask wasm --goldens` runs it, a program has no process id, so there the names count from 0. What it prints of a file it wrote is the
  file read back (`REQ-CLI-008`, `stitchcraft_formats::read_back`, which the VectorCraft exporters call too). A closed standard output keeps a command's exit status, any other error
  writing it ends with 3 (`REQ-CLI-009`), and help and errors are coloured only on a terminal
  (`REQ-CLI-010`).

## Feature flags

Kept minimal: `stitchcraft-engine/experimental` exposes generators whose status is `experimental`
in the registry (they appear in docs with a badge); `stitchcraft-formats/<format>` flags exist only if
a format pulls a heavy dependency (none planned). No flag may change the output of a stable generator.

`stitchcraft-cli/cutout`, on by default, builds the subject cut-out in through `stitchcraft-cutout/models`.
[Image to embroidery](image-to-embroidery.md#subject-cut-out) says what a build without it answers.

## WebAssembly constraints

Everything in layers L0 to L3 must build for `wasm32-unknown-unknown`, which `cargo xtask wasm` checks. That target
has no threads, file system, clocks, environment, processes or randomness from the OS, and std's calls
for them build there but fail or panic when run, so `clippy.toml` keeps library crates from calling
them. The plug-in is built
in release with the workspace's profile (thin LTO, one codegen unit), and on `wasm32-unknown-unknown`
a panic aborts. That is one more reason the no-panic rule is absolute: the module stops, and
VectorCraft reports the plug-in as failed.

## Where does my code go?

| You are adding… | Put it in | Also touch |
|---|---|---|
| A new stitch type | `crates/stitchcraft-engine/src/generators/<name>/` | registry params, diagnostics, conformance cases, docs page — see the [playbook](../contributing/playbook-new-stitch-type.md) |
| A parameter | the generator's `params!` block | nothing else by hand: docs and schemas regenerate; a new `…Params` declaration also gets a line in `stitchcraft_engine::registry::PARAMETERS` — see the [playbook](../contributing/playbook-new-param.md) |
| A machine format | `crates/stitchcraft-formats/src/<format>/` | [format playbook](../contributing/playbook-new-format.md) |
| Routing, as Ink/Stitch's Auto-Route tools route | `stitchcraft_engine::route` | the routing filters in `stitchcraft-vc-plugin`, and the [routing tools](routing.md) page |
| A machine profile | `crates/stitchcraft-plan/src/profiles/` (data) | machine-testing record |
| A diagnostic | the diagnostics registry in `stitchcraft-core` | explanation text + a case that triggers it |
| SVG/Ink/Stitch parsing | `stitchcraft-svg` | compatibility contract row |
| A font file read, text shaped in it, a glyph's outline | `stitchcraft-outlines` | the [fonts](fonts.md#glyph-outlines) page, and the fuzz body `stitchcraft_testkit::fuzz::read_font` |
| Text set in a font file, its glyphs as automatic elements | `stitchcraft_svg::lettering::glyphs`, behind the feature `font-files`, and the rules for glyphs in `stitchcraft_engine::auto` (`corners`) | the [glyphs digitized](fonts.md#glyphs-digitized) section, and `cargo xtask corpus --font-files --glyphs` for the baseline |
| An embroidery font in Ink/Stitch's format, its settings and glyphs | `stitchcraft_svg::font` | the [fonts](fonts.md#the-reader) page, and its key in the reader's table, which the font settings page is written from |
| A font's sample sheets and the report of its glyphs | `stitchcraft_svg::lettering::sample`, and `stitch font sample` in `apps/stitchcraft-cli/src/commands/font.rs` | the [sample sheets](fonts.md#sample-sheets) section, and `cargo xtask corpus --font-files --sample` for the baseline |
| Setting text in a font, along a path or not, with the order and route its letters sew in | `stitchcraft_svg::lettering`, and `stitch lettering` in `apps/stitchcraft-cli/src/commands/lettering.rs` | the [lettering](fonts.md#lettering) section, and a setting's entry in `lettering::SETTINGS`, which the command's help is written from |
| Lettering of a text object under automatic digitizing | `stitchcraft_svg::lettering::objects`, called by the VectorCraft reader and by `apps/stitchcraft-cli/src/text.rs` for an SVG file's `<text>`, which `src/document/typed.rs` reads | the [text objects in automatic digitizing](fonts.md#text-objects-in-automatic-digitizing) section |
| Lettering in the place of a picture's traced text | `stitchcraft_svg::lettering::pictures`, called by the VectorCraft reader and by `apps/stitchcraft-cli/src/text.rs` | the [text in pictures](image-to-embroidery.md#text-in-pictures) section |
| The colours a flat drawing is drawn in, those of them that look the same in thread, and the rims of its soft edges | `apps/stitchcraft-cli/src/photo/own.rs`, `own/twins.rs`, `own/rims.rs` | the [drawing in its own colours](image-to-embroidery.md#a-drawing-in-its-own-colours) section |
| Whether a picture is a drawing or a photo | `apps/stitchcraft-cli/src/photo/drawing.rs`, `own/pieces.rs`, `rough.rs` | the [photo that passes for a drawing](image-to-embroidery.md#a-photo-that-passes-for-a-drawing) section |
| Noise taken off a picture, to see whether a drawing lies under it | `apps/stitchcraft-cli/src/photo/grain.rs` | [Grain in a drawing](image-to-embroidery.md#grain-in-a-drawing) |
| The white paper round a thing in a photo | `apps/stitchcraft-cli/src/photo/paper.rs` | the [photo recognized without a style](image-to-embroidery.md#a-photo-recognized-without-a-style) section |
| The few threads of a photographed patch, and the table round it | `apps/stitchcraft-cli/src/photo/patch.rs` and `patch/` | the [photo of a patch](image-to-embroidery.md#a-photo-of-a-patch) section |
| 2 plans of a picture made on 2 threads | `apps/stitchcraft-cli/src/aside.rs`, by the engine's `Two` | [parallel planning](engine-pipeline.md#7-incremental-and-parallel-planning) |
| A photo's colours and patches before VectorCraft traces it, and the areas that share a neighbour's thread after | `apps/stitchcraft-cli/src/photo/` | the [photo in its own colours](image-to-embroidery.md#a-photo-in-its-own-colours) section |
| VectorCraft document reading | `stitchcraft-vectorcraft` | compatibility gate scenario |
| How large a design or a text sews and which way round, for one run | `apps/stitchcraft-cli/src/resize.rs`, and `Design::scaled` in the engine | the how-to on [the hoop](../user/how-to/fit-the-hoop.md) |
| Other threads in the place of a design's, on its finished plan or on a machine file | `apps/stitchcraft-cli/src/rethread.rs` | the how-to on [your threads](../user/how-to/sew-in-your-threads.md) |
| One file for each size of a design | `apps/stitchcraft-cli/src/commands/sizes.rs`. What it and the names share is in `many.rs` | the how-to on [the hoop](../user/how-to/fit-the-hoop.md) |
| One file for each name of a list | `apps/stitchcraft-cli/src/commands/names.rs`, which runs the other commands | the how-to on [names](../user/how-to/one-file-for-each-name.md) |
| Finished designs joined into one | `apps/stitchcraft-cli/src/join.rs` | the how-to on [2 designs in one file](../user/how-to/join-designs.md) |
| A CLI subcommand | `apps/stitchcraft-cli/src/commands/` | an example in `docs/examples.toml`, whose output `cargo xtask docs` writes |
| The simple app's window | `app/`, a workspace of its own that runs `stitch` and links none of the crates ([ADR-0022](adr/0022-a-simple-app-around-the-command-line.md)) | its [README](https://github.com/KaboomFox/stitchcraft/blob/main/app/README.md) |
| A repo check | `xtask/src/` | `cargo xtask ci` step list and the [guardrails](guardrails.md) page |
