//! A thread's colour in plain words, for the lists a person threads the machine by.
//!
//! A design's threads mostly have no names of their own, and the name a machine shows is that of the nearest of
//! its few entries, which may be another colour. The words say what a person would call the thread's own colour,
//! from its lightness, its chroma and its hue in CIELAB. They are few on purpose: 2 browns are both brown, and the
//! colour written beside them, or a swatch, tells them apart.

use stitchcraft_core::math;

use super::color::Lab;
use crate::thread::Rgb;

/// What a person calls `color`, in a few plain words.
pub fn words(color: Rgb) -> String {
    let lab = Lab::from_rgb(color);
    let (light, chroma) = (lab.l, lab.chroma());
    let turn = math::to_degrees(math::atan2(lab.b, lab.a));
    let hue = if turn < 0.0 { turn + 360.0 } else { turn };
    if light < 14.0 && chroma < 14.0 {
        return "black".to_string();
    }
    if light > 93.0 && chroma < 8.0 {
        return "white".to_string();
    }
    let shade = if light < 33.0 {
        "dark "
    } else if light > 72.0 {
        "light "
    } else {
        ""
    };
    if chroma < 5.0 {
        return format!("{shade}grey");
    }
    if (25.0..105.0).contains(&hue) && light > 72.0 && chroma < 32.0 {
        return if chroma < 14.0 { "cream" } else { "beige" }.to_string();
    }
    if (25.0..80.0).contains(&hue) && light < 72.0 && chroma < 58.0 && !(hue < 40.0 && chroma > 42.0) {
        return format!("{shade}{}", if chroma < 12.0 { "grey brown" } else { "brown" });
    }
    let name = named(hue, light);
    if chroma < 14.0 { format!("{shade}{name} grey") } else { format!("{shade}{name}") }
}

/// The name of a colour of `hue` degrees, 0 to 360, that is neither grey nor brown, as light as `light`.
fn named(hue: f64, light: f64) -> &'static str {
    match hue {
        h if !(20.0..345.0).contains(&h) => {
            if light > 60.0 {
                "pink"
            } else {
                "red"
            }
        }
        h if h < 45.0 => "red",
        h if h < 75.0 => "orange",
        h if h < 105.0 => {
            if light < 60.0 {
                "olive"
            } else {
                "yellow"
            }
        }
        h if h < 125.0 => {
            if light < 55.0 {
                "olive green"
            } else {
                "yellow green"
            }
        }
        h if h < 170.0 => "green",
        h if h < 215.0 => "blue green",
        h if h < 300.0 => "blue",
        _ => "purple",
    }
}
