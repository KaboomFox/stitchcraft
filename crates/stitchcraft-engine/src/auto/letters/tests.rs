//! Cases for the rules of thin strokes and small letters, each comparison tried at its bound and on both sides,
//! and each sum with values that make every operator matter.

use stitchcraft_core::Budget;

use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

fn mm(width: f64) -> Mm {
    Mm::new(width).unwrap()
}

/// The default settings of the rules with `pull` millimetres of pull compensation.
fn pulling(pull: &str) -> AutoParams {
    AutoParams::from_set(&[("auto_pull_compensation_mm", pull)].into_iter().collect()).unwrap().params
}

#[test]
fn req_font_059_a_column_has_no_underlay_below_1_5_mm_to_the_micrometre() {
    assert!(bare(mm(1.4994)));
    assert!(bare(mm(1.499)));
    assert!(!bare(mm(1.5)));
    assert!(!bare(mm(1.4996)));
    assert!(!bare(mm(1.501)));
}

#[test]
fn req_font_059_spacing_opens_by_width() {
    assert_eq!(spacing(mm(1.2)), 1.25);
    assert_eq!(spacing(mm(1.499)), 1.25);
    assert_eq!(spacing(mm(1.5)), 1.1);
    assert_eq!(spacing(mm(2.5)), 1.1);
    assert_eq!(spacing(mm(2.501)), 1.0);
    assert_eq!(spacing(mm(6.3)), 1.0);
}

#[test]
fn req_font_058_pull_compensation_follows_the_width() {
    let rules = pulling("0.4");
    // 10 % of the width, below the setting.
    assert!((own_pull(1.71, &rules) - 0.171).abs() < 1e-12);
    assert!((own_pull(3.7, &rules) - 0.37).abs() < 1e-12);
    // The setting, below 10 %.
    assert_eq!(own_pull(5.3, &rules), 0.4);
    // Never under 0.1 mm.
    assert_eq!(own_pull(0.6, &rules), 0.1);
    assert!((own_pull(1.03, &rules) - 0.103).abs() < 1e-12);
    let light = pulling("0.25");
    assert_eq!(own_pull(3.7, &light), 0.25);
    assert!((own_pull(2.3, &light) - 0.23).abs() < 1e-12);
    let none = pulling("0");
    assert_eq!(own_pull(3.7, &none), 0.1);
}

#[test]
fn req_font_060_a_narrow_column_is_widened_to_the_narrowest() {
    // 0.53 wide with 0.1 on each side lacks 0.07 of 0.8: each side takes half.
    assert_eq!(sides(0.53, 0.1, (0.8, true), [false; 2], [None; 2]), [0.135, 0.135]);
    // Along a hole kept open, the other side takes it all.
    assert_eq!(sides(0.53, 0.1, (0.8, true), [true, false], [None; 2]), [0.0, 0.27]);
    assert_eq!(sides(0.53, 0.1, (0.8, true), [false, true], [None; 2]), [0.27, 0.0]);
    // Between 2 holes it stays as drawn.
    assert_eq!(sides(0.53, 0.1, (0.8, true), [true; 2], [None; 2]), [0.0, 0.0]);
    // As wide as the narrowest with its compensation, or wider, it keeps its own.
    assert_eq!(sides(0.6, 0.1, (0.8, true), [false; 2], [None; 2]), [0.1, 0.1]);
    assert_eq!(sides(1.71, 0.171, (0.8, true), [false; 2], [None; 2]), [0.171, 0.171]);
    // Held to a narrowest of 1.3 mm.
    assert_eq!(sides(0.9, 0.1, (1.3, true), [false; 2], [None; 2]), [0.2, 0.2]);
}

#[test]
fn req_font_061_compensation_is_cut_back_to_keep_the_narrowest_beside_it() {
    // 1.3 mm beside a side leaves 0.25 for its compensation; 0.171 fits.
    assert_eq!(sides(1.71, 0.171, (0.8, true), [false; 2], [Some(1.3), None]), [0.171, 0.171]);
    assert_eq!(sides(1.71, 0.171, (0.8, true), [false; 2], [Some(1.04), Some(1.2)]), [0.12, 0.171]);
    assert_eq!(sides(1.71, 0.171, (0.8, true), [false; 2], [None, Some(0.97)]), [0.171, 0.085]);
    // No room left, or less than none: no compensation.
    assert_eq!(sides(1.71, 0.171, (0.8, true), [false; 2], [Some(0.8), Some(0.7)]), [0.0, 0.0]);
    // A widened side is cut back too.
    assert_eq!(sides(0.53, 0.1, (0.8, true), [false; 2], [Some(0.9), None]), [0.05, 0.135]);
}

