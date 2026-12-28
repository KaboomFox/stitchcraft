//! StitchCraft's simple app (`app/README.md`): a window in 4 steps round the program `stitch`.

// No console window behind the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod look;
mod screens;
mod stitch;

use std::path::PathBuf;

use app::{App, Ask};
use eframe::egui;
use stitch::Programs;

/// Under which the machine is remembered.
const MACHINE: &str = "machine";

/// The app in a window of the system.
struct Window(App);

impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.0.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Some(machine) = self.0.machine() {
            storage.set_string(MACHINE, machine.to_string());
        }
    }
}

/// The system's own windows to open and save a file.
fn system() -> Ask {
    let pictures = ["png", "jpg", "jpeg", "svg"];
    Ask {
        open: Box::new(move || rfd::FileDialog::new().set_title("Open a picture").add_filter("Pictures", &pictures).pick_file()),
        save: Box::new(|name| {
            let dialog = rfd::FileDialog::new().set_title("Save to my USB stick").set_file_name(name);
            stick().into_iter().fold(dialog, |dialog, stick| dialog.set_directory(stick)).save_file()
        }),
    }
}

/// The USB stick, where the system has a folder for them: on macOS, a volume that is no link to the computer's own disk.
fn stick() -> Option<PathBuf> {
    let volumes = std::fs::read_dir("/Volumes").ok()?.flatten();
    volumes.filter(|volume| volume.file_type().is_ok_and(|kind| kind.is_dir())).map(|volume| volume.path()).next()
}

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default().with_title("StitchCraft").with_inner_size([1180.0, 800.0]).with_min_inner_size([900.0, 640.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    if let Some(folder) = std::env::var_os("STITCHCRAFT_SCREENS") {
        return screens::take(eframe::NativeOptions { persist_window: false, ..options }, PathBuf::from(folder));
    }
    eframe::run_native(
        "StitchCraft",
        options,
        Box::new(|cc| {
            let remembered = cc.storage.and_then(|storage| storage.get_string(MACHINE));
            Ok(Box::new(Window(App::new(&cc.egui_ctx, Programs::find(), system(), remembered))))
        }),
    )
}
