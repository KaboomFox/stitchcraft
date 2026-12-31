//! A photo laid flat in a few colours of its own before VectorCraft's command line traces it (`REQ-CLI-028` to
//! `REQ-CLI-033`; `docs/src/design/image-to-embroidery.md` › A photo in its own colours).
//!
//! **Why.** Image Trace, given a machine's 61 threads, traces a photo in those of them that cover most of it. They
//! are few and vivid, so skin, fur and grass sew in colours the photo doesn't have, and a small bright colour gets
//! no thread. Thread comes in hundreds of colours, and a person threads the spool they choose. So the colours are
//! picked from the photo ([`pick`]), each part of it is laid in the nearest of them ([`lay`]), 2 small parts that look
//! alike, as the eyes of a face do, are laid alike ([`alike`]), and VectorCraft traces that flat picture in exactly
//! those colours. A second picture that favours the photo's subject is laid beside it, and sews where it is clearly better
//! ([`second`]). The machine's own list only gives each its name on the screen.
//!
//! **A flat drawing isn't picked from** ([`drawing`]). A logo has its colours already, and the pick would add the
//! blends along its soft edges to them, so it is traced as it was given. A photo may have a drawing's flat pixels, and is
//! told by the thousands of pieces the rest of it falls into ([`own::pieces`]).
//!
//! **In millimetres.** What a patch is worth depends on the size it sews at, so the photo is resampled to
//! [`sheet::PER_MM`] pixels to the millimetre first ([`sheet`]), which also makes a large photo take no longer
//! than a small one.
//!
//! **Deterministic.** Every step computes with `stitchcraft_core::math` and plain arithmetic, starts from a fixed
//! seed, and breaks ties by order, so that a photo gets the same colours on every platform. Every loop over its
//! pixels charges the meter.

pub mod alike;
pub mod drawing;
pub mod grain;
pub mod lay;
pub mod look;
pub mod own;
pub mod paper;
pub mod patch;
pub mod pick;
pub mod rough;
pub mod second;
pub mod sheet;
pub mod turns;

use std::collections::BTreeMap;

use second::{Favour, Mask, Picture};
use sheet::Sheet;
use stitchcraft_core::{Budget, Code, Diagnostic, Exhausted, Fix, Meter, Mm};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::Lab;

/// How many colours a photo is laid in when `--colours` doesn't say: with 8 a photo sews in fewer than 10 thread
/// changes, some of them back to a thread sewn before.
pub const COLOURS: u32 = 8;

/// The most thread changes a photo is planned with, when laying it again can help.
pub use stitchcraft_engine::MOST_CHANGES;

/// How a photo is laid: at how many times the price a patch has ([`lay`]), and in how many colours fewer than asked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laying {
    /// How many times its price a patch costs that doesn't stand out.
    pub dearer: f64,
    /// How many colours fewer it is laid in.
    pub fewer: u32,
}

impl Laying {
    /// How each photo is laid at first.
    pub const FIRST: Laying = Laying { dearer: 1.0, fewer: 0 };
    /// How it is laid again while it takes more than [`MOST_CHANGES`] thread changes, the way that loses less of what stands
    /// out first. How many it takes is known only once it is planned: which patch must sew before which depends on what the
    /// tracer and the engine make of them. Of 93 photos 8 took more. Dearer patches cured 3 of them, and one colour fewer
    /// the other 5.
    ///
    /// Of 103 photos 2 still took more, in 7 colours. One comes to 9 in 6 colours, the other to 8 in 5.
    pub const AGAIN: [Laying; 4] =
        [Laying { dearer: 2.0, fewer: 0 }, Laying { dearer: 1.0, fewer: 1 }, Laying { dearer: 1.0, fewer: 2 }, Laying { dearer: 1.0, fewer: 3 }];
}

/// A colour to measure with: its lightness, and its place in the plane of hues, as CIELAB gives them.
pub type Colour = [f64; 3];

/// How far apart 2 colours are (HyAB): the difference in lightness and the distance in the plane of hues, added.
/// It is made for colours far apart, as a photo's and its thread's are.
pub fn apart(x: Colour, y: Colour) -> f64 {
    let ([l, a, b], [m, c, d]) = (x, y);
    (l - m).abs() + ((a - c) * (a - c) + (b - d) * (b - d)).sqrt()
}

/// The colour of `rgb`.
pub fn colour(rgb: Rgb) -> Colour {
    let Lab { l, a, b } = Lab::from_rgb(rgb);
    [l, a, b]
}

/// How much a difference in hue counts against one in lightness, in [`told_apart`].
pub const HUE: f64 = 2.0;

