//! What automatic digitizing makes of one shape: its outline, its holes, its ids and what is said of its parts.

use super::*;

#[test]
fn req_auto_084_a_hole_is_clear_of_the_shapes_whose_painted_boxes_it_does_not_meet() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    // A line 1 mm wide from (0, 0) to (10, 2) paints the box from (-0.5, -0.5) to (10.5, 2.5).
    let line = Element {
        id: ElementId::new("line").unwrap(),
        name: None,
        shape: Shape::Stroke {
            path: Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(10.0, 2.0))], closed: false }] },
            width: Mm::new(1.0).unwrap(),
            join: Join::Round,
            cap: Cap::Round,
        },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)),
        params: ParamSet::default(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let clear = |(x0, y0): (f64, f64), (x1, y1): (f64, f64)| {
        clear(std::slice::from_ref(&line), Rect::around([p(x0, y0), p(x1, y1)]).unwrap(), &mut Budget::DEFAULT.meter()).unwrap()
    };
    // Touching each side of the painted box, and a micrometre clear of it.
    for (touching, apart) in [
        (((10.5, 0.0), (11.0, 1.0)), ((10.501, 0.0), (11.0, 1.0))),
        (((-1.0, 0.0), (-0.5, 1.0)), ((-1.0, 0.0), (-0.501, 1.0))),
        (((2.0, 2.5), (3.0, 3.0)), ((2.0, 2.501), (3.0, 3.0))),
        (((2.0, -1.0), (3.0, -0.5)), ((2.0, -1.0), (3.0, -0.501))),
    ] {
        assert!(!clear(touching.0, touching.1), "{touching:?}");
        assert!(clear(apart.0, apart.1), "{apart:?}");
    }
    assert!(!clear((0.0, 0.0), (1.0, 1.0)) && super::clear(&[], Rect::around([p(0.0, 0.0)]).unwrap(), &mut Budget::DEFAULT.meter()).unwrap());
    // A unit of work for each point.
    let tight = Budget { max_work: 1, ..Budget::DEFAULT };
    assert!(super::clear(std::slice::from_ref(&line), Rect::around([p(20.0, 20.0)]).unwrap(), &mut tight.meter()).is_err());
}

#[test]
fn an_id_numbered_for_a_column_fits_with_room_for_a_clash() {
    // As long as an id can be, it is shortened just enough to leave the room, and never within a
    // character.
    for (long, kept) in [("a".repeat(256), 241), ("é".repeat(128), 240)] {
        let numbered = numbered(&ElementId::new(long.as_str()).unwrap(), 12).unwrap();
        assert_eq!(numbered.as_str(), format!("{}#12", &long[..kept]));
        assert!(numbered.as_str().len() + CLAIM_ROOM <= ElementId::MAX_LEN);
    }
    assert_eq!(numbered(&ElementId::new("a").unwrap(), 2).unwrap().as_str(), "a#2");
}

