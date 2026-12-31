//! The plain paper round a flat picture, left out with `SC-W0906` wherever it lies in the paint order (`REQ-AUTO-264`), the
//! holes that show it (`REQ-AUTO-265`, `REQ-AUTO-289`, `REQ-AUTO-285`), the holes that show a ground of their own colour (`REQ-AUTO-266`), and the rims round the drawing (`REQ-AUTO-268`). Design:
//! `docs/src/design/image-to-embroidery.md` › The paper round a picture.
//!
//! **Why.** A trace draws the commonest colour first. On a patch that is the patch's own colour, so the paper round it isn't the
//! lowest shape, and [`super::background`] doesn't leave it out. Sewn, it is a white square behind the patch. And a trace whose
//! colours abut draws the paper inside an `o` as a shape of its own, which sewed as a white patch in the letter.
//!
//! **What is paper** ([`Areas::paper`]). Parts of one light, nearly grey colour ([`Lab::is_paper`]) that reach the sides of the
//! box round the picture. Together they run along more than half of the sides ([`SHARE`]), or 2 or more of them each run at least as far
//! along the sides as inside the picture, as the corners round a tightly cropped patch do. The shapes cover the whole box, as those of a picture without a see-through part
//! do: a white patch with round corners on nothing is no paper. A picture of one colour is no paper either.
//!
//! **A ground of another colour** ([`Areas::ground`]) is part of the picture and sews, and `SC-I0933` names its colour. It lies as
//! paper does. A border drawn to the picture's edge does too, but is no wider than a satin column, and nor is what it encloses in its colour. With `auto_paper` at `any` it is
//! left out as paper is, though a style turns `auto_ignore_background` off: the cloth has its colour.
//!
//! **What shows what lies under it** ([`Areas::is_window`]). A part that fills a hole of a shape is a window when that shape is no
//! wider than a satin column or than the hole is, as a letter or a ring is, and has [`HOLES`] holes at the most. A white star on
//! a patch fills a hole too, but the patch is wider than the star.
//!
//! - **On bare cloth.** A window of the paper's colour in a shape that touches the paper is left out with it.
//! - **On a ground.** A window whose shape lies in a hole of an area of the window's own colour, and touches it, is a part of that area, which
//!   is then sewn whole under the shape (`super::layers`). The shape's own hole stays open: closed under the ground's part in it,
//!   as a broad shape's is under a detail, the shape would sew before its ground, which would cover its rim.
//!   A frame ([`ROOM`]) keeps the ground in it apart, as it was when frames were measured (`REQ-AUTO-254`).
//!
//! **A word's holes** ([`Areas::written`], `REQ-AUTO-289`). The hole of a heavy `R` is narrower than its strokes, and letters joined
//! in one part have more than 2 holes, so neither is a window. White in one letter of a word reads as a mistake where the others show
//! the cloth. So such a hole goes with its word, when most of the word's parts have none that sews. An emblem has large holes and a
//! drawing more colours ([`Areas::may_write`]), and their white sews.
//!
//! A word in joined script is often one part with nothing beside it to go by ([`script`], `REQ-AUTO-285`). Its shape tells it from a
//! drawing: a line of thin strokes, longer than high.
//!
//! **Rims** ([`Areas::rims`]). A JPEG file rings beside an edge. On cream or grey paper that traces as thin white strips between the
//! paper and the drawing, a shade from the paper, and they go with it (`REQ-AUTO-268`).
//!
//! **What a drawn outline encloses.** White with words or a drawing on it, inside a border or a seal's ring, is the design's, and
//! sews. With `auto_paper` at `inside` it is paper as well, unless it is no wider than a satin column, as a white ring beside a
//! border is. With `any` the cloth has the ground's colour, so all that an outline encloses in it is bare. With `lowest` no paper is looked for, and no window left out but for the lowest shape's.
//!
//! **Work.** The search has the budget's work to itself. One that needs more leaves the picture as it is, which is said.

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Code, Diagnostic, Fix, Meter, Mm};
use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::background::{BACKGROUND_MARGIN, Background, box_of, filled, inside, lengths};
use super::specks::shared;
use super::{Failed, TOUCHING, envelope, joined, near, no_area, parts_of};
use crate::auto::frames::{ROOM, across};
use crate::auto::narrow::within;
use crate::auto::openings::{mean_width, together};
use crate::auto::params::{PAPER, PAPER_ANY, PAPER_INSIDE, PAPER_LOWEST};
use crate::auto::{AutoParams, IGNORE_BACKGROUND, outline};
use crate::design::{Design, Element, FillRule, Shape};
use crate::generate::trim_or_stop_left_out;
use crate::normalize::region::Polygon;
use crate::normalize::region::geom::{self, Envelope, Location};
use crate::normalize::region::ops;

