//! `stitch`, run as a program: the machines it knows, and a design planned, drawn and reported.
//!
//! **Why a program and not a library.** The app is packed beside `stitch` and VectorCraft's `vectorcraft-cli`. What it saves is
//! then the file every other way in makes, byte for byte, a design that breaks `stitch` can't take the window with it, and the window's
//! dependencies stay out of the engine's. Everything it shows comes from the JSON report and the picture `stitch` writes.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// The 2 programs the app runs, and the fonts it sews words in.
#[derive(Clone, Debug)]
pub struct Programs {
    /// `stitch`.
    pub stitch: PathBuf,
    /// VectorCraft's command line, which traces a picture.
    pub vectorcraft: PathBuf,
    /// The folder of the embroidery fonts, a folder for each.
    pub fonts: PathBuf,
}

/// What is sewn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Design {
    /// A picture or a drawing.
    File(PathBuf),
    /// Words, and the letters they are set in.
    Words(String, Face),
}

/// How words are bent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bow {
    /// Not at all.
    #[default]
    Straight,
    /// As an arch, over a picture.
    Up,
    /// As a bowl, under one.
    Down,
}

impl Bow {
    /// Each with what a person reads on its button.
    pub const ALL: [(Bow, &'static str); 3] = [(Bow::Straight, "Straight"), (Bow::Up, "Arched up"), (Bow::Down, "Arched down")];

    /// What `stitch` is asked for it: a third of a circle, which reads as a curve in words of any length.
    pub fn asked(self) -> Option<&'static str> {
        match self {
            Bow::Straight => None,
            Bow::Up => Some("--bend=120"),
            Bow::Down => Some("--bend=-120"),
        }
    }

    /// Its name in a work that is kept.
    pub fn kept(self) -> &'static str {
        match self {
            Bow::Straight => "straight",
            Bow::Up => "up",
            Bow::Down => "down",
        }
    }

    /// The one kept as `name`.
    pub fn read(name: &str) -> Option<Bow> {
        Bow::ALL.into_iter().map(|(bow, _)| bow).find(|bow| bow.kept() == name)
    }
}

/// The letters that words are set in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face {
    /// The lettering's folder in [`Programs::fonts`].
    pub font: &'static str,
    pub bow: Bow,
}

impl From<&'static str> for Face {
    /// The font `font`, straight.
    fn from(font: &'static str) -> Face {
        Face { font, bow: Bow::Straight }
    }
}

/// The letterings a person chooses from: the font's folder, and what the app calls it.
pub fn letterings() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("../letterings.txt").lines().filter(|line| !line.starts_with('#')).filter_map(|line| line.split_once(' '))
}

/// The shape of a patch's border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// Along the design's own outline.
    AroundIt,
    /// A circle.
    Circle,
    /// A rectangle.
    Square,
}

impl Edge {
    /// Each with what a person reads on its button.
    pub const ALL: [(Edge, &'static str); 3] = [(Edge::AroundIt, "Around it"), (Edge::Circle, "Circle"), (Edge::Square, "Square")];
}

/// The border that makes a design a patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Border {
    /// Its shape.
    pub edge: Edge,
    /// Whether a piece of fabric lies under the design, which the machine first shows the place of and then holds: an appliqué. It stops after each.
    pub fabric: bool,
}

impl Border {
    /// A border of this shape, without fabric.
    pub const fn of(edge: Edge) -> Border {
        Border { edge, fabric: false }
    }

    /// What `--patch` of `stitch` is told.
    pub fn asked(self) -> String {
        let edge = match self.edge {
            Edge::AroundIt => "outline",
            Edge::Circle => "circle",
            Edge::Square => "rectangle",
        };
        if self.fabric { format!("{edge},fabric") } else { edge.to_string() }
    }

    /// The border that [`Border::asked`] wrote.
    pub fn read(asked: &str) -> Option<Border> {
        let every = Edge::ALL.into_iter().flat_map(|(edge, _)| [false, true].map(|fabric| Border { edge, fabric }));
        every.into_iter().find(|border| border.asked() == asked)
    }

    /// The room inside a border as large as `hoop`. A circle has a square's: whatever fits that has its corners inside the circle.
    pub fn room(self, hoop: [f32; 2]) -> [f32; 2] {
        let [across, down] = hoop.map(|side| side - TAKEN);
        match self.edge {
            Edge::Circle => [across.min(down) * std::f32::consts::FRAC_1_SQRT_2; 2],
            Edge::AroundIt | Edge::Square => [across, down],
        }
    }
}

/// What a border takes of a hoop's side, in millimetres: on each side the 4 it is wide and the 1.5 it lies away, as `stitch` makes it.
const TAKEN: f32 = 11.0;

/// Whether the size that `design` is asked for is all of the patch's: a picture and a drawing are planned with their border. A finished file's
/// and words' is what is inside it, since the border goes round their stitches.
pub fn sized_with_its_border(design: &Design) -> bool {
    matches!(design, Design::File(file) if matches!(kind(file), Kind::Picture | Kind::Drawing))
}

/// The border that a design gets, and the cloth it goes on.
pub type On<'a> = (Option<Border>, Option<&'a Cloth>);

