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

## Next
- Check that `SC_X_PHOTO` unset gives `main`'s files byte for byte, and what `names` changes on logos, patches and text.
