//! VectorCraft's own MCP server behind `stitch mcp`, so that an agent works with one server
//! (`REQ-CLI-062`, ADR-0023).
//!
//! **Why.** An agent that draws and sews needed 2 servers and carried a saved copy from one to the other. The names of
//! their tools don't meet, so this server starts VectorCraft's (`vectorcraft-cli mcp`), lists its tools beside its own and
//! passes their calls on, as they are. What VectorCraft adds to its server an agent has here without a change.
//!
//! **What keeps an agent in its folders.** Without a window VectorCraft is started with the folders of this server and
//! holds the agent to them itself. An open window has folders of its own, which the person sets in VectorCraft, where
//! the person also lets agents in or doesn't.
//!
//! **The open design** ([`OPEN`]). `document.serialize` gives the document in its answer, and leaves the document's file,
//! name and unsaved changes as they are. `file.saveCopy` does so too without a window. In a window it opens a dialog that asks the
//! person for a file. The copy goes through a command of `stitch` as a file does, in a folder of its own that
//! goes when the answer does.

use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Map, Value, json};

use super::tools::{Refused, Tool};
use super::{Reach, VERSIONS};
use crate::cli::Beside;
use crate::files::Scratch;
use crate::trace::PROGRAM;

/// A tool that looks at the design open in VectorCraft, through a command that reads a design file.
pub struct Open {
    /// Its name.
    pub name: &'static str,
    /// The tool it calls with a copy of the design.
    pub through: &'static str,
    /// The name of the file that tool writes, whose picture goes with the answer.
    output: &'static str,
    about: &'static str,
}

/// The tools that look at the open design.
pub const OPEN: [Open; 2] = [
    Open {
        name: "see_open_design",
        through: "plan",
        output: "open.pes",
        about: "Show how the design open in VectorCraft sews now: a picture of its stitches, its size, stitches and threads, and what \
            is wrong with it, shape by shape. It writes no file and changes nothing in VectorCraft. Call it after each change to see what the \
            change did. To write the machine file, save the design and call plan, or export it from VectorCraft.",
    },
    Open {
        name: "see_open_objects",
        through: "objects",
        output: "open.png",
        about: "Show the design open in VectorCraft object by object: each one's stitches, jumps, thread, settings, place and problems, and \
            whose thread lies on the thickest spot. Name objects to see them alone, or an area to see it close up. An object's element, such \
            as vc:63, ends in its id in VectorCraft. It writes no file and changes nothing in VectorCraft.",
    },
];
/// The longest answer read, in bytes (256 MiB): a document's copy comes in one.
const LONGEST: u64 = 268_435_456;
/// The arguments that aren't asked for: the server names the files itself.
const FILES: [&str; 2] = ["design", "output"];
/// The name the copy has.
const COPY: &str = "open.vectorcraft";

/// VectorCraft's server, started and greeted.
pub struct VectorCraft {
    child: Child,
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    asked: u64,
    /// Its tools, as it lists them.
    tools: Vec<Value>,
}

/// Why VectorCraft's server gave no result.
pub enum Failed {
    /// It answered with an error of the protocol: its code and message.
    Answered(i64, String),
    /// It can't be spoken to any more.
    Gone(String),
}

