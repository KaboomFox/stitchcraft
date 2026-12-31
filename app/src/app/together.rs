//! A name that goes with a picture: put under it, dragged about, made larger and taken off again.
//!
//! **What a person moves.** While a name is dragged the window shows the 2 pictures `stitch` drew, one over the other, so it follows the
//! hand. Let go of, the 2 are joined again, which takes a moment, and what is shown is the design that will be saved ([`crate::both`]).
//!
//! **3 places to press.** Not everyone who uses the app drags with ease, so Above, On it and Below are buttons too, and the arrow
//! keys move a name that has the keyboard.

use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2, vec2};

use super::{Answer, App, STEP, View, capital, note, sign, spool_button, texture};
use crate::both::{Beside, Both, Name, Spot, around, held, turned};
use crate::each::{self, Like};
use crate::look::{BLUE, CLOTH, GOLD, INK, MARGIN, bold, link, picture_turned, plain_button, quiet, stitched, words};
use crate::stitch::{Border, Change, Sewn, Spool, as_asked, longer, sized_with_its_border};

/// How far an arrow key moves a name, in millimetres.
const NUDGE: f32 = 2.0;

/// The picture as it was before a name went with it, to go back to.
struct Alone {
    sewn: Sewn,
    size: Option<f32>,
    /// The border it had.
    border: Option<Border>,
}

/// A name with a picture, as the window shows them.
pub struct Together {
    name: Name,
    /// How far the 2 are turned together, besides the picture's own turn.
    turn: u16,
    alone: Alone,
    /// The 2 as they sew, once they have been joined.
    both: Option<Both>,
    /// The pictures of the 2.
    drawn: Option<[egui::TextureHandle; 2]>,
    /// Whether − and + are the picture's, and not the name's.
    of_picture: bool,
    /// The name as it is dragged, until the 2 are joined again.
    dragged: Option<Dragged>,
}

/// A name on its way.
#[derive(Clone, Copy)]
struct Dragged {
    /// Where the picture's middle is in the window, and how many points a millimetre is.
    origin: Pos2,
    scale: f32,
    /// Where the name's middle is from it, in millimetres, as the hand has it and as the hoop holds it.
    hand: [f32; 2],
    at: [f32; 2],
}

/// `by` turned `turn` degrees to the right.
fn rotated([x, y]: [f32; 2], turn: u16) -> [f32; 2] {
    match turn % 360 {
        90 => [-y, x],
        180 => [-x, -y],
        270 => [y, -x],
        _ => [x, y],
    }
}

impl App {
    /// Goes to typing a name for the picture that is open.
    pub fn add_name(&mut self, ctx: &egui::Context) {
        self.show_whole();
        self.adding = true;
        self.start_names(ctx);
    }

    /// Puts `words` in the letters of `font` with the picture that is open.
    pub(super) fn put_name(&mut self, ctx: &egui::Context, words: String, font: &'static str) {
        let name = Name { words, font, height: None, spot: Spot::Below, thread: None };
        self.put_beside(ctx, name, 0, self.border);
    }

    /// [`App::put_name`], where the picture that is open has the border `had`. A border goes round both, so the picture is planned
    /// without its own.
    fn put_beside(&mut self, ctx: &egui::Context, name: Name, turn: u16, had: Option<Border>) {
        let Some(sewn) = self.sewn.take() else { return };
        self.adding = false;
        // What is kept is the design in its own threads: the others are put in again whenever the 2 are joined.
        let alone = Alone { sewn: in_its_own_threads(sewn), size: self.size, border: had };
        if let Some(border) = had.filter(|_| self.design.as_ref().is_some_and(sized_with_its_border)) {
            // A size asked for was the whole patch's.
            self.size = self.size.map(|size| longer(border.room([size; 2])));
        }
        self.together = Some(Together { name, turn, alone, both: None, drawn: None, of_picture: false, dragged: None });
        (self.saved, self.view) = (None, View::Look);
        let changes = self.changes.clone();
        self.join(ctx, changes, had.is_none(), true);
    }

    /// Puts another border round the 2, or takes theirs off.
    pub(super) fn border_both(&mut self, ctx: &egui::Context) {
        let changes = self.changes.clone();
        self.join(ctx, changes, true, true);
    }

