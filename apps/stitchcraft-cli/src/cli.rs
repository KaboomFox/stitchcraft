//! The command line's grammar. `clap` turns it into parsing, `--help` and the generated reference page.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use stitchcraft_core::{Code, Diagnostic};
use stitchcraft_engine::auto::rules::{PRESETS, Preset};
use stitchcraft_engine::auto::{AutoParams, FILL_UNEVEN, PAPER, PAPER_LOWEST};
use stitchcraft_engine::design::{Reading, Turn};
use stitchcraft_plan::FormatId;
use stitchcraft_render::{Settings, Style};
use stitchcraft_svg::lettering::{self, Align, ColourSort, TextPosition, Trim, VerticalPosition, glyphs, sample};

use crate::commands::Status;
use crate::commands::plan::Source;
use crate::resize::Size;
use crate::trace::Told;

/// stitch — StitchCraft machine embroidery.
#[derive(Debug, Parser)]
#[command(name = "stitch", version = VERSION, about, long_about = None, after_help = Status::help())]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The version `stitch --version` shows: the workspace's, and the commit it was built from when it was built
/// from a git checkout (`build.rs`).
const VERSION: &str = if env!("STITCHCRAFT_COMMIT").is_empty() {
    env!("CARGO_PKG_VERSION")
} else {
    concat!(env!("CARGO_PKG_VERSION"), " (commit ", env!("STITCHCRAFT_COMMIT"), ")")
};

/// The name of the style of photos.
const PHOTO: &str = "photo";
/// The name of the style of patches.
const PATCH: &str = "patch";

/// The subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Plan a design, an SVG file or a VectorCraft document, for a machine and write the machine file,
    /// with a picture and a report if asked. A picture, a PNG, JPEG or HEIC file, is traced with VectorCraft's
    /// command line first.
    #[command(visible_alias = "export")]
    Plan(PlanArgs),
    /// Show a design object by object: each one's stitches, jumps, thread, settings, place and problems, and whose
    /// thread lies on the thickest spot. With --output it draws the stitches as they sew: the whole design, the objects
    /// you name alone, or an area close up. It writes no machine file.
    Objects(ObjectsArgs),
    /// Expand an automatic design: write it as the ordinary shapes automatic digitizing makes of it, each
    /// with its own StitchCraft effect, to edit one by one. A VectorCraft document keeps its traced shapes,
    /// hidden and locked, under a new group of the parts. An SVG file has the parts alone. The expanded
    /// design sews as the automatic one did, and no longer changes with the picture or the Auto effect.
    Expand(ExpandArgs),
    /// Set a text in an embroidery font, a folder in Ink/Stitch's font format, plan it for a machine and
    /// write the machine file, with a picture if asked.
    Lettering(LetteringArgs),
    /// Tools for fonts: a font's sample sheets.
    Font(FontArgs),
    /// Write a machine-checkpoint test sheet (docs/src/plan/machine-testing.md).
    Testsheet(TestsheetArgs),
    /// Read a machine file (PES, PEC, DST, JEF, EXP or VP3) and describe it: size, stitches, threads, stitch lengths.
    Inspect(InspectArgs),
    /// Compare a design with an earlier one, or 2 machine files: what sews better now, what sews worse, and the problems
    /// that are new or gone. With --output it draws both side by side.
    Compare(CompareArgs),
    /// Draw a machine file (PES, PEC, DST, JEF, EXP or VP3) as a picture of what it will sew (PNG).
    Preview(PreviewArgs),
    /// Write a machine file (PES, PEC, DST, JEF, EXP or VP3) in another format.
    Convert(ConvertArgs),
    /// Join 2 machine files (PES, PEC, DST, JEF, EXP or VP3) into one, such as a picture and a name, or a design you bought and a
    /// date. The second lies below the first, on another side of it or where you say. No stitch of either changes.
    Join(JoinArgs),
    /// Make one machine file for each name of a list, such as the shirts of a team: the name alone, with a design you have, or as a
    /// patch. Each is what `stitch lettering` and `stitch join` make. Nothing is written until every name fits the hoop.
    Names(NamesArgs),
    /// List the built-in machine profiles.
    Profiles(ReportArgs),
    /// Write a machine's threads as a GIMP palette (.gpl), which VectorCraft loads as a swatch library, so
    /// that Image Trace traces a picture in them.
    Palette(PaletteArgs),
    /// Cut a picture's subject out, a PNG, JPEG or HEIC file, as `stitch plan --subject` does before VectorCraft
    /// traces it, and write the cut-out alone (PNG): to place in VectorCraft instead of the picture.
    Cutout(CutoutArgs),
    /// Describe what `stitch` can do, as JSON on standard output, for a program or an agent that drives it: its
    /// commands, exit statuses, embroidery parameters, diagnostics and machine profiles.
    Describe(DescribeArgs),
    /// Serve these commands to an AI agent as tools, over MCP (the Model Context Protocol) on standard input and
    /// output. The agent reads and writes files only in the folders you name.
    Mcp(McpArgs),
    /// Explain a diagnostic code, such as SC-W0702.
    Explain {
        /// The code.
        code: String,
        /// The report.
        #[command(flatten)]
        report: ReportArgs,
    },
    /// Write a bug-report bundle that reproduces what StitchCraft does with a design, or replay one.
    ///
    /// The bundle is one file to attach to an issue, and it holds the design. With --replay, plan a
    /// bundle's design again and compare; the exit status is 1 when it does not reproduce.
    BugReport(BugReportArgs),
}

/// The report of a command that writes no other JSON.
#[derive(Clone, Debug, Default, Args)]
pub struct ReportArgs {
    /// Also write what the command found, and what was said about it, as JSON. When the design or the file has
    /// errors, the report says why, and nothing else is written.
    #[arg(long, value_name = "OUT.json")]
    pub report: Option<PathBuf>,
}

/// `stitch mcp`.
#[derive(Debug, Args)]
pub struct McpArgs {
    /// A folder the agent may read designs, pictures and fonts in, with the folders inside it. May be given
    /// several times.
    #[arg(long, value_name = "FOLDER", required = true)]
    pub read_root: Vec<PathBuf>,
    /// A folder the agent may write in, with the folders inside it. A file there of the name the agent gives
    /// is replaced. May be given several times.
    #[arg(long, value_name = "FOLDER", required = true)]
    pub write_root: Vec<PathBuf>,
    /// VectorCraft's command line, which traces a picture; by default `vectorcraft-cli` on the PATH.
    #[arg(long, value_name = "PROGRAM")]
    pub vectorcraft_cli: Option<PathBuf>,
    /// Give the agent VectorCraft's own tools too, and a tool that shows how the design open there sews.
    #[arg(long, value_name = "WHERE")]
    pub vectorcraft: Option<Beside>,
}

/// Where the VectorCraft runs whose tools `stitch mcp` passes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Beside {
    /// A VectorCraft without a window, which keeps to the same folders.
    Headless,
    /// The window a person has open. VectorCraft's own settings let agents in, and name the folders they may use.
    Window,
}

/// `stitch describe`.
#[derive(Debug, Args)]
pub struct DescribeArgs {
    /// The parts to describe; by default all of them.
    #[arg(value_enum, value_name = "PART")]
    pub parts: Vec<Part>,
}

/// A part of what `stitch describe` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Part {
    /// Each command with its arguments: their names, the values they take and their defaults.
    Commands,
    /// What each exit status means.
    ExitStatuses,
    /// The settings a design's elements take, as a JSON Schema.
    Parameters,
    /// Each diagnostic code, with its severity, title and explanation.
    Diagnostics,
    /// The machines `--profile` names.
    Profiles,
}

