//! Many files at once, the same design for each name of a list or in several sizes: what `stitch names` and `stitch plan --sizes` are
//! told, and what they make.
//!
//! **Why `stitch` does it.** A person has a name as they like it, alone or with a picture, and wants it for the rest of the family. So the
//! letters, the picture, the place and the border are those of the design that is open, and only the words are others. `stitch names`
//! makes them all or none, sets a name smaller that the hoop doesn't hold, and says which.

use std::ffi::OsStr;
use std::path::PathBuf;

use serde_json::Value;

use crate::stitch::{Border, Cloth, Face, Machine, NO_GLYPH, Picture, Programs, Trouble, folder, is_picture, items, lacking, read};

/// What the names are like.
#[derive(Clone, Debug)]
pub struct Like {
    /// The letters they are set in.
    pub face: Face,
    /// How tall the capitals are, in millimetres. A name that is too long is set smaller.
    pub height: Option<f32>,
    /// The threads they sew in, as `--thread` takes them.
    pub threads: Vec<String>,
    /// How far each design is turned in the hoop.
    pub turn: u16,
    /// The border of each.
    pub border: Option<Border>,
    /// Whether a loose line sews round each first.
    pub line: bool,
    /// The cloth whose colour isn't sewn.
    pub cloth: Option<Cloth>,
    /// The picture that goes with every name.
    pub beside: Option<Beside>,
}

/// A picture that goes with every name.
#[derive(Clone, Debug)]
pub struct Beside {
    /// Its machine file.
    pub file: Vec<u8>,
    /// The thread for each place in the file's list. The file has a machine's own threads or none, and not those a person picked.
    pub threads: Vec<String>,
    /// Where the middle of the name is from its middle.
    pub at: [f32; 2],
}

/// The designs of a list.
#[derive(Clone, Debug)]
pub struct Each {
    /// Each file's name and what is in it.
    pub files: Vec<(String, Vec<u8>)>,
    /// All of them sewn, in one picture.
    pub picture: Picture,
    /// The names that are smaller than the others.
    pub smaller: Vec<String>,
    /// The names of which the letters lack something.
    pub lacking: Vec<String>,
}

/// A design to be made in several sizes.
#[derive(Clone, Debug)]
pub struct InSizes {
    /// Its file, a picture or a drawing.
    pub design: PathBuf,
    /// The threads that sew in place of its own, as `--thread` takes them.
    pub threads: Vec<String>,
    /// How far it is turned in the hoop.
    pub turn: u16,
    /// Its border, which a size counts.
    pub border: Option<Border>,
    /// Whether a loose line sews round it first.
    pub line: bool,
    /// The cloth whose colour isn't sewn.
    pub cloth: Option<Cloth>,
}

impl Programs {
    /// The design `of` in each of `sizes`, its longer side in inches, for `machine`.
    pub fn in_sizes(&self, of: &InSizes, sizes: &[f32], machine: &Machine) -> Result<Each, Trouble> {
        let folder = folder()?;
        let at = |name: &str| folder.path().join(name);
        let (output, drawn) = (at("design").with_extension(&machine.extension), at("all.png"));
        let mut words = vec![of.design.as_os_str(), OsStr::new("--auto"), OsStr::new("--output"), output.as_os_str()];
        words.extend([OsStr::new("--preview"), drawn.as_os_str(), OsStr::new("--profile"), OsStr::new(&machine.id)]);
        if is_picture(&of.design) {
            words.extend([OsStr::new("--vectorcraft-cli"), self.vectorcraft.as_os_str()]);
        }
        let mm: Vec<String> = sizes.iter().map(|inches| format!("{:.1}", inches * 25.4)).collect();
        let mut more: Vec<String> = of.threads.iter().map(|thread| format!("--thread={thread}")).collect();
        more.push(format!("--sizes={}", mm.join(",")));
        more.extend(of.border.map(|border| format!("--patch={}", border.asked())));
        more.extend(of.line.then(|| "--baste".to_string()));
        more.extend(of.cloth.as_ref().map(Cloth::asked));
        if of.turn != 0 {
            more.push(format!("--turn={}", of.turn));
        }
        words.extend(more.iter().map(OsStr::new));
        let report = self.run("plan", &words, &at("report.json"))?;
        let picture = Picture::read(&read(&drawn)?).ok_or_else(lacking)?;
        Each::of(&report, "sizes", if of.turn == 90 { picture.turned_back() } else { picture })
    }

