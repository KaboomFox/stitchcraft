# HANDOFF M13.132: loose threads that cross the picture (EXPERIMENT; branch x/jump-over, wt/jump-over, targets/jump-over)
Switches: `SC_X_OVER=word,word` in one binary, none = main. `under`: small parts whose thread comes back in one area sew before it
(their holes stay open in `layers.rs`, a wish in `order.rs`), so its fill covers the threads between them. `own`: a hidden run may
also cross its own colour sewn before. `far`: a run up to 3 times the way + 30 mm.
Notes folder: draw.py (36 faces, a = decide, b = confirm), run.py (sew, table, stops), sheet.py (original | ways), build.sh.
- 01:07 faces a, 100 mm, stops off: thread over another colour main 1614 mm / 167 cuts; under 896 / 124; own,far 1516 / 154; under+own+far 462 / 78. bin/j1.
- Seen on the first sheets (a, 100 mm): where the dark thread goes first the face is clean (a00 a12 a14 a24 a30 a34). Worse: thin details
  (lashes, brows) sew thinner, their edges under the fill; the base layer then sews in the DARK thread under a white face (a10 a12 a34).
  Not reached: faces with an outline of the same dark thread (a02 a04 a06 a16 a18 a20 a32). Next: why, base layer, edges.
- 01:15 bin/j2 (a detail must be smaller than the area round it): a, 100 mm: over 1614 -> 278 mm, cuts 167 -> 58, changes 55 -> 52, stitches +2 %. Base layer lands in the dark thread on 5 of 18.
- 01:20 all 18 looked at (sheets/a100x-*): clean where the dark thread goes first. Still open: a04 a20 a32 (dark last, because `wished` pairs
  "column after its fill" outvote), a08 a14 a16 (thread crosses the muzzle). Base off on all adds 13 % stitches and 1 spot of 4.5 fills:
  only where the base would be dark. Next build j3: drop the contrary wishes, base off when it would be darker.
- j4: a hole stays open when its thread has another part anywhere in the design (was: in the same area); see sheets/a100j4-*
