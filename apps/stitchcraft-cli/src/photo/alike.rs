//! 2 small parts that look alike are laid alike: the last step on a laid photo, and nothing else moves.
//!
//! **Why.** The eyes of a face are a few patches of a few square millimetres. Each is laid and priced alone, so one may
//! end in black and the other in dark brown, or one may join the fur while the other stays. A person sees that before
//! anything else in the picture. No eye is looked for: any small parts that look alike are held to the same.
//!
//! **One thread for both** ([`same_thread`]). 2 small patches are look-alikes when the photo has nearly one colour in
//! them, they are about as large, and their outlines lie on each other, mirrored or moved. When each is the other's
//! only look-alike and their threads differ, both take the thread that stands out more from what lies round both.
//!
//! **A lost twin comes back** ([`bring_back`]). Where a small patch stands, and the photo's look-alike of its place
//! ([`super::look`]) holds none, the pixels there that were nearest that thread before any patch joined are laid in it
//! again, as large as the engine sews at the least ([`SEWN_MM2`]). It must bring the place clearly nearer to the photo.
//!
//! **What stays.** A pair laid alike already, a part without a look-alike and every pixel outside the 2 patches are as
//! they were. A patch takes no thread that lies beside it, and none that is far from its own colour.

use stitchcraft_core::{Exhausted, Meter, math};

use super::lay::{Cloth, FINER, Patches};
use super::look::{Pair, Turn, pairs, turned};
use super::sheet::Sheet;
use super::{Colour, apart, number, units};

/// The least and the most a small patch covers, in square millimetres.
const SMALL_MM2: (f64, f64) = (0.3, 12.0);
/// The least a patch covers for the engine to sew it as itself, in square millimetres: it merges smaller ones into
/// their neighbours.
const KEPT_MM2: f64 = 1.0;
/// The least a patch brought back covers, in square millimetres: enough that its traced outline is over [`KEPT_MM2`].
pub const SEWN_MM2: f64 = 1.2;
/// The standard deviation a patch's own colour is averaged over, in millimetres.
const OWN_MM: f64 = 0.15;

/// How far a patch's colour is from what lies round it for a twin of it to come back.
const CLEAR: f64 = 10.0;
/// How far a patch's colour is from what lies round it for it to have a look-alike at all.
const TOLD: f64 = 6.0;
/// How far apart the photo's colours in 2 look-alikes are at the most.
const COLOUR: f64 = 14.0;
/// The most their areas differ, as a ratio.
const LARGER: f64 = 2.6;
/// How far apart their middles are: this many times the larger's side at the least, and this many millimetres at the
/// most.
const APART: (f64, f64) = (1.3, 30.0);
/// The least share of their outlines that they have in common.
const SHAPE: f64 = 0.55;
/// How alike 2 patches are at the least, and how much more than either is like a third.
const ALIKE: (f64, f64) = (0.45, 0.08);
/// The most a patch may lose for its look-alike's thread, in distance.
const DEAR: f64 = 10.0;
/// How much nearer to the photo a patch brought back brings its place, in distance.
const NEARER: f64 = 12.0;

/// `cloth`, laid from `sheet`, with its look-alikes laid alike.
pub fn settle(cloth: &mut Cloth, sheet: &Sheet, meter: &mut Meter) -> Result<(), Exhausted> {
    let colours = sheet.soft(OWN_MM, meter)?;
    let patches = cloth.patches(meter)?;
    let parts = small(cloth, &patches, &colours, meter)?;
    let like = Likeness::of(cloth, &parts, meter)?;
    let before = cloth.laid.clone();
    let paired = same_thread(cloth, &parts, &like);
    let stand = parts.iter().enumerate().filter(|(at, part)| !paired.contains(at) && part.stands >= CLEAR && part.mm2 >= KEPT_MM2);
    let stand: Vec<&Part> = stand.map(|(_, part)| part).collect();
    if stand.is_empty() {
        return Ok(());
    }
    let twins = parts.iter().enumerate().filter(|(at, part)| part.mm2 >= KEPT_MM2 && like.twin(*at).is_some());
    let twins: Vec<&Part> = twins.map(|(_, part)| part).collect();
    for Pair { from, to, size, turn } in pairs(sheet, meter)? {
        let [from, to] = [from, to].map(|at| at.map(|along| along * number(FINER) + 0.5));
        let size = size * number(FINER);
        for (here, there, turn) in [(from, to, Some(turn)), (to, from, back(turn))] {
            let Some(turn) = turn else { continue };
            for part in &stand {
                if !part.is_at(here, size, cloth) {
                    continue;
                }
                let place = part.pixels.iter().filter_map(|pixel| cloth.pixel(added(there, turned(turn, less(cloth.middle(*pixel), here)))));
                let place: Vec<usize> = place.collect();
                if let Some(twin) = twin(cloth, &before, part.thread, &place, &twins, meter)? {
                    cloth.set(&twin, part.thread);
                }
            }
        }
    }
    Ok(())
}