impl Programs {
    /// The programs beside the app, or the ones `STITCHCRAFT_STITCH` and `STITCHCRAFT_VECTORCRAFT` name, for whoever works on the app.
    /// `STITCHCRAFT_FONTS` names the folder of fonts, as it does for `stitch`.
    pub fn find() -> Self {
        let beside = std::env::current_exe().ok().and_then(|app| app.parent().map(Path::to_path_buf)).unwrap_or_default();
        let named = |variable: &str, name: &str| {
            std::env::var_os(variable).map_or_else(|| beside.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)), PathBuf::from)
        };
        // On macOS nothing but programs may lie beside a program (xtask/src/installer.rs).
        let packed = beside.join(if cfg!(target_os = "macos") { "../Resources/fonts" } else { "fonts" });
        Programs {
            stitch: named("STITCHCRAFT_STITCH", "stitch"),
            vectorcraft: named("STITCHCRAFT_VECTORCRAFT", "vectorcraft-cli"),
            fonts: std::env::var_os("STITCHCRAFT_FONTS").map_or(packed, PathBuf::from),
        }
    }

    /// Runs the command `name` of `stitch` with `words` and gives the report it writes to `report`.
    pub fn run(&self, name: &str, words: &[&OsStr], report: &Path) -> Result<Value, Trouble> {
        let mut command = Command::new(&self.stitch);
        command.arg(name).arg("--report").arg(report).args(words);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            // CREATE_NO_WINDOW: no black window flashes up behind the app.
            command.creation_flags(0x0800_0000);
        }
        let output = command.output().map_err(|error| Trouble::of("", &format!("{}: {error}", self.stitch.display())))?;
        let said = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let written = std::fs::read(report).ok().and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
        if output.status.success() {
            return written.ok_or_else(|| Trouble::of("", &said));
        }
        let error = written.as_ref().and_then(first_error);
        Err(error.unwrap_or_else(|| Trouble::of("", &said)))
    }

    /// The machines `stitch` knows.
    pub fn machines(&self) -> Result<Vec<Machine>, Trouble> {
        let folder = folder()?;
        let report = self.run("profiles", &[], &folder.path().join("machines.json"))?;
        // The hoops of a machine, and most machines of a maker, know the same threads.
        let mut known: BTreeMap<String, Vec<Spool>> = BTreeMap::new();
        let mut machines = Vec::new();
        for (profile, machine) in items(&report, "profiles").iter().filter_map(|profile| Some((profile, Machine::read(profile)?))) {
            let palette = profile.get("threads").and_then(Value::as_str).unwrap_or_default();
            let spools = match known.get(palette) {
                Some(spools) => spools.clone(),
                None => {
                    let words = [OsStr::new("--profile"), OsStr::new(&machine.id)];
                    let spools = spools(&self.run("palette", &words, &folder.path().join("palette.json"))?);
                    known.entry(palette.to_string()).or_insert(spools).clone()
                }
            };
            machines.push(Machine { spools, ..machine });
        }
        Ok(machines)
    }

    /// `design` planned for `machine` and turned `turn` degrees. `size` is the longer side of a file's design, or the height of words'
    /// capitals, in millimetres. Without a size a picture is as large as the hoop holds, a drawing as large as it is drawn, and
    /// words as large as their font is made for. What doesn't fit is made as large as the hoop holds.
    pub fn sew(&self, design: &Design, machine: &Machine, turn: u16, size: Option<f32>) -> Result<Sewn, Trouble> {
        self.sew_with(design, machine, turn, size, (None, None))
    }

    /// [`Programs::sew`], with a border that makes the design a patch, and for a cloth whose colour a picture leaves bare. `size` counts
    /// the border where [`sized_with_its_border`] says so.
    pub fn sew_with(&self, design: &Design, machine: &Machine, turn: u16, size: Option<f32>, (border, cloth): On<'_>) -> Result<Sewn, Trouble> {
        match (design, border) {
            (Design::File(file), None) => self.sew_file(file, machine, turn, size, (None, cloth)),
            (Design::File(file), border) if sized_with_its_border(design) => self.sew_file(file, machine, turn, size, (border, cloth)),
            (Design::Words(text, face), None) => self.set(text, *face, machine, turn, size),
            (_, Some(border)) => self.in_a_border(design, machine, turn, size, border),
        }
        .map_err(|trouble| match design {
            _ if cloth.is_some() && trouble.details.starts_with(NOTHING) => Trouble { plain: ALL_BARE, ..trouble },
            _ if border.is_some() && trouble.is_too_large() => Trouble { plain: NO_ROOM_FOR_BORDER, ..trouble },
            Design::Words(..) if trouble.is_too_large() => Trouble { plain: TOO_LONG, ..trouble },
            Design::Words(..) if trouble.plain == UNOPENED => Trouble { plain: UNLETTERED, ..trouble },
            _ => trouble,
        })
    }

    /// `text` set in `face`, as [`Programs::sew`] says.
    fn set(&self, text: &str, face: Face, machine: &Machine, turn: u16, height: Option<f32>) -> Result<Sewn, Trouble> {
        match self.letter(text, face, machine, turn, height) {
            // Words too long at the smallest their font sews at may still lie along the hoop.
            Err(trouble) if trouble.is_too_large() => self.letter(text, face, machine, (turn + 90) % 360, height),
            sewn => sewn,
        }
    }

    /// Words or a finished `design`, with `border` round its stitches: what is inside is made as much smaller as the border needs.
    fn in_a_border(&self, design: &Design, machine: &Machine, turn: u16, size: Option<f32>, border: Border) -> Result<Sewn, Trouble> {
        let inside = |room: [f32; 2]| match design {
            Design::File(file) => self.finished(file, (machine, room), turn, size),
            Design::Words(text, face) => {
                let sewn = self.set(text, *face, machine, turn, size)?;
                let times = filling(sewn.size, room) / longer(sewn.size);
                // Set again they lie as they do now, though smaller they might fit across the hoop.
                if times < 1.0 { self.letter(text, *face, machine, sewn.turn, Some(sewn.asked(times, room))) } else { Ok(sewn) }
            }
        };
        // `stitch convert` leaves the stitches as they are, so whether the border still fits is seen here. A circle's corners say how much
        // smaller what is inside has to be.
        let sewn = inside(machine.hoop.map(|side| side - TAKEN))?;
        let size = sewn.size;
        let made = self.bordered(sewn, machine, border)?;
        let Some(times) = smaller(made.size, machine.hoop) else { return Ok(made) };
        let made = self.bordered(inside(size.map(|side| side * times + 1.0))?, machine, border)?;
        if smaller(made.size, machine.hoop).is_none() {
            return Ok(made);
        }
        let [across, down] = made.size;
        Err(Trouble::of(TOO_LARGE, &format!("{TOO_LARGE}: {across} × {down} mm with its border")))
    }

    /// `sewn` with `border` round its stitches.
    fn bordered(&self, sewn: Sewn, machine: &Machine, border: Border) -> Result<Sewn, Trouble> {
        let folder = folder()?;
        let file = folder.path().join("inside").with_extension(&machine.extension);
        std::fs::write(&file, &sewn.file).map_err(|error| Trouble::of("", &error.to_string()))?;
        let made = self.write("convert", machine, 0, &[file.as_os_str(), OsStr::new("--patch"), OsStr::new(&border.asked())], &[])?;
        // The border is as wide round a design of any size.
        let (now, own) = (longer(made.size), longer(sewn.size));
        let sizes = sewn.sizes.map(|sizes| sizes.map(|size| (now - TAKEN) * size / own + TAKEN));
        let trims = made.trims.max(sewn.trims);
        let planned = Planned { trims, ..made.planned };
        Ok(Sewn { whole: sewn.whole, sizes, nameless: sewn.nameless, turn: sewn.turn, letters: sewn.letters, trims, planned, ..made })
    }

    /// `text` set in `face`, its capitals `height` millimetres tall, or as tall as the hoop holds.
    pub fn letter(&self, text: &str, face: Face, machine: &Machine, turn: u16, height: Option<f32>) -> Result<Sewn, Trouble> {
        let (font, height) = (self.fonts.join(face.font), height.map(|height| format!("{height:.2}")));
        let mut words = [OsStr::new("--font"), font.as_os_str(), OsStr::new("--fit")].to_vec();
        words.extend(face.bow.asked().map(OsStr::new));
        if let Some(height) = &height {
            words.extend([OsStr::new("--height"), OsStr::new(height)]);
        }
        // What a person typed isn't an option, whatever it starts with.
        self.write("lettering", machine, turn, &words, &[OsStr::new("--"), OsStr::new(text)])
    }

    /// The design in the machine file `design`, which a person bought or made elsewhere. Its stitches are those it has, so it is turned
    /// to fit the `room` it has in the hoop, and made larger or smaller by no more than they allow.
    fn finished(&self, design: &Path, (machine, room): (&Machine, [f32; 2]), turn: u16, size: Option<f32>) -> Result<Sewn, Trouble> {
        let made = |turn: u16, more: &[String]| {
            let words: Vec<&OsStr> = std::iter::once(design.as_os_str()).chain(more.iter().map(OsStr::new)).collect();
            self.write("convert", machine, turn, &words, &[])
        };
        let as_it_is = made(turn, &[])?;
        let own = longer(as_it_is.size);
        let Some((on_its_side, times)) = fitted(as_it_is.size, room, size) else {
            let [across, down] = as_it_is.size;
            return Err(Trouble::of(TOO_LARGE, &format!("{TOO_LARGE}: {across} × {down} mm")));
        };
        let turn = if on_its_side { (turn + 90) % 360 } else { turn };
        let mut more = Vec::new();
        if (times - 1.0).abs() > 0.002 {
            // Down, so that a design as large as the hoop's room isn't rounded out of it.
            more.push(format!("--scale={:.1}", ((times * 1000.0 + 0.01).floor() / 10.0).max(FINISHED[0] * 100.0)));
        }
        let sewn = if more.is_empty() && turn == as_it_is.turn { as_it_is } else { made(turn, &more)? };
        Ok(Sewn { whole: Some(longer(sewn.size)), sizes: Some(FINISHED.map(|times| own * times)), ..sewn })
    }

    /// The design in the file `design`, as [`Programs::sew`] says.
    fn sew_file(&self, design: &Path, machine: &Machine, turn: u16, size: Option<f32>, on: On<'_>) -> Result<Sewn, Trouble> {
        match kind(design) {
            Kind::Finished => return self.finished(design, (machine, machine.hoop), turn, size),
            Kind::Unread => return Err(Trouble { plain: UNREAD, details: design.display().to_string() }),
            Kind::Picture | Kind::Drawing => {}
        }
        let asked = size.map(|size| format!("{size:.1}"));
        let sewn = match self.plan(design, machine, turn, asked.as_deref(), on) {
            Err(trouble) if trouble.is_too_large() => self.plan(design, machine, turn, Some("hoop"), on).map(|sewn| (sewn, None)),
            sewn => sewn.map(|sewn| (sewn, size)),
        };
        // The paper round a picture isn't sewn, so what it was given counts. A patch is as large as was asked.
        sewn.map(|(sewn, size)| if is_picture(design) && on.0.is_none() { Sewn { whole: size, ..sewn } } else { sewn })
    }

    /// `design` planned once, with `size` as `--size` takes it.
    fn plan(&self, design: &Path, machine: &Machine, turn: u16, size: Option<&str>, (border, cloth): On<'_>) -> Result<Sewn, Trouble> {
        let mut words = [design.as_os_str(), OsStr::new("--auto")].to_vec();
        if is_picture(design) {
            words.extend([OsStr::new("--vectorcraft-cli"), self.vectorcraft.as_os_str()]);
        }
        if let Some(size) = size {
            words.extend([OsStr::new("--size"), OsStr::new(size)]);
        }
        let border = border.map(Border::asked);
        if let Some(border) = &border {
            words.extend([OsStr::new("--patch"), OsStr::new(border)]);
        }
        let asked = cloth.map(Cloth::asked);
        words.extend(asked.as_deref().map(OsStr::new));
        Ok(Sewn { cloth: cloth.cloned(), ..self.write("plan", machine, turn, &words, &[])? })
    }

    /// What the command `name` of `stitch` makes for `machine`, turned `turn` degrees, told `first` and, after everything else, `last`.
    fn write(&self, name: &str, machine: &Machine, turn: u16, first: &[&OsStr], last: &[&OsStr]) -> Result<Sewn, Trouble> {
        let folder = folder()?;
        let (file, picture) = (folder.path().join(format!("design.{}", machine.extension)), folder.path().join("design.png"));
        let degrees = turn.to_string();
        let mut words = first.to_vec();
        words.extend([OsStr::new("--profile"), OsStr::new(&machine.id)]);
        words.extend([OsStr::new("--output"), file.as_os_str(), OsStr::new("--preview"), picture.as_os_str()]);
        // A design that isn't turned here keeps the turn it asks for itself.
        if turn != 0 {
            words.extend([OsStr::new("--turn"), OsStr::new(&degrees)]);
        }
        words.extend(last);
        let report = self.run(name, &words, &folder.path().join("report.json"))?;
        let sewn = Sewn::read(&report, read(&file)?, &read(&picture)?).ok_or_else(lacking)?;
        Ok(Sewn { turn, ..sewn })
    }

    /// `sewn` with `changes` made in turn to the threads it was planned in, and with `line` a loose line round it that sews first. The stitches
    /// stay, so a photo needs no second minute.
    pub fn coloured(&self, sewn: Sewn, machine: &Machine, changes: &[Change], line: bool) -> Result<Sewn, Trouble> {
        let folder = folder()?;
        let at = |name: &str| folder.path().join(name);
        let (planned, file) = (at("design").with_extension(&machine.extension), at("coloured").with_extension(&machine.extension));
        std::fs::write(&planned, &sewn.planned.file).map_err(|error| Trouble::of("", &error.to_string()))?;
        // Each thread is told by its places, for the file knows the machine's threads and not the design's own.
        let threads = sewn.planned.threads.iter().flat_map(|thread| {
            let to = as_asked(after(thread.rgb, changes));
            thread.places.iter().flat_map(move |place| ["--thread".to_string(), format!("{place}={to}")])
        });
        let (threads, picture) = (threads.collect::<Vec<_>>(), at("coloured.png"));
        let mut words = vec![planned.as_os_str(), OsStr::new("--output"), file.as_os_str(), OsStr::new("--preview"), picture.as_os_str()];
        words.extend([OsStr::new("--profile"), OsStr::new(&machine.id)]);
        words.extend(threads.iter().map(OsStr::new));
        words.extend(line.then_some(OsStr::new("--baste")));
        let cloth = sewn.cloth.as_ref().map(Cloth::asked);
        words.extend(cloth.as_deref().map(OsStr::new));
        let report = self.run("convert", &words, &at("report.json"))?;
        let now = Sewn::read(&report, read(&file)?, &read(&picture)?).ok_or_else(lacking)?;
        let round = line && now.line.is_none();
        let line = if round { Some(Line::Round(now.size, sewn.without_line())) } else { now.line.clone() };
        Ok(sewn.in_threads_of(Sewn { line, ..now }))
    }
}

