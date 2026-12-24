//! A `.vectorcraft` document with some of its shapes in other colours (`REQ-VC-039`): what `stitch plan` makes of a
//! traced photo, a few areas of which take a neighbour's thread (`REQ-CLI-036`).
//!
//! **Only the colours are written anew,** for the reason [`crate::named`] gives: read into a tree and written again, a
//! document's numbers could move its points. So the document is read down to the colours of the objects asked for, each
//! as its own piece of the text, and those pieces are replaced.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::value::RawValue;
use stitchcraft_core::{Budget, Code, Diagnostic};
use stitchcraft_plan::Rgb;

use crate::color::component;
use crate::container;

/// A file, down to its layers.
#[derive(Deserialize)]
struct File<'a> {
    #[serde(borrow)]
    document: Document<'a>,
}

#[derive(Deserialize)]
struct Document<'a> {
    #[serde(borrow)]
    layers: Vec<Object<'a>>,
}

/// An object: its id, the colours of its fills, and the objects it holds.
#[derive(Deserialize)]
struct Object<'a> {
    #[serde(default)]
    id: Option<u64>,
    #[serde(default, borrow)]
    appearance: Appearance<'a>,
    #[serde(default, borrow)]
    kind: Holds<'a>,
}

#[derive(Default, Deserialize)]
struct Holds<'a> {
    #[serde(default, borrow)]
    children: Vec<Object<'a>>,
}

#[derive(Default, Deserialize)]
struct Appearance<'a> {
    #[serde(default, borrow)]
    items: Vec<Item<'a>>,
}

/// A fill or a stroke.
#[derive(Deserialize)]
struct Item<'a> {
    #[serde(default)]
    kind: String,
    #[serde(default, borrow)]
    paint: Option<Paint<'a>>,
}

/// What it is painted with: a solid colour, as the document writes it, or anything else.
#[derive(Deserialize)]
struct Paint<'a> {
    #[serde(default, borrow)]
    color: Option<&'a RawValue>,
}

/// `document`, a `.vectorcraft` file, with the solid fills of each object whose id is a key of `colours` in the colour it
/// gives, with `budget`'s work: a unit for each byte. Every other byte stays as it was, and a compressed file stays compressed. A document that
/// is not JSON as VectorCraft writes it, or work that runs out, is an error, `SC-E0009` or `SC-E0004`.
pub fn recoloured(document: &[u8], colours: &BTreeMap<u64, Rgb>, budget: &Budget) -> Result<Vec<u8>, Diagnostic> {
    container::rewritten(document, budget, |json| {
        let broken = |why: String| Diagnostic::new(Code::InternalCheckFailed, format!("The traced document's colours can't be written: {why}."));
        budget.meter().charge(u64::try_from(json.len()).unwrap_or(u64::MAX)).map_err(|exhausted| exhausted.diagnostic(budget, None))?;
        let text = std::str::from_utf8(json).map_err(|e| broken(e.to_string()))?;
        let File { document } = serde_json::from_str(text).map_err(|e| broken(e.to_string()))?;
        let mut pieces = Vec::new();
        let mut objects: Vec<&Object> = document.layers.iter().collect();
        while let Some(object) = objects.pop() {
            objects.extend(&object.kind.children);
            if let Some(&colour) = object.id.and_then(|id| colours.get(&id)) {
                pieces.extend(fills(object).map(|piece| (piece, colour)));
            }
        }
        Ok(replaced(text, pieces))
    })
}

/// The colours of `object`'s fills, as the document writes them.
fn fills<'a>(object: &Object<'a>) -> impl Iterator<Item = &'a str> {
    let fills = object.appearance.items.iter().filter(|item| item.kind == "fill");
    fills.filter_map(|item| item.paint.as_ref()?.color.map(RawValue::get))
}

/// `text` with each of `pieces`, a part of it, replaced by the colour beside it.
fn replaced(text: &str, pieces: Vec<(&str, Rgb)>) -> Vec<u8> {
    // Where a piece starts in the text it is a part of.
    let start = |piece: &str| piece.as_ptr().addr().saturating_sub(text.as_ptr().addr());
    let mut pieces: Vec<(usize, usize, Rgb)> = pieces.into_iter().map(|(piece, colour)| (start(piece), piece.len(), colour)).collect();
    pieces.sort_unstable_by_key(|&(at, ..)| at);
    let (mut out, mut from) = (String::with_capacity(text.len()), 0);
    for (at, long, colour) in pieces {
        out.push_str(text.get(from..at).unwrap_or_default());
        out.push_str(&written(colour));
        from = at + long;
    }
    out.push_str(text.get(from..).unwrap_or_default());
    out.into_bytes()
}

