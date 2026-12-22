# Contributing

Welcome. StitchCraft is built to be easy to change safely: the rules are checked by machines, common
changes follow playbooks, and every behaviour has a requirement and a test.

<!-- shot: auto-emblem -->
![The emblem digitized automatically. The navy square, the white disc and the red star sew as tatami fills, and the gold bars, narrow parts, as rows of a fill each, edge to edge. The white round the square is left out.](../images/generated/auto-emblem.png)
<!-- /shot -->

## Start here

1. Read `AGENTS.md` at the repository root (the short contract for humans and agents) and the
   [architecture](../design/architecture.md) map.
2. Pick a step from the [roadmap](../plan/roadmap.md) or an issue labelled `good first issue`.
3. Set up: install Rust (the toolchain in `rust-toolchain.toml` installs itself), then
   `rustup target add wasm32-unknown-unknown`. The `wasm-goldens` gate needs `wasm32-wasip1` too, and
   [wasmtime](https://wasmtime.dev/), and `cargo xtask ci` skips it without them.
4. Before every push, run `cargo xtask prepush` ([guardrails](../design/guardrails.md#before-a-push)).
   The pull request's CI runs every gate (`cargo xtask ci`).

## Playbooks

| Change | Playbook |
|---|---|
| Add a stitch type | [New stitch type](playbook-new-stitch-type.md) |
| Add or change a parameter | [New parameter](playbook-new-param.md) |
| Add a machine format | [New format](playbook-new-format.md) |
| Add a diagnostic | [New diagnostic](playbook-new-diagnostic.md) |
| Review a PR | [Review checklist](review-checklist.md) |
| See what a PR does to the standard pictures | [Reading the before and after sheet](before-after-sheet.md) |
| Write docs, messages or help text | [Writing style](writing-style.md) |

## Ground rules

- **Never copy GPL code:** Ink/Stitch's source (GPL-3.0) may be read to understand its behaviour, but
  nothing from it is copied or transliterated. Write the behaviour into the design docs in your own
  words and code from them ([ADR-0012](../design/adr/0012-read-dont-copy.md)).
- **No panics, no `unsafe`, deterministic output** — the lints will tell you
  ([guardrails](../design/guardrails.md)).
- **One roadmap step per PR**, its id in the title; requirements and cases first.
- **Docs in the same PR** as the behaviour change; never hand-write a parameter's reference.
- **Be kind.** Reviews are about code, not people.