#[test]
fn req_font_059_a_glyphs_column_settings() {
    let lettering = Lettering { narrowest: mm(0.8), strokes: Some(Strokes::Columns { median: 1.5 }) };
    let rules = pulling("0.4");
    let narrow = column(&ParamSet::new(), mm(1.2), &rules, &lettering, ([false; 2], [None; 2]));
    assert_eq!(narrow, Column { pull: [0.12, 0.12], spacing: Some(0.5), bare: true });
    let spaced: ParamSet = [("zigzag_spacing_mm", "0.36")].into_iter().collect();
    let medium = column(&spaced, mm(2.3), &rules, &lettering, ([true, false], [None; 2]));
    assert_eq!(medium, Column { pull: [0.0, 0.23], spacing: Some(0.396), bare: false });
    let wide = column(&ParamSet::new(), mm(3.7), &rules, &lettering, ([false; 2], [None, Some(1.3)]));
    assert_eq!(wide, Column { pull: [0.37, 0.25], spacing: None, bare: false });
    // A shape whose satin settings don't read keeps its spacing.
    let unread: ParamSet = [("zigzag_spacing_mm", "wide")].into_iter().collect();
    assert_eq!(column(&unread, mm(1.2), &rules, &lettering, ([false; 2], [None; 2])).spacing, None);
}

#[test]
fn req_font_060_the_median_stroke_is_weighed_by_length() {
    assert_eq!(median(vec![(3.0, 1.0), (1.0, 2.0), (2.0, 4.0)]), Some(2.0));
    // Half the length exactly: the narrower.
    assert_eq!(median(vec![(2.3, 1.5), (1.7, 1.5)]), Some(1.7));
    assert_eq!(median(vec![(2.3, 1.6), (1.7, 1.5)]), Some(2.3));
    // Lengths of nothing, below nothing or no number, and widths of no number, count for nothing.
    assert_eq!(median(vec![(0.4, 0.0), (0.9, -2.0), (1.3, 0.7), (f64::NAN, 3.0), (0.2, f64::INFINITY)]), Some(1.3));
    assert_eq!(median(vec![(0.4, 0.0)]), None);
    assert_eq!(median(Vec::new()), None);
}

#[test]
fn req_font_060_a_word_sews_columns_from_three_quarters_of_the_narrowest() {
    assert_eq!(strokes_of(0.6, 0.8), Strokes::Columns { median: 0.6 });
    assert_eq!(strokes_of(0.6004, 0.8), Strokes::Columns { median: 0.6004 });
    assert_eq!(strokes_of(0.5996, 0.8), Strokes::Columns { median: 0.5996 });
    assert_eq!(strokes_of(0.599, 0.8), Strokes::Run);
    assert_eq!(strokes_of(0.601, 0.8), Strokes::Columns { median: 0.601 });
    assert_eq!(strokes_of(0.97, 1.3), Strokes::Run);
    assert_eq!(strokes_of(0.975, 1.3), Strokes::Columns { median: 0.975 });
}

#[test]
fn diag_sc_w1133_the_heights_a_thin_text_sews_columns_from() {
    assert_eq!(heights(6.0, 0.45, 0.8), [8.0, 10.7]);
    assert_eq!(heights(7.0, 0.37, 0.8), [11.4, 15.2]);
    assert_eq!(heights(5.0, 0.5, 1.2), [9.0, 12.0]);
    let said = thin(&ElementId::new("glyph-3").unwrap(), "fjord", (0.37, 0.8), Some(7.0));
    assert_eq!(
        said.to_string(),
        "warning SC-W1133: The text `fjord` sews its strokes as rows: its median stroke is 0.37 mm wide, narrower than 0.6 mm, three \
         quarters of the narrowest lettering column. Set 11.4 mm tall or taller, it sews satin columns, and at 15.2 mm its median \
         stroke is 0.8 mm wide."
    );
    assert_eq!(said.fix, Some(Fix::Hint("Set the text taller, or choose a bolder font, for satin letters.".to_string())));
    assert_eq!(said.element.as_ref().map(ElementId::as_str), Some("glyph-3"));
    let unknown = thin(&ElementId::new("glyph-3").unwrap(), "Elk", (0.37, 0.8), None);
    assert!(unknown.message.ends_with("narrowest lettering column. Set 1.7 times as large, it sews satin columns."), "{}", unknown.message);
}