    /// A design for each of `names`, all of them `like` this, for `machine`.
    pub fn each(&self, names: &[String], like: &Like, machine: &Machine) -> Result<Each, Trouble> {
        let folder = folder()?;
        let at = |name: &str| folder.path().join(name);
        let (list, made, drawn, beside) = (at("list.txt"), at("made"), at("all.png"), at("beside").with_extension(&machine.extension));
        let wrote = |error: std::io::Error| Trouble::of("", &error.to_string());
        std::fs::write(&list, names.join("\n")).map_err(wrote)?;
        let font = self.fonts.join(like.face.font);
        let mut words = vec![OsStr::new("--list"), list.as_os_str(), OsStr::new("--font"), font.as_os_str(), OsStr::new("--fit")];
        words.extend([OsStr::new("--folder"), made.as_os_str(), OsStr::new("--preview"), drawn.as_os_str()]);
        words.extend([OsStr::new("--profile"), OsStr::new(&machine.id)]);
        let mut more: Vec<String> = like.threads.iter().map(|thread| format!("--thread={thread}")).collect();
        more.extend(like.face.bow.asked().map(ToString::to_string));
        more.extend(like.height.map(|height| format!("--height={height:.2}")));
        more.extend(like.border.map(|border| format!("--patch={}", border.asked())));
        more.extend(like.line.then(|| "--baste".to_string()));
        more.extend(like.cloth.as_ref().map(Cloth::asked));
        if like.turn != 0 {
            more.push(format!("--turn={}", like.turn));
        }
        if let Some(Beside { file, threads, at: [x, y] }) = &like.beside {
            std::fs::write(&beside, file).map_err(wrote)?;
            words.extend([OsStr::new("--design"), beside.as_os_str()]);
            more.push(format!("--at={x:.1},{y:.1}"));
            more.extend((1..).zip(threads).map(|(place, thread)| format!("--design-thread={place}={thread}")));
        }
        words.extend(more.iter().map(OsStr::new));
        let report = self.run("names", &words, &at("report.json"))?;
        let picture = Picture::read(&read(&drawn)?).ok_or_else(lacking)?;
        Each::of(&report, "names", if like.turn == 90 { picture.turned_back() } else { picture })
    }
}

impl Each {
    /// The designs that `report` lists under `key`, which are all in `picture`.
    fn of(report: &Value, key: &str, picture: Picture) -> Result<Each, Trouble> {
        let mut each = Each { files: Vec::new(), picture, smaller: Vec::new(), lacking: Vec::new() };
        for one in items(report, key) {
            let text = |value: &Value| value.as_str().map(str::to_string);
            let path = one["file"].get("path").and_then(text);
            let (name, path) = text(&one["text"]).zip(path).ok_or_else(lacking)?;
            let file = std::path::Path::new(&path);
            each.files.push((file.file_name().unwrap_or_default().to_string_lossy().into_owned(), read(file)?));
            if one["smaller"] == true {
                each.smaller.push(name.clone());
            }
            if items(one, "diagnostics").iter().any(|said| said["code"] == NO_GLYPH) {
                each.lacking.push(name);
            }
        }
        Ok(each)
    }
}

/// The name that `trouble` is about, as `stitch` quotes it.
pub fn about(trouble: &Trouble) -> Option<&str> {
    let (_, after) = trouble.details.split_once('“')?;
    after.split_once('”').map(|(name, _)| name)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_report_is_read_with_the_files_and_what_is_to_be_known_of_a_name() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("Zoë.pes");
        std::fs::write(&file, [7]).unwrap();
        let picture = Picture { size: [1, 1], rgba: vec![0; 4] };
        let one = |text: &str, smaller: bool, code: &str| json!({ "text": text, "file": { "path": file }, "smaller": smaller, "diagnostics": [{ "code": code }] });
        let report = json!({ "names": [one("Zoë", false, NO_GLYPH), one("Christopher", true, "SC-W0208")] });
        let each = Each::of(&report, "names", picture.clone()).unwrap();
        assert_eq!(each.files, vec![("Zoë.pes".to_string(), vec![7]); 2]);
        assert_eq!((each.smaller, each.lacking), (vec!["Christopher".to_string()], vec!["Zoë".to_string()]));
        assert!(Each::of(&json!({ "names": [{ "text": "Zoë" }] }), "names", picture).is_err());
    }

    #[test]
    fn a_trouble_says_which_name_it_is_about() {
        assert_eq!(about(&Trouble::of("", "SC-E0701: “Christopher Alexander”: The design is large.")), Some("Christopher Alexander"));
        assert_eq!(about(&Trouble::of("", "SC-E0701: The design is large.")), None);
    }
}
