//! The window: pick the hoop once, choose a design, look at it sewn, save it.
//!
//! **Who it is for.** People who sew and don't like computers. So the words are few, plain and large, each view has one filled button, the
//! next thing to do, nothing is hidden in a menu, Back always works, and nothing they do can lose a file of theirs. The sewn design is
//! the largest thing there is ([`crate::look`]).
//!
//! **Why the work runs beside the window.** Tracing a photo takes up to a minute. [`App::start`] gives it to a thread, and the window
//! says what is going on until the answer comes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align, Align2, Color32, Layout, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::look::{
    BLUE, CLOTH, EDGE, GOLD, INK, QUIET, bold, card, dress, hoop, link, main_button, picture, plain_button, quiet, spool, stitched, weave, words,
};
use crate::stitch::{Machine, Programs, Sewn, Trouble};

/// The designs to start from, by name.
const OURS: [(&str, &[u8]); 4] = [
    ("Mountain night", include_bytes!("../../web/templates/alpine-night.svg")),
    ("Daisy", include_bytes!("../designs/daisy.svg")),
    ("Cat", include_bytes!("../designs/cat.svg")),
    ("Heart", include_bytes!("../../apps/stitchcraft-cli/extension/icon.svg")),
];
/// Stitches drawn small stay even, and don't make rings and waves.
const SMOOTH: egui::TextureOptions = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
/// How much larger everything is with "Bigger words".
const BIGGER: f32 = 1.25;
/// The cloth round a design in `stitch`'s picture, in millimetres on each side.
const MARGIN: f32 = 2.0;
/// The smallest a picture is made, on its longer side, in millimetres.
const SMALLEST: f32 = 30.0;
/// How much each press of − or + changes the longer side, in millimetres.
const STEP: f32 = 10.0;

/// Which view the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Which hoop?
    Hoop,
    /// Which design?
    Start,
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
}

/// What a thread answers.
enum Answer {
    Machines(Result<Vec<Machine>, Trouble>),
    Sewn(Result<Box<Sewn>, Trouble>),
}

/// The app.
pub struct App {
    programs: Programs,
    ask: Ask,
    view: View,
    machines: Vec<Machine>,
    machine: Option<Machine>,
    /// The machine chosen another day, by its profile's id.
    remembered: Option<String>,
    design: Option<PathBuf>,
    /// The longer side asked for, of the whole design with a border that isn't sewn, in millimetres. Nothing for the size it opens at.
    size: Option<f32>,
    /// How far it is turned to the right, in degrees.
    turn: u16,
    sewn: Option<Sewn>,
    drawn: Option<egui::TextureHandle>,
    trouble: Option<Trouble>,
    work: Option<Receiver<Answer>>,
    saved: Option<PathBuf>,
    /// The folder of the designs to start from, which goes with the app.
    ours: Option<tempfile::TempDir>,
    /// Their pictures as they come, each with its place in [`OURS`].
    coming: Option<Receiver<(usize, Sewn)>>,
    gallery: [Option<egui::TextureHandle>; OURS.len()],
    bigger: bool,
    /// Whether the design is shown in its hoop, to scale, and not as large as the window.
    in_hoop: bool,
    help: bool,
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
            remembered,
            design: None,
            size: None,
            turn: 0,
            sewn: None,
            drawn: None,
            trouble: None,
            work: None,
            saved: None,
            ours: unpack(),
            coming: None,
            gallery: Default::default(),
            bigger: false,
            in_hoop: false,
            help: false,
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
        self.work.is_some() || self.coming.is_some()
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

    /// Sews the designs to start from, one after the other, for `machine`, whose hoop holds them all.
    fn sew_ours(&mut self, ctx: &egui::Context, machine: Machine) {
        let Some(folder) = &self.ours else { return };
        let files: Vec<PathBuf> = OURS.iter().map(|(name, _)| file_of(folder, name)).collect();
        let (programs, ctx) = (self.programs.clone(), ctx.clone());
        let (send, receive) = channel();
        std::thread::spawn(move || {
            for (place, file) in files.iter().enumerate() {
                if let Ok(sewn) = programs.sew(file, &machine, 0, None)
                    && send.send((place, sewn)).is_err()
                {
                    return;
                }
                ctx.request_repaint();
            }
            drop(send);
            ctx.request_repaint();
        });
        self.coming = Some(receive);
    }

