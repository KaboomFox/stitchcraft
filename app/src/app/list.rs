//! The design that is open for a whole list of names: a person types them under each other, sees all of them sewn, and saves them at once.
//!
//! **Why after one is made.** A person thinks of one name first, and how it looks is chosen on that one. The list asks for nothing but
//! the other names ([`crate::each`]).
//!
//! **In several sizes.** A picture or a drawing goes the same way: the sizes are buttons in place of the names. Each is planned anew, since
//! stitches that suit a cap lie too far apart on a bag.
//!
//! **Nothing is replaced.** One press writes many files, and the system asks about none of them. So a file that is on the stick already stays,
//! and the new one gets a number.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align, Layout, RichText, Ui, vec2};

use super::{App, Design, View, bold, limits, main_button, note, plain_button, quiet, texture, wide};
use crate::each::{Each, InSizes, Like, about};
use crate::look::{BLUE, picture};
use crate::stitch::{Kind, Sewn, Trouble, after, as_asked, kind};

/// How long after the last key the names are sewn, in seconds.
const PAUSE: f64 = 0.8;
/// How much may be typed: some hundred names.
const LONGEST: usize = 4000;

/// The sizes to choose from, in inches. Those the hoop doesn't hold aren't shown.
const SIZES: [f32; 12] = [1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0];

/// The page's own state.
#[derive(Default)]
pub struct List {
    /// The names, one on each line.
    text: String,
    /// Or the sizes in their place, each with whether it is wanted.
    sizes: Option<Vec<(f32, bool)>>,
    /// When they last changed, until they are sewn again.
    changed: Option<f64>,
    coming: Option<Receiver<Result<Each, Trouble>>>,
    /// They as they sew, and their picture.
    each: Option<(Each, egui::TextureHandle)>,
    trouble: Option<Trouble>,
    /// How many files were saved, and where.
    saved: Option<(usize, PathBuf)>,
    focus: bool,
}

impl List {
    /// The names typed.
    fn names(&self) -> Vec<String> {
        self.text.lines().map(str::trim).filter(|name| !name.is_empty()).map(str::to_string).collect()
    }

    /// The sizes that are wanted, in inches.
    fn wanted(&self) -> Vec<f32> {
        self.sizes.iter().flatten().filter(|(_, wanted)| *wanted).map(|(inches, _)| *inches).collect()
    }

    /// Whether it is of sizes, and not of names.
    pub(super) fn is_of_sizes(&self) -> bool {
        self.sizes.is_some()
    }

    /// Whether something is still to come.
    pub(super) fn is_working(&self) -> bool {
        self.coming.is_some() || self.changed.is_some()
    }
}

