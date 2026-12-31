//! A picture and a name in one design: where the name lies, how large each is, and `stitch join` run on the 2.
//!
//! **Why joined after they are planned.** A photo takes up to a minute to plan and a name a moment. A person who moves the name about, or
//! tries it larger, waits for the name alone.
//!
//! **Room.** A photo opens as large as the hoop holds, which leaves none for a name under it. So the picture is made as much smaller as
//! the name needs, once, and the window says so. A border that makes a patch of the 2 leaves less room for both ([`Border::room`]).

use std::ffi::OsStr;

use serde_json::Value;

use crate::look::{CLOTH, MARGIN};
use crate::stitch::{
    Border, Change, Cloth, Design, Machine, Picture, Programs, Sewn, Spool, TOO_LONG, Trouble, after, as_asked, folder, lacking, longer, read,
};

/// `stitch`'s code for a design that sews thick.
const THICK: &str = "SC-W0913";
/// How far a name lies from the picture, in millimetres.
const GAP: f32 = 5.0;
/// The room `stitch` leaves at the edge of the hoop, on 2 sides together.
const EDGE: f32 = 1.0;
/// The smallest a picture is made for a name, on its longer side, in millimetres.
const SMALLEST: f32 = 30.0;
/// What is said when a picture that can't be smaller leaves no room for a name.
const NO_ROOM: &str = "Your hoop has no room left beside this design. Go back and choose Tiny, or sew the name by itself.";
/// How much lighter or darker than what is under it a name's thread is, from 0 to 255: with less it is hard to read.
const READABLE: u32 = 90;
/// How many places across, and as many down, are looked at under a name.
const SAMPLES: usize = 24;

/// Where a name lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Above the picture.
    Above,
    /// On it, near its lower edge.
    On,
    /// Below it.
    Below,
    /// Where it was dragged: its middle, so many millimetres to the right of the picture's and below it.
    At([f32; 2]),
}

/// The name that goes with a picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    /// The words.
    pub words: String,
    /// The folder of their font.
    pub font: &'static str,
    /// How tall the capitals are. Without a height they are as tall as the font is made for, and no wider than the picture.
    pub height: Option<f32>,
    /// Where it lies.
    pub spot: Spot,
    /// The thread picked for it. Without one it sews in the picture's thread that is read best where it lies.
    pub thread: Option<Spool>,
}

/// The picture to go with it: the design, how large and turned it was asked for, and its threads that were changed.
#[derive(Clone, Debug)]
pub struct Beside {
    /// The design.
    pub design: Design,
    /// Its size, as [`Programs::sew`] takes it.
    pub size: Option<f32>,
    /// How far it is turned.
    pub turn: u16,
    /// The threads picked in the place of its own.
    pub changes: Vec<Change>,
    /// The border round the design and its name, which makes them a patch.
    pub border: Option<Border>,
    /// Whether a loose line sews round them first.
    pub line: bool,
    /// The cloth whose colour the design leaves bare.
    pub cloth: Option<Cloth>,
}

impl Beside {
    /// The room that `hoop`, with the 2 turned `turn` degrees in it, has for them.
    pub fn room(border: Option<Border>, hoop: [f32; 2], turn: u16) -> [f32; 2] {
        let hoop = turned(hoop, turn);
        border.map_or(hoop, |border| border.room(hoop))
    }
}

/// A picture and a name as they sew together.
#[derive(Clone, Debug)]
pub struct Both {
    /// The 2 in one design.
    pub joined: Sewn,
    /// The picture alone, in its own threads.
    pub picture: Sewn,
    /// The name alone.
    pub name: Sewn,
    /// The threads the picture sews in here, one for each place in its file's list.
    pub threads: Vec<String>,
    /// The pictures of the 2, each in the threads it sews in here.
    pub shown: [Picture; 2],
    /// Where the middle of the name is, from the middle of the picture.
    pub at: [f32; 2],
    /// The thread the name sews in.
    pub thread: [u8; 3],
    /// The size the picture was asked for in the end.
    pub size: Option<f32>,
    /// The border round both.
    pub border: Option<Border>,
    /// Whether the picture was made smaller, to leave room for the name.
    pub made_smaller: bool,
    /// Whether the name lies on so much thread of the picture that it sews stiff.
    pub thick: bool,
}

