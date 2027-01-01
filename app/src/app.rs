//! The window: pick the hoop once, choose a design, look at it sewn, save it.
//!
//! **Who it is for.** People who sew and don't like computers. So the words are few, plain and large, each view has one filled button, the
//! next thing to do, nothing is hidden in a menu, Back always works, and nothing they do can lose a file of theirs. The sewn design is
//! the largest thing there is ([`crate::look`]).
//!
//! **Why the work runs beside the window.** Tracing a photo takes up to a minute. [`App::start`] gives it to a thread, and the window
//! says what is going on until the answer comes.

mod list;
mod made;
mod names;
mod own_hoop;
mod sewing;
mod together;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use crate::both::Both;
use crate::look::{
    BLUE, CLOTH, EDGE, GOLD, INK, MARGIN, QUIET, bold, card, dress, hoop, link, main_button, picture, plain_button, quiet, spool, stitched, weave,
    words,
};
use crate::stitch::{
    Border, Change, Cloth, Design, Edge, Letters, Line, Machine, Picture, Programs, Sewn, Spool, Thread, Trouble, after, filling, letterings, longer,
    sized_with_its_border,
};

/// The designs to start from, by name.
const OURS: [(&str, &[u8]); 4] = [
    ("Mountain night", include_bytes!("../../web/templates/alpine-night.svg")),
    ("Daisy", include_bytes!("../designs/daisy.svg")),
    ("Cat", include_bytes!("../designs/cat.svg")),
    ("Heart", include_bytes!("../../apps/stitchcraft-cli/extension/icon.svg")),
];
/// Stitches drawn small stay even, and don't make rings and waves.
const SMOOTH: egui::TextureOptions = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
/// The most pixels on the longer side of a card's picture: twice what it has on a screen, for those with 2 to a point.
const CARD: usize = 480;
/// How much larger everything is with "Bigger words".
const BIGGER: f32 = 1.25;
/// The smallest a picture is made, on its longer side, in millimetres.
const SMALLEST: f32 = 30.0;
/// How much each press of − or + changes the longer side, in millimetres.
const STEP: f32 = 10.0;

/// What is said when no browser opens.
const UNSHOWN: &str = "The page to print couldn't be opened. It needs a web browser, such as Safari, Edge or Chrome.";

/// Which view the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Which hoop?
    Hoop,
    /// Which design?
    Start,
    /// All that was made before.
    Made,
    /// Which words, in which letters?
    Names,
    /// Which other names, for a design that has one, or which sizes?
    List,
    /// The design as it sews.
    Look,
    /// It is saved, and what to do at the machine.
    Saved,
}

/// How the app asks for a file, which a test answers itself.
pub struct Ask {
    /// The file to open.
    pub open: Box<dyn Fn() -> Option<PathBuf>>,
    /// Where to save a file of this name.
    pub save: Box<dyn Fn(&str) -> Option<PathBuf>>,
    /// The folder to save several files in.
    pub folder: Box<dyn Fn() -> Option<PathBuf>>,
    /// Opens a page in the browser, and says whether it could be asked to.
    pub show: Box<dyn Fn(&Path) -> std::io::Result<()>>,
}

/// What a thread answers.
enum Answer {
    Machines(Result<Vec<Machine>, Trouble>),
    Sewn(Result<Box<Sewn>, Trouble>),
    Both(Result<Box<Both>, Trouble>),
    /// The page to print.
    Page(Result<PathBuf, Trouble>),
}

/// A picture of a gallery.
#[derive(Clone)]
enum Frame {
    /// It is still being sewn.
    Coming,
    /// The design as it sews.
    Sewn(egui::TextureHandle),
    /// It can't be sewn, and why in a few words.
    Refused(&'static str),
}

/// Pictures of designs, sewn one after the other beside the window.
#[derive(Default)]
struct Gallery {
    /// The pictures as they come, each with its place.
    coming: Option<Receiver<(usize, Result<Sewn, Trouble>)>>,
    frames: Vec<Frame>,
}

impl Gallery {
    /// Sews `designs` for `machine`. The pictures there are stay until theirs come, and those still to come of an earlier call are given up.
    fn sew(&mut self, ctx: &egui::Context, programs: &Programs, designs: Vec<Design>, machine: Machine) {
        self.frames.resize(designs.len(), Frame::Coming);
        let (programs, ctx) = (programs.clone(), ctx.clone());
        let (send, receive) = channel();
        std::thread::spawn(move || {
            for (place, design) in designs.iter().enumerate() {
                if send.send((place, programs.sew(design, &machine, 0, None))).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
            drop(send);
            ctx.request_repaint();
        });
        self.coming = Some(receive);
    }

    /// Takes the pictures that have come.
    fn hang(&mut self, ctx: &egui::Context) {
        while let Some(coming) = &self.coming {
            match coming.try_recv() {
                Ok((place, sewn)) => {
                    if let Some(frame) = self.frames.get_mut(place) {
                        *frame = match sewn {
                            Ok(sewn) if sewn.turn == 90 => Frame::Sewn(small_texture(ctx, &sewn.picture.turned_back())),
                            Ok(sewn) => Frame::Sewn(small_texture(ctx, &sewn.picture)),
                            Err(trouble) => Frame::Refused(if trouble.is_too_large() { "Too long for the hoop" } else { "Can't be sewn" }),
                        };
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.coming = None,
            }
        }
    }
}

/// A card `size` large with the picture `frame` in it, and `name` under it.
fn framed(ui: &mut Ui, size: egui::Vec2, name: &str, frame: &Frame) -> egui::Response {
    card(ui, size, name, |painter, place| {
        let cloth = Rect::from_min_max(place.min, pos2(place.right(), place.bottom() - 48.0));
        painter.rect_filled(cloth, egui::CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 }, CLOTH);
        match frame {
            Frame::Sewn(drawn) => picture(painter, cloth.shrink(10.0), drawn, 0),
            Frame::Coming => {
                let side = (cloth.height() - 40.0).min(90.0);
                stitched(painter, Rect::from_center_size(cloth.center(), vec2(side, side)), side / 2.0, Stroke::new(2.0, EDGE), 0.0);
            }
            Frame::Refused(why) => words(painter, cloth.center(), Align2::CENTER_CENTER, why, 17.0, false, QUIET),
        }
        words(painter, place.center_bottom() - vec2(0.0, 24.0), Align2::CENTER_CENTER, name, 18.0, true, INK);
    })
}

/// How the design is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    /// As large as the window.
    CloseUp,
    /// In its hoop, to scale.
    InHoop,
    /// Stitch by stitch, as the machine sews it.
    Sewing,
}

/// The app.
pub struct App {
    programs: Programs,
    ask: Ask,
    view: View,
    machines: Vec<Machine>,
    machine: Option<Machine>,
    /// The name of the machine whose hoops are asked about; without one the machine is asked for first.
    model: Option<String>,
    /// The size of a hoop that isn't in the list, while it is typed.
    own_hoop: own_hoop::OwnHoop,
    /// Who made the machine, once a person has said.
    maker: Option<String>,
    /// The machine chosen another day, by its profile's id.
    remembered: Option<String>,
    design: Option<Design>,
    /// The size asked for, as [`Programs::sew`] takes it: of a file's design the longer side, with a border that isn't sewn. Nothing for the
    /// size it opens at.
    size: Option<f32>,
    /// How far it is turned to the right, in degrees.
    turn: u16,
    /// The border that makes it a patch.
    border: Option<Border>,
    /// Whether a loose line sews round it first, to hold the cloth.
    line: bool,
    /// The cloth, once a person has told by a thread that it is that colour: then that isn't sewn.
    cloth: Option<Cloth>,
    /// The design as it was before another border or cloth was asked for, with those it had. It is gone back to when the hoop has no room
    /// for the border, or nothing is left to sew on the cloth.
    before: Option<(Sewn, Option<Border>, Option<Cloth>)>,
    sewn: Option<Sewn>,
    /// The threads picked in the place of the design's, in the order they were picked.
    changes: Vec<Change>,
    /// [`App::changes`] as they are once the answer waited for has come.
    asked: Vec<Change>,
    /// The thread that another is being picked for.
    picking: Option<Thread>,
    /// Whether it is picked for the name that goes with the picture.
    picking_for_name: bool,
    /// The name that goes with the picture.
    together: Option<together::Together>,
    /// Whether the name being typed is to go with the picture that is open.
    adding: bool,
    /// A name to put with the design again once it is sewn, for another machine or on another day, and how far the 2 are turned.
    kept: Option<(crate::both::Name, u16)>,
    drawn: Option<egui::TextureHandle>,
    trouble: Option<Trouble>,
    work: Option<Receiver<Answer>>,
    saved: Option<PathBuf>,
    /// The folder of the designs to start from, which goes with the app.
    ours: Option<tempfile::TempDir>,
    /// [`OURS`] as they sew, and then a name.
    gallery: Gallery,
    typed: names::Typed,
    /// The names of a list.
    list: list::List,
    /// What is typed in each lettering.
    lettered: Gallery,
    bigger: bool,
    shown: Shown,
    /// The design as it is watched being sewn.
    sewing: Option<sewing::Sewing>,
    help: bool,
    /// What was made before.
    works: made::Works,
}

impl App {
    /// The app with `programs`, asking for files with `ask`, for whom `remembered` was the machine.
    pub fn new(ctx: &egui::Context, programs: Programs, ask: Ask, remembered: Option<String>) -> App {
        dress(ctx);
        let mut app = App {
            programs,
            ask,
            view: View::Hoop,
            machines: Vec::new(),
            machine: None,
            model: None,
            maker: None,
            own_hoop: own_hoop::OwnHoop::default(),
            remembered,
            design: None,
            size: None,
            turn: 0,
            border: None,
            line: false,
            cloth: None,
            before: None,
            sewn: None,
            changes: Vec::new(),
            asked: Vec::new(),
            picking: None,
            picking_for_name: false,
            together: None,
            adding: false,
            kept: None,
            drawn: None,
            trouble: None,
            work: None,
            saved: None,
            ours: unpack(),
            gallery: Gallery::default(),
            typed: names::Typed::default(),
            list: list::List::default(),
            lettered: Gallery::default(),
            bigger: false,
            shown: Shown::CloseUp,
            sewing: None,
            help: false,
            works: made::Works::default(),
        };
        let programs = app.programs.clone();
        app.start(ctx, move || Answer::Machines(programs.machines()));
        app
    }

    /// The id of the machine chosen, to remember.
    pub fn machine(&self) -> Option<&str> {
        self.machine.as_ref().map(|machine| machine.id.as_str())
    }

    /// Which view the window shows.
    pub fn view(&self) -> View {
        self.view
    }

    /// Whether an answer is still to come, or a picture of the gallery.
    pub fn is_working(&self) -> bool {
        self.work.is_some()
            || self.gallery.coming.is_some()
            || self.lettered.coming.is_some()
            || self.typed.changed.is_some()
            || self.list.is_working()
            || self.is_threading()
    }

    /// Runs `work` on a thread, and draws the window again when it answers.
    fn start(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Answer + Send + 'static) {
        let (send, receive) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // Nobody hears an answer that is no longer waited for.
            let _ = send.send(work());
            ctx.request_repaint();
        });
        self.trouble = None;
        self.work = Some(receive);
    }

    /// Sews the designs to start from and a name, for `machine`, whose hoop holds them all.
    fn sew_ours(&mut self, ctx: &egui::Context, machine: Machine) {
        let Some(folder) = &self.ours else { return };
        let ours = OURS.iter().map(|(name, _)| Design::File(file_of(folder, name)));
        let name = letterings().next().map(|(font, _)| Design::Words(names::SAMPLE.to_string(), font.into()));
        self.gallery.sew(ctx, &self.programs, ours.chain(name).collect(), machine);
    }

