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

- The pick, final: 8 colours; as in round 1, and a pixel counts by its colour's share of the photo to the power -0.4, so that a small colour far from
  the rest gets a thread. Pixels take their thread with the plane of hues counted 1.5 times too, which keeps grey off skin. A stronger power on the
  distance (3, 4) made the mean 1.0 to 2.3 worse; swapping the cheapest thread for the furthest region helped least.
- Fewer than 8 (within 0.5 of 8's distance, no more regions far off, the worst no more than 1 further) takes 7 on 23 of 100 photos and saves 1 change. By eye 3 of
  the 23 lose something: blue trunks and clean skin, a red bottle, a calf's face. Not worth it: 8 stays.
- Flat, traced, wanted colours. A region is 4 mm2 or more of the photo; it is far off when it ends more than 25 (HyAB) away:

| Set | Choice | Off | Blurred | Regions far off | Worst region | Photo's own colours kept | Patches |
|---|---|---|---|---|---|---|---|
| design, 100 | main, 8 of the machine's 61 | 19.9 | 15.3 | 8.8 % | 37.9 | 79 % | 284 |
| design, 100 | 8 picked | 10.0 | 6.2 | 0.4 % | 23.5 | 86 % | 179 |
| held out, 250, once | main, 8 of the machine's 61 | 19.4 | 15.1 | 10.6 % | 39.9 | 77 % | 256 |
| held out, 250, once | 8 picked | 9.9 | 6.3 | 0.6 % | 23.3 | 88 % | 161 |

  Nearer than main on 350 of 350 photos.
- Sewn, 20 photos by a fixed rule, the nearest of 425 spools: main 21.1 / 16.9 with 55 loose threads, picked 14.2 / 10.5 with 32; changes 7 to 9 in both.
- What the tracer gets: `imageTrace.make` with `palette: documentLibrary`, a library of our threads and `colors: 8`, as `stitch plan` already sends for kept
  threads. Sewn from the photo it leaves 51.5 loose threads and up to 11 changes; from our own picture in 8 flat colours 32 and up to 9, at the same distance. So:
  hand it the flat picture (`file.place` takes its bytes, as for the cut-out subject) and the library. Measured with VectorCraft's tracer crate 0.25.0, not yet
  through its command line.

## Next
The proof, if the lead decides so: the pick in the `stitch` app (it reads pictures only with the `cutout` feature), the naming rule, the list with its swatches.

# Round 3: detail

The rule of round 2 ironed fur and other soft texture flat. "Fine detail" is how well the piece keeps the photo's light and dark between blurs of 0.4 and
1.2 mm (1 is all of it). The new rule, one for every photo, 8 colours:

- **The sheet.** 8 pixels to the millimetre in place of 4, smoothed over 0.1 mm in place of 0.15; its fine light and dark made 0.7 stronger.
- **The pick.** As in round 2, on the photo with its fine light and dark 0.25 stronger. A pixel counts 1 to 6 times by how far its colour (blurred over 0.4 mm)
  stands from what is round it (over 3 mm), full at 30: eyes, noses, markings.
- **The laying.** Hues count 1.25 times, up to 2 times where a point stands out, and such a point's distance counts up to 3 times.
- **The joining.** No fixed areas. A patch joins when that costs less, in distance times mm2, than its price: 18 times the photo's own fine contrast (the median
  over the photo of its rms over 2 mm), between 9 and 100, and 12 more for each millimetre past 5 that it lies from the rest of its thread. The cheapest join first.
  Under 0.3 mm2 always joins.
- **Over 9 thread changes** the price goes up by 1.3 and it is laid and planned again, 3 times at the most, then with one thread fewer.

Sewn, medians, `main` | round 2 | this: 28 cats and dogs, fine detail 0.815 | 0.794 | 0.844, loose threads 50 | 29 | 27.5; 25 photos of soft texture 0.769 | 0.724 | 0.784,
56 | 34 | 33; 20 others 0.836 | 0.803 | 0.848, 45 | 29.5 | 27.5. Colour distance 0.2 more than round 2 in the mean. At most 9 changes on every photo. Behind `main` in
fine detail on 8 of the 73. Held out, traced only, once: 27 cats and dogs 0.804 to 0.853, 81 textured 0.749 to 0.816, 169 others 0.809 to 0.865.
