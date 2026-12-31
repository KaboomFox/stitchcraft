//! Cases of the areas of a photo that take a neighbour's thread (`REQ-CLI-036`), on pictures of a few pixels and areas
//! drawn here, worked out by hand.

use stitchcraft_core::{Budget, Mm};

use super::super::Pixels;
use super::*;

const GREY: Rgb = Rgb::new(120, 120, 120);
const DARK: Rgb = Rgb::new(60, 60, 60);
const RED: Rgb = Rgb::new(200, 30, 30);

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

fn point([x, y]: [f64; 2]) -> Point {
    Point::new(x, y).unwrap()
}

/// The rectangle from `from` to `to`, with holes.
fn rect(from: [f64; 2], to: [f64; 2], holes: &[[[f64; 2]; 2]]) -> Polygon {
    let ring = |[from, to]: [[f64; 2]; 2]| [from, [to[0], from[1]], to, [from[0], to[1]]].map(point).to_vec();
    Polygon { outline: ring([from, to]), holes: holes.iter().copied().map(ring).collect() }
}

/// An area of the shape `id` in `thread`, over the areas `over`.
fn area(id: &str, thread: Rgb, over: &[usize], mm2: f64, part: Polygon) -> StoppedArea {
    StoppedArea { element: ElementId::new(id).unwrap(), thread, parts: vec![part], mm2, over: over.to_vec() }
}

/// A photo of `width` pixels in a row, 4 to the millimetre, each as `at` says, that stands out by `out`.
fn seen(width: usize, height: usize, at: impl Fn(usize, usize) -> Option<Rgb>, out: impl Fn(usize) -> f64) -> Seen {
    let rgba: Vec<u8> = (0..width * height).flat_map(|i| at(i % width, i / width).map_or([0; 4], |c| [c.r, c.g, c.b, 255])).collect();
    let longer = Mm::new(number(width.max(height)) / 4.0).unwrap();
    let sheet = Sheet::of(Pixels { width, height, rgba: &rgba }, longer, 1_000_000, &mut meter()).unwrap();
    assert_eq!((sheet.width, sheet.height), (width, height));
    Seen::new(sheet, (0..width * height).map(out).collect(), BTreeSet::new())
}

#[test]
fn req_cli_036_an_area_is_looked_at_where_it_lies_on_the_photo() {
    // 12 × 8 pixels, 3 × 2 mm, whose middle is sewn at 10, 20: its corner is at 8.5, 19.
    let photo = seen(12, 8, |_, _| Some(GREY), |_| 0.0);
    let both = |parts: &[Polygon]| {
        let Under { own, touched } = photo.under(parts, [10.0, 20.0], &mut meter()).unwrap();
        [own, touched].map(|pixels| pixels.into_iter().collect::<Vec<_>>())
    };
    let own = |parts: &[Polygon]| both(parts)[0].clone();
    let under = |parts: &[Polygon]| both(parts)[1].clone();
    // From pixel 2 to 6 across and 1 to 4 down, less a hole a pixel large.
    let whole = rect([9.0, 19.25], [10.0, 20.0], &[]);
    assert_eq!(under(&[whole]), [14, 15, 16, 17, 26, 27, 28, 29, 38, 39, 40, 41]);
    let holed = rect([9.0, 19.25], [10.0, 20.0], &[[[9.25, 19.5], [9.5, 19.75]]]);
    assert_eq!(under(&[holed]), [14, 15, 16, 17, 26, 28, 29, 38, 39, 40, 41]);
    assert_eq!(both(&[rect([9.0, 19.25], [10.0, 20.0], &[])]).map(|pixels| pixels.len()), [12, 12]);
    // A pixel is touched that the outline goes through, and what lies past the photo's edge doesn't.
    assert_eq!(under(&[rect([8.0, 18.0], [8.9, 19.3], &[])]), [0, 1, 12, 13]);
    assert_eq!(under(&[rect([11.2, 20.7], [14.0, 23.0], &[])]), [82, 83, 94, 95]);
    assert_eq!(under(&[rect([1.0, 1.0], [2.0, 2.0], &[])]), [0_usize; 0]);
    // Its own are those whose middles lie inside.
    assert_eq!(own(&[rect([8.0, 18.0], [8.9, 19.3], &[])]), [0, 1]);
    assert_eq!(own(&[rect([11.2, 20.7], [14.0, 23.0], &[])]), [95]);
    assert_eq!(own(&[rect([1.0, 1.0], [2.0, 2.0], &[])]), [0_usize; 0]);
    // A strip through 3 pixels of a row and over no middle has the one in the middle.
    let strip = [rect([9.05, 19.26], [9.7, 19.3], &[])];
    assert_eq!(both(&strip), [vec![15], vec![14, 15, 16]]);
    // Slanted sides: a triangle a pixel less wide at each row down, its corner at the photo's and 4 pixels off, either way
    // up; and a sliver that goes through 4 pixels of one row and 3 of the next.
    let ring = |corners: [[f64; 2]; 3]| Polygon { outline: corners.map(point).to_vec(), holes: Vec::new() };
    assert_eq!(under(&[ring([[8.5, 19.0], [9.5, 19.0], [8.5, 20.0]])]), [0, 1, 2, 3, 12, 13, 14, 24, 25, 36]);
    assert_eq!(under(&[ring([[8.5, 20.0], [9.5, 20.0], [8.5, 19.0]])]), [0, 12, 13, 24, 25, 26, 36, 37, 38, 39]);
    assert_eq!(under(&[ring([[8.55, 19.0], [9.95, 19.5], [9.95, 19.49]])]), [0, 1, 2, 3, 15, 16, 17]);
    let work = |max_work| photo.under(&[rect([9.0, 19.25], [10.0, 20.0], &[])], [10.0, 20.0], &mut Budget { max_work, ..Budget::DEFAULT }.meter());
    // 3 rows crossed by 2 sides, which go along them, and 12 pixels.
    assert!(work(24).is_ok() && work(23) == Err(Exhausted::Work));
}

