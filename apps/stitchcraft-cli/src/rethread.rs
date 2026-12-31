//! Another thread in the place of one a design sews with: `--thread FROM=TO` of `stitch plan`, `stitch export`, `stitch lettering` and
//! `stitch convert` (roadmap step M16.9, `REQ-CLI-068`).
//!
//! **Why.** The colours of a drawing are its program's and a picture's are its camera's. A person sews with the threads in their
//! drawer, and the simple app's people have no other program to colour a design in.
//!
//! **How.** The finished plan gets the thread, so no stitch moves: automatic digitizing chooses a design's stitches by its colours,
//! and a person who asks for a darker red asks for nothing else. So a machine file can take other threads as well as a design can,
//! and a photo that took a minute to plan is recoloured at once.
//!
//! **A thread, 2 ways** ([`From`]). By its colour, which holds for every time it is put on the machine, and for the design at another
//! size, which may sew its threads in another order. Or by its place in the thread list, which a machine
//! file needs: it has the machine's threads nearest a design's colours, and not the colours.
//!
//! **Changes in a row.** Each change is made to what the one before left, so the app only adds what a person presses. 2 threads that
//! come to be one and sew one after the other are joined: the thread stays on the machine, and is cut where it changed before. A
//! machine that cuts at a thread change and at no jump gets a stop there, which has it cut, as before a long jump thread
//! (`REQ-AUTO-231`). Without it a thread would hang loose where none did as the design was drawn.
//!
//! The changes travel with the settings of the rules under a key of their own, as `--turn` does ([`crate::resize`]), so that a
//! bug-report bundle records them and its replay sews the same.

use std::fmt;
use std::ops::Range;

use stitchcraft_core::{Code, Diagnostic};
use stitchcraft_plan::palette::Palette;
use stitchcraft_plan::{ColorBlock, Provenance, Rgb, Role, Stitch, StitchKind, StitchPlan, Thread, TrimSupport};

use crate::colours::{self, Colour, Unchosen};

/// The key a change has among the rules' settings, which is no rule's.
pub const THREAD: &str = "--thread";

/// The thread to change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    /// Every thread of this colour.
    Color(Rgb),
    /// The one at this place in the design's thread list, from 1. The changes before leave the places as they are.
    Place(usize),
}

impl fmt::Display for From {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            From::Color(rgb) => write!(f, "{rgb}"),
            From::Place(place) => write!(f, "{place}"),
        }
    }
}

impl From {
    fn read(text: &str) -> Option<From> {
        if let Ok(place) = text.trim().parse::<usize>() {
            return (place > 0).then_some(From::Place(place));
        }
        match colours::colour(text) {
            Ok(Colour::Rgb(rgb)) => Some(From::Color(rgb)),
            _ => None,
        }
    }
}

/// `--thread` as a person gives it: the thread the design sews, and the one to sew in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    from: From,
    to: Colour,
}

/// A change of thread: the one the design sews, and the one that sews in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    from: From,
    to: Thread,
}

/// `--thread` read: `FROM=THREAD`, a colour or a place before the sign, and a thread's name or a colour after it.
pub fn asked(text: &str) -> Result<Asked, String> {
    let (from, to) = text.split_once('=').ok_or_else(|| format!("`{text}` isn't #rrggbb=THREAD"))?;
    let from = From::read(from).ok_or_else(|| format!("`{from}` isn't a colour as #rrggbb, or a place in the thread list"))?;
    match colours::colour(to)? {
        Colour::Pixel { .. } => Err(format!("`{to}` isn't a thread's name or a colour as #rrggbb")),
        to => Ok(Asked { from, to }),
    }
}

/// `text` as it is, when [`asked`] reads it: for a command that gives it to another.
pub fn checked(text: &str) -> Result<String, String> {
    asked(text).map(|_| text.to_string())
}

impl Asked {
    /// The change on a machine with the threads of `palette`. A colour is sewn as it is given, as a drawing's is, and a name that is
    /// no thread is a usage error with the nearest names.
    fn on(&self, palette: &Palette) -> Result<Change, Unchosen> {
        Ok(Change { from: self.from, to: chosen(&self.to, THREAD, palette)? })
    }
}

impl Change {
    /// The setting that carries it: the thread changed, `=` and the other's colour, with its name after that if it has one.
    pub fn rule(&self) -> (String, String) {
        let name = self.to.name.iter().map(|name| format!(" {name}")).collect::<String>();
        (THREAD.to_string(), format!("{}={}{name}", self.from, self.to.color))
    }

    /// The change that a setting `value` carries.
    fn read(value: &str) -> Option<Change> {
        let (from, to) = value.split_once('=')?;
        Some(Change { from: From::read(from)?, to: carried(to)? })
    }
}

