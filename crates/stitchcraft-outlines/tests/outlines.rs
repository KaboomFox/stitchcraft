//! The glyph outlines' cases (`REQ-FONT-027` to `REQ-FONT-036`), on fonts built in code
//! (`stitchcraft_testkit::fonts`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::cast_possible_truncation)]

use stitchcraft_core::{Budget, Code, Exhausted, Meter, Severity};
use stitchcraft_outlines::{
    Contour, Failed, Font, FontPoint, Instance, Line, MAX_FONT_BYTES, MAX_GLYPH_COMMANDS, MAX_LINE_CHARS, Outline, Segment, faces,
};
use stitchcraft_testkit::fonts::{self, gid};

fn meter() -> Meter {
    Budget::DEFAULT.meter()
}

fn open(bytes: Vec<u8>) -> Font {
    Font::open(bytes, 0, &Instance::Regular, &mut meter()).unwrap()
}

fn line(font: &Font, text: &str) -> Line {
    font.line(text, &mut meter()).unwrap()
}

fn refused(result: Result<Font, Failed>) -> (Code, String) {
    match result {
        Err(Failed::Refused(d)) => (d.code, d.message),
        Err(Failed::Exhausted(e)) => panic!("ran out: {e}"),
        Ok(_) => panic!("opened"),
    }
}

fn ids(line: &Line) -> Vec<u32> {
    line.glyphs.iter().map(|g| g.glyph).collect()
}

fn xs(line: &Line) -> Vec<i32> {
    line.glyphs.iter().map(|g| g.x).collect()
}

fn p(x: f32, y: f32) -> FontPoint {
    FontPoint { x, y }
}

/// The outline of a polygon, as skrifa draws one of the built font's glyphs: a line to each point after the
/// first, and the close back to it.
fn polygon(points: &[(i16, i16)]) -> Contour {
    let at = |&(x, y): &(i16, i16)| p(f32::from(x), f32::from(y));
    Contour { start: at(&points[0]), segments: points.iter().skip(1).map(|q| Segment::Line(at(q))).collect() }
}

#[test]
fn req_font_027_truetype_opentype_and_collections_open_and_others_are_refused() {
    assert_eq!(faces(&fonts::word()), 1);
    assert_eq!(faces(&fonts::collection()), 2);
    assert_eq!(faces(b"not a font"), 0);
    assert_eq!(open(fonts::cff()).units_per_em(), 1000);
    for face in 0..2 {
        let font = Font::open(fonts::collection(), face, &Instance::Regular, &mut meter()).unwrap();
        // The second font's advances are 100 units wider.
        assert_eq!(line(&font, "VE").advance, 640 + 540 + 200 * i64::from(face));
    }
    let face = refused(Font::open(fonts::collection(), 2, &Instance::Regular, &mut meter()));
    assert_eq!(face, (Code::FontNotRead, "The font file isn't read: it holds 2 font(s), and font 2 was asked for, counting from 0.".to_string()));
    // A collection whose second font lies past its end.
    let mut lost = fonts::collection();
    fonts::poke(&mut lost, 16, &0x00FF_FFFFu32.to_be_bytes());
    let lost = refused(Font::open(lost, 1, &Instance::Regular, &mut meter()));
    assert_eq!(lost.1, "The font file isn't read: its table directory can't be read.");
    let cases: [(Vec<u8>, &str); 5] = [
        (b"not a font".to_vec(), "it isn't a TrueType or OpenType font or a collection of them"),
        (vec![0; MAX_FONT_BYTES + 1], "it has 67108865 bytes, more than the 67108864 a font may have"),
        (fonts::with(b"head", |d| fonts::poke(d, 18, &0u16.to_be_bytes())), "it has 0 units per em, outside 16 to 16,384"),
        (fonts::with(b"head", |d| fonts::poke(d, 18, &16385u16.to_be_bytes())), "it has 16385 units per em, outside 16 to 16,384"),
        (fonts::with(b"maxp", |d| fonts::poke(d, 4, &0u16.to_be_bytes())), "it has no glyphs"),
    ];
    for (bytes, why) in cases {
        assert_eq!(refused(Font::open(bytes, 0, &Instance::Regular, &mut meter())), (Code::FontNotRead, format!("The font file isn't read: {why}.")));
    }
    // A file of exactly 64 MiB isn't refused for its size.
    let (_, why) = refused(Font::open(vec![0; MAX_FONT_BYTES], 0, &Instance::Regular, &mut meter()));
    assert_eq!(why, "The font file isn't read: it isn't a TrueType or OpenType font or a collection of them.");
    // 16 and 16,384 are the limits, and both open.
    for units in [16u16, 16384] {
        let font = open(fonts::with(b"head", |d| fonts::poke(d, 18, &units.to_be_bytes())));
        assert_eq!(font.units_per_em(), units);
    }
}