    /// Takes the answer that has come, if one has.
    fn hear(&mut self, ctx: &egui::Context) {
        let answer = match self.work.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return,
            Some(Ok(answer)) => answer,
            Some(Err(TryRecvError::Disconnected)) => Answer::Sewn(Err(Trouble::of("", "the work ended without an answer"))),
        };
        self.work = None;
        match answer {
            Answer::Machines(Ok(machines)) => {
                if let Some(known) = self.remembered.as_ref().and_then(|id| App::known(&machines, id)) {
                    self.machine = Some(known);
                    self.view = View::Start;
                }
                if let Some(widest) = machines.iter().max_by(|a, b| area(a).total_cmp(&area(b))) {
                    self.sew_ours(ctx, widest.clone());
                }
                self.machines = machines;
            }
            Answer::Sewn(Ok(sewn)) => {
                self.drawn = Some(texture(ctx, &sewn.picture));
                self.turn = sewn.turn;
                self.before = None;
                self.changes = std::mem::take(&mut self.asked);
                match self.kept.take() {
                    Some(name) => self.open_with(ctx, name, *sewn),
                    None => self.sewn = Some(*sewn),
                }
            }
            Answer::Both(Ok(both)) => self.hear_both(ctx, *both),
            Answer::Page(page) => {
                let shown = page.and_then(|page| {
                    (self.ask.show)(&page).map_err(|error| Trouble { plain: UNSHOWN, details: format!("{}: {error}", page.display()) })
                });
                self.trouble = shown.err();
            }
            Answer::Machines(Err(trouble)) | Answer::Sewn(Err(trouble)) | Answer::Both(Err(trouble)) => {
                self.let_go();
                if let Some((sewn, border, cloth)) = self.before.take() {
                    self.drawn = Some(texture(ctx, &sewn.picture));
                    (self.sewn, self.border, self.cloth) = (Some(sewn), border, cloth);
                }
                self.trouble = Some(trouble);
            }
        }
    }

    /// Chooses `machine`, and sews the design again when one is open.
    fn choose(&mut self, ctx: &egui::Context, machine: Machine) {
        self.machine = Some(machine);
        (self.view, self.own_hoop) = (View::Start, own_hoop::OwnHoop::default());
        if let Some(design) = self.design.clone() {
            let (name, border, cloth) = (self.keep_name(), self.border, self.cloth.take());
            // With a name the border goes round both, once the design is planned without it.
            self.open_bordered(ctx, design, (border.filter(|_| name.is_none()), cloth));
            (self.kept, self.border) = (name, border);
        }
    }

    /// Opens `design`: a picture at the size that fills the hoop, and a drawing as large as it is drawn if it fits.
    fn open(&mut self, ctx: &egui::Context, design: Design) {
        self.close_work();
        self.open_bordered(ctx, design, (None, None));
    }

    /// [`App::open`], as a patch with a `border`, for a `cloth`.
    fn open_bordered(&mut self, ctx: &egui::Context, design: Design, (border, cloth): (Option<Border>, Option<Cloth>)) {
        self.design = Some(design);
        (self.size, self.turn, self.border, self.together, self.kept) = (None, 0, border, None, None);
        (self.line, self.cloth) = (false, cloth);
        self.before = None;
        self.show_whole();
        self.changes.clear();
        self.sew(ctx);
    }

    /// Plans the design again, for the machine and at the size chosen now.
    fn sew(&mut self, ctx: &egui::Context) {
        let (Some(design), Some(machine)) = (self.design.clone(), self.machine.clone()) else { return };
        (self.sewn, self.saved, self.view) = (None, None, View::Look);
        let (programs, size, turn, border, changes) = (self.programs.clone(), self.size, self.turn, self.border, self.changes.clone());
        let (line, cloth) = (self.line, self.cloth.clone());
        self.asked.clone_from(&changes);
        self.start(ctx, move || {
            let sewn = programs.sew_with(&design, &machine, turn, size, (border, cloth.as_ref()));
            let coloured =
                sewn.and_then(|sewn| if changes.is_empty() && !line { Ok(sewn) } else { programs.coloured(sewn, &machine, &changes, line) });
            Answer::Sewn(coloured.map(Box::new))
        });
    }

    /// Sews `to` in the place of the thread that another is being picked for.
    fn pick(&mut self, ctx: &egui::Context, to: Spool) {
        if let Some(thread) = self.picking.take() {
            if self.pick_for_name(ctx, thread.rgb, &to) {
                return;
            }
            let mut changes = self.changes.clone();
            changes.push(Change { from: thread.rgb, to });
            self.colour(ctx, changes);
        }
    }

    /// The colour of the cloth on the screen: a person's own, once they told it.
    fn cloth_seen(&self) -> Color32 {
        let told = self.sewn.as_ref().and_then(|sewn| sewn.cloth.as_ref());
        told.map_or(CLOTH, |Cloth { rgb: [red, green, blue], .. }| Color32::from_rgb(*red, *green, *blue))
    }

    /// The cloth that a person means by the picture's `thread`. None where all of the design sews: words, a design that somebody else
    /// made, one with a name beside it, or one in that colour alone.
    fn cloth_like(&self, thread: &Thread) -> Option<Cloth> {
        let (Some(design), Some(sewn), None) = (&self.design, &self.sewn, &self.together) else { return None };
        // The picture's own colour, whatever thread sews in its place.
        let own = sewn.planned.threads.iter().find(|own| after(own.rgb, &self.changes).0 == thread.rgb)?;
        let others = sewn.planned.threads.iter().any(|other| other.rgb != own.rgb);
        (sized_with_its_border(design) && others).then(|| Cloth { rgb: own.rgb, words: own.words.clone() })
    }

    /// Lays the design on cloth of its first thread's colour.
    pub fn lay_on_first(&mut self, ctx: &egui::Context) {
        let cloth = self.sewn.as_ref().and_then(|sewn| sewn.threads.first()).and_then(|thread| self.cloth_like(thread));
        self.lay_on(ctx, cloth);
    }

    /// Sews the design for a `cloth` whose colour it leaves bare, or all of it.
    pub fn lay_on(&mut self, ctx: &egui::Context, cloth: Option<Cloth>) {
        self.before = self.sewn.clone().map(|sewn| (sewn, self.border, self.cloth.take()));
        (self.cloth, self.picking) = (cloth, None);
        self.show_whole();
        self.sew(ctx);
    }

    /// Gives the design as it was planned the `changes` of threads. Its stitches are known, so what is shown stays until the answer comes,
    /// and when none does.
    fn colour(&mut self, ctx: &egui::Context, changes: Vec<Change>) {
        if self.together.is_some() {
            return self.colour_both(ctx, changes);
        }
        let (Some(sewn), Some(machine)) = (self.sewn.clone(), self.machine.clone()) else { return };
        let (programs, line) = (self.programs.clone(), self.line);
        self.asked.clone_from(&changes);
        self.start(ctx, move || Answer::Sewn(programs.coloured(sewn, &machine, &changes, line).map(Box::new)));
    }

    /// Chooses the first maker, and then the first machine.
    pub fn choose_first(&mut self, ctx: &egui::Context) {
        let first = self.machines.first().cloned();
        match first {
            Some(first) if self.maker.is_none() => self.maker = Some(first.maker),
            Some(first) => self.choose_model(ctx, &named(&first).0),
            None => {}
        }
    }

    /// Opens the file the person names, or our first design when they name none.
    pub fn open_asked(&mut self, ctx: &egui::Context) {
        let ours = self.ours.as_ref().zip(OURS.first()).map(|(folder, (name, _))| file_of(folder, name));
        if let Some(design) = (self.ask.open)().or(ours) {
            self.open(ctx, Design::File(design));
        }
    }

    /// Asks for another thread in the place of the last one.
    pub fn change_last(&mut self) {
        self.picking = self.sewn.as_ref().and_then(|sewn| sewn.threads.last().cloned());
    }

    /// Picks the spool in the middle of those there are.
    pub fn pick_middle(&mut self, ctx: &egui::Context) {
        let middle = self.machine.as_ref().and_then(|machine| machine.spools.get(machine.spools.len() / 2).cloned());
        if let Some(middle) = middle {
            self.pick(ctx, middle);
        }
    }

    /// Shows the design in its hoop.
    pub fn show_in_hoop(&mut self) {
        self.shown = Shown::InHoop;
    }

    /// Has a page made of the design, and opens it in the browser, which prints it at its real size.
    pub fn print(&mut self, ctx: &egui::Context) {
        let (Some(sewn), Some(machine)) = (&self.sewn, &self.machine) else { return };
        let (programs, file, machine) = (self.programs.clone(), sewn.file.clone(), machine.clone());
        let (title, name) = (self.name(), self.file_name());
        self.start(ctx, move || Answer::Page(programs.page(&file, &machine, &title, &name)));
    }

    /// Asks where, and saves the machine file there.
    pub fn save(&mut self) {
        let (Some(sewn), Some(machine)) = (&self.sewn, &self.machine) else { return };
        let Some(chosen) = (self.ask.save)(&format!("{}.{}", self.file_name(), machine.extension)) else { return };
        // A machine tells its files by the ending, whatever name was typed.
        let ends = chosen.extension().is_some_and(|extension| extension.eq_ignore_ascii_case(&machine.extension));
        let file = if ends { chosen } else { PathBuf::from(format!("{}.{}", chosen.display(), machine.extension)) };
        match std::fs::write(&file, &sewn.file) {
            Ok(()) => {
                (self.saved, self.trouble, self.view) = (Some(file), None, View::Saved);
                self.keep_work();
            }
            Err(error) => {
                let plain = "The file couldn't be saved there. Is the USB stick still in the computer, and is there room on it?";
                self.trouble = Some(Trouble { plain, details: error.to_string() });
            }
        }
    }

    /// The design's name: its file's, without the ending, or its words.
    fn name(&self) -> String {
        match &self.design {
            Some(Design::File(file)) => {
                let picture = file.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
                self.name_beside().map_or(picture.clone(), |name| format!("{picture} and {}", name.replace('\n', " ")))
            }
            Some(Design::Words(words, _)) => words.replace('\n', " "),
            None => String::new(),
        }
    }

    /// The name of the file it is saved as, without the ending.
    fn file_name(&self) -> String {
        match &self.design {
            Some(Design::Words(words, _)) => names::file_name(words),
            Some(Design::File(_)) if self.together.is_some() => names::file_name(&self.name()),
            _ => self.name(),
        }
    }

    /// Goes back to choosing a design, or to the letterings when the design is words that aren't saved yet.
    pub fn back(&mut self, ctx: &egui::Context) {
        if self.view == View::List {
            (self.list, self.view) = (list::List::default(), View::Look);
            return;
        }
        // A name that goes with a picture is typed again, and from there the way leads to the picture alone.
        if self.view == View::Look && self.together.is_some() {
            self.take_name_off(ctx);
            return self.add_name(ctx);
        }
        if self.view == View::Names && std::mem::take(&mut self.adding) {
            self.view = View::Look;
            return;
        }
        let words = self.view == View::Look && matches!(self.design, Some(Design::Words(..)));
        // An answer still to come is of a design nobody wants now.
        (self.work, self.trouble, self.design, self.drawn) = (None, None, None, None);
        self.before = None;
        self.close_work();
        (self.together, self.kept) = (None, None);
        self.view = if words { View::Names } else { View::Start };
        if words {
            // The machine may be another by now.
            self.typed.changed = Some(0.0);
        } else {
            self.typed = names::Typed::default();
        }
    }
}

