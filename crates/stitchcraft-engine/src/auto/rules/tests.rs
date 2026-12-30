use stitchcraft_core::Mm;
use stitchcraft_params::{Kind, ParamSet};

use super::*;

/// The bounds of a shape whose settings of the rules are `set`, in a design whose narrowest satin stroke is
/// 1 mm.
fn bounds(set: &[(&str, &str)]) -> Bounds {
    let rules = AutoParams::from_set(&set.iter().copied().collect::<ParamSet>()).unwrap().params;
    Bounds::of(&rules, Mm::new(1.0).unwrap())
}

/// A part no wider than a satin column, with these measures, that reaches from its lines as far as a column
/// does.
fn part(area: f64, width: f64, unevenness: f64, lines: usize) -> Measures {
    Measures { area, breadth: Breadth::Medium, width, unevenness, lines, reach: 1.0, fill_wide: false }
}

/// A part of one centre line, 2 mm wide and slender, that reaches `reach` times as far from its line on both
/// sides as its widest circle does.
fn reaching(reach: f64) -> Measures {
    Measures { reach, ..part(40.0, 2.0, 0.0, 1) }
}

#[test]
fn req_auto_030_the_rules_are_tried_in_the_tables_order_and_each_has_a_word_of_its_own() {
    let ids: Vec<RuleId> = RULES.iter().map(|rule| rule.id).collect();
    let order = [
        RuleId::Asked,
        RuleId::Frame,
        RuleId::Speck,
        RuleId::Line,
        RuleId::Wide,
        RuleId::Area,
        RuleId::Compact,
        RuleId::Uneven,
        RuleId::Arms,
        RuleId::Column,
        RuleId::Refused,
    ];
    assert_eq!(ids, order);
    let keys: Vec<&str> = RULES.iter().map(|rule| rule.id.key()).collect();
    assert_eq!(keys, ["asked", "frame", "speck", "line", "wide", "area", "compact", "uneven", "arms", "column", "refused"]);
    // Every setting a rule names is a setting of the rules, and its texts leave no placeholder unfilled.
    for rule in RULES {
        assert!(rule.bounds.iter().all(|key| AutoParams::SPECS.iter().any(|spec| spec.key == *key)), "{:?}", rule.id);
        let (is, sewn) = (filled(rule.is), filled(rule.sewn));
        assert!(!is.contains('{') && !sewn.contains('{'), "{is} {sewn}");
        assert!(rule.label.to_lowercase() == rule.id.key(), "{}", rule.label);
    }
}

#[test]
fn req_auto_030_a_rules_text_gives_each_bound_s_default_with_its_unit() {
    assert_eq!(filled("smaller than {auto_min_area_mm2}"), "smaller than 1 mm²");
    assert_eq!(filled("wider than {auto_max_satin_width_mm}, {auto_min_fill_width_mm}"), "wider than 7 mm, 4 mm");
    assert_eq!(filled("{auto_min_slenderness} times, {auto_max_unevenness} of itself"), "3 times, 0.3 of itself");
    assert_eq!(filled("stroke, {narrowest}"), "stroke, 1 mm");
    assert_eq!(filled(RULES[3].sewn), "a running stitch along its centre lines, a triple run from 0.5 mm wide");
    assert_eq!(filled("no longer than {longest}"), "no longer than 7 mm");
}

