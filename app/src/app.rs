//! The window: 4 steps, one on the screen at a time. Pick the machine, open a picture, look at it sewn, save it.
//!
//! **Who it is for.** People who sew and don't like computers. So the words are plain and large, each step asks for one thing, every
//! button is big enough to hit, nothing is hidden in a menu, Back always works, and nothing they do can lose a file of theirs.
//!
//! **Why the work runs beside the window.** Tracing a photo takes up to a minute. [`App::start`] gives it to a thread, and the window
//! says what is going on until the answer comes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, Stroke, TextStyle, Ui, vec2};

use crate::stitch::{self, Machine, Programs, Sewn, Trouble};

/// The design to try the app with: the patch that is StitchCraft's icon.
const SAMPLE: &[u8] = include_bytes!("../../apps/stitchcraft-cli/extension/icon.svg");
/// The steps' names.
const STEPS: [&str; 4] = ["Machine", "Picture", "Look", "Save"];
/// The window's colours.
const DEEP: Color32 = Color32::from_rgb(0x16, 0x3b, 0x4d);
const GOLD: Color32 = Color32::from_rgb(0xe6, 0xad, 0x49);
const INK: Color32 = Color32::from_rgb(0x10, 0x24, 0x2d);
const SOFT: Color32 = Color32::from_rgb(0xe7, 0xf0, 0xf0);
const LINE: Color32 = Color32::from_rgb(0x5f, 0x7d, 0x88);
/// Stitches drawn small stay even, and don't make rings and waves.
const SMOOTH: egui::TextureOptions = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
/// How much larger everything is with "Bigger words".
const BIGGER: f32 = 1.25;
/// The cloth round a design in `stitch`'s picture, in millimetres on each side.
const MARGIN: f32 = 2.0;
/// The smallest a picture is made, on its longer side, in millimetres.
const SMALLEST: f32 = 30.0;
/// How much each press of Smaller or Bigger changes the longer side, in millimetres.
const STEP: f32 = 10.0;
/// Where macOS, Windows and Linux keep a font with wide, sturdy letters, plain and bold. The app has none of its own, and without these it
/// uses egui's, whose strokes are thin.
const FONTS: [[&str; 2]; 3] = [
    ["/System/Library/Fonts/Supplemental/Verdana.ttf", "/System/Library/Fonts/Supplemental/Verdana Bold.ttf"],
    ["C:\\Windows\\Fonts\\verdana.ttf", "C:\\Windows\\Fonts\\verdanab.ttf"],
    ["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"],
];
/// The family of the bold letters.
const BOLD: &str = "bold";

/// Where the person is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Which machine?
    Machine,
    /// Which picture?
    Picture,
    /// How it sews.
    Look,
    /// The file for the machine.
    Save,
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
    step: Step,
    machines: Vec<Machine>,
    machine: Option<Machine>,
    /// The machine chosen another day, by its profile's id.
    remembered: Option<String>,
    design: Option<PathBuf>,
    /// The longer side asked for, of the whole picture with its empty border, in millimetres, or as large as the hoop holds.
    size: Option<f32>,
    /// The sizes before, for Undo.
    before: Vec<Option<f32>>,
    /// The longer side of the design at its largest, and of the whole picture then.
    largest: [f32; 2],
    sewn: Option<Sewn>,
    drawn: Option<egui::TextureHandle>,
    trouble: Option<Trouble>,
    work: Option<Receiver<Answer>>,
    saved: Option<PathBuf>,
    /// The folder of the sample, which goes with the app.
    sample: Option<tempfile::TempDir>,
    bigger: bool,
    /// Whether the design is shown large, without its hoop.
    close: bool,
    help: bool,
}