/// The share of the box's sides that paper runs along more than, unless it lies in the corners round a patch.
const SHARE: f64 = 0.5;
/// The most holes a letter has: 2, as a `B` does.
const HOLES: usize = 2;
/// The most that the holes of a letter too broad for a window, or of several joined, cover, as a share of the letter.
const OPEN: f64 = 0.25;
/// The same for letters joined that are shaped as [`script`]: a light one has thinner strokes round holes as large.
const OPEN_SCRIPT: f64 = 0.6;
/// How much wider than high several letters joined in one part are at the least.
const LONG: f64 = 1.25;
/// The mean width of the strokes of letters joined in one part, as a share of the part's height, at the most.
const STROKE: f64 = 0.125;
/// The fewest parts of a word.
const LETTERS: usize = 3;
/// The least share of a hole that a part fills, and of the part that lies in the hole: a tracer leaves slivers beside it.
const FILLS: f64 = 0.9;
/// The widest rim on average, in millimetres ([`Areas::rims`]). In 319 JPEG files the rims are 0.53 wide at the most.
const RIM: f64 = 0.6;
/// How much of a rim's edges lies on the paper: one side of it, and the drawing on the other. A white line on cream paper has the paper
/// on both sides.
const BESIDE: std::ops::RangeInclusive<f64> = 0.35..=0.75;
/// The farthest a rim's colour lies from the paper's (CIEDE2000). In those files it is 3.4 to 8.5.
const SHADE: f64 = 9.0;
/// How many times as wide as its sides a border is at a square corner, across the largest disc that lies there: 2 (2 - √2).
const CORNER: f64 = 1.1716;
/// The largest piece of the box that no shape covers, in square millimetres: a tracer leaves out the smallest shapes.
const GAP: f64 = 1.0;

/// A design without its paper ([the module](self)), or with its small letters whole ([`super::shades`]).
#[derive(Clone)]
pub(in crate::auto) struct Cleared {
    /// The design as it sews, when it differs.
    pub(in crate::auto) design: Option<Design>,
    /// The places in the design of the shapes that are left of it, in order.
    kept: Vec<usize>,
    /// The places among the shapes left of those whose holes show the ground they lie on, which stay open.
    pub(in crate::auto) open: Vec<usize>,
    /// What is said: `SC-W0906` of the paper, and of the holes left out with it or with the background, and `SC-I0933` of a
    /// ground of another colour, which sews.
    pub(in crate::auto) said: Vec<Diagnostic>,
}

impl Cleared {
    /// `design` as it is, with what is `said` of it.
    pub(super) fn untouched(design: &Design, said: Vec<Diagnostic>) -> Cleared {
        Cleared { design: None, kept: (0..design.elements().len()).collect(), open: Vec::new(), said }
    }

    /// `design`, what is left of another: its shapes were at the places `kept` there.
    pub(super) fn left(design: Design, kept: Vec<usize>, said: Vec<Diagnostic>) -> Cleared {
        Cleared { design: Some(design), kept, open: Vec::new(), said }
    }

    /// What is left of `design`, which this is made of, once `bared` takes more shapes out of it, as one.
    pub(in crate::auto) fn then(self, design: &Design, bared: impl FnOnce(&Design) -> Cleared) -> Cleared {
        let next = bared(self.design.as_ref().unwrap_or(design));
        let kept = next.kept.iter().filter_map(|at| self.kept.get(*at)).copied().collect();
        // The places of the shapes that stay open are among those left then.
        let open = next.kept.iter().enumerate().filter(|(_, was)| self.open.contains(was)).map(|(at, _)| at).collect();
        Cleared { design: next.design.or(self.design), kept, open, said: self.said.into_iter().chain(next.said).collect() }
    }

    /// What is known of each shape of the design, `all`, for the shapes left of it.
    pub(in crate::auto) fn of<T>(&self, all: Vec<T>) -> Vec<T> {
        all.into_iter().enumerate().filter(|(at, _)| self.kept.binary_search(at).is_ok()).map(|(_, known)| known).collect()
    }
}