#[test]
fn req_auto_030_every_rule_has_a_case_at_each_bound() {
    let defaults = bounds(&[]);
    let rule = |measures: Measures| choose(&measures, &defaults);
    // The smallest area, 1 mm²: a part exactly that large is no speck.
    assert_eq!(rule(Measures::of_breadth(1.0_f64.next_down(), Breadth::Broad)), RuleId::Speck);
    assert_eq!(rule(Measures::of_breadth(1.0, Breadth::Broad)), RuleId::Area);
    assert_eq!(rule(Measures::of_breadth(1.0, Breadth::Narrow)), RuleId::Line);
    // The least slenderness, 3, to its third decimal: a part exactly as slender is a column.
    assert_eq!(rule(part(26.9946, 3.0, 0.0, 1)), RuleId::Compact);
    assert_eq!(rule(part(26.9964, 3.0, 0.0, 1)), RuleId::Column);
    assert_eq!(rule(part(27.0, 3.0, 0.0, 1)), RuleId::Column);
    // A part without a centre line has no width, and is compact.
    assert_eq!(rule(part(9.0, 0.0, 0.0, 0)), RuleId::Compact);
    assert_eq!(part(9.0, 0.0, 0.0, 0).slenderness(), 0.0);
    assert_eq!(part(18.0, 3.0, 0.0, 1).slenderness(), 2.0);
    // The most a width varies, 0.3, to its third decimal: a part whose width varies by exactly that is even,
    // and a part of one line is held to no evenness.
    assert_eq!(rule(part(40.0, 2.0, 0.3004, 2)), RuleId::Column);
    assert_eq!(rule(part(40.0, 2.0, 0.3006, 2)), RuleId::Uneven);
    assert_eq!(rule(part(40.0, 2.0, 0.9, 1)), RuleId::Column);
    // A compact part is compact however uneven.
    assert_eq!(rule(part(8.0, 2.0, 0.9, 2)), RuleId::Compact);
}

#[test]
fn req_auto_050_a_part_that_reaches_far_from_its_line_on_both_sides_has_arms() {
    let defaults = bounds(&[]);
    assert_eq!(defaults.max_reach, 1.4);
    let rule = |measures: Measures| choose(&measures, &defaults);
    // The farthest reach, 1.4, to its third decimal: a part that reaches exactly that far is a column.
    assert_eq!([rule(reaching(1.0)), rule(reaching(1.4)), rule(reaching(1.4004))], [RuleId::Column; 3]);
    assert_eq!([rule(reaching(1.4006)), rule(reaching(2.6))], [RuleId::Arms; 2]);
    // A part whose columns weren't looked for, and a stroke, reach nowhere.
    assert_eq!((Measures::of_breadth(9.0, Breadth::Medium).reach, Measures::of_stroke(3.0, &defaults).reach), (0.0, 0.0));
    // A compact part is compact and an uneven one uneven however far they reach: the rules above decide first.
    assert_eq!(rule(Measures { reach: 2.6, ..part(8.0, 2.0, 0.0, 1) }), RuleId::Compact);
    assert_eq!(rule(Measures { reach: 2.6, ..part(40.0, 2.0, 0.4, 2) }), RuleId::Uneven);
    // The bound is a setting of the shape, which leaning the rules leaves alone, and so does the switch that
    // fills uneven parts. A shape that asks for satin columns keeps them.
    assert_eq!(choose(&reaching(2.6), &bounds(&[(MAX_REACH, "3")])), RuleId::Column);
    for lean in ["satin", "fill"] {
        assert_eq!(bounds(&[(PREFER, lean)]).max_reach, 1.4, "{lean}");
    }
    assert_eq!(choose(&reaching(2.6), &bounds(&[(FILL_UNEVEN, "false")])), RuleId::Arms);
    assert_eq!(choose(&reaching(2.6), &bounds(&[(STITCH, "satin")])), RuleId::Asked);
    // It is filled, and says its width and how far it reaches.
    assert!(fills(RuleId::Arms, &defaults));
    let said = Fired { rule: RuleId::Arms, measures: Some(Measures { reach: 2.604, ..part(7.1, 0.97, 0.4, 1) }) }.text();
    assert_eq!(said, "arms (0.97 mm wide, reaching 2.60 times as far as its widest circle)");
    assert_eq!(
        filled(RULES[8].is),
        "reaching from one of its centre lines, on both sides of it, more than 1.4 times as far as the widest circle that fits inside it on its lines"
    );
}

