# VectorCraft compatibility gate

**Goal:** know within a day when a VectorCraft change would break the StitchCraft plug-in — ideally
before VectorCraft ships it — and keep a public, generated table of which VectorCraft versions work.

<!-- shot: vectorcraft-plugins-menu -->
![VectorCraft's Effect menu, open at Plug-ins, which lists the 5 StitchCraft effects, Auto, Fill, Lettering, Satin and Stroke.](../images/generated/vectorcraft-plugins-menu.png)
<!-- /shot -->

*The plug-ins in the VectorCraft release the gate pins, as its window shows them.*

## Tracks

| Track | What we test against | How it is discovered | When | Effect of a failure |
|---|---|---|---|---|
| `stable` | Latest published, non-pre-release VectorCraft release | SemVer tags from `git ls-remote` | Daily, and on every PR touching the paths `compat.yml` lists: the plug-in, `stitch`, the library crates, the gate, xtask and the manifests | **Blocks** our release; its issue is labelled `upstream-stable` |
| `prerelease` | Latest published alpha/beta/RC (`-alpha`, `-beta`, `-rc` SemVer tags) | SemVer tags from `git ls-remote`, when newer than the latest release | Daily | Its issue is labelled `upstream-prerelease`; does not block |
| `release-branch` | Head of VectorCraft's `release` branch, which their pipeline builds into the next (still private, draft) release | `git ls-remote … refs/heads/release` | Daily | Its issue is labelled `upstream-canary` |
| `main` | Head of VectorCraft's `main` | `git ls-remote … refs/heads/main` | Daily | Its issue is labelled `upstream-canary` |

Each track has one issue at a time, commented on while the track fails and closed when it passes again.

Draft releases are not visible to the public API, so the `release` branch is the earliest public signal
of an upcoming release (VectorCraft's release workflow runs on pushes to `release`,
`.github/workflows/release.yml`); pre-release tags catch alphas, betas and release candidates as soon as
they are published.

`compat/vectorcraft.toml` records the versions currently pinned per track (the branch for branch tracks,
and the SHA-256 of the stable release's Linux archive), so that pull requests are checked against a fixed
release and every change of pin is a reviewable PR. The file also records the release the browser demo's
editor is built from ([browser distribution](vectorcraft-integration.md#browser-distribution)).

## Two levels of test

### Level A — ABI contract (fast, minutes)

`compat/vc-contract` is a small crate **outside the workspace** that depends on VectorCraft's
`vectorcraft-plugins` crate at the track's ref (a git dependency rewritten per track by
`cargo xtask compat`). It loads our freshly built `.wasm` files into VectorCraft's real host code and
checks the facts below.

The tests pass paths and rectangles to the host, built with the geometry crate the host reads them with. Up to
VectorCraft 0.25.3, and on its `release` branch at that version, that crate is VectorCraft's own
`vectorcraft-geom`. On 2026-12-06 VectorCraft's `main` removed it (`e9f767728a`) and took `craft-geom` from
craft-libs instead, at the revision its workspace pins. So the contract's manifest names neither. Before the
tests build, `cargo metadata` says which of the 2 `vectorcraft-plugins` depends on at the ref, and from
where, and the gate adds that crate to its copy of the manifest as `geom`, the name the tests import
(`xtask/src/compat/geometry.rs`). The run prints which it took. What the tests use of it, `PathData`,
`FillRule`, `shapes::rectangle` and `shapes::ellipse` and kurbo's points, rectangles and paths, has the same
names and signatures in both, so the tests are the same and check the same facts against either. Only
`PathData::from_bezpath` differs between them, on a closed contour of one curve or of no length, which no
test builds. A host that depends on neither, or on both, stops the run with a message naming them.

The contract crate builds VectorCraft's crates, so it builds with the Rust VectorCraft builds them with.
Where the version under test pins a toolchain in its `rust-toolchain.toml`, as `main` does from 2026-12-07
and newer than ours ([ADR-0011](adr/0011-movable-into-vectorcraft.md) gives the versions), rustup installs
that one if it has to, and the tests build with it (`xtask/src/compat/toolchain.rs`). The run prints which.
Where it pins none, as its releases up to 0.25.3, they build with ours. Our plug-ins build with ours on
every track: they are what people install.

VectorCraft's workspace can replace crates of its dependencies with fixed copies, in the `[patch]` table of
its root manifest. Cargo reads that table only from the workspace it builds, so the contract crate, which
takes VectorCraft's crates as dependencies, would build them with the crates as published. On 2026-12-26
that stopped `main`'s build: its `craft-pathops` calls a method that only the patched `linesweeper` has. So
the gate copies the table of the version under test into its copy of the manifest
(`xtask/src/compat/patches.rs`), and the run says so.

A caller of the host gives it the rule that admits the effect records a filter returns. In VectorCraft's
releases that rule takes the records and the object, and on `main` (`5b495e8287`) the document first. The
tests' rule fits both.

The tests check:

1. Each module installs (`vectorcraft_plugins::registry::install_bytes`), and its manifest is accepted
   (id, kind, parameter count and types).
2. `vc_abi_version` is a version the host supports.
3. Live effects run through `vectorcraft_plugins::effect::apply` on fixture geometry, finish within the
   host's limits, and return the expected preview geometry: paths of stitches for strokes and satin
   columns and closed paths for fills. When an effect can't show stitches, its last error says why.
   Which level a shape shows, and the geometry of each, the plug-in's native tests check. From VectorCraft
   0.23 `apply` also takes the document, where the host looks up the swatches a painted preview names.
   StitchCraft's previews are paths alone, and the tests give it none. From 0.24 the paints it is given can
   name the object and the effect's place in its list, by which VectorCraft lists a stage it deferred while
   a document opened. The tests leave that at its default, which builds against 0.23 too.
4. Filters run and return valid objects. Exporters run through `vectorcraft_plugins::export::run` on
   documents written for the test, return a file of their format, with the export's warnings, plan for
   the machine their dialog names, and decline with the first error when there is one (`REQ-VC-011`).
   The Design Settings filter, run as `plugin.run` runs a filter, keeps its dialog's values with the
   document and returns its objects as they were. The exporters plan that document for the machine it
   keeps, unless their dialog names another (`REQ-VC-013`). Stroke to Satin installs as a heavy filter,
   and makes each of M6.4's lines into a column that the PES exporter writes as it wrote the line
   (`REQ-VC-014`). Test Sheet draws each sheet into a new document, which the PES exporter writes within
   an export's budget (`REQ-VC-015`). StitchCraft Tartan sets a square's sett, which the PES exporter writes
   as it writes a square whose sett was set by hand (`REQ-VC-021`). The effect records they give are
   admitted as `plugin.run` admits
   them, by the manifests of the installed live effects.
5. Error paths: invalid parameters are rejected by the host with the expected message.
6. Budget: the *hello* plug-in's cost for each byte of JSON it reads and writes stays within a quarter
   above the costs [recorded for previews](vectorcraft-integration.md#live-effect-previews-within-v1-budgets).
   Every preview level finishes on shapes of growing size, within VectorCraft's limits (`REQ-VC-003`), and
   an export of a fill of the reference hoop's whole field finishes within an export's (`REQ-VC-011`).
   Stroke to Satin finishes within a heavy filter's, and Test Sheet within a light one's. Each run prints
   the costs.
7. Room: a test sheet's export that takes more than 85 % of an export's budget fails. The message names
   the sheet and gives its count beside the limit (`EXPORT_SHARE` in
   `compat/vc-contract/tests/contract.rs`). The limit is
   VectorCraft's own, which the test reads from its host: `export::FUEL` and the host's allowance for each
   byte of the document. The count is the least budget the export finishes within, found by halving to
   within 1 %. Level B can't make this check, since `vectorcraft-cli` says only that an export ran out.
   The Test Sheet filter's drawing of a sheet fails in the same way when it passes 90 % of a light
   filter's budget (`DRAW_SHARE`).

**Why 85 %, and why on every library crate.** M13.17 changed the engine, and with it what an export
costs. Its pull request never ran the gate, because the workflow's paths named the plug-in and not the
crates it is built from. TS-13D's export went from 10.536 to 10.872 billion instructions of the 10.905
billion VectorCraft allowed it, and nothing said so. The next step that changed what sews then failed
with `plug-in exceeded its instruction budget`, for a cost that wasn't its own. M13.31 split the sheet
in 2, TS-13D and TS-13E, and closed both holes. Pull requests that change anything under `crates/` run
the gate now, and a sheet past 85 % fails in the pull request that takes it there, with 15 % left to
act in. On `main` before the split, TS-13A, TS-13B and TS-13C took 75, 74 and 78 %.

**Why 90 % for a drawing.** The filter draws a sheet's objects and digitizes none of them, so a change to
what sews leaves its count as it is. A change to a sheet's shapes moves it. TS-13F's drawing took
43.3 million of the 50.1 million instructions, 86 %, when M13.32 added the check. The others took 15 to
55 %.

`vectorcraft-plugins` depends only on its geometry crate, `color`, `doc` and `wasmi`, so this builds quickly.

### Level B — end to end (slower, tens of minutes)

Uses VectorCraft's own command line, `vectorcraft-cli run`. For `stable` and `prerelease` it is the
binary in the release's Linux archive (VectorCraft's `packaging/linux/package.sh` puts it there). The
archive is checked against the SHA-256 the pins file records for the pinned release, or against the one
the release's `SHA256SUMS.txt` lists for a newer release. curl tries a download again after any error,
every 10 seconds for a minute, so a short outage of GitHub's downloads passes. For a longer one, as on
8 November 2026, the jobs that run the pinned release keep its archive in the Actions cache under its
version and SHA-256 (`.github/actions/vectorcraft-archive`), and a pull request uses the copy a run on
`main` kept, checked like a download. For the branch tracks it is built from the
branch, with a cached target directory. `cargo xtask compat track <track> --ref <tag|sha>` runs both
levels and writes the track's result for the report, and `cargo xtask compat e2e` runs Level B alone.

The scenarios are data files in `compat/scenarios/*.toml`, each one or more runs of `vectorcraft-cli`. A
run starts from a new document, or from one an earlier run saved, and draws its shapes with VectorCraft's
commands. So every file VectorCraft opens is one it wrote, and StitchCraft reads only what the version
under test saved. Steps work on the selection, which drawing a shape sets: VectorCraft's command line couldn't give
one command another's result when this was checked, at 0.7.0, and the scenarios still work that way. VectorCraft runs a live effect once for an object and its parameters, and
remembers only a module's last failure, which the next success clears. So each module a run installs is
asked for its last error after every PNG export, which runs the live effects, and it must have none. A
scenario draws each object it gives an effect before it gives another the same family's, and
`cargo xtask compat` refuses an `apply` step no drawing shows. Exporting a PES or a DST file draws
nothing: an exporter is given the document's JSON. An export that must fail names the code of the error it
says, with `fails`. VectorCraft stops a run at a step that fails, so that export ends its run, and no check
names its file. A run installs a module whose manifest sets a heavy budget, Stroke to Satin's, with
`allowHeavy`, as the user allows it. From VectorCraft 0.23 a request's `allowHeavy` counts only in a session
that its command line was started in with `--allow-plugin-grants`, so such a run starts with that option
when the command line's help names it. Every run has `VECTORCRAFT_NO_PREFS` set, which leaves VectorCraft
without preferences and without the folder it keeps installed plug-ins in. So a run starts with the modules
it installs alone, and leaves none in the VectorCraft of whoever runs the gate. A step's parameter written `{ stitchcraft = "…" }` is replaced by what
StitchCraft makes of the name, the threads `stitch palette` writes or a test picture drawn flat as a PNG, so
that what VectorCraft traces is StitchCraft's own. A run can be `stitch plan` with its arguments instead,
which traces a picture with the `vectorcraft-cli` under test. It runs in the gate's own process, its files in
the scenario's folder, and must end well. A run's `files` are written there first, made by StitchCraft from
their names, and the files `stitch` writes count as exported. The checks are StitchCraft's, since VectorCraft's pictures change from version to
version and what sews must not:

| Scenario | Steps | Checks |
|---|---|---|
| `install-and-list` | install the modules, then `plugin.list` | each family's live effect, the Auto effect, each format's exporter, each filter and the importer is listed (`REQ-VC-002`, `REQ-VC-011`, `REQ-VC-013`, `REQ-VC-014`, `REQ-VC-015`, `REQ-VC-016`) |
| `apply` | a square filled red and a line, given the fill and stroke effects with parameters, then saved | as sent, with a fill in red and a stroke (`REQ-VC-004`, `REQ-PRM-003`) |
| `clipping-mask` | a red square 1 in a side with the fill effect and a blue line across it with the stroke effect, drawn and exported to PES, then a square half the size drawn in their middle and Make Clipping Mask made of all 3, saved, drawn and exported to PES and DST | as sent, with a fill in red and a stroke in blue, each sewing, and every needle point within the clipping object. Each file is the one `stitch export` writes, and the PES file differs from the one before the mask (`REQ-VC-017`, `REQ-GEN-005`, `REQ-VC-011`) |
| `compound-satin` | 2 rails and a rung, Make Compound Path, then the satin effect | as sent, and one satin column (`REQ-VC-007`) |
| `graphic-style` | a group of 2 squares, and a gold square with a fill effect, drawn, whose new graphic style is then applied to the group | as sent, and 3 fills in gold at the effect's 90° (`REQ-VC-006`) |
| `lettering` | a text created with `text.create`, given the Lettering effect with Ink/Stitch Small Font at 150 percent, saved, drawn, and exported to PES and DST | the saved document sews as lettering sets the same text at the text's place, and each file is the one `stitch export` writes of it. Drawing the text doesn't leave an error. The font is built into the exporters, and `stitch` finds it in its folder of fonts, both from the pinned corpus (`REQ-VC-026`, `REQ-VC-027`, `REQ-FONT-021`) |
| `letters` | `Happy Birthday` drawn by the Letters generator in Small Font, then `Anna` bent in Pacificlo in red, each saved, drawn and exported to PES | each document sews satin columns in its thread, and each file is the one `stitch export` writes of it (`REQ-VC-049`, `REQ-FONT-074`). The greeting shows that a text of 14 letters stays within what VectorCraft gives a generator |
| `text-in-auto` | a square and a text created with `text.create`, each given the Auto effect, saved, drawn, and exported to PES and DST | each file is the one `stitch export` writes of its document, and the file with the text differs from the square's, so the text sewed: as lettering in the font built into the exporters. Drawing the text, which runs the Auto effect on its outlines, doesn't leave an error (`REQ-VC-029`, `REQ-AUTO-069`) |
| `missing-plugin` | a fill saved and drawn, then opened and saved again without the plug-ins | both sew alike, as sent: the records are kept (`REQ-PRM-003`) |
| `export` | a square filled red and a line far below it, given the fill and stroke effects, saved, then exported to PES, DST and a playback by StitchCraft's exporters | each file is the one `stitch export` writes of the saved document, and the export's warnings are what it says, the DST's cut on the long jump among them (`REQ-VC-011`). The page of the Playback exporter plays the stitches of the PES file (`REQ-VC-045`) |
| `settings` | a 1 in square given the fill effect and exported to PES, then the Design Settings filter run with the 4 × 4 in hoop, a shortest stitch of 1.5 mm and a quarter turn right on export, and the square saved and exported to PES and DST; then the filter run with the small hoop, and the square saved and exported to PES | each document keeps what the filter was run with, each file is the one `stitch export` writes, the PES file differs from the one before the filter, and the small hoop's export fails with `SC-E0701` (`REQ-VC-013`) |
| `open` | a machine file a person bought, PES and then DST, opened with StitchCraft's importer, drawn, saved and exported again, and the PES file placed beside a square with the fill effect and both exported as one design | each file exported sews every stitch of the one it was opened from, run by run in 0.1 mm, and is the one `stitch export` writes of the document (`REQ-VC-043`, `REQ-RUN-014`, `REQ-FIN-004`) |
| `patch-border` | a disc and a bar beside it, with a border drawn round both by Patch Border | the document has 1 satin column in the darker of the 2 colours, and the file differs from the one without it (`REQ-VC-046`) |
| `satin-tools` | a line 3 mm wide made into a column by Stroke to Satin, and cut by Satin Tools where a second line crosses it | the document has 2 satin columns in place of 1, and the file is the one `stitch export` writes (`REQ-VC-047`) |
| `stroke-to-satin` | an S curve, a V and a circle with strokes 3 mm wide and the satin effect, saved and drawn, then made into columns by Stroke to Satin, saved, drawn and exported to PES | the columns sew as the lines did, 3 satin columns in the strokes' colour, and the file is the one `stitch export` writes (`REQ-VC-014`) |
| `testsheets` | each sheet drawn as a design, drawn by Test Sheet into a new document, then saved and exported to PES; the TS-13 sheets with StitchCraft Auto installed | each document sews as the sheet's design moved by whole millimetres to the middle of its artboard, and each file is the one `stitch export` writes. The Auto effect digitizes the TS-13 sheets' shapes automatically (`REQ-VC-015`, `REQ-VC-016`) |
| `picture` | the badge drawn flat as a PNG, which `stitch plan badge.png --traced traced.vectorcraft` traces with VectorCraft's command line, its steps on standard input. With the reference machine's threads loaded as a swatch library, the picture is fitted into the hoop and traced in colour with the library's colours by the Abutting method, and its paths are kept and saved | `stitch` ends well, and the document it traced, read with `--auto`, sews the badge's 3 threads, each a thread of the palette, the white round the badge left out as the background (`REQ-CLI-012`, `REQ-AUTO-001`, `REQ-AUTO-009`) |
| `route-runs` | 3 lines with the stroke effect, a rail, a post across it and a brace, routed by Auto-Route Running Stitch | the route gives 8 strokes, 5 on top and 3 runs under them, as the engine's tests route them (`REQ-VC-020`) |
| `route-satins` | 2 lines with the satin effect, an upright and a bar, routed by Auto-Route Satin Columns | the route gives the upright's top, a run down its centre line, the upright back up over the run and the bar (`REQ-VC-018`) |
| `tartan` | a square with the fill effect, its sett set by StitchCraft Tartan from a threadcount, exported to PES before and after | the effect's record keeps the tartan fill and the sett, and the file after the filter is the one `stitch export` writes and differs from the one before (`REQ-VC-021`) |
| `traced-photo` | a photo's cut-out traced by `stitch plan` with the command line under test, given the Auto effect in VectorCraft and saved, then exported to PES | `stitch` ends well, and VectorCraft's own export is stopped for the instructions it needs. The scenario knows that stop by the limit's name in what VectorCraft says, `instruction budget`. The sentence around the name differs: up to 0.25.3 it is `plug-in exceeded its instruction budget`, and VectorCraft's `main` says `the exporter … stopped at its instruction budget` from 2026-12-09 (`a44087b097`). When a VectorCraft lets it finish, the scenario fails, so the pages that send a user to `stitch export` change (`REQ-VC-025`, `REQ-VC-016`) |
| `trace` | the reference machine's threads, as `stitch palette` writes them, loaded as a swatch library, a badge drawn flat in 3 of them on white placed, traced in colour with the library's colours by the Abutting method, its paths kept, and saved; then StitchCraft's Auto effect applied to the traced group, saved, and drawn | read with `--auto`, every shape is automatic, the white round the badge is left out as the background, and the badge sews its 3 threads, each a thread of the palette; with the Auto effect, so without `--auto`, and drawing it doesn't leave a last error (`REQ-CLI-011`, `REQ-AUTO-001`, `REQ-AUTO-009`, `REQ-VC-016`) |

*As sent*: the saved file sews as it does with the StitchCraft records of the objects the effects were
applied to put back as the steps sent them. So VectorCraft stored what the dialog set, on the objects it
was applied to, in a form StitchCraft reads. An object `effect.apply` named that the file doesn't hold
fails the check. A file is sewn as `stitch plan` sews it, for the machine it keeps or else the reference
machine, and 2 are compared
byte for byte, as is a machine file exported with the one `stitch export` writes of its document, by the
format and the name of the file. Elements are counted by kind, thread and settings. A paint's fill is a fill too, and has no
settings. A box a document sews within is in its points, the design planned with its origin at the
document's and no turn on export, so that each needle point lies where the document draws it. The live-effect budget of each preview level is Level A's (`REQ-VC-003`).

## Automation

```text
schedule (daily) ──▶ discover tracks ──▶ for each track: build plug-ins ─▶ Level A ─▶ Level B ─▶ its result
                                                                                                  │
              ┌───────────────────────────────────────────────────────────────────────────────────┘
              ▼
   results ──▶ `cargo xtask compat report` ──▶ an issue per track: opened, commented on, or closed
              │
              └─ a new stable or pre-release passes ─▶ bot PR "compat: VectorCraft vX.Y.Z":
                                                       pins, compat/supported.toml and the generated page
```

- `cargo xtask compat report` decides, and the workflow acts on what it prints. The rules are Rust with
  tests. Filing an issue is too (`cargo xtask compat issue`), which comments on an open issue with the
  same title rather than open another.
- Each track's issue is titled "VectorCraft compatibility: <track> fails". It lists what failed at each
  level, with links to the run and to VectorCraft's changes since the last release that passed. The issue
  is closed when the track passes again. A track fails when its job ends without writing a result.
  VectorCraft always has a release and a `main` branch, so a run that discovers no version of either
  counts that track as failing. When discovery fails, the other tracks' issues are left as they are. The
  move rehearsal has an issue of its own, which a run without the rehearsal leaves alone.
- A new stable release or pre-release that passes both levels is adopted. The report writes its pins (for
  a stable release, the archive's SHA-256 the run checked, and the contract crate's tag) and its row in
  `compat/supported.toml`, and `cargo xtask docs` regenerates the page. The bot pushes the branch
  `compat/vectorcraft-<tag>` and opens the pull request. It then dispatches ci, docs, goldens and compat
  on the branch itself, because GitHub runs workflows for a push made with the workflow's own token only
  when they are dispatched. A new VectorCraft version is adopted only through a reviewed pull request
  with the full CI green.
- GitHub Actions can open a pull request only if the repository's settings allow it (Settings › Actions ›
  General › Workflow permissions). Otherwise the run opens an issue, or comments on it, titled
  `VectorCraft compatibility: a new release waits for its pull request`, which names the branch. The first
  run with nothing to adopt closes it.
- The report job alone writes: `contents`, `pull-requests`, `issues` and `actions` with the default
  `GITHUB_TOKEN`. It runs on schedule, or when the workflow is started by hand on `main`, and never for a
  cancelled run, whose tracks may have stopped before writing their results.

## Moving into VectorCraft

StitchCraft must stay movable into VectorCraft's own repository ([ADR-0011](adr/0011-movable-into-vectorcraft.md)).
The `move` job rehearses it against the latest stable release and `main` (pull requests that touch
manifests or tooling: the pinned stable release):

1. Check out VectorCraft and put this repository into it as the folder `stitchcraft/`, and check that
   VectorCraft's git would keep every file of ours: its `.gitignore` leaves out every folder named `plan`,
   and ours keeps `docs/src/plan/` in.
2. **Nested:** `cargo xtask compat join --nested ..`, then build a throwaway VectorCraft crate that depends
   on `stitchcraft-engine` by path.
3. **Joined:** `cargo xtask compat join ..`, then run `cargo xtask ci` from the folder: StitchCraft's
   gates, inside VectorCraft's workspace, with its lockfile and lints. 2 jobs share the groups of gates and run
   side by side (M0.20): `lint` and `test` in one, `conformance` and `docs` in the other.

A failure means a change here, or one in VectorCraft, has made the move harder. The scheduled run reports
it in an issue of its own, labelled `upstream-canary`.

## VectorCraft's window

The `window` job runs the app VectorCraft releases, from the Linux archive of the pinned stable release,
in a desktop without a screen. `cargo xtask compat window` takes screenshots of the window and drives it
through its accessibility tree with xa11y, as the docs' `vectorcraft-ui` pictures are made
([docs pipeline](docs-pipeline.md#vectorcrafts-window-in-ci)). The archive's SHA-256 is pinned beside the
stable tag in `compat/vectorcraft.toml`, so the bot PR that moves the pin records the new archive's sum
too, the one the release's `SHA256SUMS.txt` lists and the run checked. The same archive holds
`vectorcraft-cli`, for Level B.

### The control token, from 0.25

The probe reads and drives the window over VectorCraft's control channel (`compat/vc-window/src/control.rs`,
REQ-VC-038). From 0.25 the reply to every request is the error `authentication required` until the
connection has sent `auth` with the app's control token. VectorCraft documents this at its tag v0.25.2:
its `docs/control-protocol.md` gives the `auth` line and its 2 replies, its `docs/mcp.md` starts the app
with a private token file, and `vectorcraft --help` names the variable `VECTORCRAFT_CONTROL_TOKEN_FILE`.

The probe starts every app with a token of its own, 32 random bytes. It writes them as 64 hexadecimal
digits to a file that only the runner's user can read, in a new folder outside the files CI keeps. The variable is set
to the file's path, and the folder is deleted when the window closes. No message, log or kept file holds the token. The
probe passes a variable, not the option `--control-token-file`, because a release before 0.25 ignores
the variable, and would take the option for a file to open.

The gate runs the probe on every track, and the `release` branch and `main` have no version number to compare. So
the probe tells a release that needs the token from one that doesn't by the app's answer to `auth`, the
first line of each connection:

| The app answers `auth` with | The probe |
|---|---|
| `{"ok": true, "result": {"authenticated": true}}` | drives the window on that connection (0.25 and later) |
| the error `authentication required` | stops: the app refused the token, and the error says so |
| any other error | records that the app has no `auth` (a release before 0.25), and drives it on a new connection, as the release's own documentation tells a client that got an error to do |

A request that gets `authentication required` on a connection without a token also stops the probe, with
an error that says the token is needed after all.

### Menus and dialogs in the accessibility tree, from 0.25

Before 0.25 VectorCraft drew its menu bar itself, and the tree showed each title and each row of an open
menu as a button. From 0.25 Craft Libs' menu bar draws it (`MenuBarUi`, at the commit 052344f6 that
VectorCraft v0.25.2's `Cargo.lock` names). Its titles are menu items of a menu bar, and its rows are menu
items of a menu, or a check box or radio button where the row has a check mark. The probe looks for both
forms (`menu_title` and `MENU_ROWS` in `compat/vc-window/src/lib.rs`).

A plug-in's dialog changed with them. Before 0.25 a row's label ended with a colon, and its control came
next in the tree. From 0.25 the rows are grouped in sections, each with a heading. A label has no colon, and its
control has the label's name. A number's row has a slider and a spin button, and a Help button follows
it. The probe takes a row's control to be the first one after its label that has the label's name or no
name, and counts a spin button as a number's field (`dialog_controls` and `same_control`).

## The supported-versions table

The user guide's [VectorCraft compatibility](../user/reference/compatibility.md) page is generated by
`cargo xtask docs` from `compat/supported.toml`, never hand-edited. The record lists the releases that
passed both levels, with the day each passed. Only the pull request that adopts a release writes to it. A
branch's result changes daily and is reported in its issue, never in the record. A row of the page looks
like this:

| VectorCraft | Track | Passed the gate |
|---|---|---|
| 0.12.0 | stable | 2026-10-18 |

It also names the release the gate pins, which pull requests are checked against.

## Going upstream

The strongest gate is in VectorCraft itself: we will offer VectorCraft a tiny third-party contract test
(our minimal plug-in built as a fixture, like their `desaturate.wasm`) so `cargo xtask ci` catches ABI
changes before release. VectorCraft runs its gates locally rather than on every PR in GitHub Actions
(observed in `.github/workflows/` at `89ea46c`), so a test in their suite is worth more than a test in
ours.
