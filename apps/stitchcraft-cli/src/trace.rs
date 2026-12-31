//! A picture traced by VectorCraft's command line, which `stitch plan picture.png` then sews digitized
//! automatically (`REQ-CLI-012`, `REQ-CLI-013`; ADR-0015, `docs/src/design/image-to-embroidery.md` ›
//! Pictures from the command line).
//!
//! **Why VectorCraft traces.** StitchCraft traces nothing itself: VectorCraft's Image Trace does, measured
//! by its own harness, so a picture given to `stitch` sews as the same picture traced in VectorCraft does,
//! and a fix to the tracer helps both. Library crates start no processes, so running VectorCraft's command
//! line is the `stitch` app's.
//!
//! **The steps** ([`steps`]) are the compatibility gate's `trace` case's, which the user takes by hand in
//! the tutorial: the machine's threads, as `stitch palette` writes them, loaded as a swatch library; the
//! picture placed from its bytes; Image Trace in colour with that library's colours as they are, by the
//! Abutting method, so that the shapes share their edges; and Expand, which keeps the paths. The picture is
//! fitted, its aspect kept, inside a square `--size` millimetres across, or else inside the machine's hoop
//! [`HOOP_MARGIN`] in from each side, so that any picture sews without a size given. Image Trace keeps at
//! most `--colours` of the library's colours, [`COLOURS`] of the machine's threads unless it says otherwise: Image
//! Trace's own default.
//!
//! **A flat drawing's own colours** (`REQ-CLI-038` to `REQ-CLI-040`). A logo is traced so, as it is given, in a library of
//! exactly the colours it is drawn in ([`own`]). The colours kept and left out are its own too, so it is traced once. A
//! picture that can't be read for its colours is traced in the machine's threads, and the 2 paragraphs on a kept and a
//! dropped colour below are of that.
//!
//! **The fitting** ([`Fitting`]). Image Trace's fitting options, left at their defaults, draw a traced
//! outline with more points than thread can show: a staircase of pixels keeps its steps as corners, and
//! each curve follows the pixels closely. Measured on the repository's traced pictures, Paths [`PATHS`] and
//! Corners [`CORNERS`] draw them with about a third fewer anchors and fewer jags, for the same colour error
//! against the picture, and the tracer still fits each edge once for both shapes that share it. They are
//! sent only with `--fewer-points`, for every style, since the stitch rule a shape gets still reacts to how
//! its outline is drawn: on the traced dogs a third to a half of the shapes change their rule, and more of
//! the design sews thick (`REQ-CLI-024`; `docs/src/design/image-to-embroidery.md` › Outlines thread can't
//! show). Without it the steps leave every fitting option at Image Trace's default. Every VectorCraft
//! release the compatibility gate supports reads both options.
//!
//! **Why the margin.** A picture's shapes reach its edge, and digitized automatically, a satin column along
//! the edge sews past it: its thread ends past its rails by the rules' extra width
//! (`auto_extra_width_mm`), and a rail may lie as far outside the shape as shapes still meet
//! ([`TOUCHING`](stitchcraft_engine::auto::TOUCHING)). A picture fitted to the hoop itself would sew past
//! the hoop, which refuses it (`SC-E0701`). The margin holds that reach and room besides. It is as wide as when columns
//! reached 0.4 mm past their rails: a narrower one would sew every picture at another size. A `--size` is the picture's own, as the user asks for it.
//!
//! **The program** is the one `--vectorcraft-cli` names, or else [`PROGRAM`] on the PATH, which
//! [`Command`] looks for. `vectorcraft-cli run --commands -` reads the steps from standard input, where a
//! picture's bytes fit whatever their size, and saves the document into a folder of the command's own beside
//! the machine file ([`Scratch`]), which is removed with it once it is read. It runs with
//! `VECTORCRAFT_NO_PREFS` set, so that it neither reads nor writes the user's VectorCraft preferences, and a
//! picture traces the same for everyone. Its standard input is written from a thread of its own while its
//! standard error is read, so that neither waits on the other.
//!
//! **A photo** (`REQ-CLI-028`) isn't traced as it is: it is laid flat in a few colours picked from it
//! ([`crate::photo`]), and that picture is placed and traced in a library of exactly those colours. With threads
//! kept or dropped the colours are picked from the machine's threads, all at once, so it is traced once. What
//! follows is of a flat drawing.
//!
//! **A kept colour** (`REQ-AUTO-160`). Image Trace chooses which of the library's colours a picture gets,
//! and gives none a place among them: its `keepColors` traces only the listed colours and leaves the rest of
//! the picture out. So a picture with kept threads ([`Tracing::kept`]) is traced twice ([`picture`]). First
//! in at most `--colours` less the kept threads, 2 at the least, chosen from the machine's threads without
//! the kept ones: the threads the tracer would give the rest of the picture. Then again in a library of
//! exactly those threads and the kept ones, in at most `--colours` of them, and that trace is the design.
//! With as many kept threads as `--colours`, the first trace is left out. A kept thread the second trace
//! leaves out, since no pixel lies nearer it than the other threads, is said with `SC-W0822`. The threads
//! the first trace used are its shapes' fills, read as `stitch plan` reads the document, in loops over what
//! that reading's budget already bounded.
//!
//! **A dropped colour** (`REQ-AUTO-161`). `--drop-colour` leaves threads out of every trace's library
//! ([`Tracing::dropped`]), so that their pixels take the nearest of the others. A picture with dropped
//! threads and none kept is traced once, in the library without them. A merge of 2 traced colours into one
//! thread is not built: measured, leaving out the nearer of the 2 nearest threads is the tracer's own trace
//! in one colour fewer.
//!
//! **What fails.** A program that can't be started is `SC-E0815`, and one that fails or saves no document is
//! `SC-E0816`, which ends with the end of what it said on standard error, each character a terminal would
//! act on escaped ([`printable`]).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use stitchcraft_core::{Budget, Code, Diagnostic, Fix, Mm};
use stitchcraft_plan::palette::color::{Lab, ciede2000};
use stitchcraft_plan::palette::{PaletteEntry, words};
use stitchcraft_plan::{MachineProfile, Rgb};

use crate::cli::TracingArgs;
use crate::colours::{self, Given, Unchosen};
use crate::commands::{palette, printable};
use crate::files::{self, Scratch};
use crate::photo::own::{self, Found};
use crate::photo::turns::Taken;
use crate::photo::{Before, FULL_PER_MM, Laying, MOST_CHANGES, Named, apart, colour};
use crate::resize::Size;
use crate::subject::Provider;

/// Image Trace's Paths for a picture traced with the fewest points ([`Fitting::Fewest`]): its curves follow
/// the pixels least closely, within about 0.8 pixels.
pub const PATHS: u32 = 0;
/// Image Trace's Corners for a picture traced with the fewest points ([`Fitting::Fewest`]): a turn of 90° or
/// more makes a corner, so a staircase of pixels is fitted as a line.
pub const CORNERS: u32 = 0;

/// How Image Trace fits the outlines of a picture `stitch plan` traces ([the module](self)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fitting {
    /// With the fewest points that keep the picture: Paths [`PATHS`] and Corners [`CORNERS`], as
    /// `--fewer-points` asks.
    Fewest,
    /// With Image Trace's defaults: no fitting option is sent. Without `--fewer-points`.
    Defaults,
}