#[test]
fn req_auto_030_a_stroke_goes_by_its_width_to_the_micrometre() {
    let defaults = bounds(&[]);
    let rule = |width: f64| choose(&Measures::of_stroke(width, &defaults), &defaults);
    assert_eq!([rule(1.0), rule(1.0004), rule(1.0006)], [RuleId::Line, RuleId::Line, RuleId::Column]);
    assert_eq!([rule(7.0), rule(7.0004), rule(7.0006)], [RuleId::Column, RuleId::Column, RuleId::Area]);
    assert_eq!(defaults.breadth(1.0006), Breadth::Medium);
    // A stroke is one line of even width, however long: never a speck, compact or uneven.
    let stroke = Measures::of_stroke(3.0, &defaults);
    assert_eq!((stroke.lines, stroke.unevenness, stroke.width, stroke.area), (1, 0.0, 3.0, f64::INFINITY));
    // A satin stitch is too long from the micrometre over the widest satin column.
    assert_eq!([defaults.too_long(7.0004), defaults.too_long(7.0006)], [false, true]);
}

#[test]
fn req_auto_030_each_bound_is_a_setting_of_the_shape() {
    // The smallest area.
    let speck = Measures::of_breadth(1.5, Breadth::Narrow);
    assert_eq!([choose(&speck, &bounds(&[])), choose(&speck, &bounds(&[(MIN_AREA, "2")]))], [RuleId::Line, RuleId::Speck]);
    // The least slenderness.
    let short = part(18.0, 3.0, 0.0, 1);
    assert_eq!([choose(&short, &bounds(&[])), choose(&short, &bounds(&[(MIN_SLENDERNESS, "2")]))], [RuleId::Compact, RuleId::Column]);
    // The most a width varies, and the switch that fills an uneven part.
    let ragged = part(40.0, 2.0, 0.4, 3);
    assert_eq!(choose(&ragged, &bounds(&[])), RuleId::Uneven);
    assert_eq!(choose(&ragged, &bounds(&[(MAX_UNEVENNESS, "0.5")])), RuleId::Column);
    assert_eq!(choose(&ragged, &bounds(&[(FILL_UNEVEN, "false")])), RuleId::Column);
    // The widest satin column, and the design's narrowest satin stroke.
    let narrower = bounds(&[(MAX_SATIN_WIDTH, "4")]);
    assert_eq!([bounds(&[]).breadth(5.0), narrower.breadth(5.0)], [Breadth::Medium, Breadth::Broad]);
    assert_eq!((narrower.max_satin.get(), narrower.min_fill), (4.0, 4.0));
    let wider = Bounds::of(&AutoParams::defaults(), Mm::new(1.5).unwrap());
    assert_eq!([bounds(&[]).breadth(1.2), wider.breadth(1.2)], [Breadth::Medium, Breadth::Narrow]);
    assert_eq!(bounds(&[(MIN_FILL_WIDTH, "2.5")]).min_fill, 2.5);
}

#[test]
fn req_auto_030_the_rules_lean_towards_satin_columns_or_fills_by_half() {
    let (satin, balanced, fill) = (bounds(&[(PREFER, "satin")]), bounds(&[(PREFER, "balanced")]), bounds(&[(PREFER, "fill")]));
    assert_eq!(balanced, bounds(&[]));
    assert_eq!((balanced.min_slenderness, balanced.max_unevenness, balanced.min_fill), (3.0, 0.3, 4.0));
    assert_eq!((satin.min_slenderness, satin.min_fill), (2.0, 6.0));
    assert_eq!((fill.min_slenderness, fill.min_fill), (4.5, 4.0 / LEAN));
    assert!((satin.max_unevenness - 0.45).abs() < 1e-12 && (fill.max_unevenness - 0.2).abs() < 1e-12, "{satin:?} {fill:?}");
    // The narrowest piece of a fill leans no wider than the widest satin column.
    assert_eq!(bounds(&[(PREFER, "satin"), (MIN_FILL_WIDTH, "6")]).min_fill, 7.0);
    // A part between the bounds sews as each lean says.
    let between = part(22.5, 3.0, 0.25, 2);
    assert_eq!([choose(&between, &satin), choose(&between, &balanced), choose(&between, &fill)], [RuleId::Column, RuleId::Compact, RuleId::Compact]);
    let ragged = part(60.0, 2.0, 0.25, 2);
    assert_eq!([choose(&ragged, &satin), choose(&ragged, &balanced), choose(&ragged, &fill)], [RuleId::Column, RuleId::Column, RuleId::Uneven]);
}