/// `hoop` as a design turned `turn` degrees lies in it.
pub fn turned(hoop: [f32; 2], turn: u16) -> [f32; 2] {
    let [across, down] = hoop;
    if turn.is_multiple_of(180) { hoop } else { [down, across] }
}

/// The box round a `picture` and a `name` so large, the name's middle `at` from the picture's: its middle from the picture's, and its size.
pub fn around(picture: [f32; 2], name: [f32; 2], at: [f32; 2]) -> ([f32; 2], [f32; 2]) {
    let along = |picture: f32, name: f32, at: f32| {
        let (from, to) = ((-picture / 2.0).min(at - name / 2.0), (picture / 2.0).max(at + name / 2.0));
        ((from + to) / 2.0, to - from)
    };
    let ([wide, tall], [long, high], [x, y]) = (picture, name, at);
    let ((left, width), (down, height)) = (along(wide, long, x), along(tall, high, y));
    ([left, down], [width, height])
}

/// `at`, moved as little as it takes for `hoop` to hold a `picture` and a `name` so large.
pub fn held(at: [f32; 2], picture: [f32; 2], name: [f32; 2], hoop: [f32; 2]) -> [f32; 2] {
    let along = |at: f32, picture: f32, name: f32, room: f32| {
        // The name may stick out as far as there is room, and always lie on the picture.
        let farthest = (room - EDGE - (picture + name) / 2.0).max((picture - name) / 2.0).max(0.0);
        at.clamp(-farthest, farthest)
    };
    let ([x, y], [wide, tall], [long, high], [across, down]) = (at, picture, name, hoop);
    [along(x, wide, long, across), along(y, tall, high, down)]
}

impl Spot {
    /// Where the middle of a `name` so large lies from the middle of a `picture`, in `hoop`.
    pub fn of(self, picture: [f32; 2], name: [f32; 2], hoop: [f32; 2]) -> [f32; 2] {
        let ([_, tall], [_, high]) = (picture, name);
        let beside = (tall + high) / 2.0 + GAP;
        let at = match self {
            Spot::Above => [0.0, -beside],
            Spot::On => [0.0, ((tall - high) / 2.0 - GAP).max(0.0)],
            Spot::Below => [0.0, beside],
            Spot::At(at) => at,
        };
        held(at, picture, name, hoop)
    }

    /// How many times as large a `picture` can be, at most 1, for `hoop` to hold it with a `name` here.
    fn room(self, picture: [f32; 2], name: [f32; 2], hoop: [f32; 2]) -> f32 {
        let ([wide, tall], [_, high], [across, down]) = (picture, name, hoop);
        let taken = if matches!(self, Spot::Above | Spot::Below) { GAP + high } else { 0.0 };
        // A hair is no reason to plan a photo again.
        let times = ((across - EDGE) / wide.max(0.1)).min((down - EDGE - taken) / tall.max(0.1));
        if times > 0.999 { 1.0 } else { times }
    }
}

/// How light a colour is, from 0 to 255.
fn light([red, green, blue]: [u8; 3]) -> u32 {
    (u32::from(red) * 3 + u32::from(green) * 6 + u32::from(blue)) / 10
}

/// The one of `threads` that stands out most from what is `under` it, if it can be read there.
fn standing_out(threads: impl Iterator<Item = [u8; 3]>, under: u32) -> Option<[u8; 3]> {
    threads.max_by_key(|thread| light(*thread).abs_diff(under)).filter(|thread| light(*thread).abs_diff(under) >= READABLE)
}

