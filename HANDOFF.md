# HANDOFF: x/fill-stitch (EXPERIMENT lane, never merged)

Cut from `origin/x/small-text` 960adcd7. Question: our longest stitch (median 4.0 to 4.3 mm) is behind C's (3.0 to 3.2)
on every kind; 35 % of fill stitches sit at 4.0 to 4.5 mm because a fill's longest stitch defaults to 4 mm.
Switches to build: `SC_X_FILL=3` (fills of automatic digitizing sew with a 3 mm longest stitch), with
`SC_X_SMALL=rows`, and satin / run switches if C's source shows a reason.

Notes folder `/home/claude/work/notes/fill-stitch-work`, build folder `/home/claude/work/targets/fill-stitch`.

## Switches (built, `crates/stitchcraft-engine/src/x_fill.rs`)

`SC_X_FILL`, comma-separated words; with none set nothing changes.

- a number (`3`): every fill automatic digitizing makes (`auto::turning`, which sets `turn_stitches` on each) gets
  `max_stitch_length_mm` = that number unless the shape sets it. Its underlay follows (it takes the fill's longest
  stitch unless set). Hand-set elements and Ink/Stitch files are not automatic and don't change.
- `ends`: C's row ends on every automatic fill (grid points keep min(stitch / 4, 0.5 mm) from both row ends;
  marker: `turn_stitches` on). `SC_X_SMALL=rows` does the same on pieces sewn as rows only.
