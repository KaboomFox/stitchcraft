# Hand-off: M15.6 ends and serifs (branch m15.6-ends-serifs)

Deleted in the last commit before the pull request. A successor continues from this file alone.

## The step

Three rules, each built and measured alone against main (`41e92b6c2`), each left out with its numbers when it
meets a stop condition of the brief:

- (b) a stroke cut on a slant within 55° of square ends flat along its cut, stitches turning over the last
  1.5 cut-lengths;
- (c) a refused part with a hole is cut from an inside corner to its hole, then at its corners, kept only
  when every piece is a column;
- (a) a short slab serif is the end of its stem's column, which runs on to the serif's end and ends flat.

They are built in that order: (b) and (c) touch the fewest files, and (a) needs the others' measures.

## Status

- [x] measuring probe (outside the repository: the notes folder's `probe_m156.rs`, copied into
  `apps/stitchcraft-cli/tests/` and excluded from git; `state.sh STATE rings texts words` builds and runs it,
  `run.sh STATE corpus` runs the corpus) and main's texts
- [x] main's corpus
- [x] (b) slanted ends: left out (jumps)
- [x] (c) the hole cut: kept, REQ-FONT-066, case on an A built in code, unit cases, docs picture fixtures
- [x] (a) slab serifs: left out (jumps, SC-W1128)
- [x] requirement, cases, design section, roadmap rows M15.6 (built), M15.20, M15.21, CHANGELOG, machine list
- [ ] (c)'s corpus numbers into fonts.md (CORPUSNUMBERS), `cargo xtask docs`, `shots`, prepush, pull request

## How to run

