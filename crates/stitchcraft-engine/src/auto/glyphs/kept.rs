//! Which glyphs are routed, and which keep the stitches digitizing gave them (M15.8, `REQ-FONT-047` and
//! `REQ-FONT-051`; `docs/src/design/fonts.md` › Routing inside a glyph).
//!
//! **Why.** A glyph whose parts already join without a jump sews well, and routing it would only change its
//! stitches. A route also cuts columns where runs meet them and sews some stretches twice, which can lay more
//! thread than the runs the guard measures one by one. So a design with glyphs is first planned as digitized,
//! and each glyph's jumps inside it, its spots at the cap's level and its thickest spot are counted. Only the
//! glyphs that jump are routed, and after the guard a routed glyph is kept only where it jumps fewer times,
//! has no more spots at the cap's level and reaches the warning's limit only where it did before. Any other
//! glyph sews as digitized again.

use std::collections::BTreeMap;

use stitchcraft_core::{ElementId, Exhausted, Meter, Point};
use stitchcraft_plan::thickness::{Measure, Thickness};
use stitchcraft_plan::{StitchKind, StitchPlan};

use super::guard::Limits;
use super::of;

/// How a glyph sews in a plan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sewn {
    /// Its jumps between 2 of its own stitches.
    pub(crate) jumps: usize,
    /// Its spots whose thread reaches the cap.
    pub(crate) thick: usize,
    /// The most thread on one of its spots, in fills.
    pub(crate) most: f64,
}

impl Sewn {
    /// Whether `self`, a glyph routed, sews better than `before`, the glyph as digitized: fewer jumps, no more
    /// spots at the cap, and the warning's limit of `limits` reached only where it was.
    pub(crate) fn better_than(&self, before: &Sewn, limits: Limits) -> bool {
        self.jumps < before.jumps && self.thick <= before.thick && (self.most < limits.warn || before.most >= limits.warn)
    }
}

/// How each of `glyphs`, by their ids, sews in `plan`, measured against `limits`. A unit of `meter`'s work for
/// each stitch and spot.
pub(crate) fn measured(plan: &StitchPlan, glyphs: &[ElementId], limits: Limits, meter: &mut Meter) -> Result<BTreeMap<ElementId, Sewn>, Exhausted> {
    let mut sewn: BTreeMap<ElementId, Sewn> = glyphs.iter().map(|id| (id.clone(), Sewn::default())).collect();
    let owner = |id: Option<&ElementId>| -> Option<ElementId> {
        let id = id?;
        glyphs.iter().find(|glyph| of(id.as_str(), glyph.as_str())).cloned()
    };
    // Jumps between 2 stitches of one glyph.
    let (mut last, mut jumped) = (None::<ElementId>, false);
    for block in &plan.blocks {
        for stitch in &block.stitches {
            meter.charge(1)?;
            match stitch.kind {
                StitchKind::Normal => {
                    let glyph = owner(stitch.origin.element.and_then(|element| plan.elements.get(element.index())));
                    if jumped
                        && let (Some(glyph), Some(before)) = (&glyph, &last)
                        && glyph == before
                        && let Some(own) = sewn.get_mut(glyph)
                    {
                        own.jumps += 1;
                    }
                    (last, jumped) = (glyph, false);
                }
                StitchKind::Jump => jumped = last.is_some(),
                _ => (last, jumped) = (None, false),
            }
        }
    }
    // Each glyph's box, in the measure's places, and its spots at the cap.
    let Some(measure) = Thickness::of(plan, meter)? else { return Ok(sewn) };
    let mut boxes: BTreeMap<ElementId, [f64; 4]> = BTreeMap::new();
    for stitch in measure.sewn() {
        meter.charge(1)?;
        let id = plan.blocks.get(stitch.block).and_then(|block| block.stitches.get(stitch.index)).and_then(|entry| entry.origin.element);
        let Some(glyph) = owner(id.and_then(|element| plan.elements.get(element.index()))) else { continue };
        let b = boxes.entry(glyph).or_insert([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
        for p in [stitch.from, stitch.to] {
            *b = [b[0].min(p.x()), b[1].min(p.y()), b[2].max(p.x()), b[3].max(p.y())];
        }
    }
    let values = measure.values(Measure::Fills);
    for (k, &value) in values.iter().enumerate() {
        meter.charge(1)?;
        if value <= 0.0 {
            continue;
        }
        let Some(spot) = measure.at_spot(Measure::Fills, k) else { continue };
        let at: Point = measure.placed(spot.at);
        let Some((glyph, _)) = boxes.iter().find(|(_, b)| at.x() >= b[0] && at.x() <= b[2] && at.y() >= b[1] && at.y() <= b[3]) else { continue };
        let Some(own) = sewn.get_mut(glyph) else { continue };
        own.most = own.most.max(value);
        own.thick += usize::from(value >= limits.cap);
    }
    Ok(sewn)
}
