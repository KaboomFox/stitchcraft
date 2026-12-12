//! Each glyph of a font file routed inside it, decided alone (M15.8, `REQ-FONT-050` to `REQ-FONT-052`;
//! `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A glyph's route is known to sew better than its digitized stitches only from a plan of it: its
//! runs lay thread, and the thickness of a plan says where that is too much (`auto::glyphs::guard`). A glyph
//! is digitized once, alone in its frame, and sews the same wherever it stands (`REQ-FONT-047`), so it is
//! routed and planned there too, once, and no neighbour changes its route.
//!
//! **The rule.** A glyph is planned as digitized first. One without a jump inside it keeps its stitches
//! exactly. Else it is routed once (`auto::glyphs::inside`) and planned: the pieces that come near the outline
//! outside the glyph's advance (`auto::glyphs::overhang`) or that the thickness refuses, read on grids the
//! routed and the digitized glyph share (`auto::glyphs::guard`), are left out, `SC-W1131` says so, and the
//! glyph is planned once more without them. The route is kept when it jumps fewer times than the digitized
//! stitches, sews no more thread near the outline outside the advance and, on every shared grid, has no more
//! spots at the cap's level and no higher thickest spot at or above it (`auto::glyphs::kept`); else the glyph
//! sews as digitized. A glyph is planned at most 3 times, and a plan of the route that no longer jumps fewer
//! times is not read further.

use std::borrow::Cow;
use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Point, Rect};
use stitchcraft_plan::thickness::Thickness;
use stitchcraft_plan::{MachineProfile, StitchPlan};

use super::from_sewing;
use crate::auto::glyphs::{guard, inside, kept, overhang};
use crate::auto::{Sewing, rules, thick};
use crate::design::{Design, DesignSettings, Frame, Lettered};

