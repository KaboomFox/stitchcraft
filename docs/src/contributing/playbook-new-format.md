# Playbook: add a machine format

1. **Collect the facts** from public specifications or MIT/Apache-licensed implementations, and record
   the sources at the top of the module and, if data is derived, in `NOTICE`.
2. **Write the format page section** in `docs/src/design/formats.md`: structure, units, axis, command
   encoding, per-record limits, colours, gotchas.
3. **Requirements and cases:** golden files for canonical plans, round trip, commands, empty files,
   limits (`REQ-FMT-*` per format).
4. **Module:** `crates/stitchcraft-formats/src/<format>/` with `write.rs`, `read.rs`, `consts.rs`,
   `tests.rs`. Readers: check every length and offset before use, cap counts, return typed errors;
   `indexing_slicing` is denied here.
5. **Fuzz target:** a body `read_<format>` in `stitchcraft-testkit::fuzz` (its tests run it on the
   new golden files), a one-line target in `fuzz/fuzz_targets/read_<format>.rs`, its name in the
   `fuzz` matrix of `nightly.yml`; run it for 10 minutes locally (`cargo +nightly fuzz run
   read_<format>`). The format's golden files join the seed corpus by themselves.
6. **Oracle:** add the format to the pyembroidery oracle job if pyembroidery supports it.
7. **Profiles:** if a machine uses it, add or update a profile — and schedule a machine test before
   calling it supported.
<!-- shot: testsheet-ts-02 -->
![TS-02 as it will sew on a machine that cuts no jump. It has 4 red rows of 2 dashes on the left and 4 blue ones on the right. Loose threads join the dashes and the rows on both sides, thinner than the stitches. A green line lies below them, with a gap at its stop.](../images/generated/testsheet-ts-02.png)
<!-- /shot -->

*TS-02 has the colour changes, stops, jumps and trims that a format has to keep.*