#[test]
fn req_auto_036_a_shape_that_names_its_stitch_sews_so_where_it_can() {
    let asked = |stitch: &str| bounds(&[(STITCH, stitch)]);
    assert_eq!(
        [asked("auto").asked, asked("run").asked, asked("satin").asked, asked("fill").asked],
        [Asked::Auto, Asked::Run, Asked::Satin, Asked::Fill]
    );
    // The setting's choices are the stitches a shape can ask for, and no other.
    let spec = AutoParams::SPECS.iter().find(|spec| spec.key == STITCH).unwrap();
    let Kind::Choice { options } = spec.kind else { panic!("{:?}", spec.kind) };
    assert_eq!(options.iter().map(|option| option.id).collect::<Vec<_>>(), ["auto", "run", "satin", "fill"]);
    let blob = part(8.0, 2.0, 0.0, 1);
    let (line, area) = (Measures::of_breadth(8.0, Breadth::Narrow), Measures::of_breadth(80.0, Breadth::Broad));
    // A running stitch and a fill at any breadth, satin columns where a column can be.
    for measures in [blob, line, area] {
        assert_eq!([choose(&measures, &asked("run")), choose(&measures, &asked("fill"))], [RuleId::Asked, RuleId::Asked]);
    }
    assert_eq!(
        [choose(&blob, &asked("satin")), choose(&line, &asked("satin")), choose(&area, &asked("satin"))],
        [RuleId::Asked, RuleId::Line, RuleId::Area]
    );
    // A speck is a speck whatever the shape asks.
    assert_eq!(choose(&Measures::of_breadth(0.5, Breadth::Narrow), &asked("fill")), RuleId::Speck);
    // What is filled: an area, a compact part, an uneven one, and any part of a shape that asks to be.
    let filled: Vec<bool> = RULES.iter().map(|rule| fills(rule.id, &asked("auto"))).collect();
    assert_eq!(filled, [false, false, false, false, false, true, true, true, true, false, false]);
    assert_eq!(
        [fills(RuleId::Asked, &asked("fill")), fills(RuleId::Asked, &asked("satin")), fills(RuleId::Asked, &asked("run"))],
        [true, false, false]
    );
}

#[test]
fn req_auto_030_a_style_is_a_named_set_of_the_rules_settings() {
    assert_eq!(PRESETS.iter().map(|preset| preset.name).collect::<Vec<_>>(), ["logo", "photo", "patch"]);
    for preset in PRESETS {
        // Each value reads, with nothing said, as the setting's own.
        let read = AutoParams::from_set(&preset.values.iter().copied().collect::<ParamSet>()).unwrap();
        assert!(read.warnings.is_empty() && !preset.help.is_empty(), "{}", preset.name);
        // Each is a setting with a row in the Auto effect's dialog, but for the order of a photo's turns and its level rows.
        let shown = |key: &str| AutoParams::SPECS.iter().any(|spec| spec.key == key && spec.group != crate::auto::ADVANCED);
        assert!(preset.values.iter().all(|(key, _)| shown(key) != [TOUR, TURN_FILLS].contains(key)), "{}", preset.name);
    }
    // The photo style's bounds are the rules' defaults but that every part is asked to be filled (REQ-AUTO-222),
    // and the logo style keeps the columns of a ragged part, which the defaults fill as uneven.
    let [logo, photo, patch] = PRESETS.map(|preset| bounds(preset.values));
    assert_eq!(photo, Bounds { asked: Asked::Fill, ..bounds(&[]) });
    let ragged = part(40.0, 2.0, 0.6, 3);
    assert_eq!([choose(&ragged, &logo), choose(&ragged, &bounds(&[])), choose(&ragged, &photo)], [RuleId::Column, RuleId::Uneven, RuleId::Asked]);
    assert_eq!(logo.min_slenderness, 2.0);
    // A patch laid flat is a drawing, and sews as one.
    assert_eq!(patch, logo);
}