    /// Joins the picture, in its threads with `changes`, and the name. What is said to be the same as before isn't planned again.
    fn join(&mut self, ctx: &egui::Context, changes: Vec<Change>, same_picture: bool, same_name: bool) {
        let (Some(together), Some(design), Some(machine)) = (&self.together, self.design.clone(), self.machine.clone()) else { return };
        // A picture that was a patch alone isn't known without its border until the 2 have been joined.
        let alone = Some(&together.alone).filter(|alone| alone.border.is_none()).map(|alone| &alone.sewn);
        let picture = together.both.as_ref().map(|both| &both.picture).or(alone);
        let known = (picture.filter(|_| same_picture).cloned(), together.both.as_ref().filter(|_| same_name).map(|both| both.name.clone()));
        let (programs, name, turn) = (self.programs.clone(), together.name.clone(), together.turn);
        self.asked.clone_from(&changes);
        let beside = Beside { design, size: self.size, turn: self.turn, changes, border: self.border };
        self.start(ctx, move || Answer::Both(programs.both(&beside, &name, known, &machine, turn).map(Box::new)));
    }

    /// Takes the 2 as they came out.
    pub(super) fn hear_both(&mut self, ctx: &egui::Context, both: Both) {
        let Some(together) = &mut self.together else { return };
        self.drawn = Some(texture(ctx, &both.joined.picture));
        together.drawn = Some(both.shown.each_ref().map(|part| texture(ctx, part)));
        together.dragged = None;
        self.changes = std::mem::take(&mut self.asked);
        (self.size, self.sewn) = (both.size, Some(both.joined.clone()));
        together.both = Some(both);
    }

    /// Leaves the name where the 2 were joined last, when they couldn't be joined where it was dragged, and the border they had then.
    pub(super) fn let_go(&mut self) {
        if let Some(together) = &mut self.together {
            together.dragged = None;
            self.border = together.both.as_ref().map_or(self.border, |both| both.border);
        }
    }

    /// Shows the picture alone again, as it was before the name.
    pub(super) fn take_name_off(&mut self, ctx: &egui::Context) {
        let Some(Together { alone, .. }) = self.together.take() else { return };
        (self.work, self.trouble, self.size) = (None, None, alone.size);
        if self.border != alone.border {
            self.size = None;
            return self.sew(ctx);
        }
        self.drawn = Some(texture(ctx, &alone.sewn.picture));
        self.sewn = Some(alone.sewn);
        if !self.changes.is_empty() {
            let changes = self.changes.clone();
            self.colour(ctx, changes);
        }
    }

    /// The words of the name that goes with the picture.
    pub(super) fn name_beside(&self) -> Option<&str> {
        self.together.as_ref().map(|together| together.name.words.as_str())
    }

    /// What names are like that go with the picture as this one does.
    pub(super) fn like_the_name_beside(&self) -> Option<Like> {
        let Together { name, turn, both: Some(both), .. } = self.together.as_ref()? else { return None };
        // Letters in several threads keep them.
        let threads = match &both.name.planned.threads[..] {
            [only] => vec![format!("{}={}", as_asked((only.rgb, None)), as_asked((both.thread, None)))],
            _ => Vec::new(),
        };
        let height = both.name.letters.map(|letters| letters.height);
        let beside = Some(each::Beside { file: both.picture.planned.file.clone(), threads: both.threads.clone(), at: both.at });
        Some(Like { font: name.font, height, threads, turn: *turn, border: both.border, beside })
    }

    /// The name that goes with the picture, to put with it again on another machine.
    pub(super) fn keep_name(&mut self) -> Option<(Name, u16)> {
        self.together.take().map(|together| (Name { spot: Spot::Below, height: None, thread: None, ..together.name }, 0))
    }

    /// The name that goes with the picture as it is now, and how far the 2 are turned.
    pub(super) fn name_as_it_is(&self) -> Option<(Name, u16)> {
        self.together.as_ref().map(|together| (together.name.clone(), together.turn))
    }

