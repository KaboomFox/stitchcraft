//! The design as the machine sews it, stitch by stitch (`REQ-RND-008`).
//!
//! **Why.** A person sees which part sews first and where the thread crosses the design, before any thread is spent.
//!
//! **How.** `stitch preview` writes where the needle goes, the file `stitch` made being read back. A stitch is painted once, into a picture
//! that stays, and only what is new goes to the screen. So a photo of 100,000 stitches plays as smoothly as a name.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use eframe::egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions, Vec2};
use serde_json::Value;

use crate::stitch::{Machine, Programs, Thread, Trouble, folder, lacking};

/// How thick a thread is drawn, in millimetres.
const THREAD: f32 = 0.4;
/// How thick one is drawn that lies loose, to be cut.
const LOOSE: f32 = 0.14;
/// The cloth left round the design, in millimetres.
const ROUND: f32 = 3.0;
/// How much of its colour a thread keeps at its edges, so that each stitch is seen.
const EDGE: f32 = 0.78;
/// It plays at least so many stitches a second,
const LEAST: f32 = 25.0;
/// and the whole design in at most so many seconds.
const LONGEST: f32 = 40.0;

/// How the thread gets to a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// Sewn.
    Sewn,
    /// Carried over the cloth without a stitch.
    Loose,
    /// Cut before.
    Cut,
}

/// A thread put on the machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Threading {
    /// Its colour.
    pub rgb: [u8; 3],
    /// What it is called.
    pub words: String,
    /// The first step it sews, from 0.
    from: usize,
}

/// Where the needle goes, in order.
#[derive(Clone, Debug)]
pub struct Playback {
    threads: Vec<Threading>,
    /// Each place in millimetres from the design's upper left corner, and how the thread gets there.
    steps: Vec<([f32; 2], How)>,
    /// How large it is, in millimetres.
    size: [f32; 2],
}

impl Playback {
    /// What `stitch preview -o FILE.json` wrote, in the colours and words of `threads` where they are the same ones.
    fn read(written: &Value, threads: &[Thread]) -> Option<Playback> {
        let mut played = Vec::new();
        for thread in written.get("threads")?.as_array()? {
            let hex = u32::from_str_radix(thread.get("color")?.as_str()?.strip_prefix('#')?, 16).ok()?;
            let [_, red, green, blue] = hex.to_be_bytes();
            let from = usize::try_from(thread.get("from")?.as_u64()?).ok()?;
            played.push(Threading { rgb: [red, green, blue], words: thread.get("name")?.as_str()?.to_string(), from });
        }
        // A machine file has the machine's own threads, and the picture beside this is in the design's.
        if threads.iter().map(|thread| thread.places.len()).sum::<usize>() == played.len() {
            for (thread, place) in threads.iter().flat_map(|thread| thread.places.iter().map(move |place| (thread, *place))) {
                let threading = played.get_mut(place.checked_sub(1)?)?;
                (threading.rgb, threading.words) = (thread.rgb, thread.words.clone());
            }
        }
        let numbers: Option<Vec<i32>> =
            written.get("steps")?.as_array()?.iter().map(|number| number.as_i64().and_then(|number| i32::try_from(number).ok())).collect();
        let (mut at, mut steps) = ([0_i32; 2], Vec::new());
        for &[right, down, how] in numbers?.as_chunks::<3>().0 {
            at = [at[0].checked_add(right)?, at[1].checked_add(down)?];
            let how = match how {
                0 => How::Sewn,
                1 => How::Loose,
                _ => How::Cut,
            };
            steps.push((at.map(|side| side as f32 / 10.0), how));
        }
        let bounds = steps.iter().fold(None, |bounds: Option<[[f32; 2]; 2]>, (at, _)| {
            let [least, most] = bounds.unwrap_or([*at; 2]);
            Some([[least[0].min(at[0]), least[1].min(at[1])], [most[0].max(at[0]), most[1].max(at[1])]])
        });
        let [least, most] = bounds.unwrap_or_default();
        for (at, _) in &mut steps {
            *at = [at[0] - least[0], at[1] - least[1]];
        }
        Some(Playback { threads: played, steps, size: [most[0] - least[0], most[1] - least[1]] })
    }