#[test]
fn diag_sc_w1134_strokes_drawn_nearer_than_the_narrowest() {
    let id = ElementId::new("glyph-7").unwrap();
    assert_eq!(crowded(&id, &[], 0.8, false), None);
    let one = crowded(&id, &[(0.62, p(3.5, 7.25))], 0.8, false).unwrap();
    assert_eq!(
        one.to_string(),
        "warning SC-W1134: Strokes of the glyph `glyph-7` are drawn nearer than the narrowest lettering column, 0.8 mm, in 1 place \
         0.62 mm apart: no pull compensation is sewn between them, and they may sew into each other."
    );
    assert_eq!(one.at, Some(p(3.5, 7.25)));
    let two = crowded(&id, &[(0.71, p(1.5, 2.5)), (0.43, p(4.25, 6.5)), (0.66, p(9.0, 1.0))], 0.8, false).unwrap();
    assert!(two.message.contains("in 3 places, the nearest 0.43 mm apart"), "{}", two.message);
    assert_eq!(two.at, Some(p(4.25, 6.5)));
}

#[test]
fn diag_sc_w1134_strokes_sewn_as_rows_say_how_far_the_rows_reach() {
    // Sewn as rows (`REQ-AUTO-228`) a glyph's strokes reach 0.2 mm past each edge: the warning says so, and not
    // that no pull compensation is sewn.
    let id = ElementId::new("glyph-7").unwrap();
    let rows = crowded(&id, &[(0.62, p(3.5, 7.25))], 0.8, true).unwrap();
    assert!(
        rows.message.ends_with("0.62 mm apart: sewn as rows, their rows reach 0.2 mm past each edge, and they may sew into each other."),
        "{}",
        rows.message
    );
}

#[test]
fn pieces_are_measured_apart_and_across() {
    let one = [(p(1.5, 2.5), p(4.5, 2.5))];
    // A segment below it, its nearest point the end of the other.
    let (gap, at) = nearest(&one, &[(p(5.5, 3.5), p(7.5, 6.5))], &mut Budget::DEFAULT.meter()).unwrap();
    assert!((gap - 2.0_f64.sqrt()).abs() < 1e-12 && at == p(4.5, 2.5), "{gap} {at:?}");
    // Its nearest point an end of its own.
    let (gap, at) = nearest(&one, &[(p(3.0, 3.25), p(3.0, 5.0))], &mut Budget::DEFAULT.meter()).unwrap();
    assert!((gap - 0.75).abs() < 1e-12 && at == p(3.0, 3.25), "{gap} {at:?}");
    // Crossing: 0.
    let (gap, _) = nearest(&one, &[(p(3.0, 1.75), p(3.5, 3.0))], &mut Budget::DEFAULT.meter()).unwrap();
    assert_eq!(gap, 0.0);
    // Out of work.
    assert!(nearest(&one, &one, &mut Budget { max_work: 0, ..Budget::DEFAULT }.meter()).is_err());
    // Of 2 pieces as near, the first.
    let (gap, at) = nearest(&one, &[(p(2.0, 3.5), p(3.0, 3.5)), (p(2.0, 1.5), p(3.0, 1.5))], &mut Budget::DEFAULT.meter()).unwrap();
    assert!(gap == 1.0 && at == p(2.0, 3.5), "{gap} {at:?}");
    assert!(crossing((p(1.0, 1.0), p(3.0, 3.0)), (p(1.0, 3.0), p(3.0, 1.0))));
    assert!(!crossing((p(1.0, 1.0), p(3.0, 3.0)), (p(1.0, 3.0), p(1.5, 2.75))));
    assert!(!crossing((p(1.0, 1.0), p(3.0, 3.0)), (p(2.0, 2.0), p(3.0, 1.0))));
    // A segment that ends on the other, from either side, doesn't cross it.
    assert!(!crossing((p(1.0, 1.0), p(3.0, 3.0)), (p(3.0, 1.0), p(2.0, 2.0))));
    assert!(!crossing((p(3.0, 1.0), p(2.0, 2.0)), (p(1.0, 1.0), p(3.0, 3.0))));
    assert_eq!(boxed(&[(p(1.5, -2.5), p(4.25, 3.0)), (p(-0.5, 1.0), p(2.0, 7.5))]), [-0.5, 4.25, -2.5, 7.5]);
    assert_eq!(apart(&[1.0, 2.0, 3.0, 5.0], &[5.0, 6.0, 9.0, 9.5]), 5.0);
    assert_eq!(apart(&[5.0, 6.0, 9.0, 9.5], &[1.0, 2.0, 3.0, 5.0]), 5.0);
    assert_eq!(apart(&[1.0, 4.0, 3.0, 5.0], &[2.0, 6.0, 4.0, 9.0]), 0.0);
    assert_eq!(apart(&[1.0, 2.0, 3.0, 5.0], &[1.5, 6.0, 7.0, 9.0]), 2.0);
}

