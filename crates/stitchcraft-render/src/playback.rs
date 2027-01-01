//! A design played stitch by stitch, in the order it sews (`REQ-RND-008`).
//!
//! **Why.** A picture shows the finished design. It doesn't show that the eyes sew before the face, or that the needle crosses the whole hoop
//! between 2 letters. A person who watches it sew sees both before any thread is spent.
//!
//! **What it is.** [`Playback`] lists each place the needle goes down, in order, with how the thread got there, as the pictures' [`Scene`] has
//! it, and each time a thread is put on. So it shows what the machine does with a file, cuts and jump threads included. Whoever plays it draws one hole
//! after the other: the page here, or the simple app.
//!
//! **On paper** the same page is the design at its real size, with its threads, to lay on the cloth (`REQ-RND-010`). `playback/paper.js` makes it.
//!
//! **The page.** [`Playback::page`] is one HTML file that opens in any browser, with everything it needs in it. It opens no connection,
//! which its own policy forbids it. It shows the finished design first, and plays when asked, so nothing moves unasked. Its
//! controls are a browser's own buttons, slider and menu, which work by keyboard and for a screen reader. The script is
//! `playback/page.js`, and the page's text is in `playback/page.html`.

use core::fmt::Write as _;

use stitchcraft_core::Meter;
use stitchcraft_plan::palette::words;
use stitchcraft_plan::{ColorBlock, MachineProfile, Rgb, StitchKind, StitchPlan, TrimSupport, needs};

use crate::error::RenderError;
use crate::scene::{Arrival, GridPoint, Scene};

/// The page, with [`TITLE`], [`DATA`] and [`SCRIPT`] where what they stand for goes.
const PAGE: &str = include_str!("playback/page.html");
/// What the page runs.
const PLAYER: &str = concat!(include_str!("playback/paper.js"), include_str!("playback/page.js"));
const TITLE: &str = "{{title}}";
const DATA: &str = "{{data}}";
const SCRIPT: &str = "{{script}}";

/// A place the needle goes down, and how the thread gets there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// Where, in 0.1 mm from the hoop's centre.
    pub at: GridPoint,
    /// How the thread gets there from the step before.
    pub arrival: Arrival,
}

/// A thread put on the machine, or the same one after a stop.
#[derive(Clone, Debug, PartialEq)]
pub struct Threading {
    /// Its colour.
    pub color: Rgb,
    /// Its name, as the file or the design has it, or in plain words.
    pub name: String,
    /// Whether the machine only stops, and the thread stays on.
    pub stop: bool,
    /// The first step sewn with it, counted from 0.
    pub from: usize,
    /// About how many metres of it are sewn, until the next is put on.
    pub metres: f64,
}

/// A design as the machine sews it, step by step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playback {
    /// Each place the needle goes down, in order.
    pub steps: Vec<Step>,
    /// Each time a thread is put on, in order. One that sews nothing is left out.
    pub threads: Vec<Threading>,
}

impl Playback {
    /// How `plan` sews on a machine that cuts as `trims` says; 2 units of work per plan entry.
    pub fn of(plan: &StitchPlan, trims: TrimSupport, meter: &mut Meter) -> Result<Playback, RenderError> {
        let scene = Scene::of(plan, trims, meter)?;
        let steps: Vec<Step> = scene.holes.iter().map(|hole| Step { at: hole.at, arrival: hole.arrival }).collect();
        let mut threads: Vec<Threading> = Vec::new();
        let mut lengths = needs::metres(plan).into_iter();
        let mut from = 0;
        for ColorBlock { thread, stitches } in &plan.blocks {
            let mut metres = lengths.next().unwrap_or_default();
            let mut next = Some(false);
            for stitch in stitches {
                meter.charge(1)?;
                match stitch.kind {
                    StitchKind::Normal => {
                        if let Some(stop) = next.take() {
                            let name = thread.name.clone().unwrap_or_else(|| words(thread.color));
                            threads.push(Threading { color: thread.color, name, stop, from, metres });
                        }
                        from += 1;
                    }
                    StitchKind::Stop => {
                        next = Some(next.is_none_or(|stop| stop));
                        metres = lengths.next().unwrap_or_default();
                    }
                    StitchKind::Jump | StitchKind::Trim => {}
                }
            }
        }
        Ok(Playback { steps, threads })
    }

