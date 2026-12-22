# Playbook: add or change a parameter

1. **Name it.** If Ink/Stitch has the same parameter, use its attribute name and meaning, and the default
   it sews for a file that sets none ([naming rules](../design/params.md#naming-rules)). Otherwise follow
   the same style.
2. **Declare it** in the generator's `params!` block: kind, default (written as a design stores it),
   range or options, section, visibility condition, origin, and the doc comment — the help users will
   read, so write it for an embroiderer and mention the visible effect. A new declaration (a new
   `…Params` struct) also gets one line in `stitchcraft_engine::registry::PARAMETERS` and its generated
   page a line in `docs/src/SUMMARY.md` (`cargo xtask docs --check` says which).
3. **Use it** through the typed struct; never read raw `ParamSet` values in a generator.
4. **Test it:** a conformance case where the parameter changes the result in the documented direction,
   plus a property test if it has a monotonic effect.
5. **Check limits:** the plug-in test fails if the family's VectorCraft manifest would exceed 64
   parameters, which every VectorCraft release takes. If it does, discuss moving rarely used parameters to a
   preset, or a group: VectorCraft 0.14 takes 256 parameters, 64 of them outside groups.
6. **Regenerate docs:** `cargo xtask docs` writes the reference page, the JSON Schema and the
   compatibility contract's StitchCraft column, and checks the declaration against the contract. An
   Ink/Stitch parameter needs a compatible type and the default Ink/Stitch sews, and a deliberate
   difference needs an entry in `conformance/deviations.toml`. Its declaration must also apply to each
   stitch type that StitchCraft sews among those its contract rows give it, unless an `[[unapplied]]`
   entry in `conformance/inkstitch-params.toml` gives the reason
   ([the contract check](../design/params.md#completeness-req-prm-001)). Add a before/after shot if the
   effect is visual.
7. **Changing** an existing parameter's meaning, unit or default is a breaking change: add a migration
   and a case with old input, and a changelog line.
<!-- shot: vectorcraft-auto-dialog -->
![The StitchCraft Auto dialog in VectorCraft. The settings of automatic digitizing's rules are in sections named Stitches by shape, from Stitch to Narrow parts as rows, Neighbours, from Overlap to Leave out the background, and Base layer. A section Preview comes last, with its drop-down at auto. Each row has a label with a field, a drop-down or a checkbox, and a button after a field or a drop-down opens the setting's help page. At the top right are the OK and Cancel buttons and VectorCraft's own Preview checkbox, checked.](../images/generated/vectorcraft-auto-dialog.png)
<!-- /shot -->

*A new parameter appears in a dialog like this one, with the label, unit and help of its declaration.*

