# EXPERIMENT x/serif-s: the serif s at 5 and 6 mm (not for merging)

Branch from serif-columns-from (M15.28). Switches:
- `SC_X_DEBUG=1`: prints why each glyph part is refused and how much each column crowds.
- `SC_X_SERIF_S=whole`: a glyph part refused for crowding, whose cut at its corners leaves a piece that still
  crowds, isn't cut; it sews as one satin column all the same (SC-W1128).
- `SC_X_SERIF_S=runwhole`: such a part runs along its middle whole (SC-W1128).
- `SC_X_SERIF_S=nowiden` (crowded pieces not widened) and `run` (crowded pieces run): tried, not kept.

Cause found: the serif s is refused because its spine crowds 2.11 mm of one edge per 1 mm of the other at 5 mm
(the sans s 1.91, under 2, sews as one column). The corner cut then finds corners only at its ends and serif
spurs: 3 small pieces (0.04, 0.49 and 0.70 mm²) and the spine, which still crowds 2.17 and sews satin all the
same. At 5 mm the small pieces' columns fan across the spine.

Numbers and pictures: the lead's notes folder (margins-serif-work, xs_measure.py, xs-rows.json, pics/xs-*).

## Results (2026-12-13)
- `whole`: the serif s sews as one satin column (SC-W1128 still says it crowds). sass Roses eggs, serif 5 mm:
  655 stitches, 4 threads to cut, thickest 1.80 (PR 421: 746, 9, 1.85). 8 mm: 1,096, 8, 2.43 (PR: 1,230, 12, 2.36).
  At 6 mm the s-heavy text trips the existing text fallback (SC-W1135): the whole text sews as a picture's
  shapes, which at that size runs, as on main. Over a-z, A-Z and 0-9 only s and S change.
- `runwhole`: the s runs along its middle among satin letters: 17 to 24 % of the text bare. Not kept.
- Held-out set with `whole`: level with main on every measure on all 60.
