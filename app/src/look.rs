//! How the app looks: its colours, its letters, and the things it draws itself.
//!
//! **The design is the picture, and the rest keeps quiet.** The sewn design lies on cloth and is the largest and brightest thing in the
//! window. Round it are white, one blue and one gold, few words, and one filled button at a time: the next thing to do.

use std::sync::Arc;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontData, FontFamily, FontId, Painter, Pos2, Rect, Response, RichText, Sense, Shadow, Shape, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, pos2, vec2,
};

/// The cloth round a design in `stitch`'s picture, in millimetres on each side.
pub const MARGIN: f32 = 2.0;
/// The cloth `stitch` draws a design on.
pub const CLOTH: Color32 = Color32::from_rgb(244, 239, 230);
/// Words.
pub const INK: Color32 = Color32::from_rgb(0x1c, 0x27, 0x33);
/// Words that matter less, still 4.5 to 1 on cloth.
pub const QUIET: Color32 = Color32::from_rgb(0x5a, 0x64, 0x70);
/// The next thing to do.
pub const BLUE: Color32 = Color32::from_rgb(0x1f, 0x3a, 0x6e);
/// What is chosen, and where the keyboard is.
pub const GOLD: Color32 = Color32::from_rgb(0xf2, 0xb6, 0x32);
/// Edges.
pub const EDGE: Color32 = Color32::from_rgb(0xdd, 0xd6, 0xc9);
/// The family of the bold letters.
const BOLD: &str = "bold";

/// Where each system keeps the letters its own windows use: a file, and how heavy to set it where one file holds every weight. The app has
/// no font of its own, and without these it uses egui's, whose strokes are thin.
const LETTERS: [[(&str, Option<f32>); 2]; 4] = [
    [("/System/Library/Fonts/SFNS.ttf", Some(420.0)), ("/System/Library/Fonts/SFNS.ttf", Some(650.0))],
    [("C:\\Windows\\Fonts\\segoeui.ttf", None), ("C:\\Windows\\Fonts\\seguisb.ttf", None)],
    [("/usr/share/fonts/opentype/inter/Inter-Regular.otf", None), ("/usr/share/fonts/opentype/inter/Inter-SemiBold.otf", None)],
    [("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", None), ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", None)],
];

/// The bold letters.
pub fn bold_family() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Words in bold letters.
pub fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).size(size).color(INK).family(bold_family())
}

/// Words that matter less.
pub fn quiet(text: impl Into<String>) -> RichText {
    RichText::new(text).size(18.0).color(QUIET)
}

/// Sets the window's letters and colours, light whatever the computer's own are.
pub fn dress(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut fonts = egui::FontDefinitions::default();
    let usual = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let read = |(file, weight): (&str, Option<f32>)| {
        let mut data = FontData::from_owned(std::fs::read(file).ok()?);
        if let Some(weight) = weight {
            data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight)]);
        }
        Some(data)
    };
    let found = LETTERS.into_iter().find_map(|[plain, bold]| Some([read(plain)?, read(bold)?]));
    let mut found = found.into_iter().flatten();
    for (name, family) in [("plain letters", FontFamily::Proportional), ("bold letters", bold_family())] {
        let mut names = usual.clone();
        if let Some(data) = found.next() {
            fonts.font_data.insert(name.to_string(), Arc::new(data));
            names.insert(0, name.to_string());
        }
        fonts.families.insert(family, names);
    }
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|style| {
        for (text, size) in [(TextStyle::Body, 20.0), (TextStyle::Button, 20.0), (TextStyle::Heading, 34.0), (TextStyle::Small, 16.0)] {
            let heavy = matches!(text, TextStyle::Heading | TextStyle::Button);
            style.text_styles.insert(text, FontId::new(size, if heavy { bold_family() } else { FontFamily::Proportional }));
        }
        style.visuals.override_text_color = Some(INK);
        style.spacing.item_spacing = vec2(12.0, 8.0);
        style.spacing.button_padding = vec2(20.0, 10.0);
        style.interaction.selectable_labels = false;
        for widget in [&mut style.visuals.widgets.hovered, &mut style.visuals.widgets.active] {
            widget.bg_stroke = Stroke::new(3.0, GOLD);
        }
        style.visuals.selection.stroke = Stroke::new(3.0, GOLD);
    });
}

/// The shadow of a card that lies on the cloth.
pub const SHADOW: Shadow = Shadow { offset: [0, 4], blur: 18, spread: 0, color: Color32::from_rgba_premultiplied(10, 9, 7, 30) };

/// The button for the next thing to do.
pub fn main_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE).size(21.0)).fill(BLUE).corner_radius(16)
}

/// A button for something else.
pub fn plain_button(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(INK).size(18.0)).fill(Color32::WHITE).stroke(Stroke::new(1.5, EDGE)).corner_radius(14)
}

/// A button without a box, for what is seldom needed.
pub fn link(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(BLUE).size(17.0)).fill(Color32::TRANSPARENT).stroke(Stroke::NONE)
}

