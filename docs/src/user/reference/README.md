# Reference

Most reference pages are generated from the code they describe, so they cannot drift from it: `cargo xtask
docs` rewrites them, and CI fails when one is stale.

| Page | Source |
|---|---|
| [Command line](cli.md) | generated from the `stitch` command definition |
| [Machine profiles](profiles.md) | generated from profile data |
| [File formats](formats.md) | generated from the format registry |
| [Test sheets](test-sheets.md) | generated from the test-sheet registry |
| [Diagnostic codes](diagnostics.md) | generated from the diagnostics registry |
| [Font settings](font-settings.md) | generated from the font reader's table of the keys of `font.json` |
| [Glossary](glossary.md) | hand-written |
| [VectorCraft compatibility](compatibility.md) | generated from the compatibility gate's record, `compat/supported.toml` |
| [Parameters](params.md) (one page per stitch type) | generated from the parameter registry |
| [Automatic digitizing's rules](auto-rules.md) | generated from the rules and styles in `stitchcraft-engine`'s `auto::rules` |
| [Ink/Stitch compatibility contract](../../design/inkstitch-compat-contract.md) | generated from `conformance/inkstitch-params.toml` and the parameter registry |

Each setting in the plug-ins' dialogs has a button that opens its entry here:

<!-- shot: vectorcraft-fill-dialog -->
<!-- /shot -->