/// The threads that `report` of `stitch palette` lists: greys from white to black, and then the colours round the wheel, light before dark.
fn spools(report: &Value) -> Vec<Spool> {
    let mut spools: Vec<Spool> = Vec::new();
    for thread in items(report, "threads") {
        let text = |key: &str| thread.get(key).and_then(Value::as_str);
        let Some((name, rgb)) = text("name").zip(text("color").and_then(colour)) else { continue };
        let named = spools.iter().all(|spool| spool.name != name).then(|| name.to_string());
        spools.push(Spool { rgb, name: name.to_string(), named });
    }
    spools.sort_by_key(|spool| shade(spool.rgb));
    spools
}

/// Where a colour comes among the spools: grey or not, which twelfth of the colour wheel it is in, and how dark it is.
fn shade(rgb: [u8; 3]) -> (bool, i32, i32) {
    let [red, green, blue] = rgb.map(i32::from);
    let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
    let (light, spread) = (red * 3 + green * 6 + blue, most - least);
    if spread * 8 <= most {
        return (false, 0, -light);
    }
    let sixth = if most == red {
        (green - blue) * 60 / spread
    } else if most == green {
        120 + (blue - red) * 60 / spread
    } else {
        240 + (red - green) * 60 / spread
    };
    (true, (sixth + 15).rem_euclid(360) / 30, -light)
}

