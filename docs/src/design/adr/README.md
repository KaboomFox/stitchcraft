# Architecture decision records

Short records of decisions that shape the code, with their context and the alternatives we rejected.
New ADRs are numbered sequentially and never renumbered; a decision that changes gets a new ADR that
supersedes the old one.

| ADR | Title | Status |
|---|---|---|
| [0001](0001-license-and-clean-room.md) | MIT OR Apache-2.0, clean-room from Ink/Stitch | Accepted (decision 2 replaced by 0012, decision 4 amended for fonts by 0020) |
| [0002](0002-host-agnostic-engine-plugin-first.md) | Host-agnostic engine; VectorCraft ABI v1 plug-in first | Accepted |
| [0003](0003-parameter-registry.md) | One parameter registry generates everything | Accepted |
| [0004](0004-determinism.md) | Determinism by construction | Accepted |
| [0005](0005-geometry-stack.md) | Geometry stack | Accepted (spike M0.7) |
| [0006](0006-docs-mdbook-diataxis.md) | mdBook, Diátaxis, generated reference, CI-regenerated images | Accepted |
| [0007](0007-pes-first-brother-profile.md) | PES v1 first, for the Brother 200 × 200 mm machine | Accepted (decisions 2 and 3 replaced by 0013) |
| [0008](0008-conformance-first.md) | Conformance-first development | Accepted |
| [0009](0009-adopt-vectorcraft-conventions.md) | Adopt VectorCraft's conventions; improve the ones that drift | Accepted |
| [0010](0010-diagnostics-with-codes.md) | Coded diagnostics with explanation pages | Accepted |
| [0011](0011-movable-into-vectorcraft.md) | StitchCraft can move into VectorCraft's repository | Accepted |
| [0012](0012-read-dont-copy.md) | Read Ink/Stitch's source, never copy it | Accepted |
| [0013](0013-brother-pe800-reference-machine.md) | The reference machine is a Brother PE800, with a profile for each of its hoops | Accepted |
| [0014](0014-generators-see-their-neighbours.md) | Generators see their neighbours: the needle before, the next element after | Accepted |
| [0015](0015-pictures-traced-by-vectorcraft.md) | Pictures are traced by VectorCraft's command line | Accepted (spike M13.9, consequence 1 amended by 0019) |
| [0016](0016-inkstitch-files-imported-by-stitchcraft.md) | Ink/Stitch files come into VectorCraft through `stitch import-inkstitch` | Accepted (spike M8.11) |
| [0017](0017-routing-is-one-engine-function.md) | Routing is one engine function, which VectorCraft's filters and lettering call | Accepted (spike M10.3) |
| [0018](0018-underlays-first-is-a-setting-of-each-element.md) | Underlays first is a setting of each element, shared by runs of elements in one thread | Accepted (spike M10.14) |
| [0019](0019-subject-cut-out-before-tracing.md) | A photo's subject is cut out by `stitch` before VectorCraft traces it | Accepted (spike M13.13) |
| [0020](0020-fonts-from-a-repository-of-their-own.md) | Embroidery fonts come from a repository of their own, under licences that allow shared adaptations | Accepted (spike M14.1, decision 6 amended by 0021) |
| [0021](0021-fonts-read-by-skrifa-and-harfrust.md) | Font files are read by skrifa and shaped by harfrust, and the fonts they are tested on are pinned file by file | Accepted (spike M15.1) |
| [0022](0022-a-simple-app-around-the-command-line.md) | A simple app around the command line, for people who don't use VectorCraft | Accepted |
| [0023](0023-one-server-for-an-agent.md) | An agent works through one server, which passes on VectorCraft's | Accepted (spike M17.2) |

`cargo xtask docs --check` fails if an ADR file is missing from this table or its status here differs
from the file's status line.