fn less([x, y]: [f64; 2], [p, q]: [f64; 2]) -> [f64; 2] {
    [x - p, y - q]
}

fn added([x, y]: [f64; 2], [p, q]: [f64; 2]) -> [f64; 2] {
    [x + p, y + q]
}

/// The turn that takes back `turn`; nothing for one that takes all to a line.
fn back([[a, b], [c, d]]: Turn) -> Option<Turn> {
    let by = a * d - b * c;
    (by.abs() > 1e-9).then(|| [[d / by, -b / by], [-c / by, a / by]])
}

/// A small patch.
#[derive(Debug)]
struct Part {
    thread: u16,
    pixels: Vec<usize>,
    /// What it covers, in square millimetres, and what its outline does, holes and all.
    mm2: f64,
    whole: f64,
    /// The middle of its outline, in pixels.
    middle: [f64; 2],
    /// The pixels in its outline, from its middle, in a picture where the outline covers 1.
    outline: Vec<[f64; 2]>,
    /// The photo's mean colour in it, and how far that is from the mean of what lies round it.
    colour: Colour,
    stands: f64,
    /// How many of the pixels round it are laid in each thread.
    round: Vec<usize>,
}

impl Part {
    /// Whether it is the place of `size` pixels round `at`: near its middle, and not much larger.
    fn is_at(&self, at: [f64; 2], size: f64, cloth: &Cloth) -> bool {
        let near = |pixel: &usize| {
            let [x, y] = less(cloth.middle(*pixel), at);
            x * x + y * y <= 0.64 * size * size
        };
        cloth.pixels(self.whole) <= 12.0 * size * size && self.pixels.iter().any(near)
    }

    /// How much the thread `thread` stands out from what lies round it: the mean of how far the threads there are.
    fn against(&self, thread: u16, cloth: &Cloth) -> f64 {
        let Some(own) = cloth.threads.get(usize::from(thread)) else { return 0.0 };
        let far = cloth.threads.iter().zip(&self.round).map(|(other, count)| apart(own.colour, other.colour) * number(*count));
        far.sum::<f64>() / number(self.round.iter().sum::<usize>().max(1))
    }
}

/// The small patches of `cloth` that don't reach a side of it. `colours` are the photo's, on its sheet.
fn small(cloth: &Cloth, patches: &Patches, colours: &[Colour], meter: &mut Meter) -> Result<Vec<Part>, Exhausted> {
    let photo = |pixel: usize| colours.get(cloth.on_sheet(pixel)).copied().unwrap_or_default();
    let (least, most) = (cloth.pixels(SMALL_MM2.0), cloth.pixels(SMALL_MM2.1));
    let mut parts = Vec::new();
    for pixels in (0..patches.count()).map(|at| patches.patch(at)) {
        let Some(thread) = pixels.first().and_then(|at| cloth.at(*at)) else { continue };
        if number(pixels.len()) < least || number(pixels.len()) > most || pixels.iter().any(|at| cloth.beside(*at).count() < 4) {
            continue;
        }
        let outline = Area::of(cloth, pixels, 9).filled();
        meter.charge(units(outline.held.len()))?;
        let near = outline.grown(false);
        let around = (0..7).fold(near.clone(), |around, _| around.grown(false));
        let round: Vec<usize> = around.pixels().filter(|at| !near.holds(*at) && cloth.at(*at).is_some()).collect();
        let mut beside = vec![0; cloth.threads.len()];
        for thread in near.grown(false).pixels().filter(|at| !outline.holds(*at)).filter_map(|at| cloth.at(at)) {
            if let Some(count) = beside.get_mut(usize::from(thread)) {
                *count += 1;
            }
        }
        let (Some(colour), Some(there)) = (mean(pixels.iter().map(|at| photo(*at))), mean(round.iter().map(|at| photo(*at)))) else { continue };
        let points: Vec<[f64; 2]> = outline.pixels().map(|at| cloth.middle(at)).collect();
        let count = number(points.len());
        let middle = points.iter().fold([0.0; 2], |sum, point| added(sum, *point)).map(|sum| sum / count);
        parts.push(Part {
            thread,
            pixels: pixels.to_vec(),
            mm2: number(pixels.len()) / cloth.pixels(1.0),
            whole: count / cloth.pixels(1.0),
            middle,
            outline: points.iter().map(|point| less(*point, middle).map(|along| along / count.sqrt())).collect(),
            colour,
            stands: apart(colour, there),
            round: beside,
        });
    }
    Ok(parts)
}

