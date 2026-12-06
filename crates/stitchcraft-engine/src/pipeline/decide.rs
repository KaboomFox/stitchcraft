//! Each glyph of a font file routed inside it, decided alone (M15.8, `REQ-FONT-050` to `REQ-FONT-052`;
//! `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A glyph's route is known to sew better than its digitized stitches only from a plan of it: its
//! runs lay thread, and the thickness of a plan says where that is too much (`auto::glyphs::guard`). A glyph
//! is digitized once, alone in its frame, and sews the same wherever it stands (`REQ-FONT-047`), so it is
//! routed and planned there too, once, and no neighbour changes its route.
//!
//! **The rule.** A glyph is planned as digitized first. One without a jump inside it keeps its stitches
//! exactly. Else it is routed once (`auto::glyphs::inside`) and planned: the pieces the thickness refuses, read
//! on grids the routed and the digitized glyph share (`auto::glyphs::guard`), are left out, `SC-W1131` says
//! so, and the glyph is planned again without them. The route is kept when it jumps fewer times than the
//! digitized stitches and, on every shared grid, has no more spots at the cap's level and no higher thickest
//! spot at or above it (`auto::glyphs::kept`); else the glyph sews as digitized.

use std::borrow::Cow;
use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Rect};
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
    // each would else be moved by the middle of its own stitches: so they lie on the same grids.
    let Some(Lettered::Glyph(frame)) = &glyph.lettered else { return sewn };
    let Some(middle) = Rect::around(frame.outline().points()).map(Rect::center) else { return sewn };
    let Ok(placed) = Design::new(one.elements().to_vec(), DesignSettings { origin: Some(middle), ..one.settings }) else { return sewn };
    let measured = |sewing: &Sewing<'static>| -> Option<(StitchPlan, kept::Sewn)> {
        let plan = from_sewing(&placed, sewing.clone(), profile, budget).0.plan?;
        let sewn = kept::measured(&plan, cap, &mut budget.meter()).ok()?;
        Some((plan, sewn))
    };
    let Some((digitized, before)) = measured(&sewn) else { return sewn };
    if before.jumps == 0 {
        return sewn;
    }
    let Some((elements, joins)) = inside::routed(&sewn.elements, glyph, &one.settings, budget) else { return sewn };
    let mut routed = with(&sewn, elements);
    let Some((plan, mut after)) = measured(&routed) else { return sewn };
    let Ok(overhang) = overhang::refused(&plan, &joins, (frame, middle), &mut budget.meter()) else { return sewn };
    let Ok(refused) = guard::refused(&plan, &digitized, &joins, (cap, overhang), &mut budget.meter()) else { return sewn };
    if !refused.is_empty() {
        routed.elements.to_mut().retain(|element| !refused.contains(&element.id));
        let Some((_, again)) = measured(&routed) else { return sewn };
        after = again;
    }
    let mut chosen = if after.better_than(&before, cap) { routed } else { sewn };
    if !refused.is_empty() {
        chosen.diagnostics.push(kept_jumps(&glyph.id, refused.len()));
    }
    chosen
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