/// `design` without its paper and the holes that show it, each hole that shows a ground of its own colour a part of that
/// ground. `rules` are each shape's settings of the rules, and `background` what is known of the picture's background: found, the
/// lowest shape is the paper, and a design whose background needs more work than the budget has isn't looked at.
pub(in crate::auto) fn cleared(design: &Design, rules: &[Option<AutoParams>], background: Option<&Background>, budget: &Budget) -> Cleared {
    let as_it_is = |said| Cleared::untouched(design, said);
    let background = match background {
        Some(Background::Unknown(_)) => return as_it_is(Vec::new()),
        background => background.is_some(),
    };
    match found(design, rules, background, &mut budget.meter()) {
        Ok(cleared) => cleared,
        Err(failed) => as_it_is(vec![failed.said_of_all(Code::AutoBackground, "the picture's plain paper", "none is left out", budget.max_work)]),
    }
}

/// A connected part of an automatic area.
struct Area {
    /// The place in the design of the shape it is a part of.
    shape: usize,
    rgb: Rgb,
    part: Polygon,
    bounds: Envelope,
    /// The widest satin column of its shape.
    widest: Mm,
}

/// A window that shows a ground of its own colour, by its place among the areas, and the places in the design of the shape round
/// it and of its ground.
struct Shown {
    part: usize,
    around: usize,
    ground: usize,
}

/// A part whose box meets that of a hole of a shape: both by their places among the areas. It is a window when
/// [`Areas::is_window`] says so, which takes the most work and is asked last.
struct Window {
    around: usize,
    part: usize,
    /// Whether it shows what the shape lies on, as the hole of a letter does; it is ground that the shape encloses otherwise.
    shows: bool,
    /// The hole, as a part of its own.
    hole: Polygon,
}

/// What is left out of the areas in the paper's colour that an outline on the paper encloses ([the module](self)).
#[derive(Clone, Copy, PartialEq)]
enum Enclosed {
    /// None of them.
    Sews,
    /// Those wider than a satin column.
    Wide,
    /// All of them.
    All,
}

/// The parts of a design's automatic areas.
struct Areas(Vec<Area>);

/// [`cleared`], with `meter`'s work.
fn found(design: &Design, rules: &[Option<AutoParams>], background: bool, meter: &mut Meter) -> Result<Cleared, Failed> {
    let untouched = Cleared::untouched(design, Vec::new());
    let Some(sides) = box_of(design, meter)?.and_then(|bounds| inside(bounds, BACKGROUND_MARGIN)) else { return Ok(untouched) };
    if !may_show(design, rules, &Envelope::of(&sides.outline)) {
        return Ok(untouched);
    }
    let areas = Areas::of(design, rules, meter)?;
    let asked = rules.iter().flatten().next().map_or("", |rules| rules.auto_paper);
    let any = asked == PAPER_ANY;
    let enclosed = match asked {
        PAPER_ANY => Enclosed::All,
        PAPER_INSIDE => Enclosed::Wide,
        _ => Enclosed::Sews,
    };
    let windows = areas.windows(meter)?;
    let mut paper = if background {
        areas.lowest(&Envelope::of(&sides.outline))
    } else if asked == PAPER_LOWEST {
        Vec::new()
    } else {
        areas.sheet(design, &sides, is_paper, meter)?
    };
    // A ground of another colour is looked for where there is no paper. It sews, or is left out as paper is.
    let mut sews = None;
    if paper.is_empty() && !background && asked != PAPER_LOWEST {
        let ground = areas.ground(design, &sides, &windows, meter)?;
        if any { paper = ground } else { sews = areas.shape_of(design, &ground) }
    }
    let sews = sews.map(ground_sews);
    // A picture cut out of its paper has no rims, and only the lowest shape goes.
    let mut rims = if asked == PAPER_LOWEST { Vec::new() } else { areas.rims(&paper, meter)? };
    let sheet = [&paper[..], &rims].concat();
    let mut bare = areas.bare(&sheet, &windows, enclosed, meter)?;
    let written = areas.written(&[&sheet[..], &bare].concat(), &windows, meter)?;
    bare.extend(written);
    if asked != PAPER_LOWEST {
        rims.extend(areas.rims(&bare, meter)?);
    }
    let joined = areas.on_grounds(&bare, &windows, background, meter)?;
    let gone: Vec<usize> = bare.iter().chain(&rims).chain(paper.iter().filter(|_| !background)).copied().collect();
    if gone.is_empty() && joined.is_empty() {
        return Ok(Cleared::untouched(design, sews.into_iter().collect()));
    }
    let (elements, kept) = areas.left(design, &gone, &joined);
    let sheet = areas.shape_of(design, &paper).filter(|_| !background);
    let said = sews.into_iter().chain(sheet.map(sheet_left_out)).chain(windows_left_out(bare.len())).chain(rims_left_out(rims.len())).collect();
    // The shapes left were a design's, so they are one.
    let Ok(design) = design.with_elements(elements) else { return Err(Failed::Unjoined) };
    let open = kept.iter().enumerate().filter(|(_, at)| joined.iter().any(|shown| shown.around == **at)).map(|(at, _)| at).collect();
    Ok(Cleared { design: Some(design), kept, open, said })
}