impl Part {
    /// Every part, in the order they are described.
    pub const ALL: &'static [Part] = &[Part::Commands, Part::ExitStatuses, Part::Parameters, Part::Diagnostics, Part::Profiles];

    /// The part's key in the JSON.
    pub const fn key(self) -> &'static str {
        match self {
            Part::Commands => "commands",
            Part::ExitStatuses => "exit_statuses",
            Part::Parameters => "parameters",
            Part::Diagnostics => "diagnostics",
            Part::Profiles => "profiles",
        }
    }
}

/// `stitch expand`.
#[derive(Debug, Args)]
pub struct ExpandArgs {
    /// The design: a VectorCraft document (.vectorcraft), an SVG file, or a picture (.png, .jpg or .jpeg),
    /// which VectorCraft's command line traces first, as `stitch plan` traces it. Every shape without
    /// settings is digitized automatically, as `stitch plan --auto` digitizes it.
    pub design: PathBuf,
    /// The expanded design to write: a VectorCraft document (.vectorcraft), from a VectorCraft document or a
    /// picture, or an SVG file with Ink/Stitch's attributes (.svg).
    #[arg(long, short)]
    pub output: PathBuf,
    /// The machine profile whose threads name the parts (see `stitch profiles`); by default the one a
    /// VectorCraft document keeps, or else the reference machine. The document written keeps it.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// How the design is read.
    #[command(flatten)]
    pub reading: ReadingArgs,
    /// How a picture is traced.
    #[command(flatten)]
    pub tracing: TracingArgs,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch plan`.
#[derive(Clone, Debug, Args)]
pub struct PlanArgs {
    /// The design: an SVG file, a VectorCraft document (.vectorcraft), or a picture (.png, .jpg or .jpeg),
    /// which VectorCraft's command line traces in the machine's threads and StitchCraft digitizes
    /// automatically.
    pub design: PathBuf,
    /// The machine file to write.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The machine profile (see `stitch profiles`); by default the one a VectorCraft document keeps, which
    /// StitchCraft's Design Settings filter sets, or else the reference machine, which `stitch profiles`
    /// lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// Also draw a picture of what the file will sew (PNG).
    #[arg(long)]
    pub preview: Option<PathBuf>,
    /// Also write a report of the plan and what was said about it (JSON), even when nothing else is
    /// written.
    #[arg(long)]
    pub report: Option<PathBuf>,
    /// How the design is read.
    #[command(flatten)]
    pub reading: ReadingArgs,
    /// Turn the whole design in the hoop, for a machine that doesn't: 90 to the right, -90 to the left, 180, or 0
    /// for none. By default as the design's own setting says. A turned picture is fitted into the hoop as it lies turned.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_hyphen_values = true)]
    pub turn: Option<Turn>,
    /// Sew another thread in the place of one the design sews: #rrggbb=THREAD, the colour as the thread list gives it, and a
    /// thread's name (`stitch palette` lists them) or another #rrggbb. Or N=THREAD, the thread's place in that list. No stitch
    /// moves. Given more than once, each changes what the one before left.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::asked)]
    pub thread: Vec<crate::rethread::Asked>,
    /// Make the design a patch, with a satin border round it: `outline` follows the design, `circle` and `rectangle` go round
    /// it. Its measures may follow, with commas between: width=MM (4), gap=MM between the design and the border (1.5),
    /// least=MM or least=MMxMM for a circle or a rectangle that is to be no smaller, thread=THREAD (the darkest of the design), and `fabric`, which has the machine first show where the patch's fabric goes
    /// and hold it, with a stop after each. `--size` is then the size of the whole patch.
    #[arg(long, value_name = "SHAPE", value_parser = crate::patch::option)]
    pub patch: Option<Box<crate::patch::Asked>>,
    /// First sew a basting line: a loose line of long stitches round the design, 5 mm outside it or as far as the hoop has room, which
    /// holds the cloth to its stabilizer. Pull it out afterwards.
    #[arg(long)]
    pub baste: bool,
    /// How a picture is traced.
    #[command(flatten)]
    pub tracing: TracingArgs,
    /// How a picture's subject is cut out first.
    #[command(flatten)]
    pub subject: SubjectArgs,
    /// Write a file for each of these sizes, given as --size takes one and with commas between: with -o cat.pes, 60,80 writes
    /// `cat 60 mm.pes` and `cat 80 mm.pes`. Nothing is written until each of them fits the hoop. --preview then draws all of them.
    #[arg(long, value_name = "MM,MM", value_delimiter = ',', value_parser = Size::read, conflicts_with_all = ["size", "traced", "cutout"])]
    pub sizes: Vec<Size>,
}

/// `stitch objects`.
#[derive(Debug, Args)]
pub struct ObjectsArgs {
    /// The design: an SVG file or a VectorCraft document (.vectorcraft).
    pub design: PathBuf,
    /// Show this object alone, by its name, such as "Fill 3, Red", or by its element, such as vc:63. May be given several
    /// times. By default every object is shown.
    #[arg(long, value_name = "NAME")]
    pub object: Vec<String>,
    /// Show the objects that sew in an area, and draw that area alone: LEFT,TOP,WIDTH,HEIGHT in millimetres from the
    /// hoop's centre, such as -10,-5,20,10.
    #[arg(long, value_name = "AREA", value_parser = crate::commands::objects::region, allow_hyphen_values = true)]
    pub region: Option<Region>,
    /// Draw the stitches to this picture (PNG).
    #[arg(long, short)]
    pub output: Option<PathBuf>,
    /// How the picture looks, as `stitch preview --style` has it.
    #[arg(long, value_enum, default_value_t = PreviewStyle::Realistic)]
    pub look: PreviewStyle,
    /// Pixels per millimetre. By default as close as 1000 pixels show, and no less than 8.
    #[arg(long)]
    pub scale: Option<f32>,
    /// The machine profile (see `stitch profiles`); by default the one a VectorCraft document keeps, or else the
    /// reference machine.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// How the design is read.
    #[command(flatten)]
    pub reading: ReadingArgs,
    /// How large the design is sewn, as `stitch plan --size` takes it.
    #[arg(long, value_name = "MM", value_parser = Size::read)]
    pub size: Option<Size>,
    /// Turn the whole design in the hoop, as `stitch plan --turn` does.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_hyphen_values = true)]
    pub turn: Option<Turn>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// An area in millimetres from the hoop's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Region(pub stitchcraft_core::Rect);

impl Region {
    /// Whether `at` lies in it, its edges included.
    pub fn holds(&self, at: stitchcraft_core::Point) -> bool {
        let (min, max) = (self.0.min(), self.0.max());
        (min.x()..=max.x()).contains(&at.x()) && (min.y()..=max.y()).contains(&at.y())
    }
}

/// `stitch lettering`. The help of the options that set the text is the settings' own
/// ([`stitchcraft_svg::lettering::SETTINGS`]).
#[derive(Debug, Args)]
pub struct LetteringArgs {
    /// The text. A backslash and n (`\n`) ends a line.
    pub text: String,
    /// The font: a font file (TrueType, OpenType or a collection), a folder in Ink/Stitch's font format, with
    /// its font.json and its glyph files, or a font's family and style, such as "Open Sans Bold", in the
    /// checkout of craft-fonts that CRAFT_FONTS_DIR names.
    #[arg(long, value_name = "FONT")]
    pub font: PathBuf,
    /// The machine file to write.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The machine profile (see `stitch profiles`); by default the reference machine, which `stitch profiles`
    /// lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// Also draw a picture of what the file will sew (PNG).
    #[arg(long)]
    pub preview: Option<PathBuf>,
    #[arg(long, value_name = lettering::SCALE.takes, value_parser = number, conflicts_with = "height", help = lettering::SCALE.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub scale: Option<f64>,
    /// The height of the text in millimetres, in place of --scale: the scale is the height over the font's
    /// size, the height of its reference capital. A font file needs it: the height of its capitals, as the
    /// font states it.
    #[arg(long, value_name = "MM", value_parser = number)]
    pub height: Option<f64>,
    /// Set a text that is too large for the machine's hoop smaller, as large as the hoop holds but no smaller than
    /// the font sews at. A text that fits keeps its size.
    #[arg(long, conflicts_with = "path")]
    pub fit: bool,
    /// Turn the text in the hoop, for a machine that doesn't: 90 to the right, -90 to the left, 180, or 0 for none.
    /// With --fit it is fitted into the hoop as it lies turned.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_hyphen_values = true)]
    pub turn: Option<Turn>,
    /// Sew another thread in the place of one the design sews: #rrggbb=THREAD, the colour as the thread list gives it, and a
    /// thread's name (`stitch palette` lists them) or another #rrggbb. Or N=THREAD, the thread's place in that list. No stitch
    /// moves. Given more than once, each changes what the one before left.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::asked)]
    pub thread: Vec<crate::rethread::Asked>,
    #[arg(long, value_name = glyphs::FACE.takes, default_value = glyphs::FACE.default, help = glyphs::FACE.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub face: u32,
    #[arg(long, value_name = glyphs::INSTANCE.takes, default_value = glyphs::INSTANCE.default, help = glyphs::INSTANCE.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub instance: String,
    #[arg(long, value_name = glyphs::AXES.takes, conflicts_with = "instance", help = glyphs::AXES.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub axes: Option<String>,
    #[arg(long, value_name = lettering::TEXT_ALIGN.takes, value_parser = align, default_value = lettering::TEXT_ALIGN.default, help = lettering::TEXT_ALIGN.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub align: Align,
    #[arg(long, value_name = lettering::LETTER_SPACING.takes, value_parser = number, default_value = lettering::LETTER_SPACING.default, allow_hyphen_values = true, help = lettering::LETTER_SPACING.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub letter_spacing: f64,
    #[arg(long, value_name = lettering::WORD_SPACING.takes, value_parser = number, default_value = lettering::WORD_SPACING.default, allow_hyphen_values = true, help = lettering::WORD_SPACING.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub word_spacing: f64,
    #[arg(long, value_name = lettering::LINE_HEIGHT.takes, value_parser = number, default_value = lettering::LINE_HEIGHT.default, allow_hyphen_values = true, help = lettering::LINE_HEIGHT.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub line_height: f64,
    #[arg(long, value_name = lettering::TRIM.takes, value_parser = trim, default_value = lettering::TRIM.default, help = lettering::TRIM.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub trim: Trim,
    #[arg(long, value_name = lettering::COLOR_SORT.takes, value_parser = colour_sort, default_value = lettering::COLOR_SORT.default, help = lettering::COLOR_SORT.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub color_sort: ColourSort,
    #[arg(long, value_name = lettering::BACK_AND_FORTH.takes, action = clap::ArgAction::Set, default_value = lettering::BACK_AND_FORTH.default, help = lettering::BACK_AND_FORTH.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub back_and_forth: bool,
    #[arg(long, value_name = lettering::WIDEN_PERCENT.takes, value_parser = number, default_value = lettering::WIDEN_PERCENT.default, allow_hyphen_values = true, help = lettering::WIDEN_PERCENT.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub widen_percent: f64,
    #[arg(long, value_name = lettering::BEND.takes, value_parser = number, default_value = lettering::BEND.default, allow_hyphen_values = true, conflicts_with = "path", help = lettering::BEND.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub bend: f64,
    /// Set the text along a path of this SVG file, in the file's place on its page: the path labelled
    /// `batch lettering`, as Ink/Stitch's batch lettering takes it, or else the file's first path that
    /// paints. The text follows the path's first subpath.
    #[arg(long, value_name = "FILE")]
    pub path: Option<PathBuf>,
    #[arg(long, value_name = lettering::TEXT_POSITION.takes, value_parser = text_position, default_value = lettering::TEXT_POSITION.default, requires = "path", help = lettering::TEXT_POSITION.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub text_position: TextPosition,
    #[arg(long, value_name = lettering::VERTICAL_TEXT_POSITION.takes, value_parser = vertical_text_position, default_value = lettering::VERTICAL_TEXT_POSITION.default, requires = "path", help = lettering::VERTICAL_TEXT_POSITION.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub vertical_text_position: VerticalPosition,
    /// Set a setting of automatic digitizing's rules, as KEY=VALUE, on every glyph of a font file that is
    /// digitized automatically, such as auto_even_zigzag_open=true (docs/src/user/reference/params/auto.md).
    /// May be given several times. The last value of a key counts.
    #[arg(long = "set", value_name = "KEY=VALUE", value_parser = rule)]
    pub set: Vec<(String, String)>,
    /// First sew a basting line: a loose line of long stitches round the design, 5 mm outside it or as far as the hoop has room, which
    /// holds the cloth to its stabilizer. Pull it out afterwards.
    #[arg(long)]
    pub baste: bool,
    /// The fabric.
    #[command(flatten)]
    pub cloth: ClothArgs,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch font`.
#[derive(Debug, Args)]
pub struct FontArgs {
    /// What to do with the font.
    #[command(subcommand)]
    pub command: FontCommand,
}

/// The subcommands of `stitch font`.
#[derive(Debug, Subcommand)]
pub enum FontCommand {
    /// Sew a font's sample: its glyphs at its least and greatest heights, pangrams and its kerning pairs, on as
    /// many sheets as the hoop needs, and measure each glyph alone: its stitch types, jumps, trims and what
    /// it says. The first sheet is written to the output file, and each next one beside it, numbered from 2
    /// (sample.pes, sample-2.pes).
    Sample(SampleArgs),
}

/// `stitch font sample`.
#[derive(Debug, Args)]
pub struct SampleArgs {
    /// The font: a font file (TrueType, OpenType or a collection), a folder in Ink/Stitch's font format, or a
    /// font's family and style in the checkout of craft-fonts that CRAFT_FONTS_DIR names, as `stitch
    /// lettering --font` takes it.
    #[arg(value_name = "FONT")]
    pub font: PathBuf,
    /// The machine file of the first sheet.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The machine profile, whose hoop the sheets fit (see `stitch profiles`); by default the reference
    /// machine, which `stitch profiles` lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// Also draw a picture of each sheet (PNG), numbered as the sheets are.
    #[arg(long)]
    pub preview: Option<PathBuf>,
    /// Also write a report of each glyph and the totals for the font (JSON), even when no sheet is written.
    #[arg(long)]
    pub report: Option<PathBuf>,
    #[arg(long, value_name = glyphs::FACE.takes, default_value = glyphs::FACE.default, help = glyphs::FACE.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub face: u32,
    #[arg(long, value_name = glyphs::INSTANCE.takes, default_value = glyphs::INSTANCE.default, help = glyphs::INSTANCE.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub instance: String,
    #[arg(long, value_name = glyphs::AXES.takes, conflicts_with = "instance", help = glyphs::AXES.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub axes: Option<String>,
    #[arg(long, value_name = sample::LEAST_HEIGHT.takes, value_parser = number, help = format!("{} [default: {}]", sample::LEAST_HEIGHT.does, sample::LEAST_HEIGHT.default))]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub least_height: Option<f64>,
    #[arg(long, value_name = sample::GREATEST_HEIGHT.takes, value_parser = number, help = format!("{} [default: {}]", sample::GREATEST_HEIGHT.does, sample::GREATEST_HEIGHT.default))]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub greatest_height: Option<f64>,
    #[arg(long, help = sample::ALL_GLYPHS.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub all_glyphs: bool,
    #[arg(long, value_name = sample::CHARACTERS.takes, conflicts_with = "all_glyphs", help = sample::CHARACTERS.does)]
    #[allow(missing_docs)] // Its help is the setting's own, above.
    pub characters: Option<String>,
}

/// The value `name` of the option `what`, one of `all` by its id.
fn choice<T: Copy>(what: &str, name: &str, all: &[T], id: fn(T) -> &'static str) -> Result<T, String> {
    let ids: Vec<&str> = all.iter().map(|one| id(*one)).collect();
    all.iter().copied().find(|one| id(*one) == name).ok_or_else(|| format!("`{name}` isn't {what}: they are {}", ids.join(", ")))
}

/// Where trims go, as `--trim` takes it.
fn trim(name: &str) -> Result<Trim, String> {
    choice("a place to trim", name, &Trim::ALL, Trim::id)
}

/// What is sorted by colour, as `--color-sort` takes it.
fn colour_sort(name: &str) -> Result<ColourSort, String> {
    choice("a colour sort", name, &ColourSort::ALL, ColourSort::id)
}

/// Where the text lies along its path, as `--text-position` takes it.
fn text_position(name: &str) -> Result<TextPosition, String> {
    choice("a text position", name, &TextPosition::ALL, TextPosition::id)
}

/// Which part of the text lies on its path, as `--vertical-text-position` takes it.
fn vertical_text_position(name: &str) -> Result<VerticalPosition, String> {
    choice("a vertical text position", name, &VerticalPosition::ALL, VerticalPosition::id)
}

/// A number, as lettering's options take it: one that is finite.
fn number(text: &str) -> Result<f64, String> {
    text.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| format!("`{text}` isn't a number"))
}