Every cargo: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=<own target folder> nice -n 19 cargo …`, one at a time.

## Numbers so far

Main (`41e92b6c2`), texts in lines that fit the hoop, 4 placements 0 to 0.08 mm, debug build:

| text | stitches | jumps | travel mm | thickest median (max) | ms |
|---|---|---|---|---|---|
| serif 6 | 1,246 | 22 | 167.0 | 2.45 (2.60) | 416 |
| serif 8 | 2,719 | 22 | 187.7 | 3.22 (3.25) | 2,075 |
| serif 16 | 5,587 | 46 | 789.4 | 3.40 (3.49) | 4,494 |
| sans 6 | 1,923 | 23 | 190.0 | 2.86 (2.90) | 858 |
| sans 8 | 2,457 | 23 | 239.5 | 3.01 (3.11) | 1,180 |
| sans 16 | 6,165 | 32 | 750.6 | 3.35 (3.37) | 2,447 |

(b) slanted ends, measured alone against main (main's texts measured again beside it, same load):

| text | stitches | jumps | travel mm | thickest median (max) | ms main → (b) | SC-W1128 |
|---|---|---|---|---|---|---|
| serif 6 | 1,246 → 1,246 | 22 → 22 | 167.0 → 167.0 | 2.45 (2.60) → 2.45 (2.60) | 432 → 463 | 0 → 0 |
| serif 8 | 2,719 → 2,726 | 22 → 22 | 187.7 → 187.6 | 3.22 (3.25) → 3.22 (3.25) | 2,667 → 2,758 | 1 → 1 |
| serif 16 | 5,587 → 5,576 | 46 → 46 | 789.4 → 790.2 | 3.40 (3.49) → 3.40 (3.49) | 5,774 → 5,225 | 3 → 3 |
| sans 6 | 1,923 → 1,906 | 23 → 23 | 190.0 → 194.0 | 2.86 (2.90) → 2.86 (2.90) | 1,213 → 1,082 | 1 → 0 |
| sans 8 | 2,457 → 2,449 | 23 → 23 | 239.5 → 243.7 | 3.01 (3.11) → 3.01 (3.11) | 1,489 → 1,451 | 3 → 3 |
| sans 16 | 6,165 → 5,582 | 32 → **33** | 750.6 → 746.9 | 3.35 (3.37) → 3.32 (3.37) | 3,337 → 2,686 | 4 → 3 |

STOP: the sans text at 16 mm leaves one jump more than main. (b) is left out of this step, its code removed,
these numbers kept for the pull request and a new roadmap row. The open ring of the row's case sews flat at
30 to 50° with (b) (rails ending 1.79, 1.95 and 2.19 mm apart, the cut's length), and is filled on main.

(a) slab serifs, measured alone against main ((c) switched off for the build):

| text | stitches | jumps | travel mm | thickest median (max) | ms | SC-W1128 |
|---|---|---|---|---|---|---|
| serif 6 | 1,246 → 1,246 | 22 → 22 | 167.0 → 167.0 | 2.45 (2.60) → 2.45 (2.60) | 432 → 538 | 0 → 0 |
| serif 8 | 2,719 → 2,509 | 22 → **24** | 187.7 → 202.8 | 3.22 (3.25) → 3.22 (3.25) | 2,667 → 2,624 | 1 → **3** |
| serif 16 | 5,587 → 5,398 | 46 → 41 | 789.4 → 755.7 | 3.40 (3.49) → 3.53 (3.59) | 5,774 → 5,631 | 3 → 3 |
| sans 6, 8, 16 | unchanged | unchanged | unchanged | unchanged | within noise | unchanged |

STOP: the serif text at 8 mm leaves 2 jumps more than main and says SC-W1128 3 times against once. (a) is
left out, its code kept in the notes folder (`wip/slab-left-out.rs`, `wip/a-measured.diff`). The l's foot
serif becomes the flat end of its stem (picture `pics/a/word-serif-lEf-16-main-over-a-simple.png`); the E's
and f's serifs are not taken (wider than 1.5 stem widths past the stem, or under a longer arm).

(c) the hole cut, measured alone: every text sews as on main (same stitches, jumps, travel and thickness;
planning 466, 2,614, 5,876, 1,176, 1,619 and 3,037 ms). Over the corpus's glyphs digitized alone at 6, 8
and 16 mm, 215 refused parts have a hole; the cut opens 4 of them into columns (Poppins A at 16 mm in its
Regular and Italic, Source Sans 3 Bold A at 8 mm, Merriweather Italic 8 at 16 mm), all refused for rails
that can't be drawn. 197 of the 215 are refused for their rails, 10 along a bend, 4 at their end.
The corpus run for (c) is under way (`run.sh c corpus`).

Main's corpus (97 files, the probe's 4 lines, digitized whole per line):

| height | glyphs | satin | fill | run | runs along serifs | SC-W1128 |
|---|---|---|---|---|---|---|
| 6 | 7,258 | 11,392 | 979 | 6,460 | 450 | 386 |
| 8 | 7,258 | 14,817 | 1,294 | 6,962 | 474 | 572 |
| 16 | 7,258 | 15,534 | 2,690 | 13,206 | 1,747 | 869 |

(A run lies along a serif when its ends lie within 20° of level and all its points within 0.15 of the
capitals' height of the glyph's top or foot.)

## Second round (coordinator): (b) back on top of (c)

(b) restored from `18220abc9` on top of (c). The probe now also prints glyph signatures (`GSIG`), glyphs
planned alone (`thick`, list in `GLYPHS`) and each jump of a text (`jumps`).

The one extra jump on the sans text at 16 mm (`JUMP` rows, main → (b)+(c)):

1. It lies inside the é of "café" (glyph 15). Every other join changes length only.
2. Main: 11.88 mm from the f (88.00, 23.72) into the é at (99.51, 20.80). The é's 11 parts are joined inside it, no jump, and it leaves from (105.24, 31.46) for the L, 107.93 mm.
3. (b)+(c): 18.96 mm from the f (88.00, 23.72) to the é's bowl column at (106.46, 28.03). A jump of 11.99 mm inside the é from (108.36, 28.88), the flat end of the e's slanted tail, up to its accent at (102.50, 18.42). Then 107.51 mm from (99.48, 19.19) to the L.
4. Elsewhere joins get shorter, the C to the a 28.31 → 12.65 mm, l to k 13.89 → 12.52, k inside 9.54 → 10.18, c leaving 24.41 → 12.28, so the text's jump travel falls 750.6 → 746.9 mm.
5. Set alone, the é sews as 3 satin columns on both. With (b) its tail's column ends flat along its cut, rails 2.25 mm apart, where main's ends at a point. Inside the text the needle then leaves the tail's flat end and crosses to the accent by a jump, where main reached it inside the glyph. Why routing inside the glyph doesn't find a run from there is not yet confirmed.

(b)+(c) against main (texts measured again side by side, debug build):

| text | main stitches / jumps / travel / thickest / ms | (b)+(c) | (b) from 35° only |
|---|---|---|---|
| serif 6 | 1,246 / 22 / 167.0 / 2.45 (2.60) / 447 | 1,246 / 22 / 167.0 / 2.45 (2.60) / 362 | 1,246 / 22 / 167.0 |
| serif 8 | 2,719 / 22 / 187.7 / 3.22 (3.25) / 2,376 | 2,726 / 22 / 187.6 / 3.22 (3.25) / 2,388 | 2,719 / 22 / 187.7 |
| serif 16 | 5,587 / 46 / 789.4 / 3.40 (3.49) / 4,933 | 5,576 / 46 / 790.2 / 3.40 (3.49) / 4,884 | 5,585 / 46 / 789.2 |
| sans 6 | 1,923 / 23 / 190.0 / 2.86 (2.90) / 962 | 1,906 / 23 / 194.0 / 2.86 (2.90) / 883 | 1,923 / 23 / 190.2 |
| sans 8 | 2,457 / 23 / 239.5 / 3.01 (3.11) / 1,539 | 2,449 / 23 / 243.7 / 3.01 (3.11) / 1,270 | 2,458 / 23 / 239.5 |
| sans 16 | 6,165 / 32 / 750.6 / 3.35 (3.37) / 2,728 | 5,582 / 33 / 746.9 / 3.32 (3.37) / 2,267 | 6,137 / 32 / 749.0 |

Corpus (97 files, lines digitized whole), main → (b)+(c):

| height | satin | fill | run | runs along serifs | SC-W1128 |
|---|---|---|---|---|---|
| 6 | 11,392 → 11,424 | 979 → 948 | 6,460 → 6,216 | 450 → 433 | 386 → 332 |
| 8 | 14,817 → 15,185 | 1,294 → 1,186 | 6,962 → 5,918 | 474 → 434 | 572 → 488 |
| 16 | 15,534 → 15,924 | 2,690 → 2,508 | 13,206 → 11,939 | 1,747 → 1,625 | 869 → 706 |

Refused parts with a hole, glyphs alone: 216, of which 5 open (main: 215, none).

The 20° bound: no need to move it. Taking (b) only from 35° (the other digitizer's point bound) leaves
the sans C filled (723 stitches in place of 436) and the sans text at 16 mm at 6,137 stitches; the ring cut
20 and 30° ends at points. Most of the gain lies between 20 and 35°.

Glyphs alone, thickness (4 placements, median, 25 grids): running on the 6,440 glyphs whose digitizing
changed in the corpus run (`changed.tsv`), `run.sh main2 thick` and `run.sh bc thick`.

Glyphs alone (6,440 glyphs whose digitizing changed in the corpus run, each set alone and planned at 4
placements, median of the thickest spot over 25 grids), main → (b)+(c): 455 read thicker by more than 0.30
fills and 472 thinner by more than 0.30. 6 newly reach 4.0 fills and 7 no longer do.

Newly at 4.0, Jersey 15 m at 8 mm 3.793 → 4.343, Amita Bold h at 6 mm 2.077 → 4.273, Jacquarda Bastarda 9 P
at 8 mm 3.990 → 4.146, Jacquard 12 K at 16 mm 3.997 → 4.111, Inter Bold k at 16 mm 3.568 → 4.051, Poppins
Bold K at 16 mm 3.253 → 4.018.

Worst 10 thicker, Amita Bold h 6 mm +2.20, Jacquard 12 hyphen 16 mm +1.54, Inter Bold & 16 mm +1.46, Inter
SemiBold 7 8 mm +1.45, Liberation Mono Bold Italic X 8 mm +1.38, Instrument Serif c 16 mm +1.37, Kaushan
Script 2 16 mm +1.22, Inter Regular Z 8 mm +1.21, Inter SemiBold Z 8 mm +1.21, Source Serif 4 Semibold V 8 mm
+1.18.