/// A slanted line that starts away from the picture's corner goes in each row from where it enters to where it leaves it.
#[test]
fn req_cli_036_a_slanted_side_goes_through_the_pixels_it_crosses() {
    for line in [Line::between([2.0, 3.0], [8.0, 6.0]), Line::between([8.0, 6.0], [2.0, 3.0])] {
        assert_eq!([3.0, 4.0, 5.0].map(|row| line.within(row)), [[2.0, 4.0], [4.0, 6.0], [6.0, 8.0]]);
    }
    let left = Line::between([8.0, 3.5], [2.0, 6.5]);
    assert_eq!([3.0, 4.0, 6.0].map(|row| left.within(row)), [[7.0, 8.0], [5.0, 7.0], [2.0, 3.0]]);
    // In its last row it ends where it ends, not a rounding past it, where the next pixel starts.
    assert_eq!(Line::between([0.2, 0.0], [1.0, 3.0]).within(2.0)[1], 1.0);
}

#[test]
fn req_cli_036_an_area_over_no_pixel_s_middle_has_the_one_nearest_its_own() {
    // Rows of 10: 5 pixels across and 4 down that share a corner, whose middle is at 1.25, 0.75; and the same turned.
    let of = |pixels: &[usize]| middlemost(&pixels.iter().copied().collect(), 10);
    assert_eq!(of(&[0, 1, 2, 3, 4, 10, 20, 30]), Some(1));
    assert_eq!(of(&[0, 1, 2, 3, 10, 20, 30, 40]), Some(10));
    assert_eq!(of(&[]), None);
}

