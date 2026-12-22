# Playbook: add a stitch type

A stitch type touches several registries, but each touch is small. Follow the steps in order; the
gates catch anything you miss.

1. **Design page first.** Add or extend the section in `docs/src/design/algorithms/` with: purpose,
   parameters (registry keys; Ink/Stitch names where they exist), the algorithm in your own words,
   properties, diagnostics, references. Never copy code ([ADR-0012](../design/adr/0012-read-dont-copy.md)).
2. **Requirements.** Add `REQ-…` entries to `conformance/requirements.toml` with `status = "planned"` and
   the milestone.
3. **Cases.** Add cases under `conformance/cases/<area>/`: typical shapes, the degenerate corpus entries
   that matter, and one case per diagnostic. They fail for now — that is the point.
4. **Module.** Create `crates/stitchcraft-engine/src/generators/<name>/` with `mod.rs` (the
   `Generator` impl), `params.rs` (the `params!` block, doc comments as help text) and `tests.rs`.
   Keep files under 800 lines; split by concern (sampling, routing, compensation).
5. **Register** the generator in the generator table and its params in the registry list (one line
   each). A tartan or a gradient fill sews in more threads than its element's own. Its generator puts each
   run's thread in `Stitched::colours`, with whether the run ends a colour block, which a trim follows when
   `trim_after` is on. The sewing order reads its threads from the element's shape and settings, in
   `generate::colours`
   ([several threads in one element](../design/engine-pipeline.md#several-threads-in-one-element)).
   Give the type every setting that Ink/Stitch gives it, the shared ones too, such as
   `max_stitch_length_mm` or the underlay's. Once the engine sews the type, `cargo xtask docs --check`
   fails on each registered row of the [compatibility contract](../design/inkstitch-compat-contract.md)
   that gives the type its key while the key's declaration leaves the type out. Add the type to that
   declaration's stitch types. Where Ink/Stitch's sewing of the type doesn't read the setting, give the
   reason in an `[[unapplied]]` entry of `conformance/inkstitch-params.toml` instead
   ([the contract check](../design/params.md#completeness-req-prm-001)).
6. **A rule of the plan.** A requirement of the areas `plan` or `route` is on the
   [list every run must exercise](../design/conformance.md#codes-and-rules-every-run-must-exercise). Mark
   the code that applies it with `reach!("REQ-…")`, at a place its cases pass through.
7. **Make the cases pass.** Run `cargo xtask conformance --filter <area>`. Switch the requirements to
   `active`.
8. **Docs.** `cargo xtask docs` regenerates the parameter pages. Write the user-facing page in
   `docs/src/user/stitches/` (what it is for, when to use it, two or three declared shots) and run
   `cargo xtask shots`. The page claims the type under its title with `<!-- stitch-types: <id> -->`.
   Once the engine sews the type, `cargo xtask docs --check` fails until one page claims it and shows
   at least two pictures.
9. **Gate.** `cargo xtask prepush`, then open the PR with the roadmap step id. CI runs every gate
   (`cargo xtask ci`) on it. A test sheet drawn as a design is
   checked mirrored, turned and drawn again too (`tests/suite/transformed.rs`; a new test file of the engine goes in `tests/suite/` with a `mod` line in
   its `main.rs`). The type's sheet must sew the same
   whichever way it is drawn.
10. **Ink/Stitch's fonts.** The glyph differential lists the glyphs of a type StitchCraft doesn't sew yet. Once
   it sews the type, they are compared, and the nightly sample and the weekly run of every glyph sew them
   in both programs (`conformance/inkstitch/README.md`).
11. **Sew-out.** If the type is new to the machine, list it for the next machine checkpoint (TS-11).
<!-- shot: testsheet-ts-11a -->
![TS-11A as it will sew: 4 bands of the new strokes and satins, most of them hooks that run straight and then turn down, in rows that turn back on each other. At the top, in green, 9 zigzag strokes in 3 rows, narrow to wide, and a straight one whose stitches slant. Under them, in red, E-stitches along the sides of a square and round 4 circles, over the lines that place and tack down the appliqué fabric. Then, in blue, 6 S-stitches in 2 rows, 6 and 10 mm wide. At the bottom, in gold, zigzag satins beside satin columns in 2 rows, 4 and 8 mm wide, and one more under them. Jump threads join the samples in each band.](../images/generated/testsheet-ts-11a.png)
<!-- /shot -->

*A test sheet samples each new stitch type.*