/// The thread `to`, which `option` names, on a machine with the threads of `palette`.
fn chosen(to: &Colour, option: &str, palette: &Palette) -> Result<Thread, Unchosen> {
    let none = || Unchosen::Usage(format!("{option} {to} isn't a thread"));
    match to {
        Colour::Rgb(rgb) => Ok(Thread::new(*rgb)),
        named => {
            let given = colours::given(std::slice::from_ref(named), option, palette, &mut |_, _| Err(none()))?;
            given.first().map(|given| Thread::named(given.rgb, given.entry.name)).ok_or_else(none)
        }
    }
}

/// The thread `to`, which `option` names, on a machine with the threads of `palette`, or why it is none.
pub fn named(to: &Colour, option: &str, palette: &Palette) -> Result<Thread, String> {
    chosen(to, option, palette).map_err(|Unchosen::Usage(why)| why)
}

/// The thread a setting carries: its colour, with its name after that if it has one.
pub fn carried(text: &str) -> Option<Thread> {
    let (color, name) = text.split_once(' ').map_or((text, None), |(color, name)| (color, Some(name)));
    let Ok(Colour::Rgb(color)) = colours::colour(color) else { return None };
    Some(Thread { color, name: name.map(str::to_string) })
}

/// The changes `asked` for on a machine with the threads of `palette`, or why one names no thread.
pub fn on(asked: &[Asked], palette: &Palette) -> Result<Vec<Change>, String> {
    asked.iter().map(|asked| asked.on(palette)).collect::<Result<_, _>>().map_err(|Unchosen::Usage(why)| why)
}

/// The changes among the settings `rules`, in the order given.
pub fn among(rules: &[(String, String)]) -> Vec<Change> {
    rules.iter().filter(|(key, _)| key == THREAD).filter_map(|(_, value)| Change::read(value)).collect()
}

/// `plan` with each of `changes` made in turn, for a machine that cuts as `trims` says, and what is said of it: `SC-W0507` for a
/// thread the design hasn't.
pub fn rethreaded(plan: StitchPlan, changes: &[Change], trims: TrimSupport) -> (StitchPlan, Vec<Diagnostic>) {
    let (mut plan, said) = changed(plan, changes);
    if !changes.is_empty() {
        plan.blocks = joined(plan.blocks, trims);
    }
    (plan, said)
}

/// `plan` with each of `changes` made in turn and its parts as they were, for whoever puts them in another order first, and what is
/// said of it.
pub fn changed(mut plan: StitchPlan, changes: &[Change]) -> (StitchPlan, Vec<Diagnostic>) {
    let mut said = Vec::new();
    let places = places(&plan);
    for change in changes {
        let mut sewn = false;
        for (block, places) in plan.blocks.iter_mut().zip(&places) {
            let meant = match change.from {
                From::Color(rgb) => block.thread.color == rgb,
                From::Place(place) => places.contains(&place),
            };
            if meant {
                block.thread = change.to.clone();
                sewn = true;
            }
        }
        if !sewn {
            said.push(unsewn(change, &plan));
        }
    }
    (plan, said)
}

/// The places of each block of `plan` in its thread list: one, and one more for each stop in it, after which the machine asks for
/// the same thread again.
fn places(plan: &StitchPlan) -> Vec<Range<usize>> {
    let mut next = 1;
    let of = |block: &ColorBlock| {
        let first = next;
        next += 1 + block.stitches.iter().filter(|entry| entry.kind == StitchKind::Stop).count();
        first..next
    };
    plan.blocks.iter().map(of).collect()
}

/// What is said of a `change` of a thread that `plan` hasn't.
fn unsewn(change: &Change, plan: &StitchPlan) -> Diagnostic {
    let mut threads: Vec<String> = Vec::new();
    for block in &plan.blocks {
        let color = block.thread.color.to_string();
        if !threads.contains(&color) {
            threads.push(color);
        }
    }
    let asked = match change.from {
        From::Color(rgb) => rgb.to_string(),
        From::Place(place) => format!("number {place}"),
    };
    let message = format!("No thread is {}, so none was changed to {}. The design sews in {}.", asked, change.to.color, threads.join(", "));
    Diagnostic::new(Code::ThreadToChangeUnsewn, message)
}

/// `blocks` with those in a row of one thread made one. Between them the thread is cut: by a trim, unless there is one, or on a
/// machine that makes none by a stop.
pub(crate) fn joined(blocks: Vec<ColorBlock>, trims: TrimSupport) -> Vec<ColorBlock> {
    let mut joined: Vec<ColorBlock> = Vec::with_capacity(blocks.len());
    for block in blocks {
        match joined.last_mut().filter(|last| last.thread == block.thread) {
            Some(last) => {
                let cuts = if trims == TrimSupport::None { StitchKind::Stop } else { StitchKind::Trim };
                if let Some(end) = last.stitches.last().copied().filter(|end| end.kind != cuts) {
                    let origin = Provenance { element: end.origin.element, role: Role::Command };
                    last.stitches.push(Stitch { at: end.at, kind: cuts, origin });
                }
                last.stitches.extend(block.stitches);
            }
            None => joined.push(block),
        }
    }
    joined
}

#[cfg(test)]
mod tests;