/// The alignment called `name`, as `--align` takes it.
fn align(name: &str) -> Result<Align, String> {
    Align::named(name).ok_or_else(|| format!("`{name}` isn't an alignment: they are {}", Align::ALL.map(Align::id).join(", ")))
}

/// `--subject` and the options that go with it: a picture's subject cut out before VectorCraft traces it
/// (ADR-0019).
#[derive(Clone, Debug, Default, Args)]
pub struct SubjectArgs {
    /// Cut the picture's subject out before VectorCraft traces it, so that its background isn't sewn: the
    /// rest is made transparent, and the picture cropped to what is kept.
    #[arg(long)]
    pub subject: bool,
    /// Where the subject is, and isn't.
    #[command(flatten)]
    pub marks: MarkArgs,
    /// Also write the cut-out (PNG), with the other files, to see what was kept.
    #[arg(long, value_name = "FILE")]
    pub cutout: Option<PathBuf>,
}

impl SubjectArgs {
    /// Whether any option is given, which only a picture takes.
    pub fn given(&self) -> bool {
        self.subject || self.marks.given() || self.cutout.is_some()
    }
}

/// The marks that correct a cut-out, in the picture's pixels as it is seen upright, from its left and top
/// edges.
#[derive(Clone, Debug, Default, Args)]
pub struct MarkArgs {
    /// The subject's box, from its left and top edges to its right and bottom ones; by default the box round
    /// the main subject that U²-Net-p finds.
    #[arg(long, value_name = "X0,Y0,X1,Y1", value_parser = stitchcraft_cutout::PixelBox::parse, allow_hyphen_values = true)]
    pub subject_box: Option<stitchcraft_cutout::PixelBox>,
    /// A point of the subject, as often as needed.
    #[arg(long, value_name = "X,Y", value_parser = stitchcraft_cutout::Point::parse, allow_hyphen_values = true)]
    pub subject_point: Vec<stitchcraft_cutout::Point>,
    /// A point of what isn't the subject, as often as needed.
    #[arg(long, value_name = "X,Y", value_parser = stitchcraft_cutout::Point::parse, allow_hyphen_values = true)]
    pub not_subject: Vec<stitchcraft_cutout::Point>,
}

