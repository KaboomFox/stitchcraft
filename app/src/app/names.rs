//! Words by themselves: a person types a name and sees it sewn in each lettering at once, and presses the one they like.
//!
//! **Why every lettering is shown.** The name of a font says nothing to the people the app is for, and the name of a grandchild in 8
//! letterings says everything. `stitch` sews a name in a moment, so the pictures are of the stitches themselves. A lettering chosen
//! is a design like any other: it is looked at, made larger, turned and saved as a picture is.
//!
//! **Bent words.** Names on patches and round pictures are arched. 3 buttons do it here, before the lettering is chosen, so that every picture shows
//! the name as it will be. How far it bends is one choice less: a third of a circle suits a short name and a long one.

use super::{App, Design, Frame, View, framed, wide};
use crate::look::{bold, main_button, plain_button, quiet};
use crate::stitch::{Bow, Face, letterings};
use eframe::egui::{self, Ui, vec2};

/// What the letterings show before anything is typed.
pub const SAMPLE: &str = "Anna";
/// How long after the last key the letterings are sewn, in seconds, so that not every letter typed sews them all.
const PAUSE: f64 = 0.35;
/// How wide the 3 buttons that bend the words are together, in points.
const BENDS: f32 = 560.0;
/// How much may be typed.
const LONGEST: usize = 80;

/// The view's own state.
#[derive(Default)]
pub struct Typed {
    /// What is typed, as it is typed.
    pub text: String,
    /// How the words are bent.
    pub bow: Bow,
    /// When it last changed, until the letterings are sewn again.
    pub changed: Option<f64>,
    /// Whether the keyboard goes to the words when they are next drawn.
    pub focus: bool,
}

impl Typed {
    /// The words to sew: what is typed, without empty lines and the space round each line. None when nothing is typed.
    pub fn words(&self) -> Option<String> {
        let lines: Vec<&str> = self.text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
        (!lines.is_empty()).then(|| lines.join("\n"))
    }
}

/// A name for a file of `words`: those characters every system allows, and not too many of them.
pub fn file_name(words: &str) -> String {
    let allowed = |letter: char| if letter.is_control() || r#"\/:*?"<>|"#.contains(letter) { ' ' } else { letter };
    let name: String = words.chars().map(allowed).collect();
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    let name = name.trim_matches([' ', '.']);
    if name.is_empty() { "Name".to_string() } else { name.to_string() }
}

impl App {
    /// Goes to typing a name.
    pub fn start_names(&mut self, ctx: &egui::Context) {
        self.view = View::Names;
        self.typed.focus = true;
        self.sew_letterings(ctx);
    }

    /// Types `text`, as a person would.
    pub fn write(&mut self, ctx: &egui::Context, text: &str) {
        self.typed.text = text.to_string();
        self.start_names(ctx);
    }

    /// Sews what is typed in every lettering.
    fn sew_letterings(&mut self, ctx: &egui::Context) {
        self.typed.changed = None;
        let Some(machine) = self.machine.clone() else { return };
        let words = self.typed.words().unwrap_or_else(|| SAMPLE.to_string());
        let bow = self.typed.bow;
        let designs = letterings().map(|(font, _)| Design::Words(words.clone(), Face { font, bow })).collect();
        self.lettered.sew(ctx, &self.programs, designs, machine);
    }

    /// Bends the words as `bow` says, in every lettering.
    pub fn bend(&mut self, ctx: &egui::Context, bow: Bow) {
        self.typed.bow = bow;
        self.sew_letterings(ctx);
    }

    /// Opens what is typed in the lettering of the font `font`.
    pub fn choose_lettering(&mut self, ctx: &egui::Context, font: &'static str) {
        let face = Face { font, bow: self.typed.bow };
        match self.typed.words() {
            Some(words) if self.adding => self.put_name(ctx, words, face),
            Some(words) => self.open(ctx, Design::Words(words, face)),
            None => self.typed.focus = true,
        }
    }

    /// What shall it say, and in which letters?
    pub(super) fn names(&mut self, ui: &mut Ui) {
        let heading = ui.heading(if self.adding { "What name goes with it?" } else { "What shall it say?" });
        ui.add_space(10.0);
        let typing = egui::TextEdit::multiline(&mut self.typed.text)
            .font(egui::FontId::new(30.0, egui::FontFamily::Proportional))
            .hint_text("Type a name here")
            .char_limit(LONGEST)
            .desired_rows(1)
            .desired_width(f32::INFINITY)
            .margin(vec2(18.0, 14.0));
        let typed = ui.add(typing).labelled_by(heading.id);
        // The click that opened this view may still be going on, and would take the keyboard away again.
        if self.typed.focus && ui.input(|input| !input.pointer.any_click() && !input.pointer.any_down()) {
            self.typed.focus = false;
            typed.request_focus();
            ui.ctx().request_repaint();
        }
        let now = ui.input(|input| input.time);
        if typed.changed() {
            self.typed.changed = Some(now);
        }
        if let Some(changed) = self.typed.changed {
            let left = changed + PAUSE - now;
            if left <= 0.0 {
                self.sew_letterings(ui.ctx());
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        ui.label(quiet("Press Enter for a second line."));
        ui.add_space(10.0);
        let mut bent = None;
        ui.allocate_ui(vec2(BENDS, 48.0), |ui| {
            ui.columns(Bow::ALL.len(), |columns| {
                for (column, (bow, name)) in columns.iter_mut().zip(Bow::ALL) {
                    let chosen = self.typed.bow == bow;
                    let button = wide(column, if chosen { main_button(name) } else { plain_button(name) }, 48.0);
                    button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, name));
                    if button.clicked() {
                        bent = Some(bow);
                    }
                }
            });
        });
        if let Some(bow) = bent {
            self.bend(ui.ctx(), bow);
        }
        ui.add_space(12.0);
        ui.label(bold("Press the letters you like", 24.0));
        ui.add_space(8.0);
        let gap = 20.0;
        let across = 4;
        let each = vec2(((ui.available_width() - gap * (across as f32 - 1.0)) / across as f32).floor() - 1.0, 190.0);
        let mut chosen = None;
        egui::Grid::new("letterings").spacing(vec2(gap, gap)).show(ui, |ui| {
            for (place, (font, name)) in letterings().enumerate() {
                let frame = self.lettered.frames.get(place).cloned().unwrap_or(Frame::Coming);
                if framed(ui, each, name, &frame).clicked() {
                    chosen = Some(font);
                }
                if place % across == across - 1 {
                    ui.end_row();
                }
            }
        });
        if let Some(font) = chosen {
            self.choose_lettering(ui.ctx(), font);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_named_after_the_words_in_characters_every_system_allows() {
        assert_eq!(file_name("Zoë\nLou"), "Zoë Lou");
        assert_eq!(file_name("  A/B: \"C\"?. "), "A B C");
        assert_eq!(file_name("../.."), "Name");
        assert_eq!(file_name(&"é".repeat(60)).chars().count(), 40);
    }
}
