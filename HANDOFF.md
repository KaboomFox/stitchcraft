# M13.108 proof: STATE
- 06:25 worktree wt/order-proof made from origin/main 569aa33c, branch m13-photo-order. Reading the experiment.
- 06:55 tour split into order/tour.rs + tour/{search,cover,legs}.rs (written, not compiled); next: pipeline calm/again, profile p20 p0
- 07:15 callgrind of main on p20: digitizing 74 % (areas reaching under neighbours 56 %), generating 21 %. So planning again shares: under.rs `Known` (areas), pipeline `again.rs` (generated fills, whole Sewing when the order stays).
- Design: auto_tour set by the photo preset only; Sewing.whole = fills told by the order; calm skips drawn starts/ends; REQ ids 240-243; expanded design = first order (documented), Held unchanged.
- 07:40 all wired, compiles (temporary eprintln + OP_TRIES in calm.rs/again.rs; clean copy /tmp/calm-clean.rs). Building to compare with vc.
- 08:00 stitch-p1 (tries unlimited, OP_TRIES=99): ALL 73 photos byte for byte the experiment's vc. Next: bound the tries from the logs (sewn/*-p1.log TRY lines), then time.