/// Drawing the window.
impl App {
    /// Draws the window.
    pub fn show(&mut self, ui: &mut Ui) {
        self.hear(ui.ctx());
        self.gallery.hang(ui.ctx());
        self.hang_works(ui.ctx());
        self.lettered.hang(ui.ctx());
        self.hear_list(ui.ctx());
        ui.ctx().set_zoom_factor(if self.bigger { BIGGER } else { 1.0 });
        if matches!(self.view, View::Look | View::Saved) {
            let side = egui::Frame::new().fill(Color32::WHITE).inner_margin(28);
            egui::Panel::right("side")
                .exact_size(380.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(side)
                .show(ui, |ui| if self.view == View::Look { self.look_side(ui) } else { self.saved_side(ui) });
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(CLOTH)).show(ui, |ui| {
            let on_it = matches!(self.view, View::Look | View::Saved);
            weave(ui.painter(), ui.max_rect(), if on_it { self.cloth_seen() } else { CLOTH });
            match self.view {
                View::Hoop => self.page(ui, App::hoops),
                View::Start => self.page(ui, App::designs),
                View::Made => self.page(ui, App::made_before),
                View::Names => self.page(ui, App::names),
                View::List => self.page(ui, App::names_of_a_list),
                View::Look | View::Saved => self.stage(ui),
            }
        });
        if self.help {
            self.help_window(ui);
        }
        if let Some(thread) = self.picking.clone() {
            self.spools(ui, &thread);
        }
    }

    /// A view that fills the window: the app's name, what is always at hand, and `inside`.
    fn page(&mut self, ui: &mut Ui, inside: fn(&mut App, &mut Ui)) {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(44, 28)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(48.0);
                if matches!(self.view, View::Names | View::List | View::Made) && ui.add(plain_button("Back").min_size(vec2(90.0, 48.0))).clicked() {
                    self.back(ui.ctx());
                }
                ui.label(bold("StitchCraft", 24.0).color(BLUE));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.at_hand(ui));
            });
            ui.add_space(20.0);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| inside(self, ui));
        });
    }

    /// Help, and the size of the words.
    fn at_hand(&mut self, ui: &mut Ui) {
        if ui.add(link("Help").min_size(vec2(0.0, 48.0))).clicked() {
            self.help = true;
        }
        if ui.add(link(if self.bigger { "Smaller words" } else { "Bigger words" }).min_size(vec2(0.0, 48.0))).clicked() {
            self.bigger = !self.bigger;
        }
    }

    /// Who made the machine, which one is it, and which of its hoops?
    fn hoops(&mut self, ui: &mut Ui) {
        match (self.maker.clone(), self.model.clone()) {
            (_, Some(model)) if self.asks_own_hoop() => self.own_hoop(ui, &model),
            (_, Some(model)) => self.hoops_of(ui, &model),
            (Some(maker), None) => self.models_of(ui, &maker),
            (None, None) => self.makers(ui),
        }
    }

    /// Who made the machine?
    fn makers(&mut self, ui: &mut Ui) {
        ui.heading("Who made your machine?");
        ui.label(quiet("The name is on the front. You can change it later."));
        ui.add_space(16.0);
        self.waiting(ui, "Getting ready…");
        self.told(ui);
        let makers = self.machines.iter().map(|machine| machine.maker.clone());
        if let Some(maker) = pressed_of(ui, "makers", makers.collect(), vec2(300.0, 96.0)) {
            self.maker = Some(maker);
        }
        ui.add_space(20.0);
        ui.label(quiet(
            "Not here? If your machine reads PES files, pick a Brother with a hoop like yours, and try it on spare cloth first. \
             The machine's book says which files it reads.",
        ));
    }

    /// Which machine of `maker`?
    fn models_of(&mut self, ui: &mut Ui, maker: &str) {
        ui.heading(format!("Which {maker} do you have?"));
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(quiet("Its name is on the front."));
            if ui.add(link("Another maker").min_size(vec2(0.0, 44.0))).clicked() {
                self.maker = None;
            }
        });
        ui.add_space(16.0);
        // Its maker is above, so a button has the rest of its name.
        let short = |model: &str| model.strip_prefix(maker).unwrap_or(model).trim_start().to_string();
        let models: Vec<String> = self.machines.iter().filter(|machine| machine.maker == maker).map(|machine| named(machine).0).collect();
        let asked = pressed_of(ui, "models", models.iter().map(|model| short(model)).collect(), vec2(270.0, 58.0));
        if let Some(model) = models.into_iter().find(|model| asked == Some(short(model))) {
            self.choose_model(ui.ctx(), &model);
        }
        ui.add_space(20.0);
        // What another machine of the same maker reads isn't known here.
        let reads = self.machines.iter().find(|machine| machine.maker == maker).map_or(String::new(), |machine| machine.extension.to_uppercase());
        ui.label(quiet(format!(
            "Not here? Your machine's book says which files it reads. If {reads} is one of them, pick a machine with a hoop like yours, \
             and try it on spare cloth first."
        )));
    }

    /// Chooses the machine `model` with its largest hoop. The hoop is asked for on the machine, so here a person is told which one a
    /// design fits ([`App::fitting`]), and picks one only when they want to.
    fn choose_model(&mut self, ctx: &egui::Context, model: &str) {
        if let Some(largest) = self.largest(model).cloned() {
            self.choose(ctx, largest);
        }
    }

    /// The hoops of the machine `model`.
    fn with_hoops<'a, 'm>(&'a self, model: &'m str) -> impl Iterator<Item = &'a Machine> + use<'a, 'm> {
        self.machines.iter().filter(move |machine| named(machine).0 == model)
    }

    /// The machine `model` with the largest of its hoops.
    fn largest(&self, model: &str) -> Option<&Machine> {
        self.with_hoops(model).max_by(|a, b| area(a).total_cmp(&area(b)))
    }

    /// The machine with the hoop to pick on it: the one a person chose, or while that is its largest, the smallest that holds the design.
    fn fitting(&self) -> Option<&Machine> {
        let machine = self.machine.as_ref()?;
        let model = named(machine).0;
        if self.largest(&model).is_some_and(|largest| largest.id != machine.id) {
            return Some(machine);
        }
        let holds = |hoop: &&Machine| self.sewn.as_ref().is_some_and(|sewn| (0..2).all(|side| sewn.drawn().get(side) <= hoop.hoop.get(side)));
        let smallest = self.with_hoops(&model).filter(holds).min_by(|a, b| area(a).total_cmp(&area(b))).map(|hoop| hoop.id.clone());
        smallest.and_then(|id| self.machines.iter().find(|machine| machine.id == id)).or(Some(machine))
    }

    /// Which hoop of the machine `model`?
    fn hoops_of(&mut self, ui: &mut Ui, model: &str) {
        ui.heading("Which hoop will you use?");
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(quiet(format!("The {model} takes these. Hold yours next to the screen if you aren't sure.")));
            if ui.add(link("Another machine").min_size(vec2(0.0, 44.0))).clicked() {
                self.model = None;
            }
        });
        ui.add_space(20.0);
        let machines: Vec<Machine> = self.machines.iter().filter(|machine| named(machine).0 == model).cloned().collect();
        let tallest = machines.iter().map(|machine| machine.hoop[1]).fold(1.0, f32::max);
        // A little under a third or a quarter, because one rounded up puts the last hoop out of sight.
        let columns = machines.len().clamp(3, 4) as f32;
        let each = vec2(((ui.available_width() - 24.0 * (columns - 1.0)) / columns).floor() - 1.0, 400.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(24.0, 24.0);
            for machine in machines {
                let (_, size) = named(&machine);
                let pressed = card(ui, each, &machine.name, |painter, place| {
                    let scale = 250.0 / tallest;
                    let [across, down] = machine.hoop.map(|side| side * scale);
                    hoop(painter, Rect::from_center_size(place.center_top() + vec2(0.0, 172.0), vec2(across, down)), CLOTH);
                    let [across, down] = machine.hoop;
                    words(painter, place.center_bottom() - vec2(0.0, 58.0), Align2::CENTER_CENTER, &capital(&size), 21.0, true, INK);
                    words(
                        painter,
                        place.center_bottom() - vec2(0.0, 30.0),
                        Align2::CENTER_CENTER,
                        &format!("{across} × {down} mm"),
                        17.0,
                        false,
                        QUIET,
                    );
                });
                if pressed.clicked() {
                    self.choose(ui.ctx(), machine);
                }
            }
        });
        self.own_hoop_link(ui);
    }

    /// Which design?
    fn designs(&mut self, ui: &mut Ui) {
        ui.heading("What shall we sew?");
        ui.add_space(16.0);
        let mut design = ui.input(|input| input.raw.dropped_files.first().map(|file| file.path().to_path_buf()));
        let over = ui.input(|input| !input.raw.hovered_files.is_empty());
        let mut names = false;
        let gap = 24.0;
        let half = (ui.available_width() - gap) / 2.0;
        let height = (ui.available_height() - 64.0).clamp(530.0, 640.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            ui.vertical(|ui| {
                let name = 170.0;
                let own = card(ui, vec2(half, height - gap - name), "Open a picture", |painter, place| {
                    stitched(painter, place.shrink(16.0), 14.0, Stroke::new(3.0, if over { GOLD } else { BLUE }), 0.0);
                    let centre = place.center() - vec2(0.0, 34.0);
                    photo(painter, Rect::from_center_size(centre - vec2(0.0, 58.0), vec2(120.0, 92.0)));
                    words(painter, centre + vec2(0.0, 18.0), Align2::CENTER_CENTER, "Use your own picture", 25.0, true, INK);
                    words(painter, centre + vec2(0.0, 48.0), Align2::CENTER_CENTER, "A photo, a logo, or a design you bought", 18.0, false, QUIET);
                    let button = Rect::from_center_size(centre + vec2(0.0, 102.0), vec2(230.0, 56.0));
                    painter.rect_filled(button, 16.0, BLUE);
                    words(painter, button.center(), Align2::CENTER_CENTER, "Open a picture", 21.0, true, Color32::WHITE);
                    words(painter, centre + vec2(0.0, 148.0), Align2::CENTER_CENTER, "or drop one here", 17.0, false, QUIET);
                });
                if own.clicked() {
                    design = (self.ask.open)();
                }
                let sample = self.gallery.frames.get(OURS.len());
                names = framed(ui, vec2(half, name), "Write a name", sample.unwrap_or(&Frame::Coming)).clicked();
            });
            ui.vertical(|ui| {
                if let Some(ours) = self.starting_points(ui, vec2(half, height), gap) {
                    design = Some(ours);
                }
            });
        });
        ui.add_space(14.0);
        self.machine_line(ui);
        if let Some(design) = design {
            self.open(ui.ctx(), Design::File(design));
        } else if names {
            self.start_names(ui.ctx());
        }
    }

    /// The machine, with the way to another or to its hoops.
    fn machine_line(&mut self, ui: &mut Ui) {
        let Some(machine) = &self.machine else { return };
        let (model, _) = named(machine);
        // The link takes its place first: a long name gives way to it, and widens nothing.
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 44.0), Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding.x = 10.0;
            let change = ui.add(link("Change").min_size(vec2(0.0, 44.0)));
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(egui::Label::new(quiet(model.clone()).size(17.0)).truncate()));
            if change.clicked() {
                // Another hoop is asked for more often than another machine.
                (self.maker, self.model, self.view) = (Some(machine.maker.clone()), Some(model), View::Hoop);
            }
        });
    }

    /// The design on its cloth, as large as there is room, or in its hoop.
    fn stage(&mut self, ui: &mut Ui) {
        let whole = ui.max_rect();
        let room = Rect::from_min_max(whole.min + vec2(40.0, 40.0), whole.max - vec2(40.0, 104.0));
        let ready = self.sewn.is_some();
        let in_hoop = self.shown == Shown::InHoop;
        if ready && self.shown == Shown::Sewing {
            self.sew_before_you(ui, room);
        } else if let (Some(drawn), Some(machine)) = (&self.drawn, self.fitting()) {
            let painter = ui.painter().clone();
            let (drawn, [across, down]) = (drawn.clone(), machine.hoop);
            let inner = room.shrink(18.0);
            let scale = (inner.width() / across).min(inner.height() / down);
            if in_hoop && ready {
                hoop(&painter, Rect::from_center_size(room.center(), vec2(across, down) * scale), self.cloth_seen());
            }
            if ready && self.stage_both(ui, room, in_hoop.then_some(scale), &drawn) {
                // The name is on top, to be dragged.
            } else if let (true, Some(sewn)) = (in_hoop, &self.sewn) {
                let size = sewn.drawn().map(|side| (side + 2.0 * MARGIN) * scale);
                picture(&painter, Rect::from_center_size(room.center(), size.into()), &drawn, 0);
            } else {
                picture(&painter, room, &drawn, 0);
            }
            let seen = ui.interact(room, ui.scope_id().with("design"), Sense::hover());
            seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, format!("{}, sewn", self.name())));
        }
        if self.work.is_some() && !ready {
            // The needle goes round while the stitches are worked out.
            let note = Rect::from_center_size(room.center(), vec2(330.0, 150.0));
            let painter = ui.painter();
            painter.rect_filled(whole, 0.0, Color32::from_rgba_unmultiplied(244, 239, 230, 190));
            painter.add(crate::look::SHADOW.as_shape(note, 20));
            painter.rect_filled(note, 20.0, Color32::WHITE);
            let moved = ui.input(|input| input.time as f32 * 34.0) % 22.0;
            stitched(painter, note.shrink(12.0), 12.0, Stroke::new(3.0, GOLD), 22.0 - moved);
            words(painter, note.center() - vec2(0.0, 13.0), Align2::CENTER_CENTER, "Working out the stitches", 21.0, true, INK);
            words(painter, note.center() + vec2(0.0, 17.0), Align2::CENTER_CENTER, "A photo can take a minute", 17.0, false, QUIET);
            ui.ctx().request_repaint();
        }
        if ready {
            let bar = Rect::from_center_size(pos2(whole.center().x, whole.bottom() - 56.0), vec2(510.0, 56.0));
            let painter = ui.painter();
            painter.add(crate::look::SHADOW.as_shape(bar, 28));
            painter.rect_filled(bar, 28.0, Color32::WHITE);
            let ways = [("Close up", Shown::CloseUp), ("In the hoop", Shown::InHoop), ("Watch it sew", Shown::Sewing)];
            for (place, (name, shown)) in ways.into_iter().enumerate() {
                let half = Rect::from_min_size(bar.min + vec2(170.0 * place as f32, 0.0), vec2(170.0, 56.0)).shrink(5.0);
                let chosen = self.shown == shown;
                let pressed = ui.interact(half, ui.scope_id().with(name), Sense::click());
                pressed.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, name));
                if chosen {
                    ui.painter().rect_filled(half, 23.0, BLUE);
                }
                if pressed.has_focus() || (pressed.hovered() && !chosen) {
                    ui.painter().rect_stroke(half, 23.0, Stroke::new(3.0, GOLD), StrokeKind::Inside);
                }
                words(ui.painter(), half.center(), Align2::CENTER_CENTER, name, 18.0, true, if chosen { Color32::WHITE } else { INK });
                if pressed.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.shown = shown;
                    // Pressed again, it sews from the first stitch.
                    self.sewing = None;
                }
            }
        }
    }

    /// Beside the design: what it is, its size, its threads, and Save.
    fn look_side(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.add(plain_button("Back").min_size(vec2(90.0, 48.0))).clicked() {
                self.back(ui.ctx());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.at_hand(ui));
        });
        ui.add_space(18.0);
        ui.add(egui::Label::new(bold(self.name(), 28.0)).truncate());
        if self.trouble.is_some() {
            ui.add_space(12.0);
            self.told(ui);
        }
        let Some(sewn) = self.sewn.clone() else {
            ui.add_space(16.0);
            if self.trouble.is_some() {
                let words = self.together.is_some() || matches!(self.design, Some(Design::Words(..)));
                let next = main_button(if words { "Choose other letters" } else { "Open another picture" });
                match wide(ui, next, 72.0).clicked() {
                    true if words => self.back(ui.ctx()),
                    true => self.open_asked(ui.ctx()),
                    false => {}
                }
            }
            return;
        };
        egui::Panel::bottom("save")
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { top: 16, ..Default::default() }))
            .show(ui, |ui| {
                self.machine_line(ui);
                ui.add_space(4.0);
                // While other threads are put in, the file is still in the ones before.
                ui.add_enabled_ui(self.work.is_none(), |ui| {
                    if wide(ui, main_button("Save to USB stick"), 72.0).clicked() {
                        self.save();
                    }
                });
            });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if sewn.letters.is_some_and(|letters| letters.lacking) {
                note(ui, |ui| {
                    ui.label(RichText::new("These letters lack something you typed. Look closely, or go back and choose others.").size(19.0))
                });
                ui.add_space(6.0);
            }
            if sewn.nameless {
                note(ui, |ui| {
                    ui.label(RichText::new("This file doesn't say its colors, so these are made up. Press a thread to choose yours.").size(18.0))
                });
                ui.add_space(6.0);
            }
            ui.add_enabled_ui(self.work.is_none(), |ui| {
                if self.together.is_some() {
                    self.both_lines(ui, &sewn)
                } else {
                    self.size_line(ui, &sewn)
                }
                ui.add_space(18.0);
                threads_title(ui, &sewn);
                // Another color can be picked again and again, so the way back is where it is seen without scrolling.
                if self.changes.is_empty() {
                    ui.label(quiet("Press one to change its color.").size(17.0));
                } else if ui.add(link("Put its own colors back").min_size(vec2(0.0, 40.0))).clicked() {
                    self.colour(ui.ctx(), Vec::new());
                }
                if let (Some(cloth), true) = (&sewn.cloth, self.together.is_none()) {
                    ui.label(quiet(format!("{} isn't sewn: your cloth shows there.", capital(&cloth.words))).size(17.0));
                    if ui.add(link("Sew it too").min_size(vec2(0.0, 40.0))).clicked() {
                        self.lay_on(ui.ctx(), None);
                    }
                }
                if let Some(pressed) = threads(ui, &sewn, true) {
                    self.picking = Some(pressed);
                }
            });
        });
    }

    /// The design's size with − and +, and Turn.
    fn size_line(&mut self, ui: &mut Ui, sewn: &Sewn) {
        let [width, height] = sewn.size;
        let inches = format!("{:.1} × {:.1} in", width / 25.4, height / 25.4);
        let millimetres = format!("{width:.0} × {height:.0} mm");
        let facts = format!("{} stitches, about {}", with_commas(sewn.stitches), time(sewn.minutes));
        let Some(hoop) = self.machine.as_ref().map(|machine| machine.hoop) else { return };
        let (now, [smallest, largest]) = (longer(sewn.size), limits(sewn, hoop));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let smaller = ui.add_enabled(now - 1.0 > smallest, sign("−"));
            smaller.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Smaller"));
            let middle = vec2(ui.available_width() - 80.0, 52.0);
            ui.allocate_ui_with_layout(middle, egui::Layout::top_down(egui::Align::Center), |ui| {
                ui.set_min_size(middle);
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(bold(inches, 21.0));
                ui.label(quiet(millimetres).size(16.0));
            });
            let bigger = ui.add_enabled(now + 1.0 < largest, sign("+"));
            bigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Bigger"));
            if smaller.clicked() {
                self.resize(ui.ctx(), sewn, (now - STEP).max(smallest));
            }
            if bigger.clicked() {
                self.resize(ui.ctx(), sewn, (now + STEP).min(largest));
            }
        });
        ui.vertical_centered(|ui| ui.label(quiet(facts)));
        if sewn.sizes.is_some() {
            ui.vertical_centered(|ui| ui.label(quiet("Its size can change only a little.").size(17.0)));
        }
        self.fits_line(ui);
        ui.add_space(6.0);
        let mut add = false;
        let turn = ui.columns(2, |columns| {
            let [left, right] = columns else { return false };
            add = wide(right, plain_button("Add a name"), 48.0).clicked();
            wide(left, plain_button("Turn"), 48.0).clicked()
        });
        self.border_line(ui);
        self.hold_line(ui, sewn);
        if matches!(self.design, Some(Design::Words(..))) {
            self.list_line(ui);
        }
        self.sizes_line(ui);
        if add {
            self.add_name(ui.ctx());
        } else if turn {
            self.turn = (self.turn + 90) % 360;
            self.sew(ui.ctx());
        }
    }

    /// Makes a patch of the design that is open and the name with it, its border a circle.
    pub fn make_a_patch(&mut self, ctx: &egui::Context) {
        self.border = Some(Border::of(Edge::Circle));
        if self.together.is_some() {
            return self.border_both(ctx);
        }
        self.show_whole();
        self.sew(ctx);
    }

    /// Puts fabric under the patch.
    pub fn lay_fabric(&mut self, ctx: &egui::Context) {
        self.border = self.border.map(|border| Border { fabric: true, ..border });
        self.sew(ctx);
    }

    /// Makes a patch of the design, with the border it goes in, or takes the border off.
    fn border_line(&mut self, ui: &mut Ui) {
        ui.add_space(8.0);
        let mut chosen = self.border;
        if self.border.is_none() {
            if wide(ui, plain_button("Make it a patch"), 48.0).clicked() {
                chosen = Some(Border::of(Edge::AroundIt));
            }
        } else {
            ui.label(bold("Patch border", 17.0));
            let fabric = self.border.is_some_and(|border| border.fabric);
            ui.columns(Edge::ALL.len(), |columns| {
                for (column, (edge, name)) in columns.iter_mut().zip(Edge::ALL) {
                    let border = Border { edge, fabric };
                    // 3 beside each other leave no room for a button's usual sides.
                    column.spacing_mut().button_padding.x = 2.0;
                    let button = if self.border == Some(border) { main_button(name) } else { plain_button(name) };
                    if wide(column, button, 48.0).clicked() {
                        chosen = Some(border);
                    }
                }
            });
            ui.add_space(6.0);
            let text = "Put fabric under it";
            let button = wide(ui, if fabric { main_button(text) } else { plain_button(text) }, 48.0);
            button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), fabric, text));
            if button.clicked() {
                chosen = self.border.map(|border| Border { fabric: !fabric, ..border });
            }
            if fabric {
                ui.label(quiet("The machine stops for you to lay the fabric, and again for you to cut its edge.").size(17.0));
            }
            if ui.add(link("Take the border off").min_size(vec2(0.0, 40.0))).clicked() {
                chosen = None;
            }
        }
        if chosen != self.border {
            let before = self.sewn.clone().map(|sewn| (sewn, self.border, self.cloth.clone()));
            self.border = chosen;
            if self.together.is_some() {
                self.border_both(ui.ctx());
            } else {
                self.before = before;
                self.sew(ui.ctx());
            }
        }
    }

    /// Sews the design with the loose line round it, or without it.
    pub fn hold_the_cloth(&mut self, ctx: &egui::Context, line: bool) {
        self.line = line;
        self.show_whole();
        self.colour(ctx, self.changes.clone());
    }

    /// The loose line that holds the cloth, on or off.
    fn hold_line(&mut self, ui: &mut Ui, sewn: &Sewn) {
        ui.add_space(8.0);
        let text = "Hold the cloth first";
        let button = wide(ui, if self.line { main_button(text) } else { plain_button(text) }, 48.0);
        button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), self.line, text));
        if button.clicked() {
            self.hold_the_cloth(ui.ctx(), !self.line);
        }
        match sewn.line {
            Some(Line::Round(..)) => {
                ui.label(quiet("It first sews a loose line round the design. Pull it out when you are done.").size(17.0));
            }
            Some(Line::NoRoom) => {
                ui.add_space(6.0);
                note(ui, |ui| ui.label(RichText::new("Your hoop has no room for the loose line. Make the design smaller.").size(18.0)));
            }
            None => {}
        }
    }

    /// The smallest hoop that holds the design, and a page to see on the cloth how large it is.
    fn fits_line(&mut self, ui: &mut Ui) {
        if let Some(hoop) = self.fitting().map(|machine| named(machine).1) {
            ui.vertical_centered(|ui| ui.label(bold(format!("Fits your {hoop}"), 17.0)));
        }
        ui.vertical_centered(|ui| {
            if ui.add(link("Print it at this size").min_size(vec2(0.0, 40.0))).clicked() {
                self.print(ui.ctx());
            }
        });
    }

    /// The size of a picture with the name that goes with it, and Turn.
    fn both_lines(&mut self, ui: &mut Ui, sewn: &Sewn) {
        ui.add_space(6.0);
        self.together_lines(ui);
        let [width, height] = sewn.size;
        let facts = format!("Both: {width:.0} × {height:.0} mm, {} stitches", with_commas(sewn.stitches));
        ui.vertical_centered(|ui| ui.label(quiet(facts)));
        self.fits_line(ui);
        ui.add_space(6.0);
        if wide(ui, plain_button("Turn"), 48.0).clicked() {
            self.turn_both(ui.ctx());
        }
        self.border_line(ui);
        self.hold_line(ui, sewn);
        self.name_lines(ui);
    }

    /// Sews the design, now `sewn`, `wanted` millimetres on its longer side.
    fn resize(&mut self, ctx: &egui::Context, sewn: &Sewn, wanted: f32) {
        let hoop = self.machine.as_ref().map_or(sewn.size, |machine| machine.hoop);
        self.size = Some(sewn.asked(wanted / longer(sewn.size), hoop));
        self.sew(ctx);
    }

    /// Beside the design once it is saved: what to do at the machine.
    fn saved_side(&mut self, ui: &mut Ui) {
        let (Some(sewn), Some(machine), Some(saved)) = (self.sewn.clone(), self.fitting().cloned(), self.saved.clone()) else { return };
        ui.horizontal(|ui| {
            ui.set_height(48.0);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.at_hand(ui));
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (spot, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
            ui.painter().circle_filled(spot.center(), 23.0, GOLD);
            let tick = [spot.center() + vec2(-9.0, 1.0), spot.center() + vec2(-3.0, 8.0), spot.center() + vec2(10.0, -8.0)];
            ui.painter().line(tick.to_vec(), Stroke::new(4.0, INK));
            ui.label(bold("Saved", 30.0));
        });
        let name = saved.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        ui.label(quiet(format!("{name} is in {}", saved.parent().unwrap_or(Path::new("")).display())));
        // Said here, where a person wonders whether they can change it later.
        let again = if self.works.unkept { "It couldn't be kept here to change another day." } else { "It is kept here too, to change another day." };
        ui.label(quiet(again));
        egui::Panel::bottom("again")
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { top: 16, ..Default::default() }))
            .show(ui, |ui| {
                if wide(ui, main_button("Sew something else"), 72.0).clicked() {
                    self.back(ui.ctx());
                }
            });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(10.0);
            ui.label(bold("At your machine", 21.0));
            let (_, hoop) = named(&machine);
            let mut steps = vec![
                "Put the USB stick in the machine.".to_string(),
                format!("Put on the {hoop} with your cloth in it. If the machine asks, pick that hoop."),
            ];
            steps.push("Choose the design, thread the first color and press start.".to_string());
            let line = matches!(sewn.line, Some(Line::Round(..)));
            if line {
                let cut = if machine.trims { "" } else { " When the machine stops, cut its thread and press start again." };
                steps.push(format!("First it sews a loose line round the design.{cut}"));
            }
            if self.border.is_some_and(|border| border.fabric) {
                steps.extend(FABRIC.map(str::to_string));
            } else {
                steps.push("The machine stops when it needs the next color.".to_string());
            }
            if !machine.trims && sewn.trims > 0 {
                steps.push("At the end, cut the loose threads between the parts.".to_string());
            }
            if line {
                steps.push("Pull out the loose line round the design.".to_string());
            }
            for (place, step) in steps.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    let (spot, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                    ui.painter().circle_filled(spot.center(), 15.0, CLOTH);
                    words(ui.painter(), spot.center(), Align2::CENTER_CENTER, &(place + 1).to_string(), 17.0, true, BLUE);
                    ui.add(egui::Label::new(RichText::new(step).size(18.0)).wrap());
                });
            }
            ui.add_space(8.0);
            ui.label(quiet("A page to lay on your cloth shows where the design goes.").size(17.0));
            ui.add_enabled_ui(self.work.is_none(), |ui| {
                if wide(ui, plain_button("Print it at its real size"), 48.0).clicked() {
                    self.print(ui.ctx());
                }
            });
            if self.trouble.is_some() {
                self.told(ui);
            }
            ui.add_space(14.0);
            threads_title(ui, &sewn);
            threads(ui, &sewn, false);
        });
    }

    /// The spools of the machine, to pick one in the place of `thread`.
    fn spools(&mut self, ui: &mut Ui, thread: &Thread) {
        let spools = self.machine.as_ref().map(|machine| machine.spools.clone()).unwrap_or_default();
        let (mut close, mut picked, mut bare) = (false, None, false);
        let like = self.cloth_like(thread);
        let frame = egui::Frame::new().fill(Color32::WHITE).corner_radius(24).inner_margin(28);
        egui::Modal::new(egui::Id::unique("spools")).frame(frame).show(ui.ctx(), |ui| {
            ui.set_width(920.0_f32.min(ui.ctx().content_rect().width() - 100.0));
            ui.horizontal(|ui| {
                let (spot, _) = ui.allocate_exact_size(vec2(38.0, 48.0), Sense::hover());
                spool(ui.painter(), spot, thread.rgb);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.label(bold("Which thread do you want here?", 26.0));
                    ui.label(quiet(format!("Now it is {}. Pick the one closest to yours.", thread.words)));
                });
            });
            ui.add_space(10.0);
            // All the spools of a machine that knows 64 are seen at once, and in a small window there is a bar to scroll with.
            let tall = (ui.ctx().content_rect().height() - 270.0).clamp(150.0, 540.0);
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
            egui::ScrollArea::vertical().max_height(tall).auto_shrink([false, true]).show(ui, |ui| {
                let columns = ((ui.available_width() / 170.0) as usize).max(1);
                let each = vec2((ui.available_width() - 16.0) / columns as f32 - 4.0, 38.0);
                egui::Grid::new("spools").spacing(vec2(4.0, 2.0)).show(ui, |ui| {
                    for (place, one) in spools.into_iter().enumerate() {
                        if spool_button(ui, each, one.rgb, (&one.name, 17.0), true).clicked() {
                            picked = Some(one);
                        }
                        if (place + 1) % columns == 0 {
                            ui.end_row();
                        }
                    }
                });
            });
            ui.add_space(12.0);
            ui.columns(1 + usize::from(like.is_some()), |columns| {
                if let [left, _] = columns {
                    bare = wide(left, plain_button("My cloth is this color, so don't sew it"), 56.0).clicked();
                }
                close = columns.last_mut().is_some_and(|right| wide(right, plain_button("Keep it as it is"), 56.0).clicked());
            });
        });
        if bare {
            return self.lay_on(ui.ctx(), like);
        }
        if let Some(picked) = picked {
            self.pick(ui.ctx(), picked);
        } else if close || ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.picking = None;
        }
    }

    /// Says what is going on while an answer is still to come.
    fn waiting(&self, ui: &mut Ui, text: &str) {
        if self.work.is_some() {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(32.0).color(BLUE));
                ui.label(text);
            });
        }
    }

    /// Says what went wrong, if something did.
    fn told(&self, ui: &mut Ui) {
        let Some(trouble) = &self.trouble else { return };
        note(ui, |ui| {
            ui.label(RichText::new(trouble.plain).size(19.0));
            ui.collapsing(RichText::new("For someone who helps you").size(17.0), |ui| ui.label(RichText::new(&trouble.details).size(15.0)));
        });
    }

    fn help_window(&mut self, ui: &mut Ui) {
        let text = match self.view {
            View::Hoop => {
                "Press the name of your machine. The hoop is the frame that holds your cloth, and its size is printed on it. Press the picture of yours."
            }
            View::Made => "Press what you made before, to change it or to save it again. Back leads to the first page.",
            View::Start => {
                "Press \"Open a picture\", find your picture and click it twice. Large, clear shapes sew best. You can open a design you bought too, a PES, DST, JEF, EXP or VP3 file. Press \"Write a name\" to sew words. To see how it works first, press one of ours."
            }
            View::Names if self.adding => {
                "Type the name that goes with your picture. The pictures show it sewn in 8 kinds of letters. Press the one you like."
            }
            View::Names => "Type a name or a few words. The pictures show them sewn in 8 kinds of letters. Press the one you like.",
            View::List if self.list.is_of_sizes() => {
                "Press each size you want, and press it again to leave it out. The picture shows all of them sewn. The button saves a file for each size."
            }
            View::List => {
                "Type the other names under each other, one on each line. The picture shows all of them sewn. The button saves a file for each name."
            }
            View::Look if self.together.is_some() => {
                "Press Above, On it or Below, or drag the name with the mouse. With − and + you change the size of the name or the picture. When you like it, put your USB stick in the computer and press \"Save to USB stick\"."
            }
            View::Look => {
                "This is how your design will look sewn. With − and + you change its size. Press a thread to sew another color in its place, or to leave that color to your cloth. When you like it, put your USB stick in the computer and press \"Save to USB stick\"."
            }
            View::Saved => "Your design is on the stick. Take the stick to your machine and follow the steps, one at a time.",
        };
        let mut close = false;
        egui::Modal::new(egui::Id::unique("help")).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(24).inner_margin(28)).show(
            ui.ctx(),
            |ui| {
                ui.set_width(460.0);
                ui.label(bold("Help", 26.0));
                ui.label(text);
                ui.add_space(14.0);
                close = wide(ui, main_button("Close"), 60.0).clicked();
            },
        );
        self.help = !close && !ui.input(|input| input.key_pressed(egui::Key::Escape));
    }
}