    /// The thread on the machine at the step `at`.
    fn thread(&self, at: usize) -> Option<&Threading> {
        self.threads.iter().rev().find(|thread| thread.from <= at)
    }
}

impl Programs {
    /// How the machine sews `file`, which has the threads `threads`.
    pub fn playback(&self, file: &[u8], machine: &Machine, threads: &[Thread]) -> Result<Playback, Trouble> {
        let folder = folder()?;
        let at = |name: &str| folder.path().join(name);
        let (design, played) = (at("design").with_extension(&machine.extension), at("played.json"));
        std::fs::write(&design, file).map_err(|error| Trouble::of("", &error.to_string()))?;
        let words = [design.as_os_str(), OsStr::new("--output"), played.as_os_str(), OsStr::new("--profile"), OsStr::new(&machine.id)];
        self.run("preview", &words, &at("report.json"))?;
        read(&played, threads).ok_or_else(lacking)
    }

    /// The page that prints `file` at its real size, titled `title`, in a file named `name`. It stays when the app closes, for the
    /// browser it is open in, until the system clears its folder for such files.
    pub fn page(&self, file: &[u8], machine: &Machine, title: &str, name: &str) -> Result<PathBuf, Trouble> {
        let (folder, pages) = (folder()?, std::env::temp_dir().join("StitchCraft pages"));
        let (design, page) = (folder.path().join("design").with_extension(&machine.extension), pages.join(format!("{name}.html")));
        let kept = std::fs::create_dir_all(&pages).and_then(|()| std::fs::write(&design, file));
        kept.map_err(|error| Trouble::of("", &error.to_string()))?;
        let title = format!("--title={title}");
        let words =
            [design.as_os_str(), OsStr::new("--output"), page.as_os_str(), OsStr::new("--profile"), OsStr::new(&machine.id), OsStr::new(&title)];
        self.run("preview", &words, &folder.path().join("report.json"))?;
        Ok(page)
    }
}

/// The playback in the file `played`.
fn read(played: &Path, threads: &[Thread]) -> Option<Playback> {
    Playback::read(&serde_json::from_slice(&std::fs::read(played).ok()?).ok()?, threads)
}

/// The picture the stitches are painted into.
struct Fabric {
    image: ColorImage,
    texture: TextureHandle,
    /// Pixels a millimetre.
    scale: f32,
    /// How many steps are painted.
    painted: usize,
}

/// A design being watched.
pub struct Watch {
    playback: Playback,
    /// How many steps are sewn.
    pub shown: usize,
    /// Whether it plays.
    pub playing: bool,
    /// The part of a stitch still owed to the time that has gone by.
    owed: f32,
    fabric: Option<Fabric>,
}

impl Watch {
    /// `playback`, about to play from its first stitch.
    pub fn new(playback: Playback) -> Watch {
        Watch { playback, shown: 0, playing: true, owed: 0.0, fabric: None }
    }

    /// How many stitches there are.
    pub fn count(&self) -> usize {
        self.playback.steps.len()
    }

    /// The thread on the machine now.
    pub fn thread(&self) -> Option<&Threading> {
        self.playback.thread(self.shown.saturating_sub(1))
    }

    /// Plays, from the first stitch again when all are sewn, or stops.
    pub fn play(&mut self) {
        self.playing = !self.playing;
        if self.playing && self.shown >= self.count() {
            self.shown = 0;
        }
    }

    /// Sews what `seconds` more allow.
    pub fn go_on(&mut self, seconds: f32) {
        if !self.playing {
            return;
        }
        // After a pause of the computer's it goes on where it was.
        self.owed += seconds.min(0.25) * (self.count() as f32 / LONGEST).max(LEAST);
        self.shown = (self.shown + self.owed as usize).min(self.count());
        self.owed = self.owed.fract();
        self.playing = self.shown < self.count();
    }

