//! Tools that change how a satin column is drawn: a column cut where a line crosses it, a column as the line along its middle, and a filled
//! shape as the columns that sew it
//! (`docs/src/design/algorithms/satin.md` › Satin tools).
//!
//! **Why here.** Both read a column as the generator that sews it does, its rails swapped and turned as its settings say. A host that read the
//! drawing for itself would cut another column than the one that sews. The cut is the one that routing makes ([`crate::generators::satin::cut`]),
//! so a piece sews the pairs that the column sewed there.
//!
//! A filled shape's columns are those of automatic digitizing ([`crate::auto`]), which finds the middle of a shape and the rails beside it.
//!
//! What a tool can't do it says ([`Unfit`]), and the host leaves the object as it is.

use std::collections::BTreeSet;
use std::fmt;

use stitchcraft_core::{Budget, Exhausted, Meter, Mm, Point, Severity};
use stitchcraft_params::{Family, ParamSet};

use crate::auto;
use crate::design::{Design, DesignSettings, Element, Path, Segment, Shape, Subpath};
use crate::generate::stitch_type_of;
use crate::generators::satin::cut::Cuttable;
use crate::generators::satin::round;
use crate::generators::satin::{self, ROUND_ENDS, SHORT_STITCH_INSET, SatinParams};
use crate::normalize::near::meeting;
use crate::normalize::simplify::simplify;
use crate::normalize::stroke::{SHAPE_TOLERANCE, flatten};

/// How far the line along a column's middle may lie from the middles of its stitches, in millimetres. It is drawn with as few points as that
/// takes, so that a person can edit it.
pub const STRAY: f64 = 0.05;

/// A column cut in pieces.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    /// The pieces, from the column's start to its end.
    pub pieces: Vec<Element>,
    /// The lines that cross it, by their places among those given.
    pub by: BTreeSet<usize>,
}

/// Why a tool leaves an element as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// It isn't a satin column whose settings read.
    NoColumn,
    /// Its rails can't be made.
    NoRails,
    /// No line crosses it.
    NotCrossed,
    /// A piece of it would be read back with other rails or rungs.
    ReadOtherwise,
    /// It isn't an area.
    NoArea,
    /// A part of it is too wide or too narrow for a column.
    NotAllColumns,
}

impl fmt::Display for Unfit {
    /// What is wrong, as the end of a sentence that names the column.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Unfit::NoColumn => "isn't a satin column",
            Unfit::NoRails => "has no 2 rails that a satin column can be sewn between",
            Unfit::NotCrossed => "isn't crossed from side to side by a line",
            Unfit::ReadOtherwise => "would be cut into a piece that is read with other rails or rungs",
            Unfit::NoArea => "isn't a filled shape",
            Unfit::NotAllColumns => "has a part that is too wide or too narrow for a satin column, or too round to have a middle line",
        })
    }
}