/// The mean of `colours`; nothing of none.
fn mean(colours: impl Iterator<Item = Colour>) -> Option<Colour> {
    let ([l, a, b], count) = colours.fold(([0.0; 3], 0usize), |([l, a, b], count), [x, y, z]| ([l + x, a + y, b + z], count + 1));
    (count > 0).then(|| [l, a, b].map(|sum| sum / number(count)))
}

/// How alike each small patch is to each it is like at all.
struct Likeness {
    like: Vec<Vec<(usize, f64)>>,
}

impl Likeness {
    /// Of `parts`, patches of `cloth`.
    fn of(cloth: &Cloth, parts: &[Part], meter: &mut Meter) -> Result<Likeness, Exhausted> {
        meter.charge(units(parts.len() * parts.len()))?;
        let mut like: Vec<Vec<(usize, f64)>> = vec![Vec::new(); parts.len()];
        for (i, x) in parts.iter().enumerate() {
            for (k, y) in parts.iter().enumerate().skip(i + 1) {
                let [across, down] = less(x.middle, y.middle);
                let gap = (across * across + down * down).sqrt() / cloth.per_mm;
                let (larger, colour) = (x.whole.max(y.whole) / x.whole.min(y.whole), apart(x.colour, y.colour));
                let near = gap > APART.0 * x.whole.max(y.whole).sqrt() && gap < APART.1;
                if !near || larger > LARGER || colour > COLOUR || x.stands.min(y.stands) < TOLD {
                    continue;
                }
                meter.charge(units(TURNS.len() * x.outline.len()))?;
                let shape = common(x, y);
                if shape < SHAPE {
                    continue;
                }
                let alike = shape - colour / 50.0 - 0.15 * (larger - 1.0) / (LARGER - 1.0);
                for (of, other) in [(i, k), (k, i)] {
                    if let Some(like) = like.get_mut(of) {
                        like.push((other, alike));
                    }
                }
            }
        }
        Ok(Likeness { like })
    }

    /// The patches most like the patch `of` but `but`, and how much; 0 when it is like none.
    fn next(&self, of: usize, but: usize) -> f64 {
        self.like.get(of).into_iter().flatten().filter(|(at, _)| *at != but).map(|(_, alike)| *alike).fold(0.0, f64::max)
    }

    /// The one patch that the patch `of` is most like, when that is most like it too.
    fn twin(&self, of: usize) -> Option<usize> {
        let most = |of: usize| self.like.get(of)?.iter().max_by(|x, y| x.1.total_cmp(&y.1).then(y.0.cmp(&x.0)));
        let (twin, _) = most(of).filter(|(_, alike)| *alike >= ALIKE.0)?;
        most(*twin).filter(|(back, _)| *back == of).map(|_| *twin)
    }
}