/// How many times as large what is inside a border has to be for `hoop` to hold a patch of this `size`. None when it does.
fn smaller(size: [f32; 2], hoop: [f32; 2]) -> Option<f32> {
    let ([wide, tall], [across, down]) = (size, hoop);
    let times = |room: f32, side: f32| (room - 1.0 - TAKEN) / (side - TAKEN).max(0.1);
    (wide > across || tall > down).then(|| times(across, wide).min(times(down, tall)))
}

/// Whether a finished design so large is turned on its side to fit `hoop`, and how many times as large it sews when its longer side is to
/// be `wanted` millimetres. None when it doesn't fit even as small as its stitches allow.
fn fitted([across, down]: [f32; 2], hoop: [f32; 2], wanted: Option<f32>) -> Option<(bool, f32)> {
    let own = longer([across, down]);
    let [upright, on_its_side] = [[across, down], [down, across]].map(|size| filling(size, hoop) / own);
    let turned = upright < 1.0 && on_its_side > upright;
    let room = if turned { on_its_side } else { upright };
    let [least, greatest] = FINISHED;
    (room >= least).then(|| (turned, wanted.map_or(1.0, |wanted| wanted / own).clamp(least, greatest.min(room))))
}

/// The bytes of the file at `path`.
pub fn read(path: &Path) -> Result<Vec<u8>, Trouble> {
    std::fs::read(path).map_err(|error| Trouble::of("", &error.to_string()))
}

/// What is said of a report without something the app shows.
pub fn lacking() -> Trouble {
    Trouble::of("", "the report lacks something")
}

/// The thread that `changes`, made in turn, leave in the place of `rgb`: its colour, and the spool picked if one was.
pub fn after(rgb: [u8; 3], changes: &[Change]) -> ([u8; 3], Option<&Spool>) {
    changes.iter().fold((rgb, None), |(now, spool), Change { from, to }| if now == *from { (to.rgb, Some(to)) } else { (now, spool) })
}

/// The thread `rgb`, or `spool` if one was picked, as `--thread` takes it.
pub fn as_asked((rgb, spool): ([u8; 3], Option<&Spool>)) -> String {
    let [red, green, blue] = rgb;
    spool.and_then(|spool| spool.named.clone()).unwrap_or_else(|| format!("#{red:02x}{green:02x}{blue:02x}"))
}

/// The longer of 2 sides.
pub fn longer(size: [f32; 2]) -> f32 {
    size.into_iter().fold(0.0, f32::max)
}

/// The longer side of a picture with the proportions of `size` that fills `hoop`, but for the half millimetre `stitch` leaves on each side.
pub fn filling(size: [f32; 2], hoop: [f32; 2]) -> f32 {
    let [width, height] = size.map(|side| side.max(0.1));
    let [across, down] = hoop.map(|side| side - 1.0);
    longer(size) * (across / width).min(down / height)
}

/// The cloth a person sews on, as they told it by a colour of their picture: that colour isn't sewn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cloth {
    /// Its colour.
    pub rgb: [u8; 3],
    /// The colour in words.
    pub words: String,
}

impl Cloth {
    /// What `stitch` is told of it.
    pub fn asked(&self) -> String {
        format!("--fabric={}", as_asked((self.rgb, None)))
    }
}

/// Another thread that a person picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The colour of the thread it takes the place of, as the changes before it left it.
    pub from: [u8; 3],
    /// The thread picked.
    pub to: Spool,
}

/// A thread of a machine, to pick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spool {
    /// Its colour.
    pub rgb: [u8; 3],
    /// What the machine calls it.
    pub name: String,
    /// The name `stitch` knows it by: none for the second of a name.
    pub named: Option<String>,
}

/// A folder for the files of one run, which goes with it.
pub fn folder() -> Result<tempfile::TempDir, Trouble> {
    tempfile::tempdir().map_err(|error| Trouble::of("", &error.to_string()))
}

/// What a file is, by its extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A picture, which is traced.
    Picture,
    /// A design as a machine sews it.
    Finished,
    /// One in a format `stitch` doesn't read. Who sells designs packs each in several formats.
    Unread,
    /// A drawing, and whatever else `stitch plan` is given.
    Drawing,
}

