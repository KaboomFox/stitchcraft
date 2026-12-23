# x/sew-order: hand-off (experiment M13.108, never merged)

Aim: rule 6 of the sewing order looks at a whole batch, by the distance between shapes, behind `auto_tour` (off).
Notes, readings and pictures: notes/order-work. Target folder: targets/x-sew-order.

## State
- Started from origin/main 569aa33c.
- Built: `crates/stitchcraft-engine/src/auto/neighbours/order/tour.rs`, switched on with `--set auto_tour=true`. Off, a photo sews byte for byte as before.
- First 4 photos (rule R's tracing), loose threads of 5 mm or more main -> new: 31 -> 18, 26 -> 13, 14 -> 10, 28 -> 18.
- Scripts: notes/order-work/{common,quick,trace_main,build.sh}. `SO_DEBUG=1` prints each turn and leg, `SO_KICKS=n` the shakes (both go before a proof).