/// How light the drawing `drawn` of a picture so large is, on average, where a `name` lies `at`: the cloth beside the picture, and on it
/// the picture's threads.
fn under((drawn, cloth): (&Picture, Option<&Cloth>), picture: [f32; 2], name: [f32; 2], at: [f32; 2]) -> u32 {
    let cloth = light(cloth.map_or([CLOTH.r(), CLOTH.g(), CLOTH.b()], |cloth| cloth.rgb));
    let ([across, down], pixels) = (drawn.size, drawn.rgba.as_chunks::<4>().0);
    // The pixel at one of the places along a name so long, `at` from the middle of a picture so wide, drawn in `count` pixels.
    let seen = |step: usize, [at, name, picture]: [f32; 3], count: usize| {
        let along = at + name * ((step as f32 + 0.5) / SAMPLES as f32 - 0.5);
        let place = (along / (picture + 2.0 * MARGIN) + 0.5) * count as f32;
        (place >= 0.0 && place < count as f32).then_some(place as usize)
    };
    let ([wide, tall], [long, high], [x, y]) = (picture, name, at);
    let lights = (0..SAMPLES * SAMPLES).map(|sample| {
        let place = seen(sample % SAMPLES, [x, long, wide], across).zip(seen(sample / SAMPLES, [y, high, tall], down));
        let pixel = place.and_then(|(left, top)| pixels.get(top * across + left));
        pixel.map_or(cloth, |[red, green, blue, _]| light([*red, *green, *blue]))
    });
    lights.sum::<u32>() / (SAMPLES * SAMPLES) as u32
}

impl Programs {
    /// The picture `beside` and `name`, joined for `machine` and turned `turn` degrees together. What of them is `known` as it sews isn't
    /// planned again, unless it has to be smaller.
    pub fn both(&self, beside: &Beside, name: &Name, known: (Option<Sewn>, Option<Sewn>), machine: &Machine, turn: u16) -> Result<Both, Trouble> {
        let hoop = Beside::room(beside.border, machine.hoop, turn);
        let [across, _] = hoop;
        let mut picture = match known.0 {
            Some(picture) => picture,
            None => self.sew_with(&beside.design, machine, beside.turn, beside.size, (None, beside.cloth.as_ref()))?,
        };
        let too_long = |trouble: Trouble| if trouble.is_too_large() { Trouble { plain: TOO_LONG, ..trouble } } else { trouble };
        let letter = |height: Option<f32>| self.letter(&name.words, name.font, machine, 0, height).map_err(too_long);
        let mut sewn = match known.1 {
            Some(sewn) => sewn,
            None => letter(name.height)?,
        };
        // A name nobody has made larger is no wider than the picture, and none is wider than the hoop.
        let widest = if name.height.is_none() { picture.size[0].min(across - EDGE) } else { across - EDGE };
        if sewn.size[0] > widest {
            sewn = letter(Some(sewn.asked(widest / sewn.size[0], hoop)))?;
        }
        let (mut size, mut made_smaller) = (beside.size, false);
        // The smallest the picture can be: a design that came as a machine file allows little.
        let least = (picture.sizes.map_or(SMALLEST, |[least, _]| least) / longer(picture.size)).min(1.0);
        let mut times = name.spot.room(picture.size, sewn.size, hoop);
        if times < least {
            // Then the name takes the room that is left.
            let left = hoop[1] - EDGE - GAP - picture.size[1] * least;
            sewn = letter(Some(sewn.asked((left / sewn.size[1]).max(0.0), hoop)))?;
            times = name.spot.room(picture.size, sewn.size, hoop);
            if times < least {
                return Err(Trouble { plain: NO_ROOM, details: format!("{:?} and {:?} mm in {hoop:?} mm", picture.size, sewn.size) });
            }
        }
        if times < 1.0 {
            size = Some(picture.asked(times, machine.hoop));
            picture = self.sew_with(&beside.design, machine, beside.turn, size, (None, beside.cloth.as_ref()))?;
            made_smaller = true;
        }
        let at = name.spot.of(picture.size, sewn.size, hoop);
        let beneath = under((&picture.picture, picture.cloth.as_ref()), picture.size, sewn.size, at);
        let threads = picture.planned.threads.iter().map(|thread| after(thread.rgb, &beside.changes).0);
        // Letters in several threads keep them, and so do letters no thread of the picture can be read in.
        let own = match &sewn.planned.threads[..] {
            [only] => name.thread.as_ref().map(|spool| spool.rgb).or_else(|| standing_out(threads, beneath)).unwrap_or(only.rgb),
            threads => threads.first().map(|thread| thread.rgb).unwrap_or_default(),
        };
        let picked = name.thread.as_ref().filter(|spool| spool.rgb == own);
        let threads = threads_of(&picture, |thread| as_asked(after(thread, &beside.changes)))
            .chain(threads_of(&sewn, |thread| if sewn.planned.threads.len() == 1 { as_asked((own, picked)) } else { as_asked((thread, None)) }));
        let (joined, thick) = self.join([&picture, &sewn], at, &threads.collect::<Vec<_>>(), machine, (turn, beside.border))?;
        let to = Spool { rgb: own, name: String::new(), named: picked.and_then(|spool| spool.named.clone()) };
        let of_name = match &sewn.planned.threads[..] {
            [only] if only.rgb != own => vec![Change { from: only.rgb, to }],
            _ => Vec::new(),
        };
        let shown = |part: &Sewn, changes: &[Change]| match changes {
            [] => Ok(part.picture.clone()),
            changes => self.coloured(part.clone(), machine, changes, false).map(|part| part.picture),
        };
        let shown = [shown(&picture, &beside.changes)?, shown(&sewn, &of_name)?];
        let threads = threads_of(&picture, |thread| as_asked(after(thread, &beside.changes))).collect();
        let joined = if beside.line { self.coloured(joined, machine, &[], true)? } else { joined };
        Ok(Both { joined, threads, shown, picture, name: sewn, at, thread: own, size, border: beside.border, made_smaller, thick })
    }