/// What the file `design` is.
pub fn kind(design: &Path) -> Kind {
    let extension = design.extension().and_then(OsStr::to_str).unwrap_or_default().to_ascii_lowercase();
    match extension.as_str() {
        "png" | "jpg" | "jpeg" | "heic" | "heif" => Kind::Picture,
        "pes" | "pec" | "dst" | "jef" | "exp" | "vp3" => Kind::Finished,
        "xxx" | "hus" | "vip" | "sew" | "u01" | "art" | "emb" => Kind::Unread,
        _ => Kind::Drawing,
    }
}

/// The endings of the files a person can open.
pub const OPENED: [&str; 12] = ["png", "jpg", "jpeg", "heic", "heif", "svg", "pes", "pec", "dst", "jef", "exp", "vp3"];

/// Whether `design` is a picture, which is traced.
pub fn is_picture(design: &Path) -> bool {
    kind(design) == Kind::Picture
}

/// A machine with one of its hoops.
#[derive(Clone, Debug, PartialEq)]
pub struct Machine {
    /// The profile's id.
    pub id: String,
    /// Its name, such as "Brother PE800 with its 5 × 7 in hoop".
    pub name: String,
    /// Who makes it.
    pub maker: String,
    /// The hoop's field, in millimetres.
    pub hoop: [f32; 2],
    /// The extension of the files it reads.
    pub extension: String,
    /// Whether it cuts the thread between parts itself.
    pub trims: bool,
    /// The threads it knows, to pick from.
    pub spools: Vec<Spool>,
}

impl Machine {
    /// How long a side of a hoop of a person's own may be, in millimetres: `stitch` takes no other.
    pub const OWN_HOOP: std::ops::RangeInclusive<f32> = 10.0..=1000.0;

    /// This machine with a hoop of a person's own, `hoop` large, by the id that `stitch` reads it from.
    pub fn with_own_hoop(&self, hoop: [f32; 2]) -> Machine {
        let [across, down] = hoop;
        let id = format!("{}@{across}x{down}", self.id.split('@').next().unwrap_or_default());
        let model = self.name.split(" with its ").next().unwrap_or_default();
        Machine { id, name: format!("{model} with its {across} × {down} mm hoop"), hoop, ..self.clone() }
    }

    /// Whether its hoop is a person's own.
    pub fn has_own_hoop(&self) -> bool {
        self.id.contains('@')
    }

    fn read(profile: &Value) -> Option<Machine> {
        let text = |key: &str| profile.get(key).and_then(Value::as_str);
        Some(Machine {
            id: text("id")?.to_string(),
            name: text("name")?.to_string(),
            maker: text("maker")?.to_string(),
            hoop: pair(profile.get("hoop_mm")?)?,
            extension: text("format")?.split(' ').next()?.to_ascii_lowercase(),
            trims: !text("trims")?.starts_with("none"),
            spools: Vec::new(),
        })
    }
}

/// A thread of a design, in the order the machine asks for them.
#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
    /// Its colour.
    pub rgb: [u8; 3],
    /// The colour in words, such as "dark blue", or the thread's name.
    pub words: String,
    /// Its places in the file's list, from 1: one, and one more for each time the machine stops and goes on in it.
    pub places: Vec<usize>,
    /// About how many metres of it the design takes.
    pub metres: f32,
}

/// A design as it was planned, before a person picked other threads.
#[derive(Clone, Debug)]
pub struct Planned {
    /// The machine file.
    pub file: Vec<u8>,
    /// Its threads.
    pub threads: Vec<Thread>,
    /// How many threads are left to cut by hand.
    pub trims: u64,
}

/// The letters of words as they sew.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Letters {
    /// How tall the capitals are, in millimetres.
    pub height: f32,
    /// The least and the greatest height their font sews at.
    pub heights: [f32; 2],
    /// Whether something typed isn't in the font.
    pub lacking: bool,
}

/// The loose line round a design that holds the cloth.
#[derive(Clone, Debug)]
pub enum Line {
    /// It is there: how large the design is with it, and the picture without it.
    Round([f32; 2], Picture),
    /// The hoop has no room for it.
    NoRoom,
}

/// A design as it sews.
#[derive(Clone, Debug)]
pub struct Sewn {
    /// The loose line round it, if one was asked for. It is in the file and in the picture, and not in the size.
    pub line: Option<Line>,
    /// The cloth whose colour isn't sewn, if one was told.
    pub cloth: Option<Cloth>,
    /// The machine file.
    pub file: Vec<u8>,
    /// The picture of its stitches.
    pub picture: Picture,
    /// How large it sews, in millimetres.
    pub size: [f32; 2],
    /// The longer side of all of it, with a border that isn't sewn: what `--size` is given. Not known of a picture that fills the hoop.
    pub whole: Option<f32>,
    /// Of a design that came as a machine file, the least and the greatest longer side its stitches allow.
    pub sizes: Option<[f32; 2]>,
    /// Whether its file names no thread, so that its colours are made up.
    pub nameless: bool,
    /// How far it was turned to the right, in degrees.
    pub turn: u16,
    /// Of words, how tall their letters are.
    pub letters: Option<Letters>,
    /// How many stitches it has.
    pub stitches: u64,
    /// About how many minutes it sews.
    pub minutes: u64,
    /// How many threads are left to cut by hand on a machine that cuts none.
    pub trims: u64,
    /// Each time a thread is put on the machine.
    pub threads: Vec<Thread>,
    /// The design in its own threads.
    pub planned: Planned,
}

impl Sewn {
    /// What `stitch` is told so that the design sews `times` as large in `hoop`: of words the letters' height, which their font keeps
    /// between 2 heights, and of anything else the size of all of it, whose border grows and shrinks with what is sewn. A picture
    /// given no size fills the hoop, border and all.
    pub fn asked(&self, times: f32, hoop: [f32; 2]) -> f32 {
        let whole = self.whole.unwrap_or_else(|| filling(self.size, hoop));
        self.letters.map_or(whole * times, |Letters { height, heights: [least, greatest], .. }| (height * times).min(greatest).max(least))
    }

    /// How large what is in its picture is: with the loose line, if one is round it.
    pub fn drawn(&self) -> [f32; 2] {
        if let Some(Line::Round(size, _)) = self.line { size } else { self.size }
    }

    /// Its picture without the loose line.
    fn without_line(&self) -> Picture {
        if let Some(Line::Round(_, bare)) = &self.line { bare.clone() } else { self.picture.clone() }
    }

    /// It as it was planned, before other threads were put in, and without its line.
    pub fn in_its_own_threads(self) -> Sewn {
        let (planned, picture) = (self.planned.clone(), self.without_line());
        Sewn { file: planned.file, threads: planned.threads, trims: planned.trims, picture, line: None, ..self }
    }