#[test]
fn diag_sc_e1121_a_file_that_isnt_a_font_is_refused() {
    let Err(Failed::Refused(d)) = Font::open(b"not a font".to_vec(), 0, &Instance::Default, &mut meter()) else { panic!() };
    assert_eq!(d.severity(), Severity::Error);
    assert_eq!(d.to_string(), "error SC-E1121: The font file isn't read: it isn't a TrueType or OpenType font or a collection of them.");
}

#[test]
fn req_font_028_a_variable_font_reads_at_regular_a_named_instance_or_axis_values() {
    let stem = |font: &Font| -> f32 {
        let line = line(font, "L");
        let Segment::Line(q) = line.glyphs[0].outline.as_ref().unwrap().contours[0].segments[1] else { panic!() };
        q.x
    };
    let at = |instance: Instance| Font::open(fonts::variable(), 0, &instance, &mut meter()).unwrap();
    let delta = f32::from(fonts::L_STEM_DELTA);
    // The default is Thin, at 100; Regular is 400, 3/8 of the way to 900.
    assert_eq!(stem(&at(Instance::Default)), 100.0);
    assert_eq!(stem(&at(Instance::Regular)), 100.0 + delta * 3.0 / 8.0);
    assert_eq!(stem(&at(Instance::Named("bold".to_string()))), 100.0 + delta * 6.0 / 8.0);
    assert_eq!(stem(&at(Instance::Axes(vec![("wght".to_string(), 900.0)]))), 100.0 + delta);
    assert_eq!(stem(&at(Instance::Axes(vec![("wght".to_string(), 100.0)]))), 100.0);
    assert_eq!(at(Instance::Default).instances(&mut meter()).unwrap(), ["Thin", "Regular", "Bold"]);
    // A font without axes reads the same at each, and has no named instances.
    assert_eq!(stem(&open(fonts::word())), 100.0);
    assert!(open(fonts::word()).instances(&mut meter()).unwrap().is_empty());
    let refusals = [
        (Instance::Named("Black".to_string()), "The font has no named instance Black. Its named instances: Thin, Regular, Bold."),
        (Instance::Axes(vec![("wdth".to_string(), 100.0)]), "The font has no axis wdth. Its axes: wght 100 to 900."),
        (Instance::Axes(vec![("weight".to_string(), 100.0)]), "The font has no axis weight. Its axes: wght 100 to 900."),
        (Instance::Axes(vec![("wght".to_string(), 99.5)]), "The value 99.5 of the axis wght lies outside its range, 100 to 900."),
        (Instance::Axes(vec![("wght".to_string(), 900.5)]), "The value 900.5 of the axis wght lies outside its range, 100 to 900."),
        (Instance::Axes(vec![("wght".to_string(), f32::NAN)]), "The value NaN of the axis wght lies outside its range, 100 to 900."),
    ];
    for (instance, message) in refusals {
        assert_eq!(refused(Font::open(fonts::variable(), 0, &instance, &mut meter())), (Code::FontInstanceNotFound, message.to_string()));
    }
    let none = refused(Font::open(fonts::word(), 0, &Instance::Named("Bold".to_string()), &mut meter()));
    assert_eq!(none.1, "The font has no named instance Bold. Its named instances: none.");
    let none = refused(Font::open(fonts::word(), 0, &Instance::Axes(vec![("wght".to_string(), 400.0)]), &mut meter()));
    assert_eq!(none.1, "The font has no axis wght. Its axes: none.");
}

#[test]
fn diag_sc_e1122_an_instance_the_font_lacks_is_refused() {
    let Err(Failed::Refused(d)) = Font::open(fonts::variable(), 0, &Instance::Named("Light".to_string()), &mut meter()) else { panic!() };
    assert_eq!(d.to_string(), "error SC-E1122: The font has no named instance Light. Its named instances: Thin, Regular, Bold.");
}