impl VectorCraft {
    /// Starts VectorCraft's server as `beside` asks, for an agent that reaches `reach`, or says why it can't be used.
    pub fn start(beside: Beside, reach: &Reach) -> Result<VectorCraft, String> {
        let program = reach.vectorcraft_cli.clone().unwrap_or_else(|| PathBuf::from(PROGRAM));
        let mut command = Command::new(&program);
        command.arg("mcp");
        if beside == Beside::Headless {
            command.arg("--headless");
            for (option, folders) in [("--automation-read-root", &reach.read), ("--automation-write-root", &reach.write)] {
                for folder in folders {
                    command.arg(option).arg(folder);
                }
            }
        }
        // What it says of itself on standard error is no answer, and an agent's program shows that of this server.
        let started = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        let mut child = started.map_err(|error| {
            format!("VectorCraft's command line, {}, could not be started: {error}. Name it with --vectorcraft-cli.", program.display())
        })?;
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("VectorCraft's command line has no input and output to speak over.".to_string());
        };
        let mut server = VectorCraft { child, input: Some(input), output: BufReader::new(output), asked: 0, tools: Vec::new() };
        server.greet().map_err(|failed| format!("VectorCraft's command line, {}, serves no agent: {}", program.display(), failed.why()))?;
        if beside == Beside::Window && !server.has_a_window() {
            return Err("VectorCraft has no window open that lets agents in. Open VectorCraft, turn on Let AI agents use this window under Edit › Preferences › AI Integrations, or use \
                 `--vectorcraft headless`."
                .to_string());
        }
        Ok(server)
    }

    /// Whether an open window answers. Without one VectorCraft's server draws in a document of its own, which the person doesn't see.
    fn has_a_window(&mut self) -> bool {
        self.ask("tools/call", &json!({ "name": "ui_inspect", "arguments": {} })).is_ok_and(|seen| seen["isError"] != true)
    }

    /// Opens the session and reads the tools there are.
    fn greet(&mut self) -> Result<(), Failed> {
        let version = VERSIONS.first().copied().unwrap_or_default();
        let client = json!({ "name": "stitchcraft", "version": env!("CARGO_PKG_VERSION") });
        self.ask("initialize", &json!({ "protocolVersion": version, "capabilities": {}, "clientInfo": client }))?;
        self.say(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))?;
        let mut page = json!({});
        loop {
            let listed = self.ask("tools/list", &page)?;
            let tools = listed["tools"].as_array().cloned().unwrap_or_default();
            // A server that has nothing more to list, and says that it has, is listened to no longer.
            let last = tools.is_empty();
            self.tools.extend(tools);
            match listed.get("nextCursor").and_then(Value::as_str) {
                Some(cursor) if !last => page = json!({ "cursor": cursor }),
                _ => return Ok(()),
            }
        }
    }

    /// Its tools, as `tools/list` gives them.
    pub fn tools(&self) -> &[Value] {
        &self.tools
    }

    /// Whether it has the tool `name`.
    pub fn has(&self, name: &str) -> bool {
        self.tools.iter().any(|tool| tool["name"] == name)
    }

    /// The result of `method` with `params`.
    pub fn ask(&mut self, method: &str, params: &Value) -> Result<Value, Failed> {
        self.asked += 1;
        let id = self.asked;
        self.say(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let line = line_of(&mut self.output, LONGEST)?;
            let Ok(mut message) = serde_json::from_slice::<Value>(&line) else { continue };
            if message.get("method").is_some() {
                // It asks something of its client, which this server can't answer for the agent. A notification asks nothing.
                if let Some(asked) = message.get("id") {
                    let none = super::failure(asked, super::NO_METHOD, "This client has no such method.");
                    self.say(&none)?;
                }
                continue;
            }
            if message["id"] != id {
                continue;
            }
            if let Some(error) = message.get("error") {
                let said = error["message"].as_str().unwrap_or("it gave no reason").to_string();
                return Err(Failed::Answered(error["code"].as_i64().unwrap_or(super::INVALID_REQUEST), said));
            }
            return Ok(message["result"].take());
        }
    }

    fn say(&mut self, message: &Value) -> Result<(), Failed> {
        let Some(input) = &mut self.input else { return Err(Failed::Gone("it has stopped".to_string())) };
        writeln!(input, "{message}").and_then(|()| input.flush()).map_err(|error| Failed::Gone(format!("it takes no message ({error})")))
    }

    /// A copy of the open document, in VectorCraft's own format, or why there is none.
    pub(super) fn copy(&mut self) -> Result<Vec<u8>, String> {
        // The format is named, so that a drawing opened from an SVG file comes with its effects too.
        let saved = self
            .run("document.serialize", &json!({ "format": "vectorcraft" }))
            .map_err(|why| format!("VectorCraft gave no copy of the design: {why}"))?;
        saved["dataBase64"].as_str().and_then(decoded).ok_or_else(|| "VectorCraft's answer holds no copy of the design.".to_string())
    }

    /// What `open` shows of the open design: what `tool`, the one it goes through, answers of a copy of it, with `arguments`.
    pub fn seen(&mut self, open: &Open, tool: &Tool, arguments: &Value) -> Result<Value, Refused> {
        if let Some(file) = FILES.iter().find(|file| arguments.get(file).is_some()) {
            return Err(Refused(format!("{} has no argument `{file}`.", open.name)));
        }
        let copy = self.copy().map_err(Refused)?;
        through(tool, &[("design", &copy)], open.output, &arguments.as_object().cloned().unwrap_or_default())
    }

    /// What VectorCraft's `command` gives with `params`, or why it gave nothing.
    pub fn run(&mut self, command: &str, params: &Value) -> Result<Value, String> {
        let asked = json!({ "name": "run_command", "arguments": { "command": command, "params": params } });
        let answer = self.ask("tools/call", &asked).map_err(|failed| super::set::unanswered(command, &failed))?;
        let said = answer["content"][0]["text"].as_str().unwrap_or_default();
        if answer["isError"] == true {
            return Err(format!("VectorCraft refused {command}: {said}"));
        }
        serde_json::from_str(said).map_err(|_| format!("VectorCraft's answer to {command} is no JSON."))
    }
}

