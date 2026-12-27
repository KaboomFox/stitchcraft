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
| [SVG features](svg-features.md) | hand-written |
| [VectorCraft compatibility](compatibility.md) | generated from the compatibility gate's record, `compat/supported.toml` |
| [Parameters](params.md) (one page per stitch type) | generated from the parameter registry |
| [Automatic digitizing's rules](auto-rules.md) | generated from the rules and styles in `stitchcraft-engine`'s `auto::rules` |
| [Ink/Stitch compatibility contract](../../design/inkstitch-compat-contract.md) | generated from `conformance/inkstitch-params.toml` and the parameter registry |

Each setting in the plug-ins' dialogs has a button that opens its entry here:

<!-- shot: vectorcraft-auto-dialog -->
![The StitchCraft Auto dialog in VectorCraft. The settings of automatic digitizing's rules are in sections named Stitches by shape, from Stitch to Narrow parts as rows, Neighbours, from Overlap to Leave out the background, and Base layer. A section Preview comes last, with its drop-down at auto. Each row has a label with a field, a drop-down or a checkbox, and a button after a field or a drop-down opens the setting's help page. At the top right are the OK and Cancel buttons and VectorCraft's own Preview checkbox, checked.](../../images/generated/vectorcraft-auto-dialog.png)
<!-- /shot -->