    /// The design as far as it is sewn, painted for a place `room` large, in the screen's pixels, and the needle's place on it,
    /// both sides from 0 to 1. No needle once all is sewn.
    pub fn paint(&mut self, ctx: &Context, room: Vec2) -> (&TextureHandle, Option<[f32; 2]>) {
        let whole = self.playback.size.map(|side| side + 2.0 * ROUND);
        let scale = (room.x / whole[0]).min(room.y / whole[1]).clamp(0.1, 40.0);
        let size = whole.map(|side| ((side * scale).round() as usize).max(1));
        // A stitch can't be taken off again, so going back begins from the first.
        self.fabric.take_if(|fabric| fabric.image.resolution() != size || fabric.painted > self.shown);
        let needle = self.shown.checked_sub(1).filter(|_| self.shown < self.count()).and_then(|last| self.playback.steps.get(last));
        let needle = needle.map(|(at, _)| [(at[0] + ROUND) / whole[0], (at[1] + ROUND) / whole[1]]);
        let Playback { steps, .. } = &self.playback;
        let fabric = self.fabric.get_or_insert_with(|| {
            let image = ColorImage::filled(size, Color32::TRANSPARENT);
            Fabric { texture: ctx.load_texture("sewing", image.clone(), TextureOptions::LINEAR), image, scale, painted: 0 }
        });
        let mut touched = Touched::default();
        for place in fabric.painted..self.shown {
            let before = place.checked_sub(1).and_then(|before| steps.get(before));
            let (Some((from, _)), Some((to, how)), Some(thread)) = (before, steps.get(place), self.playback.thread(place)) else { continue };
            let width = match how {
                How::Sewn => THREAD,
                How::Loose => LOOSE,
                How::Cut => continue,
            };
            let ends = [from, to].map(|at| at.map(|side| (side + ROUND) * fabric.scale));
            line(&mut fabric.image, ends, width * fabric.scale, thread.rgb, &mut touched);
        }
        fabric.painted = self.shown;
        if let Some((corner, size)) = touched.part() {
            fabric.texture.set_partial(corner, fabric.image.region_by_pixels(corner, size), TextureOptions::LINEAR);
        }
        (&fabric.texture, needle)
    }
}

/// The part of the picture that was painted on: its first and last column and row.
#[derive(Default)]
struct Touched(Option<[[usize; 2]; 2]>);

impl Touched {
    fn also(&mut self, first: [usize; 2], last: [usize; 2]) {
        let [least, most] = self.0.unwrap_or([first, last]);
        self.0 = Some([[least[0].min(first[0]), least[1].min(first[1])], [most[0].max(last[0]), most[1].max(last[1])]]);
    }

    /// Its corner and size.
    fn part(&self) -> Option<([usize; 2], [usize; 2])> {
        self.0.map(|[first, last]| (first, [last[0] + 1 - first[0], last[1] + 1 - first[1]]))
    }
}