#[test]
fn req_auto_051_an_outline_is_a_running_stitch_after_its_fill_in_the_fill_s_thread() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let ring = Line { points: vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)], closed: true };
    let side = Line { points: vec![p(20.0, 0.0), p(30.0, 0.0)], closed: false };
    let square = Polygon { outline: vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 0.0)], holes: Vec::new() };
    let fill = |id: &str, settings: &[(&str, &str)]| Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: outline(std::slice::from_ref(&square)), rule: FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(200, 30, 30)),
        params: settings.iter().copied().collect(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    let settings = [(TURN_STITCHES, "true"), (ANGLE, "30"), (OVERLAP, "0.5"), (TRIM_AFTER, "true")];
    let mut elements = vec![fill("a", &settings), fill("b", &[(TOLERANCE, "0.3")])];
    let mut taken = Labels::default();
    let (design, budget) = (DesignSettings::default(), Budget::DEFAULT);
    let (a, b) = (elements[0].id.clone(), elements[1].id.clone());
    assert_eq!(outline_after(&mut elements, &a, vec![ring, side.clone()], &mut taken, &design, &budget), None);
    let ids: Vec<&str> = elements.iter().map(|element| element.id.as_str()).collect();
    assert_eq!(ids, ["a", "a#2", "b"]);
    // The outline is a line a thread wide along both lines, in the fill's thread, with the fill's settings
    // but a fill's own, and the trim after the fill follows it now. It keeps to the edge within 0.1 mm.
    // The ring goes last, and starts at the first of its corners on the edge of the fill sewn next.
    let (filled, outline) = (&elements[0], &elements[1]);
    let Shape::Stroke { path, width, .. } = &outline.shape else { panic!("{:?}", outline.shape) };
    assert_eq!((path.subpaths.len(), path.subpaths[0].closed, path.subpaths[1].closed, *width), (2, false, true, OUTLINE_WIDTH));
    assert_eq!((path.subpaths[0].start, path.subpaths[1].start), (p(20.0, 0.0), p(0.0, 0.0)));
    assert_eq!((outline.thread.clone(), outline.automatic, OUTLINE_WIDTH.get()), (filled.thread.clone(), false, 0.4));
    assert_eq!((OUTLINE_TOLERANCE.get(), TOLERANCE), (0.1, "running_stitch_tolerance_mm"));
    assert_eq!(outline.params.iter().collect::<Vec<_>>(), [(OVERLAP, "0.5"), (TOLERANCE, "0.1"), (TRIM_AFTER, "true")]);
    assert_eq!(filled.params.iter().collect::<Vec<_>>(), [(ANGLE, "30"), (OVERLAP, "0.5"), (TURN_STITCHES, "true")]);
    // A name another element has steps aside, and a fill that no longer sews has no outline.
    assert_eq!(outline_after(&mut elements, &a, vec![side.clone()], &mut taken, &design, &budget), None);
    assert_eq!(elements[1].id.as_str(), "a#2~2");
    // That one is followed by an outline, a line, which offers its first point: the side ends at its end
    // nearest that, turned round.
    let Shape::Stroke { path, .. } = &elements[1].shape else { panic!("{:?}", elements[1].shape) };
    assert_eq!(path.subpaths[0].start, p(30.0, 0.0));
    let gone = ElementId::new("gone").unwrap();
    assert_eq!(outline_after(&mut elements, &gone, vec![side.clone()], &mut taken, &design, &budget), None);
    // The last element's outline ends where its lines do, and needs no work. It keeps the tolerance its
    // fill sets.
    assert_eq!(outline_after(&mut elements, &b, vec![side], &mut taken, &design, &Budget { max_work: 0, ..Budget::DEFAULT }), None);
    assert_eq!(elements.iter().map(|element| element.id.as_str()).collect::<Vec<_>>(), ["a", "a#2~2", "a#2", "b", "b#2"]);
    assert_eq!(elements[4].params.get(TOLERANCE), Some("0.3"));
}

#[test]
fn req_auto_052_an_outline_whose_end_needs_more_work_than_its_budget_allows_is_not_sewn_and_says_so() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let square = Polygon { outline: vec![p(0.0, 0.0), p(0.0, 10.0), p(10.0, 10.0), p(10.0, 0.0), p(0.0, 0.0)], holes: Vec::new() };
    let fill = |id: &str| Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: outline(std::slice::from_ref(&square)), rule: FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(200, 30, 30)),
        params: ParamSet::new(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    };
    // A ring of 4,000 corners before a fill: each corner costs the 5 units of the fill's ring, 20,000 in
    // all, far more than the fill's area costs to find.
    let ring = Line { points: (0..4000).map(|k| p(f64::from(k % 2000), f64::from(k / 2000))).collect(), closed: true };
    let after = |work: u64| {
        let mut elements = vec![fill("a"), fill("b")];
        let id = elements[0].id.clone();
        let budget = Budget { max_work: work, ..Budget::DEFAULT };
        (outline_after(&mut elements, &id, vec![ring.clone()], &mut Labels::default(), &DesignSettings::default(), &budget), elements.len())
    };
    assert_eq!(after(20_000), (None, 3));
    let (said, sewn) = after(19_999);
    assert_eq!(sewn, 2);
    let said = said.unwrap();
    assert_eq!((said.code, said.element.as_ref().map(|id| id.as_str())), (Code::AutoUnder, Some("a")));
    assert!(said.message.ends_with("needed more than the work budget of 19999 units, so it sews no outline."), "{said}");
}

#[test]
fn a_fill_is_given_the_outline_of_its_area_or_else_its_rings() {
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let triangle = |points: [(f64, f64); 3]| {
        let [start, rest @ ..] = points.map(|(x, y)| p(x, y));
        Path { subpaths: vec![Subpath { start, segments: rest.into_iter().map(Segment::Line).collect(), closed: true }] }
    };
    // A triangle wound counter-clockwise in y-up axes.
    let rings = [vec![p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 0.0)]];
    let found = region::area(&rings, |winding| region::fills(FillRule::NonZero, winding), &mut Budget::DEFAULT.meter()).unwrap();
    // Joined: the area's outline, wound clockwise as a `Polygon` winds it.
    assert_eq!(fill_path(found.parts, &rings), triangle([(0.0, 0.0), (10.0, 10.0), (10.0, 0.0)]));
    // An area that cannot be joined, a bug in the region code: the rings as they are.
    assert_eq!(fill_path(Err(Unjoined), &rings), triangle([(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]));
}

