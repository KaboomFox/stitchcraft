# x/sew-order: hand-off (experiment M13.108, never merged)

Aim: rule 6 of the sewing order looks at a whole batch, by the distance between shapes, behind `auto_tour` (off).
Notes, readings and pictures: notes/order-work. Target folder: targets/x-sew-order.

## State
- Started from origin/main 569aa33c.
- Built: `crates/stitchcraft-engine/src/auto/neighbours/order/tour.rs`, switched on with `--set auto_tour=true`. Off, a photo sews byte for byte as before.
- First 4 photos (rule R's tracing), loose threads of 5 mm or more main -> new: 31 -> 18, 26 -> 13, 14 -> 10, 28 -> 18.
- Scripts: notes/order-work/{common,quick,trace_main,build.sh}. `SO_DEBUG=1` prints each turn and leg, `SO_KICKS=n` the shakes (both go before a proof).

## Added brief (lead, 2026-12-23): C's newest release (audit/zigzag/v0.1.27, read only, method not code). Report each part alone and all together
1. Tour alone (gaps between outlines, 2-opt under rule 1), against tour with starts and ends chosen: measure both.
2. Travel out of sight known while ordering (C asks it of the 12 nearest: 1,936 -> 1,643 trims). Ours: `tour.rs` finds the runs under later turns for all pairs.
3. Row angle per traced area (C: of 6 angles, at least 30 degrees from the neighbours', the one that cuts the area into the fewest stretches of rows):
   own setting; judge by eye too (restless on fur?).