#[test]
fn diag_sc_i0912_names_each_part_s_rule_and_the_measures_that_decided_it() {
    let id = ElementId::new("shape").unwrap();
    let fired = |rule: RuleId, measures: Option<Measures>| Fired { rule, measures };
    assert_eq!(said(&id, &[]), None);
    let one = said(&id, &[fired(RuleId::Compact, Some(part(8.0, 2.0, 0.13, 1)))]).unwrap();
    assert_eq!((one.code, one.element.as_ref()), (Code::AutoRule, Some(&id)));
    assert_eq!(
        one.to_string(),
        "info SC-I0912: This shape sews by the rule compact (2 mm wide, slenderness 2.0, width varying by 0.13, 1 centre line)."
    );
    // What changes the choice is in the code's explanation, said once, and not with each shape.
    assert_eq!(one.fix, None);
    // A speck gives its area, a line and a stroke their width, an area and a part not measured nothing.
    let texts = [
        fired(RuleId::Speck, Some(Measures::of_breadth(0.75, Breadth::Narrow))),
        fired(RuleId::Line, Some(Measures { width: 0.6, lines: 2, ..Measures::of_breadth(4.0, Breadth::Narrow) })),
        fired(RuleId::Column, Some(Measures::of_stroke(3.0, &bounds(&[])))),
        fired(RuleId::Area, Some(Measures::of_breadth(80.0, Breadth::Broad))),
        fired(RuleId::Refused, None),
        fired(RuleId::Uneven, Some(part(40.0, 2.0, 0.4, 3))),
    ]
    .map(|fired| fired.text());
    let uneven = "uneven (2 mm wide, slenderness 10.0, width varying by 0.40, 3 centre lines)";
    assert_eq!(texts, ["speck (0.75 mm²)", "line (0.6 mm wide)", "column (3 mm wide)", "area", "refused", uneven]);
    // A part as wide as a satin column whose lines have no width, measured by its breadth alone, has no
    // measures to give.
    assert_eq!(fired(RuleId::Compact, Some(Measures::of_breadth(4.0, Breadth::Medium))).text(), "compact");
    // Several parts are numbered, the first 3 with their measures, and the rest counted by rule in the table's
    // order.
    let line = fired(RuleId::Line, None);
    let two = said(&id, &[fired(RuleId::Area, None), line]).unwrap();
    assert_eq!(two.message, "This shape's 2 parts sew by these rules, part 1: area, part 2: line.");
    let three = said(&id, &[line; 3]).unwrap();
    assert_eq!(three.message, "This shape's 3 parts sew by these rules, part 1: line, part 2: line, part 3: line.");
    let mut many = vec![line; 4];
    many.extend([fired(RuleId::Column, None), fired(RuleId::Speck, None), fired(RuleId::Column, None)]);
    let many = said(&id, &many).unwrap();
    assert!(many.message.starts_with("This shape's 7 parts sew by these rules, part 1: line, "), "{many}");
    assert!(many.message.ends_with("part 3: line, and 4 more: 1 speck, 1 line, 2 column."), "{many}");
    // VectorCraft shows 500 characters of an export's warning, and cuts a longer one without saying so: the
    // longest notice, of 3 measured parts and the rest counted under every rule, fits them with its code and
    // a long id before it.
    let mut most = vec![fired(RuleId::Uneven, Some(part(1234.5678, 6.999, 4.999, 12))); 3];
    most.extend(RULES.iter().flat_map(|rule| [fired(rule.id, None); 99]));
    let longest = said(&ElementId::new("a-layer-of-a-long-name:1234:fill").unwrap(), &most).unwrap().one_line();
    assert!(longest.ends_with(", 99 arms, 99 column, 99 refused.") && longest.chars().count() <= 500, "{}: {longest}", longest.chars().count());
}