/// How far apart a person sees `x` and `y`: as [`apart`], with the step in hue counted [`HUE`] times and the step in the
/// colour's strength `strength` times. Greys have no hue to miss.
pub fn told_apart(x: Colour, y: Colour, strength: f64) -> f64 {
    let strong = |[_, a, b]: Colour| (a * a + b * b).sqrt();
    told_apart_by((x, strong(x)), (y, strong(y)), strength)
}

/// [`told_apart`], of 2 colours each with its distance from grey.
fn told_apart_by((x, far): (Colour, f64), (y, near): (Colour, f64), strength: f64) -> f64 {
    let ([l, a, b], [m, c, d]) = (x, y);
    let stronger = (far - near) * (far - near);
    let hue = ((a - c) * (a - c) + (b - d) * (b - d) - stronger).max(0.0);
    (l - m).abs() + (strength * strength * stronger + HUE * HUE * hue).sqrt()
}

/// How far from what is round it a place's colour lies for it to stand out as much as any.
pub const STANDS_OUT: f64 = 30.0;

/// How much a place `out` from what is round it stands out, up to 1.
fn stands(out: f64) -> f64 {
    out.min(STANDS_OUT) / STANDS_OUT
}

/// `n` as a number to compute with.
#[allow(clippy::cast_precision_loss)] // Counts of pixels, at most 50,000,000, are exact in f64.
pub(crate) fn number(n: usize) -> f64 {
    n as f64
}

/// `n` as units of work.
pub(crate) fn units(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// A decoded picture: its size, and its pixels as 8-bit red, green, blue and alpha, row by row.
#[derive(Clone, Copy, Debug)]
pub struct Pixels<'a> {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// Its pixels, 4 bytes each.
    pub rgba: &'a [u8],
}

/// The threads a person names for a photo with `--keep-colour` and `--drop-colour`, which the pick obeys.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Named {
    /// The colours each picture gets.
    pub kept: Vec<Rgb>,
    /// The colours the others are picked from.
    pub others: Vec<Rgb>,
}

/// A photo laid flat.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    /// Its width, in pixels.
    pub width: usize,
    /// Its height, in pixels.
    pub height: usize,
    /// Its pixels, 4 bytes each: each opaque in one of the colours, or transparent.
    pub rgba: Vec<u8>,
    /// Its colours, the one that covers most first.
    pub colours: Vec<Rgb>,
    /// How many of its pixels are a millimetre: [`FULL_PER_MM`], or fewer in one sewn large.
    pub per_mm: f64,
    /// Whether it is of a thing on plain white paper ([`paper`]).
    pub on_paper: bool,
}

/// What laying a photo found that laying it again needs too: neither goes by how it is laid ([`Laying`]). It is of one photo,
/// sewn at one size in the threads named, if any.
#[derive(Debug, Default)]
pub struct Before {
    /// Its colours, by how many were asked for.
    colours: BTreeMap<usize, Vec<Rgb>>,
    /// The places in it that look alike ([`look::pairs`]).
    pairs: Option<Vec<look::Pair>>,
    /// The photo as its areas are weighed by it, for a few of them to take another thread.
    pub seen: Option<turns::Seen>,
    /// Where its subject is, for a second picture that favours it to be made beside the first ([`second`]). It is taken when
    /// that is made, so the choice between them falls once, and the photo laid again is the picture chosen.
    mask: Option<Mask>,
    /// Why no second picture was made of a photo that would get one, in whole sentences.
    pub unfavoured: Option<String>,
    /// What the second picture is made by, when it is the one that sews.
    favour: Option<Favour>,
    /// Whether the plain white paper round a thing is left out ([`paper`]).
    pub paper_out: bool,
    /// The photo without that paper, when it has one: as it is laid from, and in fewer pixels ([`sheets`]).
    thing: Option<(Sheet, Option<Sheet>)>,
}

impl Before {
    /// Notes where the photo's subject is, by `mask`, before it is laid; or `Err`, why that isn't known.
    pub fn told_subject(&mut self, mask: Result<Mask, String>) {
        match mask {
            Ok(mask) => self.mask = Some(mask),
            Err(why) => self.unfavoured = Some(why),
        }
    }

    /// Whether nothing was laid yet.
    pub fn is_new(&self) -> bool {
        self.seen.is_none()
    }

    /// Whether the photo sews in its second picture, which favours its subject.
    pub fn second_sews(&self) -> bool {
        self.favour.is_some()
    }
}

/// How many pixels a photo is laid in along each millimetre, unless it sews larger than [`sheet::MOST`] of its sheet's
/// pixels hold.
pub const FULL_PER_MM: f64 = 8.0;

/// Whether `picture` is a flat drawing by its pixels ([`drawing`]). `SC-E0004` when telling needs more work than the budget
/// has.
pub fn is_drawing(picture: Pixels<'_>) -> Result<bool, Diagnostic> {
    drawing::is_drawing(picture, &mut Budget::DEFAULT.meter()).map_err(|_| too_much())
}

