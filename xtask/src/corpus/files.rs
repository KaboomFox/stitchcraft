//! `cargo xtask corpus --font-files`: the font files of M15's corpus (ADR-0021, `docs/src/design/fonts.md`).
//!
//! **2 pins, file by file.** [`GOOGLE`] names the OFL families on Google Fonts that Ink/Stitch's fonts were
//! digitized from, each file with its SHA-256. [`CRAFT`] names storytold/craft-fonts at a commit and the
//! SHA-256 of its manifest of Latin fonts, and the manifest gives each font file's sum. Neither repository is
//! fetched whole, as the Ink/Stitch corpus is: google/fonts holds thousands of families, and craft-fonts' CJK
//! fonts are most of its size. So each file is fetched alone from GitHub's raw files at the pinned commit.
//!
//! **Checked before it is kept.** A file is fetched beside its place, its sum checked, and only then moved
//! into place. A file whose sum differs isn't kept, and the fetch fails with `SC-E1120`. A file in place is
//! checked on every run, and fetched again when its sum differs, so a damaged cache mends itself.
//!
//! **No network is a skip, outside CI** ([`Fetched::Offline`]). A computer that can't reach GitHub can still
//! run every other gate, and the cases that need the fonts skip and say so. In CI, which fetches them, it is
//! an error ([`run`]). An address that answers with an error is always an error: the pin is wrong.

use std::path::{Path, PathBuf};
use std::process::Command;

use stitchcraft_core::diag::{Code, Diagnostic};

use super::Pin;
use crate::util;

/// The Google fonts that Ink/Stitch's fonts were digitized from, relative to the repository root.
pub const GOOGLE: &str = "conformance/inkstitch/source-fonts.toml";
/// craft-fonts' Latin fonts: the commit and the manifest's SHA-256.
pub const CRAFT: &str = "conformance/inkstitch/craft-fonts.toml";

/// A file to fetch: its path in its repository and its SHA-256.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// The path, with `/` separators, relative to the repository's root.
    pub path: String,
    /// Its SHA-256, in lower-case hexadecimal.
    pub sha256: String,
}

/// A family of the Google pin: its name, the Ink/Stitch fonts made from it, and its files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    /// The family's name on Google Fonts.
    pub name: String,
    /// The folders of the Ink/Stitch fonts digitized from it.
    pub inkstitch: Vec<String>,
    /// Its font files and its licence.
    pub files: Vec<File>,
}

/// craft-fonts' pin: the commit, its manifest's path and SHA-256, and the families that are test fonts only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Craft {
    /// The repository and the commit; its `sha256` is the manifest's.
    pub pin: Pin,
    /// The manifest's path in the repository.
    pub manifest: String,
    /// The families the owner allowed as test fonts only.
    pub test_only: Vec<String>,
}

/// A font file of craft-fonts' manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    /// Its family.
    pub family: String,
    /// Its style, such as `Regular` or `Variable`.
    pub style: String,
    /// Its path and the sum the manifest gives it.
    pub file: File,
}

/// What a fetch came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fetched {
    /// Every file is in place and checked: the folder, how many files, how many bytes.
    Done(PathBuf, usize, u64),
    /// The network couldn't be reached: what curl said.
    Offline(String),
}

fn is_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

/// A path that stays inside the folder it is joined to: relative, with no empty, `.` or `..` part.
fn is_inside(path: &str) -> bool {
    !path.is_empty() && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..") && !path.contains('\\')
}

fn file(path: &str, sha256: &str, pin: &str) -> Result<File, String> {
    if !is_inside(path) {
        return Err(format!("{pin}: the path `{path}` leaves its folder"));
    }
    if !is_hex(sha256, 64) {
        return Err(format!("{pin}: the sha256 `{sha256}` of {path} is not 64 lower-case hexadecimal digits"));
    }
    Ok(File { path: path.to_string(), sha256: sha256.to_string() })
}

/// The repository and commit of a pin's `text`, with the `sha256` field `sum` gives (craft-fonts' manifest's).
fn pin_of(text: &str, name: &str, sum: &str) -> Result<(Pin, toml::Table), String> {
    let table: toml::Table = toml::from_str(text).map_err(|e| format!("{name}: {e}"))?;
    let field = |key: &str| table.get(key).and_then(toml::Value::as_str).map(str::to_string).ok_or(format!("{name}: no `{key}`"));
    let pin = Pin { repository: field("repository")?, commit: field("commit")?, sha256: sum.to_string() };
    let text = format!("repository = {:?}\ncommit = {:?}\nsha256 = {:?}\n", pin.repository, pin.commit, pin.sha256);
    let pin = Pin::parse(&text).map_err(|e| e.replacen(super::PIN, name, 1))?;
    Ok((pin, table))
}