/// What `tool` answers with `arguments` of the designs `designs`, each a copy of the open one by the argument it is given as. The
/// copies and the file it writes, `output`, are in a folder of their own that goes when the answer does.
pub(super) fn through(tool: &Tool, designs: &[(&str, &[u8])], output: &str, arguments: &Map<String, Value>) -> Result<Value, Refused> {
    let unwritten = |error: std::io::Error| Refused(format!("The copy of the design can't be written: {error}"));
    let scratch = Scratch::beside(&std::env::temp_dir().join("stitch-open")).map_err(unwritten)?;
    let folder = std::fs::canonicalize(scratch.path()).map_err(unwritten)?;
    let mut given = arguments.clone();
    for (name, copy) in designs {
        // One design keeps the name it has always had in the answer, and 2 are told apart.
        let file = folder.join(if designs.len() == 1 { COPY.to_string() } else { format!("{name}.vectorcraft") });
        std::fs::write(&file, copy).map_err(unwritten)?;
        given.insert((*name).to_string(), json!(file));
    }
    given.insert("output".to_string(), json!(folder.join(output)));
    let own = Reach { read: vec![folder.clone()], write: vec![folder.clone()], vectorcraft_cli: None, made: std::cell::RefCell::default() };
    let mut answer = super::called(tool, &Value::Object(given), &own);
    unnamed(&mut answer, &folder);
    Ok(answer)
}

/// The next line of `output`, with its end when it has one. A line longer than `longest` bytes isn't read on.
fn line_of(output: &mut impl BufRead, longest: u64) -> Result<Vec<u8>, Failed> {
    let mut line = Vec::new();
    let read = output.take(longest).read_until(b'\n', &mut line);
    if read.map_err(|error| Failed::Gone(format!("it can't be read ({error})")))? == 0 {
        return Err(Failed::Gone("it has stopped".to_string()));
    }
    if line.last() != Some(&b'\n') && line.len() as u64 == longest {
        return Err(Failed::Gone("its answer is too long".to_string()));
    }
    Ok(line)
}

impl Drop for VectorCraft {
    /// Closes its input, which ends it, and waits for it to go.
    fn drop(&mut self) {
        self.input = None;
        let _ = self.child.wait();
    }
}

impl Failed {
    /// Why, in words that follow a colon.
    pub fn why(&self) -> &str {
        match self {
            Failed::Answered(_, why) | Failed::Gone(why) => why,
        }
    }
}

/// `open` as `tools/list` gives it: `tool`, the one it goes through, without the files that takes.
pub fn json(open: &Open, tool: &Tool) -> Value {
    let mut schema = tool.json()["inputSchema"].take();
    if let Some(properties) = schema["properties"].as_object_mut() {
        // A path among the others would name a file for the agent to write.
        let kept: Map<String, Value> = std::mem::take(properties).into_iter().filter(|(name, _)| !tool.names_a_file(name)).collect();
        *properties = kept;
    }
    schema["required"] = json!([]);
    json!({
        "name": open.name,
        "description": open.about,
        "inputSchema": schema,
        "annotations": { "readOnlyHint": true, "openWorldHint": false },
    })
}

/// Takes `folder` out of every text in `answer`: the agent can't open what was in it.
fn unnamed(answer: &mut Value, folder: &Path) {
    match answer {
        Value::String(text) => {
            let folder = format!("{}{}", folder.display(), std::path::MAIN_SEPARATOR);
            if text.contains(&folder) {
                *text = text.replace(&folder, "");
            }
        }
        Value::Array(list) => list.iter_mut().for_each(|one| unnamed(one, folder)),
        Value::Object(map) => map.values_mut().for_each(|one| unnamed(one, folder)),
        _ => {}
    }
}

/// The bytes `text` is in base64 (RFC 4648), or `None` when it isn't.
fn decoded(text: &str) -> Option<Vec<u8>> {
    let digits = text.trim_end_matches('=').as_bytes();
    let mut out = Vec::with_capacity(digits.len() / 4 * 3 + 3);
    let (mut bits, mut held) = (0_u32, 0_u32);
    for digit in digits {
        let value = match digit {
            b'A'..=b'Z' => digit - b'A',
            b'a'..=b'z' => digit - b'a' + 26,
            b'0'..=b'9' => digit - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6) + u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push(u8::try_from((bits >> held) & 0xFF).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn req_cli_062_a_line_is_read_whole_or_said_to_be_too_long() {
        let read = |text: &[u8]| line_of(&mut &text[..], 4).map_err(|failed| failed.why().to_string());
        assert_eq!(read(b"abc\nd"), Ok(b"abc\n".to_vec()), "as long as a line may be");
        assert_eq!(read(b"abc"), Ok(b"abc".to_vec()), "the last line, without an end");
        assert_eq!(read(b"abcd\n"), Err("its answer is too long".to_string()));
        assert_eq!(read(b""), Err("it has stopped".to_string()));
    }

    #[test]
    fn req_cli_062_a_copy_comes_out_of_base64_as_it_went_in() {
        for bytes in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0xFB, 0xFF, 0xFE, 0x00]] {
            assert_eq!(decoded(&crate::commands::mcp::base64(bytes)).as_deref(), Some(bytes));
        }
        assert_eq!(decoded("Zm9v!"), None);
    }
}