impl App {
    /// The app with `programs`, asking for files with `ask`, for whom `remembered` was the machine.
    pub fn new(ctx: &egui::Context, programs: Programs, ask: Ask, remembered: Option<String>) -> App {
        dress(ctx);
        let mut app = App {
            programs,
            ask,
            step: Step::Machine,
            machines: Vec::new(),
            machine: None,
            remembered,
            design: None,
            size: None,
            before: Vec::new(),
            largest: [0.0; 2],
            sewn: None,
            drawn: None,
            trouble: None,
            work: None,
            saved: None,
            sample: None,
            bigger: false,
            close: false,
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

    /// Where the person is.
    pub fn step(&self) -> Step {
        self.step
    }

    /// Whether an answer is still to come.
    pub fn is_working(&self) -> bool {
        self.work.is_some()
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
                    self.step = Step::Picture;
                }
                self.machines = machines;
            }
            Answer::Sewn(Ok(sewn)) => {
                let image = egui::ColorImage::from_rgba_unmultiplied(sewn.picture.size, &sewn.picture.rgba);
                self.drawn = Some(ctx.load_texture("sewn", image, SMOOTH));
                if let (None, Some(machine)) = (self.size, &self.machine) {
                    self.largest = [longer(sewn.size), filling(sewn.size, machine.hoop)];
                }
                self.sewn = Some(*sewn);
            }
            Answer::Machines(Err(trouble)) | Answer::Sewn(Err(trouble)) => self.trouble = Some(trouble),
        }
    }

    /// Opens `design`, and shows it at the size that fills the hoop.
    fn open(&mut self, ctx: &egui::Context, design: PathBuf) {
        self.design = Some(design);
        (self.size, self.largest) = (None, [0.0; 2]);
        self.before.clear();
        self.sew(ctx);
    }

    /// Plans the design again, for the machine and at the size chosen now.
    fn sew(&mut self, ctx: &egui::Context) {
        let (Some(design), Some(machine)) = (self.design.clone(), self.machine.clone()) else { return };
        (self.sewn, self.drawn, self.saved, self.step) = (None, None, None, Step::Look);
        let (programs, size) = (self.programs.clone(), self.size);
        self.start(ctx, move || Answer::Sewn(programs.sew(&design, &machine, size).map(Box::new)));
    }

    /// The sample as a file, which `stitch` can read.
    fn sample(&mut self) -> Option<PathBuf> {
        let folder = tempfile::tempdir().ok()?;
        let file = folder.path().join("Heart patch.svg");
        std::fs::write(&file, SAMPLE).ok()?;
        self.sample = Some(folder);
        Some(file)
    }

    /// Chooses the first machine.
    pub fn choose_first(&mut self) {
        self.machine = self.machines.first().cloned();
        self.step = Step::Picture;
    }

    /// Opens the file the person names, or the sample when they name none.
    pub fn open_asked(&mut self, ctx: &egui::Context) {
        if let Some(design) = (self.ask.open)().or_else(|| self.sample()) {
            self.open(ctx, design);
        }
    }

    /// Goes from the look to saving.
    pub fn go_to_save(&mut self) {
        self.step = Step::Save;
    }

    /// Asks where, and saves the machine file there.
    pub fn save(&mut self) {
        let (Some(sewn), Some(machine), Some(design)) = (&self.sewn, &self.machine, &self.design) else { return };
        let stem = design.file_stem().map_or_else(|| "design".into(), |stem| stem.to_string_lossy());
        let Some(chosen) = (self.ask.save)(&format!("{stem}.{}", machine.extension)) else { return };
        // A machine tells its files by the ending, whatever name was typed.
        let ends = chosen.extension().is_some_and(|extension| extension.eq_ignore_ascii_case(&machine.extension));
        let file = if ends { chosen } else { PathBuf::from(format!("{}.{}", chosen.display(), machine.extension)) };
        match std::fs::write(&file, &sewn.file) {
            Ok(()) => (self.saved, self.trouble) = (Some(file), None),
            Err(error) => {
                let plain = "The file couldn't be saved there. Is the USB stick still in the computer, and is there room on it?";
                self.trouble = Some(Trouble { plain, details: error.to_string() });
            }
        }
    }

    /// Goes one step back.
    fn back(&mut self) {
        self.trouble = None;
        self.step = match self.step {
            Step::Machine | Step::Picture => Step::Machine,
            Step::Look => {
                // An answer still to come is of a design nobody wants now.
                self.work = None;
                Step::Picture
            }
            Step::Save => Step::Look,
        };
    }

    /// Draws the window.
    pub fn show(&mut self, ui: &mut Ui) {
        self.hear(ui.ctx());
        ui.ctx().set_zoom_factor(if self.bigger { BIGGER } else { 1.0 });
        egui::Panel::top("steps").frame(egui::Frame::new().fill(DEEP).inner_margin(16)).show(ui, |ui| self.top(ui));
        egui::Panel::bottom("back and next").frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(16)).show(ui, |ui| self.bottom(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(24)).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match self.step {
                Step::Machine => self.machine_step(ui),
                Step::Picture => self.picture_step(ui),
                Step::Look => self.look_step(ui),
                Step::Save => self.save_step(ui),
            });
        });
        if self.help {
            self.help_window(ui);
        }
    }

    fn top(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(bold("StitchCraft", 26.0).color(Color32::WHITE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let quiet = |text: &str| egui::Button::new(RichText::new(text).color(DEEP).size(18.0)).fill(SOFT).min_size(vec2(110.0, 48.0));
                if ui.add(quiet("Help")).clicked() {
                    self.help = true;
                }
                if ui.add(quiet(if self.bigger { "Smaller words" } else { "Bigger words" })).clicked() {
                    self.bigger = !self.bigger;
                }
            });
        });
        ui.add_space(8.0);
        ui.columns(STEPS.len(), |columns| {
            for (place, (ui, name)) in columns.iter_mut().zip(STEPS).enumerate() {
                let here = self.step as usize;
                let color = if place == here {
                    GOLD
                } else if place < here {
                    Color32::WHITE
                } else {
                    LINE
                };
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
                ui.painter().rect_filled(bar, 4.0, color);
                let text = RichText::new(format!("{}. {name}", place + 1)).size(17.0);
                ui.label(if place == here { text.color(Color32::WHITE).family(egui::FontFamily::Name(BOLD.into())) } else { text.color(SOFT) });
            }
        });
    }

    fn bottom(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if self.step != Step::Machine && ui.add(plain_button("Back").min_size(vec2(180.0, 64.0))).clicked() {
                self.back();
            }
            let ready = match self.step {
                Step::Machine => self.machine.is_some(),
                Step::Look => self.sewn.is_some(),
                Step::Picture | Step::Save => return,
            };
            if ui.add_enabled(ready, main_button("Next").min_size(vec2(ui.available_width(), 64.0))).clicked() {
                self.step = if self.step == Step::Machine { Step::Picture } else { Step::Save };
            }
        });
    }

    fn machine_step(&mut self, ui: &mut Ui) {
        ui.heading("Which embroidery machine do you have?");
        ui.label("Press the one with the hoop you will use. We remember it for next time.");
        ui.add_space(12.0);
        self.waiting(ui, "Getting ready…");
        for machine in self.machines.clone() {
            let chosen = self.machine.as_ref() == Some(&machine);
            if ui.add(choice(&machine.name, chosen)).clicked() {
                self.machine = Some(machine);
                self.step = Step::Picture;
            }
            ui.add_space(8.0);
        }
        note(
            ui,
            "Is your machine not here? We add a machine once somebody has sewn on it. Other Brother machines read the same files, so the closest hoop may work. Try it on spare cloth first.",
        );
    }

    fn picture_step(&mut self, ui: &mut Ui) {
        ui.heading("What would you like to sew?");
        ui.label("A picture with large, clear shapes sews best.");
        ui.add_space(12.0);
        let dropped = ui.input(|input| input.raw.dropped_files.first().map(|file| file.path().to_path_buf()));
        let mut design = dropped;
        if ui.add(main_button("Open a picture").min_size(vec2(ui.available_width(), 96.0))).clicked() {
            design = (self.ask.open)();
        }
        ui.add_space(12.0);
        if ui.add(plain_button("Try our heart patch").min_size(vec2(ui.available_width(), 72.0))).clicked() {
            design = self.sample();
        }
        ui.add_space(12.0);
        note(ui, "You can also drag a picture from a folder and let go of it here. Your own picture is never changed.");
        if let Some(design) = design {
            self.open(ui.ctx(), design);
        }
    }

    fn look_step(&mut self, ui: &mut Ui) {
        ui.heading(if self.sewn.is_some() { "Here is how it will sew" } else { "Your picture" });
        ui.add_space(8.0);
        self.waiting(ui, "Working out the stitches. This can take a minute.");
        self.told(ui);
        let (Some(sewn), Some(machine), Some(drawn)) = (self.sewn.clone(), self.machine.clone(), self.drawn.clone()) else { return };
        let picture = self.design.as_deref().is_some_and(stitch::is_picture);
        ui.horizontal_top(|ui| {
            let height = ui.ctx().content_rect().height() - 400.0;
            hoop(ui, &machine, &sewn, &drawn, height.max(260.0), self.close);
            ui.add_space(24.0);
            ui.vertical(|ui| {
                let [width, height] = sewn.size;
                ui.label(bold(format!("{:.1} × {:.1} inches", width / 25.4, height / 25.4), 25.0));
                ui.label(format!("{width:.0} × {height:.0} mm"));
                let threads = different(&sewn).len();
                ui.label(format!("{threads} thread {}", if threads == 1 { "color" } else { "colors" }));
                ui.label(format!("{} stitches", with_commas(sewn.stitches)));
                ui.add_space(12.0);
                let wide = vec2(352.0, 64.0);
                if ui.add(plain_button(if self.close { "See it in the hoop" } else { "Look closer" }).min_size(wide)).clicked() {
                    self.close = !self.close;
                }
                if !picture {
                    ui.label("This drawing sews at the size it was drawn.");
                    return;
                }
                let now = longer(sewn.size);
                let side = vec2(170.0, 64.0);
                ui.horizontal(|ui| {
                    if ui.add_enabled(now - STEP >= SMALLEST, plain_button("Smaller").min_size(side)).clicked() {
                        self.resize(ui.ctx(), now, now - STEP);
                    }
                    if ui.add_enabled(now + 1.0 < self.largest[0], plain_button("Bigger").min_size(side)).clicked() {
                        self.resize(ui.ctx(), now, now + STEP);
                    }
                });
                if ui.add_enabled(!self.before.is_empty(), plain_button("Undo").min_size(side)).clicked() {
                    self.size = self.before.pop().flatten();
                    self.sew(ui.ctx());
                }
            });
        });
    }

    /// Sews the design `wanted` millimetres on its longer side where it is `now`, and keeps the size it had for Undo.
    fn resize(&mut self, ctx: &egui::Context, now: f32, wanted: f32) {
        self.before.push(self.size);
        // `stitch` is told the size of the whole picture, whose empty border grows and shrinks with the design.
        let [largest, whole] = self.largest;
        self.size = (wanted < largest).then(|| self.size.unwrap_or(whole) * wanted / now);
        self.sew(ctx);
    }

    fn save_step(&mut self, ui: &mut Ui) {
        let (Some(sewn), Some(machine)) = (self.sewn.clone(), self.machine.clone()) else { return };
        if let Some(saved) = self.saved.clone() {
            ui.heading("It is saved");
            egui::Frame::new().fill(GOLD).corner_radius(14).inner_margin(16).show(ui, |ui| {
                ui.set_width(ui.available_width());
                let name = saved.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                ui.label(bold(name, 23.0));
                ui.label(RichText::new(format!("in {}", saved.parent().unwrap_or(Path::new("")).display())).color(INK));
            });
            ui.add_space(12.0);
            ui.label(bold("Now, at your machine", 23.0));
            let mut steps = vec!["Take the USB stick out of the computer and put it in your machine.".to_string()];
            steps.push(format!("Put on this hoop: {}.", hoop_words(&machine)));
            steps.push("Open the design on the machine's screen and thread the first color below.".to_string());
            steps.push("Lower the foot and press start. The machine stops when it needs the next color.".to_string());
            if !machine.trims && sewn.trims > 0 {
                steps.push("When it is done, cut the loose threads between the parts with small scissors.".to_string());
            }
            for (place, step) in steps.iter().enumerate() {
                ui.label(format!("{}. {step}", place + 1));
            }
            ui.add_space(8.0);
            if ui.add(main_button("Sew something else").min_size(vec2(ui.available_width(), 64.0))).clicked() {
                self.step = Step::Picture;
            }
        } else {
            ui.heading("Put your USB stick in the computer");
            ui.label("Then press the big button and choose the stick.");
            ui.add_space(8.0);
            if ui.add(main_button("Save to my USB stick").min_size(vec2(ui.available_width(), 96.0))).clicked() {
                self.save();
            }
            self.told(ui);
        }
        ui.add_space(16.0);
        ui.label(bold("Your threads, in the order they sew", 23.0));
        for (place, thread) in sewn.threads.iter().enumerate() {
            ui.horizontal(|ui| {
                let (spot, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
                let [red, green, blue] = thread.rgb;
                ui.painter().circle(spot.center(), 20.0, Color32::from_rgb(red, green, blue), Stroke::new(2.0, LINE));
                ui.label(format!("{}. {}", place + 1, thread.words));
            });
        }
    }

    /// Says what is going on while an answer is still to come.
    fn waiting(&self, ui: &mut Ui, words: &str) {
        if self.work.is_some() {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(40.0).color(DEEP));
                ui.label(RichText::new(words).size(21.0));
            });
        }
    }

    /// Says what went wrong, if something did.
    fn told(&self, ui: &mut Ui) {
        let Some(trouble) = &self.trouble else { return };
        egui::Frame::new().fill(SOFT).stroke(Stroke::new(3.0, GOLD)).corner_radius(14).inner_margin(16).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(trouble.plain).size(21.0));
            ui.collapsing("Show this to someone who helps you", |ui| ui.label(RichText::new(&trouble.details).size(16.0)));
        });
    }

    fn help_window(&mut self, ui: &mut Ui) {
        let words = match self.step {
            Step::Machine => {
                "Look at the front of your machine. The maker's name is in large letters, and the model is near it, such as PE800. Then pick the hoop you will put on. Its size is printed on it."
            }
            Step::Picture => {
                "Press \"Open a picture\", find your picture and click it twice. If you only want to see how this works, press \"Try our heart patch\"."
            }
            Step::Look => {
                "This is your design in its hoop, the way it will look sewn. Press Next if you like it. Press Back to choose another picture."
            }
            Step::Save => "Push the USB stick into the computer first. Press the big button, click the stick's name in the list, then press Save.",
        };
        let mut close = false;
        egui::Modal::new(egui::Id::unique("help")).show(ui.ctx(), |ui| {
            ui.set_width(520.0);
            ui.heading("Help");
            ui.label(words);
            ui.add_space(12.0);
            close = ui.add(main_button("Close").min_size(vec2(ui.available_width(), 64.0))).clicked();
        });
        self.help = !close && !ui.input(|input| input.key_pressed(egui::Key::Escape));
    }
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

