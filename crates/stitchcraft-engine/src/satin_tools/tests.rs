//! A bar and a bend, cut and made into a line.

use stitchcraft_core::{Budget, ElementId};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::{Rgb, Thread};

use super::*;
use crate::design::{Cap, Hints, Join};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn open(points: &[(f64, f64)]) -> Subpath {
    let (first, rest) = points.split_first().unwrap();
    Subpath { start: p(first.0, first.1), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed: false }
}

/// The satin column drawn with `lines`, with `settings`.
fn satin(lines: &[&[(f64, f64)]], settings: &[(&str, &str)]) -> Element {
    let mut params: ParamSet = settings.iter().copied().collect();
    params.set(satin::SATIN_COLUMN, "true");
    let path = Path { subpaths: lines.iter().map(|line| open(line)).collect() };
    Element {
        id: ElementId::new("bar").unwrap(),
        name: None,
        shape: Shape::Stroke { path, width: Mm::SVG_PX, join: Join::UNSET, cap: Cap::Butt },
        thread: Thread::new(Rgb::new(0, 0, 0)),
        params,
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// A bar 30 mm long and 3 mm wide with a rung at 10 and at 20 mm.
fn bar(settings: &[(&str, &str)]) -> Element {
    satin(&[&[(0.0, 0.0), (30.0, 0.0)], &[(0.0, 3.0), (30.0, 3.0)], &[(10.0, -1.0), (10.0, 4.0)], &[(20.0, -1.0), (20.0, 4.0)]], settings)
}

/// `element` cut where the upright lines at `xs` cross it.
fn cut_at(element: &Element, xs: &[f64]) -> Result<Vec<Element>, Unfit> {
    let lines: Vec<Path> = xs.iter().map(|&x| Path { subpaths: vec![open(&[(x, -2.0), (x, 5.0)])] }).collect();
    cut(element, &lines, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().map(|cut| cut.pieces)
}

/// From where to where along x the rails of `element` run.
fn span(element: &Element) -> [f64; 2] {
    let rails = element.shape.path().subpaths.iter().take(2);
    let points = rails.flat_map(|rail| std::iter::once(rail.start).chain(rail.segments.iter().map(|segment| segment.end())));
    let xs: Vec<f64> = points.map(|point| point.x()).collect();
    [xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)]
}

#[test]
fn req_sat_041_a_column_is_cut_at_each_line_that_crosses_it_and_only_its_own_ends_are_round() {
    let bar = bar(&[("round_ends", "both"), ("zigzag_spacing_mm", "0.5")]);
    let pieces = cut_at(&bar, &[22.0, 7.5]).unwrap();
    // The cuts come in the column's order, whichever line is drawn first.
    let spans: Vec<[f64; 2]> = pieces.iter().map(span).collect();
    // A cut lies between 2 stitches, the nearest to the line. The next piece starts where one ends.
    let near = |a: f64, b: f64| (a - b).abs() <= 0.25;
    assert!(near(spans[0][1], 7.5) && near(spans[1][1], 22.0) && spans.len() == 3, "{spans:?}");
    assert!((spans[0][0], spans[2][1]) == (0.0, 30.0) && spans.windows(2).all(|pair| near(pair[0][1], pair[1][0])), "{spans:?}");
    assert_eq!(pieces.iter().map(|piece| piece.params.get(ROUND_ENDS)).collect::<Vec<_>>(), [Some("start"), Some("none"), Some("end")]);
    assert!(pieces.iter().all(|piece| piece.params.get("zigzag_spacing_mm") == Some("0.5")));
    // Where the column is round at one end alone, one piece is.
    let ends = |set: &str| {
        cut_at(&self::bar(&[("round_ends", set)]), &[15.0])
            .unwrap()
            .iter()
            .map(|piece| piece.params.get(ROUND_ENDS).map(str::to_string))
            .collect::<Vec<_>>()
    };
    assert_eq!((ends("start"), ends("end")), (vec![Some("start".into()), Some("none".into())], vec![Some("none".into()), Some("end".into())]));
    // A column with square ends is told of none.
    assert_eq!(cut_at(&self::bar(&[]), &[15.0]).unwrap()[0].params.get(ROUND_ENDS), None);
}

#[test]
fn req_sat_041_one_line_cuts_a_bent_column_wherever_it_crosses_it() {
    let bent = satin(
        &[&[(0.0, 0.0), (0.0, 20.0), (20.0, 20.0), (20.0, 0.0)], &[(3.0, 0.0), (3.0, 17.0), (17.0, 17.0), (17.0, 0.0)], &[(-1.0, 21.0), (4.0, 16.0)]],
        &[],
    );
    let line = |y: f64| Path { subpaths: vec![open(&[(-3.0, y), (23.0, y)])] };
    let made = cut(&bent, &[line(-5.0), line(8.0)], &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    assert_eq!((made.pieces.len(), made.by), (3, [1].into_iter().collect()), "the first line passes below it");
}

#[test]
fn req_sat_041_what_no_line_crosses_or_is_no_column_is_left_as_it_is() {
    let bar = bar(&[]);
    // At its ends a cut would leave nothing on one side, and a line across one rail alone crosses no middle.
    assert_eq!(cut_at(&bar, &[]), Err(Unfit::NotCrossed));
    assert_eq!(cut_at(&bar, &[0.0, 30.0, 31.0]), Err(Unfit::NotCrossed));
    let short = Path { subpaths: vec![open(&[(15.0, -2.0), (15.0, 1.0)])] };
    assert_eq!(cut(&bar, &[short], &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap(), Err(Unfit::NotCrossed));
    let mut run = bar.clone();
    run.params.set(satin::SATIN_COLUMN, "false");
    assert_eq!(cut_at(&run, &[15.0]), Err(Unfit::NoColumn));
    let automatic = Element { automatic: true, ..bar };
    assert_eq!(cut_at(&automatic, &[15.0]), Err(Unfit::NoColumn));
}

#[test]
fn req_sat_041_a_column_whose_pieces_would_pair_other_points_is_not_cut() {
    // A hairpin without a rung: its rails are paired by their whole lengths, which a piece of it can't know.
    let hairpin = satin(&[&[(0.0, 0.0), (10.0, 0.0), (0.0, 5.0)], &[(0.0, -3.0), (13.0, 0.0), (0.0, 8.0)]], &[]);
    assert_eq!(cut_at(&hairpin, &[6.0]), Err(Unfit::ReadOtherwise));
}

#[test]
fn req_sat_042_a_column_becomes_the_line_along_its_middle_as_wide_as_it() {
    let made = |element: &Element| line(element, &DesignSettings::default(), &mut Budget::DEFAULT.meter()).unwrap();
    let bar = bar(&[("zigzag_spacing_mm", "0.5")]);
    let along = made(&bar).unwrap();
    let Shape::Stroke { path, width, .. } = &along.shape else { panic!("a line") };
    assert_eq!((path, width.get()), (&Path { subpaths: vec![open(&[(0.0, 1.5), (30.0, 1.5)])] }, 3.0));
    assert_eq!(along.params, bar.params);
    // Made a column again it is as wide. A wedge is as wide as its middle.
    let again = made(&along).unwrap();
    let ends = |element: &Element| element.shape.path().subpaths.iter().map(|s| (s.start, s.segments[0].end(), s.segments.len())).collect::<Vec<_>>();
    let ((a, b, one), (c, d, only)) = (ends(&along)[0], ends(&again)[0]);
    assert!(a.distance(c) < 1e-4 && b.distance(d) < 1e-4 && (one, only) == (1, 1), "{again:?}");
    let wedge = satin(&[&[(0.0, 0.0), (30.0, 0.0)], &[(0.0, 2.0), (30.0, 6.0)], &[(15.0, -1.0), (15.0, 5.0)]], &[]);
    let Ok(Element { shape: Shape::Stroke { width, .. }, .. }) = made(&wedge) else { panic!("a line") };
    assert!((width.get() - 4.0).abs() < 0.1, "{width:?}");
    let mut dot = satin(&[&[(1.0, 1.0), (1.0, 1.0)]], &[]);
    if let Shape::Stroke { width, .. } = &mut dot.shape {
        *width = Mm::new(3.0).unwrap();
    }
    assert_eq!(made(&dot), Err(Unfit::NoRails));
    // Shorter than a middle strays, a column is no line.
    assert_eq!(made(&satin(&[&[(0.0, 0.0), (0.05, 0.0)], &[(0.0, 3.0), (0.05, 3.0)]], &[])), Err(Unfit::NoRails));
    // Rails that lie on each other have a middle, but no width to give the line.
    let shut = satin(&[&[(0.0, 0.0), (30.0, 0.0)], &[(0.0, 0.0), (30.0, 0.0)]], &[]);
    assert_eq!(made(&shut), Err(Unfit::NoRails));
}

/// `lines` as a filled shape.
fn area(lines: &[&[(f64, f64)]]) -> Element {
    let path = Path { subpaths: lines.iter().map(|line| Subpath { closed: true, ..open(line) }).collect() };
    Element { shape: Shape::Fill { path, rule: crate::design::FillRule::NonZero, gradient: None }, params: ParamSet::new(), ..bar(&[]) }
}

#[test]
fn req_sat_043_a_filled_shape_becomes_the_columns_that_sew_it() {
    let made = |element: &Element| columns(element, &DesignSettings::default(), &Budget::DEFAULT).unwrap();
    let bar = made(&area(&[&[(0.0, 0.0), (30.0, 0.0), (30.0, 3.0), (0.0, 3.0)]])).unwrap();
    assert_eq!((bar.len(), span(&bar[0]), bar[0].automatic), (1, [0.0, 30.0], false));
    let set = |key: &str| bar[0].params.get(key);
    assert_eq!((set(satin::SATIN_COLUMN), set("auto_stitch"), set("contour_underlay")), (Some("true"), None, Some("true")));
    // It is a column like one that is drawn, and can be cut.
    assert_eq!(cut_at(&bar[0], &[15.0]).unwrap().len(), 2);
    // An L has a column for each leg.
    let ell = made(&area(&[&[(0.0, 0.0), (4.0, 0.0), (4.0, 26.0), (30.0, 26.0), (30.0, 30.0), (0.0, 30.0)]])).unwrap();
    assert_eq!(ell.len(), 2);
    for wide in [&[(0.0, 0.0), (30.0, 0.0), (30.0, 30.0), (0.0, 30.0)][..], &[(0.0, 0.0), (30.0, 0.0), (30.0, 0.05), (0.0, 0.05)]] {
        assert_eq!(made(&area(&[wide])), Err(Unfit::NotAllColumns));
    }
    // A stem on a square is no column with the square, though it would be one alone.
    let sign = [(9.0, 0.0), (11.0, 0.0), (11.0, 20.0), (20.0, 20.0), (20.0, 40.0), (0.0, 40.0), (0.0, 20.0), (9.0, 20.0)];
    assert_eq!(made(&area(&[&sign])), Err(Unfit::NotAllColumns));
    assert_eq!(made(&self::bar(&[])), Err(Unfit::NoArea));
}

#[test]
fn each_reason_ends_the_sentence_it_is_said_in() {
    let all = [Unfit::NoColumn, Unfit::NoRails, Unfit::NotCrossed, Unfit::ReadOtherwise, Unfit::NoArea, Unfit::NotAllColumns];
    let said: BTreeSet<String> = all.iter().map(|why| why.to_string()).collect();
    assert_eq!(said.len(), all.len());
    assert!(said.iter().all(|why| ["isn't ", "has ", "would "].iter().any(|start| why.starts_with(start)) && !why.ends_with('.')), "{said:?}");
}
