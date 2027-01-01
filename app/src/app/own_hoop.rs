//! A hoop that isn't in the list: its size is typed.
//!
//! **Why typed.** Hoops are sold by many who make no machine, and no list has them all. Who has one knows its size from the machine's screen or the
//! paper that came with it. The app names it in the profile's id, as `stitch` reads one (`brother-pe800-5x7@120x200`), so it is remembered
//! as any other hoop is.

use eframe::egui::{self, Align2, Rect, Ui, vec2};

use super::{App, named};
use crate::look::{CLOTH, INK, bold, hoop, link, main_button, quiet, words};
use crate::stitch::Machine;

/// What is typed of the size.
#[derive(Default)]
pub struct OwnHoop {
    /// Whether the size is asked for, in the place of the list.
    asked: bool,
    /// Across, and from front to back, in millimetres.
    sides: [String; 2],
}

/// What each side is called.
const SIDES: [&str; 2] = ["Side to side", "Front to back"];

/// The size typed in `sides`, once each is one that `stitch` takes. A comma does for a point, as many write it.
fn typed(sides: &[String; 2]) -> Option<[f32; 2]> {
    let [across, down] =
        sides.each_ref().map(|side| side.trim().replace(',', ".").parse::<f32>().ok().filter(|side| Machine::OWN_HOOP.contains(side)));
    Some([across?, down?])
}

impl App {
    /// The way from the list to the size, which starts at the hoop of a person's own that is chosen now.
    pub(super) fn own_hoop_link(&mut self, ui: &mut Ui) {
        ui.add_space(20.0);
        if ui.add(link("My hoop isn't here").min_size(vec2(0.0, 48.0))).clicked() {
            self.ask_own_hoop();
        }
    }

    /// Asks for the size of a hoop that isn't in the list.
    fn ask_own_hoop(&mut self) {
        let own = self.machine.as_ref().filter(|machine| machine.has_own_hoop()).map(|machine| machine.hoop.map(|side| side.to_string()));
        self.own_hoop = OwnHoop { asked: true, sides: own.unwrap_or_default() };
    }

    /// Asks for the size of a hoop of the first machine, with `sides` typed.
    pub fn type_own_hoop(&mut self, sides: [&str; 2]) {
        self.model = self.machines.first().map(|machine| named(machine).0);
        self.own_hoop = OwnHoop { asked: true, sides: sides.map(str::to_string) };
    }

    /// Whether the size is asked for.
    pub fn asks_own_hoop(&self) -> bool {
        self.own_hoop.asked
    }