    /// The page that plays it, for a design called `name` that `machine` sews.
    pub fn page(&self, name: &str, machine: &MachineProfile) -> String {
        // The script goes in last, so that no text of a design's is taken for one of the page's places.
        let (before, after) = PAGE.split_once(DATA).unwrap_or((PAGE, ""));
        let title = |part: &str| part.replace(TITLE, &escaped(name));
        [&title(before), self.json(machine).as_str(), &title(after).replace(SCRIPT, PLAYER)].concat()
    }

    /// About how many minutes it sews on `machine`, without the time to change threads.
    pub fn minutes(&self, machine: &MachineProfile) -> usize {
        needs::minutes(self.steps.len(), Some(machine))
    }

    /// It as JSON, sewn on `machine`: `minutes`, `threads`, each `{"color", "name", "stop", "from", "metres"}`, and `steps`, 3 numbers for each: how far right and down of the step
    /// before, in 0.1 mm, and 0 for a stitch, 1 for a thread carried loose and 2 for a cut.
    pub fn json(&self, machine: &MachineProfile) -> String {
        let mut out = format!("{{\"minutes\":{},\"threads\":[", self.minutes(machine));
        for (place, thread) in self.threads.iter().enumerate() {
            let comma = if place > 0 { "," } else { "" };
            let Threading { color, name, stop, from, metres } = thread;
            let _ =
                write!(out, "{comma}{{\"color\":\"{color}\",\"name\":\"{}\",\"stop\":{stop},\"from\":{from},\"metres\":{metres:.2}}}", quoted(name));
        }
        out.push_str("],\"steps\":[");
        let mut before = GridPoint::default();
        for (place, Step { at, arrival }) in self.steps.iter().enumerate() {
            let how = match arrival {
                Arrival::Sewn => 0,
                Arrival::Loose => 1,
                Arrival::Cut => 2,
            };
            let comma = if place > 0 { "," } else { "" };
            let _ = write!(out, "{comma}{},{},{how}", at.x.saturating_sub(before.x), at.y.saturating_sub(before.y));
            before = *at;
        }
        out.push_str("]}");
        out
    }
}

/// `plan` up to and with its `last`th stitch, counted from 1 as a person counts them: what lies on the fabric by then.
pub fn sewn_until(plan: &StitchPlan, last: usize) -> StitchPlan {
    let mut left = last;
    let mut sewn = StitchPlan { blocks: Vec::new(), ..plan.clone() };
    for block in &plan.blocks {
        if left == 0 {
            break;
        }
        let mut stitches = Vec::new();
        for stitch in &block.stitches {
            if stitch.kind == StitchKind::Normal {
                let Some(fewer) = left.checked_sub(1) else { break };
                left = fewer;
            }
            stitches.push(*stitch);
        }
        sewn.blocks.push(ColorBlock { thread: block.thread.clone(), stitches });
    }
    sewn
}

/// `text` as HTML's text.
fn escaped(text: &str) -> String {
    text.chars().fold(String::with_capacity(text.len()), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '{' => out.push_str("&#123;"),
            c => out.push(c),
        }
        out
    })
}

/// `text` inside a JSON string that an HTML page holds in a `<script>`: nothing in it ends the string or the script.
fn quoted(text: &str) -> String {
    text.chars().fold(String::with_capacity(text.len()), |mut out, c| {
        if c.is_control() || matches!(c, '"' | '\\' | '<' | '>' | '&' | '\u{2028}' | '\u{2029}') {
            let mut units = [0; 2];
            for unit in c.encode_utf16(&mut units) {
                let _ = write!(out, "\\u{unit:04x}");
            }
        } else {
            out.push(c);
        }
        out
    })
}

#[cfg(test)]
mod tests;