    /// Opens the design again and puts `name` with it.
    pub(super) fn open_with(&mut self, ctx: &egui::Context, (name, turn): (Name, u16), sewn: Sewn) {
        self.sewn = Some(sewn);
        self.put_beside(ctx, name, turn, None);
    }

    /// Gives the picture's threads `changes`, with the name in the thread it has.
    pub(super) fn colour_both(&mut self, ctx: &egui::Context, changes: Vec<Change>) {
        if let (true, Some(together)) = (changes.is_empty(), &mut self.together) {
            together.name.thread = None;
        }
        self.join(ctx, changes, true, true);
    }

    /// Whether the thread `rgb` is the name's alone, or was picked for it: then `to` is sewn in its place there, and nowhere else.
    pub(super) fn pick_for_name(&mut self, ctx: &egui::Context, rgb: [u8; 3], to: &Spool) -> bool {
        let of_name = std::mem::take(&mut self.picking_for_name);
        let Some(Together { name, both: Some(both), .. }) = &mut self.together else { return false };
        let in_picture = both.picture.planned.threads.iter().any(|thread| crate::stitch::after(thread.rgb, &self.changes).0 == rgb);
        if in_picture && !of_name {
            return false;
        }
        name.thread = Some(to.clone());
        let changes = self.changes.clone();
        self.join(ctx, changes, true, true);
        true
    }

    /// Turns the 2 a quarter to the right.
    pub fn turn_both(&mut self, ctx: &egui::Context) {
        if let Some(together) = &mut self.together {
            together.turn = (together.turn + 90) % 360;
        }
        let changes = self.changes.clone();
        self.join(ctx, changes, true, true);
    }

    /// Moves the name to `spot`.
    pub fn move_name(&mut self, ctx: &egui::Context, spot: Spot) {
        if let Some(together) = &mut self.together {
            together.name.spot = spot;
        }
        let changes = self.changes.clone();
        self.join(ctx, changes, true, true);
    }

    /// The part whose size − and + change, with the least and the greatest longer side it can have.
    fn part(&self) -> Option<(&Sewn, [f32; 2])> {
        let (together, machine) = (self.together.as_ref()?, self.machine.as_ref()?);
        let both = together.both.as_ref()?;
        let part = if together.of_picture { &both.picture } else { &both.name };
        Some((part, super::limits(part, Beside::room(self.border, machine.hoop, 0))))
    }

