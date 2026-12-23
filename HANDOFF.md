# x/sew-order: hand-off (experiment M13.108, never merged)

Aim: rule 6 of the sewing order looks at a whole batch, by the distance between shapes, behind `auto_tour` (off).
Notes, readings and pictures: notes/order-work. Target folder: targets/x-sew-order.

## State
- Started from origin/main 569aa33c.
- Built: `crates/stitchcraft-engine/src/auto/neighbours/order/tour.rs`, switched on with `--set auto_tour=true`. Off, a photo sews byte for byte as before.
- First 4 photos (rule R's tracing), loose threads of 5 mm or more main -> new: 31 -> 18, 26 -> 13, 14 -> 10, 28 -> 18.
- All 73 photos of rule R's tracing (2026-12-23): loose threads of 5 mm or more, tour (label `t3`) against main: pets, textured and others each about 40 % fewer
  (table: `show.py main t3`), no photo with more, no thread change more. The tour's own count of loose legs is what is sewn: what is left is real gaps.
- Lead's hard condition: no spot over 4 fills. Cause of b10 (3.8 -> 5.4), p8, k09, k01: ONE fill goes through its own narrow neck up to 5 times, back and
  forth; how often depends on where it starts and ends (chance: main has it on other photos: p20, dog-running, k08). The cap can't take a way from one side of a neck to
  the other (it would cut the run); its budget did not run out. General rule built: `pipeline/calm.rs`, on with env `SO_CALM=2`: a fill that lays more than 2 fills of its
  own thread on a spot is sewn again from other starts and ends near its neighbours, still over 3: from anywhere, and the least thick is kept. First 11: no spot over 4 but
  p20 (5.0 in main too, 5 shapes on one spot). Labels: c2 = tour + this rule (stitch-t7), chain3.sh.
- Logos, patches, text: loose + stops 155 -> 140: no harm, little gain. `images` set and main's tracing (P): about -40 % as well.
- Second guard built (`pipeline.rs` `plan`, env `SO_GUARD=4`, experiment state in `auto/thick.rs` `again`): a design that still sews over 4 fills is planned again with today's
  order in the turns of the shapes on that spot, then in every turn; the least thick is kept. p10 4.1 -> 3.5 (19 loose, main 26), p20 5.0 -> 4.5. Label g1 = tour + calm + guard (stitch-t8).
- p20 is a separate fault, also in main (5.0): strips about 1 mm high along the photo's top edge, 5 shapes each reaching 1 mm under the next, all rows level: look/p20.png.
- The lead looked at sheets/pets (12 pets, main | c2) and approved the pictures.
- A drawn start or end point stands (tour.rs `doors`).
- Each part alone, 73 photos of R (labels in reads.json; `show.py main gaps noends t3 calm angles both c2 g1 s1`): gaps between outlines alone (`SO_RUNS=0`) about -36 %;
  with runs under later shapes known and the ends told -40 %; ends not told `noends`.
- Row angle per area (`angles`, `both`): no loose thread fewer, 2 to 5 % more stitches, spots up to 5.1. By eye (sheets/angles): restless on fur, a little clearer on the sails.
  Not to be taken.
- `standout.py` counts the mm of loose thread that show, by contrast. `SO_STANDS=1` (label s1, chain6.sh, stitch-t9): the tour prefers threads that stand out less.
- Runs: notes/order-work/chain1.sh (labels t3 = tour, gaps = SO_RUNS=0, angles, both); `why.py` says what each loose thread left is; `sheet.py` makes the pictures.
- Scripts: notes/order-work/{common,quick,trace_main,build.sh}. `SO_DEBUG=1` prints each turn and leg, `SO_KICKS=n` the shakes (both go before a proof).

## Chosen (2026-12-23, label `vc`; `--set auto_tour=true` alone turns all of it on, no variable needed)
1. Tour over the turn: gaps between outlines, runs under later turns, starts and ends told. A thread that shows costs 15 when short, 100 from 4.5 mm; a turn keeps today's
   order where the new one would leave more threads that show (else letters in 2 lines are sewn to and fro: patches qp09, qp12).
2. A fill that alone lays over 3.25 fills on a spot is sewn again from other starts and ends (`pipeline/calm.rs`). At 2.0 for every fill (label c2, g1) it added short threads to logos.
3. A design still over 4 fills is planned again: the fills on the spot sewn the least thick way, then today's order in their turns, then in all (`pipeline.rs` `plan`).
73 photos of R, main | new: loose pets 567 | 341, textured 686 | 424, others 476 | 296; short + loose + stops 3118 -> about 2520; engine's thickest: 5 photos over 4 -> 1 (p20 5.0 -> 4.3).
Logos, patches, text: as many threads as main. Not kept: row angle per area; `SO_STANDS` (threads that stand out less: strong contrast 2 to 8 % fewer mm, threads 10 % longer, same number).
Variables left for measuring: SO_ENDS=0, SO_RUNS=0, SO_CALM=0, SO_GUARD=n, SO_SHORT=n, SO_STANDS=1, SO_KICKS=n, SO_DEBUG=1.

## Final numbers and what is open
- `show.py main vc`, `thick.py main vc`, `shorts.py main vc`, `standout.py main vc`, `timing.py`; sheets in notes/order-work/sheets (pets, photos, real, designs, angles). stitch-t13 = this branch.
- main's own tracing (P): pets 633 | 380, textured 742 | 448, others 574 | 356. `images` (31 older traced photos): 1612 | 1070, over 4 fills 4 | 0.
- Planning time, 73 photos, processor seconds: 160 | 200 (x1.25), median x1.04, but over x1.5 on some (p20 x6.4: 4 plans; p16, b20, p4: many ways tried for one fill). To do in the proof:
  plan again only from the order on, share what was generated, a limit to the ways tried.
- Letters in 2 lines are still sewn to and fro on qp09, qp10, qt05 with as many threads: worse by eye. So: photos only (`--style photo`), logos, patches and text keep today's order.
- Not started: requirements, cases, docs, budget cases. `again` in auto/thick.rs keeps state in thread_locals: arguments in the proof. The row angle (`angles.rs`) and SO_STANDS go out.

## Added brief (lead, 2026-12-23): C's newest release (audit/zigzag/v0.1.27, read only, method not code). Report each part alone and all together
1. Tour alone (gaps between outlines, 2-opt under rule 1), against tour with starts and ends chosen: measure both.
2. Travel out of sight known while ordering (C asks it of the 12 nearest: 1,936 -> 1,643 trims). Ours: `tour.rs` finds the runs under later turns for all pairs.
3. Row angle per traced area (C: of 6 angles, at least 30 degrees from the neighbours', the one that cuts the area into the fewest stretches of rows):
   own setting; judge by eye too (restless on fur?).
