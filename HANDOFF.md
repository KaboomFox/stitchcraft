# M13.82 hand-off (delete before the pull request)

Step: a base piece that no automatic area lies on is left out. Brief:
`/home/claude/work/notes/m13.82-bare-base-prompt.md`. Notes, probe and pictures:
`/home/claude/work/notes/m13.82-bare-base-work/` (lost on a restart: the essentials are here).

## Done
- `crates/stitchcraft-engine/src/auto/neighbours/base.rs` `pieces()`: collects `areas`, the paint of every
  element of `Kind::Area` or `Kind::Part` (an automatic area, sewn as a fill or as its parts' columns/lines).
  After the speck and room-for-a-row checks, a piece is kept only when `area_of(intersection(piece, areas))
  > 0`; otherwise it counts in `bare`. `SC-I0909` adds "N piece(s) that no area lies on is/are left out.";
  with no piece left it says "No area of the design lies on a part wide enough for a base layer, ...".
- The measuring switch `M1382_KEEP` is removed (it was in the first commit, 008d3e99d, to measure main).
- Pictures (notes folder, pics/): sun-simple-before-after.png, sun-realistic-before-after.png,
  sun-simple-ray-zoom.png. Simple: gold base rows under every ray before, none after. Realistic: the same
  both ways (the base lay hidden under the rays). A thin strip of fabric shows where each ray meets the
  disc in both: the base never reached it (pieces lie 0.4 mm inside the rails).

## Learned by the lost run (2026-12-07), to re-check
- First rule "no FILL lies on it" opened 2 cover gaps on `docs/fixtures/glyphs-cut.svg` (letters whose areas
  sew as columns: their columns leave slivers where they meet) and moved TS-13B: hence the AREA rule.
- With the AREA rule: only stroked-line cases changed (suns, an L-shaped line, a T of 2 lines); every test
  picture, sheet, half, pear, lettered patch, 4 dogs, glyphs-cut and rules.svg identical; no gap.
- A ray that ends on the disc's edge or < 0.4 mm from it is one piece with the disc (closing): it stays.
- rules.svg's thickest spot at shifts 0/0.03/0.05/0.08 mm read 3.09/3.20/3.01/3.15 on main (spread 0.19).
- In docs, a `<!-- shot: ID -->` block needs its `<!-- /shot -->`, or `cargo xtask docs` eats the page.

## Measured on 2026-12-08 (main 66255938f with `M1382_KEEP=1` beside the branch)
92 designs: 13 test pictures, pear, lettered patch, 4 traced dogs, every test sheet and digitized half,
every SVG in docs/fixtures (read with auto), and code-built cases. Only these 6 change; the other 86
(glyphs-cut.svg, rules.svg, TS-13B and its half, the dogs among them) are identical in every measure.
No sliver, gap or fault appears; no jump thread is added; no thickest spot rises.

| Design | Stitches | Jump threads | Travel mm | Thread changes | Thickest fills | Sliver | Faults | Base pieces |
|---|---|---|---|---|---|---|---|---|
| sun-rays | **3183 / 2823** | **14 / 7** | **240.8 / 172.2** | 1 | **3.38 / 2.80** | 0.00 | 0 | **9 / 1** |
| sun-gap1 | **2773 / 2495** | **14 / 7** | **217.6 / 146.9** | 1 | **3.26 / 2.62** | 0.00 | 0 | **9 / 1** |
| lines-L | **1876 / 1773** | **2 / 0** | **87.2 / 30.0** | 1 | **3.10 / 2.80** | 0.00 | 0 | **2 / 1** |
| lines-T | **1841 / 1742** | **3 / 1** | **122.7 / 51.1** | 1 | **2.97 / 2.62** | 0.00 | 0 | **2 / 1** |
| sun-crossing.svg@0 | **3185 / 2842** | **14 / 7** | **378.5 / 151.4** | 1 | **3.42 / 2.93** | 0.00 | 0 | **9 / 1** |
| sun-round.svg@0 | **3189 / 2841** | **14 / 7** | **220.0 / 151.4** | 1 | **3.43 / 2.93** | 0.00 | 0 | **9 / 1** |

Noise (thickest fills at shifts 0 / 0.03 / 0.05 / 0.08 mm): rules.svg main 3.09/3.20/3.01/3.15 (spread
0.19), branch the same. sun-crossing.svg main 3.42/3.51/3.51/3.31, branch 2.93/3.09/2.87/2.78: a fall beyond
main's spread. Main moved to 5b0bdf035 (docs only): merge origin/main (merge, not rebase) before the PR.

## How to measure
Probe (never committed): copy `notes/.../probe_m1382.rs` to `crates/stitchcraft-svg/tests/`, then
`PROBE=cases,fixtures,pictures,halves,sheets,dogs [SAID=1] [ONLY=rules.svg SHIFTS=0,0.03,0.05,0.08]
cargo test -p stitchcraft-svg --test probe_m1382 -- --ignored --nocapture`, once with `M1382_KEEP=1`.
Columns: name, jump threads, moves, travel mm, thread changes, thickest fills, stitches, ms, largest sliver
mm2, cover faults, base pieces, base stitches, open gaps, thickest spot's place.

## Next
1. Table main vs branch, pictures of the sun (simple and realistic at scale 8), noise test on rules.svg.
2. REQ-AUTO-220 (after REQ-AUTO-028 in conformance/requirements.toml), cases in
   `crates/stitchcraft-engine/tests/suite/auto_bare_base.rs`, SC-I0909 registry text, docs, roadmap row,
   CHANGELOG, machine-testing row, shot `bare-base-sun`, docs/shots/api, prepush, draft PR.