    /// This design as `now`, the file of it in other threads, has it. A DST file doesn't say where a thread is cut, so of the cuts
    /// counted in it and those planned the more are taken.
    fn in_threads_of(self, now: Sewn) -> Sewn {
        let trims = now.trims.max(self.planned.trims);
        Sewn { line: now.line, file: now.file, picture: now.picture, threads: now.threads, trims, ..self }
    }

    pub fn read(report: &Value, file: Vec<u8>, picture: &[u8]) -> Option<Sewn> {
        let number = |key: &str| report.get(key).and_then(Value::as_u64);
        let said = |code: &str| items(report, "diagnostics").iter().any(|said| said.get("code").and_then(Value::as_str) == Some(code));
        let mut threads: Vec<Thread> = Vec::new();
        for (place, thread) in (1..).zip(items(report, "threads")) {
            let metres = number_of(thread, "metres")?;
            // A stop keeps the thread that is on the machine.
            if let (Some(true), Some(on)) = (thread.get("stop").and_then(Value::as_bool), threads.last_mut()) {
                on.places.push(place);
                on.metres += metres;
                continue;
            }
            let words = thread.get("words").and_then(Value::as_str)?.to_string();
            threads.push(Thread { rgb: colour(thread.get("color")?.as_str()?)?, words, places: vec![place], metres });
        }
        Some(Sewn {
            line: said(NO_LINE).then_some(Line::NoRoom),
            cloth: None,
            planned: Planned { file: file.clone(), threads: threads.clone(), trims: number("trims")? },
            file,
            picture: Picture::read(picture)?,
            size: pair(report.get("size_mm")?)?,
            sizes: None,
            nameless: said(NAMELESS),
            turn: 0,
            letters: number_of(report, "height_mm").zip(report.get("heights_mm").and_then(pair)).map(|(height, heights)| Letters {
                height,
                heights,
                lacking: said(NO_GLYPH),
            }),
            whole: report.get("drawn_mm").and_then(pair).map(|[across, down]| across.max(down)),
            stitches: number("stitches")?,
            minutes: number("minutes")?,
            trims: number("trims")?,
            threads,
        })
    }
}

/// A picture's pixels.
#[derive(Clone, Debug)]
pub struct Picture {
    /// Its width and height.
    pub size: [usize; 2],
    /// Its pixels, 4 bytes each: red, green, blue and how much covers.
    pub rgba: Vec<u8>,
}

impl Picture {
    /// The picture of a design turned a quarter to the right, turned back, so that its words can be read.
    pub fn turned_back(&self) -> Picture {
        let ([across, down], pixels) = (self.size, self.rgba.as_chunks::<4>().0);
        // The first row of the design before it was turned is the last column of what it is now.
        let places = (0..across).rev().flat_map(|x| (0..down).map(move |y| y * across + x));
        let rgba = places.flat_map(|place| pixels.get(place).copied().unwrap_or_default()).collect();
        Picture { size: [down, across], rgba }
    }

    /// It as a PNG file.
    pub fn png(&self) -> Option<Vec<u8>> {
        let [width, height] = self.size.map(u32::try_from);
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, width.ok()?, height.ok()?);
        encoder.set_color(png::ColorType::Rgba);
        encoder.write_header().ok()?.write_image_data(&self.rgba).ok()?;
        Some(file)
    }

    /// The PNG `bytes`, as `stitch` writes it: 8 bits a channel, with or without alpha.
    pub fn read(bytes: &[u8]) -> Option<Picture> {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().ok()?;
        let mut pixels = vec![0; reader.output_buffer_size()?];
        let frame = reader.next_frame(&mut pixels).ok()?;
        pixels.truncate(frame.buffer_size());
        let rgba = match frame.color_type {
            png::ColorType::Rgba => pixels,
            png::ColorType::Rgb => pixels.as_chunks::<3>().0.iter().flat_map(|rgb| rgb.iter().copied().chain([255])).collect(),
            _ => return None,
        };
        Some(Picture { size: [usize::try_from(frame.width).ok()?, usize::try_from(frame.height).ok()?], rgba })
    }
}

/// How many times as large a finished design may sew: `stitch convert --scale` takes no other.
const FINISHED: [f32; 2] = [0.9, 1.1];
/// `stitch`'s code for a design that doesn't fit the hoop.
const TOO_LARGE: &str = "SC-E0701";
/// Its code for a design with nothing to sew.
const NOTHING: &str = "SC-E0010";
/// Its code for characters a font lacks.
pub const NO_GLYPH: &str = "SC-W1107";
/// Its code for a design round which the hoop has no room for a loose line.
const NO_LINE: &str = "SC-W0704";
/// Its code for a file that names no thread, whose colours are made up.
const NAMELESS: &str = "SC-W0604";
/// What is said of a file that can't be sewn, for whatever reason.
const UNOPENED: &str = "StitchCraft couldn't open this one. Try another picture, or save this one again as a PNG or JPEG file.";
/// What is said of a machine file in a format that isn't read.
const UNREAD: &str = "StitchCraft can't read this kind of file yet. If you bought the design, look in its folder for the same one ending in PES, DST, JEF, EXP or VP3.";
/// What is said of words that can't be sewn.
const UNLETTERED: &str = "StitchCraft couldn't sew these words in these letters. Go back and choose other letters.";
/// What is said of words too long for the hoop.
pub const TOO_LONG: &str = "These words are too long for your hoop in these letters. Go back and choose Tiny, or put the words on more lines.";

/// What is said when all of a design has the cloth's colour.
const ALL_BARE: &str = "On cloth of this color nothing is left to sew, so the design is as it was.";
/// What is said when a hoop holds the design and not the border round it.
const NO_ROOM_FOR_BORDER: &str = "Your hoop has no room for this border. Try another one, or choose a bigger hoop.";

/// Why something didn't work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    /// What it means and what to do, in plain words.
    pub plain: &'static str,
    /// What `stitch` said, for whoever helps.
    pub details: String,
}

impl Trouble {
    /// Whether the design doesn't fit the hoop.
    pub fn is_too_large(&self) -> bool {
        self.details.starts_with(TOO_LARGE)
    }

