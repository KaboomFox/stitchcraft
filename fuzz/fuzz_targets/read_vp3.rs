//! The VP3 reader on any bytes: no panic, and caps respected.
//! The body, and why it lives elsewhere: `stitchcraft_testkit::fuzz::read_vp3`.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| stitchcraft_testkit::fuzz::read_vp3(data));