#[test]
fn req_cli_036_an_area_shows_as_much_as_its_pixels_stand_out() {
    // 20 pixels in a row, the last transparent. The 2 that stand out most of the 19 are the third and the fourth.
    let out = |i: usize| [0.0, 12.0, 45.0, 30.0][i.min(3) * usize::from(i < 4)];
    let photo = seen(20, 1, |x, _| (x < 19).then_some(if x < 2 { GREY } else { RED }), out);
    assert_eq!(photo.top, 30.0);
    let between = |from: f64, to: f64| {
        let ends = [from, to].map(|x| x / 4.0 - 2.5);
        area("vc:1:fill", GREY, &[], 1.0, rect([ends[0], -0.2], [ends[1], 0.2], &[]))
    };
    let from_to = |from: usize, to: usize| between(number(from), number(to));
    let look = |from: usize, to: usize| photo.look(&from_to(from, to), &[], [0.0, 0.0], &mut meter()).unwrap();
    let (grey, red) = (colour(GREY), colour(RED));
    // How much each stands out counts up to 30: 0, 0.4, 1 and 1.
    assert_eq!(look(0, 4), Some(Look { colours: vec![grey, grey, red, red], out: 0.6, shows: 0.5, alike: 0.0 }));
    assert_eq!(look(18, 20), Some(Look { colours: vec![red], out: 0.0, shows: 0.0, alike: 0.0 }));
    assert_eq!(look(19, 20), None);
    // Only what shows of it counts: the third is under one area and the first under another.
    let on = photo.look(&from_to(0, 4), &[&from_to(2, 3), &from_to(0, 1)], [0.0, 0.0], &mut meter()).unwrap();
    assert_eq!(on, Some(Look { colours: vec![grey, red], out: 0.7, shows: 0.5, alike: 0.0 }));
    // The third, which stands out most, is under another area.
    let on = photo.look(&from_to(0, 3), &[&from_to(2, 3)], [0.0, 0.0], &mut meter()).unwrap();
    assert_eq!(on, Some(Look { colours: vec![grey, grey], out: 0.2, shows: 0.0, alike: 0.0 }));
    assert_eq!(photo.look(&from_to(0, 4), &[&from_to(0, 9)], [0.0, 0.0], &mut meter()).unwrap(), None);
    // Its colour is that of its own pixels. How much it stands out goes by those or by all it touches, whichever do more.
    let look = |photo: &Seen, from: f64, to: f64| photo.look(&between(from, to), &[], [0.0, 0.0], &mut meter()).unwrap().unwrap();
    let Look { colours, out, shows, .. } = look(&photo, 0.6, 2.4);
    assert_eq!((colours, (out * 30.0).round(), (shows * 30.0).round()), (vec![grey], 14.0, 10.0));
    assert_eq!(look(&photo, 1.6, 3.4), Look { colours: vec![red], out: 1.0, shows: 1.0, alike: 0.0 });
    assert_eq!(look(&photo, 3.6, 5.4), Look { colours: vec![red], out: 1.0 / 3.0, shows: 1.0 / 3.0, alike: 0.0 });
    // 1 of its 4 pixels lies in a part laid like its look-alike.
    let paired = Seen { alike: BTreeSet::from([3, 4]), ..photo.clone() };
    assert_eq!(look(&paired, 0.0, 4.0).alike, 0.25);
    // A photo with nothing in it.
    assert_eq!(seen(3, 1, |_, _| None, |_| 7.0).top, 0.0);
}

#[test]
fn req_cli_036_an_area_costs_its_size_times_how_much_further_off_it_lies_and_more_where_it_stands_out() {
    let apart = |x: Rgb, y: Rgb| apart(colour(x), colour(y));
    let look = |colours: &[Rgb], out: f64, shows: f64| Look { colours: colours.iter().map(|&rgb| colour(rgb)).collect(), out, shows, alike: 0.0 };
    let near = |price: Option<u64>, want: f64| assert!(price.is_some_and(|price| (price as f64 - want * 1000.0).abs() <= 1.0), "{price:?} {want}");
    let further = apart(GREY, DARK);
    assert!(further > 20.0);
    near(look(&[GREY], 0.0, 0.0).price(2.0, GREY, DARK), 2.0 * further);
    near(look(&[GREY], 0.25, 0.3).price(2.0, GREY, DARK), 3.0 * further);
    // Half its pixels are nearer the other thread, so it comes to lie no further off: that counts as 1.
    near(look(&[GREY, DARK], 1.0, 0.0).price(2.0, GREY, DARK), 6.0);
    near(look(&[DARK], 0.0, 0.0).price(2.0, GREY, DARK), 2.0);
    // 2 pixels of 3 come to lie further off and one nearer.
    near(look(&[GREY, GREY, DARK], 0.0, 0.0).price(1.0, GREY, DARK), further / 3.0);
    // What shows most keeps its thread, unless the other is about as near.
    assert_eq!(look(&[GREY], 0.25, 0.31).price(2.0, GREY, DARK), None);
    let close = Rgb::new(125, 125, 125);
    near(look(&[GREY], 0.0, 1.0).price(2.0, GREY, close), 2.0 * apart(GREY, close));
    // A part laid like its look-alike keeps it however near the other is.
    let paired = |alike: f64| Look { alike, ..look(&[GREY], 0.0, 0.0) }.price(2.0, GREY, close);
    near(paired(0.5), 2.0 * apart(GREY, close));
    assert_eq!(paired(0.51), None);
}

