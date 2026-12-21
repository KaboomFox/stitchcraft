# M13.104 step 0: the port measured on main b174f477 (STOPPED: the box bar is missed)

The port (commit 86065442): `rows_order = least_thick` set by `auto::rows` with `auto_rows_least_thick` (default on);
the 4 ways of round 3 (route, sections, ends, ends+sections), read as round 3 read them (no locks counted), on main
with its row ends clear (M13.102). Main = a release build of b174f477's code. C = the corpus's C files. Standard
reader: `stitch inspect` for the corpus, `score_lp` (run_ql.py) for the design sets.

## Corpus, 1,455 texts

Off (`--set auto_rows_least_thick=false`): 0 of 1,455 files differ from main (after the DST header's label).

Same-face texts (1,273), medians main / new / C:

| height | thickest | stitches | jumps | runs | lock-like end stitches |
|---|---|---|---|---|---|
| 4 | 1.97 / 1.58 / 1.75 | 264 / 230 / 224 | 4 / 2 / 3 | 4 / 2 / 3 | 36 / 18 / 27 |
| 5 | 1.96 / 1.58 / 1.87 | 328 / 290 / 300 | 4 / 2 / 4 | 4 / 2 / 4 | 37 / 22 / 36 |
| 6 | 1.99 / 1.62 / 1.94 | 392 / 355 / 371 | 4 / 3 / 5 | 4 / 3 / 5 | 38 / 27 / 45 |
| 7 | 1.98 / 1.65 / 2.00 | 456 / 418 / 450 | 4 / 3 / 5 | 4 / 3 / 5 | 39 / 33 / 47 |
| 8 | 2.00 / 1.61 / 2.02 | 517 / 482 / 530 | 4 / 4 / 6 | 4 / 4 / 6 | 39 / 36 / 54 |
| all | 1.98 / 1.60 / 1.93 | 363 / 325 / 340 | 4 / 3 / 5 | 4 / 3 / 5 | 38 / 27 / 45 |

All 1,455 against main: changed 1,392; rise / fall > 0.05: 44 / 1,229; rise / fall > 0.3: 2 / 805; largest rise +0.32
(867 Amita Bold 6 mm camp 2.07 -> 2.39; then 497 Nunito Sans Italic 6 mm Sages 1.84 -> 2.14, 1246 Lobster Two 5 mm Sages
1.84 -> 2.12); over 2.5: 16 -> 1; newly over 2.5: 0; over 3.25: 0 -> 0.

No piece lost: no text has 3 or more of main's needle points over 0.5 mm from the new stitches.

Ways kept (pieces, the last choice of each): route 429 (7 %), sections 3,081 (49 %), ends 180 (3 %), ends+sections
2,636 (42 %), of 6,326; 2 unread (route kept).

## The bar

| bar | holds? |
|---|---|
| same-face thickest median falls by at least 0.25 | yes, 1.98 -> 1.60 (-0.38) |
| at most 2 texts rise by more than 0.3, none by more than 0.5 | yes, 2; largest +0.32 |
| none newly over 3.25 | yes |
| fewer texts over 2.5 than main | yes, 16 -> 1 |
| no piece lost | yes |
| every text's box equals main's within one DST grid step | **NO: 11 texts** |
| design sets: thickest +0.1, cuts / visible jumps +1, bare within its band | yes |

Boxes, needle stitches' extent in DST units, each side against main (B aligned on A, `boxalign.py`; + outward, mm):

| text | left / top / right / bottom |
|---|---|
| 323 Liberation Sans Italic 7 mm sass | 0.0 / -0.3 / 0.0 / -0.1 |
| 590 Poppins Bold 4 mm sass | +0.4 / 0.0 / 0.0 / 0.0 (unaligned: +0.2 each side of the width) |
| 691 Source Sans 3 5 mm Sages | +0.1 / -0.1 / +0.1 / -0.3 |
| 727 Source Serif 4 Bold 6 mm sass | +0.1 / -0.2 / -0.1 / -0.2 |
| 814 Amiri Bold Italic 8 mm Sages | 0.0 / -0.1 / 0.0 / -0.3 |
| 920 Baumans 4 mm sass | 0.0 / -0.3 / 0.0 / -0.3 |
| 924 Baumans 8 mm sass | 0.0 / -0.2 / 0.0 / -0.2 |
| 994 IBM Plex Sans Arabic Bold 8 mm Sages | 0.0 / -0.2 / 0.0 / -0.2 |
| 1160 Jersey 15 4 mm sass | +0.2 / -0.2 / 0.0 / -0.2 |
| 1161 Jersey 15 5 mm sass | 0.0 / -0.1 / 0.0 / -0.3 |
| 1162 Jersey 15 6 mm sass | 0.0 / -0.2 / 0.0 / -0.2 |

Cause, looked at (`ov-920.png`, `ov-323.png`, `ov-590.png` in the notes): in 10 of the 11 the box SHRINKS. Main's
route sews travel out past the letter, a peak 0.2 to 0.3 mm above or below an `a`'s bowl or an `s`'s curve; sewn in
sections the letter has none, so its extent is the letter's own. 590 grows: the new first `S` sews a turn stitch 0.2
to 0.3 mm left of where main's row ends (a row end lengthened and its turn kept, at a joint of 2 sections).

## Design sets (logos, patches, text; never unseen), main / new / C

Logos 15 and patches 15: every file of ours is byte for byte main's (after the header's label); readings equal.
Text: the 8 drawn pictures equal main's; the 7 typed texts:

| picture | stitches | threads to cut | jumps visible | thickest | bare % |
|---|---|---|---|---|---|
| qt09 | 577 / 492 / 522 | 6 / 1 / 7 | 6 / 1 / 6 | 2.37 / 1.95 / 2.06 | 0.00 / 0.47 / 0.09 |
| qt10 | 1521 / 1382 / 1524 | 8 / 4 / 13 | 8 / 4 / 13 | 2.19 / 1.63 / 2.13 | 14.60 / 15.03 / 16.42 |
| qt11 | 1331 / 1261 / 1415 | 10 / 11 / 13 | 10 / 11 / 13 | 1.97 / 1.61 / 2.04 | 1.15 / 1.30 / 0.00 |
| qt12 | 1536 / 1454 / 1635 | 11 / 9 / 17 | 11 / 9 / 17 | 2.07 / 1.89 / 2.24 | 0.00 / 0.01 / 0.47 |
| qt13 | 1333 / 1269 / 1372 | 8 / 7 / 18 | 8 / 7 / 18 | 2.03 / 1.89 / 2.08 | 0.26 / 0.27 / 1.21 |
| qt14 | 1831 / 1712 / 2208 | 10 / 9 / 15 | 10 / 8 / 15 | 2.01 / 1.67 / 2.45 | 0.79 / 0.78 / 0.33 |
| qt15 | 989 / 886 / 880 | 8 / 4 / 5 | 8 / 4 / 5 | 2.09 / 1.70 / 2.20 | 14.27 / 14.14 / 18.82 |

## Planning time (the port, before any of item 4's means)

| | main | new | ratio |
|---|---:|---:|---:|
| corpus, `stitch lettering` wall seconds summed (2 at a time) | 148.6 | 526.6 | x3.5 |
| 400 letters, Carlito 4 mm, CPU s median of 3 | 0.34 | 3.40 | x10 |
| 400 letters, MonteCarlo 4 mm, CPU s median of 3 | 2.47 | 67.14 | x27 |
