//! `stitch mcp`: an MCP server on standard input and output, through which an AI agent runs `stitch`
//! (`REQ-CLI-052` to `REQ-CLI-054`).
//!
//! **Why.** An agent that has no terminal can still call tools, and one that has a terminal gets the design's
//! picture back in the answer and sees what it made.
//!
//! **Tools are commands.** Each tool is a command of `stitch`, made from the grammar that parses it ([`tools`]).
//! A call becomes a command line, `clap` parses it as it parses a person's, and the command runs as it always does. So a new command or
//! option is a tool as soon as it exists, and nothing sews differently through the server. One tool is no command: [`folders`] says which
//! files there are. The answer is what the command prints, its
//! JSON report ([`super::report`]) and a picture of the machine file.
//!
//! **What an agent can reach.** It reads files only in the folders `--read-root` names, and writes only in those
//! `--write-root` names. A path is taken where it leads, through links and `..`. A file that one of its own
//! calls wrote it reads back, by its hash, so that a name it set can be joined to a picture. An agent can't name a
//! program to run: the server's own `--vectorcraft-cli` is the one that traces pictures. The server opens no
//! network connection, and a design goes nowhere but to the agent that asked.
//!
//! **The protocol.** One JSON-RPC message a line, as MCP's stdio transport has it, in the revisions that open with
//! `initialize` (`VERSIONS`). The revision of 2026-07-28 has no `initialize`. A client of it asks for
//! `server/discover` first, learns that there is no such method, and falls back to `initialize`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::{BufRead, Read as _, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use stitchcraft_core::Budget;
use stitchcraft_render::{Settings, Style};

use super::{Outcome, Status};
use crate::cli::McpArgs;
use crate::files;

pub mod folders;
pub mod set;
pub mod tools;
mod vectorcraft;

use tools::{Refused, Tool};
use vectorcraft::{Failed, VectorCraft};

/// The revisions of the protocol the server speaks, the newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// The longest message read, in bytes (4 MiB): a call names files and holds no design.
const LONGEST: u64 = 4_194_304;

/// The longer side of the picture an answer carries, in pixels, without its margins: enough to judge a design by, and small enough for an
/// agent to take in.
const LONGEST_SIDE: f64 = 1000.0;
/// The scales it is drawn at, in pixels a millimetre: the first that keeps within [`LONGEST_SIDE`]. A design too large for the last is far larger than any hoop.
const SCALES: [f32; 6] = [8.0, 6.0, 4.0, 3.0, 2.0, 1.0];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const NO_METHOD: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// What an agent is told of the server when it connects.
const INSTRUCTIONS: &str = "StitchCraft plans machine embroidery. Plan a design with the plan tool: its answer has the machine file's size, \
     stitches and threads, everything said about the design, and a picture of how it sews. Look at the picture before you say the \
     design is good. To put a problem right, the objects tool shows which object it is of, and draws an object or an area close up. To let the person watch a design sew stitch by stitch, give the preview tool an output that ends in .html, and tell them to open that page in a browser. It also prints the design at its real size, to lay on the cloth. The folders tool lists the files there are and where you may write. The describe tool lists the embroidery parameters and the machines, and explain says what a diagnostic code means. \
     When the person says what colour their fabric is and the picture has that colour too, offer to leave it unsewn, with fabric of the plan tool. Give paths in full.";

/// What it is told of machines, before the name of the one a plan is for when none is given (REQ-CLI-052).
const WHICH_MACHINE: &str = "Before the first plan, ask which embroidery machine the person has, unless they said so or the document \
     keeps one. The profiles tool lists them: give the id as profile to each tool that takes one, and the file is of the type that machine \
     reads. Take its largest hoop and don't ask for one, since a person picks it on the machine: once the file is made, the inspect tool says \
     the smallest hoop that holds it, and you tell them that one. Take another only when they name it. If their machine isn't listed, say so. \
     When you give them a file, say which machine it is for. Without a profile it is for the";

