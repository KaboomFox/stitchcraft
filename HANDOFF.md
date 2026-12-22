# Hand-off: docs-refresh

Brief: bring the repository's docs up to date and make them plain. Docs only.

- Part 1 (ROADMAP.md, status marks in docs/src/plan/roadmap.md): written.
- Part 2 (README.md, docs/src/README.md, user/README.md, install, 4 tutorials): written. `cargo xtask docs` has to
  fill in the empty `<!-- shot: ... -->` figures and then `docs --check`, `prose`, `typos`, `shots --check`.
- First pull request: parts 1 and 2. Second: parts 3 (other pages) and 4 (pictures).
- Known stale for part 3: user/stitches/automatic.md (rows by default since M13.97: the logo style and Prefer satin sew no
  satin unless `auto_narrow_rows=false`; `auto_short_stitches` defaults to `knots`; `--subject` exists), how-to/README.md
  (lists missing guides, "planned" ones of done milestones), SUMMARY.md nesting of the cut-out guide.
