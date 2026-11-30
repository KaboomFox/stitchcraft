//! The glyph outlines on any bytes: no panic, refusals and warnings by their codes only.
//! The body, and why it lives elsewhere: `stitchcraft_testkit::fuzz::read_font`.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| stitchcraft_testkit::fuzz::read_font(data));
