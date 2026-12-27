# The likeness gate

<!-- implements: crates/stitchcraft-testkit/src/drawings/** -->

Each case of automatic digitizing checks one rule. A change can keep every rule and still lose the dot
of a letter, close a hole or sew the paper round a patch. `cargo xtask likeness` sews a set of our own
drawings, lays the thread on each drawing and measures what differs. Each number has a record, and a
number that gets worse fails the check.

<!-- shot: likeness-badge -->
![A six-sided badge 3 times side by side. The first is the drawing, white mountains and the word CAMP on green in a border of black and gold. The second is the thread, whose letters are thicker. The third is pale and marks the faults. Thin green lines run along the edges, purple lies round the letters, and the insides of the A and the P are dark red.](../images/generated/likeness-badge.png)
<!-- /shot -->

*A drawing of the gate. On the left as drawn, in the middle as sewn, on the right its faults. Thick edges
are green and gaps sewn over purple. The dark red holes are shut.*

## The drawings

The test kit draws 24 of them in code (`crates/stitchcraft-testkit/src/drawings/set.rs`), 30 to 52 mm wide:

- words on a patch in letters 3, 5 and 8 mm high, words on bare fabric, and letters with dots
- thin lines, light lines on a dark ground, dashes and engraved lines
- gaps of 0.5 to 3 mm, and holes and dots 1 to 6 mm across
- a patch on white paper, and a window cut in a ground
- a coloured ground that reaches the picture's rim, with and without a frame
- near colours side by side, stripes and a fade
- rings, a face, a star and a badge

They are general kinds of picture, and none is a copy of one. The letters are block letters drawn in code,
because no font file is in the repository. Each drawing writes itself as an SVG file, which is read and
planned as `stitch plan --auto` does. The same shapes are drawn on a grid of 20 pixels to the millimetre.
That grid is the truth the thread is compared with, so no other program draws it. A fade is compared
with the colour midway between its ends.

The gate has no PNG or JPEG picture. Those are traced by VectorCraft's command line first, which a check on
every pull request can't count on. A fault that only tracing makes is not seen here.

## The numbers

A thread is 0.4 mm wide, so an edge may lie 0.2 mm off its line before anything counts. Lower is better
for every number.

| Number | What it counts |
|---|---|
| `lost` | parts lost: pieces of one colour, 0.3 mm² or larger, without thread of their colour within 0.2 mm on half of their area |
| `shut` | holes shut, among them the insides of letters: less than half of the hole is left open |
| `grounds` | large grounds left bare |
| `recoloured` | parts sewn in another colour that still stand out |
| `paper` | mm² of thread more than 0.5 mm from anything drawn |
| `bare` | mm² of a drawn colour without thread |
| `slivers` | the same in slivers under 0.3 mm wide, which a line sewn too thin leaves |
| `colour` | mm² of thread in a wrong colour, more than 0.5 mm from where it belongs |
| `gaps` | mm² sewn over where a ground is less than 3 mm wide |
| `thick` | mm² of thread 0.2 to 0.5 mm past its edge |
| `toothed` | how far the sewn edges stray from their own mean within 0.75 mm, in mm |

Each pixel has one fault at most, so a dot that is lost adds nothing to the areas. A thread has the
drawn colour when it is nearer than 15 by CIEDE2000 and no colour beside it is nearer. The cases of the measure
put one fault at a time into a small design sewn by hand, and each moves its own number alone
(`crates/stitchcraft-testkit/src/drawings/measure/tests.rs`).

The report also gives the threads that lie loose between shapes, their number and length. They are not
judged, because the machine makes them and a person cuts them.

The limits come from the measure's experiment on 2026-12-27, which scored 49 pairs of plans judged by eye. The
score was better on each of the 29 that the eye called better. That score weighed the numbers and the whole
look together. The gate judges each number by itself instead, so that a gain in one can't hide a loss in another.

The `fabric::likeness` measure of the test kit is another one. It asks how many parts of a traced picture
digitizing keeps, and starts from the design as read
([likeness](image-to-embroidery.md#likeness)). The gate starts from what was drawn, so it also sees what
the reader drops or colours wrong.

## The records

`conformance/likeness.toml` lists every number of every drawing, today's known faults among them. The grounds
drawn up to the rim are bare today, and the record says so.

- `lost`, `shut`, `grounds` and `recoloured` fail when they are above their record.
- The areas fail when they are more than 3 % and 0.1 mm² above it, and `toothed` when it is more than 3 %
  and 0.002 mm above. Sewing the same design 0.05 mm to the side moves the numbers by 1 to 2 %.
- A number that is better by as much gives a warning that asks to tighten the record.

`cargo xtask likeness --record` tightens every record in one run. It lowers each to today's number, adds
those of a new drawing and drops those of a drawing that is gone. It never raises one. A record is raised
by hand, in a pull request that says why.

## A failure

Each drawing that fails is written to `target/likeness/`, as in the picture above, and CI keeps the
pictures with the run. `cargo xtask likeness --pictures` writes all of them. Lost parts are marked red, shut
holes dark red, bare fabric blue, wrong colours orange, thread on paper pink, gaps purple and thick
edges green.

The gate is one of the `conformance` group ([the gates in CI](guardrails.md#the-gates-in-ci)).

## A new drawing

Add it to `set.rs` with a name of its own, run `cargo xtask likeness --record --pictures`, and look at its
picture before committing the record. The count in the test of `set.rs` goes up by one.
