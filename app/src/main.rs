//! StitchCraft's simple app (`app/README.md`): a window round the program `stitch`.

// No console window behind the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod both;
mod each;
mod look;
mod screens;
mod stitch;
mod watch;
mod works;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use app::{App, Ask};
use eframe::egui;
use stitch::Programs;

/// The app's name, which the disk it is installed from has too (`xtask/src/installer.rs`).
const NAME: &str = "StitchCraft";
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
    Ask {
        open: Box::new(|| rfd::FileDialog::new().set_title("Open a picture").add_filter("Pictures and designs", &stitch::OPENED).pick_file()),
        save: Box::new(|name| {
            let dialog = rfd::FileDialog::new().set_title("Save to my USB stick").set_file_name(name);
            stick().into_iter().fold(dialog, |dialog, stick| dialog.set_directory(stick)).save_file()
        }),
        folder: Box::new(|| {
            let dialog = rfd::FileDialog::new().set_title("Save to my USB stick");
            stick().into_iter().fold(dialog, |dialog, stick| dialog.set_directory(stick)).pick_folder()
        }),
        show: Box::new(|page| {
            // The system opens a page with whichever browser the person has.
            let opener = if cfg!(target_os = "macos") {
                "open"
            } else if cfg!(windows) {
                "explorer"
            } else {
                "xdg-open"
            };
            std::process::Command::new(opener).arg(page).spawn().map(drop)
        }),
    }
}

/// The USB stick, where the system has a folder for them: on macOS, a volume that is no link to the computer's own disk.
fn stick() -> Option<PathBuf> {
    stick_in(Path::new("/Volumes"))
}

/// The first volume in `volumes` that can be a stick. The disk the app is installed from can't: it stays there until the person
/// ejects it, under the app's own name, and nothing can be saved to it.
fn stick_in(volumes: &Path) -> Option<PathBuf> {
    let is_ours = |name: &OsStr| name.to_string_lossy().starts_with(NAME);
    let volumes = std::fs::read_dir(volumes).ok()?.flatten();
    let mut sticks: Vec<PathBuf> = volumes
        .filter(|volume| volume.file_type().is_ok_and(|kind| kind.is_dir()) && !is_ours(&volume.file_name()))
        .map(|volume| volume.path())
        .collect();
    sticks.sort();
    sticks.into_iter().next()
}

/// The window's icon. On macOS the app's own is kept, which the system shows.
fn icon() -> egui::IconData {
    if cfg!(target_os = "macos") { None } else { eframe::icon_data::from_png_bytes(include_bytes!("../icon.png")).ok() }.unwrap_or_default()
}

fn main() -> eframe::Result {
    let viewport =
        egui::ViewportBuilder::default().with_title(NAME).with_icon(icon()).with_inner_size([1180.0, 800.0]).with_min_inner_size([900.0, 640.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    if let Some(folder) = std::env::var_os("STITCHCRAFT_SCREENS") {
        return screens::take(eframe::NativeOptions { persist_window: false, ..options }, PathBuf::from(folder));
    }
    eframe::run_native(
        NAME,
        options,
        Box::new(|cc| {
            let remembered = cc.storage.and_then(|storage| storage.get_string(MACHINE));
            let mut app = App::new(&cc.egui_ctx, Programs::find(), system(), remembered);
            // Beside the machine that is remembered.
            if let Some(folder) = eframe::storage_dir(NAME) {
                app.keep_works_in(folder.join("made"));
            }
            Ok(Box::new(Window(app)))
        }),
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_disk_the_app_comes_on_is_no_usb_stick() {
        let volumes = tempfile::tempdir().unwrap();
        std::fs::create_dir(volumes.path().join("StitchCraft 1")).unwrap();
        std::fs::write(volumes.path().join("A file"), "").unwrap();
        assert_eq!(stick_in(volumes.path()), None);
        let stick = volumes.path().join("Zebra");
        std::fs::create_dir(&stick).unwrap();
        assert_eq!(stick_in(volumes.path()), Some(stick));
    }

    #[test]
    fn the_icon_is_read() {
        assert!(cfg!(target_os = "macos") || icon().width == 256);
    }
}