/// What it is told besides when it has VectorCraft's tools too.
const WITH_VECTORCRAFT: &str = "You also have the tools of VectorCraft, a drawing program, to draw and change the design open in it. An \
     object's stitches are an effect on it, which command effect.apply gives it. The see_open_design tool shows how the open design sews: \
     look after each change. The see_open_objects tool shows it object by object. The set_open_stitches tool changes how objects sew and says whether the design is better or worse for it.";

/// All that an agent is told when it connects.
fn instructions(with_vectorcraft: bool) -> String {
    let besides = if with_vectorcraft { format!(" {WITH_VECTORCRAFT}") } else { String::new() };
    let own = super::profiles::own_hoop();
    // An agent gives the id as `profile`, and finds here how to say a hoop that the list hasn't.
    format!("{INSTRUCTIONS} {WHICH_MACHINE} {}. The profile can say another size, {own}.{besides}", stitchcraft_plan::profiles::REFERENCE.name())
}

/// The folders and the program a call may use.
pub struct Reach {
    read: Vec<PathBuf>,
    write: Vec<PathBuf>,
    vectorcraft_cli: Option<PathBuf>,
    /// The files its calls have written, each with the SHA-256 of what they wrote.
    made: RefCell<BTreeMap<PathBuf, Vec<u8>>>,
}

impl Reach {
    /// The folders `args` names, each where it leads, or the one that can't be used.
    fn of(args: &McpArgs) -> Result<Reach, Outcome> {
        let folders = |named: &[PathBuf]| -> Result<Vec<PathBuf>, Outcome> {
            named
                .iter()
                .map(|folder| match std::fs::canonicalize(folder) {
                    Ok(at) if at.is_dir() => Ok(at),
                    Ok(_) => Err(Outcome::usage(format!("{} is no folder", folder.display()))),
                    Err(error) => Err(Outcome::unread(folder, &error)),
                })
                .collect()
        };
        Ok(Reach {
            read: folders(&args.read_root)?,
            write: folders(&args.write_root)?,
            vectorcraft_cli: args.vectorcraft_cli.clone(),
            made: RefCell::default(),
        })
    }

    /// Whether a call may read `path`, or `write` it. It may read back what an earlier call wrote.
    fn holds(&self, path: &Path, write: bool) -> bool {
        let folders = if write { &self.write } else { &self.read };
        super::resolved(path).is_some_and(|at| folders.iter().any(|folder| at.starts_with(folder)) || (!write && self.has_made(&at)))
    }

    /// Whether the file `at` is one a call wrote, and still what it wrote: a person may have put another in its place.
    fn has_made(&self, at: &Path) -> bool {
        self.made.borrow().get(at).is_some_and(|wrote| hash_of(at).as_ref() == Some(wrote))
    }

    /// Keeps in mind that a call wrote the files `written`.
    fn keep(&self, written: &[PathBuf]) {
        let files = written.iter().filter_map(|path| super::resolved(path)).filter_map(|at| Some((at.clone(), hash_of(&at)?)));
        self.made.borrow_mut().extend(files);
    }
}

/// The SHA-256 of the file `at`. None when it can't be read.
fn hash_of(at: &Path) -> Option<Vec<u8>> {
    files::read_capped(at).ok().map(|bytes| Sha256::digest(&bytes).to_vec())
}

/// Runs `stitch mcp` until standard input ends.
pub fn run(args: &McpArgs) -> Outcome {
    let reach = match Reach::of(args) {
        Ok(reach) => reach,
        Err(outcome) => return outcome,
    };
    let mut beside = match args.vectorcraft.map(|beside| VectorCraft::start(beside, &reach)).transpose() {
        Ok(beside) => beside,
        Err(why) => return Outcome { stdout: String::new(), stderr: format!("stitch: {why}\n"), status: Status::Io },
    };
    ended(serve(&mut std::io::stdin().lock(), &mut std::io::stdout().lock(), &reach, &mut beside))
}

