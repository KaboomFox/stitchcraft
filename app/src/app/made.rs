//! What was made before: kept whenever a design is saved, shown on the first page, and opened again as it was ([`crate::works`]).

use std::path::{Path, PathBuf};

use eframe::egui::{self, Ui, vec2};

use super::{App, CARD, Frame, OURS, View, file_of, framed, small_texture, smaller};
use crate::look::{bold, link, quiet};
use crate::stitch::Picture;
use crate::works::{self, Chosen, Work};

/// How many of them the first page shows. The others are behind a link.
const FIRST: usize = 4;
/// The most letters of a title that a card has room for.
const TITLE: usize = 20;

/// The works that are kept.
#[derive(Default)]
pub(super) struct Works {
    /// The folder they are kept in. Without one none are.
    all: Option<PathBuf>,
    /// Each with its picture, the last made first.
    shown: Vec<(Work, Frame)>,
    /// Whether one was kept since they were read.
    changed: bool,
    /// The one that is open, whose place it takes when it is saved again.
    open: Option<PathBuf>,
    /// Whether the last that was saved couldn't be kept.
    pub(super) unkept: bool,
}

impl App {
    /// Keeps what is made in the folder `all`, and shows what is there.
    pub fn keep_works_in(&mut self, all: PathBuf) {
        self.works = Works { all: Some(all), changed: true, ..Works::default() };
    }

    /// Reads the works again once one was kept.
    pub(super) fn hang_works(&mut self, ctx: &egui::Context) {
        if let (true, Some(all)) = (std::mem::take(&mut self.works.changed), &self.works.all) {
            self.works.shown = works::kept(all)
                .into_iter()
                .map(|work| {
                    let drawn = Frame::Sewn(small_texture(ctx, &work.picture));
                    (work, drawn)
                })
                .collect();
        }
    }

    /// Keeps the design that was saved, with all that was chosen for it.
    pub(super) fn keep_work(&mut self) {
        let (Some(all), Some(sewn), Some(design)) = (&self.works.all, &self.sewn, &self.design) else { return };
        let drawn = if sewn.turn == 90 { sewn.picture.turned_back() } else { sewn.picture.clone() };
        let small = smaller(&egui::ColorImage::from_rgba_unmultiplied(drawn.size, &drawn.rgba), CARD);
        let picture = Picture { size: small.resolution(), rgba: small.pixels().iter().flat_map(|pixel| pixel.to_srgba_unmultiplied()).collect() };
        let (size, turn, border, changes) = (self.size, self.turn, self.border, self.changes.clone());
        let chosen =
            Chosen { design: design.clone(), size, turn, border, line: self.line, cloth: self.cloth.clone(), changes, name: self.name_as_it_is() };
        let kept = works::keep(all, &self.name(), &chosen, &picture, self.works.open.as_deref()).ok();
        (self.works.unkept, self.works.changed) = (kept.is_none(), true);
        if kept.is_some() {
            self.works.open = kept;
        }
    }

    /// What is opened next is no work that was kept.
    pub(super) fn close_work(&mut self) {
        self.works.open = None;
    }

    /// Opens the work in `folder` as it was.
    pub(super) fn open_work(&mut self, ctx: &egui::Context, folder: &Path) {
        let Some(Chosen { design, size, turn, border, line, cloth, changes, name }) = works::chosen(folder) else { return };
        self.design = Some(design);
        // Its name comes once the design is sewn without it, and the border goes round both.
        (self.size, self.turn, self.border) = (size, turn, border.filter(|_| name.is_none()));
        (self.together, self.before, self.changes, self.line, self.cloth) = (None, None, changes, line, cloth);
        self.show_whole();
        self.sew(ctx);
        (self.kept, self.border) = (name, border);
        self.works.open = Some(folder.to_path_buf());
    }

