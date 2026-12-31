//! A photo as an iPhone saves it, a HEIC file, opened as any other picture (roadmap step M16.8, `REQ-CLI-078`).
//!
//! **Why the system opens it.** A HEIC file holds its picture as a frame of HEVC video. Whoever ships a decoder of that may owe its patents' owners
//! a licence, and Apple and Microsoft have one. So StitchCraft ships none, and has the computer write the photo as a JPEG or PNG file: `sips` on macOS, and
//! on Windows the pictures' part of the system, through PowerShell. A Windows computer without the system's HEIC extensions can't, nor can
//! Linux, and the error says what to do on the phone (`SC-E0828`).
//!
//! **What is a HEIC file** is told by its bytes, whatever its name: phones, mail programs and people give such files a `.jpg` name too.
//!
//! **Upright.** The picture that `sips` writes keeps the photo's orientation, and the cut-out's reader turns it (`REQ-CLI-077`).

use std::env::consts::OS;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use stitchcraft_core::{Code, Diagnostic, Fix};

use crate::files::{self, Scratch};

/// The extensions a HEIC file has.
pub const EXTENSIONS: [&str; 2] = ["heic", "heif"];
/// The brands of files whose picture is HEVC (ISO/IEC 23008-12, annex B).
const BRANDS: [&[u8; 4]; 6] = [b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx"];
/// How many brands are looked at: a file names a few.
const MOST_BRANDS: usize = 32;

/// Whether `bytes` are a HEIC file: its first box is the one that names the file's brands, and one of them is HEVC's.
fn is_heic(bytes: &[u8]) -> bool {
    let Some(([a, b, c, d, kind @ ..], _)) = bytes.split_first_chunk::<8>() else { return false };
    let long = usize::try_from(u32::from_be_bytes([*a, *b, *c, *d])).unwrap_or(usize::MAX).min(bytes.len());
    let brands = bytes.get(8..long).unwrap_or_default();
    // The second is a version, and no brand.
    kind == b"ftyp" && brands.as_chunks::<4>().0.iter().take(MOST_BRANDS).enumerate().any(|(place, brand)| place != 1 && BRANDS.contains(&brand))
}

/// The picture in the file `bytes`: as it is, or of a HEIC file a JPEG or PNG file that the system makes of it. `SC-E0828` when it can't.
pub fn opened(bytes: Vec<u8>) -> Result<Vec<u8>, Diagnostic> {
    if is_heic(&bytes) { written_by(|photo, picture| program_of(OS, photo, picture), &bytes) } else { Ok(bytes) }
}

/// The program that writes the photo of the first file as a picture into the second, or none on an `os` that has no such program.
fn program_of(os: &str, photo: &Path, picture: &Path) -> Option<Command> {
    if os == "macos" {
        let mut sips = Command::new("/usr/bin/sips");
        // In the colours of a screen, since an iPhone's photo has more than those.
        sips.args(["-s", "format", "jpeg", "-s", "formatOptions", "best", "--matchTo", "/System/Library/ColorSync/Profiles/sRGB Profile.icc"]);
        sips.arg(photo).arg("--out").arg(picture);
        Some(sips)
    } else if os == "windows" {
        let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        let mut shell = Command::new(system.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
        shell.args(["-NoProfile", "-NonInteractive", "-Command", WINDOWS]);
        // The paths are no part of the script, whatever they are named.
        shell.env("STITCH_PHOTO", photo).env("STITCH_PICTURE", picture);
        Some(shell)
    } else {
        None
    }
}

/// What PowerShell runs: Windows reads the photo by what its bytes say, in the colours of a screen, and writes a PNG file.
const WINDOWS: &str = "$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName PresentationCore; \
    $photo = [IO.File]::OpenRead($env:STITCH_PHOTO); \
    $read = [Windows.Media.Imaging.BitmapDecoder]::Create($photo, 'None', 'OnLoad'); \
    $made = New-Object Windows.Media.Imaging.PngBitmapEncoder; \
    $made.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create([Windows.Media.Imaging.BitmapSource]$read.Frames[0])); \
    $picture = [IO.File]::Create($env:STITCH_PICTURE); $made.Save($picture); $picture.Close(); $photo.Close()";

/// The picture that the program `by` names writes of the photo `bytes`.
fn written_by(by: impl Fn(&Path, &Path) -> Option<Command>, bytes: &[u8]) -> Result<Vec<u8>, Diagnostic> {
    let scratch =
        Scratch::beside(&std::env::temp_dir().join("stitch-photo")).map_err(|e| unopened(&format!("no folder can be made for it ({e})")))?;
    let (photo, picture) = (scratch.path().join("photo.heic"), scratch.path().join("picture"));
    let Some(mut program) = by(&photo, &picture) else { return Err(unopened("this system has no program that does")) };
    std::fs::write(&photo, bytes).map_err(|e| unopened(&format!("it can't be written for the system ({e})")))?;
    let output = program.stdin(Stdio::null()).output().map_err(|e| unopened(&format!("the system's program didn't start ({e})")))?;
    match files::read_capped(&picture) {
        Ok(made) if output.status.success() && !made.is_empty() => Ok(made),
        _ => {
            let said = crate::trace::said(&output.stderr).unwrap_or_else(|| "it said nothing".to_string());
            Err(unopened(&format!("the system's program didn't read it: {said}")))
        }
    }
}

/// `SC-E0828`: the photo can't be opened here, and `why`.
fn unopened(why: &str) -> Diagnostic {
    let hint = "Mail the photo to yourself from the phone, which sends a JPEG file. Or on the phone choose Settings, Camera, Formats, Most Compatible, for the photos to come.";
    Diagnostic::new(Code::PhonePhotoUnopened, format!("This HEIC photo can't be opened on this computer: {why}."))
        .with_fix(Fix::Hint(hint.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The start of a file whose brands are `brands`, the second its version, with a box after it.
    fn file(brands: &[&[u8; 4]]) -> Vec<u8> {
        let long = u32::try_from(8 + 4 * brands.len()).unwrap();
        [&long.to_be_bytes()[..], b"ftyp", &brands.iter().copied().flatten().copied().collect::<Vec<u8>>(), b"\0\0\0\x08heicheic"].concat()
    }

    #[test]
    fn req_cli_078_a_heic_file_is_told_by_its_brands_whatever_its_name() {
        assert!(is_heic(&file(&[b"heic", b"\0\0\0\0", b"mif1", b"heic"])));
        assert!(is_heic(&file(&[b"mif1", b"\0\0\0\0", b"miaf", b"hevx"])), "by a brand it is compatible with");
        // An AVIF file, one whose version alone reads so, one whose next box does, and files of other kinds.
        for other in [
            file(&[b"avif", b"\0\0\0\0", b"mif1"]),
            file(&[b"mif1", b"heic"]),
            b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec(),
            b"ftyp".to_vec(),
            Vec::new(),
        ] {
            assert!(!is_heic(&other), "{other:?}");
            assert_eq!(opened(other.clone()), Ok(other), "it stays as it is");
        }
        // One that says it is longer than it is, is read as far as it goes.
        assert!(is_heic(b"\xff\xff\xff\xffftypheic"));
    }

    #[test]
    fn diag_sc_e0828_a_photo_the_system_cannot_open_says_what_to_do_on_the_phone() {
        let refused = |by: fn(&Path, &Path) -> Option<Command>| written_by(by, b"photo").unwrap_err();
        let none = refused(|_, _| None);
        assert!(none.code == Code::PhonePhotoUnopened && none.to_string().contains("this system has no program"), "{none}");
        assert!(matches!(&none.fix, Some(Fix::Hint(hint)) if hint.contains("Mail the photo")));
        let missing = refused(|_, _| Some(Command::new("no-such-program-of-stitch")));
        assert!(missing.to_string().contains("didn't start"), "{missing}");
        // A program that ends well and writes nothing: this one lists its own tests.
        let silent = refused(|_, _| {
            let mut own = Command::new(std::env::current_exe().ok()?);
            own.args(["--list", "no test has this name"]);
            Some(own)
        });
        assert!(silent.to_string().contains("didn't read it: it said nothing"), "{silent}");
    }

    #[test]
    fn req_cli_078_macos_and_windows_have_a_program_for_it_and_no_other_system_has() {
        let named =
            |os: &str| program_of(os, Path::new("a.heic"), Path::new("b")).map(|program| program.get_program().to_string_lossy().into_owned());
        assert!(named("macos").unwrap().ends_with("sips") && named("windows").unwrap().ends_with("powershell.exe"));
        assert_eq!(named("linux"), None);
    }

    #[cfg(unix)]
    #[test]
    fn req_cli_078_what_the_program_writes_is_the_picture_unless_it_fails_or_writes_nothing() {
        let run = |script: &'static str| {
            let by = move |photo: &Path, picture: &Path| {
                let mut shell = Command::new("/bin/sh");
                shell.args(["-c", script, "sh"]).arg(photo).arg(picture);
                Some(shell)
            };
            written_by(by, b"a photo")
        };
        assert_eq!(run(r#"cat "$1" > "$2""#).unwrap(), b"a photo");
        for wrong in [r#"cat "$1" > "$2"; echo no >&2; exit 1"#, r#": > "$2""#, "exit 0"] {
            assert_eq!(run(wrong).unwrap_err().code, Code::PhonePhotoUnopened, "{wrong}");
        }
    }

    /// The system's own program reads a PNG file as it reads a photo, by its bytes, and what it writes is that picture.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn the_system_writes_a_picture_that_stitch_reads() {
        let icon = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/icon.png")).unwrap();
        let made = written_by(|photo, picture| program_of(OS, photo, picture), &icon).unwrap();
        assert_ne!(made, icon);
        same(&icon, &made);
    }

    /// A photo in the iPhone's format, made here by the system from a picture of ours.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_heic_photo_opens() {
        let folder = stitchcraft_testkit::temp::TempDir::new("heic");
        let (from, to) = (folder.join("icon.png"), folder.join("photo.heic"));
        let icon = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/icon.png")).unwrap();
        std::fs::write(&from, &icon).unwrap();
        let said = Command::new("/usr/bin/sips").args(["-s", "format", "heic"]).arg(&from).arg("--out").arg(&to).output().unwrap();
        let photo = std::fs::read(&to).unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&said.stderr)));
        assert!(is_heic(&photo));
        same(&icon, &opened(photo).unwrap());
    }

    /// Whether 2 files hold one picture: of one size, and near in colour on average where the first is solid.
    #[cfg(any(target_os = "macos", windows))]
    fn same(a: &[u8], b: &[u8]) {
        let [a, b] = [a, b].map(|file| image::load_from_memory(file).unwrap().into_rgba8());
        assert_eq!(a.dimensions(), b.dimensions());
        let solid = a.pixels().zip(b.pixels()).filter(|(a, _)| a.0[3] == 255);
        let (count, apart) =
            solid.fold((0_u64, 0_u64), |(count, apart), (a, b)| (count + 3, apart + (0..3).map(|c| u64::from(a.0[c].abs_diff(b.0[c]))).sum::<u64>()));
        assert!(count > 1000 && apart < count * 12, "{apart} over {count}");
    }
}