/// The colours of `sewn`, each once.
fn different(sewn: &Sewn) -> std::collections::BTreeSet<[u8; 3]> {
    sewn.threads.iter().map(|thread| thread.rgb).collect()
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

/// The hoop's size in words.
fn hoop_words(machine: &Machine) -> String {
    let [width, height] = machine.hoop;
    format!("{:.0} × {:.0} inches ({width:.0} × {height:.0} mm)", width / 25.4, height / 25.4)
}

/// Draws the design in its hoop, to scale, at most `height` tall, or `close`, as large as the hoop was.
fn hoop(ui: &mut Ui, machine: &Machine, sewn: &Sewn, drawn: &egui::TextureHandle, height: f32, close: bool) {
    const FRAME: f32 = 14.0;
    let [across, down] = machine.hoop;
    let scale = ((height - 2.0 * FRAME) / down).min((ui.available_width() * 0.5 - 2.0 * FRAME) / across);
    let field = vec2(across, down) * scale;
    let (outside, response) = ui.allocate_exact_size(field + vec2(2.0 * FRAME, 2.0 * FRAME), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "Your design in the hoop"));
    ui.painter().rect_filled(outside, 26.0, Color32::from_rgb(0xb9, 0xc4, 0xc8));
    // The cloth of `stitch`'s picture.
    ui.painter().rect_filled(outside.shrink(FRAME), 14.0, Color32::from_rgb(244, 239, 230));
    let [width, height] = sewn.size.map(|side| side + 2.0 * MARGIN);
    let scale = if close { (field.x / width).min(field.y / height) } else { scale };
    let (width, height) = (width * scale, height * scale);
    let place = Rect::from_center_size(outside.center(), vec2(width, height));
    ui.painter().with_clip_rect(outside.shrink(FRAME)).image(
        drawn.id(),
        place,
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// Words in bold letters, dark.
fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).color(INK).family(egui::FontFamily::Name(BOLD.into()))
}