    /// The right half of the first page: what was made before, and after it our designs to start from. Gives the file of one of ours that is pressed.
    pub(super) fn starting_points(&mut self, ui: &mut Ui, whole: egui::Vec2, gap: f32) -> Option<PathBuf> {
        let mut room = whole;
        if !self.works.shown.is_empty() {
            ui.horizontal(|ui| {
                ui.set_height(34.0);
                ui.label(bold("Made before", 20.0));
                if self.works.shown.len() > FIRST && ui.add(link("See all").min_size(vec2(0.0, 34.0))).clicked() {
                    self.view = View::Made;
                }
            });
            room.y -= 34.0 + gap;
        }
        let each = vec2((room.x - gap) / 2.0, (room.y - gap) / 2.0);
        let before = self.works.shown.len().min(FIRST);
        let (mut opened, mut ours) = (None, None);
        egui::Grid::new("ours").spacing(vec2(gap, gap)).show(ui, |ui| {
            for place in 0..FIRST {
                if let Some((work, drawn)) = self.works.shown.get(place) {
                    if framed(ui, each, &short(&work.title), drawn).clicked() {
                        opened = Some(work.folder.clone());
                    }
                } else if let Some((name, _)) = OURS.get(place - before) {
                    // Beside a person's own, ours are told apart.
                    let title = if before > 0 { format!("Try: {name}") } else { (*name).to_string() };
                    if framed(ui, each, &title, self.gallery.frames.get(place - before).unwrap_or(&Frame::Coming)).clicked() {
                        ours = self.ours.as_ref().map(|folder| file_of(folder, name));
                    }
                }
                if place % 2 == 1 {
                    ui.end_row();
                }
            }
        });
        if let Some(folder) = opened {
            self.open_work(ui.ctx(), &folder);
        }
        ours
    }

    /// All that was made before.
    pub(super) fn made_before(&mut self, ui: &mut Ui) {
        ui.heading("What you made before");
        ui.label(quiet("Press one to change it or to save it again. They are kept on this computer.").size(18.0));
        ui.add_space(16.0);
        let gap = 24.0;
        let columns = ((ui.available_width() + gap) / (240.0 + gap)).floor().max(1.0);
        let each = vec2((ui.available_width() - gap * (columns - 1.0)) / columns, 240.0);
        let mut opened = None;
        egui::Grid::new("made").spacing(vec2(gap, gap)).show(ui, |ui| {
            for (place, (work, drawn)) in self.works.shown.iter().enumerate() {
                if framed(ui, each, &short(&work.title), drawn).clicked() {
                    opened = Some(work.folder.clone());
                }
                if (place + 1) % columns as usize == 0 {
                    ui.end_row();
                }
            }
        });
        if let Some(folder) = opened {
            self.open_work(ui.ctx(), &folder);
        }
    }
}

