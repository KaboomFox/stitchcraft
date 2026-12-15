// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use super::*;
use crate::lettering::{Align, Trim};
use stitchcraft_core::Budget;
use stitchcraft_engine::plan;
use stitchcraft_outlines::Instance;
use stitchcraft_plan::StitchKind;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_testkit::fonts;

fn letters() -> Font {
    Font::open(fonts::letters(), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap()
}

fn set_in(text: &str, height: f64, how: &Lettering) -> Set {
    set(&letters(), "letters", text, height, how, &Budget::DEFAULT).unwrap()
}

/// The box of each element's path: its least and most x.
fn xs(element: &Element) -> (f64, f64) {
    let Shape::Fill { path, .. } = &element.shape else { panic!("{element:?}") };
    let xs: Vec<f64> = path.points().map(|p| p.x()).collect();
    (xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// A spot of a glyph shaped at `(x, y)` font units with one contour from `start`, its pen moved `spaced` mm along
/// a line whose baseline is at `baseline` mm.
fn spot((x, y): (i32, i32), start: (f32, f32), spaced: f64, baseline: f64) -> Spot {
    let contour = stitchcraft_outlines::Contour {
        start: stitchcraft_outlines::FontPoint { x: start.0, y: start.1 },
        segments: vec![Drawn::Line(stitchcraft_outlines::FontPoint { x: 10.0, y: 10.0 })],
    };
    let shaped = stitchcraft_outlines::Placed {
        glyph: 1,
        cluster: 0,
        x,
        y,
        advance: 0,
        outline: Some(stitchcraft_outlines::Outline { contours: vec![contour] }),
    };
    Spot { shaped, text: "x".to_string(), line: 0, word: 0, spaced, left: 0.0, width: 0.0, baseline }
}

#[test]
fn req_font_047_a_glyph_is_placed_from_its_pen_point_and_its_outline_drawn_from_it() {
    // A mark shaped 100 units right and 50 up, on a line 30 mm down, spaced 2 mm: its pen point.
    let marked = spot((100, 50), (0.0, 0.0), 2.0, 30.0);
    assert_eq!(pen(&marked, 0.01).unwrap(), Point::new(3.0, 29.5).unwrap());
    // A point at minus zero in the font is at plus zero in the frame, as in a glyph alone at the origin.
    let path = outline(&spot((0, 0), (-0.0, -0.0), 0.0, 0.0), 0.01, &mut Budget::DEFAULT.meter()).unwrap().unwrap();
    let start = path.subpaths[0].start;
    assert_eq!((start.x().to_bits(), start.y().to_bits()), (0.0f64.to_bits(), 0.0f64.to_bits()));
}

#[test]
fn req_font_047_a_glyph_carries_its_outline_in_its_frame() {
    // Letters a third of a millimetre apart: each H stands where no grid would put it.
    let how = Lettering { letter_spacing: 1.0 / 3.0, ..Lettering::default() };
    let set = set_in("HvH\nH", 7.0, &how);
    let frames: Vec<&Frame> = set
        .design
        .elements()
        .iter()
        .map(|e| match &e.lettered {
            Some(Lettered::Glyph(frame)) => frame,
            other => panic!("{other:?}"),
        })
        .collect();
    let (first, second, third) = (frames[0], frames[2], frames[3]);
    // The instances of a glyph share one outline, the one lettering made in the frame, a plus zero at its pen point.
    assert!(Arc::ptr_eq(first.outline(), second.outline()) && Arc::ptr_eq(first.outline(), third.outline()));
    assert!(!Arc::ptr_eq(first.outline(), frames[1].outline()));
    let start = first.outline().subpaths[0].start;
    assert_eq!((start.x().to_bits(), start.y().to_bits()), (0.0f64.to_bits(), 0.0f64.to_bits()));
    // H's top is 7 mm up, y down in the frame as in the design.
    assert!(first.outline().points().any(|p| (p.y() + 7.0).abs() < 1e-9));
    // Each glyph's outline in the design is placed from the outline its frame carries.
    for (element, frame) in set.design.elements().iter().zip(&frames) {
        let placed: Vec<Point> = frame.outline().points().map(|p| frame.place(p)).collect();
        assert_eq!(element.shape.path().points().collect::<Vec<_>>(), placed);
    }
    assert_eq!((second.origin().y(), third.origin().x()), (first.origin().y(), first.origin().x()));
    assert!(second.origin().x() > first.origin().x() && third.origin().y() > first.origin().y());
    // Each frame carries its glyph's advance before kerning, scaled as its outline is: v 520 units and H
    // 640, at 7 mm for capitals 700 units tall.
    for (frame, units) in [(first, 640.0), (frames[1], 520.0), (third, 640.0)] {
        let advance = frame.advance().unwrap();
        assert!((advance - units * 0.01).abs() < 1e-9, "{advance}");
    }
}

#[test]
fn req_font_039_each_glyph_is_an_automatic_element_at_the_capitals_height() {
    // Capitals 700 units tall set 7 mm tall: a unit is 0.01 mm.
    let set = set_in("vi H", 7.0, &Lettering::default());
    let elements = set.design.elements();
    let names: Vec<&str> = elements.iter().map(|e| e.name.as_deref().unwrap()).collect();
    assert_eq!(names, ["v", "i", "H"]);
    assert!(elements.iter().all(|e| e.automatic && matches!(e.lettered, Some(Lettered::Glyph(_))) && e.thread == THREAD));
    assert!(elements.iter().all(|e| matches!(e.shape, Shape::Fill { rule: FillRule::NonZero, .. })));
    // v from 0, i at v's advance 520, and H after the space at 1000: the built font's side bearings are 0,
    // and a glyph's outline starts at its origin.
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(
        near(xs(&elements[0]).0, 0.0) && near(xs(&elements[1]).0, 5.2) && near(xs(&elements[2]).0, 10.0),
        "{:?}",
        elements.iter().map(xs).collect::<Vec<_>>()
    );
    // The capitals' height: H's top 7 mm above its baseline, y down.
    let Shape::Fill { path, .. } = &elements[2].shape else { panic!() };
    assert!(near(path.points().map(|p| p.y()).fold(f64::INFINITY, f64::min), -7.0));
    assert_eq!(set.glyphs.iter().map(|g| (g.line, g.word)).collect::<Vec<_>>(), [(0, 0), (0, 0), (0, 1)]);
    assert!(near(set.glyphs[2].left, 10.0) && near(set.glyphs[2].width, 5.6));
}

#[test]
fn req_font_039_spacing_lines_and_alignment_are_lettering_s() {
    let how = Lettering { letter_spacing: 1.0, word_spacing: 2.0, line_height: 3.0, ..Lettering::default() };
    let set = set_in("vi H\nH", 7.0, &how);
    let elements = set.design.elements();
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    // v starts the line. i is a letter after v: 1 mm. H is a word after: 1 mm of i's and 2 mm of the word's.
    let placed: Vec<f64> = elements.iter().map(|element| xs(element).0).collect();
    assert!(near(placed[0], 0.0) && near(placed[1], 6.2) && near(placed[2], 13.0), "{placed:?}");
    // Each glyph's box is where its outline lies.
    for (glyph, element) in set.glyphs.iter().zip(elements) {
        let (low, high) = xs(element);
        assert!(near(glyph.left, low) && near(glyph.width, high - low), "{glyph:?} {low} {high}");
    }
    // The second line lies the font's line spacing, 1000 units, plus the line height below the first.
    assert!(near(set.glyphs[3].baseline, 13.0));
    // Centred, each line moves left by half its width.
    let centred = set_in("H", 7.0, &Lettering { align: Align::Centre, ..Lettering::default() });
    assert!(near(xs(&centred.design.elements()[0]).0, -2.8));
    // A line of 2 glyphs moves once: v and i span 6.1 mm.
    let centred = set_in("vi", 7.0, &Lettering { align: Align::Centre, ..Lettering::default() });
    assert!(near(xs(&centred.design.elements()[0]).0, -3.05), "{:?}", centred.design.elements().iter().map(xs).collect::<Vec<_>>());
    // Spread by letter spacing, a line of one word reaches the widest line's width, 12 mm: i moves 5.9 mm.
    let spread = set_in("vi\nHH", 7.0, &Lettering { align: Align::LetterSpacing, ..Lettering::default() });
    let lefts: Vec<f64> = spread.design.elements().iter().map(|element| xs(element).0).collect();
    assert!(near(lefts[0], 0.0) && near(lefts[1], 11.1), "{lefts:?}");
    assert!(spread.glyphs.iter().zip(&lefts).all(|(glyph, left)| near(glyph.left, *left)), "{:?}", spread.glyphs);
    // A character the font lacks has no box: the line spans from v, and i is still the second glyph spread.
    let left = |text: &str, align: Align| -> Vec<f64> {
        set_in(text, 7.0, &Lettering { align, ..Lettering::default() }).design.elements().iter().map(|element| xs(element).0).collect()
    };
    let (at_left, centred) = (left("xv", Align::Left), left("xv", Align::Centre));
    assert!(near(centred[0], at_left[0] - 2.6), "{at_left:?} {centred:?}");
    let spread = left("vxi\nHH", Align::LetterSpacing);
    assert!(near(spread[1], 11.1), "{spread:?}");
    // In a block, the second word of a line ends where the widest line does, 24.8 mm along.
    let block = left("v i\nHHHH", Align::Block);
    assert!(near(block[1], 24.8 - 0.9), "{block:?}");
}

#[test]
fn req_font_039_trims_follow_m14_2_s_choice() {
    let set = set_in("vi H", 7.0, &Lettering { trim: Trim::Word, ..Lettering::default() });
    let trimmed: Vec<bool> = set.design.elements().iter().map(|e| e.params.get("trim_after") == Some("true")).collect();
    assert_eq!(trimmed, [false, true, false]);
}

/// The letters font with its H `top` units tall, or without an H when `top` is `None`, whose `OS/2` states
/// capitals `stated` units tall, or that has no `OS/2`.
fn stating(top: Option<i16>, stated: Option<u16>) -> Font {
    let mut glyphs = fonts::letter_glyphs();
    glyphs.retain(|g| g.ch != Some('H') || top.is_some());
    for glyph in glyphs.iter_mut().filter(|g| g.ch == Some('H')) {
        for point in &mut glyph.contours[0] {
            if point.1 == 700 {
                point.1 = top.unwrap();
            }
        }
    }
    Font::open(fonts::stating(&glyphs, &[], stated), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap()
}

/// How tall the first glyph of `set` stands, in millimetres, and what setting it said.
fn tall(set: &Set) -> (f64, Vec<String>) {
    let ys: Vec<f64> = set.design.elements()[0].shape.path().points().map(|p| p.y()).collect();
    let height = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max) - ys.iter().copied().fold(f64::INFINITY, f64::min);
    (height, set.warnings.iter().filter(|w| w.code == Code::CapitalsHeightMeasured).map(|w| w.message.clone()).collect())
}

fn set_h(font: &Font, height: f64) -> Set {
    set(font, "built", "H", height, &Lettering::default(), &Budget::DEFAULT).unwrap()
}

#[test]
fn diag_sc_w1132_a_stated_height_far_from_the_measure_is_set_aside() {
    // A font that states capitals 312 units tall, where its H stands 694: asked 8 mm tall, the H is 8 mm tall,
    // where the stated height would have made it 17.8 mm.
    let (height, said) = tall(&set_h(&stating(Some(694), Some(312)), 8.0));
    assert!((height - 8.0).abs() < 0.05, "{height}");
    assert_eq!(
        said,
        ["The font `built` states its capitals 312 units tall, and its flat-topped capitals stand 694 units tall: the text \
          is set by their median, 694 units, its capitals 8 mm tall, where the stated height would have made them 17.8 mm tall."]
    );
    // A font that states none is set by its measure, and said so.
    let (height, said) = tall(&set_h(&stating(Some(700), None), 7.0));
    assert!((height - 7.0).abs() < 1e-9, "{height}");
    assert_eq!(
        said,
        ["The font `built` states no capitals' height, and its flat-topped capitals stand 700 units tall: the text is set \
          by their median, 700 units, its capitals 7 mm tall."]
    );
}

#[test]
fn req_font_057_a_stated_height_within_5_percent_of_the_measure_is_kept() {
    // H stands 700 units tall. A height stated 35 units off it, 5 %, is kept, and one 36 off is set aside.
    for (stated, kept) in [(735, true), (665, true), (736, false), (664, false), (700, true)] {
        let (height, said) = tall(&set_h(&stating(Some(700), Some(stated)), 8.0));
        let expected = if kept { 8.0 * 700.0 / f64::from(stated) } else { 8.0 };
        assert!((height - expected).abs() < 1e-9, "{stated}: {height}");
        assert_eq!(said.is_empty(), kept, "{stated}: {said:?}");
    }
    // A font stating its own height sews as before: the letters font's text is the same design.
    let built = set(&stating(Some(700), Some(700)), "letters", "vi H", 7.0, &Lettering::default(), &Budget::DEFAULT).unwrap();
    assert_eq!(built.design, set_in("vi H", 7.0, &Lettering::default()).design);
}

#[test]
fn req_font_057_a_stated_height_within_5_percent_of_the_capitals_range_is_kept() {
    // H, I, E and X stand 660, 690, 700 and 730 units tall, their median 695. A height from 5 % under the lowest,
    // 627, to 5 % over the highest, 766.5, is kept, and one outside it is set aside for the median.
    let mut glyphs = fonts::letter_glyphs();
    glyphs.retain(|g| g.ch != Some('H'));
    glyphs.extend([('H', 660), ('I', 690), ('E', 700), ('X', 730)].map(|(ch, top)| fonts::capital(ch, top)));
    for (stated, kept) in [(750, true), (630, true), (770, false), (620, false)] {
        let font = Font::open(fonts::stating(&glyphs, &[], Some(stated)), 0, &Instance::Regular, &mut Budget::DEFAULT.meter()).unwrap();
        let (height, said) = tall(&set_h(&font, 8.0));
        let expected = 8.0 * 660.0 / if kept { f64::from(stated) } else { 695.0 };
        assert!((height - expected).abs() < 1e-9, "{stated}: {height}");
        assert_eq!(said.is_empty(), kept, "{stated}: {said:?}");
        if !kept {
            assert!(said[0].contains("stand 660 to 730 units tall: the text is set by their median, 695 units"), "{said:?}");
        }
    }
}

#[test]
fn req_font_057_measuring_is_charged_to_the_budget() {
    let tight = Budget { max_work: 3, ..Budget::DEFAULT };
    let refused = set(&stating(Some(700), Some(700)), "built", "H", 7.0, &Lettering::default(), &tight).unwrap_err();
    assert_eq!(refused.code, Code::BudgetExhausted);
}

#[test]
fn diag_sc_e1126_a_font_without_a_capitals_height_is_refused() {
    // No stated height, and none of H, I, E and X to measure one on.
    let font = stating(None, None);
    let refused = set(&font, "bare", "v", 7.0, &Lettering::default(), &Budget::DEFAULT).unwrap_err();
    assert_eq!(refused.code, Code::FontWithoutCapitalsHeight);
    assert!(refused.message.contains("`bare`"), "{refused}");
    // With a stated height, the same font sets.
    assert!(set(&stating(None, Some(700)), "bare", "v", 7.0, &Lettering::default(), &Budget::DEFAULT).is_ok());
}

#[test]
fn req_font_039_nothing_to_set_and_no_height_are_refused() {
    let font = letters();
    for (text, height) in [("   ", 7.0), ("H", 0.0), ("H", f64::NAN)] {
        let refused = set(&font, "letters", text, height, &Lettering::default(), &Budget::DEFAULT).unwrap_err();
        assert_eq!(refused.code, Code::LetteringUnset, "{text:?} {height}");
    }
    let tight = Budget { max_work: 5, ..Budget::DEFAULT };
    assert_eq!(set(&font, "letters", "vi H", 7.0, &Lettering::default(), &tight).unwrap_err().code, Code::BudgetExhausted);
}

/// `text` set `height` mm tall and planned for the reference machine.
/// `text` set at `height` and planned, its glyphs' narrow parts sewn as columns and lines, as the rules of lettering
/// choose (`auto_narrow_rows` off, `REQ-AUTO-226`).
fn planned(text: &str, height: f64) -> stitchcraft_engine::PlanOutcome {
    let columns = [("auto_narrow_rows".to_string(), "false".to_string())];
    plan(&set_in(text, height, &Lettering::default()).design.automatic_with(&columns), REFERENCE, &Budget::DEFAULT)
}

fn said(outcome: &stitchcraft_engine::PlanOutcome, code: Code) -> usize {
    outcome.diagnostics.iter().filter(|d| d.code == code).count()
}

#[test]
fn req_font_040_an_i_dot_under_1_mm2_sews_and_no_glyph_is_the_background() {
    // At capitals 7.5 mm tall the dot is 0.96 mm square, 0.92 mm²: a speck for any other shape.
    let outcome = planned("i", 7.5);
    assert_eq!(said(&outcome, Code::AutoSpeck), 0, "{:?}", outcome.diagnostics);
    assert_eq!(said(&outcome, Code::AutoBackground), 0);
    // The stem is 7.5 * 500 / 700 = 5.4 mm tall, and the dot starts 6.4 mm above the baseline: stitches reach it.
    let plan = outcome.plan.unwrap();
    let ys: Vec<f64> = plan.blocks.iter().flat_map(|b| &b.stitches).filter(|s| s.kind == StitchKind::Normal).map(|s| s.at.y()).collect();
    let spans = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max) - ys.iter().copied().fold(f64::INFINITY, f64::min);
    assert!(spans > 6.0, "{spans}");
}

#[test]
fn req_font_040_a_part_that_sews_nothing_is_named_with_its_letter() {
    // At 4.5 mm the dot is 0.58 mm square, too small for a fill's rows, and its centre line too short for a run:
    // it runs round its outline (REQ-FONT-067). (The word's median stroke, 0.58 mm, runs it: REQ-FONT-060.)
    let outcome = planned("i", 4.5);
    assert_eq!(said(&outcome, Code::StrokeTooSmall), 0, "{:?}", outcome.diagnostics);
    // At 1.2 mm the dot is 0.15 mm square, too small to sew even round its outline: it sews nothing, and is said.
    let outcome = planned("i", 1.2);
    assert_eq!(said(&outcome, Code::AutoSpeck), 0);
    let nothing: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::StrokeTooSmall).collect();
    assert!(!nothing.is_empty() && nothing.iter().all(|d| d.name.as_deref() == Some("i")), "{:?}", outcome.diagnostics);
}

#[test]
fn req_font_040_glyphs_sew_in_reading_order() {
    let outcome = planned("H v H", 12.0);
    assert_eq!(said(&outcome, Code::AutoOrder), 0, "{:?}", outcome.diagnostics);
    let plan = outcome.plan.unwrap();
    // The first stitches of each glyph, by x: left to right.
    let xs: Vec<f64> = plan.blocks.iter().flat_map(|b| &b.stitches).filter(|s| s.kind == StitchKind::Normal).map(|s| s.at.x()).collect();
    let thirds = [xs[..xs.len() / 3].iter().copied().fold(0.0, f64::max), xs[xs.len() * 2 / 3..].iter().copied().fold(f64::INFINITY, f64::min)];
    assert!(thirds[0] < thirds[1], "{thirds:?}");
}

#[test]
fn req_font_041_v_s_and_7_are_cut_at_their_corners_and_not_filled() {
    // The s at capitals 40 mm, where its pieces don't crowd and it is cut; at 25 mm, as on main, a piece would
    // crowd and the s now sews whole (`req_font_041_an_s_whose_cut_would_still_crowd_sews_as_one_column`).
    for (letter, height, cut) in [("v", 25.0, 0), ("s", 40.0, 1), ("7", 25.0, 0)] {
        let outcome = planned(letter, height);
        assert_eq!(said(&outcome, Code::GlyphPartCut), cut, "{letter}: {:?}", outcome.diagnostics);
        // No part of the letter is filled: no SC-I0902 refusal is left.
        assert_eq!(said(&outcome, Code::AutoSatinFilled), 0, "{letter}: {:?}", outcome.diagnostics);
    }
}

#[test]
fn req_font_041_an_s_whose_cut_would_still_crowd_sews_as_one_column() {
    // By the lettering rules at 25 mm, the s's cut would leave its spine crowding: it isn't cut, it sews as one
    // satin column, and SC-W1128 says so. On main it was cut into pieces, its spine crowding all the same.
    let outcome = planned("s", 25.0);
    assert_eq!(said(&outcome, Code::GlyphPartCut), 0, "{:?}", outcome.diagnostics);
    assert_eq!(said(&outcome, Code::AutoSatinFilled), 0, "{:?}", outcome.diagnostics);
    let whole: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPieceNotColumn).collect();
    assert!(whole.len() == 1 && whole[0].name.as_deref() == Some("s") && whole[0].message.contains("it sews as one satin column"), "{whole:?}");
}

