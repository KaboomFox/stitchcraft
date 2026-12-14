# x/glyph-hairlines: a letter's thin stroke as hairline columns (A) or as rows (B) (experiment)

An experiment branch, never merged: `x/glyph-hairlines` is `m13-thin-parts` at a6b2dbfb with `main` at 65837cf2
merged in, and one switch.

## What the switch does

`SC_X_GLYPH_HAIRLINES=1` (off by default) is read in `crates/stitchcraft-engine/src/auto/mod.rs`, in `sewn`. A
glyph whose text runs is sewn by the hairline rule (`auto/hairline.rs`, `REQ-AUTO-224`), as a picture's thin part
is. The text runs because its median stroke is narrower than `COLUMNS_FROM` of the narrowest lettering column
(`Strokes::Run`, `REQ-FONT-060`). The hairline rule sews a column of the part's own width, at least 0.6 mm, 0.4 mm
apart, with no pull compensation and no underlay. It cuts the column at turns over 55 degrees, halves a stretch
twice, and else runs it with `SC-I0930`. A dot too short for its lines still runs round its outline
(`REQ-FONT-067`). A text sewn as columns, and every constant, are as on `main`.

## Why a thin stroke fanned on the PR 421 branch

At 5 mm a serif s's strokes are 0.45 to 0.5 mm wide. A glyph's column is widened to the narrowest lettering column,
0.8 mm (`letters::sides`, `REQ-FONT-060`), so each side gains about 0.17 mm. The s's stitches measured 0.71 mm at
the median, about 1.5 times the stroke. Round the s's tight bends the inner ends of those stitches meet near one
point, and the stitches turn about it as fans. M15.29 keeps the crowded spine whole (2.11 to 1), so the fans run
its whole length. The hairline rule doesn't widen to 0.8 mm (its floor is 0.6 mm) and adds no pull compensation.

## Measured (2026-12-14)

The 97 font files of the corpus at capitals 4 to 8 mm, with `Sages` over `eggs 2`, `sass Roses eggs` and
`Camp Elk fjord`: 1,455 texts, `main` 65837cf2 beside the switch on. The files fall into 4 groups:

| group | files |
|---|---:|
| serif | 31 |
| sans | 40 |
| mono | 4 |
| display and script | 22 |

| group | mm | texts | change | thickest higher | over 3.25, main to here |
|---|---:|---:|---:|---:|---|
| serif | 4 | 93 | 87 | 85 | 0 to 0 |
| serif | 5 | 93 | 71 | 67 | 6 to 6 |
| serif | 6 | 93 | 48 | 42 | 6 to 6 |
| serif | 7 | 93 | 23 | 23 | 14 to 14 |
| serif | 8 | 92 | 11 | 9 | 16 to 16 |
| sans | 4 | 120 | 87 | 87 | 3 to 3 |
| sans | 5 | 120 | 67 | 60 | 1 to 1 |
| sans | 6 | 120 | 24 | 21 | 2 to 2 |
| sans | 7 | 120 | 15 | 14 | 2 to 2 |
| sans | 8 | 120 | 14 | 14 | 4 to 4 |
| mono | 4 | 12 | 6 | 6 | 0 to 0 |
| mono | 5 | 12 | 4 | 4 | 0 to 0 |
| display | 4 | 64 | 53 | 52 | 4 to 8 |
| display | 5 | 64 | 37 | 36 | 8 to 8 |
| display | 6 to 8 | 198 | 55 | 51 | 71 to 71 |

- **Stitches:** more on every text that changes, 3.1 times `main`'s at the median, 5.0 times at most.
- **Jump threads:** fewer on most changed texts, more on a few. Every row has its count in
  `s4-summary.txt`, in the notes.
- **Thickest:** none goes over 4 fills where `main` held. Four display texts at 4 mm go over 3.25 fills:
  HennyPenny `Sages` 1.06 to 3.27, MonteCarlo `sass` 1.17 to 3.37 and `Camp` 1.21 to 3.54, and Sacramento
  `Camp` 1.23 to 3.29.
- **Failures:** the experiment fails 4 texts that `main` sews, all in Lobster Two (Bold Italic at 4 mm and Italic
  at 5 mm, `Sages` and `sass`). Each fails with `SC-E0216`: a hairline's column has no length on one rail. A fifth
  text, Playfair Display Italic `Camp` at 8 mm, fails on both sides.
- **Diagnostics:**
  - `SC-I0504` and `SC-I0930` are gained on many texts.
  - `SC-W0401` is gained on 104 texts: a hairline piece under 0.3 mm, such as a serif's tip cut off at a corner,
    is left out.
  - `SC-W1131` is gained or lost on a few.