impl MarkArgs {
    /// Whether any mark is given.
    pub fn given(&self) -> bool {
        self.marks().given()
    }

    /// The marks, as the cut-out takes them.
    pub fn marks(&self) -> stitchcraft_cutout::Marks {
        stitchcraft_cutout::Marks { subject_box: self.subject_box, subject: self.subject_point.clone(), not_subject: self.not_subject.clone() }
    }
}

/// `stitch cutout`.
#[derive(Debug, Args)]
pub struct CutoutArgs {
    /// The picture: a PNG, JPEG or HEIC file.
    pub picture: PathBuf,
    /// The cut-out to write (PNG).
    #[arg(long, short)]
    pub output: PathBuf,
    /// Where the subject is, and isn't.
    #[command(flatten)]
    pub marks: MarkArgs,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// How `stitch plan` traces a picture with VectorCraft's command line (ADR-0015): options for a picture
/// only, which another design refuses.
#[derive(Clone, Debug, Default, Args)]
pub struct TracingArgs {
    /// VectorCraft's command line, which traces a picture; by default `vectorcraft-cli` on the PATH.
    #[arg(long, value_name = "PROGRAM")]
    pub vectorcraft_cli: Option<PathBuf>,
    /// How large the design is sewn: its longer side in millimetres, its background included, or `hoop` for as
    /// large as the machine's hoop holds. By default a picture sews as large as the hoop holds, and a drawing
    /// as large as it is drawn. `stitch expand` takes it for a picture only.
    #[arg(long, value_name = "MM", value_parser = Size::read)]
    pub size: Option<Size>,
    /// How many colours a picture sews in at the most, its background included, 2 to 256: a flat drawing in the
    /// colours it is drawn in, by default all of them up to 10, and a photo in colours picked from it, by default 8.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(2..=256))]
    pub colours: Option<u32>,
    /// Trace a picture with fewer points: Image Trace's Paths and Corners at their lowest, which draw its
    /// outlines with about a third fewer anchors and fewer jags. Off by default, since it changes how many
    /// shapes of a traced picture sew.
    #[arg(long)]
    pub fewer_points: bool,
    /// Give a colour of a picture a thread at any --colours: a thread of the machine by its name, in any
    /// case; a colour as #rrggbb; or a pixel of the picture as X,Y, from its left and top edges. May be given
    /// several times. A flat drawing keeps the colour it has like it, or else the colour given, such as a thin
    /// line's that was missed. A photo keeps the thread nearest it, and its other colours are then picked from
    /// the machine's threads too.
    #[arg(long, value_name = "COLOUR", value_parser = crate::colours::colour)]
    pub keep_colour: Vec<crate::colours::Colour>,
    /// Trace a picture without a colour, so that its parts take the nearest of the others: one of a flat
    /// drawing's own colours, or a thread of the machine for a photo. Read as --keep-colour reads it. May be
    /// given several times.
    #[arg(long, value_name = "COLOUR", value_parser = crate::colours::colour)]
    pub drop_colour: Vec<crate::colours::Colour>,
    /// Also write the document VectorCraft traced a picture into (.vectorcraft), to correct the trace in
    /// VectorCraft.
    #[arg(long, value_name = "FILE")]
    pub traced: Option<PathBuf>,
}

impl TracingArgs {
    /// Whether any option is given that only a picture takes: all but the size.
    pub fn given(&self) -> bool {
        let TracingArgs { vectorcraft_cli, size: _, colours, fewer_points, keep_colour, drop_colour, traced } = self;
        let colours_named = !keep_colour.is_empty() || !drop_colour.is_empty();
        vectorcraft_cli.is_some() || colours.is_some() || *fewer_points || colours_named || traced.is_some()
    }
}

/// How `stitch plan` and `stitch bug-report` read a design: the switches both take, which make its
/// [`Reading`].
#[derive(Clone, Debug, Default, Args)]
pub struct ReadingArgs {
    /// Digitize automatically the shapes of an SVG file that have no settings: StitchCraft chooses the
    /// stitches of each by its width (docs/src/design/image-to-embroidery.md). A shape with settings is left
    /// to them. A VectorCraft document is digitized so without it.
    #[arg(long)]
    pub auto: bool,
    /// Sew the shapes of a VectorCraft document that have no settings as drawn: every area a fill and every
    /// line a running stitch, in paint order. Without it they are digitized automatically, as --auto
    /// digitizes them. An SVG file sews so without a switch.
    #[arg(long, conflicts_with = "auto")]
    pub no_auto: bool,
    /// Sew the shapes with settings in the order StitchCraft chooses too, as --auto sews the shapes it
    /// digitizes: shapes that overlap keep their paint order, and each thread then sews as long as it can,
    /// the nearest shape next (docs/src/design/image-to-embroidery.md).
    #[arg(long)]
    pub sort_colours: bool,
    /// The style of automatic digitizing: a named set of its rules' settings, set on every shape digitized
    /// automatically that doesn't set them itself. `logo` suits flat art drawn in strokes, and `photo` a
    /// traced photo (docs/src/user/reference/auto-rules.md).
    #[arg(long, value_parser = style)]
    pub style: Option<&'static Preset>,
    /// Set a setting of automatic digitizing's rules, as KEY=VALUE, on every shape digitized automatically
    /// that doesn't set it itself, such as auto_min_slenderness=4. A setting given here goes before the
    /// style's (docs/src/user/reference/params/auto.md).
    #[arg(long = "set", value_name = "KEY=VALUE", value_parser = rule)]
    pub set: Vec<(String, String)>,
    /// Sew the traced letters inside an area as lettering in an embroidery font, as tall as they are: the
    /// area's LEFT,TOP,WIDTH,HEIGHT in percent of the box round the design's shapes, which is a traced
    /// picture's own box, then a colon and the text, such as 10,40,80,20:MATCH. A font is named after the
    /// text in double quotes, as "MATCH" font=NAME, and is found in the folder STITCHCRAFT_FONTS names
    /// (docs/src/user/how-to/letter-a-picture.md). May be given several times.
    #[arg(long = "text", value_name = "AREA:TEXT", value_parser = crate::text::mark)]
    pub text: Vec<(String, String)>,
    /// Keep the parts of the design inside an area from merging into their neighbours: each part of a shape
    /// digitized automatically that lies wholly inside it sews by its width, where it would merge as a speck
    /// or a thin line. The area is LEFT,TOP,WIDTH,HEIGHT in percent of the box round the design's shapes,
    /// such as 62,18,6,5 round an eye (docs/src/user/how-to/keep-small-parts.md). May be given several
    /// times.
    #[arg(long = "keep", value_name = "AREA", value_parser = crate::keep::mark)]
    pub keep: Vec<(String, String)>,
    /// Draw a guide over the design: each filled part of a shape digitized automatically that it crosses
    /// sews as a guided fill whose rows follow it. The guide is 2 points or more, X,Y,X,Y… in percent of the
    /// box round the design's shapes, joined by straight lines, such as 20,80,45,50,60,20 along a leaf
    /// (docs/src/user/how-to/guide-the-rows.md). May be given several times.
    #[arg(long = "guide", value_name = "POINTS", value_parser = crate::guide::guide, allow_hyphen_values = true)]
    pub guide: Vec<(String, String)>,
    /// The colour of the fabric the design goes on, which isn't sewn wherever a picture has it: with `black`, the black letters of a
    /// logo are left to the black cap. Nothing sews under them either. A thread's name, such as black, or a colour as #rrggbb. A shade
    /// off counts too. A shape with settings of its own sews.
    #[arg(long, value_name = "COLOUR", value_parser = crate::colours::fabric)]
    pub fabric: Option<stitchcraft_plan::Rgb>,
}

impl ReadingArgs {
    /// The settings of automatic digitizing's rules that the options set on every automatic shape, each
    /// key once: those of `--set`, the last of a key given twice, then the style's for the keys not set.
    pub fn rules(&self) -> Vec<(String, String)> {
        self.rules_in(self.style)
    }