    /// Which of the 2, how large it is with − and +, and where the name lies.
    pub(super) fn together_lines(&mut self, ui: &mut Ui) {
        let Some((part, [smallest, largest])) = self.part() else { return };
        let (part, now) = (part.clone(), longer(part.size));
        let Some(together) = &mut self.together else { return };
        ui.columns(2, |columns| {
            for (ui, (text, picture)) in columns.iter_mut().zip([("The name", false), ("The picture", true)]) {
                let chosen = together.of_picture == picture;
                let (fill, ink) = if chosen { (BLUE, Color32::WHITE) } else { (CLOTH, INK) };
                let button = egui::Button::new(RichText::new(text).size(18.0).color(ink)).fill(fill).corner_radius(20).selected(false);
                let pressed = ui.add_sized(vec2(ui.available_width(), 44.0), button);
                pressed.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, text));
                if pressed.clicked() {
                    together.of_picture = picture;
                }
            }
        });
        ui.add_space(8.0);
        let of_picture = together.of_picture;
        let mut wanted = None;
        ui.horizontal(|ui| {
            let smaller = ui.add_enabled(now - 1.0 > smallest, sign("−"));
            smaller.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Smaller"));
            let inches = format!("{:.1} × {:.1} in", part.size[0] / 25.4, part.size[1] / 25.4);
            ui.add_sized(vec2(ui.available_width() - 80.0, 52.0), egui::Label::new(bold(inches, 21.0)));
            let bigger = ui.add_enabled(now + 1.0 < largest, sign("+"));
            bigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Bigger"));
            if smaller.clicked() {
                wanted = Some((now - STEP).max(smallest));
            }
            if bigger.clicked() {
                wanted = Some((now + STEP).min(largest));
            }
        });
        if let Some(wanted) = wanted {
            self.resize_part(ui.ctx(), &part, wanted / now, of_picture);
        }
        if !of_picture {
            ui.add_space(6.0);
            let mut spot = None;
            ui.columns(3, |columns| {
                for (ui, (text, place)) in columns.iter_mut().zip([("Above", Spot::Above), ("On it", Spot::On), ("Below", Spot::Below)]) {
                    if ui.add_sized(vec2(ui.available_width(), 44.0), plain_button(text)).clicked() {
                        spot = Some(place);
                    }
                }
            });
            ui.vertical_centered(|ui| ui.label(quiet("Or drag the name where you want it.").size(17.0)));
            if let Some(spot) = spot {
                self.move_name(ui.ctx(), spot);
            }
        }
    }

    /// Sews the name, or the picture, now `part`, `times` as large.
    fn resize_part(&mut self, ctx: &egui::Context, part: &Sewn, times: f32, of_picture: bool) {
        let Some(hoop) = self.machine.as_ref().map(|machine| machine.hoop) else { return };
        let asked = Some(part.asked(times, hoop));
        if of_picture {
            self.size = asked;
        } else if let Some(together) = &mut self.together {
            together.name.height = asked;
        }
        let changes = self.changes.clone();
        self.join(ctx, changes, !of_picture, of_picture);
    }

    /// Under the 2: that the picture was made smaller, the name's own thread, and the way to take it off.
    pub(super) fn name_lines(&mut self, ui: &mut Ui) {
        let Some(Together { both: Some(both), .. }) = &self.together else { return };
        if both.made_smaller {
            ui.add_space(6.0);
            note(ui, |ui| ui.label(RichText::new("The picture is a little smaller now, to make room.").size(18.0)));
        }
        if both.thick {
            ui.add_space(6.0);
            note(ui, |ui| ui.label(RichText::new("On top of the picture the name sews stiff.").size(18.0)));
        }
        ui.add_space(6.0);
        let sewn = both.joined.threads.iter().find(|thread| thread.rgb == both.thread).cloned();
        let one = both.name.planned.threads.len() == 1;
        if let (true, Some(thread)) = (one, sewn) {
            let text = format!("The name: {}", capital(&thread.words));
            if spool_button(ui, vec2(ui.available_width(), 46.0), thread.rgb, (&text, 18.0), true).clicked() {
                (self.picking, self.picking_for_name) = (Some(thread), true);
            }
        }
        self.list_line(ui);
        if ui.add(link("Take the name off").min_size(vec2(0.0, 40.0))).clicked() {
            self.take_name_off(ui.ctx());
        }
    }

    /// The 2 in the room `room`, the name to be dragged. With `scale` a millimetre is so many points, and without it the 2 are as large
    /// as there is room. Gives whether it has drawn them.
    pub(super) fn stage_both(&mut self, ui: &mut Ui, room: Rect, scale: Option<f32>, joined: &egui::TextureHandle) -> bool {
        // Once it is saved it stays as it is.
        let ready = self.work.is_none() && self.view == View::Look;
        let Some(hoop) = self.machine.as_ref().map(|machine| machine.hoop) else { return false };
        let Some(together) = &mut self.together else { return false };
        let (Some(both), Some(drawn), turn) = (&together.both, &together.drawn, together.turn) else { return false };
        let (hoop, picture, name) = (Beside::room(self.border, hoop, turn), both.picture.size, both.name.size);
        // How it lies when nobody drags: the box round both in the middle.
        let (middle, whole) = around(picture, name, both.at);
        // A border is as far from it on every side.
        let whole = if self.border.is_some() { both.joined.size } else { turned(whole, turn) };
        let [wide, tall] = whole.map(|side| side + 2.0 * MARGIN);
        let scale = scale.unwrap_or_else(|| (room.width() / wide).min(room.height() / tall));
        let still = Dragged { origin: room.center() - Vec2::from(rotated(middle, turn)) * scale, scale, hand: both.at, at: both.at };
        let now = together.dragged.unwrap_or(still);
        let place = |at: [f32; 2], size: [f32; 2]| {
            let size = turned(size, turn).map(|side| (side + 2.0 * MARGIN) * now.scale);
            Rect::from_center_size(now.origin + Vec2::from(rotated(at, turn)) * now.scale, size.into())
        };
        if together.dragged.is_some() {
            let [first, second] = drawn;
            picture_turned(ui.painter(), place([0.0, 0.0], picture), first, turn);
            picture_turned(ui.painter(), place(now.at, name), second, turn);
        } else {
            let whole = Rect::from_center_size(room.center(), vec2(wide, tall) * now.scale);
            crate::look::picture(ui.painter(), whole, joined, 0);
        }
        // The name sews over the picture, so the box round it can be anywhere in it.
        let grip = place(now.at, name).expand(4.0);
        let response = ui.interact(grip, ui.scope_id().with("name"), if ready { Sense::click_and_drag() } else { Sense::hover() });
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ready, format!("The name {}, to drag", together.name.words)));
        if ready && response.hovered() || response.dragged() || response.has_focus() || together.dragged.is_some() {
            stitched(ui.painter(), grip, 8.0, Stroke::new(2.5, GOLD), 0.0);
            let handle = Rect::from_center_size(grip.center_top(), vec2(96.0, 28.0));
            ui.painter().rect_filled(handle, 14.0, GOLD);
            words(ui.painter(), handle.center(), egui::Align2::CENTER_CENTER, "Drag me", 16.0, true, INK);
        }
        if response.dragged() {
            let [dx, dy] = rotated((response.drag_delta() / now.scale).into(), (360 - turn) % 360);
            let hand = [now.hand[0] + dx, now.hand[1] + dy];
            together.dragged = Some(Dragged { hand, at: held(hand, picture, name, hoop), ..now });
        }
        let mut to = response.drag_stopped().then_some(now.at);
        if ready && response.has_focus() {
            let keys = [
                (egui::Key::ArrowLeft, [-NUDGE, 0.0]),
                (egui::Key::ArrowRight, [NUDGE, 0.0]),
                (egui::Key::ArrowUp, [0.0, -NUDGE]),
                (egui::Key::ArrowDown, [0.0, NUDGE]),
            ];
            ui.memory_mut(|memory| {
                let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
                memory.set_focus_lock_filter(response.id, filter);
            });
            for (key, by) in keys {
                if ui.input(|input| input.key_pressed(key)) {
                    let [dx, dy] = rotated(by, (360 - turn) % 360);
                    to = Some([now.at[0] + dx, now.at[1] + dy]);
                }
            }
        }
        response.on_hover_cursor(egui::CursorIcon::Grab);
        if let Some(at) = to {
            self.move_name(ui.ctx(), Spot::At(at));
        }
        true
    }
}

