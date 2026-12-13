//! A glyph of a font file sews the same wherever it stands (M15.15, `REQ-FONT-047` to `REQ-FONT-049`).
//!
//! Design: `docs/src/design/fonts.md` › A glyph sews the same wherever it stands. Lettering places each
//! glyph's outline in the text's millimetres, and digitizing works where a shape lies. So the same letter was
//! cut into other parts at another place by rounding, a fill's rows hung on the design's origin, and the
//! passes that weigh a design's shapes together changed a letter by its neighbours: a wide letter's base layer
//! took the underlay from every fill of the text. A glyph's stitches then depended on its place and its
//! neighbours.
//!
//! So each distinct glyph is digitized once, alone, in its own frame ([`Frame`]), and every glyph of the text
//! that is the same takes the elements it made, moved into its place. Planning generates those elements in
//! the frame and moves their stitches into the design ([`Framed`], `crate::pipeline`), so a fill's rows hang
//! on the glyph, and each glyph starts and ends as it does alone wherever it stands.
//! Lettering hands each glyph its outline in its frame, as it made it before placing the glyph there
//! ([`Frame::outline`]), and the glyph is digitized from that outline as it is: taking the placed outline back
//! into the frame would round it by where the glyph stands. Two glyphs are the same when their outlines in
//! their frames, their thread and their settings are equal, but for a trim or a stop after them, which goes on
//! the last element each makes.
//!
//! Between glyphs there stays the order they were set in, their trims, and the cap's check of the whole
//! plan. A design's other shapes are digitized as before, and its glyphs sew after them.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;
use std::sync::Arc;

use stitchcraft_core::{Budget, Code, Diagnostic, ElementId, Exhausted, Labels, Point};

use self::least::{Crowding, Tried, Way, least};
use super::{CLAIM_ROOM, Sewing, glyph, keep_after, letters, numbered, split_after};
use crate::design::{Design, DesignSettings, Element, Frame, Lettered, Path, Shape, within_working_limit};
use crate::generate::{Generated, Generation};

/// An element that sews a glyph, as it is in the glyph's frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Placing {
    /// The glyph's frame.
    pub(crate) frame: Frame,
    /// The element in the frame, which planning generates.
    pub(crate) local: Element,
}

/// The elements that sew a design's glyphs, each in its glyph's frame, by its id.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Framed {
    /// Each element that sews a glyph, by its id.
    pub(crate) placings: BTreeMap<ElementId, Placing>,
    /// How many glyphs were digitized: one for each distinct glyph of the design (`REQ-FONT-049`).
    pub(crate) digitized: usize,
}

/// How a design without glyphs is sewn: `auto::sewing`'s own work.
pub(crate) type Inner = for<'a> fn(&'a Design, &Budget, bool) -> Sewing<'a>;

/// What plans a glyph alone in its frame (`crate::pipeline`), given the design of the glyph alone there and
/// what digitizing it made.
pub(crate) struct Planner<'r> {
    /// What the glyph sews, routed inside it where that sews better (M15.8, `REQ-FONT-050`).
    pub(crate) route: &'r dyn Fn(&Design, Sewing<'static>) -> Sewing<'static>,
    /// The most thread on a spot of what the glyph sews, in fills, on the shared grids (`kept::on_grids`), and
    /// the warning's limit of thread: `None` where it can't be planned or read (`REQ-FONT-062`).
    pub(crate) read: &'r Reader<'r>,
}

/// What reads how thick a glyph alone sews: its most thread on a spot, in fills, and the warning's limit.
pub(crate) type Reader<'r> = dyn Fn(&Design, &Sewing<'static>) -> Option<(f64, f64)> + 'r;