    /// [`Self::rules`], in the style `style`.
    fn rules_in(&self, style: Option<&'static Preset>) -> Vec<(String, String)> {
        let mut rules: Vec<(String, String)> = Vec::new();
        let styled = style.iter().flat_map(|preset| preset.values).map(|(key, value)| (key.to_string(), value.to_string()));
        for (key, value) in self.set.iter().rev().cloned().chain(styled) {
            if rules.iter().all(|(set, _)| *set != key) {
                rules.push((key, value));
            }
        }
        // The marks of `--text` travel with the rules, every one of them, under the marker's name.
        rules.extend(self.text.iter().cloned());
        // So do the marks of `--keep`, and the guides of `--guide`.
        rules.extend(self.keep.iter().cloned());
        rules.extend(self.guide.iter().cloned());
        // And the fabric's colour.
        rules.extend(self.fabric.map(|fabric| (crate::colours::FABRIC.to_string(), fabric.to_string())));
        rules
    }

    /// The rules' settings for a design read from `source`, its shapes digitized automatically or not (`auto`), that a picture was
    /// traced into with `traced` said of it, none of any other design: [`Self::rules`], and in a picture told a flat drawing, and
    /// in an SVG file digitized automatically, the thin parts sew as they are drawn (`REQ-CLI-041`), unless the settings given or a
    /// style, each of which says so itself, ask otherwise. A drawing has no soft shading, so what is thin in it is a letter or a
    /// line, and no strand of a photo. No paper is looked for round a
    /// picture that is `cut_out` of it already (`REQ-CLI-049`), unless the settings given ask for it.
    pub fn rules_of(&self, (source, auto): (Source, bool), traced: &[Diagnostic], cut_out: bool) -> Vec<(String, String)> {
        let said = |code: Code| traced.iter().any(|said| said.code == code);
        let photo = said(Code::PhotoStyled) || said(Code::PhotoOnPaper);
        let taken = PRESETS.iter().find(|preset| photo && preset.name == PHOTO);
        let mut rules = self.rules_in(self.style.or(taken));
        let drawing = said(Code::DrawingColours) || (auto && source == Source::Svg);
        if drawing && rules.iter().all(|(key, _)| key != FILL_UNEVEN) {
            rules.insert(0, (FILL_UNEVEN.to_string(), "false".to_string()));
        }
        if (cut_out || said(Code::PatchCutOut)) && rules.iter().all(|(key, _)| key != PAPER) {
            rules.insert(0, (PAPER.to_string(), PAPER_LOWEST.to_string()));
        }
        rules
    }