    /// The trouble with the diagnostic `code`, or none, of which `stitch` said `details`.
    pub fn of(code: &str, details: &str) -> Trouble {
        let plain = match code {
            TOO_LARGE => "This design is too big for your hoop. Choose a bigger hoop.",
            "SC-E0815" => "A part of StitchCraft is missing, so pictures can't be opened. Please install StitchCraft again.",
            "SC-E0828" => "This computer can't open iPhone photos. On the phone, mail the photo to yourself, save it from the mail and open that.",
            "SC-E0816" => "StitchCraft couldn't turn this picture into shapes. Try another picture: large, clear shapes work best.",
            _ => UNOPENED,
        };
        Trouble { plain, details: details.to_string() }
    }
}

/// The first error among a report's diagnostics.
fn first_error(report: &Value) -> Option<Trouble> {
    let error = items(report, "diagnostics").iter().find(|said| said.get("severity").and_then(Value::as_str) == Some("error"))?;
    let text = |key: &str| error.get(key).and_then(Value::as_str).unwrap_or_default();
    Some(Trouble::of(text("code"), &format!("{}: {}", text("code"), text("message"))))
}

/// The list under `key`, empty when there is none.
pub fn items<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The number under `key`.
fn number_of(value: &Value, key: &str) -> Option<f32> {
    value.get(key).and_then(Value::as_f64).map(|number| number as f32)
}

/// 2 numbers.
fn pair(value: &Value) -> Option<[f32; 2]> {
    let number = |at: usize| value.get(at).and_then(Value::as_f64).map(|number| number as f32);
    Some([number(0)?, number(1)?])
}

