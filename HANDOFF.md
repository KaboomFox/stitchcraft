# Hand-off: a glyph's part kept whole when its cut leaves a piece that crowds (STOPPED at measurement)

Built on main 6ea87d3c: (a) narrow.rs, a glyph part refused for crowding whose cut at its corners leaves a piece
that still crowds sews as one satin column (SC-W1128, `corners::crowded_whole`); (b) `least::Crowding::beside`
excuses a glyph's crowded thread when its picture digitizing sews no satin at all. No requirement, case or docs.

Measured over the font corpus (97 files, 6/12/25 mm, "Sages / eggs 2"), main beside the branch: 190 of 286 texts
change; SC-W1135 lost by 54, gained by 4; 10 texts go over 3.25 fills where main held them. The brief's stop
condition is met. Numbers: the lead's notes folder (gw-corpus.json, gw/summary.txt, pics/gw-sheet.png).

## Round 2 (narrowed): (a) only for a glyph sewn by the lettering rules; (b) excused only when all the glyph's
crowded thread lies in parts kept whole and its picture digitizing sews no satin. `SC_X_LOG=1` logs each part
kept whole (XKEPT) and each crowded column's longest rung (XCROWD). 129 of 286 texts change; SC-W1135 gained 4,
lost 4; 3 texts over 3.25 where main held (bold fonts at 12 mm, a kept-whole S 2.1 to 2.3 mm wide). Numbers in
the lead's notes folder (gw2-corpus.json, gw2-summary.txt, pics/gw2-sheet.png). Stopped here as asked.