/// A round button with `text`, − or +.
fn sign(text: &str) -> egui::Button<'static> {
    let text = RichText::new(text).size(28.0).color(BLUE);
    egui::Button::new(text).fill(CLOTH).stroke(Stroke::new(1.5, EDGE)).corner_radius(26).min_size(vec2(56.0, 52.0))
}

/// `inside` on yellow, for what a person should know.
fn note<R>(ui: &mut Ui, inside: impl FnOnce(&mut Ui) -> R) {
    egui::Frame::new().fill(Color32::from_rgb(0xfd, 0xf3, 0xd9)).corner_radius(16).inner_margin(18).show(ui, |ui| {
        ui.set_width(ui.available_width());
        inside(ui)
    });
}

/// The designs to start from as files, which `stitch` can read, in a folder of the app's own.
fn unpack() -> Option<tempfile::TempDir> {
    let folder = tempfile::tempdir().ok()?;
    for (name, design) in OURS {
        std::fs::write(file_of(&folder, name), design).ok()?;
    }
    Some(folder)
}

/// The file of our design `name`.
fn file_of(folder: &tempfile::TempDir, name: &str) -> PathBuf {
    folder.path().join(format!("{name}.svg"))
}

/// `picture` of a design, ready to be drawn.
fn texture(ctx: &egui::Context, picture: &Picture) -> egui::TextureHandle {
    ctx.load_texture("sewn", egui::ColorImage::from_rgba_unmultiplied(picture.size, &without_cloth(&picture.rgba)), SMOOTH)
}

