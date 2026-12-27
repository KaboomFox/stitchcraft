//! The drawings of the likeness gate: one for each kind of thing that sewing a picture can lose, close, spread or
//! colour wrong. They are general kinds, drawn here for this, and none is a copy of a picture.

use stitchcraft_core::math;
use stitchcraft_plan::Rgb;

use super::letters::word;
use super::{At, Drawing, Outline, Paint, Shape};

const NAVY: Rgb = Rgb::new(0x1d, 0x2b, 0x53);
const BLACK: Rgb = Rgb::new(0x18, 0x18, 0x18);
const WHITE: Rgb = Rgb::new(0xf8, 0xf8, 0xf4);
const CREAM: Rgb = Rgb::new(0xf0, 0xdc, 0xb0);
const RED: Rgb = Rgb::new(0xc8, 0x28, 0x2c);
const GREEN: Rgb = Rgb::new(0x1f, 0x7a, 0x4a);
const LEAF: Rgb = Rgb::new(0x3c, 0x90, 0x58);
const SKY: Rgb = Rgb::new(0x58, 0xa8, 0xdc);
const GOLD: Rgb = Rgb::new(0xe8, 0xb0, 0x2c);
const BROWN: Rgb = Rgb::new(0x6e, 0x46, 0x28);
const SKIN: Rgb = Rgb::new(0xf0, 0xc0, 0x98);