    /// What the style asked for says a picture is, whatever its pixels say: a photo (`REQ-CLI-037`), or else a drawing when
    /// its flat pixels are one's (`REQ-CLI-045`). Nothing without a style.
    pub fn told(&self) -> Option<Told> {
        self.style.map(|preset| match preset.name {
            PHOTO => Told::Photo,
            PATCH => Told::Patch,
            _ => Told::Drawing,
        })
    }
}

/// The style called `name`, as `--style` takes it.
fn style(name: &str) -> Result<&'static Preset, String> {
    let known = || PRESETS.iter().map(|preset| preset.name).collect::<Vec<_>>().join(", ");
    PRESETS.iter().find(|preset| preset.name == name).ok_or_else(|| format!("`{name}` isn't a style: the styles are {}", known()))
}

/// A setting of automatic digitizing's rules and its value, as `--set` takes them: KEY=VALUE, the key one
/// of the rules' settings. The value is read when a shape is digitized, as a shape's own is.
fn rule(text: &str) -> Result<(String, String), String> {
    let (key, value) = text.split_once('=').ok_or_else(|| format!("`{text}` isn't KEY=VALUE"))?;
    let (key, value) = (key.trim(), value.trim());
    if AutoParams::SPECS.iter().all(|spec| spec.key != key) {
        return Err(format!("`{key}` isn't a setting of automatic digitizing's rules (see docs/src/user/reference/params/auto.md)"));
    }
    Ok((key.to_string(), value.to_string()))
}

impl ReadingArgs {
    /// Whether a design of the kind `source` is digitized automatically because neither --auto nor
    /// --no-auto is given: a VectorCraft document's default ([`stitchcraft_vectorcraft::AUTO_BY_DEFAULT`]).
    pub fn by_default(&self, source: Source) -> bool {
        stitchcraft_vectorcraft::AUTO_BY_DEFAULT && source == Source::VectorCraft && !self.auto && !self.no_auto
    }

    /// The reading the switches ask for of a design of the kind `source`.
    pub fn reading(&self, source: Source) -> Reading {
        let by_default = self.by_default(source);
        Reading { auto: self.auto || by_default, marked_as_drawn: by_default, sort_colours: self.sort_colours }
    }
}