#[test]
fn a_counter_is_as_wide_as_the_widest_circle_inside_it() {
    // A hole 1.2 by 3, running the other way round from an outline.
    let hole = [p(2.5, 3.5), p(3.7, 3.5), p(3.7, 6.5), p(2.5, 6.5)];
    let width = across(&hole, &mut Budget::DEFAULT.meter()).unwrap();
    assert!((width - 1.2).abs() <= 0.02, "{width}");
    let width = across(&hole.iter().rev().copied().collect::<Vec<_>>(), &mut Budget::DEFAULT.meter()).unwrap();
    assert!((width - 1.2).abs() <= 0.02, "{width}");
    assert!(across(&hole, &mut Budget { max_work: 3, ..Budget::DEFAULT }.meter()).is_err());
}

#[test]
fn req_font_060_a_text_starts_at_its_first_glyph_and_where_glyphs_without_a_place_begin_or_end() {
    use crate::design::{Frame, Lettered};
    use std::sync::Arc;
    let at = |place: Option<usize>| {
        let frame = Frame::at(p(4.5, 7.5), Arc::new(crate::design::Path { subpaths: Vec::new() }));
        let frame = match place {
            Some(place) => frame.with_text(place, 6.5),
            None => frame,
        };
        element(Some(Lettered::Glyph(frame)))
    };
    let glyphs: Vec<Element> = [Some(3), Some(4), Some(0), Some(1), Some(2), None, None, Some(0), Some(5), None].into_iter().map(at).collect();
    let refs: Vec<&Element> = glyphs.iter().collect();
    assert_eq!(texts_of(&refs), [0..2, 2..5, 5..7, 7..9, 9..10]);
    assert_eq!(texts_of(&[]), Vec::<std::ops::Range<usize>>::new());
    // A shape that no font file's glyph is has no place in a text, as a glyph without one.
    let (plain, set, first) = (element(None), element(Some(Lettered::Set)), at(Some(0)));
    assert_eq!(texts_of(&[&plain, &set, &first]), [0..2, 2..3]);
}

#[test]
fn diag_sc_w1134_a_text_names_each_crowded_letter_once() {
    let first = element(None);
    let said = |names: &[&str]| crowded_text(&first, names, Some(p(3.5, 2.5))).map(|d| d.message);
    assert_eq!(said(&[]), None);
    let start = "Strokes of ";
    let rest = " of this text are drawn nearer than the narrowest lettering column, 0.8 mm: no pull compensation is sewn between them, and they may sew into each other.";
    assert_eq!(said(&["e"]), Some(format!("{start}the letter `e`{rest}")));
    assert_eq!(said(&["e", "a", "e"]), Some(format!("{start}the letters `e` and `a`{rest}")));
    assert_eq!(said(&["e", "a", "s", "a"]), Some(format!("{start}the letters `e`, `a` and `s`{rest}")));
    assert_eq!(crowded_text(&first, &["e"], Some(p(3.5, 2.5))).and_then(|d| d.at), Some(p(3.5, 2.5)));
}

#[test]
fn req_font_060_a_thin_text_is_named_by_its_first_12_glyphs() {
    let names = ["C", "a", "m", "p", "E", "l", "k", "f", "j", "o", "r", "d", "c"];
    assert_eq!(shown(&names), "CampElkfjord…");
    assert_eq!(shown(names.get(..12).unwrap()), "CampElkfjord");
}