/// `picture` without its grain, when that shows a flat drawing ([`grain`]); nothing for any other, and for one without grain.
/// `SC-E0004` when telling needs more work than the budget has.
pub fn under_grain(picture: Pixels<'_>) -> Result<Option<Vec<u8>>, Diagnostic> {
    let told = || -> Result<Option<Vec<u8>>, Exhausted> {
        let meter = &mut Budget::DEFAULT.meter();
        let part = grain::part(picture, meter)?;
        let looked_at = part.as_ref().map_or(picture, |(width, height, rgba)| Pixels { width: *width, height: *height, rgba });
        let level = grain::level(looked_at, meter)?;
        if !grain::shows(level) {
            return Ok(None);
        }
        if part.is_some() {
            let rgba = grain::cleaned(looked_at, level, meter)?;
            if !drawing::is_drawing(Pixels { rgba: &rgba, ..looked_at }, meter)? {
                return Ok(None);
            }
        }
        let rgba = grain::cleaned(picture, level, meter)?;
        Ok(drawing::is_drawing_cleaned(Pixels { rgba: &rgba, ..picture }, meter)?.then_some(rgba))
    };
    told().map_err(|_| too_much())
}

/// The colours the flat drawing `picture` is drawn in ([`own`]); nothing when finding them needs more work than the budget
/// has.
pub fn own_colours(picture: Pixels<'_>) -> Option<Vec<own::Found>> {
    own::own(picture, &mut Budget::DEFAULT.meter()).ok()
}

/// Whether `picture`, whose flat pixels are a drawing's and whose colours are `own`, is a photo all the same: it falls into
/// more pieces of them than any drawing ([`own::pieces`]). `SC-E0004` when counting them needs more work than the budget has.
pub fn is_in_pieces(picture: Pixels<'_>, own: &[own::Found]) -> Result<bool, Diagnostic> {
    own::pieces::more_than(own::pieces::MOST, picture, own, &mut Budget::DEFAULT.meter()).map_err(|_| too_much())
}

/// Whether `picture`, whose flat pixels are a drawing's, is a photo all the same: enough of it is as rough as fur or leaves
/// ([`rough`]). `SC-E0004` when telling needs more work than the budget has.
pub fn is_rough(picture: Pixels<'_>) -> Result<bool, Diagnostic> {
    rough::is_rough(picture, &mut Budget::DEFAULT.meter()).map_err(|_| too_much())
}

/// The flat drawing `picture`, traced in `colours`, with the false lines of its soft edges painted over ([`own::rims`]), but
/// those in a colour that is `kept`; nothing when it has none. `SC-E0004` when finding them needs more work than the budget has.
pub fn painted(picture: Pixels<'_>, colours: &[Rgb], kept: &[Rgb]) -> Result<Option<Vec<u8>>, Diagnostic> {
    own::rims::painted(picture, colours, kept, &mut Budget::DEFAULT.meter()).map_err(|_| too_much())
}

/// The photo `picture`, sewn `longer` along its longer side, laid flat in at most `count` colours picked from it, or
/// from the threads `named`, as `laying` says; nothing of a picture without an opaque pixel. What laying it `before` found is taken from there. `SC-E0004` when it needs more work than the budget has.
pub fn laid(
    picture: Pixels<'_>,
    longer: Mm,
    count: u32,
    named: Option<&Named>,
    (laying, before): (Laying, &mut Before),
) -> Result<Option<Laid>, Diagnostic> {
    let steps = (&mut [(); 3].map(|()| Budget::DEFAULT.meter()), &mut [(); 4].map(|()| Budget::DEFAULT.meter()));
    laid_within(picture, (longer, [sheet::MOST, sheet::FEW]), count, named, (laying, before), steps).map_err(|_| too_much())
}

