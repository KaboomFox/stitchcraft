# Design documents

These pages are the specification StitchCraft is built from. They describe behaviour and algorithms in
our own words and never carry Ink/Stitch's code ([ADR-0012](adr/0012-read-dont-copy.md)).

<!-- shot: auto-rules -->
![The same shapes digitized automatically. The blob sews as a small tatami fill, and so does the letter T, bar and stem. The blob with tails sews as one fill, its tails in rows with it. The nose sews as one fill with the 2 nostrils sewn on it. The leaf, a part for a satin column, sews as one fill of rows from tip to tip.](../images/generated/auto-rules.png)
<!-- /shot -->

## Reading order

1. [Technical design document](tdd.md), the whole system on one page.
2. [Architecture](architecture.md) — crates, layers, where code goes.
3. [Data model](data-model.md), [parameter registry](params.md), [diagnostics](diagnostics.md).
4. [Engine pipeline](engine-pipeline.md), the [stitch generators](algorithms/), the
   [routing tools](routing.md), [image to embroidery](image-to-embroidery.md) and [fonts](fonts.md).
5. [Machine formats](formats.md) and [rendering previews](rendering.md).
6. [VectorCraft integration](vectorcraft-integration.md), the [plug-in features RFC](rfc-vectorcraft-abi-v2.md)
   and the [compatibility gate](compatibility-gate.md).
7. Quality: [conformance](conformance.md), [what is not covered](not-covered.md),
   [determinism](determinism.md), [guardrails](guardrails.md), [docs pipeline](docs-pipeline.md), the
   [before and after sheet](before-after-sheet.md) and the [likeness gate](likeness-gate.md).
8. File compatibility: [SVG input](svg-input.md) and the
   [Ink/Stitch compatibility contract](inkstitch-compat-contract.md).
9. Decisions: [ADRs](adr/).

## Keeping these pages true

- A design page changes in the same PR as the behaviour it describes. The comment
  `<!-- implements: … -->` below its title names the source files it describes. `cargo xtask docs for PATH` lists the
  pages for a file. `cargo xtask docs --check` fails when a branch changes those files and leaves the
  page as it was, unless a commit message on the branch says `Design-reviewed: <page>`.
- Pages cite requirement ids (`REQ-…`) and diagnostic codes (`SC-…`); the docs check fails on unknown ids.
- Facts about Ink/Stitch and VectorCraft name the commit they were checked against.