#[test]
fn req_font_041_a_letter_sewn_as_any_shape_keeps_its_cut() {
    // At 14 mm the s sews as any shape is (`REQ-FONT-062`): its part is cut at its corners as before, crowded
    // pieces and all, and none is kept whole.
    let outcome = planned("s", 14.0);
    assert!(said(&outcome, Code::LettersSewnOtherWay) >= 1, "{:?}", outcome.diagnostics);
    assert_eq!(said(&outcome, Code::GlyphPartCut), 1, "{:?}", outcome.diagnostics);
    assert!(outcome.diagnostics.iter().all(|d| !d.message.contains("it sews as one satin column")), "{:?}", outcome.diagnostics);
}

#[test]
fn req_font_064_a_text_whose_crowding_lies_in_letters_kept_whole_keeps_the_rules() {
    // A text of s alone at 6 and 7 mm: each s kept whole crowds, but a picture's digitizing of it runs, with no
    // satin to set it beside, so its crowding is the letter's own and the text sews by the lettering rules.
    for height in [6.0, 7.0] {
        let outcome = planned("ssss", height);
        assert_eq!(said(&outcome, Code::LettersSewnOtherWay), 0, "{height}: {:?}", outcome.diagnostics);
        assert!(outcome.diagnostics.iter().any(|d| d.message.contains("it sews as one satin column")), "{height}: {:?}", outcome.diagnostics);
    }
}