    /// Takes the pictures of the gallery that have come.
    fn hang(&mut self, ctx: &egui::Context) {
        while let Some(coming) = &self.coming {
            match coming.try_recv() {
                Ok((place, sewn)) => {
                    if let Some(frame) = self.gallery.get_mut(place) {
                        *frame = Some(texture(ctx, &sewn));
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.coming = None,
            }
        }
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
                let known = machines.iter().find(|machine| Some(&machine.id) == self.remembered.as_ref());
                if let Some(known) = known {
                    self.machine = Some(known.clone());
                    self.view = View::Start;
                }
                let area = |machine: &Machine| machine.hoop.iter().product::<f32>();
                if let Some(widest) = machines.iter().max_by(|a, b| area(a).total_cmp(&area(b))) {
                    self.sew_ours(ctx, widest.clone());
                }
                self.machines = machines;
            }
            Answer::Sewn(Ok(sewn)) => {
                self.drawn = Some(texture(ctx, &sewn));
                self.sewn = Some(*sewn);
            }
            Answer::Machines(Err(trouble)) | Answer::Sewn(Err(trouble)) => self.trouble = Some(trouble),
        }
    }

    /// Chooses `machine`, and sews the design again when one is open.
    fn choose(&mut self, ctx: &egui::Context, machine: Machine) {
        self.machine = Some(machine);
        self.view = View::Start;
        if let Some(design) = self.design.clone() {
            self.open(ctx, design);
        }
    }

    /// Opens `design`: a picture at the size that fills the hoop, and a drawing as large as it is drawn if it fits.
    fn open(&mut self, ctx: &egui::Context, design: PathBuf) {
        self.design = Some(design);
        (self.size, self.turn) = (None, 0);
        self.sew(ctx);
    }

    /// Plans the design again, for the machine and at the size chosen now.
    fn sew(&mut self, ctx: &egui::Context) {
        let (Some(design), Some(machine)) = (self.design.clone(), self.machine.clone()) else { return };
        (self.sewn, self.saved, self.view) = (None, None, View::Look);
        let (programs, size, turn) = (self.programs.clone(), self.size, self.turn);
        self.start(ctx, move || Answer::Sewn(programs.sew(&design, &machine, turn, size).map(Box::new)));
    }

    /// Chooses the first machine.
    pub fn choose_first(&mut self, ctx: &egui::Context) {
        if let Some(first) = self.machines.first().cloned() {
            self.choose(ctx, first);
        }
    }

    /// Opens the file the person names, or our first design when they name none.
    pub fn open_asked(&mut self, ctx: &egui::Context) {
        let ours = self.ours.as_ref().zip(OURS.first()).map(|(folder, (name, _))| file_of(folder, name));
        if let Some(design) = (self.ask.open)().or(ours) {
            self.open(ctx, design);
        }
    }

    /// Shows the design in its hoop.
    pub fn show_in_hoop(&mut self) {
        self.in_hoop = true;
    }

    /// Asks where, and saves the machine file there.
    pub fn save(&mut self) {
        let (Some(sewn), Some(machine)) = (&self.sewn, &self.machine) else { return };
        let Some(chosen) = (self.ask.save)(&format!("{}.{}", self.name(), machine.extension)) else { return };
        // A machine tells its files by the ending, whatever name was typed.
        let ends = chosen.extension().is_some_and(|extension| extension.eq_ignore_ascii_case(&machine.extension));
        let file = if ends { chosen } else { PathBuf::from(format!("{}.{}", chosen.display(), machine.extension)) };
        match std::fs::write(&file, &sewn.file) {
            Ok(()) => (self.saved, self.trouble, self.view) = (Some(file), None, View::Saved),
            Err(error) => {
                let plain = "The file couldn't be saved there. Is the USB stick still in the computer, and is there room on it?";
                self.trouble = Some(Trouble { plain, details: error.to_string() });
            }
        }
    }

    /// The design's name: its file's, without the ending.
    fn name(&self) -> String {
        let stem = self.design.as_ref().and_then(|design| design.file_stem());
        stem.map_or_else(|| "design".to_string(), |stem| stem.to_string_lossy().into_owned())
    }

