# Hand-off: photos keep their fine detail, and look-alike parts are laid alike (M13.109)

The rule was accepted from an experiment outside the repository. It lives in `apps/stitchcraft-cli/src/photo/` alone, so
logos, patches and text can't change.

- `sheet.rs` averages, `pick.rs` 8 threads all together (hue apart), `lay.rs` joins by price at 8 pixels to the millimetre,
  `look.rs` places that look alike, `alike.rs` the last step.
- Next: compare with the scripts on the 73 photos, then the requirements (REQ-CLI-028, 031 restated, 032, 033 new), cases on
  drawn pictures, docs, the pear's picture, changelog, roadmap row, prepush, draft pull request.