#[test]
fn req_font_041_without_the_glyph_mark_the_same_letters_are_filled_as_m13_fills_them() {
    // The same s as an ordinary automatic area, specks and the background off as a glyph has them.
    let set = set_in("s", 25.0, &Lettering::default());
    let elements: Vec<Element> = set
        .design
        .elements()
        .iter()
        .map(|e| {
            let mut params = ParamSet::default();
            params.set("auto_min_area_mm2", "0");
            params.set("auto_ignore_background", "false");
            Element { lettered: None, params, ..e.clone() }
        })
        .collect();
    let outcome = plan(&Design::new(elements, DesignSettings::default()).unwrap(), REFERENCE, &Budget::DEFAULT);
    assert!(said(&outcome, Code::AutoSatinFilled) >= 1, "{:?}", outcome.diagnostics);
    assert_eq!(said(&outcome, Code::GlyphPartCut), 0);
}

#[test]
fn req_font_038_an_instance_is_named_or_given_by_axes() {
    assert_eq!(instance_of("Regular", None).unwrap(), Instance::Regular);
    assert_eq!(instance_of("default", None).unwrap(), Instance::Default);
    assert_eq!(instance_of(" Bold ", None).unwrap(), Instance::Named("Bold".to_string()));
    assert_eq!(
        instance_of("regular", Some("wght=650, wdth=90")).unwrap(),
        Instance::Axes(vec![("wght".to_string(), 650.0), ("wdth".to_string(), 90.0)])
    );
    for bad in ["wght", "wght=heavy", "weight=700", "wght=inf"] {
        assert_eq!(instance_of("regular", Some(bad)).unwrap_err().code, Code::FontInstanceNotFound, "{bad}");
    }
}

