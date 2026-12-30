//! Small designs for the engine's conformance cases, and a way to read a plan's shape at a glance.
//!
//! Plan assembly and finalizing are tested through the engine's entry point, `stitchcraft_engine::plan`,
//! on designs of a few straight strokes. The helpers are shared so every case builds them the same way.
//!
//! No stitch type gives its groups threads of their own yet (M10.5): tartan fills will from M10.6 and
//! gradient fills from M10.12. Until then [`threaded`] gives assembly what such a generator would, real
//! groups of needle points each given a thread, and assembles and finalizes them as `plan` does. Every
//! case of an element sewn in several threads starts from it, [`three_threads`] among them.

use stitchcraft_core::{Budget, Code, ElementId, Mm, Point};
use stitchcraft_engine::assemble::{Assembled, assemble};
use stitchcraft_engine::auto::{self, AutoParams, CLEAN_LINES, EXTRA_WIDTH, FILL_OUTLINE, NARROW_ROWS, TURN_FILLS};
use stitchcraft_engine::design::{Cap, Clip, Design, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};
use stitchcraft_engine::finalize::{Finalized, finalize};
use stitchcraft_engine::generate::{approach, generate};
use stitchcraft_engine::generators::{Colour, Neighbours};
use stitchcraft_engine::names::Names;
use stitchcraft_engine::{PlanOutcome, plan};
use stitchcraft_params::ParamSet;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Role, StitchKind, StitchPlan, Thread};

/// A red thread.
pub const RED: Thread = Thread::new(Rgb::new(200, 0, 0));
/// A blue thread.
pub const BLUE: Thread = Thread::new(Rgb::new(0, 0, 200));
/// A green thread.
pub const GREEN: Thread = Thread::new(Rgb::new(0, 160, 0));

/// The point (`x`, `y`).
pub fn p(x: f64, y: f64) -> Point {
    Point::new(x, y).unwrap()
}

/// A straight stroke `id` from `from` along x for `length` mm, sewn with `thread` and the parameters
/// `params` (Ink/Stitch keys and values).
pub fn line(id: &str, from: (f64, f64), length: f64, thread: &Thread, params: &[(&str, &str)]) -> Element {
    stroke(id, &[(from, length)], thread, params)
}

/// A stroke `id` of straight subpaths, each from a point along x for a length.
pub fn stroke(id: &str, parts: &[((f64, f64), f64)], thread: &Thread, params: &[(&str, &str)]) -> Element {
    let subpaths =
        parts.iter().map(|&((x, y), length)| Subpath { start: p(x, y), segments: vec![Segment::Line(p(x + length, y))], closed: false }).collect();
    along(id, Path { subpaths }, thread, params)
}