/// `picture` of a design for a card. The graphics card leaves pixels out of a picture drawn at a quarter of its size, and rows of
/// stitches then come out as patches. Here each pixel is the mean of those it stands for.
fn small_texture(ctx: &egui::Context, picture: &Picture) -> egui::TextureHandle {
    let image = egui::ColorImage::from_rgba_unmultiplied(picture.size, &without_cloth(&picture.rgba));
    ctx.load_texture("sewn small", smaller(&image, CARD), SMOOTH)
}

/// `image` with squares of its pixels made one, so many that its longer side has no more than `most`.
fn smaller(image: &egui::ColorImage, most: usize) -> egui::ColorImage {
    let [width, height] = image.resolution();
    let side = width.max(height).div_ceil(most.max(1)).max(1);
    let (across, down) = (width.div_ceil(side), height.div_ceil(side));
    let mean = |place: usize| {
        let (left, top) = (place % across * side, place / across * side);
        let pixels = image.pixels();
        let rows = (top..(top + side).min(height)).filter_map(|y| pixels.get(y * width + left..y * width + (left + side).min(width)));
        let (sum, count) = rows.flatten().map(Color32::to_array).fold(([0_usize; 4], 0), |([red, green, blue, alpha], count), [r, g, b, a]| {
            ([red + usize::from(r), green + usize::from(g), blue + usize::from(b), alpha + usize::from(a)], count + 1)
        });
        let [red, green, blue, alpha] = sum.map(|part| u8::try_from(part / count.max(1)).unwrap_or(u8::MAX));
        Color32::from_rgba_premultiplied(red, green, blue, alpha)
    };
    egui::ColorImage::new([across, down], (0..across * down).map(mean).collect())
}

