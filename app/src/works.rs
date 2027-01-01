//! What a person made, kept to open again another day (roadmap step M16.14).
//!
//! **Kept by itself.** Whoever saves a design to the USB stick has a file for the machine, and nothing to change another day: its size, its threads and
//! the words beside it are only in the app. A second way to save would have to be explained. So the app keeps the work whenever a design is
//! saved, and the page it opens with shows it.
//!
//! **A folder for each.** It holds the file the design was opened from, a picture of how it sews and `work.json` with what was chosen. The file is a copy, since the
//! picture on a phone's card or in the downloads is often gone the next time. A folder is made under another name and renamed once it is whole. One that
//! can't be read is left out. The machine isn't kept: another day a design is sewn on the machine the person has then.
//!
//! **How many.** The [`MOST`] made last. Each keeps a photo of a few megabytes at most.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::both::{Name, Spot};
use crate::stitch::{Border, Bow, Change, Cloth, Design, Face, Picture, Spool, letterings};

/// How many are kept.
const MOST: usize = 40;
/// The file of what was chosen, and the picture of how it sews.
const CHOSEN: &str = "work.json";
const SEWN: &str = "sewn.png";
/// The folder of the design's own file.
const DESIGN: &str = "design";
/// What a folder's name starts with, and one's that isn't whole yet.
const FULL: &str = "made-";
const PART: &str = "part-";

/// What a person chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    /// The design.
    pub design: Design,
    /// Its size, as [`crate::stitch::Programs::sew`] takes it.
    pub size: Option<f32>,
    /// How far it is turned.
    pub turn: u16,
    /// Its border.
    pub border: Option<Border>,
    /// Whether a loose line sews round it first.
    pub line: bool,
    /// The cloth whose colour isn't sewn.
    pub cloth: Option<Cloth>,
    /// The threads picked in the place of its own.
    pub changes: Vec<Change>,
    /// The name that goes with it, and how far the 2 are turned together.
    pub name: Option<(Name, u16)>,
}

/// A work that is kept.
#[derive(Clone, Debug)]
pub struct Work {
    /// Its folder.
    pub folder: PathBuf,
    /// What it is called.
    pub title: String,
    /// How it sews.
    pub picture: Picture,
}

/// The works kept in `all`, the last made first.
pub fn kept(all: &Path) -> Vec<Work> {
    let work = |folder: PathBuf| {
        let title = record(&folder)?.get("title")?.as_str()?.to_string();
        let picture = Picture::read(&std::fs::read(folder.join(SEWN)).ok()?)?;
        chosen(&folder)?;
        Some(Work { folder, title, picture })
    };
    folders(all).into_iter().filter_map(work).collect()
}

/// The folders of the works in `all`, the last made first.
fn folders(all: &Path) -> Vec<PathBuf> {
    let whole = |folder: &PathBuf| folder.file_name().and_then(OsStr::to_str).is_some_and(|name| name.starts_with(FULL));
    let mut folders: Vec<PathBuf> = std::fs::read_dir(all).into_iter().flatten().flatten().map(|entry| entry.path()).filter(whole).collect();
    folders.sort_unstable_by(|a, b| b.cmp(a));
    folders
}

fn record(folder: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(folder.join(CHOSEN)).ok()?).ok()
}

/// Keeps what was `chosen` in `all`, under `title` and with the `picture` of how it sews, in the place of the work in the folder `before`, if it was
/// opened from one. Gives its folder.
pub fn keep(all: &Path, title: &str, chosen: &Chosen, picture: &Picture, before: Option<&Path>) -> std::io::Result<PathBuf> {
    // The time it was made is its name, with as many digits for each, so that the names sort by it. 2 made at once are one after the other.
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis());
    let last = folders(all).first().and_then(|folder| folder.file_name()?.to_str()?.strip_prefix(FULL)?.parse::<u128>().ok()).unwrap_or(0);
    let name = format!("{:016}", now.max(last + 1));
    let part = all.join(format!("{PART}{name}"));
    std::fs::create_dir_all(part.join(DESIGN))?;
    let design = match &chosen.design {
        Design::Words(words, face) => json!({ "words": words, "font": face.font, "bow": face.bow.kept() }),
        Design::File(file) => {
            let called = file.file_name().unwrap_or(OsStr::new("design"));
            std::fs::copy(file, part.join(DESIGN).join(called))?;
            json!({ "file": called.to_string_lossy() })
        }
    };
    let spool = |spool: &Spool| json!({ "rgb": spool.rgb, "name": spool.name, "named": spool.named });
    let written = json!({
        "title": title,
        "design": design,
        "size": chosen.size,
        "turn": chosen.turn,
        "border": chosen.border.map(Border::asked),
        "line": chosen.line,
        "cloth": chosen.cloth.as_ref().map(|cloth| json!({ "rgb": cloth.rgb, "words": cloth.words })),
        "changes": chosen.changes.iter().map(|change| json!({ "from": change.from, "to": spool(&change.to) })).collect::<Vec<_>>(),
        "beside": chosen.name.as_ref().map(|(name, turn)| json!({
            "words": name.words,
            "font": name.face.font,
            "bow": name.face.bow.kept(),
            "height": name.height,
            "spot": match name.spot {
                Spot::Above => json!("above"),
                Spot::On => json!("on"),
                Spot::Below => json!("below"),
                Spot::At(at) => json!(at),
            },
            "thread": name.thread.as_ref().map(spool),
            "turn": turn,
        })),
    });
    std::fs::write(part.join(CHOSEN), written.to_string())?;
    std::fs::write(part.join(SEWN), picture.png().ok_or_else(|| std::io::Error::other("the picture can't be written"))?)?;
    let folder = all.join(format!("{FULL}{name}"));
    std::fs::rename(&part, &folder)?;
    // Only then does the one it was opened from go, and the oldest of too many. One that can't be removed does no harm.
    let mut gone: Vec<PathBuf> = folders(all).into_iter().skip(MOST).collect();
    gone.extend(before.filter(|before| before.parent() == Some(all) && *before != folder).map(Path::to_path_buf));
    for folder in gone {
        let _ = std::fs::remove_dir_all(folder);
    }
    Ok(folder)
}