    /// Goes back to choosing a design.
    fn back(&mut self) {
        // An answer still to come is of a design nobody wants now.
        (self.work, self.trouble, self.design, self.drawn, self.view) = (None, None, None, None, View::Start);
    }
}

/// Drawing the window.
impl App {
    /// Draws the window.
    pub fn show(&mut self, ui: &mut Ui) {
        self.hear(ui.ctx());
        self.hang(ui.ctx());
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
            weave(ui.painter(), ui.max_rect());
            match self.view {
                View::Hoop => self.page(ui, App::hoops),
                View::Start => self.page(ui, App::designs),
                View::Look | View::Saved => self.stage(ui),
            }
        });
        if self.help {
            self.help_window(ui);
        }
    }

    /// A view that fills the window: the app's name, what is always at hand, and `inside`.
    fn page(&mut self, ui: &mut Ui, inside: fn(&mut App, &mut Ui)) {
        egui::Frame::new().inner_margin(egui::Margin::symmetric(44, 28)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(48.0);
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

    /// Which hoop?
    fn hoops(&mut self, ui: &mut Ui) {
        ui.heading("Which hoop will you use?");
        ui.label(quiet("Hold yours next to the screen if you aren't sure. You can change it later."));
        ui.add_space(20.0);
        self.waiting(ui, "Getting ready…");
        self.told(ui);
        let tallest = self.machines.iter().map(|machine| machine.hoop[1]).fold(1.0, f32::max);
        let machines = self.machines.clone();
        // A little under a third, because a third rounded up puts the last hoop out of sight.
        let each = vec2(((ui.available_width() - 24.0 * 2.0) / 3.0).floor() - 1.0, 400.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(24.0, 24.0);
            for machine in machines {
                let (maker, size) = named(&machine);
                let pressed = card(ui, each, &machine.name, |painter, place| {
                    let scale = 230.0 / tallest;
                    let [across, down] = machine.hoop.map(|side| side * scale);
                    hoop(painter, Rect::from_center_size(place.center_top() + vec2(0.0, 160.0), vec2(across, down)));
                    let bottom = place.center_bottom();
                    words(painter, bottom - vec2(0.0, 62.0), Align2::CENTER_CENTER, &capital(&size), 21.0, true, INK);
                    words(painter, bottom - vec2(0.0, 34.0), Align2::CENTER_CENTER, &maker, 17.0, false, QUIET);
                });
                if pressed.clicked() {
                    self.choose(ui.ctx(), machine);
                }
            }
        });
        ui.add_space(20.0);
        ui.label(quiet(
            "Another machine? Most Brother machines read the same files. Pick the hoop closest to yours, and try it on spare cloth first.",
        ));
    }

    /// Which design?
    fn designs(&mut self, ui: &mut Ui) {
        ui.heading("What shall we sew?");
        ui.add_space(16.0);
        let mut design = ui.input(|input| input.raw.dropped_files.first().map(|file| file.path().to_path_buf()));
        let over = ui.input(|input| !input.raw.hovered_files.is_empty());
        let gap = 28.0;
        let half = (ui.available_width() - gap) / 2.0;
        let height = (ui.available_height() - 64.0).clamp(420.0, 620.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, gap);
            let own = card(ui, vec2(half, height), "Open a picture", |painter, place| {
                stitched(painter, place.shrink(16.0), 14.0, Stroke::new(3.0, if over { GOLD } else { BLUE }), 0.0);
                let centre = place.center();
                photo(painter, Rect::from_center_size(centre - vec2(0.0, 92.0), vec2(150.0, 116.0)));
                words(painter, centre + vec2(0.0, 14.0), Align2::CENTER_CENTER, "Use your own picture", 25.0, true, INK);
                words(painter, centre + vec2(0.0, 48.0), Align2::CENTER_CENTER, "A drawing, a logo or a photo", 18.0, false, QUIET);
                let button = Rect::from_center_size(centre + vec2(0.0, 112.0), vec2(230.0, 60.0));
                painter.rect_filled(button, 16.0, BLUE);
                words(painter, button.center(), Align2::CENTER_CENTER, "Open a picture", 21.0, true, Color32::WHITE);
                words(painter, centre + vec2(0.0, 168.0), Align2::CENTER_CENTER, "or drop one here", 17.0, false, QUIET);
            });
            if own.clicked() {
                design = (self.ask.open)();
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(20.0, 20.0);
                let each = vec2((half - 20.0) / 2.0, (height - 20.0) / 2.0);
                egui::Grid::new("ours").spacing(vec2(20.0, 20.0)).show(ui, |ui| {
                    for (place, (name, _)) in OURS.iter().enumerate() {
                        let drawn = self.gallery.get(place).cloned().flatten();
                        let pressed = card(ui, each, name, |painter, place| {
                            let cloth = Rect::from_min_max(place.min, pos2(place.right(), place.bottom() - 48.0));
                            painter.rect_filled(cloth, egui::CornerRadius { nw: 20, ne: 20, sw: 0, se: 0 }, CLOTH);
                            match &drawn {
                                Some(drawn) => picture(painter, cloth.shrink(8.0), drawn, 0),
                                None => {
                                    stitched(painter, Rect::from_center_size(cloth.center(), vec2(90.0, 90.0)), 45.0, Stroke::new(2.0, EDGE), 0.0)
                                }
                            }
                            words(painter, place.center_bottom() - vec2(0.0, 24.0), Align2::CENTER_CENTER, name, 18.0, true, INK);
                        });
                        if pressed.clicked() {
                            design = self.ours.as_ref().map(|folder| file_of(folder, name));
                        }
                        if place % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
            });
        });
        ui.add_space(14.0);
        self.machine_line(ui);
        if let Some(design) = design {
            self.open(ui.ctx(), design);
        }
    }

    /// The machine and hoop, with the way to another.
    fn machine_line(&mut self, ui: &mut Ui) {
        let Some(machine) = &self.machine else { return };
        let (maker, size) = named(machine);
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.spacing_mut().button_padding.x = 10.0;
            ui.label(quiet(format!("{maker}, {size}")).size(17.0));
            if ui.add(link("Change").min_size(vec2(0.0, 44.0))).clicked() {
                self.view = View::Hoop;
            }
        });
    }

    /// The design on its cloth, as large as there is room, or in its hoop.
    fn stage(&mut self, ui: &mut Ui) {
        let whole = ui.max_rect();
        let room = Rect::from_min_max(whole.min + vec2(40.0, 40.0), whole.max - vec2(40.0, 104.0));
        let ready = self.sewn.is_some();
        if let (Some(drawn), Some(machine)) = (&self.drawn, &self.machine) {
            let painter = ui.painter().clone();
            if let (true, Some(sewn)) = (self.in_hoop, &self.sewn) {
                let [across, down] = machine.hoop;
                let inner = room.shrink(18.0);
                let scale = (inner.width() / across).min(inner.height() / down);
                hoop(&painter, Rect::from_center_size(room.center(), vec2(across, down) * scale));
                let size = sewn.size.map(|side| (side + 2.0 * MARGIN) * scale);
                picture(&painter, Rect::from_center_size(room.center(), size.into()), drawn, 0);
            } else {
                picture(&painter, room, drawn, 0);
            }
            let seen = ui.interact(room, ui.scope_id().with("design"), Sense::hover());
            seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, format!("{}, sewn", self.name())));
        }
        if self.work.is_some() {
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
            let bar = Rect::from_center_size(pos2(whole.center().x, whole.bottom() - 56.0), vec2(330.0, 56.0));
            let painter = ui.painter();
            painter.add(crate::look::SHADOW.as_shape(bar, 28));
            painter.rect_filled(bar, 28.0, Color32::WHITE);
            for (name, in_hoop, at) in [("Close up", false, bar.left()), ("In the hoop", true, bar.center().x)] {
                let half = Rect::from_min_size(pos2(at, bar.top()), vec2(165.0, 56.0)).shrink(5.0);
                let chosen = self.in_hoop == in_hoop;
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
                    self.in_hoop = in_hoop;
                }
            }
        }
    }

    /// Beside the design: what it is, its size, its threads, and Save.
    fn look_side(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.add(plain_button("Back").min_size(vec2(90.0, 48.0))).clicked() {
                self.back();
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
            if self.trouble.is_some() && wide(ui, main_button("Open another picture"), 72.0).clicked() {
                self.open_asked(ui.ctx());
            }
            return;
        };
        egui::Panel::bottom("save")
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { top: 16, ..Default::default() }))
            .show(ui, |ui| {
                self.machine_line(ui);
                ui.add_space(4.0);
                if wide(ui, main_button("Save to USB stick"), 72.0).clicked() {
                    self.save();
                }
            });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            self.size_line(ui, &sewn);
            ui.add_space(18.0);
            threads(ui, &sewn);
        });
    }

    /// The design's size with − and +, and Turn.
    fn size_line(&mut self, ui: &mut Ui, sewn: &Sewn) {
        let [width, height] = sewn.size;
        let inches = format!("{:.1} × {:.1} in", width / 25.4, height / 25.4);
        let facts = format!("{width:.0} × {height:.0} mm, {} stitches", with_commas(sewn.stitches));
        let Some(hoop) = self.machine.as_ref().map(|machine| machine.hoop) else { return };
        let (now, largest) = (longer(sewn.size), filling(sewn.size, hoop));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let sign = |text: &str| {
                let text = RichText::new(text).size(28.0).color(BLUE);
                egui::Button::new(text).fill(CLOTH).stroke(Stroke::new(1.5, EDGE)).corner_radius(26).min_size(vec2(56.0, 52.0))
            };
            let smaller = ui.add_enabled(now - STEP >= SMALLEST, sign("−"));
            smaller.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Smaller"));
            ui.add_sized(vec2(ui.available_width() - 80.0, 52.0), egui::Label::new(bold(inches, 21.0)));
            let bigger = ui.add_enabled(now + 1.0 < largest, sign("+"));
            bigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Bigger"));
            if smaller.clicked() {
                self.resize(ui.ctx(), sewn, now - STEP);
            }
            if bigger.clicked() {
                self.resize(ui.ctx(), sewn, (now + STEP).min(largest));
            }
        });
        ui.vertical_centered(|ui| ui.label(quiet(facts)));
        ui.add_space(6.0);
        if wide(ui, plain_button("Turn"), 48.0).clicked() {
            self.turn = (self.turn + 90) % 360;
            self.sew(ui.ctx());
        }
    }

    /// Sews the design, now `sewn`, `wanted` millimetres on its longer side.
    fn resize(&mut self, ctx: &egui::Context, sewn: &Sewn, wanted: f32) {
        // `stitch` is told the size of all of it, whose border grows and shrinks with what is sewn. A picture given no size
        // fills the hoop, border and all.
        let hoop = self.machine.as_ref().map_or(sewn.size, |machine| machine.hoop);
        let whole = sewn.whole.unwrap_or_else(|| filling(sewn.size, hoop));
        self.size = Some(whole * wanted / longer(sewn.size));
        self.sew(ctx);
    }

    /// Beside the design once it is saved: what to do at the machine.
    fn saved_side(&mut self, ui: &mut Ui) {
        let (Some(sewn), Some(machine), Some(saved)) = (self.sewn.clone(), self.machine.clone(), self.saved.clone()) else { return };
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
        egui::Panel::bottom("again")
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin { top: 16, ..Default::default() }))
            .show(ui, |ui| {
                if wide(ui, main_button("Sew something else"), 72.0).clicked() {
                    self.back();
                }
            });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(10.0);
            ui.label(bold("At your machine", 21.0));
            let (_, hoop) = named(&machine);
            let mut steps = vec!["Put the USB stick in the machine.".to_string(), format!("Put on the {hoop} with your cloth in it.")];
            steps.push("Choose the design, thread the first color and press start.".to_string());
            steps.push("The machine stops when it needs the next color.".to_string());
            if !machine.trims && sewn.trims > 0 {
                steps.push("At the end, cut the loose threads between the parts.".to_string());
            }
            for (place, step) in steps.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    let (spot, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
                    ui.painter().circle_filled(spot.center(), 15.0, CLOTH);
                    words(ui.painter(), spot.center(), Align2::CENTER_CENTER, &(place + 1).to_string(), 17.0, true, BLUE);
                    ui.add(egui::Label::new(RichText::new(step).size(18.0)).wrap());
                });
            }
            ui.add_space(14.0);
            threads(ui, &sewn);
        });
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
        egui::Frame::new().fill(Color32::from_rgb(0xfd, 0xf3, 0xd9)).corner_radius(16).inner_margin(18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(trouble.plain).size(19.0));
            ui.collapsing(RichText::new("For someone who helps you").size(17.0), |ui| ui.label(RichText::new(&trouble.details).size(15.0)));
        });
    }

    fn help_window(&mut self, ui: &mut Ui) {
        let text = match self.view {
            View::Hoop => "The hoop is the frame that holds your cloth. Its size is printed on it. Press the picture of yours.",
            View::Start => {
                "Press \"Open a picture\", find your picture and click it twice. Large, clear shapes sew best. To see how it works first, press one of ours."
            }
            View::Look => {
                "This is how your design will look sewn. With − and + you change its size. When you like it, put your USB stick in the computer and press \"Save to USB stick\"."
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

/// `sewn`'s picture, ready to be drawn.
fn texture(ctx: &egui::Context, sewn: &Sewn) -> egui::TextureHandle {
    ctx.load_texture("sewn", egui::ColorImage::from_rgba_unmultiplied(sewn.picture.size, &without_cloth(&sewn.picture.rgba)), SMOOTH)
}

/// The pixels `rgba` without the cloth `stitch` draws on, so that the window's shows round the design.
fn without_cloth(rgba: &[u8]) -> Vec<u8> {
    let cloth = CLOTH.to_array();
    rgba.as_chunks::<4>().0.iter().flat_map(|pixel| if *pixel == cloth { [0; 4] } else { *pixel }).collect()
}

/// A machine's name, and its hoop's: "Brother PE800" and "5 × 7 in hoop".
fn named(machine: &Machine) -> (String, String) {
    let (maker, hoop) = machine.name.split_once(" with its ").unwrap_or((&machine.name, "hoop"));
    (maker.to_string(), hoop.to_string())
}

/// `button` as wide as there is room, its words in the middle.
fn wide(ui: &mut Ui, button: egui::Button<'_>, height: f32) -> egui::Response {
    ui.add_sized(vec2(ui.available_width(), height), button)
}

/// The threads of `sewn`, in the order they sew.
fn threads(ui: &mut Ui, sewn: &Sewn) {
    let count = sewn.threads.len();
    ui.label(bold(if count == 1 { "1 thread".to_string() } else { format!("{count} threads, in this order") }, 21.0));
    ui.add_space(4.0);
    for (place, thread) in sewn.threads.iter().enumerate() {
        ui.horizontal(|ui| {
            let (spot, _) = ui.allocate_exact_size(vec2(30.0, 38.0), Sense::hover());
            spool(ui.painter(), spot, thread.rgb);
            ui.add_space(4.0);
            ui.label(RichText::new(format!("{}. {}", place + 1, capital(&thread.words))).size(19.0));
        });
    }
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

/// The longer of 2 sides.
fn longer(size: [f32; 2]) -> f32 {
    size.into_iter().fold(0.0, f32::max)
}

/// The longer side of a picture with the proportions of `size` that fills `hoop`, but for the half millimetre `stitch` leaves on each side.
fn filling(size: [f32; 2], hoop: [f32; 2]) -> f32 {
    let [width, height] = size.map(|side| side.max(0.1));
    let [across, down] = hoop.map(|side| side - 1.0);
    longer(size) * (across / width).min(down / height)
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
    use crate::stitch::{Picture, Thread};

    fn machine() -> Machine {
        Machine { id: "m".into(), name: "A machine with its 5 × 7 in hoop".into(), hoop: [130.0, 180.0], extension: "pes".into(), trims: false }
    }

    fn sewn() -> Sewn {
        let threads = vec![Thread { rgb: [1, 2, 3], words: "dark blue".into() }];
        Sewn {
            file: vec![7, 8],
            picture: Picture { size: [1, 1], rgba: vec![0; 4] },
            size: [100.0, 50.0],
            whole: None,
            stitches: 12_345,
            trims: 2,
            threads,
        }
    }

    /// The app with a machine to choose, whose programs aren't there and whose files go to `folder`.
    fn app(folder: &Path) -> Harness<'static, App> {
        let (open, save) = (folder.join("My cat.png"), folder.join("My cat"));
        let ask = Ask { open: Box::new(move || Some(open.clone())), save: Box::new(move |_| Some(save.clone())) };
        let programs = Programs { stitch: "no/such/program".into(), vectorcraft: "none".into() };
        let mut app = App::new(&egui::Context::default(), programs, ask, None);
        (app.machines, app.work) = (vec![machine()], None);
        Harness::builder().with_context_setup(dress).with_size(vec2(1180.0, 800.0)).build_ui_state(|ui, app: &mut App| app.show(ui), app)
    }

    /// Presses the button `name`.
    fn press(harness: &mut Harness<'static, App>, name: &str) {
        harness.get_by_label(name).click();
        harness.run_steps(3);
    }

    /// Has `sewn` come as the answer waited for.
    fn answer(harness: &mut Harness<'static, App>, sewn: Sewn) {
        let (send, receive) = channel();
        send.send(Answer::Sewn(Ok(Box::new(sewn)))).unwrap();
        (harness.state_mut().work, harness.state_mut().trouble) = (Some(receive), None);
        harness.run_steps(3);
    }

    #[test]
    fn a_person_picks_a_machine_opens_a_picture_looks_and_saves() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine with its 5 × 7 in hoop");
        press(&mut harness, "Open a picture");
        assert_eq!(harness.state().view, View::Look);
        answer(&mut harness, sewn());
        harness.get_by_label("3.9 × 2.0 in");
        harness.get_by_label("100 × 50 mm, 12,345 stitches");
        harness.get_by_label("1. Dark blue");
        press(&mut harness, "Save to USB stick");
        // The file has the machine's ending, which nobody typed.
        assert_eq!(std::fs::read(folder.path().join("My cat.pes")).unwrap(), [7, 8]);
        harness.get_by_label("Saved");
        harness.get_by_label("Put on the 5 × 7 in hoop with your cloth in it.");
        press(&mut harness, "Sew something else");
        assert_eq!(harness.state().view, View::Start);
    }

    #[test]
    fn a_picture_is_made_smaller_and_larger() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine with its 5 × 7 in hoop");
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

    #[test]
    fn trouble_is_said_in_plain_words_and_back_leads_out_of_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine with its 5 × 7 in hoop");
        press(&mut harness, "Open a picture");
        // The program isn't there, so its thread answers with trouble.
        for _ in 0..200 {
            if !harness.state().is_working() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            harness.run_steps(1);
        }
        harness.run_steps(2);
        harness.get_by_label_contains("couldn't open this one");
        assert!(harness.query_by_label("Save to USB stick").is_none());
        harness.state_mut().design = None;
        press(&mut harness, "Open another picture");
        assert!(harness.state().view == View::Look && harness.state().design.is_some(), "the next one is opened");
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Start && harness.state().trouble.is_none());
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
        press(&mut harness, "A machine with its 5 × 7 in hoop");
        press(&mut harness, "Daisy");
        let design = harness.state().design.clone().unwrap();
        assert!(design.ends_with("Daisy.svg") && std::fs::read_to_string(design).unwrap().contains("<svg"));
        answer(&mut harness, sewn());
        harness.get_by_label("Daisy, sewn");
        answer(&mut harness, Sewn { size: [50.0, 50.0], whole: Some(50.0), ..sewn() });
        press(&mut harness, "Smaller");
        assert_eq!(harness.state().size, Some(40.0), "a drawing changes its size as a picture does");
        answer(&mut harness, Sewn { size: [40.0, 40.0], whole: Some(40.0), ..sewn() });
        for turn in [90, 180, 270, 0] {
            press(&mut harness, "Turn");
            assert_eq!((harness.state().turn, harness.state().size), (turn, Some(40.0)));
            answer(&mut harness, sewn());
        }
        press(&mut harness, "In the hoop");
        assert!(harness.state().in_hoop);
    }

    #[test]
    fn the_cloth_round_a_design_is_left_out_of_its_picture() {
        assert_eq!(without_cloth(&[CLOTH.to_array(), [9, 9, 9, 255]].concat()), [0, 0, 0, 0, 9, 9, 9, 255]);
    }

    #[test]
    fn every_hoop_is_in_the_first_row_with_bigger_words_too() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let names = ["One", "Two", "Three"];
        harness.state_mut().machines = names.map(|name| Machine { name: name.into(), ..machine() }).to_vec();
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