#[test]
fn diag_sc_i1127_a_letter_cut_at_its_corners_is_named() {
    // At 40 mm the s is cut (main: at 25 mm, where it now sews whole).
    let outcome = planned("s", 40.0);
    let cut: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPartCut).collect();
    assert_eq!(cut.len(), 1, "{:?}", outcome.diagnostics);
    assert_eq!(cut[0].name.as_deref(), Some("s"));
    assert!(cut[0].message.contains("was cut at its corners into"), "{}", cut[0].message);
}

#[test]
fn diag_sc_w1128_a_piece_that_still_crowds_sews_as_satin_and_is_named() {
    // At 14 mm the s sews as any shape is (`REQ-FONT-062`), cut, and its pieces crowd (main: at 25 mm, where by
    // the lettering rules it now sews whole).
    let outcome = planned("s", 14.0);
    let pieces: Vec<_> = outcome.diagnostics.iter().filter(|d| d.code == Code::GlyphPieceNotColumn).collect();
    assert!(!pieces.is_empty(), "{:?}", outcome.diagnostics);
    assert!(pieces.iter().all(|d| d.name.as_deref() == Some("s") && d.message.contains("sews as a satin column all the same")), "{pieces:?}");
}

#[test]
fn req_font_060_each_glyph_carries_its_place_in_the_text() {
    // "vi H" on 2 lines, the second "vi": the glyphs are numbered 0 to 4 through the text, spaces and lines
    // left out, and each carries the height.
    let set = set_in("vi H\nvi", 7.5, &Lettering::default());
    let places: Vec<Option<(usize, f64)>> = set
        .design
        .elements()
        .iter()
        .map(|element| match &element.lettered {
            Some(Lettered::Glyph(frame)) => frame.text(),
            _ => None,
        })
        .collect();
    assert_eq!(places, [Some((0, 7.5)), Some((1, 7.5)), Some((2, 7.5)), Some((3, 7.5)), Some((4, 7.5))]);
}