    /// The files of a picture and a name as `stitch join` makes one of them, the name's middle `at` from the picture's, in `threads`, one for
    /// each place in the lists of both, turned and with a border as the last says. Says too whether so much thread lies on one spot that `stitch` warns of it.
    fn join(
        &self,
        [picture, name]: [&Sewn; 2],
        [x, y]: [f32; 2],
        threads: &[String],
        machine: &Machine,
        (turn, border): (u16, Option<Border>),
    ) -> Result<(Sewn, bool), Trouble> {
        let folder = folder()?;
        let at = |name: &str| folder.path().join(name).with_extension(&machine.extension);
        let (first, added, file, drawn) = (at("picture"), at("name"), at("both"), folder.path().join("both.png"));
        for (path, design) in [(&first, picture), (&added, name)] {
            std::fs::write(path, &design.planned.file).map_err(|error| Trouble::of("", &error.to_string()))?;
        }
        let (place, degrees) = (format!("--at={x:.1},{y:.1}"), format!("--turn={turn}"));
        let mut words = vec![first.as_os_str(), added.as_os_str(), OsStr::new(&place), OsStr::new(&degrees)];
        words.extend([OsStr::new("--profile"), OsStr::new(&machine.id)]);
        words.extend([OsStr::new("--output"), file.as_os_str(), OsStr::new("--preview"), drawn.as_os_str()]);
        let border = border.map(Border::asked);
        if let Some(border) = &border {
            words.extend([OsStr::new("--patch"), OsStr::new(border)]);
        }
        let cloth = picture.cloth.as_ref().map(Cloth::asked);
        words.extend(cloth.as_deref().map(OsStr::new));
        let threads: Vec<String> = (1..).zip(threads).map(|(place, thread)| format!("--thread={place}={thread}")).collect();
        words.extend(threads.iter().map(OsStr::new));
        let report = self.run("join", &words, &folder.path().join("report.json"))?;
        let joined = Sewn::read(&report, read(&file)?, &read(&drawn)?).ok_or_else(lacking)?;
        // A DST file doesn't say where a thread is cut.
        let trims = joined.trims.max(picture.planned.trims + name.planned.trims);
        let thick = report.get("diagnostics").and_then(Value::as_array).is_some_and(|all| all.iter().any(|said| said["code"] == THICK));
        Ok((Sewn { trims, turn, cloth: picture.cloth.clone(), ..joined }, thick))
    }
}