#[test]
fn req_auto_152_no_part_is_wide_at_the_default_and_a_raised_bound_is_held_to_its_tolerance() {
    // At its default, the longest satin stitch, no part is wide: the bound is off.
    let defaults = bounds(&[]);
    assert_eq!((defaults.max_split, defaults.splits, defaults.wide()), (None, false, None));
    assert_eq!(bounds(&[(MAX_SPLIT_SATIN_WIDTH, "7.0004")]).max_split, None);
    assert_eq!(bounds(&[(MAX_SPLIT_SATIN_WIDTH, "7.001")]).max_split, Some(Mm::new(7.001).unwrap()));
    // Raised, it holds a wide part's columns to the bound and its tolerance, and their stitches split.
    let raised = bounds(&[(MAX_SPLIT_SATIN_WIDTH, "10")]);
    let wide = raised.wide().unwrap();
    assert_eq!((wide.max_satin.get(), wide.max_split, wide.splits), (10.0 + WIDE_TOLERANCE, None, true));
    assert_eq!(Bounds { max_satin: raised.max_satin, ..wide }, Bounds { max_split: None, splits: true, ..raised });
    assert!(raised.too_long(7.001) && !raised.too_long(7.0) && !wide.too_long(30.0));
}

#[test]
fn req_auto_156_a_stroke_wider_than_a_satin_column_is_wide_up_to_the_bound_and_its_tolerance() {
    let raised = bounds(&[(MAX_SPLIT_SATIN_WIDTH, "10")]);
    let rule = |width: f64, bounds: &Bounds| choose(&Measures::of_stroke(width, bounds), bounds);
    assert_eq!([rule(7.0, &raised), rule(7.001, &raised), rule(10.0 + WIDE_TOLERANCE, &raised)], [RuleId::Column, RuleId::Wide, RuleId::Wide]);
    assert_eq!(rule(10.001 + WIDE_TOLERANCE, &raised), RuleId::Area);
    // Off, a stroke as wide is filled.
    assert_eq!(rule(8.5, &bounds(&[])), RuleId::Area);
    // A wide line is never filled, and says its width.
    assert!(!fills(RuleId::Wide, &raised));
    let said = Fired { rule: RuleId::Wide, measures: Some(Measures::of_stroke(8.5, &raised)) }.text();
    assert_eq!(said, "wide (8.5 mm wide)");
}

#[test]
fn req_auto_153_a_wide_part_has_one_centre_line_and_an_even_width() {
    let raised = bounds(&[(MAX_SPLIT_SATIN_WIDTH, "10")]);
    // The most a width varies, 0.3, to its third decimal, also for a part of one line.
    assert!(raised.is_wide(8.5, 1, 0.3004) && !raised.is_wide(8.5, 1, 0.3006));
    assert!(!raised.is_wide(8.5, 2, 0.0) && !raised.is_wide(8.5, 0, 0.0));
    assert!(raised.one_even_line(1, 0.0) && !raised.one_even_line(2, 0.0) && !raised.one_even_line(1, 0.31));
    // A part as wide as a satin column is no wide part, nor any part with the bound off.
    assert!(!raised.is_wide(7.0, 1, 0.0) && raised.is_wide(7.001, 1, 0.0) && !bounds(&[]).is_wide(8.5, 1, 0.0));
    // A broad part whose lines weren't looked for is an area.
    assert_eq!(choose(&Measures::of_breadth(80.0, Breadth::Broad), &raised), RuleId::Area);
    // Leaning towards satin loosens the evenness, as for a part of several lines.
    assert!(bounds(&[(MAX_SPLIT_SATIN_WIDTH, "10"), (PREFER, "satin")]).is_wide(8.5, 1, 0.4));
}

