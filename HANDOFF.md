# Hand-off: photos keep their fine detail, and look-alike parts are laid alike (M13.109)

The rule was accepted from an experiment outside the repository. It lives in `apps/stitchcraft-cli/src/photo/` alone, so
logos, patches and text can't change.

- `sheet.rs` averages, `pick.rs` 8 threads all together (hue apart), `lay.rs` joins by price at 8 pixels to the millimetre,
  `look.rs` places that look alike, `alike.rs` the last step.
- `commands/plan.rs` lays a photo again, twice at the most, while it takes more than 9 thread changes (`SC-I1210`, REQ-CLI-034).
- Requirements 028, 031 to 034 written, cases on drawn pictures written; the frozen sums in `photo/tests.rs` are to be filled in last.
- Next: every photo of the set again, sewn, the 10 worst in rounded spools beside main; docs (design page, how-to, changelog, roadmap
  row M13.109), the pear's picture, prepush, draft pull request.