/// Paints a thread `width` pixels thick between `ends`, darker at its edges, over what is there.
fn line(image: &mut ColorImage, ends: [[f32; 2]; 2], width: f32, rgb: [u8; 3], touched: &mut Touched) {
    let [from, to] = ends;
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = (along[0] * along[0] + along[1] * along[1]).max(f32::EPSILON);
    let half = width.max(1.0) / 2.0;
    let reach = |a: f32, b: f32, side: usize| {
        let last = side.saturating_sub(1);
        (((a.min(b) - half - 1.0).max(0.0) as usize).min(last), ((a.max(b) + half + 1.0).max(0.0) as usize).min(last))
    };
    let [wide, tall] = image.resolution();
    let ((left, right), (top, bottom)) = (reach(from[0], to[0], wide), reach(from[1], to[1], tall));
    touched.also([left, top], [right, bottom]);
    for y in top..=bottom {
        let Some(row) = image.pixels_mut().get_mut(y * wide + left..=y * wide + right) else { continue };
        for (x, pixel) in (left..).zip(row) {
            let at = [x as f32 + 0.5 - from[0], y as f32 + 0.5 - from[1]];
            let part = ((at[0] * along[0] + at[1] * along[1]) / length).clamp(0.0, 1.0);
            let away = (at[0] - along[0] * part).hypot(at[1] - along[1] * part);
            let covered = (half + 0.5 - away).clamp(0.0, 1.0);
            if covered > 0.0 {
                let light = 1.0 - (1.0 - EDGE) * (away / half).min(1.0).powi(2);
                let [red, green, blue] = rgb.map(|part| f32::from(part) * light * covered);
                let over = |new: f32, old: u8| (new + f32::from(old) * (1.0 - covered)).round() as u8;
                let [r, g, b, a] = pixel.to_array();
                *pixel = Color32::from_rgba_premultiplied(over(red, r), over(green, g), over(blue, b), over(255.0 * covered, a));
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
pub(crate) mod tests {
    use eframe::egui::vec2;
    use serde_json::json;

    use super::*;

    /// 2 stitches in the machine's blue, a loose thread to a third, and a stitch in red after a cut.
    fn written() -> Value {
        json!({
            "threads": [{ "color": "#0b3d91", "name": "Ultramarine", "stop": false, "from": 0 }, { "color": "#ff0000", "name": "Red", "stop": false, "from": 3 }],
            "steps": [-50, 20, 2, 100, 0, 0, 0, 50, 1, -100, 0, 2, 100, 0, 0],
        })
    }

    fn thread(rgb: [u8; 3], words: &str, places: &[usize]) -> Thread {
        Thread { rgb, words: words.into(), places: places.to_vec(), metres: 1.0 }
    }

    pub(crate) fn playback() -> Playback {
        Playback::read(&written(), &[]).unwrap()
    }

    #[test]
    fn a_design_plays_where_its_file_has_the_needle_and_in_its_own_threads() {
        let played = playback();
        let sewn = [([0.0, 0.0], How::Cut), ([10.0, 0.0], How::Sewn), ([10.0, 5.0], How::Loose), ([0.0, 5.0], How::Cut), ([10.0, 5.0], How::Sewn)];
        assert_eq!((played.steps.as_slice(), played.size), (sewn.as_slice(), [10.0, 5.0]));
        assert_eq!((played.threads[0].rgb, played.threads[0].words.as_str()), ([0x0b, 0x3d, 0x91], "Ultramarine"));
        // The picture beside it has the design's blue.
        let own = [thread([1, 2, 3], "dark blue", &[1]), thread([9, 0, 0], "red", &[2])];
        let played = Playback::read(&written(), &own).unwrap();
        assert_eq!((played.thread(2).unwrap().words.as_str(), played.thread(3).unwrap().rgb), ("dark blue", [9, 0, 0]));
        // A thread that sews nothing isn't played, and then nobody can say which is which.
        let played = Playback::read(&written(), &[thread([1, 2, 3], "dark blue", &[1, 2, 3])]).unwrap();
        assert_eq!(played.thread(0).unwrap().words, "Ultramarine");
        assert!(Playback::read(&json!({ "threads": [], "steps": ["a"] }), &[]).is_none());
    }

    #[test]
    fn it_plays_to_its_end_and_from_the_start_again() {
        let mut watch = Watch::new(playback());
        watch.go_on(0.1);
        assert_eq!((watch.shown, watch.playing), (2, true));
        watch.play();
        watch.go_on(0.1);
        assert_eq!((watch.shown, watch.playing), (2, false));
        watch.play();
        // However long the computer slept, no more than a quarter of a second is sewn at once.
        watch.go_on(900.0);
        assert_eq!((watch.shown, watch.playing), (5, false));
        watch.play();
        assert_eq!((watch.shown, watch.playing), (0, true));
    }

    #[test]
    fn stitches_are_painted_as_they_are_sewn_and_taken_off_on_the_way_back() {
        let ctx = Context::default();
        let mut watch = Watch::new(playback());
        // 16 × 11 mm with the cloth round it, at 10 pixels a millimetre.
        let mut painted = |shown: usize| {
            watch.shown = shown;
            let (texture, needle) = watch.paint(&ctx, vec2(160.0, 400.0));
            assert_eq!(texture.resolution(), [160, 110]);
            let image = &watch.fabric.as_ref().unwrap().image;
            let at = |x: usize, y: usize| image.pixels()[y * 160 + x].to_array();
            // The middle of the first stitch, of the loose thread and of the red stitch.
            ([at(80, 30), at(130, 55), at(80, 80)], needle)
        };
        let ([first, loose, red], needle) = painted(2);
        assert!(first[3] == 255 && first[2] > first[0] && loose[3] == 0 && red[3] == 0, "{first:?}");
        assert_eq!(needle, Some([13.0 / 16.0, 3.0 / 11.0]));
        let ([_, loose, red], needle) = painted(5);
        assert!(loose[3] > 0 && red[0] > 200 && red[2] == 0 && needle.is_none(), "{red:?}");
        let ([first, _, red], needle) = painted(1);
        assert!(first[3] == 0 && red[3] == 0 && needle.is_some());
    }
}
