//! `cargo xtask installer PLATFORM --stitch FILE --app FILE OUT`: the folder that is packed into the simple app's installer, one file
//! for macOS and one for Windows (M16.2).
//!
//! **Why.** The app is for people who don't get on well with computers (`app/README.md`). It runs `stitch` and VectorCraft's
//! command line, and a person who has to find and place 2 more programs has already given up.
//!
//! **What is in it.** The programs lie beside each other, where the app looks for the other 2. For macOS the folder is an app of the
//! system, `StitchCraft.app`, and what isn't a program goes into its `Resources`, because the system's signatures allow nothing else
//! beside a program. For Windows it is the folder as it is installed, and `app/packaging/windows.iss` says how.
//!
//! **The fonts.** The app sews a name in the letterings `app/letterings.txt` names. Their fonts are fetched as the plug-ins' are
//! ([`corpus::own`]), and each goes with its licence.
//!
//! **What isn't written twice.** VectorCraft's program, the licences and the icon are the extension's (`extension.rs`).
//!
//! **Why a folder and not the file.** Each system has its own tool for the file. `.github/workflows/installer.yml` runs it there,
//! installs the result as a person would, and has the installed app sew a picture.

use std::path::{Path, PathBuf};

use tiny_skia::{Pixmap, PremultipliedColorU8};

use crate::extension::{self, CLI, Platform, Program};
use crate::{corpus, download, util};

/// The app, a workspace of its own.
const APP: Program = ("app", "stitchcraft-app");
/// The app's list of letterings: a font's folder and the name the app gives it on a line.
const LETTERINGS: &str = "app/letterings.txt";
/// The app's name for a person, which is also its program's.
const NAME: &str = "StitchCraft";
/// By which macOS knows the app, and where it keeps what the app remembers. It never changes.
const IDENTIFIER: &str = "io.github.kaboomfox.stitchcraft";
/// The oldest macOS VectorCraft's command line runs on, which the workflow builds the other 2 programs for.
const MACOS: &str = "11.0";
/// The sides of the icon's pictures in pixels. macOS has a name of 4 letters for each of the last 3.
const SIDES: [u32; 6] = [16, 32, 48, 128, 256, 512];

/// Writes the installer's folder for `platform` to `out`, which must not exist, around the programs `stitch` and `app`.
pub fn run(platform: Platform, stitch: &Path, app: &Path, out: &Path) -> Result<(), String> {
    if out.exists() {
        return Err(format!("{} is there already", util::rel(out)));
    }
    let (programs, rest) = match platform {
        Platform::Macos => (contents(out).join("MacOS"), contents(out).join("Resources")),
        Platform::Windows => (out.to_path_buf(), out.to_path_buf()),
    };
    let named = |name: &str| programs.join(format!("{name}{}", platform.suffix()));
    extension::copy(app, &named(NAME))?;
    extension::copy(stitch, &named("stitch"))?;
    let licences = rest.join("licences");
    let vectorcraft = extension::vectorcraft(platform, &licences.join("vectorcraft"))?;
    std::fs::rename(&vectorcraft, named("vectorcraft-cli")).map_err(|e| format!("{}: {e}", util::rel(&vectorcraft)))?;
    extension::licences(&licences, &[CLI, APP])?;
    let fonts = corpus::own(&util::root())?;
    for font in letterings()? {
        copy_font(&fonts.join(&font), &rest.join("fonts").join(&font))?;
    }
    let icon = Pixmap::decode_png(&extension::icon()?).map_err(|e| format!("the icon: {e}"))?;
    match platform {
        Platform::Macos => {
            extension::write(&rest.join("icon.icns"), &icns(&icon)?)?;
            extension::write(&contents(out).join("Info.plist"), info().as_bytes())?;
        }
        Platform::Windows => extension::write(&rest.join("icon.ico"), &ico(&icon)?)?,
    }
    println!("installer: {} is ready to pack", util::rel(out));
    Ok(())
}

