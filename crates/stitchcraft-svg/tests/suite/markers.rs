//! `REQ-SVG-024`: an automatic element's markers are sewn where a viewer draws them. The files are drawn 1 user
//! unit to the millimetre.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use crate::common;

use common::{automatic, element, ends, ids, warnings};
use stitchcraft_svg::Svg;

/// A marker `id` with `attributes`, a triangle from its origin that points right, 2 long and 2 high.
fn head(id: &str, attributes: &str) -> String {
    format!(r#"<marker id="{id}" overflow="visible" {attributes}><path id="tip" d="M 0 -1 L 2 0 L 0 1 Z" fill="blue"/></marker>"#)
}

/// Where each marker of `read` lies and where its tip points, each to a thousandth.
fn tips(read: &Svg) -> Vec<[(f64, f64); 2]> {
    let round = |v: f64| (v * 1e3).round() / 1e3 + 0.0;
    let heads = read.design.elements().iter().filter(|e| e.id.as_str().contains("/tip"));
    heads
        .map(|head| {
            let points = &ends(head)[0];
            let (a, tip, b) = (points[0], points[1], points[2]);
            let base = (f64::midpoint(a.x(), b.x()), f64::midpoint(a.y(), b.y()));
            [(round(base.0), round(base.1)), (round(tip.x() - base.0), round(tip.y() - base.1))]
        })
        .collect()
}

/// The markers of a path `d`, a millimetre wide, with `attributes`, and the marker `m`, which has `marker`.
fn marked(marker: &str, d: &str, attributes: &str) -> Vec<[(f64, f64); 2]> {
    tips(&automatic(&format!(r#"{}<path id="p" d="{d}" fill="none" stroke="red" {attributes}/>"#, head("m", marker))))
}

const ALL: &str = r##"marker-start="url(#m)" marker-mid="url(#m)" marker-end="url(#m)""##;
const TURNS: &str = r#"orient="auto""#;

#[test]
fn req_svg_024_a_marker_is_sewn_after_its_line_named_after_it() {
    let read = automatic(&format!(
        r##"{}<path id="arrow" d="M 10 10 H 30" fill="none" stroke="red" marker-end="url(#m)"/><rect id="after" width="5" height="5"/>"##,
        head("m", "")
    ));
    assert_eq!(ids(&read), ["svg:arrow:stroke", "svg:arrow/tip:fill", "svg:after:fill"]);
    assert!(read.warnings.is_empty(), "{:?}", warnings(&read));
    let tip = element(&read, "svg:arrow/tip:fill");
    assert!(tip.automatic && tip.thread.color.to_string() == "#0000ff");
    assert_eq!(tips(&read), [[(30.0, 10.0), (2.0, 0.0)]]);
    // One that names nothing, or no marker, draws nothing, and a shape that isn't a line has none.
    for body in [
        r##"<path d="M 0 0 H 9" fill="none" stroke="red" marker-end="url(#none)"/>"##.to_string(),
        r##"<defs><g id="m"><path id="tip" d="M 0 0 H 5 V 5 Z"/></g></defs><path d="M 0 0 H 9" fill="none" stroke="red" marker-end="url(#m)"/>"##
            .to_string(),
        format!(r##"{}<rect width="9" height="9" marker-end="url(#m)"/>"##, head("m", "")),
    ] {
        assert_eq!(automatic(&body).design.elements().len(), 1, "{body}");
    }
    // A line nobody sees may show its markers.
    let bare = automatic(&format!(r##"{}<path d="M 10 10 H 30" fill="none" marker-end="url(#m)"/>"##, head("m", r#"markerUnits="userSpaceOnUse""#)));
    assert_eq!(tips(&bare), [[(30.0, 10.0), (2.0, 0.0)]]);
}

#[test]
fn req_svg_024_the_corners_of_a_line_have_its_markers() {
    let at = |marks: Vec<[(f64, f64); 2]>| marks.into_iter().map(|[at, _]| at).collect::<Vec<_>>();
    let bent = "M 0 0 H 10 V 10 H 20";
    let one = |which: &str| at(marked("", bent, &format!(r##"marker-{which}="url(#m)""##)));
    assert_eq!([one("start"), one("mid"), one("end")], [vec![(0.0, 0.0)], vec![(10.0, 0.0), (10.0, 10.0)], vec![(20.0, 10.0)]]);
    // The first and the last corner first, then those between.
    assert_eq!(at(marked("", bent, ALL)), [(0.0, 0.0), (20.0, 10.0), (10.0, 0.0), (10.0, 10.0)]);
    // A closed line comes back to its first corner. A second subpath's ends lie in the middle of the whole.
    assert_eq!(at(marked("", "M 0 0 H 10 V 10 Z", r##"marker-mid="url(#m)" marker-end="url(#m)""##)), [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)]);
    assert_eq!(at(marked("", "M 0 0 H 10 M 20 0 H 30", r##"marker-mid="url(#m)""##)), [(10.0, 0.0), (20.0, 0.0)]);
    // An arc is one command, however many curves draw it, and so are 2 in a row.
    assert_eq!(at(marked("", "M 0 20 A 20 20 0 0 1 40 20 A 20 20 0 0 1 0 20", r##"marker-mid="url(#m)""##)), [(40.0, 20.0)]);
    // An arc that goes nowhere draws nothing, and takes no corner from what is before it.
    assert_eq!(at(marked("", "M 0 0 A 5 5 0 0 1 10 0 A 5 5 0 0 1 10 0 H 20", r##"marker-mid="url(#m)""##)), [(10.0, 0.0)]);
    // A line, a polyline and a polygon have them too.
    let shape = |shape: &str| at(tips(&automatic(&format!(r##"{}<{shape} stroke="red" fill="none" marker-end="url(#m)"/>"##, head("m", "")))));
    assert_eq!(shape(r#"line x1="1" x2="9" y2="4""#), [(9.0, 4.0)]);
    assert_eq!(shape(r#"polyline points="0,0 5,5 9,4""#), [(9.0, 4.0)]);
    assert_eq!(shape(r#"polygon points="3,2 5,5 9,4""#), [(3.0, 2.0)]);
}

#[test]
fn req_svg_024_a_marker_turns_the_way_its_line_runs() {
    let ways = |marker: &str, d: &str| marked(marker, d, ALL).into_iter().map(|[_, way]| way).collect::<Vec<_>>();
    // Down, right and down again: at a corner, half-way between.
    let half = 2.0_f64.sqrt();
    let half = (half * 1e3).round() / 1e3;
    assert_eq!(ways(TURNS, "M 0 0 V 10 H 10 V 20"), [(0.0, 2.0), (0.0, 2.0), (half, half), (half, half)]);
    // Looking back at the start alone.
    assert_eq!(ways(r#"orient="auto-start-reverse""#, "M 0 0 V 10 H 10"), [(0.0, -2.0), (2.0, 0.0), (half, half)]);
    // By an angle, or not at all.
    assert_eq!(ways(r#"orient="90""#, "M 0 0 H 9"), [(0.0, 2.0); 2]);
    assert_eq!([ways("", "M 0 0 V 9"), ways(r#"orient="odd""#, "M 0 0 V 9")], [vec![(2.0, 0.0); 2], vec![(2.0, 0.0); 2]]);
    // Along the tangents of a curve, the first and the last of its points that differ from its ends.
    assert_eq!(ways(TURNS, "M 0 0 C 0 9 20 0 20 9"), [(0.0, 2.0), (0.0, 2.0)]);
    assert_eq!(ways(TURNS, "M 0 0 C 0 0 0 9 9 9"), [(0.0, 2.0), (2.0, 0.0)]);
    assert_eq!(ways(TURNS, "M 0 0 C 0 9 9 9 9 9"), [(0.0, 2.0), (2.0, 0.0)]);
    assert_eq!(ways(TURNS, "M 0 0 Q 0 9 9 9"), [(0.0, 2.0), (2.0, 0.0)]);
    // A closed line runs on through its first corner, whether it is drawn back there or not.
    let back = [(half, -half), (half, -half)];
    assert_eq!(&ways(TURNS, "M 0 0 H 10 V 10 H 0 Z")[..2], back);
    assert_eq!(&ways(TURNS, "M 0 0 H 10 V 10 H 0 V 0 Z")[..2], back);
    // Right back on itself, it looks aside.
    assert_eq!([ways(TURNS, "M 0 0 H 10 H 0")[2], ways(TURNS, "M 0 0 V 10 V 0")[2]], [(0.0, 2.0), (-2.0, 0.0)]);
    // Along a slant, and back along it at the start.
    assert_eq!(ways(TURNS, "M 0 0 L 12 9"), [(1.6, 1.2); 2]);
    assert_eq!(ways(r#"orient="auto-start-reverse""#, "M 0 0 L 12 9"), [(-1.6, -1.2), (1.6, 1.2)]);
}

#[test]
fn req_svg_024_a_marker_s_size_and_place_are_its_own() {
    let first = |marker: &str, line: &str| marked(marker, "M 10 10 H 30", &format!(r##"marker-start="url(#m)" {line}"##)).first().copied();
    // As many times as large as the line is wide, unless its units are the line's own.
    assert_eq!(first("", r#"stroke-width="3""#), Some([(10.0, 10.0), (6.0, 0.0)]));
    assert_eq!(first(r#"markerUnits="userSpaceOnUse""#, r#"stroke-width="3""#), Some([(10.0, 10.0), (2.0, 0.0)]));
    // Its reference point lies on the corner, a word for a side of its viewport, 3 by 3, or its middle.
    assert_eq!(first(r#"refX="2" refY="1""#, r#"stroke-width="2""#), Some([(6.0, 8.0), (4.0, 0.0)]));
    assert_eq!(first(r#"refX="right" refY="center""#, ""), Some([(7.0, 8.5), (2.0, 0.0)]));
    assert_eq!(first(r#"refX="left" refY="bottom""#, ""), Some([(10.0, 7.0), (2.0, 0.0)]));
    // Its viewBox is fitted to its size, and the reference point is in the viewBox's units.
    assert_eq!(first(r#"markerWidth="8" markerHeight="8" viewBox="0 -2 4 4" refX="2""#, ""), Some([(6.0, 10.0), (4.0, 0.0)]));
    // The shape's own transform draws it too. A marker of no size, or on a line of none, isn't drawn.
    assert_eq!(first("", r#"transform="scale(2)""#), Some([(20.0, 20.0), (4.0, 0.0)]));
    assert_eq!([first(r#"markerWidth="0""#, ""), first(r#"markerHeight="0""#, ""), first("", r#"stroke-width="0""#)], [None; 3]);
    let flat = automatic(&format!(r##"{}<path d="M 0 0 H 9" marker-end="url(#m)" stroke="red" stroke-width="0"/>"##, head("m", "")));
    assert!(flat.warnings.is_empty(), "{:?}", warnings(&flat));
    // A size that is none is 3, and is named.
    let read = automatic(&format!(r##"{}<path id="p" d="M 0 0 H 9" marker-end="url(#m)" stroke="red"/>"##, head("m", r#"markerWidth="wide""#)));
    assert!(warnings(&read)[0].starts_with("warning SC-W0804: The markerWidth of the marker `m` of `p`") && tips(&read).len() == 1);
}

#[test]
fn req_svg_024_a_marker_is_cut_to_its_viewport_unless_it_overflows() {
    let clips = |marker: &str| {
        let body = format!(
            r##"<marker id="m" {marker}><rect id="tip" x="-9" y="-9" width="20" height="20"/></marker><path d="M 10 10 H 30" stroke="red" fill="none" marker-start="url(#m)"/>"##
        );
        let read = automatic(&body);
        let tip = read.design.elements().iter().find(|e| e.id.as_str().contains("/tip")).unwrap();
        tip.clips.iter().map(|clip| clip.points().map(|p| (p.x(), p.y())).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    assert_eq!(clips(""), [vec![(10.0, 10.0), (13.0, 10.0), (13.0, 13.0), (10.0, 13.0)]]);
    assert_eq!(clips(r#"refX="1" markerHeight="2""#), [vec![(9.0, 10.0), (12.0, 10.0), (12.0, 12.0), (9.0, 12.0)]]);
    assert!(clips(r#"style="overflow:visible""#).is_empty());
}

#[test]
fn req_svg_024_a_marker_s_style_is_its_own_and_its_context_the_line_s() {
    let tip = |marker: &str, own: &str, line: &str| {
        let body = format!(
            r##"<g fill="lime" display="none" opacity="0.1">
              <marker id="m" overflow="visible" {marker}><path id="tip" d="M 0 -1 L 2 0 L 0 1 Z" {own}/></marker></g>
            <path id="p" d="M 10 10 H 30" fill="none" stroke="red" marker-end="url(#m)" {line}/>"##
        );
        let read = automatic(&body);
        read.design.elements().iter().find(|e| e.id.as_str() == "svg:p/tip:fill").map(|tip| tip.thread.color.to_string())
    };
    // From the marker and what is round it, though that isn't displayed, and not from the line.
    assert_eq!(tip("", "", "").as_deref(), Some("#00ff00"));
    assert_eq!(tip(r#"fill="blue""#, "", "").as_deref(), Some("#0000ff"));
    assert_eq!(tip("", r#"fill="context-stroke""#, "").as_deref(), Some("#ff0000"));
    // The line's opacity covers its markers, and the marker's own what is in it.
    assert_eq!(tip("", r#"fill="black""#, r#"opacity="0.4""#).as_deref(), Some("#999999"));
    assert_eq!(tip(r#"opacity="0.4""#, r#"fill="black""#, "").as_deref(), Some("#999999"));
    assert_eq!(tip(r#"opacity="0""#, "", ""), None);
}

#[test]
fn req_svg_024_markers_in_markers_end() {
    // One that marks a line in itself is drawn once, as a viewer draws it, and one through another once each.
    let own = r##"<marker id="m" overflow="visible"><path id="tip" d="M 0 -1 L 2 0 L 0 1 Z" marker-start="url(#m)"/></marker><path id="p" d="M 0 9 H 9" stroke="red" fill="none" marker-end="url(#m)"/>"##;
    assert_eq!(ids(&automatic(own)), ["svg:p:stroke", "svg:p/tip:fill"]);
    // 20 markers, each on the line of the one before, end after 16 and say so.
    let chain: String = (0..20)
        .map(|i| format!(r##"<marker id="m{i}" overflow="visible" markerUnits="userSpaceOnUse"><path d="M 0 0 L 1 1 L 0 1" stroke="red" marker-end="url(#m{})"/></marker>"##, i + 1))
        .collect();
    let read = automatic(&format!(r##"{chain}<path id="p" d="M 0 9 H 9" stroke="red" fill="none" marker-end="url(#m0)"/>"##));
    assert!(warnings(&read).iter().any(|said| said.contains("more than 16 clones and markers")), "{:?}", warnings(&read));
    assert_eq!(read.design.elements().len(), 1 + 2 * 16);
}