/// How `stitch mcp` ends when the server has `served`: a client that closes its end of the pipe has only gone.
fn ended(served: std::io::Result<()>) -> Outcome {
    match served {
        Ok(()) => Outcome::done(String::new()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Outcome::done(String::new()),
        Err(error) => Outcome { stdout: String::new(), stderr: format!("stitch: the server stopped: {error}\n"), status: Status::Io },
    }
}

/// Answers each message of `input` on `output`, one a line, until `input` ends.
/// `beside` is VectorCraft's server, when the agent has its tools too.
fn serve(input: &mut dyn BufRead, output: &mut dyn Write, reach: &Reach, beside: &mut Option<VectorCraft>) -> std::io::Result<()> {
    let tools = tools::all();
    loop {
        let mut line = Vec::new();
        if (&mut *input).take(LONGEST).read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        if line.last() != Some(&b'\n') && line.len() as u64 == LONGEST {
            writeln!(output, "{}", failure(&Value::Null, INVALID_REQUEST, "The message is too long."))?;
            output.flush()?;
            // What follows is the rest of the message, and no message of its own.
            return Ok(());
        }
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        if let Some(answer) = answered(&line, &tools, reach, beside) {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
}

/// The answer to the message `line`, or none to a notification.
fn answered(line: &[u8], tools: &[Tool], reach: &Reach, beside: &mut Option<VectorCraft>) -> Option<Value> {
    let Ok(message) = serde_json::from_slice::<Value>(line) else {
        return Some(failure(&Value::Null, PARSE_ERROR, "The message is no JSON."));
    };
    let Some(method) = message["method"].as_str() else {
        // An answer to a request the server never made, or no message at all.
        let answer = message.get("result").is_some() || message.get("error").is_some();
        return (!answer).then(|| failure(&Value::Null, INVALID_REQUEST, "The message has no method."));
    };
    let id = message.get("id")?;
    Some(match method {
        "initialize" => {
            let asked = message["params"]["protocolVersion"].as_str();
            let version = VERSIONS.iter().find(|version| asked == Some(**version)).unwrap_or(&VERSIONS[0]);
            success(
                id,
                &json!({
                    "protocolVersion": version,
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "stitchcraft", "title": "StitchCraft", "version": env!("CARGO_PKG_VERSION") },
                    "instructions": instructions(beside.is_some()),
                }),
            )
        }
        "ping" => success(id, &json!({})),
        "tools/list" => {
            let mut listed: Vec<Value> = std::iter::once(folders::json()).chain(tools.iter().map(Tool::json)).collect();
            if let Some(vectorcraft) = beside {
                listed.extend(vectorcraft::OPEN.iter().filter_map(|open| Some(vectorcraft::json(open, named(tools, open.through)?))));
                listed.push(set::json());
                // A tool of the same name would hide one of this server's.
                let own: Vec<Value> = listed.iter().map(|tool| tool["name"].clone()).collect();
                listed.extend(vectorcraft.tools().iter().filter(|tool| !own.contains(&tool["name"])).cloned());
            }
            success(id, &json!({ "tools": listed }))
        }
        "tools/call" => {
            let params = &message["params"];
            if params["name"] == folders::NAME {
                let listed = folders::listed(reach);
                return Some(success(id, &json!({ "content": [text(&listed.to_string())], "structuredContent": listed, "isError": false })));
            }
            let name = params["name"].as_str().unwrap_or_default();
            if let Some(tool) = named(tools, name) {
                return Some(success(id, &called(tool, &params["arguments"], reach)));
            }
            if let (set::NAME, Some(vectorcraft), Some(objects), Some(compare)) =
                (name, beside.as_mut(), named(tools, "objects"), named(tools, "compare"))
            {
                let set = set::set(vectorcraft, &set::Through { objects, compare }, &params["arguments"]);
                return Some(success(id, &set.unwrap_or_else(|Refused(why)| refused(&why))));
            }
            let open = vectorcraft::OPEN.iter().find(|open| open.name == name);
            match (beside, open.and_then(|open| Some((open, named(tools, open.through)?)))) {
                (Some(vectorcraft), Some((open, tool))) => {
                    success(id, &vectorcraft.seen(open, tool, &params["arguments"]).unwrap_or_else(|Refused(why)| refused(&why)))
                }
                (Some(vectorcraft), _) if vectorcraft.has(name) => match vectorcraft.ask("tools/call", params) {
                    Ok(result) => success(id, &result),
                    Err(Failed::Answered(code, why)) => failure(id, code, &why),
                    Err(Failed::Gone(why)) => {
                        success(id, &refused(&format!("VectorCraft doesn't answer: {why}. Ask the person to connect StitchCraft again.")))
                    }
                },
                _ => failure(id, INVALID_PARAMS, &format!("There is no tool {}.", params["name"])),
            }
        }
        other => failure(id, NO_METHOD, &format!("There is no method {}.", super::printable(other))),
    })
}

/// The tool `name` of `tools`.
fn named<'t>(tools: &'t [Tool], name: &str) -> Option<&'t Tool> {
    tools.iter().find(|tool| tool.name == name)
}