/// The satin column `element`, sewn with the design's `settings`, ready to be cut, and its own settings; or why it is none. Reading it charges
/// `meter`.
fn column(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Result<Result<(Cuttable, SatinParams), Unfit>, Exhausted> {
    let Shape::Stroke { path, width, join, .. } = &element.shape else { return Ok(Err(Unfit::NoColumn)) };
    let Some(stitch_type) = stitch_type_of(element, settings).filter(|sewn| !element.automatic && sewn.family() == Family::Satin) else {
        return Ok(Err(Unfit::NoColumn));
    };
    let Ok(read) = SatinParams::from_set_as(&element.params, stitch_type) else { return Ok(Err(Unfit::NoColumn)) };
    let mut said = Vec::new();
    let rails = satin::rails(path, *width, *join, &mut said, meter)?;
    let Some(rails) = rails.filter(|_| said.iter().all(|said| said.code.severity() != Severity::Error)) else { return Ok(Err(Unfit::NoRails)) };
    Ok(Ok((Cuttable::of(&rails, &read.params, meter)?, read.params)))
}

/// The satin column `element` cut wherever one of `lines` crosses its middle, in pieces from its start to its end (`REQ-SAT-041`). Each piece is
/// drawn with its share of the rails and rungs and has every setting of the column. Only the column's own ends are round.
pub fn cut(element: &Element, lines: &[Path], settings: &DesignSettings, meter: &mut Meter) -> Result<Result<Cut, Unfit>, Exhausted> {
    let (cuttable, params) = match column(element, settings, meter)? {
        Ok(read) => read,
        Err(why) => return Ok(Err(why)),
    };
    let (places, by) = crossed(&cuttable.line(), lines, meter)?;
    let mut ends = vec![[0.0; 2]];
    for place in places {
        ends.extend(cuttable.cut_across(place, meter)?);
    }
    ends.push(cuttable.lengths());
    let Shape::Stroke { width, join, cap, .. } = &element.shape else { return Ok(Err(Unfit::NoColumn)) };
    let push = params.push_compensation_mm.map(Mm::get);
    let mut pieces = Vec::with_capacity(ends.len());
    for pair in ends.windows(2) {
        let &[from, to] = pair else { continue };
        let Some(piece) = cuttable.piece(from, to, false, push, meter)? else { continue };
        if !piece.reads_back {
            return Ok(Err(Unfit::ReadOtherwise));
        }
        pieces.push(piece.path);
    }
    if pieces.len() < 2 {
        return Ok(Err(Unfit::NotCrossed));
    }
    let [start, end] = round::which(params.round_ends);
    let last = pieces.len() - 1;
    let drawn = |(k, path): (usize, Path)| {
        let mut params = element.params.clone();
        if start || end {
            params.set(ROUND_ENDS, round::named([start && k == 0, end && k == last]));
        }
        Element { shape: Shape::Stroke { path, width: *width, join: *join, cap: *cap }, params, ..element.clone() }
    };
    Ok(Ok(Cut { pieces: pieces.into_iter().enumerate().map(drawn).collect(), by }))
}

/// Where `lines` cross the line through `middles`, each the place of the middle nearest the crossing, in order and each once,
/// and which of them do.
fn crossed(middles: &[Point], lines: &[Path], meter: &mut Meter) -> Result<(Vec<usize>, BTreeSet<usize>), Exhausted> {
    let (mut places, mut by) = (Vec::new(), BTreeSet::new());
    for (n, line) in lines.iter().enumerate() {
        for piece in flatten(line, SHAPE_TOLERANCE, meter)?.pieces {
            for (side, along) in piece.points.windows(2).flat_map(|side| middles.windows(2).enumerate().map(move |along| (side, along))) {
                meter.charge(1)?;
                let (&[a, b], (place, &[c, d])) = (side, along) else { continue };
                let Some(at) = meeting(a, b, c, d) else { continue };
                by.insert(n);
                places.push(if at.distance(c) <= at.distance(d) { place } else { place + 1 });
            }
        }
    }
    places.sort_unstable();
    places.dedup();
    Ok((places, by))
}

/// The satin column `element` as the line along its middle, as wide as the column is at half of its stitches or more (`REQ-SAT-042`). It keeps the
/// settings, so it still sews as a column, and another width of the line makes it another width.
pub fn line(element: &Element, settings: &DesignSettings, meter: &mut Meter) -> Result<Result<Element, Unfit>, Exhausted> {
    let (cuttable, _) = match column(element, settings, meter)? {
        Ok(read) => read,
        Err(why) => return Ok(Err(why)),
    };
    let mut widths: Vec<f64> = cuttable.cuts.iter().map(|[a, b]| a.distance(*b)).collect();
    widths.sort_by(f64::total_cmp);
    let width = widths.get(widths.len() / 2).and_then(|width| Mm::new(*width).ok()).filter(|width| *width > Mm::ZERO);
    let middles = simplify(&cuttable.line(), STRAY, meter)?;
    let (Some(width), Some((start, rest)), Shape::Stroke { join, cap, .. }) = (width, middles.split_first(), &element.shape) else {
        return Ok(Err(Unfit::NoRails));
    };
    if rest.is_empty() {
        return Ok(Err(Unfit::NoRails));
    }
    let path = Path { subpaths: vec![Subpath { start: *start, segments: rest.iter().map(|point| Segment::Line(*point)).collect(), closed: false }] };
    Ok(Ok(Element { shape: Shape::Stroke { path, width, join: *join, cap: *cap }, ..element.clone() }))
}

/// The filled shape `element` as the satin columns that automatic digitizing sews it with when it is asked for columns alone (`REQ-SAT-043`), each
/// drawn with its rails and rungs and with settings of its own. All of the shape becomes columns, or none of it does. Digitizing has the work of
/// `budget`.
pub fn columns(element: &Element, settings: &DesignSettings, budget: &Budget) -> Result<Result<Vec<Element>, Unfit>, Exhausted> {
    if !matches!(element.shape, Shape::Fill { .. }) {
        return Ok(Err(Unfit::NoArea));
    }
    let params: ParamSet = [("auto_stitch", "satin"), ("auto_base_layer", "false")].into_iter().collect();
    let asked = Element { params, automatic: true, ..element.clone() };
    let Ok(design) = Design::new(vec![asked], *settings) else { return Ok(Err(Unfit::NoArea)) };
    let (made, _) = auto::digitized(&design, budget);
    let sews = |element: &Element| stitch_type_of(element, settings).map(|sewn| sewn.family());
    if made.is_empty() || made.iter().any(|part| sews(part) == Some(Family::Fill)) || !made.iter().any(|part| sews(part) == Some(Family::Satin)) {
        return Ok(Err(Unfit::NotAllColumns));
    }
    // A run between columns is the thread's way, which sewing them finds again.
    let columns = made.iter().filter(|part| sews(part) == Some(Family::Satin));
    // They are ordinary columns from here on, without the rules that made them, nor how far the cap may pull their stitches in: it takes none of a
    // column that a person draws.
    let left = |key: &str| key.starts_with("auto_") || key == SHORT_STITCH_INSET;
    let own = |column: &Element| Element { params: column.params.iter().filter(|(key, _)| !left(key)).collect(), ..column.clone() };
    Ok(Ok(columns.map(own).collect()))
}

#[cfg(test)]
mod tests;
