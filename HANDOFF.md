# Hand-off: M15.6 ends and serifs (branch m15.6-ends-serifs)

Deleted in the last commit before the pull request. A successor continues from this file alone.

## The step

Three rules, each built and measured alone against main (`41e92b6c2`), each left out with its numbers when it
meets a stop condition of the brief:

- (b) a stroke cut on a slant within 55° of square ends flat along its cut, stitches turning over the last
  1.5 cut-lengths;
- (c) a refused part with a hole is cut from an inside corner to its hole, then at its corners, kept only
  when every piece is a column;
- (a) a short slab serif is the end of its stem's column, which runs on to the serif's end and ends flat.

They are built in that order: (b) and (c) touch the fewest files, and (a) needs the others' measures.

## Status

- [ ] measuring probe and main's numbers
- [ ] (b) slanted ends
- [ ] (c) the hole cut
- [ ] (a) slab serifs
- [ ] requirements, tests, docs, generated pages, pull request

## How to run

Every cargo: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
CARGO_TARGET_DIR=<own target folder> nice -n 19 cargo …`, one at a time.