#[test]
fn req_cli_036_an_area_takes_the_thread_of_one_it_overlaps_and_no_other() {
    let at = || rect([0.0, 0.0], [1.0, 1.0], &[]);
    let areas = [
        area("vc:1:fill", GREY, &[], 9.0, at()),
        area("vc:2:fill", RED, &[0], 9.0, at()),
        area("vc:3:fill", DARK, &[1], 9.0, at()),
        area("vc:4:fill", DARK, &[], 9.0, at()),
        // 2 areas of one shape, and one of a shape that isn't VectorCraft's.
        area("vc:5:fill", DARK, &[0], 9.0, at()),
        area("vc:5:fill:2", DARK, &[0], 9.0, at()),
        area("star", DARK, &[0], 9.0, at()),
    ];
    let threads = [DARK, GREY, RED];
    let mut looked = Vec::new();
    let found = prices(&areas, &threads, |area, on| {
        looked.push((area.element.as_str().to_string(), on.iter().map(|on| on.element.as_str().to_string()).collect::<Vec<_>>().join(" ")));
        Ok((area.element.as_str() != "vc:3:fill").then(|| Look { colours: vec![colour(area.thread)], out: 0.0, shows: 0.0, alike: 0.0 }))
    });
    let price = |own: Rgb, other: Rgb| Some(price(9.0 * apart(colour(own), colour(other))));
    // The first lies under the red one, the dark ones and the star, and the second between the first and the third,
    // where the photo shows nothing.
    let want = [
        vec![price(GREY, DARK), Some(0), price(GREY, RED)],
        vec![price(RED, DARK), price(RED, GREY), Some(0)],
        vec![Some(0), None, None],
        vec![Some(0), None, None],
        vec![Some(0), None, None],
        vec![Some(0), None, None],
        vec![Some(0), None, None],
    ];
    assert_eq!(found, Ok(want.to_vec()));
    let want = [("vc:1:fill", "vc:2:fill vc:5:fill vc:5:fill:2 star"), ("vc:2:fill", "vc:3:fill"), ("vc:3:fill", "")];
    assert_eq!(looked, want.map(|(area, on)| (area.to_string(), on.to_string())));
    assert_eq!(["vc:12:fill", "vc:7", "vc:x", "12", "sc:3"].map(|id| shape(&ElementId::new(id).unwrap())), [Some(12), Some(7), None, None, None]);
}

#[test]
fn req_cli_036_only_areas_that_overlap_another_are_held_to_an_order() {
    let areas: Vec<StoppedArea> = [&[][..], &[], &[1], &[], &[1, 2]]
        .iter()
        .enumerate()
        .map(|(at, over)| area(&format!("vc:{at}:fill"), GREY, over, 1.0, rect([0.0, 0.0], [1.0, 1.0], &[])))
        .collect();
    let held: Vec<(Option<u64>, Vec<usize>)> = held(&areas).into_iter().map(|area| (shape(&area.element), area.over)).collect();
    assert_eq!(held, [(Some(1), vec![]), (Some(2), vec![0]), (Some(4), vec![0, 1])]);
}

#[test]
fn req_cli_036_the_rows_looked_at_have_every_thread_and_none_twice_in_a_row() {
    let rows = |rows: &[&[usize]]| rows.iter().map(|row| row.to_vec()).collect::<Vec<_>>();
    // Of the 5 ways to leave one out, one has no thread 2.
    let shorter: Vec<Vec<usize>> = shorter(&[0, 1, 2, 0, 1], 4, 3).into_iter().collect();
    assert_eq!(shorter, rows(&[&[0, 1, 2, 0], &[0, 1, 2, 1], &[0, 2, 0, 1], &[1, 2, 0, 1]]));
    assert_eq!(super::shorter(&[0, 1, 0], 2, 2).into_iter().collect::<Vec<_>>(), rows(&[&[0, 1], &[1, 0]]));
    assert_eq!(near(&[0, 1, 2, 0], 3), rows(&[&[1, 0, 2, 0], &[2, 1, 2, 0], &[0, 2, 1, 0], &[0, 1, 0, 2], &[0, 1, 2, 1]]));
    assert_eq!(near(&[0, 1, 0], 2), rows(&[]));
}