/// A card `size` large that is pressed, named `name` for whoever can't see it. `draw` fills it.
pub fn card(ui: &mut Ui, size: Vec2, name: &str, draw: impl FnOnce(&Painter, Rect)) -> Response {
    let (place, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let raised = if response.hovered() || response.has_focus() { 1.0 } else { 0.0 };
    let place = place.translate(vec2(0.0, -2.0 * raised));
    let painter = ui.painter();
    painter.add(SHADOW.as_shape(place, 20));
    painter.rect_filled(place, 20.0, Color32::WHITE);
    draw(painter, place);
    let edge = if raised > 0.0 { Stroke::new(3.0, GOLD) } else { Stroke::new(1.0, EDGE) };
    painter.rect_stroke(place, 20.0, edge, StrokeKind::Inside);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Words drawn at `at`.
pub fn words(painter: &Painter, at: Pos2, align: Align2, text: &str, size: f32, heavy: bool, color: Color32) {
    let family = if heavy { bold_family() } else { FontFamily::Proportional };
    painter.text(at, align, text, FontId::new(size, family), color);
}

/// The picture of a sewn design as large as it fits in `place`, its corners `round`.
pub fn picture(painter: &Painter, place: Rect, drawn: &egui::TextureHandle, round: u8) {
    let [width, height] = drawn.resolution().map(|side| side as f32);
    let scale = (place.width() / width).min(place.height() / height);
    let at = Rect::from_center_size(place.center(), vec2(width, height) * scale);
    let whole = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    painter.add(egui::epaint::RectShape::filled(at, CornerRadius::same(round), Color32::WHITE).with_texture(drawn.id(), whole));
}

/// The picture of a sewn design in `place`, turned `turn` degrees to the right, in quarters.
pub fn picture_turned(painter: &Painter, place: Rect, drawn: &egui::TextureHandle, turn: u16) {
    let corners = [place.left_top(), place.right_top(), place.right_bottom(), place.left_bottom()];
    let mut seen = [pos2(0.0, 0.0), pos2(1.0, 0.0), pos2(1.0, 1.0), pos2(0.0, 1.0)];
    seen.rotate_right(usize::from(turn / 90) % 4);
    let mut mesh = egui::Mesh::with_texture(drawn.id());
    mesh.vertices = corners.into_iter().zip(seen).map(|(pos, uv)| egui::epaint::Vertex { pos, uv, color: Color32::WHITE }).collect();
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    painter.add(Shape::mesh(mesh));
}

/// A line of running stitches round `place`, `moved` along by so many points.
pub fn stitched(painter: &Painter, place: Rect, round: f32, stroke: Stroke, moved: f32) {
    let corners = [(place.right_top(), -90.0_f32), (place.right_bottom(), 0.0), (place.left_bottom(), 90.0), (place.left_top(), 180.0)];
    let inward = [vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0)];
    let mut path = Vec::new();
    for ((corner, from), inward) in corners.into_iter().zip(inward) {
        let centre = corner + inward * round;
        path.extend((0..=8).map(|part| centre + Vec2::angled((from + 90.0 * part as f32 / 8.0).to_radians()) * round));
    }
    path.extend(path.first().copied());
    painter.extend(Shape::dashed_line_with_offset(&path, stroke, &[14.0], &[8.0], moved));
}

/// A spool of thread `rgb` in `place`.
pub fn spool(painter: &Painter, place: Rect, rgb: [u8; 3]) {
    let [red, green, blue] = rgb;
    let thread = Color32::from_rgb(red, green, blue);
    let wood = Color32::from_rgb(0xd9, 0xbd, 0x93);
    let (width, height) = (place.width(), place.height());
    let end = vec2(width, height * 0.17);
    painter.rect_filled(Rect::from_min_size(place.left_top(), end), 3.0, wood);
    painter.rect_filled(Rect::from_min_size(pos2(place.left(), place.bottom() - end.y), end), 3.0, wood);
    let body = Rect::from_center_size(place.center(), vec2(width * 0.8, height * 0.7));
    painter.rect_filled(body, 3.0, thread);
    let shade = Color32::from_black_alpha(38);
    for turn in 1..6 {
        let y = egui::lerp(body.y_range(), turn as f32 / 6.0);
        painter.line_segment([pos2(body.left(), y + 1.0), pos2(body.right(), y - 1.0)], Stroke::new(1.0, shade));
    }
    painter.rect_stroke(body, 3.0, Stroke::new(1.0, Color32::from_black_alpha(50)), StrokeKind::Inside);
}

/// A hoop whose field is `field`, with the screw that closes it, and cloth in it.
pub fn hoop(painter: &Painter, field: Rect, cloth: Color32) {
    let thick = (field.width().min(field.height()) * 0.06).clamp(5.0, 15.0);
    let outside = field.expand(thick);
    let screw = Rect::from_center_size(pos2(outside.center().x, outside.top() - thick * 0.35), vec2(thick * 3.0, thick * 1.3));
    painter.rect_filled(screw, 3.0, Color32::from_rgb(0x8d, 0x95, 0x9c));
    painter.add(SHADOW.as_shape(outside, 24));
    painter.rect_filled(outside, 24.0, Color32::from_rgb(0xc3, 0xc9, 0xcd));
    painter.rect_stroke(outside, 24.0, Stroke::new(1.5, Color32::from_rgb(0x9f, 0xa8, 0xae)), StrokeKind::Inside);
    painter.rect_filled(field, 24.0 - thick * 0.6, cloth);
}

/// The weave of cloth over `place`.
pub fn weave(painter: &Painter, place: Rect, cloth: Color32) {
    painter.rect_filled(place, 0.0, cloth);
    let thread = Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 100, 70, 14));
    let count = |length: f32| (length / 5.0) as usize;
    for line in 0..=count(place.width()) {
        painter.vline(place.left() + line as f32 * 5.0, place.y_range(), thread);
    }
    for line in 0..=count(place.height()) {
        painter.hline(place.x_range(), place.top() + line as f32 * 5.0, thread);
    }
}