#[test]
fn what_is_said_of_an_areas_parts_is_said_whether_a_part_is_narrow_or_not() {
    // SC-E0009 for a part whose centre line could not be found, a bug that no drawn area reaches: the part
    // stays in the fill, beside a narrow part or not, and what was said of it is said of the area.
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let rect = |(x0, y0): (f64, f64), (x1, y1): (f64, f64)| Polygon {
        outline: vec![p(x0, y0), p(x0, y1), p(x1, y1), p(x1, y0), p(x0, y0)],
        holes: Vec::new(),
    };
    let (square, strip) = (rect((0.0, 0.0), (10.0, 10.0)), rect((20.0, 0.0), (30.0, 0.6)));
    let shape = Shape::Fill { path: outline(&[square.clone(), strip.clone()]), rule: FillRule::NonZero, gradient: None };
    let thread = stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0));
    let area = Element {
        id: ElementId::new("area").unwrap(),
        name: None,
        shape,
        thread,
        params: ParamSet::default(),
        automatic: true,
        lettered: None,
        hints: Default::default(),
        clips: Vec::new(),
    };
    let said = vec![Diagnostic::new(Code::InternalCheckFailed, "A part could not be measured.").with_element(area.id.clone())];
    let filled =
        narrow::Parts { filled: vec![square.clone()], along: Vec::new(), said: said.clone(), fired: Vec::new(), refused: Vec::new(), crowded: 0 };
    let columns = AutoParams { auto_narrow_rows: false, ..AutoParams::defaults() };
    let mut meter = Budget::DEFAULT.meter();
    assert_eq!(sewn(&area, filled, &columns, (Vec::new(), &Guides::default()), None, &mut meter).unwrap().diagnostics, said);
    let line = Line { points: vec![p(20.3, 0.3), p(29.7, 0.3)], closed: false };
    let thin = narrow::Narrow { part: strip, lines: vec![line], width: Mm::new(0.6).unwrap() };
    let both = narrow::Parts {
        filled: vec![square],
        along: vec![narrow::Along::Narrow(thin)],
        said: said.clone(),
        fired: Vec::new(),
        refused: Vec::new(),
        crowded: 0,
    };
    let made = sewn(&area, both, &columns, (Vec::new(), &Guides::default()), None, &mut meter).unwrap();
    assert_eq!((made.elements.len(), made.diagnostics), (2, said));
}

#[test]
fn the_explanations_give_the_rules_defaults_and_name_their_settings() {
    // Each explanation that gives a rule's value gives the registry's default, in its unit, and names the
    // setting that changes it.
    let explained = [
        (Code::AutoDigitized, &[MAX_SATIN_WIDTH, MIN_TRIPLE_RUN_WIDTH][..]),
        (Code::AutoSatinFilled, &[MAX_SATIN_WIDTH]),
        (Code::AutoAreaTooLarge, &[MAX_SATIN_WIDTH]),
        (Code::AutoUnder, &[OVERLAP]),
        (Code::AutoSpeck, &[MIN_AREA]),
        (Code::AutoBackground, &[IGNORE_BACKGROUND]),
        (Code::AutoLayers, &[MAX_SATIN_WIDTH]),
        (Code::AutoBase, &["auto_base_layer", "auto_base_stitch_length_mm", "auto_base_offset_mm", "auto_base_sliver_mm2", "auto_base_bare_percent"]),
        (Code::AutoBaseOff, &["auto_base_layer"]),
        (
            Code::AutoThick,
            &["auto_thick_warn_fills", "auto_thick_fail_fills", "auto_thick_warn_points", "auto_thick_fail_points", "auto_thick_cap_fills"],
        ),
        (Code::AutoThinned, &["auto_thick_cap_fills"]),
        (Code::AutoThreadedOnceAbove, &["auto_thick_warn_fills", "auto_thread_once_tolerance_fills"]),
    ];
    for (code, keys) in explained {
        let text = code.explanation();
        for spec in keys.iter().map(|key| AutoParams::SPECS.iter().find(|spec| spec.key == *key).unwrap()) {
            assert!(text.contains(&format!("`{}`", spec.key)), "{code:?}: {}", spec.key);
            let unit = spec.kind.unit();
            assert!(unit.is_empty() || text.contains(&format!("{} {unit}", spec.default)), "{code:?}: {} {unit}", spec.default);
        }
    }
}