impl Areas {
    /// The parts of `design`'s automatic areas whose settings, `rules`, leave a background out, with `meter`'s work. An area
    /// with a gradient, or with a trim or a stop after it, isn't looked at, nor one whose region can't be built.
    fn of(design: &Design, rules: &[Option<AutoParams>], meter: &mut Meter) -> Result<Areas, Failed> {
        let mut areas = Vec::new();
        for (shape, element, rules) in looked_at(design, rules) {
            let Shape::Fill { path, rule, .. } = &element.shape else { continue };
            let Ok(parts) = parts_of(path, *rule, meter)? else { continue };
            areas.extend(parts.into_iter().map(|part| Area {
                shape,
                rgb: element.thread.color,
                bounds: Envelope::of(&part.outline),
                part,
                widest: rules.auto_max_satin_width_mm,
            }));
        }
        Ok(Areas(areas))
    }

    /// The areas that `is` holds for, by their places.
    fn those(&self, is: impl Fn(&Area) -> bool) -> Vec<usize> {
        self.0.iter().enumerate().filter(|(_, area)| is(area)).map(|(at, _)| at).collect()
    }

    /// The parts at the places `these`.
    fn parts(&self, these: &[usize]) -> Vec<Polygon> {
        these.iter().filter_map(|at| self.0.get(*at)).map(|area| area.part.clone()).collect()
    }

    /// The parts of the lowest shape, the picture's background, that reach the box's `sides`, when it has the colour of paper.
    fn lowest(&self, sides: &Envelope) -> Vec<usize> {
        self.those(|area| area.shape == 0 && is_paper(area.rgb) && !sides.covers(&area.bounds))
    }