/// What `one`, the design of a glyph alone in its frame, sews from `sewn`, what digitizing made of it,
/// planned for `profile` within `budget`, as the module's docs say.
pub(super) fn decided(one: &Design, sewn: Sewing<'static>, profile: &MachineProfile, budget: &Budget) -> Sewing<'static> {
    let Some(glyph) = one.elements().first() else { return sewn };
    if !rules(&glyph.params).is_some_and(|rules| rules.auto_glyph_route) {
        return sewn;
    }
    let Some(held) = sewn.limits.or_else(thick::by_default) else { return sewn };
    let cap = held.cap;
    // The plans compared are planned from one point of the frame, the middle of the glyph's outline, where
    // each would else be moved by the middle of its own stitches: so they lie on the same grids, laid from the
    // glyph's pen point, the frame's (0, 0).
    let Some(Lettered::Glyph(frame)) = &glyph.lettered else { return sewn };
    let Some((middle, pen)) = middle_and_pen(frame) else { return sewn };
    let Some(placed) = placed(one, middle) else { return sewn };
    let Some(digitized) = from_sewing(&placed, sewn.clone(), profile, budget).0.plan else { return sewn };
    let jumped = kept::jumps(&digitized, &mut budget.meter()).unwrap_or(0);
    if jumped == 0 {
        return sewn;
    }
    let Ok(stretches) = overhang::stretches(frame, middle, &mut budget.meter()) else { return sewn };
    let Some((before, digitized)) = measured(&digitized, (cap, pen, &stretches), budget) else { return sewn };
    let Some((elements, joins)) = inside::routed(&sewn.elements, glyph, &one.settings, budget) else { return sewn };
    let mut routed = with(&sewn, elements);
    // Each plan of the route is read only while it still jumps fewer times than the glyph as digitized: the
    // pieces the rules leave out add jumps.
    let fewer = |plan: &StitchPlan| jumps_fewer(plan, jumped, budget);
    let Some(plan) = from_sewing(&placed, routed.clone(), profile, budget).0.plan.filter(fewer) else { return sewn };
    let Some((mut after, measures)) = measured(&plan, (cap, pen, &stretches), budget) else { return sewn };
    let Ok(overhang) = overhang::refused(&plan, &joins, &stretches, &mut budget.meter()) else { return sewn };
    let Ok(refused) = guard::refused(&plan, (measures, &digitized), &joins, (cap, overhang), &mut budget.meter()) else { return sewn };
    // EXPERIMENT (x/small-letters): what the route made, which of it the route added, and what was refused.
    #[allow(clippy::disallowed_methods, clippy::print_stderr)]
    if std::env::var("SC_X_DEBUG").is_ok() {
        let added: Vec<&str> = joins.iter().map(|join| join.id.as_str()).collect();
        let made: Vec<String> = routed.elements.iter().map(|e| format!("{}:{:?}", e.id.as_str(), Rect::around(e.shape.path().points()).map(|b| ((b.min().x() * 100.0).round() / 100.0, (b.min().y() * 100.0).round() / 100.0, (b.max().x() * 100.0).round() / 100.0, (b.max().y() * 100.0).round() / 100.0)))).collect();
        eprintln!("ROUTE\t{}\tmade {made:?}\tadded {added:?}\trefused {refused:?}", glyph.id.as_str());
    }
    if !refused.is_empty() {
        routed.elements.to_mut().retain(|element| !refused.contains(&element.id));
        let again = from_sewing(&placed, routed.clone(), profile, budget).0.plan.filter(fewer);
        let Some((read, _)) = again.and_then(|plan| measured(&plan, (cap, pen, &stretches), budget)) else {
            return with_kept_jumps(sewn, &glyph.id, refused.len());
        };
        after = read;
    }
    let chosen = if after.better_than(&before, cap) { routed } else { sewn };
    if refused.is_empty() { chosen } else { with_kept_jumps(chosen, &glyph.id, refused.len()) }
}

/// The most thread on a spot of `sewn`, what `one`, the design of a glyph alone in its frame, sews, in fills,
/// and the warning's limit of thread (`auto_thick_warn_fills`): `sewn` planned for `profile` within `budget` from the middle of the glyph's outline, as
/// [`decided`] plans it, and read on the shared grids laid from its pen point (`kept::on_grids`). `None` where
/// it can't be planned or read (`REQ-FONT-062`).
pub(super) fn thickest(one: &Design, sewn: &Sewing<'static>, profile: &MachineProfile, budget: &Budget) -> Option<(f64, f64)> {
    let held = sewn.limits.or_else(thick::by_default)?;
    let (cap, limit) = (held.cap, held.limits.warn_fills);
    let frame = one.elements().first().and_then(|glyph| if let Some(Lettered::Glyph(frame)) = &glyph.lettered { Some(frame) } else { None })?;
    let (middle, pen) = middle_and_pen(frame)?;
    let plan = from_sewing(&placed(one, middle)?, sewn.clone(), profile, budget).0.plan?;
    let (grids, _) = kept::on_grids(&plan, cap, pen, &mut budget.meter()).ok()??;
    Some((grids.iter().map(|grid| grid.most).fold(0.0, f64::max), limit))
}

/// The middle of `frame`'s outline, which the plans compared are planned from, and the glyph's pen point, the
/// frame's (0, 0), seen from there.
fn middle_and_pen(frame: &Frame) -> Option<(Point, Point)> {
    let middle = Rect::around(frame.outline().points()).map(Rect::center)?;
    let pen = Point::new(-middle.x(), -middle.y()).ok()?;
    Some((middle, pen))
}

/// `one`, the design of a glyph alone in its frame, planned from `middle`.
fn placed(one: &Design, middle: Point) -> Option<Design> {
    Design::new(one.elements().to_vec(), DesignSettings { origin: Some(middle), ..one.settings }).ok()
}

/// Whether `plan` jumps fewer times than `jumped`, within `budget`'s work.
fn jumps_fewer(plan: &StitchPlan, jumped: usize, budget: &Budget) -> bool {
    kept::jumps(plan, &mut budget.meter()).is_ok_and(|jumps| jumps < jumped)
}

/// How `plan`, a glyph alone, sews against `cap` on the shared grids laid from its pen point `pen`, near
/// `stretches`, the outline outside its advance (`overhang::stretches`), and its measures on those grids.
fn measured(plan: &StitchPlan, (cap, pen, stretches): (f64, Point, &[(Point, Point)]), budget: &Budget) -> Option<(kept::Sewn, Vec<Thickness>)> {
    let mut meter = budget.meter();
    let jumps = kept::jumps(plan, &mut meter).ok()?;
    let near = overhang::near(plan, stretches, &mut meter).ok()?;
    let (grids, measures) = kept::on_grids(plan, cap, pen, &mut meter).ok()??;
    Some((kept::Sewn { jumps, grids, near }, measures))
}

/// `sewing` with `SC-W1131` for the glyph `glyph`, `count` of whose route's pieces were left out.
fn with_kept_jumps(mut sewing: Sewing<'static>, glyph: &ElementId, count: usize) -> Sewing<'static> {
    sewing.diagnostics.push(kept_jumps(glyph, count));
    sewing
}

/// `sewn` with `elements` in place of its own, each new one made by digitizing.
fn with(sewn: &Sewing<'static>, elements: Vec<crate::design::Element>) -> Sewing<'static> {
    let had: BTreeSet<&ElementId> = sewn.elements.iter().map(|element| &element.id).collect();
    let mut made = sewn.made.clone();
    made.extend(elements.iter().filter(|element| !had.contains(&element.id)).map(|element| element.id.clone()));
    Sewing { elements: Cow::Owned(elements), made, ..sewn.clone() }
}

/// `SC-W1131` for the glyph `glyph`, `count` of whose route's pieces were left out.
fn kept_jumps(glyph: &ElementId, count: usize) -> Diagnostic {
    let message = format!(
        "The glyph `{}` keeps a jump where {count} piece(s) of its route would lay too much thread, or thread where a neighbouring glyph sews, so the jump threads are to be cut after sewing.",
        glyph.as_str()
    );
    Diagnostic::new(Code::GlyphJumpKept, message).with_element(glyph.clone())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use stitchcraft_params::ParamSet;
    use stitchcraft_plan::profiles::REFERENCE;
    use stitchcraft_plan::{Rgb, Thread};

    use super::*;
    use crate::auto::glyphs::Framed;
    use crate::design::{Element, FillRule, Hints, Path, Segment, Shape, Subpath};

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    fn line(points: &[(f64, f64)], closed: bool) -> Subpath {
        let (first, rest) = points.split_first().unwrap();
        Subpath { start: p(first.0, first.1), segments: rest.iter().map(|&(x, y)| Segment::Line(p(x, y))).collect(), closed }
    }

    fn element(id: &str, shape: Shape) -> Element {
        Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape,
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params: ParamSet::default(),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        }
    }

    /// A running stitch through `points`.
    fn run(id: &str, points: &[(f64, f64)]) -> Element {
        element(id, Shape::stroke(Path { subpaths: vec![line(points, false)] }))
    }

    /// The glyph `g` of the rings `rings`, alone in its frame at (0, 0) whose advance is `advance`, routed inside it.
    fn glyph(rings: &[&[(f64, f64)]], advance: f64) -> Element {
        let path = Path { subpaths: rings.iter().map(|ring| line(ring, true)).collect() };
        let frame = Frame::new(p(0.0, 0.0), [1.0, 0.0], Arc::new(path.clone())).unwrap().with_advance(advance);
        let mut glyph = element("g", Shape::Fill { path, rule: FillRule::NonZero, gradient: None });
        glyph.automatic = true;
        glyph.lettered = Some(Lettered::Glyph(frame));
        glyph.params.set(crate::auto::GLYPH_ROUTE, "true");
        glyph
    }

    /// What digitizing made: `elements`, of which those named in `made`.
    fn sewing(elements: Vec<Element>, made: &[&str]) -> Sewing<'static> {
        Sewing {
            elements: Cow::Owned(elements),
            diagnostics: Vec::new(),
            base: Vec::new(),
            limits: thick::by_default(),
            made: made.iter().map(|id| ElementId::new(*id).unwrap()).collect(),
            leaning: BTreeSet::new(),
            once: None,
            framed: Framed::default(),
            crowding: Default::default(),
        }
    }

    fn ids(sewing: &Sewing<'_>) -> Vec<String> {
        sewing.elements.iter().map(|element| element.id.as_str().to_string()).collect()
    }

    #[test]
    fn req_font_050_the_plans_compared_are_planned_from_the_middle_of_the_outline() {
        let ring: &[(f64, f64)] = &[(1.5, -0.5), (9.5, -0.5), (9.5, -12.5), (4.25, -9.0), (1.5, -12.5)];
        let glyph = glyph(&[ring], 7.75);
        let Some(Lettered::Glyph(frame)) = &glyph.lettered else { panic!("a glyph") };
        assert_eq!(middle_and_pen(frame), Some((p(5.5, -6.5), p(-5.5, 6.5))));
        let one = Design::new(vec![glyph.clone()], DesignSettings::default()).unwrap();
        let placed = placed(&one, p(5.5, -6.5)).unwrap();
        assert_eq!(placed.settings, DesignSettings { origin: Some(p(5.5, -6.5)), ..one.settings });
        assert_eq!(placed.elements(), one.elements());
    }

    #[test]
    fn req_font_052_a_plan_of_the_route_is_read_only_while_it_jumps_fewer_times() {
        let one =
            Design::new(vec![run("a", &[(1.5, -3.0), (4.5, -3.0)]), run("b", &[(14.5, -7.0), (17.5, -7.0)])], DesignSettings::default()).unwrap();
        let plan = crate::plan(&one, REFERENCE, &Budget::DEFAULT).plan.unwrap();
        let jumps = kept::jumps(&plan, &mut Budget::DEFAULT.meter()).unwrap();
        assert!(jumps > 0);
        assert!(jumps_fewer(&plan, jumps + 1, &Budget::DEFAULT));
        assert!(!jumps_fewer(&plan, jumps, &Budget::DEFAULT));
        assert!(!jumps_fewer(&plan, jumps - 1, &Budget::DEFAULT));
    }

    #[test]
    fn req_font_062_a_glyph_is_read_at_its_most_thread_on_the_shared_grids() {
        let ring: &[(f64, f64)] = &[(1.5, -0.5), (3.5, -0.5), (3.5, -12.5), (1.5, -12.5)];
        let glyph = glyph(&[ring], 4.25);
        let one = Design::new(vec![glyph.clone()], DesignSettings::default()).unwrap();
        // The stem's middle sewn 3 times over.
        let own = || vec![run("a1", &[(2.5, -11.5), (2.5, -1.5)]), run("a2", &[(2.5, -1.5), (2.5, -11.5)]), run("a3", &[(2.5, -11.5), (2.5, -1.5)])];
        let (most, limit) = thickest(&one, &sewing(own(), &[]), REFERENCE, &Budget::DEFAULT).unwrap();
        assert_eq!(limit, 4.0);
        let cap = 3.25;
        let Some(Lettered::Glyph(frame)) = &glyph.lettered else { panic!("a glyph") };
        let (middle, pen) = middle_and_pen(frame).unwrap();
        let plan = from_sewing(&placed(&one, middle).unwrap(), sewing(own(), &[]), REFERENCE, &Budget::DEFAULT).0.plan.unwrap();
        let grids = kept::on_grids(&plan, cap, pen, &mut Budget::DEFAULT.meter()).unwrap().unwrap().0;
        let highest = grids.iter().map(|grid| grid.most).fold(0.0, f64::max);
        assert!(most > 1.0, "{most}");
        assert_eq!(most, highest);
        // A design whose first element is no glyph isn't read.
        let plain = Design::new(own(), DesignSettings::default()).unwrap();
        assert_eq!(thickest(&plain, &sewing(own(), &[]), REFERENCE, &Budget::DEFAULT), None);
    }

    #[test]
    fn req_font_050_the_pieces_a_route_adds_are_marked_as_made_by_digitizing() {
        let (a, b, c) = (run("a", &[(1.5, -3.0), (4.5, -3.0)]), run("b", &[(1.5, -5.0), (4.5, -5.0)]), run("c", &[(1.5, -7.0), (4.5, -7.0)]));
        let sewn = sewing(vec![a.clone(), b], &["a"]);
        let routed = with(&sewn, vec![a, c]);
        assert_eq!(ids(&routed), ["a", "c"]);
        assert_eq!(routed.made, BTreeSet::from([ElementId::new("a").unwrap(), ElementId::new("c").unwrap()]));
    }

    #[test]
    fn req_font_051_a_route_without_its_refused_pieces_is_kept_where_it_still_sews_better() {
        // A U left of the advance, whose arms a run along its foot joins, and a narrow bar past it, whose 2
        // lines a run would join within reach of its outline there: that run is left out, `SC-W1131` says so,
        // and the rest of the route, which still jumps fewer times, is kept.
        let u: &[(f64, f64)] = &[(1.0, 0.0), (7.0, 0.0), (7.0, -12.0), (5.5, -12.0), (5.5, -1.5), (2.5, -1.5), (2.5, -12.0), (1.0, -12.0)];
        let bar: &[(f64, f64)] = &[(9.0, -0.5), (10.6, -0.5), (10.6, -12.0), (9.0, -12.0)];
        let glyph = glyph(&[u, bar], 8.5);
        let own = vec![
            run("a1", &[(1.75, -11.0), (1.75, -1.0)]),
            run("a2", &[(6.25, -1.0), (6.25, -11.0)]),
            run("b1", &[(9.8, -1.0), (9.8, -4.0)]),
            run("b2", &[(9.8, -8.0), (9.8, -11.0)]),
        ];
        let one = Design::new(vec![glyph], DesignSettings::default()).unwrap();
        let out = decided(&one, sewing(own, &[]), REFERENCE, &Budget::DEFAULT);
        let said: Vec<&Diagnostic> = out.diagnostics.iter().filter(|said| said.code == Code::GlyphJumpKept).collect();
        assert_eq!(said.len(), 1, "{:?}", out.diagnostics);
        assert_ne!(ids(&out), ["a1", "a2", "b1", "b2"], "the route is kept");
        // No run joins the bar's 2 lines.
        let across = |element: &Element| element.shape.path().points().any(|at| at.x() > 8.5 && at.y() < -5.0 && at.y() > -7.0);
        assert!(!out.elements.iter().any(across), "{:?}", ids(&out));
    }
}
