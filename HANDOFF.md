# HANDOFF: x/letters-stack (EXPERIMENT, never merged)

The question: each lettering rule stopped today for a few jump threads, measured alone with columns' ends as
drawn. With the ends chosen by the order (x/column-ends), which of them now hold? Stacks:

- A main (everything off, ends as drawn); B ends chosen (`SC_X_ENDS=end,rail,ahead,pen`);
- C = B + slanted ends (b, `flat`) + hole cut (c, `hole`); Cb, Cc: each alone on B;
- D = C + slab serif (a, `slab`); Da: slab alone on B;
- E = C + even zigzag on open columns below 2.5 mm, rings left out (`SC_X_RING=off`);
- F = E + rings (area rings among them) at 2.5 mm; F5 = E + rings below 5 mm (open columns stay at 2.5);
- G = everything that held.

A stack holds on a sample when it leaves no more jump threads than A, reads no thicker than A by more than
0.36 fills at the median, and sews no more than 5 % more stitches.

## Status (stopped early by the coordinator, work in progress)

1. Merged: x/column-ends + origin/m15.19-even-zigzag (26514aa67) + origin/m15.6-ends-serifs (195d13a3e); rules a (slab, from the kept code), b (flat), c (hole) behind `SC_X_RULES`, the ring bound behind `SC_X_RING`.
2. Measured: stacks A, B, Cb, Cc, C, Da, D, Eb, E, F, F5, Fr, Fr5, G (table below). Holds: b (flat) and c (hole, a no-op on these texts), rings at 2.5 and 5 mm (same numbers); fails: a (slab) on serif 8 (23 jumps against 22, SC-W1128 3 against 1); even zigzag on open columns holds alone on B (Eb) but not with b (E: serif 8 23, sans 8 24 against 22, 23).
3. G as run = B + flat + hole + rings 2.5 (no open even zigzag): holds everywhere. G2 (B + hole + open even + rings, no flat) was running when stopped: not in the table.
4. Done on 2026-12-10: the sew files and the pictures (below). G for the sew files is B + slanted ends (`flat`) + rings at 2.5 mm; the hole cut is left out, as `main` leaves it out since M15.6 merged (it changed nothing on these texts).
5. Next: the owner sews the four files. Then M13.83 (the order chooses each column's end) in the proof lane.

## The sew files (2026-12-10)

One pair of files per face, since one file cannot hold six texts in 150 mm: the sample text at capitals 6, 8 and
16 mm, baselines 1.5 capitals apart, texts 4 mm apart, one colour. `probe_sheet.rs` writes them to `$SHEET_DIR`
(Cargo sets `OUT_DIR` itself for a test, so the probe reads another name). Runner: `sheet.sh` in the notes folder.

- A: no switches, `EVEN=0:false`.
- G: `SC_X_ENDS=end,rail,ahead,pen SC_X_RULES=flat SC_X_RING=2.5 EVEN=2.5:false`.

| file | size mm | stitches | jump threads | jump travel mm | thickest median (max of 4) |
|---|---|---|---|---|---|
| letters-A-main-serif.pes | 97.8 x 133.4 | 9546 | 92 | 1285 | 3.37 (3.45) |
| letters-G-new-serif.pes | 97.8 x 133.4 | 9528 | 84 | 1138 | 3.40 (3.47) |
| letters-A-main-sans.pes | 108.0 x 134.1 | 10546 | 80 | 1345 | 3.44 (3.45) |
| letters-G-new-sans.pes | 108.0 x 134.1 | 9880 | 75 | 1244 | 3.26 (3.28) |

Single letters, A against G (stitches / jump threads / thickest): sans C 16 mm 453 / 0 / 2.80 (a fill and a
run) against 188 / 0 / 1.86 (one satin column, ended flat at its cuts); serif s 16 mm 176 / 0 / 3.01 against
150 / 0 / 2.19; sans o 8 mm 78 / 0 / 2.36 against 75 / 0 / 1.84 (the ring's seam no longer sewn twice); serif o
8 mm 70 / 0 / 2.32 against 69 / 0 / 1.87; sans k 16 mm 215 / 1 / 3.01 against 199 / 0 / 3.38 (thicker where
its arms meet the stem); sans 4 16 mm 264 / 0 / 2.92 against 264 / 0 / 3.01.

The serif face at 6 mm sews as runs only (31 runs, no satin) on both, as on `main`.

## The ring rule alone (2026-12-10)

`x-notes/rings/rings.py`: circles stroked 1.0 to 4 mm wide, 6 to 20 mm across, planned with `stitch plan --auto`
as main sews them and with `--set auto_even_zigzag_below_mm=5`. Thread laid 0.4 mm wide over the ring itself.
Main against even: most thread in any 1 mm2 (mm, the worst of 25 placements of the cells) / needle holes per
mm2 / bare ring %:

| ring | thread in 1 mm2 | holes | bare % |
|---|---|---|---|
| 12 mm, 1.5 wide | 10.9 / 9.2 | 9 / 9 | 0.9 / 1.0 |
| 8 mm, 1.5 wide, a filled ring | 10.4 / 7.9 | 10 / 9 | 0.4 / 0.5 |
| 6 mm, 1.2 wide | 11.6 / 11.0 | 10 / 10 | 1.3 / 1.2 |
| 20 mm, 1.5 wide | 9.7 / 9.4 | 8 / 8 | 0.3 / 0.4 |
| 12 mm, 2.0 wide | 10.4 / 9.5 | 10 / 14 | 1.1 / 1.1 |
| 12 mm, 2.4 wide | 10.2 / 10.0 | 9 / 14 | 1.3 / 1.3 |
| 12 mm, 3.0 wide | 10.0 / 10.2 | 9 / 13 | 1.4 / 1.5 |

The two look the same and cover the same. Below 2 mm wide the even zigzag piles less thread at the seam;
from 2 mm, where main's column changes (216 stitches against 200 at 1.8 mm), there is no gain and more needle
holes fall in one square millimetre. So 2.5 mm is too high a bound by this: the gain ends where the column
changes at 2 mm. A stroke 1.0 mm wide sews as one run on main (59 % of the ring bare): not this rule's.

Other closed outlines and open columns (`x-notes/rings/closed.py`), main against even, most thread in 1 mm2:
square 1.5 mm wide 12.3 / 11.9, triangle 9.9 / 9.0, hexagon 10.3 / 8.7, star 13.6 / 13.5, oval 11.2 / 8.6, heart
13.5 / 13.8, drop 9.5 / 9.6; at 2.4 mm wide square 14.5 / 14.9, star 16.8 / 15.4, oval 12.3 / 10.2, the rest within
0.4. Bare stroke the same within 0.5 points on every one. Open columns of the ten shapes with the bound at 5 mm:
moves the same or one fewer, thread within 1.5 mm either way. Verdict given to the owner on 2026-12-10: the ring
rule is not worth a step; the setting stays off by default.

## Ten invented shapes, main against the newest (2026-12-10)

`x-notes/shapes/shapes.py` writes the drawings, `run.sh` plans each with `stitch plan --auto` three ways
(main: `SC_X_RULES=flat`; ends: + `SC_X_ENDS=end,rail,ahead,pen`; newest: + rings at 2.5 mm). Moves without
sewing counted from the files / their travel in mm / thickest fills (`stitch inspect`, one placement):

| shape | main | newest |
|---|---|---|
| tree | 7 / 134 / 3.99 | 4 / 60 / 3.84 |
| flower | 12 / 192 / 4.44 | 11 / 90 / 4.12 |
| snowflake | 17 / 188 / 3.70 | 14 / 144 / 3.92 |
| dashes | 12 / 194 / 2.47 | 11 / 129 / 2.47 |
| anchor | 4 / 80 / 3.79 | 3 / 45 / 3.80 |
| block-letters | 10 / 249 / 3.88 | 10 / 186 / 3.73 |
| stripes | 7 / 93 / 1.94 | 7 / 66 / 1.94 |
| fence | 12 / 295 / 4.27 | 12 / 282 / 4.33 |
| chevrons | 5 / 73 / 2.28 | 5 / 73 / 2.28 |
| web | 3 / 43 / 4.00 | 4 / 48 / 3.98 |

All ten: 89 to 81 moves, 1541 to 1123 mm. The ends alone bring all of it; the rings change only the web's
travel. The web is the one that gets worse (one more move, 5 mm more): spokes and closed rings as strokes.
The stripes still sew every bar the same way: 66 mm where back and forth would need about 30.

## Correction (2026-12-10): A is not main since M15.6 merged

A (every switch off) is `main` before #402. `main` since d1b184a59 ends slanted strokes flat, so its true
baseline here is M: `SC_X_RULES=flat` alone, `EVEN=0:false`. What G adds over M is the ends chosen by the
order and the rings at 2.5 mm, nothing else. Sew sheets, M against G:

| sheet | stitches | jump threads | jump travel mm | thickest median (max of 4) |
|---|---|---|---|---|
| serif | 9542 / 9528 | 92 / 84 | 1285 / 1138 | 3.37 (3.45) / 3.40 (3.47) |
| sans | 9937 / 9880 | 81 / 75 | 1335 / 1244 | 3.28 (3.35) / 3.26 (3.28) |

Words alone, M against G (stitches / jump threads / travel / thickest): sans Camp 16 965 / 3 / 38.1 / 3.27
against 965 / 3 / 36.2 / 3.15; sans café 16 761 / 4 / 56.1 / 2.63 against 784 / 3 / 37.2 / 2.90; sans Elk 16
515 / 3 / 41.2 / 3.27 against 510 / 2 / 29.8 / 3.38; serif Elk 16 706 / 9 / 97.9 / 2.86 against 691 / 7 / 75.3 /
2.83; sans Lakeside 8 688 / 6 / 46.6 / 2.77 against 698 / 7 / 49.2 / 2.77; serif Lakeside 8 753 / 4 / 21.6 /
2.99 against 739 / 3 / 16.1 / 3.00; sans 1984 8 398 / 3 / 15.1 / 2.99 against 381 / 2 / 14.1 / 2.24; sans k 16
204 / 1 / 10.2 / 3.09 against 199 / 0 / 0 / 3.38 (needle holes per mm2 9 against 13); serif s 16 170 / 0 / 0 /
2.92 against 150 / 0 / 0 / 2.19. The sans é's accent is joined to its letter by a sewn stitch with G (0.63 mm
past the outline) where M leaves a jump thread.

The table "Measured against the outline" below compares A with G: its C and c rows show M15.6's change, not G's.

## Measured against the outline, without sewing (2026-12-10)

`probe_sheet.rs dump` writes each of `WORDS` as its outlines and stitches in the same millimetres;
`cover.py` in the notes folder lays thread 0.4 mm wide over the outline. A against G, letters at 16 mm:

| letter | bare letter % | widest bare spot mm | farthest thread past the edge mm | needle holes per mm2 |
|---|---|---|---|---|
| sans C | 0.0 / 3.1 | 0.00 / 0.18 | 0.31 / 0.42 | 16 / 6 |
| sans c | 0.0 / 3.6 | 0.00 / 0.20 | 0.28 / 0.42 | 15 / 6 |
| sans é | 2.2 / 2.9 | 0.21 / 0.25 | 0.61 / 0.63 | 9 / 8 |
| sans k | 0.6 / 1.1 | 0.14 / 0.16 | 0.43 / 0.43 | 13 / 13 |
| sans s | 4.0 / 5.1 | 0.21 / 0.25 | 0.41 / 0.41 | 9 / 9 |
| serif s | 5.0 / 4.9 | 0.38 / 0.27 | 0.31 / 0.39 | 14 / 8 |
| serif k | 0.9 / 0.9 | 0.22 / 0.22 | 1.15 / 1.15 | 9 / 9 |

The flat ends' last stitches reach no farther past the edge than a satin's sides do (the pull compensation).
The sans k's joint has as many needle holes with G as on `main`; `main`'s sans sheet has spots with 18 per mm2.
Found on `main` too, not from these rules: the serif k has thread 1.15 mm past its outline.

## What was built

1. Branch from x/column-ends (457dc9d84), merged `origin/m15.19-even-zigzag` (26514aa67) and
   `origin/m15.6-ends-serifs` (195d13a3e). Docs conflicts keep this branch's side; code merged by hand in
   `auto/columns.rs` (the ring's `closed` and the flat ends' `kept` both kept).
2. Run-time switches (all off when unset, as on main):
   - `SC_X_ENDS` (x/column-ends): the order chooses an open column's ends (`pipeline/ends.rs`).
   - `SC_X_RULES=flat,hole,slab`: (b) M15.6's slanted ends (`auto/flat.rs`), (c) M15.6's hole cut
     (`auto/corners/opened.rs`), (a) the slab serif left out of M15.6, brought back from its kept code as
     `auto/slab.rs` (`auto::x_rule`).
   - `SC_X_RING=off|MM`: the even zigzag's bound for rings (`auto::x_ring`, `satin_settings::even_zigzag`);
     unset follows `auto_even_zigzag_below_mm`.
   - The even zigzag itself: element settings `auto_even_zigzag_below_mm`, `auto_even_zigzag_open`
     (`stitch lettering --set`, or the probe's `SETTINGS=label:bound:open`).
3. Probes: `apps/stitchcraft-cli/tests/probe_stack.rs` (the table's rows, with `SC-W1128` and the parts
   digitizing makes) and `probe_sheet.rs` (the sew sheet and the letter crops).

## How to run

Notes folder `/home/claude/work/notes/x-letters-stack-work/`: `cargo.sh` (the rules' cargo settings),
`measure.sh` (one probe run), `stacks.sh [A B ...]` (every stack), `table.py` (the table from `rows.tsv`).

## Numbers

Cell: jump threads / jump travel mm / stitches / thickest median (max of 4) / SC-W1128 / satin-fill-run; * = does not hold against A

| sample | A | B | Cb | Cc | C | Da | D | Eb | E | F | F5 | Fr | Fr5 | G |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| text-serif-6 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 | 22 / 167 / 1246 / 2.45 (2.60) / 0 / 0-0-31 |
| text-serif-8 | 22 / 188 / 2719 / 3.22 (3.25) / 1 / 91-2-3 | 20 / 174 / 2673 / 3.21 (3.25) / 1 / 91-2-3 | 20 / 174 / 2677 / 3.21 (3.25) / 1 / 91-2-3 | 20 / 174 / 2673 / 3.21 (3.25) / 1 / 91-2-3 | 20 / 174 / 2677 / 3.21 (3.25) / 1 / 91-2-3 | 23 / 196 / 2434 / 3.21 (3.25) / 3 / 76-2-3 * | 23 / 196 / 2440 / 3.21 (3.25) / 4 / 75-2-4 * | 21 / 180 / 2755 / 3.23 (3.25) / 1 / 91-2-3 | 23 / 196 / 2763 / 3.23 (3.25) / 1 / 91-2-3 * | 23 / 196 / 2765 / 3.23 (3.25) / 1 / 91-2-3 * | 23 / 196 / 2765 / 3.23 (3.25) / 1 / 91-2-3 * | 20 / 175 / 2679 / 3.21 (3.25) / 1 / 91-2-3 | 20 / 175 / 2679 / 3.21 (3.25) / 1 / 91-2-3 | 20 / 175 / 2679 / 3.21 (3.25) / 1 / 91-2-3 |
| text-serif-16 | 46 / 789 / 5587 / 3.40 (3.49) / 3 / 95-2-5 | 40 / 659 / 5620 / 3.32 (3.51) / 3 / 95-2-5 | 39 / 641 / 5615 / 3.49 (3.59) / 3 / 95-2-5 | 40 / 659 / 5620 / 3.32 (3.51) / 3 / 95-2-5 | 39 / 641 / 5615 / 3.49 (3.59) / 3 / 95-2-5 | 35 / 604 / 5461 / 3.48 (3.57) / 3 / 85-2-3 | 33 / 580 / 5470 / 3.51 (3.59) / 3 / 85-2-3 | 45 / 744 / 5633 / 3.30 (3.38) / 3 / 95-2-5 | 45 / 740 / 5624 / 3.41 (3.56) / 3 / 95-2-5 | 45 / 740 / 5608 / 3.15 (3.22) / 3 / 95-2-5 | 45 / 740 / 5608 / 3.15 (3.22) / 3 / 95-2-5 | 39 / 640 / 5599 / 3.49 (3.59) / 3 / 95-2-5 | 39 / 640 / 5599 / 3.49 (3.59) / 3 / 95-2-5 | 39 / 640 / 5599 / 3.49 (3.59) / 3 / 95-2-5 |
| text-sans-6 | 23 / 190 / 1923 / 2.86 (2.90) / 1 / 62-2-2 | 22 / 186 / 1906 / 2.84 (2.90) / 1 / 62-2-2 | 21 / 180 / 1876 / 2.75 (2.83) / 0 / 60-2-2 | 22 / 186 / 1906 / 2.84 (2.90) / 1 / 62-2-2 | 21 / 180 / 1876 / 2.75 (2.83) / 0 / 60-2-2 | 22 / 186 / 1906 / 2.84 (2.90) / 1 / 62-2-2 | 21 / 180 / 1876 / 2.75 (2.83) / 0 / 60-2-2 | 22 / 184 / 1955 / 2.84 (2.90) / 1 / 62-2-2 | 22 / 180 / 1940 / 2.84 (2.90) / 0 / 60-2-2 | 22 / 179 / 1935 / 2.84 (2.90) / 0 / 60-2-2 | 22 / 179 / 1935 / 2.84 (2.90) / 0 / 60-2-2 | 21 / 179 / 1871 / 2.75 (2.83) / 0 / 60-2-2 | 21 / 179 / 1871 / 2.75 (2.83) / 0 / 60-2-2 | 21 / 179 / 1871 / 2.75 (2.83) / 0 / 60-2-2 |
| text-sans-8 | 23 / 240 / 2457 / 3.01 (3.11) / 3 / 62-2-2 | 23 / 244 / 2443 / 2.75 (2.78) / 3 / 62-2-2 | 23 / 242 / 2424 / 2.75 (2.77) / 3 / 62-2-2 | 23 / 244 / 2443 / 2.75 (2.78) / 3 / 62-2-2 | 23 / 242 / 2424 / 2.75 (2.77) / 3 / 62-2-2 | 23 / 244 / 2443 / 2.75 (2.78) / 3 / 62-2-2 | 23 / 242 / 2424 / 2.75 (2.77) / 3 / 62-2-2 | 23 / 241 / 2500 / 3.23 (3.27) / 3 / 62-2-2 | 24 / 241 / 2500 / 3.23 (3.27) / 3 / 62-2-2 * | 24 / 240 / 2495 / 3.23 (3.27) / 3 / 62-2-2 * | 24 / 240 / 2495 / 3.23 (3.27) / 3 / 62-2-2 * | 23 / 240 / 2419 / 2.75 (2.77) / 3 / 62-2-2 | 23 / 240 / 2419 / 2.75 (2.77) / 3 / 62-2-2 | 23 / 240 / 2419 / 2.75 (2.77) / 3 / 62-2-2 |
| text-sans-16 | 32 / 751 / 6165 / 3.35 (3.37) / 4 / 60-4-4 | 29 / 686 / 6148 / 3.29 (3.32) / 4 / 60-4-4 | 29 / 670 / 5597 / 3.29 (3.34) / 3 / 62-2-2 | 29 / 686 / 6148 / 3.29 (3.32) / 4 / 60-4-4 | 29 / 670 / 5597 / 3.29 (3.34) / 3 / 62-2-2 | 29 / 686 / 6148 / 3.29 (3.32) / 4 / 60-4-4 | 29 / 670 / 5597 / 3.29 (3.34) / 3 / 62-2-2 | 31 / 716 / 6103 / 3.20 (3.23) / 4 / 60-4-4 | 31 / 701 / 5599 / 3.19 (3.22) / 3 / 62-2-2 | 31 / 701 / 5588 / 3.19 (3.22) / 3 / 62-2-2 | 31 / 701 / 5588 / 3.19 (3.22) / 3 / 62-2-2 | 29 / 670 / 5586 / 3.29 (3.34) / 3 / 62-2-2 | 29 / 670 / 5586 / 3.29 (3.34) / 3 / 62-2-2 | 29 / 670 / 5586 / 3.29 (3.34) / 3 / 62-2-2 |
| kerned-word | 25 / 287 / 3192 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3178 / 3.71 (3.83) / 0 / 50-0-0 | 19 / 207 / 3178 / 3.71 (3.83) / 0 / 50-0-0 | 19 / 207 / 3178 / 3.71 (3.83) / 0 / 50-0-0 | 19 / 207 / 3178 / 3.71 (3.83) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 | 19 / 207 / 3129 / 3.43 (3.66) / 0 / 50-0-0 |

Holds (no more jumps than A, median no thicker than A + 0.36, stitches <= A x 1.05):
- A: holds everywhere
- B: holds everywhere
- Cb: holds everywhere
- Cc: holds everywhere
- C: holds everywhere
- Da: fails on text-serif-8
- D: fails on text-serif-8
- Eb: holds everywhere
- E: fails on text-serif-8, text-sans-8
- F: fails on text-serif-8, text-sans-8
- F5: fails on text-serif-8, text-sans-8
- Fr: holds everywhere
- Fr5: holds everywhere
- G: holds everywhere