    /// The shape of `design` that the first of the areas `these` is a part of; nothing of none.
    fn shape_of<'d>(&self, design: &'d Design, these: &[usize]) -> Option<&'d Element> {
        these.first().and_then(|at| self.0.get(*at)).and_then(|area| design.elements().get(area.shape))
    }

    /// The parts of `design` that are its ground in a colour that paper can't have ([the module](self)), whose box less the margin
    /// is `inner`. A border drawn to the picture's edge is none: neither it nor what it encloses in its colour, by the `windows`, is
    /// wider than a satin column. A ground with a line round the picture on it is wider inside the line.
    fn ground(&self, design: &Design, inner: &Polygon, windows: &[Window], meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let ground = self.sheet(design, inner, |rgb| !is_paper(rgb), meter)?;
        if self.any_wide(&ground, meter)? || self.any_wide(&self.bare(&ground, windows, Enclosed::All, meter)?, meter)? {
            return Ok(ground);
        }
        Ok(Vec::new())
    }

    /// Whether one of the areas `these` is wider than a border as wide as its widest satin column, its corners included.
    fn any_wide(&self, these: &[usize], meter: &mut Meter) -> Result<bool, Failed> {
        for area in these.iter().filter_map(|at| self.0.get(*at)) {
            let widest = Mm::new(CORNER * area.widest.get()).unwrap_or(area.widest);
            if within(&area.part, widest, meter)? == Some(false) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The parts of `design` in one colour that `may` be its paper's or its ground's, and that lie round it as paper does
    /// ([the module](self)), whose box less the margin is `inner`.
    fn sheet(&self, design: &Design, inner: &Polygon, may: impl Fn(Rgb) -> bool, meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let sides = Envelope::of(&inner.outline);
        let mut colours: Vec<Rgb> = Vec::new();
        for area in self.0.iter().filter(|area| may(area.rgb) && !sides.covers(&area.bounds)) {
            if !colours.contains(&area.rgb) {
                colours.push(area.rgb);
            }
        }
        for rgb in colours {
            let reach = self.those(|area| area.rgb == rgb && !sides.covers(&area.bounds));
            let (mut along, mut corners) = (0.0, Vec::new());
            for &at in &reach {
                let (on_sides, elsewhere) = self.runs(at, inner, &sides, meter)?;
                along += on_sides;
                if on_sides >= elsewhere {
                    corners.push(at);
                }
            }
            let paper = if along > SHARE * whole(&sides) {
                reach
            } else if corners.len() >= 2 {
                corners
            } else {
                continue;
            };
            if self.is_whole(design, &paper, inner, meter)? {
                return Ok(paper);
            }
        }
        Ok(Vec::new())
    }

    /// How far the area `at` runs along the `sides` of the box `inner`, inside it, and how far elsewhere, its holes aside.
    fn runs(&self, at: usize, inner: &Polygon, sides: &Envelope, meter: &mut Meter) -> Result<(f64, f64), Failed> {
        let (mut on_sides, mut elsewhere) = (0.0, 0.0);
        for part in joined(ops::intersection(&self.parts(&[at]), std::slice::from_ref(inner), meter))? {
            let (on, off) = lengths(&solid(&part), sides, meter)?;
            on_sides += on;
            elsewhere += off;
        }
        Ok((on_sides, elsewhere))
    }

    /// Whether the `paper` and what is drawn in another colour in `design` cover the box `inner`, but for specks.
    fn is_whole(&self, design: &Design, paper: &[usize], inner: &Polygon, meter: &mut Meter) -> Result<bool, Failed> {
        let Some(rgb) = paper.first().and_then(|at| self.0.get(*at)).map(|area| area.rgb) else { return Ok(false) };
        if design.elements().iter().all(|element| element.thread.color == rgb) {
            return Ok(false);
        }
        let left = joined(ops::difference(std::slice::from_ref(inner), &self.parts(paper), meter))?;
        filled(left, design.elements(), GAP, meter)
    }

    /// The rims that a JPEG file leaves round what is drawn on the areas `paper`, by their places: thin parts of nearly their colour
    /// that lie between them and the drawing ([the module](self)).
    fn rims(&self, paper: &[usize], meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let Some(rgb) = paper.first().and_then(|at| self.0.get(*at)).map(|area| area.rgb) else { return Ok(Vec::new()) };
        let grown = joined(ops::buffered(&self.parts(paper), TOUCHING, meter))?;
        let Some(bounds) = envelope(&grown) else { return Ok(Vec::new()) };
        let mut rims = Vec::new();
        for (at, area) in self.0.iter().enumerate() {
            meter.charge(1)?;
            let width = mean_width(&area.part);
            if area.rgb == rgb || !is_rim(area.rgb, rgb) || !near(&bounds, 0.0, &area.bounds) || width > RIM {
                continue;
            }
            let edges = 2.0 * area.part.area() / width;
            if BESIDE.contains(&(shared(std::slice::from_ref(&area.part), &grown, &bounds, meter)? / edges)) {
                rims.push(at);
            }
        }
        Ok(rims)
    }

    /// The parts near each hole of the areas, which may be windows ([the module](self)).
    fn windows(&self, meter: &mut Meter) -> Result<Vec<Window>, Failed> {
        let mut windows = Vec::new();
        for (around, area) in self.0.iter().enumerate() {
            for ring in &area.part.holes {
                let hole = Polygon { outline: ring.iter().rev().copied().collect(), holes: Vec::new() };
                let bounds = Envelope::of(ring);
                for (part, inside) in self.0.iter().enumerate() {
                    meter.charge(1)?;
                    if near(&bounds, 0.0, &inside.bounds) {
                        let shows = inside.part.holes.is_empty() && area.part.holes.len() <= HOLES;
                        windows.push(Window { around, part, shows, hole: hole.clone() });
                    }
                }
            }
        }
        Ok(windows)
    }

    /// Whether the part of `window` fills the hole, and the shape round it is no wider than its widest satin column or than the hole.
    fn is_window(&self, window: &Window, meter: &mut Meter) -> Result<bool, Failed> {
        let (Some(around), Some(part)) = (self.0.get(window.around), self.0.get(window.part)) else { return Ok(false) };
        let widest = Mm::new(around.widest.get().max(2.0 * mean_width(&window.hole))).unwrap_or(around.widest);
        Ok(fills(&window.hole, &solid(&part.part), meter)? && within(&around.part, widest, meter)? == Some(true))
    }

    /// The `windows` that show the `paper`: those of its colour in a shape that touches it. What a shape on it encloses
    /// in its colour is paper too as `enclosed` says, and so on inwards.
    fn bare(&self, paper: &[usize], windows: &[Window], enclosed: Enclosed, meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let Some(rgb) = paper.first().and_then(|at| self.0.get(*at)).map(|area| area.rgb) else { return Ok(Vec::new()) };
        let mut sheet = paper.to_vec();
        loop {
            let before = sheet.len();
            for window in windows {
                let (Some(around), Some(part)) = (self.0.get(window.around), self.0.get(window.part)) else { continue };
                if part.rgb != rgb || sheet.contains(&window.part) || !(window.shows || enclosed != Enclosed::Sews) {
                    continue;
                }
                if !touches(&around.part, &self.parts(&sheet), meter)? || !self.is_window(window, meter)? {
                    continue;
                }
                if window.shows || enclosed == Enclosed::All || within(&part.part, part.widest, meter)? == Some(false) {
                    sheet.push(window.part);
                }
            }
            if sheet.len() == before {
                return Ok(sheet.split_off(paper.len()));
            }
        }
    }

    /// The parts in the holes of letters that show the paper as the other letters of their word do, though their own letter is too
    /// broad for a window, or is several letters joined: those of the paper's colour in shapes on it, beyond the `sheet`, the paper
    /// and what is bare already. More than half of the parts of the word have none ([`Areas::word`]), or the shape is itself a word in
    /// joined [`script`].
    fn written(&self, sheet: &[usize], windows: &[Window], meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let Some(rgb) = sheet.first().and_then(|at| self.0.get(*at)).map(|area| area.rgb) else { return Ok(Vec::new()) };
        let mut closed: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for window in windows {
            let (Some(around), Some(part)) = (self.0.get(window.around), self.0.get(window.part)) else { continue };
            if part.rgb == rgb
                && around.rgb != rgb
                && part.part.holes.is_empty()
                && !sheet.contains(&window.part)
                && fills(&window.hole, &part.part, meter)?
            {
                closed.entry(window.around).or_default().push(window.part);
            }
        }
        let mut written = Vec::new();
        for (&at, parts) in &closed {
            if !self.may_write(at, rgb, meter)? {
                continue;
            }
            let word = self.word(at, meter)?;
            let filled = word.iter().filter(|at| closed.contains_key(at)).count();
            let Some(letter) = self.0.get(at) else { continue };
            let goes = script(&letter.part, &letter.bounds) || word.len() >= LETTERS && 2 * filled < word.len();
            if goes && touches(&letter.part, &self.parts(sheet), meter)? {
                written.extend(parts);
            }
        }
        Ok(written)
    }

    /// Whether the part at `at` may be a letter, or several joined, on paper of the colour `paper`: its holes are small beside it, by
    /// [`OPEN`] or [`OPEN_SCRIPT`], and nothing of another colour lies in the box round it. An emblem's outline has large ones, and a drawing has more colours.
    fn may_write(&self, at: usize, paper: Rgb, meter: &mut Meter) -> Result<bool, Failed> {
        let Some(letter) = self.0.get(at) else { return Ok(false) };
        meter.charge(self.0.len() as u64)?;
        let open = solid(&letter.part).area() - letter.part.area();
        let other = |area: &Area| area.rgb != paper && area.rgb != letter.rgb && near(&letter.bounds, 0.0, &area.bounds);
        let most = if script(&letter.part, &letter.bounds) { OPEN_SCRIPT } else { OPEN };
        Ok(open <= most * letter.part.area() && !self.0.iter().any(other))
    }

    /// The parts that stand in a word with the one at `at`, itself among them: those of its thread that stand [`together`].
    fn word(&self, at: usize, meter: &mut Meter) -> Result<Vec<usize>, Failed> {
        let Some(first) = self.0.get(at) else { return Ok(Vec::new()) };
        let mut left = self.those(|area| area.rgb == first.rgb);
        left.retain(|other| *other != at);
        let (mut word, mut looked) = (vec![at], 0);
        while let Some(here) = word.get(looked).and_then(|at| self.0.get(*at)) {
            looked += 1;
            meter.charge(left.len() as u64)?;
            word.extend(left.extract_if(.., |other| self.0.get(*other).is_some_and(|other| together(&here.bounds, &other.bounds))));
        }
        Ok(word)
    }

    /// The `windows` that show a ground of their own colour, but those left out `bare`, each with its ground:
    /// one with a hole that the shape round the window lies in and touches. A frame keeps what is in it apart. The picture's `background`, the lowest shape, is no ground.
    fn on_grounds(&self, bare: &[usize], windows: &[Window], background: bool, meter: &mut Meter) -> Result<Vec<Shown>, Failed> {
        let mut found = Vec::new();
        for window in windows.iter().filter(|window| window.shows && across(&window.hole.outline) < ROOM && !bare.contains(&window.part)) {
            let (Some(around), Some(part)) = (self.0.get(window.around), self.0.get(window.part)) else { continue };
            for ground in self.0.iter().filter(|ground| ground.rgb == part.rgb && ground.shape != part.shape && !(background && ground.shape == 0)) {
                meter.charge(1)?;
                if !near(&ground.bounds, 0.0, &around.bounds) || !holds(&ground.part, &around.part) {
                    continue;
                }
                if touches(&around.part, std::slice::from_ref(&ground.part), meter)? && self.is_window(window, meter)? {
                    found.push(Shown { part: window.part, around: around.shape, ground: ground.shape });
                    break;
                }
            }
        }
        Ok(found)
    }

    /// What is left of `design`'s shapes without the areas `gone`, and with the areas `joined` parts of their grounds, and the place
    /// of each. A shape no part of which is left is gone.
    fn left(&self, design: &Design, gone: &[usize], joined: &[Shown]) -> (Vec<Element>, Vec<usize>) {
        let shape = |at: &usize| self.0.get(*at).map(|area| area.shape);
        let changed: BTreeSet<usize> =
            gone.iter().chain(joined.iter().map(|shown| &shown.part)).filter_map(shape).chain(joined.iter().map(|shown| shown.ground)).collect();
        // The areas that each shape that changes is made of now.
        let mut now: BTreeMap<usize, Vec<Polygon>> = BTreeMap::new();
        for (at, area) in self.0.iter().enumerate().filter(|(at, _)| !gone.contains(at)) {
            let home = joined.iter().find(|shown| shown.part == at).map_or(area.shape, |shown| shown.ground);
            if changed.contains(&home) {
                now.entry(home).or_default().push(area.part.clone());
            }
        }
        let left = design.elements().iter().enumerate().filter_map(|(at, element)| {
            if !changed.contains(&at) {
                return Some((element.clone(), at));
            }
            let shape = Shape::Fill { path: outline(now.get(&at)?), rule: FillRule::NonZero, gradient: None };
            Some((Element { shape, ..element.clone() }, at))
        });
        left.unzip()
    }
}

/// The areas of `design` that are looked at, with their places and their settings of `rules`: automatic ones whose settings leave a
/// background out, without a gradient, or a trim or a stop after them.
fn looked_at<'d>(design: &'d Design, rules: &'d [Option<AutoParams>]) -> impl Iterator<Item = (usize, &'d Element, &'d AutoParams)> {
    design.elements().iter().zip(rules).enumerate().filter_map(|(at, (element, rules))| {
        let (Some(rules), Shape::Fill { gradient: None, .. }) = (rules, &element.shape) else { return None };
        (rules.leaves_ground() && trim_or_stop_left_out(element).is_none()).then_some((at, element, rules))
    })
}