/// `colour` as VectorCraft writes one, which reads as the same colour again.
fn written(colour: Rgb) -> String {
    let [r, g, b] = [colour.r, colour.g, colour.b].map(component);
    format!(r#"{{"model": "rgb", "r": {r:?}, "g": {g:?}, "b": {b:?}}}"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = Rgb::new(255, 0, 51);

    fn written_in(document: &str, colours: &[(u64, Rgb)]) -> Result<String, Diagnostic> {
        recoloured(document.as_bytes(), &colours.iter().copied().collect(), &Budget::DEFAULT).map(|bytes| String::from_utf8(bytes).unwrap())
    }

    #[test]
    fn req_vc_039_the_fills_of_the_objects_asked_for_change_colour_and_no_other_byte_does() {
        let document = r#"{"format":"vectorcraft", "document": {"layers": [{"id": 1, "kind": {"type": "layer", "children": [
            {"id": 2, "appearance": {"items": [{"kind": "fill", "paint": {"type": "solid", "color": {"model": "gray", "k": 0.5}}}]}},
            {"appearance": {"items": [
                {"kind": "stroke", "paint": {"type": "solid", "color": {"model": "rgb", "r": 0.1, "g": 0.1, "b": 0.1}}},
                {"kind": "fill", "paint": {"type": "none"}}, {"kind": "fill"},
                {"kind": "fill", "paint": {"color": {"model": "rgb", "r": 0.30000000000000004, "g": 1.0, "b": 0.0}, "type": "solid"}}
            ]}, "id": 7, "p": [0.30000000000000004, -1e-7], "kind": {"children": [{"id": 9, "appearance": {"items": [
                {"kind": "fill", "paint": {"type": "solid", "color": null}},
                {"kind": "fill", "paint": {"type": "solid", "color": {"model": "rgb", "r": 0.0, "g": 0.0, "b": 0.0}}}]}}]}}
        ]}}]}, "images": [{"id": 7}]}"#;
        let red = r#"{"model": "rgb", "r": 1.0, "g": 0.0, "b": 0.2}"#;
        let want = document.replace(r#"{"model": "rgb", "r": 0.30000000000000004, "g": 1.0, "b": 0.0}"#, red);
        assert_eq!(written_in(document, &[(7, RED), (8, RED)]).unwrap(), want);
        let want = want.replace(r#"{"model": "rgb", "r": 0.0, "g": 0.0, "b": 0.0}"#, r#"{"model": "rgb", "r": 0.0, "g": 0.0, "b": 1.0}"#);
        assert_eq!(written_in(document, &[(9, Rgb::new(0, 0, 255)), (7, RED)]).unwrap(), want);
        assert_eq!(written_in(document, &[]).unwrap(), document);
    }

    #[test]
    fn req_vc_039_every_level_of_a_colour_reads_as_it_was_given() {
        for level in 0..=255 {
            let colour: crate::wire::Color = serde_json::from_str(&written(Rgb::new(level, 255 - level, 7))).unwrap();
            assert_eq!(crate::color::rgb(&colour), Some(Rgb::new(level, 255 - level, 7)));
        }
    }

    #[test]
    fn req_vc_039_a_document_that_isn_t_as_vectorcraft_writes_it_is_an_error() {
        for (broken, why) in [(&b"{\"document\": 3}"[..], "invalid type"), (b"{", "EOF"), (b"{\"a\": \"\xff\"}", "utf-8")] {
            let said = recoloured(broken, &BTreeMap::new(), &Budget::DEFAULT).unwrap_err();
            assert!(said.code == Code::InternalCheckFailed && said.message.contains(why), "{}", said.message);
        }
        let budget = Budget { max_work: 7, ..Budget::DEFAULT };
        assert_eq!(recoloured(b"{\"a\": 1}", &BTreeMap::new(), &budget).map_err(|e| e.code), Err(Code::BudgetExhausted));
    }
}
