//! The documents that the stand-in for VectorCraft saves in place of the traced badge, each drawn for the cases that ask for it
//! ([`COLOURFUL`](super::COLOURFUL)). They are kept apart from the cases, which are many.

use serde_json::{Value, json};

use super::{TRACED, WORD};

/// The [`TRACED`] document with `count` squares in its place, side by side and each in a colour of its own.
pub fn colourful(count: usize) -> Vec<u8> {
    squares((0..count).map(|at| ([30.0 * at as f64, 0.0], 28.0, at as f64 / count as f64)))
}

/// The [`TRACED`] document with 3 stacks of squares and 2 squares beside them in its place, in 8 colours, all inside a photo
/// 3 wide and 2 high that sews 30 mm large. A stack has a square of one colour, a smaller one of another on it, and on that
/// one of the first again, 2, 2.4 and 2.8 mm large, so that 3 threads are threaded twice.
pub fn stacks() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let stack = |at: usize| {
        let (left, colour, small) = (1.0 + 10.0 * at as f64, 2.0 * at as f64, 2.0 + 0.4 * at as f64);
        [([left, 6.0], 8.0, colour), ([left + 1.5, 7.5], 5.0, colour + 1.0), ([left + 2.5, 8.5], small, colour)]
    };
    let beside = [([1.0, 16.0], 4.0, 6.0), ([11.0, 16.0], 4.0, 7.0)];
    squares((0..3).flat_map(stack).chain(beside).map(|([left, top], side, colour)| ([left * MM, top * MM], side * MM, colour / 8.0)))
}

/// The [`TRACED`] document with `squares` in its place, each its corner, its side, in points, and how red it is.
fn squares(squares: impl Iterator<Item = ([f64; 2], f64, f64)>) -> Vec<u8> {
    shapes(squares.map(|([left, top], side, red)| {
        let (right, bottom) = (left + side, top + side);
        (vec![vec![[left, top], [right, top], [right, bottom], [left, bottom]]], red)
    }))
}

/// The [`TRACED`] document with the word of [`WORD`] on its ground in its place: 9 letters 4 mm high, each a line of uneven
/// width under 1 mm wide, as the small letters of a logo are traced.
pub fn letters() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let word = std::fs::read_to_string(WORD).unwrap();
    let ground = vec![vec![[0.0, 0.0], [41.0, 0.0], [41.0, 12.0], [0.0, 12.0]]];
    // Each letter's path is polygons, `M x,y L x,y ... Z`.
    let polygon = |path: &str| -> Vec<[f64; 2]> {
        let point = |point: &str| point.split_once(',').map(|(x, y)| [x, y].map(|at| at.parse().unwrap())).unwrap();
        path.trim().trim_start_matches('M').split(" L").map(|at| point(at.trim())).collect()
    };
    let paths = word.split(r##"fill="#f2e6c8" fill-rule="evenodd" d=""##).skip(1).map(|rest| rest.split('"').next().unwrap());
    let letters = paths.map(|path| path.split('Z').filter(|part| !part.trim().is_empty()).map(polygon).collect());
    let points = |rings: Vec<Vec<[f64; 2]>>| rings.into_iter().map(|ring| ring.into_iter().map(|at| at.map(|at| at * MM)).collect()).collect();
    shapes(std::iter::once((ground, 0.0)).chain(letters.map(|letter| (letter, 1.0))).map(|(rings, red)| (points(rings), red)))
}

/// The [`TRACED`] document with 8 spots 5 mm square on a ground 60 mm square in its place.
pub fn spots() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let spot = |k: u32| ([(4.0 + 15.0 * f64::from(k % 4)) * MM, (10.0 + 30.0 * f64::from(k / 4)) * MM], 5.0 * MM, 1.0);
    squares(std::iter::once(([0.0, 0.0], 60.0 * MM, 0.0)).chain((0..8).map(spot)))
}

/// The [`TRACED`] document with a blue patch in its place, 30 by 20 mm, and white paper round it, drawn after the patch.
pub fn paper() -> Vec<u8> {
    const MM: f64 = 72.0 / 25.4;
    let of = |x0: f64, y0: f64, x1: f64, y1: f64| [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|at| at.map(|at| at * MM)).to_vec();
    let mut hole = of(5.0, 5.0, 35.0, 25.0);
    hole.reverse();
    let mut document: Value =
        serde_json::from_slice(&shapes([(vec![of(5.0, 5.0, 35.0, 25.0)], 0.0), (vec![of(0.0, 0.0, 40.0, 30.0), hole], 1.0)].into_iter())).unwrap();
    let white = json!({"model": "rgb", "r": 1.0, "g": 1.0, "b": 1.0});
    document["document"]["layers"][0]["kind"]["children"][1]["appearance"]["items"][0]["paint"]["color"] = white;
    serde_json::to_vec(&document).unwrap()
}

/// The [`TRACED`] document with `shapes` in its place, each the corners of its outline and its holes, in points, and how red
/// it is.
fn shapes(shapes: impl Iterator<Item = (Vec<Vec<[f64; 2]>>, f64)>) -> Vec<u8> {
    let mut document: Value = serde_json::from_slice(&std::fs::read(TRACED).unwrap()).unwrap();
    let shapes = shapes.enumerate().map(|(at, (rings, red))| {
        let ring = |corners: Vec<[f64; 2]>| {
            let anchors: Vec<Value> = corners.into_iter().map(|point| json!({"p": point})).collect();
            json!({"anchors": anchors, "closed": true})
        };
        let subpaths: Vec<Value> = rings.into_iter().map(ring).collect();
        let fill = json!({"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": red, "g": 0.4, "b": 1.0 - red}}});
        json!({
            "id": 100 + at,
            "appearance": {"items": [fill]},
            "kind": {"type": "path", "path": {"subpaths": subpaths}},
        })
    });
    document["document"]["layers"][0]["kind"]["children"] = shapes.collect();
    serde_json::to_vec(&document).unwrap()
}