/// Whether paper or a ground may show in `design`, by its colours and bounds alone: one that paper may have, one that 2 areas have, or
/// an area that may run along enough of the box's `sides` to be a ground. No region is built for a design without any.
fn may_show(design: &Design, rules: &[Option<AutoParams>], sides: &Envelope) -> bool {
    let mut colours = Vec::new();
    looked_at(design, rules).any(|(_, element, _)| {
        let rgb = element.thread.color;
        let known = is_paper(rgb) || colours.contains(&rgb);
        colours.push(rgb);
        known || most_along(&Envelope::of(&element.shape.path().points().collect::<Vec<_>>()), sides) > SHARE * whole(sides)
    })
}

/// How far the box's `sides` run round it.
pub(super) fn whole(sides: &Envelope) -> f64 {
    2.0 * (sides.max_x - sides.min_x + sides.max_y - sides.min_y)
}

/// The most that an area within `bounds` may run along the box's `sides`: along each that it reaches, as far as it goes.
pub(super) fn most_along(bounds: &Envelope, sides: &Envelope) -> f64 {
    let wide = bounds.max_x.min(sides.max_x) - bounds.min_x.max(sides.min_x);
    let high = bounds.max_y.min(sides.max_y) - bounds.min_y.max(sides.min_y);
    let reached = [
        (bounds.min_x <= sides.min_x, high),
        (bounds.max_x >= sides.max_x, high),
        (bounds.min_y <= sides.min_y, wide),
        (bounds.max_y >= sides.max_y, wide),
    ];
    reached.iter().filter(|(reaches, _)| *reaches).map(|(_, along)| along).sum()
}

