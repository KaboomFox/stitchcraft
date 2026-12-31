//! Thread palettes and nearest-colour matching.
//!
//! Some formats store a palette index per colour block instead of a colour (PES stores Brother PEC
//! indices, and JEF Janome's). Writing such a format means picking, for each thread, the palette entry that looks most like
//! it: the smallest CIEDE2000 difference ([`color`]), ties broken by the lower index so the choice never
//! depends on iteration order.
//!
//! A machine knows threads only by their entries, so 2 different threads written as one entry are one
//! thread to it: it shows the same colour for both, and a change between them reads as a stop. So the
//! threads of a design are given entries together ([`Palette::assign`]): different threads different
//! entries while they last, those whose differences add up to the least (module `least`). A thread read from
//! such a file already is an entry ([`Palette::entry_of`]), and is written back as it, machine-special
//! entries included. A thread more than [`FAR`] from its entry will not look like it on the machine.
//!
//! The entry is only the name a machine's screen shows. The thread keeps its own colour everywhere else, and
//! [`words`] say it in plain words. CIEDE2000 forgives a grey thread a vivid entry of its lightness, and a person
//! doesn't, so an entry much more colourful than the thread counts as further from it (`VIVID`). It also takes a dark red for
//! near to a fuchsia, a blue to a purple and a strong red to a pink, so an entry of another hue (`TURNED`) or a paler one
//! (`PALE`) counts as further too. And the entries of a plan's threads go by how much of it each sews
//! ([`Palette::assign_plan`]): a few stitches don't take White from a white ground.
//!
//! A palette's threads are also written as a GIMP palette ([`Palette::gpl`]), for VectorCraft's Image Trace
//! to trace a picture in them.

pub mod color;
mod gpl;
mod least;
mod words;

mod brother_pec;
mod janome;

pub use brother_pec::BROTHER_PEC;
pub use janome::JANOME;
pub use words::words;

use std::collections::{BTreeMap, BTreeSet};

use stitchcraft_core::{Budget, Exhausted, Meter};

use crate::plan::StitchPlan;
use crate::profile::PaletteId;
use crate::thread::{Rgb, Thread};
use color::{Lab, ciede2000};

/// One palette entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaletteEntry {
    /// The index the format stores.
    pub index: u8,
    /// The thread's name, as the machine shows it.
    pub name: &'static str,
    /// The colour matching measures against.
    pub color: Rgb,
    /// Whether automatic matching may choose this entry (false for machine-special entries).
    pub matchable: bool,
}

/// The entries a design's threads are written as ([`Palette::assign`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Assigned {
    /// The entry of each thread, in order.
    pub entries: Vec<&'static PaletteEntry>,
    /// How many different threads there are.
    pub threads: usize,
    /// How many of them have an entry another of them has too: the different threads less the entries
    /// they have.
    pub shared: usize,
    /// The CIEDE2000 difference between each thread and its entry, in order.
    pub differences: Vec<f64>,
}

/// The CIEDE2000 difference above which a thread looks unlike the entry it is written as: a person sees
/// another colour, not another shade (`SC-W0607`). On the repository's designs and the review drawings,
/// every thread further than 13 from its entry looks another colour beside it, pure blue named Purple at
/// 13.7, as it was before M13.140, the nearest, and every thread nearer a shade of it, #B02A2A named Red at 12.3 the furthest.
pub const FAR: f64 = 13.0;

/// How much more colourful than a thread, in CIELAB's chroma, its entry may be before it counts as further from it: this, or
/// the thread's own chroma where that is more.
const VIVID: f64 = 15.0;
/// How much further it then counts for each step of chroma more.
const VIVID_COST: f64 = 0.75;

/// How much paler than a thread ([`Lab::depth`]) its entry may be before it counts as further from it.
const PALE: f64 = 0.05;
/// How much further it then counts for each whole step of depth less.
const PALE_COST: f64 = 30.0;
/// How far the entry's hue may lie from the thread's ([`Lab::hue_apart`]) before it counts as further from it.
const TURNED: f64 = 5.0;
/// How much further it then counts for each step of hue.
const TURNED_COST: f64 = 0.85;

/// The share of a design's stitching that every thread counts for in the total, beside the share it sews: the entries of 2
/// threads that sew next to nothing still go to the nearer.
const SPECK: f64 = 0.02;

