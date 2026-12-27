//! Block letters drawn in code for the likeness gate's words: no font file is in the repository.
//!
//! A letter is a list of outlines on a grid 7 units high, its strokes 1 unit wide, drawn where an odd
//! number of them hold a place. So a letter 3 mm high has strokes of 0.43 mm, about a thread.

use stitchcraft_plan::Rgb;

use super::{At, Outline, Paint, Shape};

/// The height of a letter, in units.
const HEIGHT: f64 = 7.0;
/// The units between 2 letters, and those of a space.
const BETWEEN: f64 = 1.2;
const SPACE: f64 = 2.5;

type Outlines = &'static [&'static [At]];

/// A square dot.
const DOT: &[At] = &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The width and the outlines of `letter`.
fn outlines(letter: char) -> (f64, Outlines) {
    match letter {
        'A' => (
            5.0,
            &[
                &[(0.0, 7.0), (2.0, 0.0), (3.0, 0.0), (5.0, 7.0), (3.95, 7.0), (3.4, 5.0), (1.6, 5.0), (1.05, 7.0)],
                &[(1.85, 4.0), (3.15, 4.0), (2.5, 1.7)],
            ],
        ),
        'C' => (
            5.0,
            &[&[
                (1.0, 0.0),
                (4.0, 0.0),
                (5.0, 1.0),
                (5.0, 2.2),
                (4.0, 2.2),
                (4.0, 1.4),
                (3.6, 1.0),
                (1.4, 1.0),
                (1.0, 1.4),
                (1.0, 5.6),
                (1.4, 6.0),
                (3.6, 6.0),
                (4.0, 5.6),
                (4.0, 4.8),
                (5.0, 4.8),
                (5.0, 6.0),
                (4.0, 7.0),
                (1.0, 7.0),
                (0.0, 6.0),
                (0.0, 1.0),
            ]],
        ),
        'E' => (
            4.4,
            &[&[
                (0.0, 0.0),
                (4.4, 0.0),
                (4.4, 1.0),
                (1.0, 1.0),
                (1.0, 3.0),
                (3.8, 3.0),
                (3.8, 4.0),
                (1.0, 4.0),
                (1.0, 6.0),
                (4.4, 6.0),
                (4.4, 7.0),
                (0.0, 7.0),
            ]],
        ),
        'I' => (1.0, &[&[(0.0, 0.0), (1.0, 0.0), (1.0, 7.0), (0.0, 7.0)]]),
        'K' => (
            5.0,
            &[&[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 3.1),
                (3.6, 0.0),
                (4.9, 0.0),
                (2.3, 3.1),
                (5.0, 7.0),
                (3.75, 7.0),
                (1.6, 3.9),
                (1.0, 4.6),
                (1.0, 7.0),
                (0.0, 7.0),
            ]],
        ),
        'L' => (4.2, &[&[(0.0, 0.0), (1.0, 0.0), (1.0, 6.0), (4.2, 6.0), (4.2, 7.0), (0.0, 7.0)]]),
        'M' => (
            6.0,
            &[&[
                (0.0, 7.0),
                (0.0, 0.0),
                (1.2, 0.0),
                (3.0, 3.6),
                (4.8, 0.0),
                (6.0, 0.0),
                (6.0, 7.0),
                (5.0, 7.0),
                (5.0, 2.0),
                (3.4, 5.2),
                (2.6, 5.2),
                (1.0, 2.0),
                (1.0, 7.0),
            ]],
        ),
        'P' => (
            5.0,
            &[
                &[(0.0, 0.0), (4.0, 0.0), (5.0, 1.0), (5.0, 3.0), (4.0, 4.0), (1.0, 4.0), (1.0, 7.0), (0.0, 7.0)],
                &[(1.0, 1.0), (3.6, 1.0), (4.0, 1.4), (4.0, 2.6), (3.6, 3.0), (1.0, 3.0)],
            ],
        ),
        'i' => (1.0, &[DOT, &[(0.0, 2.2), (1.0, 2.2), (1.0, 7.0), (0.0, 7.0)]]),
        'j' => (
            2.0,
            &[
                &[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
                &[(1.0, 2.2), (2.0, 2.2), (2.0, 6.0), (1.0, 7.0), (0.0, 7.0), (0.0, 6.0), (0.6, 6.0), (1.0, 5.6)],
            ],
        ),
        'n' => (4.0, &[&[(0.0, 2.2), (3.0, 2.2), (4.0, 3.2), (4.0, 7.0), (3.0, 7.0), (3.0, 3.6), (2.6, 3.2), (1.0, 3.2), (1.0, 7.0), (0.0, 7.0)]]),
        'o' => (
            4.2,
            &[
                &[(1.0, 2.2), (3.2, 2.2), (4.2, 3.2), (4.2, 6.0), (3.2, 7.0), (1.0, 7.0), (0.0, 6.0), (0.0, 3.2)],
                &[(1.4, 3.2), (2.8, 3.2), (3.2, 3.6), (3.2, 5.6), (2.8, 6.0), (1.4, 6.0), (1.0, 5.6), (1.0, 3.6)],
            ],
        ),
        _ => (SPACE, &[]),
    }
}

/// The width of `text` in letters `height` high, in millimetres.
fn width(text: &str, height: f64) -> f64 {
    let units: f64 = text.chars().map(|letter| outlines(letter).0 + BETWEEN).sum();
    (units - BETWEEN) * height / HEIGHT
}

/// `text` in block letters `height` mm high in `colour`, one shape for each letter, its top in the middle at
/// `middle`. The letters are those of the drawings' words; any other character is a space.
pub fn word(text: &str, (middle, top): At, height: f64, colour: Rgb) -> Vec<Shape> {
    let unit = height / HEIGHT;
    let mut left = middle - width(text, height) / 2.0;
    let mut shapes = Vec::new();
    for letter in text.chars() {
        let (wide, drawn) = outlines(letter);
        let placed = |outline: &&[At]| outline.iter().map(|(x, y)| (left + x * unit, top + y * unit)).collect();
        if !drawn.is_empty() {
            shapes.push(Shape { outline: Outline::Area(drawn.iter().map(placed).collect()), paint: Paint::Flat(colour) });
        }
        left += (wide + BETWEEN) * unit;
    }
    shapes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_as_high_as_asked_and_lies_round_its_middle() {
        let shapes = word("jAM oCEPnILK i", (50.0, 10.0), 14.0, Rgb::new(0, 0, 0));
        assert_eq!(shapes.len(), 12, "one shape a letter, none for a space");
        let mut points = Vec::new();
        for shape in &shapes {
            let Outline::Area(outlines) = &shape.outline else { panic!("a letter is an area") };
            points.extend(outlines.iter().flatten().copied());
        }
        let ends = |of: fn(&At) -> f64| (points.iter().map(of).fold(f64::MAX, f64::min), points.iter().map(of).fold(f64::MIN, f64::max));
        assert_eq!(ends(|p| p.1), (10.0, 24.0));
        let (left, right) = ends(|p| p.0);
        assert!(((left + right) / 2.0 - 50.0).abs() < 1e-9, "{left} to {right}");
    }
}
