//! Watching the design sew, in the place where it lies finished ([`crate::watch`]).

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{self, Align2, Color32, Rect, Sense, Slider, Stroke, Ui, UiBuilder, pos2, vec2};

use super::{App, Shown, capital, with_commas};
use crate::look::{BLUE, EDGE, GOLD, INK, plain_button, spool, words};
use crate::stitch::{Thread, Trouble};
use crate::watch::{Playback, Watch};

/// How much room the words and the slider take under the design.
const CONTROLS: f32 = 112.0;

/// A design being watched, and which one it is.
pub(super) struct Sewing {
    file: Vec<u8>,
    threads: Vec<Thread>,
    now: Now,
}

/// How far it is.
enum Now {
    /// `stitch` is asked where the needle goes.
    Threading(Receiver<Result<Playback, Trouble>>),
    /// It is there to be watched.
    Watched(Box<Watch>),
}

impl App {
    /// Whether the machine is still being threaded, or sews.
    pub(super) fn is_threading(&self) -> bool {
        self.shown == Shown::Sewing && self.sewing.as_ref().is_none_or(|sewing| matches!(sewing.now, Now::Threading(_)))
    }

    /// Shows the design whole when it is being watched: another one is, or a name goes with it and is to be dragged.
    pub(super) fn show_whole(&mut self) {
        if self.shown == Shown::Sewing {
            (self.shown, self.sewing) = (Shown::CloseUp, None);
        }
    }

    /// Has the design watched, and once it is, stops it with the first `part` of it sewn, from 0 to 1, for a picture.
    pub fn watch_until(&mut self, part: f32) {
        if let Some(Sewing { now: Now::Watched(watch), .. }) = &mut self.sewing {
            watch.playing = false;
            watch.shown = (watch.count() as f32 * part) as usize;
        } else {
            self.shown = Shown::Sewing;
        }
    }

    /// Has the design that is shown now ready to be watched. Another size, thread or place of a name makes it another one.
    fn thread_it(&mut self, ctx: &egui::Context) {
        let (Some(sewn), Some(machine)) = (&self.sewn, &self.machine) else { return };
        if self.sewing.as_ref().is_none_or(|sewing| sewing.file != sewn.file || sewing.threads != sewn.threads) {
            let (send, receive) = channel();
            let (programs, machine, ctx) = (self.programs.clone(), machine.clone(), ctx.clone());
            let (file, threads) = (sewn.file.clone(), sewn.threads.clone());
            self.sewing = Some(Sewing { file: file.clone(), threads: threads.clone(), now: Now::Threading(receive) });
            std::thread::spawn(move || {
                // Nobody hears an answer that is no longer waited for.
                let _ = send.send(programs.playback(&file, &machine, &threads));
                ctx.request_repaint();
            });
        }
        let Some(Sewing { now, .. }) = &mut self.sewing else { return };
        let answer = match now {
            Now::Threading(coming) => coming.try_recv(),
            Now::Watched(_) => return,
        };
        match answer {
            Ok(Ok(playback)) => *now = Now::Watched(Box::new(Watch::new(playback))),
            Err(TryRecvError::Empty) => {}
            Ok(Err(trouble)) => self.unwatched(trouble),
            Err(TryRecvError::Disconnected) => self.unwatched(Trouble::of("", "the work ended without an answer")),
        }
    }

    /// It can't be watched. The design is shown as it was, and `trouble` says why.
    fn unwatched(&mut self, trouble: Trouble) {
        (self.sewing, self.shown, self.trouble) = (None, Shown::CloseUp, Some(trouble));
    }