/// An automatic fill with no outline, marked `lettered`, with the default settings.
fn element(lettered: Option<crate::design::Lettered>) -> crate::design::Element {
    use crate::design::{Element, FillRule, Hints, Path, Shape};
    Element {
        id: ElementId::new("glyph-7").unwrap(),
        name: None,
        shape: Shape::Fill { path: Path { subpaths: Vec::new() }, rule: FillRule::NonZero, gradient: None },
        thread: stitchcraft_plan::Thread::new(stitchcraft_plan::Rgb::new(0, 0, 0)),
        // The rules of glyphs' columns, as a text sews them with its narrow parts not as rows (`REQ-AUTO-226`).
        params: [(crate::auto::NARROW_ROWS, "false")].into_iter().collect(),
        automatic: true,
        lettered,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

#[test]
fn req_font_060_a_hairline_is_under_a_third_of_its_texts_median_stroke() {
    // A third of 1.5 mm is 0.5 mm, to the micrometre.
    assert!(hairline(0.4994, 1.5));
    assert!(hairline(0.499, 1.5));
    assert!(!hairline(0.5, 1.5));
    assert!(!hairline(0.4996, 1.5));
    assert!(!hairline(0.501, 1.5));
    // A third of 2.7 mm is 0.9 mm.
    assert!(hairline(0.899, 2.7));
    assert!(!hairline(0.9, 2.7));
    assert!(!hairline(0.95, 2.7));
}

#[test]
fn req_font_060_a_hairline_is_not_widened() {
    let rules = pulling("0.4");
    let text = Lettering { narrowest: mm(0.8), strokes: Some(Strokes::Columns { median: 1.5 }) };
    // 0.45 mm, a hairline of a 1.5 mm median: its own 0.1 mm on each side.
    assert_eq!(column(&ParamSet::new(), mm(0.45), &rules, &text, ([false; 2], [None; 2])).pull, [0.1, 0.1]);
    // 0.53 mm, over a third of it: widened to 0.8 mm.
    assert_eq!(column(&ParamSet::new(), mm(0.53), &rules, &text, ([false; 2], [None; 2])).pull, [0.135, 0.135]);
    // A text that runs, or a glyph outside a text, widens it.
    for strokes in [Some(Strokes::Run), None] {
        let other = Lettering { strokes, ..text };
        assert_eq!(column(&ParamSet::new(), mm(0.45), &rules, &other, ([false; 2], [None; 2])).pull, [0.175, 0.175]);
    }
    // Not widened, a side keeps its own compensation, and its room still cuts it back.
    assert_eq!(sides(0.53, 0.1, (0.8, false), [false; 2], [None; 2]), [0.1, 0.1]);
    assert_eq!(sides(0.53, 0.1, (0.8, false), [false; 2], [Some(0.93), None]), [0.065, 0.1]);
}

#[test]
fn req_font_062_a_glyph_digitized_as_a_shape_is_held_to_no_rule_of_lettering() {
    use crate::design::{Frame, Lettered};
    let rules = pulling("0.4");
    let frame = Frame::at(p(3.5, 20.5), std::sync::Arc::new(crate::design::Path { subpaths: Vec::new() }));
    let with = |strokes| Some(Lettered::Glyph(frame.clone().with_strokes(strokes)));
    assert_eq!(of(&element(with(Strokes::Shape)), &rules), None);
    assert_eq!(of(&element(with(Strokes::Run)), &rules), Some(Lettering { narrowest: mm(0.8), strokes: Some(Strokes::Run) }));
    assert_eq!(of(&element(Some(Lettered::Glyph(frame))), &rules), Some(Lettering { narrowest: mm(0.8), strokes: None }));
    assert_eq!(of(&element(None), &rules), None);
}

#[test]
fn req_font_063_a_glyph_is_not_filled_for_uneven_width_but_as_any_shape() {
    use crate::design::{Frame, Lettered};
    let on = AutoParams::from_set(&ParamSet::default()).unwrap().params;
    let off = AutoParams { auto_fill_uneven: false, ..on };
    let frame = Frame::at(p(1.5, 2.5), std::sync::Arc::new(crate::design::Path { subpaths: Vec::new() }));
    let glyph = |strokes: Option<Strokes>| {
        let frame = match strokes {
            Some(strokes) => frame.clone().with_strokes(strokes),
            None => frame.clone(),
        };
        element(Some(Lettered::Glyph(frame)))
    };
    let held = |element: crate::design::Element, rules: &AutoParams| crate::auto::held(&element, rules.clone()).auto_fill_uneven;
    // A shape that is no glyph keeps its own setting; a glyph is never filled for uneven width ...
    assert_eq!([held(element(None), &on), held(element(None), &off)], [true, false]);
    let measured = [None, Some(Strokes::Columns { median: 1.3 }), Some(Strokes::Run)];
    assert_eq!(measured.map(|strokes| held(glyph(strokes), &on)), [false; 3]);
    // ... but where it is digitized as any shape is, by its own setting.
    assert_eq!([held(glyph(Some(Strokes::Shape)), &on), held(glyph(Some(Strokes::Shape)), &off)], [true, false]);
    // A shape that is no glyph keeps every setting; a glyph changes 4.
    assert_eq!(crate::auto::held(&element(None), on.clone()), on);
    let glyph_rules = AutoParams { auto_min_area_mm2: 0.0, auto_ignore_background: false, auto_fill_uneven: false, auto_satin_frames: false, ..on };
    assert_eq!(crate::auto::held(&glyph(None), on), glyph_rules);
}

/// A rail up x = `x` from y 0.5 to 9.5.
fn rail(x: f64) -> crate::design::Subpath {
    crate::design::Subpath { start: p(x, 0.5), segments: vec![crate::design::Segment::Line(p(x, 9.5))], closed: false }
}

/// A satin column whose rails run up x = `left` and x = `right` from y 0.5 to 9.5.
fn satin(left: f64, right: f64) -> super::super::columns::Sewn {
    drawn(vec![rail(left), rail(right)], right - left)
}

/// A satin column `width` wide whose path draws `lines`.
fn drawn(lines: Vec<crate::design::Subpath>, width: f64) -> super::super::columns::Sewn {
    super::super::columns::Sewn::Satin {
        path: Path { subpaths: lines },
        width: mm(width),
        push: [0.0; 2],
        even: true,
        holes: [false; 2],
        thread: super::super::glyphs::least::Crowding::default(),
        closed: false,
    }
}

/// A part sewn as the columns `sewn`, with the holes `holes`.
fn along(sewn: Vec<super::super::columns::Sewn>, holes: Vec<Vec<Point>>) -> Along {
    Along::Columns(super::super::columns::Columns { part: Polygon { outline: Vec::new(), holes }, sewn, wide: false, whole: false })
}

/// A filled part, a box from x `left` to `right` and y 0.5 to 9.5, its outline from its foot's right end.
fn filled(left: f64, right: f64) -> Polygon {
    Polygon { outline: vec![p(right, 0.5), p(left, 0.5), p(left, 9.5), p(right, 9.5)], holes: Vec::new() }
}

fn rooms_of(sorted: &Parts, narrowest: f64) -> Rooms {
    rooms(sorted, narrowest, &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn req_font_061_a_column_s_side_has_the_fabric_to_the_nearest_stroke_beside_it() {
    // Columns A from x 1 to 2 and B from 2.25 to 3.25 of one part, and C from -0.125 to 0.875 of another. A and
    // B lie 0.25 mm apart, more than a quarter of the narrowest column apart, which the columns of one part
    // meet within: they don't meet. A and C lie 0.125 mm apart, and columns of 2 parts meet only where they
    // touch. Each side has the fabric to the nearest stroke beside it, and each pair nearer than the narrowest
    // is told once, at the first column's point nearest the other.
    let sorted = Parts {
        along: vec![along(vec![satin(1.0, 2.0), satin(2.25, 3.25)], Vec::new()), along(vec![satin(-0.125, 0.875)], Vec::new())],
        ..Parts::default()
    };
    let found = rooms_of(&sorted, 0.8);
    assert_eq!(found.beside, [[Some(0.125), Some(0.25)], [Some(0.25), Some(1.25)], [Some(1.125), Some(0.125)]]);
    assert_eq!(found.near, [(0.25, p(2.0, 0.5)), (0.125, p(1.0, 0.5))]);
    // Its work: a unit for each pair of pieces measured, 2 by 2 between 2 columns and 1 by 2 from a rail, for
    // each of the 3 columns and the 2 others beside it.
    assert!(rooms(&sorted, 0.8, &mut Budget { max_work: 47, ..Budget::DEFAULT }.meter()).is_err());
    assert_eq!(rooms(&sorted, 0.8, &mut Budget { max_work: 48, ..Budget::DEFAULT }.meter()).unwrap(), found);
}

#[test]
fn req_font_061_a_stroke_three_narrowest_columns_away_or_farther_leaves_a_side_whole() {
    // A filled part 3 mm from a column, 3.75 narrowest columns of 0.8 mm: nothing beside it.
    let far = Parts { along: vec![along(vec![satin(1.0, 2.0)], Vec::new())], filled: vec![filled(5.0, 6.0)], ..Parts::default() };
    assert_eq!(rooms_of(&far, 0.8), Rooms { beside: vec![[None; 2]], near: Vec::new() });
    // A filled part 0.5 mm from it: the fabric beside each side, and the place where they lie nearer than the
    // narrowest column, but not as near as the narrowest itself.
    let near = Parts { filled: vec![filled(-0.5, 0.5)], ..far };
    assert_eq!(rooms_of(&near, 0.8), Rooms { beside: vec![[Some(0.5), Some(1.5)]], near: vec![(0.5, p(1.0, 0.5))] });
    assert_eq!(rooms_of(&near, 0.5), Rooms { beside: vec![[Some(0.5), Some(1.5)]], near: Vec::new() });
    // A column whose path draws one line has no rails to keep fabric beside.
    let line = drawn(vec![rail(1.0)], 1.0);
    let lone = Parts { along: vec![along(vec![line], Vec::new())], filled: vec![filled(-0.5, 0.5)], ..Parts::default() };
    assert_eq!(rooms_of(&lone, 0.8), Rooms { beside: vec![[None; 2]], near: Vec::new() });
}

#[test]
fn req_font_061_a_rail_along_a_counter_has_the_counter_s_width_beside_it() {
    // A column from x 1.5 to 2.5 whose right rail runs along a counter about 1.2 mm wide, from x 2.5 to 3.7.
    let hole = vec![p(2.5, 3.5), p(3.7, 3.5), p(3.7, 6.5), p(2.5, 6.5)];
    let width = across(&hole, &mut Budget::DEFAULT.meter()).unwrap();
    let sorted = Parts { along: vec![along(vec![satin(1.5, 2.5)], vec![hole])], ..Parts::default() };
    // Narrower than the narrowest column: told at the counter's first point.
    assert_eq!(rooms_of(&sorted, 1.5), Rooms { beside: vec![[None, Some(width)]], near: vec![(width, p(2.5, 3.5))] });
    // As wide as the narrowest column: not told.
    assert_eq!(rooms_of(&sorted, width), Rooms { beside: vec![[None, Some(width)]], near: Vec::new() });
    // As wide as 3 narrowest columns: the rail keeps its whole compensation.
    let third = width / 3.0;
    assert_eq!(Rooms::FAR * third, width);
    assert_eq!(rooms_of(&sorted, third), Rooms { beside: vec![[None; 2]], near: Vec::new() });
}

#[test]
fn req_font_060_a_text_not_measured_for_want_of_work_is_left_to_the_rules() {
    use crate::design::{Frame, Lettered, Segment, Subpath};
    let bar = [p(2.5, 3.5), p(3.7, 3.5), p(3.7, 9.5), p(2.5, 9.5)];
    let path = Path { subpaths: vec![Subpath { start: bar[0], segments: bar[1..].iter().map(|&q| Segment::Line(q)).collect(), closed: true }] };
    let frame = Frame::at(p(4.5, 7.5), std::sync::Arc::new(path.clone())).with_text(0, 6.5);
    let glyph = Element {
        shape: crate::design::Shape::Fill { path, rule: crate::design::FillRule::NonZero, gradient: None },
        ..element(Some(Lettered::Glyph(frame)))
    };
    let one = [Glyph { element: &glyph, local: &glyph, key: "bar" }];
    let (strokes, said) = texts(&one, &Budget::DEFAULT);
    assert!(matches!(strokes.as_slice(), [Some(Strokes::Columns { .. })]), "{strokes:?} {said:?}");
    let short = Budget { max_work: 0, ..Budget::DEFAULT };
    let (strokes, said) = texts(&one, &short);
    assert_eq!(strokes, [None]);
    assert_eq!(said, [Exhausted::Work.diagnostic(&short, Some(glyph.id.clone()))]);
}
