# x/glyph-hairlines: a letter's thin stroke sewn by the hairline rule (experiment)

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

## Rerun

Build `stitch` from this branch, set `SC_X_GLYPH_HAIRLINES=1`, and sew each text with `stitch lettering` beside
`main`'s build. The scripts that made the numbers and pictures are kept in the notes, outside the repository:
`s4_corpus.py`, `s4_summary.py` and `s4_pics.py`.