    /// Sews the design in `room`, with what is going on, Pause and a slider under it.
    pub(super) fn sew_before_you(&mut self, ui: &mut Ui, room: Rect) {
        self.thread_it(ui.ctx());
        let Some(Sewing { now: Now::Watched(watch), .. }) = &mut self.sewing else { return };
        watch.go_on(ui.input(|input| input.stable_dt));
        let cloth = Rect::from_min_max(room.min, pos2(room.right(), room.bottom() - CONTROLS));
        let (dots, count) = (ui.pixels_per_point(), watch.count());
        let (sewn, needle) = watch.paint(ui.ctx(), cloth.size() * dots);
        let place = Rect::from_center_size(cloth.center(), sewn.resolution_vec2() / dots);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(sewn.id(), place, uv, Color32::WHITE);
        if let Some([across, down]) = needle {
            let at = place.min + vec2(across * place.width(), down * place.height());
            ui.painter().circle_stroke(at, 9.0, Stroke::new(6.0, Color32::WHITE));
            ui.painter().circle_stroke(at, 9.0, Stroke::new(3.0, INK));
        }
        let middle = pos2(room.center().x, cloth.bottom() + 26.0);
        let told = match watch.thread() {
            Some(thread) if watch.shown < count => {
                let told = format!("{}, stitch {} of {}", capital(&thread.words), with_commas(watch.shown as u64), with_commas(count as u64));
                let wide = ui.painter().layout_no_wrap(told.clone(), bold_font(), INK).size().x;
                spool(ui.painter(), Rect::from_center_size(middle - vec2(wide / 2.0 + 24.0, 0.0), vec2(26.0, 30.0)), thread.rgb);
                told
            }
            _ => format!("All {} stitches", with_commas(count as u64)),
        };
        words(ui.painter(), middle, Align2::CENTER_CENTER, &told, 19.0, true, INK);
        let line = Rect::from_center_size(pos2(room.center().x, room.bottom() - 32.0), vec2(room.width().min(600.0), 52.0));
        ui.scope_builder(UiBuilder::new().max_rect(line).id_salt("sewing").sense(Sense::hover()), |ui| {
            ui.horizontal_centered(|ui| {
                let name = if watch.playing { "Pause" } else { "Play" };
                if ui.add(plain_button(name).min_size(vec2(120.0, 52.0))).clicked() {
                    watch.play();
                }
                ui.add_space(12.0);
                ui.spacing_mut().slider_width = ui.available_width() - 16.0;
                ui.spacing_mut().interact_size.y = 40.0;
                ui.spacing_mut().slider_rail_height = 10.0;
                let visuals = ui.visuals_mut();
                visuals.widgets.inactive.bg_fill = EDGE;
                visuals.widgets.inactive.fg_stroke = Stroke::new(3.0, BLUE);
                visuals.selection.bg_fill = GOLD;
                let mut to = watch.shown;
                let slider = ui.add(Slider::new(&mut to, 0..=count).show_value(false).trailing_fill(true));
                slider.widget_info(|| egui::WidgetInfo::slider(true, to as f64, "How far it is sewn"));
                if to != watch.shown {
                    (watch.shown, watch.playing) = (to, false);
                }
            });
        });
        if watch.playing {
            ui.ctx().request_repaint();
        }
    }
}

/// The letters of the words under the design.
fn bold_font() -> egui::FontId {
    egui::FontId::new(19.0, crate::look::bold_family())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use egui_kittest::kittest::Queryable as _;

    use super::super::View;
    use super::super::tests::{app, machine, press, sewn};
    use super::*;
    use crate::watch::tests::playback;

    #[test]
    fn a_person_watches_the_design_sew_stops_it_and_sees_it_whole_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = app(folder.path());
        let state = harness.state_mut();
        (state.machine, state.sewn, state.view) = (Some(machine()), Some(sewn()), View::Look);
        state.drawn = Some(egui::Context::default().load_texture("none", egui::ColorImage::filled([1, 1], INK), egui::TextureOptions::LINEAR));
        harness.run_steps(2);
        press(&mut harness, "Watch it sew");
        // It is asked of `stitch`, which isn't there: the design is shown whole, and the person is told.
        for _ in 0..200 {
            if harness.state().trouble.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            harness.run_steps(1);
        }
        assert_eq!((harness.state().shown, harness.state().trouble.is_some()), (Shown::CloseUp, true));

        let watch = |playing: bool| {
            let mut watch = Watch::new(playback());
            (watch.playing, watch.shown) = (playing, 2);
            Some(Sewing { file: sewn().file, threads: sewn().threads, now: Now::Watched(Box::new(watch)) })
        };
        (harness.state_mut().shown, harness.state_mut().sewing) = (Shown::Sewing, watch(false));
        harness.run_steps(2);
        press(&mut harness, "Play");
        // 5 stitches are sewn at once.
        harness.run_steps(60);
        harness.get_by_label("Play");
        let shown = |harness: &egui_kittest::Harness<'static, App>| match &harness.state().sewing {
            Some(Sewing { now: Now::Watched(watch), .. }) => watch.shown,
            _ => 0,
        };
        assert_eq!(shown(&harness), 5);
        // The slider goes to a stitch by keyboard.
        harness.get_by_label("How far it is sewn").focus();
        harness.key_press(egui::Key::ArrowLeft);
        harness.run_steps(3);
        assert_eq!(shown(&harness), 4);
        // A name that goes with it is seen and dragged on the whole design.
        harness.state_mut().show_whole();
        assert_eq!(harness.state().shown, Shown::CloseUp);
        (harness.state_mut().shown, harness.state_mut().sewing) = (Shown::Sewing, watch(false));
        harness.run_steps(1);
        press(&mut harness, "Add a name");
        assert_eq!(harness.state().shown, Shown::CloseUp);
        (harness.state_mut().shown, harness.state_mut().sewing, harness.state_mut().view) = (Shown::Sewing, watch(false), View::Look);
        // Another thread makes it another design.
        harness.state_mut().sewn.as_mut().unwrap().threads.clear();
        harness.run_steps(1);
        assert!(harness.state().is_threading() || harness.state().shown == Shown::CloseUp);
    }
}