/// What digitizing a glyph alone made, kept for each glyph like it.
struct Kept {
    /// The id it was digitized under, which starts each id of its elements.
    id: String,
    /// What digitizing it alone made, in its frame.
    sewn: Sewing<'static>,
    /// The way it was digitized (`REQ-FONT-062`).
    way: Way,
    /// The thread of its satin columns by the rules, crowded where they crowd and a picture's digitizing of it
    /// crowds nowhere (`REQ-FONT-064`).
    crowding: Crowding,
    /// What a picture's digitizing of it made, alone in its frame, when its rules crowd: the design it was
    /// digitized from and what it made, not yet routed.
    picture: Option<(Design, Sewing<'static>)>,
}

/// [`Sewing`] of `design` when it has glyphs of a font file, `None` when it has none: its other shapes sewn
/// by `inner` as before, then each glyph in the order it was set in, digitized by `inner` alone in its frame
/// the first time a glyph like it comes, each with `budget`'s work, strictly when `strict` (`REQ-AUTO-189`),
/// and planned there by `planner` when there is one: routed inside it (`REQ-FONT-050`), and a glyph of a text
/// that the rules sew too thick digitized as any shape (`REQ-FONT-062`, [`least`]).
pub(crate) fn framed<'d>(design: &'d Design, budget: &Budget, strict: bool, (inner, planner): (Inner, Option<&Planner<'_>>)) -> Option<Sewing<'d>> {
    let lettered = |element: &&Element| element.automatic && glyph(element);
    let elements = design.elements();
    if !elements.iter().any(|element| lettered(&element)) {
        return None;
    }
    let rest: Vec<Element> = elements.iter().filter(|element| !lettered(element)).cloned().collect();
    // Some of a design's own elements make a design again.
    let mut sewing = match Design::new(rest, design.settings).ok().filter(|rest| !rest.elements().is_empty()) {
        Some(mut rest) => {
            (rest.sort_colours, rest.marks, rest.guides) = (design.sort_colours, design.marks.clone(), design.guides.clone());
            owned(inner(&rest, budget, strict))
        }
        None => nothing(),
    };
    let mut taken = Labels::default();
    for element in elements.iter().chain(sewing.elements.iter()) {
        let _ = taken.claim(element.id.as_str().to_string(), &mut budget.meter());
    }
    // A glyph alone has no origin of the design's and no stop position in it.
    let alone = DesignSettings { origin: None, stop_position: None, ..design.settings };
    let mut kept: BTreeMap<String, Kept> = BTreeMap::new();
    let mut told: BTreeSet<(Code, String)> = BTreeSet::new();
    let mut glyphs = Vec::new();
    for element in elements.iter().filter(lettered) {
        let Some(Lettered::Glyph(frame)) = &element.lettered else { continue };
        let (local, after) = in_frame(element, frame);
        let key = format!("{:?} {:?} {:?} {:?} {:?}", local.shape, local.params, local.thread, local.hints, local.clips);
        glyphs.push((element, frame, local, after, key));
    }
    // The strokes of each text sew alike (`REQ-FONT-060`).
    let measured: Vec<letters::Glyph<'_>> =
        glyphs.iter().map(|(element, _, local, _, key)| letters::Glyph { element, local, key: key.as_str() }).collect();
    let (strokes, said) = letters::texts(&measured, budget);
    sewing.diagnostics.extend(said);
    // What `SC-W1134` says of a text's glyphs is said once for the text: its glyphs' names, and the first place.
    let firsts: Vec<&Element> = glyphs.iter().map(|(element, ..)| *element).collect();
    let texts = letters::texts_of(&firsts);
    let mut crowded: Vec<(Vec<&str>, Option<Point>)> = vec![(Vec::new(), None); texts.len()];
    // The letters of each text that keep a later way than the rules (`REQ-FONT-062`).
    let mut other: Vec<Vec<(&str, Way)>> = vec![Vec::new(); texts.len()];
    let text_of = |n: usize| texts.iter().position(|text| text.contains(&n));
    // Each distinct glyph is digitized and routed once, alone, and sews so wherever it stands.
    let mut keys: Vec<Option<String>> = vec![None; glyphs.len()];
    for (n, ((element, frame, local, _, key), strokes)) in glyphs.iter().zip(&strokes).enumerate() {
        let key = match strokes {
            Some(strokes) => format!("{key} {strokes:?}"),
            None => key.clone(),
        };
        if !kept.contains_key(&key) {
            // A glyph whose frame lies far from it, or far away, can't be digitized there.
            if Design::new(vec![local.clone()], alone).is_err() || !within_working_limit(frame.origin()) {
                sewing.diagnostics.push(far(element));
                continue;
            }
            let digitized = |way: Way| digitized(local, (*strokes, way), alone, (inner, budget, strict));
            // The thread of the rules' satin columns, for the text's look (`REQ-FONT-064`).
            let by_rules = std::cell::Cell::new(Crowding::default());
            let sewn = |way: Way| -> Tried<Option<Sewing<'static>>> {
                let Some((one, sewn)) = digitized(way) else { return (None, None) };
                if way == Way::Rules {
                    by_rules.set(sewn.crowding);
                }
                let Some(planner) = planner else { return (Some(sewn), None) };
                let sewn = (planner.route)(&one, sewn);
                // Only a glyph of a measured text is read: it alone has other ways.
                let read = strokes.and_then(|_| (planner.read)(&one, &sewn));
                (Some(sewn), read)
            };
            let (Some(sewn), way) = least(sewn) else { continue };
            // A glyph whose rules crowd is digitized as a picture's shape too: what crowds there as well is
            // the glyph's own, not the rules'.
            let rules = by_rules.get();
            let picture = if rules.crowded > 0.0 { digitized(Way::Shape) } else { None };
            let crowding = rules.beside(picture.as_ref().map_or_else(Crowding::default, |(_, sewn)| sewn.crowding));
            if std::env::var_os("SC_X_DEBUG").is_some() {
                let p = picture.as_ref().map_or_else(Crowding::default, |(_, sewn)| sewn.crowding);
                eprintln!("XPICTURE glyph {} rules crowded {:.3}/{:.3}, picture crowded {:.3}/{:.3}", element.id, rules.crowded, rules.all, p.crowded, p.all);
            }
            kept.insert(key.clone(), Kept { id: element.id.as_str().to_string(), sewn, way, crowding, picture });
            sewing.framed.digitized += 1;
        }
        if let Some(at) = keys.get_mut(n) {
            *at = Some(key);
        }
    }
    // A text of heavy strokes keeps a picture's digitizing for every glyph (`REQ-FONT-064`).
    let heavy: Vec<Option<f64>> = texts
        .iter()
        .map(|text| {
            let each = text.clone().filter_map(|n| keys.get(n).cloned().flatten()).filter_map(|key| kept.get(&key).map(|glyph| glyph.crowding));
            let total = each.fold(Crowding::default(), Crowding::and);
            if std::env::var_os("SC_X_DEBUG").is_some() {
                for n in text.clone() {
                    if let Some(glyph) = keys.get(n).cloned().flatten().and_then(|key| kept.get(&key)) {
                        eprintln!("XHEAVY glyph {} crowded {:.3} all {:.3}", glyph.id, glyph.crowding.crowded, glyph.crowding.all);
                    }
                }
                eprintln!("XHEAVY text crowded {:.3} all {:.3} share {:.3}", total.crowded, total.all, total.share().unwrap_or(0.0));
            }
            // EXPERIMENT (x/serif-s, `SC_X_NO_HEAVY=1`): the text never keeps a picture's digitizing for its weight.
            if std::env::var_os("SC_X_NO_HEAVY").is_some() {
                return None;
            }
            least::heavy(total)
        })
        .collect();
    for (n, ((element, frame, local, after, _), strokes)) in glyphs.iter().zip(&strokes).enumerate() {
        let Some(mut key) = keys.get(n).cloned().flatten() else { continue };
        if text_of(n).and_then(|text| heavy.get(text).copied().flatten()).is_some() {
            let first = key.clone();
            key = format!("{key} {:?}", Way::Shape);
            let first = kept.get(&first).map(|glyph| (glyph.id.clone(), glyph.picture.clone()));
            // The glyph was digitized alone by the rules, so it can be as a picture's shape: its design is the
            // same but for how its text's strokes sew.
            if !kept.contains_key(&key)
                && let Some((id, picture)) = first
                && let Some((one, sewn)) = picture.or_else(|| digitized(local, (*strokes, Way::Shape), alone, (inner, budget, strict)))
            {
                let sewn = match planner {
                    Some(planner) => (planner.route)(&one, sewn),
                    None => sewn,
                };
                kept.insert(key.clone(), Kept { id, sewn, way: Way::Shape, crowding: Crowding::default(), picture: None });
                sewing.framed.digitized += 1;
            }
        }
        let Some(glyph) = kept.get(&key) else { continue };
        if let Some(text) = text_of(n).and_then(|text| other.get_mut(text)).filter(|_| glyph.way != Way::Rules) {
            text.push((element.name.as_deref().unwrap_or(element.id.as_str()), glyph.way));
        }
        let before = sewing.diagnostics.len();
        let placing = placed(glyph, (element, frame, after), &mut sewing, (&mut taken, &mut told), budget);
        sewing.diagnostics.extend(placing.err());
        if let (Some(_), Some((names, at))) = (frame.text(), text_of(n).and_then(|text| crowded.get_mut(text))) {
            let tail = sewing.diagnostics.split_off(before.min(sewing.diagnostics.len()));
            for said in tail {
                if said.code == Code::LetterStrokesNear {
                    names.push(element.name.as_deref().unwrap_or(element.id.as_str()));
                    *at = at.or(said.at);
                } else {
                    sewing.diagnostics.push(said);
                }
            }
        }
    }
    for (text, (names, at)) in texts.iter().zip(&crowded) {
        let first = firsts.get(text.start).copied();
        sewing.diagnostics.extend(first.and_then(|first| letters::crowded_text(first, names, *at)));
    }
    for ((text, kept), heavy) in texts.iter().zip(&other).zip(&heavy) {
        let Some(first) = firsts.get(text.start) else { continue };
        match heavy {
            Some(share) => {
                let names: Vec<&str> = firsts.get(text.clone()).unwrap_or_default().iter().filter_map(|glyph| glyph.name.as_deref()).collect();
                sewing.diagnostics.push(least::heavy_told(first, &letters::shown(&names), *share));
            }
            None => sewing.diagnostics.extend(least::told(first, kept)),
        }
    }
    Some(sewing)
}

/// What `inner` makes of `local`, a glyph in its frame, alone with the design's settings `alone`, its text's
/// strokes sewn as `strokes` says the `way` does, with `budget`'s work, strictly when `strict`; and the design of
/// it alone. `None` when it can't stand alone.
fn digitized(
    local: &Element,
    (strokes, way): (Option<letters::Strokes>, Way),
    alone: DesignSettings,
    (inner, budget, strict): (Inner, &Budget, bool),
) -> Option<(Design, Sewing<'static>)> {
    let local = strokes.map_or_else(|| local.clone(), |text| with_strokes(local, way.strokes(text)));
    let one = Design::new(vec![local], alone).ok()?;
    let sewn = owned(inner(&one, budget, strict));
    Some((one, sewn))
}

/// `local`, a glyph in its frame, with the strokes of its text sewn as `strokes` says.
fn with_strokes(local: &Element, strokes: letters::Strokes) -> Element {
    match &local.lettered {
        Some(Lettered::Glyph(at)) => Element { lettered: Some(Lettered::Glyph(at.clone().with_strokes(strokes))), ..local.clone() },
        _ => local.clone(),
    }
}

/// `element`, a glyph, in its `frame`: its shape the outline the frame carries, as it is, and its other points
/// taken into the frame, without a trim or a stop after it, which come back as the second.
fn in_frame(element: &Element, frame: &Frame) -> (Element, Vec<(String, String)>) {
    let (params, after) = split_after(&element.params);
    let Ok(mut local) = element.map(|p| Ok::<_, Infallible>(frame.local(p)));
    let (Shape::Stroke { path, .. } | Shape::Fill { path, .. }) = &mut local.shape;
    *path = Path::clone(frame.outline());
    let at = Frame::at(Point::default(), Arc::clone(frame.outline()));
    let lettered = Some(Lettered::Glyph(match frame.advance() {
        Some(advance) => at.with_advance(advance),
        None => at,
    }));
    (Element { params, lettered, ..local }, after)
}

/// Adds the elements `glyph` made to `sewing`, for `element` in `frame`: each moved there, renamed for it with
/// ids `taken` lets it have, the last with the trim or stop `after` it, and what was said of it, renamed too,
/// but what names no element, which is `told` once. With `budget`'s work for naming; the error is
/// `SC-E0004`, when naming needs more, and the glyph is left out.
fn placed(
    glyph: &Kept,
    (element, frame, after): (&Element, &Frame, &[(String, String)]),
    sewing: &mut Sewing<'_>,
    (taken, told): (&mut Labels, &mut BTreeSet<(Code, String)>),
    budget: &Budget,
) -> Result<(), Diagnostic> {
    let mut meter = budget.meter();
    let mut locals = Vec::with_capacity(glyph.sewn.elements.len());
    let mut ids = BTreeMap::new();
    for (n, made) in glyph.sewn.elements.iter().enumerate() {
        let label = label(&made.id, &glyph.id, &element.id, n);
        // The glyph's own id is the design's, which it keeps.
        let own = made.id.as_str() == glyph.id.as_str();
        let id = if own { Some(element.id.clone()) } else { label.and_then(|label| ElementId::new(taken.claim(label, &mut meter).ok()?).ok()) };
        let Some(id) = id else { return Err(Exhausted::Work.diagnostic(budget, Some(element.id.clone()))) };
        ids.insert(made.id.clone(), id.clone());
        // An element keeps the mark digitizing gave it: what it made of the glyph is no glyph, and its columns
        // sew as a picture's do (`REQ-FONT-048`). What is still the glyph stands in the glyph's frame.
        let lettered = match &made.lettered {
            Some(Lettered::Glyph(_)) => Some(Lettered::Glyph(frame.clone())),
            other => other.clone(),
        };
        locals.push(Element { id, lettered, ..made.clone() });
    }
    keep_after(&mut locals, after);
    for local in locals {
        let Ok(page) = local.map(|p| Ok::<_, Infallible>(frame.place(p)));
        // A glyph's frame is already where the element's points went.
        let page = Element { lettered: local.lettered.clone(), ..page };
        sewing.framed.placings.insert(local.id.clone(), Placing { frame: frame.clone(), local });
        sewing.elements.to_mut().push(page);
    }
    let of = |set: &BTreeSet<ElementId>| set.iter().filter_map(|id| ids.get(id).cloned()).collect::<Vec<_>>();
    sewing.made.extend(of(&glyph.sewn.made));
    sewing.leaning.extend(of(&glyph.sewn.leaning));
    sewing.base.extend(glyph.sewn.base.iter().filter_map(|id| ids.get(id).cloned()));
    sewing.limits = sewing.limits.take().or(glyph.sewn.limits);
    sewing.once = sewing.once.or(glyph.sewn.once);
    sewing.diagnostics.extend(retold(&glyph.sewn.diagnostics, (&element.id, frame), &ids, told));
    Ok(())
}

/// The label of `made`, the `n`th element that digitizing the glyph `glyph` (its id) made, for the glyph
/// `element`: named after `element` as digitizing named it after `glyph`, when that leaves room to claim it,
/// or else numbered after `element`.
fn label(made: &ElementId, glyph: &str, element: &ElementId, n: usize) -> Option<String> {
    let label = made.as_str().strip_prefix(glyph).map(|rest| format!("{}{rest}", element.as_str()));
    let label = label.filter(|label| label.len() + CLAIM_ROOM <= ElementId::MAX_LEN);
    label.or_else(|| numbered(element, n + 1).map(|id| id.as_str().to_string()))
}

/// What digitizing a glyph said, `said`, for the glyph `element` in `frame`: what names an element is renamed
/// by `ids`, or else named after the glyph, and moved into its place, and what names none is said once, as
/// `told` keeps.
fn retold(
    said: &[Diagnostic],
    (element, frame): (&ElementId, &Frame),
    ids: &BTreeMap<ElementId, ElementId>,
    told: &mut BTreeSet<(Code, String)>,
) -> Vec<Diagnostic> {
    let mut retold = Vec::new();
    for said in said {
        match &said.element {
            Some(id) => retold.push(Diagnostic {
                element: Some(ids.get(id).cloned().unwrap_or_else(|| element.clone())),
                at: said.at.map(|at| frame.place(at)),
                ..said.clone()
            }),
            None if told.insert((said.code, said.message.clone())) => retold.push(said.clone()),
            None => {}
        }
    }
    retold
}

/// The last needle point of `sewn`, when it sews any.
pub(crate) fn last(sewn: Option<&Generated>) -> Option<Point> {
    sewn.and_then(|sewn| sewn.groups.iter().rev().find_map(|group| group.last().copied()))
}

/// `generation`, the stitches of an element of a glyph made in its `frame`, moved into the design.
pub(crate) fn moved(generation: Generation, frame: &Frame) -> Generation {
    let place = |group: Vec<Point>| group.into_iter().map(|p| frame.place(p)).collect();
    Generation {
        generated: generation.generated.map(|sewn| Generated { groups: sewn.groups.into_iter().map(place).collect(), ..sewn }),
        ..generation
    }
}

/// `SC-E0009` for the glyph `element`, which can't be digitized in its frame: the frame lies past the working
/// limit, or the glyph past it in its frame.
fn far(element: &Element) -> Diagnostic {
    let message = format!("The glyph `{}` has a point that can't be placed in its frame, so it is left out.", element.id.as_str());
    Diagnostic::new(Code::InternalCheckFailed, message).with_element(element.id.clone())
}

/// A sewing of nothing.
fn nothing() -> Sewing<'static> {
    Sewing {
        elements: Cow::Owned(Vec::new()),
        diagnostics: Vec::new(),
        base: Vec::new(),
        made: BTreeSet::new(),
        limits: None,
        leaning: BTreeSet::new(),
        once: None,
        framed: Framed::default(),
        crowding: Crowding::default(),
    }
}

/// `sewing` with its elements its own.
fn owned(sewing: Sewing<'_>) -> Sewing<'static> {
    let Sewing { elements, diagnostics, base, made, limits, leaning, once, framed, crowding } = sewing;
    Sewing { elements: Cow::Owned(elements.into_owned()), diagnostics, base, made, limits, leaning, once, framed, crowding }
}

mod grid;
pub(crate) mod guard;
pub(crate) mod inside;
pub(crate) mod kept;
pub(crate) mod least;
pub(crate) mod overhang;

#[cfg(test)]
mod tests;