/// `stitch bug-report`.
#[derive(Debug, Args)]
pub struct BugReportArgs {
    /// The design StitchCraft gets wrong: an SVG file, or a VectorCraft document (.vectorcraft).
    #[arg(required_unless_present = "replay")]
    pub design: Option<PathBuf>,
    /// Replay this bundle instead: plan its design again, with the profile and format it names, and say
    /// whether everything comes out the same.
    #[arg(long, conflicts_with_all = ["design", "output", "profile", "format", "says", "auto", "no_auto", "sort_colours", "style", "set"])]
    pub replay: Option<PathBuf>,
    /// The bundle to write; by default next to the design, as DESIGN.bug-report.json.
    #[arg(long, short)]
    pub output: Option<PathBuf>,
    /// The machine profile (see `stitch profiles`); by default the one a VectorCraft document keeps, which
    /// StitchCraft's Design Settings filter sets, or else the reference machine, which `stitch profiles`
    /// lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file format; by default the profile's.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// What goes wrong, in your words; it goes into the bundle.
    #[arg(long)]
    pub says: Option<String>,
    /// How the design is read.
    #[command(flatten)]
    pub reading: ReadingArgs,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch testsheet`.
#[derive(Debug, Args)]
pub struct TestsheetArgs {
    /// The sheet, such as TS-01 (see --list).
    #[arg(required_unless_present = "list")]
    pub sheet: Option<String>,
    /// List the test sheets and exit.
    #[arg(long)]
    pub list: bool,
    /// The machine profile to check the sheet against (see `stitch profiles`); by default the one for
    /// the hoop the sheet is sewn in.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file to write.
    #[arg(long, short, required_unless_present = "list")]
    pub output: Option<PathBuf>,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch palette`.
#[derive(Debug, Args)]
pub struct PaletteArgs {
    /// The machine profile whose threads to write (see `stitch profiles`); by default the reference
    /// machine's.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file to write; by default the palette goes to standard output.
    #[arg(long, short)]
    pub output: Option<PathBuf>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch inspect`.
#[derive(Debug, Args)]
pub struct InspectArgs {
    /// The machine file.
    pub file: PathBuf,
    /// Also check the design against a machine profile (see `stitch profiles`).
    #[arg(long, short)]
    pub profile: Option<String>,
    /// Also write what was found as JSON: the counts, lengths, moves, thickness and hoops, and the
    /// values each is judged by.
    #[arg(long, value_name = "OUT.json")]
    pub report: Option<PathBuf>,
}

/// `stitch compare`.
#[derive(Debug, Args)]
pub struct CompareArgs {
    /// The earlier design, an SVG file or a VectorCraft document (.vectorcraft), or machine file (PES, PEC, DST, JEF, EXP or VP3).
    pub before: PathBuf,
    /// The changed one.
    pub after: PathBuf,
    /// Draw both to this picture (PNG), the earlier one on the left.
    #[arg(long, short)]
    pub output: Option<PathBuf>,
    /// The machine both are judged for (see `stitch profiles`); by default the one the changed VectorCraft document
    /// keeps, or else the reference machine.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// How the designs are read.
    #[command(flatten)]
    pub reading: ReadingArgs,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch preview`.
#[derive(Debug, Args)]
pub struct PreviewArgs {
    /// The machine file.
    pub file: PathBuf,
    /// The picture to write (PNG), or with a name that ends in `.html` a page that plays the design stitch by
    /// stitch, in the order it sews, and prints it at its real size with its threads. The page opens in any browser, also without a network. With `.json` it is
    /// the threads and steps that the page plays, for a program that draws them itself.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The name on a page. Without it the page has the name in the file, or the file's own.
    #[arg(long, value_name = "NAME")]
    pub title: Option<String>,
    /// Draw only the first N stitches: what is on the fabric by then. A page plays the design to its end.
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    pub until: Option<u32>,
    /// How the picture looks.
    #[arg(long, value_enum, default_value_t = PreviewStyle::Realistic)]
    pub style: PreviewStyle,
    /// Pixels per millimetre.
    #[arg(long, default_value_t = Settings::DEFAULT_SCALE)]
    pub scale: f32,
    /// The machine the picture is for, which decides where the thread is cut (see `stitch profiles`); by
    /// default the reference machine.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// Preview styles on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum PreviewStyle {
    /// The finished embroidery on fabric, with the jump threads the machine leaves for you to cut.
    Realistic,
    /// Every stitch, needle hole, move, trim and stop, for checking a design.
    Simple,
    /// How thick the design sews: grey thread, yellow from 2 fills of it over one spot, orange from 4 and
    /// red from 6.
    Thickness,
}

impl From<PreviewStyle> for Style {
    fn from(style: PreviewStyle) -> Style {
        match style {
            PreviewStyle::Realistic => Style::Realistic,
            PreviewStyle::Simple => Style::Simple,
            PreviewStyle::Thickness => Style::Thickness,
        }
    }
}

/// The fabric of a design that is made as it is, whatever its colours: words, or a machine file.
#[derive(Debug, Clone, Default, Args)]
pub struct ClothArgs {
    /// The colour of the fabric the design goes on, which the picture of `--preview` lies on: a thread's name, such as black, or a colour
    /// as #rrggbb. All of the design sews.
    #[arg(long, value_name = "COLOUR", value_parser = crate::colours::fabric)]
    pub fabric: Option<stitchcraft_plan::Rgb>,
}

/// `stitch convert`.
#[derive(Debug, Args)]
pub struct ConvertArgs {
    /// The machine file to read.
    pub file: PathBuf,
    /// The file to write.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// Sew another thread in the place of one of the file's: #rrggbb=THREAD, the colour as `stitch inspect` lists it, and a
    /// thread's name (`stitch palette` lists them) or another #rrggbb. Or N=THREAD, the thread's place in that list. No stitch
    /// moves. Given more than once, each changes what the one before left.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::asked)]
    pub thread: Vec<crate::rethread::Asked>,
    /// Sew it so many percent as large, from 90 to 110. The stitches stay the same ones, nearer together or farther apart, so a
    /// design that needs more is to be planned again from its drawing.
    #[arg(long, value_name = "PERCENT", value_parser = crate::resize::percent)]
    pub scale: Option<f64>,
    /// Turn it in the hoop: 90 to the right, -90 to the left, 180, or 0 for none.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_negative_numbers = true)]
    pub turn: Option<Turn>,
    /// Make it a patch, with a satin border round its stitches, as `stitch plan --patch` takes it. The border goes round the design as
    /// it is, which gets that much larger.
    #[arg(long, value_name = "SHAPE", value_parser = crate::patch::option)]
    pub patch: Option<Box<crate::patch::Asked>>,
    /// The machine that sews the file (see `stitch profiles`), whose threads --thread names and whose cuts --preview shows; by
    /// default the reference machine, which `stitch profiles` lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// First sew a basting line: a loose line of long stitches round the design, 5 mm outside it or as far as the hoop has room, which
    /// holds the cloth to its stabilizer. Pull it out afterwards.
    #[arg(long)]
    pub baste: bool,
    /// The fabric.
    #[command(flatten)]
    pub cloth: ClothArgs,
    /// Also draw a picture of what the file will sew (PNG).
    #[arg(long)]
    pub preview: Option<PathBuf>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch join`.
#[derive(Debug, Args)]
pub struct JoinArgs {
    /// The first machine file.
    pub first: PathBuf,
    /// The machine file to add to it. It sews after the first, except where a thread of its own is on the machine already.
    pub added: PathBuf,
    /// The file to write.
    #[arg(long, short)]
    pub output: PathBuf,
    /// The side of the first that the added one lies on, its middle in line with the first's, or on for the middle of it.
    #[arg(long, value_enum, default_value_t = Side::Below)]
    pub place: Side,
    /// How far apart the 2 are, in millimetres. With --place on it isn't used.
    #[arg(long, value_name = "MM", default_value_t = 5.0, value_parser = crate::join::distance, allow_negative_numbers = true)]
    pub gap: f64,
    /// Where the added one lies, in place of --place and --gap: its middle, in millimetres to the right of the middle of the
    /// first and below it. A minus sign is to the left, or above.
    #[arg(long, value_name = "X,Y", value_parser = crate::join::at, allow_hyphen_values = true, conflicts_with_all = ["place", "gap"])]
    pub at: Option<[f64; 2]>,
    /// Turn the added one before it is placed: 90 to the right, -90 to the left, 180, or 0 for none.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_negative_numbers = true)]
    pub turn_added: Option<Turn>,
    /// Turn the joined design in the hoop, for a machine that doesn't: 90 to the right, -90 to the left, 180, or 0 for none.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_negative_numbers = true)]
    pub turn: Option<Turn>,
    /// The file format; by default the output file's extension decides.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// Sew another thread in the place of one of the files', as `stitch convert --thread` does. N=THREAD counts the threads of
    /// the first file and then those of the added one.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::asked)]
    pub thread: Vec<crate::rethread::Asked>,
    /// Make it a patch, with a satin border round its stitches, as `stitch plan --patch` takes it. The border goes round the design as
    /// it is, which gets that much larger.
    #[arg(long, value_name = "SHAPE", value_parser = crate::patch::option)]
    pub patch: Option<Box<crate::patch::Asked>>,
    /// The machine that sews the file (see `stitch profiles`), whose hoop has to hold it; by default the reference machine,
    /// which `stitch profiles` lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// First sew a basting line: a loose line of long stitches round the design, 5 mm outside it or as far as the hoop has room, which
    /// holds the cloth to its stabilizer. Pull it out afterwards.
    #[arg(long)]
    pub baste: bool,
    /// The fabric.
    #[command(flatten)]
    pub cloth: ClothArgs,
    /// Also draw a picture of what the file will sew (PNG).
    #[arg(long)]
    pub preview: Option<PathBuf>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// `stitch names`.
#[derive(Debug, Args)]
pub struct NamesArgs {
    /// The names. A backslash and n (`\n`) in one ends a line. A name given twice is made once.
    #[arg(value_name = "NAME", required_unless_present = "list")]
    pub names: Vec<String>,
    /// A text file with more names, one on each line.
    #[arg(long, value_name = "FILE")]
    pub list: Option<PathBuf>,
    /// The font, as `stitch lettering --font` takes it.
    #[arg(long, value_name = "FONT")]
    pub font: PathBuf,
    /// The folder the files go in, each called what its name is. It is made when there is none.
    #[arg(long, value_name = "DIR")]
    pub folder: PathBuf,
    /// The capitals' height in millimetres, as `stitch lettering --height` takes it.
    #[arg(long, value_name = "MM", value_parser = number)]
    pub height: Option<f64>,
    /// Bends each name along an arc, as `stitch lettering --bend` does.
    #[arg(long, value_name = lettering::BEND.takes, value_parser = number, default_value = lettering::BEND.default, allow_hyphen_values = true)]
    pub bend: f64,
    /// Set a name smaller that the hoop doesn't hold, with the design and the border that go with it. The others keep their size,
    /// and the report says which are smaller.
    #[arg(long)]
    pub fit: bool,
    /// A design that goes with every name: a machine file, as `stitch join` takes its first.
    #[arg(long, value_name = "FILE")]
    pub design: Option<PathBuf>,
    /// The side of the design that the name lies on, as `stitch join --place` takes it.
    #[arg(long, value_enum, default_value_t = Side::Below, requires = "design")]
    pub place: Side,
    /// How far the name lies from the design, in millimetres.
    #[arg(long, value_name = "MM", default_value_t = 5.0, value_parser = crate::join::distance, allow_negative_numbers = true, requires = "design")]
    pub gap: f64,
    /// Where the name lies, in place of --place and --gap, as `stitch join --at` takes it.
    #[arg(long, value_name = "X,Y", value_parser = crate::join::at, allow_hyphen_values = true, conflicts_with_all = ["place", "gap"], requires = "design")]
    pub at: Option<[f64; 2]>,
    /// Turn each design in the hoop, for a machine that doesn't: 90 to the right, -90 to the left, 180, or 0 for none.
    #[arg(long, value_name = "DEGREES", value_parser = crate::resize::turn, allow_negative_numbers = true)]
    pub turn: Option<Turn>,
    /// Sew the names in another thread, as `stitch lettering --thread` takes it: 1=Red sews them in red.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::checked)]
    pub thread: Vec<String>,
    /// Sew the design in another thread, as `stitch join --thread` does: N=THREAD, the thread's place in the design's own list.
    #[arg(long, value_name = "FROM=TO", value_parser = crate::rethread::checked, requires = "design")]
    pub design_thread: Vec<String>,
    /// Make each a patch, with a satin border, as `stitch plan --patch` takes it. The circles or rectangles of a list are all as large as
    /// the largest of them.
    #[arg(long, value_name = "SHAPE", value_parser = crate::patch::checked)]
    pub patch: Option<String>,
    /// The machine that sews them (see `stitch profiles`), whose hoop has to hold each; by default the reference machine, which
    /// `stitch profiles` lists first.
    #[arg(long, short)]
    pub profile: Option<String>,
    /// The file format; by default the one the machine reads.
    #[arg(long, value_enum)]
    pub format: Option<Format>,
    /// First sew a basting line: a loose line of long stitches round the design, 5 mm outside it or as far as the hoop has room, which
    /// holds the cloth to its stabilizer. Pull it out afterwards.
    #[arg(long)]
    pub baste: bool,
    /// The fabric.
    #[command(flatten)]
    pub cloth: ClothArgs,
    /// Also draw one picture of all of them, beside each other (PNG).
    #[arg(long)]
    pub preview: Option<PathBuf>,
    /// The report.
    #[command(flatten)]
    pub report: ReportArgs,
}

/// A side of a design that another lies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Side {
    /// Below it.
    Below,
    /// Above it.
    Above,
    /// To the left of it.
    Left,
    /// To the right of it.
    Right,
    /// On it, middle on middle.
    On,
}

impl Side {
    /// The side as an option names it.
    pub fn word(self) -> String {
        self.to_possible_value().map(|value| value.get_name().to_string()).unwrap_or_default()
    }
}

/// File formats on the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Brother PES, version 1.
    Pes,
    /// Tajima DST.
    Dst,
    /// Janome JEF.
    Jef,
    /// Melco EXP, for BERNINA's machines too.
    Exp,
    /// Husqvarna Viking and PFAFF VP3.
    Vp3,
}

impl From<Format> for FormatId {
    fn from(format: Format) -> FormatId {
        match format {
            Format::Pes => FormatId::PesV1,
            Format::Dst => FormatId::Dst,
            Format::Jef => FormatId::Jef,
            Format::Exp => FormatId::Exp,
            Format::Vp3 => FormatId::Vp3,
        }
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_engine::auto::IGNORE_BACKGROUND;
    use stitchcraft_plan::thickness::{Limits, ORDINARY};

    use super::*;

    /// A picture: the document that it is traced into, digitized automatically.
    const TRACED: (Source, bool) = (Source::VectorCraft, true);

    #[test]
    fn req_cli_041_the_thin_parts_of_an_svg_file_digitized_automatically_sew_as_drawn_and_a_document_s_by_default() {
        let set = |key: &str, value: &str| (key.to_string(), value.to_string());
        let rules = |args: &ReadingArgs, design| args.rules_of(design, &[], false);
        let plain = ReadingArgs::default();
        assert_eq!(rules(&plain, (Source::Svg, true)), [set(FILL_UNEVEN, "false")]);
        // As it is drawn, no shape of it is automatic, and a document may hold a traced photo.
        assert_eq!([rules(&plain, (Source::Svg, false)), rules(&plain, TRACED)], [vec![], vec![]]);
        // The setting given stays, and so does a style's.
        let given = ReadingArgs { set: vec![set(FILL_UNEVEN, "true")], ..ReadingArgs::default() };
        assert_eq!(rules(&given, (Source::Svg, true)), given.rules());
        let photo = ReadingArgs { style: Some(style("photo").unwrap()), ..ReadingArgs::default() };
        assert_eq!(rules(&photo, (Source::Svg, true)), photo.rules());
    }

    #[test]
    fn req_cli_046_a_picture_told_a_photo_gets_the_settings_of_the_photo_style_after_those_given() {
        let set = |key: &str, value: &str| (key.to_string(), value.to_string());
        let told = |code: Code| [Diagnostic::new(Code::PhotoLaid, "laid"), Diagnostic::new(code, "told")];
        let style = |name: &str| style(name).unwrap();
        let photo = ReadingArgs { style: Some(style("photo")), ..ReadingArgs::default() }.rules();
        for code in [Code::PhotoStyled, Code::PhotoOnPaper] {
            assert_eq!(ReadingArgs::default().rules_of(TRACED, &told(code), false), photo);
            // A setting given goes first, and in place of the style's.
            let given = ReadingArgs { set: vec![set(IGNORE_BACKGROUND, "true")], ..ReadingArgs::default() }.rules_of(TRACED, &told(code), false);
            assert_eq!((given.len(), &given[0]), (photo.len(), &set(IGNORE_BACKGROUND, "true")));
            // So does a style.
            let logo = ReadingArgs { style: Some(style("logo")), ..ReadingArgs::default() };
            assert_eq!(logo.rules_of(TRACED, &told(code), false), logo.rules());
        }
        // Any other design gets none, nor a picture told a drawing but for its thin parts.
        assert!(ReadingArgs::default().rules_of(TRACED, &told(Code::PhotoSubjectFavoured), false).is_empty());
        assert_eq!(ReadingArgs::default().rules_of(TRACED, &told(Code::DrawingColours), false), [set(FILL_UNEVEN, "false")]);
    }

    #[test]
    fn req_cli_049_of_a_picture_cut_out_of_its_paper_only_the_lowest_shape_is_left_out_unless_a_setting_asks_for_more() {
        let set = |key: &str, value: &str| (key.to_string(), value.to_string());
        let said = [Diagnostic::new(Code::DrawingColours, "told")];
        assert_eq!(ReadingArgs::default().rules_of(TRACED, &said, true), [set(PAPER, PAPER_LOWEST), set(FILL_UNEVEN, "false")]);
        let given = ReadingArgs { set: vec![set(PAPER, "inside")], ..ReadingArgs::default() };
        assert_eq!(given.rules_of(TRACED, &[], true), [set(PAPER, "inside")]);
    }

    #[test]
    fn req_cli_060_a_patch_cut_out_of_its_table_is_planned_as_one_cut_out_of_its_paper() {
        let set = |key: &str, value: &str| (key.to_string(), value.to_string());
        let patch = ReadingArgs { style: Some(style("patch").unwrap()), ..ReadingArgs::default() };
        let said = |codes: &[Code]| codes.iter().map(|code| Diagnostic::new(*code, "told")).collect::<Vec<_>>();
        assert_eq!(patch.rules_of(TRACED, &said(&[Code::PatchLaid]), false), patch.rules());
        let cut = patch.rules_of(TRACED, &said(&[Code::PatchLaid, Code::PatchCutOut]), false);
        assert_eq!((cut.len(), &cut[0]), (patch.rules().len() + 1, &set(PAPER, PAPER_LOWEST)));
        assert_eq!([patch.told(), ReadingArgs::default().told()], [Some(Told::Patch), None]);
    }

    #[test]
    fn req_rnd_004_the_thickness_styles_help_names_the_steps_the_renderer_draws() {
        let value = PreviewStyle::Thickness.to_possible_value().unwrap();
        let help = value.get_help().unwrap().to_string().replace('\n', " ");
        let steps = format!(
            "yellow from {ORDINARY} fills of it over one spot, orange from {} and red from {}",
            Limits::DEFAULT.warn_fills,
            Limits::DEFAULT.fail_fills
        );
        assert!(help.contains(&steps), "{steps:?} is not in {help:?}");
    }
}
