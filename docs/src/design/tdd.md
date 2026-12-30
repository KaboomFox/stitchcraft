# StitchCraft — Technical Design Document

| | |
|---|---|
| **Status** | Approved on 2026-10-08, and kept up to date as the milestones land. [ROADMAP.md](https://github.com/KaboomFox/stitchcraft/blob/main/ROADMAP.md) says what is built |
| **Date** | 2026-12-22 |
| **Scope** | A Rust machine-embroidery engine and its integration with VectorCraft |
| **Reading** | Each section links to the detailed design it sums up |

StitchCraft turns vector art into machine embroidery. It is two things that ship together:

1. **An engine** — host-agnostic Rust crates that turn shapes plus embroidery parameters into a
   *stitch plan* and encode it as machine files. PES, DST, JEF and EXP are written today, and VP3 and more
   come with M11.
2. **A VectorCraft plug-in** — the engine inside
   [VectorCraft](https://github.com/storytold/vectorcraft), an open-source vector drawing app written in
   Rust, so embroidery is designed where the art is drawn.

It covers the common machine-embroidery stitch types (running, bean, satin, tatami fill, contour,
meander, ripple, …) and reads the embroidery parameters Ink/Stitch stores in SVG files, so designs move
between the tools. Its quality bar: **it never crashes, it produces the same file on every platform,
and every behaviour is pinned by a conformance suite and by sew-outs on a real machine.**

---

<!-- shot: auto-emblem -->
![The emblem digitized automatically. The navy square, the white disc and the red star sew as tatami fills, and the gold bars, narrow parts, as rows of a fill each, edge to edge. The white round the square is left out.](../images/generated/auto-emblem.png)
<!-- /shot -->

## 1. Goals

| ID | Goal | How we know |
|---|---|---|
| G1 | Read and write every parameter in the Ink/Stitch compatibility contract, in phases | [Compatibility contract](inkstitch-compat-contract.md) coverage column reaches 100 % for phase P1–P3 rows |
| G2 | Never crash on any input | No-panic lints, fuzzing, bounded work budgets ([guardrails](guardrails.md), [robustness](#11-robustness)) |
| G3 | Correctness proven, not assumed | Every requirement has a passing conformance case; machine checkpoints signed off ([conformance](conformance.md), [machine testing](../plan/machine-testing.md)) |
| G4 | Determinism | Byte-identical files on Linux, macOS, Windows and wasm32 ([determinism](determinism.md)) |
| G5 | Host-agnostic engine | VectorCraft plug-in, CLI and (later) an in-tree VectorCraft crate share one engine ([architecture](architecture.md)) |
| G6 | Documentation that cannot drift from the code | Reference generated from code, images regenerated in CI on every PR ([docs pipeline](docs-pipeline.md)) |
| G7 | Code we are proud to show | Enforced layering, small modules, playbooks for contributors ([guardrails](guardrails.md)) |
| G8 | Survive VectorCraft releases | Plug-in tested against VectorCraft stable, pre-releases, `release` and `main` ([compatibility gate](compatibility-gate.md)) |

### Non-goals for 1.0

- An Inkscape extension.
- Photo stitch: photographs sewn in blended colours. Pictures of flat colour, such as logos, clip art and
  drawings, are digitized automatically from M13 ([image to embroidery](image-to-embroidery.md)).
- Sending files to machines over USB/Wi-Fi; the output is a file you copy to the machine.
- An editor of our own. Designs are edited in VectorCraft. The simple app opens a picture or sews a name and saves it for the machine, and
  changes nothing in it but its size ([ADR-0022](adr/0022-a-simple-app-around-the-command-line.md)).

## 2. Target machine and the first user

The first production target is a **Brother PE800**, a home embroidery machine whose largest hoop,
5 × 7 in, sews at most **130 × 180 mm**, loading **PES** files ([ADR 0013](adr/0013-brother-pe800-reference-machine.md)).
It becomes the built-in profile `brother-pe800-5x7`, the reference profile, with one profile for each of
its other hoops: `brother-pe800-4x4` (100 × 100 mm) and `brother-pe800-small` (20 × 60 mm).

| Profile field | Value | Behaviour |
|---|---|---|
| Hoop (hard limit) | 130 × 180 mm | Error `SC-E0701` if the plan does not fit |
| Comfort zone | none | A profile may have one: warning `SC-W0702` if the design is larger |
| File format | PES v1 with PEC block | Changed only after a machine checkpoint proves another works |
| Max stitch length | 12.0 mm (split above) | MC-1 is to confirm it |
| Min stitch length | 0.3 mm (merged below) | MC-2 is to confirm it |
| Trims | A trim flag on every PEC jump after the first move (REQ-FMT-010) | MC-1: the PE800 cuts none of them |
| Thread palette | Brother PEC palette (nearest colour, CIEDE2000) | — |

Profiles are data (see [data model](data-model.md#machine-profiles)); adding a machine never touches
the engine.

## 3. Background

### 3.1 File compatibility with Ink/Stitch

Ink/Stitch, a GPL-3.0 extension for Inkscape, stores its embroidery settings in SVG files as
`inkstitch:<name>` attributes. StitchCraft reads and writes the same attribute names, values and
defaults, so a design moves between the tools unchanged. Those names, types and defaults are facts
listed in the [compatibility contract](inkstitch-compat-contract.md); where StitchCraft's behaviour
differs on purpose, the deviations ledger (`conformance/deviations.toml`) says how and why. StitchCraft
is an independent project and contains no Ink/Stitch code, documentation text or data files ([ADR-0001](adr/0001-license-and-clean-room.md)).

### 3.2 VectorCraft, the host

VectorCraft (MIT OR Apache-2.0, Rust 2024) is a vector drawing app. What matters here (details and file references in [VectorCraft integration](vectorcraft-integration.md)):

- **Plug-in ABI v1**: sandboxed WebAssembly modules run by `wasmi` with no imports. Two kinds:
  *object filters* (one undo step) and *live effects* (rewrite one object's geometry whenever it is
  drawn). Parameters come from a manifest schema (number, int, bool, choice; at most 64).
- **Live-effect parameters are stored per object** in the document as `{"id": "plugin.<id>",
  "params": {…}}`, so embroidery settings live on the art with no VectorCraft change.
- Limits that shaped the first design, in ABI v1 before VectorCraft 0.14: 50 M instructions per call
  (+4,000 per input byte), 5 s per live-effect run, and an input of geometry alone, without paint. A
  plug-in couldn't write a file format or add a panel. Since 0.14 a live effect is given its object's paints, exporters exist and a
  manifest takes 256 parameters ([RFC status](rfc-vectorcraft-abi-v2.md#status)).
- Everything is a command, reachable from the UI, a JSON control channel, an MCP server and a
  headless CLI (`vectorcraft-cli run --in f --cmd … --export out.png`), which our tests and
  screenshot pipeline drive.

### 3.3 Licence and clean room

Ink/Stitch is GPL-3.0; VectorCraft forbids GPL code in its tree. StitchCraft is **MIT OR
Apache-2.0** and never copies GPL code: the design docs in this folder describe *behaviour* (inputs,
outputs, parameters, algorithms) in our own words, and implementers work from these docs. Ink/Stitch's
source may be read to understand its behaviour, never copied or transliterated. Parameter names are kept
identical to Ink/Stitch's SVG attributes because that is the interoperability contract. See
[ADR-0001](adr/0001-license-and-clean-room.md) and [ADR-0012](adr/0012-read-dont-copy.md).

## 4. Requirements

### 4.1 Functional scope by phase

| Capability | Phase | Milestone |
|---|---|---|
| Stitch plan, Brother profile, PES + DST writers, test sheets | P1 | M1 |
| PES/DST readers, preview renderer, fuzzing | P1 | M2 |
| Running stitch (repeats, bean, random length), manual stitch, lock stitches, trims, stops, colour changes, SVG input | P1 | M3 |
| Satin column (rails/rungs, underlays, pull/push compensation, short and split stitches) | P1 | M4 |
| Tatami fill (underlay, pull compensation, staggers, gap fill, underpath travel) | P1 | M5 |
| VectorCraft plug-in (ABI v1), export from `.vectorcraft`, compatibility gate, and the plug-in features VectorCraft added from 0.14 (exports from File › Export, labelled dialogs, design settings and a machine for each document, and the tools filter) | P1 | M6 |
| Zigzag/E/S stitches, contour, meander, circular fill | P2 | M7 |
| Image to embroidery: stitch types chosen by width, overlaps, sewing order, VectorCraft's Auto effect | P2 | M13, after M7.5 |
| Ink/Stitch SVG import (attributes, commands, clones) and differential testing | P2 | M8 |
| Guided, gradient, ripple, tartan, cross stitch; auto-run/auto-satin | P3 | M10 |
| Lettering in embroidery fonts, and text in pictures set again as lettering | P3 | M14 |
| TrueType and OpenType fonts ported automatically, digitized at the height set and written as embroidery fonts | P3 | M15, after M14 |
| JEF, EXP, VP3, XXX, U01 formats; thread catalogues | P3 | M11 |
| 1.0 hardening, translations, release automation | — | M12 |
| VectorCraft plug-in features still proposed upstream (RFC), for previews drawn as overlays, heavy live effects and the objects beside a live effect | after 1.0 | M9, last |

The full milestone and step list is in [the roadmap](../plan/roadmap.md).

### 4.2 Non-functional requirements

| ID | Requirement |
|---|---|
| NFR-ROB-1 | No panics in shipped code; no `unsafe` outside the one audited plug-in ABI module |
| NFR-ROB-2 | All work is bounded by explicit budgets (stitches, iterations, input sizes); exceeding one is a diagnostic, never a hang |
| NFR-DET-1 | Same input and version ⇒ byte-identical output on every supported platform, including wasm32 |
| NFR-PERF-1 | A 130 × 180 mm tatami fill at 0.4 mm spacing, the reference hoop's whole field, plans in ≤ 50 ms natively. Baseline set at M5.9: 29 ms on a 2.1 GHz Xeon, 282 million instructions, guarded by the instruction count (`cargo xtask perf`) |
| NFR-PERF-2 | Live-effect previews fit VectorCraft's v1 budget (≤ 50 M instructions, ≤ 5 s) for a 130 × 180 mm design |
| NFR-PERF-3 | The offsetter shrinks a region 150 mm across, of 1,000 points, 300 times, each inset from the last, in ≤ 200 ms natively: round or with 7 waves of 2 mm, by 0.25 mm and by 0.4 mm ([ADR-0005](adr/0005-geometry-stack.md), criterion 3). Met at M7.6: 65 to 160 ms on a 2.1 GHz Xeon, 5.46 billion instructions for the 4, guarded by the instruction count (`cargo xtask perf`). Since M13.23 the 4 take 6.69 billion: the grid of buckets that cuts a large region's rings within the work budget costs these small ones up to 22 % more |
| NFR-PORT-1 | Engine crates build for `wasm32-unknown-unknown` without WASI |
| NFR-DOC-1 | 100 % of parameters, diagnostics, CLI commands and formats have generated reference pages |
| NFR-TEST-1 | Every requirement in `conformance/requirements.toml` has ≥ 1 passing case before its milestone closes |
| NFR-SEC-1 | Every parser of untrusted bytes (SVG, `.vectorcraft`, PES, DST, …) is fuzzed and resource-capped |

## 5. Architecture

```text
 Hosts / adapters                   Engine                                      Outputs
┌────────────────────┐      ┌───────────────────────────────────────┐      ┌──────────────────┐
│ SVG (Ink/Stitch)   │─┐    │ normalize ─▶ validate ─▶ generate     │      │ PES / DST / …    │
│ .vectorcraft file  │─┼──▶ │   per element (StitchGroup)           │ ──▶  │ PNG preview      │
│ VectorCraft plug-in│─┘    │ ─▶ assemble plan (order, travel,      │      │ JSON report      │
└────────────────────┘      │    ties, trims, colours) ─▶ finalize  │      │ plug-in geometry │
        Design              │    (profile limits) ─▶ StitchPlan     │      └──────────────────┘
                            └───────────────────────────────────────┘
                                    + Diagnostics at every stage
```

The workspace is split into layered crates; a crate may depend only on lower layers, enforced by
`cargo xtask layers`:

| Layer | Crate | Responsibility |
|---|---|---|
| L0 | `stitchcraft-core` | Units (mm), points, deterministic math and RNG, diagnostics model |
| L0 | `stitchcraft-params` | The parameter registry: the single source of truth for every parameter |
| L1 | `stitchcraft-plan` | Stitch plan model, machine profiles, thread palettes, plan invariants |
| L1 | `stitchcraft-outlines` | Font files read, text shaped, glyph outlines |
| L2 | `stitchcraft-engine` | Design model, stitch generators, plan assembly |
| L2 | `stitchcraft-formats` | Machine file readers and writers |
| L2 | `stitchcraft-render` | Deterministic CPU preview renderer (docs, CLI, conformance) |
| L3 | `stitchcraft-svg` | SVG and Ink/Stitch-attribute adapter |
| L3 | `stitchcraft-vectorcraft` | `.vectorcraft` document adapter and effect-record mapping |
| test | `stitchcraft-testkit` | Fixtures, property-test strategies, invariant checkers |
| app | `stitchcraft-cli` (`stitch`) | Command-line tool |
| app library | `stitchcraft-cutout` | The subject cut-out of a photo, run by `stitch` before tracing |
| app library | `stitchcraft-cutout-models` | The cut-out's 3 models, built into `stitch` |
| app | `stitchcraft-vc-plugin` | VectorCraft WebAssembly plug-ins |

Details, dependency rules and the reasoning are in [architecture](architecture.md).

## 6. Key decisions

| ADR | Decision |
|---|---|
| [0001](adr/0001-license-and-clean-room.md) | MIT OR Apache-2.0, clean-room from Ink/Stitch; keep its parameter names for interoperability |
| [0002](adr/0002-host-agnostic-engine-plugin-first.md) | Host-agnostic engine; VectorCraft ABI v1 plug-in first, new plug-in features upstream, in-tree crate optional |
| [0003](adr/0003-parameter-registry.md) | One parameter registry generates UI schemas, CLI, docs, SVG mapping and test strategies |
| [0004](adr/0004-determinism.md) | Determinism by construction: ordered collections, `libm`, seeded RNG, absolute quantization |
| [0005](adr/0005-geometry-stack.md) | The engine's own geometry on `f64`, with `libm` for transcendental functions, and no geometry crate |
| [0006](adr/0006-docs-mdbook-diataxis.md) | mdBook, Diátaxis structure, generated reference, CI-regenerated images |
| [0007](adr/0007-pes-first-brother-profile.md) | PES v1 first for the Brother machine; DST second |
| [0008](adr/0008-conformance-first.md) | Conformance-first development: requirement IDs and cases before code |
| [0009](adr/0009-adopt-vectorcraft-conventions.md) | Adopt VectorCraft's proven conventions; improve the ones that drift |
| [0010](adr/0010-diagnostics-with-codes.md) | Every user-facing problem is a coded diagnostic with an explanation page |
| [0011](adr/0011-movable-into-vectorcraft.md) | StitchCraft can move into VectorCraft's repository as a folder |
| [0012](adr/0012-read-dont-copy.md) | Ink/Stitch's source may be read, never copied |
| [0013](adr/0013-brother-pe800-reference-machine.md) | A Brother PE800 is the reference machine, with a profile for each of its 3 hoops |
| [0014](adr/0014-generators-see-their-neighbours.md) | Elements are generated in order, each seeing the needle before it and the next element |
| [0015](adr/0015-pictures-traced-by-vectorcraft.md) | Pictures are traced by VectorCraft's command line |
| [0016](adr/0016-inkstitch-files-imported-by-stitchcraft.md) | Ink/Stitch files come into VectorCraft through `stitch import-inkstitch` |
| [0017](adr/0017-routing-is-one-engine-function.md) | Routing is one engine function, which VectorCraft's filters and lettering call |
| [0018](adr/0018-underlays-first-is-a-setting-of-each-element.md) | Underlays first is a setting of each element |
| [0019](adr/0019-subject-cut-out-before-tracing.md) | A photo's subject is cut out by `stitch` before VectorCraft traces it |
| [0020](adr/0020-fonts-from-a-repository-of-their-own.md) | Embroidery fonts come from a repository of their own |
| [0021](adr/0021-fonts-read-by-skrifa-and-harfrust.md) | Font files are read by skrifa and shaped by harfrust |

## 7. Data model (summary)

Full types in [data model](data-model.md).

- **Units**: millimetres as `f64`, y pointing down (same as SVG and VectorCraft). Adapters convert
  (`pt × 25.4/72`, SVG user units through the viewBox). Encoders quantize absolute positions to
  0.1 mm once, so long designs never drift.
- **Design** (engine input): ordered `Element`s. An element has an `id` (stable host id) and a name. Its
  `shape` is a `Stroke` or a `Fill`, sewn in its `thread` by its `params` (`ParamSet`). It may be automatic
  or lettered, and has hints (start and end points, trim, stop) and clips. The design adds its settings (collapse length,
  shortest stitch, origin), its marks and its guides. The machine profile is the second argument of `plan`.
- **StitchPlan** (engine output): colour blocks of stitches; every stitch has a position, a kind
  (`Normal`, `Jump`, `Trim` or `Stop`, as the colour changes and the end are the blocks' own) and provenance (element id and role:
  underlay, top, travel, lock) used by previews, reports and diagnostics.
- **Diagnostics**: `SC-E…` errors and `SC-W…` warnings with element, location, message and a fix
  hint; each code has a generated explanation page ([diagnostics](diagnostics.md)).

## 8. Engine pipeline (summary)

Detailed in [engine pipeline](engine-pipeline.md).

1. **Normalize** each element. Curves are flattened to tolerance, and each fill's region is built by
   its fill rule. Degenerate pieces are dropped with a diagnostic.
2. **Validate** parameters against the registry (type, range, applicability) and shapes against the
   stitch type (e.g. a satin needs two rails).
3. **Generate** a `StitchGroup` per element with its stitch type's generator. Generators are pure
   functions of (shape, typed params, seed, budget) — no globals, no I/O.
4. **Assemble** the plan: keep document order, connect groups (travel inside a region, or tie-off →
   jump/trim → tie-in), insert colour changes and stops, apply commands.
5. **Finalize** against the profile: split stitches above the maximum, merge below the minimum,
   check the hoop and colour limits.
6. **Check invariants** (the same checker the conformance suite uses) before any file is written.

## 9. Stitch generators (summary)

| Generator | Phase | Design |
|---|---|---|
| Running, bean, manual, random-length | P1 | [strokes](algorithms/strokes.md) |
| Satin column (+ E, S, zigzag variants) | P1/P2 | [satin](algorithms/satin.md) |
| Tatami fill | P1 | [fills](algorithms/fills.md#tatami-fill) |
| Contour, meander, circular | P2 | [fills](algorithms/fills.md) |
| Guided, linear gradient, tartan, cross stitch | P3 | [fills](algorithms/fills.md) |
| Ripple, zigzag stroke | P2/P3 | [strokes](algorithms/strokes.md) |
| Lock stitches, travel, ordering | P1 | [engine pipeline](engine-pipeline.md#4-plan-assembly) |

Generators follow Ink/Stitch's stitch placement, worked out from its behaviour and from published
algorithms such as an Eulerian path through a fill's rows, or offset curves for a contour fill's rings.
Each generator's page cites them. Where one differs, `conformance/deviations.toml` says how and
why.

## 10. Machine formats

PES (v1 header + PEC block), DST, JEF and EXP are written and read, and a bare PEC file is read. VP3, XXX and
U01 come with M11. Writers quantize once,
encode commands per the format's rules and validate against limits (displacement per record, colour
count). Readers are bounded and fuzzed. pyembroidery (MIT) is used in CI as an independent oracle:
it must read our files back to the same stitches. Details: [formats](formats.md).

## 11. Robustness

- Shipped code has no `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, and no
  unchecked indexing on data; enforced by workspace lints (adopted from VectorCraft).
- Every generator receives a **work budget** (stitch count, iterations); running out returns a
  diagnostic and the partial-free result "nothing for this element", never a hang. Budgets are
  counted in work units, not wall time, so they are deterministic.
- Degradation is explicit: when a fill is too small for rows, the outline fallback is emitted *with*
  `SC-W0305`; when travel cannot stay inside a region, the plan uses tie-off + trim + tie-in and says
  so — never a silent straight line across the design.
- Parsers cap sizes and counts before allocating; files are untrusted.

## 12. Determinism

Ordered collections only (`BTreeMap`, `Vec`), transcendental functions from `libm`, a documented
seeded PRNG (SplitMix64) with seeds derived from element id and the `random_seed` parameter,
absolute quantization at encode time, and golden files compared byte for byte on every operating system
CI tests on.
Details: [determinism](determinism.md).

## 13. VectorCraft integration (summary)

Three phases (full design in [VectorCraft integration](vectorcraft-integration.md)):

1. **ABI v1 as VectorCraft releases it (M6).** Plug-ins `dev.stitchcraft.stroke`, `.satin` and `.fill` are
   *live effects*: applying one stores the embroidery parameters on the object and draws a lightweight
   stitch preview. VectorCraft's own commands make satin columns of 2 paths, add rungs and bake previews,
   and its Graphic Styles keep embroidery settings as presets. The Auto effect, lettering, the filters and
   the exporters are modules of the same plug-in ([plug-ins](vectorcraft-integration.md#plug-ins)).
   Machine files come from `stitch export design.vectorcraft`. (The namespace is one constant, changed
   in one place once the project has a domain.)
2. **Plug-in features, proposed upstream.** [An RFC](rfc-vectorcraft-abi-v2.md) for the ArtCraft team
   proposed exporter plug-ins, rich parameter schemas (labels, units, groups, conditions), a display-only
   overlay channel for real stitch previews, budget classes and document-level plug-in data. Every item is
   generic, not embroidery-specific. VectorCraft took most of them into ABI v1, in 0.14.0 to 0.17.0, and
   M6.8 to M6.12 use them. M9, after 1.0, proposes the rest: overlays, heavy live
   effects and the objects beside a live effect's object.
3. **In-tree crate, optional.** Because the engine is MIT/Apache and host-agnostic, VectorCraft (or
   a fork) can embed it natively with panels and a simulator.

## 14. Testing and conformance (summary)

Conformance-first ([conformance](conformance.md)): requirements have IDs; cases are data files;
the runner reports a requirement × case matrix.

| Level | What | Where it runs |
|---|---|---|
| L0 | Plan invariants on every generated plan | every PR |
| L1 | Format conformance: golden bytes, round trips, pyembroidery oracle, fuzzing | PR + nightly |
| L2 | Generator properties: containment, coverage, spacing, determinism, monotonicity | every PR |
| L3 | Ink/Stitch differential metrics on a corpus (pinned Ink/Stitch as a black-box oracle) | nightly |
| L4 | Physical sew-outs on the Brother machine, recorded through an issue form | milestone gates |

Plus unit tests, property tests (`proptest`), command-line examples declared in `docs/examples.toml`
and run by `cargo xtask docs --check`, mutation testing (`cargo-mutants`) and coverage ratchets.

## 15. Documentation (summary)

mdBook site organised by Diátaxis (tutorials, how-to, reference, explanation) plus these design
docs. Reference pages are **generated from the code** and CI fails if they are stale; stitch images
are rendered by our renderer from conformance fixtures; VectorCraft UI screenshots are produced by
scripted scenarios through VectorCraft's control channel and compared on every PR. A label on the PR
regenerates them. Details: [docs pipeline](docs-pipeline.md).

## 16. Security and supply chain

`cargo-deny` (licences allow-list with GPL denied, advisories, duplicate versions), `unsafe` forbidden
outside the audited ABI module, fuzzed parsers, pinned toolchain, Dependabot for crates and Actions,
least-privilege workflow tokens.

## 17. Release and versioning

SemVer per crate; the plug-in's version and its VectorCraft ABI version are reported in its
manifest. Each step adds its line to `CHANGELOG.md` by hand, and M12 decides how releases make theirs. Plug-in `.wasm` files and
CLI binaries are attached to GitHub Releases with checksums. A release requires: green gates,
compatibility gate green for the current VectorCraft stable, and the machine checkpoint for that
milestone signed off.

## 18. Risks

| ID | Risk | Mitigation |
|---|---|---|
| R1 | PES header fields are partly undocumented; the machine could reject a file | PES v1 minimal header; pyembroidery oracle; MC-1 in the first milestone |
| R2 | ABI v1 budgets too small for full previews | Budget-aware coarse previews, full fidelity in the CLI, and the RFC's overlay proposal |
| R3 | ArtCraft declines the RFC's open proposals | The plug-in works without them, and an in-tree integration in a fork is optional |
| R4 | Polygon offset/boolean robustness | Spike M0.7; input sanitizing; fuzzing; fallback to diagnostics, never panics |
| R5 | Copied GPL code slips in | Design docs first, in our own words (ADR-0012); `cargo xtask cleanroom`; review checklist |
| R6 | Cross-platform float differences | `libm`, no FMA-sensitive formulas in quantization, cross-platform hash CI |
| R7 | Scope: the compatibility contract is large | Phases; compatibility contract tracks coverage; post-1.0 items explicit |
| R8 | Brother trim behaviour varies by model | Profile flag; MC-1 tests both encodings |
| R9 | VectorCraft breaking changes | Compatibility gate on stable, pre-release, `release` and `main` |
| R10 | Headless UI screenshots need a GPU | Spike M0.8 found none needed. Mesa draws the window in software under Xvfb, and the screenshots match above the status bar ([docs pipeline](docs-pipeline.md#vectorcrafts-window-in-ci)) |

## 19. Open questions

1. Exact Brother model (affects PES version and trim support). Answered: a Brother PE800, the reference
   machine ([ADR-0013](adr/0013-brother-pe800-reference-machine.md)).
2. Final project name and plug-in id namespace (working name StitchCraft; plug-in ids derive from one
   constant).
3. ArtCraft's appetite for the RFC's open proposals and for embroidery in-tree. Ask on their Discord before
   M9. VectorCraft adopted the rest from 0.14.
4. Where on GitHub the repository is kept (needed for the docs site URL and badges). Answered: on GitHub,
   with the docs site on its Pages ([publishing](docs-pipeline.md)).
