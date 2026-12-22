//! A thread's colour in plain words, for the lists a person threads the machine by.
//!
//! A design's threads mostly have no names of their own, and the name a machine shows is that of the nearest of
//! its few entries, which may be another colour. The words say what a person would call the thread's own colour,
//! from its lightness, its chroma and its hue in CIELAB. They are few on purpose: 2 browns are both brown, and the
//! colour written beside them, or a swatch, tells them apart.

use std::ops::RangeInclusive;

use stitchcraft_core::math;

use super::color::Lab;
use crate::thread::Rgb;

/// A word for the colours of some hues, in whole degrees, lightnesses and chromas, and whether it takes a shade
/// before it, `dark` or `light`.
struct Word {
    hue: RangeInclusive<i32>,
    light: RangeInclusive<i32>,
    chroma: RangeInclusive<i32>,
    word: &'static str,
    shaded: bool,
}

/// A row of [`WORDS`].
const fn word(hue: RangeInclusive<i32>, light: RangeInclusive<i32>, chroma: RangeInclusive<i32>, word: &'static str, shaded: bool) -> Word {
    Word { hue, light, chroma, word, shaded }
}

/// More than any lightness or chroma.
const ANY: i32 = 1_000;
/// The words, the first that fits first.
#[rustfmt::skip]
const WORDS: &[Word] = &[
    word(0..=360, 0..=13, 0..=13, "black", false),
    word(0..=360, 94..=ANY, 0..=7, "white", false),
    word(0..=360, 0..=ANY, 0..=5, "grey", true),
    word(20..=104, 73..=ANY, 0..=13, "cream", false),
    word(20..=104, 73..=ANY, 14..=31, "beige", false),
    word(20..=87, 0..=72, 0..=11, "grey brown", true),
    word(20..=87, 0..=72, 12..=31, "brown", true),
    word(40..=87, 0..=72, 32..=57, "brown", true),
    word(330..=360, 46..=ANY, 0..=ANY, "pink", true),
    word(0..=9, 46..=ANY, 0..=ANY, "pink", true),
    word(10..=19, 61..=ANY, 0..=ANY, "pink", true),
    word(330..=360, 0..=45, 0..=ANY, "red", true),
    word(0..=44, 0..=ANY, 0..=ANY, "red", true),
    word(45..=74, 0..=ANY, 0..=ANY, "orange", true),
    word(75..=104, 0..=54, 0..=ANY, "olive", true),
    word(75..=104, 55..=79, 0..=44, "khaki", true),
    word(75..=104, 0..=ANY, 0..=ANY, "yellow", true),
    word(105..=124, 0..=ANY, 0..=19, "green", true),
    word(105..=124, 0..=54, 0..=ANY, "olive green", true),
    word(105..=124, 55..=ANY, 0..=ANY, "yellow green", true),
    word(125..=169, 0..=ANY, 0..=ANY, "green", true),
    word(170..=214, 0..=ANY, 0..=ANY, "blue green", true),
    word(215..=299, 0..=ANY, 0..=ANY, "blue", true),
    // A pure blue lies where paler colours are purple.
    word(300..=314, 0..=ANY, 70..=ANY, "blue", true),
    word(300..=329, 0..=ANY, 0..=ANY, "purple", true),
];
/// The words for how light a colour is.
const SHADES: &[(RangeInclusive<i32>, &str)] = &[(0..=32, "dark "), (73..=ANY, "light ")];
/// The chromas that are greyish, of a word that isn't a grey or a brown already.
const GREYISH: RangeInclusive<i32> = 6..=19;

/// What a person calls `color`, in a few plain words.
pub fn words(color: Rgb) -> String {
    let lab = Lab::from_rgb(color);
    said(whole(math::to_degrees(math::atan2(lab.b, lab.a))).rem_euclid(360), whole(lab.l), whole(lab.chroma()))
}

/// The words for a colour of `hue` degrees, as light as `light` and as colourful as `chroma`.
fn said(hue: i32, light: i32, chroma: i32) -> String {
    let fits = |word: &&Word| word.hue.contains(&hue) && word.light.contains(&light) && word.chroma.contains(&chroma);
    let Some(Word { word, shaded, .. }) = WORDS.iter().find(fits) else { return "colour".to_string() };
    if !shaded {
        return (*word).to_string();
    }
    let shade = SHADES.iter().find(|(lights, _)| lights.contains(&light)).map_or("", |(_, shade)| shade);
    let greyish = if GREYISH.contains(&chroma) && !word.ends_with("brown") { "greyish " } else { "" };
    format!("{shade}{greyish}{word}")
}

/// `x`, a number of degrees, of lightness or of chroma, to the nearest whole one.
#[allow(clippy::cast_possible_truncation)] // At most a few hundred.
fn whole(x: f64) -> i32 {
    x.round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_thread_004_every_colour_has_words() {
        for (hue, light, chroma) in
            (0..360).flat_map(|hue| (0..=100).step_by(4).flat_map(move |light| (0..=140).step_by(4).map(move |chroma| (hue, light, chroma))))
        {
            assert_ne!(said(hue, light, chroma), "colour", "{hue} {light} {chroma}");
        }
        assert_eq!(
            (said(200, 50, 5), said(200, 50, 6), said(200, 50, 19), said(200, 50, 20)),
            ("grey".into(), "greyish blue green".into(), "greyish blue green".into(), "blue green".into())
        );
    }

    #[test]
    fn req_thread_004_a_colour_is_said_in_the_plain_words_a_person_uses() {
        for (rgb, said) in [
            (0x0A_0A_0A, "black"),
            (0xFF_FF_FF, "white"),
            (0x30_30_30, "dark grey"),
            (0x80_80_80, "grey"),
            (0xC8_C8_C8, "light grey"),
            (0xF0_E8_DA, "cream"),
            (0xE4_CC_A8, "beige"),
            (0x4A_2C_12, "dark brown"),
            (0x7B_4A_2D, "brown"),
            (0x6E_5C_52, "grey brown"),
            (0xC8_1E_23, "red"),
            (0x5A_06_0A, "dark red"),
            (0xF4_A8_C0, "light pink"),
            (0xB4_52_85, "pink"),
            (0xE0_80_20, "orange"),
            (0x6E_68_2A, "olive"),
            (0xA8_A0_60, "khaki"),
            (0xF0_D0_20, "light yellow"),
            (0x8A_8E_72, "greyish green"),
            (0x5A_6A_10, "olive green"),
            (0x9A_B8_30, "yellow green"),
            (0x20_80_40, "green"),
            (0x10_90_90, "blue green"),
            (0x20_50_B0, "blue"),
            (0x00_00_C8, "dark blue"),
            (0x60_70_84, "greyish blue"),
            (0x80_30_A0, "purple"),
        ] {
            assert_eq!(words(Rgb::from_hex(rgb)), said, "#{rgb:06x}");
        }
    }
}