/// The extensions of the pictures `stitch plan` traces, in any case.
pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", crate::phone::EXTENSIONS[0], crate::phone::EXTENSIONS[1]];
/// How many colours Image Trace keeps of a flat drawing when `--colours` doesn't say: its own default. A photo
/// gets [`crate::photo::COLOURS`].
pub const COLOURS: u32 = 6;
/// How far in from each side of the machine's hoop a picture given no size is fitted: as far as an automatic
/// satin column along the picture's edge sews past it ([the module](self)).
pub const HOOP_MARGIN: Mm = Mm::from_tenths(5);
/// VectorCraft's command line, looked for on the PATH when `--vectorcraft-cli` names none.
pub const PROGRAM: &str = "vectorcraft-cli";
/// Where VectorCraft publishes its command line, with each release.
const RELEASES: &str = "https://github.com/storytold/vectorcraft/releases";
/// The name the threads are loaded as a swatch library under.
const LIBRARY: &str = "threads.gpl";
/// The document VectorCraft saves, in its folder.
const SAVED: &str = "traced.vectorcraft";
/// How many of the last lines VectorCraft said on standard error a failure keeps, and how many characters.
const SAID_LINES: usize = 10;
const SAID_CHARS: usize = 2_000;

/// Whether the design at `path` is a picture, by its extension.
pub fn is_picture(path: &Path) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str()).unwrap_or_default();
    EXTENSIONS.iter().any(|known| extension.eq_ignore_ascii_case(known))
}

/// The steps VectorCraft's command line runs to trace the picture `bytes`, named `name`, in the threads of
/// `profile`: fitted inside a square `size` across, or else inside the machine's hoop [`HOOP_MARGIN`] in from
/// each side, and traced in at most `colours` of them with the `fitting` ([the module](self)). `file.place`
/// fits the picture inside its `rect`, `[x, y, width, height]` in points.
pub fn steps(name: &str, bytes: &[u8], profile: &MachineProfile, size: Option<Mm>, colours: u32, fitting: Fitting) -> Value {
    steps_in(&palette::gpl(profile), name, bytes, profile, size, colours, fitting)
}

/// [`steps`], with the swatch library `library`, a GIMP palette of the machine's threads, in place of all
/// of them.
#[allow(clippy::too_many_arguments)]
fn steps_in(library: &str, name: &str, bytes: &[u8], profile: &MachineProfile, size: Option<Mm>, colours: u32, fitting: Fitting) -> Value {
    let rect = match size {
        Some(size) => [0.0, 0.0, size.to_points(), size.to_points()],
        None => {
            let (margin, hoop) = (HOOP_MARGIN.to_points(), profile.hoop);
            [margin, margin, hoop.width.to_points() - 2.0 * margin, hoop.height.to_points() - 2.0 * margin]
        }
    };
    let mut trace = json!({
        "mode": "color",
        "palette": "documentLibrary",
        "library": format!("loaded/{LIBRARY}"),
        "colors": colours,
        "method": "abutting",
    });
    if let (Fitting::Fewest, Some(options)) = (fitting, trace.as_object_mut()) {
        options.insert("paths".to_string(), json!(PATHS));
        options.insert("corners".to_string(), json!(CORNERS));
    }
    json!([
        {"command": "swatch.library.load", "params": {"name": LIBRARY, "data": library}},
        {"command": "file.place", "params": {"name": name, "dataBase64": stitchcraft_vectorcraft::base64(bytes), "rect": rect}},
        {"command": "imageTrace.make", "params": {"params": trace}},
        {"command": "imageTrace.expand"},
    ])
}

/// The document VectorCraft's command line saves of the picture `name` when it runs `steps`, into the folder
/// `scratch`: the program `program` names, or else [`PROGRAM`] on the PATH. `SC-E0815` when it can't be
/// started, and `SC-E0816` when it fails or saves no document.
pub fn traced(program: Option<&Path>, name: &str, steps: &Value, scratch: &Scratch) -> Result<Vec<u8>, Diagnostic> {
    let saved = scratch.path().join(SAVED);
    let path = program.map_or_else(|| PathBuf::from(PROGRAM), Path::to_path_buf);
    let mut child = Command::new(&path)
        .args(["run", "--commands", "-", "--export"])
        .arg(&saved)
        .env("VECTORCRAFT_NO_PREFS", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| not_started(program, &e))?;
    // A thread writes the steps while this one reads what the program says, so that a program that says much
    // before it reads them all can't wait on a full pipe while this waits on it. One that stops reading ends
    // the writing, and its exit status says why.
    let input = steps.to_string().into_bytes();
    let writer = child.stdin.take().map(|mut stdin| std::thread::Builder::new().spawn(move || stdin.write_all(&input)));
    let output = child.wait_with_output().map_err(|e| failed(name, &format!("it could not be waited for ({e}).")))?;
    if let Some(Ok(writer)) = writer {
        // How the writing went is the program's to say: it reads all the steps, or stops with an error.
        let _ = writer.join();
    }
    if !output.status.success() {
        let status = output.status;
        let ended = status.code().map_or_else(|| format!("it was stopped ({status})"), |code| format!("it ended with status {code}"));
        let why = said(&output.stderr).map_or_else(|| format!("{ended}, and said nothing."), |said| format!("{ended}, and said: {said}"));
        return Err(failed(name, &why));
    }
    files::read_capped(&saved).map_err(|e| failed(name, &format!("it saved no document ({e}).")))
}

/// What a style says a picture is ([`crate::cli::ReadingArgs::told`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    /// A photo, whatever its pixels say.
    Photo,
    /// A drawing, when its flat pixels are one's, however many pieces it falls into.
    Drawing,
    /// A photo of a sewn patch ([`crate::photo::patch`]), unless it is a flat drawing by its pixels: that has no light and shade.
    Patch,
}

/// How a picture is traced, as `--vectorcraft-cli`, `--size`, `--colours`, `--fewer-points` and
/// `--keep-colour` ask ([the module](self)).
#[derive(Clone, Debug, PartialEq)]
pub struct Tracing<'a> {
    /// The program that traces, or else [`PROGRAM`] on the PATH.
    pub program: Option<&'a Path>,
    /// The picture's longer side, or else the hoop's.
    pub size: Option<Mm>,
    /// How many colours at the most, when `--colours` says.
    pub colours: Option<u32>,
    /// How its outlines are fitted.
    pub fitting: Fitting,
    /// The machine's threads the picture keeps, each once, in the order named.
    pub kept: Vec<&'static PaletteEntry>,
    /// The machine's threads the picture is traced without, each once, in the order named.
    pub dropped: Vec<&'static PaletteEntry>,
    /// The colours kept and the colours left out as a person gave them, for a flat drawing's own colours.
    pub given: [Vec<Given>; 2],
    /// How it is laid flat first, when it is a photo.
    pub laying: Laying,
    /// What the style asked for says it is.
    pub told: Option<Told>,
}