/// What `asked` makes of the thread of each place in the list of `design`.
fn threads_of(design: &Sewn, asked: impl Fn([u8; 3]) -> String) -> impl Iterator<Item = String> {
    let mut places: Vec<(usize, String)> =
        design.planned.threads.iter().flat_map(|thread| thread.places.iter().map(|place| (*place, asked(thread.rgb)))).collect();
    places.sort_by_key(|(place, _)| *place);
    places.into_iter().map(|(_, thread)| thread)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::stitch::Edge;

    const HOOP: [f32; 2] = [130.0, 180.0];

    #[test]
    fn a_name_lies_above_below_or_on_the_picture_and_in_the_hoop() {
        let (picture, name) = ([100.0, 80.0], [60.0, 20.0]);
        assert_eq!(Spot::Below.of(picture, name, HOOP), [0.0, 55.0]);
        assert_eq!(Spot::Above.of(picture, name, HOOP), [0.0, -55.0]);
        // On the picture it is as far from the lower edge as beside it.
        assert_eq!(Spot::On.of(picture, name, HOOP), [0.0, 25.0]);
        assert_eq!(Spot::At([10.0, -20.0]).of(picture, name, HOOP), [10.0, -20.0]);
        // Dragged out of the hoop it stays at the edge: 129 mm across hold both, and 179 mm down.
        let (_, size) = around(picture, name, Spot::At([500.0, -500.0]).of(picture, name, HOOP));
        assert_eq!(size, [129.0, 179.0]);
        // Beside a picture as large as the hoop there is no room, and on it there is.
        assert_eq!(held([500.0, 500.0], [129.0, 179.0], name, HOOP), [34.5, 79.5]);
        assert_eq!(held([500.0, 5.0], [20.0, 20.0], [129.0, 20.0], HOOP), [54.5, 5.0]);
    }

    #[test]
    fn a_border_leaves_less_room_for_both_and_a_circle_holds_their_corners() {
        let room = |border: Option<Border>, turn: u16| Beside::room(border, HOOP, turn);
        assert_eq!(
            (room(None, 90), room(Some(Border::of(Edge::AroundIt)), 0), room(Some(Border::of(Edge::Square)), 90)),
            ([180.0, 130.0], [119.0, 169.0], [169.0, 119.0])
        );
        let [across, down] = room(Some(Border::of(Edge::Circle)), 0);
        assert!((across.hypot(down) + 11.0 - 130.0).abs() < 0.01, "{across} × {down}");
    }

    #[test]
    fn the_box_round_both_holds_both() {
        assert_eq!(around([100.0, 80.0], [60.0, 20.0], [0.0, 55.0]), ([0.0, 12.5], [100.0, 105.0]));
        assert_eq!(around([100.0, 80.0], [60.0, 20.0], [40.0, 0.0]), ([10.0, 0.0], [120.0, 80.0]));
        assert_eq!(around([20.0, 20.0], [60.0, 40.0], [0.0, 0.0]), ([0.0, 0.0], [60.0, 40.0]));
    }

    #[test]
    fn a_picture_is_made_as_much_smaller_as_the_name_needs() {
        let name = [60.0, 20.0];
        assert_eq!(Spot::Below.room([100.0, 80.0], name, HOOP), 1.0);
        // 179 mm less 25 for the name and the gap are 154 for the picture.
        assert_eq!(Spot::Above.room([100.0, 179.0], name, HOOP), 154.0 / 179.0);
        assert_eq!(Spot::On.room([100.0, 179.0], name, HOOP), 1.0);
        assert_eq!(Spot::At([0.0, 5.0]).room([129.0, 179.0], name, turned(HOOP, 90)), 129.0 / 179.0, "on its side");
        assert_eq!((turned(HOOP, 180), turned(HOOP, 270)), (HOOP, [180.0, 130.0]));
    }

    #[test]
    fn a_name_sews_in_the_thread_that_is_read_best_where_it_lies() {
        let threads = || [[250, 240, 200], [30, 60, 90], [200, 0, 0]].into_iter();
        assert_eq!([standing_out(threads(), 238), standing_out(threads(), 50)], [Some([30, 60, 90]), Some([250, 240, 200])]);
        assert_eq!((standing_out([[250, 240, 200], [200, 200, 0]].into_iter(), 238), standing_out(std::iter::empty(), 0)), (None, None));
    }

    #[test]
    fn what_is_under_a_name_is_the_picture_or_the_cloth_beside_it() {
        // A dark picture, 96 mm across and down with the cloth round it, 1 pixel for each 10 mm.
        let drawn = Picture { size: [10, 10], rgba: [10, 10, 10, 255].repeat(100) };
        let at = |x: f32, y: f32| under((&drawn, None), [96.0, 96.0], [40.0, 20.0], [x, y]);
        let cloth = light([CLOTH.r(), CLOTH.g(), CLOTH.b()]);
        assert_eq!([at(0.0, 0.0), at(0.0, 70.0), at(80.0, 0.0)], [10, cloth, cloth]);
        // Half on it and half beside it.
        assert_eq!(at(50.0, 0.0), (10 + cloth) / 2);
    }
}