/// The fonts of the app's letterings. One that isn't among those that may be shared is refused.
fn letterings() -> Result<Vec<String>, String> {
    let read = |list: &str| util::read(&util::root().join(list));
    let (letterings, shared) = (read(LETTERINGS)?, read(download::FONTS)?);
    let shared = download::listed(&shared);
    let font = |line: &str| {
        let font = line.split(' ').next().unwrap_or_default();
        if shared.contains(&font) { Ok(font.to_string()) } else { Err(format!("{LETTERINGS}: `{font}` isn't in {}", download::FONTS)) }
    };
    download::listed(&letterings).into_iter().map(font).collect()
}

/// Copies the font in the folder `from` to the folder `to`, with its licence. A font without one can't be shared.
fn copy_font(from: &Path, to: &Path) -> Result<(), String> {
    let files = util::every_file(from);
    if !files.iter().any(|file| corpus::is_licence(file)) {
        return Err(format!("the font in {} has no licence file, so no installer can hold it", from.display()));
    }
    for file in files {
        let inside = file.strip_prefix(from).map_err(|e| format!("{}: {e}", file.display()))?;
        extension::copy(&file, &to.join(inside))?;
    }
    Ok(())
}

/// The folder every part of a macOS app is in.
fn contents(out: &Path) -> PathBuf {
    out.join(format!("{NAME}.app")).join("Contents")
}

/// What macOS has to know about the app.
fn info() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let words = [
        ("CFBundleName", NAME),
        ("CFBundleDisplayName", NAME),
        ("CFBundleExecutable", NAME),
        ("CFBundleIdentifier", IDENTIFIER),
        ("CFBundleIconFile", "icon"),
        ("CFBundlePackageType", "APPL"),
        ("CFBundleInfoDictionaryVersion", "6.0"),
        ("CFBundleShortVersionString", version),
        ("CFBundleVersion", version),
        ("LSMinimumSystemVersion", MACOS),
        ("LSApplicationCategoryType", "public.app-category.graphics-design"),
        // Shown when macOS asks the person whether the app may use the stick.
        ("NSRemovableVolumesUsageDescription", "StitchCraft saves your design to the USB stick you choose."),
    ];
    let words: String = words.iter().map(|(key, value)| format!("\t<key>{key}</key>\n\t<string>{value}</string>\n")).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n{words}\t<key>NSHighResolutionCapable</key>\n\t<true/>\n</dict>\n</plist>\n"
    )
}

/// `icon` as an `.icns` file: 4 letters, the file's length, and then each picture as a PNG behind letters and a length of its own.
fn icns(icon: &Pixmap) -> Result<Vec<u8>, String> {
    let part = |name: &[u8; 4], inside: &[u8]| -> Result<Vec<u8>, String> {
        let length = u32::try_from(inside.len() + 8).map_err(|e| format!("the icon: {e}"))?;
        Ok([&name[..], &length.to_be_bytes(), inside].concat())
    };
    let mut pictures = Vec::new();
    for (name, side) in [(b"ic07", 128), (b"ic08", 256), (b"ic09", 512)] {
        pictures.extend(part(name, &png(icon, side)?)?);
    }
    part(b"icns", &pictures)
}

/// `icon` as an `.ico` file: how many pictures there are, where each one is, and then the pictures, each a PNG.
fn ico(icon: &Pixmap) -> Result<Vec<u8>, String> {
    let sides: Vec<u32> = SIDES.into_iter().filter(|side| *side <= 256).collect();
    let length = |bytes: usize| u32::try_from(bytes).map(u32::to_le_bytes).map_err(|e| format!("the icon: {e}"));
    let (mut list, mut pictures) = (vec![0, 0, 1, 0, u8::try_from(sides.len()).unwrap_or(0), 0], Vec::new());
    for side in &sides {
        let picture = png(icon, *side)?;
        // A side of 256 is written as 0.
        let across = u8::try_from(*side).unwrap_or(0);
        list.extend([across, across, 0, 0, 1, 0, 32, 0]);
        list.extend(length(picture.len())?);
        list.extend(length(6 + 16 * sides.len() + pictures.len())?);
        pictures.extend(picture);
    }
    Ok([list, pictures].concat())
}

