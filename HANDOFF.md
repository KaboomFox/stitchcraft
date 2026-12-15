# Hand-off: M13.99, a letter's small piece is kept (PROOF lane)

Brief: `/home/claude/work/notes/specks-rule-proof-prompt.md`. Experiment: branch `x/letter-joins`, HANDOFF section 7,
commit fadad008 (`SC_X_SPECKS=keep`). Base: origin/main c48086ce (M13.98 merged).

## The rule

A speck (an automatic area or part under its smallest area) that shares no edge with an automatic area sews as
drawn when it is at least 0.3 mm wide on average (its area over its length, the longest distance between 2
points of its outline) and lies within 1 mm of a part its own shape keeps. Any other is left out (`SC-I0905`).

## Done

- Code: `specks.rs` (`placed`, `piece`, `apart`, `PIECE_WIDTH`, `PIECE_NEAR`), `Shapes::same_shape`. A piece is
  measured against every part its shape keeps (`Shapes::known`): areas' regions and narrow parts' rows/lines.
  Area regions alone (the experiment's measure) missed a dot over a stem that sews as rows (a piece of its own).
- Cases: suite `auto_neighbours::req_auto_008_*` (dot, stop, thin stem, sliver, far spot), unit
  `specks/tests.rs` (both bounds exactly, hole, other shape, apart both ways, budget). Hand mutants: 14 of 14
  caught (`notes/letter-pieces-work/mutants.txt`).
- Requirement REQ-AUTO-008, registry SC-I0905, design page section "A letter's small pieces", user page,
  diagnostics table, roadmap M13.99, machine-testing row, fixtures README, CHANGELOG, shots declared.
- Numbers (`notes/letter-pieces-work/perpic.txt`): 11 of 45 design pictures change (8 logos, 2 text, 1 patch),
  the experiment's 11. Thickest higher on none. Medians main | rule | C: logos bare 0.38 | 0.22 | 0.56, small
  text bare 0.43 | 0.41 | 1.55; text small text bare 0.69 | 0.38 | 0.19. ql09 bare 0.0773 -> 0.0794 % (one
  gold spot of 0.16 mm² kept, its tail rows reordered). Corpus: 1,455 texts identical to M13.98's by hash.

## Next

- `cargo xtask docs`, `shots`, look at the pictures, conformance (goldens), engine tests, auto_photos
  release, prepush, PR.