/// How far the entry of colour `entry` is from the thread of colour `thread` when an entry is chosen for it: their
/// CIEDE2000 difference, and more where the entry is much more colourful, paler or of another hue.
fn unlike(thread: Lab, entry: Lab) -> f64 {
    let more = entry.chroma() - thread.chroma();
    ciede2000(thread, entry)
        + VIVID_COST * (more - VIVID.max(thread.chroma())).max(0.0)
        + PALE_COST * (thread.depth() - entry.depth() - PALE).max(0.0)
        + TURNED_COST * (thread.hue_apart(entry) - TURNED).max(0.0)
}

/// A table of thread colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Which palette this is.
    pub id: PaletteId,
    /// Its name.
    pub name: &'static str,
    /// The entries, by ascending index.
    pub entries: &'static [PaletteEntry],
}

impl Palette {
    /// The matchable entry closest to `color` (CIEDE2000; lower index on ties), or `None` for a palette
    /// without matchable entries.
    pub fn nearest(&self, color: Rgb) -> Option<&'static PaletteEntry> {
        self.least(color, ciede2000)
    }

    /// The matchable entry that `far` says is least far from `color`; the lower index on ties.
    fn least(&self, color: Rgb, far: fn(Lab, Lab) -> f64) -> Option<&'static PaletteEntry> {
        let target = Lab::from_rgb(color);
        let mut best: Option<(&'static PaletteEntry, f64)> = None;
        for entry in self.entries.iter().filter(|e| e.matchable) {
            let distance = far(target, Lab::from_rgb(entry.color));
            if best.is_none_or(|(_, d)| distance < d) {
                best = Some((entry, distance));
            }
        }
        best.map(|(entry, _)| entry)
    }

    /// The entry with `index`.
    pub fn entry(&self, index: u8) -> Option<&'static PaletteEntry> {
        self.entries.iter().find(|e| e.index == index)
    }

    /// The entry `thread` is, if it is one: the entry with its colour and its name, as a file read with this
    /// palette names its threads. Entries matching never picks are included.
    pub fn entry_of(&self, thread: &Thread) -> Option<&'static PaletteEntry> {
        let name = thread.name.as_deref()?;
        self.entries.iter().find(|e| e.color == thread.color && e.name == name)
    }

    /// The entries `threads` are written as, one for each, in order (REQ-THREAD-002). A thread that is an
    /// entry ([`Palette::entry_of`]) is written as that entry. The others get the entries matching may pick:
    /// different threads different entries, those whose CIEDE2000 differences, with what a much more colourful, a paler or
    /// a turned entry counts further, add up to the least (the module `least`). Equal threads, of one colour and name, share an entry. With more threads than entries
    /// left, the entries go to the nearest pairs first, ties to the thread that comes first, then to the
    /// lower index, and each thread left is written as its nearest entry, which another thread has too.
    ///
    /// `None` when a thread needs an entry and the palette has none that matching may pick, or when the
    /// work runs past [`Budget::DEFAULT`], which no palette of 64 entries comes near. Costs a colour
    /// difference for each different thread and each entry matching may pick, and the assignment's steps.
    pub fn assign<'t>(&self, threads: impl IntoIterator<Item = &'t Thread>) -> Option<Assigned> {
        self.assign_within(threads, Vec::new, &mut Budget::DEFAULT.meter()).ok().flatten()
    }

    /// The entries the threads of `plan` are written as, one for each of its colour entries ([`StitchPlan::color_entries`]):
    /// [`Palette::assign`], with each thread's difference counted by how much of the design it sews (REQ-THREAD-002).
    /// So where 2 threads want one entry, a few stitches don't take it from a thread that fills the design.
    pub fn assign_plan(&self, plan: &StitchPlan) -> Option<Assigned> {
        let entries = plan.color_entries();
        let lengths = || {
            let mut blocks = vec![0.0; plan.blocks.len()];
            for stitch in plan.sewn_stitches() {
                if let Some(sum) = blocks.get_mut(stitch.block) {
                    *sum += stitch.length();
                }
            }
            // A block's stitching counts at its first entry. The entries of its stops have the same thread.
            let mut blocks = blocks.into_iter();
            entries.iter().map(|entry| if entry.stop { 0.0 } else { blocks.next().unwrap_or_default() }).collect()
        };
        self.assign_within(entries.iter().map(|entry| entry.thread), lengths, &mut Budget::DEFAULT.meter()).ok().flatten()
    }

    /// [`Palette::assign`] for threads that sew `lengths`, in their order, charging `meter`. The lengths are asked for only
    /// where 2 threads have one nearest entry: else each gets its nearest, however much it sews.
    fn assign_within<'t>(
        &self,
        threads: impl IntoIterator<Item = &'t Thread>,
        lengths: impl FnOnce() -> Vec<f64>,
        meter: &mut Meter,
    ) -> Result<Option<Assigned>, Exhausted> {
        // The different threads, by colour and name, in the order they first come, and the entry of each.
        let mut index: BTreeMap<(Rgb, Option<&str>), usize> = BTreeMap::new();
        let (mut order, mut distinct): (Vec<usize>, Vec<(&Thread, Option<&'static PaletteEntry>)>) = (Vec::new(), Vec::new());
        for thread in threads {
            meter.charge(1)?;
            let next = distinct.len();
            let i = *index.entry((thread.color, thread.name.as_deref())).or_insert(next);
            if i == next {
                distinct.push((thread, self.entry_of(thread)));
            }
            order.push(i);
        }
        let taken: BTreeSet<u8> = distinct.iter().filter_map(|(_, entry)| entry.map(|e| e.index)).collect();
        let choices: Vec<(&'static PaletteEntry, Lab)> =
            self.entries.iter().filter(|e| e.matchable && !taken.contains(&e.index)).map(|e| (e, Lab::from_rgb(e.color))).collect();
        let open: Vec<usize> = (0..distinct.len()).filter(|&i| distinct.get(i).is_some_and(|(_, entry)| entry.is_none())).collect();
        let mut differences: Vec<Vec<f64>> = Vec::with_capacity(open.len());
        for &i in &open {
            meter.charge(u64::try_from(choices.len()).unwrap_or(u64::MAX))?;
            let color = Lab::from_rgb(distinct.get(i).map_or(Rgb::new(0, 0, 0), |(thread, _)| thread.color));
            differences.push(choices.iter().map(|&(_, lab)| unlike(color, lab)).collect());
        }
        let nearest = |row: &Vec<f64>| row.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map(|(column, _)| column);
        let wanted: BTreeSet<Option<usize>> = differences.iter().map(nearest).collect();
        let mut sewn = vec![0.0; distinct.len()];
        if wanted.len() < open.len() {
            for (&i, length) in order.iter().zip(lengths()) {
                if let Some(sum) = sewn.get_mut(i) {
                    *sum += length;
                }
            }
        }
        let all: f64 = sewn.iter().sum();
        let shares: Vec<f64> = open.iter().map(|&i| sewn.get(i).map_or(0.0, |&length| if all > 0.0 { length / all } else { 0.0 })).collect();
        let costs: Vec<Vec<i64>> =
            differences.iter().zip(&shares).map(|(row, share)| row.iter().map(|&d| least::cost(d * (share + SPECK))).collect()).collect();
        if let Some(mut columns) = least::least_total(&costs, choices.len(), meter)? {
            let colors: Vec<Rgb> = open.iter().filter_map(|&i| distinct.get(i).map(|(thread, _)| thread.color)).collect();
            least::in_order(&mut columns, &costs, &colors, &shares);
            for (&i, column) in open.iter().zip(columns) {
                if let (Some((_, slot)), Some(&(entry, _))) = (distinct.get_mut(i), choices.get(column)) {
                    *slot = Some(entry);
                }
            }
        } else {
            nearest_pairs_first(&mut distinct, &open, &differences, &choices);
        }
        let Some(entries) = distinct.iter().map(|&(thread, entry)| entry.or_else(|| self.least(thread.color, unlike))).collect::<Option<Vec<_>>>()
        else {
            return Ok(None);
        };
        let used = entries.iter().map(|e| e.index).collect::<BTreeSet<_>>().len();
        let shared = entries.len().saturating_sub(used);
        let apart: Vec<f64> =
            distinct.iter().zip(&entries).map(|((thread, _), entry)| ciede2000(Lab::from_rgb(thread.color), Lab::from_rgb(entry.color))).collect();
        let differences = order.iter().filter_map(|&i| apart.get(i).copied()).collect();
        let entries = order.iter().filter_map(|&i| entries.get(i).copied()).collect();
        Ok(Some(Assigned { entries, threads: apart.len(), shared, differences }))
    }
}

/// Gives the `open` threads of `distinct` entries of `choices` while they last, the nearest pairs of
/// `differences` (a row for each open thread) first, ties to the thread that comes first, then to the
/// lower index: the rule for more threads than entries.
fn nearest_pairs_first(
    distinct: &mut [(&Thread, Option<&'static PaletteEntry>)],
    open: &[usize],
    differences: &[Vec<f64>],
    choices: &[(&'static PaletteEntry, Lab)],
) {
    let mut pairs: Vec<(f64, usize, &'static PaletteEntry)> = Vec::new();
    for (&i, row) in open.iter().zip(differences) {
        pairs.extend(row.iter().zip(choices).map(|(&d, &(entry, _))| (d, i, entry)));
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.index.cmp(&b.2.index)));
    let mut taken: BTreeSet<u8> = BTreeSet::new();
    for (_, i, entry) in pairs {
        if !taken.contains(&entry.index)
            && let Some((_, slot)) = distinct.get_mut(i)
            && slot.is_none()
        {
            *slot = Some(entry);
            taken.insert(entry.index);
        }
    }
}

/// The colour that `text` names: `#rrggbb`, or the name of a thread that Brother's palette has, in any case, such as black. `None` for any other text.
pub fn named(text: &str) -> Option<Rgb> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let is_hex = hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit());
        return is_hex.then(|| u32::from_str_radix(hex, 16).ok()).flatten().map(Rgb::from_hex);
    }
    BROTHER_PEC.entries.iter().find(|entry| entry.matchable && entry.name.eq_ignore_ascii_case(text)).map(|entry| entry.color)
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::Point;

    use super::*;

    #[test]
    fn a_colour_is_named_by_a_thread_or_by_its_numbers() {
        assert_eq!([" black ", "BLACK", "#000000", "#0a5BcF"].map(named), [0, 0, 0, 0x0A5BCF].map(|hex| Some(Rgb::from_hex(hex))));
        assert_eq!(["", "blackish", "#00000", "#00000g", "#+12345", "000000"].map(named), [None; 6]);
    }
    use crate::{PlanBuilder, Provenance, Role};

    /// Spot checks against the published table (pyembroidery's PEC thread set).
    #[test]
    fn req_thread_001_brother_pec_matches_its_source_at_spot_checks() {
        let p = &BROTHER_PEC;
        assert_eq!(p.entries.len(), 64);
        for (index, name, rgb) in [
            (1, "Prussian Blue", 0x0E1F7C),
            (5, "Red", 0xED171F),
            (20, "Black", 0x000000),
            (29, "White", 0xF0F0F0),
            (37, "Leaf Green", 0x66BA49),
            (54, "Emerald Green", 0x00673E),
            (61, "Fresh Green", 0xE3F35B),
            (64, "Applique", 0xFFC8C8),
        ] {
            let entry = p.entry(index).unwrap();
            assert_eq!((entry.name, entry.color), (name, Rgb::from_hex(rgb)), "index {index}");
        }
        assert!(p.entries.windows(2).all(|w| w[0].index + 1 == w[1].index), "indices are 1..=64 in order");
        assert!(p.entry(0).is_none());
    }

    #[test]
    fn req_thread_001_every_thread_colour_matches_itself() {
        for entry in BROTHER_PEC.entries.iter().filter(|e| e.matchable) {
            assert_eq!(BROTHER_PEC.nearest(entry.color).map(|e| e.index), Some(entry.index), "{}", entry.name);
        }
    }

    #[test]
    fn a_tie_goes_to_the_lower_index() {
        static TWINS: [PaletteEntry; 3] = [
            PaletteEntry { index: 3, name: "Red", color: Rgb::new(237, 23, 31), matchable: true },
            PaletteEntry { index: 7, name: "Red again", color: Rgb::new(237, 23, 31), matchable: true },
            PaletteEntry { index: 9, name: "Blue", color: Rgb::new(14, 31, 124), matchable: true },
        ];
        let twins = Palette { entries: &TWINS, ..BROTHER_PEC };
        assert_eq!(twins.nearest(Rgb::new(237, 23, 31)).map(|e| e.index), Some(3));
        assert_eq!(twins.nearest(Rgb::new(230, 30, 40)).map(|e| e.index), Some(3), "two entries as near as each other");
    }

    #[test]
    fn applique_entries_are_never_chosen() {
        let pink = BROTHER_PEC.nearest(Rgb::from_hex(0xFFC8C8)).unwrap();
        assert!(pink.index < 62, "chose {}", pink.name);
    }

    /// The palette indices `threads` are written as.
    fn assigned(threads: &[Thread]) -> Vec<u8> {
        BROTHER_PEC.assign(threads).unwrap().entries.iter().map(|e| e.index).collect()
    }

    fn thread(rgb: u32) -> Thread {
        Thread::new(Rgb::from_hex(rgb))
    }

    #[test]
    fn req_thread_002_distinct_threads_get_distinct_entries() {
        // The nearest entry of both reds is Red, #ED171F, the second itself. Vermilion is 7.4 from the second and further
        // from the first, and of another hue, so the first is Red, whatever the order. White, #F0F0F0, keeps White.
        assert_eq!(assigned(&[thread(0xD81B24), thread(0xED171F)]), [5, 28]);
        assert_eq!(assigned(&[thread(0xED171F), thread(0xD81B24)]), [28, 5]);
        assert_eq!(assigned(&[thread(0xFFFFFF), thread(0xF0F0F0)]), [40, 29]);
        // Equal threads share their entry, and a thread alone gets its nearest.
        assert_eq!(assigned(&[thread(0xD81B24), thread(0x0A55A3), thread(0xD81B24)]), [5, 2, 5]);
        assert_eq!(assigned(&[thread(0xFF0000)]), [BROTHER_PEC.nearest(Rgb::from_hex(0xFF0000)).unwrap().index]);
        assert_eq!(assigned(&[]), Vec::<u8>::new());
        // Names tell threads apart too: 2 threads of one colour are 2 threads.
        assert_eq!(assigned(&[Thread::named(Rgb::from_hex(0xD81B24), "Isacord 1902"), thread(0xD81B24)]), [5, 28]);
    }

    #[test]
    fn req_thread_002_two_threads_that_want_one_entry_get_the_least_total() {
        // Both blues are nearest Sky Blue (32). Given to the nearer pair first, it goes to the darker and leaves the lighter
        // Light Blue (53), 20.3 away. The least total gives the darker Electric Blue (59), 10.4 away, and the lighter Sky
        // Blue, in either order.
        assert_eq!(assigned(&[thread(0x3C78AA), thread(0x3CA0D2)]), [59, 32]);
        assert_eq!(assigned(&[thread(0x3CA0D2), thread(0x3C78AA)]), [32, 59]);
        let apart = BROTHER_PEC.assign(&[thread(0x3C78AA), thread(0x3CA0D2)]).unwrap().differences;
        assert_eq!(apart.iter().map(|d| (d * 10.0).round() / 10.0).collect::<Vec<_>>(), [10.4, 9.6]);
    }

    #[test]
    fn req_thread_002_a_grey_thread_is_not_named_by_a_vivid_entry_of_its_lightness() {
        // CIEDE2000 alone is nearest a blue, a teal and a red, each of far more chroma than the thread.
        for (grey, vivid, named) in
            [(0x5B697F, "Cornflower Blue", "Pewter"), (0x55726B, "Teal Green", "Peacock Blue"), (0x7B6069, "Amber Red", "Gray")]
        {
            assert_eq!((BROTHER_PEC.nearest(Rgb::from_hex(grey)).unwrap().name, name(grey)), (vivid, named));
        }
        // The charge starts past VIVID, and is 0.75 for each step of chroma more. A grey has no hue to be turned from.
        let (thread, entry) = (Lab { l: 50.0, a: 0.0, b: 0.0 }, |a: f64| Lab { l: 50.0, a, b: 0.0 });
        assert_eq!(unlike(thread, entry(15.0)), ciede2000(thread, entry(15.0)));
        assert_eq!(unlike(thread, entry(25.0)), ciede2000(thread, entry(25.0)) + 7.5);
        // A thread of more chroma than VIVID may get an entry of twice its own.
        let more = |to: f64| unlike(entry(40.0), entry(to)) - ciede2000(entry(40.0), entry(to));
        assert!(more(80.0).abs() < 1e-9 && (more(90.0) - 7.5).abs() < 1e-9, "{} {}", more(80.0), more(90.0));
    }

    /// The name of the entry a thread of colour `rgb` alone is written as.
    fn name(rgb: u32) -> &'static str {
        BROTHER_PEC.assign(&[thread(rgb)]).unwrap().entries[0].name
    }

    #[test]
    fn req_thread_002_a_colour_keeps_its_hue() {
        // CIEDE2000 alone names dark reds by a fuchsia, a blue by a purple and a green by a pale mint.
        for (color, other, named) in [
            (0xA12030, "Dark Fuchsia", "Red"),
            (0x78141E, "Dark Fuchsia", "Red"),
            (0x0000FF, "Purple", "Prussian Blue"),
            (0x00FF00, "Mint Green", "Leaf Green"),
        ] {
            assert_eq!((BROTHER_PEC.nearest(Rgb::from_hex(color)).unwrap().name, name(color)), (other, named));
        }
        // A turn of hue counts 0.85 a step past TURNED.
        let (red, orange) = (Lab { l: 50.0, a: 40.0, b: 0.0 }, Lab { l: 50.0, a: 32.0, b: 24.0 });
        let turned = red.hue_apart(orange);
        assert!(turned > TURNED && (unlike(red, orange) - ciede2000(red, orange) - 0.85 * (turned - 5.0)).abs() < 1e-9, "{turned}");
    }

    #[test]
    fn req_thread_002_a_deep_colour_is_not_named_by_a_paler_one() {
        // Of 2 reds of one chroma and hue as far from the thread in lightness, the darker is the nearer: the lighter is pink.
        let red = |l: f64| Lab { l, a: 50.0, b: 0.0 };
        let far = |l: f64| unlike(red(50.0), red(l)) - ciede2000(red(50.0), red(l));
        assert!(far(35.0).abs() < 1e-9);
        // Its depth is 50 / 75 and the lighter's 50 / 90: 30 for each whole step of depth past PALE.
        assert!((far(65.0) - 30.0 * (50.0 / 75.0 - 50.0 / 90.0 - 0.05)).abs() < 1e-9, "{}", far(65.0));
    }

    /// A plan that sews a line of each length, in mm, in each thread in turn, with a stop after each where `stops`.
    fn lines(threads: &[(Thread, f64)], stops: bool) -> StitchPlan {
        let mut b = PlanBuilder::new(threads[0].0.clone());
        for (i, (thread, length)) in threads.iter().enumerate() {
            if i > 0 {
                b.change_thread(thread.clone());
            }
            let y = i as f64;
            b.jump(Point::new(0.0, y).unwrap(), Provenance::plan(Role::Travel));
            b.stitch(Point::new(0.0, y).unwrap(), Provenance::plan(Role::Top));
            b.stitch(Point::new(*length, y).unwrap(), Provenance::plan(Role::Top));
            if stops {
                b.stop(None);
            }
        }
        b.finish()
    }

    #[test]
    fn req_thread_002_the_thread_that_sews_more_gets_the_entry_2_want() {
        // Both whites want White, #F0F0F0. The one that sews more gets it, and the other is Warm Gray, in either order.
        let (white, cream) = (thread(0xFFFFFF), thread(0xF4F4EE));
        for stops in [false, true] {
            let named = |a: (&Thread, f64), b: (&Thread, f64)| {
                let entries = BROTHER_PEC.assign_plan(&lines(&[(a.0.clone(), a.1), (b.0.clone(), b.1)], stops)).unwrap().entries;
                entries.iter().step_by(if stops { 2 } else { 1 }).map(|e| e.index).collect::<Vec<_>>()
            };
            assert_eq!(named((&white, 100.0), (&cream, 1.0)), [29, 40]);
            assert_eq!(named((&white, 1.0), (&cream, 100.0)), [40, 29]);
            assert_eq!(named((&cream, 1.0), (&white, 100.0)), [40, 29]);
            // One that sews no length counts for the least there is.
            assert_eq!(named((&white, 0.0), (&cream, 100.0)), [40, 29]);
        }
        // Of 2 threads of one colour, told apart by their names, too.
        let (a, b) = (Thread::named(white.color, "a"), Thread::named(white.color, "b"));
        assert_eq!(
            BROTHER_PEC.assign_plan(&lines(&[(a, 1.0), (b, 9.0)], false)).unwrap().entries.iter().map(|e| e.index).collect::<Vec<_>>(),
            [40, 29]
        );
        // The lengths are asked for only where 2 threads want one entry.
        let asks = |threads: &[Thread]| {
            let mut asked = false;
            BROTHER_PEC
                .assign_within(
                    threads,
                    || {
                        asked = true;
                        Vec::new()
                    },
                    &mut Budget::DEFAULT.meter(),
                )
                .unwrap()
                .unwrap();
            asked
        };
        assert!(asks(&[white.clone(), cream.clone()]) && !asks(&[white.clone(), thread(0xED171F)]) && !asks(&[white.clone(), white.clone()]));
        // A plan that sews no length gives entries as the threads alone do.
        let still = lines(&[(white.clone(), 0.0), (cream.clone(), 0.0)], false);
        assert_eq!(BROTHER_PEC.assign_plan(&still), BROTHER_PEC.assign(&[white, cream]));
    }

    #[test]
    fn req_thread_002_a_thread_that_is_an_entry_is_written_as_that_entry() {
        // As a PES file is read: each thread has its entry's colour and name, the appliqué steps included,
        // which colour matching never picks. Entries 63 and 64 share a colour; their names tell them apart.
        let read: Vec<Thread> = [62, 63, 64, 5].iter().map(|&i| BROTHER_PEC.entry(i).unwrap()).map(|e| Thread::named(e.color, e.name)).collect();
        assert_eq!(read.iter().map(|t| BROTHER_PEC.entry_of(t).map(|e| e.index)).collect::<Vec<_>>(), [Some(62), Some(63), Some(64), Some(5)]);
        // Red read from a file keeps Red, and a thread of its colour without its name takes the next nearest.
        let mut threads = read;
        threads.extend([thread(0xED171F), thread(0xFFC864)]);
        assert_eq!(assigned(&threads), [62, 63, 64, 5, 28, 12]);
        assert_eq!(BROTHER_PEC.entry_of(&thread(0xED171F)), None);
        assert_eq!(BROTHER_PEC.entry_of(&Thread::named(Rgb::from_hex(0xED171F), "Blue")), None);
    }

    #[test]
    fn req_thread_002_when_the_entries_run_out_threads_share_their_nearest() {
        // The 61 colours matching may pick, each its own entry, and 2 threads more: their nearest entries,
        // Red and White, are taken, so each shares its nearest.
        let mut threads: Vec<Thread> = BROTHER_PEC.entries.iter().filter(|e| e.matchable).map(|e| Thread::new(e.color)).collect();
        assert_eq!(threads.len(), 61);
        threads.extend([thread(0xD81B24), thread(0xFFFFFF)]);
        let indices = assigned(&threads);
        assert_eq!(indices.get(..61), Some(&(1..=61).collect::<Vec<u8>>()[..]));
        assert_eq!(indices.get(61..), Some(&[5, 29][..]));
        let counted = BROTHER_PEC.assign(&threads).unwrap();
        assert_eq!((counted.threads, counted.shared), (63, 2));
        // Without Vermilion's own colour, Vermilion is left for the nearest pair of the 3 threads left: the
        // darker red's, whose nearest, Red, is taken. White and a near black share their nearest.
        let mut threads: Vec<Thread> = BROTHER_PEC.entries.iter().filter(|e| e.matchable && e.index != 28).map(|e| Thread::new(e.color)).collect();
        threads.extend([thread(0xD81B24), thread(0xFFFFFF), thread(0x050505)]);
        assert_eq!(assigned(&threads).get(60..), Some(&[28, 29, 20][..]));
        // Equal threads are one thread, and share nothing with another.
        let counted = BROTHER_PEC.assign(&[thread(0xD81B24), thread(0xD81B24)]).unwrap();
        assert_eq!((counted.threads, counted.shared), (1, 0));
    }

    #[test]
    fn req_thread_001_matching_is_perceptual_not_rgb_distance() {
        let name = |rgb| BROTHER_PEC.nearest(Rgb::from_hex(rgb)).map(|e| e.name);
        // Distance in RGB would pick "Red" (#ED171F) for pure red and "Deep Gold" for CSS orange. People
        // see Vermilion (ΔE00 3.4, against 5.0 for Red) and Pumpkin (4.4) as closer, and so does CIEDE2000.
        assert_eq!(name(0xFF0000), Some("Vermilion"));
        assert_eq!(name(0xFFA500), Some("Pumpkin"));
        assert_eq!(name(0x808080), Some("Gray"));
        assert_eq!(name(0xFFFFFF), Some("White"));
    }
}
