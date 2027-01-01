# Guardrails

Guardrails keep the code clean while many people (and agents) change it. Each one below is a check
that runs automatically — locally with `cargo xtask ci`, and on every pull request in GitHub Actions —
so the rules hold without anyone having to remember them. Most are adopted from VectorCraft; the
[ADR-0009 audit](adr/0009-adopt-vectorcraft-conventions.md) says which, and what we changed.

## The checks

| Guardrail | Enforces | Configured in | Runs |
|---|---|---|---|
| Format | One style, no bikeshedding | `rustfmt.toml` | `cargo xtask ci` · CI |
| Clippy, warnings denied | Idiomatic, bug-prone patterns flagged | workspace `[lints]`, `clippy.toml` | `cargo xtask ci` · CI |
| **No panics** | No `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`, `unimplemented!`, `dbg!` outside tests; `indexing_slicing` denied in parsers | workspace `[lints.clippy]`, crate attributes | `cargo xtask ci` · CI |
| **No `unsafe`** | `unsafe_code` denied in the workspace and forbidden at every crate root, the compatibility probe's included, except the plug-in's: its ABI shim alone may use `unsafe`, with a `// SAFETY:` comment of its own above each block | workspace `[lints.rust]`, `cargo xtask unsafe-audit` | `cargo xtask ci` · CI |
| **Determinism** | No `HashMap`/`HashSet`, `RandomState`, platform `sin`/`cos`/`atan2`/`powi` and their kin, `mul_add`, `SystemTime` or `Instant`; no files, threads, environment or processes in library crates; `rand` and `getrandom` only through proptest | `clippy.toml` `disallowed-types` / `disallowed-methods`, `deny.toml` `[bans]` | `cargo xtask ci` · CI |
| **Layering** | Crates depend only on lower layers ([architecture](architecture.md)); dependencies like `clap` or `tiny-skia` only where allowed | `xtask/src/layers.rs` (append-only table) | `cargo xtask layers` · CI |
| **Module size** | Rust files warn above 800 lines, fail above 1,500 (generated files exempt) | `xtask/src/filesize.rs` | `cargo xtask filesize` · CI |
| WebAssembly | L0 to L3 crates and the plug-in build for `wasm32-unknown-unknown`, and `stitch`, built for WASI and run by wasmtime, makes every golden file of the conformance cases byte for byte | `xtask/src/wasm.rs`, `xtask/src/conformance/wasm.rs` | `cargo xtask wasm` · `cargo xtask wasm --goldens` · CI |
| **Movable into VectorCraft** | Every package is `stitchcraft-*`; crates inherit only workspace keys VectorCraft defines; tooling works from its own folder on StitchCraft's packages ([ADR-0011](adr/0011-movable-into-vectorcraft.md)) | `xtask/src/layers.rs`, `xtask/src/util.rs`, `xtask/src/join.rs` | `move` job in `compat.yml` · daily and on PRs touching manifests or tooling |
| **No GPL code** | No GPL/AGPL licence text, in any case, nor a module's short GPL notice, and no pasted Python source anywhere in the repository: every text file, documents and files without an extension included ([ADR-0012](adr/0012-read-dont-copy.md)) | `xtask/src/cleanroom.rs` | `cargo xtask cleanroom` · CI |
| Docs | Generated pages fresh and none left over; links, anchors (as mdBook makes them) and included files valid; mentioned `cargo xtask` commands exist; `REQ-` and `DEV-` ids exist, and a code is registered once its milestone is done; no long sentence on two pages; every repository path named exists; each stitch type the engine sews has a page with at least two pictures | `xtask/src/docs.rs`, `xtask/src/docs_audit.rs`, `xtask/src/markdown.rs`, `xtask/src/stitch_pages.rs` | `cargo xtask docs --check` · CI |
| **The published book** | The pages mdBook builds link only to files of the book and to ids on their pages. Their links to the repository's files on `main`, each page's edit link among them, name files of the checkout | `xtask/src/book.rs`, `docs/book.toml` | `cargo xtask book` · `cargo xtask ci` · CI |
| **Design pages follow the code** | Every source file of a crate or app is on a page's `implements` comment, and a branch that changes those files changes the page too or records a `Design-reviewed:` line | `xtask/src/design_map.rs`, `.claude/settings.json` (names the pages after each edit) | `cargo xtask docs --check` · CI |
| Docs images | Every image a page shows is one a shot in `docs/shots.toml` writes, with alt text, and regenerating to the committed file. VectorCraft's own pictures, which its pinned release makes, regenerate to within a tolerance of theirs, and its plug-in dialogs show a label for each parameter | `xtask/src/shots/`, `compat/vc-window/tests/shots.rs` | `cargo xtask shots --check` · CI; `cargo xtask shots --vectorcraft --check` · `shots-ui` job |
| Conformance | Requirement/case consistency; every fixture has its row in the fixtures index; all cases pass; changed goldens need the `golden-change` label and a changelog line | `xtask/src/conformance/`, `ci.yml`, `goldens.yml` | `cargo xtask conformance` · CI |
| **Likeness** | What automatic digitizing sews of 24 drawings of our own differs from each drawing no more than recorded, by [11 numbers](likeness-gate.md#the-numbers). `--record` only lowers a record | `conformance/likeness.toml`, `xtask/src/likeness.rs`, `stitchcraft_testkit::drawings` | `cargo xtask likeness` · CI |
| Dependencies | Licence allow-list (GPL family denied), advisories, duplicates, sources, for the workspace, the fuzz targets' and the window probe's. For the simple app's (`app/`) only advisories and sources, since its window toolkit brings fonts under licences that aren't on the list. An advisory accepted is listed with its reason | `deny.toml` | `cargo xtask ci` · CI (`cargo-deny`) |
| Spelling | Typos in code, docs, commit-facing text | `typos.toml` | CI |
| **Prose** | New Markdown lines follow the [writing style](../contributing/writing-style.md): the house rules and ai-tells, a style for phrasing that machine-written text overuses | `.vale.ini`, `.vale/styles/`, `xtask/src/prose.rs` (Vale) | `cargo xtask prose` · CI |
| MSRV | Builds on the declared `rust-version` | workspace `Cargo.toml` | CI |
| Cross-platform | Tests on Linux, macOS and Windows, among them the conformance suite's data cases, whose machine files must equal the golden files on each, and the same machine files made as WebAssembly ([determinism](determinism.md#cross-platform-check)) | `ci.yml` | CI |
| API docs | Rustdoc builds without warnings: no broken, ambiguous or private intra-doc links | `cargo xtask ci` (`RUSTDOCFLAGS=-D warnings`) | `cargo xtask ci` · CI |
| **Public API review** | Changes to a library crate's public API show in the PR diff, as a change to its `public-api.txt` | `xtask/src/api.rs` (cargo-public-api, pinned) | `cargo xtask api --check` · CI |
| **Coverage ratchet** | No crate's line coverage drops below its floor, and floors only go up. A crate below its floor has its untested lines named on the pull request, those only another build of a function or a closure on the line runs included | `conformance/coverage.toml`, `xtask/src/coverage.rs` (cargo-llvm-cov) | `cargo xtask coverage` · CI job |
| **Performance budget** | Planning the reference hoop's whole field (`REQ-FILL-TAT-009`) takes at most 2 % more instructions than recorded, and so does shrinking a region 150 mm across 300 times, as contour fill does, and planning small text whose letters choose their ways (`REQ-FONT-070`). So does `stitch` writing each picture of automatic digitizing, the traced dogs, the pear and the TS-13 sheets, whose count the report splits into stages (`REQ-AUTO-083`). Records only go down. A count below half the record fails too: the counted function was lost. The times are reported against NFR-PERF-1's 50 ms and NFR-PERF-3's 200 ms, with a warning above them | `conformance/perf.toml`, `xtask/src/perf.rs` and `xtask/src/pictures.rs` (valgrind's callgrind), the engine's `field`, `insets` and `letters` examples, the `profiling` profile | `cargo xtask perf` · CI job |
| **Release build** | The build `stitch` and the plug-ins are published as plans as the tests' debug build does: the engine's release tests pass in it too. A release build is compiled more aggressively, and Rust 1.97.0 got one wrong there | `crates/stitchcraft-engine/tests/release.rs`, `rust-toolchain.toml` | `perf` CI job |
| **Mutation testing** | Tests notice changed behaviour: every mutant in the lines a pull request changes is noticed or a listed equivalent; every missed mutant of the weekly sixteenth is listed by name, and the list only gets shorter. A weekly part whose unmutated tree failed its tests, or that tried no mutant, fails | `.cargo/mutants.toml`, `conformance/mutation.toml`, `xtask/src/mutants.rs` | `mutants.yml` · changed lines every PR, in parts of about 10 mutants, without those an earlier round noticed · a sixteenth weekly |
| **Fuzzing** | Readers never panic, respect their caps and always end. Anything read round-trips and previews | `fuzz/`, `stitchcraft-testkit::fuzz` ([conformance](conformance.md#fuzzing)) | bodies every PR · 20 minutes a target nightly |

`cargo xtask ci` runs everything that does not need extra tools; tools that are not installed locally
are reported as skipped, while CI installs them and treats them as required. `cargo xtask` refuses an
option it does not know with exit status 2, before anything runs, so a misspelt `--check` cannot run a
command's other mode. In GitHub Actions every
problem a check finds is also an annotation, on the right line of the pull request's diff when it names
one, and a failed fuzz run puts the end of its output in one: the reason is visible without opening a
log.

### The gates in CI

Each gate of `cargo xtask ci` belongs to one group, and `cargo xtask ci --group NAME` runs one group's
gates. The list of gates and groups is in `xtask/src/ci.rs` and nowhere else.

| Group | Its gates |
|---|---|
| `lint` | fmt, clippy, rustdoc, layers, filesize, cleanroom, unsafe-audit, api, deny, typos |
| `test` | test |
| `conformance` | conformance, likeness, wasm, wasm-goldens |
| `docs` | docs, shots, prose, book |

`ci.yml` runs each group as a job of its own, side by side. A round then waits for the slowest group
and not for all gates one after another. One of xtask's tests reads the workflow and fails when its jobs
and the groups differ. So a gate added to `cargo xtask ci` runs in CI without a change to the workflow, and no
edit of the workflow can leave a group out. Each job installs the tools its gates need. A gate whose tool
is missing fails in CI, so a job that lacks a tool can't pass.

The check `gates (cargo xtask ci)`, which `main` requires, waits for the 4 jobs and passes only when
each of them passed. It runs when one of them failed or was cancelled too, because GitHub counts a
required check that was skipped as passed.

On macOS and Windows the `tests` jobs run the same tests with cargo-nextest, as many at once as the
runner has processors, and the doc tests with `cargo test --doc`. Most of those jobs' time was the run
of the tests, one test binary after another.

The coverage job runs them with cargo-nextest too (M0.20). Until then its instrumented test programs ran one after
another, and the threads of each waited for the memory they all count in. That job took up to 75 minutes, longer than
any other. Now each test is a process of its own.

The jobs keep their builds in the Actions cache, which holds 10 GB for the whole repository. Only a run on `main`
saves one, and a pull request reads `main`'s (M0.21). Before, each pull request saved its own, up to 6.5 GB for one, and
GitHub deleted `main`'s to make room. The coverage job then built everything anew, in 11 minutes. The workflows that
never run on `main` still save their own, and one of xtask's tests lists them.

cargo-nextest skips the tests that a test program lists as ignored. `tests/picture.rs` lists its own, and named all of
them, so the macOS and Windows jobs ran none of its 41 until M0.20. One of its tests now checks that list.

The jobs of `ci.yml` and the Ink/Stitch differential build the workspace's own code at `opt-level` 1,
as the mutants jobs do (M0.17). Running the tests takes most of a job's time, and at that level they run
several times faster after a build that takes longer. On macOS the tests ran in 1.5 minutes where they
took 12, and the gates of the `test` group took 9.6 minutes where they took 22.7. The golden files are
the same at both levels, which every round checks.

The integration tests of `stitchcraft-engine`, `stitchcraft-svg`, `stitchcraft-vectorcraft` and
`stitchcraft-cli` are one test program per crate, `tests/suite/`, whose `main.rs` names each file as a
module (M0.18). Cargo links each test program for every build of the tests, and the changed-line mutants
build them again for each mutant. The engine had 84 of them. After a change to its library, building its
tests took 45.8 s where it took 56.7 s, and its test programs took 228 MiB where they took 2,085 MiB. A file
stays a program of its own when a workflow or a tool runs it by name, or when it has a harness of its own:
the engine's `release.rs`, `auto_photos.rs`, `degenerate.rs` and `auto_sheets.rs`, and `stitch`'s
`picture.rs`. Each `main.rs` says why. A new test file goes in `tests/suite/` with a `mod` line in
`main.rs`. Proptest keeps the failures it found in `tests/proptest-regressions/FILE.txt`, since it looks
for them beside the folder that holds `main.rs`.

`cargo xtask corpus --font-files --glyphs` and `--sample` digitize the fonts as many at a time as the
machine has processors, and say their lines in the files' order (`util::each_in_order`). The report reads
as before.

Each run of `cargo xtask ci` ends with the time every gate took. In GitHub Actions the times are also a
notice on the job, which the checks API gives without the log.

### Before a push

`cargo xtask prepush` runs, in a few minutes, the checks that most often cost a round of CI. It is no
gate and replaces none.

- `cargo fmt --check` on every package, and Clippy and rustdoc, warnings denied, on the packages the
  branch changes. A file belongs to the package whose folder is around it, and the branch is compared
  with its merge base with `origin/main` (`--base REF` names another), uncommitted files included.
- The tests that compare output with numbers recorded in the repository, when the branch changes a
  package or a file they read. `RECORDED` in `xtask/src/prepush.rs` lists them. They hold the sizes and
  stitch counts of the test sheets and of the Auto effect's sheets, the Auto effect's explanations and
  the plug-in's manifests.
- xtask's own tests, which tie the workflows, the roadmap and the recorded files to the code.
- The scans and checks that take seconds: layers, filesize, cleanroom, unsafe-audit, `docs --check` and
  `conformance --check`.
- The API snapshots, typos and the prose lint, each where its tool is installed.

It leaves out what takes long, which CI runs. That is the whole test suite and the run of the
conformance suite, the pictures of the docs and the WebAssembly builds, coverage and mutation testing.

Where Vale is not installed, the environment variable `STITCHCRAFT_PROSE_STANDIN` may name a program
that checks the added lines in its place. The command runs it from the repository's root with
`--base REF`, and the summary says that it is not Vale.

The performance budget counts instructions, because they come out the same on any machine and in any
run, where milliseconds do not. Its check fails for a change that slows planning, on whichever runner it
runs. The time is still measured and reported, against the budget the requirement states in milliseconds.

The pictures are counted in the `profiling` profile of the root `Cargo.toml`. It is the release build
without link-time optimization, since that would inline the stages into each other. It has line tables,
which give callgrind the name of each function and the files of the code inlined into it. Each picture's count is the
whole run of `stitch`, and each stage's is that of its functions. The table of stages, and what they found
the first time, is in [where automatic digitizing spends its work](vectorcraft-integration.md#where-automatic-digitizing-spends-its-work).
A TS-13 sheet that the profiling build writes otherwise than its golden file fails the check.

Coverage counts each build of a function apart and takes the build that runs the most lines. The unit
tests and the integration tests use separate builds, a generic function has one per type it is used with,
and a closure is a function of its own. So a line can count as untested though the lcov report counts it
run. Only the other kind of test runs it, or only a closure on the line runs, as with a `?` after a
closure argument whose error the tests never bring. The coverage job names these lines and the function
they count against. Run them from the kind of test that runs most of the function. A closure is an
untested line of its own until a test calls it, even where the code around it runs. So a path that only
a bug takes passes its error on without one: `said.extend(result.as_ref().err().cloned())`, then
`result.ok()?`.

`cargo xtask coverage` runs the job locally. It needs cargo-llvm-cov, cargo-nextest and rustup's `llvm-tools`. Without
the latter, `LLVM_COV` and `LLVM_PROFDATA` can name another LLVM's llvm-cov and llvm-profdata that read
the toolchain's profiles. Rust 1.99 writes raw profile format 11, which its own LLVM 23 reads and LLVM
20's does not.

The tests run in a debug build, and `stitch` and the plug-ins are published as a release build, which is
compiled more aggressively, with one code unit per crate and link-time optimization across crates. A
compiler can get that wrong where the debug build is right. Rust 1.97.0 did: its release build wrote past
the end of a vector while planning a satin column drawn as one closed path, and crashed or sewed stitches
from elsewhere. So the `perf` job, which builds the release profile anyway, also runs the engine's release
tests (`crates/stitchcraft-engine/tests/release.rs`) in it: shapes a release build once planned wrong,
whose plan they check. It runs the cases too slow for the debug build there too, the traced dogs'
(`crates/stitchcraft-engine/tests/auto_photos.rs`), which the debug build leaves out
([cases in the release build](conformance.md#cases-in-the-release-build)).

## Design rules (reviewed, partly linted)

1. **Everything user-visible is data first.** A stitch type, parameter, diagnostic, profile or format is
   registered in its registry; UIs, docs and tests are generated from registries.
2. **Validate at the edge, trust inside.** Untrusted inputs are parsed into validated types once
   (`Mm`, `Region`, typed params); internal functions take those types and do not re-check.
3. **Total functions.** Every function returns for every input it accepts; impossible states are made
   unrepresentable by types rather than asserted.
4. **Bounded work.** Loops over data charge a `Budget`; recursion has an explicit depth bound.
5. **No silent fallbacks.** A degraded result always comes with a coded diagnostic.
6. **One crate, one error enum** (`thiserror`), with messages a user can act on.
7. **Docs on every public item** (`missing_docs` denied in library crates); module docs explain *why*.
8. **Tests next to code**, conformance cases in `conformance/`, integration tests in `tests/`.

## Contribution flow

- **One roadmap step per PR**, titled with its id: `M3.4: running stitch even spacing`. Small PRs
  (target under ~400 lines of non-generated change) review faster and revert cleanly.
- **Commit titles start with the step id** (`M3.4: …`), as `AGENTS.md` says. Each step adds its own line
  to `CHANGELOG.md` by hand.
- **The PR template** asks for: the step id, requirements touched, cases added, docs updated, golden
  changes justified, screenshots refreshed if UI changed, whether a sew-out is needed.
- **Required checks** on `main`, set by a ruleset: `gates (cargo xtask ci)` and the other jobs it lists,
  among them the tests on macOS and Windows, the docs check, coverage, perf and `shots-ui`. Pull requests
  merge with a merge commit, which keeps each branch's commits, and `main` is always releasable.
- **Playbooks** make common changes mechanical: [new stitch type](../contributing/playbook-new-stitch-type.md),
  [new parameter](../contributing/playbook-new-param.md), [new format](../contributing/playbook-new-format.md),
  [new diagnostic](../contributing/playbook-new-diagnostic.md), and the [review checklist](../contributing/review-checklist.md).
- **Agents** (Claude Code and others) start at `AGENTS.md`, which links here; the same gates apply.
