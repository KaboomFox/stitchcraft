# x/photo-colours: an experiment, never merged

Question: a photo sewn with under 10 thread changes that looks right beside its source photo. Brief, scripts, numbers and sheets are in the
work notes, not in the repository. 12 design photos in 31 tracings.

## Done
- Question 1 and 2, by recolouring the flat traces (no build). Mean distance to the source photo (HyAB), and seen from half a metre:

| Thread list and rule | Off | Off, blurred | Too vivid, % of area | Threads |
|---|---|---|---|---|
| the wanted colour itself | 12.8 | 9.5 | 0.0 | 7.4 |
| the 61 entries, today's rule | 22.3 | 17.8 | 4.4 | 7.4 |
| the 61, HyAB, share if more than 8 worse | 20.1 | 16.2 | 0.2 | 6.8 |
| a chart of 425, HyAB, share if more than 8 worse | 15.0 | 11.6 | 0.0 | 7.4 |

- The plan, its preview, its report and the printed list already keep the wanted colour exactly. Only the file's index is one of the 61.

- Question 2. HyAB is wrong for logos: a plain blue is named Purple, a dark brown Amber Red, on 21 of 45 drawings. What spoils a photo is a grey
  thread named by a vivid entry. So: today's rule (every thread its own name, CIEDE2000) plus a charge of 0.5 for each step of chroma an entry is
  more than 20 above the thread. Area named much too vivid 11.9 % to 0.5 %, on the photos not traced in the 61 already; 3 of 45 drawings renamed (a teal, from Electric Blue to
  Peacock Blue, which is nearer). It is behind `SC_X_PHOTO=names` (`palette/x_photo.rs`); `hyab` is the other rule.
- Question 3. How the colours are chosen matters more than how many. Best so far: pick the threads for the photo as a whole, by the smallest sum of
  squared distances over its pixels (HyAB in CIELAB, the plane of hues counted 1.5 times), each thread the weighted median of its pixels; then a
  patch under 4 mm2 joins its neighbours unless it is at least 0.8 mm2 and stands out from them by more than 22; then trace in those threads.
  The square and the 1.5 bring back a red roof and a red nose that area alone loses. Plateaus: powers 1.5 to 2, hue 1.5 to 2.
- Sewn for real, 12 photos, every wanted colour threaded with the nearest spool of a large chart (425), off / blurred, medians for the counts:

| Choice | Off | Blurred | Colour kept | Changes, median (max) | Goes back | Loose threads | Stitches |
|---|---|---|---|---|---|---|---|
| main, today's trace in 8 or 9 colours | 15.2 | 11.8 | 67 % | 7.5 (8) | 0 | 37 | 20,923 |
| 7 picked | 12.8 | 9.3 | 80 % | 6.5 (8) | 0.5 | 25 | 15,963 |
| **8 picked** | 12.4 | 9.0 | 80 % | 7.5 (9) | 0.5 | 27.5 | 16,830 |
| 9 picked | 12.4 | 9.0 | 83 % | 9 (11) | 1 | 30.5 | 17,571 |
| 13 picked, for reference | 11.8 | 8.4 | 88 % | 12 (13) | 0 | 40.5 | 18,670 |

  Main threaded by the names on the screen, as its file says: 22.2 / 17.9.
- Question 4. The order is right already. 13 of 31 tracings go back to a thread, 1 or 2 times; the drawings themselves need none (0 mm2 wrongly on top
  for shapes side by side). The returns come from areas sewn whole under what fills their holes (`SC-I0908`). With 9 threads that makes up to 11 changes,
  with 8 at most 9. Left as the next step.

- What a file can carry. PES version 1, which we write: 1 byte for each thread step, one of the machine's entries, no colour and no name of ours. DST: no
  colours at all. A PES version 6 header can hold a list of threads with colours, which other programs read; a PE800 sews from the PEC block, which
  has only the bytes. So the wanted colour lives in the plan, its preview, its list and its report, and all four keep it today. What loses it:
  (1) the screen's name, when a person threads by it; (2) `stitch plan photo.png`, which gives the tracer only the 61 entries to trace in.
- Checked with the built switch: unset, all 31 photo tracings and all 45 drawn logos, patches and texts are `main`'s files byte for byte. With `names`,
  3 of the 45 drawings change, 1 to 4 bytes each: a teal is named Peacock Blue in place of Electric Blue. The 12 photos' files, read back, have the names worked out before.

## Next, if it is kept
1. `stitch plan photo.png` picks 8 colours for the photo as a whole and has them traced, in place of the 61 entries.
2. The list says "thread 3, a brown, #a07860; the screen says Light Brown", and tells a person to thread by the list. Plain words alone don't tell
   5 browns apart: it needs a swatch.
3. The naming rule. 4. The returns that `SC-I0908` makes (above), then 9 threads fit under 10 changes.

## Not solved
Small colours still go: green eyes, a green, a pink and a dark blue hat. Dark brown eyes in dark fur go. Two wanted colours can have one nearest spool (3 of 12
photos). 12 photos are few. Nothing here is sewn on fabric.

## How to run it
`SC_X_PHOTO=names stitch plan FILE.svg --auto --style photo -o out.pes`, on a picture already traced in the picked colours. The picking is only in the
experiment's scripts, in the work notes.

# Round 2

A public set of 500 natural photos, kept in the work notes, measuring only, never in the repository. Split by a hash before anybody looked: 250 design, 250
held out (numbers only, once). The first 100 design photos are judged by eye, and every fifth of them is sewn.

- The pick, final: as in round 1, and a pixel counts by its colour's share of the photo to the power -0.4, so that a small colour far from the rest gets a
  thread. Pixels take their thread with the plane of hues counted 1.5 times too, which keeps grey off skin. Then fewer than 8 threads where the photo is
  within 0.5 of 8's distance, with no more regions far off and the worst no more than 1 further: 7 on 23 of 100 photos.
- Flat, 100 design photos, wanted colours: mean distance 9.47 before, 9.71 now; regions of 4 mm2 or more that end over 25 off 0.6 % before, 0.3 % now; the
  worst region 25.3 before, 22.7 now; photos with such a region 41 before, 28 now.
- What the tracer gets: `imageTrace.make` with `palette: documentLibrary`, a library of our threads and `colors: 8`, as `stitch plan` already sends for kept
  threads. With the photo it gives 317 patches; with our own picture in 8 flat colours 179, for 0.4 more distance. So: hand it the flat picture and the library.