impl<'a> Tracing<'a> {
    /// The tracing `args` ask for the picture `bytes`, traced for `profile`; or the usage error that says
    /// why it can't be, before VectorCraft runs: a kept colour that is no thread, or more kept threads than
    /// colours. `told` is what the style asked for says it is.
    pub fn asked(args: &'a TracingArgs, bytes: &[u8], profile: &MachineProfile, told: Option<Told>) -> Result<Tracing<'a>, String> {
        const KEEP: &str = "--keep-colour";
        const DROP: &str = "--drop-colour";
        let palette = profile.palette.palette();
        let colours = args.colours.unwrap_or(COLOURS);
        let read = |given: &[colours::Colour], option: &str| {
            colours::given(given, option, palette, &mut colours::pixels(bytes, option)).map_err(|Unchosen::Usage(why)| why)
        };
        let given = [read(&args.keep_colour, KEEP)?, read(&args.drop_colour, DROP)?];
        let [kept, dropped] = [0, 1].map(|at| colours::each_once(given.get(at).map_or(&[], Vec::as_slice)));
        if let Some(both) = kept.iter().find(|entry| held(&dropped, entry)) {
            return Err(format!("{KEEP} and {DROP} both name the thread {}: keep it or leave it out", both.name));
        }
        if u32::try_from(kept.len()).map_or(true, |count| count > colours) {
            return Err(format!("{KEEP} keeps {} threads, more than the {colours} colours of --colours", kept.len()));
        }
        if colours::threads(palette).filter(|entry| !held(&dropped, entry)).nth(1).is_none() {
            return Err(format!("{DROP} leaves {} with fewer than 2 threads to trace in", palette.name));
        }
        let fitting = if args.fewer_points { Fitting::Fewest } else { Fitting::Defaults };
        Ok(Tracing {
            program: args.vectorcraft_cli.as_deref(),
            size: args.size.and_then(Size::of_a_picture),
            colours: args.colours,
            fitting,
            kept,
            dropped,
            given,
            laying: Laying::FIRST,
            told,
        })
    }

    /// The threads named with `--keep-colour` and `--drop-colour`, for a photo's colours to be picked from: the kept
    /// ones, and the machine's others without the dropped; nothing when none is named.
    #[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no photo.
    fn named(&self, profile: &MachineProfile) -> Option<Named> {
        let named = !self.kept.is_empty() || !self.dropped.is_empty();
        let others = colours::threads(profile.palette.palette()).filter(|entry| !held(&self.dropped, entry) && !held(&self.kept, entry));
        named.then(|| Named { kept: self.kept.iter().map(|entry| entry.color).collect(), others: others.map(|entry| entry.color).collect() })
    }
}

/// The document VectorCraft's command line traces the picture `bytes`, named `name`, into for `profile`, as
/// `tracing` asks, into the folder `scratch`, with what was said of it: a photo's colours (`SC-I1208`), a picture
/// that couldn't be read for them (`SC-W1209`), and the threads kept that it lacks (`SC-W0822`); or why it
/// wasn't traced, as [`traced`] says. What laying the same photo `before` found is taken from there. The subject of a photo is
/// found by the models that `models` gives; without them it isn't looked for, as in a picture whose subject was cut out. A
/// flat drawing with kept threads is traced twice ([the module](self)).
pub fn picture(
    name: &str,
    bytes: &[u8],
    profile: &MachineProfile,
    (tracing, before, models): (&Tracing<'_>, &mut Before, Option<&Provider>),
    scratch: &Scratch,
) -> Result<(Vec<u8>, Vec<Diagnostic>), Diagnostic> {
    let mut said = match photo(bytes, profile, tracing, (before, models))? {
        Photo::Laid { png, colours, per_mm, looks, on_paper } => {
            let laid = photo_laid(&colours, looks);
            let (document, mut said) = photo_traced(name, (&png, &colours, laid), profile, tracing, scratch)?;
            said.extend(tracing.told.is_none().then(|| photo_styled(on_paper)));
            said.extend(laid_coarser(per_mm));
            said.extend(subject_favoured(before));
            return Ok((document, said));
        }
        Photo::Patch { png, colours, cut } => {
            let (document, mut said) = photo_traced(name, (&png, &colours, patch_laid(&colours)), profile, tracing, scratch)?;
            said.extend(cut.then(patch_cut));
            return Ok((document, said));
        }
        Photo::Drawing(Some(drawn)) => return drawn_traced(name, bytes, &drawn, profile, tracing, scratch),
        Photo::Drawing(None) => Vec::new(),
        Photo::NotRead(why) => vec![why],
    };
    let (document, untraced) = drawing_traced(name, bytes, profile, tracing, scratch)?;
    said.extend(untraced);
    Ok((document, said))
}

/// Whether the picture `bytes` was cut out of its paper already ([`crate::photo::paper::is_cut_out`]): no paper is looked for
/// round it then. A picture that can't be read isn't known to be.
#[cfg(feature = "cutout")]
pub fn is_cut_out(bytes: &[u8]) -> bool {
    use crate::photo::{Pixels, paper};
    use stitchcraft_cutout::{Picture, Work};

    let side = |side: u32| usize::try_from(side).unwrap_or(usize::MAX);
    Picture::decode(bytes, &mut Work::new(Budget::DEFAULT))
        .is_ok_and(|picture| paper::is_cut_out(Pixels { width: side(picture.width()), height: side(picture.height()), rgba: picture.rgba() }))
}

/// A build without the `cutout` feature decodes no picture.
#[cfg(not(feature = "cutout"))]
pub fn is_cut_out(_: &[u8]) -> bool {
    false
}

/// What a picture is, to trace it.
#[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no photo.
enum Photo {
    /// A photo, laid flat in colours picked from it: a PNG file, its colours, how many of its pixels are a millimetre, and
    /// what its pixels look like, and whether it is of a thing on plain white paper.
    Laid { png: Vec<u8>, colours: Vec<Rgb>, per_mm: f64, looks: Looks, on_paper: bool },
    /// A patch, laid flat in its threads: a PNG file, its colours, and whether something lay round it, which is left out.
    Patch { png: Vec<u8>, colours: Vec<Rgb>, cut: bool },
    /// A flat drawing, to trace in its own colours; or in the machine's threads, when none of its colours is left.
    Drawing(Option<Drawn>),
    /// It couldn't be read, so it is traced as it is, and why (`SC-W1209`).
    NotRead(Diagnostic),
}

/// What the pixels of a picture laid as a photo look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no photo.
enum Looks {
    /// A photo's.
    Photo,
    /// A flat drawing's, and the photo style was asked for (`REQ-CLI-037`).
    Drawing,
    /// A flat drawing's, but in more pieces than any drawing has ([`own::pieces`], `REQ-CLI-045`).
    Pieces,
    /// A flat drawing's, but much of the rest is as rough as fur or leaves ([`crate::photo::rough`]).
    Rough,
}

/// A flat drawing to trace in its own colours.
#[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no drawing.
struct Drawn {
    /// Its colours ([`own`]).
    colours: Vec<Rgb>,
    /// Which of them each colour kept is.
    kept: Vec<Kept>,
    /// Each colour that joined one of them it looks like, with that one ([`own::twins`]).
    alike: Vec<Joined>,
    /// It as a PNG file without its grain and with the false lines of its soft edges painted over ([`own::rims`]), when it has any.
    painted: Option<Vec<u8>>,
    /// Whether grain was taken off it ([`crate::photo::grain`], `SC-I1220`).
    grain: bool,
}

/// The picture `bytes`, laid flat for `profile` when it is a photo ([`crate::photo`]).
#[cfg(feature = "cutout")]
fn photo(
    bytes: &[u8],
    profile: &MachineProfile,
    tracing: &Tracing<'_>,
    (before, models): (&mut Before, Option<&Provider>),
) -> Result<Photo, Diagnostic> {
    use crate::photo;
    use stitchcraft_cutout::{Picture, Work};

    let picture = match Picture::decode(bytes, &mut Work::new(Budget::DEFAULT)) {
        Ok(picture) => picture,
        Err(said) => return Ok(Photo::NotRead(not_read(&said.message))),
    };
    let [width, height] = [picture.width(), picture.height()];
    let pixels = |side: u32| usize::try_from(side).unwrap_or(usize::MAX);
    let decoded = photo::Pixels { width: pixels(width), height: pixels(height), rgba: picture.rgba() };
    let colours = tracing.colours.unwrap_or(photo::COLOURS);
    let longer = longer_side(tracing.size, profile, [width, height]);
    let given = decoded;
    let side = |pixels: usize| u32::try_from(pixels).unwrap_or(u32::MAX);
    let mut looks = if photo::is_drawing(decoded)? { Looks::Drawing } else { Looks::Photo };
    let clean = if looks == Looks::Photo && tracing.told != Some(Told::Photo) { photo::under_grain(decoded)? } else { None };
    let decoded = clean.as_deref().map_or(decoded, |rgba| photo::Pixels { rgba, ..decoded });
    if clean.is_some() {
        looks = Looks::Drawing;
    }
    if looks == Looks::Drawing && tracing.told != Some(Told::Photo) {
        let Some(own) = photo::own_colours(decoded) else { return Ok(Photo::NotRead(not_read("finding them needs more work than the budget has."))) };
        let photo = match tracing.told {
            Some(Told::Photo | Told::Drawing) => None,
            Some(Told::Patch) | None if photo::is_in_pieces(decoded, &own)? => Some(Looks::Pieces),
            Some(Told::Patch) | None => photo::is_rough(decoded)?.then_some(Looks::Rough),
        };
        let Some(photo) = photo else {
            let Some((colours, kept, alike)) = drawn_in(own, profile, tracing) else { return Ok(Photo::Drawing(None)) };
            let stay: Vec<Rgb> = kept.iter().flat_map(|(_, is)| is.iter().copied()).collect();
            let painted = photo::painted(decoded, &colours, &stay)?;
            let grain = clean.is_some();
            let painted = match painted.or(clean) {
                Some(rgba) => Some(Picture::new(width, height, rgba)?.png()?),
                None => None,
            };
            return Ok(Photo::Drawing(Some(Drawn { colours, kept, alike, painted, grain })));
        };
        looks = photo;
    }
    let named = tracing.named(profile);
    if tracing.told == Some(Told::Patch) {
        let asked = photo::patch::Asked { longer, most: colours, named: named.as_ref(), laying: tracing.laying };
        let Some(photo::patch::Patch { laid, cut }) = photo::patch::laid(given, asked)? else { return Ok(Photo::Drawing(None)) };
        return Ok(Photo::Patch { png: Picture::new(side(laid.width), side(laid.height), laid.rgba)?.png()?, colours: laid.colours, cut });
    }
    if let Some(models) = models.filter(|_| tracing.told != Some(Told::Drawing) && named.is_none() && before.is_new()) {
        before.told_subject(crate::subject::mask(&picture, models).map_err(|said| said.message));
    }
    before.paper_out = tracing.told.is_none();
    let laid = photo::laid(given, longer, colours, named.as_ref(), (tracing.laying, before))?;
    let Some(photo::Laid { width, height, rgba, colours, per_mm, on_paper }) = laid else { return Ok(Photo::Drawing(None)) };
    Ok(Photo::Laid { png: Picture::new(side(width), side(height), rgba)?.png()?, colours, per_mm, looks, on_paper })
}

/// A build without the `cutout` feature decodes no picture, so it can't tell a photo.
#[cfg(not(feature = "cutout"))]
fn photo(_: &[u8], _: &MachineProfile, _: &Tracing<'_>, _: (&mut Before, Option<&Provider>)) -> Result<Photo, Diagnostic> {
    Ok(Photo::NotRead(not_read("this stitch was built without its `cutout` feature, which decodes pictures.")))
}

/// Where the middle of a picture is sewn, in millimetres across and down: in the middle of the square `size` across that
/// [`steps`] places it in, or else of `profile`'s hoop.
pub fn middle(size: Option<Mm>, profile: &MachineProfile) -> [f64; 2] {
    size.map_or([profile.hoop.width, profile.hoop.height], |size| [size; 2]).map(|side| side.get() / 2.0)
}

/// How long the longer side of a picture of `pixels` across and down sews: `size`, or else as long as `profile`'s
/// hoop holds [`HOOP_MARGIN`] in from each side.
#[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no photo.
fn longer_side(size: Option<Mm>, profile: &MachineProfile, pixels: [u32; 2]) -> Mm {
    size.unwrap_or_else(|| {
        let [across, down] = pixels.map(f64::from);
        let [width, height] = [profile.hoop.width, profile.hoop.height].map(|side| side.get() - 2.0 * HOOP_MARGIN.get());
        let longer = across.max(down) * (width / across).min(height / down);
        Mm::new(longer).unwrap_or(profile.hoop.width)
    })
}

/// The photo or patch laid flat, a PNG file and its colours, traced in exactly those, with what is said of it, `laid`, and of the
/// threads kept.
fn photo_traced(
    name: &str,
    (png, colours, laid): (&[u8], &[Rgb], Diagnostic),
    profile: &MachineProfile,
    tracing: &Tracing<'_>,
    scratch: &Scratch,
) -> Result<(Vec<u8>, Vec<Diagnostic>), Diagnostic> {
    // Image Trace takes 2 colours at the least.
    let count = u32::try_from(colours.len()).unwrap_or(u32::MAX).max(2);
    let steps = steps_in(&palette::gpl_colours(colours), name, png, profile, tracing.size, count, tracing.fitting);
    let document = traced(tracing.program, name, &steps, scratch)?;
    let traced_in = used(&document, &tracing.kept)?;
    let untraced = tracing.kept.iter().filter(|entry| !held(&traced_in, entry)).map(|entry| untraced(entry));
    let said = std::iter::once(laid).chain(untraced).collect();
    Ok((document, said))
}

/// `SC-I1208`: the picture is a photo, laid in `colours`, or `looks` like a flat drawing and is laid as one, and why.
fn photo_laid(colours: &[Rgb], looks: Looks) -> Diagnostic {
    let (count, them) = if colours.len() == 1 { ("1 colour".to_string(), "it") } else { (format!("{} colours", colours.len()), "them") };
    let (what, unless) = match looks {
        Looks::Photo => ("The picture is a photo".to_string(), ""),
        Looks::Drawing => (
            "The picture has the flat colours of a drawing, and the photo style was asked for".to_string(),
            " If it is a logo, leave out --style photo.",
        ),
        Looks::Pieces => (
            format!(
                "The picture has the flat colours of a drawing, but falls into more than {} pieces of them, as only a photo does",
                own::pieces::MOST
            ),
            " If it is a logo, give --style logo.",
        ),
        Looks::Rough => (
            "The picture has the flat colours of a drawing, but much of the rest is as rough as fur or leaves are in a photo".to_string(),
            " If it is a logo, give --style logo.",
        ),
    };
    Diagnostic::new(Code::PhotoLaid, format!("{what}, so it was laid flat in {count} picked for it, and traced in {them}: {}.", listed(colours)))
        .with_fix(Fix::Hint(format!(
            "Choose the spool nearest each colour, not the name on the machine's screen. Ask for more or fewer with --colours.{unless}"
        )))
}

/// `colours`, each in words and as it is written.
fn listed(colours: &[Rgb]) -> String {
    colours.iter().map(|colour| format!("{} {colour}", words(*colour))).collect::<Vec<_>>().join(", ")
}

/// `SC-I1218`: the picture was laid as a patch, in `colours`.
fn patch_laid(colours: &[Rgb]) -> Diagnostic {
    let threads = if colours.len() == 1 { "1 thread".to_string() } else { format!("{} threads", colours.len()) };
    let message = format!("The picture was read as a patch sewn in {threads}, and laid flat in them: {}.", listed(colours));
    Diagnostic::new(Code::PatchLaid, message).with_fix(Fix::Hint(
        "Choose the spool nearest each colour. If 2 threads were read as one, keep the one missing with --keep-colour X,Y. Ask for fewer with --colours."
            .to_string(),
    ))
}

/// `SC-I1219`: what lay round the patch isn't sewn.
fn patch_cut() -> Diagnostic {
    Diagnostic::new(Code::PatchCutOut, "What lies round the patch was left out, and the patch fills the size asked for.")
        .with_fix(Fix::Hint("If a part of the patch went with it, crop the picture to the patch, or give --style logo.".to_string()))
}

/// What is said of a picture taken for a photo without a style: `SC-I1217` when it lies `on_paper`, which is left out, and
/// `SC-I1216` otherwise. The rules it is planned by go by which of the 2 is said ([`crate::cli::ReadingArgs::rules_of`]).
fn photo_styled(on_paper: bool) -> Diagnostic {
    let (code, message, hint) = if on_paper {
        (
            Code::PhotoOnPaper,
            "No style was given, and the picture was taken for a photo of a thing on plain white paper, so it is planned in the photo style without the paper.",
            "To sew the paper too, give --style photo. If the picture is a logo, give --style logo.",
        )
    } else {
        (
            Code::PhotoStyled,
            "No style was given, and the picture was taken for a photo, so it is planned in the photo style.",
            "If the picture is a logo, give --style logo. If it is a photo of a sewn patch, give --style patch.",
        )
    };
    Diagnostic::new(code, message).with_fix(Fix::Hint(hint.to_string()))
}

/// `SC-I1211` when the photo was laid at fewer than [`FULL_PER_MM`] pixels to the millimetre, at `per_mm`.
fn laid_coarser(per_mm: f64) -> Option<Diagnostic> {
    let message = format!(
        "The photo sews so large that it was laid at {per_mm:.1} pixels to the millimetre, not {FULL_PER_MM}: the edges of its patches follow it less closely."
    );
    let hint = Fix::Hint("Nothing to do. Sewn at 250 cm² or less, 130 by 180 mm for one, a photo is laid as finely as any.".to_string());
    (per_mm < FULL_PER_MM).then(|| Diagnostic::new(Code::PhotoLaidCoarser, message).with_fix(hint))
}

/// `SC-I1214` when the photo laid `before` sews in its second picture, which favours its subject, and `SC-I1215` when it would
/// have got one and no subject was found to favour.
fn subject_favoured(before: &Before) -> Option<Diagnostic> {
    if before.second_sews() {
        let message = "2 pictures of the photo were laid, and the second sews: its subject got a larger share of the threads than its background, and the small spots of the subject, as eyes are, show better.";
        let hint = "Compare the preview with the photo. To choose the threads yourself, name them with --keep-colour.";
        return Some(Diagnostic::new(Code::PhotoSubjectFavoured, message).with_fix(Fix::Hint(hint.to_string())));
    }
    let why = before.unfavoured.as_ref()?;
    let message = format!("No subject was found to give a larger share of the threads, so every part of the photo counts alike: {why}");
    let hint = "Nothing to do for a photo of a place. If it has a subject, crop the photo closer to it.";
    Some(Diagnostic::new(Code::PhotoSubjectUnknown, message).with_fix(Fix::Hint(hint.to_string())))
}

/// `SC-I1210`: the photo took `first` thread changes, so it was laid again, and takes `now`.
pub fn laid_again(first: usize, now: usize) -> Diagnostic {
    let still = if now > MOST_CHANGES { "still takes" } else { "now takes" };
    let message = format!("The photo took {first} thread changes, more than {MOST_CHANGES}, so it was laid again more simply. It {still} {now}.");
    Diagnostic::new(Code::PhotoLaidAgain, message)
        .with_fix(Fix::Hint("Ask for fewer thread changes with --colours 6, or keep every small patch by giving --colours 8.".to_string()))
}

/// `SC-I1212`: the photo took `first` thread changes, so the areas `taken` took a neighbour's thread, and it takes `now`.
pub fn threads_shared(first: usize, now: usize, taken: &[Taken]) -> Diagnostic {
    let areas = if taken.len() == 1 { "1 area".to_string() } else { format!("{} areas", taken.len()) };
    let mm2: f64 = taken.iter().map(|area| area.mm2).sum();
    let message = format!(
        "The photo took {first} thread changes, more than {MOST_CHANGES}, so {areas} took the thread of a neighbour, {mm2:.1} mm² in all. It now takes {now}, with every colour kept."
    );
    Diagnostic::new(Code::PhotoThreadsShared, message)
        .with_fix(Fix::Hint("Nothing to do. To keep every area's own thread, and the thread changes, give --colours 8.".to_string()))
}

/// `SC-W1209`: the picture couldn't be read to tell a photo and pick its colours, and `why`, a sentence.
fn not_read(why: &str) -> Diagnostic {
    let message = format!("The picture's colours could not be read, so it was traced in the machine's threads, as a flat drawing is: {why}");
    Diagnostic::new(Code::PhotoNotRead, message)
        .with_fix(Fix::Hint("Nothing to do for a flat drawing. For a photo, give a PNG, JPEG or HEIC file of at most 50 megapixels.".to_string()))
}

/// The flat drawing `bytes`, whose colours are `drawn`, traced in exactly those, as it is or without its grain and with its rims painted
/// over, with `SC-I1213`, `SC-I1220` for the grain, and what was said of the colours kept.
fn drawn_traced(
    name: &str,
    bytes: &[u8],
    Drawn { colours, kept, alike, painted, grain }: &Drawn,
    profile: &MachineProfile,
    tracing: &Tracing<'_>,
    scratch: &Scratch,
) -> Result<(Vec<u8>, Vec<Diagnostic>), Diagnostic> {
    let count = u32::try_from(colours.len()).unwrap_or(u32::MAX).max(2);
    let picture = painted.as_deref().unwrap_or(bytes);
    let steps = steps_in(&palette::gpl_colours(colours), name, picture, profile, tracing.size, count, tracing.fitting);
    let document = traced(tracing.program, name, &steps, scratch)?;
    let read = stitchcraft_vectorcraft::read(&document, &Budget::DEFAULT)?;
    let has = |rgb: &Rgb| read.design.elements().iter().any(|element| element.thread.color == *rgb);
    let lacks = kept.iter().filter(|(_, colours)| !colours.iter().any(has)).map(|(given, _)| untraced(given.entry));
    let said = std::iter::once(drawn(colours, alike, profile)).chain(grain.then(without_grain)).chain(lacks).collect();
    Ok((document, said))
}

/// `SC-I1220`: the drawing had grain, and was traced without it.
fn without_grain() -> Diagnostic {
    let message = "The picture has grain, each pixel a little off its colour by chance. Under it lies a flat drawing, so the grain was taken off before the trace.";
    let hint = "Compare the preview with the picture. If it is a photo, give --style photo.";
    Diagnostic::new(Code::DrawingGrain, message).with_fix(Fix::Hint(hint.to_string()))
}

/// A colour a person keeps, and the colours of the trace that are it.
type Kept = (Given, Vec<Rgb>);

/// A drawn colour that joined one it looks like, and that one ([`own::twins`]).
type Joined = [Rgb; 2];

/// The colours a drawing whose colours are `own` is traced in, as `tracing` asks, which of them each colour kept is, and each
/// colour that joined one it looks like ([`own::twins`]) with that one; or nothing when none is left.
///
/// There are at most `--colours` of them, or else [`own::MOST`]. A colour kept is the drawn one it names, or else a colour
/// of its own, and stays whatever the count. A colour left out is a drawn one, and its pixels take the nearest of the others.
#[cfg_attr(not(feature = "cutout"), allow(dead_code))] // A build that reads no picture tells no drawing.
fn drawn_in(mut own: Vec<Found>, profile: &MachineProfile, tracing: &Tracing<'_>) -> Option<(Vec<Rgb>, Vec<Kept>, Vec<Joined>)> {
    let [keep, drop] = &tracing.given;
    let palette = profile.palette.palette();
    // The drawn colours a person means: by a thread's name each that the thread is nearest to, or else the one like theirs.
    let meant = |own: &[Found], given: &Given| -> Vec<Rgb> {
        if given.by_name {
            let named = |rgb: Rgb| palette.nearest(rgb).is_some_and(|entry| entry.index == given.entry.index);
            return own.iter().map(|one| one.rgb).filter(|rgb| named(*rgb)).collect();
        }
        let far = |rgb: Rgb| apart(colour(rgb), colour(given.rgb));
        own.iter().map(|one| one.rgb).filter(|rgb| far(*rgb) < own::LIKE).min_by(|a, b| far(*a).total_cmp(&far(*b))).into_iter().collect()
    };
    for given in drop {
        let gone = meant(&own, given);
        own.retain(|one| !gone.contains(&one.rgb));
    }
    let mut more: Vec<Rgb> = Vec::new();
    let mut kept: Vec<Kept> = Vec::new();
    for given in keep {
        let mut is = meant(&own, given);
        if is.is_empty() {
            is.push(given.rgb);
            more.push(given.rgb);
        }
        kept.push((*given, is));
    }
    let most = tracing.colours.map_or(own::MOST, |most| usize::try_from(most).unwrap_or(usize::MAX));
    let stay: Vec<Rgb> = kept.iter().flat_map(|(_, is)| is.iter().copied()).collect();
    let (own, alike) = own::twins::joined(own, &stay);
    let own = own::fewer(own, most.saturating_sub(more.len()), &stay);
    let colours: Vec<Rgb> = own.iter().map(|one| one.rgb).chain(more).collect();
    (!own.is_empty()).then_some((colours, kept, alike))
}

/// `SC-I1213`: the picture is a flat drawing in `colours`, with the machine's thread nearest each and how far off that is, and
/// the colours that joined one they look like, `alike`.
fn drawn(colours: &[Rgb], alike: &[Joined], profile: &MachineProfile) -> Diagnostic {
    let palette = profile.palette.palette();
    let list: Vec<String> = colours
        .iter()
        .map(|rgb| {
            let name = palette
                .nearest(*rgb)
                .map(|entry| format!(" ({}, {:.0} off)", entry.name, ciede2000(Lab::from_rgb(*rgb), Lab::from_rgb(entry.color))));
            format!("{} {rgb}{}", words(*rgb), name.unwrap_or_default())
        })
        .collect();
    let count = if colours.len() == 1 {
        "1 colour of its own".to_string()
    } else {
        format!("{} colours of its own, its background among them", colours.len())
    };
    let joined: Vec<String> = alike.iter().map(|[one, other]| format!("{one} in {other}")).collect();
    let joined = if joined.is_empty() { String::new() } else { format!(" Colours that look the same in thread sew in one: {}.", joined.join(", ")) };
    Diagnostic::new(Code::DrawingColours, format!("The picture is a flat drawing, so it was traced in {count}: {}.{joined}", list.join(", ")))
    .with_fix(Fix::Hint(
        "Choose the spool nearest each colour. In brackets is the name the machine's screen may show, and how far off it is. Ask for fewer with --colours. \
         If the colour of a thin line is missing, name one of its pixels with --keep-colour X,Y."
            .to_string(),
    ))
}

/// The picture `bytes` traced as it is, in the machine's threads, with what was said of the threads kept.
fn drawing_traced(
    name: &str,
    bytes: &[u8],
    profile: &MachineProfile,
    tracing: &Tracing<'_>,
    scratch: &Scratch,
) -> Result<(Vec<u8>, Vec<Diagnostic>), Diagnostic> {
    let Tracing { program, size, colours, fitting, ref kept, ref dropped, .. } = *tracing;
    let colours = colours.unwrap_or(COLOURS);
    if kept.is_empty() && dropped.is_empty() {
        return traced(program, name, &steps(name, bytes, profile, size, colours, fitting), scratch).map(|document| (document, Vec::new()));
    }
    let threads: Vec<&'static PaletteEntry> = colours::threads(profile.palette.palette()).filter(|entry| !held(dropped, entry)).collect();
    if kept.is_empty() {
        let once = steps_in(&palette::gpl_of(profile, &threads), name, bytes, profile, size, colours, fitting);
        return traced(program, name, &once, scratch).map(|document| (document, Vec::new()));
    }
    let others: Vec<&'static PaletteEntry> = threads.iter().copied().filter(|entry| !held(kept, entry)).collect();
    let rest = colours.saturating_sub(u32::try_from(kept.len()).unwrap_or(u32::MAX));
    let mut library: Vec<&'static PaletteEntry> = kept.clone();
    if rest > 0 {
        let first = steps_in(&palette::gpl_of(profile, &others), name, bytes, profile, size, rest.max(2), fitting);
        let document = traced(program, name, &first, scratch)?;
        library.extend(used(&document, &others)?);
    }
    let second = steps_in(&palette::gpl_of(profile, &library), name, bytes, profile, size, colours, fitting);
    let document = traced(program, name, &second, scratch)?;
    let traced_in = used(&document, kept)?;
    let said = kept.iter().filter(|entry| !held(&traced_in, entry)).map(|entry| untraced(entry)).collect();
    Ok((document, said))
}

/// Whether `entry` is one of `entries`.
fn held(entries: &[&PaletteEntry], entry: &PaletteEntry) -> bool {
    entries.iter().any(|held| held.index == entry.index)
}

/// The threads of `library` that the traced `document`'s shapes are filled in, in the library's order.
fn used(document: &[u8], library: &[&'static PaletteEntry]) -> Result<Vec<&'static PaletteEntry>, Diagnostic> {
    // Every filled shape is read with its thread, whether it has settings or not.
    let read = stitchcraft_vectorcraft::read(document, &Budget::DEFAULT)?;
    let elements = read.design.elements();
    Ok(library.iter().copied().filter(|entry| elements.iter().any(|element| element.thread.color == entry.color)).collect())
}

/// `SC-W0822`: the kept thread `entry` isn't in the picture's trace.
fn untraced(entry: &PaletteEntry) -> Diagnostic {
    Diagnostic::new(
        Code::VcKeptThreadUntraced,
        format!(
            "The thread {} ({}), kept with --keep-colour, isn't in the picture's trace: no part of the picture is nearer its colour than \
             the other threads'.",
            entry.name, entry.color
        ),
    )
    .with_fix(Fix::Hint("Keep a colour the picture has, such as one of its pixels as X,Y, or trace it in more --colours.".to_string()))
}

/// `SC-E0815`: the program `program` names, or [`PROGRAM`] on the PATH, didn't start, with `error`.
fn not_started(program: Option<&Path>, error: &std::io::Error) -> Diagnostic {
    let which = program.map_or_else(|| format!("`{PROGRAM}` on the PATH"), |path| path.display().to_string());
    let hint = format!(
        "Install VectorCraft's command line from {RELEASES}, and put it on the PATH or name it with --vectorcraft-cli. Or trace the \
         picture with Image Trace in VectorCraft, and plan the document you save."
    );
    Diagnostic::new(Code::VcCliNotStarted, format!("VectorCraft's command line, {which}, could not be started: {error}.")).with_fix(Fix::Hint(hint))
}

/// `SC-E0816`: VectorCraft's command line didn't trace the picture `name`, and `why`.
fn failed(name: &str, why: &str) -> Diagnostic {
    let hint = "Check that VectorCraft places the picture, or trace it with Image Trace in VectorCraft and plan the document you save.";
    Diagnostic::new(Code::VcTraceFailed, format!("VectorCraft's command line didn't trace {}: {why}", printable(name)))
        .with_fix(Fix::Hint(hint.to_string()))
}

/// What a program said on standard error, `stderr`: its last lines, as many as [`SAID_LINES`] and
/// [`SAID_CHARS`] keep, escaped; or nothing.
pub(crate) fn said(stderr: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stderr);
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect();
    let last = lines.get(lines.len().saturating_sub(SAID_LINES)..).unwrap_or_default();
    let joined = printable(&last.join(" | "));
    let count = joined.chars().count();
    let kept = if count > SAID_CHARS { format!("…{}", joined.chars().skip(count - SAID_CHARS).collect::<String>()) } else { joined };
    (!kept.is_empty()).then_some(kept)
}

#[cfg(test)]
mod tests {
    use stitchcraft_plan::profiles::{BROTHER_PE800_4X4, REFERENCE};
    use stitchcraft_testkit::temp::TempDir;

    use super::*;

    #[test]
    fn req_cli_049_a_file_that_is_no_picture_is_not_known_to_be_cut_out() {
        assert!(!is_cut_out(b"no picture"));
    }

    #[test]
    fn req_cli_036_a_picture_s_middle_is_sewn_in_the_middle_of_its_square_or_the_hoop() {
        assert_eq!(middle(Some(Mm::new(90.0).unwrap()), REFERENCE), [45.0, 45.0]);
        assert_eq!(middle(None, REFERENCE), [65.0, 90.0]);
    }

    #[test]
    fn req_auto_161_dropping_every_thread_but_one_or_keeping_a_dropped_one_is_a_usage_error() {
        let thread = |name: &str| crate::colours::Colour::Thread(name.to_string());
        // By colour: 2 threads are named Flesh Pink, and a name is the first of them.
        let all: Vec<crate::colours::Colour> =
            crate::colours::threads(REFERENCE.palette.palette()).map(|entry| crate::colours::Colour::Rgb(entry.color)).collect();
        let (one, two) = (all.get(1..).unwrap().to_vec(), all.get(2..).unwrap().to_vec());
        let args = TracingArgs { drop_colour: one, ..TracingArgs::default() };
        assert_eq!(
            Tracing::asked(&args, b"", REFERENCE, None).unwrap_err(),
            "--drop-colour leaves Brother PEC with fewer than 2 threads to trace in"
        );
        let args = TracingArgs { drop_colour: two, ..TracingArgs::default() };
        assert_eq!(Tracing::asked(&args, b"", REFERENCE, None).unwrap().dropped.len(), all.len() - 2);
        let args = TracingArgs { keep_colour: vec![thread("white")], drop_colour: vec![thread("Red"), thread("White")], ..TracingArgs::default() };
        assert_eq!(
            Tracing::asked(&args, b"", REFERENCE, None).unwrap_err(),
            "--keep-colour and --drop-colour both name the thread White: keep it or leave it out"
        );
        let args = TracingArgs { colours: Some(2), keep_colour: vec![thread("Red"), thread("Blue")], ..TracingArgs::default() };
        assert_eq!(Tracing::asked(&args, b"", REFERENCE, None).unwrap().kept.len(), 2);
    }

    #[test]
    fn req_cli_030_a_photo_s_colours_are_picked_from_the_threads_named_and_only_when_some_are() {
        let red = || vec![crate::colours::Colour::Thread("Red".to_string())];
        let white = || vec![crate::colours::Colour::Thread("White".to_string())];
        let named = |keep_colour, drop_colour| {
            let args = TracingArgs { keep_colour, drop_colour, ..TracingArgs::default() };
            Tracing::asked(&args, b"", REFERENCE, None).unwrap().named(REFERENCE)
        };
        let all = crate::colours::threads(REFERENCE.palette.palette()).count();
        let [red_rgb, white_rgb] = [0xED_17_1F, 0xF0_F0_F0].map(Rgb::from_hex);
        assert_eq!(named(Vec::new(), Vec::new()), None);
        for (kept, dropped, others) in [(red(), Vec::new(), all - 1), (Vec::new(), white(), all - 1), (red(), white(), all - 2)] {
            let keeps = !kept.is_empty();
            let named = named(kept, dropped.clone()).unwrap();
            assert_eq!((named.kept, named.others.len()), (if keeps { vec![red_rgb] } else { Vec::new() }, others));
            assert_eq!((named.others.contains(&red_rgb), named.others.contains(&white_rgb)), (!keeps, dropped.is_empty()));
        }
    }

    #[test]
    fn req_cli_028_a_photo_s_longer_side_is_the_size_asked_or_what_the_hoop_holds() {
        let longer = |size, pixels| longer_side(size, REFERENCE, pixels).get();
        assert_eq!(longer(Some(Mm::new(80.0).unwrap()), [300, 200]), 80.0);
        // Inside 129 × 179 mm: as wide as that, or as tall.
        for (pixels, mm) in [([300, 200], 129.0), ([200, 200], 129.0), ([100, 200], 179.0), ([129, 179], 179.0)] {
            assert!((longer(None, pixels) - mm).abs() < 1e-9, "{pixels:?}: {}", longer(None, pixels));
        }
    }

    #[test]
    fn req_cli_012_a_picture_is_told_by_its_extension() {
        for picture in ["badge.png", "BADGE.PNG", "photo.jpg", "photo.JPEG", "dir.svg/photo.jpeg"] {
            assert!(is_picture(Path::new(picture)), "{picture}");
        }
        for design in ["badge.svg", "badge.vectorcraft", "png", "badge.png.svg", "badge.pngx", "badge"] {
            assert!(!is_picture(Path::new(design)), "{design}");
        }
    }

    #[test]
    fn req_cli_012_the_steps_load_the_threads_place_the_picture_fitted_and_trace_it_in_them() {
        let picture = b"\x89PNG\r\n\x1a\n and the rest";
        let given = steps("badge.png", picture, REFERENCE, None, COLOURS, Fitting::Defaults);
        let rect = &given[1]["params"]["rect"];
        let expected = json!([
            {"command": "swatch.library.load", "params": {"name": "threads.gpl", "data": palette::gpl(REFERENCE)}},
            {"command": "file.place", "params": {"name": "badge.png", "dataBase64": stitchcraft_vectorcraft::base64(picture), "rect": rect}},
            {"command": "imageTrace.make", "params": {"params": {"mode": "color", "palette": "documentLibrary", "library": "loaded/threads.gpl", "colors": 6, "method": "abutting"}}},
            {"command": "imageTrace.expand"},
        ]);
        assert_eq!(given, expected);
        // `[x, y, width, height]` in points: inside the reference machine's hoop, 130 × 180 mm, 0.5 mm in from
        // each side.
        let mm: Vec<f64> = rect.as_array().unwrap().iter().map(|points| Mm::from_points(points.as_f64().unwrap()).unwrap().get()).collect();
        assert!(mm.iter().zip([0.5, 0.5, 129.0, 179.0]).all(|(got, want)| (got - want).abs() < 1e-9), "{mm:?}");
        // A size fits it inside a square that size across, and another machine traces in its own threads.
        let sized = steps("photo.jpg", picture, &BROTHER_PE800_4X4, Some(Mm::new(80.0).unwrap()), 4, Fitting::Defaults);
        let points = Mm::new(80.0).unwrap().to_points();
        assert_eq!(sized[1]["params"]["rect"], json!([0.0, 0.0, points, points]));
        assert_eq!((&sized[0]["params"]["data"], &sized[2]["params"]["params"]["colors"]), (&json!(palette::gpl(&BROTHER_PE800_4X4)), &json!(4)));
        assert_eq!(sized[1]["params"]["name"], "photo.jpg");
    }

    #[test]
    fn req_cli_024_the_trace_fits_its_outlines_with_the_fewest_points_that_keep_the_picture() {
        // Paths 0 and Corners 0, and Noise and Snap Curves To Lines left at Image Trace's defaults.
        let picture = b"\xff\xd8\xff and the rest";
        let fewest = steps("photo.jpg", picture, REFERENCE, None, COLOURS, Fitting::Fewest);
        let trace = &fewest[2]["params"]["params"];
        let expected = json!({"mode": "color", "palette": "documentLibrary", "library": "loaded/threads.gpl", "colors": 6, "method": "abutting", "paths": 0, "corners": 0});
        assert_eq!(trace, &expected);
        // Only the trace's options differ from the steps with the defaults.
        let mut defaults = steps("photo.jpg", picture, REFERENCE, None, COLOURS, Fitting::Defaults);
        assert_eq!(defaults[2]["params"]["params"].as_object_mut().unwrap().len(), 5);
        defaults[2]["params"]["params"] = expected;
        assert_eq!(defaults, fewest);
    }

    #[test]
    fn req_cli_012_the_hoop_margin_is_as_far_as_an_automatic_satin_column_sews_past_a_pictures_edge() {
        // Its thread ends the rules' extra width past the edge, from rails as far outside the shape as shapes still meet, and
        // the photo style's thread twice as far. No shape is sewn after the column beyond the picture's edge,
        // so the column doesn't sew by the overlap past that rail (REQ-AUTO-029).
        let past = 2.0 * stitchcraft_testkit::designs::rules().auto_extra_width_mm.get() + stitchcraft_engine::auto::TOUCHING;
        assert!(past > 0.0 && HOOP_MARGIN.get() >= past, "{past}");
    }

    #[test]
    fn diag_sc_e0815_a_vectorcraft_command_line_that_is_not_there_is_named() {
        let dir = TempDir::new("trace-missing");
        let missing = dir.join("no-vectorcraft-cli");
        let scratch = Scratch::beside(&dir.join("badge.pes")).unwrap();
        let said = traced(Some(&missing), "badge.png", &json!([]), &scratch).unwrap_err();
        let error = Command::new(&missing).spawn().unwrap_err();
        assert_eq!(said.to_string(), format!("error SC-E0815: VectorCraft's command line, {}, could not be started: {error}.", missing.display()));
        assert_eq!(
            said.fix.map(|fix| fix.describe()).as_deref(),
            Some(
                "Install VectorCraft's command line from https://github.com/storytold/vectorcraft/releases, and put it on the PATH or name it \
                 with --vectorcraft-cli. Or trace the picture with Image Trace in VectorCraft, and plan the document you save."
            )
        );
        // Without one named, the one on the PATH is meant.
        assert!(not_started(None, &error).message.starts_with("VectorCraft's command line, `vectorcraft-cli` on the PATH, could not be started: "));
    }

    #[test]
    fn req_cli_013_what_vectorcraft_said_is_kept_from_its_end_and_escaped() {
        assert_eq!(said(b""), None);
        assert_eq!(said(b"\n  \n"), None);
        let one = b"vectorcraft-cli: step 1 (file.place): not an image VectorCraft reads (see document.formats)\n";
        assert_eq!(said(one).as_deref(), Some("vectorcraft-cli: step 1 (file.place): not an image VectorCraft reads (see document.formats)"));
        // Control characters are escaped, and only the last lines are kept, joined on one line.
        let many: String = (1..=12).map(|n| format!("line {n}\n")).collect::<String>() + "\x1b[31mred\x07\n";
        assert_eq!(
            said(many.as_bytes()).as_deref(),
            Some("line 4 | line 5 | line 6 | line 7 | line 8 | line 9 | line 10 | line 11 | line 12 | \\u{1b}[31mred\\u{7}")
        );
        // A long tail keeps its end, and one as long as is kept stays whole.
        let long = "x".repeat(SAID_CHARS) + "the end";
        let kept = said(long.as_bytes()).unwrap();
        assert!(kept.starts_with('…') && kept.ends_with("the end") && kept.chars().count() == SAID_CHARS + 1, "{kept}");
        let whole = "y".repeat(SAID_CHARS);
        assert_eq!(said(whole.as_bytes()), Some(whole));
    }
}