/// Whether paper may have the colour `rgb`.
fn is_paper(rgb: Rgb) -> bool {
    Lab::from_rgb(rgb).is_paper()
}

/// Whether a rim round the drawing on paper, or on a ground, of the colour `paper` may have the colour `rgb`: that of paper too on
/// paper and none that paper may have on a ground, and a shade away.
fn is_rim(rgb: Rgb, paper: Rgb) -> bool {
    is_paper(rgb) == is_paper(paper) && ciede2000(Lab::from_rgb(rgb), Lab::from_rgb(paper)) <= SHADE
}

/// Whether `part`, in the box `bounds`, is shaped as several letters joined: with more holes than a letter has, longer than high, and
/// of strokes thin for its height. A sign with white figures on it is broader.
fn script(part: &Polygon, bounds: &Envelope) -> bool {
    let (long, high) = (bounds.max_x - bounds.min_x, bounds.max_y - bounds.min_y);
    part.holes.len() >= LETTERS && long >= LONG * high && mean_width(part) <= STROKE * high
}

/// `part` with its holes closed.
fn solid(part: &Polygon) -> Polygon {
    Polygon { outline: part.outline.clone(), holes: Vec::new() }
}

/// Whether `part` fills the `hole` and lies in it, by [`FILLS`].
fn fills(hole: &Polygon, part: &Polygon, meter: &mut Meter) -> Result<bool, Failed> {
    let both = ops::area_of(&joined(ops::intersection(std::slice::from_ref(hole), std::slice::from_ref(part), meter))?);
    Ok(both >= FILLS * hole.area().max(part.area()))
}