/// The pixels `rgba` without the cloth `stitch` draws on, so that the window's shows round the design.
fn without_cloth(rgba: &[u8]) -> Vec<u8> {
    let cloth = CLOTH.to_array();
    rgba.as_chunks::<4>().0.iter().flat_map(|pixel| if *pixel == cloth { [0; 4] } else { *pixel }).collect()
}

/// How large the hoop of `machine` is.
fn area(machine: &Machine) -> f32 {
    machine.hoop.iter().product()
}

/// A machine's name, and its hoop's: "Brother PE800" and "5 × 7 in hoop".
fn named(machine: &Machine) -> (String, String) {
    let (maker, hoop) = machine.name.split_once(" with its ").unwrap_or((&machine.name, "hoop"));
    (maker.to_string(), hoop.to_string())
}

/// A button for each of `names`, each `size` or a little wider, and the name pressed.
fn pressed_of(ui: &mut Ui, id: &str, mut names: Vec<String>, size: Vec2) -> Option<String> {
    names.sort_unstable_by_key(|name| by_number(name));
    names.dedup();
    let gap = 14.0;
    let columns = ((ui.available_width() / size.x) as usize).max(1);
    let each = vec2(((ui.available_width() - gap * (columns - 1) as f32) / columns as f32).floor() - 1.0, size.y);
    let mut pressed = None;
    egui::Grid::new(id).spacing(vec2(gap, gap)).show(ui, |ui| {
        for (place, name) in names.into_iter().enumerate() {
            if ui.add_sized(each, plain_button(&name)).clicked() {
                pressed = Some(name);
            }
            if (place + 1) % columns == 0 {
                ui.end_row();
            }
        }
    });
    pressed
}

/// `name` as it is sorted: a number in it by how large it is, so that SE600 comes before SE1900, and in small letters.
fn by_number(name: &str) -> Vec<(u64, char)> {
    let mut key: Vec<(u64, char)> = Vec::new();
    for letter in name.chars().flat_map(char::to_lowercase) {
        match (letter.to_digit(10), key.last_mut()) {
            (Some(digit), Some((number, '0'))) => *number = number.saturating_mul(10).saturating_add(digit.into()),
            (Some(digit), _) => key.push((digit.into(), '0')),
            (None, _) => key.push((0, letter)),
        }
    }
    key
}

/// `button` as wide as there is room, its words in the middle.
fn wide(ui: &mut Ui, button: egui::Button<'_>, height: f32) -> egui::Response {
    ui.add_sized(vec2(ui.available_width(), height), button)
}

/// How many threads `sewn` has.
fn threads_title(ui: &mut Ui, sewn: &Sewn) {
    let count = sewn.threads.len();
    ui.label(bold(if count == 1 { "1 thread".to_string() } else { format!("{count} threads, in this order") }, 21.0));
}