/// `icon` as a PNG `side` pixels wide and tall. Each pixel is the mean of those it covers, so that thin threads don't drop out.
fn png(icon: &Pixmap, side: u32) -> Result<Vec<u8>, String> {
    let mut small = Pixmap::new(side, side).ok_or("the icon has no size")?;
    let covered = |place: u32, whole: u32| {
        let from = place * whole / side;
        from..((place + 1) * whole / side).max(from + 1)
    };
    let places = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
    for (pixel, (x, y)) in small.pixels_mut().iter_mut().zip(places) {
        let (mut sum, mut count) = ([0_u32; 4], 0);
        for from in covered(y, icon.height()).flat_map(|y| covered(x, icon.width()).filter_map(move |x| icon.pixel(x, y))) {
            for (sum, value) in sum.iter_mut().zip([from.red(), from.green(), from.blue(), from.alpha()]) {
                *sum += u32::from(value);
            }
            count += 1;
        }
        let [red, green, blue, alpha] = sum.map(|sum| u8::try_from(sum / count.max(1)).unwrap_or(u8::MAX));
        *pixel = PremultipliedColorU8::from_rgba(red, green, blue, alpha).ok_or("the icon's colours")?;
    }
    small.encode_png().map_err(|e| format!("the icon: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square of one see-through colour.
    fn square() -> Pixmap {
        let mut square = Pixmap::new(600, 600).unwrap();
        square.fill(tiny_skia::Color::from_rgba8(200, 100, 50, 128));
        square
    }

    #[test]
    fn the_app_s_letterings_are_fonts_that_may_be_shared() {
        assert!(letterings().unwrap().contains(&"pacificlo".to_string()));
    }

    #[test]
    fn a_font_goes_whole_with_its_licence_or_not_at_all() {
        let dir = stitchcraft_testkit::temp::TempDir::new("installer-font");
        let (from, to) = (dir.join("font"), dir.join("packed"));
        extension::write(&from.join("ltr/A.svg"), b"a").unwrap();
        assert!(copy_font(&from, &to).unwrap_err().contains("no licence file"));
        extension::write(&from.join("LICENSE"), b"free").unwrap();
        copy_font(&from, &to).unwrap();
        assert_eq!((std::fs::read(to.join("ltr/A.svg")).unwrap(), std::fs::read(to.join("LICENSE")).unwrap()), (b"a".to_vec(), b"free".to_vec()));
    }

    #[test]
    fn a_smaller_icon_keeps_its_colour() {
        for side in SIDES {
            let small = Pixmap::decode_png(&png(&square(), side).unwrap()).unwrap();
            assert_eq!((small.width(), small.height()), (side, side));
            assert!(small.pixels().iter().all(|pixel| *pixel == square().pixels()[0]), "{side}");
        }
    }

    #[test]
    fn a_windows_icon_points_at_each_of_its_pictures() {
        let icon = ico(&square()).unwrap();
        let number = |at: usize| u32::from_le_bytes(icon[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(icon[..6], [0, 0, 1, 0, 5, 0]);
        for entry in 0..5 {
            let at = 6 + 16 * entry;
            let picture = Pixmap::decode_png(&icon[number(at + 12)..number(at + 12) + number(at + 8)]).unwrap();
            assert_eq!(picture.width() % 256, u32::from(icon[at]));
        }
        assert_eq!(number(6 + 16 * 4 + 12) + number(6 + 16 * 4 + 8), icon.len());
    }

    #[test]
    fn a_macos_icon_is_as_long_as_it_says() {
        let icon = icns(&square()).unwrap();
        let length = |at: usize| u32::from_be_bytes(icon[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!((&icon[..4], length(4)), (&b"icns"[..], icon.len()));
        let mut at = 8;
        for side in [128, 256, 512] {
            assert_eq!(Pixmap::decode_png(&icon[at + 8..at + length(at + 4)]).unwrap().width(), side);
            at += length(at + 4);
        }
        assert_eq!(at, icon.len());
    }

    #[test]
    fn macos_starts_the_program_the_folder_holds() {
        assert!(info().contains(&format!("<key>CFBundleExecutable</key>\n\t<string>{NAME}</string>")));
        assert!(info().contains(env!("CARGO_PKG_VERSION")));
    }
}