/// The search among `prices`, `over` for a row of `most` turns, from `row`.
fn best(prices: &[&[Option<u64>]], over: &[&[usize]], row: &[usize], most: usize) -> Option<(u64, Vec<usize>, Vec<usize>)> {
    let areas = Areas { prices: prices.iter().map(|prices| prices.to_vec()).collect(), over: over.iter().map(|over| over.to_vec()).collect() };
    let search = Search { areas: &areas, threads: prices[0].len() };
    search.best(row, most, &mut meter()).unwrap().map(|Found { cost, row, turns }| (cost, row, turns))
}

#[test]
fn req_cli_036_a_row_near_one_with_turns_left_out_is_found_when_it_is_cheaper() {
    // 0 under 1 under 0 again: whichever turn is left out, the cheaper of the 2 upper areas changes.
    let stack: [&[Option<u64>]; 3] = [&[Some(0), Some(90)], &[Some(8), Some(0)], &[Some(0), Some(6)]];
    assert_eq!(best(&stack, &[&[], &[0], &[1]], &[0, 1, 0], 2), Some((6, vec![0, 1], vec![0, 1, 1])));
    // 2 stacks, 1 under 0 and 2 under 1: only the row 2, 1, 0 sews both for nothing. A turn left out of 1, 2, 0, 1 gives
    // 1, 2, 0 or 2, 0, 1, which cost 5 each.
    let stacks: [&[Option<u64>]; 4] = [&[Some(5), Some(0), None], &[Some(0), Some(5), None], &[None, Some(5), Some(0)], &[None, Some(0), Some(5)]];
    assert_eq!(best(&stacks, &[&[], &[0], &[], &[2]], &[1, 2, 0, 1], 3), Some((0, vec![2, 1, 0], vec![1, 2, 0, 1])));
    // No row of 2 turns has 3 threads.
    assert_eq!(best(&stacks, &[&[], &[0], &[], &[2]], &[1, 2, 0, 1], 2), None);
}

/// A design of `count` threads, grey, dark and others beside them, whose dark area lies on the grey one and holds a grey
/// one of `mm2`: grey sews twice, as a turn more than there are threads.
fn stopped(count: u8, mm2: f64) -> Stopped {
    let at = |x: f64, wide: f64| rect([x, 0.0], [x + wide, 1.0], &[]);
    let others: Vec<Rgb> = (2..count).map(|at| Rgb::new(200, 100, at)).collect();
    let mut areas = vec![
        area("vc:1:fill", GREY, &[], 50.0, at(0.0, 5.0)),
        area("vc:2:fill", DARK, &[0], 20.0, at(1.0, 2.0)),
        area("vc:3:fill", GREY, &[1], mm2, at(1.5, 0.5)),
    ];
    areas.extend(others.iter().zip(4..).map(|(&thread, id)| area(&format!("vc:{id}:fill"), thread, &[], 9.0, at(4.0, 1.0))));
    Stopped { turns: [GREY, DARK, GREY].into_iter().chain(others).collect(), areas }
}

#[test]
fn req_cli_036_the_cheapest_area_takes_its_neighbour_s_thread_when_there_are_too_many_turns() {
    // 5 × 1 mm: grey, dark from 1 to 3 mm and grey again from 1.5 to 2.
    let at = |x: usize| if (4..12).contains(&x) && !(6..8).contains(&x) { DARK } else { GREY };
    // What stands out most is its right edge, where none of the 3 areas lies for more than a tenth.
    let photo = seen(20, 4, |x, _| Some(at(x)), |i| number(i % 20) / 10.0);
    assert!((photo.mm2 - 5.0).abs() < 1e-9);
    // As a small part of a large photo.
    let photo = Seen { mm2: 5_000.0, ..photo };
    let taken = |stopped: &Stopped| taken(stopped, &photo, [2.5, 0.5], &mut meter()).unwrap();
    // 10 threads in 11 turns: one goes, and the small grey area takes the dark thread it lies on.
    assert_eq!(taken(&stopped(10, 1.0)), Some(vec![Taken { shape: 3, thread: DARK, mm2: 1.0 }]));
    // Larger than what it lies on, it stays, and that takes the grey.
    assert_eq!(taken(&stopped(10, 30.0)), Some(vec![Taken { shape: 2, thread: GREY, mm2: 20.0 }]));
    // 11 threads can't sew in 10 turns.
    assert_eq!(taken(&stopped(11, 1.0)), None);
    // Nor is a row of more than 14 turns looked at, which here would lose 5.
    let turned = |turns: usize| Stopped { turns: [GREY, DARK].into_iter().cycle().take(turns).collect(), ..stopped(2, 1.0) };
    assert_eq!(taken(&turned(14)), Some(Vec::new()));
    assert_eq!(taken(&turned(15)), None);
}