#[test]
fn req_font_029_a_line_is_shaped_with_advances_kerning_ligatures_and_marks() {
    let font = open(fonts::word());
    // Advances, and the kern table's pairs: V A and A V 90 closer, L Y 110.
    let kerned = line(&font, "VAVLY");
    assert_eq!(ids(&kerned), [gid::V, gid::A, gid::V, gid::L, gid::Y].map(u32::from));
    // harfrust gives half of a pair's kerning to each glyph's advance, and moves the right one back by its
    // half, as HarfBuzz does.
    assert_eq!(kerned.glyphs.iter().map(|g| g.advance).collect::<Vec<_>>(), [595, 550, 595, 465, 585]);
    assert_eq!(xs(&kerned), [0, 550, 1100, 1740, 2150]);
    assert_eq!(kerned.advance, 2790);
    assert_eq!(kerned.glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    // The standard ligature of L and E.
    let level = line(&font, "LEVEL");
    assert_eq!(ids(&level), [gid::L_E, gid::V, gid::E, gid::L].map(u32::from));
    assert_eq!(level.glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>(), [0, 2, 3, 4]);
    assert_eq!(xs(&level), [0, 1060, 1700, 2240]);
    // The accent on V, its anchor on V's, with no advance of its own. A with the accent is the font's Á,
    // as harfrust composes a base and its mark when the font has the composed character.
    let marked = line(&font, "V\u{301}A\u{301}");
    assert_eq!(ids(&marked), [gid::V, gid::ACUTE, gid::A_ACUTE].map(u32::from));
    let (base, mark) = (fonts::BASE_ANCHOR, fonts::MARK_ANCHOR);
    let (v, acute) = (&marked.glyphs[0], &marked.glyphs[1]);
    assert_eq!((acute.x + i32::from(mark.0), acute.y + i32::from(mark.1)), (v.x + i32::from(base.0), v.y + i32::from(base.1)));
    // harfrust merges a mark's cluster into its base's.
    assert_eq!((acute.advance, acute.cluster), (0, 0));
    assert_eq!(xs(&marked), [0, 260, 640]);
    assert_eq!(marked.glyphs[2].cluster, 3);
    assert!(marked.said.is_empty());
}

#[test]
fn req_font_030_a_character_the_font_lacks_is_left_out_and_named() {
    let font = open(fonts::word());
    let gaps = line(&font, "VAZ LQZ");
    assert_eq!(ids(&gaps), [gid::V, gid::A, 0, gid::SPACE, gid::L, 0, 0].map(u32::from));
    assert_eq!(gaps.glyphs.iter().map(|g| g.outline.is_some()).collect::<Vec<_>>(), [true, true, false, true, true, false, false]);
    // The missing glyph's advance is kept: 500 units each.
    assert_eq!(xs(&gaps), [0, 550, 1190, 1690, 1950, 2470, 2970]);
    assert_eq!(gaps.said.len(), 1);
    assert_eq!(
        gaps.said[0].to_string(),
        "warning SC-W1107: The font has no glyph for `Z` (U+005A), `Q` (U+0051). Each is left out, and its place kept."
    );
}

#[test]
fn req_font_031_outlines_are_unhinted_in_font_units_with_components_placed_and_curves_kept() {
    let font = open(fonts::word());
    let set = line(&font, "AO\u{301}Á ");
    let outline = |i: usize| set.glyphs[i].outline.clone().unwrap();
    let a = fonts::glyphs()[usize::from(gid::A)].contours.clone();
    let points = |c: &Vec<(i16, i16, bool)>| c.iter().map(|q| (q.0, q.1)).collect::<Vec<_>>();
    assert_eq!(outline(0), Outline { contours: a.iter().map(|c| polygon(&points(c))).collect() });
    // The O's quadratic curves, as the font draws them: 4 a ring, from the middle of its bottom.
    let o = outline(1);
    assert_eq!(o.contours.len(), 2);
    assert_eq!(o.contours[0].start, p(350.0, 0.0));
    assert_eq!(&o.contours[0].segments[..2], &[Segment::Quad(p(0.0, 0.0), p(0.0, 350.0)), Segment::Quad(p(0.0, 700.0), p(350.0, 700.0))]);
    assert!(o.contours.iter().all(|c| c.segments.len() == 4 && c.segments.iter().all(|s| matches!(s, Segment::Quad(..)))));
    // Á: A, then the accent 260 units to the right.
    let composite = outline(3);
    assert_eq!(composite.contours.len(), 3);
    assert_eq!(&composite.contours[..2], &outline(0).contours[..]);
    assert_eq!(composite.contours[2], polygon(&[(260, 750), (320, 860), (420, 860), (360, 750)]));
    // The space has an outline with no contour.
    assert_eq!(outline(4), Outline::default());
    // A CFF font's cubic curves.
    let cff = line(&open(fonts::cff()), "O");
    let o = cff.glyphs[0].outline.clone().unwrap();
    assert_eq!(o.contours.len(), 2);
    assert_eq!(o.contours[0].start, p(350.0, 0.0));
    assert_eq!(o.contours[0].segments[0], Segment::Cubic(p(543.0, 0.0), p(700.0, 157.0), p(700.0, 350.0)));
    assert_eq!(o.contours[1].start, p(350.0, 100.0));
    assert!(o.contours.iter().all(|c| c.segments.iter().filter(|s| matches!(s, Segment::Cubic(..))).count() == 4));
}

/// What `text` comes to in a damaged font: refused with a code, or the codes of what it said, or a panic.
fn outcome(bytes: Vec<u8>, text: &str) -> Result<Vec<Code>, Code> {
    let font = Font::open(bytes, 0, &Instance::Regular, &mut meter()).map_err(|f| match f {
        Failed::Refused(d) => d.code,
        Failed::Exhausted(_) => Code::BudgetExhausted,
    })?;
    match font.line(text, &mut meter()) {
        Ok(line) => Ok(line.said.iter().map(|d| d.code).collect()),
        Err(Failed::Refused(d)) => Err(d.code),
        Err(Failed::Exhausted(_)) => Err(Code::BudgetExhausted),
    }
}

#[test]
fn req_font_032_a_damaged_font_is_refused_or_its_broken_glyphs_named() {
    let text = "VALLEY ÁO";
    let got: Vec<(&str, Result<Vec<Code>, Code>)> = fonts::hostile().into_iter().map(|(name, bytes)| (name, outcome(bytes, text))).collect();
    let said = |codes: &[Code]| Ok(codes.to_vec());
    let expected: Vec<(&str, Result<Vec<Code>, Code>)> = vec![
        ("composite glyph made of itself", said(&[Code::GlyphNotDrawn])),
        ("composite 200 levels deep", said(&[Code::GlyphNotDrawn])),
        ("composite of 4 x 4,000 components", said(&[Code::GlyphNotDrawn])),
        ("loca past the end of glyf", said(&[Code::GlyphNotDrawn])),
        ("V cut short in glyf", said(&[Code::GlyphNotDrawn])),
        ("contour ends at point 60,000", said(&[])),
        ("cmap with 32,767 segments", said(&[Code::CharacterNotInFont])),
        ("kern with 65,535 pairs", said(&[])),
        ("hhea with no horizontal metrics", said(&[])),
        ("maxp with 65,535 glyphs", said(&[])),
        ("head with 0 units per em", Err(Code::FontNotRead)),
        ("GSUB lookup past its end", said(&[])),
        ("GPOS anchor past its end", said(&[])),
        ("no tables", Err(Code::FontNotRead)),
        ("empty file", Err(Code::FontNotRead)),
    ];
    assert_eq!(got, expected);
}

#[test]
fn diag_sc_w1123_a_glyph_that_cant_be_drawn_is_named_and_left_out() {
    let (_, bytes) = fonts::hostile().into_iter().find(|(name, _)| *name == "composite glyph made of itself").unwrap();
    let set = line(&open(bytes), "VÁV");
    assert_eq!(set.glyphs.iter().map(|g| g.outline.is_some()).collect::<Vec<_>>(), [true, false, true]);
    assert_eq!(xs(&set), [0, 640, 1280]);
    assert_eq!(set.said.len(), 1);
    assert_eq!(set.said[0].severity(), Severity::Warning);
    let expected =
        "warning SC-W1123: Glyph 9 of the font, for `Á` (U+00C1), isn't drawn: the font has no outline for it. It is left out, and its advance kept.";
    assert_eq!(set.said[0].to_string(), expected);
    // A glyph whose data is cut short opens, and says why it can't be drawn.
    let (_, bytes) = fonts::hostile().into_iter().find(|(name, _)| *name == "V cut short in glyf").unwrap();
    let said = line(&open(bytes), "VV").said;
    assert_eq!(said.len(), 1);
    assert_eq!(
        said[0].to_string(),
        "warning SC-W1123: Glyph 2 of the font, for `V` (U+0056), isn't drawn: its outline doesn't read (font data was malformed). It is left out, and its advance kept."
    );
}

#[test]
fn req_font_033_a_line_charges_the_budget_and_the_caps_hold() {
    let font = open(fonts::word());
    // "VA" costs a unit for each character, each glyph and each command: V has a move, 6 lines and a
    // close; A 2 moves, 9 lines and 2 closes.
    let mut spent = meter();
    let before = spent.work_left();
    line_with(&font, "VA", &mut spent).unwrap();
    assert_eq!(before - spent.work_left(), 2 + 2 + 8 + 13);
    // A glyph drawn twice in a line is charged once.
    let mut twice = meter();
    line_with(&font, "VAVA", &mut twice).unwrap();
    assert_eq!(before - twice.work_left(), 4 + 4 + 8 + 13);
    // Too little for the characters, a glyph, or a glyph's commands runs out, and the whole cost doesn't.
    for max_work in [1, 2, 3, 11, 12, 24] {
        let mut meter = Budget { max_stitches: 1, max_work }.meter();
        assert_eq!(line_with(&font, "VA", &mut meter).unwrap_err(), Failed::Exhausted(Exhausted::Work));
    }
    line_with(&font, "VA", &mut Budget { max_stitches: 1, max_work: 25 }.meter()).unwrap();
    // Opening at a named instance charges a unit for each name read and each of its characters: Thin and
    // Regular for Regular, and Bold too for Bold.
    for (instance, cost) in [(Instance::Regular, 5 + 8), (Instance::Named("Bold".to_string()), 5 + 8 + 5)] {
        let mut opened = meter();
        Font::open(fonts::variable(), 0, &instance, &mut opened).unwrap();
        assert_eq!(before - opened.work_left(), cost);
    }
    let mut instances = Budget { max_stitches: 1, max_work: 3 }.meter();
    assert_eq!(
        Font::open(fonts::variable(), 0, &Instance::Named("Bold".to_string()), &mut instances).err(),
        Some(Failed::Exhausted(Exhausted::Work))
    );
    let mut axes = Budget { max_stitches: 1, max_work: 0 }.meter();
    assert_eq!(
        Font::open(fonts::variable(), 0, &Instance::Axes(vec![("wght".to_string(), 500.0)]), &mut axes).err(),
        Some(Failed::Exhausted(Exhausted::Work))
    );
    // The line's length: 1,000 characters are set, 1,001 aren't.
    let longest = "V".repeat(MAX_LINE_CHARS);
    assert_eq!(line(&font, &longest).glyphs.len(), MAX_LINE_CHARS);
    let Err(Failed::Refused(d)) = font.line(&format!("{longest}A"), &mut meter()) else { panic!() };
    assert_eq!(d.to_string(), "error SC-E1125: The line has 1001 characters, more than the 1000 a line may have, so nothing was set.");
    // A glyph's commands: one of more than the cap isn't drawn.
    let mut big = fonts::glyphs();
    let ring: Vec<(i16, i16, bool)> = (0..MAX_GLYPH_COMMANDS as i16).map(|i| (i % 700, (i / 700) * 40, true)).collect();
    big[usize::from(gid::V)].contours = vec![ring];
    let set = line(&open(fonts::sfnt(&fonts::tables(&big, &[]))), "V");
    assert!(set.glyphs[0].outline.is_none());
    assert_eq!(
        set.said[0].message,
        "Glyph 2 of the font, for `V` (U+0056), isn't drawn: it has more than 10000 outline commands. It is left out, and its advance kept."
    );
}

fn line_with(font: &Font, text: &str, meter: &mut Meter) -> Result<Line, Failed> {
    font.line(text, meter)
}

#[test]
fn diag_sc_e1125_a_line_too_long_is_refused() {
    let Err(Failed::Refused(d)) = open(fonts::word()).line(&" ".repeat(2000), &mut meter()) else { panic!() };
    assert_eq!(d.to_string(), "error SC-E1125: The line has 2000 characters, more than the 1000 a line may have, so nothing was set.");
}

#[test]
fn req_font_034_the_font_gives_its_units_per_em_cap_height_and_x_height() {
    let font = open(fonts::word());
    assert_eq!((font.units_per_em(), font.cap_height(), font.x_height()), (1000, Some(700.0), Some(500.0)));
    let mut tables = fonts::word_tables();
    tables.retain(|(tag, _)| tag != b"OS/2");
    let bare = open(fonts::sfnt(&tables));
    assert_eq!((bare.cap_height(), bare.x_height()), (None, None));
    let zero = open(fonts::with(b"OS/2", |d| fonts::poke(d, 86, &[0, 0, 0, 0])));
    assert_eq!((zero.cap_height(), zero.x_height()), (None, None));
}

#[test]
fn req_font_039_the_font_gives_its_line_spacing() {
    // The built fonts ascend 800 units and descend 200, with no line gap.
    assert_eq!(open(fonts::word()).line_spacing(), 1000.0);
    // With a line gap of 90 units in `hhea`, its lines are 1,090 units apart.
    let gapped = fonts::with(b"hhea", |d| fonts::poke(d, 8, &90i16.to_be_bytes()));
    assert_eq!(open(gapped).line_spacing(), 1090.0);
}

/// FNV-1a over a line's glyphs, positions and outline points.
fn digest(line: &Line) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |bytes: &[u8]| {
        for b in bytes {
            hash = (hash ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for g in &line.glyphs {
        for v in [g.glyph as i64, g.cluster as i64, i64::from(g.x), i64::from(g.y), i64::from(g.advance)] {
            add(&v.to_le_bytes());
        }
        for c in g.outline.iter().flat_map(|o| &o.contours) {
            add(&c.start.x.to_le_bytes());
            add(&c.start.y.to_le_bytes());
            for s in &c.segments {
                let points: Vec<FontPoint> = match *s {
                    Segment::Line(a) => vec![a],
                    Segment::Quad(a, b) => vec![a, b],
                    Segment::Cubic(a, b, c) => vec![a, b, c],
                };
                points.iter().for_each(|q| {
                    add(&q.x.to_le_bytes());
                    add(&q.y.to_le_bytes());
                });
            }
        }
    }
    hash
}

#[test]
fn req_font_035_a_line_comes_out_the_same_on_every_computer() {
    let word = line(&open(fonts::word()), "LEVEL VALLEY ÁO\u{301}Z");
    let bold = line(&Font::open(fonts::variable(), 0, &Instance::Named("Bold".to_string()), &mut meter()).unwrap(), "LEVEL VALLEY");
    let cff = line(&open(fonts::cff()), "O O");
    assert_eq!([digest(&word), digest(&bold), digest(&cff)], [5236085591560668452, 7283073385785850558, 10023506709331586431]);
}

#[test]
fn req_font_036_a_line_in_2_directions_says_so() {
    let font = open(fonts::word());
    let both = line(&font, "VALE \u{5D0}\u{5D1}");
    assert_eq!(
        both.said[1].to_string(),
        "warning SC-W1124: The line was shaped left to right, and `א` (U+05D0) begins words written right to left: they stand in the wrong order."
    );
    let back = line(&font, "\u{5D0} VA");
    assert_eq!(
        back.said[1].message,
        "The line was shaped right to left, and `V` (U+0056) begins words written left to right: they stand in the wrong order."
    );
    // One direction, with digits, punctuation and a combining mark, says nothing of it.
    assert!(line(&font, "VA 12, V\u{301}.").said.iter().all(|d| d.code != Code::TextDirectionsMixed));
    let hebrew = line(&font, "\u{5D0}\u{5D1} 12");
    assert!(hebrew.said.iter().all(|d| d.code != Code::TextDirectionsMixed));
}

#[test]
fn diag_sc_w1124_a_line_in_2_directions_is_shaped_in_its_first() {
    let said = line(&open(fonts::word()), "V \u{627}").said;
    assert_eq!(said.iter().map(|d| d.code).collect::<Vec<_>>(), [Code::CharacterNotInFont, Code::TextDirectionsMixed]);
    assert_eq!(said[1].severity(), Severity::Warning);
}

#[test]
fn req_font_030_a_missing_character_in_a_cluster_is_the_one_named() {
    let font = open(fonts::word());
    let said = |text: &str| line(&font, text).said.iter().map(ToString::to_string).collect::<Vec<_>>();
    let lacks = |names: &str| vec![format!("warning SC-W1107: The font has no glyph for {names}. Each is left out, and its place kept.")];
    // harfrust merges a mark's cluster into its base's: the mark the font lacks is named, not its base.
    let grave = line(&font, "L\u{300}");
    assert_eq!(grave.glyphs.iter().map(|g| (g.glyph, g.cluster)).collect::<Vec<_>>(), [(u32::from(gid::L), 0), (0, 0)]);
    assert_eq!(said("L\u{300}"), lacks("`\u{300}` (U+0300)"));
    assert_eq!(said("L\u{301}\u{300}"), lacks("`\u{300}` (U+0300)"));
    // A base the font lacks, with a mark it has.
    assert_eq!(said("Z\u{301}"), lacks("`Z` (U+005A)"));
    // Between the letters of a ligature, which then doesn't form.
    assert_eq!(ids(&line(&font, "LZE")), [gid::L, 0, gid::E].map(u32::from));
    assert_eq!(said("LZE"), lacks("`Z` (U+005A)"));
    // A character the character map sends to glyph 0 is missing too: V's segment's delta, the 6th of 10.
    let to_notdef = open(fonts::with(b"cmap", |d| {
        let at = d.len() - 20 - 2 * 5;
        fonts::poke(d, at, &0u16.wrapping_sub(u16::from(b'V')).to_be_bytes());
    }));
    let v = to_notdef.line("VA", &mut meter()).unwrap();
    assert_eq!(ids(&v), [0, u32::from(gid::A)]);
    assert_eq!(v.said[0].message, "The font has no glyph for `V` (U+0056). Each is left out, and its place kept.");
    // The ligature of L and E made glyph 0: the font maps both, and the place is named.
    let ligature_to_notdef = open(fonts::with(b"GSUB", |d| fonts::poke(d, 74, &0u16.to_be_bytes())));
    let le = ligature_to_notdef.line("VLE", &mut meter()).unwrap();
    assert_eq!(ids(&le), [u32::from(gid::V), 0]);
    let message = "warning SC-W1107: The font gives no glyph for the characters at byte 1, though it has a glyph for each of them: they are left out, and their place kept.";
    assert_eq!(le.said.iter().map(ToString::to_string).collect::<Vec<_>>(), [message]);
}

#[test]
fn req_font_043_a_font_lists_the_characters_it_maps_without_spaces() {
    let font = open(fonts::word());
    // The space is mapped and left out, and so is a character mapped to glyph 0; the accent and Á are in.
    assert_eq!(font.characters(&mut meter()).unwrap(), ['A', 'E', 'L', 'O', 'V', 'Y', '\u{c1}', '\u{301}']);
    let letters = open(fonts::letters());
    assert_eq!(letters.characters(&mut meter()).unwrap(), ['7', 'H', 'i', 's', 'v']);
    // A unit of work for each mapping: the word font maps 9 characters.
    assert!(font.characters(&mut Budget { max_stitches: 1, max_work: 9 }.meter()).is_ok());
    assert!(font.characters(&mut Budget { max_stitches: 1, max_work: 8 }.meter()).is_err());
}

#[test]
fn req_font_055_a_glyphs_advance_is_the_fonts_before_kerning() {
    let font = open(fonts::word());
    // V and A kern by -90 units in a line, and their advances stay the font's.
    assert_eq!(font.advance(u32::from(gid::V)), 640.0);
    assert_eq!(font.advance(u32::from(gid::A)), 640.0);
    assert_eq!(font.advance(u32::from(gid::E)), 540.0);
    assert_eq!(font.advance(u32::from(gid::SPACE)), 260.0);
}