- **Bare share inside the letters:** measured on the one-line texts of the pictures. The thread is laid 0.4 mm
  wide and lined up with the outlines.

  | text | mm | main | here | C |
  |---|---:|---:|---:|---:|
  | Liberation Serif `sass Roses eggs` | 4 | 23.0 % | 1.1 % | 2.6 % |
  | Liberation Serif `sass Roses eggs` | 5 | 30.0 % | 2.8 % | 1.3 % |
  | Liberation Serif `sass Roses eggs` | 6 | 33.5 % | 3.6 % | 0.6 % |
  | Caladea `sass Roses eggs` | 5 | 33.7 % | 6.7 % | |
  | Merriweather `Camp Elk fjord` | 5 | 29.8 % | 5.2 % | 0.1 % |
  | Liberation Sans `sass Roses eggs` | 5 | 31.4 % | 4.5 % | 0.1 % |
  | Open Sans `Camp Elk fjord` | 5 | 26.9 % | 2.9 % | |

  Where a text sews columns on `main`, the two are the same.

## Seen in the pictures

- **5 and 6 mm:** each stroke sews a column along it, and s, a, e and g read. There are no fans from hub points.
  Travel runs cross inside some g's and e's.
- **4 mm:** the columns crowd. Letters of a serif text close up, and Caladea's s sews as small rosettes.

## Round 2: variant B, rows (2026-12-14)

`SC_X_SMALL_ROWS=1` (off by default) has the same reach as `SC_X_GLYPH_HAIRLINES`: a glyph whose text runs. Each
of the glyph's narrow parts sews as a plain tatami fill (`small_rows` in `auto/mod.rs`). It keeps the fill's own
angle and row spacing, with `fill_underlay` false, `pull_compensation_mm` 0 and `expand_mm` 0. A dot too short for
its lines still runs round. The existing fill generator does this without change:

- It runs no edge round the part. Between rows the needle travels under the rows.
- It has no limit on a row's length. A needle point nearer the one before than the shortest stitch, 0.3 mm, is
  left out (`generators/tatami/sew/mod.rs`, `thinned`), so a row shorter than that sews as no stitch of its own.

In the same round, a hairline stretch whose column has no section with length on both rails now runs with
`SC-I0930` (`hairline::sews`, case `diag_sc_i0930_a_stretch_whose_column_has_no_section_runs`). The 4 Lobster Two
texts that A failed with `SC-E0216` now sew. Playfair Display Italic `Camp` at 8 mm fails on `main` too.

### The corpus, 1,455 texts beside `main` 65837cf2

The same texts as round 1: `s5-summary.txt` in the notes has every row.

- **Texts that change:** A and B change the same texts, 606 of them.
- **Stitches:** A sews 3.1 times `main`'s at the median, 5.0 at most. B sews 4.3 times at the median, 7.0 at most.
- **Jump threads:** A has fewer on most changed texts. B has more on about half of them.
- **Thickest:** both are higher on nearly every changed text. Over 3.25 fills where `main` held, A has 4 texts
  (display, 4 mm) and B has 30: 3 serif, the rest display and script. Neither has a text over 4 fills where
  `main` held.
- **Failures:** neither fails a text that `main` sews.
- **Diagnostics:**
  - A gains `SC-I0930` and `SC-W0401` (pieces under 0.3 mm left out).
  - B gains `SC-I0909` on every changed text, `SC-W0304` on 12 to 18 texts per size in sans and display, and
    `SC-W0913` in display.
  - B no longer gives `SC-W0401` or `SC-W1131`.

### Beside C: 14 one-line texts, from serif, sans, mono and display

Bare share inside the letters, the median over the texts that run on `main` at that size:

| mm | texts | main | A | B | C |
|---:|---:|---:|---:|---:|---:|
| 4 | 14 | 25.8 % | 2.5 % | 0.1 % | 0.5 % |
| 5 | 12 | 31.9 % | 4.8 % | 0.1 % | 0.2 % |
| 6 | 5 | 35.6 % | 6.3 % | 0.0 % | 0.6 % |

At least as covered as C: A on 3, 1 and 1 texts; B on 12, 9 and 5 texts.

Each way beside C, the median over the same texts:

| mm | A stitches | A thickest | B stitches | B thickest |
|---:|---|---|---|---|
| 4 | 1.15 times C's | +0.26 fills | 1.73 times C's | +0.75 fills |
| 5 | 1.02 times C's | +0.09 fills | 1.61 times C's | +0.52 fills |
| 6 | 1.05 times C's | +0.21 fills | 1.55 times C's | +0.34 fills |

