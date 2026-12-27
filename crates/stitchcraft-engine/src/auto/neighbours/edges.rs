//! The areas' edges moved to where the needle goes down (`auto::edge`), once each lies beside its neighbours as it sews.

use std::collections::BTreeSet;

use stitchcraft_core::{Budget, Code, Diagnostic};

use super::super::{edge, letters, openings};
use super::outline::{covered, covering};
use super::{Failed, Kind, Shapes, envelope};
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::Envelope;

/// Moves the edges of each automatic area of `shapes` ([`edge::moved`]), but where a shape sewn after it covers them, each with
/// `budget`'s work, and finds which pieces of rows are bold enough for a run along them; and `SC-I0904` for each area that needed more, which
/// sews to its drawn edge.
pub(super) fn moved(shapes: &mut Shapes, budget: &Budget) -> (BTreeSet<usize>, Vec<Diagnostic>) {
    let (mut said, mut bold) = (Vec::new(), BTreeSet::new());
    let small = small(shapes, budget);
    let mut made: Vec<(usize, Vec<Polygon>)> = Vec::new();
    for index in 0..shapes.len() {
        let (Some(id), Some(region), Some(rules)) = (shapes.id(index), shapes.region(index).map(<[Polygon]>::to_vec), shapes.rules(index)) else {
            continue;
        };
        let by = edge::inset(rules) - if small.get(index).copied().unwrap_or(false) { edge::SMALLER } else { 0.0 };
        let outlined = rules.auto_fill_outline && (!shapes.rows(index) || edge::bold(&region));
        if outlined && shapes.rows(index) {
            bold.insert(index);
        }
        if by == 0.0 {
            continue;
        }
        let meter = &mut budget.meter();
        let found = covering(shapes, index, &region, true, meter).and_then(|(parts, fills)| {
            let parts: Vec<(Envelope, &Polygon)> = parts.iter().map(|part| (Envelope::of(&part.outline), part)).collect();
            Ok(edge::moved(&region, (by, outlined), |place, meter| Ok(covered(place, &parts, fills, meter)?.is_some()), meter)?)
        });
        match found.and_then(|parts| parts.map_err(|_| Failed::Unjoined)) {
            Ok(parts) => made.push((index, parts)),
            Err(failed) => {
                let (finding, consequence) = ("where the thread of this area ends", "it sews to its drawn edge, half a thread wider");
                said.push(failed.said(Code::AutoUnder, finding, consequence, budget.max_work, id));
            }
        }
    }
    for (index, parts) in made.into_iter().filter(|(_, parts)| !parts.is_empty()) {
        shapes.set_region(index, parts);
    }
    (bold, said)
}

/// Which elements of `shapes` are letters of a word that is small ([`edge::is_small`]), by its tallest letter.
fn small(shapes: &Shapes, budget: &Budget) -> Vec<bool> {
    let mut small = vec![false; shapes.len()];
    let letters: Vec<openings::Part> = (0..shapes.len())
        .filter(|&at| shapes.rows(at) && shapes.kind(at) == Some(Kind::Area))
        .filter_map(|at| {
            let (region, element) = (shapes.region(at)?, shapes.elements.get(at)?);
            Some(openings::Part { at, colour: element.thread.color, bounds: envelope(region)?, area: region.first()?.clone() })
        })
        .collect();
    // A level bar is as low as a letter, but no letter is so much wider than it is tall.
    let tall = |part: &&openings::Part| (part.bounds.max_y - part.bounds.min_y).max((part.bounds.max_x - part.bounds.min_x) / edge::WIDER);
    for word in openings::words(&letters.iter().collect::<Vec<_>>(), &mut budget.meter()).unwrap_or_default() {
        if word.len() > 1 && edge::is_small(word.iter().map(tall).fold(0.0, f64::max)) {
            for part in word {
                if let Some(slot) = small.get_mut(part.at) {
                    *slot = true;
                }
            }
        }
    }
    // A glyph of a font file is digitized alone, and goes by its text's height.
    for (slot, element) in small.iter_mut().zip(&shapes.elements) {
        *slot |= letters::placed_in(element).is_some_and(|(_, height)| edge::is_small(height));
    }
    small
}
