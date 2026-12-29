//! Pictures of every step, for the docs and for whoever judges the app: with `STITCHCRAFT_SCREENS=FOLDER` the app walks through its own
//! steps, writes a PNG of each to FOLDER and closes. It types a name and saves it, and then opens the design `STITCHCRAFT_DESIGN` names,
//! or one of ours, and saves that.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui;

use crate::app::{App, Ask, View};
use crate::stitch::{Programs, letterings};

/// What it types.
const NAME: &str = "Grandma Rose";

/// The app, and which of its steps are still to be pictured.
struct Walk {
    app: App,
    folder: PathBuf,
    /// The pictures' names, the next one last.
    left: Vec<&'static str>,
    /// How many frames the step has stood still.
    still: u32,
    /// The picture asked for.
    asked: Option<Receiver<Arc<egui::ColorImage>>>,
}

/// Runs the app through its steps.
pub fn take(options: eframe::NativeOptions, folder: PathBuf) -> eframe::Result {
    let saved = folder.clone();
    eframe::run_native(
        "StitchCraft",
        options,
        Box::new(move |cc| {
            let ask = Ask {
                open: Box::new(|| std::env::var_os("STITCHCRAFT_DESIGN").map(PathBuf::from)),
                save: Box::new(move |name| Some(saved.join(name))),
            };
            let left = vec![
                "11-saved",
                "10-in-the-hoop",
                "9-other-thread",
                "8-spools",
                "7-look",
                "6-name-sewn",
                "5-name",
                "4-start",
                "3-hoop",
                "2-machine",
                "1-maker",
            ];
            Ok(Box::new(Walk { app: App::new(&cc.egui_ctx, Programs::find(), ask, None), folder, left, still: 0, asked: None }))
        }),
    )
}

impl eframe::App for Walk {
    /// Keeps the mouse out of the pictures.
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        input.events.retain(|event| !matches!(event, egui::Event::PointerMoved(_)));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.app.show(ui);
        let taken = self.asked.as_ref().and_then(|asked| asked.try_recv().ok());
        if let (Some(image), Some(name)) = (taken, self.left.last().copied()) {
            write(&self.folder.join(format!("{name}.png")), &image);
            self.left.pop();
            (self.still, self.asked) = (0, None);
            self.app.press_on(&ctx, name);
        }
        if self.left.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if !self.app.is_working() && self.asked.is_none() {
            self.still += 1;
            if self.still > 5 {
                let (send, receive) = channel();
                ctx.request_screenshot(move |image| drop(send.send(image)));
                self.asked = Some(receive);
            }
        }
        ctx.request_repaint();
    }
}

/// Writes `image` as a PNG.
fn write(file: &Path, image: &egui::ColorImage) {
    let [width, height] = image.resolution().map(|side| u32::try_from(side).unwrap_or(0));
    let pixels: Vec<u8> = image.pixels().iter().flat_map(egui::Color32::to_array).collect();
    let written = std::fs::File::create(file).map_err(png::EncodingError::from).and_then(|out| {
        let mut encoder = png::Encoder::new(out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header()?.write_image_data(&pixels)
    });
    if let Err(error) = written {
        eprintln!("{}: {error}", file.display());
    }
}

impl App {
    /// Does what a person does next.
    fn press_on(&mut self, ctx: &egui::Context, taken: &str) {
        match self.view() {
            View::Hoop => self.choose_first(ctx),
            View::Start => self.write(ctx, NAME),
            View::Names => {
                if let Some((font, _)) = letterings().next() {
                    self.choose_lettering(ctx, font);
                }
            }
            View::Look if taken == "6-name-sewn" => {
                self.save();
                self.back();
                self.open_asked(ctx);
            }
            View::Look if taken == "7-look" => self.change_last(),
            View::Look if taken == "8-spools" => self.pick_middle(ctx),
            View::Look if taken == "9-other-thread" => self.show_in_hoop(),
            View::Look => self.save(),
            View::Saved => {}
        }
    }
}