Jump threads are about level with C for both.

C leaves Sacramento's script 30 to 45 % bare at 4 and 5 mm. A and B leave it 3 to 6 % bare.

## Round 3: B's rows linked end to end (2026-12-14), the bar not met

**Where B's extra stitches went.** At 5 mm, read from the files with one reader. Between B as a tatami fill and
C, on Liberation Serif `sass Roses eggs`:

| | B | C |
|---|---:|---:|
| needle moves | 1,226 | 708 |
| stitches along the rows | 453 (median 0.70 mm) | 347 (median 1.10 mm) |
| other stitches: travel under the rows and between parts | 379 | 63 |
| short turns and edge steps | 310 | 238 |
| locks | 73 | 52 |

Of the 518 more, 316 (61 %) are travel, 106 (20 %) rows split at the staggered needle points, 72 (14 %) turns and
21 (4 %) locks. Liberation Sans `sass Roses eggs` (1,356 against 857) and Merriweather `Camp Elk fjord` (1,294
against 888) split alike.

**The change.** `auto/small_rows.rs`, behind `SC_X_SMALL_ROWS`. Each run of rows that touch across one row
spacing sews back and forth as a manual stitch, a needle point at each row's ends: no travel under the rows, no
staggered points.

**Against the bar,** on the 14 one-line texts beside C, medians:

| mm | texts | stitches | thickest | bare, B | bare, C |
|---:|---:|---|---|---:|---:|
| 4 | 14 | 0.69 times C's | C − 0.24 | 5.1 % | 0.5 % |
| 5 | 12 | 0.74 times C's | C + 0.07 | 4.1 % | 0.2 % |
| 6 | 5 | 0.93 times C's | C + 0.18 | 2.7 % | 0.6 % |

Stitches and thickest meet the bar. Bare doesn't: it is 2.7 to 3.8 points over C, where the bar allows 1. The
letters read worse than B as a fill: the strokes zigzag and diagonals cross the bowls.

**What stands in the way.** The rows are 0.25 mm apart, closer than the shortest stitch, 0.3 mm. So each turn from
one row to the next is too short a stitch, and its needle point is left out (`SC-W0403` on most letters). Each
pair of rows then sews as a diagonal (363 of 746 stitches on the serif text are neither rows nor turns), and the
rows' ends at the edge go bare. Keeping full rows needs the rows sewn in passes, every second row one way and the
rows between on the way back, so that each turn spans 2 rows. That would be a second change, and this round
allowed one.

## Round 4: rows in 2 passes (2026-12-14), the bar not met; this gap is parked

**The change,** behind `SC_X_SMALL_ROWS`: `small_rows::passes`. Each chain of rows sews every second row on the way
out, back and forth, each turn spanning 2 rows (0.5 mm), then the rows between on the way back. Every row is sewn
whole, edge to edge. The way back starts at the near end of its first row when the stitch there is at least the
shortest stitch. Otherwise it starts at the far end, and the stitch between the passes lies along that row. A
single row is sewn as it is. A row shorter than the shortest stitch is left to the manual stitch, which says so
with `SC-W0403` or `SC-W0401`.

**Against the bar,** on the 14 one-line texts beside C, medians:

| mm | texts | stitches | thickest | bare, B | bare, C |
|---:|---:|---|---|---:|---:|
| 4 | 14 | 0.95 times C's | C − 0.06 | 1.8 % | 0.5 % |
| 5 | 12 | 1.06 times C's | C + 0.58 | 1.2 % | 0.2 % |
| 6 | 5 | 1.28 times C's | C + 0.65 | 0.9 % | 0.6 % |

The bar is missed at every size:

- 4 mm: bare is C + 1.4 points.
- 5 mm: the thickest spot is C + 0.58 fills.
- 6 mm: stitches are 1.28 times C's, and the thickest spot is C + 0.65 fills.

Jump threads are 2 to 4 fewer than C's. The corpus wasn't run, and the pictures weren't drawn.

B as a plain tatami fill (commit a0830671, round 2) stays the best result.

## Rerun

Build `stitch` from this branch, set `SC_X_GLYPH_HAIRLINES=1` (A) or `SC_X_SMALL_ROWS=1` (B), and sew each text with `stitch lettering` beside
`main`'s build. The scripts that made the numbers and pictures are kept in the notes, outside the repository:
`s4_corpus.py`, `s4_summary.py` and `s4_pics.py` for round 1; `s5_corpus.py`, `s5_summary.py` and `s5_pics.py` (`bare` for the bare shares) for round 2; `s6_breakdown.py` and `s6_pics.py` for round 3.