/// `names` as people say them: "Anna", "Anna and Bo", "Anna, Bo and Zoë".
fn said(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The files of `each`, one for each of `sizes`, in inches, called after the design's `name` and its size.
fn named_by_size(mut each: Each, name: &str, sizes: &[f32]) -> Each {
    for ((file, _), inches) in each.files.iter_mut().zip(sizes) {
        let extension = file.rsplit_once('.').map_or("", |(_, extension)| extension);
        *file = format!("{name} {inches} in.{extension}");
    }
    each
}

/// `files`: "1 file", "12 files".
fn counted(files: usize) -> String {
    if files == 1 { "1 file".to_string() } else { format!("{files} files") }
}

/// Writes `files` to `folder`, each under its name, or with a number where there is a file of that name. Gives those written, or why one couldn't be.
fn write_new(folder: &Path, files: &[(String, Vec<u8>)]) -> std::io::Result<usize> {
    for (name, bytes) in files {
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let numbered = (2..).map(|number| format!("{stem} {number}.{extension}"));
        let free = std::iter::once(name.clone()).chain(numbered).map(|name| folder.join(name)).find(|path| !path.exists());
        std::fs::write(free.unwrap_or_else(|| folder.join(name)), bytes)?;
    }
    Ok(files.len())
}

impl App {
    /// What every name of a list is like: the words that are open, or the name beside the picture that is.
    fn like(&self) -> Option<Like> {
        if self.together.is_some() {
            return self.like_the_name_beside();
        }
        let (Some(Design::Words(_, face)), Some(sewn)) = (&self.design, &self.sewn) else { return None };
        // Each thread of the letters by its colour. A border's follows them.
        Some(Like {
            face: *face,
            height: sewn.letters.map(|letters| letters.height),
            threads: self.threads_changed(sewn),
            turn: sewn.turn,
            border: self.border,
            line: self.line,
            cloth: None,
            beside: None,
        })
    }

    /// The threads of `sewn` that others sew in place of, each by its colour, as `--thread` takes them.
    fn threads_changed(&self, sewn: &Sewn) -> Vec<String> {
        let changed = sewn.planned.threads.iter().map(|thread| thread.rgb).filter(|rgb| self.changes.iter().any(|change| change.from == *rgb));
        changed.map(|rgb| format!("{}={}", as_asked((rgb, None)), as_asked(after(rgb, &self.changes)))).collect()
    }

    /// The design that is open, to be made in several sizes: a picture or a drawing without a name. The stitches of one that a person
    /// bought allow no other size.
    fn to_be_sized(&self) -> Option<InSizes> {
        let (Some(Design::File(design)), Some(sewn), None) = (&self.design, &self.sewn, &self.together) else { return None };
        matches!(kind(design), Kind::Picture | Kind::Drawing).then(|| InSizes {
            design: design.clone(),
            threads: self.threads_changed(sewn),
            turn: sewn.turn,
            border: self.border,
            line: self.line,
            cloth: sewn.cloth.clone(),
        })
    }

    /// Goes to choosing sizes.
    pub fn start_sizes(&mut self) {
        let (Some(sewn), Some(machine)) = (&self.sewn, &self.machine) else { return };
        let [smallest, largest] = limits(sewn, machine.hoop);
        let sizes = SIZES.into_iter().filter(|inches| (smallest..=largest).contains(&(inches * 25.4)));
        self.list = List { sizes: Some(sizes.map(|inches| (inches, false)).collect()), ..List::default() };
        self.view = View::List;
    }

    /// Chooses the sizes `wanted`, as a person would.
    pub fn choose_sizes(&mut self, ctx: &egui::Context, wanted: &[f32]) {
        for (inches, is_wanted) in self.list.sizes.iter_mut().flatten() {
            *is_wanted = wanted.contains(inches);
        }
        self.sew_list(ctx);
    }

    /// Goes to typing the names, with the one that is open first.
    pub fn start_list(&mut self, ctx: &egui::Context) {
        let first = match (&self.design, self.name_beside()) {
            (_, Some(name)) => name.replace('\n', " "),
            (Some(Design::Words(words, _)), None) => words.replace('\n', " "),
            _ => return,
        };
        self.list = List { text: format!("{first}\n"), focus: true, ..List::default() };
        self.view = View::List;
        self.sew_list(ctx);
    }

    /// Types `names`, as a person would.
    pub fn write_list(&mut self, ctx: &egui::Context, names: &str) {
        self.list.text = names.to_string();
        self.sew_list(ctx);
    }

    /// Sews the names typed.
    fn sew_list(&mut self, ctx: &egui::Context) {
        (self.list.changed, self.list.trouble, self.list.saved) = (None, None, None);
        let (names, sizes, design) = (self.list.names(), self.list.wanted(), self.name());
        let (like, of) = if self.list.is_of_sizes() { (None, self.to_be_sized()) } else { (self.like(), None) };
        let (false, Some(machine)) = (names.is_empty() && sizes.is_empty(), self.machine.clone()) else {
            (self.list.each, self.list.coming) = (None, None);
            return;
        };
        let (programs, ctx) = (self.programs.clone(), ctx.clone());
        let (send, receive) = channel();
        std::thread::spawn(move || {
            // Nobody hears an answer that is no longer waited for.
            let _ = send.send(match (like, of) {
                (Some(like), _) => programs.each(&names, &like, &machine),
                (None, Some(of)) => programs.in_sizes(&of, &sizes, &machine).map(|each| named_by_size(each, &design, &sizes)),
                (None, None) => Err(Trouble::of("", "nothing is open")),
            });
            ctx.request_repaint();
        });
        self.list.coming = Some(receive);
    }

    /// Takes the names as they came out.
    pub(super) fn hear_list(&mut self, ctx: &egui::Context) {
        let answer = match self.list.coming.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => return,
            Some(Ok(answer)) => answer,
            Some(Err(TryRecvError::Disconnected)) => Err(Trouble::of("", "the work ended without an answer")),
        };
        self.list.coming = None;
        match answer {
            Ok(each) => {
                let drawn = texture(ctx, &each.picture);
                self.list.each = Some((each, drawn));
            }
            Err(trouble) => (self.list.each, self.list.trouble) = (None, Some(trouble)),
        }
    }

    /// Asks where, and saves a file for each name there.
    pub fn save_list(&mut self) {
        let Some((each, _)) = &self.list.each else { return };
        let Some(folder) = (self.ask.folder)() else { return };
        match write_new(&folder, &each.files) {
            Ok(count) => (self.list.saved, self.list.trouble) = (Some((count, folder)), None),
            Err(error) => {
                let plain = "The files couldn't be saved there. Is the USB stick still in the computer, and is there room on it?";
                self.list.trouble = Some(Trouble { plain, details: error.to_string() });
            }
        }
    }

    /// The button that leads to the list, beside a design with a name.
    pub(super) fn list_line(&mut self, ui: &mut Ui) {
        ui.add_space(8.0);
        if wide(ui, plain_button("More names like this"), 48.0).clicked() {
            self.start_list(ui.ctx());
        }
    }

    /// The button that leads to the sizes, beside a design that can have them.
    pub(super) fn sizes_line(&mut self, ui: &mut Ui) {
        if self.to_be_sized().is_none() {
            return;
        }
        ui.add_space(8.0);
        if wide(ui, plain_button("Several sizes"), 48.0).clicked() {
            self.start_sizes();
        }
    }

    /// Who else is it for, or which sizes?
    pub(super) fn names_of_a_list(&mut self, ui: &mut Ui) {
        ui.heading(if self.list.is_of_sizes() { "Which sizes do you want?" } else { "Who else is it for?" });
        ui.add_space(10.0);
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(vec2(400.0, height), Layout::top_down(Align::Min), |ui| self.list_side(ui));
            ui.add_space(24.0);
            let (place, _) = ui.allocate_exact_size(ui.available_size(), egui::Sense::hover());
            if let Some((_, drawn)) = &self.list.each {
                let size = drawn.resolution_vec2();
                let scale = (place.width() / size.x).min(place.height() / size.y).min(1.0);
                let place = egui::Rect::from_center_size(place.center(), size * scale);
                picture(ui.painter(), place, drawn, 0);
            }
        });
    }

    /// The sizes, to be pressed.
    fn sizes_to_press(&mut self, ui: &mut Ui) {
        ui.label(quiet("Press each size you want. It is the longer side."));
        ui.add_space(6.0);
        let across = 3;
        let size = vec2((ui.available_width() - 24.0) / across as f32, 56.0);
        let now = ui.input(|input| input.time);
        let mut pressed = false;
        egui::Grid::new("sizes").spacing(vec2(12.0, 12.0)).show(ui, |ui| {
            for (place, (inches, wanted)) in self.list.sizes.iter_mut().flatten().enumerate() {
                let text = format!("{inches} in");
                let button = ui.add(if *wanted { main_button(&text) } else { plain_button(&text) }.min_size(size));
                button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, *wanted, &text));
                if button.clicked() {
                    (*wanted, pressed) = (!*wanted, true);
                }
                if place % across == across - 1 {
                    ui.end_row();
                }
            }
        });
        if pressed {
            // What is still being sewn is of other sizes.
            (self.list.changed, self.list.coming, self.list.saved) = (Some(now), None, None);
        }
    }

    /// The names, to be typed.
    fn names_to_type(&mut self, ui: &mut Ui) {
        ui.label(quiet("Type one name on each line."));
        ui.add_space(6.0);
        let typing = egui::TextEdit::multiline(&mut self.list.text)
            .font(egui::FontId::new(24.0, egui::FontFamily::Proportional))
            .char_limit(LONGEST)
            .desired_rows(7)
            .desired_width(f32::INFINITY)
            .margin(vec2(18.0, 14.0));
        let typed = egui::ScrollArea::vertical().max_height(270.0).show(ui, |ui| ui.add(typing)).inner;
        typed.widget_info(|| egui::WidgetInfo::text_edit(true, "", &self.list.text, "One name on each line"));
        // The click that opened this page may still be going on, and would take the keyboard away again.
        if self.list.focus && ui.input(|input| !input.pointer.any_click() && !input.pointer.any_down()) {
            self.list.focus = false;
            typed.request_focus();
            ui.ctx().request_repaint();
        }
        if typed.changed() {
            (self.list.changed, self.list.saved) = (Some(ui.input(|input| input.time)), None);
        }
    }

    /// The names or the sizes, what is to be known of them, and the button that saves them.
    fn list_side(&mut self, ui: &mut Ui) {
        if self.list.is_of_sizes() {
            self.sizes_to_press(ui)
        } else {
            self.names_to_type(ui)
        }
        let now = ui.input(|input| input.time);
        if let Some(changed) = self.list.changed {
            let left = changed + PAUSE - now;
            if left <= 0.0 {
                self.sew_list(ui.ctx());
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        ui.add_space(12.0);
        if self.list.is_working() {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(28.0).color(BLUE));
                ui.label("Sewing them…");
            });
        }
        self.list_told(ui);
        let ready = self.list.each.as_ref().filter(|_| !self.list.is_working() && self.list.saved.is_none()).map(|(each, _)| each.files.len());
        if let Some(files) = ready {
            ui.add_space(8.0);
            if wide(ui, main_button(&format!("Save {} to USB stick", counted(files))), 72.0).clicked() {
                self.save_list();
            }
        }
    }

    /// What a person should know of the names.
    fn list_told(&self, ui: &mut Ui) {
        let say = |ui: &mut Ui, text: String| {
            note(ui, |ui| ui.label(RichText::new(text).size(18.0)));
            ui.add_space(6.0);
        };
        if let Some(trouble) = &self.list.trouble {
            match about(trouble).filter(|_| trouble.is_too_large()) {
                Some(name) => say(ui, format!("{name} is too long for your hoop. Take it off this list, and sew it by itself on 2 lines.")),
                None => say(ui, trouble.plain.to_string()),
            }
        }
        if let Some((each, _)) = &self.list.each {
            if !each.lacking.is_empty() {
                say(ui, format!("These letters lack something in {}. Look closely, or go back and choose others.", said(&each.lacking)));
            }
            if !each.smaller.is_empty() {
                let are = if each.smaller.len() == 1 { "is" } else { "are" };
                say(ui, format!("{} {are} smaller than the others, to fit your hoop.", said(&each.smaller)));
            }
        }
        if let Some((files, folder)) = &self.list.saved {
            ui.label(bold("Saved", 26.0));
            ui.label(quiet(format!(
                "{} in {}. Each is called what {} is.",
                counted(*files),
                folder.display(),
                if self.list.is_of_sizes() { "its size" } else { "its name" }
            )));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use egui_kittest::kittest::Queryable as _;

    use super::super::tests::{answer, app, machine, press, sewn};
    use super::*;
    use crate::stitch::{Letters, Picture};

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn names_are_said_as_people_say_them() {
        let all = names(&["Anna", "Bo", "Zoë"]);
        assert_eq!([0, 1, 2, 3].map(|count| said(all.get(..count).unwrap())), ["", "Anna", "Anna and Bo", "Anna, Bo and Zoë"]);
        assert_eq!([1, 2].map(counted), ["1 file", "2 files"]);
    }

    #[test]
    fn a_person_presses_the_sizes_that_the_hoop_holds_and_saves_a_file_for_each() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.state_mut().machine = Some(machine());
        harness.state_mut().view = View::Look;
        // A design that was bought has the size it has.
        for (file, offered) in [("Bought.pes", false), ("My cat.svg", true)] {
            harness.state_mut().design = Some(Design::File(folder.path().join(file)));
            answer(&mut harness, sewn());
            assert_eq!(harness.query_by_label("Several sizes").is_some(), offered, "{file}");
        }
        press(&mut harness, "Several sizes");
        harness.get_by_label("Which sizes do you want?");
        // A design twice as wide as tall, in a hoop of 5 by 7 inches.
        assert!(harness.query_by_label("4 in").is_some() && harness.query_by_label("8 in").is_none());
        press(&mut harness, "2 in");
        press(&mut harness, "3 in");
        assert_eq!(harness.state().list.wanted(), [2.0, 3.0]);
        press(&mut harness, "2 in");
        assert_eq!(harness.state().list.wanted(), [3.0]);

        let files = vec![("design 76.2 mm.pes".to_string(), vec![7])];
        let each = Each { files, picture: Picture { size: [1, 1], rgba: vec![0; 4] }, smaller: Vec::new(), lacking: Vec::new() };
        let (send, receive) = channel();
        send.send(Ok(named_by_size(each, "My cat", &[3.0]))).unwrap();
        (harness.state_mut().list.coming, harness.state_mut().list.changed) = (Some(receive), None);
        harness.run_steps(3);
        press(&mut harness, "Save 1 file to USB stick");
        assert_eq!(std::fs::read(folder.path().join("My cat 3 in.pes")).unwrap(), [7]);
    }

    #[test]
    fn a_file_that_is_there_already_stays_and_the_new_one_gets_a_number() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("Anna.pes"), [1]).unwrap();
        std::fs::write(folder.path().join("Anna 2.pes"), [2]).unwrap();
        assert_eq!(write_new(folder.path(), &[("Anna.pes".to_string(), vec![3]), ("Bo.pes".to_string(), vec![4])]).unwrap(), 2);
        let read = |name: &str| std::fs::read(folder.path().join(name)).unwrap();
        assert_eq!(["Anna.pes", "Anna 2.pes", "Anna 3.pes", "Bo.pes"].map(read), [[1], [2], [3], [4]]);
        assert!(write_new(&folder.path().join("none"), &[("Anna.pes".to_string(), vec![3])]).is_err());
    }

    #[test]
    fn a_person_makes_the_same_for_other_names_and_saves_them_all() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        (harness.state_mut().machine, harness.state_mut().design) = (Some(machine()), Some(Design::Words("Anna\nRose".into(), "pacificlo".into())));
        harness.state_mut().view = View::Look;
        let letters = Some(Letters { height: 14.0, heights: [10.0, 20.0], lacking: false });
        answer(&mut harness, crate::stitch::Sewn { letters, ..sewn() });
        press(&mut harness, "More names like this");
        assert_eq!((harness.state().view, harness.state().list.names()), (View::List, names(&["Anna Rose"])));
        assert_eq!(harness.state().like().unwrap().height, Some(14.0));

        // No program is there, and what `stitch` says of a name that is too long comes in its place.
        let come = |harness: &mut egui_kittest::Harness<'static, App>, answer: Result<Each, Trouble>| {
            let (send, receive) = channel();
            send.send(answer).unwrap();
            harness.state_mut().list.coming = Some(receive);
            harness.run_steps(3);
        };
        come(&mut harness, Err(Trouble::of("SC-E0701", "SC-E0701: “Christopher”: too large")));
        harness.get_by_label("Christopher is too long for your hoop. Take it off this list, and sew it by itself on 2 lines.");
        assert!(harness.query_by_label("Save 2 files to USB stick").is_none());

        let files = vec![("Anna.pes".to_string(), vec![7]), ("Zoë.pes".to_string(), vec![8])];
        let picture = Picture { size: [1, 1], rgba: vec![0; 4] };
        come(&mut harness, Ok(Each { files, picture, smaller: names(&["Anna"]), lacking: names(&["Zoë"]) }));
        harness.get_by_label("Anna is smaller than the others, to fit your hoop.");
        harness.get_by_label("These letters lack something in Zoë. Look closely, or go back and choose others.");
        press(&mut harness, "Save 2 files to USB stick");
        assert_eq!(std::fs::read(folder.path().join("Zoë.pes")).unwrap(), [8]);
        harness.get_by_label("Saved");
        // Back leads to the one it began with.
        press(&mut harness, "Back");
        assert_eq!(harness.state().view, View::Look);
        assert!(harness.state().sewn.is_some());
    }
}