/// A stroke `id` along `path`, sewn with `thread` and the parameters `params`.
pub fn along(id: &str, path: Path, thread: &Thread, params: &[(&str, &str)]) -> Element {
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::stroke(path),
        thread: thread.clone(),
        params: params.iter().copied().collect::<ParamSet>(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// `element`, a stroke, drawn `width` millimetres wide: how wide a satin column drawn as one path is.
pub fn widened(element: Element, width: f64) -> Element {
    let Shape::Stroke { path, join, cap, .. } = element.shape else { panic!("`{}` is not a stroke", element.id) };
    Element { shape: Shape::Stroke { path, width: Mm::new(width).unwrap(), join, cap }, ..element }
}

/// `element`, a stroke, ending with `cap` where its open subpaths end.
pub fn capped(element: Element, cap: Cap) -> Element {
    let Shape::Stroke { path, width, join, .. } = element.shape else { panic!("`{}` is not a stroke", element.id) };
    Element { shape: Shape::Stroke { path, width, join, cap }, ..element }
}

/// `element` cut to one clip more: the area the rings `parts` bound by the nonzero rule, as a clip path
/// round it cuts it (`REQ-GEN-005`).
pub fn clipped(element: Element, parts: &[&[(f64, f64)]]) -> Element {
    let mut clips = element.clips;
    clips.push(Clip::of(rings(parts), FillRule::NonZero));
    Element { clips, ..element }
}

/// `element` as a shape that StitchCraft digitizes ([`Element::automatic`]), without the outline round its
/// fills unless it sets `auto_fill_outline` itself (`REQ-AUTO-051`), and with its narrow parts sewn as satin
/// columns and lines, as the rules choose, unless it sets `auto_narrow_rows` itself (`REQ-AUTO-226`), and its lines
/// sewn whole, unless it sets `auto_clean_lines` itself (`REQ-AUTO-258`), and the needle on its drawn edge, unless it sets
/// `auto_extra_width_mm` itself (`REQ-AUTO-270`): so its elements lie where it is drawn. The cases
/// of the rules for a shape and its neighbours draw their shapes so, and then read only the elements those
/// shapes sew as. A case of the outline draws its shapes with [`outlined`], a case of the rows with
/// [`in_rows`], and a case of satin columns with every other rule at its default with [`columns`].
pub fn automatic(element: Element) -> Element {
    let mut element = columns(element);
    if element.params.get(FILL_OUTLINE).is_none() {
        element.params.set(FILL_OUTLINE, "false");
    }
    whole_lines(on_the_edge(element))
}

/// `element` with the needle on its drawn edge, half a thread, 0.2 mm, of its thread past it, unless it sets
/// `auto_extra_width_mm` itself (`REQ-AUTO-270`).
pub fn on_the_edge(mut element: Element) -> Element {
    if element.params.get(EXTRA_WIDTH).is_none() {
        element.params.set(EXTRA_WIDTH, "0.2");
    }
    element
}

/// The setting that sends a column's needle 0.4 mm past its rails (`REQ-AUTO-270`): what the cases of the rules that lie
/// on 2 columns' stitches meeting there sew with, as every column did before M13.137.
pub const PAST_THE_RAILS: (&str, &str) = (EXTRA_WIDTH, "0.6");

/// `element` with its lines sewn whole, and its fill whole under the lines on it, unless
/// it sets `auto_clean_lines` itself (`REQ-AUTO-258`): as the cases measured before that rule were.
pub fn whole_lines(mut element: Element) -> Element {
    if element.params.get(CLEAN_LINES).is_none() {
        element.params.set(CLEAN_LINES, "false");
    }
    element
}

/// `element` with its fills in level rows whatever it touches (`auto_turn_fills` off, `REQ-AUTO-280`): for the cases
/// whose numbers were measured on level rows.
pub fn level(mut element: Element) -> Element {
    element.params.set(TURN_FILLS, "false");
    element
}

/// `element` as a shape without settings that StitchCraft digitizes ([`Element::automatic`]): each rule's
/// setting at its default, the outline round its fills and the rows of its narrow parts among them.
pub fn outlined(element: Element) -> Element {
    Element { automatic: true, ..element }
}

/// `element` as a shape that StitchCraft digitizes with its narrow parts sewn as satin columns and lines, as
/// the rules choose, unless it sets `auto_narrow_rows` itself (`REQ-AUTO-226`).
pub fn columns(mut element: Element) -> Element {
    if element.params.get(NARROW_ROWS).is_none() {
        element.params.set(NARROW_ROWS, "false");
    }
    Element { automatic: true, ..element }
}

/// `element` as a shape that StitchCraft digitizes ([`Element::automatic`]), its narrow parts sewn as rows
/// (`auto_narrow_rows` at its default, `REQ-AUTO-226`), without the outline round its fills unless it sets
/// `auto_fill_outline` itself.
pub fn in_rows(mut element: Element) -> Element {
    if element.params.get(FILL_OUTLINE).is_none() {
        element.params.set(FILL_OUTLINE, "false");
    }
    Element { automatic: true, ..element }
}

/// `elements` as a design that sews no base layer (`REQ-AUTO-028`): the lowest automatic one turns
/// `auto_base_layer` off, and the design goes by its settings. The cases of the rules for a shape and its
/// neighbours draw their shapes so, and then read only the elements those shapes sew as.
pub fn unbased(mut elements: Vec<Element>) -> Vec<Element> {
    if let Some(lowest) = elements.iter_mut().find(|element| element.automatic) {
        lowest.params.set("auto_base_layer", "false");
    }
    elements
}

/// `elements` as a design that sews no outline round its fills (`REQ-AUTO-051`): the lowest automatic one
/// turns `auto_fill_outline` off, and the design goes by its settings. The cases that read which stitches a
/// picture's shapes sew as draw it so.
pub fn plain(mut elements: Vec<Element>) -> Vec<Element> {
    if let Some(lowest) = elements.iter_mut().find(|element| element.automatic) {
        lowest.params.set(FILL_OUTLINE, "false");
    }
    elements
}

/// The settings of the rules that automatic digitizing goes by for a shape that sets none, each its
/// default (`REQ-AUTO-020`).
pub fn rules() -> AutoParams {
    auto::rules(&ParamSet::new()).unwrap()
}

/// How far past a drawn edge the needle goes down by default, but on a shape made [`automatic`] or [`on_the_edge`], in
/// millimetres (`REQ-AUTO-270`): the thread lies half its 0.4 mm to each side of the needle, and ends the rules' extra
/// width past the edge. Less than 0: inside the edge.
pub fn needle_past() -> f64 {
    ((rules().auto_extra_width_mm.get() - 0.2) * 1000.0).round() / 1000.0
}

/// A path of open polylines, one subpath through each list of points. A list of one point is a subpath
/// that does not move.
pub fn polylines(parts: &[&[(f64, f64)]]) -> Path {
    subpaths(parts, false)
}

/// A path of closed subpaths, one through each list of points: a fill's outline and holes.
pub fn rings(parts: &[&[(f64, f64)]]) -> Path {
    subpaths(parts, true)
}

/// A path of straight subpaths, one through each list of points, `closed` or open.
fn subpaths(parts: &[&[(f64, f64)]], closed: bool) -> Path {
    let subpaths = parts
        .iter()
        .filter_map(|points| {
            let (&(x, y), rest) = points.split_first()?;
            Some(Subpath { start: p(x, y), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed })
        })
        .collect();
    Path { subpaths }
}

/// The letters [`letter`] draws.
pub const LETTERS: [char; 3] = ['T', 'H', 'E'];

/// The outline of the letter `letter`, one of [`LETTERS`], `height` mm tall and 0.6 of that wide, drawn in
/// strokes `width` mm wide from the origin: a shape for automatic digitizing's property tests, and for the
/// Ink/Stitch differential's centre lines.
pub fn letter(letter: char, height: f64, width: f64) -> Vec<(f64, f64)> {
    let (h, w, wide) = (height, width, 0.6 * height);
    let (above, below) = (h / 2.0 - w / 2.0, h / 2.0 + w / 2.0);
    match letter {
        'T' => {
            let (left, right) = (wide / 2.0 - w / 2.0, wide / 2.0 + w / 2.0);
            vec![(0.0, 0.0), (wide, 0.0), (wide, w), (right, w), (right, h), (left, h), (left, w), (0.0, w)]
        }
        'H' => vec![
            (0.0, 0.0),
            (w, 0.0),
            (w, above),
            (wide - w, above),
            (wide - w, 0.0),
            (wide, 0.0),
            (wide, h),
            (wide - w, h),
            (wide - w, below),
            (w, below),
            (w, h),
            (0.0, h),
        ],
        'E' => {
            let middle = 0.8 * wide;
            vec![
                (0.0, 0.0),
                (wide, 0.0),
                (wide, w),
                (w, w),
                (w, above),
                (middle, above),
                (middle, below),
                (w, below),
                (w, h - w),
                (wide, h - w),
                (wide, h),
                (0.0, h),
            ]
        }
        other => panic!("no letter {other}"),
    }
}

/// A fill `id` of the rings `parts`, filled by the nonzero rule, sewn with `thread` and the parameters
/// `params`.
pub fn fill(id: &str, parts: &[&[(f64, f64)]], thread: &Thread, params: &[(&str, &str)]) -> Element {
    Element {
        id: ElementId::new(id).unwrap(),
        name: None,
        shape: Shape::Fill { path: rings(parts), rule: FillRule::NonZero, gradient: None },
        thread: thread.clone(),
        params: params.iter().copied().collect::<ParamSet>(),
        automatic: false,
        lettered: None,
        hints: Hints::default(),
        clips: Vec::new(),
    }
}

/// `elements` planned for the reference machine, the design's origin where the coordinates are, so
/// positions read as drawn.
pub fn planned(elements: Vec<Element>) -> PlanOutcome {
    planned_with(elements, DesignSettings { origin: Some(p(0.0, 0.0)), ..DesignSettings::default() })
}

/// `elements` planned for the reference machine with `settings`.
pub fn planned_with(elements: Vec<Element>, settings: DesignSettings) -> PlanOutcome {
    plan(&Design::new(elements, settings).unwrap(), REFERENCE, &Budget::DEFAULT)
}

/// `design` planned for the reference machine with its stitches where it draws its shapes: planned with its
/// origin at the middle of its shapes, which the hoop holds, and moved back by it. A machine file has its
/// origin there, which moves every stitch by the same amount.
pub fn in_place(design: &Design) -> PlanOutcome {
    let Some(bounds) = design.bounds() else { return plan(design, REFERENCE, &Budget::DEFAULT) };
    let middle = p((bounds.min().x() + bounds.max().x()) / 2.0, (bounds.min().y() + bounds.max().y()) / 2.0);
    // The design's marks and guides go with it (`REQ-AUTO-104`, `REQ-AUTO-109`).
    let mut centred = Design::new(design.elements().to_vec(), DesignSettings { origin: Some(middle), ..design.settings }).unwrap();
    centred.marks.clone_from(&design.marks);
    centred.guides.clone_from(&design.guides);
    let mut outcome = plan(&centred, REFERENCE, &Budget::DEFAULT);
    for stitch in outcome.plan.iter_mut().flat_map(|plan| &mut plan.blocks).flat_map(|block| &mut block.stitches) {
        stitch.at = p(stitch.at.x() + middle.x(), stitch.at.y() + middle.y());
    }
    outcome
}

/// The colour of a group sewn in `thread` that ends a colour block, which a trim follows when its
/// element's `trim_after` is on (`REQ-ASM-007`).
pub fn block(thread: &Thread) -> Colour {
    Colour { thread: Some(thread.clone()), ends_block: true }
}

/// The colour of a group sewn in `thread`, or in its element's for `None`, that ends no colour block, as a
/// tartan's underlay ends none.
pub fn within(thread: Option<&Thread>) -> Colour {
    Colour { thread: thread.cloned(), ends_block: false }
}

/// What a design of `elements`, in the order they sew, plans to for the reference machine with `settings`
/// when each element's groups have the colours given with it, by their place, as a generator of several
/// threads gives them (`REQ-ASM-006`): each element generated as `plan` generates it, between its
/// neighbours, then assembled and finalized. No order is chosen, and the plan's origin is where the
/// coordinates are unless `settings` gives one.
pub fn threaded(elements: &[(Element, Vec<Colour>)], settings: DesignSettings) -> PlanOutcome {
    let settings = DesignSettings { origin: settings.origin.or(Some(p(0.0, 0.0))), ..settings };
    let budget = Budget::DEFAULT;
    let (mut generated, mut diagnostics, mut needle) = (Vec::new(), Vec::new(), None);
    for (i, (element, colours)) in elements.iter().enumerate() {
        let next = elements.get(i + 1).and_then(|(next, _)| approach(next, &settings, &budget));
        let generation = generate(element, &settings, REFERENCE, &Neighbours { needle, next }, &budget);
        diagnostics.extend(generation.diagnostics);
        let Some(mut sewn) = generation.generated else { continue };
        sewn.colours = colours.clone();
        needle = sewn.groups.iter().rev().find_map(|group| group.last().copied()).or(needle);
        generated.push((element, sewn));
    }
    let mut meter = budget.meter();
    let Some(Assembled { plan, warnings, shortest }) = assemble(&generated, &settings, &mut meter).unwrap() else {
        return PlanOutcome { plan: None, diagnostics, names: Names::default(), laid: None };
    };
    diagnostics.extend(warnings);
    let Finalized { plan, diagnostics: finalized } = finalize(plan, REFERENCE, &settings, &shortest, &mut meter).unwrap();
    diagnostics.extend(finalized);
    PlanOutcome { plan, diagnostics, names: Names::default(), laid: None }
}

/// The plan of one element sewn in 3 threads, red, green and blue, as a linear gradient fill of 3 stops is
/// sewn: a stroke of 3 lines 10 mm long, 5 mm apart, one in each thread, trimmed after each colour block
/// (`REQ-ASM-006`, `REQ-ASM-007`). Its shape is `J L4 S5 L4 T | J L4 S5 L4 T | J L4 S5 L4 T`.
pub fn three_threads() -> StitchPlan {
    let lines = stroke("gradient", &[((0.0, 0.0), 10.0), ((0.0, 5.0), 10.0), ((0.0, 10.0), 10.0)], &RED, &[("trim_after", "true")]);
    threaded(&[(lines, vec![block(&RED), block(&GREEN), block(&BLUE)])], DesignSettings::default()).plan.unwrap()
}

/// The plan in words: `J` a jump, `S` a stitch, `L` a lock stitch, `T` a trim, `P` a stop and `|` a thread
/// change, runs of stitches with their length (`S5`: five stitches).
pub fn shape(plan: &StitchPlan) -> String {
    let mut words: Vec<String> = Vec::new();
    for (i, block) in plan.blocks.iter().enumerate() {
        if i > 0 {
            words.push("|".to_string());
        }
        for stitch in &block.stitches {
            let symbol = match (stitch.kind, stitch.origin.role) {
                (StitchKind::Jump, _) => "J",
                (StitchKind::Normal, Role::Lock) => "L",
                (StitchKind::Normal, _) => "S",
                (StitchKind::Trim, _) => "T",
                (StitchKind::Stop, _) => "P",
            };
            let count = words.last().and_then(|w| w.strip_prefix(symbol)).filter(|_| matches!(symbol, "S" | "L")).and_then(|n| n.parse::<u32>().ok());
            match (count, words.last_mut()) {
                (Some(n), Some(word)) => *word = format!("{symbol}{}", n + 1),
                _ => words.push(if matches!(symbol, "S" | "L") { format!("{symbol}1") } else { symbol.to_string() }),
            }
        }
    }
    words.join(" ")
}

/// The shape of `outcome`'s plan, which must exist.
pub fn shape_of(outcome: &PlanOutcome) -> String {
    shape(outcome.plan.as_ref().unwrap())
}

/// `outcome`'s diagnostics as people read them, but for the rule that each automatic shape sewed by
/// (`SC-I0912`): every automatic shape says one, and [`rules_said`] gives them.
pub fn messages(outcome: &PlanOutcome) -> Vec<String> {
    outcome.diagnostics.iter().filter(|said| said.code != Code::AutoRule).map(ToString::to_string).collect()
}

/// The rule that each automatic shape of `outcome`'s design sewed by, as `SC-I0912` says it: the shape's id,
/// then what is said.
pub fn rules_said(outcome: &PlanOutcome) -> Vec<(String, String)> {
    let said = outcome.diagnostics.iter().filter(|said| said.code == Code::AutoRule);
    said.map(|said| (said.element.as_ref().map(ToString::to_string).unwrap_or_default(), said.message.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_count_runs_of_stitches() {
        let one = planned(vec![line("a", (0.0, 0.0), 10.0, &RED, &[])]);
        assert_eq!(shape_of(&one), "J L4 S5 L4");
        let two = planned(vec![
            line("a", (0.0, 0.0), 10.0, &RED, &[("trim_after", "true")]),
            line("b", (0.0, 5.0), 10.0, &BLUE, &[("stop_after", "true")]),
        ]);
        assert_eq!(shape_of(&two), "J L4 S5 L4 T | J L4 S5 L4 P");
        assert_eq!(messages(&two), Vec::<String>::new());
    }
}