/// Gives each 2 patches of `parts` that are each other's only look-alikes one thread; the numbers of those it did.
fn same_thread(cloth: &mut Cloth, parts: &[Part], like: &Likeness) -> Vec<usize> {
    let pairs = like.like.iter().enumerate().flat_map(|(i, like)| like.iter().filter(move |(k, _)| i < *k).map(move |(k, alike)| (i, *k, *alike)));
    let mut pairs: Vec<(usize, usize, f64)> = pairs.filter(|(_, _, alike)| *alike >= ALIKE.0).collect();
    pairs.sort_by(|x, y| y.2.total_cmp(&x.2));
    let mut done: Vec<usize> = Vec::new();
    for (i, k, alike) in pairs {
        let Some((x, y)) = parts.get(i).zip(parts.get(k)) else { continue };
        let alone = alike - like.next(i, k).max(like.next(k, i)) >= ALIKE.1;
        if x.thread == y.thread || x.mm2.min(y.mm2) < KEPT_MM2 || done.contains(&i) || done.contains(&k) || !alone {
            continue;
        }
        // The thread that shows against what lies round both.
        let shows = |thread: u16| x.against(thread, cloth).min(y.against(thread, cloth));
        let (keeps, takes) = if shows(x.thread) >= shows(y.thread) { (x, y) } else { (y, x) };
        let more = takes.pixels.iter().map(|at| cloth.cost(*at, keeps.thread) - cloth.cost(*at, takes.thread)).sum::<f64>();
        let touches = takes.round.get(usize::from(keeps.thread)).is_some_and(|count| *count > 0);
        if more > DEAR * number(takes.pixels.len()) || touches {
            continue;
        }
        cloth.set(&takes.pixels, keeps.thread);
        done.extend([i, k]);
    }
    done
}

/// The pixels to lay in `thread` for a look-alike of a patch to come back at `place`, where the patch would lie; nothing
/// where one stands, where the photo shows none, or where something else was changed since `before`.
fn twin(
    cloth: &Cloth,
    before: &[Option<u16>],
    thread: u16,
    place: &[usize],
    twins: &[&Part],
    meter: &mut Meter,
) -> Result<Option<Vec<usize>>, Exhausted> {
    let place = Area::of(cloth, place, 14).grown(false).shrunk();
    meter.charge(units(place.held.len()))?;
    let (count, mm2) = (number(place.count()), cloth.pixels(1.0));
    let moved = |area: &Area| area.pixels().any(|at| before.get(at) != cloth.laid.get(at));
    // What stands there already, but for a patch too small to be sewn.
    let own = place.all(|at| cloth.at(at) == Some(thread));
    let sewn = own.holding(own.patches(true).into_iter().filter(|patch| number(patch.len()) >= KEPT_MM2 * mm2));
    let standing = place.pixels().filter(|at| sewn.holds(*at)).count();
    if count < SMALL_MM2.0 * mm2 || number(standing) > 0.15 * count || moved(&place) {
        return Ok(None);
    }
    // The pixels round there nearest the thread, their largest patch, without its threads and thin ends.
    let near = (0..FINER * 2).fold(place.clone(), |near, _| near.grown(false));
    let wanted = near.only(|at| own.holds(at) || cloth.nearest(at) == Some(thread)).largest().filled();
    let core = wanted.shrunk().grown(false).largest().grown(false);
    let mut back = wanted.only(|at| core.holds(at));
    let touches = |area: &Area| area.grown(false).pixels().any(|at| !area.holds(at) && cloth.at(at) == Some(thread));
    let size = number(back.count());
    let covers = |part: &Part| number(part.pixels.iter().filter(|at| back.holds(**at)).count()) > 0.3 * number(part.pixels.len());
    if size < (0.35 * count).max(0.5 * mm2) || size > 2.0 * count || touches(&back) || twins.iter().any(|part| covers(part)) {
        return Ok(None);
    }
    let common = number(back.pixels().filter(|at| place.holds(*at)).count());
    // A patch too small would be sewn in the thread round it.
    let mut round = vec![0usize; cloth.threads.len()];
    for other in back.grown(false).pixels().filter(|at| !back.holds(*at)).filter_map(|at| cloth.at(at)) {
        if let Some(count) = round.get_mut(usize::from(other)) {
            *count += 1;
        }
    }
    let most = round.iter().enumerate().rev().max_by_key(|(_, count)| **count).and_then(|(thread, _)| u16::try_from(thread).ok());
    let shown = |at: usize| cloth.at(at).filter(|own| *own != thread).or(most);
    let nearer: f64 = back.pixels().filter_map(|at| Some(cloth.cost(at, shown(at)?) - cloth.cost(at, thread))).sum();
    if common < 0.25 * (size + count - common) || nearer < NEARER * size {
        return Ok(None);
    }
    for square in [false, true, false, true] {
        if number(back.count()) < SEWN_MM2 * mm2 {
            back = back.grown(square).only(|at| cloth.at(at).is_some());
        }
    }
    let sews = number(back.count()) >= SEWN_MM2 * mm2 && !touches(&back) && !moved(&back);
    Ok(sews.then(|| back.pixels().collect()))
}

