# x/letters-onward (experiment on m13-best-way, never merged as it is)

Question: #434 leaves fewer jump threads than main, but they cross letters. Can each letter end toward the next one?

`SC_X_LETTERS` (comma list; unset is #434 byte for byte):
- `onward`: a glyph's last element ends toward the middle of the right side of its box; the route also started near the needle and ended near the next letter is a 4th way (`Way::RouteBeside`).
- `pick`: of the ways within `SC_X_TIE` fills (0.15) of the lowest, the one that leaves the least jump thread showing (`rows_way::showing`, by the stops' covering test), then the fewest cuts and so on.

Method notes from C (Apache-2.0, read only): with an exit, its sections finish only near the exit (`section_order`), and a letter's search asks whether each end reaches the next letter unseen. Ours looked at the end only after the thickness.

Bar: slanted visible jumps (over 20 degrees, 1 mm or more uncovered) not above main's, uncovered sum at or under #434's, thickest under main's at the median; by eye no thread across an S, a counter or a letter's middle where main has none.

Round 2 words: `enter` (sections come in at the outline place nearest the needle and run to the first section under rows to come, C's method), `main` (main's own way is read too, and a way no thicker than it by `SC_X_OVER` (0) is allowed), `few` (with `onward,pick`: only main's way and the 2 beside the letters, 3 ways as in #434). `SC_X_LOG` prints each piece's readings.
Numbers on the 200 texts, round 1 (tools: notes/best-way-work/x_run.py): uncovered mm main 2,531, #434 1,545, onward 573, onward,pick at tie 0.15 439, at 0.40 232, C 2,497; slanted visible 43, 260, 184, 140, 68, 378; thickest median 1.98, 1.67, 1.69, 1.73, 1.81, 1.88.

Round 3 (words `onward,pick,enter,few`, tie 0.15): `SC_X_FLOOR` (2.2) a level in fills under which thickness does not decide, `SC_X_ENDTIE` (0.3, was 1.0) how near the exit sections must end, `SC_X_PAST` (0.1) how much farther outside than main's way.
All 1,455 texts, main / #434 / this (level 2.2, end 0.3) / C: uncovered mm 19,288 / 11,317 / 1,573 / 19,307; slanted visible 314 / 1,847 / 252 / 3,042; thickest median 1.98 / 1.66 / 1.83 / 1.91; rises over 0.3: 12; boxes 0 out. Crossings left: ways refused at 0.32 mm outside against 0.21 + 0.1, or at 2.38 fills against 2.2.

Round 4, the 2 best (`onward,pick,enter,few`, `SC_X_TIE=0.15 SC_X_ENDTIE=0.3 SC_X_PAST=0.15`), all 1,455 texts, level 2.2 / 2.4, main in brackets: uncovered mm 1,391 / 1,185 (19,288); slanted visible 237 / 205 (314); jumps crossing a letter 76 / 70 (209; #434 959; C 1,928); texts with more crossings than main 20 / 15; thickest median 1.82 / 1.83 (1.98); rises over 0.3 12 / 25; box out over 0.1 mm: 1 text, 590. Planning 1.78 times main's CPU.
Recommended: level 2.2. Sheets: notes/best-way-work/pics/onward-22 and onward-24. Not started: the proof in #434 (waits for the lead's look at the sheets).
For the proof: 590 grows by 1 needle point 0.34 mm outside, probably the turn rule at the join of a run and a row (the cause clear_of_turns fixed for rows): fix it there, then the outline limit may go back to 0.1. What still crosses: the m of italic faces, whose joined ways read 2.5 to 2.8.
