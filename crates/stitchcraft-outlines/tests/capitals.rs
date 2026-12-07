//! The measured capitals' height's cases (`REQ-FONT-056`), on fonts built in code
//! (`stitchcraft_testkit::fonts`).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Exhausted};
use stitchcraft_outlines::{Font, Instance};
use stitchcraft_testkit::fonts::{self, Glyph};

/// A font of the glyph for a missing character and `capitals`, stating capitals 700 units tall.
fn font_of(capitals: Vec<Glyph>) -> Font {
    let mut glyphs = vec![fonts::glyphs()[0].clone()];
    glyphs.extend(capitals);
    Font::open(fonts::stating(&glyphs, &[], Some(700)), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap()
}

/// The measured capitals' height of a font of bars, each a character and its top.
fn measured(bars: &[(char, i16)]) -> Result<Option<(f64, f64, f64)>, Exhausted> {
    let font = font_of(bars.iter().map(|&(ch, top)| fonts::capital(ch, top)).collect());
    font.measured_capitals(&mut Budget::DEFAULT.meter())
}

#[test]
fn req_font_056_the_capitals_height_is_the_median_top_of_h_i_e_and_x_with_their_range() {
    // Of 4, the mean of the middle 2, in whatever order the font has them, between the lowest and the highest.
    assert_eq!(measured(&[('X', 710), ('H', 690), ('I', 700), ('E', 694)]), Ok(Some((690.0, 697.0, 710.0))));
    // Of 3, the middle one.
    assert_eq!(measured(&[('X', 720), ('H', 694), ('E', 700)]), Ok(Some((694.0, 700.0, 720.0))));
    assert_eq!(measured(&[('I', 660)]), Ok(Some((660.0, 660.0, 660.0))));
    // Other letters don't count: O overshoots the line, and h is no capital.
    assert_eq!(measured(&[('O', 720), ('H', 694), ('h', 750)]), Ok(Some((694.0, 694.0, 694.0))));
    assert_eq!(measured(&[('O', 720), ('A', 700)]), Ok(None));
    // A capital whose top lies on the baseline or below it measures nothing.
    assert_eq!(measured(&[('H', -50)]), Ok(None));
    assert_eq!(measured(&[('H', -50), ('I', 680)]), Ok(Some((680.0, 680.0, 680.0))));
}

#[test]
fn req_font_056_a_capital_without_an_outline_measures_nothing() {
    let empty = Glyph { ch: Some('I'), advance: 200, contours: Vec::new(), components: Vec::new() };
    let font = font_of(vec![empty.clone(), fonts::capital('E', 690)]);
    assert_eq!(font.measured_capitals(&mut Budget::DEFAULT.meter()), Ok(Some((690.0, 690.0, 690.0))));
    assert_eq!(font_of(vec![empty]).measured_capitals(&mut Budget::DEFAULT.meter()), Ok(None));
}

#[test]
fn req_font_056_measuring_is_charged_to_the_budget() {
    let font = font_of(vec![fonts::capital('H', 700)]);
    // A unit for each of the 4 letters looked up, and one for each of H's 5 outline commands.
    for max_work in 0..9 {
        let mut meter = Budget { max_work, ..Budget::DEFAULT }.meter();
        assert!(font.measured_capitals(&mut meter).is_err(), "{max_work}");
    }
    let mut meter = Budget { max_work: 9, ..Budget::DEFAULT }.meter();
    assert_eq!(font.measured_capitals(&mut meter), Ok(Some((700.0, 700.0, 700.0))));
}