fn rect(x: f64, y: f64, w: f64, h: f64) -> Vec<At> {
    vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

fn flat(outline: Vec<At>, colour: Rgb) -> Shape {
    Shape { outline: Outline::Area(vec![outline]), paint: Paint::Flat(colour) }
}

fn disc(at: At, radius: f64, colour: Rgb) -> Shape {
    Shape { outline: Outline::Disc(at, radius), paint: Paint::Flat(colour) }
}

fn line(through: &[At], width: f64, colour: Rgb) -> Shape {
    Shape { outline: Outline::Line { through: through.to_vec(), closed: false, width, dashes: None }, paint: Paint::Flat(colour) }
}

fn frame(through: Vec<At>, width: f64, colour: Rgb) -> Shape {
    Shape { outline: Outline::Line { through, closed: true, width, dashes: None }, paint: Paint::Flat(colour) }
}

fn dashed(through: &[At], width: f64, dashes: (f64, f64), colour: Rgb) -> Shape {
    let outline = Outline::Line { through: through.to_vec(), closed: false, width, dashes: Some(dashes) };
    Shape { outline, paint: Paint::Flat(colour) }
}

/// The point `radius` from `middle`, `turn` of a whole turn on from the top.
fn round(middle: At, radius: f64, turn: f64) -> At {
    let angle = turn * std::f64::consts::TAU;
    (middle.0 + radius * math::sin(angle), middle.1 - radius * math::cos(angle))
}

/// A regular outline of `corners` points, alternately at the 2 `radii`.
fn star(middle: At, radii: (f64, f64), corners: u32) -> Vec<At> {
    let point = |i: u32| round(middle, if i.is_multiple_of(2) { radii.0 } else { radii.1 }, f64::from(i) / f64::from(corners));
    (0..corners).map(point).collect()
}

/// An arc from `turns.0` to `turns.1` of a whole turn, in 24 pieces.
fn arc(middle: At, radius: f64, turns: (f64, f64)) -> Vec<At> {
    (0..=24).map(|i| round(middle, radius, turns.0 + (turns.1 - turns.0) * f64::from(i) / 24.0)).collect()
}

/// A patch of `ground` with a border of `rim`, 50 by 24 mm, 1 mm in from the corner of its drawing.
fn patch(ground: Rgb, rim: Rgb) -> Vec<Shape> {
    let [outline, inside] = patch_outlines();
    vec![flat(outline, rim), flat(inside, ground)]
}

/// The outlines of a [`patch`] and of the ground inside its border.
fn patch_outlines() -> [Vec<At>; 2] {
    let outline = vec![(4.0, 1.0), (48.0, 1.0), (51.0, 4.0), (51.0, 22.0), (48.0, 25.0), (4.0, 25.0), (1.0, 22.0), (1.0, 4.0)];
    let inside = vec![(4.7, 2.6), (47.3, 2.6), (49.4, 4.7), (49.4, 21.3), (47.3, 23.4), (4.7, 23.4), (2.6, 21.3), (2.6, 4.7)];
    [outline, inside]
}

/// A drawing the size of a [`patch`].
fn on_patch(name: &'static str, ground: (Rgb, Rgb), more: impl IntoIterator<Item = Shape>) -> Drawing {
    Drawing { name, size: (52.0, 26.0), shapes: patch(ground.0, ground.1).into_iter().chain(more).collect() }
}

/// A drawing without a ground.
fn bare(name: &'static str, size: At, shapes: Vec<Shape>) -> Drawing {
    Drawing { name, size, shapes }
}

/// Words on a patch, on nothing, in white, and letters with dots.
fn words() -> Vec<Drawing> {
    let lines = |height: f64, colour: Rgb| {
        let top = 13.0 - height * 1.3;
        [word("CAMP ELK", (26.0, top), height, colour), word("MAPLE LAKE", (26.0, top + height * 1.6), height, colour)].concat()
    };
    vec![
        on_patch("words-3mm", (CREAM, NAVY), lines(3.0, NAVY)),
        on_patch("words-5mm", (CREAM, GREEN), lines(5.0, GREEN)),
        on_patch("words-8mm", (NAVY, GOLD), word("LAKE", (26.0, 9.0), 8.0, WHITE)),
        bare("words-alone", (40.0, 18.0), [word("PEAK", (20.0, 1.0), 8.0, RED), word("ELK LAKE", (20.0, 11.5), 5.0, BLACK)].concat()),
        on_patch("letters-with-dots", (WHITE, RED), [word("join in", (26.0, 5.0), 7.0, RED), word("onion join", (26.0, 15.5), 4.5, BLACK)].concat()),
    ]
}

/// Lines, gaps, holes and dots.
fn details() -> Vec<Drawing> {
    let hills = |y: f64| [(3.0, y), (12.0, y - 5.0), (18.0, y), (28.0, y - 7.0), (37.0, y)];
    // 0.5, 0.8, 1.2, 1.6, 2.2 and 3 mm apart.
    let bars: Vec<Shape> = [1.0, 6.5, 12.3, 18.5, 25.1, 32.3, 40.3].iter().map(|x| flat(rect(*x, 1.0, 5.0, 18.0), GREEN)).collect();
    let row = |radii: &[f64], y: f64| -> Vec<(At, f64)> { (0u32..).zip(radii).map(|(i, r)| ((5.0 + 7.0 * f64::from(i), y), *r)).collect() };
    let small = [0.5, 0.75, 1.0, 1.25, 1.5];
    let large = [1.75, 2.0, 2.5, 2.8, 3.0];
    let places = || row(&large, 6.0).into_iter().chain(row(&small, 13.0));
    let mut holes = vec![rect(1.0, 1.0, 36.0, 16.0)];
    holes.extend(places().map(|(at, r)| star(at, (r, r), 32)));
    vec![
        bare(
            "thin-lines",
            (40.0, 26.0),
            vec![line(&hills(9.0), 0.4, BLACK), line(&hills(13.0), 0.7, RED), line(&hills(18.0), 1.0, GREEN), line(&hills(24.0), 1.5, NAVY)],
        ),
        on_patch(
            "light-lines",
            (NAVY, RED),
            [
                line(&[(6.0, 19.0), (16.0, 7.0), (24.0, 19.0)], 0.6, WHITE),
                line(&[(20.0, 13.0), (27.0, 6.0), (35.0, 19.0)], 0.9, WHITE),
                line(&arc((41.0, 13.0), 5.0, (0.0, 0.8)), 0.7, GOLD),
            ],
        ),
        bare("gaps", (46.5, 20.0), bars),
        bare("holes", (38.0, 18.0), vec![Shape { outline: Outline::Area(holes), paint: Paint::Flat(RED) }]),
        on_patch("dots", (GREEN, NAVY), places().map(|((x, y), r)| disc((x + 7.0, y + 3.0), r, WHITE))),
        bare("dots-alone", (38.0, 18.0), places().map(|(at, r)| disc(at, r, NAVY)).collect()),
        bare(
            "dashes",
            (40.0, 24.0),
            vec![
                dashed(&[(2.0, 3.0), (38.0, 3.0)], 0.8, (3.0, 2.0), BLACK),
                dashed(&[(2.0, 8.0), (38.0, 8.0)], 1.5, (4.0, 2.5), RED),
                dashed(&[(2.0, 22.0), (14.0, 13.0), (26.0, 22.0), (38.0, 13.0)], 1.0, (3.0, 1.5), NAVY),
            ],
        ),
    ]
}

/// Paper, grounds that reach the picture's rim, and colours that lie near each other.
fn grounds() -> Vec<Drawing> {
    let page = Shape { outline: Outline::Area(vec![rect(0.0, 0.0, 52.0, 26.0)]), paint: Paint::Paper };
    let on_paper = [vec![page], patch(SKY, NAVY), word("LAKE", (26.0, 10.0), 6.0, NAVY)].concat();
    // The border and the ground of a patch, and a window cut through the ground.
    let [outline, inside] = patch_outlines();
    let ground = Outline::Area(vec![inside.clone(), rect(20.0, 8.0, 12.0, 8.0)]);
    let window = vec![
        Shape { outline: Outline::Area(vec![outline, inside]), paint: Paint::Flat(BLACK) },
        Shape { outline: ground, paint: Paint::Flat(RED) },
        frame(rect(19.4, 7.4, 13.2, 9.2), 1.2, BLACK),
    ];
    vec![
        Drawing { name: "patch-on-paper", size: (52.0, 26.0), shapes: on_paper },
        bare("window", (52.0, 26.0), window),
        bare(
            "ground-to-the-rim",
            (40.0, 26.0),
            [
                vec![flat(rect(0.0, 0.0, 40.0, 26.0), SKY), flat(vec![(0.0, 26.0), (12.0, 12.0), (22.0, 26.0)], GREEN), disc((31.0, 7.0), 4.0, GOLD)],
                word("PEAK", (27.0, 16.0), 6.0, WHITE),
            ]
            .concat(),
        ),
        bare(
            "ground-in-a-frame",
            (40.0, 26.0),
            vec![
                flat(rect(0.0, 0.0, 40.0, 26.0), SKY),
                frame(rect(1.0, 1.0, 38.0, 24.0), 2.0, BLACK),
                flat(vec![(8.0, 20.0), (20.0, 6.0), (32.0, 20.0)], WHITE),
            ],
        ),
        bare(
            "near-colours",
            (42.0, 16.0),
            vec![
                flat(rect(1.0, 1.0, 20.0, 14.0), GREEN),
                flat(rect(21.0, 1.0, 20.0, 14.0), LEAF),
                disc((11.0, 8.0), 3.5, LEAF),
                disc((31.0, 8.0), 3.5, GREEN),
            ],
        ),
        bare(
            "stripes",
            (38.0, 18.0),
            [(1.0, 1.0), (3.0, 1.5), (6.5, 2.0), (11.0, 2.5), (17.0, 3.0), (24.0, 4.0), (32.0, 4.0)]
                .iter()
                .flat_map(|(x, w)| [flat(rect(*x, 1.0, *w, 16.0), RED), flat(rect(x + w, 1.0, *w, 16.0), WHITE)])
                .collect(),
        ),
        bare(
            "fade",
            (40.0, 20.0),
            vec![
                Shape { outline: Outline::Area(vec![rect(1.0, 1.0, 24.0, 18.0)]), paint: Paint::Fade(SKY, NAVY) },
                Shape { outline: Outline::Disc((32.0, 10.0), 6.0), paint: Paint::Fade(GOLD, RED) },
            ],
        ),
    ]
}

/// Small pictures: rings, a face, engraved lines, a star and a badge.
fn pictures() -> Vec<Drawing> {
    let hatch = (0u32..9).map(|i| {
        let x = 7.0 + 2.2 * f64::from(i);
        line(&[(x, 28.0 - f64::from(i % 3)), (x + 4.0, 12.0 + f64::from(i % 4))], 0.5, BROWN)
    });
    vec![
        bare(
            "rings",
            (40.0, 20.0),
            vec![
                disc((10.0, 10.0), 9.0, NAVY),
                disc((10.0, 10.0), 7.0, WHITE),
                disc((10.0, 10.0), 5.0, RED),
                disc((10.0, 10.0), 2.5, WHITE),
                frame(star((30.0, 10.0), (8.0, 8.0), 48), 1.2, GREEN),
                frame(star((30.0, 10.0), (5.0, 5.0), 48), 0.6, BLACK),
            ],
        ),
        bare(
            "face",
            (30.0, 30.0),
            vec![
                disc((15.0, 15.0), 14.0, BROWN),
                disc((15.0, 16.0), 11.5, SKIN),
                disc((10.5, 14.0), 2.0, WHITE),
                disc((19.5, 14.0), 2.0, WHITE),
                disc((10.8, 14.2), 1.0, BLACK),
                disc((19.2, 14.2), 1.0, BLACK),
                line(&arc((15.0, 18.0), 5.0, (0.32, 0.68)), 0.8, RED),
                line(&[(8.5, 10.6), (12.5, 10.2)], 0.7, BROWN),
                line(&[(17.5, 10.2), (21.5, 10.6)], 0.7, BROWN),
                disc((15.0, 18.0), 0.7, BROWN),
            ],
        ),
        bare("engraved", (36.0, 36.0), [flat(star((18.0, 18.0), (17.0, 13.0), 12), CREAM)].into_iter().chain(hatch).collect()),
        bare("star", (30.0, 30.0), vec![flat(star((15.0, 15.5), (14.0, 5.5), 10), GOLD), flat(star((15.0, 15.5), (7.0, 2.8), 10), NAVY)]),
        bare(
            "badge",
            (36.0, 36.0),
            [
                vec![
                    flat(star((18.0, 18.0), (17.0, 17.0), 6), BLACK),
                    flat(star((18.0, 18.0), (15.0, 15.0), 6), GOLD),
                    flat(star((18.0, 18.0), (14.0, 14.0), 6), GREEN),
                    flat(vec![(7.5, 22.0), (14.0, 11.0), (18.0, 17.0), (21.5, 13.0), (28.5, 22.0)], WHITE),
                    disc((23.0, 9.5), 1.8, GOLD),
                ],
                word("CAMP", (18.0, 24.0), 4.0, WHITE),
            ]
            .concat(),
        ),
    ]
}

/// Every drawing, each with a name of its own.
pub fn all() -> Vec<Drawing> {
    [words(), details(), grounds(), pictures()].concat()
}

/// The drawing called `name`.
pub fn named(name: &str) -> Option<Drawing> {
    all().into_iter().find(|drawing| drawing.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawings::PAPER;

    #[test]
    fn each_drawing_has_a_name_of_its_own_and_lies_on_its_page() {
        let drawings = all();
        assert_eq!(drawings.len(), 24);
        let names: std::collections::BTreeSet<&str> = drawings.iter().map(|drawing| drawing.name).collect();
        assert_eq!(names.len(), drawings.len());
        for drawing in &drawings {
            let truth = drawing.truth();
            let drawn = truth.labels.iter().filter(|label| **label != PAPER).count();
            assert!(drawn > truth.size.len() / 20, "{} draws something", drawing.name);
            // Every colour shows, and the grid's rim, 3 mm past the page, is paper.
            for label in 0..truth.colours.len() {
                assert!(truth.labels.iter().any(|l| usize::from(*l) == label), "{}: colour {label}", drawing.name);
            }
            assert!(truth.labels[..truth.size.width * 40].iter().all(|label| *label == PAPER), "{}", drawing.name);
        }
        assert_eq!(named("rings").unwrap().name, "rings");
        assert!(named("nothing").is_none());
    }
}