/// A colour written `#rrggbb`.
fn colour(text: &str) -> Option<[u8; 3]> {
    let number = u32::from_str_radix(text.strip_prefix('#').filter(|digits| digits.len() == 6)?, 16).ok()?;
    let [_, red, green, blue] = number.to_be_bytes();
    Some([red, green, blue])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_report_is_read_and_a_stop_is_no_new_thread() {
        let mut png = Vec::new();
        let mut encoder = png::Encoder::new(&mut png, 1, 1);
        encoder.set_color(png::ColorType::Rgb);
        encoder.write_header().unwrap().write_image_data(&[1, 2, 3]).unwrap();
        let mut report = json!({
            "size_mm": [60.4, 50], "stitches": 5794, "minutes": 10, "trims": 2,
            "threads": [{ "color": "#1f3a6e", "words": "dark blue", "stop": false, "metres": 12.5 }, { "color": "#1f3a6e", "words": "dark blue", "stop": true, "metres": 2.0 }],
        });
        let sewn = Sewn::read(&report, vec![7], &png).unwrap();
        assert_eq!((sewn.size, sewn.stitches, sewn.minutes, sewn.trims, &sewn.file[..]), ([60.4, 50.0], 5794, 10, 2, &[7][..]));
        assert_eq!(sewn.threads, [Thread { rgb: [0x1f, 0x3a, 0x6e], words: "dark blue".to_string(), places: vec![1, 2], metres: 14.5 }]);
        assert!(sewn.planned.file == [7] && sewn.planned.threads == sewn.threads);
        assert_eq!((sewn.picture.size, &sewn.picture.rgba[..]), ([1, 1], &[1, 2, 3, 255][..]));
        assert_eq!(sewn.letters, None);
        // A report of words has their height, and says when the font lacks something typed.
        (report["height_mm"], report["heights_mm"]) = (json!(17), json!([13.6, 23.8]));
        let letters = Letters { height: 17.0, heights: [13.6, 23.8], lacking: false };
        assert_eq!(Sewn::read(&report, vec![7], &png).unwrap().letters, Some(letters));
        report["diagnostics"] = json!([{ "severity": "warning", "code": "SC-W1107", "message": "no glyph" }]);
        assert_eq!(Sewn::read(&report, vec![7], &png).unwrap().letters, Some(Letters { lacking: true, ..letters }));
        report["size_mm"] = json!([1]);
        assert!(Sewn::read(&report, vec![7], &png).is_none());
    }

    #[test]
    fn a_design_in_other_threads_keeps_the_cuts_its_file_does_not_tell() {
        let picture = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/icon.png")).unwrap();
        let sewn = |file: u8, trims: u64| {
            let report = json!({ "size_mm": [60.4, 50], "stitches": 5794, "minutes": 10, "trims": trims, "threads": [] });
            Sewn::read(&report, vec![file], &picture).unwrap()
        };
        for (planned, told, cut) in [(8, 0, 8), (2, 3, 3)] {
            let now = sewn(1, planned).in_threads_of(sewn(2, told));
            assert_eq!((now.file, now.planned.file, now.trims), (vec![2], vec![1], cut));
        }
    }

    #[test]
    fn a_line_round_a_design_is_in_its_picture_and_not_in_its_size() {
        let png = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/icon.png")).unwrap();
        let report =
            json!({ "size_mm": [60, 50], "stitches": 5794, "minutes": 10, "trims": 2, "threads": [], "diagnostics": [{ "code": "SC-W0704" }] });
        let full = Sewn::read(&report, vec![1], &png).unwrap();
        assert!(matches!(full.line, Some(Line::NoRoom)) && full.drawn() == [60.0, 50.0]);
        let bare = Picture { size: [1, 1], rgba: vec![9; 4] };
        let round = Sewn { line: Some(Line::Round([70.0, 60.0], bare.clone())), file: vec![2], ..full };
        assert_eq!((round.size, round.drawn()), ([60.0, 50.0], [70.0, 60.0]));
        let own = round.in_its_own_threads();
        assert_eq!((own.file, own.picture.rgba, own.line.is_none()), (vec![1], bare.rgba, true));
    }

    #[test]
    fn a_machine_is_read_with_its_hoop_and_file() {
        let profile = json!({ "id": "a", "name": "A", "maker": "B", "hoop_mm": [130.0, 180.0], "format": "PES v1", "trims": "none (cut jump threads by hand)" });
        let machine = Machine::read(&profile).unwrap();
        assert_eq!((machine.maker.as_str(), machine.hoop, machine.extension.as_str(), machine.trims), ("B", [130.0, 180.0], "pes", false));
    }

    #[test]
    fn an_error_is_told_in_plain_words_with_what_stitch_said() {
        let report = json!({ "diagnostics": [
            { "severity": "warning", "code": "SC-W0702", "message": "large" },
            { "severity": "error", "code": "SC-E0701", "message": "The design is 200 mm wide." },
        ] });
        let trouble = first_error(&report).unwrap();
        assert!(trouble.plain.contains("too big for your hoop") && trouble.details == "SC-E0701: The design is 200 mm wide.");
        assert!(first_error(&json!({})).is_none());
        let missing = Programs { stitch: "no/such/program".into(), vectorcraft: "no".into(), fonts: "no".into() };
        assert!(missing.machines().unwrap_err().details.contains("no/such/program"));
        let machine = Machine {
            id: "a".into(),
            name: "A".into(),
            maker: "A".into(),
            hoop: [1.0, 1.0],
            extension: "pes".into(),
            trims: true,
            spools: Vec::new(),
        };
        let words = missing.sew(&Design::Words("Anna".into(), "a_font".into()), &machine, 0, None).unwrap_err();
        assert!(words.plain == UNLETTERED && words.details.contains("no/such/program"));
    }

    #[test]
    fn a_bend_is_asked_for_and_kept_by_its_name() {
        assert_eq!(Bow::ALL.map(|(bow, _)| bow.asked()), [None, Some("--bend=120"), Some("--bend=-120")]);
        assert!(Bow::ALL.iter().all(|(bow, _)| Bow::read(bow.kept()) == Some(*bow)) && Bow::read("sideways").is_none());
    }

    #[test]
    fn there_are_letterings_to_choose_from_each_with_a_name() {
        let names: Vec<_> = letterings().collect();
        assert!(names.len() > 5 && names.iter().all(|(font, name)| !font.is_empty() && !name.contains(' ')), "{names:?}");
        assert!(TOO_LONG.contains(names.last().unwrap().1), "the smallest letters are the ones advised");
    }

    #[test]
    fn a_turned_picture_is_turned_back() {
        let picture = |size, pixels: &[u8]| Picture { size, rgba: pixels.iter().flat_map(|pixel| [*pixel; 4]).collect() };
        // 1 2 3 over 4 5 6, turned to the right, is 4 1, 5 2, 6 3.
        let back = picture([2, 3], &[4, 1, 5, 2, 6, 3]).turned_back();
        assert_eq!((back.size, back.rgba), ([3, 2], picture([3, 2], &[1, 2, 3, 4, 5, 6]).rgba));
    }

    #[test]
    fn a_finished_design_fits_as_it_is_or_turned_or_a_little_smaller() {
        let hoop = [130.0, 180.0];
        assert_eq!(fitted([100.0, 100.0], hoop, None), Some((false, 1.0)));
        // As large as is asked for, and no more than a tenth.
        assert_eq!(fitted([100.0, 100.0], hoop, Some(105.0)), Some((false, 1.05)));
        assert_eq!([Some(150.0), Some(20.0)].map(|size| fitted([100.0, 100.0], hoop, size)), [Some((false, 1.1)), Some((false, 0.9))]);
        assert_eq!(fitted([170.0, 100.0], hoop, None), Some((true, 1.0)), "it lies along the hoop");
        assert_eq!(fitted([129.0, 189.0], hoop, None), Some((false, 179.0 / 189.0)));
        assert_eq!(fitted([200.0, 200.0], hoop, None), None);
    }

    #[test]
    fn what_is_inside_a_border_gets_smaller_when_the_hoop_does_not_hold_the_patch() {
        let hoop = [130.0, 180.0];
        assert_eq!([[130.0, 130.0], [100.0, 180.0]].map(|size| smaller(size, hoop)), [None, None]);
        // A circle 131 mm across is 120 without the border, and 118 fit.
        assert_eq!(smaller([131.0, 131.0], hoop), Some(118.0 / 120.0));
        assert_eq!(smaller([100.0, 191.0], hoop), Some(168.0 / 180.0));
    }

    #[test]
    fn a_border_is_asked_for_by_its_shape_and_with_its_fabric() {
        assert_eq!(Edge::ALL.map(|(edge, _)| Border::of(edge).asked()), ["outline", "circle", "rectangle"]);
        assert_eq!(Border { fabric: true, ..Border::of(Edge::Circle) }.asked(), "circle,fabric");
    }

    #[test]
    fn only_a_planned_design_is_asked_for_as_large_as_its_patch() {
        let file = |name: &str| Design::File(name.into());
        let designs = [file("a.png"), file("a.svg"), file("a.pes"), Design::Words("Rose".into(), "a-font".into())];
        assert_eq!(designs.map(|design| sized_with_its_border(&design)), [true, true, false, false]);
    }

    #[test]
    fn a_file_is_told_by_its_ending_and_every_one_that_is_offered_opens() {
        assert_eq!(
            ["a.JPG", "a.Pes", "a.vp3", "a.hus", "a.svg", "a"].map(|name| kind(Path::new(name))),
            [Kind::Picture, Kind::Finished, Kind::Finished, Kind::Unread, Kind::Drawing, Kind::Drawing]
        );
        assert!(OPENED.iter().all(|ending| kind(Path::new(&format!("a.{ending}"))) != Kind::Unread));
    }

    #[test]
    fn a_picture_is_told_by_its_extension() {
        assert!(
            is_picture(Path::new("a.JPG"))
                && is_picture(Path::new("IMG_1.HEIC"))
                && is_picture(Path::new("b.png"))
                && !is_picture(Path::new("c.svg"))
        );
    }

    #[test]
    fn a_thread_is_changed_as_a_person_picks_one_after_another() {
        let spool = |rgb: [u8; 3], named: Option<&str>| Spool { rgb, name: "Pink".to_string(), named: named.map(str::to_string) };
        let changes = [Change { from: [1, 2, 3], to: spool([9, 9, 9], Some("Pink")) }, Change { from: [9, 9, 9], to: spool([10, 11, 12], None) }];
        // The second of 2 threads of a name is told by its colour.
        assert_eq!([as_asked(after([1, 2, 3], &changes[..1])), as_asked(after([1, 2, 3], &changes))], ["Pink", "#0a0b0c"]);
        assert_eq!(as_asked(after([255, 0, 128], &changes)), "#ff0080");
    }

    #[test]
    fn spools_lie_as_a_person_looks_for_them() {
        let listed = [("Red", "#e00000"), ("Black", "#000000"), ("Sky", "#80c0ff"), ("White", "#f0f0f0"), ("Navy", "#000080"), ("Sky", "#90c0ff")];
        let report = json!({ "threads": listed.map(|(name, color)| json!({ "name": name, "color": color })) });
        let spools = spools(&report);
        assert_eq!(spools.iter().map(|spool| spool.name.as_str()).collect::<Vec<_>>(), ["White", "Black", "Red", "Sky", "Sky", "Navy"]);
        assert_eq!(spools.iter().filter(|spool| spool.named.is_none()).map(|spool| spool.rgb).collect::<Vec<_>>(), [[0x90, 0xc0, 0xff]]);
    }
}