/// Whether `part`, its holes closed, touches one of `others`.
fn touches(part: &Polygon, others: &[Polygon], meter: &mut Meter) -> Result<bool, Failed> {
    let grown = joined(ops::buffered(&[solid(part)], TOUCHING, meter))?;
    Ok(!no_area(ops::area_of(&joined(ops::intersection(&grown, others, meter))?)))
}

/// Whether a hole of `ground` holds `part`: it lies in the hole, or on its edge where their colours abut.
fn holds(ground: &Polygon, part: &Polygon) -> bool {
    ground.holes.iter().any(|ring| part.outline.iter().any(|&at| geom::locate_in_ring(at, ring) != Location::Exterior))
}

/// `SC-W0906` of `sheet`, a shape of the plain paper round the picture, or of its ground in another colour.
fn sheet_left_out(sheet: &Element) -> Diagnostic {
    let rgb = sheet.thread.color;
    let (what, hint) = if is_paper(rgb) {
        (
            "plain paper round the picture",
            format!("turn `{IGNORE_BACKGROUND}` off (`stitch plan --set {IGNORE_BACKGROUND}=false`), or give the shape settings"),
        )
    } else {
        ("ground of the picture", format!("leave `{PAPER}` as it is, without `{PAPER_ANY}`"))
    };
    let message = format!("This area is the {what}, {rgb}, so it is left out as the picture's background.");
    Diagnostic::new(Code::AutoBackground, message).with_element(sheet.id.clone()).with_fix(Fix::Hint(format!("To sew it, {hint}.")))
}

/// `SC-I0933` of `ground`, a shape of the ground of the picture in a colour that paper can't have, which sews.
fn ground_sews(ground: &Element) -> Diagnostic {
    let message = format!("This area is the ground of the picture, {}, and it sews.", ground.thread.color);
    let hint = format!("On cloth of that colour, leave it out: set `{PAPER}` to `{PAPER_ANY}` (`stitch plan --set {PAPER}={PAPER_ANY}`).");
    Diagnostic::new(Code::AutoGround, message).with_element(ground.id.clone()).with_fix(Fix::Hint(hint))
}

/// `SC-W0906` of the `n` windows that show the background left out; nothing of none.
fn windows_left_out(n: usize) -> Option<Diagnostic> {
    let message = match n {
        0 => return None,
        1 => "1 area of the background's colour shows it through a hole of a shape on it, as inside an `o`, so it is left out too.".to_string(),
        n => format!("{n} areas of the background's colour show it through the holes of shapes on it, as inside an `o`, so they are left out too."),
    };
    Some(Diagnostic::new(Code::AutoBackground, message))
}

/// `SC-W0906` of the `n` rims left out with the paper; nothing of none.
fn rims_left_out(n: usize) -> Option<Diagnostic> {
    let message = match n {
        0 => return None,
        1 => "1 thin rim of nearly the background's colour, as a JPEG file leaves round a shape, is left out with it.".to_string(),
        n => format!("{n} thin rims of nearly the background's colour, as a JPEG file leaves round a shape, are left out with it."),
    };
    Some(Diagnostic::new(Code::AutoBackground, message))
}
