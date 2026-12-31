//! Unit tests of the rule that tells the pieces of letters from specks, on its bounds. The conformance cases of whole designs
//! are in `tests/suite/auto_keep_letters.rs`.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Point};

use super::*;

const NAVY: Rgb = Rgb::new(20, 40, 120);
const CREAM: Rgb = Rgb::new(245, 235, 210);
const RED: Rgb = Rgb::new(200, 0, 0);

fn ring(points: &[(f64, f64)]) -> Vec<Point> {
    points.iter().chain(points.first()).map(|&(x, y)| Point::new(x, y).unwrap()).collect()
}

/// The corners of a rectangle from (`x`, `y`), `w` wide and `h` high.
fn corners((x, y): (f64, f64), (w, h): (f64, f64)) -> [(f64, f64); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// A piece of the thread `colour` in the outline `points` with the `holes`, a speck under 1 mm².
fn piece(colour: Rgb, points: &[(f64, f64)], holes: &[&[(f64, f64)]]) -> Piece {
    let area = Polygon { outline: ring(points), holes: holes.iter().map(|hole| ring(hole)).collect() };
    let speck = area.area() < 1.0;
    Piece { at: 0, colour, bounds: Envelope::of(&area.outline), area, speck, asks: true }
}

fn rect(colour: Rgb, at: (f64, f64), size: (f64, f64)) -> Piece {
    piece(colour, &corners(at, size), &[])
}

/// 3 stems of a word, 1 mm wide and 3 mm high, 3 mm from each to the next, in `colour`.
fn stems(colour: Rgb) -> Vec<Piece> {
    [0.0, 3.0, 6.0].map(|x| rect(colour, (x, 0.0), (1.0, 3.0))).into()
}

/// The dot of a stem: a square with sides of `side`, `gap` over the middle one.
fn dot(colour: Rgb, side: f64, gap: f64) -> Piece {
    rect(colour, (3.0, -gap - side), (side, side))
}

/// The letters that the last of `pieces` goes with.
fn beside(pieces: Vec<Piece>) -> Vec<usize> {
    let last = pieces.len() - 1;
    if !pieces[last].may() {
        return Vec::new();
    }
    let meter = &mut Budget::DEFAULT.meter();
    Pieces::of(pieces, meter).unwrap().letters(last, meter).unwrap()
}

/// `pieces` and then `last`.
fn with(mut pieces: Vec<Piece>, last: Piece) -> Vec<Piece> {
    pieces.push(last);
    pieces
}

#[test]
fn req_auto_255_a_speck_goes_with_a_letter_it_lies_nearer_than_half_its_height() {
    // The stems are 3 mm high, and the dot far smaller than they are, so it stands in no word itself.
    assert_eq!(beside(with(stems(NAVY), dot(NAVY, 0.6, 1.45))), [1]);
    assert!(beside(with(stems(NAVY), dot(NAVY, 0.6, 1.55))).is_empty());
    // Wherever they stand.
    let lower = |piece: Piece| {
        rect(
            NAVY,
            (piece.bounds.min_x, piece.bounds.min_y + 50.0),
            (piece.bounds.max_x - piece.bounds.min_x, piece.bounds.max_y - piece.bounds.min_y),
        )
    };
    let moved = |gap: f64| with(stems(NAVY), dot(NAVY, 0.6, gap)).into_iter().map(lower).collect();
    assert_eq!((beside(moved(1.45)), beside(moved(1.55))), (vec![1], vec![]));
    // One beside or under a letter is as near.
    assert_eq!(beside(with(stems(NAVY), rect(NAVY, (7.4, 2.4), (0.6, 0.6)))), [2]);
    // A letter of an arc lies on its side, 1 mm high and 3 mm long: half its length counts as its height.
    let lying = || -> Vec<Piece> { [0.0, 3.0, 6.0].map(|y| rect(NAVY, (0.0, y), (3.0, 1.0))).into() };
    assert_eq!(beside(with(lying(), rect(NAVY, (3.7, 3.2), (0.6, 0.6)))), [1]);
    assert!(beside(with(lying(), rect(NAVY, (3.8, 3.2), (0.6, 0.6)))).is_empty());
    // Its own thread, and no larger part.
    assert!(beside(with(stems(NAVY), dot(RED, 0.6, 1.0))).is_empty());
    assert!(beside(with(stems(NAVY), dot(NAVY, 1.1, 1.0))).is_empty());
    let off = Piece { asks: false, ..dot(NAVY, 0.6, 1.0) };
    assert!(beside(with(stems(NAVY), off)).is_empty());
}

#[test]
fn req_auto_255_a_colon_with_a_space_on_each_side_goes_with_the_letters_beside_it() {
    // 2 words of stems 3 mm high, their nearest letters `space` from a dot of 0.6 mm at the height `y`.
    let words = |spaces: (f64, f64), y: f64| {
        let after = 7.0 + spaces.0 + 0.6 + spaces.1;
        let second = [0.0, 3.0, 6.0].map(|x| rect(NAVY, (after + x, 0.0), (1.0, 3.0)));
        with(stems(NAVY).into_iter().chain(second).collect(), rect(NAVY, (7.0 + spaces.0, y), (0.6, 0.6)))
    };
    // Farther than half their height from both, and no farther than their height: each dot of the colon.
    assert_eq!([0.4, 2.4].map(|y| beside(words((2.0, 2.0), y))), [[2, 3], [2, 3]]);
    assert_eq!(beside(words((2.9, 2.9), 1.2)), [2, 3]);
    // One letter near enough is a scrap's chance, and 2 are needed.
    assert!(beside(words((2.0, 3.1), 1.2)).is_empty() && beside(words((3.1, 2.0), 1.2)).is_empty());
    // They stand across it from each other, not both on one side: over the gap of the 2 words it stands in none.
    assert!(beside(words((2.0, 2.0), -1.8)).is_empty());
    // Wherever they stand, and with the 2 letters up to 60° out of a line with it, as on an arc.
    let arc = |y: f64| {
        let mut all: Vec<Piece> = [(0.0, y), (3.0, y), (6.0, y)].map(|at| rect(NAVY, at, (1.0, 3.0))).into();
        all.extend([(11.6, y), (14.6, y), (17.6, y)].map(|at| rect(NAVY, at, (1.0, 3.0))));
        with(all, rect(NAVY, (9.0, 50.0), (0.6, 0.6)))
    };
    assert_eq!([beside(arc(50.2)), beside(arc(47.3))], [vec![2, 3], vec![2, 3]]);
    assert!(beside(arc(47.1)).is_empty());
    // How far they are is told aslant too: 2 mm along and 2 mm up is within the height of 3 mm, and 2.5 mm each way is not.
    let aslant = |step: f64| {
        let mut all = stems(NAVY);
        all.extend([0.0, 3.0, 6.0].map(|x| rect(NAVY, (7.6 + 2.0 * step + x, 3.6 + 2.0 * step), (1.0, 3.0))));
        beside(with(all, rect(NAVY, (7.0 + step, 3.0 + step), (0.6, 0.6))))
    };
    assert_eq!([aslant(2.0), aslant(2.5)], [vec![2, 3], vec![]]);
    // As wide as their strokes, and in their thread.
    let thin = |piece: Piece| with(words((2.0, 2.0), 1.2).into_iter().take(6).collect(), piece);
    assert!(beside(thin(rect(NAVY, (9.0, 1.2), (0.3, 0.3)))).is_empty());
    assert!(beside(thin(rect(RED, (9.0, 1.2), (0.6, 0.6)))).is_empty());
}

#[test]
fn req_auto_255_a_thin_letter_of_a_word_is_kept_as_far_as_the_word_reaches() {
    // A thin I, as high as the letters beside it and 0.25 mm wide, 2.9 mm from the last: farther than half its height.
    let thin = |x: f64| rect(NAVY, (x, 0.0), (0.25, 2.9));
    let light = || -> Vec<Piece> { [0.0, 2.0, 4.0].map(|x| rect(NAVY, (x, 0.0), (0.4, 3.0))).into() };
    assert_eq!(beside(with(light(), thin(7.3))), [2]);
    assert!(beside(with(light(), thin(7.5))).is_empty());
    // Beyond a thin letter as long as it, no larger letter is near: it goes with none. A little shorter, it goes with that one.
    let after = |high: f64| with(with(light(), thin(7.3)), rect(NAVY, (8.2, 0.0), (0.25, high)));
    assert!(beside(after(2.9)).is_empty());
    assert_eq!(beside(after(2.8)), [3]);
}

#[test]
fn req_auto_255_a_word_is_3_parts_2_of_them_no_specks() {
    let stem = |x: f64| rect(NAVY, (x, 0.0), (0.4, 3.0));
    let thin = |x: f64| rect(NAVY, (x, 0.0), (0.25, 2.9));
    // 2 letters and the thin one are a word, and 2 letters with a dot, which is too small to be a part of it, are none.
    assert_eq!(beside(vec![stem(0.0), stem(2.0), thin(4.0)]), [1]);
    assert!(beside(vec![stem(0.0), stem(2.0), rect(NAVY, (2.0, -1.0), (0.4, 0.4))]).is_empty());
    assert!(beside(vec![stem(0.0), thin(2.0)]).is_empty());
    // A third letter far away or in another thread makes no word of the 2.
    let small = || rect(NAVY, (2.0, -1.0), (0.4, 0.4));
    assert_eq!(beside(vec![stem(0.0), stem(2.0), stem(4.0), small()]), [1]);
    assert!(beside(vec![stem(0.0), stem(2.0), stem(40.0), small()]).is_empty());
    assert!(beside(vec![stem(0.0), stem(2.0), Piece { colour: RED, ..stem(4.0) }, small()]).is_empty());
    // One letter and 2 thin ones hold each other up no more.
    assert!(beside(vec![stem(0.0), thin(4.0), thin(2.0)]).is_empty());
}

#[test]
fn req_auto_255_a_piece_is_half_as_wide_as_its_letters_strokes() {
    // The stems' strokes are 0.75 mm wide on average, and a square is 0.71 of its side.
    assert!(beside(with(stems(NAVY), dot(NAVY, 0.52, 1.0))).is_empty());
    assert_eq!(beside(with(stems(NAVY), dot(NAVY, 0.54, 1.0))), [1]);
}

/// A ground of `colour`, cut away under the `holes`.
fn ground(colour: Rgb, holes: &[&[(f64, f64)]]) -> Piece {
    piece(colour, &corners((-5.0, -5.0), (20.0, 15.0)), holes)
}

/// The word in `letters` on a ground of `under` that is cut away under its last piece, `last`.
fn on(under: Rgb, letters: Vec<Piece>, last: Piece) -> Vec<Piece> {
    let hole: Vec<(f64, f64)> = last.area.outline[1..].iter().map(|p| (p.x(), p.y())).collect();
    with(std::iter::once(ground(under, &[&hole])).chain(letters).collect(), last)
}

#[test]
fn req_auto_255_on_a_ground_a_dot_goes_with_a_letter_on_the_same_ground() {
    assert_eq!(beside(on(CREAM, stems(NAVY), dot(NAVY, 0.6, 1.0))), [2]);
    // A ground cut away a hair round each letter as well holds their edges.
    let mut holes: Vec<Vec<(f64, f64)>> = [0.0, 3.0, 6.0].map(|x| corners((x - 0.05, -0.05), (1.1, 3.1)).to_vec()).into();
    holes.push(corners((3.0, -1.6), (0.6, 0.6)).to_vec());
    let holes: Vec<&[(f64, f64)]> = holes.iter().map(Vec::as_slice).collect();
    let apart = std::iter::once(ground(CREAM, &holes)).chain(stems(NAVY)).chain([dot(NAVY, 0.6, 1.0)]).collect();
    assert_eq!(beside(apart), [2]);
    // The letters stand beside the ground that the dot lies on.
    let small = piece(CREAM, &corners((2.0, -3.0), (3.0, 2.9)), &[&corners((3.0, -1.6), (0.6, 0.6))]);
    let off = std::iter::once(small).chain(stems(NAVY)).chain([dot(NAVY, 0.6, 1.0)]).collect();
    assert!(beside(off).is_empty());
}

#[test]
fn req_auto_255_on_a_ground_most_of_the_edge_lies_on_it() {
    // A ground that ends `share` of the way down the dot, whose sides are 0.7 mm long.
    let down = |share: f64| {
        let square = corners((3.0, -1.7), (0.7, 0.7));
        let level = -1.7 + 0.7 * share;
        // It surrounds the dot above `level`, and lies on nothing below.
        let round = [(-5.0, -5.0), (15.0, -5.0), (15.0, level), (3.7, level), (3.7, -1.7), (3.0, -1.7), (3.0, level), (-5.0, level)];
        let mut pieces = vec![piece(CREAM, &round, &[])];
        // The letters lie on it by a part of its thread below, which the dot doesn't touch.
        pieces.push(piece(RED, &corners((-5.0, -0.5), (20.0, 8.0)), &[]));
        pieces.extend(stems(NAVY));
        let mut pieces = Pieces::of(with(pieces, piece(NAVY, &square, &[])), &mut Budget::DEFAULT.meter()).unwrap();
        let last = pieces.all.len() - 1;
        let ground = pieces.ground(last, &mut Budget::DEFAULT.meter()).unwrap();
        // The letters don't lie on the ground round the dot.
        assert!(pieces.letters(last, &mut Budget::DEFAULT.meter()).unwrap().is_empty());
        ground
    };
    // The top and both sides are 0.75 of its edge, and a tolerance's width of the foot at each corner the rest.
    assert_eq!((down(1.0), down(0.6)), (Ground::On(0), Ground::Mixed));
}

#[test]
fn req_auto_255_of_2_grounds_a_dot_lies_on_the_one_round_most_of_its_edge() {
    // A dot on the seam of 2 grounds, the red one along its right side, whichever of them was sewn first.
    let dot = || dot(NAVY, 0.6, 1.0);
    let left = || piece(CREAM, &[(-5.0, -5.0), (3.6, -5.0), (3.6, -1.6), (3.0, -1.6), (3.0, -1.0), (3.6, -1.0), (3.6, 9.0), (-5.0, 9.0)], &[]);
    let right = || rect(RED, (3.6, -5.0), (11.4, 14.0));
    let ground = |first: Piece, second: Piece| {
        let meter = &mut Budget::DEFAULT.meter();
        Pieces::of(vec![first, second, dot()], meter).unwrap().ground(2, meter).unwrap()
    };
    assert_eq!((ground(left(), right()), ground(right(), left())), (Ground::On(0), Ground::On(1)));
}

#[test]
fn req_auto_255_whether_a_letter_stands_off_its_ground_is_found_once() {
    let mut pieces = Pieces::of(on(CREAM, stems(NAVY), dot(NAVY, 0.6, 1.0)), &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(pieces.stands(2, &mut Budget::DEFAULT.meter()), Ok(true));
    assert_eq!(pieces.stands(2, &mut Budget { max_work: 0, ..Budget::DEFAULT }.meter()), Ok(true));
}

#[test]
fn req_auto_255_a_ground_that_only_lies_round_a_dot_is_no_ground() {
    // A frame round the word that touches nothing in it: the dot lies on bare cloth.
    let frame = piece(CREAM, &corners((-5.0, -5.0), (20.0, 15.0)), &[&corners((-4.0, -4.0), (18.0, 13.0))]);
    let framed: Vec<Piece> = std::iter::once(frame).chain(stems(NAVY)).chain([dot(NAVY, 0.6, 1.0)]).collect();
    assert_eq!(beside(framed), [2]);
    // Another speck a hair away is no ground either: the 2 dots of an ï.
    let dots = with(with(stems(NAVY), dot(NAVY, 0.6, 1.0)), rect(NAVY, (3.65, -1.6), (0.6, 0.6)));
    assert_eq!(beside(dots), [1]);
}

#[test]
fn req_auto_255_on_a_ground_a_piece_is_half_a_thread_wide() {
    // Strokes of 0.3 mm, and an accent 1.5 mm long over them, 0.19 or 0.22 mm wide.
    let light = || -> Vec<Piece> { [0.0, 3.0, 6.0].map(|x| rect(NAVY, (x, 0.0), (0.3, 4.0))).into() };
    let accent = |wide: f64| rect(NAVY, (2.4, -1.0), (1.5, wide));
    assert!(!beside(on(CREAM, light(), accent(0.22))).is_empty());
    assert!(beside(on(CREAM, light(), accent(0.19))).is_empty());
    // On bare cloth it is as wide as its letters ask.
    assert!(!beside(with(light(), accent(0.19))).is_empty());
}

#[test]
fn req_auto_255_what_doesn_t_stand_off_its_ground_is_a_scrap() {
    // Shades of one dark ground: 5 and 12 apart by CIEDE2000.
    let ground = Rgb::new(48, 48, 48);
    let (shade, other) = (Rgb::new(51, 54, 61), Rgb::new(57, 41, 74));
    let far = |a: Rgb| ciede2000(Lab::from_rgb(a), Lab::from_rgb(ground));
    assert!(far(shade) < STANDS && far(other) > STANDS, "{} {}", far(shade), far(other));
    assert!(beside(on(ground, stems(shade), dot(shade, 0.6, 1.0))).is_empty());
    assert!(!beside(on(ground, stems(other), dot(other, 0.6, 1.0))).is_empty());
    // The letters of a word lie on a patch whose shade they are, and the dot beside it on bare cloth.
    let on_a_patch = |colour: Rgb| {
        let patch = rect(ground, (-1.0, -0.2), (9.0, 4.0));
        let below = rect(RED, (-3.0, -0.5), (14.0, 8.0));
        beside([below, patch].into_iter().chain(stems(colour)).chain([dot(colour, 0.6, 0.9)]).collect())
    };
    // The topmost ground counts, and the red one under it doesn't.
    assert!(on_a_patch(shade).is_empty());
    assert_eq!(on_a_patch(other), [3]);
}

#[test]
fn req_auto_255_on_a_ground_a_word_has_more_letters_than_specks() {
    // 3 stems and `thin` thin ones, all in one word, and a dot over the middle stem.
    let word = |thin: usize| -> Vec<Piece> {
        stems(NAVY).into_iter().chain((0..thin).map(|k| rect(NAVY, (9.0 + 1.5 * k as f64, 0.0), (0.3, 3.0)))).collect()
    };
    assert_eq!(beside(on(CREAM, word(2), dot(NAVY, 0.6, 1.0))), [2]);
    assert!(beside(on(CREAM, word(3), dot(NAVY, 0.6, 1.0))).is_empty());
    // On bare cloth nothing traces into crowds of scraps.
    assert_eq!(beside(with(word(3), dot(NAVY, 0.6, 1.0))), [1]);
}

#[test]
fn req_auto_255_what_is_measured_is_charged() {
    // Work grows with the pieces and with their outlines, and runs out.
    let work = |pieces: Vec<Piece>, max_work: u64| {
        let meter = &mut Budget { max_work, ..Budget::DEFAULT }.meter();
        let last = pieces.len() - 1;
        Pieces::of(pieces, meter).and_then(|mut pieces| pieces.letters(last, meter))
    };
    let all = || on(CREAM, stems(NAVY), dot(NAVY, 0.6, 1.0));
    assert!(work(all(), 400).is_err());
    assert!(work(all(), 200_000).is_ok());
    // Each step by itself: the words, the width, what the edge lies on, and what holds a letter.
    let few = |max_work: u64| Budget { max_work, ..Budget::DEFAULT }.meter();
    assert!(Pieces::of(stems(NAVY), &mut few(1)).is_err());
    let square = dot(NAVY, 0.6, 1.0);
    assert!(width(&square.area, &mut few(20)).is_err() && width(&square.area, &mut few(25)).is_ok());
    assert!(share(&square.area, &ground(CREAM, &[]).area, &mut few(4)).is_err());
    let mut pieces = Pieces::of(all(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!(pieces.lies(1, 0, &mut few(40)).is_err());
}

#[test]
fn req_auto_255_the_share_of_an_edge_on_another_part() {
    let of = |a: &Piece, b: &Piece| share(&a.area, &b.area, &mut Budget::DEFAULT.meter()).unwrap();
    let square = rect(NAVY, (0.0, 0.0), (2.0, 2.0));
    // One side of 4, and the corners' width of the 2 beside it.
    let one = of(&square, &rect(CREAM, (2.0, -1.0), (3.0, 4.0)));
    assert!((0.25..0.32).contains(&one), "{one}");
    assert_eq!(of(&square, &rect(CREAM, (2.5, 0.0), (3.0, 4.0))), 0.0);
    let holes: [&[(f64, f64)]; 1] = [&corners((0.0, 0.0), (2.0, 2.0))];
    assert_eq!(of(&square, &piece(CREAM, &corners((-3.0, -3.0), (9.0, 9.0)), &holes)), 1.0);
}

#[test]
fn req_auto_255_a_letter_lies_on_a_ground_that_holds_half_of_its_points() {
    let of = |ground: Piece, letter: Piece| {
        let meter = &mut Budget::DEFAULT.meter();
        let mut pieces = Pieces::of(vec![ground, letter], meter).unwrap();
        let found = pieces.lies(1, 0, meter).unwrap();
        // Found once and then remembered.
        assert_eq!(pieces.lies(1, 0, &mut Budget { max_work: 0, ..Budget::DEFAULT }.meter()), Ok(found));
        found
    };
    let lies = |ground: Piece| of(ground, rect(NAVY, (0.0, 0.0), (1.0, 3.0)));
    // Its outline has 5 points, the first of them twice: 3 lie on a ground under its head, and 2 on one under its foot.
    assert!(lies(rect(CREAM, (-1.0, -1.0), (3.0, 2.0))));
    assert!(!lies(rect(CREAM, (-1.0, 2.0), (3.0, 3.0))));
    assert!(!lies(rect(CREAM, (5.0, 0.0), (3.0, 3.0))));
    // And 5 of the 9 points of an eight-sided one.
    let round = || piece(NAVY, &[(1.0, 0.0), (2.0, 0.0), (3.0, 1.0), (3.0, 2.0), (2.0, 3.0), (1.0, 3.0), (0.0, 2.0), (0.0, 1.0)], &[]);
    assert!(of(rect(CREAM, (-1.0, -1.0), (5.0, 1.5)), round()) == of(rect(CREAM, (-1.0, 2.5), (5.0, 1.5)), round()));
    assert!(of(rect(CREAM, (-1.0, -1.0), (5.0, 2.5)), round()));
}

/// A shape of `rings` in `colour`, digitized automatically with `params`.
fn shape(id: &str, rings: &[[(f64, f64); 4]], params: &[(&str, &str)]) -> crate::design::Element {
    let rings: Vec<&[(f64, f64)]> = rings.iter().map(<[_; 4]>::as_slice).collect();
    let subpaths = rings.iter().map(|ring| {
        let points: Vec<Point> = ring.iter().map(|&(x, y)| Point::new(x, y).unwrap()).collect();
        let segments = points[1..].iter().map(|&p| crate::design::Segment::Line(p)).collect();
        crate::design::Subpath { start: points[0], segments, closed: true }
    });
    crate::design::Element {
        id: stitchcraft_core::ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: crate::design::Path { subpaths: subpaths.collect() }, rule: crate::design::FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(NAVY),
        params: params.iter().copied().collect(),
        automatic: true,
        lettered: None,
        hints: Default::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_auto_255_a_shape_whose_every_speck_is_kept_has_no_smallest_area() {
    let word = |y: f64| [0.0, 3.0, 6.0].map(|x| corners((x, y), (1.0, 3.0)));
    let dot = |y: f64| corners((3.0, y - 1.6), (0.6, 0.6));
    let lone = corners((40.0, 40.0), (0.6, 0.6));
    let [a, b, c] = [word(0.0), word(20.0), word(40.0)];
    let elements = vec![
        shape("whole", &[a[0], a[1], a[2], dot(0.0)], &[]),
        shape("lone", &[b[0], b[1], b[2], dot(20.0), lone], &[]),
        shape("off", &[c[0], c[1], c[2], dot(40.0)], &[("auto_keep_letters", "false")]),
    ];
    let design = crate::design::Design::new(elements, Default::default()).unwrap();
    let mut rules: Vec<Option<AutoParams>> =
        design.elements().iter().map(|element| Some(AutoParams::from_set(&element.params).unwrap().params)).collect();
    let layers = super::super::neighbours::flattened(&design, &rules, (false, &[], false), &Budget::DEFAULT);
    let letters = found(&layers, &rules, &mut Budget::DEFAULT.meter()).unwrap();
    // The dots of the first 2 are kept, each beside its middle stem.
    let tops = |of: &[Envelope]| of.iter().map(|bounds| format!("{:.1}", bounds.min_y)).collect::<Vec<_>>();
    assert_eq!((tops(&letters.kept), tops(&letters.beside)), (["-1.6", "18.4"].map(String::from).into(), ["0.0", "20.0"].map(String::from).into()));
    letters.keep(&mut rules);
    let smallest: Vec<bool> = rules.iter().flatten().map(|rules| rules.auto_min_area_mm2 > 0.0).collect();
    assert_eq!(smallest, [false, true, true]);
}
