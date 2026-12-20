# HANDOFF: m13-row-ends (PROOF lane, M13.102)

Brief: `/home/claude/work/notes/row-ends-proof-prompt.md`. Experiment: branch `x/fill-stitch`, `SC_X_FILL=ends,split`.
Build folder `/home/claude/work/targets/row-ends`, notes `/home/claude/work/notes/row-ends-work`.

## Built so far

- `clear_row_ends` (tatami, StitchCraft's own, off by default): `generators/tatami/stitches.rs` (`clearance`,
  `CLEAR_SHARE`, `CLEAR_MOST`, `split_ends`), `Stitching::clear_ends`.
- `auto_clear_row_ends` (automatic digitizing, on by default): `auto/fills.rs::turning` sets `clear_row_ends` on the
  fills it makes (moved out of `auto/mod.rs`, which is at the 1,500-line limit). The outline round a fill drops it.
- Requirements `REQ-FILL-TAT-024`, `REQ-AUTO-230` (numbers still the experiment's).

## Found (notes in row-ends-work/shift and row-ends-work/thick)

- The 0.1 mm shift: on main the turn rule (`turned`, REQ-FILL-TAT-014) takes a stitch of a few hundredths at a row's
  start or end, between 2 stitches running opposite ways, for a turn, and moves its points apart: the row's end point
  goes up to 0.15 mm past where the row ends. With the rule that stitch doesn't exist, the row ends where its
  segment and pull say. The design's box changes by that much, and centring moves the picture by half of it, which
  the 0.1 mm grid of a machine file rounds to 0.1. Typed qt09 (lumthimo 4.5 mm): main's l starts its top row 0.118 mm
  left of its end, pushed out from (-0.320) to (-0.438) by a 0.064 mm first stitch.
- Thickest on photos: with the cap off (`auto_thick_cap_fills=50`), the exact thread at the engine's thickest spot is
  the same or lower with the rule (k21 6.376 -> 6.327, k01 7.541 -> 7.393), total thread +0.01 % / -0.08 %. The rises
  come from the measure's steps (k01-3: same exact thread 5.130 in the window, engine +0.09) and from the cap's other
  choices.

## Next

Cases (stitches.rs tests, fills tests, a cli fixture case off = main's file), goldens, docs, numbers.
