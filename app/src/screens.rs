//! Pictures of every step, for the docs and for whoever judges the app: with `STITCHCRAFT_SCREENS=FOLDER` the app walks through its own
//! steps, writes a PNG of each to FOLDER and closes. It types a name and saves it. Then it opens the design `STITCHCRAFT_DESIGN` names,
//! or one of ours, puts a name with it and saves that.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui;

use crate::app::{App, Ask, View};
use crate::stitch::{Bow, Programs, letterings};

/// What it types.
const NAME: &str = "Grandma Rose";
/// The name it puts with the picture.
const BESIDE: &str = "Biscuit";

/// The names it makes the same for.
const OTHERS: &str = "Biscuit\nBo\nZoë\nOlive\n";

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
    /// The folder that what it makes is kept in, which goes with it.
    _made: tempfile::TempDir,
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
                folder: Box::new(|| None),
                show: Box::new(|_| Ok(())),
            };
            let left = vec![
                "19-made-before",
                "18-on-fabric-saved",
                "17-patch-on-fabric",
                "21-several-sizes",
                "22-hold-the-cloth",
                "15-patch",
                "12-saved",
                "20-more-names",
                "16-both-in-a-patch",
                "11-both",
                "10-add-a-name",
                "14-half-sewn",
                "13-watch",
                "9-in-the-hoop",
                "23-cloth-of-a-color",
                "8-other-thread",
                "7-spools",
                "6-look",
                "5-name-sewn",
                "25-arched-name",
                "4-name",
                "3-start",
                "24-own-hoop",
                "2-machine",
                "1-maker",
            ];
            let mut app = App::new(&cc.egui_ctx, Programs::find(), ask, None);
            let made = tempfile::tempdir()?;
            app.keep_works_in(made.path().to_path_buf());
            Ok(Box::new(Walk { app, folder, left, still: 0, asked: None, _made: made }))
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
            View::Hoop if taken == "2-machine" => self.type_own_hoop(["150", "240"]),
            View::Hoop => self.choose_first(ctx),
            View::Saved if taken == "18-on-fabric-saved" => self.back(ctx),
            View::Start | View::Made => self.write(ctx, NAME),
            View::Names if taken == "4-name" => self.bend(ctx, Bow::Up),
            View::Names => {
                if let Some((font, _)) = letterings().next() {
                    self.choose_lettering(ctx, font);
                }
            }
            View::Look if taken == "5-name-sewn" => {
                self.save();
                self.back(ctx);
                self.open_asked(ctx);
            }
            View::Look if taken == "6-look" => self.change_last(),
            View::Look if taken == "7-spools" => self.pick_middle(ctx),
            View::Look if taken == "8-other-thread" => self.lay_on_first(ctx),
            View::Look if taken == "23-cloth-of-a-color" => {
                self.lay_on(ctx, None);
                self.show_in_hoop();
            }
            View::Look if taken == "9-in-the-hoop" || taken == "13-watch" => self.watch_until(0.7),
            View::Look if taken == "14-half-sewn" => {
                self.add_name(ctx);
                self.write(ctx, BESIDE);
            }
            View::Look if taken == "11-both" => self.make_a_patch(ctx),
            View::Look if taken == "16-both-in-a-patch" => {
                self.start_list(ctx);
                self.write_list(ctx, OTHERS);
            }
            View::List if taken == "21-several-sizes" => {
                self.back(ctx);
                self.lay_fabric(ctx);
            }
            View::List => {
                self.back(ctx);
                self.save();
            }
            View::Look if taken == "15-patch" => self.hold_the_cloth(ctx, true),
            View::Look if taken == "22-hold-the-cloth" => {
                self.hold_the_cloth(ctx, false);
                self.start_sizes();
                self.choose_sizes(ctx, &[2.0, 3.0, 4.0]);
            }
            View::Look => self.save(),
            View::Saved => {
                self.open_asked(ctx);
                self.make_a_patch(ctx);
            }
        }
    }
}