/// `title`, cut to what a card has room for.
fn short(title: &str) -> String {
    if title.chars().count() <= TITLE { title.to_string() } else { title.chars().take(TITLE - 1).chain(['…']).collect() }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use egui_kittest::kittest::Queryable as _;

    use super::*;
    use crate::app::tests::{answer, app, press, red, sewn};
    use crate::stitch::{Border, Change, Design, Edge};

    #[test]
    fn a_design_that_is_saved_is_there_another_day_as_it_was() {
        let (folder, all) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(folder.path().join("My cat.png"), b"photo").unwrap();
        let mut harness = app(folder.path());
        harness.state_mut().keep_works_in(all.path().to_path_buf());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        assert!(harness.query_by_label("Made before").is_none(), "nothing yet");
        press(&mut harness, "Open a picture");
        harness.state_mut().design = Some(Design::File(folder.path().join("My cat.png")));
        answer(&mut harness, sewn());
        let changes = vec![Change { from: [1, 2, 3], to: red() }];
        let border = Some(Border::of(Edge::Circle));
        (harness.state_mut().size, harness.state_mut().turn, harness.state_mut().border) = (Some(80.0), 90, border);
        harness.state_mut().changes.clone_from(&changes);
        press(&mut harness, "Save to USB stick");
        harness.get_by_label_contains("It is kept here too");
        press(&mut harness, "Sew something else");
        harness.get_by_label("Made before");
        harness.get_by_label(&format!("Try: {}", OURS[0].0));
        // Another day the app is a new one, and reads what is kept.
        let mut harness = app(folder.path());
        harness.state_mut().keep_works_in(all.path().to_path_buf());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "My cat");
        let state = harness.state();
        assert_eq!((state.view, state.size, state.turn, state.border), (View::Look, Some(80.0), 90, border));
        assert!(state.asked == changes && matches!(&state.design, Some(Design::File(file)) if file.starts_with(all.path())));
        answer(&mut harness, sewn());
        assert_eq!(harness.state().changes, changes);
        // Saved again it takes its own place, and what is opened after it has one of its own.
        press(&mut harness, "Save to USB stick");
        assert_eq!(works::kept(all.path()).len(), 1);
        press(&mut harness, "Sew something else");
        press(&mut harness, "Open a picture");
        harness.state_mut().design = Some(Design::File(folder.path().join("My cat.png")));
        answer(&mut harness, sewn());
        press(&mut harness, "Save to USB stick");
        assert_eq!(works::kept(all.path()).len(), 2);
    }

    #[test]
    fn a_name_that_went_with_a_picture_goes_with_it_again() {
        let (folder, all) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::write(folder.path().join("cat.png"), b"photo").unwrap();
        let (font, _) = crate::stitch::letterings().next().unwrap();
        let name =
            crate::both::Name { words: "Rex".into(), face: font.into(), height: Some(15.0), spot: crate::both::Spot::Above, thread: Some(red()) };
        let border = Some(Border::of(Edge::AroundIt));
        let design = Design::File(folder.path().join("cat.png"));
        let chosen =
            Chosen { design, size: Some(70.0), turn: 0, border, line: true, cloth: None, changes: Vec::new(), name: Some((name.clone(), 90)) };
        works::keep(all.path(), "cat and Rex", &chosen, &sewn().picture, None).unwrap();
        let mut harness = app(folder.path());
        harness.state_mut().keep_works_in(all.path().to_path_buf());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "cat and Rex");
        answer(&mut harness, sewn());
        assert_eq!(harness.state().name_as_it_is(), Some((name, 90)));
        assert_eq!((harness.state().border, harness.state().size), (border, Some(70.0)));
    }

    #[test]
    fn more_than_the_first_page_holds_are_behind_a_link() {
        let (folder, all) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (font, _) = crate::stitch::letterings().next().unwrap();
        for words in ["One", "Two", "Three", "Four", "Christopher and Alexander"] {
            let chosen = Chosen {
                design: Design::Words(words.into(), font.into()),
                size: None,
                turn: 0,
                border: None,
                line: false,
                cloth: None,
                changes: Vec::new(),
                name: None,
            };
            works::keep(all.path(), words, &chosen, &sewn().picture, None).unwrap();
        }
        let mut harness = app(folder.path());
        harness.state_mut().keep_works_in(all.path().to_path_buf());
        harness.run_steps(3);
        press(&mut harness, "A machine");
        harness.get_by_label("Christopher and Ale…");
        assert!(harness.query_by_label("One").is_none(), "the oldest isn't on the first page");
        press(&mut harness, "See all");
        harness.get_by_label("What you made before");
        press(&mut harness, "Back");
        press(&mut harness, "See all");
        press(&mut harness, "One");
        assert_eq!(harness.state().design, Some(Design::Words("One".into(), font.into())));
    }

    #[test]
    fn a_person_is_told_when_the_work_could_not_be_kept() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        // A file is where the folder should be.
        std::fs::write(folder.path().join("in the way"), b"").unwrap();
        harness.state_mut().keep_works_in(folder.path().join("in the way"));
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        answer(&mut harness, sewn());
        press(&mut harness, "Save to USB stick");
        harness.get_by_label_contains("couldn't be kept here");
    }
}