/// `sewn` as it was planned, before other threads were put in.
fn in_its_own_threads(sewn: Sewn) -> Sewn {
    let planned = sewn.planned.clone();
    Sewn { file: planned.file, threads: planned.threads, trims: planned.trims, ..sewn }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use std::path::Path;
    use std::sync::mpsc::channel;

    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT as _, Queryable as _};

    use super::*;
    use crate::app::tests::{app, press, red, sewn};
    use crate::stitch::{Edge, Letters};

    /// The app with a picture 100 by 50 mm open and the name Rex put under it, the 2 joined.
    fn with_a_name(folder: &Path) -> Harness<'static, App> {
        let mut harness = app(folder);
        harness.run_steps(3);
        press(&mut harness, "A machine");
        press(&mut harness, "Open a picture");
        (harness.state_mut().work, harness.state_mut().sewn) = (None, Some(sewn()));
        harness.run_steps(3);
        press(&mut harness, "Add a name");
        harness.get_by_label("What name goes with it?");
        assert!(harness.get_by_role(egui::accesskit::Role::MultilineTextInput).is_focused(), "a person types at once");
        harness.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text("Rex");
        harness.run_steps(1);
        press(&mut harness, "Handwriting");
        joined(&mut harness, |_| ());
        harness
    }

    /// Has the 2 come joined as they are asked for now, once `change` has been made to them.
    fn joined(harness: &mut Harness<'static, App>, change: impl Fn(&mut Both)) {
        let name = harness.state().together.as_ref().unwrap().name.clone();
        let letters = Letters { height: 20.0, heights: [10.0, 30.0], lacking: false };
        let rex = Sewn { size: [40.0, 20.0], letters: Some(letters), ..sewn() };
        let at = name.spot.of([100.0, 50.0], [40.0, 20.0], [130.0, 180.0]);
        let (_, size) = around([100.0, 50.0], [40.0, 20.0], at);
        let mut both = Both {
            threads: Vec::new(),
            joined: Sewn { size, ..sewn() },
            shown: [sewn().picture, sewn().picture],
            picture: sewn(),
            name: rex,
            at,
            thread: [1, 2, 3],
            size: None,
            border: harness.state().border,
            made_smaller: false,
            thick: false,
        };
        change(&mut both);
        let (send, receive) = channel();
        send.send(Answer::Both(Ok(Box::new(both)))).unwrap();
        (harness.state_mut().work, harness.state_mut().trouble) = (Some(receive), None);
        harness.run_steps(3);
    }

    fn spot(harness: &Harness<'static, App>) -> Spot {
        harness.state().together.as_ref().unwrap().name.spot
    }

    #[test]
    fn a_name_goes_with_a_picture_is_saved_with_it_and_comes_off_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        assert_eq!((harness.state().view, spot(&harness)), (View::Look, Spot::Below));
        harness.get_by_label("My cat and Rex");
        harness.get_by_label("Both: 100 × 75 mm, 12,345 stitches");
        harness.get_by_label("1.6 × 0.8 in");
        press(&mut harness, "Save to USB stick");
        harness.get_by_label("Saved");
        assert!(harness.get_by_label_contains("to drag").accesskit_node().is_disabled(), "what is saved stays as it is");
        harness.state_mut().view = View::Look;
        harness.run_steps(2);
        press(&mut harness, "Take the name off");
        harness.get_by_label("My cat");
        assert!(harness.state().together.is_none() && harness.state().sewn.as_ref().unwrap().size == [100.0, 50.0]);
    }

    /// Presses `button`, and has the 2 come joined with the `border` it asks for.
    fn bordered(harness: &mut Harness<'static, App>, button: &str, border: Option<Border>) {
        let before = harness.state().border;
        press(harness, button);
        // There is no `stitch` here to join them, and until it has they keep the border they had.
        for _ in 0..200 {
            if harness.state().trouble.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            harness.run_steps(1);
        }
        assert!(harness.state().trouble.is_some() && harness.state().border == before, "{button}");
        harness.state_mut().border = border;
        joined(harness, |both| both.joined.size = [120.0, 120.0]);
        assert_eq!(harness.state().border, border, "{button}");
    }

    #[test]
    fn a_border_goes_round_the_picture_and_its_name_and_comes_off_again() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        bordered(&mut harness, "Make it a patch", Some(Border::of(Edge::AroundIt)));
        bordered(&mut harness, "Circle", Some(Border::of(Edge::Circle)));
        bordered(&mut harness, "Take the border off", None);
        // Without the name the border goes round the picture alone, which is planned with it.
        bordered(&mut harness, "Make it a patch", Some(Border::of(Edge::AroundIt)));
        press(&mut harness, "Take the name off");
        assert!(harness.state().together.is_none() && harness.state().border == Some(Border::of(Edge::AroundIt)) && harness.state().sewn.is_none());
        crate::app::tests::answer(&mut harness, sewn());
        // A patch that gets a name keeps its border, and taken off again it is there as it was.
        press(&mut harness, "Add a name");
        harness.get_by_role(egui::accesskit::Role::MultilineTextInput).type_text("Rex");
        harness.run_steps(1);
        press(&mut harness, "Handwriting");
        joined(&mut harness, |_| ());
        press(&mut harness, "Take the name off");
        assert!(harness.state().border == Some(Border::of(Edge::AroundIt)) && harness.state().sewn.is_some());
    }

    #[test]
    fn another_hoop_keeps_the_name_and_the_border_round_both() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        bordered(&mut harness, "Make it a patch", Some(Border::of(Edge::AroundIt)));
        let (ctx, machine) = (egui::Context::default(), crate::app::tests::machine());
        harness.state_mut().choose(&ctx, machine);
        crate::app::tests::answer(&mut harness, sewn());
        assert_eq!((harness.state().border, harness.state().name_beside()), (Some(Border::of(Edge::AroundIt)), Some("Rex")));
    }

    #[test]
    fn back_leads_from_the_2_to_the_letters_and_then_to_the_picture_alone() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Names && harness.state().typed.words().as_deref() == Some("Rex"));
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Look && harness.state().together.is_none() && harness.state().sewn.is_some());
        press(&mut harness, "Back");
        assert!(harness.state().view == View::Start && harness.state().design.is_none());
    }

    #[test]
    fn a_name_moves_by_a_button_by_hand_and_by_the_arrow_keys() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        press(&mut harness, "Above");
        assert_eq!(spot(&harness), Spot::Above);
        joined(&mut harness, |_| ());
        // It lies 40 mm above the middle of the picture. By hand it goes to the right and up.
        let from = harness.get_by_label_contains("to drag").rect().center();
        harness.drag_at(from);
        harness.run_steps(1);
        for step in 1..=4 {
            harness.hover_at(from + vec2(12.0, -9.0) * step as f32);
            harness.run_steps(1);
        }
        assert!(harness.state().together.as_ref().unwrap().dragged.is_some(), "it follows the hand");
        harness.drop_at(from + vec2(48.0, -36.0));
        harness.run_steps(2);
        let Spot::At([x, y]) = spot(&harness) else { unreachable!("it isn't where it was dragged") };
        assert!(x > 2.0 && y < -42.0 && (x / (-40.0 - y) - 48.0 / 36.0).abs() < 0.05, "{x} {y}");
        joined(&mut harness, |_| ());
        assert!(harness.state().together.as_ref().unwrap().dragged.is_none());
        harness.get_by_label_contains("to drag").focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::ArrowLeft);
        harness.run_steps(2);
        let Spot::At([left, same]) = spot(&harness) else { unreachable!("it isn't where it was dragged") };
        assert!((x - left - NUDGE).abs() < 0.01 && (same - y).abs() < 0.01, "{left} {same}");
    }

    #[test]
    fn the_name_and_the_picture_each_have_a_size() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        press(&mut harness, "Bigger");
        // 40 mm long with capitals 20 mm tall: 10 mm longer they are 25 mm tall.
        assert_eq!(harness.state().together.as_ref().unwrap().name.height, Some(25.0));
        joined(&mut harness, |_| ());
        press(&mut harness, "The picture");
        harness.get_by_label("3.9 × 2.0 in");
        press(&mut harness, "Smaller");
        assert!(harness.state().size.is_some_and(|size| size < 129.0), "{:?}", harness.state().size);
        joined(&mut harness, |both| (both.made_smaller, both.thick) = (true, true));
        harness.get_by_label_contains("to make room");
        harness.get_by_label_contains("sews stiff");
        press(&mut harness, "Turn");
        assert_eq!(harness.state().together.as_ref().unwrap().turn, 90);
    }

    #[test]
    fn a_thread_picked_for_the_name_is_the_name_s_alone() {
        let folder = tempfile::tempdir().unwrap();
        let mut harness = with_a_name(folder.path());
        // The picture has the same thread, and keeps it.
        press(&mut harness, "The name: Dark blue");
        press(&mut harness, "Carmine");
        assert_eq!((harness.state().together.as_ref().unwrap().name.thread.clone(), harness.state().asked.len()), (Some(red()), 0));
        joined(&mut harness, |both| both.thread = [200, 0, 0]);
        // From the list, which is further down, it is the picture's that changes.
        harness.state_mut().picking = sewn().threads.first().cloned();
        harness.run_steps(3);
        press(&mut harness, "Carmine");
        assert_eq!(harness.state().asked.len(), 1);
    }

    #[test]
    fn a_turn_takes_right_to_down() {
        assert_eq!([0, 90, 180, 270].map(|turn| rotated([3.0, 1.0], turn)), [[3.0, 1.0], [-1.0, 3.0], [-3.0, -1.0], [1.0, -3.0]]);
    }
}
