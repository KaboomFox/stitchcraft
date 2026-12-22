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
- Question 3. How the colours are chosen matters more than how many. Traced into shapes, 12 photos, wanted colours, off / blurred:
  the tracer's own 9 colours 12.2 / 8.8, its own 13 colours 11.2 / 7.9; 9 colours picked for the photo as a whole 9.2 / 5.7, 7 so picked 9.9 / 6.4.
  Still open there: small coloured areas (a red roof, a red nose) lose their thread when only area counts. A power on the distance is being measured.
- Question 4. The order is right already: median 7 changes for 8 colours; 13 of 31 tracings go back to a thread, 1 time (2 of them 2 times).

## Next
- The picks sewn for real, sheets beside the source, `main` and the other program. Check that `SC_X_PHOTO` unset gives `main`'s files byte for byte.