#[test]
fn req_cli_036_areas_that_cost_too_much_for_the_photo_keep_their_threads() {
    let at = |x: usize| if (4..12).contains(&x) && !(6..8).contains(&x) { DARK } else { GREY };
    // Its tenth to the right stands out, and nothing else.
    let photo = seen(20, 4, |x, _| Some(at(x)), |i| number(i % 20 / 18));
    // The small grey area is all of one colour, so in the dark thread it lies as far off as the 2 are apart.
    let cost = 2.0 * apart(colour(GREY), colour(DARK));
    let taken = |mm2: f64| taken(&stopped(10, 2.0), &Seen { mm2, ..photo.clone() }, [2.5, 0.5], &mut meter()).unwrap();
    // 5 for each square millimetre of the photo is the most that they may cost.
    assert_eq!(taken(cost / 5.0 + 0.001), Some(vec![Taken { shape: 3, thread: DARK, mm2: 2.0 }]));
    assert_eq!(taken(cost / 5.0 - 0.001), None);
}

#[test]
fn req_cli_036_2_eyes_keep_their_thread_though_they_are_the_cheapest_and_a_larger_area_pays() {
    // 10 × 5 mm of light fur, over a dark strip that shows 0.5 mm high along its foot. On the fur lie 2 dark eyes 0.9 mm
    // wide, off the grid: each touches 25 pixels, and only 9 are its own.
    const FUR: Rgb = Rgb::new(225, 215, 200);
    let eyes = [[2.15, 2.15], [6.15, 2.15]].map(|[x, y]| ([x, y], [x + 0.9, y + 0.9]));
    let in_eye = |x: usize, y: usize| {
        let at = [x, y].map(|side| (number(side) + 0.5) / 4.0);
        eyes.iter().any(|(from, to)| at[0] > from[0] && at[0] < to[0] && at[1] > from[1] && at[1] < to[1])
    };
    let at = |x: usize, y: usize| Some(if in_eye(x, y) || y >= 18 { DARK } else { FUR });
    let others: Vec<Rgb> = (2..10).map(|at| Rgb::new(200, 100, at)).collect();
    let mut areas = vec![
        area("vc:1:fill", DARK, &[], 5.0, rect([0.0, 4.0], [10.0, 5.0], &[])),
        area("vc:2:fill", FUR, &[0], 45.0, rect([0.0, 0.0], [10.0, 4.5], &[])),
    ];
    areas.extend(eyes.iter().zip(3..).map(|(&(from, to), id)| area(&format!("vc:{id}:fill"), DARK, &[1], 0.81, rect(from, to, &[]))));
    areas.extend(others.iter().zip(5..).map(|(&thread, id)| area(&format!("vc:{id}:fill"), thread, &[], 9.0, rect([9.0, 0.0], [10.0, 1.0], &[]))));
    let stopped = Stopped { turns: [DARK, FUR, DARK].into_iter().chain(others).collect(), areas };
    let taken = |photo: &Seen| {
        let taken = taken(&stopped, photo, [5.0, 2.5], &mut meter()).unwrap().unwrap();
        taken.into_iter().map(|taken| (taken.shape, taken.thread)).collect::<Vec<_>>()
    };
    // The eyes are in the tenth that stands out most, with a strip at the photo's side.
    let out = |i: usize| {
        if in_eye(i % 40, i / 40) {
            45.0
        } else if i % 40 >= 36 && i / 40 < 18 {
            20.0
        } else {
            0.0
        }
    };
    let seen = |out: &dyn Fn(usize) -> f64| Seen { mm2: 5_000.0, ..seen(40, 20, at, out) };
    assert_eq!(taken(&seen(&out)), [(1, FUR)]);
    // In a photo where they stand out no more than anything else, they pay, unless they are laid as a pair.
    let plain = seen(&|i| number(i % 40));
    assert_eq!(taken(&plain), [(3, FUR), (4, FUR)]);
    let alike = (0..800).filter(|i| in_eye(i % 40, i / 40)).collect();
    assert_eq!(taken(&Seen { alike, ..plain }), [(1, FUR)]);
}