- `split`: a row's first and last stitch, when longer than the longest stitch, split into equal parts no longer than
  it (C's rule; `generators/tatami/stitches.rs::split_ends`). Only the row-end clearance makes such a stitch.

Wrappers in `notes/fill-stitch-work/bin/`: `stitch-x` (no switch), `stitch-f3` (3), `stitch-f3r` (3 + rows),
`stitch-f3rs` (3,split + rows), `stitch-f3es` (3,ends,split). `run_sets.sh LABEL...` runs the design sets.

## Answers

### 1. C's source (read for the method only)

- Fill rows (`stitch/fill.rs`, `params.rs`): the row stitch is the fabric's fill length, 3.0 mm on the standard
  fabric (2.8 to 4.0 on others), stagger 4 (each row's grid a quarter stitch on). The grid points keep
  min(len / 4, 0.5 mm) (and at least the shortest stitch) from both row ends, and the row's first and last stitch,
  which that can make up to 1.25 stitches long, is split into ceil(d / len) EQUAL parts: no stitch of a row is
  longer than len. The travel between rows along the outline is split the same way. Underlay rows: 3 mm, stagger 1.
- Satin (`stitch/satin.rs`): plain satin stitches longer than 7 mm are split (default `split` 7 mm, staggered split
  points 0 / +0.33 / -0.33 of a part). A column from a filled shape wider than 8 mm anywhere (`AUTO_MAX_WIDTH`, 80
  units of 0.1 mm) is sewn in rows that turn with it, stitches of the fill length (3 mm), stagger 4, the same row-end
  rule. So C keeps satin stitches up to 7 mm: the same bound as ours (`auto_max_satin_width_mm` 7, split above).
  A shape with no kind set is a fill in C (`kind.unwrap_or(Fill)`), so its traced pictures are fills.
- Running stitch: the fabric's run length, 2.5 mm on standard (2.0 to 3.0); edge walk 2 mm.
- Ours: a fill's longest stitch is the registry default `max_stitch_length_mm` 4 (Ink/Stitch's; `REQ-FILL-TAT-003`),
  read in `generate.rs::fill_lengths`; automatic digitizing sets none, so 4. A satin's longest stitch is
  `auto_max_satin_width_mm` (7, `auto/params.rs::LONGEST_SATIN_STITCH`), wider columns split (`auto/wide.rs`). A
  run's length is `running_stitch_length_mm` (2.5 default). On main no row stitch exceeds the longest stitch: the
  first runs to the first grid point, the last from the last one. The 4.2 to 4.4 mm stitches the board measures are
  measured on the sewn file; see the measurements below for where they come from.
- So: the fill length is the difference (4 against 3). Satin's bound is the same as C's, and runs are 2.5 in both:
  no `SC_X_SATIN` or `SC_X_RUN` was built.

### 2. Where needle holes crowd (`q2_holes.py st-main longest-work/out-main`, `q2-main.log`)

10 drawn pictures (dl1, dl3, dl6, ql10, ql13, dp2, dp4, qp09, qt02, qt05), the 1 mm cell with the most needle points
(the board's measure), each point classed from the DST alone, the same rule for both programs:

| points at the worst cell, 10 pictures | lock | short (< 1 mm) | row turn | row middle | max per picture |
|---|---:|---:|---:|---:|---|
| ours (main) | 52 | 82 | 27 | 8 | 14 to 23 |
| C | 102 | 46 | 17 | 5 | 14 to 26 |

By our plan's roles at the same cells: Top tatami 124, Lock 37, Underlay 5; the stitch into the point is under
0.5 mm for 104 of 166 and under 1 mm for 133. So ours crowd where fill rows end in short stitches at an edge or a
narrow part (the grid point dropped just past a row start or before its end), with a lock on top in 5 of 10; C's
crowd at its locks (4 lock stitches each end of a run, at the same spot). Ours is worse on dl1 (19 / 15), dl6 (23 / 15:
a lock stack, 14 lock points), ql10, ql13; C worse on dp2, dp4, qp09.

## Measured (2026-12-20)

### Build and no-switch check

Release build in `targets/fill-stitch` (18 min, 1 job), copied to `notes/fill-stitch-work/bin/stitch-x`. With no switch
it sews main's files: the 38 drawn design pictures (`longest.py bin/stitch-x x0`) are byte for byte `longest-work/out-main`
(0 of 38 differ), and 2 photos (pear, dog-running-6, photo style) byte for byte the `st-main` run's.

### The longest planned stitch, 38 drawn pictures (`longest.py BIN LABEL`, `longest-LABEL.json`)

| | main | 3 | 3 + rows | 3,split + rows | 3,ends,split |
|---|---:|---:|---:|---:|---:|
| median longest stitch of a picture, mm | 4.27 | 3.28 | 3.57 | 3.22 | 3.20 |
| pictures with no stitch over 3.2 mm | 0 / 38 | 7 | 1 | 18 | 25 |
| stitches, all 38 | 146,611 | 162,693 | 157,375 | 159,287 | 159,681 |
| stitches over 3.2 mm | 44,042 | 7,604 | 8,655 | 7,417 | 7,275 |

- What stays over 3.2 mm with `3,ends,split`: satin columns of the patches (dp1, dp3, dp4, qp08, qp10, qp13, qp15: 3.6 to
  6.4 mm wide; C's longest on those is 3.4 to 6.0 too) and the base layer's underlay (3.2 to 3.3 mm, `stitchcraft:base`
  sets its own length). The 4.0 to 4.6 mm stitches of main are fill row ends (1,519 of 1,576 on 20 pictures are next to a turn): pull compensation lengthens the first and
  last stitch of a row after the grid is placed.
- `rows` alone raises the longest (3.28 -> 3.57), as on x/small-text; `split` takes that back (3.22).
- Stitches: +11 % with `3` (more grid points per row), +8.6 % with `3,split + rows`, +8.9 % with `3,ends,split`.

### Lettering

The switches change `stitch lettering` (glyph pieces are fills automatic digitizing makes): lumthimo 4.5 mm,
629 stitches main, 628 with `3`, 583 with `3,ends,split` and with `3,split + rows`. So the font corpus is to be run.

### Design sets, main | each switch | C (`combine.py x0 f3 f3r f3rs f3es f35es`, `table-design.md`)

`run_sets.sh LABEL` then `board_ql.py --label fs-LABEL`. With no switch (`fs-x0`) the 45 logo, patch and text files
are byte for byte the `st-main` run's (0 of 45 differ). Level band of the longest stitch: 0.5 mm; of stitches 5 %;
of thickest 0.3 fills. `3.5,ends,split` (`f35es`) was added to price a longer stitch; photos ran for main, `3` and
`3,ends,split` only (`rows` and `split` change no photo: photo style sews no rows piece).

### logos

ahead / level / behind C, (median ours; median C)

| measure | main | 3 | 3 + rows | 3,split + rows | 3,ends,split | f35es | C median |
|---|---|---|---|---|---|---|---|
| longest stitch mm (lower is better) | 0 / 0 / 15 (4.2) | 0 / 15 / 0 (3.3) | 0 / 11 / 4 (3.5) | 0 / 15 / 0 (3.1) | 0 / 15 / 0 (3.0) | 0 / 11 / 4 (3.5) | 3.1 |
| stitches (lower is better) | 2 / 4 / 9 (2372) | 0 / 3 / 12 (2518) | 0 / 7 / 8 (2366) | 0 / 5 / 10 (2384) | 0 / 5 / 10 (2384) | 2 / 7 / 6 (2338) | 2210 |
| needle holes in 1 mm² (lower is better) | 2 / 8 / 5 (17) | 3 / 7 / 5 (17) | 3 / 7 / 5 (17) | 3 / 7 / 5 (17) | 3 / 7 / 5 (17) | 3 / 7 / 5 (17) | 16 |
| thickest, fills (median of 4) (lower is better) | 2 / 9 / 4 (2.59) | 2 / 10 / 3 (2.63) | 2 / 10 / 3 (2.63) | 2 / 10 / 3 (2.63) | 3 / 9 / 3 (2.63) | 2 / 9 / 4 (2.63) | 2.28 |
| mm² at 4 fills or more (lower is better) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0.0 |
| bare % (lower is better) | 6 / 8 / 1 (0.2) | 6 / 8 / 1 (0.2) | 6 / 8 / 1 (0.2) | 6 / 8 / 1 (0.2) | 6 / 8 / 1 (0.2) | 6 / 8 / 1 (0.3) | 0.6 |
| right thread on top % (higher is better) | 4 / 11 / 0 (99.0) | 4 / 11 / 0 (99.0) | 4 / 11 / 0 (99.0) | 4 / 11 / 0 (99.0) | 4 / 11 / 0 (99.0) | 4 / 11 / 0 (99.0) | 97.8 |
| past the drawn edge mm (lower is better) | 3 / 11 / 1 (0.62) | 3 / 11 / 1 (0.62) | 5 / 10 / 0 (0.56) | 5 / 10 / 0 (0.56) | 5 / 10 / 0 (0.56) | 5 / 10 / 0 (0.56) | 0.64 |
| threads to cut (lower is better) | 14 / 0 / 1 (12) | 14 / 0 / 1 (12) | 14 / 0 / 1 (12) | 14 / 0 / 1 (12) | 14 / 0 / 1 (12) | 14 / 0 / 1 (12) | 18 |

### patches

ahead / level / behind C, (median ours; median C)

| measure | main | 3 | 3 + rows | 3,split + rows | 3,ends,split | f35es | C median |
|---|---|---|---|---|---|---|---|
| longest stitch mm (lower is better) | 0 / 4 / 11 (4.4) | 0 / 13 / 2 (3.5) | 0 / 9 / 6 (3.8) | 0 / 13 / 2 (3.3) | 0 / 13 / 2 (3.3) | 0 / 8 / 7 (3.6) | 3.1 |
| stitches (lower is better) | 9 / 6 / 0 (6005) | 1 / 7 / 7 (6914) | 3 / 9 / 3 (6718) | 2 / 7 / 6 (6850) | 2 / 7 / 6 (6861) | 6 / 9 / 0 (6354) | 6641 |
| needle holes in 1 mm² (lower is better) | 6 / 6 / 3 (15) | 4 / 7 / 4 (17) | 5 / 7 / 3 (16) | 5 / 7 / 3 (16) | 5 / 7 / 3 (16) | 6 / 6 / 3 (16) | 18 |
| thickest, fills (median of 4) (lower is better) | 7 / 5 / 3 (3.28) | 7 / 4 / 4 (3.32) | 7 / 4 / 4 (3.31) | 7 / 4 / 4 (3.27) | 7 / 4 / 4 (3.28) | 6 / 5 / 4 (3.35) | 3.67 |
| mm² at 4 fills or more (lower is better) | 2 / 13 / 0 (0.0) | 2 / 13 / 0 (0.0) | 2 / 13 / 0 (0.0) | 2 / 13 / 0 (0.0) | 2 / 13 / 0 (0.0) | 2 / 13 / 0 (0.0) | 0.0 |
| bare % (lower is better) | 1 / 12 / 2 (0.1) | 1 / 13 / 1 (0.1) | 1 / 13 / 1 (0.1) | 1 / 13 / 1 (0.1) | 1 / 13 / 1 (0.1) | 1 / 12 / 2 (0.1) | 0.3 |
| right thread on top % (higher is better) | 1 / 12 / 2 (94.7) | 1 / 12 / 2 (94.7) | 1 / 12 / 2 (94.7) | 1 / 12 / 2 (94.7) | 1 / 12 / 2 (94.7) | 1 / 12 / 2 (94.7) | 95.3 |
| past the drawn edge mm (lower is better) | 2 / 8 / 5 (0.62) | 2 / 9 / 4 (0.62) | 2 / 9 / 4 (0.56) | 2 / 9 / 4 (0.56) | 2 / 9 / 4 (0.56) | 2 / 9 / 4 (0.56) | 0.53 |
| threads to cut (lower is better) | 13 / 1 / 1 (12) | 14 / 0 / 1 (12) | 13 / 1 / 1 (12) | 13 / 1 / 1 (12) | 13 / 1 / 1 (12) | 13 / 1 / 1 (12) | 18 |

### text

ahead / level / behind C, (median ours; median C)

| measure | main | 3 | 3 + rows | 3,split + rows | 3,ends,split | f35es | C median |
|---|---|---|---|---|---|---|---|
| longest stitch mm (lower is better) | 0 / 2 / 13 (4.1) | 0 / 15 / 0 (3.1) | 0 / 11 / 4 (3.5) | 0 / 15 / 0 (3.0) | 0 / 15 / 0 (3.0) | 0 / 13 / 2 (3.5) | 3.0 |
| stitches (lower is better) | 2 / 9 / 4 (1599) | 1 / 3 / 11 (1667) | 2 / 10 / 3 (1566) | 2 / 10 / 3 (1573) | 2 / 10 / 3 (1573) | 4 / 8 / 3 (1514) | 1524 |
| needle holes in 1 mm² (lower is better) | 0 / 10 / 5 (15) | 0 / 9 / 6 (15) | 0 / 11 / 4 (15) | 0 / 11 / 4 (15) | 0 / 11 / 4 (15) | 0 / 11 / 4 (15) | 14 |
| thickest, fills (median of 4) (lower is better) | 4 / 11 / 0 (2.04) | 4 / 10 / 1 (2.09) | 4 / 11 / 0 (2.09) | 4 / 11 / 0 (2.09) | 4 / 11 / 0 (2.09) | 4 / 11 / 0 (2.07) | 2.24 |
| mm² at 4 fills or more (lower is better) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0 / 15 / 0 (0.0) | 0.0 |
| bare % (lower is better) | 3 / 8 / 4 (0.6) | 3 / 8 / 4 (0.5) | 3 / 8 / 4 (0.5) | 3 / 8 / 4 (0.5) | 3 / 8 / 4 (0.5) | 3 / 8 / 4 (0.5) | 0.3 |
| right thread on top % (higher is better) | 2 / 12 / 1 (99.4) | 2 / 12 / 1 (99.5) | 2 / 12 / 1 (99.5) | 2 / 12 / 1 (99.5) | 2 / 12 / 1 (99.5) | 2 / 12 / 1 (99.5) | 99.7 |
| past the drawn edge mm (lower is better) | 4 / 10 / 1 (0.64) | 4 / 9 / 2 (0.62) | 4 / 10 / 1 (0.62) | 4 / 10 / 1 (0.62) | 4 / 10 / 1 (0.62) | 4 / 10 / 1 (0.62) | 0.62 |
| threads to cut (lower is better) | 13 / 0 / 2 (10) | 13 / 0 / 2 (10) | 13 / 0 / 2 (10) | 13 / 0 / 2 (10) | 13 / 0 / 2 (10) | 13 / 0 / 2 (10) | 15 |

### images

ahead / level / behind C, (median ours; median C)

| measure | main | 3 | 3 + rows | 3,split + rows | 3,ends,split | f35es | C median |
|---|---|---|---|---|---|---|---|
| longest stitch mm (lower is better) | 0 / 0 / 31 (4.4) | 0 / 28 / 3 (3.4) | not run | not run | 0 / 31 / 0 (3.2) | not run | 3.1 |
| stitches (lower is better) | 16 / 10 / 5 (22516) | 14 / 6 / 11 (24354) | not run | not run | 13 / 12 / 6 (24247) | not run | 27873 |
| needle holes in 1 mm² (lower is better) | 17 / 5 / 9 (29) | 15 / 8 / 8 (30) | not run | not run | 15 / 8 / 8 (29) | not run | 29 |
| thickest, fills (median of 4) (lower is better) | 16 / 10 / 5 (3.62) | 16 / 11 / 4 (3.64) | not run | not run | 16 / 11 / 4 (3.64) | not run | 3.93 |
| mm² at 4 fills or more (lower is better) | 13 / 18 / 0 (0.0) | 13 / 18 / 0 (0.0) | not run | not run | 13 / 18 / 0 (0.0) | not run | 0.0 |
| bare % (lower is better) | 0 / 31 / 0 (0.0) | 0 / 31 / 0 (0.0) | not run | not run | 0 / 31 / 0 (0.0) | not run | 0.0 |
| right thread on top % (higher is better) | 28 / 3 / 0 (91.9) | 28 / 3 / 0 (91.9) | not run | not run | 28 / 3 / 0 (91.9) | not run | 89.2 |
| past the drawn edge mm (lower is better) | 5 / 24 / 2 (0.12) | 5 / 24 / 2 (0.12) | not run | not run | 5 / 24 / 2 (0.12) | not run | 0.12 |
| threads to cut (lower is better) | 31 / 0 / 0 (69) | 31 / 0 / 0 (69) | not run | not run | 31 / 0 / 0 (69) | not run | 247 |

### `3,split + rows` (design sets)

The same as `3,ends,split` within one picture on every measure: longest level 15 / 13 / 15 (logos / patches / text),
stitches behind 10 / 6 / 3, holes behind 5 / 3 / 4, thickest behind 3 / 4 / 0, bare cloth unchanged.

### Font corpus, `3,ends,split` (`corpus_run.py bin/stitch-f3es f3es`, `corpus_h.py f3es`, `corpus_long.py f3es`)

All 1,455 texts change; none fails. Same-face texts (1,273), medians main / switch / C: stitches 382 / 371 / 340 (-3 %),
thickest 1.98 / 1.98 / 1.93, jumps, runs and lock-like stitches unchanged. Thickest rises by more than 0.05 on 301, falls
on 250; most raised +0.31 (Kaushan Script 4 mm sass 1.88 -> 2.19), within the placement noise (0.30 at the 90th
percentile); none over 3.25 (0 / 0). Longest stitch, medians main / switch / C: 4 mm 2.50 / 2.50 / 2.50, 6 mm 3.10 /
2.80 / 2.90, 8 mm 3.90 / 3.00 / 3.00; level with C (within 0.5 mm) 734 -> 1,231 of 1,273 (97 %). Sizes move by 0.2 mm
on 28 texts. `corpus-h-f3es.md`, `corpus-long-f3es.md` in the notes.

### Photos (31 design photos, photo style)

With no switch the 31 photos are main's (10 of them checked byte for byte against the `st-main` run). `3`: longest
level with C on 28 of 31 (main 0), stitches behind on 11 (main 5; median 22,516 -> 24,354, C 27,873), needle holes
behind 9 -> 8, thickest behind 5 -> 4, bare cloth, right thread and edge unchanged. `3,ends,split`: longest
level on 31 of 31, stitches behind on 6 (main 5; median 24,247), holes behind 8, thickest behind 4, the rest unchanged.

## The bar

Longest stitch level with C on at least 80 % of every kind, nothing level or ahead falling behind, stitches behind C on
no more pictures than today.

| switch | longest level: logos / patches / text / photos | stitches behind C (main: 9 / 0 / 4 / 5) | thickest behind (main: 4 / 3 / 0 / 5) | met |
|---|---|---|---|---|
| `3` | 15 / 13 / 15 / 28 of 15 / 15 / 15 / 31 | 12 / 7 / 11 / 11 | 3 / 4 / 1 / 4 | no |
| `3` + rows | 11 / 9 / 11 / - | 8 / 3 / 3 / - | 3 / 4 / 0 / - | no (longest) |
| `3,split` + rows | 15 / 13 / 15 / - | 10 / 6 / 3 / - | 3 / 4 / 0 / - | no (stitches) |
| `3,ends,split` | 15 / 13 / 15 / 31 | 10 / 6 / 3 / 6 | 3 / 4 / 0 / 4 | no (stitches) |
| `3.5,ends,split` | 11 / 8 / 13 / - | 6 / 0 / 3 / - | 4 / 4 / 0 / - | no (longest) |

- `3,ends,split` meets the longest-stitch part on every kind (100 / 87 / 100 / 100 %; the 2 patches left are satin
  borders 4.3 to 5.0 mm wide, where C is 3.9 to 4.5 too). Bare cloth, right thread, edge and cuts: no kind has more
  pictures behind C than on main (bare patches 2 -> 1, edge logos 1 -> 0, patches 5 -> 4); holes behind: logos 5 -> 5,
  patches 3 -> 3, text 5 -> 4, photos 9 -> 8. It fails on stitches: logos 9 -> 10
  behind, patches 0 -> 6 (median 6,005 -> 6,861, +14 %; C 6,641), photos 5 -> 6 (+7.7 %); text 4 -> 3 (-1.6 %), font
  corpus -3 %. And one patch goes from level to behind on thickest (qp08 3.57 -> 3.69, C 3.34: +0.12, within the
  placement noise of 0.16 at the median).
- The stitch cost is the shorter grid: a 3 mm row has a third more points in its middle. `ends` (C's row ends) takes
  back about 5 % where rows are short (text, small logos), not on the large fills of patches and photos.
- `3.5,ends,split` costs no stitches (patches 0 behind, logos 6, text 3) but leaves the longest behind on 4 / 7 / 2.

## Pictures (all in `/home/claude/work/notes/fill-stitch-work/pics/`, all looked at)

- `real-logos.png` (dl1, dl3, ql10), `real-patches.png` (dp2, dp4, qp09), `real-text.png` (qt02, qt05, qt10 typed),
  `real-images.png` (pear, dog-running-6, k08-town-8 cutout): realistic at 8 px/mm, main | 3 | 3,ends,split | C. At this
  scale the three of ours look the same; the brick texture of large fills (dp2's background, the pear's background) is
  finer and still even with 3 mm; no gap, no ragged edge, routes and jumps unchanged.
- `close-dp2-background.png` (10 mm square of dp2's background and lettering) and `close-dl3-H.png` (the crossbar of
  dl3's H), 24 px/mm: needle points drawn, realistic, thickness. Needle points: dp2 294 / 323 / 314 (C 294), dl3 176 /
  190 / 198 (C 162). The stagger of 4 is kept at 3 mm (each row's points a quarter stitch on): the pattern stays even,
  only finer. Thickness: no new yellow at 3 mm; the H crossbar's yellow spot is the same in all three of ours (C's has
  a band along its crossbar).

## Not run

- `3 + rows`, `3,split + rows` and `3.5,ends,split` on photos (photo style sews no rows piece, so `rows` and `split`
  change nothing there; 3.5 was not needed once it failed the longest bar on the drawn sets).
- The font corpus only for `3,ends,split`. No unseen set (the lead scores it). No sew-out. No requirement, test or doc
  work (experiment lane). `SC_X_SATIN` / `SC_X_RUN` not built (C's satin bound is ours, its run is 2.5 mm as ours).

## Recommendation

Take `3,ends,split` (C's fill: 3 mm stitches, row ends kept min(stitch / 4, 0.5 mm) clear, a long end stitch split)
forward, with a sew-out of dp2 and qp08 at the next machine checkpoint before any proof: it is the only switch that
brings the longest stitch level with C on every kind (87 to 100 %) with no kind losing on bare cloth, colour, edge or holes, and
it contains `SC_X_SMALL=rows`. Its price is the bar's stitch clause: patches +14 % (0 -> 6 behind C) and photos +8 %
(5 -> 6), which the lead has to accept or reject on the sew-out.
