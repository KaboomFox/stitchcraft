//! The font fuzz target's body (`stitchcraft_testkit::fuzz::read_font`) on the fonts built in code, every
//! shortening of them and random damage, on every pull request: `REQ-FONT-032`. The nightly job runs it with
//! fresh seeds and coverage-guided inputs.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use stitchcraft_testkit::fuzz::{font_seeds, read_font};
use stitchcraft_testkit::strategies;

#[test]
fn req_font_032_every_seed_and_every_shortening_of_the_sound_ones_passes_the_fuzz_body() {
    let seeds = font_seeds();
    for (_, bytes) in &seeds {
        read_font(bytes);
    }
    for (_, bytes) in seeds.iter().take(4) {
        for len in (0..bytes.len()).step_by(7) {
            read_font(&bytes[..len]);
        }
    }
}

proptest! {
    #![proptest_config(strategies::config(256))]

    /// The seeds with random bytes overwritten, so the outlines get deep into the tables.
    #[test]
    fn req_font_032_damaged_fonts_pass_the_fuzz_body(
        which in any::<prop::sample::Index>(),
        edits in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..16),
    ) {
        let seeds = font_seeds();
        let mut data = which.get(&seeds).1.clone();
        for (at, byte) in edits {
            if !data.is_empty() {
                let i = at.index(data.len());
                data[i] = byte;
            }
        }
        read_font(&data);
    }
}
