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
use crate::design::{Design, DesignSettings, Lettered};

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
    let Some(middle) = Rect::around(frame.outline().points()).map(Rect::center) else { return sewn };
    let Ok(pen) = Point::new(-middle.x(), -middle.y()) else { return sewn };
    let Ok(placed) = Design::new(one.elements().to_vec(), DesignSettings { origin: Some(middle), ..one.settings }) else { return sewn };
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
    let fewer = |plan: &StitchPlan| kept::jumps(plan, &mut budget.meter()).is_ok_and(|jumps| jumps < jumped);
    let Some(plan) = from_sewing(&placed, routed.clone(), profile, budget).0.plan.filter(fewer) else { return sewn };
    let Some((mut after, measures)) = measured(&plan, (cap, pen, &stretches), budget) else { return sewn };
    let Ok(overhang) = overhang::refused(&plan, &joins, &stretches, &mut budget.meter()) else { return sewn };
    let Ok(refused) = guard::refused(&plan, (measures, &digitized), &joins, (cap, overhang), &mut budget.meter()) else { return sewn };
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