/// The result of a call that isn't made, for the agent to read `why`.
fn refused(why: &str) -> Value {
    json!({ "content": [text(why)], "isError": true })
}

/// The result of calling `tool` with `arguments`: what the command printed, its report and a picture. An error is a result too, so that the agent
/// reads why and can put it right.
fn called(tool: &Tool, arguments: &Value, reach: &Reach) -> Value {
    let call = match tool.call(arguments, reach) {
        Ok(call) => call,
        Err(Refused(why)) => return refused(&why),
    };
    let outcome = super::bug_report::guarded(&call.command, || super::run(&call.command));
    let report: Option<Value> = call.report().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if outcome.status == Status::Done {
        reach.keep(&call.written);
        reach.keep(&named_files(report.as_ref()));
    }
    // The line that names the report is of a file that goes with the call.
    let printed = outcome.stdout.split_inclusive('\n').filter(|line| !line.starts_with("  report    ")).collect::<String>();
    let mut content = vec![text(&(printed + &outcome.stderr))];
    if outcome.status == Status::Done
        && let Some(png) = call.picture.as_deref().and_then(|file| drawn(file, report.as_ref()))
    {
        content.push(json!({ "type": "image", "data": base64(&png), "mimeType": "image/png" }));
    }
    let mut result = json!({ "content": content, "isError": outcome.status != Status::Done });
    if let Some(report) = report {
        result["structuredContent"] = report;
    }
    result
}

/// The files that a command which writes one for each name or size says in its `report` that it wrote.
fn named_files(report: Option<&Value>) -> Vec<PathBuf> {
    let listed = ["names", "sizes"].iter().filter_map(|key| report?[*key].as_array());
    listed.flatten().filter_map(|name| name["file"]["path"].as_str()).map(PathBuf::from).collect()
}

/// The picture of `file`: the PNG itself, or how a machine file sews on the machine its `report` names.
fn drawn(file: &Path, report: Option<&Value>) -> Option<Vec<u8>> {
    let bytes = files::read_capped(file).ok()?;
    if bytes.starts_with(b"\x89PNG") {
        return Some(bytes);
    }
    let decoded = stitchcraft_formats::decode(&bytes).ok()?;
    let named = report.and_then(|report| report["profile"].as_str()).and_then(stitchcraft_plan::profiles::find);
    let machine = &named.unwrap_or(*stitchcraft_plan::profiles::REFERENCE);
    let longest = decoded.plan.bounds().map_or(1.0, |bounds| bounds.width().max(bounds.height()).max(1.0));
    let scale = SCALES.into_iter().find(|scale| f64::from(*scale) * longest <= LONGEST_SIDE)?;
    let settings = Settings::new(Style::Realistic, scale)?;
    stitchcraft_render::preview(&decoded.plan, machine.trims, settings, &mut Budget::DEFAULT.meter()).ok().map(|image| image.png)
}

fn text(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

fn success(id: &Value, result: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// `bytes` in base64 (RFC 4648, with padding), as MCP carries a picture.
fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let byte = |at: usize| three.get(at).copied().unwrap_or(0);
        let bits = u32::from_be_bytes([0, byte(0), byte(1), byte(2)]);
        for place in 0..4 {
            let digit = (bits >> (18 - 6 * place)) & 63;
            let digit = usize::try_from(digit).ok().and_then(|digit| DIGITS.get(digit)).copied().unwrap_or(b'A');
            out.push(if place > three.len() { '=' } else { char::from(digit) });
        }
    }
    out
}

#[cfg(test)]
mod tests;