fn main_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE).size(23.0)).fill(DEEP).corner_radius(14)
}

fn plain_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(INK).size(21.0)).fill(Color32::WHITE).stroke(Stroke::new(3.0, LINE)).corner_radius(14)
}

/// A button as wide as the window for one of several things.
fn choice(text: &str, chosen: bool) -> impl egui::Widget + '_ {
    move |ui: &mut Ui| {
        let button = if chosen { main_button(text) } else { plain_button(text) };
        ui.add(button.min_size(vec2(ui.available_width(), 72.0)))
    }
}

/// Words in a soft box.
fn note(ui: &mut Ui, text: &str) {
    egui::Frame::new().fill(SOFT).corner_radius(14).inner_margin(16).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(text);
    });
}

/// Large words, dark on white, whatever the computer's own colours are.
fn dress(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut fonts = egui::FontDefinitions::default();
    let usual = fonts.families.get(&egui::FontFamily::Proportional).cloned().unwrap_or_default();
    let found = FONTS.iter().find_map(|[plain, bold]| Some([std::fs::read(plain).ok()?, std::fs::read(bold).ok()?]));
    for (place, family) in [egui::FontFamily::Proportional, egui::FontFamily::Name(BOLD.into())].into_iter().enumerate() {
        let mut names = usual.clone();
        if let Some(letters) = found.as_ref().and_then(|found| found.get(place)) {
            let name = format!("sturdy {place}");
            fonts.font_data.insert(name.clone(), std::sync::Arc::new(egui::FontData::from_owned(letters.clone())));
            names.insert(0, name);
        }
        fonts.families.insert(family, names);
    }
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|style| {
        for (text, size) in [(TextStyle::Body, 20.0), (TextStyle::Button, 21.0), (TextStyle::Heading, 30.0), (TextStyle::Small, 16.0)] {
            let bold = matches!(text, TextStyle::Heading | TextStyle::Button);
            let family = if bold { egui::FontFamily::Name(BOLD.into()) } else { egui::FontFamily::Proportional };
            style.text_styles.insert(text, FontId::new(size, family));
        }
        style.visuals.override_text_color = Some(INK);
        style.spacing.item_spacing = vec2(12.0, 8.0);
        style.spacing.button_padding = vec2(18.0, 10.0);
        // The ring round the button the keyboard is on.
        style.visuals.widgets.hovered.bg_stroke = Stroke::new(4.0, GOLD);
        style.visuals.widgets.active.bg_stroke = Stroke::new(4.0, GOLD);
        style.visuals.selection.stroke = Stroke::new(4.0, GOLD);
        for widget in [&mut style.visuals.widgets.inactive, &mut style.visuals.widgets.hovered, &mut style.visuals.widgets.active] {
            widget.corner_radius = CornerRadius::same(14);
        }
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    use super::*;
    use crate::stitch::{Picture, Thread};

    fn machine() -> Machine {
        Machine { id: "m".into(), name: "A machine".into(), hoop: [130.0, 180.0], extension: "pes".into(), trims: false }
    }

    fn sewn() -> Sewn {
        let threads = vec![Thread { rgb: [1, 2, 3], words: "dark blue".into() }];
        Sewn { file: vec![7, 8], picture: Picture { size: [1, 1], rgba: vec![0; 4] }, size: [100.0, 50.0], stitches: 12_345, trims: 2, threads }
    }

    /// The app with a machine to choose, whose programs aren't there and whose files go to `folder`.
    fn app(folder: &Path) -> Harness<'static, App> {
        let (open, save) = (folder.join("My cat.png"), folder.join("My cat"));
        let ask = Ask { open: Box::new(move || Some(open.clone())), save: Box::new(move |_| Some(save.clone())) };
        let programs = Programs { stitch: "no/such/program".into(), vectorcraft: "none".into() };
        let mut app = App::new(&egui::Context::default(), programs, ask, None);
        (app.machines, app.work) = (vec![machine()], None);
        Harness::builder().with_context_setup(dress).with_size(vec2(1000.0, 860.0)).build_ui_state(|ui, app: &mut App| app.show(ui), app)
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
        assert!(harness.get_by_label("Next").accesskit_node().is_disabled(), "no machine is chosen yet");
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        assert_eq!(harness.state().step, Step::Look);
        answer(&mut harness, sewn());
        harness.get_by_label("3.9 × 2.0 inches");
        harness.get_by_label("12,345 stitches");
        press(&mut harness, "Next");
        harness.get_by_label("1. dark blue");
        press(&mut harness, "Save to my USB stick");
        // The file has the machine's ending, which nobody typed.
        assert_eq!(std::fs::read(folder.path().join("My cat.pes")).unwrap(), [7, 8]);
        harness.get_by_label("It is saved");
        press(&mut harness, "Sew something else");
        assert_eq!(harness.state().step, Step::Picture);
    }

    #[test]
    fn a_size_is_changed_and_taken_back() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        // The design is 100 mm wide in a picture that fills the hoop's 129 mm.
        assert_eq!(harness.state().largest, [100.0, 129.0]);
        assert!(harness.get_by_label("Bigger").accesskit_node().is_disabled());
        press(&mut harness, "Smaller");
        assert!((harness.state().size.unwrap() - 116.1).abs() < 0.01);
        answer(&mut harness, Sewn { size: [90.0, 45.0], ..sewn() });
        press(&mut harness, "Bigger");
        assert_eq!(harness.state().size, None, "as large as it goes again");
        answer(&mut harness, sewn());
        press(&mut harness, "Undo");
        assert!((harness.state().size.unwrap() - 116.1).abs() < 0.01);
    }

    #[test]
    fn trouble_is_said_in_plain_words_and_back_leads_out_of_it() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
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
        assert!(harness.get_by_label("Next").accesskit_node().is_disabled());
        press(&mut harness, "Back");
        assert!(harness.state().step == Step::Picture && harness.state().trouble.is_none());
    }

    #[test]
    fn help_opens_and_closes() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "Help");
        harness.get_by_label_contains("Look at the front of your machine");
        press(&mut harness, "Close");
        assert!(!harness.state().help);
    }
}