/// The Google pin in `text`: the repository at its commit, and each family.
pub fn google(text: &str) -> Result<(Pin, Vec<Family>), String> {
    let (pin, table) = pin_of(text, GOOGLE, &"0".repeat(64))?;
    let strings = |value: Option<&toml::Value>| -> Vec<String> {
        value.and_then(toml::Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    let families = table.get("family").and_then(toml::Value::as_array).ok_or(format!("{GOOGLE}: no `[[family]]`"))?;
    let families = families
        .iter()
        .map(|family| {
            let name = family.get("name").and_then(toml::Value::as_str).ok_or(format!("{GOOGLE}: a family without a `name`"))?;
            let files = family.get("files").and_then(toml::Value::as_array).ok_or(format!("{GOOGLE}: {name} has no `files`"))?;
            let files = files
                .iter()
                .map(|f| {
                    let get = |key: &str| f.get(key).and_then(toml::Value::as_str).ok_or(format!("{GOOGLE}: a file of {name} without `{key}`"));
                    file(get("path")?, get("sha256")?, GOOGLE)
                })
                .collect::<Result<Vec<File>, String>>()?;
            Ok(Family { name: name.to_string(), inkstitch: strings(family.get("inkstitch")), files })
        })
        .collect::<Result<Vec<Family>, String>>()?;
    Ok((pin, families))
}

/// craft-fonts' pin in `text`.
pub fn craft(text: &str) -> Result<Craft, String> {
    let table: toml::Table = toml::from_str(text).map_err(|e| format!("{CRAFT}: {e}"))?;
    let sum = table.get("sha256").and_then(toml::Value::as_str).ok_or(format!("{CRAFT}: no `sha256`"))?;
    let (pin, table) = pin_of(text, CRAFT, sum)?;
    let manifest = table.get("manifest").and_then(toml::Value::as_str).ok_or(format!("{CRAFT}: no `manifest`"))?;
    if !is_inside(manifest) {
        return Err(format!("{CRAFT}: the path `{manifest}` leaves its folder"));
    }
    let test_only = table
        .get("test-only")
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    Ok(Craft { pin, manifest: manifest.to_string(), test_only })
}

/// The font files craft-fonts' manifest `text` lists: one per line, 8 fields apart by ` | `, the family,
/// the style, the file and the SHA-256 the 1st, 2nd, 3rd and 7th. `#` starts a comment line.
pub fn manifest(text: &str) -> Result<Vec<Listed>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .map(|(n, line)| {
            let fields: Vec<&str> = line.split('|').map(str::trim).collect();
            let [family, style, path, _, _, _, sum, _] = fields[..] else {
                return Err(format!("the manifest's line {}: {} fields, and a line has 8", n + 1, fields.len()));
            };
            Ok(Listed { family: family.to_string(), style: style.to_string(), file: file(path, sum, "the manifest")? })
        })
        .collect()
}

/// The address of `path` at `commit` in GitHub's raw files of `repository`, with `[`, `]`, `%` and spaces
/// written as escapes (variable fonts on Google Fonts are named like `Roboto[wdth,wght].ttf`).
pub fn raw(pin: &Pin, path: &str) -> String {
    let path: String = path
        .chars()
        .map(|c| match c {
            '[' => "%5B".to_string(),
            ']' => "%5D".to_string(),
            ' ' => "%20".to_string(),
            '%' => "%25".to_string(),
            c => c.to_string(),
        })
        .collect();
    let name = pin.repository.strip_prefix("https://github.com/").unwrap_or(&pin.repository);
    format!("https://raw.githubusercontent.com/{name}/{}/{path}", pin.commit)
}

/// The exit codes of curl that say the network can't be reached: the proxy's or host's name not found (5,
/// 6), no connection (7), a timeout (28), and a connection that broke while receiving (56).
const OFFLINE: [i32; 5] = [5, 6, 7, 28, 56];

/// `url` fetched to `to` by curl: `Ok(None)` when it is there, `Ok(Some(said))` when the network can't be
/// reached, and an error for any other failure.
fn curl(url: &str, to: &Path) -> Result<Option<String>, String> {
    let mut curl = Command::new("curl");
    curl.args([
        "--fail",
        "--silent",
        "--show-error",
        "--globoff",
        "--location",
        "--retry",
        "2",
        "--connect-timeout",
        "20",
        "--noproxy",
        "localhost,127.0.0.1",
    ]);
    let output = curl.arg("--output").arg(to).arg(url).output().map_err(|e| format!("curl: {e}"))?;
    let said = String::from_utf8_lossy(&output.stderr).trim().to_string();
    match output.status.code() {
        Some(0) => Ok(None),
        Some(code) if OFFLINE.contains(&code) => Ok(Some(format!("curl {url}: {said} (exit {code})"))),
        code => Err(format!("`curl {url}` failed ({}): {said}", code.map_or("a signal".to_string(), |c| format!("exit {c}")))),
    }
}

/// The error a file whose sum differs from its pin's gives.
pub fn not_pinned(path: &str, url: &str, got: &str, pinned: &str) -> String {
    let message = format!("{path} ({url}) has the SHA-256 {got}, and its pin gives {pinned}; it isn't kept");
    Diagnostic::new(Code::FontFileNotPinned, message).to_string()
}

/// `files` fetched into `dir` from `url` of each path where they aren't in place yet, each checked against
/// its sum before it is kept.
pub fn fetch(files: &[File], dir: &Path, url: &dyn Fn(&str) -> String) -> Result<Fetched, String> {
    let mut bytes = 0;
    for file in files {
        let place = dir.join(&file.path);
        let has = |path: &Path| -> Result<Option<String>, String> { if path.is_file() { super::sha256(path).map(Some) } else { Ok(None) } };
        if has(&place)?.as_deref() != Some(file.sha256.as_str()) {
            let parent = place.parent().unwrap_or(dir);
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            let partial = place.with_file_name(format!("{}.part", place.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()));
            let address = url(&file.path);
            if let Some(said) = curl(&address, &partial)? {
                let _ = std::fs::remove_file(&partial); // A file curl may have begun is never kept.
                return Ok(Fetched::Offline(said));
            }
            let got = has(&partial)?.unwrap_or_default();
            if got != file.sha256 {
                std::fs::remove_file(&partial).map_err(|e| format!("{}: {e}", partial.display()))?;
                if place.is_file() {
                    std::fs::remove_file(&place).map_err(|e| format!("{}: {e}", place.display()))?;
                }
                return Err(not_pinned(&file.path, &address, &got, &file.sha256));
            }
            std::fs::rename(&partial, &place).map_err(|e| format!("{}: {e}", place.display()))?;
        }
        bytes += std::fs::metadata(&place).map_err(|e| format!("{}: {e}", place.display()))?.len();
    }
    Ok(Fetched::Done(dir.to_path_buf(), files.len(), bytes))
}

/// craft-fonts' manifest fetched and checked, then the files it lists.
pub fn fetch_craft(craft: &Craft, cache: &Path, url: &dyn Fn(&str) -> String) -> Result<(Fetched, Vec<Listed>), String> {
    let dir = cache.join(craft.pin.folder());
    let manifest = File { path: craft.manifest.clone(), sha256: craft.pin.sha256.clone() };
    if let Fetched::Offline(said) = fetch(std::slice::from_ref(&manifest), &dir, url)? {
        return Ok((Fetched::Offline(said), Vec::new()));
    }
    let listed = self::manifest(&util::read(&dir.join(&craft.manifest))?)?;
    let files: Vec<File> = listed.iter().map(|l| l.file.clone()).collect();
    Ok((fetch(&files, &dir, url)?, listed))
}

/// What `cargo xtask corpus --font-files` says of a skip, and whether it fails: in CI, where `CI` is set, it
/// does.
pub fn skipped(said: &str, ci: bool) -> Result<String, String> {
    let line = format!("font files: skipped, the network can't be reached, and cases that need them skip: {said}");
    if ci { Err(format!("{line}. CI fetches the font files, so this fails there")) } else { Ok(line) }
}

/// Whether the variable `CI`, as `value` gives it, says the run is CI's: set, and neither empty nor `false`.
fn in_ci(value: Option<&str>) -> bool {
    value.is_some_and(|v| !v.is_empty() && v != "false")
}

/// `cargo xtask corpus --font-files`: fetches both pins' files where they aren't in place, says what the
/// cache holds, and reads each font file in it with the glyph outlines.
pub fn run() -> Result<(), String> {
    let root = util::root();
    let cache = super::cache()?;
    let ci = in_ci(std::env::var("CI").ok().as_deref());
    let (google, families) = google(&util::read(&root.join(GOOGLE))?)?;
    let files: Vec<File> = families.iter().flat_map(|f| f.files.clone()).collect();
    let url = |path: &str| raw(&google, path);
    match fetch(&files, &cache.join(google.folder()), &url)? {
        Fetched::Done(dir, n, bytes) => println!(
            "font files: {} at {}, {} families that {} Ink/Stitch fonts were made from, {n} files, {:.1} MB in {}",
            google.repository,
            google.short(),
            families.len(),
            families.iter().map(|f| f.inkstitch.len()).sum::<usize>(),
            bytes as f64 / 1e6,
            dir.display()
        ),
        Fetched::Offline(said) => {
            println!("{}", skipped(&said, ci)?);
            return Ok(());
        }
    }
    let craft = craft(&util::read(&root.join(CRAFT))?)?;
    let url = |path: &str| raw(&craft.pin, path);
    match fetch_craft(&craft, &cache, &url)? {
        (Fetched::Done(dir, n, bytes), listed) => {
            let mut names: Vec<&str> = listed.iter().map(|l| l.family.as_str()).collect();
            names.dedup();
            println!(
                "font files: {} at {}, {} Latin families, {n} files, {:.1} MB in {}; test fonts only: {}",
                craft.pin.repository,
                craft.pin.short(),
                names.len(),
                bytes as f64 / 1e6,
                dir.display(),
                craft.test_only.join(", ")
            );
        }
        (Fetched::Offline(said), _) => println!("{}", skipped(&said, ci)?),
    }
    // Each file in place is read with the glyph outlines (REQ-FONT-037).
    let (paths, _) = super::read::corpus_files(&cache)?;
    let tally = super::read::read(&cache, &paths)?;
    println!("font files read: {}", tally.summary());
    if tally.failures.is_empty() { Ok(()) } else { Err(format!("font files that don't read:\n{}", tally.failures.join("\n"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of its own under the target folder, emptied.
    fn folder(name: &str) -> PathBuf {
        let dir = util::root().join("target/xtask-tests").join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A repository of 2 files on disk, which curl reads by `file://` addresses, and their pins.
    fn source(name: &str) -> (PathBuf, Vec<File>) {
        let src = folder(name).join("source");
        std::fs::create_dir_all(src.join("ofl/camp")).unwrap();
        std::fs::write(src.join("ofl/camp/Camp[wght].ttf"), b"not a font, a stand-in").unwrap();
        std::fs::write(src.join("ofl/camp/OFL.txt"), b"licence").unwrap();
        let sum = |path: &str| super::super::sha256(&src.join(path)).unwrap();
        let files = ["ofl/camp/Camp[wght].ttf", "ofl/camp/OFL.txt"].map(|p| File { path: p.to_string(), sha256: sum(p) }).to_vec();
        (src, files)
    }

    fn local(src: &Path) -> impl Fn(&str) -> String + '_ {
        move |path: &str| format!("file://{}/{}", src.display(), path.replace('[', "%5B").replace(']', "%5D"))
    }

    #[test]
    fn req_font_025_each_file_is_fetched_checked_and_then_kept() {
        let (src, files) = source("font-files-fetch");
        let dir = src.parent().unwrap().join("cache");
        let fetched = fetch(&files, &dir, &local(&src)).unwrap();
        assert_eq!(fetched, Fetched::Done(dir.clone(), 2, 29));
        assert_eq!(std::fs::read(dir.join("ofl/camp/OFL.txt")).unwrap(), b"licence");
        // In place and whole, a file isn't fetched again: the address isn't even tried.
        assert_eq!(fetch(&files, &dir, &|_: &str| "file:///nowhere".to_string()).unwrap(), Fetched::Done(dir.clone(), 2, 29));
        // A file in place that was damaged is fetched again.
        std::fs::write(dir.join("ofl/camp/OFL.txt"), b"lic").unwrap();
        assert_eq!(fetch(&files, &dir, &local(&src)).unwrap(), Fetched::Done(dir.clone(), 2, 29));
        assert_eq!(std::fs::read(dir.join("ofl/camp/OFL.txt")).unwrap(), b"licence");
        // An address that answers with an error is an error, and nothing is left beside the place.
        let gone = [File { path: "ofl/none/None.ttf".into(), sha256: "0".repeat(64) }];
        assert!(fetch(&gone, &dir, &local(&src)).unwrap_err().starts_with("`curl file://"), "curl's failure is said");
        assert!(!dir.join("ofl/none/None.ttf.part").exists() && !dir.join("ofl/none/None.ttf").exists());
    }

    #[test]
    fn diag_sc_e1120_a_file_that_is_not_the_one_pinned_is_not_kept() {
        let (src, mut files) = source("font-files-sum");
        let dir = src.parent().unwrap().join("cache");
        let pinned = files[1].sha256.clone();
        files[1].sha256 = "ab".repeat(32);
        let said = fetch(&files, &dir, &local(&src)).unwrap_err();
        let address = format!("file://{}/ofl/camp/OFL.txt", src.display());
        assert_eq!(
            said,
            format!("error SC-E1120: ofl/camp/OFL.txt ({address}) has the SHA-256 {pinned}, and its pin gives {}; it isn't kept", "ab".repeat(32))
        );
        // The first file, whose sum matched, is kept; the second is nowhere.
        assert!(dir.join("ofl/camp/Camp[wght].ttf").is_file());
        assert!(!dir.join("ofl/camp/OFL.txt").exists() && !dir.join("ofl/camp/OFL.txt.part").exists());
        // A file in place whose sum differs and that fetches no better is taken away too.
        std::fs::write(dir.join("ofl/camp/OFL.txt"), b"licence").unwrap();
        assert!(fetch(&files, &dir, &local(&src)).unwrap_err().starts_with("error SC-E1120: ofl/camp/OFL.txt"));
        assert!(!dir.join("ofl/camp/OFL.txt").exists());
    }

    #[test]
    fn req_font_026_without_the_network_the_fetch_is_a_skip_that_says_so_but_not_in_ci() {
        let (src, files) = source("font-files-offline");
        let dir = src.parent().unwrap().join("cache");
        // Port 9 of the computer itself refuses the connection (curl's exit 7), as a computer without the
        // network does.
        let said = match fetch(&files, &dir, &|path: &str| format!("http://127.0.0.1:9/{path}")).unwrap() {
            Fetched::Offline(said) => said,
            done => format!("{done:?}"),
        };
        assert!(said.starts_with("curl http://127.0.0.1:9/ofl/camp/Camp[wght].ttf: ") && said.ends_with("(exit 7)"), "{said}");
        assert!(!dir.join("ofl/camp").read_dir().unwrap().any(|_| true), "nothing is kept");
        let line = skipped("curl X: no route (exit 7)", false).unwrap();
        assert_eq!(line, "font files: skipped, the network can't be reached, and cases that need them skip: curl X: no route (exit 7)");
        assert_eq!(skipped("curl X: no route (exit 7)", true).unwrap_err(), format!("{line}. CI fetches the font files, so this fails there"));
        assert_eq!(OFFLINE, [5, 6, 7, 28, 56]);
        assert!(in_ci(Some("true")) && in_ci(Some("1")));
        assert!(!in_ci(None) && !in_ci(Some("")) && !in_ci(Some("false")));
    }

    #[test]
    fn req_font_025_craft_fonts_files_are_the_manifest_s_after_the_manifest_is_checked() {
        let src = folder("font-files-craft").join("source");
        std::fs::create_dir_all(src.join("fonts/lakeside")).unwrap();
        std::fs::write(src.join("fonts/lakeside/Lakeside-Regular.ttf"), b"stand-in").unwrap();
        let font = super::super::sha256(&src.join("fonts/lakeside/Lakeside-Regular.ttf")).unwrap();
        let text = format!(
            "# a comment | with | bars\n\nLakeside | Regular | fonts/lakeside/Lakeside-Regular.ttf | Latn | OFL-1.1 | fonts/lakeside/OFL.txt | {font} | https://example.org\n"
        );
        std::fs::write(src.join("fonts/latin-manifest.txt"), &text).unwrap();
        let sum = super::super::sha256(&src.join("fonts/latin-manifest.txt")).unwrap();
        let pin = format!(
            "repository = \"https://github.com/storytold/craft-fonts\"\ncommit = \"{}\"\nmanifest = \"fonts/latin-manifest.txt\"\nsha256 = \"{sum}\"\ntest-only = [\"Lakeside\"]\n",
            "1".repeat(40)
        );
        let craft = craft(&pin).unwrap();
        assert_eq!(craft.test_only, ["Lakeside"]);
        let cache = src.parent().unwrap().join("cache");
        let (fetched, listed) = fetch_craft(&craft, &cache, &local(&src)).unwrap();
        let dir = cache.join(format!("craft-fonts-{}", "1".repeat(40)));
        assert_eq!(fetched, Fetched::Done(dir, 1, 8));
        assert_eq!(
            listed,
            [Listed {
                family: "Lakeside".into(),
                style: "Regular".into(),
                file: File { path: "fonts/lakeside/Lakeside-Regular.ttf".into(), sha256: font }
            }]
        );
        // A manifest that isn't the one pinned is refused before any file it lists is read.
        std::fs::write(src.join("fonts/latin-manifest.txt"), text.replace("Regular", "Bold")).unwrap();
        let fresh = src.parent().unwrap().join("cache-2");
        assert!(fetch_craft(&craft, &fresh, &local(&src)).unwrap_err().starts_with("error SC-E1120: fonts/latin-manifest.txt"));
    }

    #[test]
    fn a_manifest_line_has_8_fields_and_paths_stay_in_their_folder() {
        let sum = "a".repeat(64);
        assert_eq!(manifest("A | B | f.ttf | c | d\n").unwrap_err(), "the manifest's line 1: 5 fields, and a line has 8");
        assert_eq!(
            manifest(&format!("A | B | ../f.ttf | c | d | e | {sum} | g")).unwrap_err(),
            "the manifest: the path `../f.ttf` leaves its folder"
        );
        for bad in ["/f.ttf", "a//f.ttf", "./f.ttf", "a\\f.ttf", ""] {
            assert!(!is_inside(bad), "{bad}");
        }
        assert!(is_inside("fonts/a/B[wght].ttf"));
        assert!(manifest("A | B | f.ttf | c | d | e | ABC | g").unwrap_err().contains("is not 64 lower-case hexadecimal digits"));
        assert_eq!(manifest("# only\n  # comments\n\n").unwrap(), []);
    }

    #[test]
    fn a_raw_address_names_the_commit_and_escapes_brackets() {
        let pin = Pin { repository: "https://github.com/google/fonts".into(), commit: "c".repeat(40), sha256: "0".repeat(64) };
        assert_eq!(
            raw(&pin, "ofl/roboto/Roboto[wdth,wght].ttf"),
            format!("https://raw.githubusercontent.com/google/fonts/{}/ofl/roboto/Roboto%5Bwdth,wght%5D.ttf", "c".repeat(40))
        );
        assert!(raw(&pin, "a b%.ttf").ends_with("/a%20b%25.ttf"));
    }

    #[test]
    fn the_repository_s_pins_read_and_name_what_the_design_counted() {
        let root = util::root();
        let (pin, families) = google(&util::read(&root.join(GOOGLE)).unwrap()).unwrap();
        assert_eq!(pin.short(), "5026800");
        assert_eq!(families.len(), 28);
        assert_eq!(families.iter().map(|f| f.inkstitch.len()).sum::<usize>(), 38);
        let fonts = families.iter().flat_map(|f| &f.files).filter(|f| !f.path.ends_with("OFL.txt")).count();
        assert_eq!(fonts, 45);
        assert!(families.iter().all(|f| f.files.iter().any(|f| f.path.ends_with("/OFL.txt"))), "each family has its licence");
        let craft = craft(&util::read(&root.join(CRAFT)).unwrap()).unwrap();
        assert_eq!((craft.pin.short(), craft.manifest.as_str()), ("16bbfc3", "fonts/latin-manifest.txt"));
        assert_eq!(craft.test_only, ["Source Sans 3", "Source Serif 4"]);
        let wrong = |from: &str, to: &str| google(&util::read(&root.join(GOOGLE)).unwrap().replacen(from, to, 1)).unwrap_err();
        assert!(wrong("5026800714d07231937d92eb4cceabf06e05d74e", "5026800").starts_with(&format!("{GOOGLE}: the commit `5026800`")));
        assert!(wrong("ofl/abrilfatface/OFL.txt", "../OFL.txt").ends_with("the path `../OFL.txt` leaves its folder"));
        assert_eq!(google("repository = \"https://github.com/a/b\"\ncommit = \"").unwrap_err().split(':').next(), Some(GOOGLE));
        assert_eq!(craft_err("manifest"), format!("{CRAFT}: no `manifest`"));
    }

    fn craft_err(leave_out: &str) -> String {
        let text = util::read(&util::root().join(CRAFT)).unwrap();
        let kept: String = text.lines().filter(|l| !l.starts_with(leave_out)).map(|l| format!("{l}\n")).collect();
        craft(&kept).unwrap_err()
    }
}