/// The angles 2 outlines are laid on each other at, in degrees.
const TURNS: [f64; 5] = [-24.0, -12.0, 0.0, 12.0, 24.0];
/// How many cells the picture an outline is compared in has along each side, and how many to the outline's own side.
const CELLS: (usize, f64) = (33, 10.0);

/// The share of the outlines of `x` and `y` that both cover, drawn as large as each other, `x` mirrored in the line half way
/// between them or as it is, and turned a little.
fn common(x: &Part, y: &Part) -> f64 {
    let [across, down] = less(y.middle, x.middle);
    let gap = (across * across + down * down).sqrt().max(1e-6);
    let (u, v) = (across / gap, down / gap);
    let own = drawn(y.outline.iter().copied());
    let mut most = 0.0;
    for [[a, b], [c, d]] in [[[1.0 - 2.0 * u * u, -2.0 * u * v], [-2.0 * u * v, 1.0 - 2.0 * v * v]], [[1.0, 0.0], [0.0, 1.0]]] {
        for degrees in TURNS {
            let (sin, cos) = math::sin_cos(math::to_radians(degrees));
            let turn = [[cos * a - sin * c, cos * b - sin * d], [sin * a + cos * c, sin * b + cos * d]];
            let other = drawn(x.outline.iter().map(|point| turned(turn, *point)));
            let count = |both: fn(bool, bool) -> bool| number(own.iter().zip(&other).filter(|(x, y)| both(**x, **y)).count());
            most = f64::max(most, count(|x, y| x && y) / count(|x, y| x || y).max(1.0));
        }
    }
    most
}

/// The cells that the points `outline`, from the middle, cover.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // Held to the cells.
fn drawn(outline: impl Iterator<Item = [f64; 2]>) -> Vec<bool> {
    let (side, fine) = CELLS;
    let mut counts = vec![0usize; side * side];
    for point in outline {
        let [x, y] = point.map(|along| (along * fine).round() + number(side / 2));
        let inside = 0.0..number(side);
        if inside.contains(&x)
            && inside.contains(&y)
            && let Some(count) = counts.get_mut(y as usize * side + x as usize)
        {
            *count += 1;
        }
    }
    let most = counts.iter().copied().max().unwrap_or_default();
    // A cell between those of a coarse outline is covered too: each is told with those to its left and above.
    let of = |x: usize, y: usize| counts.get(y * side + x).copied().unwrap_or_default();
    let four = |at: usize| {
        let (x, y) = (at % side, at / side);
        let (left, above) = (x.saturating_sub(1), y.saturating_sub(1));
        of(x, y) + of(left, y) + of(x, above) + of(left, above)
    };
    (0..side * side).map(|at| 5 * four(at) > 4 * most).collect()
}

/// Some of a cloth's pixels, in a window of it.
#[derive(Clone, Debug)]
struct Area {
    /// The window's left and top edges, and its size.
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    /// How many pixels wide the cloth is.
    across: usize,
    /// Whether each of the window's pixels is one of them.
    held: Vec<bool>,
}

impl Area {
    /// `pixels` of `cloth`, in a window that reaches `margin` pixels past them, or to the cloth's side.
    fn of(cloth: &Cloth, pixels: &[usize], margin: usize) -> Area {
        let across = cloth.width.max(1);
        let ends = |of: fn(usize, usize) -> usize, most: usize| {
            let along = pixels.iter().map(|at| of(*at, across));
            let least = along.clone().min().unwrap_or_default().saturating_sub(margin);
            (least, (along.max().unwrap_or_default() + margin + 1).min(most) - least)
        };
        let ((left, width), (top, height)) = (ends(|at, across| at % across, cloth.width), ends(|at, across| at / across, cloth.height));
        let mut area = Area { left, top, width, height, across, held: vec![false; width * height] };
        for at in pixels {
            if let Some(held) = area.place(*at).and_then(|at| area.held.get_mut(at)) {
                *held = true;
            }
        }
        area
    }

    /// The place in the window of the cloth's pixel `at`.
    fn place(&self, at: usize) -> Option<usize> {
        let (x, y) = ((at % self.across).checked_sub(self.left)?, (at / self.across).checked_sub(self.top)?);
        (x < self.width && y < self.height).then_some(y * self.width + x)
    }