/// The threads of `sewn`, in the order they sew. The one pressed, when they `can_change`.
fn threads(ui: &mut Ui, sewn: &Sewn, can_change: bool) -> Option<Thread> {
    ui.add_space(4.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    let mut pressed = None;
    for (place, thread) in sewn.threads.iter().enumerate() {
        let name = format!("{}. {}", place + 1, capital(&thread.words));
        let long = format!("{} yd", with_commas(yards(thread.metres)));
        let spool = spool_button(ui, vec2(ui.available_width(), 46.0), thread.rgb, (&name, 18.0), can_change);
        // How much of it, where the name leaves room. A screen reader says it always.
        spool.widget_info(|| {
            let role = if can_change { egui::Role::Button } else { egui::Role::Label };
            egui::WidgetInfo::labeled(role, ui.is_enabled(), format!("{name}, {long}"))
        });
        let named = ui.painter().layout_no_wrap(name.clone(), egui::FontId::proportional(18.0), INK).size().x;
        if spool.rect.width() - 64.0 - named > 60.0 {
            words(ui.painter(), spool.rect.right_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, &long, 16.0, false, QUIET);
        }
        if spool.clicked() {
            pressed = Some(thread.clone());
        }
    }
    pressed
}

/// A spool of the thread `rgb` with its `name` beside it in letters so `large`, `size` in all, to press when it `can_change`.
fn spool_button(ui: &mut Ui, size: egui::Vec2, rgb: [u8; 3], (name, large): (&str, f32), can_change: bool) -> egui::Response {
    let (place, response) = ui.allocate_exact_size(size, if can_change { Sense::click() } else { Sense::hover() });
    let role = if can_change { egui::Role::Button } else { egui::Role::Label };
    response.widget_info(|| egui::WidgetInfo::labeled(role, ui.is_enabled(), name));
    if can_change && ui.is_enabled() {
        if response.hovered() {
            ui.painter().rect_filled(place, 12.0, CLOTH);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(place, 12.0, Stroke::new(3.0, GOLD), StrokeKind::Inside);
        }
    }
    let spot = Rect::from_center_size(pos2(place.left() + 25.0, place.center().y), vec2(30.0, 38.0_f32.min(size.y - 6.0)));
    spool(ui.painter(), spot, rgb);
    words(ui.painter(), pos2(spot.right() + 12.0, place.center().y), Align2::LEFT_CENTER, name, large, false, INK);
    if can_change { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// `text` with a capital.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// A small drawing of a photo.
fn photo(painter: &egui::Painter, place: Rect) {
    painter.rect_filled(place, 12.0, Color32::from_rgb(0xcf, 0xe2, 0xec));
    let inside = painter.with_clip_rect(place.shrink(7.0));
    inside.circle_filled(place.left_top() + vec2(42.0, 38.0), 13.0, GOLD);
    let ground = place.bottom() + 6.0;
    let hill = |middle: f32, top: f32, half: f32, color: Color32| {
        let points = vec![
            pos2(place.left() + middle - half, ground),
            pos2(place.left() + middle, place.top() + top),
            pos2(place.left() + middle + half, ground),
        ];
        inside.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    };
    hill(56.0, 56.0, 60.0, Color32::from_rgb(0x49, 0x8c, 0x8a));
    hill(104.0, 38.0, 66.0, BLUE);
    painter.rect_stroke(place, 12.0, Stroke::new(7.0, Color32::WHITE), StrokeKind::Inside);
    painter.rect_stroke(place, 12.0, Stroke::new(1.5, EDGE), StrokeKind::Outside);
}

/// What a person does at the machine for a patch on a piece of fabric, once it sews.
const FABRIC: [&str; 4] = [
    "It sews a line and stops. Lay your fabric over the line, larger than it on every side, and press start.",
    "It sews the line again and stops. Take the hoop off with the cloth still in it, cut the fabric close outside the line, and put the hoop back.",
    "Press start. If the machine asks for a color it has on already, keep it.",
    "After that it stops when it needs the next color. The border covers the cut edge last.",
];

/// The least and the greatest longer side `sewn` can be given: in `hoop`, and of words as their font sews.
fn limits(sewn: &Sewn, hoop: [f32; 2]) -> [f32; 2] {
    let (now, filling) = (longer(sewn.size), filling(sewn.size, hoop));
    if let Some([least, greatest]) = sewn.sizes {
        return [least, greatest.min(filling)];
    }
    match sewn.letters {
        Some(Letters { height, heights: [least, greatest], .. }) => [now * least / height, filling.min(now * greatest / height)],
        None => [SMALLEST, filling],
    }
}

/// `minutes` as people say them.
fn time(minutes: u64) -> String {
    let some = |count: u64, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
    match (minutes / 60, minutes % 60) {
        (0, minutes) => some(minutes, "minute"),
        (hours, 0) => some(hours, "hour"),
        (hours, minutes) => format!("{} {}", some(hours, "hour"), some(minutes, "minute")),
    }
}

/// `metres` in whole yards, each one begun counted, as spools are sold where the app is used first.
fn yards(metres: f32) -> u64 {
    (metres / 0.9144).ceil().max(1.0) as u64
}

/// `number` as people write it: 12,345.
fn with_commas(number: u64) -> String {
    let digits = number.to_string();
    let mut out = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    use super::*;
    use crate::stitch::{Bow, Face, Planned};

    pub(super) fn red() -> Spool {
        Spool { rgb: [200, 0, 0], name: "Carmine".into(), named: Some("Carmine".into()) }
    }

    pub(super) fn machine() -> Machine {
        Machine {
            id: "m".into(),
            name: "A machine with its 5 × 7 in hoop".into(),
            maker: "Works".into(),
            hoop: [130.0, 180.0],
            extension: "pes".into(),
            trims: false,
            spools: vec![red()],
        }
    }

    pub(super) fn sewn() -> Sewn {
        let threads = vec![Thread { rgb: [1, 2, 3], words: "dark blue".into(), places: vec![1], metres: 21.0 }];
        Sewn {
            line: None,
            cloth: None,
            file: vec![7, 8],
            picture: Picture { size: [1, 1], rgba: vec![0; 4] },
            size: [100.0, 50.0],
            whole: None,
            sizes: None,
            nameless: false,
            turn: 0,
            letters: None,
            stitches: 12_345,
            minutes: 21,
            trims: 2,
            planned: Planned { file: vec![7], threads: threads.clone(), trims: 0 },
            threads,
        }
    }

    /// The app with a machine to choose, whose programs aren't there and whose files go to `folder`.
    pub(super) fn app(folder: &Path) -> Harness<'static, App> {
        let (open, save, all) = (folder.join("My cat.png"), folder.join("My cat"), folder.to_path_buf());
        let ask = Ask {
            open: Box::new(move || Some(open.clone())),
            save: Box::new(move |_| Some(save.clone())),
            folder: Box::new(move || Some(all.clone())),
            show: Box::new(|_| Ok(())),
        };
        let programs = Programs { stitch: "no/such/program".into(), vectorcraft: "none".into(), fonts: "none".into() };
        let mut app = App::new(&egui::Context::default(), programs, ask, None);
        (app.machines, app.maker, app.work) = (vec![machine()], Some("Works".into()), None);
        Harness::builder().with_context_setup(dress).with_size(vec2(1180.0, 800.0)).build_ui_state(|ui, app: &mut App| app.show(ui), app)
    }

    /// Presses the button `name`, scrolled to first as a person does: how far down it lies goes by the system's own letters.
    pub(super) fn press(harness: &mut Harness<'static, App>, name: &str) {
        harness.get_by_label(name).scroll_to_me();
        harness.run_steps(20);
        harness.get_by_label(name).click();
        harness.run_steps(3);
    }

    /// Has `sewn` come as the answer waited for.
    pub(in crate::app) fn answer(harness: &mut Harness<'static, App>, sewn: Sewn) {
        let (send, receive) = channel();
        send.send(Answer::Sewn(Ok(Box::new(sewn)))).unwrap();
        (harness.state_mut().work, harness.state_mut().trouble) = (Some(receive), None);
        harness.run_steps(3);
    }

    /// Waits until the work is done.
    fn settled(harness: &mut Harness<'static, App>) {
        for _ in 0..200 {
            if !harness.state().is_working() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            harness.run_steps(1);
        }
    }

    #[test]
    fn a_person_picks_a_machine_opens_a_picture_looks_and_saves() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        assert_eq!(harness.state().view, View::Look);
        answer(&mut harness, sewn());
        harness.get_by_label("3.9 × 2.0 in");
        harness.get_by_label("100 × 50 mm");
        harness.get_by_label("12,345 stitches, about 21 minutes");
        harness.get_by_label("1. Dark blue, 23 yd");
        press(&mut harness, "Save to USB stick");
        // The file has the machine's ending, which nobody typed.
        assert_eq!(std::fs::read(folder.path().join("My cat.pes")).unwrap(), [7, 8]);
        harness.get_by_label("Saved");
        harness.get_by_label("Put on the 5 × 7 in hoop with your cloth in it. If the machine asks, pick that hoop.");
        press(&mut harness, "Sew something else");
        assert_eq!(harness.state().view, View::Start);
    }

    #[test]
    fn a_person_prints_the_design_before_and_after_saving_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let shown = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = shown.clone();
        harness.state_mut().ask.show = Box::new(move |page| {
            seen.borrow_mut().push(page.to_path_buf());
            // The second time there is no browser.
            if seen.borrow().len() > 1 { Err(std::io::ErrorKind::NotFound.into()) } else { Ok(()) }
        });
        let state = harness.state_mut();
        (state.machine, state.sewn, state.view) = (Some(machine()), Some(sewn()), View::Look);
        harness.run_steps(3);
        press(&mut harness, "Print it at this size");
        let made = |harness: &mut Harness<'static, App>| {
            let (send, receive) = channel();
            send.send(Answer::Page(Ok("page.html".into()))).unwrap();
            (harness.state_mut().work, harness.state_mut().trouble) = (Some(receive), None);
            harness.run_steps(3);
        };
        made(&mut harness);
        assert_eq!((shown.borrow().as_slice(), harness.state().trouble.is_none()), ([PathBuf::from("page.html")].as_slice(), true));
        (harness.state_mut().view, harness.state_mut().saved) = (View::Saved, Some("cat.pes".into()));
        harness.run_steps(3);
        press(&mut harness, "Print it at its real size");
        assert!(harness.state().work.is_some() || harness.state().trouble.is_some(), "the page is being made");
        made(&mut harness);
        harness.get_by_label(UNSHOWN);
        assert_eq!(harness.state().view, View::Saved);
    }

    #[test]
    fn a_person_picks_another_thread_and_goes_back_to_the_design_s_own() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        press(&mut harness, "1. Dark blue, 23 yd");
        harness.get_by_label("Now it is dark blue. Pick the one closest to yours.");
        press(&mut harness, "Keep it as it is");
        assert!(harness.query_by_label("Carmine").is_none() && !harness.state().is_working());
        press(&mut harness, "1. Dark blue, 23 yd");
        press(&mut harness, "Carmine");
        assert_eq!(harness.state().asked, [Change { from: [1, 2, 3], to: red() }]);
        let carmine = vec![Thread { rgb: [200, 0, 0], words: "Carmine".into(), places: vec![1], metres: 0.2 }];
        answer(&mut harness, Sewn { threads: carmine, ..sewn() });
        harness.get_by_label("1. Carmine, 1 yd");
        // It keeps the thread at another size, and the design's own is a press away.
        press(&mut harness, "Smaller");
        assert_eq!(harness.state().asked.len(), 1);
        answer(&mut harness, sewn());
        press(&mut harness, "Put its own colors back");
        assert!(harness.state().asked.is_empty() && harness.state().sewn.is_some());
        answer(&mut harness, sewn());
        assert!(harness.query_by_label("Put its own colors back").is_none());
    }

    #[test]
    fn a_thread_that_can_t_be_changed_leaves_the_design_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        press(&mut harness, "1. Dark blue, 23 yd");
        press(&mut harness, "Carmine");
        // The program isn't there.
        settled(&mut harness);
        harness.run_steps(2);
        assert!(harness.state().trouble.is_some() && harness.state().changes.is_empty());
        harness.get_by_label("1. Dark blue, 23 yd");
        press(&mut harness, "Save to USB stick");
        assert_eq!(std::fs::read(folder.path().join("My cat.pes")).unwrap(), [7, 8]);
    }

    #[test]
    fn a_person_finds_the_machine_by_its_name_and_then_its_hoop() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let hoop = |id: &str, name: &str| Machine { id: id.into(), name: name.into(), maker: "Bee".into(), ..machine() };
        let two = [hoop("b4", "Bee 2 with its 4 × 4 in hoop"), hoop("b5", "Bee 2 with its 5 × 7 in hoop")];
        harness.state_mut().machines = [&two[..], &[machine()]].concat();
        harness.state_mut().maker = None;
        harness.run_steps(3);
        // Its maker first, and then its machines alone, without the maker's name again.
        assert!(harness.get_by_label("Bee").rect().left() < harness.get_by_label("Works").rect().left());
        press(&mut harness, "Works");
        assert!(harness.query_by_label("2").is_none());
        press(&mut harness, "Another maker");
        press(&mut harness, "Bee");
        harness.get_by_label("Which Bee do you have?");
        press(&mut harness, "2");
        // The hoop isn't asked for: the machine is taken with its largest.
        assert_eq!((harness.state().view, harness.state().machine()), (View::Start, Some("b5")));
        // Change offers its hoops, and those of a machine that has one too, since theirs may be another.
        press(&mut harness, "Change");
        press(&mut harness, "Bee 2 with its 4 × 4 in hoop");
        assert_eq!(harness.state().machine(), Some("b4"));
        press(&mut harness, "Change");
        press(&mut harness, "Another machine");
        press(&mut harness, "Another maker");
        press(&mut harness, "Works");
        press(&mut harness, "A machine");
        press(&mut harness, "Change");
        harness.get_by_label("My hoop isn't here");
        press(&mut harness, "Another machine");
        harness.get_by_label("Which Works do you have?");
    }

    #[test]
    fn a_person_is_told_the_smallest_hoop_a_design_fits_or_the_one_they_chose() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let hoop =
            |id: &str, name: &str, hoop: [f32; 2]| Machine { id: id.into(), name: format!("A machine with its {name} hoop"), hoop, ..machine() };
        let all = [hoop("small", "small", [20.0, 60.0]), hoop("4x4", "4 × 4 in", [100.0, 100.0]), hoop("5x7", "5 × 7 in", [130.0, 180.0])];
        harness.state_mut().machines = all.to_vec();
        harness.run_steps(3);
        press(&mut harness, "A machine");
        assert_eq!(harness.state().machine(), Some("5x7"), "planned for the largest");
        let fits = |harness: &mut Harness<'static, App>, size: [f32; 2]| {
            harness.state_mut().sewn = Some(Sewn { size, ..sewn() });
            harness.state().fitting().map(|machine| machine.id.clone()).unwrap()
        };
        for (size, id) in [([20.0, 60.0], "small"), ([60.0, 20.0], "4x4"), ([100.1, 50.0], "5x7"), ([200.0, 50.0], "5x7")] {
            assert_eq!(fits(&mut harness, size), id, "{size:?}");
        }
        // One they chose stays, though a smaller one holds the design.
        harness.state_mut().machine = Some(all[1].clone());
        assert_eq!(fits(&mut harness, [10.0, 10.0]), "4x4");
    }

    #[test]
    fn a_picture_is_made_smaller_and_larger() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        // The design is 100 mm wide in a picture that fills the hoop's 129 mm, whose border isn't sewn.
        press(&mut harness, "Smaller");
        assert!((harness.state().size.unwrap() - 116.1).abs() < 0.01);
        answer(&mut harness, Sewn { size: [90.0, 45.0], whole: Some(116.1), ..sewn() });
        press(&mut harness, "Bigger");
        assert!((harness.state().size.unwrap() - 129.0).abs() < 0.01);
        // It grows no further than the hoop holds.
        answer(&mut harness, Sewn { size: [125.0, 62.5], whole: Some(161.25), ..sewn() });
        press(&mut harness, "Bigger");
        assert!((harness.state().size.unwrap() - 166.41).abs() < 0.01, "129 mm of it sewn");
        answer(&mut harness, Sewn { size: [129.0, 64.5], whole: Some(166.41), ..sewn() });
        assert!(harness.get_by_label("Bigger").accesskit_node().is_disabled());
    }

    /// Presses `button`, and has the design come sewn with the `border` it asks for.
    fn pressed(harness: &mut Harness<'static, App>, button: &str, border: Option<Border>) {
        let before = harness.state().border;
        press(harness, button);
        // There is no `stitch` here to sew it, and when it has failed the design has the border it had.
        for _ in 0..200 {
            if harness.state().trouble.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            harness.run_steps(1);
        }
        assert!(harness.state().trouble.is_some() && harness.state().border == before && harness.state().sewn.is_some(), "{button}");
        harness.state_mut().border = border;
        answer(harness, sewn());
        assert_eq!(harness.state().border, border, "{button}");
    }

    #[test]
    fn a_picture_is_made_a_patch_and_the_border_comes_off_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        for (button, border) in
            [("Make it a patch", Border::of(Edge::AroundIt)), ("Circle", Border::of(Edge::Circle)), ("Square", Border::of(Edge::Square))]
        {
            pressed(&mut harness, button, Some(border));
        }
        pressed(&mut harness, "Take the border off", None);
        // Fabric goes under it, and another shape keeps it.
        pressed(&mut harness, "Make it a patch", Some(Border::of(Edge::AroundIt)));
        let on_fabric = |edge| Some(Border { edge, fabric: true });
        pressed(&mut harness, "Put fabric under it", on_fabric(Edge::AroundIt));
        harness.get_by_label_contains("stops for you to lay the fabric");
        pressed(&mut harness, "Circle", on_fabric(Edge::Circle));
        press(&mut harness, "Save to USB stick");
        harness.get_by_label_contains("Lay your fabric over the line");
        harness.state_mut().view = View::Look;
        harness.run_steps(2);
        pressed(&mut harness, "Put fabric under it", Some(Border::of(Edge::Circle)));
        pressed(&mut harness, "Take the border off", None);
        // Another hoop keeps the border.
        pressed(&mut harness, "Make it a patch", Some(Border::of(Edge::AroundIt)));
        let (ctx, machine) = (egui::Context::default(), machine());
        harness.state_mut().choose(&ctx, machine);
        assert_eq!(harness.state().border, Some(Border::of(Edge::AroundIt)));
        answer(&mut harness, sewn());
        // Another design starts without a border.
        press(&mut harness, "Back");
        press(&mut harness, "Open a picture");
        assert!(harness.state().border.is_none());
    }

    #[test]
    fn a_loose_line_holds_the_cloth_and_a_person_is_told_how_to_sew_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        (harness.state_mut().machine, harness.state_mut().design) = (Some(machine()), Some(Design::File(folder.path().join("My cat.png"))));
        harness.state_mut().view = View::Look;
        answer(&mut harness, sewn());
        press(&mut harness, "Hold the cloth first");
        assert!(harness.state().line);
        answer(&mut harness, Sewn { line: Some(Line::NoRoom), ..sewn() });
        harness.get_by_label("Your hoop has no room for the loose line. Make the design smaller.");
        // The design is as large as it was, and the line is 5 mm outside it.
        answer(&mut harness, Sewn { line: Some(Line::Round([110.0, 60.0], sewn().picture)), ..sewn() });
        harness.get_by_label("12,345 stitches, about 21 minutes");
        harness.get_by_label("It first sews a loose line round the design. Pull it out when you are done.");
        press(&mut harness, "Save to USB stick");
        harness.get_by_label("First it sews a loose line round the design. When the machine stops, cut its thread and press start again.");
        harness.get_by_label("Pull out the loose line round the design.");
        // It is for this design, and not for the next.
        press(&mut harness, "Sew something else");
        harness.state_mut().open(&egui::Context::default(), Design::File(folder.path().join("My dog.png")));
        assert!(!harness.state().line);
    }

    #[test]
    fn a_design_stays_as_it_was_when_the_hoop_has_no_room_for_a_border() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        harness.state_mut().before = Some((sewn(), None, None));
        (harness.state_mut().sewn, harness.state_mut().border) = (None, Some(Border::of(Edge::Circle)));
        let (send, receive) = channel();
        send.send(Answer::Sewn(Err(Trouble { plain: "No room.", details: String::new() }))).unwrap();
        harness.state_mut().work = Some(receive);
        harness.run_steps(3);
        assert!(harness.state().sewn.is_some() && harness.state().border.is_none());
        harness.get_by_label("No room.");
        harness.get_by_label("Make it a patch");
    }

    #[test]
    fn a_colour_of_the_picture_is_left_to_the_cloth_and_sewn_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        let bare = "My cloth is this color, so don't sew it";
        // The cloth can't be the only colour there is.
        answer(&mut harness, sewn());
        press(&mut harness, "1. Dark blue, 23 yd");
        assert!(harness.query_by_label(bare).is_none());
        press(&mut harness, "Keep it as it is");
        let thread = |rgb, words: &str, place| Thread { rgb, words: words.into(), places: vec![place], metres: 1.0 };
        let threads = vec![thread([0, 0, 0], "black", 1), thread([200, 0, 0], "red", 2)];
        let of_two = Sewn { planned: Planned { file: vec![7], threads: threads.clone(), trims: 0 }, threads, ..sewn() };
        answer(&mut harness, of_two.clone());
        // Another thread sews in the black's place now, and the picture's own colour is what the cloth has.
        let grey = Spool { rgb: [90, 90, 90], name: "Grey".into(), named: None };
        harness.state_mut().changes = vec![Change { from: [0, 0, 0], to: grey }];
        let shown = vec![thread([90, 90, 90], "Grey", 1), thread([200, 0, 0], "red", 2)];
        harness.state_mut().sewn = Some(Sewn { threads: shown, ..of_two.clone() });
        harness.run_steps(3);
        press(&mut harness, "1. Grey, 2 yd");
        let black = Cloth { rgb: [0, 0, 0], words: "black".into() };
        let asked = harness.state().picking.clone().and_then(|thread| harness.state().cloth_like(&thread));
        assert_eq!(asked, Some(black.clone()));
        press(&mut harness, bare);
        assert!(harness.state().picking.is_none());
        // Nothing sews here, so it is as it was before, and the answer is what it would be.
        settled(&mut harness);
        assert!(harness.state().sewn.is_some() && harness.state().cloth.is_none() && harness.state().trouble.is_some());
        harness.state_mut().cloth = Some(black.clone());
        answer(&mut harness, Sewn { cloth: Some(black.clone()), ..of_two.clone() });
        harness.get_by_label("Black isn't sewn: your cloth shows there.");
        // Another machine sews on the same cloth, and another picture on a new one.
        harness.state_mut().choose(&egui::Context::default(), machine());
        assert_eq!(harness.state().cloth, Some(black.clone()));
        answer(&mut harness, Sewn { cloth: Some(black), ..of_two });
        press(&mut harness, "Sew it too");
        settled(&mut harness);
        assert!(harness.state().sewn.is_some() && harness.state().cloth.is_some() && harness.state().trouble.is_some());
    }

    #[test]
    fn trouble_is_said_in_plain_words_and_back_leads_out_of_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        // The program isn't there, so its thread answers with trouble.
        settled(&mut harness);
        harness.run_steps(2);
        harness.get_by_label_contains("couldn't open this one");
        assert!(harness.query_by_label("Save to USB stick").is_none());
        press(&mut harness, "Open another picture");
        assert!(harness.state().view == View::Look && harness.state().design.is_some(), "the next one is opened");
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Start && harness.state().trouble.is_none());
    }

    #[test]
    fn a_person_types_a_name_chooses_letters_and_saves() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Write a name");
        assert_eq!(harness.state().view, View::Names);
        press(&mut harness, "Handwriting");
        assert_eq!(harness.state().view, View::Names, "there is nothing to sew yet");
        harness.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text(" Zoë: Lou ");
        harness.run_steps(1);
        assert!(harness.state().typed.changed.is_some(), "the letterings wait for a pause");
        harness.run_steps(3);
        assert!(harness.state().typed.changed.is_none(), "and are sewn after it");
        press(&mut harness, "Handwriting");
        assert_eq!(harness.state().design, Some(Design::Words("Zoë: Lou".into(), "pacificlo".into())));
        // It came turned, because it is long, and its letters can be from 10 to 25 mm tall.
        let letters = Letters { height: 20.0, heights: [10.0, 25.0], lacking: false };
        answer(&mut harness, Sewn { size: [30.0, 100.0], turn: 90, letters: Some(letters), ..sewn() });
        harness.get_by_label("Zoë: Lou");
        assert!(harness.state().turn == 90 && harness.query_by_label_contains("lack something").is_none());
        press(&mut harness, "Smaller");
        assert_eq!(harness.state().size, Some(18.0), "the letters' height");
        let taller = Letters { height: 24.0, ..letters };
        answer(&mut harness, Sewn { size: [36.0, 120.0], turn: 90, letters: Some(Letters { lacking: true, ..taller }), ..sewn() });
        harness.get_by_label_contains("lack something");
        press(&mut harness, "Bigger");
        assert_eq!(harness.state().size, Some(25.0), "no taller than the font sews");
        answer(&mut harness, Sewn { size: [37.5, 125.0], letters: Some(Letters { height: 25.0, ..letters }), ..sewn() });
        assert!(harness.get_by_label("Bigger").accesskit_node().is_disabled());
        // Back leads to the letterings, with the name still there.
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Names && harness.state().typed.words().as_deref() == Some("Zoë: Lou"));
        // An arch is chosen before the letters, and goes with them.
        press(&mut harness, "Arched up");
        assert!(harness.state().typed.bow == Bow::Up);
        press(&mut harness, "Plain");
        assert!(matches!(harness.state().design, Some(Design::Words(_, Face { bow: Bow::Up, .. }))));
        answer(&mut harness, sewn());
        assert_eq!(harness.state().file_name(), "Zoë Lou");
        press(&mut harness, "Save to USB stick");
        press(&mut harness, "Sew something else");
        assert!(harness.state().view == View::Start && harness.state().typed.words().is_none(), "the next one starts afresh");
    }

    #[test]
    fn words_that_can_t_be_sewn_lead_back_to_the_letterings() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        let ctx = harness.ctx.clone();
        harness.state_mut().write(&ctx, "Anna");
        harness.run_steps(3);
        press(&mut harness, "Plain");
        for _ in 0..200 {
            if harness.state().trouble.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            harness.run_steps(1);
        }
        harness.run_steps(2);
        harness.get_by_label_contains("choose other letters");
        press(&mut harness, "Choose other letters");
        assert!(harness.state().view == View::Names && harness.state().trouble.is_none());
    }

    #[test]
    fn help_opens_and_closes() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "Help");
        harness.get_by_label_contains("The hoop is the frame that holds your cloth");
        press(&mut harness, "Close");
        assert!(!harness.state().help);
    }

    #[test]
    fn a_design_of_ours_is_opened_and_shown_in_its_hoop() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Daisy");
        let design = match harness.state().design.clone() {
            Some(Design::File(design)) => std::fs::read_to_string(design).unwrap(),
            _ => String::new(),
        };
        assert!(design.contains("<svg"));
        answer(&mut harness, sewn());
        harness.get_by_label("Daisy, sewn");
        answer(&mut harness, Sewn { size: [50.0, 50.0], whole: Some(50.0), ..sewn() });
        press(&mut harness, "Smaller");
        assert_eq!(harness.state().size, Some(40.0), "a drawing changes its size as a picture does");
        answer(&mut harness, Sewn { size: [40.0, 40.0], whole: Some(40.0), ..sewn() });
        for turn in [90, 180, 270, 0] {
            press(&mut harness, "Turn");
            assert_eq!((harness.state().turn, harness.state().size), (turn, Some(40.0)));
            answer(&mut harness, Sewn { turn, ..sewn() });
        }
        press(&mut harness, "In the hoop");
        assert_eq!(harness.state().shown, Shown::InHoop);
    }

    #[test]
    fn a_picture_for_a_card_is_the_mean_of_the_pixels_it_stands_for() {
        let (white, black) = (Color32::from_gray(200), Color32::from_gray(100));
        // Rows of 2 colours by turns, 5 across and 4 down.
        let rows = egui::ColorImage::new([5, 4], (0..20).map(|place| if place / 5 % 2 == 0 { white } else { black }).collect());
        let small = smaller(&rows, 3);
        assert_eq!((small.resolution(), small.pixels()), ([3, 2], &[Color32::from_gray(150); 6][..]));
        assert_eq!(smaller(&rows, 5), rows);
    }

    #[test]
    fn machines_are_sorted_by_the_size_of_their_numbers() {
        let mut names = ["Brother SE1900", "Brother SE600", "Baby Lock Altair 2", "Brother PE800", "Brother XP10", "Brother XP3"];
        names.sort_unstable_by_key(|name| by_number(name));
        assert_eq!(names, ["Baby Lock Altair 2", "Brother PE800", "Brother SE600", "Brother SE1900", "Brother XP3", "Brother XP10"]);
    }

    #[test]
    fn the_cloth_round_a_design_is_left_out_of_its_picture() {
        assert_eq!(without_cloth(&[CLOTH.to_array(), [9, 9, 9, 255]].concat()), [0, 0, 0, 0, 9, 9, 9, 255]);
    }

    #[test]
    fn time_and_thread_are_said_as_people_say_them() {
        assert_eq!([0, 1, 59, 60, 61, 135].map(time), ["0 minutes", "1 minute", "59 minutes", "1 hour", "1 hour 1 minute", "2 hours 15 minutes"]);
        assert_eq!([0.0, 0.5, 0.92, 100.0].map(yards), [1, 1, 2, 110]);
    }

    #[test]
    fn every_hoop_is_in_the_first_row_with_bigger_words_too() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let names = ["A machine with its One hoop", "A machine with its Two hoop", "A machine with its Three hoop"];
        harness.state_mut().machines = names.map(|name| Machine { name: name.into(), ..machine() }).to_vec();
        harness.state_mut().model = Some("A machine".into());
        for bigger in [false, true] {
            harness.state_mut().bigger = bigger;
            for width in 900..1000_u16 {
                harness.set_size(vec2(f32::from(width), 800.0));
                harness.run_steps(3);
                let tops = names.map(|name| harness.get_by_label(name).rect().top());
                assert!(tops.iter().all(|top| *top == tops[0]), "{width} wide: {tops:?}");
            }
        }
    }
}