#[test]
fn req_auto_174_a_part_of_one_uneven_line_is_filled_when_it_is_as_wide_as_a_fill_somewhere() {
    let wide = |unevenness: f64| Measures { fill_wide: true, ..part(80.0, 3.0, unevenness, 1) };
    assert_eq!(choose(&wide(0.31), &bounds(&[])), RuleId::Uneven);
    // Exactly the bound is even, and a narrower part keeps its column.
    assert_eq!(choose(&wide(0.3), &bounds(&[])), RuleId::Column);
    assert_eq!(choose(&part(80.0, 3.0, 0.31, 1), &bounds(&[])), RuleId::Column);
    // Not when uneven parts aren't filled.
    assert_eq!(choose(&wide(0.31), &bounds(&[("auto_fill_uneven", "false")])), RuleId::Column);
    let raised = bounds(&[]);
    assert!(raised.one_uneven_line(1, 0.301) && !raised.one_uneven_line(1, 0.3) && !raised.one_uneven_line(2, 0.4));
}

#[test]
fn req_font_060_a_text_of_columns_runs_only_its_hairlines() {
    let text = |strokes| Bounds { lettering: Some(Lettering { narrowest: Mm::new(0.8).unwrap(), strokes }), ..bounds(&[]) };
    let columns = |median| text(Some(Strokes::Columns { median }));
    // A part: no wider than the narrowest satin stroke, 1 mm, nor than a third of the median stroke.
    assert_eq!(columns(1.5).runs(), Mm::new(0.5).unwrap());
    assert_eq!(columns(3.3).runs(), Mm::new(1.0).unwrap());
    assert_eq!(columns(1.5).breadth(0.5), Breadth::Narrow);
    assert_eq!(columns(1.5).breadth(0.501), Breadth::Medium);
    // A column: a hairline at the narrowest satin stroke, as any shape's, any other stroke never.
    assert_eq!(columns(1.5).runs_at(Mm::new(0.499).unwrap()), Mm::new(1.0).unwrap());
    assert_eq!(columns(1.5).runs_at(Mm::new(0.003).unwrap()), Mm::new(1.0).unwrap());
    assert_eq!(columns(1.5).runs_at(Mm::new(0.5).unwrap()), Mm::ZERO);
    assert_eq!(columns(2.4).runs_at(Mm::new(0.79).unwrap()), Mm::new(1.0).unwrap());
    assert_eq!(columns(2.4).runs_at(Mm::new(0.81).unwrap()), Mm::ZERO);
    // A text that runs, a glyph outside a text, and any other shape, as Bounds::runs says.
    assert_eq!(text(Some(Strokes::Run)).runs_at(Mm::new(0.45).unwrap()), bounds(&[]).max_satin);
    assert_eq!(text(None).runs_at(Mm::new(0.45).unwrap()), Mm::new(1.0).unwrap());
    assert_eq!(bounds(&[]).runs_at(Mm::new(0.45).unwrap()), Mm::new(1.0).unwrap());
    // A glyph digitized as any shape runs as any shape's (REQ-FONT-062).
    assert_eq!(text(Some(Strokes::Shape)).runs(), Mm::new(1.0).unwrap());
    assert_eq!(text(Some(Strokes::Shape)).runs_at(Mm::new(0.53).unwrap()), Mm::new(1.0).unwrap());
}
