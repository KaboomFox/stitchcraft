//! A drawing with grain, given to the whole command (`REQ-CLI-068`).

use super::{TempDir, given, png, stitch_calls, text};

/// Every command traces a grainy drawing without its grain and says so, unless it is told that the picture is a photo.
pub fn told_and_cleaned() {
    // Brown and white halves with a teal bar on the white, and between the halves a row of blends that is painted over without the
    // grain too (`REQ-CLI-042`). Each pixel is up to 4 levels off by a rule that looks like chance.
    let dir = TempDir::new("picture-grain");
    let own = |x: u32, y: u32| match (x, y) {
        (_, 0..80) => [59u8, 34, 24],
        (_, 80) => [90; 3],
        (40..120, 110..140) => [20, 79, 75],
        _ => [240; 3],
    };
    let grainy = image::RgbaImage::from_fn(160, 160, |x, y| {
        let off = u8::try_from((x * x * 7 + y * y * 13 + x * y * 5 + x * 3) % 9).unwrap();
        let [r, g, b] = own(x, y).map(|level| level + off - 4);
        image::Rgba([r, g, b, 255])
    });
    std::fs::write(dir.join("grainy.png"), png(&grainy)).unwrap();
    let said = |command: &str, options: &[&str]| {
        let output = if command == "plan" { "a.pes" } else { "a.svg" };
        let (out, calls) = stitch_calls(dir.path(), &[&[command, "grainy.png", "-o", output][..], options].concat(), None, &[]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
        (text(&out.stderr), calls)
    };
    for (command, options) in [("plan", &[][..]), ("plan", &["--style", "logo"]), ("expand", &[])] {
        let (said, calls) = said(command, options);
        let grain = "info SC-I1220: The picture has grain, each pixel a little off its colour by chance. Under it lies a flat drawing, so the \
                     grain was taken off before the trace.\n  hint: Compare the preview with the picture. If it is a photo, give --style photo.\n";
        assert!(
            said.starts_with("info SC-I1213: The picture is a flat drawing, so it was traced in 3 colours of its own") && said.contains(grain),
            "{said}"
        );
        let placed = image::load_from_memory(&given(&calls[0]).1).unwrap().into_rgba8();
        // The row of blends takes the colour of the half it is nearer.
        let clean = |x: u32, y: u32| if y == 80 { own(x, 0) } else { own(x, y) };
        let far = |x: u32, y: u32| placed.get_pixel(x, y).0.iter().zip(clean(x, y)).any(|(placed, own)| placed.abs_diff(own) > 2);
        assert_eq!((0..160).flat_map(|y| (0..160).map(move |x| (x, y))).filter(|(x, y)| far(*x, *y)).count(), 0, "{command}");
    }
    // Told to be a photo, it keeps its grain.
    let (said, _) = said("plan", &["--style", "photo"]);
    assert!(said.contains("info SC-I1208: The picture is a photo, ") && !said.contains("SC-I1220"), "{said}");
}