/// [`laid`] from a sheet of the first of `most` pixels or so, and with its colours picked from one of the second. Each step
/// has a meter of its own: the colours picked, the photo laid in them, and its look-alikes laid alike; and the steps of the
/// second picture, if one is made ([`second::better`]). What each may cost is held by the sheets' sizes,
/// however large the photo sews. Where a step of the second picture needs more than its meter has, the first sews.
fn laid_within(
    picture: Pixels<'_>,
    (longer, most): (Mm, [usize; 2]),
    count: u32,
    named: Option<&Named>,
    (laying, before): (Laying, &mut Before),
    ([to_pick, to_lay, to_settle], to_favour): (&mut [Meter; 3], &mut [Meter; 4]),
) -> Result<Option<Laid>, Exhausted> {
    let count = usize::try_from(count.saturating_sub(laying.fewer).max(2)).unwrap_or(usize::MAX);
    let (sheet, few) = match &before.thing {
        Some(known) => known.clone(),
        None => {
            let (sheet, few) = sheets(picture, longer, most, to_pick)?;
            // Where the paper ends is told once, as the mask is there once.
            if before.paper_out && before.is_new() {
                before.thing = thing(&sheet, few.as_ref(), before.mask.as_ref(), to_pick)?;
            }
            before.thing.clone().unwrap_or((sheet, few))
        }
    };
    let out = sheet.stands_out(to_pick)?;
    let (counts, spots) = before.favour.as_ref().map_or((&[][..], &[][..]), |favour| (&favour.counts, &favour.spots));
    let colours = match before.colours.get(&count) {
        Some(known) => known.clone(),
        None => match colours((&sheet, few.as_ref()), (&out, counts), (count, named), to_pick)? {
            Some(colours) => before.colours.entry(count).or_insert(colours).clone(),
            None => return Ok(None),
        },
    };
    let mut cloth = lay::lay(&sheet, (&out, spots), &colours, laying.dearer, to_lay)?;
    let alike = alike::settle(&mut cloth, &sheet, (few.as_ref().unwrap_or(&sheet), &mut before.pairs), to_settle)?;
    let mut laid = Picture { colours, cloth, alike };
    if let Some(mask) = before.mask.take() {
        match second::better((&sheet, few.as_ref(), &out), (&mask, &mut before.pairs), (&laid, count), to_favour) {
            Ok(Some((favour, second))) => {
                before.colours = BTreeMap::from([(count, second.colours.clone())]);
                before.favour = Some(favour);
                laid = second;
            }
            Ok(None) => {}
            Err(_) => before.unfavoured = Some(too_much().message),
        }
    }
    let on_paper = before.thing.is_some();
    if on_paper {
        laid.cloth.cut(&sheet, to_settle)?;
    }
    before.seen = Some(turns::Seen::new(sheet, out, laid.alike));
    Ok(Some(Laid { on_paper, ..laid.cloth.done(&laid.colours) }))
}

/// The thing on `sheet`, and on the same photo in fewer pixels, `few`, without the plain white paper round it, whose subject
/// is where `mask` says; nothing when it isn't on paper ([`paper`]).
fn thing(sheet: &Sheet, few: Option<&Sheet>, mask: Option<&Mask>, meter: &mut Meter) -> Result<Option<(Sheet, Option<Sheet>)>, Exhausted> {
    let mut without = |sheet: &Sheet| {
        let subject = mask.map(|mask| mask.on(sheet, meter)).transpose()?;
        paper::without(sheet, subject.as_deref(), meter)
    };
    let Some(thing) = without(sheet)? else { return Ok(None) };
    let few = few.map(|few| Ok(without(few)?.unwrap_or_else(|| few.clone()))).transpose()?;
    Ok(Some((thing, few)))
}

/// `picture`, sewn `longer`, in `most` pixels or so to lay it from; and in `few` when that has more, for the steps that go
/// over it again and again.
fn sheets(picture: Pixels<'_>, longer: Mm, [most, few]: [usize; 2], meter: &mut Meter) -> Result<(Sheet, Option<Sheet>), Exhausted> {
    let sheet = Sheet::of(picture, longer, most, meter)?;
    let more = sheet.width * sheet.height > few;
    let fewer = if more { Some(Sheet::of(picture, longer, few, meter)?) } else { None };
    Ok((sheet, fewer))
}

/// The `count` colours picked from `sheet`, which stands out by `out`, or from the threads `named`; nothing when it has no
/// opaque pixel. A pixel of the one they are picked from counts as many times as `times` says ([`pick::Crowd::of`]). When there is one in fewer pixels, `few`, they are picked from that, as from the photo sewn as small as those
/// make it: what stands out in a photo, and which colours it has, hardly depend on the size it sews at.
fn colours(
    (sheet, few): (&Sheet, Option<&Sheet>),
    (out, times): (&[f64], &[f64]),
    (count, named): (usize, Option<&Named>),
    meter: &mut Meter,
) -> Result<Option<Vec<Rgb>>, Exhausted> {
    let crowd = match few.cloned().map(Sheet::smaller) {
        Some(few) => pick::Crowd::of(&few, (&few.stands_out(meter)?, times), meter)?,
        None => pick::Crowd::of(sheet, (out, times), meter)?,
    };
    let Some(crowd) = crowd else { return Ok(None) };
    match named {
        Some(named) => crowd.named(named, count, meter),
        None => crowd.own(count, meter),
    }
    .map(Some)
}

/// `SC-E0004`: the photo needs more work than the budget has.
fn too_much() -> Diagnostic {
    let message = format!("Laying the photo flat in its own colours needed more than the work budget of {} units.", Budget::DEFAULT.max_work);
    Diagnostic::new(Code::BudgetExhausted, message).with_fix(Fix::Hint("Give a smaller picture, or fewer --colours.".to_string()))
}

#[cfg(test)]
mod tests;