/// What was chosen for the work in `folder`. None when it can't be read, or names a font the app no longer has.
pub fn chosen(folder: &Path) -> Option<Chosen> {
    let work = record(folder)?;
    let text = |value: &Value| value.as_str().map(str::to_string);
    // A work kept before words could be bent says nothing of it.
    let face = |of: &Value| {
        let font = letterings().map(|(font, _)| font).find(|font| of.get("font").is_some_and(|value| value == font))?;
        Some(Face { font, bow: of.get("bow").and_then(Value::as_str).and_then(Bow::read).unwrap_or_default() })
    };
    let number = |value: &Value| value.as_f64().map(|number| number as f32).filter(|number| number.is_finite());
    let turn = |value: &Value| value.as_u64().and_then(|turn| u16::try_from(turn).ok()).filter(|turn| turn % 90 == 0 && *turn < 360);
    let rgb = |value: &Value| {
        let part = |place: usize| value.get(place)?.as_u64().and_then(|part| u8::try_from(part).ok());
        Some([part(0)?, part(1)?, part(2)?])
    };
    let spool =
        |value: &Value| Some(Spool { rgb: rgb(value.get("rgb")?)?, name: text(value.get("name")?)?, named: value.get("named").and_then(text) });
    let design = work.get("design")?;
    let design = match design.get("words") {
        Some(words) => Design::Words(text(words)?, face(design)?),
        None => {
            // Its name alone: a path would lead out of the folder.
            let called = PathBuf::from(design.get("file")?.as_str()?);
            Design::File(folder.join(DESIGN).join(called.file_name()?))
        }
    };
    let name = match work.get("beside").filter(|beside| !beside.is_null()) {
        None => None,
        Some(beside) => {
            let spot = match beside.get("spot")? {
                spot if spot == "above" => Spot::Above,
                spot if spot == "on" => Spot::On,
                spot if spot == "below" => Spot::Below,
                at => Spot::At([number(at.get(0)?)?, number(at.get(1)?)?]),
            };
            let name = Name {
                words: text(beside.get("words")?)?,
                face: face(beside)?,
                height: beside.get("height").and_then(number),
                spot,
                thread: beside.get("thread").and_then(spool),
            };
            Some((name, turn(beside.get("turn")?)?))
        }
    };
    let changes =
        work.get("changes")?.as_array()?.iter().map(|change| Some(Change { from: rgb(change.get("from")?)?, to: spool(change.get("to")?)? }));
    Some(Chosen {
        design,
        size: work.get("size").and_then(number),
        turn: turn(work.get("turn")?)?,
        line: work.get("line").and_then(Value::as_bool).unwrap_or_default(),
        cloth: work.get("cloth").and_then(|cloth| Some(Cloth { rgb: rgb(cloth.get("rgb")?)?, words: text(cloth.get("words")?)? })),
        border: work.get("border").and_then(Value::as_str).and_then(Border::read),
        changes: changes.collect::<Option<_>>()?,
        name,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::stitch::Edge;

    const PICTURE: [u8; 4] = [1, 2, 3, 255];

    fn picture() -> Picture {
        Picture { size: [1, 1], rgba: PICTURE.to_vec() }
    }

    fn spool() -> Spool {
        Spool { rgb: [200, 0, 0], name: "Carmine".into(), named: None }
    }

    /// Everything a person can choose for the picture in `file`.
    fn all_of_it(file: PathBuf) -> Chosen {
        let (font, _) = letterings().last().unwrap();
        let name = Name {
            words: "Rex\nthe dog".into(),
            face: Face { font, bow: Bow::Down },
            height: Some(12.5),
            spot: Spot::At([3.25, -40.5]),
            thread: Some(spool()),
        };
        Chosen {
            design: Design::File(file),
            size: Some(80.5),
            turn: 90,
            border: Some(Border { edge: Edge::Circle, fabric: true }),
            line: true,
            cloth: Some(Cloth { rgb: [0, 0, 0], words: "black".into() }),
            changes: vec![Change { from: [1, 2, 3], to: Spool { named: Some("Carmine".into()), ..spool() } }],
            name: Some((name, 270)),
        }
    }

    #[test]
    fn a_work_is_kept_with_all_that_was_chosen_and_the_picture_it_was_made_from() {
        let (all, elsewhere) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let photo = elsewhere.path().join("Käthe & Rex.jpg");
        std::fs::write(&photo, b"photo").unwrap();
        let chosen_then = all_of_it(photo.clone());
        let folder = keep(all.path(), "Käthe and Rex", &chosen_then, &picture(), None).unwrap();
        // The person's own picture may be gone by then.
        std::fs::remove_file(&photo).unwrap();
        let now = chosen(&folder).unwrap();
        let Design::File(copy) = &now.design else { unreachable!("it was a file") };
        assert!(copy.starts_with(&folder) && copy.file_name() == photo.file_name() && std::fs::read(copy).unwrap() == b"photo");
        assert_eq!(now, Chosen { design: now.design.clone(), ..chosen_then });
        let kept = kept(all.path());
        assert_eq!((kept.len(), kept[0].title.as_str(), &kept[0].picture.rgba[..]), (1, "Käthe and Rex", &PICTURE[..]));
    }

    #[test]
    fn words_with_nothing_chosen_are_kept_and_each_side_of_a_picture() {
        let all = tempfile::tempdir().unwrap();
        let (font, _) = letterings().next().unwrap();
        let words = Design::Words("Anna".into(), Face { font, bow: Bow::Up });
        let plain = Chosen { design: words, size: None, turn: 0, border: None, line: false, cloth: None, changes: Vec::new(), name: None };
        assert_eq!(chosen(&keep(all.path(), "Anna", &plain, &picture(), None).unwrap()).unwrap(), plain);
        for spot in [Spot::Above, Spot::On, Spot::Below] {
            let name = Name { words: "Rex".into(), face: font.into(), height: None, spot, thread: None };
            let with = Chosen { name: Some((name, 0)), ..plain.clone() };
            assert_eq!(chosen(&keep(all.path(), "Anna", &with, &picture(), None).unwrap()).unwrap(), with);
        }
    }

    #[test]
    fn the_last_made_comes_first_and_one_saved_again_takes_its_own_place() {
        let all = tempfile::tempdir().unwrap();
        let (font, _) = letterings().next().unwrap();
        let of = |words: &str| Chosen {
            design: Design::Words(words.into(), font.into()),
            size: None,
            turn: 0,
            border: None,
            line: false,
            cloth: None,
            changes: Vec::new(),
            name: None,
        };
        let titles = || kept(all.path()).into_iter().map(|work| work.title).collect::<Vec<_>>();
        let first = keep(all.path(), "1", &of("1"), &picture(), None).unwrap();
        for place in 2..=MOST {
            keep(all.path(), &place.to_string(), &of("n"), &picture(), None).unwrap();
        }
        assert_eq!((titles().len(), titles()[0].as_str(), titles()[MOST - 1].as_str()), (MOST, "40", "1"));
        keep(all.path(), "1 again", &of("1"), &picture(), Some(&first)).unwrap();
        assert_eq!((titles().len(), titles()[0].as_str(), titles()[MOST - 1].as_str()), (MOST, "1 again", "2"));
        keep(all.path(), "one more", &of("1"), &picture(), None).unwrap();
        assert_eq!((titles().len(), titles()[MOST - 1].as_str()), (MOST, "3"), "the oldest goes");
        // A folder that isn't the app's own never goes.
        let elsewhere = tempfile::tempdir().unwrap();
        keep(all.path(), "last", &of("1"), &picture(), Some(elsewhere.path())).unwrap();
        assert!(elsewhere.path().exists());
    }

    #[test]
    fn what_cannot_be_read_is_left_out() {
        let all = tempfile::tempdir().unwrap();
        assert!(kept(&all.path().join("none")).is_empty());
        for (name, work) in [("made-1", "{"), ("made-2", "{}"), ("made-3", r#"{"title":"no picture"}"#), ("part-4", r#"{"title":"part"}"#)] {
            std::fs::create_dir(all.path().join(name)).unwrap();
            std::fs::write(all.path().join(name).join(CHOSEN), work).unwrap();
            assert!(chosen(&all.path().join(name)).is_none());
        }
        assert!(kept(all.path()).is_empty());
        // A design's name leads nowhere else, and a font the app doesn't have isn't guessed.
        let work = |design: Value| {
            let record = json!({ "title": "t", "design": design, "turn": 0, "changes": [] });
            std::fs::write(all.path().join("made-1").join(CHOSEN), record.to_string()).unwrap();
            chosen(&all.path().join("made-1"))
        };
        let Some(Chosen { design: Design::File(file), .. }) = work(json!({ "file": "../../secret.png" })) else { unreachable!("a file") };
        assert_eq!(file, all.path().join("made-1").join(DESIGN).join("secret.png"));
        assert!(work(json!({ "words": "Anna", "font": "a font of another day" })).is_none());
    }
}