    /// Whether the cloth's pixel `at` is one of them.
    fn holds(&self, at: usize) -> bool {
        self.place(at).and_then(|at| self.held.get(at)).copied().unwrap_or_default()
    }

    /// The pixels, as the cloth's.
    fn pixels(&self) -> impl Iterator<Item = usize> + '_ {
        self.held.iter().enumerate().filter(|(_, held)| **held).map(|(at, _)| self.on_cloth(at))
    }

    /// The cloth's pixel at the place `at` of the window.
    fn on_cloth(&self, at: usize) -> usize {
        (self.top + at / self.width) * self.across + self.left + at % self.width
    }

    /// How many there are.
    fn count(&self) -> usize {
        self.held.iter().filter(|held| **held).count()
    }

    /// Those of them that `keep` keeps.
    fn only(&self, keep: impl Fn(usize) -> bool) -> Area {
        let held = self.held.iter().enumerate().map(|(at, held)| *held && keep(self.on_cloth(at))).collect();
        Area { held, ..self.clone() }
    }

    /// All of the window's pixels that `keep` keeps.
    fn all(&self, keep: impl Fn(usize) -> bool) -> Area {
        let held = (0..self.held.len()).map(|at| keep(self.on_cloth(at))).collect();
        Area { held, ..self.clone() }
    }

    /// The places of the window beside `at`, along its sides, or at its corners too in a `square`; how many are past
    /// the window's edge is how many fewer than 4 or 8 there are.
    fn beside(&self, at: usize, square: bool) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = (at % self.width, at / self.width);
        let steps: &[(isize, isize)] = &[(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)];
        let place = move |(across, down): &(isize, isize)| {
            let (x, y) = (x.checked_add_signed(*across)?, y.checked_add_signed(*down)?);
            (x < self.width && y < self.height).then_some(y * self.width + x)
        };
        steps.iter().take(if square { 8 } else { 4 }).filter_map(place)
    }

    fn is(&self, at: usize) -> bool {
        self.held.get(at).copied().unwrap_or_default()
    }

    /// They and the pixels beside them, at their corners too in a `square`.
    fn grown(&self, square: bool) -> Area {
        let held = (0..self.held.len()).map(|at| self.is(at) || self.beside(at, square).any(|other| self.is(other))).collect();
        Area { held, ..self.clone() }
    }

    /// Those of them with one of them on each side.
    fn shrunk(&self) -> Area {
        let held = (0..self.held.len()).map(|at| self.is(at) && self.beside(at, false).filter(|other| self.is(*other)).count() == 4).collect();
        Area { held, ..self.clone() }
    }

    /// The places that touch along their sides and are held, or not held, as `held` says: each patch of them.
    fn patches(&self, held: bool) -> Vec<Vec<usize>> {
        let mut left: Vec<bool> = self.held.iter().map(|own| *own == held).collect();
        let mut patches = Vec::new();
        for start in 0..left.len() {
            let mut patch = Vec::new();
            let mut take = |at: usize, patch: &mut Vec<usize>| {
                if let Some(left) = left.get_mut(at).filter(|left| **left) {
                    *left = false;
                    patch.push(at);
                }
            };
            take(start, &mut patch);
            let mut next = 0;
            while let Some(&at) = patch.get(next) {
                next += 1;
                for other in self.beside(at, false) {
                    take(other, &mut patch);
                }
            }
            if !patch.is_empty() {
                patches.push(patch);
            }
        }
        patches
    }

    /// The window with the places `patches` held.
    fn holding(&self, patches: impl Iterator<Item = Vec<usize>>) -> Area {
        let mut held = vec![false; self.held.len()];
        for at in patches.flatten() {
            if let Some(held) = held.get_mut(at) {
                *held = true;
            }
        }
        Area { held, ..self.clone() }
    }

    /// Their largest patch, the first of equals.
    fn largest(&self) -> Area {
        let largest = self.patches(true).into_iter().rev().max_by_key(Vec::len);
        self.holding(largest.into_iter())
    }

    /// They and the holes in them: what no way leads from to the window's edge.
    fn filled(&self) -> Area {
        let shut = |patch: &Vec<usize>| patch.iter().all(|at| self.beside(*at, false).count() == 4);
        self.holding(self.patches(true).into_iter().chain(self.patches(false).into_iter().filter(shut)))
    }
}