    /// How large is the hoop that isn't in the list of the machine `model`?
    pub(super) fn own_hoop(&mut self, ui: &mut Ui, model: &str) {
        ui.heading("How large is your hoop?");
        ui.horizontal(|ui| {
            ui.set_height(44.0);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(quiet("The size the machine can sew in it, which is less than the frame measures."));
            if ui.add(link("Back to the list").min_size(vec2(0.0, 44.0))).clicked() {
                self.own_hoop = OwnHoop::default();
            }
        });
        ui.add_space(20.0);
        let size = typed(&self.own_hoop.sides);
        let mut done = false;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 48.0;
            ui.vertical(|ui| {
                ui.set_width(420.0);
                for (side, name) in self.own_hoop.sides.iter_mut().zip(SIDES) {
                    let label = ui.label(bold(name, 22.0));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let typing = egui::TextEdit::singleline(side)
                            .font(egui::FontId::new(30.0, egui::FontFamily::Proportional))
                            .char_limit(6)
                            .desired_width(150.0)
                            .margin(vec2(18.0, 12.0));
                        let entered = ui.add(typing).labelled_by(label.id).lost_focus();
                        done |= entered && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        ui.label(quiet("mm"));
                    });
                    ui.add_space(12.0);
                }
                let [least, most] = [Machine::OWN_HOOP.start(), Machine::OWN_HOOP.end()];
                ui.label(quiet(size.map_or_else(
                    || format!("Your machine shows it on its screen, and its manual says it. Each side is {least} to {most} mm."),
                    |size| {
                        let [across, down] = size.map(|side| format!("{:.1}", side / 25.4));
                        format!("That is about {across} by {down} inches.")
                    },
                )));
                ui.add_space(16.0);
                done |= ui.add_enabled_ui(size.is_some(), |ui| ui.add_sized(vec2(260.0, 64.0), main_button("Use this hoop"))).inner.clicked();
            });
            let (place, _) = ui.allocate_exact_size(vec2(ui.available_width(), 400.0), egui::Sense::hover());
            if let Some([across, down]) = size {
                let scale = (320.0 / down).min((place.width() - 60.0) / across);
                hoop(ui.painter(), Rect::from_center_size(place.center() - vec2(0.0, 16.0), vec2(across, down) * scale), CLOTH);
                let says = format!("{across} × {down} mm");
                words(ui.painter(), place.center_bottom() - vec2(0.0, 8.0), Align2::CENTER_CENTER, &says, 19.0, true, INK);
            }
        });
        // All of the machine but its hoop is the one's with the largest.
        let machine = done.then_some(size).flatten().and_then(|size| Some(self.largest(model)?.with_own_hoop(size)));
        if let Some(machine) = machine {
            self.choose(ui.ctx(), machine);
        }
    }

    /// The machine `id` names, of those there are: one with a listed hoop, or with one of a person's own.
    pub(super) fn known(machines: &[Machine], id: &str) -> Option<Machine> {
        if let Some(listed) = machines.iter().find(|machine| machine.id == id) {
            return Some(listed.clone());
        }
        let (listed, size) = id.split_once('@')?;
        let (across, down) = size.split_once('x')?;
        let size = typed(&[across.to_string(), down.to_string()])?;
        Some(machines.iter().find(|machine| machine.id == listed)?.with_own_hoop(size))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use eframe::egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    use super::super::area;
    use super::super::tests::{app, machine, press};
    use super::*;

    #[test]
    fn a_size_is_2_sides_that_a_hoop_has() {
        let read = |across: &str, down: &str| typed(&[across.to_string(), down.to_string()]);
        assert_eq!((read("120", " 200 "), read("120,5", "200.5")), (Some([120.0, 200.0]), Some([120.5, 200.5])));
        for (across, down) in [("", ""), ("120", ""), ("9", "200"), ("120", "1001"), ("wide", "200"), ("NaN", "200")] {
            assert_eq!(read(across, down), None, "{across} by {down}");
        }
    }

    #[test]
    fn a_hoop_that_is_not_listed_is_typed_and_remembered() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        // A machine with one hoop shows it too, with the way to another.
        press(&mut harness, "Change");
        press(&mut harness, "My hoop isn't here");
        for (name, side) in [("Side to side", "150"), ("Front to back", "240")] {
            let field = || harness.get_by_role_and_label(Role::TextInput, name);
            field().focus();
            harness.run_steps(2);
            harness.get_by_role_and_label(Role::TextInput, name).type_text(side);
            harness.run_steps(2);
        }
        assert!(harness.query_by_label("That is about 5.9 by 9.4 inches.").is_some());
        press(&mut harness, "Use this hoop");
        let chosen = harness.state().machine.clone().unwrap();
        assert_eq!((chosen.id.as_str(), chosen.hoop, chosen.name.as_str()), ("m@150x240", [150.0, 240.0], "A machine with its 150 × 240 mm hoop"));
        assert_eq!(chosen.spools, machine().spools);
        // The hoop to pick is theirs, however small the design is, and it is there again another day.
        assert_eq!(harness.state().fitting().map(|machine| machine.id.clone()).as_deref(), Some("m@150x240"));
        assert_eq!(App::known(&[machine()], "m@150x240"), Some(chosen));
        assert_eq!((App::known(&[machine()], "m"), App::known(&[machine()], "n@150x240")), (Some(machine()), None));
        // Asked again, the size is there to change.
        press(&mut harness, "Change");
        press(&mut harness, "My hoop isn't here");
        assert_eq!(harness.state().own_hoop.sides, ["150", "240"]);
        press(&mut harness, "Back to the list");
        assert!(harness.query_by_label("Which hoop will you use?").is_some());
    }

    #[test]
    fn a_size_of_their_own_takes_the_place_of_another() {
        let own = machine().with_own_hoop([150.0, 240.0]).with_own_hoop([99.5, 50.0]);
        assert_eq!((own.id.as_str(), named(&own).1.as_str(), area(&own)), ("m@99.5x50", "99.5 × 50 mm hoop", 4975.0));
        assert!(own.has_own_hoop() && !machine().has_own_hoop());
    }
}
